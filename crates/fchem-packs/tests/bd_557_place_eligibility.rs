//! BD-557.03 tests: role-, root-, and rights-based `place` eligibility across `Chemdb`,
//! `ChemdbModels`, `Inferred`, and `LedgerComputed`, NL-05 observation refusals, INV-DATA-161 /
//! INV-CLM-13 `Measured` use refusals, NL-10 narrowest-tier inheritance, §6.7 shared-calibration
//! single-counting uncertainty propagation, and a 256-case seeded intersection & monotonicity property.

use fchem_claim::budget::{
    BudgetUnit, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph, SourceNode,
    SourceScope, UncertaintyKind, UncertaintySourceId,
};
use fchem_claim::origin::OriginClass;
use fchem_claim::refs::SpecimenRef;
use fchem_packs::Rule;
use fchem_packs::emit::place::{
    ChainStep, Destination, LatentInferenceSpec, MeasuredUseKind, OfferedChainRoot,
    PlacementCandidate, ProvenanceChain, StepReceiptKind, TransformRole, ValidationCap,
    check_measured_use, check_place_eligibility, eligible_destinations_with_rights,
    fitted_card_tier, propagate_chain_uncertainty, rights_admitted_destinations,
};
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, MeasurementModelRef,
    PhysicalMeasurementEventId, RawPayloadRef, RootEvidenceCap,
};
use fchem_packs::licence::LicenseTier;
use fchem_packs::pack::{PackRole, Sidecar, SidecarRole};
use fchem_packs::rights::types::{
    Condition, CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord,
    RightsRecordDraft, RightsSubject,
};
use std::collections::{BTreeMap, BTreeSet};

const PROP_SEED: u64 = 0xbd55_7003_2026_1220;
const PROP_CASES: usize = 256;

struct XorShift64(u64);
impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }
}

fn b3_hex(tag: &str) -> String {
    let h = fs_blake3::hash_domain("fchem.bd55703.test.v1", tag.as_bytes());
    let mut s = String::from("b3:");
    for b in h.0 {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn curators() -> [CuratorId; 2] {
    [
        CuratorId::new("curator-a").unwrap(),
        CuratorId::new("curator-b").unwrap(),
    ]
}

fn today() -> Date {
    Date::new(2026, 12, 20).unwrap()
}

fn mk_rights(
    id: &str,
    purposes: &[Purpose],
    basis: RightsBasis,
    conds: Vec<Condition>,
    scope: PurposeScope,
) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for &p in purposes {
        grants.insert(p, Grant::new(true, scope.clone(), conds.clone()).unwrap());
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis,
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex(id)],
        rationale: format!("bd-557.03 fixture {id}"),
        signed_by: curators(),
    })
    .unwrap()
}

fn open_rights(id: &str) -> RightsRecord {
    mk_rights(
        id,
        &[
            Purpose::Obtain,
            Purpose::Retain,
            Purpose::Compute,
            Purpose::Validate,
            Purpose::RedistributeRaw,
            Purpose::RedistributeDerived,
        ],
        RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_hex("cc-by-4.0"),
        },
        vec![Condition::Attribution],
        PurposeScope::AnyUse,
    )
}

fn sharealike_rights(id: &str) -> RightsRecord {
    mk_rights(
        id,
        &[
            Purpose::Obtain,
            Purpose::Retain,
            Purpose::Compute,
            Purpose::RedistributeRaw,
            Purpose::RedistributeDerived,
        ],
        RightsBasis::Licence {
            spdx_or_ref: "CC-BY-SA-4.0".to_owned(),
            text_hash: b3_hex("cc-by-sa-4.0"),
        },
        vec![Condition::Attribution, Condition::ShareAlike],
        PurposeScope::AnyUse,
    )
}

fn quarantine_rights(id: &str) -> RightsRecord {
    mk_rights(
        id,
        &[Purpose::Obtain, Purpose::Retain, Purpose::Compute],
        RightsBasis::Contract {
            reference: "restricted-eval-2026".to_owned(),
        },
        vec![Condition::NoDerivatives],
        PurposeScope::InternalOnly,
    )
}

fn lab_root() -> OfferedChainRoot {
    OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
        raw: RawPayloadRef([0x11; 32]),
        specimen: SpecimenRef::from_full_bytes([0x22; 32]),
    })
}

fn grp(byte: u8) -> DependenceGroupId {
    DependenceGroupId::from_full_bytes([byte; 32])
}

fn obs_step(role: TransformRole, receipt: StepReceiptKind) -> ChainStep {
    ChainStep {
        role,
        receipt,
        measurement_model: Some(MeasurementModelRef([0x33; 32])),
        uncertainty_stated: true,
        latent: None,
    }
}

fn computed_sidecar(origin: OriginClass) -> String {
    Sidecar {
        origin,
        role: SidecarRole::ComputedTransient,
        wire_version: 1,
        consumer: "j-a-screening".to_owned(),
        input_selection: format!("run:{}", b3_hex("run-1")),
    }
    .encode()
}

#[test]
fn bd_557_03_unit_destinations_receipts_roles_rights_tier_and_uncertainty() {
    let rights_all = open_rights("src-open");
    let d = today();
    let g1 = grp(0xaa);

    // 1. Chemdb admissible: lab-rooted chain with FitReceipt-backed extraction step is ADMITTED (G-DATA-02 / INV-DATA-94).
    let lab_obs_chain = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g1],
        steps: vec![
            obs_step(TransformRole::Acquisition, StepReceiptKind::IngestReceipt),
            obs_step(TransformRole::ObservableExtraction, StepReceiptKind::FitReceipt),
        ],
    };
    let dec = check_place_eligibility(
        &PlacementCandidate {
            chain: &lab_obs_chain,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights_all,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect("lab-rooted chain with FitReceipt extraction must be admitted to Chemdb");
    assert_eq!(dec.partition_path, "data/chemdb");
    assert_eq!(dec.validation_cap, ValidationCap::DirectPhysical(RootEvidenceCap::UpToErV));

    // Chemdb inadmissible: RunReceipt root, VirtualSpecimen root, ShadowWorld root, rootless SecondaryCompilation.
    for bad_root in [
        OfferedChainRoot::RunReceipt([0x44; 32]),
        OfferedChainRoot::VirtualSpecimen([0x55; 32]),
        OfferedChainRoot::ShadowWorld("shadow-v1".to_owned()),
        OfferedChainRoot::RootlessSecondaryCompilation,
    ] {
        let bad_chain = ProvenanceChain {
            root: bad_root,
            primary_event_groups: vec![g1],
            steps: vec![obs_step(TransformRole::Acquisition, StepReceiptKind::IngestReceipt)],
        };
        let err = check_place_eligibility(
            &PlacementCandidate {
                chain: &bad_chain,
                origin: OriginClass::Measured,
                pack_role: PackRole::Observation,
                sidecar: None,
                rights: &rights_all,
                input_rights: &[],
                as_of: d,
                commercial: true,
                internal: true,
                freeze: None,
            },
            Destination::Chemdb,
        )
        .expect_err("non-authenticated root must refuse Chemdb");
        assert_eq!(err.rule, Rule::RoleDestination);
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    }

    // 2. Observation offered to ChemdbModels or Inferred refuses FCHEM-DATA-ROLE-DESTINATION (NL-05).
    for dest in [Destination::ChemdbModels, Destination::Inferred] {
        let err = check_place_eligibility(
            &PlacementCandidate {
                chain: &lab_obs_chain,
                origin: OriginClass::Measured,
                pack_role: PackRole::Observation,
                sidecar: None,
                rights: &rights_all,
                input_rights: &[],
                as_of: d,
                commercial: true,
                internal: true,
                freeze: None,
            },
            dest,
        )
        .expect_err("observation offered to ChemdbModels/Inferred must refuse");
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    }

    // 3. ChemdbModels admissible + NL-10 narrowest tier from inputs.
    let fit_chain = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g1],
        steps: vec![
            obs_step(TransformRole::Acquisition, StepReceiptKind::IngestReceipt),
            ChainStep {
                role: TransformRole::ConstitutiveFit,
                receipt: StepReceiptKind::FitReceipt,
                measurement_model: Some(MeasurementModelRef([0x66; 32])),
                uncertainty_stated: true,
                latent: None,
            },
        ],
    };
    let r_open = open_rights("inp-open");
    let r_sa = sharealike_rights("inp-sa");
    let r_q = quarantine_rights("inp-quar");
    assert_eq!(
        fitted_card_tier(&[&r_open, &r_sa], d),
        LicenseTier::ShareAlikeIsolated
    );
    assert_eq!(
        fitted_card_tier(&[&r_open, &r_sa, &r_q], d),
        LicenseTier::QuarantinedNoRedistribute
    );
    let fit_dec = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &rights_all,
            input_rights: &[&r_open, &r_sa],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect("ConstitutiveFit card must be admitted to ChemdbModels");
    assert_eq!(fit_dec.partition_path, "data/chemdb/models/");
    assert_eq!(fit_dec.validation_cap, ValidationCap::CalibratedModelOnly);
    assert_eq!(fit_dec.effective_tier, LicenseTier::ShareAlikeIsolated);

    // 4. Inferred admissible -> IndirectUnderModel ONLY; Measured/Anchor uses refused (INV-DATA-161, INV-CLM-13).
    let inf_chain = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g1],
        steps: vec![
            obs_step(TransformRole::Acquisition, StepReceiptKind::IngestReceipt),
            ChainStep {
                role: TransformRole::LatentStateInference,
                receipt: StepReceiptKind::RunReceipt,
                measurement_model: Some(MeasurementModelRef([0x77; 32])),
                uncertainty_stated: true,
                latent: Some(LatentInferenceSpec {
                    equation: "E_prime = 3 * nu_e * R * T".to_owned(),
                    input_digests: vec![[0x88; 32]],
                    group: g1,
                }),
            },
        ],
    };
    let inf_dec = check_place_eligibility(
        &PlacementCandidate {
            chain: &inf_chain,
            origin: OriginClass::Computed,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights_all,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Inferred,
    )
    .expect("role-bound LatentStateInference must be admitted to Inferred");
    assert_eq!(inf_dec.partition_path, "data/inferred/");
    assert_eq!(inf_dec.validation_cap, ValidationCap::IndirectUnderModel);

    // LatentStateInference offered to Chemdb -> FCHEM-DATA-ROLE-DESTINATION.
    let err = check_place_eligibility(
        &PlacementCandidate {
            chain: &inf_chain,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights_all,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect_err("latent chain must refuse Chemdb");
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));

    // Measured use of latent chain refused; anchor use refuses FCHEM-CLM-MISSING-ANCHOR.
    let ref_err = check_measured_use(&inf_chain, MeasuredUseKind::ReferenceOrObservation)
        .expect_err("Measured use of latent chain must refuse");
    assert_eq!(ref_err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    let anc_err = check_measured_use(&inf_chain, MeasuredUseKind::Anchor)
        .expect_err("Anchor use of latent chain must refuse FCHEM-CLM-MISSING-ANCHOR");
    assert_eq!(anc_err.code(), Some("FCHEM-CLM-MISSING-ANCHOR"));
    assert_eq!(
        check_measured_use(&lab_obs_chain, MeasuredUseKind::Anchor).unwrap(),
        RootEvidenceCap::UpToErV
    );

    // 5. LedgerComputed admissible with valid NL-08 sidecar; inadmissible without sidecar.
    let fwd_chain = ProvenanceChain {
        root: OfferedChainRoot::RunReceipt([0x99; 32]),
        primary_event_groups: vec![g1],
        steps: vec![ChainStep {
            role: TransformRole::ForwardPrediction,
            receipt: StepReceiptKind::RunReceipt,
            measurement_model: None,
            uncertainty_stated: false,
            latent: None,
        }],
    };
    let sc = computed_sidecar(OriginClass::Computed);
    let comp_dec = check_place_eligibility(
        &PlacementCandidate {
            chain: &fwd_chain,
            origin: OriginClass::Computed,
            pack_role: PackRole::Observation,
            sidecar: Some(&sc),
            rights: &rights_all,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::LedgerComputed,
    )
    .expect("ForwardPrediction with canonical NL-08 sidecar must be admitted to LedgerComputed");
    assert_eq!(comp_dec.partition_path, "ledger/computed");
    assert_eq!(comp_dec.validation_cap, ValidationCap::ComputedOnly);

    let no_sc_err = check_place_eligibility(
        &PlacementCandidate {
            chain: &fwd_chain,
            origin: OriginClass::Computed,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights_all,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::LedgerComputed,
    )
    .expect_err("LedgerComputed without NL-08 sidecar must refuse");
    assert_eq!(no_sc_err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));

    // 6. Rights check: purpose with no covering grant refuses FCHEM-DATA-RIGHTS-PURPOSE.
    let compute_only = mk_rights(
        "compute-only",
        &[Purpose::Compute],
        RightsBasis::Contract {
            reference: "compute-only".to_owned(),
        },
        Vec::new(),
        PurposeScope::AnyUse,
    );
    let rights_err = check_place_eligibility(
        &PlacementCandidate {
            chain: &lab_obs_chain,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &compute_only,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect_err("uncovered Retain purpose must refuse FCHEM-DATA-RIGHTS-PURPOSE");
    assert_eq!(rights_err.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    // 7. Uncertainty propagation (§6.7; BD-452.02): shared calibration counted once across two steps.
    let k = BudgetUnit::parse("K").unwrap();
    let cal_id = UncertaintySourceId::new("dsc.indium.cal").unwrap();
    let rep_a = UncertaintySourceId::new("dsc.run.a.rep").unwrap();
    let rep_b = UncertaintySourceId::new("dsc.run.b.rep").unwrap();
    let mut graph = SourceGraph::new();
    graph
        .add_source(
            SourceNode::stated(
                cal_id.clone(),
                SourceScope::Calibration,
                UncertaintyKind::StandardUncertainty,
                k.clone(),
                0.5,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_source(
            SourceNode::stated(
                rep_a.clone(),
                SourceScope::MeasurementNoise,
                UncertaintyKind::StandardUncertainty,
                k.clone(),
                0.3,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_source(
            SourceNode::stated(
                rep_b.clone(),
                SourceScope::MeasurementNoise,
                UncertaintyKind::StandardUncertainty,
                k.clone(),
                0.4,
            )
            .unwrap(),
        )
        .unwrap();
    graph
        .add_mutually_independent(&[cal_id.clone(), rep_a.clone(), rep_b.clone()])
        .unwrap();
    let sens1 = SensitivityRef::unit_scale(1.0, k.clone()).unwrap();
    // Contrast (step_a - step_b): shared calibration cancels analytically (1*cal - 1*cal = 0)!
    let contrast = propagate_chain_uncertainty(
        &graph,
        &[
            DerivedTerm::new(
                "step-a",
                1.0,
                vec![
                    SourceContribution::new(cal_id.clone(), sens1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(rep_a.clone(), sens1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
            DerivedTerm::new(
                "step-b",
                -1.0,
                vec![
                    SourceContribution::new(cal_id.clone(), sens1.clone(), UncertaintyKind::StandardUncertainty),
                    SourceContribution::new(rep_b.clone(), sens1.clone(), UncertaintyKind::StandardUncertainty),
                ],
            ),
        ],
        &k,
    )
    .unwrap();
    // sqrt(0.3^2 + 0.4^2) = 0.5 exactly (shared 0.5 K calibration counted once and cancelled!).
    let sd = contrast.standard_sd().unwrap();
    assert!((sd - 0.5).abs() < 1e-12, "shared calibration must cancel once: got {sd}");
}

#[test]
fn bd_557_03_property_intersection_and_monotone_step_append_256_cases() {
    let mut rng = XorShift64(PROP_SEED);
    let d = today();
    let g1 = grp(0x10);
    let g2 = grp(0x20);

    for case in 0..PROP_CASES {
        let root = match rng.below(7) {
            0 => lab_root(),
            1 => OfferedChainRoot::Authenticated(ChainRoot::ReportedEvent {
                event: PhysicalMeasurementEventId::from_full_bytes([0xa1; 32]),
                occurrence: ExtractionOccurrenceId::from_full_bytes([0xa2; 32]),
            }),
            2 => OfferedChainRoot::Authenticated(ChainRoot::EvaluatedReference {
                evaluation: MeasurementModelRef([0xa3; 32]),
                group: g1,
            }),
            3 => OfferedChainRoot::RunReceipt([0xb1; 32]),
            4 => OfferedChainRoot::VirtualSpecimen([0xb2; 32]),
            5 => OfferedChainRoot::ShadowWorld(format!("shadow-{case}")),
            _ => OfferedChainRoot::RootlessSecondaryCompilation,
        };
        let groups = if rng.below(5) == 0 {
            vec![g1, g2]
        } else {
            vec![g1]
        };
        let n_steps = 1 + rng.below(8);
        let mut steps = Vec::with_capacity(n_steps);
        for _ in 0..n_steps {
            let role = TransformRole::ALL[rng.below(TransformRole::ALL.len())];
            let receipt = match rng.below(4) {
                0 => StepReceiptKind::IngestReceipt,
                1 => StepReceiptKind::ExtractionReceipt,
                2 => StepReceiptKind::FitReceipt,
                _ => StepReceiptKind::RunReceipt,
            };
            let has_model = rng.below(4) != 0;
            let uncert = rng.below(4) != 0;
            let latent = if role == TransformRole::LatentStateInference && rng.below(3) != 0 {
                Some(LatentInferenceSpec {
                    equation: "E_prime = 3 * nu_e * R * T".to_owned(),
                    input_digests: vec![[0xcc; 32]],
                    group: if rng.below(4) == 0 { g2 } else { g1 },
                })
            } else {
                None
            };
            steps.push(ChainStep {
                role,
                receipt,
                measurement_model: has_model.then_some(MeasurementModelRef([0xdd; 32])),
                uncertainty_stated: uncert,
                latent,
            });
        }
        let mut granted = Vec::new();
        if rng.below(2) == 0 {
            granted.push(Purpose::Retain);
        }
        if rng.below(2) == 0 {
            granted.push(Purpose::Compute);
        }
        let rights = mk_rights(
            &format!("prop-{case}"),
            &granted,
            RightsBasis::Licence {
                spdx_or_ref: "CC-BY-4.0".to_owned(),
                text_hash: b3_hex("prop-lic"),
            },
            Vec::new(),
            PurposeScope::AnyUse,
        );

        let chain = ProvenanceChain {
            root: root.clone(),
            primary_event_groups: groups.clone(),
            steps: steps.clone(),
        };

        // 1. Admitted destination set equals exact manual intersection of root, every step, and rights.
        let mut expected: BTreeSet<Destination> = chain.root_admitted_destinations();
        for s in &chain.steps {
            let sa = s.admitted_destinations(&chain.primary_event_groups);
            expected.retain(|dst| sa.contains(dst));
        }
        let rset = rights_admitted_destinations(&rights, d, true, true, None);
        expected.retain(|dst| rset.contains(dst));

        let got = eligible_destinations_with_rights(&chain, &rights, d, true, true, None);
        assert_eq!(
            got, expected,
            "seed={PROP_SEED:#x} case={case} intersection mismatch for chain={chain:?}"
        );

        // 2. Appending any extra step NEVER widens the admitted destination set.
        let extra = ChainStep {
            role: TransformRole::ALL[rng.below(TransformRole::ALL.len())],
            receipt: StepReceiptKind::RunReceipt,
            measurement_model: Some(MeasurementModelRef([0xee; 32])),
            uncertainty_stated: true,
            latent: None,
        };
        let mut extended = chain.clone();
        extended.steps.push(extra);
        let got_ext = eligible_destinations_with_rights(&extended, &rights, d, true, true, None);
        assert!(
            got_ext.is_subset(&got),
            "seed={PROP_SEED:#x} case={case} appending a step widened destination set: before={got:?} after={got_ext:?} chain={extended:?}"
        );

        // 3. Refusal codes for destinations outside the intersection / rights set.
        let sc = computed_sidecar(OriginClass::Computed);
        for dest in Destination::ALL {
            let res = check_place_eligibility(
                &PlacementCandidate {
                    chain: &chain,
                    origin: OriginClass::Computed,
                    pack_role: PackRole::Observation,
                    sidecar: Some(&sc),
                    rights: &rights,
                    input_rights: &[],
                    as_of: d,
                    commercial: true,
                    internal: true,
                    freeze: None,
                },
                dest,
            );
            if !rset.contains(&dest) {
                let err = res.expect_err("missing rights must refuse");
                assert_eq!(
                    err.code(),
                    Some("FCHEM-DATA-RIGHTS-PURPOSE"),
                    "seed={PROP_SEED:#x} case={case} dest={dest:?}"
                );
            } else if !chain.step_intersection_destinations().contains(&dest) {
                let err = res.expect_err("disallowed step intersection must refuse");
                assert_eq!(
                    err.code(),
                    Some("FCHEM-DATA-ROLE-DESTINATION"),
                    "seed={PROP_SEED:#x} case={case} dest={dest:?} chain={chain:?}"
                );
            }
        }
    }
}

#[test]
fn bd_557_03_chemdb_models_refuses_frozen_expired_or_scope_violating_input_rights() {
    use fchem_packs::rights::FreezeLatch;

    let d = today();
    let g1 = grp(0xab);
    let fit_chain = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g1],
        steps: vec![
            obs_step(TransformRole::Acquisition, StepReceiptKind::IngestReceipt),
            ChainStep {
                role: TransformRole::ConstitutiveFit,
                receipt: StepReceiptKind::FitReceipt,
                measurement_model: Some(MeasurementModelRef([0x66; 32])),
                uncertainty_stated: true,
                latent: None,
            },
        ],
    };
    let card_rights = open_rights("fitted-card-open");
    let open_inp = open_rights("inp-open-ok");

    // 1. NonCommercialOnly input must refuse commercial ChemdbModels placement, while non-commercial succeeds.
    let nc_inp = mk_rights(
        "inp-noncommercial",
        &[Purpose::Retain, Purpose::Compute],
        RightsBasis::Licence {
            spdx_or_ref: "CC-BY-NC-4.0".to_owned(),
            text_hash: b3_hex("cc-by-nc-4.0"),
        },
        vec![Condition::Attribution],
        PurposeScope::NonCommercialOnly,
    );
    let err_nc = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp, &nc_inp],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect_err("commercial ChemdbModels placement with NonCommercialOnly input must refuse");
    assert_eq!(err_nc.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp, &nc_inp],
            as_of: d,
            commercial: false,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect("non-commercial ChemdbModels placement with NonCommercialOnly input succeeds");

    // 2. InternalOnly input must refuse external (internal=false) ChemdbModels placement.
    let internal_inp = quarantine_rights("inp-internal-only");
    let err_ext = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp, &internal_inp],
            as_of: d,
            commercial: false,
            internal: false,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect_err("external ChemdbModels placement with InternalOnly input must refuse");
    assert_eq!(err_ext.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    // 3. Expired input record (and expired grant condition) must refuse ChemdbModels placement.
    let past = Date::new(2026, 1, 1).unwrap();
    let expired_record_inp = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("inp-expired-rec".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Retain,
            Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "short-term-2025".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: Some(past),
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex("inp-expired-rec")],
        rationale: "expired input record".to_owned(),
        signed_by: curators(),
    })
    .unwrap();
    let err_exp_rec = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp, &expired_record_inp],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect_err("expired input record must refuse ChemdbModels placement");
    assert_eq!(err_exp_rec.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    let expired_cond_inp = mk_rights(
        "inp-expired-cond",
        &[Purpose::Retain],
        RightsBasis::Contract {
            reference: "cond-exp-2025".to_owned(),
        },
        vec![Condition::Expiry(past)],
        PurposeScope::AnyUse,
    );
    let err_exp_cond = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp, &expired_cond_inp],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect_err("input with expired Retain condition must refuse ChemdbModels placement");
    assert_eq!(err_exp_cond.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));

    // 4. KILL-DATA-90 freeze latch on an input source must refuse ChemdbModels placement.
    let mut latch = FreezeLatch::new();
    latch.latch_kill_data_90(open_inp.subject.id(), "source retracted", d);
    let err_frozen = check_place_eligibility(
        &PlacementCandidate {
            chain: &fit_chain,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &card_rights,
            input_rights: &[&open_inp],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: Some(&latch),
        },
        Destination::ChemdbModels,
    )
    .expect_err("KILL-DATA-90 frozen input must refuse ChemdbModels placement");
    assert_eq!(err_frozen.code(), Some("FCHEM-DATA-RIGHTS-PURPOSE"));
}

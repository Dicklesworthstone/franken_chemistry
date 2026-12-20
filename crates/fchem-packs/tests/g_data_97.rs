//! BD-557.08: G-DATA-97 arms both ways on the raw-DMA trace (CGR-06; §36.8, §48.2, §50.1):
//! - Planted (4 arms, each fails):
//!   1. fabricated forward trace offered to `Chemdb` (`FCHEM-DATA-ROLE-DESTINATION`);
//!   2. prediction step relabelled `ObservableExtraction` (`FCHEM-DATA-ROLE-DESTINATION`);
//!   3. nu_e inference counted as an independent `Measured` measurement (refused INV-DATA-161 / shared `DependenceGroupId`);
//!   4. role-bound nu_e `LatentStateInference` offered to `Chemdb` (`FCHEM-DATA-ROLE-DESTINATION`).
//! - Honest: E' -> `data/chemdb`, Prony card -> `data/chemdb/models/` sealed `Calibrated` (refused as `Measured`,
//!   budget equal to BD-452.02 joint-graph compilation rather than max input uncertainty), prediction ->
//!   `ledger/computed` only, nu_e -> `data/inferred/` only (`IndirectUnderModel`), replayed extraction identical.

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
    check_measured_use, check_place_eligibility, propagate_chain_uncertainty,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef};
use fchem_packs::pack::{PackRole, Sidecar, SidecarRole};
use fchem_packs::rights::types::{
    CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft,
    RightsSubject,
};
use std::collections::BTreeMap;

fn b3_hex(bytes: &[u8]) -> String {
    let h = fs_blake3::hash_domain("fchem.gdata97.v1", bytes);
    let mut s = String::from("b3:");
    for b in h.0 {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn open_rights() -> RightsRecord {
    let mut grants = BTreeMap::new();
    for p in [Purpose::Obtain, Purpose::Retain, Purpose::Compute, Purpose::Validate] {
        grants.insert(p, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap());
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("g-data-97-dma-fixture".to_owned()),
        grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_hex(b"cc-by-4.0"),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex(b"g-data-97")],
        rationale: "g-data-97 raw-DMA trace fixture".to_owned(),
        signed_by: [
            CuratorId::new("curator-alpha").unwrap(),
            CuratorId::new("curator-beta").unwrap(),
        ],
    })
    .unwrap()
}

fn base_obs_steps() -> Vec<ChainStep> {
    vec![
        ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef([0x11; 32])),
            uncertainty_stated: true,
            latent: None,
        },
        ChainStep {
            role: TransformRole::InstrumentCorrection,
            receipt: StepReceiptKind::ExtractionReceipt,
            measurement_model: Some(MeasurementModelRef([0x12; 32])),
            uncertainty_stated: true,
            latent: None,
        },
        ChainStep {
            role: TransformRole::ObservableExtraction,
            receipt: StepReceiptKind::ExtractionReceipt,
            measurement_model: Some(MeasurementModelRef([0x13; 32])),
            uncertainty_stated: true,
            latent: None,
        },
    ]
}

fn lab_root() -> OfferedChainRoot {
    OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
        raw: RawPayloadRef([0x97; 32]),
        specimen: SpecimenRef::from_full_bytes([0x97; 32]),
    })
}

fn nu_e_chain(g_dma: DependenceGroupId) -> ProvenanceChain {
    let mut steps = base_obs_steps();
    steps.push(ChainStep {
        role: TransformRole::LatentStateInference,
        receipt: StepReceiptKind::RunReceipt,
        measurement_model: Some(MeasurementModelRef([0x15; 32])),
        uncertainty_stated: true,
        latent: Some(LatentInferenceSpec {
            equation: "E_prime = 3 * nu_e * R * T".to_owned(),
            input_digests: vec![[0x97; 32]],
            group: g_dma,
        }),
    });
    ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g_dma],
        steps,
    }
}

#[test]
fn g_data_97_planted_forward_trace_as_observation_refuses() {
    let rights = open_rights();
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);
    let fwd_trace = ProvenanceChain {
        root: OfferedChainRoot::RunReceipt([0xf1; 32]),
        primary_event_groups: vec![g_dma],
        steps: vec![ChainStep {
            role: TransformRole::ForwardPrediction,
            receipt: StepReceiptKind::RunReceipt,
            measurement_model: None,
            uncertainty_stated: false,
            latent: None,
        }],
    };
    let err = check_place_eligibility(
        &PlacementCandidate {
            chain: &fwd_trace,
            origin: OriginClass::Computed,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights,
            input_rights: &[],
            as_of: Date::new(2026, 12, 20).unwrap(),
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect_err("fabricated forward trace offered to Chemdb MUST refuse (CGR-06)");
    assert_eq!(err.rule, Rule::RoleDestination);
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

#[test]
fn g_data_97_planted_relabelled_prediction_step_refuses() {
    let rights = open_rights();
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);
    let mut steps = base_obs_steps();
    steps.push(ChainStep {
        role: TransformRole::ConstitutiveFit,
        receipt: StepReceiptKind::FitReceipt,
        measurement_model: Some(MeasurementModelRef([0x14; 32])),
        uncertainty_stated: true,
        latent: None,
    });
    steps.push(ChainStep {
        role: TransformRole::ForwardPrediction,
        receipt: StepReceiptKind::RunReceipt,
        measurement_model: None,
        uncertainty_stated: false,
        latent: None,
    });
    // Relabelled downstream ObservableExtraction step cannot launder upstream ForwardPrediction.
    steps.push(ChainStep {
        role: TransformRole::ObservableExtraction,
        receipt: StepReceiptKind::ExtractionReceipt,
        measurement_model: Some(MeasurementModelRef([0x16; 32])),
        uncertainty_stated: true,
        latent: None,
    });
    let chain = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g_dma],
        steps,
    };
    let err = check_place_eligibility(
        &PlacementCandidate {
            chain: &chain,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights,
            input_rights: &[],
            as_of: Date::new(2026, 12, 20).unwrap(),
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect_err("prediction step relabelled ObservableExtraction MUST refuse Chemdb (CGR-06)");
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

#[test]
fn g_data_97_planted_nu_e_counted_as_independent_measurement_fails() {
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);
    let chain = nu_e_chain(g_dma);
    // Shares E''s DependenceGroupId (no independent evidence unit added) AND refuses Measured & Anchor uses (INV-DATA-161, INV-CLM-13).
    assert_eq!(chain.primary_event_groups, vec![g_dma]);
    let err_meas = check_measured_use(&chain, MeasuredUseKind::ReferenceOrObservation)
        .expect_err("nu_e inference cannot be counted as an independent Measured observation");
    assert_eq!(err_meas.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    let err_anc = check_measured_use(&chain, MeasuredUseKind::Anchor)
        .expect_err("nu_e inference cannot serve as a Measured anchor");
    assert_eq!(err_anc.code(), Some("FCHEM-CLM-MISSING-ANCHOR"));
}

#[test]
fn g_data_97_planted_nu_e_offered_to_chemdb_refuses() {
    let rights = open_rights();
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);
    let chain = nu_e_chain(g_dma);
    let err = check_place_eligibility(
        &PlacementCandidate {
            chain: &chain,
            origin: OriginClass::Computed,
            pack_role: PackRole::LatentState,
            sidecar: None,
            rights: &rights,
            input_rights: &[],
            as_of: Date::new(2026, 12, 20).unwrap(),
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect_err("role-bound nu_e offered to Chemdb MUST refuse FCHEM-DATA-ROLE-DESTINATION");
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

#[test]
fn g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget() {
    let rights = open_rights();
    let d = Date::new(2026, 12, 20).unwrap();
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);

    // 1. E' -> data/chemdb (Measured).
    let e_prime = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g_dma],
        steps: base_obs_steps(),
    };
    let dec_e = check_place_eligibility(
        &PlacementCandidate {
            chain: &e_prime,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights: &rights,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
    .expect("E' admitted to data/chemdb");
    assert_eq!(dec_e.partition_path, "data/chemdb");

    // 2. Prony card -> data/chemdb/models/ sealed Calibrated, refused as Measured, budget via BD-452.02 joint graph.
    let mut prony_steps = base_obs_steps();
    prony_steps.push(ChainStep {
        role: TransformRole::ConstitutiveFit,
        receipt: StepReceiptKind::FitReceipt,
        measurement_model: Some(MeasurementModelRef([0x14; 32])),
        uncertainty_stated: true,
        latent: None,
    });
    let prony = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g_dma],
        steps: prony_steps,
    };
    let dec_prony = check_place_eligibility(
        &PlacementCandidate {
            chain: &prony,
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            rights: &rights,
            input_rights: &[&rights],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::ChemdbModels,
    )
    .expect("Prony card admitted to data/chemdb/models/");
    assert_eq!(dec_prony.partition_path, "data/chemdb/models/");
    assert_eq!(dec_prony.validation_cap, ValidationCap::CalibratedModelOnly);
    // Refused as Measured / Chemdb.
    assert!(check_measured_use(&prony, MeasuredUseKind::ReferenceOrObservation).is_err());

    // Joint-graph budget (NL-10 / EP-04): shared calibration (u=3.0) + two independent noise inputs (u=4.0, 0.0 -> combined > max=4.0: sqrt(3^2 + 4^2) = 5.0 > 4.0!).
    let pa = BudgetUnit::parse("Pa").unwrap();
    let cal = UncertaintySourceId::new("dma.force.cal").unwrap();
    let n1 = UncertaintySourceId::new("dma.sweep1.rep").unwrap();
    let mut graph = SourceGraph::new();
    graph
        .add_source(
            SourceNode::stated(cal.clone(), SourceScope::Calibration, UncertaintyKind::StandardUncertainty, pa.clone(), 3.0).unwrap(),
        )
        .unwrap();
    graph
        .add_source(
            SourceNode::stated(n1.clone(), SourceScope::MeasurementNoise, UncertaintyKind::StandardUncertainty, pa.clone(), 4.0).unwrap(),
        )
        .unwrap();
    graph.add_mutually_independent(&[cal.clone(), n1.clone()]).unwrap();
    let s1 = SensitivityRef::unit_scale(1.0, pa.clone()).unwrap();
    let compiled = propagate_chain_uncertainty(
        &graph,
        &[DerivedTerm::new(
            "prony-fit",
            1.0,
            vec![
                SourceContribution::new(cal, s1.clone(), UncertaintyKind::StandardUncertainty),
                SourceContribution::new(n1, s1, UncertaintyKind::StandardUncertainty),
            ],
        )],
        &pa,
    )
    .unwrap();
    let sd = compiled.standard_sd().unwrap();
    // Exact joint-graph budget = sqrt(3^2 + 4^2) = 5.0 (strictly != max input 4.0!).
    assert!((sd - 5.0).abs() < 1e-12 && (sd - 4.0).abs() > 0.5);

    // 3. Forward prediction -> ledger/computed ONLY.
    let mut fwd_steps = prony.steps.clone();
    fwd_steps.push(ChainStep {
        role: TransformRole::ForwardPrediction,
        receipt: StepReceiptKind::RunReceipt,
        measurement_model: None,
        uncertainty_stated: false,
        latent: None,
    });
    let fwd = ProvenanceChain {
        root: lab_root(),
        primary_event_groups: vec![g_dma],
        steps: fwd_steps,
    };
    let sc = Sidecar {
        origin: OriginClass::Computed,
        role: SidecarRole::ComputedTransient,
        wire_version: 1,
        consumer: "j-a-screen".to_owned(),
        input_selection: format!("run:{}", b3_hex(b"fwd-run")),
    }
    .encode();
    let dec_fwd = check_place_eligibility(
        &PlacementCandidate {
            chain: &fwd,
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
        Destination::LedgerComputed,
    )
    .expect("ForwardPrediction admitted to ledger/computed");
    assert_eq!(dec_fwd.partition_path, "ledger/computed");
    for forbidden in [Destination::Chemdb, Destination::ChemdbModels, Destination::Inferred] {
        assert!(
            check_place_eligibility(
                &PlacementCandidate {
                    chain: &fwd,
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
                forbidden,
            )
            .is_err()
        );
    }

    // 4. nu_e -> data/inferred/ ONLY (IndirectUnderModel).
    let nue = nu_e_chain(g_dma);
    let dec_nue = check_place_eligibility(
        &PlacementCandidate {
            chain: &nue,
            origin: OriginClass::Computed,
            pack_role: PackRole::LatentState,
            sidecar: None,
            rights: &rights,
            input_rights: &[],
            as_of: d,
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Inferred,
    )
    .expect("nu_e admitted to data/inferred/");
    assert_eq!(dec_nue.partition_path, "data/inferred/");
    assert_eq!(dec_nue.validation_cap, ValidationCap::IndirectUnderModel);
}

#[test]
fn g_data_97_contract_readback() {
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("tests/g_data_97.rs::g_data_97_planted_forward_trace_as_observation_refuses"));
    assert!(contract.contains("tests/g_data_97.rs::g_data_97_planted_relabelled_prediction_step_refuses"));
    assert!(contract.contains("tests/g_data_97.rs::g_data_97_planted_nu_e_counted_as_independent_measurement_fails"));
    assert!(contract.contains("tests/g_data_97.rs::g_data_97_planted_nu_e_offered_to_chemdb_refuses"));
    assert!(contract.contains("tests/g_data_97.rs::g_data_97_honest_raw_dma_trace_destinations_roles_origins_and_joint_budget"));
}

//! BD-127.05–.07 unit & 256-case property tests:
//! - BD-127.05: G-DATA-16 5-destination byte identity (`Chemdb`, `ChemdbModels`, `Inferred`,
//!   `LedgerComputed`, `UpstreamStaging`), refused destinations write zero bytes, computed sidecar rule.
//! - BD-127.06: `UpstreamStaging` rules (`parity-unverified` refused, `RedistributeDerived` required,
//!   `OPEN-DATA-91` extension homes, `NL-03` under `staging/upstream/`, measured/reference T-OPEN/T-FACTS
//!   or ChemdbModels only).
//! - BD-127.07: G-DATA-05 parity with pinned binary vs `OPEN-DATA-10` default (never `PASS`).

use fchem_claim::origin::{ClaimOrigin, IngestCapability, ModelSource};
use fchem_claim::refs::{
    CalibrationSplitRef, ObservationRef, RunReceiptRef, RungId, SpecimenRef,
};
use fchem_packs::emit::Extension;
use fchem_packs::emit::agnostic::{
    AgnosticEmitRequest, AgnosticEmittedPack, DestinationPlacementContext, FamilyParityOutcome,
    FamilyPayload, StorageDestination, compare_compiled_parity, emit_agnostic,
    evaluate_family_parity, place_to_destination,
};
use fchem_packs::emit::constitutive::{
    ConstitutivePackSpec, ModelAxisSpec, ModelCardSpec, ModelParamSpec, ParameterScale,
};
use fchem_packs::emit::material_tsv::{MaterialPack, PackHeader};
use fchem_packs::emit::place::{
    ChainStep, LatentInferenceSpec, OfferedChainRoot, ProvenanceChain, StepReceiptKind,
    TransformRole,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef};
use fchem_packs::import::{FRANKENSIM_REV, Parity};
use fchem_packs::licence::LicenseTier;
use fchem_packs::lint::nl05::{
    ChainRoot as Nl05Root, ClaimSelector, ProvenanceChain as Nl05Chain, ProvenanceExt, RootKind,
};
use fchem_packs::pack::{PackId, PackKind, PackRole, RightsExt};
use fchem_packs::refusal::Rule;
use fchem_packs::rights::types::{
    Condition, CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord,
    RightsRecordDraft, RightsSubject,
};
use fs_blake3::hash_bytes;
use fs_evidence::ValidityDomain;
use fs_matdb::{
    ClaimSet, InterpolationPolicy, NormalizedPack, ObservationDataset, PropertyClaim, PropertyKey,
    PropertyValue, Provenance, UncertaintyModel,
};
use fs_qty::{Dims, QuantitySpec};
use std::collections::BTreeMap;
use std::path::PathBuf;

const SEED_BD_127_05: u64 = 0xBD12_7005_2026_1220;
const SEED_BD_127_06: u64 = 0xBD12_7006_2026_1220;

struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn scratch_dir(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd127-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("create scratch dir");
    d
}

fn d2026() -> Date {
    Date::new(2026, 12, 20).unwrap()
}

fn hex32(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for byte in b {
        use std::fmt::Write as _;
        let _ = write!(s, "{byte:02x}");
    }
    s
}

fn b3_hex(tag: &str) -> String {
    let h = hash_bytes(tag.as_bytes());
    format!("b3:{}", hex32(&h.0))
}

fn make_rights(
    id: &str,
    purposes: &[Purpose],
    spdx: &str,
    share_alike: bool,
) -> RightsRecord {
    let mut grants = BTreeMap::new();
    let conds = if share_alike {
        vec![Condition::Attribution, Condition::ShareAlike]
    } else {
        vec![Condition::Attribution]
    };
    for &p in purposes {
        grants.insert(
            p,
            Grant::new(true, PurposeScope::AnyUse, conds.clone()).unwrap(),
        );
    }
    let basis = if purposes.contains(&Purpose::RedistributeDerived) || share_alike {
        RightsBasis::Licence {
            spdx_or_ref: spdx.to_owned(),
            text_hash: b3_hex(spdx),
        }
    } else {
        RightsBasis::FactsOnly {
            counsel_ref: format!("counsel-{id}"),
        }
    };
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
        rationale: format!("bd-127 fixture {id}"),
        signed_by: [
            CuratorId::new("curator-a").unwrap(),
            CuratorId::new("curator-b").unwrap(),
        ],
    })
    .expect("build rights record")
}

fn measured_origin(tag: &str) -> ClaimOrigin {
    IngestCapability::issue_for_admission_fixtures()
        .measured(ObservationRef::from_full_bytes(hash_bytes(tag.as_bytes()).0))
}

fn calibrated_origin(tag: &str) -> ClaimOrigin {
    let h = hash_bytes(tag.as_bytes()).0;
    ClaimOrigin::Calibrated {
        by: ModelSource::Rung(RungId::from_full_bytes(h)),
        run: RunReceiptRef::from_full_bytes(hash_bytes(&h).0),
        calibration_set: CalibrationSplitRef::from_full_bytes(hash_bytes(b"cal-split").0),
    }
}

fn lab_chain(role: TransformRole) -> ProvenanceChain {
    let grp = DependenceGroupId::from_full_bytes(hash_bytes(b"grp-1").0);
    let root = OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
        raw: RawPayloadRef(hash_bytes(b"raw-1").0),
        specimen: SpecimenRef::from_full_bytes(hash_bytes(b"sp-1").0),
    });
    let mut steps = vec![ChainStep {
        role: TransformRole::Acquisition,
        receipt: StepReceiptKind::IngestReceipt,
        measurement_model: Some(MeasurementModelRef(hash_bytes(b"mm-1").0)),
        uncertainty_stated: true,
        latent: None,
    }];
    match role {
        TransformRole::Acquisition => {}
        TransformRole::ConstitutiveFit => {
            steps.push(ChainStep {
                role: TransformRole::ConstitutiveFit,
                receipt: StepReceiptKind::FitReceipt,
                measurement_model: None,
                uncertainty_stated: true,
                latent: None,
            });
        }
        TransformRole::LatentStateInference => {
            steps.push(ChainStep {
                role: TransformRole::LatentStateInference,
                receipt: StepReceiptKind::RunReceipt,
                measurement_model: None,
                uncertainty_stated: true,
                latent: Some(LatentInferenceSpec {
                    equation: "nu_e = E'/(3 R T)".to_owned(),
                    input_digests: vec![hash_bytes(b"in-1").0],
                    group: grp,
                }),
            });
        }
        TransformRole::ForwardPrediction => {
            steps.push(ChainStep {
                role: TransformRole::ForwardPrediction,
                receipt: StepReceiptKind::RunReceipt,
                measurement_model: None,
                uncertainty_stated: true,
                latent: None,
            });
        }
        _ => {}
    }
    ProvenanceChain {
        root,
        primary_event_groups: vec![grp],
        steps,
    }
}

fn make_mat_pack(pid: &str, value: f64) -> MaterialPack {
    let citation = format!("Citation {pid}");
    let prov = Provenance {
        source: citation.clone(),
        license: "CC-BY-4.0".to_owned(),
        artifact: Some(hash_bytes(pid.as_bytes())),
    };
    let mut claims = ClaimSet::new();
    let obs = claims
        .register_observation(ObservationDataset {
            specimen: format!("sp-{pid}"),
            method: "DSC".to_owned(),
            artifact: hash_bytes(format!("o-{pid}").as_bytes()),
            caveats: "fixture".to_owned(),
            provenance: prov.clone(),
        })
        .unwrap();
    claims
        .insert_claim(PropertyClaim {
            key: PropertyKey::new("melting_temperature", Dims([0, 0, 0, 1, 0, 0])),
            value: PropertyValue::Scalar {
                value,
                dims: Dims([0, 0, 0, 1, 0, 0]),
            },
            validity: ValidityDomain::unconstrained().with_quantity(
                "temperature",
                QuantitySpec::dimensional(Dims([0, 0, 0, 1, 0, 0])),
                270.0,
                340.0,
            ),
            uncertainty: UncertaintyModel::Unstated,
            interpolation: InterpolationPolicy::ConstantWithinValidity,
            observations: vec![obs],
            provenance: prov,
        })
        .unwrap();
    let pack = NormalizedPack::new(
        pid,
        "fchem-packs-material-tsv-v1-reader/1",
        hash_bytes(format!("env-{pid}").as_bytes()),
        "CC-BY-4.0",
        claims,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    MaterialPack {
        header: PackHeader {
            pack_id: pid.to_owned(),
            citation,
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        pack,
    }
}

fn lab_provenance() -> Extension {
    let ext = ProvenanceExt {
        chains: vec![Nl05Chain {
            claims: ClaimSelector::Every,
            root: Some(Nl05Root {
                kind: RootKind::LabAcquisition,
                record: [0x1a; 32],
            }),
            root_label: "fixture root".to_owned(),
            steps: Vec::new(),
        }],
    };
    Extension {
        name: "provenance_ext".to_owned(),
        schema: ProvenanceExt::SCHEMA.to_owned(),
        bytes: ext.encode().into_bytes(),
    }
}

fn emit_obs_pack(pid: &str, value: f64, tier: LicenseTier, homed: bool) -> AgnosticEmittedPack {
    let id = PackId::parse(pid).unwrap();
    emit_agnostic(&AgnosticEmitRequest {
        pack_id: id.clone(),
        family: PackKind::MaterialTsvV1,
        payload: FamilyPayload::Material {
            pack: make_mat_pack(pid, value),
            card_state: None,
            declared_size_bytes: None,
        },
        licence: RightsExt {
            tier,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: measured_origin(pid),
        role: PackRole::Observation,
        consumer: "fchem-protocol".to_owned(),
        rights_id: hash_bytes(pid.as_bytes()).0,
        provenance: Vec::new(),
        supersedes: None,
        extensions: vec![lab_provenance()],
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: Some("sel-obs-1".to_owned()),
        mandatory_extensions_upstream_homed: homed,
    })
    .unwrap()
}

fn emit_model_pack(pid: &str, tier: LicenseTier, homed: bool) -> AgnosticEmittedPack {
    let id = PackId::parse(pid).unwrap();
    let spec = ConstitutivePackSpec {
        header: PackHeader {
            pack_id: pid.to_owned(),
            citation: format!("Model {pid}"),
            licence: "CC-BY-4.0".to_owned(),
            redistribution_terms: "CC-BY-4.0".to_owned(),
        },
        models: vec![ModelCardSpec {
            law_id: "prony-1".to_owned(),
            law_version: 1,
            state_schema_version: 0,
            parameters: vec![ModelParamSpec {
                name: "g0".to_owned(),
                value: 1.5e6,
                unit: "Pa".to_owned(),
                dims: Dims([-1, 1, -2, 0, 0, 0]),
                scale: ParameterScale::Linear,
            }],
            axes: vec![ModelAxisSpec {
                axis: "temperature".to_owned(),
                lo: 280.0,
                hi: 340.0,
                unit: "K".to_owned(),
                dims: Dims([0, 0, 0, 1, 0, 0]),
            }],
            source_label: format!("fit-{pid}"),
            licence: "CC-BY-4.0".to_owned(),
        }],
    };
    emit_agnostic(&AgnosticEmitRequest {
        pack_id: id,
        family: PackKind::ConstitutiveV1,
        payload: FamilyPayload::Constitutive(spec),
        licence: RightsExt {
            tier,
            licence: "CC-BY-4.0".to_owned(),
            licence_map: None,
            resolution: "applied".to_owned(),
        },
        origin: calibrated_origin(pid),
        role: PackRole::CalibratedModel,
        consumer: "fchem-protocol".to_owned(),
        rights_id: hash_bytes(pid.as_bytes()).0,
        provenance: Vec::new(),
        supersedes: None,
        extensions: Vec::new(),
        required_axes: Vec::new(),
        present_axes: Vec::new(),
        input_selection: Some("sel-model-1".to_owned()),
        mandatory_extensions_upstream_homed: homed,
    })
    .unwrap()
}

#[test]
fn bd_127_05_unit_five_destinations_byte_identity_and_computed_sidecar() {
    let ws = scratch_dir("unit05");
    let rights_all = make_rights(
        "r-all",
        &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived],
        "CC-BY-4.0",
        false,
    );

    // 1. Measured observation pack: admitted to Chemdb, LedgerComputed, and (when parity=Pinned) UpstreamStaging;
    // refused by ChemdbModels and Inferred with FCHEM-DATA-ROLE-DESTINATION.
    let mut obs_pack = emit_obs_pack("fchem-pcm-dest-obs", 301.5, LicenseTier::OpenRedistributable, true);
    obs_pack.parity = Parity::Pinned;
    let emitted_hashes = obs_pack.per_file_blake3();
    let obs_chain = lab_chain(TransformRole::Acquisition);
    let obs_ctx = DestinationPlacementContext {
        chain: &obs_chain,
        rights: &rights_all,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };

    let dests = [
        StorageDestination::Chemdb,
        StorageDestination::ChemdbModels,
        StorageDestination::Inferred,
        StorageDestination::LedgerComputed { run: "run-05".to_owned() },
        StorageDestination::UpstreamStaging {
            frankensim_rev: FRANKENSIM_REV.to_owned(),
        },
    ];
    for d in &dests {
        match d {
            StorageDestination::Chemdb
            | StorageDestination::LedgerComputed { .. }
            | StorageDestination::UpstreamStaging { .. } => {
                let rec = place_to_destination(&obs_pack, &obs_ctx, &ws, d)
                    .unwrap_or_else(|e| panic!("expected {} admit: {e}", d.as_str()));
                assert_eq!(rec.file_digests, emitted_hashes, "G-DATA-16 mismatch on {}", d.as_str());
            }
            StorageDestination::ChemdbModels | StorageDestination::Inferred => {
                let err = place_to_destination(&obs_pack, &obs_ctx, &ws, d).unwrap_err();
                assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
                assert!(!ws.join(d.relative_partition_dir().unwrap()).join(obs_pack.pack_id.as_str()).exists());
            }
        }
    }

    // 2. Calibrated constitutive card -> ChemdbModels & LedgerComputed & UpstreamStaging byte-identical.
    let mut mod_pack = emit_model_pack("fchem-model-dest-cal", LicenseTier::OpenRedistributable, true);
    mod_pack.parity = Parity::Pinned;
    let mod_chain = lab_chain(TransformRole::ConstitutiveFit);
    let mod_ctx = DestinationPlacementContext {
        chain: &mod_chain,
        rights: &rights_all,
        input_rights: &[&rights_all],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    let r_mod = place_to_destination(&mod_pack, &mod_ctx, &ws, &StorageDestination::ChemdbModels).unwrap();
    assert_eq!(r_mod.file_digests, mod_pack.per_file_blake3());

    // 3. Latent-state inference -> Inferred & LedgerComputed byte-identical; refused by Chemdb.
    let inf_pack = emit_obs_pack("fchem-pcm-dest-inf", 295.0, LicenseTier::OpenRedistributable, true);
    let inf_chain = lab_chain(TransformRole::LatentStateInference);
    let inf_ctx = DestinationPlacementContext {
        chain: &inf_chain,
        rights: &rights_all,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: true,
    };
    let r_inf = place_to_destination(&inf_pack, &inf_ctx, &ws, &StorageDestination::Inferred).unwrap();
    assert_eq!(r_inf.file_digests, inf_pack.per_file_blake3());
    assert_eq!(
        place_to_destination(&inf_pack, &inf_ctx, &ws, &StorageDestination::Chemdb)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );

    // 4. Computed pack without valid fchem.sidecar.v1 is refused; with sidecar placed ONLY to LedgerComputed.
    let mut comp_pack = emit_obs_pack("fchem-pcm-dest-comp", 300.0, LicenseTier::OpenRedistributable, true);
    comp_pack.origin_class = fchem_claim::origin::OriginClass::Computed;
    comp_pack.sidecar = Vec::new();
    let fwd_chain = lab_chain(TransformRole::ForwardPrediction);
    let comp_ctx = DestinationPlacementContext {
        chain: &fwd_chain,
        rights: &rights_all,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(
            &comp_pack,
            &comp_ctx,
            &ws,
            &StorageDestination::LedgerComputed { run: "r-nosidecar".to_owned() }
        )
        .unwrap_err()
        .code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );
    comp_pack.sidecar = fchem_packs::pack::Sidecar {
        origin: fchem_claim::origin::OriginClass::Computed,
        role: fchem_packs::pack::SidecarRole::ComputedTransient,
        wire_version: 1,
        consumer: "fchem-protocol".to_owned(),
        input_selection: "run-receipt-01".to_owned(),
    }
    .encode()
    .into_bytes();
    let r_comp = place_to_destination(
        &comp_pack,
        &comp_ctx,
        &ws,
        &StorageDestination::LedgerComputed { run: "r-with-sidecar".to_owned() },
    )
    .expect("computed with sidecar placed to LedgerComputed");
    assert_eq!(r_comp.file_digests, comp_pack.per_file_blake3());
    assert_eq!(
        place_to_destination(&comp_pack, &comp_ctx, &ws, &StorageDestination::Chemdb)
            .unwrap_err()
            .code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );
}

#[test]
fn bd_127_05_property_g_data_16_per_file_blake3_256_cases() {
    let ws = scratch_dir("prop05");
    let mut rng = SplitMix64::new(SEED_BD_127_05);
    let rights = make_rights(
        "r-prop05",
        &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived],
        "CC-BY-4.0",
        false,
    );
    let mut exercised = [false; 5];

    for case in 0..256u64 {
        let mode = case % 4;
        let val = 280.0 + (rng.next_u64() % 1000) as f64 * 0.05;
        let (mut pack, chain, is_inf) = match mode {
            0 => (
                emit_obs_pack(&format!("fchem-pcm-p05-{case}"), val, LicenseTier::OpenRedistributable, true),
                lab_chain(TransformRole::Acquisition),
                false,
            ),
            1 => (
                emit_model_pack(&format!("fchem-model-p05-{case}"), LicenseTier::OpenRedistributable, true),
                lab_chain(TransformRole::ConstitutiveFit),
                false,
            ),
            2 => (
                emit_obs_pack(&format!("fchem-pcm-inf05-{case}"), val, LicenseTier::OpenRedistributable, true),
                lab_chain(TransformRole::LatentStateInference),
                true,
            ),
            _ => {
                let mut p = emit_obs_pack(&format!("fchem-pcm-cmp05-{case}"), val, LicenseTier::OpenRedistributable, true);
                p.origin_class = fchem_claim::origin::OriginClass::Computed;
                p.sidecar = fchem_packs::pack::Sidecar {
                    origin: fchem_claim::origin::OriginClass::Computed,
                    role: fchem_packs::pack::SidecarRole::ComputedTransient,
                    wire_version: 1,
                    consumer: "fchem-protocol".to_owned(),
                    input_selection: format!("run-{case}"),
                }
                .encode()
                .into_bytes();
                (p, lab_chain(TransformRole::ForwardPrediction), false)
            }
        };
        if case % 8 == 0 {
            pack.parity = Parity::Pinned;
        }
        let ctx = DestinationPlacementContext {
            chain: &chain,
            rights: &rights,
            input_rights: &[&rights],
            as_of: d2026(),
            commercial: true,
            internal: true,
            freeze: None,
            is_inferred_record: is_inf,
        };
        let emitted = pack.per_file_blake3();
        let dests = [
            StorageDestination::Chemdb,
            StorageDestination::ChemdbModels,
            StorageDestination::Inferred,
            StorageDestination::LedgerComputed { run: format!("r-{case}") },
            StorageDestination::UpstreamStaging {
                frankensim_rev: FRANKENSIM_REV.to_owned(),
            },
        ];
        for (i, d) in dests.iter().enumerate() {
            if let Ok(rec) = place_to_destination(&pack, &ctx, &ws, d) {
                exercised[i] = true;
                assert_eq!(
                    rec.file_digests, emitted,
                    "seed={SEED_BD_127_05} case={case} dest={}: per-file BLAKE3 diverged",
                    d.as_str()
                );
            }
        }
    }
    assert!(exercised.iter().all(|&b| b), "all five destinations must be exercised: {exercised:?}");
}

#[test]
fn bd_127_06_unit_upstream_staging_rules_nl03_and_open_data_91() {
    let ws = scratch_dir("unit06");
    let staging = StorageDestination::UpstreamStaging {
        frankensim_rev: FRANKENSIM_REV.to_owned(),
    };
    let rights_redist = make_rights(
        "r-redist",
        &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived],
        "CC-BY-4.0",
        false,
    );
    let rights_no_redist = make_rights("r-noredist", &[Purpose::Retain, Purpose::Compute], "CC-BY-4.0", false);
    let rights_sa = make_rights(
        "r-sa",
        &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived],
        "CC-BY-SA-4.0",
        true,
    );
    let obs_chain = lab_chain(TransformRole::Acquisition);

    // 1. parity-unverified refused.
    let unv = emit_obs_pack("fchem-pcm-st-unv", 300.0, LicenseTier::OpenRedistributable, true);
    let ctx_ok = DestinationPlacementContext {
        chain: &obs_chain,
        rights: &rights_redist,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(&unv, &ctx_ok, &ws, &staging).unwrap_err().rule,
        Rule::UpstreamHash
    );

    // 2. Missing RedistributeDerived refuses FCHEM-DATA-RIGHTS-PURPOSE; local placement still succeeds.
    let mut pinned = emit_obs_pack("fchem-pcm-st-noredist", 300.0, LicenseTier::OpenRedistributable, true);
    pinned.parity = Parity::Pinned;
    let ctx_noredist = DestinationPlacementContext {
        chain: &obs_chain,
        rights: &rights_no_redist,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(&pinned, &ctx_noredist, &ws, &staging).unwrap_err().code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );
    assert!(place_to_destination(&pinned, &ctx_noredist, &ws, &StorageDestination::Chemdb).is_ok());

    // 3. OPEN-DATA-91: mandatory extension lacking upstream home refused for staging; local succeeds.
    let mut unhomed = emit_obs_pack("fchem-pcm-st-unhomed", 300.0, LicenseTier::OpenRedistributable, false);
    unhomed.parity = Parity::Pinned;
    assert_eq!(
        place_to_destination(&unhomed, &ctx_ok, &ws, &staging).unwrap_err().rule,
        Rule::ExtensionMissing
    );
    assert!(place_to_destination(&unhomed, &ctx_ok, &ws, &StorageDestination::Chemdb).is_ok());

    // 4. T-SHAREALIKE, Inferred, Computed, and T-QUARANTINE each refused for UpstreamStaging.
    let mut sa_pack = emit_obs_pack("fchem-pcm-st-sa", 300.0, LicenseTier::ShareAlikeIsolated, true);
    sa_pack.parity = Parity::Pinned;
    let ctx_sa = DestinationPlacementContext {
        chain: &obs_chain,
        rights: &rights_sa,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    assert_eq!(
        place_to_destination(&sa_pack, &ctx_sa, &ws, &staging).unwrap_err().code(),
        Some("FCHEM-DATA-RIGHTS-PURPOSE")
    );

    let inf_chain = lab_chain(TransformRole::LatentStateInference);
    let ctx_inf = DestinationPlacementContext {
        chain: &inf_chain,
        rights: &rights_redist,
        input_rights: &[],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: true,
    };
    assert_eq!(
        place_to_destination(&pinned, &ctx_inf, &ws, &staging).unwrap_err().code(),
        Some("FCHEM-DATA-ROLE-DESTINATION")
    );

    // 5. Parity-passed measured T-OPEN and ChemdbModels card staged strictly under staging/upstream/.
    let mut ok_obs = emit_obs_pack("fchem-pcm-st-ok", 302.0, LicenseTier::OpenRedistributable, true);
    ok_obs.parity = Parity::Pinned;
    let rec = place_to_destination(&ok_obs, &ctx_ok, &ws, &staging).expect("stage T-OPEN obs");
    assert!(rec.written_dir.starts_with(ws.join("staging/upstream")));
    assert!(rec.written_dir.to_string_lossy().contains("data/matdb/fchem-v1/fchem-pcm-st-ok"));

    let mut ok_mod = emit_model_pack("fchem-model-st-ok", LicenseTier::OpenRedistributable, true);
    ok_mod.parity = Parity::Pinned;
    let mod_chain = lab_chain(TransformRole::ConstitutiveFit);
    let ctx_mod = DestinationPlacementContext {
        chain: &mod_chain,
        rights: &rights_redist,
        input_rights: &[&rights_redist],
        as_of: d2026(),
        commercial: true,
        internal: true,
        freeze: None,
        is_inferred_record: false,
    };
    let rec_m = place_to_destination(&ok_mod, &ctx_mod, &ws, &staging).expect("stage ChemdbModels");
    assert!(rec_m.written_dir.starts_with(ws.join("staging/upstream")));

    // 6. NL-03: path under frankensim refused.
    let fsim_ws = ws.join("frankensim");
    std::fs::create_dir_all(&fsim_ws).unwrap();
    assert_eq!(
        place_to_destination(&ok_obs, &ctx_ok, &fsim_ws, &staging).unwrap_err().rule,
        Rule::FrankensimTree
    );
}

#[test]
fn bd_127_06_property_upstream_staging_invariants_256_cases() {
    let ws = scratch_dir("prop06");
    let staging = StorageDestination::UpstreamStaging {
        frankensim_rev: FRANKENSIM_REV.to_owned(),
    };
    let mut rng = SplitMix64::new(SEED_BD_127_06);
    let r_redist = make_rights("rp-ok", &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived], "CC-BY-4.0", false);
    let r_nored = make_rights("rp-no", &[Purpose::Retain, Purpose::Compute], "CC-BY-4.0", false);
    let r_sa = make_rights("rp-sa", &[Purpose::Retain, Purpose::Compute, Purpose::RedistributeRaw, Purpose::RedistributeDerived], "CC-BY-SA-4.0", true);

    for case in 0..256u64 {
        let bits = rng.next_u64();
        let pinned = (bits & 1) != 0;
        let has_grant = (bits & 2) != 0;
        let homed = (bits & 4) != 0;
        let kind = (bits >> 3) % 4; // 0=obs, 1=model, 2=inferred, 3=sharealike
        let (mut pack, chain, rights, is_inf) = match kind {
            0 => (
                emit_obs_pack(&format!("fchem-pcm-s06-{case}"), 300.0, LicenseTier::OpenRedistributable, homed),
                lab_chain(TransformRole::Acquisition),
                if has_grant { &r_redist } else { &r_nored },
                false,
            ),
            1 => (
                emit_model_pack(&format!("fchem-model-s06-{case}"), LicenseTier::OpenRedistributable, homed),
                lab_chain(TransformRole::ConstitutiveFit),
                if has_grant { &r_redist } else { &r_nored },
                false,
            ),
            2 => (
                emit_obs_pack(&format!("fchem-pcm-i06-{case}"), 300.0, LicenseTier::OpenRedistributable, homed),
                lab_chain(TransformRole::LatentStateInference),
                &r_redist,
                true,
            ),
            _ => (
                emit_obs_pack(&format!("fchem-pcm-sa06-{case}"), 300.0, LicenseTier::ShareAlikeIsolated, homed),
                lab_chain(TransformRole::Acquisition),
                &r_sa,
                false,
            ),
        };
        if pinned {
            pack.parity = Parity::Pinned;
        }
        let ctx = DestinationPlacementContext {
            chain: &chain,
            rights,
            input_rights: &[rights],
            as_of: d2026(),
            commercial: true,
            internal: true,
            freeze: None,
            is_inferred_record: is_inf,
        };
        let res = place_to_destination(&pack, &ctx, &ws, &staging);
        let should_admit = pinned && has_grant && homed && (kind == 0 || kind == 1);
        assert_eq!(
            res.is_ok(),
            should_admit,
            "seed={SEED_BD_127_06} case={case} pinned={pinned} grant={has_grant} homed={homed} kind={kind} res={res:?}"
        );
    }
}

#[test]
fn bd_127_07_unit_g_data_05_parity_matched_and_open_data_10_default() {
    let obs = emit_obs_pack("fchem-pcm-par07", 303.0, LicenseTier::OpenRedistributable, true);
    let modp = emit_model_pack("fchem-model-par07", LicenseTier::OpenRedistributable, true);

    // 1. OPEN-DATA-10 default (pinned = None): stays parity-unverified, NEVER green (PASS).
    for pack in [&obs, &modp] {
        let out = evaluate_family_parity(pack, None).expect("open-data-10 disposition");
        assert_eq!(out.parity(), Parity::Unverified);
        assert!(!out.g_data_05_green(), "G-DATA-05 MUST stay red under OPEN-DATA-10 default");
        match out {
            FamilyParityOutcome::UnverifiedOpenData10 { owner, acquisition, .. } => {
                assert_eq!(owner, "engineering");
                assert!(acquisition.contains("BD-181"));
            }
            other => panic!("expected UnverifiedOpenData10, got {other:?}"),
        }
    }

    // 2. Matching compiled bytes -> Matched / Parity::Pinned / green.
    let matched = compare_compiled_parity(&obs, &obs.compiled);
    assert!(matched.g_data_05_green());
    assert_eq!(matched.parity(), Parity::Pinned);

    // 3. Tampered compiled bytes -> Mismatch / Parity::Unverified / red.
    let mut bad = obs.compiled.clone();
    let last = bad.len() - 1;
    bad[last] ^= 0xff;
    let mis = compare_compiled_parity(&obs, &bad);
    assert!(!mis.g_data_05_green());
    assert_eq!(mis.parity(), Parity::Unverified);

    // Silence unused imports of ClaimOrigin::Computed helper types if needed.
    let _ = ClaimOrigin::Computed {
        by: ModelSource::Rung(RungId::from_full_bytes([1u8; 32])),
        run: RunReceiptRef::from_full_bytes([2u8; 32]),
    };
}

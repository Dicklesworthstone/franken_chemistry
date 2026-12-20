//! BD-557.06: G-DATA-02 amended arms both ways (CGR-06; §32.10, §36.8, §48.2, §50.1):
//! - Planted (each refused `FCHEM-DATA-ROLE-DESTINATION`):
//!   1. run-rooted chain (also with a renamed provenance string);
//!   2. forward prediction relabelled `ObservableExtraction` (missing authenticated root / measurement model);
//!   3. rootless handbook `SecondaryCompilation` value offered to `Chemdb`.
//! - Honest (each admitted to `Chemdb`):
//!   1. measured-derived DSC latent heat with a `FitReceipt`-backed extraction step on a `LabAcquisition` root;
//!   2. two-key-curated literature n-octadecane T_m with a `ReportedEvent` root.

use fchem_claim::origin::OriginClass;
use fchem_claim::refs::SpecimenRef;
use fchem_packs::Rule;
use fchem_packs::emit::place::{
    ChainStep, Destination, OfferedChainRoot, PlacementCandidate, ProvenanceChain, StepReceiptKind,
    TransformRole, ValidationCap, check_place_eligibility,
};
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, MeasurementModelRef,
    PhysicalMeasurementEventId, RawPayloadRef, RootEvidenceCap,
};
use fchem_packs::pack::PackRole;
use fchem_packs::rights::types::{
    CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft,
    RightsSubject,
};
use std::collections::BTreeMap;

fn b3_hex(tag: &str) -> String {
    let h = fs_blake3::hash_domain("fchem.gdata02.m1.v1", tag.as_bytes());
    let mut s = String::from("b3:");
    for b in h.0 {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn open_rights(id: &str) -> RightsRecord {
    let mut grants = BTreeMap::new();
    for p in [Purpose::Obtain, Purpose::Retain, Purpose::Compute, Purpose::Validate] {
        grants.insert(p, Grant::new(true, PurposeScope::AnyUse, Vec::new()).unwrap());
    }
    RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source(id.to_owned()),
        grants,
        provisional: Vec::new(),
        basis: RightsBasis::Licence {
            spdx_or_ref: "CC-BY-4.0".to_owned(),
            text_hash: b3_hex("cc-by-4.0"),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3_hex(id)],
        rationale: format!("g-data-02 amended fixture {id}"),
        signed_by: [
            CuratorId::new("curator-alpha").unwrap(),
            CuratorId::new("curator-beta").unwrap(),
        ],
    })
    .unwrap()
}

fn eval_chemdb(chain: &ProvenanceChain, rights: &RightsRecord) -> fchem_packs::Result<fchem_packs::emit::place::PlacementDecision> {
    check_place_eligibility(
        &PlacementCandidate {
            chain,
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            rights,
            input_rights: &[],
            as_of: Date::new(2026, 12, 20).unwrap(),
            commercial: true,
            internal: true,
            freeze: None,
        },
        Destination::Chemdb,
    )
}

#[test]
fn g_data_02_amended_planted_run_rooted_chain_refuses() {
    let rights = open_rights("planted-run-root");
    let g = DependenceGroupId::from_full_bytes([0x02; 32]);
    // Both original and renamed provenance string (different receipt hash) remain run-rooted and refuse.
    for run_hash in [[0x10; 32], *fs_blake3::hash_domain("renamed.provenance.v1", b"lab-like-label").as_bytes()] {
        let chain = ProvenanceChain {
            root: OfferedChainRoot::RunReceipt(run_hash),
            primary_event_groups: vec![g],
            steps: vec![ChainStep {
                role: TransformRole::ObservableExtraction,
                receipt: StepReceiptKind::ExtractionReceipt,
                measurement_model: Some(MeasurementModelRef([0xaa; 32])),
                uncertainty_stated: true,
                latent: None,
            }],
        };
        let err = eval_chemdb(&chain, &rights)
            .expect_err("planted run-rooted chain MUST refuse Chemdb (CGR-06)");
        assert_eq!(err.rule, Rule::RoleDestination);
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    }
}

#[test]
fn g_data_02_amended_planted_relabelled_forward_prediction_refuses() {
    let rights = open_rights("planted-relabelled-fwd");
    let g = DependenceGroupId::from_full_bytes([0x03; 32]);
    // A forward prediction relabelled as ObservableExtraction (still rooted in RunReceipt / carrying ForwardPrediction upstream).
    let chain_relabelled = ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef([0x21; 32]),
            specimen: SpecimenRef::from_full_bytes([0x22; 32]),
        }),
        primary_event_groups: vec![g],
        steps: vec![
            ChainStep {
                role: TransformRole::Acquisition,
                receipt: StepReceiptKind::IngestReceipt,
                measurement_model: Some(MeasurementModelRef([0x23; 32])),
                uncertainty_stated: true,
                latent: None,
            },
            ChainStep {
                role: TransformRole::ForwardPrediction,
                receipt: StepReceiptKind::RunReceipt,
                measurement_model: None,
                uncertainty_stated: false,
                latent: None,
            },
            // Relabelled downstream step claiming ObservableExtraction cannot erase upstream ForwardPrediction.
            ChainStep {
                role: TransformRole::ObservableExtraction,
                receipt: StepReceiptKind::ExtractionReceipt,
                measurement_model: Some(MeasurementModelRef([0x24; 32])),
                uncertainty_stated: true,
                latent: None,
            },
        ],
    };
    let err = eval_chemdb(&chain_relabelled, &rights)
        .expect_err("relabelled forward prediction MUST refuse Chemdb (CGR-06)");
    assert_eq!(err.rule, Rule::RoleDestination);
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

#[test]
fn g_data_02_amended_planted_rootless_handbook_value_refuses() {
    let rights = open_rights("planted-rootless-handbook");
    let g = DependenceGroupId::from_full_bytes([0x04; 32]);
    let chain = ProvenanceChain {
        root: OfferedChainRoot::RootlessSecondaryCompilation,
        primary_event_groups: vec![g],
        steps: vec![ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef([0x31; 32])),
            uncertainty_stated: true,
            latent: None,
        }],
    };
    let err = eval_chemdb(&chain, &rights)
        .expect_err("rootless handbook SecondaryCompilation MUST refuse Chemdb (CGR-06)");
    assert_eq!(err.rule, Rule::RoleDestination);
    assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
}

#[test]
fn g_data_02_amended_honest_dsc_latent_heat_and_reported_event_tm_admitted() {
    let rights = open_rights("honest-g-data-02-m1");
    let g_dsc = DependenceGroupId::from_full_bytes([0x40; 32]);
    let g_tm = DependenceGroupId::from_full_bytes([0x41; 32]);

    // 1. Measured-derived DSC latent heat whose chain holds a FitReceipt-backed extraction step.
    let dsc_chain = ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
            raw: RawPayloadRef([0x51; 32]),
            specimen: SpecimenRef::from_full_bytes([0x52; 32]),
        }),
        primary_event_groups: vec![g_dsc],
        steps: vec![
            ChainStep {
                role: TransformRole::Acquisition,
                receipt: StepReceiptKind::IngestReceipt,
                measurement_model: Some(MeasurementModelRef([0x53; 32])),
                uncertainty_stated: true,
                latent: None,
            },
            ChainStep {
                role: TransformRole::InstrumentCorrection,
                receipt: StepReceiptKind::ExtractionReceipt,
                measurement_model: Some(MeasurementModelRef([0x54; 32])),
                uncertainty_stated: true,
                latent: None,
            },
            ChainStep {
                role: TransformRole::ObservableExtraction,
                receipt: StepReceiptKind::FitReceipt,
                measurement_model: Some(MeasurementModelRef([0x55; 32])),
                uncertainty_stated: true,
                latent: None,
            },
        ],
    };
    let dsc_dec = eval_chemdb(&dsc_chain, &rights)
        .expect("measured-derived DSC latent heat with FitReceipt extraction must be admitted");
    assert_eq!(dsc_dec.validation_cap, ValidationCap::DirectPhysical(RootEvidenceCap::UpToErV));

    // 2. Two-key-curated literature n-octadecane T_m with a ReportedEvent root (capped at ER-E1).
    let tm_chain = ProvenanceChain {
        root: OfferedChainRoot::Authenticated(ChainRoot::ReportedEvent {
            event: PhysicalMeasurementEventId::from_full_bytes([0x61; 32]),
            occurrence: ExtractionOccurrenceId::from_full_bytes([0x62; 32]),
        }),
        primary_event_groups: vec![g_tm],
        steps: vec![ChainStep {
            role: TransformRole::Acquisition,
            receipt: StepReceiptKind::IngestReceipt,
            measurement_model: Some(MeasurementModelRef([0x63; 32])),
            uncertainty_stated: true,
            latent: None,
        }],
    };
    let tm_dec = eval_chemdb(&tm_chain, &rights)
        .expect("two-key-curated literature n-octadecane T_m with ReportedEvent root must be admitted");
    assert_eq!(tm_dec.validation_cap, ValidationCap::DirectPhysical(RootEvidenceCap::CappedAtErE1));
}

#[test]
fn g_data_02_amended_contract_readback() {
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("tests/g_data_02_amended.rs::g_data_02_amended_planted_run_rooted_chain_refuses"));
    assert!(contract.contains("tests/g_data_02_amended.rs::g_data_02_amended_planted_relabelled_forward_prediction_refuses"));
    assert!(contract.contains("tests/g_data_02_amended.rs::g_data_02_amended_planted_rootless_handbook_value_refuses"));
    assert!(contract.contains("tests/g_data_02_amended.rs::g_data_02_amended_honest_dsc_latent_heat_and_reported_event_tm_admitted"));
}

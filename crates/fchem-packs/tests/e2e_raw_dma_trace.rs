//! BD-557.07: E2e raw-DMA trace (`G-DATA-97`) running every step through `place` on a bead-owned
//! fixture: raw DMA `Acquisition` -> `InstrumentCorrection` -> `ObservableExtraction` (E') ->
//! `ConstitutiveFit` (Prony card -> `data/chemdb/models/`) -> `ForwardPrediction` (new T ->
//! `ledger/computed`), plus `LatentStateInference` (nu_e -> `data/inferred/`). Emits deterministic
//! §56.0 JSON-lines (`bead = "BD-557.07"`, `journey = null`, `stage = "raw-dma-trace"`, step role
//! and destination) and verifies two-run reproducibility.

use fchem_claim::origin::OriginClass;
use fchem_claim::refs::SpecimenRef;
use fchem_packs::emit::place::{
    ChainStep, Destination, LatentInferenceSpec, OfferedChainRoot, PlacementCandidate,
    ProvenanceChain, StepReceiptKind, TransformRole, ValidationCap, check_place_eligibility,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, MeasurementModelRef, RawPayloadRef};
use fchem_packs::pack::{PackRole, Sidecar, SidecarRole};
use fchem_packs::rights::types::{
    CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft,
    RightsSubject,
};
use std::collections::BTreeMap;

fn b3_hex(bytes: &[u8]) -> String {
    let h = fs_blake3::hash_domain("fchem.bd55707.dma.v1", bytes);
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
        subject: RightsSubject::Source("raw-dma-fixture-pu-01".to_owned()),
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
        evidence: vec![b3_hex(b"raw-dma-fixture")],
        rationale: "bd-557.07 bead-owned raw-DMA trace fixture".to_owned(),
        signed_by: [
            CuratorId::new("curator-alpha").unwrap(),
            CuratorId::new("curator-beta").unwrap(),
        ],
    })
    .unwrap()
}

fn run_raw_dma_trace() -> Vec<String> {
    let rights = open_rights();
    let d = Date::new(2026, 12, 20).unwrap();
    let raw_dma = b"fchem.raw-dma.v1\nfreq_hz=1.0;temp_k=298.15;force_n=12.4;disp_um=45.0;geom_mm=10x5x2\n";
    let raw_hash = *fs_blake3::hash_domain("fchem.raw-payload.v1", raw_dma).as_bytes();
    let g_dma = DependenceGroupId::from_full_bytes([0x97; 32]);
    let root = OfferedChainRoot::Authenticated(ChainRoot::LabAcquisition {
        raw: RawPayloadRef(raw_hash),
        specimen: SpecimenRef::from_full_bytes([0x97; 32]),
    });

    let acq = ChainStep {
        role: TransformRole::Acquisition,
        receipt: StepReceiptKind::IngestReceipt,
        measurement_model: Some(MeasurementModelRef([0x01; 32])),
        uncertainty_stated: true,
        latent: None,
    };
    let corr = ChainStep {
        role: TransformRole::InstrumentCorrection,
        receipt: StepReceiptKind::ExtractionReceipt,
        measurement_model: Some(MeasurementModelRef([0x02; 32])),
        uncertainty_stated: true,
        latent: None,
    };
    let extr = ChainStep {
        role: TransformRole::ObservableExtraction,
        receipt: StepReceiptKind::ExtractionReceipt,
        measurement_model: Some(MeasurementModelRef([0x03; 32])),
        uncertainty_stated: true,
        latent: None,
    };
    let fit = ChainStep {
        role: TransformRole::ConstitutiveFit,
        receipt: StepReceiptKind::FitReceipt,
        measurement_model: Some(MeasurementModelRef([0x04; 32])),
        uncertainty_stated: true,
        latent: None,
    };
    let fwd = ChainStep {
        role: TransformRole::ForwardPrediction,
        receipt: StepReceiptKind::RunReceipt,
        measurement_model: None,
        uncertainty_stated: false,
        latent: None,
    };
    let latent = ChainStep {
        role: TransformRole::LatentStateInference,
        receipt: StepReceiptKind::RunReceipt,
        measurement_model: Some(MeasurementModelRef([0x05; 32])),
        uncertainty_stated: true,
        latent: Some(LatentInferenceSpec {
            equation: "E_prime = 3 * nu_e * R * T".to_owned(),
            input_digests: vec![raw_hash],
            group: g_dma,
        }),
    };

    let sidecar_fwd = Sidecar {
        origin: OriginClass::Computed,
        role: SidecarRole::ComputedTransient,
        wire_version: 1,
        consumer: "j-a-viscoelastic-screen".to_owned(),
        input_selection: format!("run:{}", b3_hex(b"dma-fwd-run-1")),
    }
    .encode();

    struct TraceStep<'a> {
        name: &'a str,
        role: TransformRole,
        steps: Vec<ChainStep>,
        origin: OriginClass,
        pack_role: PackRole,
        sidecar: Option<&'a str>,
        dest: Destination,
        expected_cap: Option<ValidationCap>,
    }

    let plan = vec![
        TraceStep {
            name: "step-1-raw-dma-acquisition",
            role: TransformRole::Acquisition,
            steps: vec![acq.clone()],
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            dest: Destination::Chemdb,
            expected_cap: None,
        },
        TraceStep {
            name: "step-2-instrument-correction",
            role: TransformRole::InstrumentCorrection,
            steps: vec![acq.clone(), corr.clone()],
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            dest: Destination::Chemdb,
            expected_cap: None,
        },
        TraceStep {
            name: "step-3-modulus-extraction",
            role: TransformRole::ObservableExtraction,
            steps: vec![acq.clone(), corr.clone(), extr.clone()],
            origin: OriginClass::Measured,
            pack_role: PackRole::Observation,
            sidecar: None,
            dest: Destination::Chemdb,
            expected_cap: None,
        },
        TraceStep {
            name: "step-4-prony-constitutive-fit",
            role: TransformRole::ConstitutiveFit,
            steps: vec![acq.clone(), corr.clone(), extr.clone(), fit.clone()],
            origin: OriginClass::Calibrated,
            pack_role: PackRole::CalibratedModel,
            sidecar: None,
            dest: Destination::ChemdbModels,
            expected_cap: Some(ValidationCap::CalibratedModelOnly),
        },
        TraceStep {
            name: "step-5-new-temp-forward-prediction",
            role: TransformRole::ForwardPrediction,
            steps: vec![acq.clone(), corr.clone(), extr.clone(), fit, fwd],
            origin: OriginClass::Computed,
            pack_role: PackRole::Observation,
            sidecar: Some(&sidecar_fwd),
            dest: Destination::LedgerComputed,
            expected_cap: Some(ValidationCap::ComputedOnly),
        },
        TraceStep {
            name: "step-6-nu-e-latent-state-inference",
            role: TransformRole::LatentStateInference,
            steps: vec![acq, corr, extr, latent],
            origin: OriginClass::Computed,
            pack_role: PackRole::LatentState,
            sidecar: None,
            dest: Destination::Inferred,
            expected_cap: Some(ValidationCap::IndirectUnderModel),
        },
    ];

    let fixture_digest = b3_hex(raw_dma);
    let mut log_lines = Vec::with_capacity(plan.len());
    for item in plan {
        let chain = ProvenanceChain {
            root: root.clone(),
            primary_event_groups: vec![g_dma],
            steps: item.steps,
        };
        let dec = check_place_eligibility(
            &PlacementCandidate {
                chain: &chain,
                origin: item.origin,
                pack_role: item.pack_role,
                sidecar: item.sidecar,
                rights: &rights,
                input_rights: &[],
                as_of: d,
                commercial: true,
                internal: true,
                freeze: None,
            },
            item.dest,
        )
        .unwrap_or_else(|e| panic!("step {} ({}) failed: {e}", item.name, item.role.as_str()));
        if let Some(cap) = item.expected_cap {
            assert_eq!(dec.validation_cap, cap, "step {}", item.name);
        }
        let line = format!(
            "{{\"bead\":\"BD-557.07\",\"journey\":null,\"stage\":\"raw-dma-trace\",\"crate\":\"fchem-packs\",\"inputs\":{{\"raw_dma\":\"{fixture_digest}\"}},\"outcome\":\"pass\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"step\":\"{}\",\"role\":\"{}\",\"destination\":\"{}\",\"partition\":\"{}\"}}",
            item.name,
            item.role.as_str(),
            dec.destination.as_str(),
            dec.partition_path,
        );
        log_lines.push(line);
    }
    log_lines
}

#[test]
fn bd_557_07_e2e_raw_dma_trace_all_six_steps_and_deterministic_rerun() {
    let run1 = run_raw_dma_trace();
    let run2 = run_raw_dma_trace();
    assert_eq!(run1.len(), 6);
    assert_eq!(run1, run2, "two raw-DMA trace runs must produce identical deterministic lines");
    assert!(run1[2].contains("\"role\":\"observable-extraction\"") && run1[2].contains("\"destination\":\"Chemdb\""));
    assert!(run1[3].contains("\"role\":\"constitutive-fit\"") && run1[3].contains("\"destination\":\"ChemdbModels\""));
    assert!(run1[4].contains("\"role\":\"forward-prediction\"") && run1[4].contains("\"destination\":\"LedgerComputed\""));
    assert!(run1[5].contains("\"role\":\"latent-state-inference\"") && run1[5].contains("\"destination\":\"Inferred\""));
}

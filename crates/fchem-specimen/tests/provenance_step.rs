//! BD-557.01 tests for §36.8 `ProvenanceStep`, `StepInput`, `StepReceipt`, six `TransformRole`s,
//! the §36.8 role table (incl. ED-10 no-silent-scoring guard), the origin map (incl. `by` producers and
//! source-reported vs plan-workflow `LatentStateInference`), and 256-case seeded serialization round-trip.

mod support;

use std::time::Instant;

use fchem_elements::codec::Id;
use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    CalibrationRegime, ComponentKind, IndependenceGroupId, LabId, MeasurementModel, MethodId,
    ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent, UncertaintySourceId,
};
use fchem_specimen::provenance::{
    AnalyticalRecordId, AssumptionId, CardRefId, EvidenceEligibility, MappedClaimOrigin,
    MeasurementModelRef, OriginBy, OriginContext, ProvenanceStep, ProvenanceStepId,
    RoleDestination, StepInput, StepReceipt, StepReceiptKind, TransformRole, measurement_model_ref,
};
use fchem_specimen::{
    Censoring, ChainRoot, ObservationDraft, ObservationRef, OfferedRoot, RefusalCode,
};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;
use support::make::random_measured;
use support::{Rng, case_seed, master_seed};

const DEFAULT_PROV_SEED: u64 = 0xBD55_7001_2026_1219;
const PROPERTY_CASE_COUNT: u64 = 256;

fn sample_obs(seed: u64) -> ObservationRef {
    let mut rng = Rng::new(seed);
    let specimen = random_measured(&mut rng);
    ObservationRef::new(
        &specimen,
        ObservationDraft {
            matdb: ObservationId(ContentHash(rng.bytes32())),
            raw_artefact: ContentHash(rng.bytes32()),
            method: "dma-sweep".to_owned(),
            method_revision: "ASTM D7028-07".to_owned(),
            instrument: "dma-q800".to_owned(),
            calibration: ContentHash(rng.bytes32()),
            condition_trace: ContentHash(rng.bytes32()),
            censoring: Censoring::Uncensored,
            rights: Some(Id::from_full_bytes(rng.bytes32())),
            event: Some(Id::from_full_bytes(rng.bytes32())),
            root: OfferedRoot::Chain(ChainRoot::LabAcquisition(ContentHash(rng.bytes32()))),
        },
    )
    .expect("honest obs")
}

fn sample_model_ref() -> MeasurementModelRef {
    let m = MethodId::new("dma::ASTM_D7028-07").expect("method");
    let lab = LabId::new("lab-1").expect("lab");
    let model = MeasurementModel::new(
        EstimandId::from_full_bytes(fs_blake3::hash_bytes(b"E_prime").0),
        m.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-1").expect("ig"),
        vec![
            UncertaintyComponent::new(
                ComponentKind::Repeatability,
                SigmaSource::DirectStdDev {
                    sigma: 0.5,
                    unit: "MPa".to_owned(),
                    source_text: "dma repeatability".to_owned(),
                },
                Some(10.0),
                UncertaintySourceId::new("src.dma.rep").expect("src"),
                TransferCondition::SameScopeOnly {
                    source_text: "same lab".to_owned(),
                },
            )
            .expect("comp"),
        ],
        ReferenceScope::SameLab {
            lab,
            instrument: "dma-q800".to_owned(),
            method: m,
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "controlled".to_owned(),
        },
    )
    .expect("model");
    measurement_model_ref(&model)
}

#[test]
fn bd_557_01_each_of_six_transform_roles_matches_section_36_8_role_table_and_origin_map() {
    let obs = sample_obs(1);
    let mref = sample_model_ref();
    let rec = AnalyticalRecordId::from_full_bytes(fs_blake3::hash_bytes(b"raw-dma-01").0);
    let card = CardRefId::from_full_bytes(fs_blake3::hash_bytes(b"prony-card-01").0);
    let assump = AssumptionId::from_full_bytes(fs_blake3::hash_bytes(b"baseline-linear").0);

    // 1. Acquisition
    let s_acq = ProvenanceStep::new(
        TransformRole::Acquisition,
        vec![StepInput::AnalyticalRecord(rec)],
        None,
        StepReceipt::IngestReceipt(fs_blake3::hash_bytes(b"ingest-1")),
        vec![],
        fs_blake3::hash_bytes(b"out-acq"),
    )
    .expect("Acquisition");
    let e_acq = s_acq.role_table_entry();
    assert_eq!(e_acq.expected_receipt_kind, StepReceiptKind::IngestReceipt);
    assert_eq!(s_acq.receipt.kind(), e_acq.expected_receipt_kind);
    assert_eq!(e_acq.may_serve_as_physical_evidence, EvidenceEligibility::PhysicalEvidence);
    assert_eq!(e_acq.destination, RoleDestination::EvidenceOrChemdbByRights);
    assert!(!e_acq.ed10_no_silent_scoring);
    let o_acq = s_acq.origin_mapping(OriginContext::PlanWorkflow);
    assert_eq!(o_acq.origin, MappedClaimOrigin::Measured);
    assert_eq!(o_acq.by, OriginBy::PhysicalRoot);

    // 2. InstrumentCorrection
    let s_corr = ProvenanceStep::new(
        TransformRole::InstrumentCorrection,
        vec![StepInput::EarlierStep(s_acq.id)],
        Some(mref),
        StepReceipt::ExtractionReceipt(fs_blake3::hash_bytes(b"corr-1")),
        vec![assump],
        fs_blake3::hash_bytes(b"out-corr"),
    )
    .expect("InstrumentCorrection");
    let e_corr = s_corr.role_table_entry();
    assert_eq!(e_corr.expected_receipt_kind, StepReceiptKind::ExtractionReceipt);
    assert_eq!(e_corr.may_serve_as_physical_evidence, EvidenceEligibility::PhysicalEvidenceWithCorrection);
    assert_eq!(e_corr.destination, RoleDestination::EvidenceOrChemdbByRights);
    assert_eq!(s_corr.origin_mapping(OriginContext::PlanWorkflow).origin, MappedClaimOrigin::Measured);

    // 3. ObservableExtraction (requires MeasurementModelRef!)
    let missing_model = ProvenanceStep::new(
        TransformRole::ObservableExtraction,
        vec![StepInput::EarlierStep(s_corr.id)],
        None,
        StepReceipt::ExtractionReceipt(fs_blake3::hash_bytes(b"ext-bad")),
        vec![assump],
        fs_blake3::hash_bytes(b"out-ext-bad"),
    )
    .expect_err("ObservableExtraction without MeasurementModelRef must refuse");
    assert_eq!(missing_model.code(), Some(RefusalCode::MissingAxis));

    let s_ext = ProvenanceStep::new(
        TransformRole::ObservableExtraction,
        vec![StepInput::EarlierStep(s_corr.id)],
        Some(mref),
        StepReceipt::ExtractionReceipt(fs_blake3::hash_bytes(b"ext-1")),
        vec![assump],
        fs_blake3::hash_bytes(b"out-ext"),
    )
    .expect("ObservableExtraction");
    let e_ext = s_ext.role_table_entry();
    assert_eq!(e_ext.expected_receipt_kind, StepReceiptKind::ExtractionReceipt);
    assert_eq!(
        e_ext.may_serve_as_physical_evidence,
        EvidenceEligibility::PhysicalEvidenceWithinMeasurementModel
    );
    assert_eq!(e_ext.destination, RoleDestination::DataChemdb);
    let o_ext = s_ext.origin_mapping(OriginContext::PlanWorkflow);
    assert_eq!(o_ext.origin, MappedClaimOrigin::Measured);
    assert!(o_ext.requires_measurement_model);

    // 4. ConstitutiveFit -> Calibrated, by = ModelSource::Fitter, ED-10 no-silent-scoring = true
    let s_fit = ProvenanceStep::new(
        TransformRole::ConstitutiveFit,
        vec![StepInput::Observation(Box::new(obs.clone()))],
        Some(mref),
        StepReceipt::FitReceipt(fs_blake3::hash_bytes(b"fit-1")),
        vec![assump],
        fs_blake3::hash_bytes(b"out-fit"),
    )
    .expect("ConstitutiveFit");
    let e_fit = s_fit.role_table_entry();
    assert_eq!(e_fit.expected_receipt_kind, StepReceiptKind::FitReceipt);
    assert_eq!(e_fit.may_serve_as_physical_evidence, EvidenceEligibility::NeverPhysicalEvidence);
    assert_eq!(e_fit.destination, RoleDestination::DataChemdbModels);
    assert!(e_fit.ed10_no_silent_scoring, "ConstitutiveFit must carry ED-10 no-silent-scoring guard");
    let o_fit = s_fit.origin_mapping(OriginContext::PlanWorkflow);
    assert_eq!(o_fit.origin, MappedClaimOrigin::Calibrated);
    assert_eq!(o_fit.by, OriginBy::ModelSourceFitter);

    // 5. LatentStateInference -> data/inferred/ (never data/chemdb), ED-10 = true;
    //    source-reported keeps Measured + role=latent-state; plan's own workflow is Computed + FrozenSection36Workflow.
    let s_lat = ProvenanceStep::new(
        TransformRole::LatentStateInference,
        vec![StepInput::Observation(Box::new(obs))],
        Some(mref),
        StepReceipt::RunReceipt(fs_blake3::hash_bytes(b"lat-1")),
        vec![assump],
        fs_blake3::hash_bytes(b"out-lat"),
    )
    .expect("LatentStateInference");
    let e_lat = s_lat.role_table_entry();
    assert_eq!(e_lat.expected_receipt_kind, StepReceiptKind::RunReceipt);
    assert_eq!(e_lat.may_serve_as_physical_evidence, EvidenceEligibility::IndirectUnderModelOnly);
    assert_eq!(e_lat.destination, RoleDestination::DataInferredRoleBound);
    assert!(e_lat.ed10_no_silent_scoring, "LatentStateInference must carry ED-10 no-silent-scoring guard");

    let o_lat_reported = s_lat.origin_mapping(OriginContext::SourceReportedInference);
    assert_eq!(o_lat_reported.origin, MappedClaimOrigin::Measured);
    assert_eq!(o_lat_reported.by, OriginBy::SourceReportedEvent);
    assert_eq!(o_lat_reported.seal_role_binding, Some("latent-state"));

    let o_lat_plan = s_lat.origin_mapping(OriginContext::PlanWorkflow);
    assert_eq!(o_lat_plan.origin, MappedClaimOrigin::Computed);
    assert_eq!(o_lat_plan.by, OriginBy::FrozenSection36Workflow);
    assert_eq!(o_lat_plan.seal_role_binding, Some("latent-state"));

    // 6. ForwardPrediction -> Computed, ledger/computed only; by = ModelSource::FittedCard when evaluating a card, or Rung.
    let s_fwd = ProvenanceStep::new(
        TransformRole::ForwardPrediction,
        vec![StepInput::Card(card)],
        None,
        StepReceipt::RunReceipt(fs_blake3::hash_bytes(b"fwd-1")),
        vec![],
        fs_blake3::hash_bytes(b"out-fwd"),
    )
    .expect("ForwardPrediction");
    let e_fwd = s_fwd.role_table_entry();
    assert_eq!(e_fwd.expected_receipt_kind, StepReceiptKind::RunReceipt);
    assert_eq!(e_fwd.may_serve_as_physical_evidence, EvidenceEligibility::NeverEvidence);
    assert_eq!(e_fwd.destination, RoleDestination::LedgerComputedOnly);
    let o_fwd_card = s_fwd.origin_mapping(OriginContext::EvaluatedFittedCard);
    assert_eq!(o_fwd_card.origin, MappedClaimOrigin::Computed);
    assert_eq!(o_fwd_card.by, OriginBy::ModelSourceFittedCard);
    let o_fwd_rung = s_fwd.origin_mapping(OriginContext::RungRun);
    assert_eq!(o_fwd_rung.origin, MappedClaimOrigin::Computed);
    assert_eq!(o_fwd_rung.by, OriginBy::Rung);
}

#[test]
fn bd_557_01_property_provenance_step_roundtrip_preserves_output_hash_and_id() {
    let t0 = Instant::now();
    let seed = master_seed(DEFAULT_PROV_SEED);
    let mref = sample_model_ref();

    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed, case_idx);
        let mut rng = Rng::new(cseed);

        let role = TransformRole::ALL[rng.below(6) as usize];
        let n_inputs = (rng.below(4) as usize) + 1;
        let mut inputs = Vec::with_capacity(n_inputs);
        for k in 0..n_inputs {
            let inp = match rng.below(4) {
                0 => StepInput::Observation(Box::new(sample_obs(cseed.wrapping_add(k as u64 + 1)))),
                1 => StepInput::AnalyticalRecord(AnalyticalRecordId::from_full_bytes(rng.bytes32())),
                2 => StepInput::Card(CardRefId::from_full_bytes(rng.bytes32())),
                _ => StepInput::EarlierStep(ProvenanceStepId::from_full_bytes(rng.bytes32())),
            };
            inputs.push(inp);
        }

        let model = if role == TransformRole::ObservableExtraction || rng.below(2) == 1 {
            Some(mref)
        } else {
            None
        };
        let rhash = ContentHash(rng.bytes32());
        let receipt = match rng.below(4) {
            0 => StepReceipt::FitReceipt(rhash),
            1 => StepReceipt::ExtractionReceipt(rhash),
            2 => StepReceipt::RunReceipt(rhash),
            _ => StepReceipt::IngestReceipt(rhash),
        };
        let n_assump = rng.below(4) as usize;
        let assumptions: Vec<AssumptionId> = (0..n_assump)
            .map(|_| AssumptionId::from_full_bytes(rng.bytes32()))
            .collect();
        let output = ContentHash(rng.bytes32());

        let step = ProvenanceStep::new(role, inputs, model, receipt, assumptions, output)
            .expect("valid seeded ProvenanceStep");
        let bytes = step.canonical_encode();
        let decoded = ProvenanceStep::canonical_decode(&bytes).unwrap_or_else(|e| {
            panic!("seed={seed} case={case_idx} cseed={cseed} step={step:?} decode failed: {e}")
        });

        assert_eq!(
            decoded.output, step.output,
            "seed={seed} case={case_idx} step={step:?}: output hash drifted across round-trip"
        );
        assert_eq!(
            decoded.id, step.id,
            "seed={seed} case={case_idx} step={step:?}: canonical id drifted across round-trip"
        );
        assert_eq!(
            decoded, step,
            "seed={seed} case={case_idx} step={step:?}: step drifted across round-trip"
        );
        assert_eq!(
            decoded.canonical_encode(),
            bytes,
            "seed={seed} case={case_idx}: re-encoded bytes not identical"
        );
    }

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let line = format!(
        "{{\"ts\":\"2026-12-20T02:15:00Z\",\"run\":\"bd-557-01-provenance\",\
         \"bead\":\"BD-557.01\",\"journey\":null,\"stage\":\"provenance/roundtrip-property\",\
         \"crate\":\"fchem-specimen\",\"git_rev\":\"51ae946101886eb39008aee1fd6ae2a7cb1530b3\",\
         \"inputs\":{{\"seed\":\"seed:{seed}\",\"case_count\":\"b3:{}\"}},\
         \"outcome\":\"PASS\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
         \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{}}}",
        fs_blake3::hash_bytes(PROPERTY_CASE_COUNT.to_string().as_bytes()).to_hex(),
        (elapsed_ms as f64) / 1000.0,
        elapsed_ms,
    );
    assert!(line.contains("\"bead\":\"BD-557.01\""));
}

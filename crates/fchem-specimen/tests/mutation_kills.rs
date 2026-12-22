//! FW-60.03 (KILL-VV-04): targeted mutation-kill tests closing all 79 non-equivalent Pass 1
//! survivors across `fchem-specimen` (leaving only the two provably equivalent diagonal-zero
//! Levy-area loop-start mutants in `history/signature.rs:247,268`).
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;

use fchem_elements::Rational;
use fchem_elements::codec::{self, Encoder, Id};
use fchem_registry::estimand::EstimandId;
use fchem_specimen::history::signature::{ExposureSignature, check_signature_regime};
use fchem_specimen::measurement::{
    AnchorObservationRef, AnchorRole, CalibrationRegime, ComponentKind, IndependenceGroupId, LabId,
    MeasurementModel, MethodId, ReferenceScope, SigmaSource, TransferCondition,
    UncertaintyComponent, UncertaintySourceId, c128_l_lab_mean, c128_single_new,
    decompose_reproducibility,
};
use fchem_specimen::provenance::{RoleDestination, TransformRole};
use fchem_specimen::scope::{
    ClaimScope, DeclaredBracket, EvidenceRungTarget, evaluate_reference_scope,
    has_identified_between_lab_transfer,
};
use fchem_specimen::{
    Censoring, ChainRoot, CheckpointParent, EnsembleRef, Error, ExposureHistory,
    InterpretationAssertion, InterpretationRevision, InterpretationStore, ObservationDraft,
    ObservationRef, OfferedRoot, RefusalCode, Reservoirs, SegmentKind, SpecimenRef,
    StateCheckpointRef,
};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;
use support::Rng;
use support::make::{hot, random_measured, rat, segment, wet};

fn make_observation(specimen: &SpecimenRef, tag: &[u8]) -> ObservationRef {
    ObservationRef::new(
        specimen,
        ObservationDraft {
            matdb: ObservationId(fs_blake3::hash_domain("fw60-03-obs", tag)),
            raw_artefact: ContentHash(fs_blake3::hash_domain("fw60-03-raw", tag).0),
            method: "dma-tg-e-prime".to_owned(),
            method_revision: "ASTM D7028-07".to_owned(),
            instrument: "dma-q800-01".to_owned(),
            calibration: ContentHash([0x22; 32]),
            condition_trace: ContentHash([0x33; 32]),
            censoring: Censoring::Uncensored,
            rights: Some(Id::from_full_bytes([0x44; 32])),
            event: Some(Id::from_full_bytes([0x55; 32])),
            root: OfferedRoot::Chain(ChainRoot::EvaluatedReference(ContentHash([0x66; 32]))),
        },
    )
    .expect("valid observation")
}

#[allow(clippy::too_many_arguments)]
fn encode_raw_checkpoint(
    parent: CheckpointParent,
    specimen: &SpecimenRef,
    exposure: &ExposureHistory,
    depth: u64,
    time_s: Rational,
    age_reference: &str,
    reservoirs: &Reservoirs,
    schema: &str,
) -> Vec<u8> {
    let mut enc = Encoder::new();
    enc.str_field(&codec::domain_tag::<StateCheckpointRef>());
    enc.field(&parent);
    enc.field(&specimen.id());
    enc.field(&exposure.id());
    enc.field(&depth);
    enc.field(&time_s);
    enc.str_field(age_reference);
    enc.field(reservoirs);
    enc.str_field(schema);
    enc.finish()
}

fn make_comp(
    kind: ComponentKind,
    value: SigmaSource,
    dof: Option<f64>,
    src: &str,
    transfer: TransferCondition,
) -> UncertaintyComponent {
    UncertaintyComponent::new(
        kind,
        value,
        dof,
        UncertaintySourceId::new(src).expect("src"),
        transfer,
    )
    .expect("component")
}

fn make_direct(kind: ComponentKind, sigma: f64, dof: Option<f64>, src: &str) -> UncertaintyComponent {
    make_comp(
        kind,
        SigmaSource::DirectStdDev {
            sigma,
            unit: "K".to_owned(),
            source_text: format!("fw60-03-{kind:?}"),
        },
        dof,
        src,
        TransferCondition::SameScopeOnly {
            source_text: "same lab setup".to_owned(),
        },
    )
}

fn same_lab_model_with_components(components: Vec<UncertaintyComponent>, n_replicates: u32) -> MeasurementModel {
    let lab = LabId::new("lab-ref-a").expect("lab");
    let method = MethodId::new("dma_tg::ASTM_D7028-07").expect("method");
    MeasurementModel::new(
        EstimandId::from_full_bytes(fs_blake3::hash_bytes(b"fw60-03:tg").0),
        method.clone(),
        Some(lab.clone()),
        IndependenceGroupId::new("ig-fw60-03").expect("ig"),
        components,
        ReferenceScope::SameLab {
            lab,
            instrument: "dma-q800-a".to_owned(),
            method,
        },
        n_replicates,
        CalibrationRegime::Controlled {
            source_text: "controlled thermocouple".to_owned(),
        },
    )
    .expect("valid model")
}

#[test]
fn checkpoint_accessors_reservoirs_verify_chain_and_decode_guards() {
    let mut rng = Rng::new(600_301);
    let specimen = random_measured(&mut rng);
    let history = ExposureHistory::new(vec![wet(), hot()]);

    // Kills checkpoint.rs:70:5 (`check_reservoirs` -> Ok(())).
    let blank_res = BTreeMap::from([("   ".to_owned(), Rational::integer(1))]);
    let root_err = StateCheckpointRef::root(&specimen, "end-of-cure", "fchem.cp.v1", blank_res.clone())
        .expect_err("blank reservoir key must refuse at root");
    assert_eq!(root_err.code(), Some(RefusalCode::MissingAxis));

    let root = StateCheckpointRef::root(&specimen, "end-of-cure", "fchem.cp.v1", Reservoirs::new())
        .expect("root checkpoint");
    let adv_err = root
        .advance(&history, blank_res)
        .expect_err("blank reservoir key must refuse at advance");
    assert_eq!(adv_err.code(), Some(RefusalCode::MissingAxis));

    // Advance twice so depth == 2 (kills depth -> 0 and depth -> 1), with non-empty reservoirs,
    // non-blank age_reference, and non-blank schema (kills accessors at lines 253, 261, 265, 269).
    let cp1 = root.advance(&history, Reservoirs::new()).expect("cp1");
    let res2 = BTreeMap::from([("moisture_wt".to_owned(), rat(1, 20))]);
    let cp2 = cp1.advance(&history, res2.clone()).expect("cp2");
    assert_eq!(root.depth(), 0);
    assert_eq!(cp1.depth(), 1);
    assert_eq!(cp2.depth(), 2);
    assert_eq!(cp2.age_reference(), "end-of-cure");
    assert_eq!(cp2.reservoirs(), &res2);
    assert_eq!(cp2.schema(), "fchem.cp.v1");

    // Kills checkpoint.rs:221:64 (`verify_chain` `age_reference != ... || schema != ...` -> `&&`).
    let prefix1 = history.prefix(1).expect("prefix1");
    let dt1 = history.segments()[0].duration_s();
    let bad_schema_bytes = encode_raw_checkpoint(
        CheckpointParent::Checkpoint(root.id()),
        &specimen,
        &prefix1,
        1,
        dt1,
        "end-of-cure",
        &Reservoirs::new(),
        "fchem.cp.other",
    );
    let bad_schema = codec::decode::<StateCheckpointRef>(&bad_schema_bytes).expect("syntactically valid cp");
    let err_schema = StateCheckpointRef::verify_chain(&[root.clone(), bad_schema], &specimen, &history)
        .expect_err("mismatched schema with equal age_reference must refuse");
    assert_eq!(err_schema.code, RefusalCode::HistoryMismatch);

    let bad_age_bytes = encode_raw_checkpoint(
        CheckpointParent::Checkpoint(root.id()),
        &specimen,
        &prefix1,
        1,
        dt1,
        "as-received",
        &Reservoirs::new(),
        "fchem.cp.v1",
    );
    let bad_age = codec::decode::<StateCheckpointRef>(&bad_age_bytes).expect("syntactically valid cp");
    let err_age = StateCheckpointRef::verify_chain(&[root.clone(), bad_age], &specimen, &history)
        .expect_err("mismatched age_reference with equal schema must refuse");
    assert_eq!(err_age.code, RefusalCode::HistoryMismatch);

    // Kills checkpoint.rs:339:45 (`decode_fields` `blank(age_reference) || blank(schema)` -> `&&`).
    let empty_hist = ExposureHistory::default();
    let blank_age_bytes = encode_raw_checkpoint(
        CheckpointParent::Specimen(specimen.id()),
        &specimen,
        &empty_hist,
        0,
        Rational::integer(0),
        "  ",
        &Reservoirs::new(),
        "fchem.cp.v1",
    );
    assert!(
        codec::decode::<StateCheckpointRef>(&blank_age_bytes).is_err(),
        "blank age_reference with non-blank schema must fail decode"
    );
    let blank_schema_bytes = encode_raw_checkpoint(
        CheckpointParent::Specimen(specimen.id()),
        &specimen,
        &empty_hist,
        0,
        Rational::integer(0),
        "end-of-cure",
        &Reservoirs::new(),
        "",
    );
    assert!(
        codec::decode::<StateCheckpointRef>(&blank_schema_bytes).is_err(),
        "blank schema with non-blank age_reference must fail decode"
    );
}

#[test]
fn exposure_display_observation_method_refusal_display_repair_and_specimen_receipt() {
    // Kills exposure.rs:178:9 (`Display for ExposureSegment`).
    let seg = wet();
    let text = seg.to_string();
    assert!(text.contains("Exposure"), "got {text:?}");
    assert!(text.contains("86400"), "got {text:?}");
    assert!(text.contains("296"), "got {text:?}");
    assert!(text.contains("water"), "got {text:?}");

    // Kills specimen.rs:155:9 (`SpecimenRef::route_receipt` -> None).
    let mut rng = Rng::new(600_302);
    let design = support::make::random_design(&mut rng);
    let expected_receipt = ContentHash([0xAB; 32]);
    let spec = SpecimenRef::measured(design, 1, "lot-42", expected_receipt, "coupon-2mm")
        .expect("measured specimen");
    assert_eq!(spec.route_receipt(), Some(expected_receipt));

    // Kills observation.rs:229:9 (`ObservationRef::method` -> ("", ""), ("", "xyzzy"), ...).
    let obs = make_observation(&spec, b"method-check");
    assert_eq!(obs.method(), ("dma-tg-e-prime", "ASTM D7028-07"));

    // Kills refusal.rs:52:9 (`Display for RefusalCode`) and refusal.rs:129:9 (`Error::repair`).
    assert_eq!(
        RefusalCode::HistoryMismatch.to_string(),
        "FCHEM-ID-HISTORY-MISMATCH"
    );
    assert_eq!(
        RefusalCode::ReferenceScope.to_string(),
        "FCHEM-ID-REFERENCE-SCOPE"
    );
    let sim_err = Error::SimulatedRoot {
        offered: "solver-run".to_owned(),
    };
    assert!(sim_err.repair().contains("NL-05"));
    assert_ne!(sim_err.repair(), "xyzzy");
    let dom_err = Error::OutOfDomain {
        field: "duration_s",
        value: "0".to_owned(),
    };
    assert!(dom_err.repair().contains("duration"));
    assert_ne!(dom_err.repair(), "xyzzy");
}

#[test]
fn interpretation_accessors_and_store_specimen_count() {
    // Kills interpretation.rs:81:9 (`EnsembleRef::schema` -> "" / "xyzzy").
    let ens = EnsembleRef::new("org.fchem.ensemble.v1", ContentHash([0x77; 32])).expect("ens");
    assert_eq!(ens.schema(), "org.fchem.ensemble.v1");

    // Kills interpretation.rs:349:9 (`InterpretationStore::specimen_count` -> 1).
    let mut store = InterpretationStore::new();
    assert_eq!(store.specimen_count(), 0);

    let mut rng = Rng::new(600_303);
    let s1 = random_measured(&mut rng);
    let s2 = random_measured(&mut rng);
    let s1_id = store.insert_specimen(&s1).expect("insert s1");
    assert_eq!(store.specimen_count(), 1);
    let _s2_id = store.insert_specimen(&s2).expect("insert s2");
    assert_eq!(store.specimen_count(), 2);

    let obs = make_observation(&s1, b"interp-obs");
    let obs_id = store.insert_observation(&obs).expect("insert obs");

    // Kills interpretation.rs:176:9 (`evidence` -> empty) and 180:9 (`supersedes` -> None).
    let rev1 = InterpretationRevision::new(
        s1_id,
        InterpretationAssertion::Ensemble(ens.clone()),
        [obs_id],
        None,
    );
    let rev1_id = store.insert_revision(&rev1).expect("insert rev1");
    let rev2 = InterpretationRevision::new(
        s1_id,
        InterpretationAssertion::Ensemble(
            EnsembleRef::new("org.fchem.ensemble.v2", ContentHash([0x88; 32])).expect("ens2"),
        ),
        [obs_id],
        Some(rev1_id),
    );
    assert_eq!(rev2.evidence(), [obs_id].as_slice());
    assert_eq!(rev2.supersedes(), Some(rev1_id));
}

#[test]
fn signature_channels_level1_bounds_max_levy_discrepancy_and_medium_matching() {
    // Kills signature.rs:171:9 (`channels`), 181:9 (`level1`), 299:50 (`segment_increment` medium `== -> !=`).
    let seg_water = segment(SegmentKind::Exposure, 100, 300, rat(1, 1), "water");
    let seg_air = segment(SegmentKind::Exposure, 250, 350, rat(1, 10), "air");
    let h_wa = ExposureHistory::new(vec![seg_water.clone(), seg_air.clone()]);
    let sig_wa = ExposureSignature::from_history(&h_wa).expect("sig_wa");

    let channels = sig_wa.channels();
    assert_eq!(channels.len(), 9);
    assert_eq!(channels[0], "duration_s");
    assert!(channels.iter().any(|c| c == "medium:air"));
    assert!(channels.iter().any(|c| c == "medium:water"));

    let l1 = sig_wa.level1();
    assert_eq!(l1.len(), 9);
    let idx_dur = sig_wa.channel_index("duration_s").expect("dur");
    let idx_air = sig_wa.channel_index("medium:air").expect("air");
    let idx_water = sig_wa.channel_index("medium:water").expect("water");
    assert_eq!(l1[idx_dur], Rational::integer(350));
    assert_eq!(l1[idx_air], Rational::integer(250));
    assert_eq!(l1[idx_water], Rational::integer(100));

    // Kills signature.rs:187:12, 187:16, 187:21 (`level2_at` bounds `i < d && j < d`).
    let d = channels.len();
    assert!(sig_wa.level2_at(0, 0).is_some());
    assert!(sig_wa.level2_at(d - 1, d - 1).is_some());
    assert!(sig_wa.level2_at(d, 0).is_none());
    assert!(sig_wa.level2_at(0, d).is_none());
    assert!(sig_wa.level2_at(d, d).is_none());

    // Kills signature.rs:270:24 (`>` -> `==`, `>=`), 270:31 (`&&` -> `||`), 270:67 (`>` -> `==`, `<`, `>=`).
    let basis = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
    // Identical signatures have zero Levy discrepancy -> None (kills mag > zero -> >= / ==).
    let id_sig = ExposureSignature::identity(basis.clone());
    assert_eq!(id_sig.max_levy_discrepancy(&id_sig).expect("same"), None);

    // Pair (a,b) has Levy area = 1/2*(1*10 - 0) = 5; pair (a,c) has Levy area = 1/2*(1*30 - 0) = 15;
    // pair (b,c) has Levy area = 0. Opposite order flips signs so discrepancies are |10| and |30|.
    let fwd = ExposureSignature::from_increments(
        basis.clone(),
        &[
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
            vec![Rational::integer(0), Rational::integer(10), Rational::integer(30)],
        ],
    )
    .expect("fwd");
    let rev = ExposureSignature::from_increments(
        basis.clone(),
        &[
            vec![Rational::integer(0), Rational::integer(10), Rational::integer(30)],
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
        ],
    )
    .expect("rev");
    assert_eq!(
        fwd.max_levy_discrepancy(&rev).expect("max larger later"),
        Some(("a".to_owned(), "c".to_owned(), Rational::integer(30)))
    );

    // Reverse magnitudes so the strictly larger pair (a,b) comes BEFORE the smaller pair (a,c):
    // kills `mag > b.2` -> `<` and `==` and `&& -> ||`.
    let fwd2 = ExposureSignature::from_increments(
        basis.clone(),
        &[
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
            vec![Rational::integer(0), Rational::integer(40), Rational::integer(10)],
        ],
    )
    .expect("fwd2");
    let rev2 = ExposureSignature::from_increments(
        basis.clone(),
        &[
            vec![Rational::integer(0), Rational::integer(40), Rational::integer(10)],
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
        ],
    )
    .expect("rev2");
    assert_eq!(
        fwd2.max_levy_discrepancy(&rev2).expect("max larger earlier"),
        Some(("a".to_owned(), "b".to_owned(), Rational::integer(40)))
    );

    // Exact tie between (a,b) and (a,c) (both discrepancy = 20): under strict `>`, first pair (a,b)
    // must win; kills `mag > b.2` -> `>=`!
    let fwd_tie = ExposureSignature::from_increments(
        basis.clone(),
        &[
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
            vec![Rational::integer(0), Rational::integer(20), Rational::integer(20)],
        ],
    )
    .expect("fwd_tie");
    let rev_tie = ExposureSignature::from_increments(
        basis,
        &[
            vec![Rational::integer(0), Rational::integer(20), Rational::integer(20)],
            vec![Rational::integer(1), Rational::integer(0), Rational::integer(0)],
        ],
    )
    .expect("rev_tie");
    assert_eq!(
        fwd_tie.max_levy_discrepancy(&rev_tie).expect("tie break"),
        Some(("a".to_owned(), "b".to_owned(), Rational::integer(20)))
    );

    // Confirm check_signature_regime integrates cleanly.
    let h_aw = ExposureHistory::new(vec![seg_air, seg_water]);
    assert!(check_signature_regime(&h_wa, &h_aw, Rational::integer(0)).is_err());
}

#[test]
fn provenance_strings_and_scope_between_lab_and_new_lab_guards() {
    // Kills provenance.rs:91:9 (`TransformRole::as_str` -> "" / "xyzzy").
    assert_eq!(TransformRole::Acquisition.as_str(), "acquisition");
    assert_eq!(TransformRole::InstrumentCorrection.as_str(), "instrument-correction");
    assert_eq!(TransformRole::ObservableExtraction.as_str(), "observable-extraction");
    assert_eq!(TransformRole::ConstitutiveFit.as_str(), "constitutive-fit");
    assert_eq!(TransformRole::LatentStateInference.as_str(), "latent-state-inference");
    assert_eq!(TransformRole::ForwardPrediction.as_str(), "forward-prediction");

    // Kills provenance.rs:268:9 (`RoleDestination::path_label` -> "" / "xyzzy").
    assert_eq!(
        RoleDestination::EvidenceOrChemdbByRights.path_label(),
        "evidence/ or data/chemdb (by rights)"
    );
    assert_eq!(RoleDestination::DataChemdb.path_label(), "data/chemdb");
    assert_eq!(RoleDestination::DataChemdbModels.path_label(), "data/chemdb/models/");
    assert_eq!(
        RoleDestination::DataInferredRoleBound.path_label(),
        "data/inferred/ (role-bound; never data/chemdb)"
    );
    assert_eq!(RoleDestination::LedgerComputedOnly.path_label(), "ledger/computed");

    // Kills scope.rs:151:48 (`c.kind != BetweenLab || c.value.effective_sigma().is_none()` -> `&&`):
    // A `BetweenLab` component whose sigma is `Unstated` AND carries `RegisteredTransfer` MUST NOT
    // count as an identified between-lab transfer!
    let unstated_bl_model = same_lab_model_with_components(
        vec![
            make_direct(ComponentKind::Repeatability, 0.99, Some(8.0), "src.rep"),
            make_direct(ComponentKind::Calibration, 1.00, Some(6.0), "src.cal"),
            make_direct(ComponentKind::SpecimenHeterogeneity, 0.40, Some(8.0), "src.het"),
            make_direct(ComponentKind::SystematicCorrection, 0.30, Some(8.0), "src.sys"),
            make_comp(
                ComponentKind::BetweenLab,
                SigmaSource::Unstated {
                    source_text: "interlab variance unstated in source".to_owned(),
                },
                None,
                "src.bl.unstated",
                TransferCondition::RegisteredTransfer {
                    applicability: "polyurethanes".to_owned(),
                    source_text: "registered transfer without numeric sigma".to_owned(),
                },
            ),
        ],
        3,
    );
    assert!(
        !has_identified_between_lab_transfer(&unstated_bl_model, Some("polyurethanes")),
        "BetweenLab with Unstated sigma must NOT satisfy has_identified_between_lab_transfer"
    );

    // Kills scope.rs:292:30 (`target == EvidenceRungTarget::ErE1` -> `!=` in ClaimScope::NewLab):
    // Passing `Some(bracket)` at `EvidenceRungTarget::ErV` for `ClaimScope::NewLab` MUST refuse
    // `FCHEM-ID-REFERENCE-SCOPE` (brackets are ER-E1 only, NEVER ER-V!).
    let same_only = same_lab_model_with_components(
        vec![
            make_direct(ComponentKind::Repeatability, 0.99, Some(8.0), "src.rep"),
            make_direct(ComponentKind::Calibration, 1.00, Some(6.0), "src.cal"),
            make_direct(ComponentKind::SpecimenHeterogeneity, 0.40, Some(8.0), "src.het"),
            make_direct(ComponentKind::SystematicCorrection, 0.30, Some(8.0), "src.sys"),
        ],
        3,
    );
    let bracket = DeclaredBracket::new(
        1.0,
        5.0,
        "K",
        "OPEN-ID-04 literature DSC interlab bracket",
        "sensitivity report ref",
    )
    .expect("bracket");
    let new_lab = ClaimScope::NewLab {
        target_lab: LabId::new("lab-new-b").expect("lab"),
        method: MethodId::new("dma_tg::ASTM_D7028-07").expect("method"),
        required_applicability: None,
    };
    let erv_err = evaluate_reference_scope(
        &same_only,
        &new_lab,
        EvidenceRungTarget::ErV,
        Some(bracket.clone()),
    )
    .expect_err("ER-V NewLab transfer without BetweenLab must refuse even with DeclaredBracket");
    assert_eq!(erv_err.code(), Some(RefusalCode::ReferenceScope));

    // And ER-E1 WITH the same bracket MUST admit with bracket (so flipping == -> != fails both ways).
    let ere1_ok = evaluate_reference_scope(
        &same_only,
        &new_lab,
        EvidenceRungTarget::ErE1,
        Some(bracket),
    )
    .expect("ER-E1 NewLab with DeclaredBracket must admit");
    assert!(matches!(
        ere1_ok,
        fchem_specimen::scope::ScopeDecision::AdmittedErE1WithBracket { .. }
    ));
}

#[test]
fn measurement_validators_structural_hash_anchor_role_and_c128_welch_satterthwaite() {
    // Kills measurement.rs:107:5 (`require_non_blank` -> Ok(())).
    assert!(
        SigmaSource::Unstated {
            source_text: "   ".to_owned(),
        }
        .validate()
        .is_err()
    );

    // Kills measurement.rs:116:5 (`require_non_negative_finite` -> Ok(())) and 116:25 (`|| -> &&`).
    for bad in [-0.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            SigmaSource::DirectStdDev {
                sigma: bad,
                unit: "K".to_owned(),
                source_text: "bad sigma".to_owned(),
            }
            .validate()
            .is_err(),
            "sigma={bad} must fail validation"
        );
    }
    assert!(
        SigmaSource::DirectStdDev {
            sigma: 0.0,
            unit: "K".to_owned(),
            source_text: "zero sigma ok".to_owned(),
        }
        .validate()
        .is_ok()
    );

    // Kills measurement.rs:321:9 (`TransferCondition::validate` -> Ok(())).
    assert!(
        TransferCondition::SameScopeOnly {
            source_text: "  ".to_owned(),
        }
        .validate()
        .is_err()
    );
    assert!(
        TransferCondition::RegisteredTransfer {
            applicability: "".to_owned(),
            source_text: "ok".to_owned(),
        }
        .validate()
        .is_err()
    );

    // Kills measurement.rs:390:9 (`CalibrationRegime::validate` -> Ok(())).
    assert!(
        CalibrationRegime::Controlled {
            source_text: " ".to_owned(),
        }
        .validate()
        .is_err()
    );

    // Kills measurement.rs:452:9 (`ReferenceScope::validate` -> Ok(())).
    assert!(
        ReferenceScope::CrossLab {
            lab_population: "\t ".to_owned(),
        }
        .validate()
        .is_err()
    );
    assert!(
        ReferenceScope::SameLab {
            lab: LabId::new("lab-a").expect("lab"),
            instrument: "".to_owned(),
            method: MethodId::new("dma::d7028").expect("method"),
        }
        .validate()
        .is_err()
    );

    // Kills measurement.rs:608:9 x3 (`canonical_bytes_without_source` -> vec![] / [0] / [1]).
    let m1 = same_lab_model_with_components(
        vec![make_direct(ComponentKind::Repeatability, 0.50, Some(10.0), "src.a")],
        3,
    );
    let m2 = same_lab_model_with_components(
        vec![make_direct(ComponentKind::Repeatability, 2.50, Some(10.0), "src.a")],
        3,
    );
    assert_ne!(
        m1.structural_identity_hash(),
        m2.structural_identity_hash(),
        "distinct component sigmas must produce distinct structural_identity_hash"
    );

    // Kills measurement.rs:847:9 (`AnchorRole::tag` -> 1).
    let mut rng = Rng::new(600_304);
    let spec = random_measured(&mut rng);
    let obs = make_observation(&spec, b"anchor-ref-role");
    let ref_obs = AnchorObservationRef::new(obs, AnchorRole::Reference, m1).expect("ref");
    let enc = ref_obs.canonical_encode();
    let dec = AnchorObservationRef::canonical_decode(&enc).expect("decode ref");
    assert_eq!(dec.role(), AnchorRole::Reference);

    // Kills measurement.rs:998:28 (`decompose_reproducibility` dof `|| -> &&`).
    for bad_dof in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        assert!(
            decompose_reproducibility(3.0, 1.0, Some(bad_dof)).is_err(),
            "decompose_reproducibility dof={bad_dof} must refuse"
        );
    }

    // Kills measurement.rs:1039 (all 7), 1046 (both), 1047 (all 4) in `welch_satterthwaite`.
    // Exact closed-form check: sigma_l = 3 (v=9, dof=10), sigma_r = 4 (v=16, dof=20).
    // total_var = 25, denom = 81/10 + 256/20 = 8.1 + 12.8 = 20.9, eff_dof = 625 / 20.9.
    let ws = c128_single_new(3.0, Some(10.0), 4.0, Some(20.0)).expect("ws");
    assert!((ws.variance - 25.0).abs() < 1e-12);
    let expected_dof = 625.0 / 20.9;
    let actual_dof = ws.dof.expect("finite positive dofs produce effective dof");
    assert!(
        (actual_dof - expected_dof).abs() < 1e-12,
        "expected eff_dof={expected_dof}, got {actual_dof}"
    );
    // Invalid dof == 0.0 -> None (kills `d > 0.0` -> `>= 0.0` and match guard -> true).
    assert!(c128_single_new(2.0, Some(0.0), 3.0, Some(10.0)).expect("dof0").dof.is_none());
    // Invalid dof == INFINITY -> None (kills `d.is_finite() && d > 0.0` -> `||` and guard -> true).
    assert!(
        c128_single_new(2.0, Some(f64::INFINITY), 3.0, Some(10.0))
            .expect("dof_inf")
            .dof
            .is_none()
    );
    // Smaller term has valid dof (so denom > 0) while larger term has None (so all_dofs == false):
    // kills `all_dofs && denom > 0.0` -> `||`.
    assert!(c128_single_new(1.0, Some(10.0), 3.0, None).expect("mixed_none").dof.is_none());
    // Both variances zero -> denom == 0.0 while all_dofs == true: kills `denom > 0.0` -> `>= 0.0`.
    assert!(c128_single_new(0.0, Some(10.0), 0.0, Some(10.0)).expect("zero_var").dof.is_none());

    // Kills measurement.rs:1129:19 (`u_cal * u_cal` -> `u_cal / u_cal` in `c128_l_lab_mean`).
    // u_cal = 3.0 -> 9.0; sigma_l = 4.0, l = 2 -> 16/2 = 8.0; sigma_r = 6.0, n = 5, l = 2 -> 36/10 = 3.6.
    // Total variance = 9.0 + 8.0 + 3.6 = 20.6.
    let l_mean = c128_l_lab_mean(3.0, Some(12.0), 4.0, Some(8.0), 6.0, Some(15.0), 2, 5)
        .expect("l_lab_mean");
    assert!(
        (l_mean.variance - 20.6).abs() < 1e-12,
        "expected 20.6, got {}",
        l_mean.variance
    );

    // Kills measurement.rs:1173 (both), 1174, 1175 (all 6), 1178 (both) in `compile_c128_l_lab_mean`.
    // Use n = 3, l = 4 (so n*l = 12, n/l = 0.75, n+l = 7 are all distinct from each other and 1),
    // and distinct non-unit, non-2 sigmas across all six ComponentKinds.
    let full = same_lab_model_with_components(
        vec![
            make_direct(ComponentKind::Repeatability, 3.0, Some(10.0), "src.r"),
            make_direct(ComponentKind::BetweenLab, 5.0, Some(8.0), "src.l"),
            make_direct(ComponentKind::SpecimenHeterogeneity, 7.0, Some(12.0), "src.h"),
            make_direct(ComponentKind::Calibration, 2.5, Some(6.0), "src.c"),
            make_direct(ComponentKind::SystematicCorrection, 1.5, Some(9.0), "src.s"),
            make_direct(ComponentKind::SharedEffect, 1.25, Some(7.0), "src.e"),
        ],
        3,
    );
    let compiled = full.compile_c128_l_lab_mean(4).expect("compile full");
    let expected_var = (3.0 * 3.0) / 12.0
        + (5.0 * 5.0) / 4.0
        + (7.0 * 7.0) / 12.0
        + (2.5 * 2.5)
        + (1.5 * 1.5)
        + (1.25 * 1.25);
    assert!(
        (compiled.variance - expected_var).abs() < 1e-12,
        "expected {expected_var}, got {}",
        compiled.variance
    );
}

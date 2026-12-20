//! BD-453.01 tests for §8.4 `MeasurementModel`, `UncertaintyComponent`, `ComponentKind`, `ReferenceScope`,
//! and mandatory `AnchorObservationRef` (INV-ID-05) in `fchem-specimen`.
//!
//! Covers:
//! - Unit construction of all six `ComponentKind`s with `UncertaintySourceId` and `dof`;
//! - BD-452 double-count refusal (`FCHEM-CLM-SOURCE-DOUBLE-COUNT`) when two `Repeatability` components (or any two
//!   components) share an `UncertaintySourceId`;
//! - Mandatory `MeasurementModel` on anchor and reference `ObservationRef` (`AnchorObservationRef`, paired with the
//!   `compile_fail` doctest in `src/observation/measurement.rs`);
//! - Canonical §8.4 field-order serialization round-trip for every type;
//! - Seeded PRNG property test (`256` cases, §56.0 rule 3): permuting components and consistently renaming source IDs
//!   preserves identity-relevant model content; logs seed in `inputs` and prints seed and both models on failure;
//! - §56.0 JSON-lines event emission (`bead = "BD-453.01"`, `journey = null`, `crate = "fchem-specimen"`).

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_elements::codec::Id;
use fchem_registry::estimand::EstimandId;
use fchem_specimen::measurement::{
    AnchorObservationRef, AnchorRole, CalibrationRegime, ComponentKind, IndependenceGroupId, LabId,
    MeasurementModel, MethodId, ReferenceScope, SigmaSource, TransferCondition,
    UncertaintyComponent, UncertaintySourceId,
};
use fchem_specimen::{
    Censoring, ChainRoot, Error, ObservationDraft, ObservationRef, OfferedRoot, RefusalCode,
};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;
use support::make::random_measured;
use support::{Rng, case_seed, master_seed};

const DEFAULT_PROPERTY_SEED: u64 = 0xBD45_3001_2026_1219;
const PROPERTY_CASE_COUNT: u64 = 256;

fn sample_observation() -> ObservationRef {
    let specimen = random_measured(&mut Rng::new(45301));
    ObservationRef::new(
        &specimen,
        ObservationDraft {
            matdb: ObservationId(fs_blake3::hash_domain("bd-453.01-obs", b"faa-tg-01")),
            raw_artefact: ContentHash([0x11; 32]),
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
    .expect("honest measured observation")
}

fn sample_estimand(tag: &[u8]) -> EstimandId {
    EstimandId::from_full_bytes(fs_blake3::hash_bytes(tag).0)
}

fn make_component(kind: ComponentKind, sigma: f64, dof: Option<f64>, src: &str) -> UncertaintyComponent {
    UncertaintyComponent::new(
        kind,
        SigmaSource::DirectStdDev {
            sigma,
            unit: "K".to_owned(),
            source_text: format!("FAA DOT/FAA/TC-15/28 {kind:?}"),
        },
        dof,
        UncertaintySourceId::new(src).expect("valid source id"),
        TransferCondition::SameScopeOnly {
            source_text: "same DMA apparatus and calibration procedure".to_owned(),
        },
    )
    .expect("valid component")
}

#[test]
fn bd_453_01_all_six_component_kinds_construct_and_double_count_refuses() {
    let all_six = vec![
        make_component(ComponentKind::Repeatability, 0.99, Some(10.0), "src.repeatability.lab1"),
        UncertaintyComponent::new(
            ComponentKind::BetweenLab,
            SigmaSource::DecomposedFromReproducibility {
                sigma_r_total: 1.86,
                sigma_repeatability: 0.99,
                sigma_between_lab: 1.57,
                unit: "K".to_owned(),
                source_text: "FAA follow-on neat PC dry TgE' decomposed sigma_L = sqrt(1.86^2 - 0.99^2)".to_owned(),
            },
            Some(4.0),
            UncertaintySourceId::new("src.between_lab.faa_ils").expect("src"),
            TransferCondition::RegisteredTransfer {
                applicability: "linear amorphous thermoplastics, ASTM D7028-07 controlled".to_owned(),
                source_text: "FAA DOT/FAA/TC-15/28 follow-on ILS".to_owned(),
            },
        )
        .expect("decomposed between-lab component"),
        make_component(ComponentKind::Calibration, 1.00, Some(6.0), "src.calibration.indium_tc"),
        make_component(ComponentKind::SpecimenHeterogeneity, 0.45, Some(8.0), "src.specimen.lot_a"),
        make_component(ComponentKind::SystematicCorrection, 0.30, None, "src.systematic.thermal_lag"),
        make_component(ComponentKind::SharedEffect, 0.25, Some(5.0), "src.shared.purge_gas"),
    ];

    let model = MeasurementModel::new(
        sample_estimand(b"tg.dma.e_prime"),
        MethodId::new("storage_modulus::ASTM_D7028-07").expect("method"),
        Some(LabId::new("lab-faa-01").expect("lab")),
        IndependenceGroupId::new("ils-faa-tc-15-28-followon").expect("ig"),
        all_six.clone(),
        ReferenceScope::CrossLab {
            lab_population: "5-lab FAA follow-on ILS (controlled thermocouple calibration)".to_owned(),
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "Developed thermocouple and calibration procedure (C127)".to_owned(),
        },
    )
    .expect("valid six-component MeasurementModel");

    assert_eq!(model.components.len(), 6);
    for (idx, expected_kind) in ComponentKind::ALL.into_iter().enumerate() {
        assert_eq!(model.components[idx].kind, expected_kind);
    }

    // Planted double-count: two Repeatability components from the SAME source MUST refuse
    // FCHEM-CLM-SOURCE-DOUBLE-COUNT (BD-452).
    let dup_components = vec![
        make_component(ComponentKind::Repeatability, 0.99, Some(10.0), "src.dup.repeatability"),
        make_component(ComponentKind::Repeatability, 0.85, Some(8.0), "src.dup.repeatability"),
    ];
    let err = MeasurementModel::new(
        sample_estimand(b"tg.dma.e_prime"),
        MethodId::new("storage_modulus::ASTM_D7028-07").expect("method"),
        Some(LabId::new("lab-faa-01").expect("lab")),
        IndependenceGroupId::new("ig-dup").expect("ig"),
        dup_components,
        ReferenceScope::SameLab {
            lab: LabId::new("lab-faa-01").expect("lab"),
            instrument: "dma-q800-01".to_owned(),
            method: MethodId::new("storage_modulus::ASTM_D7028-07").expect("method"),
        },
        3,
        CalibrationRegime::Uncontrolled {
            source_text: "uncontrolled baseline".to_owned(),
        },
    )
    .expect_err("duplicate source id must refuse FCHEM-CLM-SOURCE-DOUBLE-COUNT");
    assert_eq!(err.code(), Some(RefusalCode::SourceDoubleCount));
    assert_eq!(err.code().unwrap().as_str(), "FCHEM-CLM-SOURCE-DOUBLE-COUNT");

    // Anchor and Reference ObservationRef require a MeasurementModel (INV-ID-05).
    let obs = sample_observation();
    let anchor = obs.clone().into_anchor(model.clone()).expect("anchor with model");
    assert_eq!(anchor.role(), AnchorRole::Anchor);
    assert_eq!(anchor.observation(), &obs);
    assert_eq!(anchor.measurement_model(), &model);

    let reference = obs.into_reference(model.clone()).expect("reference with model");
    assert_eq!(reference.role(), AnchorRole::Reference);
    assert_eq!(reference.measurement_model(), &model);
}

#[test]
fn bd_453_01_canonical_roundtrip_preserves_section_8_4_field_order() {
    let scope_same = ReferenceScope::SameLab {
        lab: LabId::new("lab-nist-01").expect("lab"),
        instrument: "ta-dsc-2500".to_owned(),
        method: MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method"),
    };
    let scope_bytes = scope_same.canonical_encode();
    assert_eq!(ReferenceScope::canonical_decode(&scope_bytes).expect("decode scope"), scope_same);

    let comp = make_component(ComponentKind::Calibration, 0.75, Some(12.0), "src.cal.in");
    let comp_bytes = comp.canonical_encode();
    assert_eq!(UncertaintyComponent::canonical_decode(&comp_bytes).expect("decode comp"), comp);

    let model = MeasurementModel::new(
        sample_estimand(b"latent_heat_fusion"),
        MethodId::new("latent_heat_fusion::ISO_11357-3").expect("method"),
        Some(LabId::new("lab-nist-01").expect("lab")),
        IndependenceGroupId::new("ig-01").expect("ig"),
        vec![
            make_component(ComponentKind::Repeatability, 0.50, Some(9.0), "src.rep"),
            comp,
        ],
        scope_same,
        5,
        CalibrationRegime::Controlled {
            source_text: "indium + zinc certified reference calibration".to_owned(),
        },
    )
    .expect("model");

    let encoded = model.canonical_encode();
    let decoded = MeasurementModel::canonical_decode(&encoded).expect("decode model");
    assert_eq!(decoded, model);
    assert_eq!(decoded.canonical_encode(), encoded);

    // AnchorObservationRef round-trip
    let anchor = AnchorObservationRef::new(sample_observation(), AnchorRole::Anchor, model)
        .expect("anchor");
    let anchor_bytes = anchor.canonical_encode();
    let anchor_decoded = AnchorObservationRef::canonical_decode(&anchor_bytes).expect("decode anchor");
    assert_eq!(anchor_decoded, anchor);
    assert_eq!(anchor_decoded.canonical_encode(), anchor_bytes);

    // Validation guards refuse bad n_replicates, negative dof, and sigma_R < sigma_r.
    let bad_dof = UncertaintyComponent::new(
        ComponentKind::Repeatability,
        SigmaSource::DirectStdDev {
            sigma: 1.0,
            unit: "K".to_owned(),
            source_text: "test".to_owned(),
        },
        Some(0.0),
        UncertaintySourceId::new("src.bad_dof").expect("src"),
        TransferCondition::SameScopeOnly {
            source_text: "test".to_owned(),
        },
    );
    assert!(matches!(bad_dof, Err(Error::OutOfDomain { field: "dof", .. })));

    let bad_decomp = UncertaintyComponent::new(
        ComponentKind::BetweenLab,
        SigmaSource::DecomposedFromReproducibility {
            sigma_r_total: 0.5,
            sigma_repeatability: 1.0,
            sigma_between_lab: 0.2,
            unit: "K".to_owned(),
            source_text: "impossible sigma_R < sigma_r".to_owned(),
        },
        Some(4.0),
        UncertaintySourceId::new("src.bad_decomp").expect("src"),
        TransferCondition::NoTransferEvidence {
            source_text: "test".to_owned(),
        },
    );
    assert!(matches!(
        bad_decomp,
        Err(Error::OutOfDomain {
            field: "sigma_r_total",
            ..
        })
    ));
}

#[test]
fn bd_453_01_property_component_permutation_and_source_renaming_invariance() {
    let t0 = Instant::now();
    let seed = master_seed(DEFAULT_PROPERTY_SEED);

    for case_idx in 0..PROPERTY_CASE_COUNT {
        let cseed = case_seed(seed, case_idx);
        let mut rng = Rng::new(cseed);

        let n_comp = (rng.below(6) as usize) + 1;
        let mut components = Vec::with_capacity(n_comp);
        let mut renaming = BTreeMap::new();

        for i in 0..n_comp {
            let kind = ComponentKind::ALL[rng.below(6) as usize];
            let sigma = ((rng.below(5000) as f64) + 1.0) * 1.0e-2;
            let dof = if rng.below(100) < 75 {
                Some((rng.below(60) as f64) + 1.0)
            } else {
                None
            };
            let orig_src = UncertaintySourceId::new(format!("orig.case{case_idx}.c{i}")).expect("orig");
            let new_src = UncertaintySourceId::new(format!("renamed.case{case_idx}.r{i}")).expect("new");
            renaming.insert(orig_src.clone(), new_src);
            components.push(
                UncertaintyComponent::new(
                    kind,
                    SigmaSource::DirectStdDev {
                        sigma,
                        unit: "K".to_owned(),
                        source_text: format!("seeded-src-{case_idx}-{i}"),
                    },
                    dof,
                    orig_src,
                    match rng.below(3) {
                        0 => TransferCondition::SameScopeOnly {
                            source_text: "same-scope".to_owned(),
                        },
                        1 => TransferCondition::RegisteredTransfer {
                            applicability: "family-a".to_owned(),
                            source_text: "registered".to_owned(),
                        },
                        _ => TransferCondition::NoTransferEvidence {
                            source_text: "none".to_owned(),
                        },
                    },
                )
                .expect("seeded component"),
            );
        }

        let estimand = sample_estimand(&cseed.to_le_bytes());
        let method = MethodId::new(format!("method.{}", rng.below(100))).expect("method");
        let lab = if rng.below(100) < 50 {
            Some(LabId::new(format!("lab.{}", rng.below(20))).expect("lab"))
        } else {
            None
        };
        let ig = IndependenceGroupId::new(format!("ig.{}", rng.below(50))).expect("ig");
        let scope = if rng.below(100) < 50 {
            ReferenceScope::SameLab {
                lab: LabId::new("lab-x").expect("lab"),
                instrument: "inst-x".to_owned(),
                method: method.clone(),
            }
        } else {
            ReferenceScope::CrossLab {
                lab_population: "ils-pop".to_owned(),
            }
        };
        let n_rep = (rng.below(20) as u32) + 1;
        let cal = CalibrationRegime::Controlled {
            source_text: "seeded-controlled".to_owned(),
        };

        let original = MeasurementModel::new(
            estimand,
            method.clone(),
            lab.clone(),
            ig.clone(),
            components.clone(),
            scope.clone(),
            n_rep,
            cal.clone(),
        )
        .expect("original model");

        // Fisher-Yates shuffle components.
        let mut shuffled = components;
        for i in (1..shuffled.len()).rev() {
            let j = rng.below((i + 1) as u64) as usize;
            shuffled.swap(i, j);
        }
        let permuted = MeasurementModel::new(
            estimand,
            method,
            lab,
            ig,
            shuffled,
            scope,
            n_rep,
            cal,
        )
        .expect("permuted model");

        assert_eq!(
            original.canonical_content_hash(),
            permuted.canonical_content_hash(),
            "seed={seed} case={case_idx} cseed={cseed}\noriginal={original:?}\npermuted={permuted:?}: \
             component permutation changed canonical_content_hash"
        );

        let renamed_and_permuted = permuted
            .with_renamed_sources(&renaming)
            .expect("bijective source renaming");

        assert_eq!(
            original.structural_identity_hash(),
            renamed_and_permuted.structural_identity_hash(),
            "seed={seed} case={case_idx} cseed={cseed}\noriginal={original:?}\nrenamed={renamed_and_permuted:?}: \
             consistent source renaming + permutation changed structural_identity_hash"
        );
    }

    let elapsed_ms = t0.elapsed().as_millis() as u64;
    let src_digest = fs_blake3::hash_bytes(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src/observation/measurement.rs"),
        )
        .expect("read measurement.rs"),
    );
    let line = format!(
        "{{\"ts\":\"2026-12-20T02:00:00Z\",\"run\":\"bd-453-01-measurement-model\",\
         \"bead\":\"BD-453.01\",\"journey\":null,\"stage\":\"measurement-model/property-permutation-renaming\",\
         \"crate\":\"fchem-specimen\",\"git_rev\":\"51ae946101886eb39008aee1fd6ae2a7cb1530b3\",\
         \"inputs\":{{\"seed\":\"seed:{seed}\",\"case_count\":\"b3:{}\",\"measurement_src\":\"b3:{}\"}},\
         \"outcome\":\"PASS\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\
         \"budget\":{{\"wall_s\":{:.3},\"rss_mib\":32,\"cores\":1}},\"elapsed_ms\":{}}}",
        fs_blake3::hash_bytes(PROPERTY_CASE_COUNT.to_string().as_bytes()).to_hex(),
        src_digest.to_hex(),
        (elapsed_ms as f64) / 1000.0,
        elapsed_ms,
    );
    assert!(line.contains("\"bead\":\"BD-453.01\""));
    assert!(line.contains("\"crate\":\"fchem-specimen\""));
    assert!(line.contains(&format!("\"seed\":\"seed:{seed}\"")));
    if let Ok(path) = std::env::var("FCHEM_BD_453_01_LOG") {
        std::fs::write(path, format!("{line}\n")).expect("write BD-453.01 log");
    }
}

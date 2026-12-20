//! BD-559.02: Use rules — a BetweenSourceSpread used where measurement uncertainty is required
//! refuses `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`, screening-prior and curation-flag uses are allowed
//! and labelled, a ModelResidual is never data uncertainty, and an UnresolvedDiscrepancy blocks
//! reference use while keeping all discordant copies intact (§34.7, §30.9, INV-DATA-95).

use fchem_packs::identity::{
    DependenceGroupId, Disagreement, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_specimen::{
    CalibrationRegime, ComponentKind, EstimandId, IndependenceGroupId, LabId, MeasurementModel,
    MethodId, ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent,
    UncertaintySourceId,
};
use fchem_vv::gauntlet::spread::{
    BetweenSourceSpread, CODE_SPREAD_AS_UNCERTAINTY, ModelResidual, UncertaintyConsumer,
    UncertaintyInput, UnresolvedDiscrepancy, UseLabel, evaluate_uncertainty_use,
    require_a6_measurement_uncertainty, require_validation_tolerance,
};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use std::time::Instant;

const SEED_BD_559_02: u64 = 0xBD55_9002_2026_1220;
const CASES: usize = 256;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn ev(b: u8) -> PhysicalMeasurementEventId {
    PhysicalMeasurementEventId::from_full_bytes([b; 32])
}

fn occ(b: u8) -> ExtractionOccurrenceId {
    ExtractionOccurrenceId::from_full_bytes([b; 32])
}

fn dg(b: u8) -> DependenceGroupId {
    DependenceGroupId::from_full_bytes([b; 32])
}

fn sample_measurement_model() -> MeasurementModel {
    let comp = |kind, v, tag: &str| {
        UncertaintyComponent::new(
            kind,
            SigmaSource::DirectStdDev {
                sigma: v,
                unit: "K".to_owned(),
                source_text: format!("fixture:{tag}"),
            },
            Some(12.0),
            UncertaintySourceId::new(format!("src:{tag}")).expect("source id"),
            TransferCondition::SameScopeOnly {
                source_text: "same-lab".to_owned(),
            },
        )
        .expect("valid component")
    };
    MeasurementModel::new(
        EstimandId::from_full_bytes([0x11; 32]),
        MethodId::new("method:iso11357").expect("method"),
        Some(LabId::new("lab:alpha").expect("lab")),
        IndependenceGroupId::new("indep:alpha-2026").expect("indep"),
        vec![
            comp(ComponentKind::Repeatability, 0.99, "r"),
            comp(ComponentKind::Calibration, 1.00, "cal"),
            comp(ComponentKind::SpecimenHeterogeneity, 0.45, "spec"),
            comp(ComponentKind::SystematicCorrection, 0.20, "sys"),
        ],
        ReferenceScope::SameLab {
            lab: LabId::new("lab:alpha").expect("lab"),
            instrument: "inst:q2000".to_owned(),
            method: MethodId::new("method:iso11357").expect("method"),
        },
        3,
        CalibrationRegime::Controlled {
            source_text: "indium-cal-2026".to_owned(),
        },
    )
    .expect("valid MeasurementModel")
}

fn sample_spread() -> BetweenSourceSpread {
    BetweenSourceSpread::new(
        "tg_dsc_midpoint",
        vec![ev(1), ev(2), ev(3)],
        vec!["grade-a".to_owned(), "grade-b".to_owned()],
        vec!["iso-11357-2".to_owned()],
        vec!["as-received".to_owned()],
        vec![dg(10), dg(20)],
        245.0,
        262.0,
    )
    .expect("valid BetweenSourceSpread")
}

fn sample_residual() -> ModelResidual {
    ModelResidual::new("prony-pu-v1", "tg_dsc_midpoint", 3.2, -0.4, 7.1, 48)
        .expect("valid ModelResidual")
}

fn sample_discrepancy() -> UnresolvedDiscrepancy {
    UnresolvedDiscrepancy::new(
        "disc-pu-tg-001",
        vec![Disagreement {
            event: ev(7),
            left: occ(1),
            right: occ(2),
        }],
        vec!["row-pu-007".to_owned()],
        "two-key curators disagree by 6 K on baseline inflection; both copies retained",
    )
    .expect("valid UnresolvedDiscrepancy")
}

#[test]
fn bd_559_02_unit_spread_residual_and_discrepancy_use_rules() {
    let started = Instant::now();
    let mm = sample_measurement_model();
    let spread = sample_spread();
    let residual = sample_residual();
    let disc = sample_discrepancy();
    let disc_slice = std::slice::from_ref(&disc);

    // 1. A6 budget and validation tolerance accept MeasurementModel and refuse BetweenSourceSpread with FCHEM-DATA-SPREAD-AS-UNCERTAINTY.
    assert!(require_a6_measurement_uncertainty(UncertaintyInput::MeasurementModel(&mm)).is_ok());
    assert!(require_validation_tolerance(UncertaintyInput::MeasurementModel(&mm)).is_ok());

    let a6_err = require_a6_measurement_uncertainty(UncertaintyInput::BetweenSourceSpread(&spread))
        .expect_err("spread offered as A6 measurement uncertainty must refuse");
    assert_eq!(a6_err.code, Some(CODE_SPREAD_AS_UNCERTAINTY));

    let tol_err = require_validation_tolerance(UncertaintyInput::BetweenSourceSpread(&spread))
        .expect_err("spread offered as validation tolerance must refuse");
    assert_eq!(tol_err.code, Some(CODE_SPREAD_AS_UNCERTAINTY));

    // 2. Screening-prior and curation-flag uses of BetweenSourceSpread are allowed and labelled.
    let prior = evaluate_uncertainty_use(
        UncertaintyConsumer::ScreeningPrior,
        UncertaintyInput::BetweenSourceSpread(&spread),
    )
    .expect("spread allowed as screening prior");
    assert_eq!(prior.label, UseLabel::ScreeningPrior);

    let flag = evaluate_uncertainty_use(
        UncertaintyConsumer::CurationFlag,
        UncertaintyInput::BetweenSourceSpread(&spread),
    )
    .expect("spread allowed as curation flag");
    assert_eq!(flag.label, UseLabel::CurationFlag);

    // 3. ModelResidual offered as data uncertainty is refused across all consumers (INV-DATA-95, NL-01/NL-05).
    for consumer in UncertaintyConsumer::ALL {
        assert!(
            evaluate_uncertainty_use(consumer, UncertaintyInput::ModelResidual(&residual)).is_err(),
            "ModelResidual must be refused for consumer {consumer:?}"
        );
    }

    // 4. Row with UnresolvedDiscrepancy is refused for reference use; BOTH discordant copies stay present (§30.9).
    let ref_err = require_a6_measurement_uncertainty(UncertaintyInput::RowUnderDiscrepancy {
        row_id: "row-pu-007",
        discrepancies: disc_slice,
    })
    .expect_err("discordant row must be blocked from reference use");
    assert!(ref_err.reason.contains("row-pu-007"));
    assert_eq!(disc.disagreements().len(), 1);
    assert_eq!(disc.disagreements()[0].left, occ(1));
    assert_eq!(disc.disagreements()[0].right, occ(2));
    assert_ne!(disc.disagreements()[0].left, disc.disagreements()[0].right);

    let mut line = LogLine::check("BD-559.02", "unit-use-rules", started);
    line.inputs
        .push(("spread".into(), b3(spread.encode().as_bytes())));
    line.extra.push((
        "refusal_code".into(),
        json_str(a6_err.code.unwrap_or("none")),
    ));
    assert!(line.render().is_ok());
}

#[test]
fn bd_559_02_property_measurement_consumers_accept_exactly_measurement_model_256_cases() {
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_559_02);
    let mm = sample_measurement_model();
    let spread = sample_spread();
    let residual = sample_residual();
    let disc = sample_discrepancy();
    let disc_slice = std::slice::from_ref(&disc);

    for case in 0..CASES {
        let consumer = UncertaintyConsumer::ALL[rng.below(UncertaintyConsumer::ALL.len())];
        let input_idx = rng.below(4);
        let input = match input_idx {
            0 => UncertaintyInput::MeasurementModel(&mm),
            1 => UncertaintyInput::BetweenSourceSpread(&spread),
            2 => UncertaintyInput::ModelResidual(&residual),
            _ => UncertaintyInput::RowUnderDiscrepancy {
                row_id: "row-pu-007",
                discrepancies: disc_slice,
            },
        };
        let res = evaluate_uncertainty_use(consumer, input);
        if consumer.requires_measurement_uncertainty() {
            if matches!(input, UncertaintyInput::MeasurementModel(_)) {
                let ok = res.unwrap_or_else(|e| {
                    panic!(
                        "seed={SEED_BD_559_02:#x} case={case} consumer={consumer:?} input={} unexpectedly refused: {e}",
                        input.kind_name()
                    )
                });
                assert_eq!(ok.label, UseLabel::MeasurementUncertainty);
            } else {
                let err = res.expect_err(&format!(
                    "seed={SEED_BD_559_02:#x} case={case} consumer={consumer:?} input={} MUST refuse",
                    input.kind_name()
                ));
                if matches!(input, UncertaintyInput::BetweenSourceSpread(_)) {
                    assert_eq!(
                        err.code,
                        Some(CODE_SPREAD_AS_UNCERTAINTY),
                        "seed={SEED_BD_559_02:#x} case={case} consumer={consumer:?} spread must refuse FCHEM-DATA-SPREAD-AS-UNCERTAINTY"
                    );
                }
            }
        } else if matches!(input, UncertaintyInput::BetweenSourceSpread(_)) {
            let ok = res.unwrap_or_else(|e| {
                panic!(
                    "seed={SEED_BD_559_02:#x} case={case} consumer={consumer:?} spread should be allowed: {e}"
                )
            });
            let expected_label = match consumer {
                UncertaintyConsumer::ScreeningPrior => UseLabel::ScreeningPrior,
                UncertaintyConsumer::CurationFlag => UseLabel::CurationFlag,
                _ => unreachable!(),
            };
            assert_eq!(ok.label, expected_label);
        } else if matches!(input, UncertaintyInput::ModelResidual(_)) {
            assert!(
                res.is_err(),
                "seed={SEED_BD_559_02:#x} case={case} consumer={consumer:?} ModelResidual must never be data uncertainty"
            );
        }
    }

    let mut line = LogLine::check("BD-559.02", "property-use-rules", started);
    line.inputs.push((
        "seed".into(),
        b3(format!("seed:{SEED_BD_559_02:#x}:cases:{CASES}").as_bytes()),
    ));
    assert!(line.render().is_ok());
}

//! BD-559.01: BetweenSourceSpread, ModelResidual and UnresolvedDiscrepancy in fchem-vv,
//! kept strictly separate from `fchem_specimen::MeasurementModel` (INV-DATA-95; §34.7).

use fchem_packs::identity::{
    DependenceGroupId, Disagreement, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_specimen::{
    CalibrationRegime, ComponentKind, EstimandId, IndependenceGroupId, LabId, MeasurementModel,
    MethodId, ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent,
    UncertaintySourceId,
};
use fchem_vv::gauntlet::spread::{
    BetweenSourceSpread, ModelResidual, ReferenceUncertaintyFields, UnresolvedDiscrepancy,
    check_reference_row_admissibility,
};
use fchem_vv::harness::log::{LogLine, b3};
use std::collections::BTreeSet;
use std::time::Instant;

const SEED_BD_559_01: u64 = 0xBD55_9001_2026_1220;
const CASES: u64 = 256;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.as_chunks_mut::<8>().0 {
            chunk.copy_from_slice(&self.next().to_le_bytes());
        }
        out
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
            source_text: "indium-checked".to_owned(),
        },
    )
    .expect("valid MeasurementModel")
}

#[test]
fn bd_559_01_unit_three_fields_beside_measurement_model_and_discrepancy_blocks_rows() {
    let started = Instant::now();

    // 1. BetweenSourceSpread: deduplicates repeated event IDs and retains grades, protocols, histories, groups.
    let spread = BetweenSourceSpread::new(
        "tg_dsc_midpoint",
        vec![ev(1), ev(2), ev(1), ev(3)],
        vec!["grade-a".into(), "grade-b".into()],
        vec!["ISO-11357-2-10K".into()],
        vec!["second-heat".into(), "as-received".into()],
        vec![dg(10), dg(20), dg(10)],
        320.0,
        336.5,
    )
    .expect("valid BetweenSourceSpread");
    assert_eq!(spread.event_count(), 3);
    assert_eq!(spread.grades().len(), 2);
    assert_eq!(spread.protocols().len(), 1);
    assert_eq!(spread.histories().len(), 2);
    assert_eq!(spread.dependence_groups().len(), 2);
    assert_eq!(
        BetweenSourceSpread::parse(&spread.encode()).expect("round-trip"),
        spread
    );

    // 2. ModelResidual links its fitted model.
    let residual = ModelResidual::new("model:fox-tg-v1", "tg_dsc_midpoint", 4.2, -0.3, 9.8, 42)
        .expect("valid ModelResidual");
    assert_eq!(residual.fitted_model_id(), "model:fox-tg-v1");
    assert_eq!(
        ModelResidual::parse(&residual.encode()).expect("round-trip"),
        residual
    );

    // 3. UnresolvedDiscrepancy blocks its affected rows from reference use, leaving unaffected rows open.
    let discrepancy = UnresolvedDiscrepancy::new(
        "disc-2026-01",
        vec![Disagreement {
            event: ev(7),
            left: occ(11),
            right: occ(12),
        }],
        vec!["row-04".into(), "row-05".into()],
        "two transcriptions differ by 14 K beyond digitization radius",
    )
    .expect("valid UnresolvedDiscrepancy");
    assert_eq!(discrepancy.event_count(), 1);
    assert!(discrepancy.blocks_row("row-04"));
    assert!(!discrepancy.blocks_row("row-09"));
    assert_eq!(
        UnresolvedDiscrepancy::parse(&discrepancy.encode()).expect("round-trip"),
        discrepancy
    );

    let err = check_reference_row_admissibility("row-04", std::slice::from_ref(&discrepancy))
        .expect_err("affected row must be blocked");
    assert!(err.reason.contains("row-04") && err.reason.contains("disc-2026-01"));
    check_reference_row_admissibility("row-09", std::slice::from_ref(&discrepancy))
        .expect("unaffected row remains admissible");

    // 4. All four sit strictly side-by-side inside ReferenceUncertaintyFields (INV-DATA-95).
    let bundle = ReferenceUncertaintyFields {
        measurement_model: sample_measurement_model(),
        between_source_spread: Some(spread.clone()),
        model_residual: Some(residual.clone()),
        unresolved_discrepancies: vec![discrepancy.clone()],
    };
    assert_eq!(bundle.measurement_model.components.len(), 4);
    assert!(bundle.between_source_spread.is_some());

    // Source audit confirming zero From/Into/conversion into UncertaintyComponent.
    let src = include_str!("../src/gauntlet/spread.rs");
    let code_only: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !code_only.contains("UncertaintyComponent"),
        "INV-DATA-95: spread.rs production code must never construct or convert into UncertaintyComponent"
    );

    let mut line = LogLine::check("BD-559.01", "spread/unit", started);
    line.inputs.push(("spread".into(), b3(spread.encode().as_bytes())));
    line.inputs.push(("residual".into(), b3(residual.encode().as_bytes())));
    line.inputs
        .push(("discrepancy".into(), b3(discrepancy.encode().as_bytes())));
    assert!(line.render().is_ok());
}

#[test]
fn bd_559_01_property_roundtrip_and_distinct_event_count_over_256_seeded_cases() {
    let started = Instant::now();
    let mut rng = Rng(SEED_BD_559_01);
    for case in 0..CASES {
        let pool_sz = 1 + rng.below(6);
        let pool: Vec<PhysicalMeasurementEventId> = (0..pool_sz)
            .map(|_| PhysicalMeasurementEventId::from_full_bytes(rng.bytes32()))
            .collect();
        let draw_count = 1 + rng.below(10);
        let mut drawn = Vec::with_capacity(draw_count);
        for _ in 0..draw_count {
            drawn.push(pool[rng.below(pool_sz)]);
        }
        let expected_distinct: BTreeSet<_> = drawn.iter().copied().collect();
        let lo = (rng.next() % 500) as f64 * 0.25;
        let hi = lo + (rng.next() % 200) as f64 * 0.125;
        let groups: Vec<DependenceGroupId> = (0..1 + rng.below(4))
            .map(|_| DependenceGroupId::from_full_bytes(rng.bytes32()))
            .collect();
        let spread = BetweenSourceSpread::new(
            format!("key_{case}"),
            drawn,
            vec![format!("grade_{}", rng.below(10))],
            vec![format!("prot_{}", rng.below(10))],
            vec![format!("hist_{}", rng.below(10))],
            groups,
            lo,
            hi,
        )
        .unwrap_or_else(|e| panic!("seed={SEED_BD_559_01:#x} case={case} build failed: {e}"));
        assert_eq!(
            spread.event_count(),
            expected_distinct.len(),
            "seed={SEED_BD_559_01:#x} case={case} event_count mismatch on {spread:?}"
        );
        let rt_spread = BetweenSourceSpread::parse(&spread.encode())
            .unwrap_or_else(|e| panic!("seed={SEED_BD_559_01:#x} case={case} parse failed: {e}"));
        assert_eq!(
            rt_spread, spread,
            "seed={SEED_BD_559_01:#x} case={case} spread round-trip mismatch"
        );

        let rmse = (rng.next() % 1000) as f64 * 0.01;
        let bias = ((rng.next() % 1000) as f64 - 500.0) * 0.01;
        let max_abs = rmse + (rng.next() % 500) as f64 * 0.01;
        let residual = ModelResidual::new(
            format!("model_{case}"),
            format!("key_{case}"),
            rmse,
            bias,
            max_abs,
            1 + (rng.next() % 100),
        )
        .unwrap();
        assert_eq!(
            ModelResidual::parse(&residual.encode()).unwrap(),
            residual,
            "seed={SEED_BD_559_01:#x} case={case} residual round-trip mismatch"
        );

        let disc = UnresolvedDiscrepancy::new(
            format!("disc_{case}"),
            vec![Disagreement {
                event: pool[0],
                left: ExtractionOccurrenceId::from_full_bytes(rng.bytes32()),
                right: ExtractionOccurrenceId::from_full_bytes(rng.bytes32()),
            }],
            vec![format!("row_{case}")],
            format!("note_{case}"),
        )
        .unwrap();
        assert_eq!(
            UnresolvedDiscrepancy::parse(&disc.encode()).unwrap(),
            disc,
            "seed={SEED_BD_559_01:#x} case={case} discrepancy round-trip mismatch"
        );
        assert_eq!(disc.event_count(), 1);
    }

    let mut line = LogLine::check("BD-559.01", "spread/property/256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_BD_559_01}")));
    line.extra.push(("cases".into(), CASES.to_string()));
    assert!(line.render().is_ok());
}

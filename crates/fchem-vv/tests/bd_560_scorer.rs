//! BD-560.03: Scorer circularity refusal (`FCHEM-DATA-CIRCULAR-TARGET`), tautology round-trip
//! (`nu_e = 1002.27 mol/m^3` from `10 MPa` at `400 K`), single-counted shared-`T` residual SDs via
//! BD-452.02 (`0.20000` / `0.24993 MPa` vs naive `0.21208` / `0.22910 MPa`), shared calibration,
//! and 256-case random-graph + added-exogenous properties.

use fchem_claim::budget::UncertaintySourceId;
use fchem_packs::identity::{
    ChainRoot, DependenceGroupId, ExtractionOccurrenceId, PhysicalMeasurementEventId,
};
use fchem_vv::gauntlet::target_audit::{
    AuditEdge, AuditEdgeKind, AuditNode, AuditNodeRole, CODE_CIRCULAR_TARGET, ScoreScope,
    SharedExogenousResidualSpec, TargetAudit, TargetClass, TargetRoot, affine_modulus_from_nu_e,
    affine_nu_e_from_modulus, compile_shared_t_residual_budget, naive_double_counted_shared_t_sd,
    score_target,
};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::time::Instant;

const SEED_GRAPHS: u64 = 0xBD56_0003_2026_1220;
const SEED_EXO: u64 = 0xBD56_0003_A202_6122;

struct Rng(u64);
impl Rng {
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

fn id32(seed: u8, tag: u8) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[0] = seed;
    b[1] = tag;
    b
}

fn make_mixed_graph(
    tag: &str,
    seed: u8,
    has_tautology: bool,
    has_leakage: bool,
    has_cal: bool,
    has_exo: bool,
) -> TargetAudit {
    let grp = DependenceGroupId::from_full_bytes(id32(seed, 9));
    let ev = PhysicalMeasurementEventId::from_full_bytes(id32(seed, 1));
    let root = TargetRoot::Authenticated(ChainRoot::ReportedEvent {
        event: ev,
        occurrence: ExtractionOccurrenceId::from_full_bytes(id32(seed, 2)),
    });
    let mut nodes = vec![
        AuditNode {
            id: "target".to_owned(),
            role: AuditNodeRole::TargetObservable {
                label: "e-prime-400k".to_owned(),
            },
        },
        AuditNode {
            id: "provider".to_owned(),
            role: AuditNodeRole::EvaluatedProvider {
                label: "network-model".to_owned(),
            },
        },
    ];
    let mut edges = Vec::new();
    if has_tautology {
        nodes.push(AuditNode {
            id: "law-affine".to_owned(),
            role: AuditNodeRole::MeasurementEquation {
                label: "E = 3 nu_e R T".to_owned(),
            },
        });
        edges.push(AuditEdge {
            from: "law-affine".to_owned(),
            to: "target".to_owned(),
            kind: AuditEdgeKind::DerivesTarget,
        });
        edges.push(AuditEdge {
            from: "law-affine".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ProviderAssumesLaw,
        });
    }
    if has_leakage {
        nodes.push(AuditNode {
            id: "fit-proc".to_owned(),
            role: AuditNodeRole::FittedOrAssumedInput {
                label: "fit".to_owned(),
            },
        });
        edges.push(AuditEdge {
            from: "target".to_owned(),
            to: "fit-proc".to_owned(),
            kind: AuditEdgeKind::ConsumedInProviderFit,
        });
        edges.push(AuditEdge {
            from: "fit-proc".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::Feeds,
        });
    }
    if has_cal {
        nodes.push(AuditNode {
            id: "cal-shared".to_owned(),
            role: AuditNodeRole::CalibrationOrNuisance {
                source: UncertaintySourceId::new("cal:dma-loadcell").unwrap(),
            },
        });
        edges.push(AuditEdge {
            from: "cal-shared".to_owned(),
            to: "target".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        });
        edges.push(AuditEdge {
            from: "cal-shared".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        });
    }
    if has_exo {
        nodes.push(AuditNode {
            id: "exo-temp".to_owned(),
            role: AuditNodeRole::ExogenousCondition {
                label: "T=400+-2K".to_owned(),
                source: Some(UncertaintySourceId::new("thermometer:dma-400k").unwrap()),
            },
        });
        edges.push(AuditEdge {
            from: "exo-temp".to_owned(),
            to: "target".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        });
        edges.push(AuditEdge {
            from: "exo-temp".to_owned(),
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        });
    }
    let class = if has_tautology {
        TargetClass::IndirectUnderModel {
            equation: "E = 3 nu_e R T".to_owned(),
            assumptions: vec!["affine-rubber".to_owned()],
        }
    } else {
        TargetClass::IndependentEndpoint
    };
    TargetAudit::new(
        tag,
        class,
        root,
        Some(grp),
        vec![ev],
        false,
        nodes,
        edges,
        None,
    )
    .unwrap()
}

#[test]
fn shared_temperature_cancellation_requires_the_named_shared_input() {
    let mut spec = SharedExogenousResidualSpec {
        sigma_dma_mpa: 0.2,
        sigma_t_k: 2.0,
        slope_obs_mpa_per_k: 0.025,
        slope_pred_mpa_per_k: 0.025,
        temp_source_id: "thermometer:dma-400k".to_owned(),
        dma_source_id: "dma:noise".to_owned(),
    };
    let plain = make_mixed_graph("plain", 4, false, false, false, false);
    let ordinary = score_target(&plain, None).unwrap();
    assert_eq!(ordinary.scope, ScoreScope::Unconditional);
    assert!(ordinary.residual_sd_mpa.is_none());
    let refused = |audit: &TargetAudit, spec: &SharedExogenousResidualSpec| {
        let err = score_target(audit, Some(spec)).unwrap_err();
        assert!(err.reason.contains(&spec.temp_source_id));
        assert!(!err.repair.is_empty());
    };
    refused(&plain, &spec);
    let matched = make_mixed_graph("matched", 5, false, false, false, true);
    let verdict = score_target(&matched, Some(&spec)).unwrap();
    assert!(matches!(verdict.scope, ScoreScope::Conditional { .. }));
    assert!((verdict.residual_sd_mpa.unwrap() - 0.2).abs() < 1e-12);
    for excluded in [
        AuditEdgeKind::ConditionsTarget,
        AuditEdgeKind::ConditionsProvider,
    ] {
        let mut one_sided = matched.clone();
        one_sided.edges.retain(|edge| edge.kind != excluded);
        refused(&one_sided, &spec);
    }
    let mixed = make_mixed_graph("shared-cal", 7, false, false, true, true);
    assert!(score_target(&mixed, None).is_ok());
    assert!(score_target(&mixed, Some(&spec)).is_ok());
    for source in ["cal:dma-loadcell", "thermometer:dma-400k"] {
        let collision = SharedExogenousResidualSpec {
            dma_source_id: source.to_owned(),
            ..spec.clone()
        };
        let err = score_target(&mixed, Some(&collision)).unwrap_err();
        assert!(err.reason.contains(source));
        assert!(err.repair.contains("observation-only"));
    }
    let mut unnamed = matched.clone();
    for node in &mut unnamed.nodes {
        if let AuditNodeRole::ExogenousCondition { source, .. } = &mut node.role {
            *source = None;
        }
    }
    refused(&unnamed, &spec);
    spec.temp_source_id = "thermometer:other".to_owned();
    refused(&matched, &spec);
    let calibration = make_mixed_graph("calibration", 6, false, false, true, false);
    spec.temp_source_id = "cal:dma-loadcell".to_owned();
    refused(&calibration, &spec);
}

#[test]
fn bd_560_03_unit_tautology_leakage_refusal_and_exact_shared_t_derivations() {
    let started = Instant::now();

    // 1. Tautology and TrainTestLeakage each refuse FCHEM-DATA-CIRCULAR-TARGET.
    let taut = make_mixed_graph("taut", 1, true, false, false, false);
    let err_t = score_target(&taut, None).expect_err("Tautology must refuse");
    assert_eq!(err_t.code, Some(CODE_CIRCULAR_TARGET));

    let leak = make_mixed_graph("leak", 2, false, true, false, false);
    let err_l = score_target(&leak, None).expect_err("TrainTestLeakage must refuse");
    assert_eq!(err_l.code, Some(CODE_CIRCULAR_TARGET));

    // 2. Tautology arithmetic (§34.7): E' = 10 MPa at T = 400 K -> nu_e = 1,002.27 mol/m^3, round-trip 10 MPa exactly.
    let nu_e = affine_nu_e_from_modulus(10.0, 400.0);
    assert!(
        (nu_e - 1002.27).abs() < 0.005,
        "expected nu_e ~= 1002.27 mol/m^3, got {nu_e}"
    );
    let e_roundtrip = affine_modulus_from_nu_e(nu_e, 400.0);
    assert!(
        (e_roundtrip - 10.0).abs() <= 1e-12,
        "expected exact 10 MPa round-trip, got {e_roundtrip}"
    );

    // 3. Shared-T derivation via BD-452.02 joint uncertainty graph (§34.7):
    // nu_recipe = 1,000 mol/m^3 -> slope_pred = 3 * 1000 * R * 1e-6 = 0.024943387854 MPa/K.
    let slope_pred: f64 = 3.0 * 1000.0 * 8.314_462_618 * 1.0e-6;
    assert!((slope_pred - 0.024_943_f64).abs() < 1e-6);

    // Matching rubbery slope: single-counted residual SD = 0.20000 MPa (naive 0.21208 rejected).
    let shared_t_audit = make_mixed_graph("shared-t-matching", 3, false, false, false, true);
    let spec_match = SharedExogenousResidualSpec {
        sigma_dma_mpa: 0.20,
        sigma_t_k: 2.0,
        slope_obs_mpa_per_k: slope_pred,
        slope_pred_mpa_per_k: slope_pred,
        temp_source_id: "thermometer:dma-400k".to_owned(),
        dma_source_id: "dma:noise".to_owned(),
    };
    let verdict_match =
        score_target(&shared_t_audit, Some(&spec_match)).expect("shared-T must be accepted");
    assert!(matches!(verdict_match.scope, ScoreScope::Conditional { .. }));
    let sd_match = verdict_match.residual_sd_mpa.expect("residual SD computed");
    let naive_match = naive_double_counted_shared_t_sd(0.20, 2.0, slope_pred, slope_pred);
    assert!(
        (sd_match - 0.20000).abs() < 1e-5,
        "matching-slope SD={sd_match:.5} expected 0.20000 (naive={naive_match:.5})"
    );
    assert!(
        (naive_match - 0.21208).abs() < 1e-5 && (sd_match - naive_match).abs() > 0.01,
        "naive double-count {naive_match:.5} must differ from honest {sd_match:.5}"
    );

    // Opposite slope (-0.05 MPa/K): single-counted residual SD = 0.24993 MPa (naive 0.22910 rejected).
    let b_opp = compile_shared_t_residual_budget(
        0.20,
        2.0,
        -0.05,
        slope_pred,
        "thermometer:dma-400k",
        "dma:noise",
    )
    .expect("opposite-slope budget compiles");
    let sd_opp = b_opp.standard_sd().expect("standard SD");
    let naive_opp = naive_double_counted_shared_t_sd(0.20, 2.0, -0.05, slope_pred);
    assert!(
        (sd_opp - 0.24993).abs() < 1e-5,
        "opposite-slope SD={sd_opp:.5} expected 0.24993 (naive={naive_opp:.5})"
    );
    assert!(
        (naive_opp - 0.22910).abs() < 1e-5 && (sd_opp - naive_opp).abs() > 0.02,
        "naive opposite-slope {naive_opp:.5} must differ from honest {sd_opp:.5}"
    );

    // 4. Shared calibration (CommonMeasurementError) accepted with conditional scope.
    let shared_cal = make_mixed_graph("shared-cal", 4, false, false, true, false);
    let v_cal = score_target(&shared_cal, None).expect("shared calibration must be accepted");
    match &v_cal.scope {
        ScoreScope::Conditional { shared_sources, .. } => {
            assert_eq!(shared_sources.len(), 1);
            assert_eq!(shared_sources[0].as_str(), "cal:dma-loadcell");
        }
        other => panic!("expected Conditional scope for shared calibration, got {other:?}"),
    }

    let mut line = LogLine::check("BD-560.03", "shared-t-unit", started);
    line.inputs
        .push(("fixture".into(), b3(shared_t_audit.encode().as_bytes())));
    line.extra
        .push(("residual_sd_matching_mpa".into(), json_f64(sd_match)));
    line.extra
        .push(("residual_sd_opposite_mpa".into(), json_f64(sd_opp)));
    assert!(line.render().is_ok());
}

#[test]
fn bd_560_03_property_random_graphs_and_added_exogenous_never_refuses_256_cases() {
    const CASES: usize = 256;
    let started = Instant::now();

    let mut rng = Rng(SEED_GRAPHS);
    for case in 0..CASES {
        let has_taut = rng.below(2) == 1;
        let has_leak = rng.below(2) == 1;
        let has_cal = rng.below(2) == 1;
        let has_exo = rng.below(2) == 1;
        let audit = make_mixed_graph(
            &format!("rand-{case}"),
            (case as u8).wrapping_add(1),
            has_taut,
            has_leak,
            has_cal,
            has_exo,
        );
        let res = score_target(&audit, None);
        if has_taut || has_leak {
            let err = res.expect_err(&format!(
                "seed={SEED_GRAPHS:#x} case={case} circular graph must refuse: {audit:?}"
            ));
            assert_eq!(
                err.code,
                Some(CODE_CIRCULAR_TARGET),
                "seed={SEED_GRAPHS:#x} case={case} wrong code {err:?}"
            );
        } else {
            assert!(
                res.is_ok(),
                "seed={SEED_GRAPHS:#x} case={case} non-circular graph must accept: {audit:?} got {res:?}"
            );
        }
    }

    // Adding a SharedExogenousCondition with covariance never turns an accepted target into a refusal.
    let mut rng_e = Rng(SEED_EXO);
    for case in 0..CASES {
        let has_cal = rng_e.below(2) == 1;
        let base = make_mixed_graph(
            &format!("exo-base-{case}"),
            (case as u8).wrapping_add(1),
            false,
            false,
            has_cal,
            false,
        );
        assert!(score_target(&base, None).is_ok());

        let mut nodes = base.nodes.clone();
        let mut edges = base.edges.clone();
        let exo_id = format!("added-exo-{case}");
        nodes.push(AuditNode {
            id: exo_id.clone(),
            role: AuditNodeRole::ExogenousCondition {
                label: format!("geom-or-T-{case}"),
                source: Some(UncertaintySourceId::new(&format!("exo:shared:{case}")).unwrap()),
            },
        });
        edges.push(AuditEdge {
            from: exo_id.clone(),
            to: "target".to_owned(),
            kind: AuditEdgeKind::ConditionsTarget,
        });
        edges.push(AuditEdge {
            from: exo_id,
            to: "provider".to_owned(),
            kind: AuditEdgeKind::ConditionsProvider,
        });
        let with_exo = TargetAudit::new(
            base.target_id.clone(),
            base.target_class.clone(),
            base.root.clone(),
            Some(base.dependence_group),
            base.events.clone(),
            false,
            nodes,
            edges,
            None,
        )
        .unwrap();
        let verdict = score_target(&with_exo, None).unwrap_or_else(|e| {
            panic!("seed={SEED_EXO:#x} case={case} added shared exogenous turned accept into refusal: {e}\n{with_exo:?}")
        });
        assert!(matches!(verdict.scope, ScoreScope::Conditional { .. }));
    }

    let mut line = LogLine::check("BD-560.03", "scorer-properties-256", started);
    line.inputs
        .push(("seed".into(), format!("seed:{SEED_GRAPHS}")));
    line.inputs
        .push(("exo_seed".into(), b3(format!("seed:{SEED_EXO:#x}").as_bytes())));
    assert!(line.render().is_ok());
}

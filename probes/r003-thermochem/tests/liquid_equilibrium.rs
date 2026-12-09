#![forbid(unsafe_code)]

#[path = "../examples/support/liquid_equilibrium.rs"]
mod liquid_equilibrium;
#[path = "../examples/support/liquid_mix.rs"]
mod liquid_mix;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use liquid_equilibrium::{LLE_AUDIT_TOLERANCE, LleControls, evaluate};
use liquid_mix::{BinaryLiquid, LiquidMixSpec, LiquidModel};

fn nrtl() -> LiquidMixSpec {
    LiquidMixSpec {
        species: vec!["A".into(), "B".into()],
        mole_fractions: vec![0.5, 0.5],
        temperature_k: 310.0,
        temperature_range_k: [280.0, 400.0],
        model: LiquidModel::Nrtl {
            a: vec![0.0, 2.0, 3.0, 0.0],
            b_k: vec![0.0; 4],
            alpha: vec![0.0, 0.2, 0.2, 0.0],
        },
    }
}

fn uniquac() -> LiquidMixSpec {
    let mut spec = nrtl();
    spec.model = LiquidModel::Uniquac {
        a: vec![0.0, -2.5, -2.0, 0.0],
        b_k: vec![0.0; 4],
        r: vec![1.2, 2.0],
        q: vec![1.1, 1.7],
        q_prime: None,
    };
    spec
}

fn equivalent_regular(chi: f64) -> LiquidMixSpec {
    let mut spec = nrtl();
    spec.model = LiquidModel::Nrtl {
        a: vec![0.0, 0.5 * chi, 0.5 * chi, 0.0],
        b_k: vec![0.0; 4],
        alpha: vec![0.0; 4],
    };
    spec
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance,
        "{a:e} != {b:e}, tolerance {tolerance:e}"
    );
}

fn permuted(spec: &LiquidMixSpec) -> LiquidMixSpec {
    let mut result = spec.clone();
    result.species.reverse();
    result.mole_fractions.reverse();
    let matrix = |m: &Vec<f64>| vec![m[3], m[2], m[1], m[0]];
    result.model = match &spec.model {
        LiquidModel::Nrtl { a, b_k, alpha } => LiquidModel::Nrtl {
            a: matrix(a),
            b_k: matrix(b_k),
            alpha: matrix(alpha),
        },
        LiquidModel::Uniquac {
            a,
            b_k,
            r,
            q,
            q_prime,
        } => LiquidModel::Uniquac {
            a: matrix(a),
            b_k: matrix(b_k),
            r: r.iter().rev().copied().collect(),
            q: q.iter().rev().copied().collect(),
            q_prime: q_prime.as_ref().map(|v| v.iter().rev().copied().collect()),
        },
        other => other.clone(),
    };
    result
}

#[test]
fn asymmetric_models_resolve_real_demixing_with_independent_component_audits() {
    for spec in [nrtl(), uniquac()] {
        let report = evaluate(&spec, &LleControls::default(), || false).unwrap();
        assert_eq!(report.phases.len(), 2);
        assert_eq!(report.tie_lines.len(), 1);
        assert_eq!(report.spinodal_points.len(), 2);
        assert!(report.gibbs_change_over_rt < -1e-4);
        let tie = &report.tie_lines[0];
        assert!(tie.upper_x - tie.lower_x > 0.05);
        assert!(tie.lower_x < report.spinodal_points[0]);
        assert!(report.spinodal_points[0] < report.spinodal_points[1]);
        assert!(report.spinodal_points[1] < tie.upper_x);
        assert!(tie.chemical_potential_residual_over_rt <= LLE_AUDIT_TOLERANCE);
        assert!(tie.common_tangent_residual_over_rt <= LLE_AUDIT_TOLERANCE);
        assert!(tie.minimum_sampled_support_distance_over_rt >= -LLE_AUDIT_TOLERANCE);
        let model = BinaryLiquid::new(&spec).unwrap();
        let left = model.at(tie.lower_x).unwrap();
        let right = model.at(tie.upper_x).unwrap();
        for i in 0..2 {
            close(
                left.chemical_potentials_over_rt[i].unwrap(),
                right.chemical_potentials_over_rt[i].unwrap(),
                1e-10,
            );
            close(
                report
                    .phases
                    .iter()
                    .map(|p| p.fraction_of_total_moles * p.mole_fractions[i])
                    .sum(),
                spec.mole_fractions[i],
                1e-14,
            );
        }
        assert!(!report.homogeneous_allowed(&model.at(0.5).unwrap()));
        assert!(report.homogeneous_allowed(&left));
        assert!(report.homogeneous_allowed(&right));
        let parsed = mini_json::parse_json(&report.to_json()).unwrap();
        assert_eq!(
            parsed
                .get("admitted")
                .and_then(mini_json::JsonValue::as_bool),
            Some(false)
        );
        assert!(
            parsed
                .get("stability_evidence")
                .and_then(mini_json::JsonValue::as_str)
                .unwrap()
                .contains("no global-minimum certificate")
        );
    }
}

#[test]
fn regular_limit_matches_an_independent_existing_owner_coexistence() {
    let spec = equivalent_regular(3.0);
    let report = evaluate(&spec, &LleControls::default(), || false).unwrap();
    let mut regular = spec.clone();
    regular.model = LiquidModel::Regular {
        chi_constant: 3.0,
        chi_inverse_k: 0.0,
    };
    let reference = liquid_mix::evaluate(&regular, || false)
        .unwrap()
        .equilibrium
        .unwrap();
    let exact = reference.coexistence.unwrap();
    close(
        report.tie_lines[0].lower_x,
        exact.lower_mole_fractions[0],
        1e-10,
    );
    close(
        report.tie_lines[0].upper_x,
        exact.upper_mole_fractions[0],
        1e-10,
    );
    for (actual, expected) in report
        .spinodal_points
        .iter()
        .zip(exact.spinodal_mole_fraction_a)
    {
        close(*actual, expected, 1e-10);
    }
    for (actual, expected) in report.phases.iter().zip(reference.phases) {
        close(
            actual.fraction_of_total_moles,
            expected.fraction_of_total_moles,
            1e-10,
        );
    }
}

#[test]
fn locally_convex_metastable_feed_splits_by_the_global_screen_witness() {
    let spec = nrtl();
    let baseline = evaluate(&spec, &LleControls::default(), || false).unwrap();
    let lower = baseline.tie_lines[0].lower_x;
    let spinodal = baseline.spinodal_points[0];
    let x = 0.5 * (lower + spinodal);
    let mut metastable = spec.clone();
    metastable.mole_fractions = vec![x, 1.0 - x];
    let report = evaluate(&metastable, &LleControls::default(), || false).unwrap();
    assert!(
        BinaryLiquid::new(&metastable)
            .unwrap()
            .at(x)
            .unwrap()
            .thermodynamic_factor
            > 0.0
    );
    assert_eq!(report.feed_classification, "metastable_feed");
    assert_eq!(report.phases.len(), 2);
    assert!(report.gibbs_change_over_rt < 0.0);
}

#[test]
fn outside_and_pure_feeds_preserve_inventory_without_erasing_binodals() {
    let spec = nrtl();
    let baseline = evaluate(&spec, &LleControls::default(), || false).unwrap();
    for x in [0.0, 0.5 * baseline.tie_lines[0].lower_x, 1.0] {
        let mut case = spec.clone();
        case.mole_fractions = vec![x, 1.0 - x];
        let report = evaluate(&case, &LleControls::default(), || false).unwrap();
        assert_eq!(report.phases.len(), 1);
        assert_eq!(report.phases[0].mole_fractions, [x, 1.0 - x]);
        assert_eq!(report.tie_lines.len(), 1);
        close(report.gibbs_change_over_rt, 0.0, 0.0);
        assert!(report.homogeneous_allowed(&BinaryLiquid::new(&case).unwrap().at(x).unwrap()));
    }
}

#[test]
fn ideal_and_critical_controls_do_not_invent_nontrivial_splits() {
    for x in [0.0, 0.2, 0.5, 1.0] {
        let mut ideal = equivalent_regular(0.0);
        ideal.mole_fractions = vec![x, 1.0 - x];
        let report = evaluate(&ideal, &LleControls::default(), || false).unwrap();
        assert_eq!(report.phases.len(), 1);
        assert!(report.tie_lines.is_empty());
        assert!(report.spinodal_points.is_empty());
        if x == 0.0 || x == 1.0 {
            assert!(report.minimum_sampled_support_distance_over_rt.is_none());
        }
    }
    let error = evaluate(&equivalent_regular(2.0), &LleControls::default(), || false).unwrap_err();
    assert_eq!(error.code, "FCHEM-PHASE-UNRESOLVED");
    let error = evaluate(
        &equivalent_regular(2.0 + 1e-8),
        &LleControls::default(),
        || false,
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-PHASE-UNRESOLVED");
}

#[test]
fn canonical_component_permutation_and_grid_refinement_preserve_coexistence() {
    for spec in [nrtl(), uniquac()] {
        let first = evaluate(&spec, &LleControls::default(), || false).unwrap();
        let permutation = evaluate(&permuted(&spec), &LleControls::default(), || false).unwrap();
        assert_eq!(first.to_json(), permutation.to_json());
        let mut controls = LleControls::default();
        controls.screen_intervals *= 2;
        let fine = evaluate(&spec, &controls, || false).unwrap();
        assert_eq!(first.tie_lines.len(), fine.tie_lines.len());
        for (a, b) in first.tie_lines.iter().zip(&fine.tie_lines) {
            close(a.lower_x, b.lower_x, 1e-9);
            close(a.upper_x, b.upper_x, 1e-9);
        }
        assert!(fine.stats.maximum_screen_spacing < first.stats.maximum_screen_spacing);
    }
}

#[test]
fn bad_domains_and_work_caps_refuse_without_partial_phase_results() {
    let mut invalid = nrtl();
    invalid.mole_fractions = vec![0.4, 0.4];
    assert_eq!(
        evaluate(&invalid, &LleControls::default(), || false)
            .unwrap_err()
            .code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    assert_eq!(
        evaluate(&nrtl(), &LleControls::default(), || true)
            .unwrap_err()
            .code,
        "FCHEM-WK-BUDGET"
    );
    let mut controls = LleControls::default();
    controls.max_evaluations = 1;
    assert_eq!(
        evaluate(&nrtl(), &controls, || false).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    controls = LleControls::default();
    controls.max_wall_seconds = 1e-100;
    assert_eq!(
        evaluate(&nrtl(), &controls, || false).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    controls.screen_intervals = 2;
    assert_eq!(
        evaluate(&nrtl(), &controls, || false).unwrap_err().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
}

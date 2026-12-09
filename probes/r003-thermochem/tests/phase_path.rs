#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;
#[path = "../examples/support/phase_flash.rs"]
mod phase_flash;
#[path = "../examples/support/phase_path.rs"]
mod phase_path;

use phase_flash::{FlashComponent, FlashSpec};
use phase_path::{PressurePathControls, PressurePathSpec, evaluate};

// Parameter values copied from the unchanged pinned owner's existing PR tests.
// They define mathematical fixtures, not independently admitted fluid evidence.
fn binary(temperature_k: f64, pressures_pa: Vec<f64>) -> PressurePathSpec {
    PressurePathSpec {
        flash: FlashSpec {
            components: vec![
                FlashComponent { id: "CH4".into(), mole_fraction: 0.5, critical_temperature_k: 190.564, critical_pressure_pa: 4.5992e6, acentric_factor: 0.01142, molar_mass_kg_mol: 0.016_042_46 },
                FlashComponent { id: "C2H6".into(), mole_fraction: 0.5, critical_temperature_k: 305.322, critical_pressure_pa: 4.8722e6, acentric_factor: 0.0995, molar_mass_kg_mol: 0.030_069_04 },
            ],
            temperature_k, pressure_pa: pressures_pa[0], temperature_range_k: [100.0,500.0], pressure_range_pa: [1e4,2e7],
            binary_interaction: vec![vec![0.0,0.0],vec![0.0,0.0]],
            parameter_source: "Synthetic request using pinned dca8bbb841e4f1303660983800cd6b8f6343fa16 PR test constants; no empirical admission".into(),
        },
        pressures_pa, controls: PressurePathControls::default(),
    }
}
fn pure(temperature_k: f64, pressures_pa: Vec<f64>) -> PressurePathSpec {
    let mut spec = binary(temperature_k, pressures_pa);
    spec.flash.components.truncate(1);
    spec.flash.components[0].mole_fraction = 1.0;
    spec.flash.binary_interaction = vec![vec![0.0]];
    spec
}
fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a:e} != {b:e}");
}

#[test]
fn independent_pr_states_witness_liquid_dropout_rising_then_falling() {
    let spec = binary(267.5, vec![6.55e6, 6.50e6, 6.45e6]);
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.requested_points, 3);
    assert_eq!(report.evaluations, 3);
    assert_eq!(report.unresolved_points, 0);
    assert_eq!(report.dropout_witnesses.len(), 1);
    assert!(report.transition_brackets.is_empty());
    let witness = &report.dropout_witnesses[0];
    assert_eq!(witness.point_indices, [0, 1, 2]);
    assert_eq!(witness.pressures_pa, [6.55e6, 6.50e6, 6.45e6]);
    for (actual, expected) in witness.liquid_fractions.iter().zip([
        0.1439919639178564,
        0.14479614106542527,
        0.14268039540294852,
    ]) {
        close(*actual, expected, 2e-8);
    }
    assert!(witness.rise > 1e-4 && witness.fall > 1e-4);
    assert!(report.audit.maximum_material_residual < 1e-10);
    assert!(report.audit.maximum_log_fugacity_residual.unwrap() < 1e-10);
    assert!(report.audit.maximum_rachford_rice_residual.unwrap() < 1e-10);
    for (i, point) in report.points.iter().enumerate() {
        assert_eq!(point.requested_index, Some(i));
        let state = point.result.as_ref().unwrap();
        assert_eq!(state.phase_count, 2);
        let beta = state.vapor_fraction_mol.unwrap();
        for j in 0..state.spec.components.len() {
            let x = state.liquid.as_ref().unwrap().mole_fractions[j];
            let y = state.vapor.as_ref().unwrap().mole_fractions[j];
            close(
                (1.0 - beta) * x + beta * y,
                state.spec.components[j].mole_fraction,
                1e-10,
            );
        }
    }
    let json = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(json.get("claim_class").unwrap().as_str(), Some("Estimated"));
    assert_eq!(
        json.get("sampling_status").unwrap().as_str(),
        Some("all_sampled_states_resolved")
    );
    assert!(
        json.get("dropout_interpretation")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("neither the mixture critical temperature")
    );
}

#[test]
fn reversed_path_preserves_states_and_uses_decreasing_pressure_for_dropout_witnesses() {
    let descending = binary(267.5, vec![6.55e6, 6.50e6, 6.45e6]);
    let mut ascending = descending.clone();
    ascending.pressures_pa.reverse();
    ascending.flash.pressure_pa = ascending.pressures_pa[0];
    let down = evaluate(&descending, || false).unwrap();
    let up = evaluate(&ascending, || false).unwrap();
    assert_ne!(
        descending.canonical_json().unwrap(),
        ascending.canonical_json().unwrap()
    );
    assert_eq!(up.dropout_witnesses.len(), 1);
    assert_eq!(up.dropout_witnesses[0].point_indices, [2, 1, 0]);
    assert_eq!(
        up.dropout_witnesses[0].pressures_pa,
        down.dropout_witnesses[0].pressures_pa
    );
    assert_eq!(
        up.dropout_witnesses[0].liquid_fractions,
        down.dropout_witnesses[0].liquid_fractions
    );
    for (a, b) in up.points.iter().zip(down.points.iter().rev()) {
        assert_eq!(a.result, b.result);
    }
}

#[test]
fn transition_refinement_retains_actual_states_and_reports_its_stopping_resolution() {
    let mut coarse = binary(220.0, vec![3e6, 1e6, 1e5]);
    coarse.controls.boundary_refinements = 0;
    let baseline = evaluate(&coarse, || false).unwrap();
    assert_eq!(baseline.points[0].phase_count(), Some(2));
    assert_eq!(baseline.points.last().unwrap().phase_count(), Some(1));
    assert!(!baseline.transition_brackets.is_empty());
    assert!(
        baseline
            .transition_brackets
            .iter()
            .all(|b| b.stop_reason == "refinement_limit" && b.refinement_evaluations == 0)
    );
    let mut refined = coarse.clone();
    refined.controls.boundary_refinements = 4;
    let result = evaluate(&refined, || false).unwrap();
    assert!(result.evaluations > baseline.evaluations);
    assert_eq!(result.points.len(), result.evaluations);
    assert!(
        result
            .points
            .windows(2)
            .all(|w| w[0].pressure_pa > w[1].pressure_pa)
    );
    for (a, b) in result
        .transition_brackets
        .iter()
        .zip(&baseline.transition_brackets)
    {
        assert!(a.relative_pressure_width <= b.relative_pressure_width);
        assert!(a.phase_counts[0] != a.phase_counts[1]);
        assert!(a.refinement_evaluations <= 4);
        assert!(matches!(
            a.stop_reason,
            "refinement_limit"
                | "pressure_tolerance"
                | "unresolved_midpoint"
                | "floating_point_resolution"
        ));
        for (p, n) in a.pressures_pa.iter().zip(a.phase_counts) {
            assert_eq!(
                result
                    .points
                    .iter()
                    .find(|s| s.pressure_pa == *p)
                    .unwrap()
                    .phase_count(),
                Some(n)
            );
        }
    }
    for point in result.points.iter().filter(|p| p.requested_index.is_some()) {
        assert_eq!(
            point.result,
            baseline.points[point.requested_index.unwrap()].result
        );
    }
}

#[test]
fn pure_pt_underdetermination_remains_an_explicit_gap_without_false_phase_amounts() {
    // Independently retained saturation pressure from the owner's Maxwell-area test.
    let spec = pure(150.0, vec![5e5, 1_047_062.532_316_561_1, 2e6]);
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.points.len(), 3);
    assert_eq!(report.unresolved_points, 1);
    let middle = &report.points[1];
    assert_eq!(
        middle.result.as_ref().unwrap_err().code,
        "FCHEM-PHASE-PT-UNDERDETERMINED"
    );
    assert_eq!(middle.phase_count(), None);
    assert_eq!(middle.liquid_fraction_mol(), None);
    assert!(
        report
            .points
            .iter()
            .all(|p| p.liquid_fraction_mol().is_none())
    );
    assert!(report.transition_brackets.is_empty());
    assert!(report.dropout_witnesses.is_empty());
    assert!(report.audit.maximum_log_fugacity_residual.is_none());
    let value = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(
        value.get("sampling_status").unwrap().as_str(),
        Some("partial_unresolved")
    );
    let json_point = &value.get("points").unwrap().as_arr().unwrap()[1];
    assert_eq!(
        json_point.get("equilibrium"),
        Some(&mini_json::JsonValue::Null)
    );
    assert_eq!(
        json_point.get("liquid_fraction_mol"),
        Some(&mini_json::JsonValue::Null)
    );
    assert!(
        json_point
            .get("refusal")
            .unwrap()
            .get("fix")
            .unwrap()
            .as_str()
            .unwrap()
            .contains("additional volume or energy constraint")
    );
}

#[test]
fn homogeneous_paths_preserve_null_phase_fractions_and_optional_audits() {
    let spec = pure(300.0, vec![1e5, 1e6, 1e7]);
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.resolved_points, 3);
    assert_eq!(report.unresolved_points, 0);
    assert!(
        report
            .points
            .iter()
            .all(|p| p.phase_count() == Some(1) && p.liquid_fraction_mol().is_none())
    );
    assert!(report.dropout_witnesses.is_empty());
    assert!(report.transition_brackets.is_empty());
    assert!(report.audit.maximum_log_fugacity_residual.is_none());
    assert!(report.audit.maximum_relative_fugacity_residual.is_none());
    assert!(report.audit.maximum_rachford_rice_residual.is_none());
}

#[test]
fn canonical_identity_preserves_component_axes_and_binds_source_path_and_controls() {
    let spec = binary(267.5, vec![6.55e6, 6.50e6, 6.45e6]);
    let mut permuted = spec.clone();
    permuted.flash.components.reverse();
    permuted.flash.binary_interaction.reverse();
    for row in &mut permuted.flash.binary_interaction {
        row.reverse();
    }
    assert_eq!(
        spec.canonical_json().unwrap(),
        permuted.canonical_json().unwrap()
    );
    assert_eq!(
        evaluate(&spec, || false).unwrap().to_json(),
        evaluate(&permuted, || false).unwrap().to_json()
    );
    let original = spec.canonical_json().unwrap();
    let mut changed = spec.clone();
    changed
        .flash
        .parameter_source
        .push_str("; revised source declaration");
    assert_ne!(original, changed.canonical_json().unwrap());
    let mut changed = spec.clone();
    changed.controls.boundary_refinements += 1;
    assert_ne!(original, changed.canonical_json().unwrap());
    let mut changed = spec.clone();
    changed.pressures_pa[1] += 1.0;
    assert_ne!(original, changed.canonical_json().unwrap());
}

#[test]
fn invalid_path_inputs_and_shared_budget_refuse_before_an_incomplete_success() {
    let spec = binary(267.5, vec![6.55e6, 6.50e6, 6.45e6]);
    for pressures in [
        vec![6.55e6, 6.5e6],
        vec![6.55e6, 6.5e6, 6.5e6],
        vec![6.55e6, 6.4e6, 6.5e6],
    ] {
        let mut invalid = spec.clone();
        invalid.pressures_pa = pressures;
        assert_eq!(
            evaluate(&invalid, || false).unwrap_err().code,
            "FCHEM-IO-SCHEMA-INVALID"
        );
    }
    for p in [f64::NAN, f64::INFINITY, 0.0, -1.0, 3e7] {
        let mut invalid = spec.clone();
        invalid.pressures_pa[1] = p;
        assert_eq!(
            evaluate(&invalid, || false).unwrap_err().code,
            "FCHEM-CLM-OUT-OF-REGIME"
        );
    }
    let mut mismatch = spec.clone();
    mismatch.flash.pressure_pa += 1.0;
    assert_eq!(
        evaluate(&mismatch, || false).unwrap_err().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let mut limited = spec.clone();
    limited.controls.max_evaluations = 1;
    assert_eq!(
        evaluate(&limited, || false).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    assert_eq!(
        evaluate(&spec, || true).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    let mut invalid = spec.clone();
    invalid.controls.max_wall_seconds = f64::NAN;
    assert_eq!(
        evaluate(&invalid, || false).unwrap_err().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let mut bounded_refinement = binary(220.0, vec![3e6, 1e6, 1e5]);
    bounded_refinement.controls.max_evaluations = 3;
    assert_eq!(
        evaluate(&bounded_refinement, || false).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
}

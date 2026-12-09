#![forbid(unsafe_code)]

#[path = "../examples/support/mini_json.rs"]
mod mini_json;
#[path = "../examples/support/phase_flash.rs"]
mod phase_flash;

use mini_json::{JsonValue, parse_json};
use phase_flash::{FlashComponent, FlashReport, FlashSpec, evaluate};

// Caller-encoded fixtures from the pinned owner's flash.rs, saturation/tests.rs
// and peng_robinson.rs tests, not parameters admitted as measured evidence.
// Upstream pin: dca8bbb841e4f1303660983800cd6b8f6343fa16.
fn methane(x: f64) -> FlashComponent {
    FlashComponent {
        id: "CH4".into(),
        mole_fraction: x,
        critical_temperature_k: 190.564,
        critical_pressure_pa: 4.5992e6,
        acentric_factor: 0.01142,
        molar_mass_kg_mol: 0.016_042_46,
    }
}

fn ethane(x: f64) -> FlashComponent {
    FlashComponent {
        id: "C2H6".into(),
        mole_fraction: x,
        critical_temperature_k: 305.322,
        critical_pressure_pa: 4.8722e6,
        acentric_factor: 0.0995,
        molar_mass_kg_mol: 0.030_069_04,
    }
}

fn carbon_dioxide(x: f64) -> FlashComponent {
    FlashComponent {
        id: "CO2".into(),
        mole_fraction: x,
        critical_temperature_k: 304.1282,
        critical_pressure_pa: 7.3773e6,
        acentric_factor: 0.22394,
        molar_mass_kg_mol: 0.044_009_5,
    }
}

fn binary() -> FlashSpec {
    FlashSpec {
        components: vec![methane(0.5), ethane(0.5)],
        temperature_k: 220.0,
        pressure_pa: 3e6,
        // These are test-request domains, not claims of parameter accuracy.
        temperature_range_k: [100.0, 500.0],
        pressure_range_pa: [1e4, 2e7],
        binary_interaction: vec![vec![0.0, 0.0], vec![0.0, 0.0]],
        parameter_source: "caller test: pinned fs-thermochem PR fixtures".into(),
    }
}

fn pure(t: f64, p: f64) -> FlashSpec {
    let mut spec = binary();
    spec.components = vec![methane(1.0)];
    spec.binary_interaction = vec![vec![0.0]];
    spec.temperature_k = t;
    spec.pressure_pa = p;
    spec
}

fn index(report: &FlashReport, id: &str) -> usize {
    report
        .spec
        .components
        .iter()
        .position(|c| c.id == id)
        .unwrap()
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual={actual:.17e}, expected={expected:.17e}, tolerance={tolerance:e}"
    );
}

fn permuted(spec: &FlashSpec, order: &[usize]) -> FlashSpec {
    let mut out = spec.clone();
    out.components = order.iter().map(|i| spec.components[*i].clone()).collect();
    out.binary_interaction = order
        .iter()
        .map(|i| {
            order
                .iter()
                .map(|j| spec.binary_interaction[*i][*j])
                .collect()
        })
        .collect();
    out
}

#[test]
fn binary_split_matches_owner_reference_and_independent_audits() {
    let result = evaluate(&binary(), || false).unwrap();
    assert_eq!(result.phase_count, 2);
    assert_eq!(result.phase_status, "two_phase");
    assert!(result.homogeneous.is_none());
    close(
        result.vapor_fraction_mol.unwrap(),
        0.302_585_915_664_206_8,
        2e-8,
    );
    let ch4 = index(&result, "CH4");
    close(
        result.liquid.as_ref().unwrap().mole_fractions[ch4],
        0.364_782_477_310_312_44,
        2e-8,
    );
    close(
        result.vapor.as_ref().unwrap().mole_fractions[ch4],
        0.811_655_631_974_075_9,
        2e-8,
    );
    assert!(result.instability_witness_seed.is_some());
    assert!(
        result
            .stability_trials
            .iter()
            .any(|t| t.tangent_plane_distance_over_rt < -1e-3)
    );
    assert!(result.audit.maximum_material_residual < 1e-10);
    assert!(result.audit.maximum_log_fugacity_residual.unwrap() < 1e-10);
    assert!(result.audit.maximum_relative_fugacity_residual.unwrap() < 1e-10);
    assert!(result.audit.rachford_rice_residual.unwrap() < 1e-10);
    assert!(result.audit.gibbs_change_over_rt.unwrap() < 0.0);
    assert!(result.audit.phase_separation_inf.unwrap() > 1e-6);
    assert!(result.audit.maximum_tpd_recompute_residual < 1e-10);
    assert_eq!(result.independent_audit_eos_evaluations, 5);
    assert!(result.source_eos_evaluation_upper_bound <= 1283);
}

#[test]
fn eos_split_is_recovered_beyond_the_wilson_dew_bracket() {
    let mut spec = binary();
    spec.components[0].mole_fraction = 0.028;
    spec.components[1].mole_fraction = 0.972;
    spec.temperature_k = 240.0;
    spec.pressure_pa = 1e6;
    let result = evaluate(&spec, || false).unwrap();
    let ch4 = index(&result, "CH4");
    close(
        result.vapor_fraction_mol.unwrap(),
        0.944_293_039_078_447,
        2e-8,
    );
    close(
        result.liquid.as_ref().unwrap().mole_fractions[ch4],
        0.003_716_176_809_946_948,
        2e-8,
    );
    close(
        result.vapor.as_ref().unwrap().mole_fractions[ch4],
        0.029_432_582_824_918_83,
        2e-8,
    );
    assert!(result.audit.maximum_material_residual < 1e-10);
    assert!(result.audit.maximum_log_fugacity_residual.unwrap() < 1e-10);
}

#[test]
fn screened_homogeneous_binary_has_no_invented_beta_or_phase_label() {
    let mut spec = binary();
    spec.temperature_k = 400.0;
    spec.pressure_pa = 1e5;
    let result = evaluate(&spec, || false).unwrap();
    assert_eq!(result.phase_count, 1);
    assert_eq!(result.phase_status, "homogeneous_screened");
    assert!(result.vapor_fraction_mol.is_none());
    assert!(result.homogeneous.is_some());
    assert!(result.liquid.is_none() && result.vapor.is_none());
    assert!(result.instability_witness_seed.is_none());
    assert!(
        result
            .stability_trials
            .iter()
            .all(|t| t.tangent_plane_distance_over_rt >= -1e-12)
    );
    assert!(result.audit.maximum_log_fugacity_residual.is_none());
    assert_eq!(result.independent_audit_eos_evaluations, 3);
    assert!(result.flash_iterations.is_none());
    let json = parse_json(&result.to_json()).unwrap();
    assert_eq!(json.get("vapor_fraction_mol"), Some(&JsonValue::Null));
    assert_eq!(
        json.get("stability")
            .unwrap()
            .get("global_minimum_certified")
            .unwrap()
            .as_bool(),
        Some(false)
    );
}

#[test]
fn pure_supercritical_state_is_homogeneous_without_a_spurious_split() {
    // Both T and P exceed the supplied pure methane critical parameters.
    let result = evaluate(&pure(300.0, 1e7), || false).unwrap();
    assert_eq!(result.phase_count, 1);
    assert!(result.vapor_fraction_mol.is_none());
    assert_eq!(
        result.homogeneous.as_ref().unwrap().mole_fractions,
        vec![1.0]
    );
    assert!(result.audit.minimum_mechanical_stiffness > 1e-6);
}

#[test]
fn pure_equal_gibbs_coexistence_refuses_undetermined_phase_amounts() {
    // Independent Maxwell-area pressure recorded by the owner's saturation test.
    let refused = evaluate(&pure(150.0, 1_047_062.532_316_561_1), || false).unwrap_err();
    assert_eq!(refused.code, "FCHEM-PHASE-PT-UNDERDETERMINED");
    assert!(refused.what.contains("undetermined"));
}

#[test]
fn numerically_marginal_critical_root_does_not_publish_a_resolved_phase() {
    // State just above the numerical critical point of the original rounded
    // PR coefficients, with the methane fixture unchanged. This query follows
    // the owner's saturation constants v_c/b=3.951373035591441 and
    // a_c/(RT_c b)=5.877359948604404; it is not a measured critical datum.
    let refused = evaluate(&pure(190.558_430_938_713_85, 4_598_833.505_453_753), || {
        false
    })
    .unwrap_err();
    assert_eq!(refused.code, "FCHEM-PHASE-NEAR-CRITICAL-UNRESOLVED");
    assert!(refused.what.contains("numerical-resolution guard"));
}

#[test]
fn exact_component_permutation_carries_both_interaction_axes() {
    let mut spec = binary();
    spec.components = vec![methane(0.45), ethane(0.35), carbon_dioxide(0.2)];
    // The nonzero CH4/CO2 interaction comes from the owner's binary permutation
    // fixture. The other caller-specified pairs are zero for this regression.
    spec.binary_interaction = vec![
        vec![0.0, 0.0, 0.09],
        vec![0.0, 0.0, 0.0],
        vec![0.09, 0.0, 0.0],
    ];
    spec.temperature_k = 400.0;
    spec.pressure_pa = 1e5;
    let reordered = permuted(&spec, &[2, 0, 1]);
    assert_eq!(
        spec.canonical_json().unwrap(),
        reordered.canonical_json().unwrap()
    );
    let canonical = reordered.canonicalized().unwrap();
    assert_eq!(
        canonical
            .components
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        ["C2H6", "CH4", "CO2"]
    );
    assert_eq!(
        canonical.binary_interaction,
        vec![
            vec![0.0, 0.0, 0.0],
            vec![0.0, 0.0, 0.09],
            vec![0.0, 0.09, 0.0]
        ]
    );
    assert_eq!(
        evaluate(&spec, || false).unwrap(),
        evaluate(&reordered, || false).unwrap()
    );
}

#[test]
fn exactly_absent_component_is_not_created_in_either_phase() {
    let mut spec = binary();
    spec.components.push(carbon_dioxide(0.0));
    spec.binary_interaction = vec![
        vec![0.0, 0.0, 0.09],
        vec![0.0, 0.0, 0.0],
        vec![0.09, 0.0, 0.0],
    ];
    let result = evaluate(&spec, || false).unwrap();
    let absent = index(&result, "CO2");
    assert_eq!(result.liquid.as_ref().unwrap().mole_fractions[absent], 0.0);
    assert_eq!(result.vapor.as_ref().unwrap().mole_fractions[absent], 0.0);
    assert!(
        result
            .stability_trials
            .iter()
            .all(|t| t.mole_fractions[absent] == 0.0)
    );
    close(
        result.vapor_fraction_mol.unwrap(),
        0.302_585_915_664_206_8,
        2e-8,
    );
}

#[test]
fn invalid_simplex_is_refused_without_normalization_or_default_interactions() {
    for fractions in [[0.6, 0.5], [-0.1, 1.1], [0.0, 0.0], [f64::NAN, 0.5]] {
        let mut spec = binary();
        spec.components[0].mole_fraction = fractions[0];
        spec.components[1].mole_fraction = fractions[1];
        assert_eq!(
            spec.canonicalized().unwrap_err().code,
            "FCHEM-CLM-OUT-OF-REGIME"
        );
        assert_eq!(
            evaluate(&spec, || false).unwrap_err().code,
            "FCHEM-CLM-OUT-OF-REGIME"
        );
    }
    let mut spec = binary();
    spec.binary_interaction.clear();
    assert!(spec.canonicalized().is_err());
}

#[test]
fn invalid_parameter_domains_matrices_and_identities_refuse_before_solving() {
    let mut cases = Vec::new();
    let mut bad = binary();
    bad.temperature_k = 99.0;
    cases.push(bad);
    let mut bad = binary();
    bad.pressure_pa = f64::INFINITY;
    cases.push(bad);
    let mut bad = binary();
    bad.temperature_range_k = [500.0, 100.0];
    cases.push(bad);
    let mut bad = binary();
    bad.pressure_range_pa[0] = 0.0;
    cases.push(bad);
    let mut bad = binary();
    bad.binary_interaction[0][1] = 0.1;
    cases.push(bad);
    let mut bad = binary();
    bad.binary_interaction[0][0] = 0.1;
    cases.push(bad);
    let mut bad = binary();
    bad.binary_interaction[0][1] = 1.01;
    bad.binary_interaction[1][0] = 1.01;
    cases.push(bad);
    let mut bad = binary();
    bad.binary_interaction[0].pop();
    cases.push(bad);
    let mut bad = binary();
    bad.components[0].critical_pressure_pa = 0.0;
    cases.push(bad);
    let mut bad = binary();
    bad.components[0].molar_mass_kg_mol = f64::NAN;
    cases.push(bad);
    let mut bad = binary();
    bad.components[0].acentric_factor = f64::INFINITY;
    cases.push(bad);
    let mut bad = binary();
    bad.components[1].id = bad.components[0].id.clone();
    cases.push(bad);
    let mut bad = binary();
    bad.components[0].id = " CH4".into();
    cases.push(bad);
    let mut bad = binary();
    bad.parameter_source.clear();
    cases.push(bad);
    let mut bad = binary();
    bad.components = vec![methane(1.0 / 17.0); 17];
    bad.binary_interaction = vec![vec![0.0; 17]; 17];
    cases.push(bad);
    for (case, spec) in cases.iter().enumerate() {
        let refused = evaluate(spec, || false).unwrap_err();
        assert_eq!(
            refused.code, "FCHEM-CLM-OUT-OF-REGIME",
            "case {case}: {refused}"
        );
    }
}

#[test]
fn cancellation_is_a_budget_refusal_including_during_owner_iterations() {
    assert_eq!(
        evaluate(&binary(), || true).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    let mut polls = 0;
    let refused = evaluate(&binary(), || {
        polls += 1;
        polls >= 8
    })
    .unwrap_err();
    assert_eq!(refused.code, "FCHEM-WK-BUDGET");
    assert!(polls >= 8);
}

#[test]
fn canonical_identity_binds_parameters_source_domains_and_controls() {
    let baseline = binary().canonical_json().unwrap();
    for change in 0..5 {
        let mut spec = binary();
        match change {
            0 => spec.parameter_source.push_str(" alternate"),
            1 => spec.temperature_range_k[0] = 99.0,
            2 => spec.pressure_range_pa[1] *= 2.0,
            3 => spec.components[0].molar_mass_kg_mol *= 1.001,
            _ => {
                spec.binary_interaction[0][1] = 0.01;
                spec.binary_interaction[1][0] = 0.01;
            }
        }
        assert_ne!(baseline, spec.canonical_json().unwrap());
    }
    let mut signed_zero = binary();
    signed_zero.binary_interaction = vec![vec![-0.0, -0.0], vec![-0.0, -0.0]];
    assert_eq!(baseline, signed_zero.canonical_json().unwrap());
    let parsed = parse_json(&baseline).unwrap();
    assert_eq!(parsed.get("evaluator_version").unwrap().as_f64(), Some(4.0));
    assert_eq!(
        parsed
            .get("solver_controls")
            .unwrap()
            .get("independent_audit_tolerance")
            .unwrap()
            .as_f64(),
        Some(1e-10)
    );
    assert_eq!(
        parsed
            .get("solver_controls")
            .unwrap()
            .get("maximum_source_eos_evaluations")
            .unwrap()
            .as_f64(),
        Some(1283.0)
    );
}

#[test]
fn report_json_preserves_qualified_model_status_and_escapes_caller_labels() {
    let mut spec = binary();
    spec.parameter_source = "caller \"quoted\" path\\fixture".into();
    let result = evaluate(&spec, || false).unwrap();
    let parsed = parse_json(&result.to_json()).unwrap();
    assert_eq!(parsed.get("class").unwrap().as_str(), Some("Estimated"));
    assert_eq!(parsed.get("admitted").unwrap().as_bool(), Some(false));
    assert!(parsed.get("grants").unwrap().as_arr().unwrap().is_empty());
    assert_eq!(
        parsed
            .get("input")
            .unwrap()
            .get("parameter_source")
            .unwrap()
            .as_str(),
        Some(spec.parameter_source.as_str())
    );
    assert!(
        parsed
            .get("audit")
            .unwrap()
            .get("maximum_log_fugacity_residual")
            .unwrap()
            .as_f64()
            .unwrap()
            < 1e-10
    );
    assert_eq!(
        parsed
            .get("work")
            .unwrap()
            .get("source_count_is_upper_bound")
            .unwrap()
            .as_bool(),
        Some(true)
    );
    assert_eq!(
        parsed
            .get("stability")
            .unwrap()
            .get("global_minimum_certified")
            .unwrap()
            .as_bool(),
        Some(false)
    );
}

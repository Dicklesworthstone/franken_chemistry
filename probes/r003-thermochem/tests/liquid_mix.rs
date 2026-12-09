#![forbid(unsafe_code)]

#[path = "../examples/support/liquid_mix.rs"]
mod liquid_mix;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use liquid_mix::{LiquidMixSpec, LiquidModel, evaluate};

// Authored mathematical fixtures, not parameters asserted for real fluids.
fn nrtl() -> LiquidMixSpec {
    LiquidMixSpec {
        species: vec!["A".into(), "B".into(), "C".into()],
        mole_fractions: vec![0.2, 0.3, 0.5],
        temperature_k: 310.0,
        temperature_range_k: [280.0, 400.0],
        model: LiquidModel::Nrtl {
            a: vec![0.0, 0.3, -0.2, 0.7, 0.0, 0.5, -0.1, 0.9, 0.0],
            b_k: vec![0.0, 120.0, -50.0, -80.0, 0.0, 200.0, 60.0, -100.0, 0.0],
            alpha: vec![0.0, 0.2, 0.3, 0.2, 0.0, 0.25, 0.3, 0.25, 0.0],
        },
    }
}

fn uniquac() -> LiquidMixSpec {
    let mut spec = nrtl();
    spec.model = LiquidModel::Uniquac {
        a: vec![0.0, -0.4, 0.1, 0.2, 0.0, -0.6, 0.4, -0.1, 0.0],
        b_k: vec![0.0, 80.0, -100.0, -40.0, 0.0, 60.0, 30.0, 100.0, 0.0],
        r: vec![1.0, 1.7, 2.1],
        q: vec![1.2, 1.5, 1.9],
        q_prime: Some(vec![1.1, 1.4, 1.8]),
    };
    spec
}

fn regular(chi: f64, x: f64) -> LiquidMixSpec {
    LiquidMixSpec {
        species: vec!["A".into(), "B".into()],
        mole_fractions: vec![x, 1.0 - x],
        temperature_k: 310.0,
        temperature_range_k: [280.0, 400.0],
        model: LiquidModel::Regular {
            chi_constant: chi,
            chi_inverse_k: 0.0,
        },
    }
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
        "actual={actual:e}, expected={expected:e}"
    );
}

fn permute(spec: &LiquidMixSpec, order: &[usize]) -> LiquidMixSpec {
    let n = order.len();
    let vector = |v: &[f64]| order.iter().map(|i| v[*i]).collect::<Vec<_>>();
    let matrix = |v: &[f64]| {
        order
            .iter()
            .flat_map(|i| order.iter().map(move |j| v[i * n + j]))
            .collect::<Vec<_>>()
    };
    LiquidMixSpec {
        species: order.iter().map(|i| spec.species[*i].clone()).collect(),
        mole_fractions: vector(&spec.mole_fractions),
        temperature_k: spec.temperature_k,
        temperature_range_k: spec.temperature_range_k,
        model: match &spec.model {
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
                r: vector(r),
                q: vector(q),
                q_prime: q_prime.as_ref().map(|v| vector(v)),
            },
            regular => regular.clone(),
        },
    }
}

#[test]
fn ideal_nrtl_has_zero_excess_and_no_invented_phase_split() {
    let mut spec = nrtl();
    spec.model = LiquidModel::Nrtl {
        a: vec![0.0; 9],
        b_k: vec![0.0; 9],
        alpha: vec![0.0; 9],
    };
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.properties.gamma, vec![1.0; 3]);
    assert_eq!(report.properties.ln_gamma, vec![0.0; 3]);
    assert_eq!(report.properties.excess_gibbs_j_mol, 0.0);
    assert_eq!(report.properties.excess_enthalpy_j_mol, 0.0);
    assert!(report.properties.mixing_gibbs_j_mol < 0.0);
    assert!(report.properties.mixing_entropy_j_mol_k > 0.0);
    assert!(report.binary_local_stability.is_none());
    assert!(report.equilibrium.is_none());
    assert_eq!(
        report.audits.finite_difference_gibbs_helmholtz.status,
        "consistent"
    );
}

#[test]
fn asymmetric_nrtl_and_uniquac_close_identities_and_independent_temperature_differences() {
    for spec in [nrtl(), uniquac()] {
        let report = evaluate(&spec, || false).unwrap();
        assert!(report.properties.excess_enthalpy_j_mol.abs() > 1.0);
        assert!(report.audits.euler_residual_over_rt.abs() < 1e-12);
        assert!(
            report
                .audits
                .gibbs_duhem_column_residuals
                .as_ref()
                .unwrap()
                .iter()
                .all(|v| v.abs() < 1e-12)
        );
        assert!(
            report
                .audits
                .gibbs_helmholtz_residual_over_rt
                .unwrap()
                .abs()
                < 1e-12
        );
        let numerical = &report.audits.finite_difference_gibbs_helmholtz;
        assert_eq!(numerical.status, "consistent");
        assert!(numerical.normalized_error.unwrap() < 1e-7);
        close(
            numerical.fine_enthalpy_j_mol.unwrap(),
            report.properties.excess_enthalpy_j_mol,
            1e-7,
        );
        let parsed = mini_json::parse_json(&report.to_json()).unwrap();
        assert_eq!(
            parsed.get("schema").unwrap().as_str(),
            Some("fchem.liquid-mixture.v1")
        );
        assert_eq!(
            parsed.get("regular_solution_equilibrium"),
            Some(&mini_json::JsonValue::Null)
        );
    }
}

#[test]
fn analytic_composition_jacobians_match_independent_simplex_tangent_differences() {
    for spec in [nrtl(), uniquac()] {
        let report = evaluate(&spec, || false).unwrap();
        let jacobian = report.properties.d_ln_gamma_dx.as_ref().unwrap();
        let h = 1e-6;
        let mut plus = spec.clone();
        let mut minus = spec.clone();
        plus.mole_fractions[0] += h;
        plus.mole_fractions[2] -= h;
        minus.mole_fractions[0] -= h;
        minus.mole_fractions[2] += h;
        let high = evaluate(&plus, || false).unwrap();
        let low = evaluate(&minus, || false).unwrap();
        for i in 0..3 {
            let fd = (high.properties.ln_gamma[i] - low.properties.ln_gamma[i]) / (2.0 * h);
            close(fd, jacobian[i * 3] - jacobian[i * 3 + 2], 2e-8);
        }
    }
}

#[test]
fn canonicalization_permutates_both_matrix_axes_and_component_geometry() {
    for spec in [nrtl(), uniquac(), regular(3.0, 0.3)] {
        let order = if spec.species.len() == 3 {
            vec![2, 0, 1]
        } else {
            vec![1, 0]
        };
        let reordered = permute(&spec, &order);
        assert_eq!(
            spec.canonical_json().unwrap(),
            reordered.canonical_json().unwrap()
        );
        assert_eq!(
            evaluate(&spec, || false).unwrap().to_json(),
            evaluate(&reordered, || false).unwrap().to_json()
        );
        let canonical = mini_json::parse_json(&spec.canonical_json().unwrap()).unwrap();
        let controls = canonical.get("solver_controls").unwrap();
        for (key, expected) in [
            ("maximum_components", 16.0),
            ("input_simplex_tolerance", 8.0 * f64::EPSILON),
            ("analytic_normalized_tolerance", 4096.0 * f64::EPSILON),
            ("regular_coexistence_relative_tolerance", 8.0 * f64::EPSILON),
            ("regular_coexistence_maximum_iterations", 128.0),
            ("finite_difference_relative_step", 1e-4),
            ("finite_difference_fine_scale", 0.5),
            ("finite_difference_diagnostic_tolerance", 1e-6),
        ] {
            assert_eq!(controls.get(key).unwrap().as_f64(), Some(expected));
        }
        let report = mini_json::parse_json(&evaluate(&spec, || false).unwrap().to_json()).unwrap();
        assert_eq!(report.get("solver_controls"), Some(controls));
    }
}

#[test]
fn nrtl_binary_spinodal_is_local_and_does_not_pretend_to_find_a_binodal() {
    // alpha=0 and symmetric tau=2 gives reduced gE=4*x*(1-x),
    // exactly the same homogeneous potential as the chi=4 regular fixture.
    let mut spec = regular(4.0, 0.5);
    spec.model = LiquidModel::Nrtl {
        a: vec![0.0, 2.0, 2.0, 0.0],
        b_k: vec![0.0; 4],
        alpha: vec![0.0; 4],
    };
    let report = evaluate(&spec, || false).unwrap();
    let stability = report.binary_local_stability.as_ref().unwrap();
    assert_eq!(stability.classification, "locally_unstable_spinodal");
    close(stability.thermodynamic_factor, -1.0, 1e-13);
    close(stability.curvature_over_rt.unwrap(), -4.0, 1e-13);
    assert!(report.equilibrium.is_none());
    let regular = evaluate(&regular(4.0, 0.5), || false).unwrap();
    close(
        report.properties.mixing_gibbs_j_mol,
        regular.properties.mixing_gibbs_j_mol,
        1e-13,
    );
    let parsed = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(
        parsed
            .get("binary_local_stability")
            .unwrap()
            .get("global_stability_inferred")
            .unwrap()
            .as_bool(),
        Some(false)
    );
}

#[test]
fn regular_solution_exposes_nontrivial_binodal_spinodal_and_closed_molar_split() {
    let mut spec = regular(3.0, 0.5);
    spec.model = LiquidModel::Regular {
        chi_constant: 1.2,
        chi_inverse_k: 558.0,
    };
    let report = evaluate(&spec, || false).unwrap();
    let equilibrium = report.equilibrium.as_ref().unwrap();
    assert_eq!(equilibrium.feed_stability, "spinodal");
    assert_eq!(equilibrium.phases.len(), 2);
    let coexistence = equilibrium.coexistence.as_ref().unwrap();
    assert!(
        coexistence.lower_mole_fractions[0] > 0.07 && coexistence.lower_mole_fractions[0] < 0.071
    );
    close(
        coexistence.lower_mole_fractions[0] + coexistence.upper_mole_fractions[0],
        1.0,
        1e-14,
    );
    close(
        coexistence.spinodal_mole_fraction_a[0],
        (1.0 - (1.0_f64 / 3.0).sqrt()) / 2.0,
        1e-14,
    );
    for phase in &equilibrium.phases {
        close(phase.fraction_of_total_moles, 0.5, 1e-14);
    }
    assert!(equilibrium.material_balance_residual < 1e-14);
    assert!(equilibrium.chemical_potential_residual_over_rt.unwrap() < 1e-12);
    assert!(equilibrium.common_tangent_residual_over_rt.unwrap().abs() < 1e-12);
    assert!(equilibrium.gibbs_change_j_mol < -100.0);
    assert_eq!(
        report.audits.finite_difference_gibbs_helmholtz.status,
        "consistent"
    );
    close(
        report
            .audits
            .finite_difference_gibbs_helmholtz
            .fine_enthalpy_j_mol
            .unwrap(),
        report.properties.excess_enthalpy_j_mol,
        1e-7,
    );
    let parsed = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(
        parsed
            .get("regular_solution_equilibrium")
            .unwrap()
            .get("phases")
            .unwrap()
            .as_arr()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn regular_solution_distinguishes_metastable_critical_ideal_and_pure_feeds() {
    let metastable = evaluate(&regular(3.0, 0.1), || false).unwrap();
    assert_eq!(
        metastable.equilibrium.as_ref().unwrap().feed_stability,
        "metastable"
    );
    assert_eq!(metastable.equilibrium.as_ref().unwrap().phases.len(), 2);
    assert!(
        metastable
            .binary_local_stability
            .as_ref()
            .unwrap()
            .thermodynamic_factor
            > 0.0
    );
    let critical = evaluate(&regular(2.0, 0.5), || false).unwrap();
    assert_eq!(
        critical.equilibrium.as_ref().unwrap().feed_stability,
        "critical"
    );
    assert!(critical.equilibrium.as_ref().unwrap().coexistence.is_none());
    let ideal = evaluate(&regular(0.0, 0.3), || false).unwrap();
    assert_eq!(ideal.equilibrium.as_ref().unwrap().phases.len(), 1);
    assert!(ideal.equilibrium.as_ref().unwrap().coexistence.is_none());
    let pure = evaluate(&regular(3.0, 1.0), || false).unwrap();
    assert_eq!(pure.equilibrium.as_ref().unwrap().phases.len(), 1);
    assert!(pure.equilibrium.as_ref().unwrap().coexistence.is_some());
    assert!(
        pure.binary_local_stability
            .as_ref()
            .unwrap()
            .curvature_over_rt
            .is_none()
    );
    mini_json::parse_json(&pure.to_json()).unwrap();
}

#[test]
fn temperature_boundary_retains_properties_but_does_not_extrapolate_for_audit() {
    let mut spec = nrtl();
    spec.temperature_k = spec.temperature_range_k[0];
    let report = evaluate(&spec, || false).unwrap();
    assert!(report.audits.gibbs_helmholtz_normalized_residual.is_some());
    assert!(
        report
            .audits
            .finite_difference_gibbs_helmholtz
            .status
            .starts_with("unavailable")
    );
    assert!(
        report
            .audits
            .finite_difference_gibbs_helmholtz
            .step_k
            .is_none()
    );
    spec.temperature_k -= 1.0;
    assert_eq!(
        evaluate(&spec, || false).unwrap_err().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
}

#[test]
fn invalid_simplex_parameters_and_dimensions_are_typed_refusals() {
    let mut cases = Vec::new();
    let mut s = nrtl();
    s.mole_fractions = vec![0.2, 0.3, 0.4];
    cases.push(s);
    let mut s = nrtl();
    s.mole_fractions = vec![0.2, -0.1, 0.9];
    cases.push(s);
    let mut s = nrtl();
    s.species[1] = s.species[0].clone();
    cases.push(s);
    let mut s = nrtl();
    s.temperature_k = f64::NAN;
    cases.push(s);
    let mut s = nrtl();
    s.temperature_range_k = [400.0, 280.0];
    cases.push(s);
    let mut s = nrtl();
    s.species[1] = "B\n".into();
    cases.push(s);
    let mut s = nrtl();
    if let LiquidModel::Nrtl { alpha, .. } = &mut s.model {
        alpha[1] = 0.8;
    }
    cases.push(s);
    let mut s = nrtl();
    if let LiquidModel::Nrtl { a, .. } = &mut s.model {
        a.pop();
    }
    cases.push(s);
    let mut s = uniquac();
    if let LiquidModel::Uniquac { r, .. } = &mut s.model {
        r[0] = 0.0;
    }
    cases.push(s);
    let mut s = nrtl();
    s.model = LiquidModel::Regular {
        chi_constant: 3.0,
        chi_inverse_k: 0.0,
    };
    cases.push(s);
    for spec in cases {
        assert_eq!(
            evaluate(&spec, || false).unwrap_err().code,
            "FCHEM-CLM-OUT-OF-REGIME"
        );
    }
}

#[test]
fn cancellation_interrupts_properties_and_the_upstream_coexistence_loop() {
    assert_eq!(
        evaluate(&nrtl(), || true).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    let mut polls = 0;
    let error = evaluate(&regular(3.0, 0.5), || {
        polls += 1;
        polls > 8
    })
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-WK-BUDGET");
    assert!(polls > 8);
}

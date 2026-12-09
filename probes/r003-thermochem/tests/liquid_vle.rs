#![forbid(unsafe_code)]

#[path = "../examples/support/liquid_equilibrium.rs"]
mod liquid_equilibrium;
#[path = "../examples/support/liquid_mix.rs"]
mod liquid_mix;
#[path = "../examples/support/liquid_vle.rs"]
mod liquid_vle;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use liquid_mix::{BinaryLiquid, LiquidMixSpec, LiquidModel};
use liquid_vle::{
    AntoineVaporPressure, BinaryVleSpec, MAX_VLE_SAMPLES, VLE_AUDIT_TOLERANCE, evaluate,
};

const TEMPERATURE: f64 = 300.0;
const SOURCE: &str = "Authored synthetic single-temperature mathematical fixture; no empirical calibration or material claim";

fn vapor(species: &str, pressure_pa: f64) -> AntoineVaporPressure {
    AntoineVaporPressure {
        species: species.into(),
        source: SOURCE.into(),
        a: pressure_pa.ln() + 1.0 / TEMPERATURE,
        b_k: 1.0,
        c_k: 0.0,
        temperature_range_k: [TEMPERATURE, TEMPERATURE],
    }
}

// With alpha=0 the pinned NRTL potential reduces analytically to
// gE/RT = chi*x*(1-x), ln(gamma_A)=chi*(1-x)^2 and ln(gamma_B)=chi*x^2.
fn regular_limit(chi: f64, pressures: [f64; 2]) -> BinaryVleSpec {
    BinaryVleSpec {
        liquid: LiquidMixSpec {
            species: vec!["A".into(), "B".into()],
            mole_fractions: vec![0.5, 0.5],
            temperature_k: TEMPERATURE,
            temperature_range_k: [TEMPERATURE, TEMPERATURE],
            model: LiquidModel::Nrtl {
                a: vec![0.0, 0.5 * chi, 0.5 * chi, 0.0],
                b_k: vec![0.0; 4],
                alpha: vec![0.0; 4],
            },
        },
        vapor_pressures: vec![vapor("A", pressures[0]), vapor("B", pressures[1])],
        pressure_range_pa: [1.0, 1e7],
        samples: 51,
    }
}

fn close(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs().max(1.0),
        "actual={actual:e}, expected={expected:e}, tolerance={relative:e}"
    );
}

fn permute(spec: &BinaryVleSpec) -> BinaryVleSpec {
    let mut permuted = spec.clone();
    permuted.liquid.species.reverse();
    permuted.liquid.mole_fractions.reverse();
    permuted.vapor_pressures.reverse();
    let matrix = |m: &[f64]| vec![m[3], m[2], m[1], m[0]];
    permuted.liquid.model = match &spec.liquid.model {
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
    permuted
}

#[test]
fn positive_and_negative_deviations_match_independent_closed_form_curves_and_azeotropes() {
    for chi in [1.0, -1.0] {
        let spec = regular_limit(chi, [10_000.0; 2]);
        let report = evaluate(&spec, || false).unwrap();
        assert_eq!(report.points.len(), spec.samples);
        assert_eq!(report.azeotropes.len(), 1);
        assert!(report.excluded_azeotropes.is_empty());
        assert!(report.liquid_stability.tie_lines.is_empty());
        let root = &report.azeotropes[0];
        close(root.equilibrium.liquid_mole_fractions[0], 0.5, 1e-11);
        close(root.equilibrium.vapor_mole_fractions[0], 0.5, 1e-11);
        close(
            root.equilibrium.pressure_pa,
            10_000.0 * (0.25 * chi).exp(),
            1e-11,
        );
        close(root.relative_volatility_slope, -2.0 * chi, 1e-11);
        assert!(root.log_relative_volatility_residual.abs() < VLE_AUDIT_TOLERANCE);
        assert!(root.maximum_composition_residual < VLE_AUDIT_TOLERANCE);
        for point in &report.points {
            let state = point.equilibrium.as_ref().unwrap();
            let x = point.liquid_mole_fractions[0];
            let partial_a = x * 10_000.0 * (chi * (1.0 - x).powi(2)).exp();
            let partial_b = (1.0 - x) * 10_000.0 * (chi * x.powi(2)).exp();
            close(state.pressure_pa, partial_a + partial_b, 1e-11);
            close(
                state.vapor_mole_fractions[0],
                partial_a / (partial_a + partial_b),
                1e-11,
            );
            assert!(
                state
                    .log_fugacity_residuals
                    .iter()
                    .all(|r| r.abs() < VLE_AUDIT_TOLERANCE)
            );
        }
        let first = report.points.first().unwrap();
        let last = report.points.last().unwrap();
        assert_eq!(first.liquid_stability, "pure_endpoint");
        assert_eq!(last.liquid_stability, "pure_endpoint");
        assert_eq!(
            first.equilibrium.as_ref().unwrap().vapor_mole_fractions,
            [0.0, 1.0]
        );
        assert_eq!(
            last.equilibrium.as_ref().unwrap().vapor_mole_fractions,
            [1.0, 0.0]
        );
        let parsed = mini_json::parse_json(&report.to_json()).unwrap();
        assert_eq!(
            parsed.get("claim_level").unwrap().as_str(),
            Some("Estimated")
        );
        assert_eq!(parsed.get("admitted").unwrap().as_bool(), Some(false));
        assert_eq!(parsed.get("grants").unwrap().as_arr().unwrap().len(), 0);
        assert!(
            parsed
                .get("curve_semantics")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("dew P(y)")
        );
    }
}

#[test]
fn unequal_saturation_pressures_move_the_azeotrope_to_the_known_composition() {
    let ratio: f64 = 0.4;
    let spec = regular_limit(1.0, [10_000.0 * ratio.exp(), 10_000.0]);
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.azeotropes.len(), 1);
    let root = &report.azeotropes[0];
    close(root.equilibrium.liquid_mole_fractions[0], 0.7, 1e-10);
    close(
        root.equilibrium.pressure_pa,
        10_000.0 * 0.49_f64.exp(),
        1e-10,
    );
    assert!(root.numerical_bracket[0] <= root.equilibrium.liquid_mole_fractions[0]);
    assert!(root.numerical_bracket[1] >= root.equilibrium.liquid_mole_fractions[0]);
}

#[test]
fn both_asymmetric_owner_models_find_a_manufactured_interior_root_on_the_correct_species_axis() {
    let mut nrtl = regular_limit(0.0, [10_000.0; 2]);
    nrtl.liquid.model = LiquidModel::Nrtl {
        a: vec![0.0, 0.6, 0.2, 0.0],
        b_k: vec![0.0, 20.0, -10.0, 0.0],
        alpha: vec![0.0, 0.3, 0.3, 0.0],
    };
    let mut uniquac = nrtl.clone();
    uniquac.liquid.model = LiquidModel::Uniquac {
        a: vec![0.0, -0.25, -0.1, 0.0],
        b_k: vec![0.0, 30.0, -15.0, 0.0],
        r: vec![1.0, 1.4],
        q: vec![1.0, 1.25],
        q_prime: None,
    };
    let target = 0.37;
    for mut spec in [nrtl, uniquac] {
        // Manufactured pressure ratio fixes F(target)=0 without duplicating
        // either owner's nonideal activity equation or asserting real-fluid data.
        let point = BinaryLiquid::new(&spec.liquid).unwrap().at(target).unwrap();
        let ratio = (point.ln_gamma[1] - point.ln_gamma[0]).exp();
        spec.vapor_pressures[0] = vapor("A", 10_000.0 * ratio);
        let report = evaluate(&spec, || false).unwrap();
        let root = report
            .azeotropes
            .iter()
            .find(|a| (a.equilibrium.liquid_mole_fractions[0] - target).abs() < 1e-8)
            .expect("manufactured asymmetric azeotrope must be found");
        close(root.equilibrium.vapor_mole_fractions[0], target, 1e-9);
        assert!(root.relative_volatility_slope.abs() > 1e-6);
        let reordered = permute(&spec);
        assert_eq!(
            spec.canonical_json().unwrap(),
            reordered.canonical_json().unwrap()
        );
        assert_eq!(
            report.to_json(),
            evaluate(&reordered, || false).unwrap().to_json()
        );
    }
}

#[test]
fn ideal_controls_have_linear_bubble_pressure_and_do_not_count_pure_endpoints() {
    let nrtl = regular_limit(0.0, [20_000.0, 10_000.0]);
    let mut uniquac = nrtl.clone();
    uniquac.liquid.model = LiquidModel::Uniquac {
        a: vec![0.0; 4],
        b_k: vec![0.0; 4],
        r: vec![1.0; 2],
        q: vec![1.0; 2],
        q_prime: Some(vec![1.0; 2]),
    };
    for spec in [nrtl, uniquac] {
        let report = evaluate(&spec, || false).unwrap();
        assert!(report.azeotropes.is_empty());
        assert!(report.excluded_azeotropes.is_empty());
        for point in &report.points {
            let state = point.equilibrium.as_ref().unwrap();
            let x = point.liquid_mole_fractions[0];
            close(
                state.pressure_pa,
                20_000.0 * x + 10_000.0 * (1.0 - x),
                1e-11,
            );
            close(state.ln_gamma[0], 0.0, 1e-12);
            close(state.ln_gamma[1], 0.0, 1e-12);
        }
        let parsed = mini_json::parse_json(&report.to_json()).unwrap();
        assert_eq!(
            parsed
                .get("audits")
                .unwrap()
                .get("maximum_azeotrope_composition_residual"),
            Some(&mini_json::JsonValue::Null)
        );
        assert_eq!(
            parsed.get("search_status").unwrap().as_str(),
            Some("no_screened_homogeneous_isolated_root_witnessed")
        );
    }
    // Positive deviations still need a volatility crossover to make an azeotrope.
    let monotonic = regular_limit(1.0, [100_000.0, 10_000.0]);
    assert!(
        evaluate(&monotonic, || false)
            .unwrap()
            .azeotropes
            .is_empty()
    );
}

#[test]
fn equal_volatility_continuum_and_nearly_flat_roots_are_typed_refusals() {
    let degenerate = evaluate(&regular_limit(0.0, [10_000.0; 2]), || false)
        .err()
        .unwrap();
    assert_eq!(degenerate.code, "FCHEM-PHASE-NONISOLATED-AZEOTROPE");
    let flat = evaluate(&regular_limit(1e-8, [10_000.0; 2]), || false)
        .err()
        .unwrap();
    assert_eq!(flat.code, "FCHEM-PHASE-AZEOTROPE-UNRESOLVED");
}

#[test]
fn a_small_residual_grid_node_does_not_duplicate_a_nearby_isolated_root() {
    let chi = 1e-5;
    let target = 0.5 + 2e-8;
    let log_ratio: f64 = chi * (2.0 * target - 1.0);
    let spec = regular_limit(chi, [10_000.0 * log_ratio.exp(), 10_000.0]);
    // x=.5 has |F| about 4e-13, yet it is 2e-8 from the actual root.
    // A residual-only node test used to publish both points as two azeotropes.
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.azeotropes.len(), 1);
    let root = &report.azeotropes[0];
    close(root.equilibrium.liquid_mole_fractions[0], target, 5e-10);
    assert!(root.equilibrium.liquid_mole_fractions[0] > 0.5 + 1e-8);
    assert!(root.maximum_composition_residual <= VLE_AUDIT_TOLERANCE);
}

#[test]
fn a_demixing_azeotrope_candidate_is_never_advertised_as_homogeneous_vle() {
    let spec = regular_limit(3.0, [10_000.0; 2]);
    let report = evaluate(&spec, || false).unwrap();
    assert_eq!(report.liquid_stability.tie_lines.len(), 1);
    assert!(report.azeotropes.is_empty());
    assert_eq!(report.excluded_azeotropes.len(), 1);
    close(
        report.excluded_azeotropes[0].liquid_mole_fractions[0],
        0.5,
        1e-11,
    );
    assert_eq!(report.excluded_azeotropes[0].reason, "two_liquid_region");
    assert_eq!(report.points.len(), spec.samples);
    let center = &report.points[spec.samples / 2];
    assert_eq!(center.liquid_stability, "two_liquid_region");
    assert!(center.equilibrium.is_none());
    assert!(report.points.first().unwrap().equilibrium.is_some());
    assert!(report.points.last().unwrap().equilibrium.is_some());
    let parsed = mini_json::parse_json(&report.to_json()).unwrap();
    let json_center = &parsed.get("points").unwrap().as_arr().unwrap()[spec.samples / 2];
    assert_eq!(
        json_center.get("equilibrium"),
        Some(&mini_json::JsonValue::Null)
    );
    assert_eq!(
        parsed
            .get("excluded_azeotropes")
            .unwrap()
            .as_arr()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn near_pure_trivial_limits_are_excluded_from_the_interior_azeotrope_claim() {
    // F(x)=1-2x+ln(Psat_A/Psat_B). Its zero is inside the declared
    // 1e-8 endpoint exclusion margin, so it is not an isolated-interior claim.
    let x = 1.0 - 0.5e-8;
    let spec = regular_limit(1.0, [10_000.0 * (2.0_f64 * x - 1.0).exp(), 10_000.0]);
    let report = evaluate(&spec, || false).unwrap();
    assert!(report.azeotropes.is_empty());
    assert!(report.excluded_azeotropes.is_empty());
}

#[test]
fn declared_parameter_domains_species_sources_and_work_bounds_are_enforced() {
    let baseline = regular_limit(1.0, [10_000.0; 2]);
    let mut wrong_species = baseline.clone();
    wrong_species.vapor_pressures[1].species = "A".into();
    assert_eq!(
        wrong_species.canonicalized().err().unwrap().code,
        "FCHEM-ID-COMPOSITION-UNCLOSED"
    );
    let mut blank_source = baseline.clone();
    blank_source.vapor_pressures[0].source = " ".into();
    assert_eq!(
        blank_source.canonicalized().err().unwrap().code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let mut invalid_b = baseline.clone();
    invalid_b.vapor_pressures[0].b_k = 0.0;
    assert_eq!(
        invalid_b.canonicalized().err().unwrap().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    let mut singular = baseline.clone();
    singular.vapor_pressures[0].c_k = -TEMPERATURE;
    assert_eq!(
        singular.canonicalized().err().unwrap().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    let mut unsupported_t = baseline.clone();
    unsupported_t.vapor_pressures[0].temperature_range_k = [280.0, 299.0];
    assert_eq!(
        unsupported_t.canonicalized().err().unwrap().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    let mut invalid_pressure = baseline.clone();
    invalid_pressure.pressure_range_pa = [0.0, 1e6];
    assert_eq!(
        invalid_pressure.canonicalized().err().unwrap().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    let mut unsupported_pressure = baseline.clone();
    unsupported_pressure.pressure_range_pa = [20_000.0, 1e6];
    assert_eq!(
        evaluate(&unsupported_pressure, || false)
            .err()
            .unwrap()
            .code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
    let mut excessive = baseline.clone();
    excessive.samples = MAX_VLE_SAMPLES + 1;
    assert_eq!(
        excessive.canonicalized().err().unwrap().code,
        "FCHEM-WK-BUDGET"
    );
    let mut invalid_scalar = baseline;
    invalid_scalar.vapor_pressures[0].a = f64::NAN;
    assert_eq!(
        invalid_scalar.canonicalized().err().unwrap().code,
        "FCHEM-CLM-OUT-OF-REGIME"
    );
}

#[test]
fn cancellation_is_polled_before_work_and_inside_the_shared_liquid_screen() {
    let spec = regular_limit(1.0, [10_000.0; 2]);
    assert_eq!(
        evaluate(&spec, || true).err().unwrap().code,
        "FCHEM-WK-BUDGET"
    );
    let mut polls = 0;
    let result = evaluate(&spec, || {
        polls += 1;
        polls > 20
    });
    assert_eq!(result.err().unwrap().code, "FCHEM-WK-BUDGET");
    assert!(polls <= 22);
}

#[test]
fn request_identity_binds_vapor_laws_source_support_and_numerical_controls() {
    let spec = regular_limit(1.0, [10_000.0; 2]);
    let baseline = spec.canonical_json().unwrap();
    let mut source = spec.clone();
    source.vapor_pressures[0]
        .source
        .push_str("; alternate declared provenance");
    assert_ne!(baseline, source.canonical_json().unwrap());
    let mut support = spec.clone();
    support.pressure_range_pa[1] *= 0.9;
    assert_ne!(baseline, support.canonical_json().unwrap());
    let mut samples = spec.clone();
    samples.samples += 2;
    assert_ne!(baseline, samples.canonical_json().unwrap());
    let mut law = spec;
    law.vapor_pressures[0].a += 0.1;
    assert_ne!(baseline, law.canonical_json().unwrap());
    let parsed = mini_json::parse_json(&baseline).unwrap();
    let controls = parsed.get("solver_controls").unwrap();
    assert_eq!(
        controls.get("root_scan_intervals").unwrap().as_f64(),
        Some(1024.0)
    );
    assert_eq!(
        controls.get("maximum_model_evaluations").unwrap().as_f64(),
        Some(100_000.0)
    );
    assert_eq!(
        controls.get("audit_tolerance").unwrap().as_f64(),
        Some(VLE_AUDIT_TOLERANCE)
    );
    assert!(controls.get("liquid_screen").is_some());
}

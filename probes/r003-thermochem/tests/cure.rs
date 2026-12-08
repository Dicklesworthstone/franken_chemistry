#![forbid(unsafe_code)]

#[path = "../examples/support/condensed_runner.rs"]
mod condensed_runner;
#[path = "../examples/support/cure.rs"]
mod cure;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use condensed_runner::{IntegrationControls, StiffMethod};
use cure::{
    Arrhenius, CureKinetics, CureSpec, CureThermal, DiBenedetto, DiffusionPolicy, evaluate,
};

// Authored mathematical fixtures. None of these numbers is asserted as a
// calibration, measurement, safe process window or material scorch limit.
fn fixture() -> CureSpec {
    CureSpec {
        source: "authored mathematical cure fixture; no material calibration".into(),
        temperature_range_k: [250.0, 650.0],
        initial_conversion: 0.0,
        initial_temperature_k: 330.0,
        gel_conversion: 0.5,
        kinetics: CureKinetics {
            primary: Arrhenius {
                pre_exponential_per_s: 2.0e7,
                activation_energy_j_per_mol: 65000.0,
            },
            autocatalytic: Arrhenius {
                pre_exponential_per_s: 8.0e7,
                activation_energy_j_per_mol: 65000.0,
            },
            m: 1.0,
            n: 1.2,
        },
        thermal: CureThermal {
            density_kg_per_m3: 1000.0,
            heat_capacity_j_per_kg_k: 1500.0,
            reaction_enthalpy_j_per_kg: 300000.0,
            heat_transfer_w_per_m3_k: 2000.0,
            mold_temperature_k: 330.0,
        },
        glass_transition: DiBenedetto {
            uncured_tg_k: 280.0,
            fully_cured_tg_k: 430.0,
            lambda: 0.5,
        },
        diffusion: DiffusionPolicy::Disabled,
    }
}

fn controls(method: StiffMethod) -> IntegrationControls {
    IntegrationControls {
        method,
        end_time: 1000.0,
        samples: 401,
        rtol: 1e-8,
        atol: vec![1e-10, 1e-9],
        max_step: 2.0,
        max_accepted_steps: 50000,
        max_rhs_evaluations: 300000,
        max_wall_seconds: 30.0,
    }
}

fn first_order() -> CureSpec {
    let mut spec = fixture();
    spec.initial_conversion = 0.17;
    spec.kinetics.primary = Arrhenius {
        pre_exponential_per_s: 0.04,
        activation_energy_j_per_mol: 0.0,
    };
    spec.kinetics.autocatalytic.pre_exponential_per_s = 0.0;
    spec.kinetics.n = 1.0;
    spec.thermal.reaction_enthalpy_j_per_kg = 0.0;
    spec
}

fn close(actual: f64, expected: f64, absolute: f64) {
    assert!(
        (actual - expected).abs() <= absolute,
        "actual={actual:e}, expected={expected:e}, absolute tolerance={absolute:e}"
    );
}

#[test]
fn disabling_the_autocatalytic_channel_recovers_exact_first_order() {
    let spec = first_order();
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let mut control = controls(method);
        control.end_time = 100.0;
        control.samples = 101;
        let report = evaluate(&spec, &control, &mut || false).unwrap();
        for sample in &report.samples {
            let exact = 1.0 - (1.0 - spec.initial_conversion) * (-0.04 * sample.time_s).exp();
            close(sample.conversion, exact, 1e-9);
            close(sample.temperature_k, 330.0, 1e-12);
        }
        let gel = report.gel_event.as_ref().expect("first-order gel crossing");
        let exact_gel =
            -((1.0 - spec.gel_conversion) / (1.0 - spec.initial_conversion)).ln() / 0.04;
        close(gel.time_s, exact_gel, 2e-7);
        close(gel.conversion, spec.gel_conversion, 1e-9);
    }
}

#[test]
fn m_zero_keeps_both_arrhenius_channels_active() {
    let mut spec = first_order();
    spec.initial_conversion = 0.0;
    spec.kinetics.m = 0.0;
    spec.kinetics.primary.pre_exponential_per_s = 0.02;
    spec.kinetics.autocatalytic = Arrhenius {
        pre_exponential_per_s: 0.03,
        activation_energy_j_per_mol: 0.0,
    };
    let mut control = controls(StiffMethod::Radau);
    control.end_time = 60.0;
    let report = evaluate(&spec, &control, &mut || false).unwrap();
    for sample in &report.samples {
        close(sample.conversion, 1.0 - (-0.05 * sample.time_s).exp(), 1e-9);
    }
    assert!(
        report.samples.last().unwrap().conversion > 1.0 - (-0.02 * control.end_time).exp() + 0.1
    );
}

#[test]
fn second_order_reduction_checks_nonconstant_hazard_integration() {
    let mut spec = first_order();
    spec.kinetics.n = 2.0;
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let mut control = controls(method);
        control.end_time = 100.0;
        control.rtol = 1e-10;
        control.atol = vec![1e-12, 1e-12];
        let report = evaluate(&spec, &control, &mut || false).unwrap();
        for sample in &report.samples {
            let remaining0 = 1.0 - spec.initial_conversion;
            let exact = 1.0 - remaining0 / (1.0 + 0.04 * remaining0 * sample.time_s);
            close(sample.conversion, exact, 1e-7);
        }
    }
}

#[test]
fn adiabatic_history_uses_the_original_finite_reaction_reservoir() {
    let mut spec = first_order();
    spec.thermal.reaction_enthalpy_j_per_kg = 300000.0;
    spec.thermal.heat_transfer_w_per_m3_k = 0.0;
    let mut control = controls(StiffMethod::Bdf);
    control.end_time = 1000.0;
    let report = evaluate(&spec, &control, &mut || false).unwrap();
    let beta = spec.thermal.reaction_enthalpy_j_per_kg / spec.thermal.heat_capacity_j_per_kg_k;
    for sample in &report.samples {
        close(
            sample.temperature_k,
            spec.initial_temperature_k + beta * (sample.conversion - spec.initial_conversion),
            1e-10,
        );
        assert!((0.0..=1.0).contains(&sample.conversion));
        assert!(sample.remaining_reaction_energy_j_per_m3 >= 0.0);
    }
    close(
        report.samples.last().unwrap().temperature_k,
        spec.initial_temperature_k + beta * (1.0 - spec.initial_conversion),
        1e-10,
    );
    close(
        report.energy.initial_remaining_reaction_energy_j_per_m3,
        1000.0 * 300000.0 * (1.0 - spec.initial_conversion),
        1e-6,
    );
    close(
        report.energy.released_reaction_energy_j_per_m3
            + report.energy.final_remaining_reaction_energy_j_per_m3,
        report.energy.initial_remaining_reaction_energy_j_per_m3,
        1e-6,
    );
    close(report.energy.independent_residual_j_per_m3, 0.0, 1e-6);
    close(
        report.energy.coordinate_closure_residual_j_per_m3,
        0.0,
        1e-6,
    );
}

#[test]
fn zero_exotherm_and_equal_mold_temperature_are_exactly_isothermal() {
    let mut spec = fixture();
    spec.thermal.reaction_enthalpy_j_per_kg = 0.0;
    let report = evaluate(&spec, &controls(StiffMethod::Radau), &mut || false).unwrap();
    for sample in &report.samples {
        close(sample.temperature_k, spec.initial_temperature_k, 1e-12);
        close(sample.heat_loss_w_per_m3, 0.0, 0.0);
    }
    close(report.energy.independent_residual_j_per_m3, 0.0, 0.0);
    assert_eq!(report.peak.location, "initial-endpoint");
}

#[test]
fn newtons_cooling_is_an_independent_thermal_known_answer() {
    let mut spec = fixture();
    spec.initial_temperature_k = 400.0;
    spec.thermal.mold_temperature_k = 300.0;
    spec.thermal.heat_capacity_j_per_kg_k = 1000.0;
    spec.thermal.heat_transfer_w_per_m3_k = 10000.0;
    spec.kinetics.primary.pre_exponential_per_s = 0.0;
    spec.kinetics.autocatalytic.pre_exponential_per_s = 0.0;
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let mut control = controls(method);
        control.end_time = 500.0;
        control.rtol = 1e-10;
        control.atol = vec![1e-12, 1e-10];
        let report = evaluate(&spec, &control, &mut || false).unwrap();
        for sample in &report.samples {
            close(
                sample.temperature_k,
                300.0 + 100.0 * (-0.01 * sample.time_s).exp(),
                2e-6,
            );
            close(sample.conversion, 0.0, 0.0);
        }
        assert!(report.energy.integrated_heat_to_mold_j_per_m3 > 0.0);
        assert!(report.energy.relative_independent_residual < 1e-7);
        assert_eq!(report.peak.location, "initial-endpoint");
    }
}

#[test]
fn hotter_mold_produces_signed_inward_heat_without_invented_reaction_heat() {
    let mut spec = first_order();
    spec.thermal.mold_temperature_k = 380.0;
    spec.thermal.heat_transfer_w_per_m3_k = 15000.0;
    let mut control = controls(StiffMethod::Radau);
    control.end_time = 200.0;
    let report = evaluate(&spec, &control, &mut || false).unwrap();
    assert!(report.energy.integrated_heat_to_mold_j_per_m3 < 0.0);
    assert!(report.energy.independent_heat_to_mold_j_per_m3 < 0.0);
    assert!(report.energy.sensible_energy_change_j_per_m3 > 0.0);
    close(
        report.samples.last().unwrap().temperature_k,
        380.0 - 50.0 * (-2.0_f64).exp(),
        2e-5,
    );
    close(report.energy.released_reaction_energy_j_per_m3, 0.0, 0.0);
}

#[test]
fn independent_heat_audit_reports_and_resolves_quadrature_error() {
    let mut spec = first_order();
    spec.initial_temperature_k = 400.0;
    spec.thermal.mold_temperature_k = 300.0;
    spec.thermal.heat_capacity_j_per_kg_k = 1000.0;
    spec.thermal.heat_transfer_w_per_m3_k = 10000.0;
    let mut control = controls(StiffMethod::Radau);
    control.end_time = 500.0;
    control.rtol = 1e-11;
    control.atol = vec![1e-12, 1e-11];
    control.samples = 9;
    let coarse = evaluate(&spec, &control, &mut || false).unwrap();
    control.samples = 129;
    let fine = evaluate(&spec, &control, &mut || false).unwrap();
    assert!(coarse.energy.quadrature_refinement_difference_j_per_m3 > 1.0);
    assert!(
        fine.energy.quadrature_refinement_difference_j_per_m3
            < coarse.energy.quadrature_refinement_difference_j_per_m3 / 1000.0
    );
    assert!(
        fine.energy.independent_residual_j_per_m3.abs()
            < coarse.energy.independent_residual_j_per_m3.abs() / 1000.0
    );
    // The exact coordinate closure does not hide the coarse independent defect.
    assert!(
        coarse.energy.independent_residual_j_per_m3.abs()
            > coarse.energy.coordinate_closure_residual_j_per_m3.abs() + 1.0
    );
}

#[test]
fn full_thermally_coupled_cure_depletes_and_cross_solver_peaks_agree() {
    let spec = fixture();
    let bdf = evaluate(&spec, &controls(StiffMethod::Bdf), &mut || false).unwrap();
    let radau = evaluate(&spec, &controls(StiffMethod::Radau), &mut || false).unwrap();
    close(bdf.peak.temperature_k, radau.peak.temperature_k, 0.1);
    close(bdf.peak.time_s, radau.peak.time_s, 0.1);
    for report in [&bdf, &radau] {
        let last = report.samples.last().unwrap();
        assert!(
            last.conversion > 0.99,
            "final conversion={}",
            last.conversion
        );
        assert!(report.peak.temperature_k > spec.initial_temperature_k + 100.0);
        assert!(last.temperature_k < report.peak.temperature_k - 10.0);
        assert!(report.gel_event.is_some());
        assert_eq!(report.peak.location, "falling-temperature-rate-root");
        assert!(report.peak.event_time_tolerance_s.is_some());
        assert!(report.energy.integrated_heat_to_mold_j_per_m3 > 0.0);
        assert!(report.energy.relative_independent_residual < 2e-3);
        for pair in report.samples.windows(2) {
            assert!(pair[1].conversion + 1e-9 >= pair[0].conversion);
            assert!(
                pair[1].remaining_reaction_energy_j_per_m3
                    <= pair[0].remaining_reaction_energy_j_per_m3 + 1e-6
            );
        }
        close(
            report.energy.released_reaction_energy_j_per_m3
                + report.energy.final_remaining_reaction_energy_j_per_m3,
            report.energy.initial_remaining_reaction_energy_j_per_m3,
            1e-6,
        );
    }
}

#[test]
fn stronger_declared_heat_removal_reduces_this_fixture_peak() {
    let weak_spec = fixture();
    let mut strong_spec = weak_spec.clone();
    strong_spec.thermal.heat_transfer_w_per_m3_k = 50000.0;
    let control = controls(StiffMethod::Radau);
    let weak = evaluate(&weak_spec, &control, &mut || false).unwrap();
    let strong = evaluate(&strong_spec, &control, &mut || false).unwrap();
    assert!(strong.peak.temperature_k < weak.peak.temperature_k - 20.0);
    assert!(strong.samples.last().unwrap().conversion < weak.samples.last().unwrap().conversion);
}

#[test]
fn declared_reciprocal_rate_diffusion_policy_slows_low_mobility_cure() {
    let mut chemical = first_order();
    chemical.initial_conversion = 0.0;
    chemical.glass_transition.uncured_tg_k = 360.0;
    chemical.glass_transition.fully_cured_tg_k = 450.0;
    let mut restricted = chemical.clone();
    restricted.diffusion = DiffusionPolicy::Rabinowitch {
        rate_at_tg_per_s: 0.02,
        transition_width_k: 10.0,
    };
    let mut control = controls(StiffMethod::Radau);
    control.end_time = 100.0;
    let free = evaluate(&chemical, &control, &mut || false).unwrap();
    let slow = evaluate(&restricted, &control, &mut || false).unwrap();
    assert!(
        slow.samples.last().unwrap().conversion < free.samples.last().unwrap().conversion / 4.0
    );
    for point in &slow.samples {
        let x = point.conversion;
        let exact_tg = 360.0 + 90.0 * 0.5 * x / (1.0 - 0.5 * x);
        close(point.glass_transition_temperature_k, exact_tg, 1e-10);
    }
    restricted.diffusion = DiffusionPolicy::Rabinowitch {
        rate_at_tg_per_s: 1e100,
        transition_width_k: 10.0,
    };
    let mobile = evaluate(&restricted, &control, &mut || false).unwrap();
    close(
        mobile.samples.last().unwrap().conversion,
        free.samples.last().unwrap().conversion,
        1e-9,
    );
}

#[test]
fn initially_fully_cured_specimen_has_no_remaining_heat_source() {
    let mut spec = fixture();
    spec.initial_conversion = 1.0;
    let report = evaluate(&spec, &controls(StiffMethod::Radau), &mut || false).unwrap();
    assert!(report.gel_initially_reached);
    for point in &report.samples {
        close(point.conversion, 1.0, 0.0);
        close(point.temperature_k, 330.0, 0.0);
        close(point.cure_rate_per_s, 0.0, 0.0);
        close(point.remaining_reaction_energy_j_per_m3, 0.0, 0.0);
        close(
            point.glass_transition_temperature_k,
            spec.glass_transition.fully_cured_tg_k,
            1e-12,
        );
    }
}

#[test]
fn invalid_physical_parameters_refuse_before_solving() {
    let control = controls(StiffMethod::Bdf);
    for mutate in [
        |s: &mut CureSpec| s.initial_conversion = -0.1,
        |s: &mut CureSpec| s.initial_conversion = 1.1,
        |s: &mut CureSpec| s.kinetics.n = 0.5,
        |s: &mut CureSpec| s.kinetics.m = -1.0,
        |s: &mut CureSpec| s.kinetics.primary.pre_exponential_per_s = -0.1,
        |s: &mut CureSpec| s.thermal.density_kg_per_m3 = 0.0,
        |s: &mut CureSpec| s.thermal.reaction_enthalpy_j_per_kg = -1.0,
        |s: &mut CureSpec| s.glass_transition.lambda = 0.0,
        |s: &mut CureSpec| s.source.clear(),
        |s: &mut CureSpec| {
            s.diffusion = DiffusionPolicy::Rabinowitch {
                rate_at_tg_per_s: 0.0,
                transition_width_k: 1.0,
            }
        },
    ] {
        let mut spec = fixture();
        mutate(&mut spec);
        let error = evaluate(&spec, &control, &mut || false).unwrap_err();
        assert_eq!(error.code, "FCHEM-CLM-OUT-OF-REGIME");
    }
}

#[test]
fn trajectory_temperature_domain_is_enforced_without_clipping() {
    let mut spec = first_order();
    spec.thermal.reaction_enthalpy_j_per_kg = 300000.0;
    spec.thermal.heat_transfer_w_per_m3_k = 0.0;
    spec.temperature_range_k = [300.0, 350.0];
    let error = evaluate(&spec, &controls(StiffMethod::Radau), &mut || false).unwrap_err();
    assert_eq!(error.code, "FCHEM-CLM-OUT-OF-REGIME");
    assert!(error.what.contains("domain"));
}

#[test]
fn cancellation_and_work_caps_refuse_without_a_partial_success() {
    let spec = fixture();
    let mut control = controls(StiffMethod::Bdf);
    assert_eq!(
        evaluate(&spec, &control, &mut || true).unwrap_err().code,
        "FCHEM-WK-CANCELLED"
    );
    control.max_rhs_evaluations = 2;
    assert_eq!(
        evaluate(&spec, &control, &mut || false).unwrap_err().code,
        "FCHEM-WK-BUDGET"
    );
    control = controls(StiffMethod::Radau);
    let mut polls = 0;
    let error = evaluate(&spec, &control, &mut || {
        polls += 1;
        polls > 20
    })
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-WK-CANCELLED");
    assert!(polls > 20);
}

#[test]
fn identity_binds_all_parameters_and_json_preserves_estimated_scope() {
    let spec = first_order();
    let canonical = spec.canonical_json().unwrap();
    let parsed = mini_json::parse_json(&canonical).unwrap();
    assert!(parsed.get("diffusion").is_some());
    for mutate in [
        |s: &mut CureSpec| s.source.push_str(" revised"),
        |s: &mut CureSpec| s.thermal.reaction_enthalpy_j_per_kg += 1.0,
        |s: &mut CureSpec| s.kinetics.primary.pre_exponential_per_s += 1e-15,
        |s: &mut CureSpec| s.glass_transition.lambda += 1e-15,
        |s: &mut CureSpec| s.temperature_range_k[1] += 1.0,
        |s: &mut CureSpec| s.gel_conversion += 1e-15,
    ] {
        let mut edited = spec.clone();
        mutate(&mut edited);
        assert_ne!(edited.canonical_json().unwrap(), canonical);
    }
    let mut control = controls(StiffMethod::Radau);
    control.end_time = 20.0;
    control.samples = 11;
    let report = evaluate(&spec, &control, &mut || false).unwrap();
    assert_eq!(report.samples.len(), control.samples);
    let json = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(json.get("evidence").unwrap().as_str(), Some("Estimated"));
    assert_eq!(json.get("admitted").unwrap().as_bool(), Some(false));
    let energy = json.get("energy").unwrap();
    assert_eq!(energy.get("units").unwrap().as_str(), Some("J/m^3"));
    assert!(
        energy
            .get("independent_residual")
            .unwrap()
            .as_f64()
            .unwrap()
            .is_finite()
    );
    assert_eq!(json.get("trajectory").unwrap().as_arr().unwrap().len(), 11);
}

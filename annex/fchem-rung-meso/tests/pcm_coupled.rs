use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_coupled::{
    CommonTemperatureBody, CoupledBathStage, CoupledClass, CoupledControls, CoupledPopulation,
    ExponentialGrowthClock, ExponentialTemperatureHazard, MAX_COUPLED_STAGES, MAX_COUPLED_WORK,
    coupled_recharge,
};
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, ThermalReduction,
    isothermal_recharge,
};
fn r(s: &str) -> Rational {
    s.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(s: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(s, s), "SYNTHETIC coupled-population control").unwrap()
}
fn uncertain(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(lo, hi), "SYNTHETIC retained uncertainty").unwrap()
}
fn temperature_law(theta: &str) -> ExponentialTemperatureHazard {
    ExponentialTemperatureHazard::new(
        q("295"),
        q(theta),
        bounds("280", "320"),
        "SYNTHETIC exponential hazard assumption; not fitted PCM kinetics",
    )
    .unwrap()
}
fn raw_class(name: &str, weight: &str, radius: &str, rate: &str) -> CapsuleClass {
    CapsuleClass::new(
        name,
        r(weight),
        q(radius),
        "SYNTHETIC core A / shell B; initially fully remelted; no later melting",
        HazardCard::new(
            r("0.000005"),
            q(rate),
            q("0"),
            q("0"),
            bounds("280", "320"),
            bounds("0.0000001", "0.00001"),
        )
        .unwrap(),
        GrowthLaw::Instantaneous,
    )
    .unwrap()
}
fn class(name: &str, weight: &str, radius: &str, rate: &str) -> CoupledClass {
    CoupledClass::new(raw_class(name, weight, radius, rate), temperature_law("1")).unwrap()
}
fn body(capacity: &str, initial: &str) -> CommonTemperatureBody {
    CommonTemperatureBody::new(
        q(capacity), q(initial), bounds("280", "320"), q("330"),
        q("0.001"), r("0.01"),
        "SYNTHETIC whole-specimen sensible C including shell/matrix; rapid internal relaxation at every supplied boundary",
    ).unwrap()
}
fn population(
    classes: Vec<CoupledClass>,
    energy: &str,
    capacity: &str,
    initial: &str,
) -> CoupledPopulation {
    CoupledPopulation::new(
        classes, q(energy),
        "SYNTHETIC original specimen crystallization exotherm; listed shares allocate that energy, not melting DSC, count or core-mass weights",
        body(capacity, initial),
    ).unwrap()
}
fn one(energy: &str) -> CoupledPopulation {
    population(
        vec![class("one", "1", "0.000005", "1/60")],
        energy,
        "1",
        "295",
    )
}
fn stage(label: &str, duration: &str, bath: &str, conductance: &str) -> CoupledBathStage {
    CoupledBathStage::new(label, q(duration), q(bath), q(conductance)).unwrap()
}
fn controls() -> CoupledControls {
    CoupledControls {
        maximum_step_s: 10.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-9,
        fraction_tolerance: 1e-9,
        energy_tolerance_j: 1e-8,
        maximum_work: 1_000_000,
    }
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} differs from {expected:.17e} by {:.3e}, tolerance {tolerance:.3e}",
        (actual - expected).abs()
    );
}
// Independent separated ODE integral, not the coupled stepper's thermal update.
fn integral_to_fraction(x: f64, a: f64) -> f64 {
    const N: usize = 2048;
    let h = x / N as f64;
    let integrand = |v: f64| (a * v).exp() / (1.0 - v);
    let mut sum = integrand(0.0) + integrand(x);
    for index in 1..N {
        sum += if index % 2 == 0 { 2.0 } else { 4.0 } * integrand(index as f64 * h);
    }
    sum * h / 3.0
}
fn adiabatic_reference(a: f64, normalized_time: f64) -> f64 {
    let mut lo = 0.0;
    let mut hi = 0.999999;
    for _ in 0..56 {
        let mid = (lo + hi) * 0.5;
        if integral_to_fraction(mid, a) > normalized_time {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (lo + hi) * 0.5
}
#[test]
fn recalescence_matches_independent_quadrature_and_rejects_the_prescribed_temperature_control() {
    for (energy, rise, plan_answer) in
        [("0", 0.0, 0.6321), ("1/2", 0.5, 0.5713), ("5", 5.0, 0.3199)]
    {
        let model = one(energy);
        let result =
            coupled_recharge(&model, &[stage("adiabatic", "60", "295", "0")], controls()).unwrap();
        let trace = result.final_trace();
        let reference = adiabatic_reference(rise, 1.0);
        near(trace.crystallized_energy_fraction, reference, 5e-7);
        near(trace.crystallized_energy_fraction, plan_answer, 1e-3);
        near(trace.temperature_k, 295.0 + rise * reference, 3e-6);
        near(
            trace.sensible_energy_change_j,
            trace.released_crystallization_energy_j,
            1e-9,
        );
        assert_eq!(trace.boundary_heat_j, 0.0);
        assert!(trace.energy_residual_j.abs() < 1e-9);
        assert_eq!(result.model_status(), "Estimated");
        assert!(!result.admitted());
        if rise == 5.0 {
            let wrong_prescribed_fraction = 1.0 - (-1.0_f64).exp();
            assert!(wrong_prescribed_fraction - trace.crystallized_energy_fraction > 0.3);
            assert!(wrong_prescribed_fraction / trace.crystallized_energy_fraction > 1.9);
        }
    }
}
#[test]
fn zero_hazard_gives_exact_newton_cooling_and_keeps_the_full_latent_inventory() {
    let model = population(
        vec![class("inactive", "1", "0.000005", "0")],
        "5",
        "4",
        "305",
    );
    let history = [
        stage("cool", "10", "290", "1"),
        stage("warm", "5", "300", "2"),
    ];
    let result = coupled_recharge(&model, &history, controls()).unwrap();
    let first = 290.0 + 15.0 * (-2.5_f64).exp();
    let second = 300.0 + (first - 300.0) * (-2.5_f64).exp();
    for (trace, expected) in result.traces().iter().zip([first, second]) {
        near(trace.temperature_k, expected, 1e-11);
        near(trace.boundary_heat_j, 4.0 * (expected - 305.0), 1e-10);
        assert_eq!(trace.released_crystallization_energy_j, 0.0);
        assert_eq!(trace.remaining_crystallization_energy_j, 5.0);
        assert_eq!(trace.classes[0].survival, 1.0);
        assert_eq!(trace.classes[0].crystallized_fraction, 0.0);
    }
}
#[test]
fn zero_energy_retains_temperature_dependent_nucleation_along_newton_cooling() {
    let entry = CoupledClass::new(
        raw_class("one", "1", "0.000005", "1/60"),
        temperature_law("2"),
    )
    .unwrap();
    let model = population(vec![entry], "0", "1", "300");
    let result =
        coupled_recharge(&model, &[stage("cool", "60", "295", "1/30")], controls()).unwrap();
    let mut sum = 0.0;
    const N: usize = 4096;
    for index in 0..=N {
        let t = 60.0 * index as f64 / N as f64;
        let temperature = 295.0 + 5.0 * (-t / 30.0).exp();
        let rate = (-(temperature - 295.0) / 2.0).exp() / 60.0;
        let coefficient = if index == 0 || index == N {
            1.0
        } else if index % 2 == 0 {
            2.0
        } else {
            4.0
        };
        sum += coefficient * rate;
    }
    let depth = sum * (60.0 / N as f64) / 3.0;
    near(
        result.final_trace().classes[0].survival,
        (-depth).exp(),
        5e-7,
    );
    near(
        result.final_trace().temperature_k,
        295.0 + 5.0 * (-2.0_f64).exp(),
        1e-10,
    );
    assert_eq!(result.final_trace().released_crystallization_energy_j, 0.0);
}
#[test]
fn independent_small_step_limit_has_second_order_convergence() {
    let model = one("5");
    let mut errors = Vec::new();
    for maximum in [8.0, 4.0, 2.0] {
        let result = coupled_recharge(
            &model,
            &[stage("adiabatic", "64", "295", "0")],
            CoupledControls {
                maximum_step_s: maximum,
                temperature_tolerance_k: 1.0,
                fraction_tolerance: 1.0,
                ..controls()
            },
        )
        .unwrap();
        let expected = adiabatic_reference(5.0, 64.0 / 60.0);
        errors.push((result.final_trace().crystallized_energy_fraction - expected).abs());
    }
    assert!(errors[0] > 3.5 * errors[1], "{errors:?}");
    assert!(errors[1] > 3.5 * errors[2], "{errors:?}");
}
#[test]
fn chronological_stages_preserve_every_class_source_and_original_energy_inventory() {
    let model = population(
        vec![
            class("large", "1/2", "0.000005", "1/60"),
            class("small", "1/2", "0.000001", "1/60"),
        ],
        "10",
        "2",
        "295",
    );
    let history = [
        stage("first", "60", "295", "0"),
        stage("second", "60", "290", "1/10"),
    ];
    let result = coupled_recharge(&model, &history, controls()).unwrap();
    assert_eq!(result.population(), &model);
    assert_eq!(result.stages(), &history);
    assert_eq!(result.controls(), controls());
    assert_eq!(result.traces()[0].elapsed_s, r("60"));
    assert_eq!(result.final_trace().elapsed_s, r("120"));
    for (previous, current) in result.traces()[0]
        .classes
        .iter()
        .zip(&result.final_trace().classes)
    {
        assert_eq!(previous.name, current.name);
        assert!(current.survival < previous.survival);
        assert!(current.crystallized_fraction > previous.crystallized_fraction);
        assert_eq!(current.full_crystallization_energy_j, 5.0);
        near(
            current.released_crystallization_energy_j + current.remaining_crystallization_energy_j,
            5.0,
            1e-13,
        );
    }
    for trace in result.traces() {
        near(
            trace.released_crystallization_energy_j + trace.remaining_crystallization_energy_j,
            10.0,
            1e-12,
        );
        near(
            trace.sensible_energy_change_j,
            trace.released_crystallization_energy_j + trace.boundary_heat_j,
            1e-8,
        );
        near(
            trace.crystallized_energy_fraction + trace.uncrystallized_energy_fraction,
            1.0,
            1e-14,
        );
        assert!(
            trace.diagnostics.maximum_accepted_local_temperature_error_k
                <= controls().temperature_tolerance_k
        );
        assert!(
            trace.diagnostics.maximum_accepted_local_fraction_error
                <= controls().fraction_tolerance
        );
        assert!(
            trace.diagnostics.maximum_absolute_energy_residual_j <= controls().energy_tolerance_j
        );
    }
    assert!(result.final_trace().temperature_k < result.traces()[0].temperature_k);
    assert!(result.final_trace().classes[1].survival > result.final_trace().classes[0].survival);
}
#[test]
fn splitting_an_unchanged_bath_stage_does_not_restart_the_population() {
    let model = one("5");
    let uninterrupted =
        coupled_recharge(&model, &[stage("whole", "120", "295", "0")], controls()).unwrap();
    let segmented = coupled_recharge(
        &model,
        &[
            stage("first", "40", "295", "0"),
            stage("second", "80", "295", "0"),
        ],
        controls(),
    )
    .unwrap();
    near(
        segmented.final_trace().temperature_k,
        uninterrupted.final_trace().temperature_k,
        2e-7,
    );
    near(
        segmented.final_trace().classes[0].survival,
        uninterrupted.final_trace().classes[0].survival,
        1e-7,
    );
    assert!(
        segmented.final_trace().classes[0].survival < segmented.traces()[0].classes[0].survival
    );
}
#[test]
fn class_permutation_splitting_and_mass_scaling_preserve_the_physics() {
    let entries = vec![
        class("fast", "1/2", "0.000005", "1/60"),
        class("slow", "1/2", "0.000001", "1/60"),
    ];
    let baseline = population(entries.clone(), "10", "2", "295");
    let history = [stage("finite bath", "90", "290", "1/10")];
    let original = coupled_recharge(&baseline, &history, controls()).unwrap();
    let reversed = population(entries.iter().rev().cloned().collect(), "10", "2", "295");
    assert_eq!(
        original,
        coupled_recharge(&reversed, &history, controls()).unwrap()
    );
    let split = population(
        vec![
            class("fast_a", "1/4", "0.000005", "1/60"),
            class("fast_b", "1/4", "0.000005", "1/60"),
            class("slow", "1/2", "0.000001", "1/60"),
        ],
        "10",
        "2",
        "295",
    );
    let split = coupled_recharge(&split, &history, controls()).unwrap();
    near(
        split.final_trace().temperature_k,
        original.final_trace().temperature_k,
        1e-9,
    );
    near(
        split.final_trace().crystallized_energy_fraction,
        original.final_trace().crystallized_energy_fraction,
        1e-10,
    );
    let scaled = population(entries, "70", "14", "295");
    let scaled = coupled_recharge(
        &scaled,
        &[stage("finite bath", "90", "290", "7/10")],
        CoupledControls {
            energy_tolerance_j: 7.0 * controls().energy_tolerance_j,
            ..controls()
        },
    )
    .unwrap();
    near(
        scaled.final_trace().temperature_k,
        original.final_trace().temperature_k,
        1e-9,
    );
    near(
        scaled.final_trace().crystallized_energy_fraction,
        original.final_trace().crystallized_energy_fraction,
        1e-10,
    );
    near(
        scaled.final_trace().released_crystallization_energy_j,
        7.0 * original.final_trace().released_crystallization_energy_j,
        1e-8,
    );
    near(
        scaled.final_trace().boundary_heat_j,
        7.0 * original.final_trace().boundary_heat_j,
        1e-8,
    );
}
#[test]
fn a_zero_hazard_tail_is_not_renormalized_or_lost_in_thermal_feedback() {
    let model = population(
        vec![
            class("active", "1/3", "0.000005", "1/60"),
            class("inactive", "2/3", "0.000005", "0"),
        ],
        "6",
        "2",
        "295",
    );
    let result = coupled_recharge(&model, &[stage("long", "600", "295", "0")], controls()).unwrap();
    let trace = result.final_trace();
    assert!(trace.crystallized_energy_fraction < 1.0 / 3.0);
    assert!(trace.uncrystallized_energy_fraction > 2.0 / 3.0);
    assert_eq!(trace.classes[1].survival, 1.0);
    assert_eq!(trace.classes[1].remaining_crystallization_energy_j, 4.0);
    assert!(trace.temperature_k < 296.0);
    near(
        trace.sensible_energy_change_j,
        trace.released_crystallization_energy_j,
        1e-8,
    );
}
#[test]
fn tiny_hazards_and_weak_heat_transfer_are_not_rounded_into_missing_inputs() {
    let model = population(
        vec![class("tiny", "1", "0.000005", "1/100000000000000000000")],
        "1",
        "1",
        "295",
    );
    let result = coupled_recharge(&model, &[stage("tiny", "1", "295", "0")], controls()).unwrap();
    near(
        result.final_trace().classes[0].crystallized_fraction,
        1e-20,
        1e-30,
    );
    near(
        result.final_trace().released_crystallization_energy_j,
        1e-20,
        1e-30,
    );
    let zero = population(vec![class("zero", "1", "0.000005", "0")], "0", "1", "295");
    let weak = coupled_recharge(
        &zero,
        &[stage("weak", "1", "290", "1/1000000000000")],
        controls(),
    )
    .unwrap();
    near(
        weak.final_trace().boundary_heat_j,
        5.0 * (-1e-12_f64).exp_m1(),
        1e-24,
    );
}
#[test]
fn uncertain_inputs_and_unsourced_commands_are_refused_without_nominal_selection() {
    let theta = uncertain("1", "2").with_nominal(r("1")).unwrap();
    let failure =
        ExponentialTemperatureHazard::new(q("295"), theta, bounds("280", "320"), "explicit law")
            .unwrap_err();
    assert_eq!(failure.code, RefusalCode::NetworkDomain);
    assert!(failure.reason.contains("uncertain support"));
    assert!(
        CoupledPopulation::new(
            vec![class("one", "1", "0.000005", "1/60")],
            uncertain("4", "5"),
            "original specimen energy",
            body("1", "295"),
        )
        .is_err()
    );
    assert!(
        CommonTemperatureBody::new(
            uncertain("1", "2"),
            q("295"),
            bounds("280", "320"),
            q("330"),
            q("0.001"),
            r("0.01"),
            "sensible-only and rapid internal relaxation",
        )
        .is_err()
    );
    assert!(CoupledBathStage::new("hold", uncertain("59", "60"), q("295"), q("0")).is_err());
    assert!(CoupledBathStage::new("hold", q("60"), uncertain("294", "295"), q("0")).is_err());
    assert!(CoupledBathStage::new("hold", q("60"), q("295"), uncertain("0", "1")).is_err());
    assert!(
        CoupledBathStage::new("hold", QuantityInput::command(r("60")), q("295"), q("0")).is_err()
    );
    let uncertain_radius = CapsuleClass::new(
        "range",
        r("1"),
        uncertain("0.000004", "0.000005"),
        "original state",
        raw_class("card", "1", "0.000005", "1/60").hazard().clone(),
        GrowthLaw::Instantaneous,
    )
    .unwrap();
    assert!(CoupledClass::new(uncertain_radius, temperature_law("1")).is_err());
}
#[test]
fn finite_growth_is_retained_while_duplicate_classes_and_incomplete_energy_shares_are_refused() {
    let base = raw_class("one", "1", "0.000005", "1/60");
    let growth = CapsuleClass::new(
        "one",
        r("1"),
        q("0.000005"),
        "finite growth class",
        base.hazard().clone(),
        GrowthLaw::Linear {
            duration_s: q("30"),
            valid_temperature_k: bounds("280", "320"),
        },
    )
    .unwrap();
    let coupled = CoupledClass::new(growth.clone(), temperature_law("1")).unwrap();
    assert_eq!(coupled.class().growth(), growth.growth());
    assert!(
        CoupledPopulation::new(
            vec![
                class("duplicate", "1/2", "0.000005", "1/60"),
                class("duplicate", "1/2", "0.000001", "1/60")
            ],
            q("5"),
            "explicit energy",
            body("1", "295"),
        )
        .is_err()
    );
    assert!(
        CoupledPopulation::new(
            vec![class("partial", "1/2", "0.000005", "1/60")],
            q("5"),
            "explicit energy",
            body("1", "295"),
        )
        .is_err()
    );
    assert!(
        CoupledPopulation::new(Vec::new(), q("5"), "explicit energy", body("1", "295")).is_err()
    );
}
#[test]
fn internal_resistance_melting_and_temperature_extrapolation_are_refused() {
    assert!(
        CommonTemperatureBody::new(
            q("1"),
            q("295"),
            bounds("280", "320"),
            q("330"),
            q("0.1"),
            r("0.01"),
            "large internal resistance",
        )
        .is_err()
    );
    assert!(
        CommonTemperatureBody::new(
            q("1"),
            q("295"),
            bounds("280", "330"),
            q("330"),
            q("0.001"),
            r("0.01"),
            "would permit remelting",
        )
        .is_err()
    );
    let model = one("5");
    assert!(coupled_recharge(&model, &[stage("hot", "60", "330", "1")], controls()).is_err());
    let narrow = CommonTemperatureBody::new(
        q("1"),
        q("295"),
        bounds("290", "298"),
        q("330"),
        q("0.001"),
        r("0.01"),
        "narrow thermal support",
    )
    .unwrap();
    let narrow =
        CoupledPopulation::new(model.classes().to_vec(), q("5"), "explicit energy", narrow)
            .unwrap();
    let error =
        coupled_recharge(&narrow, &[stage("adiabatic", "60", "295", "0")], controls()).unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert!(
        ThermalReduction::new(
            DrivingTemperature::Core,
            bounds("280", "320"),
            bounds("0", "60"),
            q("5"),
            q("0.001"),
            r("0.01"),
            r("0.01"),
            "self heating outside prescribed-history subset",
        )
        .is_err()
    );
}
#[test]
fn work_and_precision_limits_return_refusals_instead_of_partial_success() {
    let model = one("5");
    let history = [stage("adiabatic", "60", "295", "0")];
    let work = coupled_recharge(
        &model,
        &history,
        CoupledControls {
            maximum_work: 1,
            ..controls()
        },
    )
    .unwrap_err();
    assert!(work.reason.contains("work allowance"));
    let precision = coupled_recharge(
        &model,
        &history,
        CoupledControls {
            minimum_step_s: 60.0,
            maximum_step_s: 60.0,
            temperature_tolerance_k: 1e-8,
            fraction_tolerance: 1e-8,
            ..controls()
        },
    )
    .unwrap_err();
    assert!(precision.reason.contains("minimum step"));
    for bad in [
        CoupledControls {
            maximum_work: MAX_COUPLED_WORK + 1,
            ..controls()
        },
        CoupledControls {
            fraction_tolerance: f64::NAN,
            ..controls()
        },
        CoupledControls {
            minimum_step_s: 100.0,
            ..controls()
        },
        CoupledControls {
            energy_tolerance_j: 0.0,
            ..controls()
        },
    ] {
        assert!(coupled_recharge(&model, &history, bad).is_err());
    }
    assert!(coupled_recharge(&model, &[], controls()).is_err());
    assert!(
        coupled_recharge(
            &model,
            &vec![history[0].clone(); MAX_COUPLED_STAGES + 1],
            controls()
        )
        .is_err()
    );
}
#[test]
fn exponential_overflow_is_a_typed_domain_refusal() {
    let law = ExponentialTemperatureHazard::new(
        q("300"),
        q("1/1000000000000000000000000000000"),
        bounds("280", "320"),
        "SYNTHETIC deliberately unrepresentable exponential rate",
    )
    .unwrap();
    let entry = CoupledClass::new(raw_class("one", "1", "0.000005", "1"), law).unwrap();
    let model = population(vec![entry], "0", "1", "295");
    let error =
        coupled_recharge(&model, &[stage("hold", "60", "295", "0")], controls()).unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert!(error.reason.contains("overflows"));
}

#[test]
fn negative_energy_conductance_relaxation_and_reference_rates_are_refused() {
    assert!(
        CoupledPopulation::new(
            vec![class("one", "1", "0.000005", "1/60")],
            q("-1"),
            "negative energy must not become a cooling source",
            body("1", "295"),
        )
        .is_err()
    );
    assert!(CoupledBathStage::new("hold", q("60"), q("295"), q("-1")).is_err());
    assert!(
        CommonTemperatureBody::new(
            q("1"),
            q("295"),
            bounds("280", "320"),
            q("330"),
            q("-0.001"),
            r("0.01"),
            "negative ratio",
        )
        .is_err()
    );
    assert!(
        HazardCard::new(
            r("0.000005"),
            q("-1"),
            q("0"),
            q("0"),
            bounds("280", "320"),
            bounds("0.0000001", "0.00001"),
        )
        .is_err()
    );
}

#[test]
fn a_nearly_complete_class_keeps_its_positive_tail_and_bracketed_energy_release() {
    let model = population(
        vec![class("fast", "1", "0.000005", "1")],
        "1/1000",
        "1",
        "295",
    );
    let result = coupled_recharge(
        &model,
        &[stage("near complete", "60", "295", "0")],
        controls(),
    )
    .unwrap();
    let trace = result.final_trace();
    let survival = trace.classes[0].survival;
    // For 0 <= T-T0 <= 0.001 K, the instantaneous hazard stays between
    // exp(-0.001) and 1 /s, independently of the numerical integrator.
    assert!(survival >= (-60.0_f64).exp());
    assert!(survival <= (-60.0 * (-0.001_f64).exp()).exp());
    assert!(trace.classes[0].remaining_crystallization_energy_j > 0.0);
    near(trace.sensible_energy_change_j, 0.001, 1e-9);
    assert!(trace.energy_residual_j.abs() < controls().energy_tolerance_j);
}

fn linear_class(name: &str, weight: &str, rate: &str, duration: &str, theta: &str) -> CoupledClass {
    let base = raw_class(name, weight, "0.000005", rate);
    let finite = CapsuleClass::new(
        name,
        r(weight),
        base.radius_m().clone(),
        base.state(),
        base.hazard().clone(),
        GrowthLaw::Linear {
            duration_s: q(duration),
            valid_temperature_k: bounds("280", "320"),
        },
    )
    .unwrap();
    CoupledClass::new(finite, temperature_law(theta)).unwrap()
}
fn growth_controls() -> CoupledControls {
    CoupledControls {
        maximum_step_s: 5.0,
        temperature_tolerance_k: 1e-7,
        fraction_tolerance: 1e-8,
        maximum_work: MAX_COUPLED_WORK,
        ..controls()
    }
}

// Independent closed form: X is the convolution of first-nucleation density
// lambda*exp(-lambda*u) with min((t-u)/tau, 1), not 1-exp(-lambda*t).
fn linear_exact(rate: f64, duration: f64, time: f64) -> (f64, f64, f64) {
    let survival = (-rate * time).exp();
    let recent = time.min(duration);
    let earlier_survival = (-rate * (time - recent)).exp();
    let growing = earlier_survival * -(-rate * recent).exp_m1();
    let crystal = if time <= duration {
        (time + (-rate * time).exp_m1() / rate) / duration
    } else {
        1.0 - earlier_survival * -(-rate * duration).exp_m1() / (rate * duration)
    };
    (survival, crystal, growing)
}

#[test]
fn finite_growth_matches_independent_convolution_and_existing_isothermal_population() {
    let entry = linear_class("growing", "1", "1/30", "30", "1");
    let population_ = CapsulePopulation::new(
        vec![entry.class().clone()],
        ThermalReduction::new(
            DrivingTemperature::Core,
            bounds("280", "320"),
            bounds("0", "1000"),
            q("0"),
            q("0.001"),
            r("0.01"),
            r("0.01"),
            "SYNTHETIC zero-feedback constant-temperature numerical comparison",
        )
        .unwrap(),
    )
    .unwrap();
    let model = population(vec![entry], "0", "1", "295");
    for time in ["2", "20", "30", "60", "600"] {
        let result = coupled_recharge(
            &model,
            &[stage("constant", time, "295", "0")],
            CoupledControls {
                maximum_step_s: 17.0,
                ..growth_controls()
            },
        )
        .unwrap();
        let row = &result.final_trace().classes[0];
        let (survival, crystal, growing) = linear_exact(1.0 / 30.0, 30.0, time.parse().unwrap());
        near(row.survival, survival, 3e-14);
        near(row.crystallized_fraction, crystal, 3e-13);
        near(row.nucleated_growing_fraction, growing, 3e-13);
        near(row.uncrystallized_fraction, 1.0 - crystal, 3e-13);
        near(
            row.nucleated_uncrystallized_fraction + row.survival,
            row.uncrystallized_fraction,
            3e-14,
        );
        let existing = isothermal_recharge(&population_, q("295"), q(time)).unwrap();
        let known = existing.recovered_fraction();
        assert!(row.crystallized_fraction >= known.lo() - 3e-13);
        assert!(row.crystallized_fraction <= known.hi() + 3e-13);
        assert!(row.crystallized_fraction < 1.0 - row.survival);
    }
}

// A separate fourth-order integration of the two early-time ODEs, before any
// cohort can mature: H'=lambda_ref*exp(-a*X), X'=(1-exp(-H))/tau.
// It does not use the coupled solver's heat step, root, or cohort quadrature.
fn finite_adiabatic_reference(rise: f64, rate: f64, tau: f64, time: f64) -> (f64, f64) {
    assert!(time <= tau);
    let mut h = 0.0;
    let mut x = 0.0;
    const N: usize = 20_000;
    let dt = time / N as f64;
    let derivative =
        |depth: f64, crystal: f64| (rate * (-rise * crystal).exp(), -(-depth).exp_m1() / tau);
    for _ in 0..N {
        let a = derivative(h, x);
        let b = derivative(h + dt * a.0 / 2.0, x + dt * a.1 / 2.0);
        let c = derivative(h + dt * b.0 / 2.0, x + dt * b.1 / 2.0);
        let d = derivative(h + dt * c.0, x + dt * c.1);
        h += dt * (a.0 + 2.0 * b.0 + 2.0 * c.0 + d.0) / 6.0;
        x += dt * (a.1 + 2.0 * b.1 + 2.0 * c.1 + d.1) / 6.0;
    }
    ((-h).exp(), x)
}

#[test]
fn finite_growth_feedback_matches_independent_ode_and_closes_sensible_plus_latent_energy() {
    let model = population(
        vec![linear_class("slow growth", "1", "1/60", "120", "1")],
        "5",
        "1",
        "295",
    );
    // The retained-history norm controls an entire birth-time interval rather
    // than only the endpoint. Keep this declared local tolerance within the
    // work allowance while retaining the independent 2e-6 accuracy checks below.
    let numeric = CoupledControls {
        fraction_tolerance: 1e-7,
        ..growth_controls()
    };
    let result =
        coupled_recharge(&model, &[stage("adiabatic", "60", "295", "0")], numeric).unwrap();
    let expected = finite_adiabatic_reference(5.0, 1.0 / 60.0, 120.0, 60.0);
    let trace = result.final_trace();
    let row = &trace.classes[0];
    near(row.survival, expected.0, 2e-6);
    near(row.crystallized_fraction, expected.1, 2e-6);
    near(trace.temperature_k, 295.0 + 5.0 * expected.1, 1e-5);
    near(
        trace.sensible_energy_change_j,
        trace.released_crystallization_energy_j,
        1e-8,
    );
    near(
        trace.released_crystallization_energy_j + trace.remaining_crystallization_energy_j,
        5.0,
        1e-12,
    );
    assert!(row.nucleated_uncrystallized_fraction > 0.2);
    assert!(row.uncrystallized_fraction > row.survival);
    assert!(trace.diagnostics.maximum_accepted_local_fraction_error <= numeric.fraction_tolerance);
    assert!(trace.energy_residual_j.abs() <= growth_controls().energy_tolerance_j);
}

#[test]
fn finite_growth_retains_second_order_feedback_convergence() {
    let model = population(
        vec![linear_class("one", "1", "1/60", "120", "1")],
        "5",
        "1",
        "295",
    );
    let expected = finite_adiabatic_reference(5.0, 1.0 / 60.0, 120.0, 64.0);
    let mut errors = Vec::new();
    for maximum in [8.0, 4.0, 2.0] {
        let result = coupled_recharge(
            &model,
            &[stage("hold", "64", "295", "0")],
            CoupledControls {
                maximum_step_s: maximum,
                temperature_tolerance_k: 1.0,
                fraction_tolerance: 1.0,
                ..growth_controls()
            },
        )
        .unwrap();
        errors.push((result.final_trace().classes[0].crystallized_fraction - expected.1).abs());
    }
    assert!(errors[0] > 3.5 * errors[1], "{errors:?}");
    assert!(errors[1] > 3.5 * errors[2], "{errors:?}");
}

#[test]
fn finite_growth_crosses_bath_boundaries_without_renucleating_or_resetting_cohorts() {
    let model = population(
        vec![linear_class("one", "1", "1/30", "30", "1")],
        "0",
        "1",
        "295",
    );
    let history = [
        stage("first", "20", "295", "0"),
        stage("second", "40", "295", "0"),
    ];
    let result = coupled_recharge(&model, &history, growth_controls()).unwrap();
    let whole = coupled_recharge(
        &model,
        &[stage("whole", "60", "295", "0")],
        growth_controls(),
    )
    .unwrap();
    let first = &result.traces()[0].classes[0];
    let last = &result.final_trace().classes[0];
    near(
        last.crystallized_fraction,
        whole.final_trace().classes[0].crystallized_fraction,
        2e-14,
    );
    near(last.survival, (-2.0_f64).exp(), 2e-14);
    near(
        last.nucleated_growing_fraction,
        (-1.0_f64).exp() - (-2.0_f64).exp(),
        2e-14,
    );
    assert!(last.crystallized_fraction > first.crystallized_fraction);
    assert!(last.nucleated_uncrystallized_fraction < first.nucleated_uncrystallized_fraction);
    assert_eq!(result.population(), &model);
    assert_eq!(result.stages(), &history);
}

#[test]
fn earlier_nuclei_keep_growing_when_a_hot_bath_suppresses_new_nucleation() {
    let model = population(
        vec![linear_class("one", "1", "1/30", "60", "1")],
        "1/1000",
        "1",
        "295",
    );
    let result = coupled_recharge(
        &model,
        &[
            stage("nucleate", "10", "295", "0"),
            stage("warm", "60", "310", "1"),
        ],
        CoupledControls {
            maximum_step_s: 0.25,
            fraction_tolerance: 1e-7,
            temperature_tolerance_k: 1e-6,
            ..growth_controls()
        },
    )
    .unwrap();
    let first = &result.traces()[0].classes[0];
    let last = &result.final_trace().classes[0];
    assert!(last.survival < first.survival);
    assert!(first.survival - last.survival < 0.005);
    assert!(last.crystallized_fraction > first.crystallized_fraction + 0.2);
    assert!(last.released_crystallization_energy_j > first.released_crystallization_energy_j);
    assert!(last.nucleated_growing_fraction < 0.005);
    assert!(result.final_trace().energy_residual_j.abs() < 1e-8);
}

#[test]
fn finite_growth_preserves_tiny_initial_crystals_and_late_growing_tails() {
    let tiny = population(
        vec![linear_class("tiny", "1", "1/1000000000000", "30", "1")],
        "0",
        "1",
        "295",
    );
    let early = coupled_recharge(
        &tiny,
        &[stage("early", "1/1000", "295", "0")],
        growth_controls(),
    )
    .unwrap();
    let row = &early.final_trace().classes[0];
    assert!(row.crystallized_fraction > 0.0);
    near(
        row.crystallized_fraction / (1e-12 * 1e-6 / 60.0),
        1.0,
        1e-12,
    );
    assert!(row.nucleated_growing_fraction > row.crystallized_fraction);
    assert!(row.nucleated_uncrystallized_fraction > 0.0);
    let late = population(
        vec![linear_class("late", "1", "1", "30", "1000000000000")],
        "1/1000",
        "1",
        "295",
    );
    let late = coupled_recharge(
        &late,
        &[stage("late", "100", "295", "0")],
        growth_controls(),
    )
    .unwrap();
    let row = &late.final_trace().classes[0];
    assert_eq!(row.crystallized_fraction, 1.0);
    assert!(row.uncrystallized_fraction > 0.0);
    assert!(row.nucleated_uncrystallized_fraction > 0.0);
    assert!(row.remaining_crystallization_energy_j > 0.0);
    let expected_tail = (-70.0_f64).exp() * -(-30.0_f64).exp_m1() / 30.0;
    near(row.uncrystallized_fraction / expected_tail, 1.0, 1e-10);
}

#[test]
fn finite_growth_requires_point_duration_and_whole_temperature_domain_and_charges_cohort_work() {
    let base = raw_class("one", "1", "0.000005", "1/30");
    let make = |duration, valid_temperature_k| {
        CapsuleClass::new(
            "one",
            r("1"),
            q("0.000005"),
            "SYNTHETIC finite growth",
            base.hazard().clone(),
            GrowthLaw::Linear {
                duration_s: duration,
                valid_temperature_k,
            },
        )
        .unwrap()
    };
    assert!(
        CoupledClass::new(
            make(uncertain("20", "30"), bounds("280", "320")),
            temperature_law("1")
        )
        .is_err()
    );
    let narrow =
        CoupledClass::new(make(q("30"), bounds("290", "300")), temperature_law("1")).unwrap();
    let error = CoupledPopulation::new(
        vec![narrow],
        q("1"),
        "SYNTHETIC allocation",
        body("1", "295"),
    )
    .unwrap_err();
    assert!(error.reason.contains("growth"));
    let model = population(
        vec![linear_class("one", "1", "1/30", "120", "1")],
        "0",
        "1",
        "295",
    );
    let result = coupled_recharge(
        &model,
        &[stage("hold", "30", "295", "0")],
        growth_controls(),
    )
    .unwrap();
    assert!(
        result.final_trace().diagnostics.work_evaluations
            > 3 * result.final_trace().diagnostics.attempted_steps
    );
    let refused = coupled_recharge(
        &model,
        &[stage("hold", "30", "295", "0")],
        CoupledControls {
            maximum_work: 10,
            ..growth_controls()
        },
    )
    .unwrap_err();
    assert!(refused.reason.contains("work allowance"));
}

#[test]
fn retained_growth_history_controls_refinement_even_when_endpoint_fractions_agree() {
    // Zero Q makes the driving temperature an independent exact Newton curve:
    // T(t)=294+exp(-0.1t). Coarse and fine endpoint fractions agree while
    // their birth-time distributions differ within the interval.
    let rate = |time: f64| (1.0 - (-0.1 * time).exp()).exp() / 60.0;
    let coarse = rate(0.5);
    let first = rate(0.25);
    let second = rate(0.75);
    let coarse_survival = (-coarse).exp();
    let fine_survival = (-0.5 * (first + second)).exp();
    let early_crystal =
        |rate: f64, duration: f64| (duration + (-rate * duration).exp_m1() / rate) / 1000.0;
    let coarse_crystal = early_crystal(coarse, 1.0);
    let fine_crystal = early_crystal(first, 0.5)
        + 0.5 / 1000.0 * -(-first * 0.5).exp_m1()
        + (-first * 0.5).exp() * early_crystal(second, 0.5);
    let endpoint_discrepancy = (coarse_survival - fine_survival)
        .abs()
        .max((coarse_crystal - fine_crystal).abs())
        .max(
            ((1.0 - coarse_survival - coarse_crystal) - (1.0 - fine_survival - fine_crystal)).abs(),
        );
    let interior_discrepancy = ((-0.5 * coarse).exp() - (-0.5 * first).exp()).abs();
    assert!(endpoint_discrepancy < 1e-6);
    assert!(interior_discrepancy > 2e-4);
    let numeric = CoupledControls {
        maximum_step_s: 1.0,
        minimum_step_s: 0.75,
        fraction_tolerance: 1e-4,
        ..controls()
    };
    let history = [stage("Newton cooling", "1", "294", "1/10")];
    let long_growth = population(
        vec![linear_class("one", "1", "1/60", "1000", "1")],
        "0",
        "1",
        "295",
    );
    let failure = coupled_recharge(&long_growth, &history, numeric).unwrap_err();
    assert!(failure.reason.contains("minimum step"), "{failure:?}");
    let refined = coupled_recharge(
        &long_growth,
        &history,
        CoupledControls {
            minimum_step_s: 1e-6,
            ..numeric
        },
    )
    .unwrap();
    assert!(refined.final_trace().diagnostics.accepted_substeps >= 4);
    assert!(
        refined
            .final_trace()
            .diagnostics
            .maximum_accepted_local_fraction_error
            <= 1e-4
    );
    near(
        refined.final_trace().temperature_k,
        294.0 + (-0.1_f64).exp(),
        1e-12,
    );
    // Earlier births have completely matured when tau=0.1s. Only the final
    // 0.1s of survival history remains able to change later latent release.
    let short_growth = population(
        vec![linear_class("one", "1", "1/60", "1/10", "1")],
        "0",
        "1",
        "295",
    );
    let short = coupled_recharge(&short_growth, &history, numeric).unwrap();
    assert_eq!(short.final_trace().diagnostics.accepted_substeps, 2);
}
// Independent method of steps: dH/dt=lambda_ref exp(-aX),
// dX/dt=(S(t-tau)-S(t))/tau, with S(t<0)=1 and T=T0+aX.
// RK4 plus a fine interpolation of *past survival*, with no cohort moments,
// latent scalar solve or constant-power thermal update from the implementation.
fn delayed_growth_reference(a: f64, rate: f64, tau: f64, end: f64, steps: usize) -> (f64, f64) {
    let dt = end / steps as f64;
    let mut history = vec![1.0_f64];
    let mut depth = 0.0;
    let mut crystal = 0.0;
    for index in 0..steps {
        let time = index as f64 * dt;
        let delayed = |t: f64| {
            if t <= 0.0 {
                return 1.0;
            }
            let position = t / dt;
            let low = (position.floor() as usize).min(history.len() - 1);
            let high = (low + 1).min(history.len() - 1);
            let weight = (position - low as f64).clamp(0.0, 1.0);
            history[low] * (1.0 - weight) + history[high] * weight
        };
        let rhs =
            |t: f64, h: f64, x: f64| (rate * (-a * x).exp(), (delayed(t - tau) - (-h).exp()) / tau);
        let k1 = rhs(time, depth, crystal);
        let k2 = rhs(
            time + dt * 0.5,
            depth + dt * k1.0 * 0.5,
            crystal + dt * k1.1 * 0.5,
        );
        let k3 = rhs(
            time + dt * 0.5,
            depth + dt * k2.0 * 0.5,
            crystal + dt * k2.1 * 0.5,
        );
        let k4 = rhs(time + dt, depth + dt * k3.0, crystal + dt * k3.1);
        depth += dt * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0) / 6.0;
        crystal += dt * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1) / 6.0;
        history.push((-depth).exp());
    }
    (crystal, (-depth).exp())
}

#[test]
fn finite_growth_after_maturation_matches_independent_delay_equation() {
    let model = population(
        vec![linear_class("one", "1", "1/60", "30", "1")],
        "5",
        "1",
        "295",
    );
    let result = coupled_recharge(
        &model,
        &[
            stage("before maturation", "30", "295", "0"),
            stage("after maturation", "30", "295", "0"),
        ],
        CoupledControls {
            fraction_tolerance: 1e-7,
            ..growth_controls()
        },
    )
    .unwrap();
    let reference = delayed_growth_reference(5.0, 1.0 / 60.0, 30.0, 60.0, 40_000);
    let coarser_reference = delayed_growth_reference(5.0, 1.0 / 60.0, 30.0, 60.0, 20_000);
    near(reference.0, coarser_reference.0, 2e-9);
    let trace = result.final_trace();
    near(trace.crystallized_energy_fraction, reference.0, 5e-6);
    near(trace.classes[0].survival, reference.1, 5e-6);
    near(trace.temperature_k, 295.0 + 5.0 * reference.0, 3e-5);
    assert!(trace.classes[0].nucleated_growing_fraction > 0.0);
    near(
        trace.classes[0].nucleated_uncrystallized_fraction,
        0.0330156384,
        5e-6,
    );
    assert!(trace.energy_residual_j.abs() < 1e-8);
}

fn clock(reference: &str, scale: &str) -> ExponentialGrowthClock {
    ExponentialGrowthClock {
        reference_temperature_k: q(reference),
        temperature_scale_k: q(scale),
        assumption: "SYNTHETIC growth speed decreases with specimen temperature".into(),
    }
}

#[test]
fn constant_temperature_scales_growth_independently_of_nucleation() {
    let entry = linear_class("growing", "1", "1/30", "20", "5")
        .with_growth_clock(clock("293", "2"))
        .unwrap();
    let model = population(vec![entry], "0", "1", "295");
    let result = coupled_recharge(
        &model,
        &[stage("hold", "80", "295", "0")],
        growth_controls(),
    )
    .unwrap();
    let (s, x, growing) = linear_exact(1.0 / 30.0, 20.0 * 1.0_f64.exp(), 80.0);
    let row = &result.final_trace().classes[0];
    near(row.survival, s, 1e-13);
    near(row.crystallized_fraction, x, 1e-12);
    near(row.nucleated_growing_fraction, growing, 1e-12);
    near(
        row.effective_growth_time_s.unwrap(),
        80.0 * (-1.0_f64).exp(),
        1e-12,
    );
}

#[test]
fn thermal_clock_matches_independent_adiabatic_time_integral_after_maturation() {
    // With equal multipliers, the isothermal convolution in thermal-clock
    // time u gives X(u) exactly. Physical time follows dt/du=exp(QX/(C theta)).
    let duration = 15.0;
    let rate = 1.0 / 30.0;
    let rise = 5.0;
    let theta = 2.0;
    let physical_time = |u: f64| {
        const N: usize = 4096;
        let du = u / N as f64;
        let integrand = |t| (rise * linear_exact(rate, duration, t).1 / theta).exp();
        let mut sum = integrand(0.0) + integrand(u);
        for i in 1..N {
            sum += (if i % 2 == 0 { 2.0 } else { 4.0 }) * integrand(i as f64 * du);
        }
        du * sum / 3.0
    };
    let mut lo = 0.0;
    let mut hi = 60.0;
    for _ in 0..50 {
        let mid = (hi + lo) / 2.0;
        if physical_time(mid) < 60.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    assert!(lo > duration);
    let expected = linear_exact(rate, duration, (hi + lo) * 0.5);
    let entry = linear_class("growing", "1", "1/30", "15", "2")
        .with_growth_clock(clock("295", "2"))
        .unwrap();
    let model = population(vec![entry], "5", "1", "295");
    let result = coupled_recharge(
        &model,
        &[
            stage("first", "15", "295", "0"),
            stage("continued", "45", "295", "0"),
        ],
        CoupledControls {
            fraction_tolerance: 1e-4,
            temperature_tolerance_k: 1e-4,
            ..growth_controls()
        },
    )
    .unwrap();
    let trace = result.final_trace();
    near(
        trace.classes[0].effective_growth_time_s.unwrap(),
        (hi + lo) * 0.5,
        0.005,
    );
    near(trace.classes[0].survival, expected.0, 5e-5);
    near(trace.crystallized_energy_fraction, expected.1, 5e-5);
    near(
        trace.classes[0].nucleated_growing_fraction,
        expected.2,
        5e-5,
    );
    near(trace.temperature_k, 295.0 + rise * expected.1, 3e-4);
    near(
        trace.sensible_energy_change_j,
        trace.released_crystallization_energy_j,
        1e-8,
    );
}

#[test]
fn two_growth_clocks_fit_the_original_thermal_budget_across_a_change_of_contact() {
    use fchem_rung_meso::pcm_coupled::{FiniteBath, FiniteBathStage, coupled_recharge_finite_bath};

    // The 50 g article of the counted example. The reference radius is
    // five times the smaller radius, so its volume hazard is 125x as large.
    let large = linear_class("large", "1/2", "1/60", "75", "1")
        .with_growth_clock(clock("300", "5"))
        .unwrap();
    let small = linear_class("small", "1/2", "1/7500", "124", "1")
        .with_growth_clock(clock("297", "7"))
        .unwrap();
    let model = population(vec![large, small], "850", "500", "295");
    let controls = CoupledControls {
        maximum_step_s: 4.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-6,
        fraction_tolerance: 1e-7,
        energy_tolerance_j: 1e-5,
        maximum_work: MAX_COUPLED_WORK,
    };
    let steps = [
        stage("free", "45", "295", "0"),
        stage("cooled", "35", "290", "1"),
    ];
    let prescribed = coupled_recharge(&model, &steps, controls).unwrap();
    let last = prescribed.final_trace();

    // Independent delay equation in physical time (COUPLED_RECHARGE.md).
    // The large population has passed its maturation front, the small
    // one has not. Both clocks depend on the common specimen temperature.
    near(last.temperature_k, 295.147_831_358, 2e-6);
    near(last.classes[0].crystallized_fraction, 0.601_476_794, 2e-6);
    near(last.classes[1].crystallized_fraction, 0.003_881_189, 2e-8);
    near(
        last.classes[0].effective_growth_time_s.unwrap(),
        209.921_871,
        2e-4,
    );
    near(
        last.classes[1].effective_growth_time_s.unwrap(),
        103.802_697,
        2e-4,
    );
    near(last.boundary_heat_j, -183.361_464, 2e-3);
    assert!(last.energy_residual_j.abs() < controls.energy_tolerance_j);

    // Previously 14,830,977 work units for just this article. A shortened
    // allowance must still refuse, including work on the last trial.
    let used = last.diagnostics.work_evaluations;
    assert!((2..14_830_977 / 2).contains(&used));
    let first = coupled_recharge(
        &model,
        &steps[..1],
        CoupledControls {
            maximum_work: used,
            ..controls
        },
    )
    .unwrap();
    assert_eq!(
        first.continue_recharge(&steps[1..]).unwrap().final_trace(),
        last
    );
    let short = coupled_recharge(
        &model,
        &steps,
        CoupledControls {
            maximum_work: used - 1,
            ..controls
        },
    )
    .unwrap_err();
    assert_eq!(short.code, RefusalCode::NetworkDomain);

    let bath = FiniteBath::new(
        q("250"),
        q("290"),
        bounds("280", "320"),
        "SYNTHETIC receiver",
    )
    .unwrap();
    let contact = [
        FiniteBathStage::new("free", q("45"), q("0")).unwrap(),
        FiniteBathStage::new("cooled", q("35"), q("1")).unwrap(),
    ];
    let closed = coupled_recharge_finite_bath(&model, &bath, &contact, controls).unwrap();
    let end = closed.final_trace();
    near(end.specimen.temperature_k, 295.171_389_742, 2e-6);
    near(end.bath_temperature_k, 290.685_246_822, 2e-6);
    near(
        end.specimen.classes[0].crystallized_fraction,
        0.600_846_268,
        2e-6,
    );
    near(
        end.specimen.classes[1].crystallized_fraction,
        0.003_875_089,
        2e-8,
    );
    assert!(end.joint_energy_residual_j.abs() < controls.energy_tolerance_j);
}

#[test]
fn thermal_growth_requires_a_sourced_positive_scale_and_an_in_domain_reference() {
    let finite = linear_class("one", "1", "1/30", "15", "1");
    assert!(finite.clone().with_growth_clock(clock("275", "2")).is_err());
    assert!(finite.clone().with_growth_clock(clock("295", "0")).is_err());
    let mut unsupported = clock("295", "1");
    unsupported.temperature_scale_k = uncertain("1", "2");
    assert!(finite.with_growth_clock(unsupported).is_err());
    assert!(
        class("instant", "1", "0.000005", "1/30")
            .with_growth_clock(clock("295", "2"))
            .is_err()
    );
}

#[test]
fn dormant_growth_clocks_preserve_exact_newton_cooling_and_unreleased_inventory() {
    let numeric = CoupledControls {
        maximum_step_s: 1.0,
        minimum_step_s: 1.0,
        temperature_tolerance_k: 1e-6,
        fraction_tolerance: 1e-6,
        ..controls()
    };
    // Cover the false refinement, a numerically unrepresentable unused
    // speed, and nominal latent energy that this class cannot release.
    for (reference, scale, energy) in [
        ("295", "2", "0"),
        ("310", "1/1000", "0"),
        ("295", "2", "1000"),
    ] {
        let entry = linear_class("dormant", "1", "0", "20", "2")
            .with_growth_clock(clock(reference, scale))
            .unwrap();
        let model = population(vec![entry], energy, "1", "300");
        let run = coupled_recharge(&model, &[stage("cool", "1", "290", "0.2")], numeric).unwrap();
        let trace = run.final_trace();
        near(trace.temperature_k, 290.0 + 10.0 * (-0.2_f64).exp(), 1e-12);
        assert_eq!(trace.classes[0].effective_growth_time_s, None);
        assert_eq!(trace.classes[0].survival, 1.0);
        assert_eq!(trace.crystallized_energy_fraction, 0.0);
        assert_eq!(trace.released_crystallization_energy_j, 0.0);
        assert_eq!(
            trace.remaining_crystallization_energy_j,
            energy.parse::<f64>().unwrap()
        );
        assert_eq!(trace.diagnostics.attempted_steps, 1);
        assert_eq!(trace.diagnostics.accepted_substeps, 2);
    }
}

#[test]
fn small_positive_hazard_retains_exposure_without_forcing_unobservable_fraction_precision() {
    let entry = linear_class("slow", "1", "1/1000000000", "20", "2")
        .with_growth_clock(clock("295", "2"))
        .unwrap();
    let model = population(vec![entry], "0", "1", "300");
    let numeric = CoupledControls {
        maximum_step_s: 1.0,
        minimum_step_s: 1.0,
        temperature_tolerance_k: 1e-6,
        fraction_tolerance: 1e-6,
        ..controls()
    };
    let run = coupled_recharge(&model, &[stage("cool", "1", "290", "0.2")], numeric).unwrap();
    let trace = run.final_trace();
    assert_eq!(trace.diagnostics.attempted_steps, 1);
    let row = &trace.classes[0];
    assert!(row.survival < 1.0 && row.crystallized_fraction > 0.0);
    let exposure = row.effective_growth_time_s.unwrap();
    let speed = |t: f64| (-(t - 295.0) / 2.0).exp();
    assert!(speed(300.0) < exposure && exposure < speed(trace.temperature_k));
}

#[test]
fn continuation_retains_original_thermal_reference_against_newton_cooling() {
    let model = population(
        vec![class("inactive", "1", "0.000005", "0")],
        "5",
        "4",
        "305",
    );
    let history = [
        stage("cool", "10", "290", "1"),
        stage("warm", "5", "300", "2"),
        stage("cool-again", "7", "296", "1"),
    ];
    let whole = coupled_recharge(&model, &history, controls()).unwrap();
    let first = coupled_recharge(&model, &history[..1], controls()).unwrap();
    let second = first.continue_recharge(&history[1..2]).unwrap();
    let continued = second.continue_recharge(&history[2..]).unwrap();
    assert_eq!(continued, whole);
    assert_eq!(&continued.traces()[..1], first.traces());
    assert_eq!(continued.population(), &model);
    assert_eq!(continued.controls(), controls());
    assert_eq!(continued.stages(), &history);
    let t1 = 290.0 + 15.0 * (-2.5_f64).exp();
    let t2 = 300.0 + (t1 - 300.0) * (-2.5_f64).exp();
    let expected = 296.0 + (t2 - 296.0) * (-1.75_f64).exp();
    let last = continued.final_trace();
    near(last.temperature_k, expected, 1e-11);
    near(last.boundary_heat_j, 4.0 * (expected - 305.0), 1e-10);
    near(last.sensible_energy_change_j, last.boundary_heat_j, 1e-10);
    assert_eq!(last.elapsed_s, r("22"));
    assert_eq!(last.remaining_crystallization_energy_j, 5.0);
    assert_eq!(last.released_crystallization_energy_j, 0.0);
    assert!(last.diagnostics.work_evaluations > first.final_trace().diagnostics.work_evaluations);
    assert_eq!(continued.model_status(), "Estimated");
    assert!(!continued.admitted());
}

#[test]
fn continuation_retains_finite_birth_cohorts_against_independent_convolution() {
    let model = population(
        vec![linear_class("finite", "1", "1/30", "30", "1")],
        "0",
        "1",
        "295",
    );
    let history = [
        stage("nucleate", "13", "295", "0"),
        stage("grow", "17", "295", "0"),
        stage("mature", "31", "295", "0"),
    ];
    let whole = coupled_recharge(&model, &history, growth_controls()).unwrap();
    let first = coupled_recharge(&model, &history[..1], growth_controls()).unwrap();
    assert!(first.final_trace().classes[0].nucleated_uncrystallized_fraction > 0.0);
    let continued = first.continue_recharge(&history[1..]).unwrap();
    assert_eq!(continued, whole);
    let (survival, crystal, growing) = linear_exact(1.0 / 30.0, 30.0, 61.0);
    let row = &continued.final_trace().classes[0];
    near(row.survival, survival, 1e-13);
    near(row.crystallized_fraction, crystal, 1e-12);
    near(row.nucleated_growing_fraction, growing, 1e-12);
    near(row.uncrystallized_fraction, 1.0 - crystal, 1e-12);
    assert_eq!(row.effective_growth_time_s, Some(61.0));
}

#[test]
fn continuation_preserves_mixed_classes_growth_clocks_and_latent_feedback_bit_for_bit() {
    let clocked = linear_class("clocked", "1/2", "1/30", "25", "4")
        .with_growth_clock(clock("295", "2"))
        .unwrap();
    let model = population(
        vec![
            clocked,
            class("instant", "1/4", "0.000005", "1/50"),
            class("dormant", "1/4", "0.000005", "0"),
        ],
        "3",
        "2",
        "298",
    );
    let history = [
        stage("nucleate", "12", "292", "0.2"),
        stage("warmer", "30", "300", "0.1"),
        stage("cooler", "18", "289", "0.3"),
    ];
    let numeric = CoupledControls {
        maximum_step_s: 2.0,
        // This control checks exact checkpoint equivalence, not a new solver
        // accuracy claim. Keep the cohort workload bounded across three baths.
        temperature_tolerance_k: 1e-3,
        fraction_tolerance: 1e-3,
        ..growth_controls()
    };
    let whole = coupled_recharge(&model, &history, numeric).unwrap();
    let first = coupled_recharge(&model, &history[..1], numeric).unwrap();
    let frozen_first = first.clone();
    let second = first.continue_recharge(&history[1..2]).unwrap();
    let continued = second.continue_recharge(&history[2..]).unwrap();
    assert_eq!(continued, whole);
    assert_eq!(first, frozen_first);
    let last = continued.final_trace();
    assert_eq!(last.elapsed_s, r("60"));
    assert!(last.energy_residual_j.abs() < numeric.energy_tolerance_j);
    near(
        last.sensible_energy_change_j,
        last.released_crystallization_energy_j + last.boundary_heat_j,
        numeric.energy_tolerance_j,
    );
    near(
        last.remaining_crystallization_energy_j + last.released_crystallization_energy_j,
        3.0,
        1e-12,
    );
    let row = last
        .classes
        .iter()
        .find(|row| row.name == "clocked")
        .unwrap();
    assert!((row.effective_growth_time_s.unwrap() - 60.0).abs() > 0.1);
    assert!(
        last.diagnostics.accepted_substeps > second.final_trace().diagnostics.accepted_substeps
    );
    assert!(last.diagnostics.work_evaluations > second.final_trace().diagnostics.work_evaluations);
}

#[test]
fn refused_continuations_leave_the_checkpoint_available_for_a_supported_branch() {
    let model = one("5");
    let first_stage = stage("first", "10", "295", "0");
    let next_stage = stage("next", "10", "295", "0");
    let first = coupled_recharge(&model, std::slice::from_ref(&first_stage), controls()).unwrap();
    let original = first.clone();
    assert!(first.continue_recharge(&[]).is_err());
    // The bath is outside the declared domain: preflight refuses all new stages.
    let error = first
        .continue_recharge(&[next_stage.clone(), stage("outside", "1", "330", "0")])
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    // This bath passes its exact domain check, but its whole-release thermal
    // envelope cannot be certified. The preceding successful stage is not published.
    let error = first
        .continue_recharge(&[
            next_stage.clone(),
            stage("unbounded-release", "1", "320", "1"),
        ])
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert_eq!(first, original);
    let continued = first
        .continue_recharge(std::slice::from_ref(&next_stage))
        .unwrap();
    let whole = coupled_recharge(&model, &[first_stage, next_stage], controls()).unwrap();
    assert_eq!(continued, whole);
}

#[test]
fn continuation_work_allowance_is_cumulative_and_cannot_restart_per_call() {
    let model = population(
        vec![class("inactive", "1", "0.000005", "0")],
        "5",
        "1",
        "295",
    );
    let history = [stage("hold", "1", "295", "0")];
    let reference = coupled_recharge(&model, &history, controls()).unwrap();
    let cost = reference.final_trace().diagnostics.work_evaluations;
    assert!(cost > 0);
    let numeric = CoupledControls {
        maximum_work: 2 * cost,
        ..controls()
    };
    let first = coupled_recharge(&model, &history, numeric).unwrap();
    let second = first.continue_recharge(&history).unwrap();
    assert_eq!(second.final_trace().diagnostics.work_evaluations, 2 * cost);
    let original = second.clone();
    assert_eq!(
        second.continue_recharge(&history).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    assert_eq!(second, original);
    // A fresh run has enough work for this same stage. Its success is not a
    // licence to reset the budget of the already-running physical history.
    assert!(coupled_recharge(&model, &history, numeric).is_ok());
    let three = [history[0].clone(), history[0].clone(), history[0].clone()];
    assert!(coupled_recharge(&model, &three, numeric).is_err());
}

#[test]
fn continuation_stage_limit_covers_the_entire_retained_history() {
    let model = population(
        vec![class("inactive", "1", "0.000005", "0")],
        "0",
        "1",
        "295",
    );
    let history: Vec<_> = (0..MAX_COUPLED_STAGES)
        .map(|index| stage(&format!("hold-{index}"), "1", "295", "0"))
        .collect();
    let first = coupled_recharge(&model, &history[..MAX_COUPLED_STAGES - 1], controls()).unwrap();
    assert!(first.continue_recharge(&history[..2]).is_err());
    let continued = first
        .continue_recharge(&history[MAX_COUPLED_STAGES - 1..])
        .unwrap();
    assert_eq!(continued.stages().len(), MAX_COUPLED_STAGES);
    assert_eq!(
        continued.final_trace().elapsed_s,
        Rational::integer(MAX_COUPLED_STAGES as i128)
    );
    assert!(continued.continue_recharge(&history[..1]).is_err());
    assert_eq!(
        continued,
        coupled_recharge(&model, &history, controls()).unwrap()
    );
}

#[test]
fn cool_nights_through_subnormal_remaining_heat_finish_for_instantaneous_growth() {
    let model = population(
        vec![class("capsules", "1", "0.000005", "1/600")],
        "2130",
        "14655/100",
        "295",
    );
    let base_controls = CoupledControls {
        maximum_step_s: 60.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-6,
        fraction_tolerance: 1e-6,
        energy_tolerance_j: 1e-6,
        maximum_work: 1_000_000,
    };
    for (bath_str, bath_k) in [("290", 290.0), ("288", 288.0)] {
        let history = [
            stage("first hour", "3600", bath_str, "1"),
            stage("rest of the night", "25200", bath_str, "1"),
        ];
        for max_step in [60.0, 30.0, 15.0, 10.0, 5.0] {
            let numeric = CoupledControls {
                maximum_step_s: max_step,
                ..base_controls
            };
            let run = coupled_recharge(&model, &history, numeric)
                .unwrap_or_else(|e| panic!("bath={bath_str} K, max_step={max_step} s failed: {e}"));
            let final_trace = run.final_trace();
            near(final_trace.temperature_k, bath_k, 1e-6);
            near(final_trace.crystallized_energy_fraction, 1.0, 1e-12);
            near(final_trace.released_crystallization_energy_j, 2130.0, 1e-9);
            assert!(
                final_trace.remaining_crystallization_energy_j <= 1e-12,
                "bath={bath_str}, max_step={max_step}, remaining={:e}",
                final_trace.remaining_crystallization_energy_j
            );
            assert!(
                final_trace.energy_residual_j.abs() <= numeric.energy_tolerance_j,
                "energy residual {:e}",
                final_trace.energy_residual_j
            );
        }
    }
}

#[test]
fn cool_nights_through_subnormal_remaining_heat_finish_for_slow_growth() {
    let model = population(
        vec![linear_class("slow", "1", "1/600", "120", "1")],
        "2130",
        "14655/100",
        "295",
    );
    let base_controls = CoupledControls {
        maximum_step_s: 60.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-6,
        fraction_tolerance: 1e-6,
        energy_tolerance_j: 1e-6,
        maximum_work: MAX_COUPLED_WORK,
    };
    for (bath_str, bath_k, duration_s) in [("290", 290.0, "4800"), ("288", 288.0, "3600")] {
        let history = [stage("cool night", duration_s, bath_str, "1")];
        for max_step in [60.0, 30.0, 15.0, 10.0] {
            let numeric = CoupledControls {
                maximum_step_s: max_step,
                ..base_controls
            };
            let run = coupled_recharge(&model, &history, numeric)
                .unwrap_or_else(|e| panic!("bath={bath_str} K, max_step={max_step} s failed: {e}"));
            let final_trace = run.final_trace();
            near(final_trace.temperature_k, bath_k, 1e-6);
            near(final_trace.crystallized_energy_fraction, 1.0, 1e-12);
            near(final_trace.released_crystallization_energy_j, 2130.0, 1e-9);
            assert!(
                final_trace.remaining_crystallization_energy_j <= 1e-12,
                "bath={bath_str}, max_step={max_step}, remaining={:e}",
                final_trace.remaining_crystallization_energy_j
            );
            assert!(
                final_trace.energy_residual_j.abs() <= numeric.energy_tolerance_j,
                "energy residual {:e}",
                final_trace.energy_residual_j
            );
        }
    }
}

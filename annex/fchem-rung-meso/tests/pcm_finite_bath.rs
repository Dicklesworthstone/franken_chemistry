use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_coupled::{
    CommonTemperatureBody, CoupledBathStage, CoupledClass, CoupledControls, CoupledPopulation,
    ExponentialGrowthClock, ExponentialTemperatureHazard, FiniteBath, FiniteBathStage,
    MAX_COUPLED_STAGES, coupled_recharge, coupled_recharge_finite_bath,
};
use fchem_rung_meso::pcm_population::{CapsuleClass, GrowthLaw, HazardCard};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(value: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(value, value), "SYNTHETIC finite receiver control").unwrap()
}
fn model(
    energy: &str,
    capacity: &str,
    initial: &str,
    rate: &str,
    growth: GrowthLaw,
) -> CoupledPopulation {
    let class = CapsuleClass::new(
        "core",
        r("1"),
        q("0.000005"),
        "SYNTHETIC conserved core and shell; complete initial remelt",
        HazardCard::new(
            r("0.000005"),
            q(rate),
            q("0"),
            q("0"),
            bounds("280", "320"),
            bounds("0.000001", "0.00001"),
        )
        .unwrap(),
        growth,
    )
    .unwrap();
    let class = CoupledClass::new(
        class,
        ExponentialTemperatureHazard::new(
            q("295"),
            q("2"),
            bounds("280", "320"),
            "SYNTHETIC temperature-dependent nucleation",
        )
        .unwrap(),
    )
    .unwrap();
    CoupledPopulation::new(
        vec![class],
        q(energy),
        "SYNTHETIC full crystallization exotherm, never a melting DSC substitution",
        CommonTemperatureBody::new(
            q(capacity),
            q(initial),
            bounds("280", "320"),
            q("330"),
            q("0.001"),
            r("0.01"),
            "SYNTHETIC internally equilibrated specimen, constant sensible capacity",
        )
        .unwrap(),
    )
    .unwrap()
}
fn instantaneous(energy: &str, capacity: &str, initial: &str, rate: &str) -> CoupledPopulation {
    model(energy, capacity, initial, rate, GrowthLaw::Instantaneous)
}
fn bath(capacity: &str, initial: &str) -> FiniteBath {
    FiniteBath::new(
        q(capacity),
        q(initial),
        bounds("280", "320"),
        "SYNTHETIC well-mixed retained receiver, constant sensible capacity, no ambient heat leak",
    )
    .unwrap()
}
fn stage(name: &str, seconds: &str, conductance: &str) -> FiniteBathStage {
    FiniteBathStage::new(name, q(seconds), q(conductance)).unwrap()
}
fn controls() -> CoupledControls {
    CoupledControls {
        maximum_step_s: 8.0,
        minimum_step_s: 1e-7,
        temperature_tolerance_k: 1e-9,
        fraction_tolerance: 1e-9,
        energy_tolerance_j: 1e-7,
        maximum_work: 2_000_000,
    }
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} != {expected:.17e}, difference {:.4e}, tolerance {tolerance:.4e}",
        (actual - expected).abs()
    );
}

#[test]
fn finite_receiver_matches_two_capacity_newton_exchange_and_retains_state() {
    let population = instantaneous("5", "4", "305", "0");
    let receiver = bath("6", "290");
    let stages = [
        stage("contact", "10", "1"),
        stage("detached", "8", "0"),
        stage("recontact", "5", "2"),
    ];
    let run = coupled_recharge_finite_bath(&population, &receiver, &stages, controls()).unwrap();
    // Independent eigenmode: mean 296 K, difference 15 exp[-(1/4+1/6) integral G dt].
    for (trace, exposure) in run.traces().iter().zip([10.0_f64, 10.0, 20.0]) {
        let decay = (-(1.0 / 4.0 + 1.0 / 6.0) * exposure).exp();
        near(trace.specimen.temperature_k, 296.0 + 9.0 * decay, 2e-11);
        near(trace.bath_temperature_k, 296.0 - 6.0 * decay, 2e-11);
        near(
            trace.bath_sensible_energy_change_j,
            36.0 * (1.0 - decay),
            2e-10,
        );
        near(trace.specimen.boundary_heat_j, -36.0 * (1.0 - decay), 2e-10);
        assert_eq!(trace.specimen.released_crystallization_energy_j, 0.0);
        assert_eq!(trace.specimen.remaining_crystallization_energy_j, 5.0);
        assert!(trace.joint_energy_residual_j.abs() < 1e-9);
        assert!(trace.bath_energy_residual_j.abs() < 1e-9);
    }
    assert_eq!(
        run.traces()[0].bath_temperature_change_k,
        run.traces()[1].bath_temperature_change_k
    );
    assert_eq!(run.population(), &population);
    assert_eq!(run.bath(), &receiver);
    assert_eq!(run.stages(), &stages);
    assert_eq!(run.controls(), controls());
    assert_eq!(run.model_status(), "Estimated");
    assert!(!run.admitted());
}

// Independent differential-equation integration: no exponential thermal step,
// latent root, retained-history machinery or production coefficient helper.
fn rk4_reference(seconds: f64) -> [f64; 3] {
    let derivative = |y: [f64; 3]| {
        let dx = (1.0 - y[2]) * (-(y[0] - 295.0) / 2.0).exp() / 60.0;
        [
            (0.4 * (y[1] - y[0]) + 7.0 * dx) / 2.0,
            0.4 * (y[0] - y[1]) / 5.0,
            dx,
        ]
    };
    let mut y = [295.0, 292.0, 0.0];
    let dt = seconds / 20_000.0;
    for _ in 0..20_000 {
        let a = derivative(y);
        let b = derivative(std::array::from_fn(|i| y[i] + dt * a[i] / 2.0));
        let c = derivative(std::array::from_fn(|i| y[i] + dt * b[i] / 2.0));
        let d = derivative(std::array::from_fn(|i| y[i] + dt * c[i]));
        y = std::array::from_fn(|i| y[i] + dt * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]) / 6.0);
    }
    y
}
#[test]
fn exotherm_and_two_temperatures_match_independent_rk4_and_close_joint_energy() {
    let run = coupled_recharge_finite_bath(
        &instantaneous("7", "2", "295", "1/60"),
        &bath("5", "292"),
        &[stage("cool", "60", "2/5")],
        controls(),
    )
    .unwrap();
    let expected = rk4_reference(60.0);
    let trace = run.final_trace();
    near(trace.specimen.temperature_k, expected[0], 3e-6);
    near(trace.bath_temperature_k, expected[1], 3e-6);
    near(
        trace.specimen.crystallized_energy_fraction,
        expected[2],
        1e-6,
    );
    near(
        trace.specimen.sensible_energy_change_j + trace.bath_sensible_energy_change_j,
        trace.specimen.released_crystallization_energy_j,
        1e-8,
    );
    near(
        trace.specimen.boundary_heat_j,
        -trace.bath_sensible_energy_change_j,
        1e-8,
    );
    assert!(
        trace
            .specimen
            .diagnostics
            .maximum_accepted_local_temperature_error_k
            <= controls().temperature_tolerance_k
    );
}

#[test]
fn finite_receiver_warming_limits_recharge_against_the_fixed_temperature_control() {
    let population = instantaneous("5", "1", "295", "1/60");
    let run = coupled_recharge_finite_bath(
        &population,
        &bath("1", "295"),
        &[stage("hold", "60", "1")],
        controls(),
    )
    .unwrap();
    let fixed = coupled_recharge(
        &population,
        &[CoupledBathStage::new("hold", q("60"), q("295"), q("1")).unwrap()],
        controls(),
    )
    .unwrap();
    assert!(run.final_trace().bath_temperature_k > 295.5);
    assert!(
        run.final_trace().specimen.crystallized_energy_fraction
            < fixed.final_trace().crystallized_energy_fraction - 0.05
    );
}

#[test]
fn huge_receiver_approaches_fixed_bath_and_retains_sub_ulp_temperature_energy() {
    let population = instantaneous("5", "1", "295", "1/60");
    let run = coupled_recharge_finite_bath(
        &population,
        &bath("1000000000000000000", "295"),
        &[stage("hold", "60", "1")],
        controls(),
    )
    .unwrap();
    let fixed = coupled_recharge(
        &population,
        &[CoupledBathStage::new("hold", q("60"), q("295"), q("1")).unwrap()],
        controls(),
    )
    .unwrap();
    let trace = run.final_trace();
    near(
        trace.specimen.temperature_k,
        fixed.final_trace().temperature_k,
        1e-9,
    );
    near(
        trace.specimen.crystallized_energy_fraction,
        fixed.final_trace().crystallized_energy_fraction,
        1e-9,
    );
    assert_eq!(trace.bath_temperature_k, 295.0);
    assert!(trace.bath_temperature_change_k > 0.0);
    assert!(trace.bath_sensible_energy_change_j > 1.0);
    near(
        trace.bath_sensible_energy_change_j,
        trace.bath_temperature_change_k * 1e18,
        1e-12,
    );
    near(
        trace.bath_sensible_energy_change_j,
        -trace.specimen.boundary_heat_j,
        1e-8,
    );
}

#[test]
fn sub_ulp_receiver_domain_limits_use_the_retained_temperature_change() {
    let population = instantaneous("5", "1", "295", "1/60");
    let point_domain = FiniteBath::new(
        q("1000000000000000000"),
        q("295"),
        bounds("295", "295"),
        "SYNTHETIC exactly constant-temperature validity support",
    )
    .unwrap();
    let contacts = [stage("contact", "60", "1")];
    assert_eq!(
        coupled_recharge_finite_bath(&population, &point_domain, &contacts, controls())
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );

    // The exact rational upper limit is 1e-17 K above the initial bath
    // temperature. Both absolute endpoints round to 295 K in binary64.
    let narrow_domain = FiniteBath::new(
        q("1000000000000000000"),
        q("295"),
        bounds("295", "295.00000000000000001"),
        "SYNTHETIC explicit sub-ulp constant-capacity support",
    )
    .unwrap();
    let run =
        coupled_recharge_finite_bath(&population, &narrow_domain, &contacts, controls()).unwrap();
    let final_trace = run.final_trace();
    assert_eq!(final_trace.bath_temperature_k, 295.0);
    assert!(final_trace.bath_temperature_change_k > 0.0);
    assert!(final_trace.bath_temperature_change_k <= 1e-17);
    assert!(final_trace.bath_sensible_energy_change_j > 1.0);
    assert!(final_trace.bath_energy_residual_j.abs() < 1e-8);
}

#[test]
fn tiny_conductance_keeps_the_leading_latent_heat_transferred_to_the_receiver() {
    let mut numeric = controls();
    numeric.maximum_step_s = 1.0;
    numeric.temperature_tolerance_k = 1e-3;
    numeric.fraction_tolerance = 1e-3;
    let run = coupled_recharge_finite_bath(
        &instantaneous("1", "1", "295", "1/1000000000"),
        &bath("1", "295"),
        &[stage("weak contact", "1", "0.000000000001")],
        numeric,
    )
    .unwrap();
    let trace = run.final_trace();
    // For tiny lambda*t and G*t/C, integral Q*lambda*G*t²/(2 Cs Cb).
    // Direct subtraction 1-phi(z) erases half this heat in the two half steps.
    near(trace.bath_temperature_change_k, 5e-22, 1e-25);
    assert_eq!(trace.bath_temperature_k, 295.0);
    assert_eq!(trace.specimen.diagnostics.accepted_substeps, 2);
}

#[test]
fn zero_conductance_keeps_receiver_unchanged_and_matches_the_adiabatic_population() {
    let population = instantaneous("5", "1", "295", "1/60");
    let receiver = FiniteBath::new(
        q("1"),
        q("290"),
        bounds("290", "290"),
        "SYNTHETIC detached receiver",
    )
    .unwrap();
    let run = coupled_recharge_finite_bath(
        &population,
        &receiver,
        &[stage("isolated", "60", "0")],
        controls(),
    )
    .unwrap();
    let fixed = coupled_recharge(
        &population,
        &[CoupledBathStage::new("isolated", q("60"), q("290"), q("0")).unwrap()],
        controls(),
    )
    .unwrap();
    let trace = run.final_trace();
    assert_eq!(trace.bath_temperature_k, 290.0);
    assert_eq!(trace.bath_temperature_change_k, 0.0);
    assert_eq!(trace.bath_sensible_energy_change_j, 0.0);
    assert_eq!(trace.specimen.boundary_heat_j, 0.0);
    near(
        trace.specimen.temperature_k,
        fixed.final_trace().temperature_k,
        1e-12,
    );
    near(
        trace.specimen.crystallized_energy_fraction,
        fixed.final_trace().crystallized_energy_fraction,
        1e-12,
    );
}

#[test]
fn stage_splitting_keeps_growth_cohorts_and_temperature_dependent_clock() {
    let population = model(
        "7",
        "2",
        "295",
        "1/60",
        GrowthLaw::Linear {
            duration_s: q("90"),
            valid_temperature_k: bounds("280", "320"),
        },
    );
    let entry = population.classes()[0]
        .clone()
        .with_growth_clock(ExponentialGrowthClock {
            reference_temperature_k: q("295"),
            temperature_scale_k: q("3"),
            assumption: "SYNTHETIC independent growth clock".into(),
        })
        .unwrap();
    let population = CoupledPopulation::new(
        vec![entry],
        population.crystallization_energy_j().clone(),
        population.energy_allocation_assumption(),
        population.body().clone(),
    )
    .unwrap();
    let receiver = bath("5", "292");
    let mut numeric = controls();
    // Check retained-state agreement across stages with bounded cohort work.
    // A stage boundary can truncate an adaptive step, so the final numerical
    // histories need not be identical. Independent thermal/RK4 accuracy controls
    // retain their own unchanged tighter tolerances.
    numeric.maximum_step_s = 2.0;
    numeric.temperature_tolerance_k = 1e-3;
    numeric.fraction_tolerance = 1e-3;
    numeric.maximum_work = 10_000_000;
    let whole = coupled_recharge_finite_bath(
        &population,
        &receiver,
        &[stage("whole", "120", "2/5")],
        numeric,
    )
    .unwrap();
    let split = coupled_recharge_finite_bath(
        &population,
        &receiver,
        &[stage("first", "60", "2/5"), stage("second", "60", "2/5")],
        numeric,
    )
    .unwrap();
    let a = whole.final_trace();
    let b = split.final_trace();
    near(a.specimen.temperature_k, b.specimen.temperature_k, 2e-5);
    near(a.bath_temperature_k, b.bath_temperature_k, 2e-5);
    near(
        a.bath_temperature_change_k,
        b.bath_temperature_change_k,
        2e-5,
    );
    near(
        a.specimen.crystallized_energy_fraction,
        b.specimen.crystallized_energy_fraction,
        2e-5,
    );
    assert!(
        b.specimen.classes[0].effective_growth_time_s.unwrap()
            > split.traces()[0].specimen.classes[0]
                .effective_growth_time_s
                .unwrap()
    );
    assert!(b.specimen.classes[0].nucleated_uncrystallized_fraction > 0.0);
    assert!(
        b.specimen.crystallized_energy_fraction
            > split.traces()[0].specimen.crystallized_energy_fraction
    );
    assert!(
        b.specimen.diagnostics.work_evaluations
            > split.traces()[0].specimen.diagnostics.work_evaluations
    );
    assert!(
        b.specimen.diagnostics.accepted_substeps
            > split.traces()[0].specimen.diagnostics.accepted_substeps
    );
    for trace in [a, b] {
        assert!(trace.specimen.diagnostics.work_evaluations <= numeric.maximum_work);
        assert!(trace.specimen.energy_residual_j.abs() < 1e-8);
        assert!(trace.bath_energy_residual_j.abs() < 1e-8);
        assert!(trace.joint_energy_residual_j.abs() < 1e-8);
    }
}

#[test]
fn scaling_both_bodies_exotherm_and_conductance_preserves_temperatures_and_fractions() {
    let small = coupled_recharge_finite_bath(
        &instantaneous("7", "2", "295", "1/60"),
        &bath("5", "292"),
        &[stage("contact", "60", "2/5")],
        controls(),
    )
    .unwrap();
    let large = coupled_recharge_finite_bath(
        &instantaneous("49", "14", "295", "1/60"),
        &bath("35", "292"),
        &[stage("contact", "60", "14/5")],
        controls(),
    )
    .unwrap();
    let a = small.final_trace();
    let b = large.final_trace();
    near(a.specimen.temperature_k, b.specimen.temperature_k, 1e-7);
    near(a.bath_temperature_k, b.bath_temperature_k, 1e-7);
    near(
        a.specimen.crystallized_energy_fraction,
        b.specimen.crystallized_energy_fraction,
        1e-7,
    );
    near(
        7.0 * a.bath_sensible_energy_change_j,
        b.bath_sensible_energy_change_j,
        1e-6,
    );
}

#[test]
fn checkpoint_continuation_preserves_growing_cohorts_and_both_thermal_states_exactly() {
    let initial = model(
        "7",
        "2",
        "295",
        "1/60",
        GrowthLaw::Linear {
            duration_s: q("90"),
            valid_temperature_k: bounds("280", "320"),
        },
    );
    let entry = initial.classes()[0]
        .clone()
        .with_growth_clock(ExponentialGrowthClock {
            reference_temperature_k: q("295"),
            temperature_scale_k: q("3"),
            assumption: "SYNTHETIC independent growth clock".into(),
        })
        .unwrap();
    let population = CoupledPopulation::new(
        vec![entry],
        initial.crystallization_energy_j().clone(),
        initial.energy_allocation_assumption(),
        initial.body().clone(),
    )
    .unwrap();
    let receiver = bath("5", "292");
    let contacts = [
        stage("first contact", "30", "2/5"),
        stage("detached", "15", "0"),
        stage("recontact", "30", "4/5"),
    ];
    let mut numeric = controls();
    numeric.maximum_step_s = 2.0;
    numeric.temperature_tolerance_k = 1e-3;
    numeric.fraction_tolerance = 1e-3;
    numeric.maximum_work = 10_000_000;
    let whole = coupled_recharge_finite_bath(&population, &receiver, &contacts, numeric).unwrap();
    let first =
        coupled_recharge_finite_bath(&population, &receiver, &contacts[..1], numeric).unwrap();
    let snapshot = first.clone();
    assert!(first.final_trace().specimen.classes[0].nucleated_growing_fraction > 0.0);
    assert!(first.final_trace().bath_temperature_change_k > 0.0);
    let resumed = first.continue_recharge(&contacts[1..]).unwrap();
    // Equal stage schedules use identical adaptive boundaries. Compare the
    // private checkpoint via PartialEq as well as every public ledger/trace.
    assert_eq!(resumed, whole);
    assert_eq!(first, snapshot);
    assert_eq!(resumed.final_trace().specimen.elapsed_s, r("75"));
    assert!(
        resumed.final_trace().specimen.classes[0]
            .effective_growth_time_s
            .unwrap()
            > first.final_trace().specimen.classes[0]
                .effective_growth_time_s
                .unwrap()
    );
    assert!(
        resumed.final_trace().specimen.diagnostics.work_evaluations
            > first.final_trace().specimen.diagnostics.work_evaluations
    );
}

#[test]
fn checkpoint_retains_sub_ulp_receiver_energy_beside_an_independent_exchange_solution() {
    let population = instantaneous("5", "2", "305", "0");
    let receiver = FiniteBath::new(
        q("1000000000000000000"),
        q("295"),
        bounds("295", "295.0000000000000001"),
        "SYNTHETIC finite receiver with a sub-ulp thermal domain",
    )
    .unwrap();
    let contacts = [stage("first", "10", "2/5"), stage("second", "20", "2/5")];
    let first =
        coupled_recharge_finite_bath(&population, &receiver, &contacts[..1], controls()).unwrap();
    let resumed = first.continue_recharge(&contacts[1..]).unwrap();
    let whole =
        coupled_recharge_finite_bath(&population, &receiver, &contacts, controls()).unwrap();
    assert_eq!(resumed, whole);
    let trace = resumed.final_trace();
    assert_eq!(trace.bath_temperature_k, 295.0);
    assert!(trace.bath_temperature_change_k > first.final_trace().bath_temperature_change_k);
    // The Cb/Cs=5e17 limit differs from a thermostat by less than the
    // comparison tolerance, while the finite receiver still owns all this heat.
    let released_sensible = 20.0 * (1.0 - (-6.0_f64).exp());
    near(
        trace.specimen.temperature_k,
        295.0 + 10.0 * (-6.0_f64).exp(),
        1e-10,
    );
    near(trace.bath_sensible_energy_change_j, released_sensible, 1e-9);
    near(
        trace.bath_temperature_change_k,
        released_sensible / 1e18,
        1e-27,
    );
    near(trace.joint_energy_residual_j, 0.0, 1e-8);
}

#[test]
fn refused_continuation_keeps_the_original_receiver_and_checkpoint_reusable() {
    let population = instantaneous("5", "4", "305", "0");
    let receiver = FiniteBath::new(
        q("6"),
        q("290"),
        bounds("290", "294"),
        "SYNTHETIC receiver calibrated only below 294 K",
    )
    .unwrap();
    // The receiver's whole reachable-temperature envelope is checked before
    // any contact step. Start detached, then refuse the unsupported contact.
    let first_stage = stage("first", "1", "0");
    let first = coupled_recharge_finite_bath(
        &population,
        &receiver,
        std::slice::from_ref(&first_stage),
        controls(),
    )
    .unwrap();
    let snapshot = first.clone();
    let unsupported = stage("domain exit", "20", "1");
    assert_eq!(
        first.continue_recharge(&[unsupported]).unwrap_err().code,
        RefusalCode::NetworkDomain
    );
    assert!(first.continue_recharge(&[]).is_err());
    assert!(
        first
            .continue_recharge(&[stage("first", "1", "0")])
            .is_err()
    );
    assert!(
        first
            .continue_recharge(&[stage("repeat", "1", "0"), stage("repeat", "1", "0")])
            .is_err()
    );
    assert_eq!(first, snapshot);
    let detached = stage("detached", "20", "0");
    let resumed = first
        .continue_recharge(std::slice::from_ref(&detached))
        .unwrap();
    let whole =
        coupled_recharge_finite_bath(&population, &receiver, &[first_stage, detached], controls())
            .unwrap();
    assert_eq!(resumed, whole);
    assert_eq!(
        resumed.final_trace().bath_temperature_change_k,
        first.final_trace().bath_temperature_change_k
    );
}

#[test]
fn continuation_cannot_reset_stage_or_numerical_work_allowances() {
    let population = instantaneous("5", "1", "295", "0");
    let receiver = bath("1", "295");
    let contacts = (0..MAX_COUPLED_STAGES)
        .map(|i| stage(&format!("stage {i}"), "1", "0"))
        .collect::<Vec<_>>();
    let first =
        coupled_recharge_finite_bath(&population, &receiver, &contacts[..1], controls()).unwrap();
    let filled = first.continue_recharge(&contacts[1..]).unwrap();
    assert_eq!(filled.stages().len(), MAX_COUPLED_STAGES);
    assert!(
        filled
            .continue_recharge(&[stage("one too many", "1", "0")])
            .is_err()
    );
    let used = first.final_trace().specimen.diagnostics.work_evaluations;
    assert!(used > 0);
    let mut exact_allowance = controls();
    exact_allowance.maximum_work = used;
    let exhausted =
        coupled_recharge_finite_bath(&population, &receiver, &contacts[..1], exact_allowance)
            .unwrap();
    let snapshot = exhausted.clone();
    assert!(exhausted.continue_recharge(&contacts[1..2]).is_err());
    assert_eq!(exhausted, snapshot);
}

#[test]
fn unsupported_receiver_inputs_and_ambiguous_stage_labels_refuse() {
    for capacity in ["0", "-1"] {
        assert_eq!(
            FiniteBath::new(q(capacity), q("295"), bounds("280", "320"), "synthetic")
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
    let uncertain =
        QuantityInput::illustrative(bounds("1", "2"), "SYNTHETIC uncertain capacity").unwrap();
    assert!(FiniteBath::new(uncertain, q("295"), bounds("280", "320"), "synthetic").is_err());
    assert!(
        FiniteBath::new(
            QuantityInput::command(r("1")),
            q("295"),
            bounds("280", "320"),
            "synthetic"
        )
        .is_err()
    );
    assert!(FiniteBath::new(q("1"), q("279"), bounds("280", "320"), "synthetic").is_err());
    assert!(FiniteBath::new(q("1"), q("295"), bounds("280", "320"), "").is_err());
    assert!(FiniteBathStage::new("bad", q("0"), q("1")).is_err());
    assert!(FiniteBathStage::new("bad", q("1"), q("-1")).is_err());
    let population = instantaneous("5", "1", "295", "1/60");
    let receiver = bath("1", "295");
    assert!(coupled_recharge_finite_bath(&population, &receiver, &[], controls()).is_err());
    assert!(
        coupled_recharge_finite_bath(
            &population,
            &receiver,
            &[stage("same", "1", "1"), stage("same", "1", "1")],
            controls(),
        )
        .is_err()
    );
    assert!(
        coupled_recharge_finite_bath(
            &population,
            &receiver,
            &vec![stage("too many", "1", "1"); MAX_COUPLED_STAGES + 1],
            controls(),
        )
        .is_err()
    );
}

#[test]
fn complete_receiver_path_and_specimen_domains_are_checked_before_returning_a_history() {
    let population = instantaneous("5", "1", "295", "1/60");
    let before = population.clone();
    let narrow = FiniteBath::new(
        q("1"),
        q("295"),
        bounds("295", "295.01"),
        "SYNTHETIC narrow capacity declaration",
    )
    .unwrap();
    // The first interval can complete, but later warming leaves the receiver
    // card. A successful partial history must not be returned.
    let result = coupled_recharge_finite_bath(
        &population,
        &narrow,
        &[stage("detached", "60", "0"), stage("attach", "60", "1")],
        controls(),
    );
    assert_eq!(result.unwrap_err().code, RefusalCode::NetworkDomain);
    assert_eq!(population, before);
    let outside = FiniteBath::new(
        q("1"),
        q("279"),
        bounds("270", "320"),
        "SYNTHETIC outside specimen domain",
    )
    .unwrap();
    assert!(
        coupled_recharge_finite_bath(
            &population,
            &outside,
            &[stage("detached", "1", "0")],
            controls(),
        )
        .is_err()
    );
}

#[test]
fn receiver_contact_stages_share_the_numerical_work_budget() {
    let population = instantaneous("5", "1", "295", "1/60");
    let receiver = bath("1", "295");
    let first = coupled_recharge_finite_bath(
        &population,
        &receiver,
        &[stage("first", "10", "1")],
        controls(),
    )
    .unwrap();
    let mut limited = controls();
    limited.maximum_work = first.final_trace().specimen.diagnostics.work_evaluations + 1;
    let result = coupled_recharge_finite_bath(
        &population,
        &receiver,
        &[stage("first", "10", "1"), stage("second", "10", "1")],
        limited,
    );
    assert_eq!(result.unwrap_err().code, RefusalCode::NetworkDomain);
}

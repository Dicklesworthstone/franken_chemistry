use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_history::{
    HistoryKinetics, HistorySegment, MAX_HISTORY_CELLS, MAX_HISTORY_STAGES, prescribed_recharge,
};
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, ThermalReduction,
    isothermal_recharge,
};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(lo: &str, hi: &str) -> QuantityInput {
    source(lo, hi, "synthetic history control")
}
fn source(lo: &str, hi: &str, citation: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(lo, hi), citation).unwrap()
}
fn thermal() -> ThermalReduction {
    thermal_at(DrivingTemperature::Core, "30000")
}
fn thermal_at(driving: DrivingTemperature, max_hold: &str) -> ThermalReduction {
    ThermalReduction::new(
        driving,
        bounds("290", "300"),
        bounds("0", max_hold),
        q("0.001", "0.002"),
        q("0.001", "0.002"),
        r("0.01"),
        r("0.01"),
        "synthetic prescribed core history with supported small ratios",
    )
    .unwrap()
}
fn growth(lo: &str, hi: &str) -> GrowthLaw {
    GrowthLaw::Linear {
        duration_s: q(lo, hi),
        valid_temperature_k: bounds("290", "300"),
    }
}
fn card(lo: &str, hi: &str) -> HazardCard {
    HazardCard::new(
        r("0.000005"),
        q(lo, hi),
        q("0", "0"),
        q("0", "0"),
        bounds("290", "300"),
        bounds("0.0000001", "0.00001"),
    )
    .unwrap()
}
fn class(name: &str, weight: Rational, radius: QuantityInput, law: GrowthLaw) -> CapsuleClass {
    CapsuleClass::new(
        name,
        weight,
        radius,
        "core A; shell B; fixed nucleant state; initially completely remelted",
        card("0.02", "0.02"),
        law,
    )
    .unwrap()
}
fn population(law: GrowthLaw) -> CapsulePopulation {
    CapsulePopulation::new(
        vec![class("a", Rational::ONE, q("0.000005", "0.000005"), law)],
        thermal(),
    )
    .unwrap()
}
fn segment(
    pop: &CapsulePopulation,
    name: &str,
    duration: &str,
    lo: &str,
    hi: &str,
) -> HistorySegment {
    HistorySegment::new(
        name,
        q("295", "295"),
        q(duration, duration),
        thermal(),
        pop.classes()
            .iter()
            .map(|class| {
                (
                    class.name().to_owned(),
                    HistoryKinetics::new(card(lo, hi), class.growth().clone()),
                )
            })
            .collect(),
    )
    .unwrap()
}
fn midpoint(value: Interval) -> f64 {
    (value.lo() + value.hi()) * 0.5
}
fn encloses(value: Interval, expected: f64) {
    assert!(
        value.lo() <= expected && expected <= value.hi(),
        "{value:?} misses {expected:.17}"
    );
}
fn overlap(left: Interval, right: Interval) {
    assert!(
        left.lo() <= right.hi() && right.lo() <= left.hi(),
        "{left:?} vs {right:?}"
    );
}

#[test]
fn one_stage_agrees_with_isothermal_for_instantaneous_and_finite_growth() {
    for law in [
        GrowthLaw::Instantaneous,
        growth("30", "30"),
        growth("30", "90"),
    ] {
        let pop = population(law);
        for hold in ["1/1000", "30", "60", "600"] {
            let stage = segment(&pop, "one", hold, "0.02", "0.02");
            let result = prescribed_recharge(&pop, &[stage]).unwrap();
            let iso = isothermal_recharge(&pop, q("295", "295"), q(hold, hold)).unwrap();
            overlap(
                result.final_trace().recovered_fraction,
                iso.recovered_fraction(),
            );
            overlap(
                result.final_trace().never_nucleated_fraction,
                iso.never_nucleated_fraction(),
            );
            assert!(
                (midpoint(result.final_trace().recovered_fraction)
                    - midpoint(iso.recovered_fraction()))
                .abs()
                    < 1e-12
            );
        }
    }
}

#[test]
fn splitting_a_hold_preserves_its_survival_and_growth_without_resets() {
    for law in [GrowthLaw::Instantaneous, growth("90", "90")] {
        let pop = population(law);
        let single =
            prescribed_recharge(&pop, &[segment(&pop, "full", "120", "0.02", "0.02")]).unwrap();
        let split = prescribed_recharge(
            &pop,
            &[
                segment(&pop, "first", "17", "0.02", "0.02"),
                segment(&pop, "second", "31", "0.02", "0.02"),
                segment(&pop, "last", "72", "0.02", "0.02"),
            ],
        )
        .unwrap();
        overlap(
            single.final_trace().recovered_fraction,
            split.final_trace().recovered_fraction,
        );
        overlap(
            single.final_trace().never_nucleated_fraction,
            split.final_trace().never_nucleated_fraction,
        );
        assert_eq!(
            single.final_trace().classes[0].cumulative_hazard,
            bounds("12/5", "12/5")
        );
        assert_eq!(
            single.final_trace().classes[0].cumulative_hazard,
            split.final_trace().classes[0].cumulative_hazard
        );
        assert_eq!(split.final_trace().elapsed_s, r("120"));
    }
}

#[test]
fn changing_hazards_accumulate_exactly_and_do_not_restart_survival() {
    let pop = population(GrowthLaw::Instantaneous);
    let result = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "low", "60", "1/120", "1/120"),
            segment(&pop, "high", "60", "1/30", "1/30"),
        ],
    )
    .unwrap();
    assert_eq!(
        result.traces()[0].classes[0].cumulative_hazard,
        bounds("1/2", "1/2")
    );
    assert_eq!(
        result.final_trace().classes[0].cumulative_hazard,
        bounds("5/2", "5/2")
    );
    encloses(
        result.final_trace().never_nucleated_fraction,
        (-2.5_f64).exp(),
    );
    encloses(
        result.final_trace().recovered_fraction,
        -(-2.5_f64).exp_m1(),
    );
    assert!(
        (midpoint(result.final_trace().recovered_fraction) - -(-2.0_f64).exp_m1()).abs() > 0.05
    );
    assert_eq!(
        result
            .traces()
            .iter()
            .map(|t| t.label.as_str())
            .collect::<Vec<_>>(),
        ["low", "high"]
    );
}

#[test]
fn nucleation_order_changes_growth_even_when_final_survival_is_identical() {
    let pop = population(growth("120", "120"));
    let early_fast = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "fast", "60", "0.1", "0.1"),
            segment(&pop, "slow", "60", "0.001", "0.001"),
        ],
    )
    .unwrap();
    let late_fast = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "slow", "60", "0.001", "0.001"),
            segment(&pop, "fast", "60", "0.1", "0.1"),
        ],
    )
    .unwrap();
    overlap(
        early_fast.final_trace().never_nucleated_fraction,
        late_fast.final_trace().never_nucleated_fraction,
    );
    assert_eq!(
        early_fast.final_trace().classes[0].cumulative_hazard,
        late_fast.final_trace().classes[0].cumulative_hazard
    );
    assert!(
        early_fast.final_trace().recovered_fraction.lo()
            > late_fast.final_trace().recovered_fraction.hi() + 0.4
    );
}

#[test]
fn previously_nucleated_cohorts_keep_growing_in_a_zero_hazard_stage() {
    let pop = population(growth("100", "100"));
    let result = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "nucleate", "10", "0.1", "0.1"),
            segment(&pop, "grow", "100", "0", "0"),
        ],
    )
    .unwrap();
    let first = &result.traces()[0];
    let last = result.final_trace();
    assert!(first.recovered_fraction.hi() < 0.04);
    encloses(last.recovered_fraction, -(-1.0_f64).exp_m1());
    overlap(
        first.never_nucleated_fraction,
        last.never_nucleated_fraction,
    );
    overlap(last.uncrystallized_fraction, last.never_nucleated_fraction);
    assert!(last.recovered_fraction.lo() > first.recovered_fraction.hi() + 0.59);
}

fn quadrature(stages: &[(f64, f64)], growth_s: f64) -> f64 {
    // Independent midpoint convolution of λ(s) exp(-H(s)) min((t-s)/τ,1).
    let total_time: f64 = stages.iter().map(|(time, _)| time).sum();
    let mut start = 0.0;
    let mut depth = 0.0;
    let mut total = 0.0;
    for &(duration, rate) in stages {
        let steps = 40_000;
        let dt = duration / f64::from(steps);
        for i in 0..steps {
            let local = (f64::from(i) + 0.5) * dt;
            total += rate
                * (-depth - rate * local).exp()
                * ((total_time - start - local) / growth_s).min(1.0)
                * dt;
        }
        depth += rate * duration;
        start += duration;
    }
    total
}

#[test]
fn finite_history_matches_independent_convolution_across_the_maturation_boundary() {
    for (holds, tau) in [
        (vec![(17.0, 0.02), (43.0, 0.1), (40.0, 0.0)], 60.0),
        (vec![(2.0, 0.00001), (8.0, 0.001), (20.0, 0.03)], 80.0),
        (vec![(30.0, 0.1), (60.0, 0.002), (30.0, 0.08)], 30.0),
    ] {
        let pop = population(growth(&tau.to_string(), &tau.to_string()));
        let stages: Vec<_> = holds
            .iter()
            .enumerate()
            .map(|(i, &(time, rate))| {
                segment(
                    &pop,
                    &i.to_string(),
                    &time.to_string(),
                    &rate.to_string(),
                    &rate.to_string(),
                )
            })
            .collect();
        let result = prescribed_recharge(&pop, &stages).unwrap();
        let reference = quadrature(&holds, tau);
        assert!(
            (midpoint(result.final_trace().recovered_fraction) - reference).abs() < 1e-8,
            "{result:?} vs {reference}"
        );
    }
}

#[test]
fn interval_history_encloses_rate_radius_and_shared_growth_corners() {
    let pop = CapsulePopulation::new(
        vec![class(
            "a",
            Rational::ONE,
            q("0.000004", "0.000006"),
            growth("40", "80"),
        )],
        thermal(),
    )
    .unwrap();
    let result = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "a", "20", "0.01", "0.03"),
            segment(&pop, "b", "50", "0.005", "0.04"),
        ],
    )
    .unwrap();
    let outer = result.final_trace().recovered_fraction;
    for radius in ["0.000004", "0.000005", "0.000006"] {
        for first in ["0.01", "0.02", "0.03"] {
            for second in ["0.005", "0.02", "0.04"] {
                for tau in ["40", "60", "80"] {
                    let point_pop = CapsulePopulation::new(
                        vec![class(
                            "a",
                            Rational::ONE,
                            q(radius, radius),
                            growth(tau, tau),
                        )],
                        thermal(),
                    )
                    .unwrap();
                    let point_result = prescribed_recharge(
                        &point_pop,
                        &[
                            segment(&point_pop, "a", "20", first, first),
                            segment(&point_pop, "b", "50", second, second),
                        ],
                    )
                    .unwrap();
                    encloses(
                        outer,
                        midpoint(point_result.final_trace().recovered_fraction),
                    );
                    encloses(
                        result.final_trace().never_nucleated_fraction,
                        midpoint(point_result.final_trace().never_nucleated_fraction),
                    );
                }
            }
        }
    }
    assert!(outer.hi() - outer.lo() > 0.3);
}

#[test]
fn sources_states_tails_and_latent_budget_survive_every_stage() {
    let pop = CapsulePopulation::new(
        vec![
            class(
                "fast",
                r("1/2"),
                q("0.000005", "0.000005"),
                growth("30", "30"),
            ),
            class(
                "slow",
                r("1/2"),
                q("0.000001", "0.000001"),
                growth("30", "30"),
            ),
        ],
        thermal(),
    )
    .unwrap();
    let stages = [
        segment(&pop, "first", "60", "1/60", "1/60"),
        segment(&pop, "second", "540", "1/60", "1/60"),
    ];
    let result = prescribed_recharge(&pop, &stages).unwrap();
    assert_eq!(result.population(), &pop);
    assert_eq!(result.segments(), &stages);
    assert_eq!(result, prescribed_recharge(&pop, &stages).unwrap());
    assert!(!result.admitted());
    assert_eq!(result.intact_shell_identified_set(), bounds("0", "1"));
    assert_eq!(
        result.require_integrity().unwrap_err().code,
        RefusalCode::CapsuleIntegrity
    );
    assert_eq!(
        result.require_scalar_reduction().unwrap_err().code,
        RefusalCode::ScalarReductionUnadmitted
    );
    assert!(result.final_trace().classes[1].uncrystallized_fraction.lo() > 0.9);
    for trace in result.traces() {
        let capacity = source(
            "950",
            "1050",
            "independent illustrative initial latent capacity",
        );
        let ledger = trace.latent_ledger(capacity.clone()).unwrap();
        assert_eq!(ledger.initial_capacity_j, capacity);
        encloses(ledger.closure_residual_j, 0.0);
        assert!(trace.uncrystallized_fraction.hi() >= trace.never_nucleated_fraction.lo());
    }
    assert!(
        result.traces()[1].recovered_fraction.lo() > result.traces()[0].recovered_fraction.hi()
    );
}

#[test]
fn hazard_scaling_is_at_the_same_history_without_rescaling_stage_temperatures() {
    let pop = population(GrowthLaw::Instantaneous);
    let original = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "warm", "10", "0.01", "0.01"),
            segment(&pop, "cool", "90", "0.03", "0.03"),
        ],
    )
    .unwrap();
    let scaled = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "warm", "10", "0.02", "0.02"),
            segment(&pop, "cool", "90", "0.06", "0.06"),
        ],
    )
    .unwrap();
    encloses(
        scaled.final_trace().never_nucleated_fraction,
        (-5.6_f64).exp(),
    );
    let s = original.final_trace().never_nucleated_fraction;
    overlap(scaled.final_trace().never_nucleated_fraction, s * s);
}

#[test]
fn missing_extra_and_duplicate_class_cards_cannot_silently_change_the_population() {
    let pop = population(GrowthLaw::Instantaneous);
    let make =
        |cards| HistorySegment::new("stage", q("295", "295"), q("60", "60"), thermal(), cards);
    let kinetic = || HistoryKinetics::new(card("0.02", "0.02"), GrowthLaw::Instantaneous);
    assert!(make(vec![]).is_err());
    assert!(make(vec![("a".into(), kinetic()), ("a".into(), kinetic())]).is_err());
    for cards in [
        vec![("wrong".into(), kinetic())],
        vec![("a".into(), kinetic()), ("extra".into(), kinetic())],
    ] {
        let error = prescribed_recharge(&pop, &[make(cards).unwrap()]).unwrap_err();
        assert_eq!(error.code, RefusalCode::NetworkDomain);
        assert!(error.reason.contains("missing or extra"));
    }
}

#[test]
fn growth_changes_and_uncertain_or_unsourced_stage_boundaries_are_refused() {
    let pop = population(growth("60", "60"));
    for law in [
        GrowthLaw::Instantaneous,
        growth("90", "90"),
        GrowthLaw::Linear {
            duration_s: source("60", "60", "changed source"),
            valid_temperature_k: bounds("290", "300"),
        },
    ] {
        let stage = HistorySegment::new(
            "changed",
            q("295", "295"),
            q("60", "60"),
            thermal(),
            vec![("a".into(), HistoryKinetics::new(card("0.02", "0.02"), law))],
        )
        .unwrap();
        let error = prescribed_recharge(&pop, &[stage]).unwrap_err();
        assert!(error.reason.contains("changes the growth law or source"));
    }
    for duration in [
        q("59", "61"),
        q("0", "0"),
        q("-1", "-1"),
        QuantityInput::command(r("60")),
    ] {
        assert!(
            HistorySegment::new(
                "bad",
                q("295", "295"),
                duration,
                thermal(),
                vec![(
                    "a".into(),
                    HistoryKinetics::new(card("0.02", "0.02"), pop.classes()[0].growth().clone())
                )]
            )
            .is_err()
        );
    }
}

#[test]
fn cumulative_time_domains_locations_and_full_temperature_support_are_enforced() {
    let pop = population(GrowthLaw::Instantaneous);
    let first = segment(&pop, "first", "20000", "0.001", "0.001");
    let second = segment(&pop, "second", "20000", "0.001", "0.001");
    let error = prescribed_recharge(&pop, &[first, second]).unwrap_err();
    assert!(error.reason.contains("cumulative population hold"));
    let make = |temperature, thermal, hazard| {
        HistorySegment::new(
            "stage",
            temperature,
            q("60", "60"),
            thermal,
            vec![(
                "a".into(),
                HistoryKinetics::new(hazard, GrowthLaw::Instantaneous),
            )],
        )
    };
    let stage = make(
        q("295", "295"),
        thermal_at(DrivingTemperature::Pan, "30000"),
        card("0.02", "0.02"),
    )
    .unwrap();
    assert!(
        prescribed_recharge(&pop, &[stage])
            .unwrap_err()
            .reason
            .contains("driving-temperature")
    );
    assert!(make(q("299", "301"), thermal(), card("0.02", "0.02")).is_err());
    let narrow = HazardCard::new(
        r("0.000005"),
        q("0.02", "0.02"),
        q("0", "0"),
        q("0", "0"),
        bounds("294", "296"),
        bounds("0.000001", "0.00001"),
    )
    .unwrap();
    let stage = make(q("295", "297"), thermal(), narrow).unwrap();
    assert!(
        prescribed_recharge(&pop, &[stage])
            .unwrap_err()
            .reason
            .contains("stage hazard temperature")
    );
    let first = segment(&pop, "first", "60", "0.02", "0.02");
    let second = HistorySegment::new(
        "second",
        q("295", "295"),
        q("60", "60"),
        thermal_at(DrivingTemperature::Core, "60"),
        vec![(
            "a".into(),
            HistoryKinetics::new(card("0.02", "0.02"), GrowthLaw::Instantaneous),
        )],
    )
    .unwrap();
    assert!(
        prescribed_recharge(&pop, &[first, second])
            .unwrap_err()
            .reason
            .contains("cumulative stage hold")
    );
}

#[test]
fn stage_and_work_caps_precede_integration_and_elapsed_overflow_is_typed() {
    let pop = population(GrowthLaw::Instantaneous);
    assert!(prescribed_recharge(&pop, &[]).is_err());
    let stages: Vec<_> = (0..=MAX_HISTORY_STAGES)
        .map(|i| segment(&pop, &i.to_string(), "1", "0", "0"))
        .collect();
    assert!(
        prescribed_recharge(&pop, &stages)
            .unwrap_err()
            .reason
            .contains("segments")
    );
    let count = MAX_HISTORY_CELLS / MAX_HISTORY_STAGES + 1;
    let many = CapsulePopulation::new(
        (0..count)
            .map(|i| {
                class(
                    &format!("c{i:03}"),
                    r(&format!("1/{count}")),
                    q("0.000005", "0.000005"),
                    GrowthLaw::Instantaneous,
                )
            })
            .collect(),
        thermal(),
    )
    .unwrap();
    let stages: Vec<_> = (0..MAX_HISTORY_STAGES)
        .map(|i| segment(&many, &i.to_string(), "1", "0", "0"))
        .collect();
    assert!(
        prescribed_recharge(&many, &stages)
            .unwrap_err()
            .reason
            .contains("class-stage")
    );
    let maximum = i128::MAX.to_string();
    let huge_thermal = thermal_at(DrivingTemperature::Core, &maximum);
    let huge_pop = CapsulePopulation::new(pop.classes().to_vec(), huge_thermal.clone()).unwrap();
    let make = |name, seconds: &str| {
        HistorySegment::new(
            name,
            q("295", "295"),
            q(seconds, seconds),
            huge_thermal.clone(),
            vec![(
                "a".into(),
                HistoryKinetics::new(card("0", "0"), GrowthLaw::Instantaneous),
            )],
        )
        .unwrap()
    };
    let error =
        prescribed_recharge(&huge_pop, &[make("first", &maximum), make("next", "1")]).unwrap_err();
    assert_eq!(error.code, RefusalCode::Overflow);
}

fn local_growth_stage(
    name: &str,
    seconds: &str,
    rates: (&str, &str),
    durations: (&str, &str),
) -> HistorySegment {
    let temperature = bounds("290", "300");
    let kinetics = HistoryKinetics::with_stage_linear_growth(
        card(rates.0, rates.1),
        q(durations.0, durations.1),
        temperature,
    )
    .unwrap();
    HistorySegment::new(
        name,
        q("295", "295"),
        q(seconds, seconds),
        thermal(),
        vec![("a".into(), kinetics)],
    )
    .unwrap()
}

#[test]
fn a_faster_zero_hazard_hold_finishes_existing_nuclei_without_creating_new_ones() {
    let pop = population(growth("120", "120"));
    let first = segment(&pop, "nucleate", "40", "0.02", "0.02");
    let fast = local_growth_stage("grow", "20", ("0", "0"), ("20", "20"));
    let slow = local_growth_stage("grow", "20", ("0", "0"), ("100", "100"));
    let completed = prescribed_recharge(&pop, &[first.clone(), fast]).unwrap();
    let partial = prescribed_recharge(&pop, &[first, slow]).unwrap();
    let probability = -(-0.8_f64).exp_m1();
    encloses(completed.final_trace().recovered_fraction, probability);
    assert!(partial.final_trace().recovered_fraction.hi() < probability / 2.0);
    assert_eq!(
        completed.final_trace().never_nucleated_fraction,
        partial.final_trace().never_nucleated_fraction,
    );
}

#[test]
fn stage_rate_ranges_enclose_independent_birth_time_quadrature_with_partial_maturation() {
    let pop = population(growth("60", "60"));
    let ranged = [
        local_growth_stage("warm", "40", ("0.01", "0.04"), ("60", "90")),
        local_growth_stage("cool", "16", ("0.02", "0.05"), ("20", "40")),
    ];
    let interval = prescribed_recharge(&pop, &ranged)
        .unwrap()
        .final_trace()
        .recovered_fraction;
    // Independent midpoint integration over birth time, with no analytic split
    // at saturation. The exact birth probabilities are computed in each bin.
    let oracle = |h1: f64, h2: f64, d1: f64, d2: f64| {
        let mut sum = 0.0;
        let mut prior_depth: f64 = 0.0;
        for (duration, rate, growth, subsequent) in [(40.0, h1, d1, 16.0 / d2), (16.0, h2, d2, 0.0)]
        {
            let dt = duration / 65_536.0;
            for bin in 0..65_536 {
                let start = f64::from(bin) * dt;
                let probability = (-prior_depth - rate * start).exp() * -(-rate * dt).exp_m1();
                let progress = ((duration - start - dt / 2.0) / growth + subsequent).min(1.0);
                sum += probability * progress;
            }
            prior_depth += rate * duration;
        }
        sum
    };
    let lower = oracle(0.01, 0.02, 90.0, 40.0);
    let upper = oracle(0.04, 0.05, 60.0, 20.0);
    assert!((interval.lo() - lower).abs() < 1e-9);
    assert!((interval.hi() - upper).abs() < 1e-9);
    encloses(interval, oracle(0.025, 0.035, 75.0, 30.0));
}

#[test]
fn stage_growth_cards_require_positive_sourced_durations_and_a_linear_population() {
    for duration in [q("0", "2"), QuantityInput::command(r("2"))] {
        assert!(
            HistoryKinetics::with_stage_linear_growth(
                card("0", "0"),
                duration,
                bounds("290", "300")
            )
            .is_err()
        );
    }
    let stage = local_growth_stage("changed", "12", ("0", "0.01"), ("10", "20"));
    assert!(prescribed_recharge(&population(GrowthLaw::Instantaneous), &[stage]).is_err());
}

#[test]
fn representable_fixed_holds_do_not_require_an_exact_normalized_growth_clock() {
    // Half a second divided by this duration cannot be represented in the
    // i128 denominator, even though the individual times and elapsed time fit.
    let duration = i128::MAX.to_string();
    let pop = population(growth(&duration, &duration));
    let result = prescribed_recharge(
        &pop,
        &[
            segment(&pop, "nucleate", "1", "1", "1"),
            segment(&pop, "continue", "1/2", "0", "0"),
        ],
    )
    .unwrap();
    let fraction = result.final_trace().recovered_fraction;
    assert!(fraction.lo() > 0.0);
    assert!(fraction.hi() < 1e-37);
}

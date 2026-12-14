use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_population::{
    CapsuleClass, CapsulePopulation, DrivingTemperature, GrowthLaw, HazardCard, ThermalReduction,
    isothermal_recharge,
};

fn r(s: &str) -> Rational {
    s.parse().unwrap()
}
fn bounds(a: &str, b: &str) -> RationalInterval {
    RationalInterval::new(r(a), r(b)).unwrap()
}
fn q(a: &str, b: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(a, b), "synthetic population fixture").unwrap()
}
fn thermal() -> ThermalReduction {
    ThermalReduction::new(
        DrivingTemperature::Core,
        bounds("290", "300"),
        bounds("0", "30000"),
        q("0.001", "0.002"),
        q("0.001", "0.002"),
        r("0.01"),
        r("0.01"),
        "illustrative small-ratio regime, not admitted evidence",
    )
    .unwrap()
}
fn hazard(volume: &str, surface: &str, nucleant: &str) -> HazardCard {
    HazardCard::new(
        r("0.000005"),
        q(volume, volume),
        q(surface, surface),
        q(nucleant, nucleant),
        bounds("290", "300"),
        bounds("0.0000001", "0.00001"),
    )
    .unwrap()
}
fn class(
    name: &str,
    weight: &str,
    radius: &str,
    card: HazardCard,
    growth: GrowthLaw,
) -> CapsuleClass {
    CapsuleClass::new(
        name,
        r(weight),
        q(radius, radius),
        "core A; shell B; nucleant absent; cycle 0 after complete remelt",
        card,
        growth,
    )
    .unwrap()
}
fn population(card: HazardCard) -> CapsulePopulation {
    CapsulePopulation::new(
        vec![
            class(
                "large",
                "1/2",
                "0.000005",
                card.clone(),
                GrowthLaw::Instantaneous,
            ),
            class("small", "1/2", "0.000001", card, GrowthLaw::Instantaneous),
        ],
        thermal(),
    )
    .unwrap()
}
fn fraction(p: &CapsulePopulation, time: &str) -> Interval {
    isothermal_recharge(p, q("295", "295"), q(time, time))
        .unwrap()
        .recovered_fraction()
}
fn midpoint(v: Interval) -> f64 {
    (v.lo() + v.hi()) * 0.5
}
fn encloses(v: Interval, expected: f64) {
    assert!(
        v.lo() <= expected && v.hi() >= expected,
        "{v:?} misses {expected:.17}"
    );
}

#[test]
fn gf60_volume_and_surface_populations_keep_the_slow_tail() {
    for (card, tau_small, expected) in [
        (
            hazard("1/60", "0", "0"),
            7500.0,
            [0.320, 0.440, 0.538, 0.691, 0.983],
        ),
        (
            hazard("0", "1/60", "0"),
            1500.0,
            [0.336, 0.471, 0.665, 0.955, 1.000],
        ),
    ] {
        let pop = population(card);
        for (time, rounded) in [60, 120, 600, 3600, 25200].into_iter().zip(expected) {
            let time_s = time.to_string();
            let result = isothermal_recharge(&pop, q("295", "295"), q(&time_s, &time_s)).unwrap();
            let exact = 0.5 * (-(-f64::from(time) / 60.0).exp_m1())
                + 0.5 * (-(-f64::from(time) / tau_small).exp_m1());
            encloses(result.recovered_fraction(), exact);
            assert!((midpoint(result.recovered_fraction()) - rounded).abs() < 0.001);
            encloses(result.uncrystallized_fraction(), 1.0 - exact);
            assert!(!result.admitted());
            let ledger = result.latent_ledger(q("1000", "1000")).unwrap();
            encloses(ledger.released_j, 1000.0 * exact);
            encloses(ledger.unrecovered_j, 1000.0 * (1.0 - exact));
            encloses(ledger.closure_residual_j, 0.0);
            assert_eq!(result.intact_shell_identified_set(), bounds("0", "1"));
        }
    }
}

#[test]
fn hazard_components_scale_by_volume_surface_and_nucleant_separately() {
    let radius = bounds("0.000001", "0.000001");
    assert_eq!(
        hazard("1/60", "0", "0").hazard_per_s(radius).unwrap(),
        bounds("1/7500", "1/7500")
    );
    assert_eq!(
        hazard("0", "1/60", "0").hazard_per_s(radius).unwrap(),
        bounds("1/1500", "1/1500")
    );
    assert_eq!(
        hazard("0", "0", "1/60").hazard_per_s(radius).unwrap(),
        bounds("1/60", "1/60")
    );
    assert_eq!(
        hazard("1", "1", "1").hazard_per_s(radius).unwrap(),
        bounds("131/125", "131/125")
    );
}

#[test]
fn hazard_scaling_accelerates_time_but_does_not_accelerate_growth() {
    let one = |rate, growth| {
        CapsulePopulation::new(
            vec![class("a", "1", "0.000005", hazard(rate, "0", "0"), growth)],
            thermal(),
        )
        .unwrap()
    };
    let standard = one("1/60", GrowthLaw::Instantaneous);
    let faster = one("1/30", GrowthLaw::Instantaneous);
    let correct = 1.0 - (-2.0_f64).exp();
    encloses(fraction(&faster, "60"), correct);
    encloses(fraction(&standard, "120"), correct);
    assert!(midpoint(fraction(&faster, "60")) - midpoint(fraction(&standard, "30")) > 0.47);
    let growth = || GrowthLaw::Linear {
        duration_s: q("30", "30"),
        valid_temperature_k: bounds("290", "300"),
    };
    let faster_growth = one("1/30", growth());
    let unchanged_growth = one("1/60", growth());
    assert!((midpoint(fraction(&faster_growth, "60")) - 0.7674558420651704).abs() < 1e-12);
    assert!((midpoint(fraction(&unchanged_growth, "120")) - 0.8244102461763657).abs() < 1e-12);
    assert!(
        (midpoint(fraction(&faster_growth, "60")) - midpoint(fraction(&unchanged_growth, "120")))
            .abs()
            > 0.05
    );
}

#[test]
fn finite_growth_matches_independent_midpoint_convolution_including_early_times() {
    // Integrate λ exp(-λ s) g(t-s) independently, rather than copying the
    // implementation's analytic expression. The finite grid error is < 1e-8.
    for (rate, duration, time) in [
        (0.02, 30.0, 10.0),
        (0.02, 30.0, 30.0),
        (0.02, 30.0, 80.0),
        (0.001, 100.0, 1.0),
    ] {
        let pop = CapsulePopulation::new(
            vec![class(
                "a",
                "1",
                "0.000005",
                hazard(&rate.to_string(), "0", "0"),
                GrowthLaw::Linear {
                    duration_s: q(&duration.to_string(), &duration.to_string()),
                    valid_temperature_k: bounds("290", "300"),
                },
            )],
            thermal(),
        )
        .unwrap();
        let n = 100_000;
        let step = time / f64::from(n);
        let reference: f64 = (0..n)
            .map(|i| {
                let s = (f64::from(i) + 0.5) * step;
                rate * (-rate * s).exp() * ((time - s) / duration).min(1.0) * step
            })
            .sum();
        assert!((midpoint(fraction(&pop, &time.to_string())) - reference).abs() < 1e-8);
    }
}

#[test]
fn interval_inputs_enclose_all_extreme_rate_radius_time_growth_combinations() {
    let card = HazardCard::new(
        r("0.000005"),
        q("0.01", "0.02"),
        q("0.02", "0.03"),
        q("0", "0.001"),
        bounds("290", "300"),
        bounds("0.000001", "0.000006"),
    )
    .unwrap();
    let broad = CapsuleClass::new(
        "a",
        r("1"),
        q("0.000003", "0.000005"),
        "declared state",
        card,
        GrowthLaw::Linear {
            duration_s: q("20", "40"),
            valid_temperature_k: bounds("290", "300"),
        },
    )
    .unwrap();
    let broad = CapsulePopulation::new(vec![broad], thermal()).unwrap();
    let result = isothermal_recharge(&broad, q("292", "298"), q("10", "50")).unwrap();
    for volume in [0.01, 0.02] {
        for surface in [0.02, 0.03] {
            for nucleant in [0.0, 0.001] {
                for radius in [0.6_f64, 1.0_f64] {
                    for growth in [20.0, 40.0] {
                        for time in [10.0, 50.0] {
                            let rate =
                                volume * radius.powi(3) + surface * radius.powi(2) + nucleant;
                            let x = if time <= growth {
                                (time + (-rate * time).exp_m1() / rate) / growth
                            } else {
                                1.0 + (-rate * (time - growth)).exp() * (-rate * growth).exp_m1()
                                    / (rate * growth)
                            };
                            encloses(result.recovered_fraction(), x);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn seeded_monotonicity_class_splitting_and_order_invariance() {
    let mut seed = 0x16_08_60_u64;
    for _ in 0..256 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let numerator = (seed >> 32) % 100 + 1;
        let rate = format!("{numerator}/1000");
        let card = hazard(&rate, "0", "0");
        let single = CapsulePopulation::new(
            vec![class(
                "a",
                "1",
                "0.000005",
                card.clone(),
                GrowthLaw::Instantaneous,
            )],
            thermal(),
        )
        .unwrap();
        let halves = vec![
            class(
                "z",
                "1/2",
                "0.000005",
                card.clone(),
                GrowthLaw::Instantaneous,
            ),
            class("a", "1/2", "0.000005", card, GrowthLaw::Instantaneous),
        ];
        let split = CapsulePopulation::new(halves.clone(), thermal()).unwrap();
        let reversed =
            CapsulePopulation::new(halves.into_iter().rev().collect(), thermal()).unwrap();
        let mut previous = 0.0;
        for time in [0, 1, 10, 60, 600, 30000] {
            let time = time.to_string();
            let a = fraction(&single, &time);
            let b = fraction(&split, &time);
            assert!(midpoint(a) + 1e-15 >= previous, "seed {seed}");
            assert!(a.lo() >= 0.0 && a.hi() <= 1.0, "seed {seed}");
            assert!((midpoint(a) - midpoint(b)).abs() < 1e-12, "seed {seed}");
            assert_eq!(b, fraction(&reversed, &time));
            previous = midpoint(a);
        }
    }
}

#[test]
fn zero_hazard_is_an_explicit_tail_and_never_lowers_the_initial_capacity() {
    let pop = population(hazard("0", "0", "0"));
    let result = isothermal_recharge(&pop, q("295", "295"), q("30000", "30000")).unwrap();
    encloses(result.recovered_fraction(), 0.0);
    encloses(result.never_nucleated_fraction(), 1.0);
    encloses(result.uncrystallized_fraction(), 1.0);
    let ledger = result.latent_ledger(q("1000", "1000")).unwrap();
    encloses(ledger.unrecovered_j, 1000.0);
    assert_eq!(ledger.initial_capacity_j.bounds(), bounds("1000", "1000"));
}

#[test]
fn scalar_fits_fail_held_out_holds_and_integrity_stays_unidentified() {
    let pop = population(hazard("1/60", "0", "0"));
    let at600 = isothermal_recharge(&pop, q("295", "295"), q("600", "600")).unwrap();
    let at7h = fraction(&pop, "25200");
    assert!((1.0 - (-600.0_f64 / 174.0).exp()) - at600.recovered_fraction().hi() > 0.4);
    assert!(at7h.lo() - 0.511 > 0.47);
    assert_eq!(
        at600.require_integrity().unwrap_err().code,
        RefusalCode::CapsuleIntegrity
    );
    assert_eq!(
        at600.require_scalar_reduction().unwrap_err().code,
        RefusalCode::ScalarReductionUnadmitted
    );
}

#[test]
fn thermal_ratio_and_entire_query_domains_fail_closed() {
    for (feedback, relaxation) in [("5", "0.001"), ("0.001", "1")] {
        let result = ThermalReduction::new(
            DrivingTemperature::Furnace,
            bounds("290", "300"),
            bounds("0", "600"),
            q("0", feedback),
            q("0", relaxation),
            r("0.01"),
            r("0.01"),
            "synthetic bound",
        );
        assert_eq!(result.unwrap_err().code, RefusalCode::NetworkDomain);
    }
    let pop = population(hazard("1/60", "0", "0"));
    for (temperature, time) in [
        (q("289", "295"), q("60", "60")),
        (q("295", "301"), q("60", "60")),
        (q("295", "295"), q("0", "30001")),
        (q("295", "295"), q("-1", "60")),
    ] {
        assert_eq!(
            isothermal_recharge(&pop, temperature, time)
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
    let card = hazard("1/60", "0", "0");
    assert!(card.hazard_per_s(bounds("0.00000001", "0.000005")).is_err());
    let invalid_growth = CapsuleClass::new(
        "a",
        r("1"),
        q("0.000005", "0.000005"),
        "state",
        card.clone(),
        GrowthLaw::Linear {
            duration_s: q("0", "1"),
            valid_temperature_k: bounds("290", "300"),
        },
    );
    assert!(invalid_growth.is_err());
    let duplicate = class(
        "a",
        "1/2",
        "0.000005",
        card.clone(),
        GrowthLaw::Instantaneous,
    );
    assert!(CapsulePopulation::new(vec![duplicate.clone(), duplicate], thermal()).is_err());
    assert!(
        CapsulePopulation::new(
            vec![class(
                "a",
                "1/2",
                "0.000005",
                card,
                GrowthLaw::Instantaneous
            )],
            thermal()
        )
        .is_err()
    );
}

#[test]
fn tiny_positive_rate_retains_finite_growth_and_full_uncertainty() {
    let pop = CapsulePopulation::new(
        vec![class(
            "a",
            "1",
            "0.000005",
            hazard("1/100000000000000000000", "0", "0"),
            GrowthLaw::Linear {
                duration_s: q("30", "30"),
                valid_temperature_k: bounds("290", "300"),
            },
        )],
        thermal(),
    )
    .unwrap();
    let value = fraction(&pop, "1");
    assert!(value.lo() > 0.0);
    // Leading term λt²/(2τ), with a relative correction below 1e-20.
    assert!((midpoint(value) / (1e-20 / 60.0) - 1.0).abs() < 1e-12);
}

#[test]
fn class_permutation_cannot_change_checked_weight_accumulation() {
    // Pairwise complementary shares fit i128, but interleaving the two large
    // coprime denominators would overflow before cancellation. Sort first.
    let p = 18_446_744_073_709_551_557_i128;
    let q = 18_446_744_073_709_551_533_i128;
    let weights = [
        format!("1/{}", 2 * p),
        format!("{}/{}", p - 1, 2 * p),
        format!("1/{}", 2 * q),
        format!("{}/{}", q - 1, 2 * q),
    ];
    let classes: Vec<_> = weights
        .iter()
        .enumerate()
        .map(|(i, weight)| {
            class(
                &format!("class-{i}"),
                weight,
                "0.000005",
                hazard("1/60", "0", "0"),
                GrowthLaw::Instantaneous,
            )
        })
        .collect();
    let original = CapsulePopulation::new(classes.clone(), thermal()).unwrap();
    let interleaved = CapsulePopulation::new(
        vec![
            classes[2].clone(),
            classes[0].clone(),
            classes[3].clone(),
            classes[1].clone(),
        ],
        thermal(),
    )
    .unwrap();
    assert_eq!(original, interleaved);
}

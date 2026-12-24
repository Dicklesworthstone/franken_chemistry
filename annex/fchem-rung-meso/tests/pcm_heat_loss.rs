//! A foam that loses its heat of crystallization to the room stays below its melting onset, although all of that heat at
//! once would melt it again. The model must answer for it, and must refuse when the loss is too small.
#![forbid(unsafe_code)]
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::pcm_coupled::{
    CommonTemperatureBody, CoupledBathStage, CoupledClass, CoupledControls, CoupledPopulation,
    ExponentialGrowthClock, ExponentialTemperatureHazard, FiniteBath, FiniteBathStage,
    coupled_recharge, coupled_recharge_finite_bath,
};
use fchem_rung_meso::pcm_population::{CapsuleClass, GrowthLaw, HazardCard};

/// 100 g of foam at 1.5 J/(g K), with 10 g of core that gives off 200 J/g. At once, this heats the foam by 13.3 K.
const CAPACITY: f64 = 150.0;
const ENERGY: f64 = 2000.0;

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(value: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(value, value), "made up").unwrap()
}
fn linear(seconds: &str) -> GrowthLaw {
    GrowthLaw::Linear {
        duration_s: q(seconds),
        valid_temperature_k: bounds("280", "320"),
    }
}
/// The foam. Its domain ends at `end`, 1 K below the melting onset. `rate` is per second at 295 K and falls by e per kelvin.
fn foam(end: &str, rate: &str, growth: GrowthLaw, clock: Option<&str>) -> CoupledPopulation {
    let card = HazardCard::new(
        r("0.000005"),
        q(rate),
        q("0"),
        q("0"),
        bounds("280", "320"),
        bounds("0.000001", "0.00001"),
    )
    .unwrap();
    let class = CapsuleClass::new("core", r("1"), q("0.000005"), "intact", card, growth).unwrap();
    let law = ExponentialTemperatureHazard::new(q("295"), q("1"), bounds("280", "320"), "made up")
        .unwrap();
    let mut class = CoupledClass::new(class, law).unwrap();
    if let Some(scale) = clock {
        let clock = ExponentialGrowthClock {
            reference_temperature_k: q("295"),
            temperature_scale_k: q(scale),
            assumption: "made up".into(),
        };
        class = class.with_growth_clock(clock).unwrap();
    }
    let onset = r(end).checked_add(Rational::ONE).unwrap().to_string();
    let body = CommonTemperatureBody::new(
        q("150"),
        q("295"),
        bounds("285", end),
        q(&onset),
        q("0.001"),
        r("0.01"),
        "one temperature",
    )
    .unwrap();
    CoupledPopulation::new(vec![class], q("2000"), "one kind of capsule", body).unwrap()
}
fn plain(end: &str) -> CoupledPopulation {
    foam(end, "1/600", GrowthLaw::Instantaneous, None)
}
fn room(label: &str, seconds: &str, kelvin: &str, conductance: &str) -> CoupledBathStage {
    CoupledBathStage::new(label, q(seconds), q(kelvin), q(conductance)).unwrap()
}
fn controls(step: f64, tolerance: f64) -> CoupledControls {
    CoupledControls {
        maximum_step_s: step,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: tolerance,
        fraction_tolerance: tolerance.min(1.0),
        energy_tolerance_j: 1e-6,
        maximum_work: 20_000_000,
    }
}
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected}"
    );
}

/// The equations again, written here, with fourth-order steps of half a second. Gives the temperatures of the foam and its
/// surroundings, the crystallized share, and the highest temperature of the foam.
fn separately(rate: f64, stages: &[(f64, f64)], receiver: Option<f64>) -> [f64; 4] {
    let mut state = [295.0, 295.0, 0.0_f64];
    let mut highest = 295.0_f64;
    for &(seconds, conductance) in stages {
        let slope = |[foam, around, depth]: [f64; 3]| {
            let hazard = rate * (295.0 - foam).exp();
            let flow = conductance * (around - foam);
            let power = ENERGY * hazard * (-depth).exp();
            let warming = receiver.map_or(0.0, |capacity| -flow / capacity);
            [(flow + power) / CAPACITY, warming, hazard]
        };
        let after = |state: [f64; 3], slope: [f64; 3], h: f64| -> [f64; 3] {
            std::array::from_fn(|i| state[i] + h * slope[i])
        };
        for _ in 0..(seconds * 2.0) as usize {
            let a = slope(state);
            let b = slope(after(state, a, 0.25));
            let c = slope(after(state, b, 0.25));
            let d = slope(after(state, c, 0.5));
            state = std::array::from_fn(|i| {
                state[i] + 0.5 / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i])
            });
            highest = highest.max(state[0]);
        }
    }
    [state[0], state[1], 1.0 - (-state[2]).exp(), highest]
}

#[test]
fn an_ordinary_foam_gets_an_answer_that_a_separate_integration_confirms() {
    let hour = [room("night", "3600", "295", "0.2")];
    let run = coupled_recharge(&plain("299"), &hour, controls(10.0, 1e-7)).unwrap();
    let end = run.final_trace();
    let [foam, _, share, highest] = separately(1.0 / 600.0, &[(3600.0, 0.2)], None);
    near(end.temperature_k, foam, 1e-5);
    near(end.crystallized_energy_fraction, share, 1e-6);
    // Without its own heat it would be 99.75%.
    near(share, 0.697966, 1e-6);
    near(highest, 296.8713, 1e-4);
    // A domain wide enough for all of the heat at once gives the same answer.
    let wide = coupled_recharge(&plain("320"), &hour, controls(10.0, 1e-7)).unwrap();
    near(end.temperature_k, wide.final_trace().temperature_k, 1e-7);
}

#[test]
fn the_heat_loss_at_the_end_of_the_domain_decides() {
    // There the capsules can still release 2000 J / 600 s * exp(-4) = 0.0611 W. The loss is 4 K times the conductance.
    let ask = |conductance| {
        let hour = [room("night", "3600", "295", conductance)];
        coupled_recharge(&plain("299"), &hour, controls(10.0, 1e-7))
    };
    let run = ask("0.0153").unwrap();
    let [foam, _, share, highest] = separately(1.0 / 600.0, &[(3600.0, 0.0153)], None);
    near(run.final_trace().temperature_k, foam, 1e-5);
    near(run.final_trace().crystallized_energy_fraction, share, 1e-6);
    assert!((298.5..299.0).contains(&highest), "{highest}");
    let refused = ask("0.0152").unwrap_err();
    assert_eq!(refused.code, RefusalCode::NetworkDomain);
    for part in [
        "299.0000 K",
        "308.3333 K",
        "take up 0.0608 W",
        "up to 0.0611 W",
    ] {
        assert!(refused.reason.contains(part), "{}", refused.reason);
    }
    // Nothing is lost to a room as warm as the end of the domain, or without contact.
    for (kelvin, conductance) in [("299", "5"), ("295", "0")] {
        let stage = [room("night", "3600", kelvin, conductance)];
        let refused = coupled_recharge(&plain("299"), &stage, controls(10.0, 1e-7)).unwrap_err();
        let said = refused.reason;
        assert!(said.contains("take up 0.0000 W"), "{said}");
    }
}

#[test]
fn what_has_solidified_releases_nothing_more() {
    // Refused at the start, as shown above, but not after an hour that solidified 70%.
    let stages = [
        room("contact", "3600", "295", "0.2"),
        room("covered", "600", "295", "0.0152"),
    ];
    let run = coupled_recharge(&plain("299"), &stages, controls(10.0, 1e-7)).unwrap();
    let [foam, _, share, _] = separately(1.0 / 600.0, &[(3600.0, 0.2), (600.0, 0.0152)], None);
    near(run.final_trace().temperature_k, foam, 1e-5);
    near(run.final_trace().crystallized_energy_fraction, share, 1e-6);
}

#[test]
fn a_step_that_would_end_outside_is_taken_in_halves() {
    // The tolerances reject nothing here. One step of 600 s would end above 299 K, where the foam never gets.
    let model = foam("299", "1/100", GrowthLaw::Instantaneous, None);
    let stage = [room("night", "600", "295", "0.1")];
    let run = coupled_recharge(&model, &stage, controls(600.0, 5.0)).unwrap();
    let end = run.final_trace();
    let steps = (
        end.diagnostics.attempted_steps,
        end.diagnostics.accepted_substeps,
    );
    assert_eq!(steps, (3, 4));
    let [foam, _, share, highest] = separately(1.0 / 100.0, &[(600.0, 0.1)], None);
    assert!(highest < 299.0 && end.temperature_k < 299.0);
    near(end.temperature_k, foam, 0.1);
    near(end.crystallized_energy_fraction, share, 0.02);
}

#[test]
fn with_finite_growth_every_unfinished_capsule_counts() {
    let numeric = controls(10.0, 1e-4);
    // All capsules growing release 2000 J in the growth time: 0.56 W for 3600 s and 1.11 W for 1800 s. The loss is 0.8 W.
    // With a clock that slows by e over the 4 K, 1800 s give 0.41 W.
    let stage = [room("night", "600", "295", "0.2")];
    for (seconds, clock, answered) in [
        ("3600", None, true),
        ("1800", None, false),
        ("1800", Some("4"), true),
    ] {
        let ask = |end| {
            let model = foam(end, "1/600", linear(seconds), clock);
            coupled_recharge(&model, &stage, numeric)
        };
        let run = ask("299");
        assert_eq!(run.is_ok(), answered, "{seconds} s, {clock:?}");
        match run {
            Ok(run) => {
                let share = run.final_trace().crystallized_energy_fraction;
                let wide = ask("320").unwrap();
                near(share, wide.final_trace().crystallized_energy_fraction, 1e-3);
            }
            Err(refused) => {
                let said = refused.reason;
                assert!(said.contains("up to 1.1111 W"), "{said}");
            }
        }
    }
    // After ten minutes nearly every capsule has nucleated and hardly any has finished. They still release their heat.
    let fast = foam("299", "1/60", linear("3600"), None);
    let contact = room("contact", "600", "295", "1");
    let covered = room("covered", "600", "295", "0.1");
    assert!(coupled_recharge(&fast, std::slice::from_ref(&contact), numeric).is_ok());
    let refused = coupled_recharge(&fast, &[contact, covered], numeric).unwrap_err();
    let said = refused.reason;
    assert!(said.contains("take up 0.4000 W"), "{said}");
}

#[test]
fn a_receiver_that_warms_up_takes_less_heat() {
    let ask = |capacity: &str, conductance: &str| {
        let domain = bounds("285", "299");
        let around = FiniteBath::new(q(capacity), q("295"), domain, "made up").unwrap();
        let stage = [FiniteBathStage::new("contact", q("3600"), q(conductance)).unwrap()];
        coupled_recharge_finite_bath(&plain("299"), &around, &stage, controls(10.0, 1e-7))
    };
    for (capacity, joules_per_kelvin) in [("2000", 2000.0), ("500", 500.0)] {
        let run = ask(capacity, "0.2").unwrap();
        let end = run.final_trace();
        let [foam, around, share, _] =
            separately(1.0 / 600.0, &[(3600.0, 0.2)], Some(joules_per_kelvin));
        near(end.specimen.temperature_k, foam, 1e-5);
        near(end.bath_temperature_k, around, 1e-5);
        near(end.specimen.crystallized_energy_fraction, share, 1e-6);
    }
    // With all of the heat in both, 500 J/K reach 298.08 K. Then only 0.05 W/K times 0.92 K are certain, not times 4 K.
    let refused = ask("500", "0.05").unwrap_err();
    let said = refused.reason;
    assert!(said.contains("take up 0.0462 W"), "{said}");
    // With 100 J/K both could reach 303 K, which is warmer than the end of the domain.
    let refused = ask("100", "0.05").unwrap_err();
    let said = refused.reason;
    assert!(
        said.contains("the surroundings themselves can get as warm as 303"),
        "{said}"
    );
    // Without contact they take up nothing, however warm they could get.
    let refused = ask("100", "0").unwrap_err();
    let said = refused.reason;
    assert!(said.contains("surroundings take up 0.0000 W"), "{said}");
}

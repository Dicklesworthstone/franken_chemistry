//! Closed-form and enclosure checks for the conditional sensible-contact model.

use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_meso::contact::{ThermalBody, ideal_contact};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn material(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(range(lo, hi), source).unwrap()
}

fn point(value: &str) -> QuantityInput {
    QuantityInput::command(q(value))
}

fn body(effusivity: &str) -> ThermalBody {
    // Construct exact synthetic effusivities using k = rho = 1 and cp = e².
    // These are numerical fixtures, not measurements of a physical material.
    let cp = q(effusivity).checked_mul(q(effusivity)).unwrap();
    ThermalBody::new(
        material("1", "1", "synthetic conductivity"),
        material("1", "1", "synthetic density"),
        QuantityInput::illustrative(RationalInterval::point(cp), "synthetic sensible heat")
            .unwrap(),
        range("250", "400"),
    )
    .unwrap()
}

#[test]
fn sensible_properties_keep_sources_and_exact_diffusivity() {
    let k = material("0.035", "0.035", "declared foam conductivity");
    let rho = material("50", "50", "declared foam density");
    let cp = material("1500", "1500", "declared sensible specific heat");
    let foam = ThermalBody::new(k.clone(), rho.clone(), cp.clone(), range("280", "320")).unwrap();
    assert_eq!(foam.k_w_m_k(), &k);
    assert_eq!(foam.rho_kg_m3(), &rho);
    assert_eq!(foam.cp_j_kg_k(), &cp);
    assert_eq!(foam.cp_j_kg_k().kind(), InputKind::Illustrative);
    assert_eq!(foam.valid_temperature_k(), range("280", "320"));
    assert_eq!(
        foam.diffusivity_m2_s(),
        RationalInterval::point(q("7/15000000"))
    );
    assert!(foam.effusivity().contains(2625.0_f64.sqrt()));

    let temperature = material("295", "296", "declared foam initial temperature");
    let time = material("1", "2", "declared contact-time support");
    let result = ideal_contact(
        &body("1500"),
        &foam,
        point("307.15"),
        temperature.clone(),
        time.clone(),
    )
    .unwrap();
    assert_eq!(result.body2(), &foam);
    assert_eq!(result.temperature2_k(), &temperature);
    assert_eq!(result.time_s(), &time);
    assert!(!result.admitted());
}

#[test]
fn plan_contact_sensitivities_and_appendix_heat_fluxes_match_closed_form_oracles() {
    // §16.2 sensitivity cases: 34 °C skin analogue, 22 °C receiving body.
    // Values below were recomputed independently with 60-digit decimal algebra.
    for (effusivity, kelvin) in [
        ("51.2", 306.753_919_546_157_8),
        ("170", 305.928_443_113_772_46),
        ("380", 304.724_468_085_106_4),
    ] {
        let result = ideal_contact(
            &body("1500"),
            &body(effusivity),
            point("307.15"),
            point("295.15"),
            point("1"),
        )
        .unwrap();
        assert!(result.contact_temperature_k().contains(kelvin));
        assert!(result.contact_temperature_k().width() < 1e-9);
    }
    // E.11: e2 = 1000, ΔT = 10 K, t = 1 s. Rounded plan values are
    // 512.9 and 1612.0 W/m²; use the unrounded independent decimal results.
    for (effusivity, flux) in [
        ("100", 512.899_621_407_051_2),
        ("400", 1_611.970_238_707_875),
    ] {
        let result = ideal_contact(
            &body(effusivity),
            &body("1000"),
            point("310"),
            point("300"),
            point("1"),
        )
        .unwrap();
        assert!(result.heat_flux_into_body2_w_m2().contains(flux));
        assert!(
            result
                .cumulative_heat_into_body2_j_m2()
                .contains(2.0 * flux)
        );
    }
}

#[test]
fn flux_falls_and_absorbed_heat_and_diffusion_lengths_grow_as_square_root_of_time() {
    let first = body("100");
    let second = body("1000");
    let evaluate = |time| ideal_contact(&first, &second, point("310"), point("300"), time).unwrap();
    let at_one = evaluate(point("1"));
    let at_four = evaluate(point("4"));
    assert_eq!(
        at_one.contact_temperature_k(),
        at_four.contact_temperature_k()
    );
    assert!(
        (at_four.heat_flux_into_body2_w_m2().midpoint()
            / at_one.heat_flux_into_body2_w_m2().midpoint()
            - 0.5)
            .abs()
            < 1e-12
    );
    assert!(
        (at_four.cumulative_heat_into_body2_j_m2().midpoint()
            / at_one.cumulative_heat_into_body2_j_m2().midpoint()
            - 2.0)
            .abs()
            < 1e-12
    );
    assert!(at_one.penetration_body1_m().contains(0.01));
    assert!(at_four.penetration_body1_m().contains(0.02));
    assert!(at_one.penetration_body2_m().contains(0.001));
    assert!(at_four.penetration_body2_m().contains(0.002));
    let q4 = at_four.heat_flux_into_body2_w_m2().midpoint();
    assert!((at_four.cumulative_heat_into_body2_j_m2().midpoint() - 8.0 * q4).abs() < 1e-9);

    let ranged = evaluate(material("1", "4", "time query support"));
    let flux = 512.899_621_407_051_2;
    assert!(ranged.heat_flux_into_body2_w_m2().contains(flux / 2.0));
    assert!(ranged.heat_flux_into_body2_w_m2().contains(flux));
    assert!(
        ranged
            .cumulative_heat_into_body2_j_m2()
            .contains(2.0 * flux)
    );
    assert!(
        ranged
            .cumulative_heat_into_body2_j_m2()
            .contains(4.0 * flux)
    );
    // Multiplying the ranged q by the ranged t would inflate the upper end
    // to 8q(1); the analytic integral keeps the correct 4q(1) upper endpoint.
    assert!(ranged.cumulative_heat_into_body2_j_m2().hi() < 4.001 * flux);
}

#[test]
fn body_exchange_preserves_temperature_and_reverses_heat_and_equilibrium_is_exact() {
    let a = body("100");
    let b = body("1000");
    let forward = ideal_contact(&a, &b, point("310"), point("300"), point("3")).unwrap();
    let reverse = ideal_contact(&b, &a, point("300"), point("310"), point("3")).unwrap();
    assert_eq!(
        forward.contact_temperature_k(),
        reverse.contact_temperature_k()
    );
    assert_eq!(
        forward.heat_flux_into_body2_w_m2(),
        -reverse.heat_flux_into_body2_w_m2()
    );
    assert_eq!(
        forward.cumulative_heat_into_body2_j_m2(),
        -reverse.cumulative_heat_into_body2_j_m2()
    );
    assert_eq!(forward.penetration_body1_m(), reverse.penetration_body2_m());
    assert!(reverse.heat_flux_into_body2_w_m2().hi() < 0.0);

    let identical = ideal_contact(&a, &a, point("310"), point("290"), point("1")).unwrap();
    assert!(identical.contact_temperature_k().contains(300.0));
    let equilibrium = ideal_contact(
        &a,
        &b,
        point("300"),
        point("300"),
        material("1", "1000", "equilibrium time support"),
    )
    .unwrap();
    assert!(equilibrium.contact_temperature_k().contains(300.0));
    assert_eq!(
        equilibrium.heat_flux_into_body2_w_m2(),
        fchem_elements::enclosure::Interval::point(0.0)
    );
    assert_eq!(
        equilibrium.cumulative_heat_into_body2_j_m2(),
        fchem_elements::enclosure::Interval::point(0.0)
    );
}

#[test]
fn independent_uncertain_boxes_contain_all_corners_with_overlapping_temperatures() {
    let body1 = ThermalBody::new(
        material("0.08", "0.12", "body 1 conductivity support"),
        material("800", "1000", "body 1 density support"),
        material("1200", "1800", "body 1 sensible heat support"),
        range("280", "330"),
    )
    .unwrap();
    let body2 = ThermalBody::new(
        material("0.02", "0.06", "body 2 conductivity support"),
        material("40", "80", "body 2 density support"),
        material("900", "1500", "body 2 sensible heat support"),
        range("280", "330"),
    )
    .unwrap();
    let result = ideal_contact(
        &body1,
        &body2,
        material("295", "315", "body 1 initial-temperature support"),
        material("300", "310", "body 2 initial-temperature support"),
        material("1", "9", "time support"),
    )
    .unwrap();
    assert!(result.contact_temperature_k().lo() >= 295.0);
    assert!(result.contact_temperature_k().hi() <= 315.0);
    assert!(result.heat_flux_into_body2_w_m2().lo() < 0.0);
    assert!(result.heat_flux_into_body2_w_m2().hi() > 0.0);
    let mut temperature_min = f64::INFINITY;
    let mut temperature_max = f64::NEG_INFINITY;
    for bits in 0..512 {
        let select = |index, lo, hi| if bits & (1 << index) == 0 { lo } else { hi };
        let k1: f64 = select(0, 0.08, 0.12);
        let rho1: f64 = select(1, 800.0, 1000.0);
        let cp1: f64 = select(2, 1200.0, 1800.0);
        let k2: f64 = select(3, 0.02, 0.06);
        let rho2: f64 = select(4, 40.0, 80.0);
        let cp2: f64 = select(5, 900.0, 1500.0);
        let t1 = select(6, 295.0, 315.0);
        let t2 = select(7, 300.0, 310.0);
        let time: f64 = select(8, 1.0, 9.0);
        let e1 = (k1 * rho1 * cp1).sqrt();
        let e2 = (k2 * rho2 * cp2).sqrt();
        let temperature = (e1 * t1 + e2 * t2) / (e1 + e2);
        temperature_min = temperature_min.min(temperature);
        temperature_max = temperature_max.max(temperature);
        let flux = (t1 - t2) * e1 * e2 / ((e1 + e2) * (core::f64::consts::PI * time).sqrt());
        assert!(
            result.contact_temperature_k().contains(temperature),
            "corner {bits}"
        );
        assert!(
            result.heat_flux_into_body2_w_m2().contains(flux),
            "corner {bits}"
        );
        assert!(
            result
                .cumulative_heat_into_body2_j_m2()
                .contains(2.0 * flux * time),
            "corner {bits}"
        );
        assert!(
            result
                .penetration_body1_m()
                .contains((k1 * time / (rho1 * cp1)).sqrt()),
            "corner {bits}"
        );
        assert!(
            result
                .penetration_body2_m()
                .contains((k2 * time / (rho2 * cp2)).sqrt()),
            "corner {bits}"
        );
    }
    assert!((result.contact_temperature_k().lo() - temperature_min).abs() < 1e-9);
    assert!((result.contact_temperature_k().hi() - temperature_max).abs() < 1e-9);
}

#[test]
fn invalid_properties_times_and_incomplete_temperature_validity_refuse() {
    for invalid in ["0", "-1"] {
        for index in 0..3 {
            let mut properties = [
                material("1", "1", "declared conductivity"),
                material("1", "1", "declared density"),
                material("1", "1", "declared specific heat"),
            ];
            properties[index] = material(invalid, invalid, "invalid material property");
            let [k, rho, cp] = properties;
            assert!(ThermalBody::new(k, rho, cp, range("250", "350")).is_err());
        }
    }
    assert!(
        ThermalBody::new(
            point("1"),
            material("1", "1", "density"),
            material("1", "1", "specific heat"),
            range("250", "350"),
        )
        .is_err()
    );
    assert!(
        ThermalBody::new(
            material("1", "1", "conductivity"),
            material("1", "1", "density"),
            material("1", "1", "specific heat"),
            range("0", "350"),
        )
        .is_err()
    );
    let full = body("100");
    for time in [
        point("0"),
        point("-1"),
        material("0", "1", "time including zero"),
    ] {
        assert!(ideal_contact(&full, &full, point("310"), point("300"), time).is_err());
    }
    assert!(ideal_contact(&full, &full, point("0"), point("300"), point("1")).is_err());
    let restricted = ThermalBody::new(
        material("1", "1", "conductivity"),
        material("1", "1", "density"),
        material("10000", "10000", "specific heat"),
        range("295", "305"),
    )
    .unwrap();
    // Even a resulting interface temperature inside this restricted band is
    // insufficient: the body's declared properties must cover the whole hull.
    assert!(ideal_contact(&restricted, &full, point("300"), point("310"), point("1")).is_err());
    assert!(ideal_contact(&full, &restricted, point("310"), point("300"), point("1")).is_err());
    assert!(
        ideal_contact(
            &full,
            &full,
            material("300", "401", "temperature crossing the property support"),
            point("300"),
            point("1"),
        )
        .is_err()
    );
}

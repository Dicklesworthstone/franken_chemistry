use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_network::plateau::MeasuredTg;
use fchem_rung_network::{DiBenedettoModel, DiBenedettoValidity, TgParameter};

fn q(text: &str) -> R {
    text.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn quantity(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::measured(bounds(lo, hi), source).unwrap()
}
fn endpoint(lo: &str, hi: &str, source: &str) -> TgParameter {
    TgParameter::new(
        "synthetic thermoset phase",
        "DSC midpoint",
        quantity(lo, hi, source),
    )
    .unwrap()
}
fn validity(lo: &str, hi: &str) -> DiBenedettoValidity {
    DiBenedettoValidity::single_phase_thermoset_cure(
        bounds(lo, hi),
        "declared source applicability",
    )
    .unwrap()
}
fn model(t0: (&str, &str), tf: (&str, &str), lambda: (&str, &str)) -> DiBenedettoModel {
    DiBenedettoModel::new(
        endpoint(t0.0, t0.1, "uncured DSC record"),
        endpoint(tf.0, tf.1, "fully cured DSC record"),
        QuantityInput::specified(bounds(lambda.0, lambda.1), "sourced family lambda").unwrap(),
        validity("0", "1"),
    )
    .unwrap()
}

#[test]
fn exact_dibenedetto_endpoints_and_nonlinear_midpoint_match_analytic_values() {
    let curve = model(("250", "250"), ("350", "350"), ("1/2", "1/2"));
    for (p, expected, shift) in [
        ("0", "250", "0"),
        ("1/2", "850/3", "1/3"),
        ("1", "350", "1"),
    ] {
        let prediction = curve.predict(quantity(p, p, "conversion assay")).unwrap();
        assert_eq!(prediction.temperature_k().bounds(), I::point(q(expected)));
        assert_eq!(prediction.normalized_shift(), I::point(q(shift)));
        assert_eq!(prediction.temperature_k().kind(), InputKind::Derived);
    }
}

#[test]
fn lambda_one_reduces_to_linear_interpolation_at_eleven_conversions() {
    let curve = model(("250", "250"), ("350", "350"), ("1", "1"));
    for n in 0..=10 {
        let p = R::new(n, 10).unwrap();
        let prediction = curve
            .predict(QuantityInput::illustrative(I::point(p), "linear control").unwrap())
            .unwrap();
        assert_eq!(
            prediction.temperature_k().bounds(),
            I::point(R::integer(250 + 10 * n))
        );
        assert_eq!(prediction.normalized_shift(), I::point(p));
    }
}

#[test]
fn rational_box_envelope_includes_eighty_one_interior_realizations() {
    let curve = model(("240", "250"), ("340", "360"), ("2/5", "3/5"));
    let prediction = curve
        .predict(quantity("1/4", "3/4", "conversion support"))
        .unwrap();
    assert_eq!(prediction.normalized_shift(), bounds("2/17", "9/14"));
    assert_eq!(
        prediction.temperature_k().bounds(),
        bounds("4280/17", "2245/7")
    );

    // Fixed 3x3x3x3 grid. Evaluate the original normalized equation rather
    // than the implementation's nonnegative weighted-endpoint interpolation.
    for t0 in [240, 245, 250] {
        for tf in [340, 350, 360] {
            for lambda in [q("2/5"), q("1/2"), q("3/5")] {
                for p in [q("1/4"), q("1/2"), q("3/4")] {
                    let denominator = R::ONE
                        .checked_sub(R::ONE.checked_sub(lambda).unwrap().checked_mul(p).unwrap())
                        .unwrap();
                    let change = R::integer(tf - t0)
                        .checked_mul(lambda)
                        .unwrap()
                        .checked_mul(p)
                        .unwrap()
                        .checked_div(denominator)
                        .unwrap();
                    let expected = R::integer(t0).checked_add(change).unwrap();
                    assert!(
                        prediction.temperature_k().bounds().contains(expected),
                        "t0={t0}, tf={tf}, lambda={lambda}, p={p}"
                    );
                }
            }
        }
    }
}

#[test]
fn endpoint_queries_preserve_their_own_uncertainty_without_midpoint_or_extra_width() {
    let curve = model(("240", "250"), ("340", "360"), ("1/100", "1"));
    assert_eq!(
        curve
            .predict(quantity("0", "0", "uncured control"))
            .unwrap()
            .temperature_k()
            .bounds(),
        bounds("240", "250")
    );
    assert_eq!(
        curve
            .predict(quantity("1", "1", "fully cured control"))
            .unwrap()
            .temperature_k()
            .bounds(),
        bounds("340", "360")
    );
}

#[test]
fn overlapping_endpoint_bands_and_constant_tg_do_not_assume_temperature_order() {
    let overlapping = model(("280", "320"), ("290", "310"), ("1", "1"));
    let result = overlapping
        .predict(quantity("1/4", "3/4", "conversion support"))
        .unwrap();
    // The upper endpoint corner decreases with conversion, whereas the lower
    // corner increases. Assuming one temperature ordering would miss the max.
    assert_eq!(result.temperature_k().bounds(), bounds("565/2", "635/2"));
    let constant = model(("300", "300"), ("300", "300"), ("1/4", "1"));
    assert_eq!(
        constant
            .predict(quantity("0", "1", "all conversion"))
            .unwrap()
            .temperature_k()
            .bounds(),
        I::point(q("300"))
    );
}

#[test]
fn a_curing_that_must_lower_the_glass_transition_is_refused() {
    let build = |uncured: (&str, &str), cured: (&str, &str)| {
        DiBenedettoModel::new(
            endpoint(uncured.0, uncured.1, "uncured DSC record"),
            endpoint(cured.0, cured.1, "fully cured DSC record"),
            quantity("1/2", "1/2", "lambda"),
            validity("0", "1"),
        )
    };
    let refused = build(("340", "350"), ("250", "260.5")).unwrap_err();
    assert_eq!(refused.code, RefusalCode::NetworkDomain);
    assert!(refused.reason.contains("at most 260.5 K"), "{refused:?}");
    assert!(refused.reason.contains("at least 340 K"), "{refused:?}");
    assert!(refused.next_actions[0].contains("swapped"), "{refused:?}");
    // 255 K and 150 °C: swapping them would hide the slip.
    let refused = build(("255", "255"), ("150", "150")).unwrap_err();
    assert!(refused.next_actions[0].contains("in °C"), "{refused:?}");
    // The measurements may overlap or touch. Then nobody knows which is higher.
    for cured in [("300", "320"), ("290", "310"), ("280", "310")] {
        assert!(build(("310", "330"), cured).is_ok(), "{cured:?}");
    }
    let close = build(("310.0001", "330"), ("280", "310")).unwrap_err();
    assert!(close.reason.contains("at least 310.0001 K"), "{close:?}");
    assert!(close.reason.contains("at most 310 K"), "{close:?}");
    assert!(build(("310", "330"), ("280", "309.99")).is_err());
}

#[test]
fn a_glass_transition_in_celsius_is_refused_with_its_value_in_kelvin() {
    let build =
        |low: &str, high: &str| TgParameter::new("phase", "DSC", quantity(low, high, "DSC sheet"));
    for (low, kelvin) in [
        ("25", "298.15 K"),
        ("-60", "213.15 K"),
        ("0", "273.15 K"),
        ("99.9999", "373.1499 K"),
    ] {
        let refused = build(low, "120").unwrap_err();
        assert_eq!(refused.code, RefusalCode::NetworkDomain);
        assert!(
            refused.reason.contains(&format!("of {low} K")),
            "{refused:?}"
        );
        assert!(refused.next_actions[0].contains(kelvin), "{refused:?}");
    }
    // There is no temperature of -300 °C to suggest.
    let refused = build("-300", "120").unwrap_err();
    assert_eq!(
        refused.next_actions,
        ["Give the glass transition in kelvin."]
    );
    assert!(build("99.99", "120").is_err());
    // The lower limit itself is accepted.
    for low in ["100", "134"] {
        assert!(build(low, "150").is_ok(), "{low}");
    }
    // A value of 120 K passes the uncured limit but falls below the cured limit.
    let cured = |low: &str| {
        DiBenedettoModel::new(
            endpoint("100", "110", "uncured DSC record"),
            endpoint(low, "140", "fully cured DSC record"),
            quantity("1/2", "1/2", "lambda"),
            validity("0", "1"),
        )
    };
    let refused = cured("120").unwrap_err();
    assert_eq!(refused.code, RefusalCode::NetworkDomain);
    assert!(
        refused.reason.contains("fully cured resin: "),
        "{refused:?}"
    );
    assert!(refused.next_actions[0].contains("120 °C is 393.15 K"));
    assert!(cured("129.99").is_err());
    assert!(cured("130").is_ok());
}

#[test]
fn source_method_scope_and_declared_validity_survive_prediction() {
    let curve = model(("250", "250"), ("350", "350"), ("1/2", "1/2"));
    let conversion = quantity("1/2", "1/2", "independent conversion observation");
    let result = curve.predict(conversion.clone()).unwrap();
    assert_eq!(result.model(), &curve);
    assert_eq!(result.conversion(), &conversion);
    assert_eq!(
        result.model().uncured().temperature_k().source(),
        "uncured DSC record"
    );
    assert_eq!(
        result.model().fully_cured().temperature_k().source(),
        "fully cured DSC record"
    );
    assert_eq!(result.model().lambda().kind(), InputKind::Specification);
    assert_eq!(result.model().lambda().source(), "sourced family lambda");
    assert_eq!(result.model().uncured().method(), "DSC midpoint");
    assert_eq!(
        result.model().uncured().scope(),
        "synthetic thermoset phase"
    );
    assert_eq!(
        result.model().validity().source(),
        "declared source applicability"
    );
}

#[test]
fn predicted_tg_cannot_satisfy_the_measured_plateau_premise_even_at_endpoints() {
    let curve = model(("250", "250"), ("350", "350"), ("1/2", "1/2"));
    for p in ["0", "1/2", "1"] {
        let result = curve.predict(quantity(p, p, "conversion record")).unwrap();
        let refused = MeasuredTg::new(
            "synthetic thermoset phase",
            "DSC midpoint",
            result.temperature_k().clone(),
        )
        .unwrap_err();
        assert_eq!(refused.code, RefusalCode::PlateauPremise);
    }
    // The original measured parameter remains a measurement; the restriction
    // applies to the model prediction, not to its physical source observation.
    assert!(
        MeasuredTg::new(
            "synthetic thermoset phase",
            "DSC midpoint",
            curve.uncured().temperature_k().clone()
        )
        .is_ok()
    );
}

#[test]
fn unlike_tg_methods_and_family_labels_cannot_be_combined() {
    for (scope, method) in [
        ("another phase", "DSC midpoint"),
        ("synthetic thermoset phase", "DMA tan-delta peak"),
    ] {
        let wrong =
            TgParameter::new(scope, method, quantity("350", "350", "incompatible source")).unwrap();
        let result = DiBenedettoModel::new(
            endpoint("250", "250", "source"),
            wrong,
            quantity("1/2", "1/2", "lambda"),
            validity("0", "1"),
        );
        assert_eq!(result.unwrap_err().code, RefusalCode::RungSlotSemantics);
    }
}

#[test]
fn invalid_parameters_commanded_states_and_extrapolation_refuse() {
    for (lo, hi) in [("0", "1/2"), ("-1", "-1/2"), ("1/2", "1.01")] {
        let result = DiBenedettoModel::new(
            endpoint("250", "250", "a"),
            endpoint("350", "350", "b"),
            quantity(lo, hi, "invalid lambda"),
            validity("0", "1"),
        );
        assert_eq!(result.unwrap_err().code, RefusalCode::NetworkDomain);
    }
    assert!(
        TgParameter::new(
            "phase",
            "DSC midpoint",
            quantity("0", "10", "invalid kelvin")
        )
        .is_err()
    );
    assert!(TgParameter::new("phase", "DSC midpoint", QuantityInput::command(q("250"))).is_err());
    assert!(
        DiBenedettoValidity::single_phase_thermoset_cure(bounds("-0.1", "1"), "invalid domain")
            .is_err()
    );
    assert!(
        DiBenedettoValidity::single_phase_thermoset_cure(bounds("0", "1.1"), "invalid domain")
            .is_err()
    );
    assert!(DiBenedettoValidity::single_phase_thermoset_cure(bounds("0", "1"), " ").is_err());
    let curve = DiBenedettoModel::new(
        endpoint("250", "250", "a"),
        endpoint("350", "350", "b"),
        quantity("1/2", "1/2", "lambda"),
        validity("1/5", "4/5"),
    )
    .unwrap();
    assert_eq!(
        curve
            .predict(quantity("1/10", "1/2", "outside domain"))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
    assert_eq!(
        curve
            .predict(quantity("1/2", "9/10", "outside domain"))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
    assert!(
        curve
            .predict(quantity("1/5", "4/5", "closed domain endpoints"))
            .is_ok()
    );
    assert_eq!(
        curve
            .predict(QuantityInput::command(q("1/2")))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

#[test]
fn a_value_in_a_message_keeps_all_its_digits() {
    for (value, text) in [
        ("5/1000000", "0.000005"),
        ("-1/4", "-0.25"),
        ("0", "0"),
        ("1200", "1200"),
        ("1/1000000000000", "0.000000000001"),
        // Endless, or too long to read.
        ("1/3", "1/3"),
        ("1/10000000000000", "1/10000000000000"),
    ] {
        assert_eq!(fchem_rung_network::digits(value.parse().unwrap()), text);
    }
}

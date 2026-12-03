//! Synthetic declaration controls, not records of physical contact measurements.

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::realized::FoamComposition;
use fchem_formulation::recipe::FormulationId;
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_meso::contact::ThermalBody;
use fchem_rung_meso::foam::{BoundFoamThermal, BulkFoamThermalCard, ObservedContactWindow};

fn q(text: &str) -> R {
    text.parse().unwrap()
}
fn interval(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn declared(lo: &str, hi: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(interval(lo, hi), source).unwrap()
}
fn point(value: &str) -> QuantityInput {
    QuantityInput::command(q(value))
}
fn identity(value: u8) -> FormulationId {
    FormulationId::from_bytes([value; 32]).unwrap()
}
fn composition() -> FoamComposition {
    FoamComposition::new(
        identity(1),
        q("100"),
        q("20"),
        interval("5", "15"),
        interval("0.6", "0.9"),
    )
    .unwrap()
}
fn foam_body() -> ThermalBody {
    ThermalBody::new(
        declared("0.03", "0.04", "synthetic effective bulk conductivity"),
        declared("45", "50", "synthetic effective bulk density"),
        declared("1200", "1400", "synthetic sensible heat only"),
        interval("280", "330"),
    )
    .unwrap()
}
fn counterface() -> ThermalBody {
    ThermalBody::new(
        declared("0.5", "0.5", "synthetic counterface conductivity"),
        declared("1000", "1000", "synthetic counterface density"),
        declared("4000", "4000", "synthetic counterface sensible heat"),
        interval("280", "330"),
    )
    .unwrap()
}
fn card(body: ThermalBody) -> BulkFoamThermalCard {
    BulkFoamThermalCard::new(identity(1), q("10"), q("0.8"), "foam/state-A", body).unwrap()
}
fn bound() -> BoundFoamThermal {
    BoundFoamThermal::from_foam(&composition(), card(foam_body())).unwrap()
}
fn measured_window(foam: &BoundFoamThermal, other: &ThermalBody) -> ObservedContactWindow {
    // This intentionally exercises a caller's Measurement declaration. The
    // source explicitly identifies synthetic test data, not an observed study.
    ObservedContactWindow::new(
        foam,
        "counterface/state-A",
        other,
        QuantityInput::measured(interval("10", "100"), "synthetic test-only transient scope")
            .unwrap(),
        interval("290", "300"),
        interval("305", "315"),
    )
    .unwrap()
}

#[test]
fn binds_the_selected_composition_and_preserves_bulk_property_sources() {
    let composition = composition();
    let card = card(foam_body());
    let thermal = BoundFoamThermal::from_foam(&composition, card.clone()).unwrap();
    assert_eq!(thermal.composition(), &composition);
    assert_eq!(thermal.card(), &card);
    assert_eq!(thermal.realization().final_mass_g, q("90"));
    assert_eq!(thermal.realization().core_mass_g, q("16"));
    assert_eq!(thermal.realization().shell_mass_g, q("4"));
    assert_eq!(thermal.realization().matrix_mass_g, q("70"));
    assert_eq!(
        thermal.implied_bulk_volume_m3(),
        interval("9/5000", "1/500")
    );
    assert_eq!(
        thermal.card().thermal_body().rho_kg_m3().bounds(),
        interval("45", "50")
    );
    assert_eq!(
        thermal.card().thermal_body().k_w_m_k().source(),
        "synthetic effective bulk conductivity"
    );
    assert_eq!(
        thermal.card().thermal_body().cp_j_kg_k().source(),
        "synthetic sensible heat only"
    );
    assert_eq!(
        thermal.card().thermal_body().cp_j_kg_k().kind(),
        InputKind::Illustrative
    );
}

#[test]
fn stale_identity_and_out_of_support_composition_refuse() {
    let stale =
        BulkFoamThermalCard::new(identity(2), q("10"), q("0.8"), "foam/state-A", foam_body())
            .unwrap();
    let error = BoundFoamThermal::from_foam(&composition(), stale).unwrap_err();
    assert!(error.reason.contains("formulation identity"));
    for (loss, share) in [
        (q("4"), q("0.8")),
        (q("16"), q("0.8")),
        (q("10"), q("0.95")),
    ] {
        let outside =
            BulkFoamThermalCard::new(identity(1), loss, share, "foam/state-A", foam_body())
                .unwrap();
        assert!(BoundFoamThermal::from_foam(&composition(), outside).is_err());
    }
    assert!(
        BulkFoamThermalCard::new(identity(1), q("-1"), q("0.8"), "foam/state-A", foam_body())
            .is_err()
    );
    assert!(
        BulkFoamThermalCard::new(identity(1), q("10"), q("1.1"), "foam/state-A", foam_body())
            .is_err()
    );
    assert!(BulkFoamThermalCard::new(identity(1), q("10"), q("0.8"), " ", foam_body()).is_err());
}

#[test]
fn ideal_diagnostic_is_available_while_missing_and_early_windows_refuse() {
    let foam = bound();
    let other = counterface();
    let diagnostic = foam
        .ideal_contact_diagnostic(
            "counterface/state-A",
            &other,
            point("295"),
            point("310"),
            point("1"),
        )
        .unwrap();
    assert_eq!(diagnostic.model_status(), "Estimated");
    assert!(!diagnostic.admitted());
    assert!(diagnostic.observed_window().is_none());
    assert!(!diagnostic.cumulative_history_in_observed_window());
    assert_eq!(diagnostic.foam(), &foam);
    assert_eq!(diagnostic.contact().body1(), &other);
    assert_eq!(diagnostic.contact().body2(), foam.card().thermal_body());
    assert!(diagnostic.contact().heat_flux_into_body2_w_m2().lo() > 0.0);

    let window = measured_window(&foam, &other);
    for observed in [None, Some(&window)] {
        let error = foam
            .contact_in_observed_window(
                "counterface/state-A",
                &other,
                point("295"),
                point("310"),
                point("1"),
                observed,
            )
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::ScaleSeparation);
    }
    let result = foam
        .contact_in_observed_window(
            "counterface/state-A",
            &other,
            point("295"),
            point("310"),
            declared("10", "100", "requested supported time band"),
            Some(&window),
        )
        .unwrap();
    assert_eq!(result.observed_window(), Some(&window));
    assert_eq!(
        result.observed_window().unwrap().measured_time_s().source(),
        "synthetic test-only transient scope"
    );
    assert_eq!(result.model_status(), "Estimated");
    assert!(!result.admitted());
    assert!(!result.contact().admitted());
    assert!(!result.cumulative_history_in_observed_window());
}

#[test]
fn cumulative_contact_heat_needs_an_observed_history_starting_at_zero() {
    let foam = bound();
    let other = counterface();
    let late = measured_window(&foam, &other);
    let full = ObservedContactWindow::new(
        &foam,
        "counterface/state-A",
        &other,
        QuantityInput::measured(interval("0", "100"), "synthetic whole-history scope").unwrap(),
        interval("290", "300"),
        interval("305", "315"),
    )
    .unwrap();
    let evaluate = |window| {
        foam.contact_in_observed_window(
            "counterface/state-A",
            &other,
            point("295"),
            point("310"),
            point("20"),
            Some(window),
        )
        .unwrap()
    };
    let late_result = evaluate(&late);
    let full_result = evaluate(&full);
    assert!(!late_result.cumulative_history_in_observed_window());
    assert!(full_result.cumulative_history_in_observed_window());
    assert_eq!(late_result.contact(), full_result.contact());
    assert!(!full_result.admitted());
    // An observation may include zero, while the singular flux query may not.
    let at_zero = foam
        .contact_in_observed_window(
            "counterface/state-A",
            &other,
            point("295"),
            point("310"),
            point("0"),
            Some(&full),
        )
        .unwrap_err();
    assert_eq!(at_zero.code, RefusalCode::ScaleSeparation);
}

#[test]
fn observation_requires_measured_source_and_whole_time_temperature_and_label_support() {
    let foam = bound();
    let other = counterface();
    for source in [
        declared("10", "100", "illustrative window only"),
        QuantityInput::specified(interval("10", "100"), "specified window only").unwrap(),
        QuantityInput::derived(interval("10", "100"), "modeled window only").unwrap(),
        point("20"),
    ] {
        let error = ObservedContactWindow::new(
            &foam,
            "counterface/state-A",
            &other,
            source,
            interval("290", "300"),
            interval("305", "315"),
        )
        .unwrap_err();
        assert_eq!(error.code, RefusalCode::ScaleSeparation);
    }
    let window = measured_window(&foam, &other);
    for (label, foam_t, counterface_t, time) in [
        (
            "counterface/state-B",
            point("295"),
            point("310"),
            point("20"),
        ),
        (
            "counterface/state-A",
            point("301"),
            point("310"),
            point("20"),
        ),
        (
            "counterface/state-A",
            point("295"),
            point("316"),
            point("20"),
        ),
        (
            "counterface/state-A",
            point("295"),
            point("310"),
            declared("9", "11", "partly unsupported query"),
        ),
        (
            "counterface/state-A",
            point("295"),
            point("310"),
            declared("99", "101", "partly unsupported query"),
        ),
    ] {
        let error = foam
            .contact_in_observed_window(label, &other, foam_t, counterface_t, time, Some(&window))
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::ScaleSeparation);
    }
}

#[test]
fn same_labels_cannot_reuse_a_window_after_card_or_counterface_changes() {
    let original = bound();
    let other = counterface();
    let window = measured_window(&original, &other);
    let changed_body = ThermalBody::new(
        declared("0.04", "0.05", "revised bulk conductivity"),
        original.card().thermal_body().rho_kg_m3().clone(),
        original.card().thermal_body().cp_j_kg_k().clone(),
        interval("280", "330"),
    )
    .unwrap();
    let revised = BoundFoamThermal::from_foam(&composition(), card(changed_body)).unwrap();
    let selected = BoundFoamThermal::from_foam(
        &composition(),
        BulkFoamThermalCard::new(identity(1), q("11"), q("0.8"), "foam/state-A", foam_body())
            .unwrap(),
    )
    .unwrap();
    for foam in [revised, selected] {
        assert_eq!(
            foam.card().specimen_state(),
            original.card().specimen_state()
        );
        let error = foam
            .contact_in_observed_window(
                "counterface/state-A",
                &other,
                point("295"),
                point("310"),
                point("20"),
                Some(&window),
            )
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::ScaleSeparation);
    }
    let changed_other = ThermalBody::new(
        declared("0.5", "0.5", "different counterface property record"),
        other.rho_kg_m3().clone(),
        other.cp_j_kg_k().clone(),
        other.valid_temperature_k(),
    )
    .unwrap();
    let error = original
        .contact_in_observed_window(
            "counterface/state-A",
            &changed_other,
            point("295"),
            point("310"),
            point("20"),
            Some(&window),
        )
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::ScaleSeparation);
}

#[test]
fn same_card_cannot_reuse_a_window_after_batch_or_composition_support_changes() {
    let original = bound();
    let other = counterface();
    let window = measured_window(&original, &other);
    assert_eq!(window.bound_foam(), &original);
    assert_eq!(window.foam_card(), original.card());

    // The commanded recipe identity and thermal card are unchanged, but the
    // batch doubles while the selected escaped mass stays at 10 g. The final
    // capsule fraction therefore changes from 20/90 to 40/190.
    let scaled_composition = FoamComposition::new(
        identity(1),
        q("200"),
        q("40"),
        interval("5", "15"),
        interval("0.6", "0.9"),
    )
    .unwrap();
    let scaled = BoundFoamThermal::from_foam(&scaled_composition, original.card().clone()).unwrap();
    assert_eq!(original.realization().capsule_fraction, q("2/9"));
    assert_eq!(scaled.realization().capsule_fraction, q("4/19"));

    // Even if the selected article is identical, a new original joint support
    // must not silently inherit the old window's complete binding.
    let changed_support = FoamComposition::new(
        identity(1),
        q("100"),
        q("20"),
        interval("8", "12"),
        interval("0.7", "0.85"),
    )
    .unwrap();
    let narrowed = BoundFoamThermal::from_foam(&changed_support, original.card().clone()).unwrap();
    assert_eq!(narrowed.realization(), original.realization());

    for revised in [scaled, narrowed] {
        assert_eq!(revised.card(), original.card());
        let error = revised
            .contact_in_observed_window(
                "counterface/state-A",
                &other,
                point("295"),
                point("310"),
                point("20"),
                Some(&window),
            )
            .unwrap_err();
        assert_eq!(error.code, RefusalCode::ScaleSeparation);
        assert!(error.reason.contains("bound foam composition"));
    }
}

#[test]
fn a_changed_core_inventory_does_not_invent_a_latent_specific_heat() {
    let composition = composition();
    let other = counterface();
    let at_share = |share, state| {
        BoundFoamThermal::from_foam(
            &composition,
            BulkFoamThermalCard::new(identity(1), q("10"), share, state, foam_body()).unwrap(),
        )
        .unwrap()
    };
    let low = at_share(q("0.6"), "foam/core-low");
    let high = at_share(q("0.9"), "foam/core-high");
    assert_eq!(low.realization().core_mass_g, q("12"));
    assert_eq!(high.realization().core_mass_g, q("18"));
    assert_eq!(
        low.card().thermal_body().cp_j_kg_k(),
        high.card().thermal_body().cp_j_kg_k()
    );
    assert_eq!(low.implied_bulk_volume_m3(), high.implied_bulk_volume_m3());
    let contact = |foam: &BoundFoamThermal| {
        foam.ideal_contact_diagnostic(
            "counterface/state-A",
            &other,
            point("295"),
            point("310"),
            point("1"),
        )
        .unwrap()
    };
    assert_eq!(contact(&low).contact(), contact(&high).contact());
}

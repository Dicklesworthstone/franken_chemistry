//! A bound checkpoint retains its original next-melt inventory through continuation.
#[allow(dead_code)]
#[path = "../examples/foam_recharge/fixture.rs"]
mod fixture;

use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, PcmLatentBudget, QuantityInput, SpecRevisionRef,
};
use fchem_rung_meso::pcm_coupled::{
    CommonTemperatureBody, CoupledBathStage, CoupledClass, CoupledControls, CoupledPopulation,
    ExponentialTemperatureHazard,
};
use fchem_rung_meso::pcm_coupled_inventory::{
    CoupledRecipeBinding, CoupledRecipePoint, PcmRecipeThermalInventory,
};
use std::collections::BTreeMap;

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(value: &str) -> QuantityInput {
    QuantityInput::illustrative(bounds(value, value), "SYNTHETIC continuation control").unwrap()
}
fn within(actual: Interval, expected: f64) {
    assert!(
        actual.lo() <= expected + 1e-8 && actual.hi() >= expected - 1e-8,
        "{actual:?} does not contain {expected}"
    );
}
fn endpoints(actual: Interval, lo: f64, hi: f64) {
    assert!(
        (actual.lo() - lo).abs() < 1e-8 && (actual.hi() - hi).abs() < 1e-8,
        "{actual:?} differs from the selected endpoints [{lo}, {hi}]"
    );
}
fn fixture(finite_growth: bool) -> fixture::ControlFixture {
    let mut options = fixture::Options::defaults().unwrap();
    if finite_growth {
        options.growth_duration_s = Some(bounds("30", "30"));
    }
    fixture::build(&options).unwrap()
}
fn inventory(
    fixture: &fixture::ControlFixture,
    melt: CoreDscCard,
    source: &str,
) -> PcmRecipeThermalInventory {
    // Zero exotherm is an explicit decoupled control. It must not erase the
    // independent positive next-melt inventory.
    let crystal = CoreDscCard::new(
        fixture.dsc.core().clone(),
        fixture.dsc.record().clone(),
        QuantityInput::measured(
            bounds("0", "0"),
            "SYNTHETIC DSC API fixture; no acquired measurement",
        )
        .unwrap(),
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Crystallization,
            scan_rate_k_per_min: r("5"),
            cycle_index: 7,
            thermal_history: "SYNTHETIC separate cooling branch".into(),
        },
    )
    .unwrap();
    let mut material = fixture.binding.clone();
    material.reference_dsc = melt.record().clone();
    material.reference_scan = melt.scan().clone();
    let binding = CoupledRecipeBinding {
        melting: material,
        crystallization_dsc: crystal.record().clone(),
        crystallization_scan: crystal.scan().clone(),
        crystallization_transfer_assumption: "SYNTHETIC sub-melting exotherm transfer".into(),
        sensible_capacity_assumption: "SYNTHETIC fixed whole-article sensible capacity".into(),
        class_melting_shares: BTreeMap::from([
            ("large".into(), r("1/4")),
            ("small".into(), r("3/4")),
        ]),
    };
    PcmRecipeThermalInventory::from_budgets(
        &PcmLatentBudget::from_foam(&fixture.gas, "pcm", melt).unwrap(),
        &PcmLatentBudget::from_foam(&fixture.gas, "pcm", crystal).unwrap(),
        q("10"),
        CoupledRecipePoint {
            escaped_co2_mass_g: fixture.gas.escaped_co2_mass_g().lo(),
            capsule_core_share: r("3/4"),
            crystallization_enthalpy_j_per_g_core: Rational::ZERO,
            sensible_heat_capacity_j_per_g_k: r("10"),
            source: source.into(),
        },
        binding,
    )
    .unwrap()
}
fn population(
    fixture: &fixture::ControlFixture,
    inventory: &PcmRecipeThermalInventory,
) -> CoupledPopulation {
    let body = CommonTemperatureBody::new(
        inventory.sensible_capacity_j_k().clone(),
        q("295"),
        bounds("290", "300"),
        q("310"),
        q("0.001"),
        r("0.01"),
        "SYNTHETIC common-temperature body",
    )
    .unwrap();
    let classes = fixture
        .population
        .classes()
        .iter()
        .map(|class| {
            CoupledClass::new(
                class.clone(),
                ExponentialTemperatureHazard::new(
                    q("295"),
                    q("1"),
                    bounds("290", "300"),
                    "SYNTHETIC temperature hazard",
                )
                .unwrap(),
            )
            .unwrap()
        })
        .collect();
    CoupledPopulation::new(
        classes,
        inventory.crystallization_energy_j().clone(),
        "SYNTHETIC exotherm allocation separate from melting allocation",
        body,
    )
    .unwrap()
}
fn controls() -> CoupledControls {
    CoupledControls {
        maximum_step_s: 5.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-7,
        fraction_tolerance: 1e-8,
        energy_tolerance_j: 1e-6,
        maximum_work: 1_000_000,
    }
}
fn stage(name: &str, seconds: &str) -> CoupledBathStage {
    CoupledBathStage::new(name, q(seconds), q("295"), q("0")).unwrap()
}
fn linear_crystal(rate: f64, duration: f64, elapsed: f64) -> f64 {
    // Integrate exponential birth density against capped linear growth.
    if elapsed <= duration {
        (elapsed + (-rate * elapsed).exp_m1() / rate) / duration
    } else {
        1.0 - (-rate * (elapsed - duration)).exp() * -(-rate * duration).exp_m1()
            / (rate * duration)
    }
}

#[test]
fn continued_recipe_refreshes_all_capacities_with_the_original_selected_melting_basis() {
    let fixture = fixture(true);
    let inventory = inventory(
        &fixture,
        fixture.dsc.clone(),
        "SYNTHETIC original selection",
    );
    let bound = inventory.couple(population(&fixture, &inventory)).unwrap();
    let history = [
        stage("births", "13"),
        stage("grow", "17"),
        stage("mature", "31"),
    ];
    let whole = bound.coupled_recharge(&history, controls()).unwrap();
    let first = bound.coupled_recharge(&history[..1], controls()).unwrap();
    let original = first.clone();
    assert!(
        first
            .recharge()
            .final_trace()
            .classes
            .iter()
            .any(|class| class.nucleated_uncrystallized_fraction > 0.0)
    );
    let second = first.continue_recharge(&history[1..2]).unwrap();
    let continued = second.continue_recharge(&history[2..]).unwrap();

    assert_eq!(continued, whole);
    assert_eq!(continued.bound(), &bound);
    assert_eq!(first, original);
    assert_eq!(&continued.capacities()[..1], first.capacities());
    assert_eq!(continued.capacities().len(), 3);
    assert_eq!(
        continued
            .bound()
            .inventory()
            .selected_melting_budget()
            .total_batch_j,
        bounds("4050", "4275")
    );
    assert_eq!(
        continued
            .bound()
            .inventory()
            .original_melting_budget()
            .total_batch_j,
        bounds("3780", "4560")
    );

    for (capacity, elapsed) in continued.capacities().iter().zip([13.0, 30.0, 61.0]) {
        // The class melting weights deliberately differ from the half/half
        // exotherm weights. Pending finite-growth material remains unavailable.
        let recovered = 0.25 * linear_crystal(1.0 / 60.0, 30.0, elapsed)
            + 0.75 * linear_crystal(1.0 / 7500.0, 30.0, elapsed);
        endpoints(
            capacity.available_total_j,
            4050.0 * recovered,
            4275.0 * recovered,
        );
        endpoints(
            capacity.unrecharged_total_j,
            4050.0 * (1.0 - recovered),
            4275.0 * (1.0 - recovered),
        );
        within(capacity.capacity_balance_residual_j, 0.0);
    }
    assert!(continued.final_capacity().available_total_j.lo() > 0.0);
    assert_eq!(
        continued
            .recharge()
            .final_trace()
            .released_crystallization_energy_j,
        0.0
    );
    assert_eq!(continued.model_status(), "Estimated");
    assert!(!continued.admitted());
}

#[test]
fn numerically_identical_thermal_populations_do_not_replace_the_bound_source_inventory() {
    let fixture = fixture(false);
    let a = inventory(
        &fixture,
        fixture.dsc.clone(),
        "SYNTHETIC original article selection A",
    );
    let other_record = SpecRevisionRef::new(
        fixture.dsc.record().doc_hash(),
        "synthetic-alternative-melting-record",
        fixture.dsc.record().tier(),
    )
    .unwrap();
    let other_melt = CoreDscCard::new(
        fixture.dsc.core().clone(),
        other_record,
        QuantityInput::measured(
            bounds("360", "380"),
            "SYNTHETIC alternative DSC API fixture; no acquired measurement",
        )
        .unwrap(),
        DscMassBasis::Core,
        fixture.dsc.scan().clone(),
    )
    .unwrap();
    let b = inventory(
        &fixture,
        other_melt,
        "SYNTHETIC different article selection B",
    );
    let a_bound = a.couple(population(&fixture, &a)).unwrap();
    let b_bound = b.couple(population(&fixture, &b)).unwrap();

    // Equality of energies, body and class laws does not identify the recipe,
    // the original selection source or its independent melting DSC record.
    assert_eq!(a_bound.population(), b_bound.population());
    assert_ne!(a_bound.inventory(), b_bound.inventory());
    let history = [stage("first", "15"), stage("next", "45")];
    let first = a_bound.coupled_recharge(&history[..1], controls()).unwrap();
    let continued = first.continue_recharge(&history[1..]).unwrap();
    let alternative = b_bound.coupled_recharge(&history, controls()).unwrap();
    assert_eq!(continued.recharge(), alternative.recharge());
    assert_eq!(continued.bound(), &a_bound);
    assert_eq!(
        continued.bound().inventory().point().source,
        "SYNTHETIC original article selection A"
    );
    assert_eq!(continued.bound().inventory().melting_card(), &fixture.dsc);
    assert!(
        continued.final_capacity().available_total_j.hi()
            < alternative.final_capacity().available_total_j.lo()
    );
    assert_eq!(&continued.capacities()[..1], first.capacities());
}

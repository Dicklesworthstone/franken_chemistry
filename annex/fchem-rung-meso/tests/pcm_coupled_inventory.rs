//! Conserved physical recipe binding and independent calorimetric branches.
#[allow(dead_code)]
#[path = "../examples/foam_recharge/fixture.rs"]
mod fixture;

use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, FormulationId, IngredientId, InputKind,
    PcmLatentBudget, QuantityInput,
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
    QuantityInput::illustrative(bounds(value, value), "SYNTHETIC coupled inventory test").unwrap()
}
fn f(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17} vs {expected:.17}"
    );
}
fn within(value: Interval, expected: f64) {
    assert!(
        value.lo() <= expected + 1e-9 && value.hi() >= expected - 1e-9,
        "{value:?} does not include {expected}"
    );
}
fn control(scale: &str) -> fixture::ControlFixture {
    let mut options = fixture::Options::defaults().unwrap();
    options.batch_scale = r(scale);
    fixture::build(&options).unwrap()
}
fn card(
    fixture: &fixture::ControlFixture,
    branch: DscBranch,
    heat: RationalInterval,
) -> CoreDscCard {
    CoreDscCard::new(
        fixture.dsc.core().clone(),
        fixture.dsc.record().clone(),
        QuantityInput::measured(
            heat,
            "SYNTHETIC separate DSC branch; no acquired measurement",
        )
        .unwrap(),
        DscMassBasis::Core,
        DscScan {
            branch,
            scan_rate_k_per_min: r("5"),
            cycle_index: 7,
            thermal_history: "SYNTHETIC complete crystallization reference".into(),
        },
    )
    .unwrap()
}
fn point(fixture: &fixture::ControlFixture, heat: &str) -> CoupledRecipePoint {
    CoupledRecipePoint {
        escaped_co2_mass_g: fixture.gas.escaped_co2_mass_g().lo(),
        capsule_core_share: r("3/4"),
        crystallization_enthalpy_j_per_g_core: r(heat),
        sensible_heat_capacity_j_per_g_k: r("10"),
        source: "SYNTHETIC explicitly selected feasible batch; no uncertainty propagation".into(),
    }
}
fn binding(fixture: &fixture::ControlFixture, crystal: &CoreDscCard) -> CoupledRecipeBinding {
    CoupledRecipeBinding {
        melting: fixture.binding.clone(),
        crystallization_dsc: crystal.record().clone(),
        crystallization_scan: crystal.scan().clone(),
        crystallization_transfer_assumption:
            "SYNTHETIC this exotherm applies throughout the sub-melting history".into(),
        sensible_capacity_assumption:
            "SYNTHETIC fixed sensible capacity per gram of complete final article".into(),
        class_melting_shares: BTreeMap::from([
            ("large".into(), r("1/4")),
            ("small".into(), r("3/4")),
        ]),
    }
}
fn inventory_with(
    fixture: &fixture::ControlFixture,
    crystal: &CoreDscCard,
    point: CoupledRecipePoint,
    binding: CoupledRecipeBinding,
) -> fchem_elements::Result<PcmRecipeThermalInventory> {
    PcmRecipeThermalInventory::from_budgets(
        &PcmLatentBudget::from_foam(&fixture.gas, "pcm", fixture.dsc.clone())?,
        &PcmLatentBudget::from_foam(&fixture.gas, "pcm", crystal.clone())?,
        QuantityInput::illustrative(
            bounds("8", "12"),
            "SYNTHETIC original sensible specific capacity support",
        )?,
        point,
        binding,
    )
}
fn inventory(fixture: &fixture::ControlFixture, heat: &str) -> PcmRecipeThermalInventory {
    let crystal = card(fixture, DscBranch::Crystallization, bounds("0", "110"));
    inventory_with(
        fixture,
        &crystal,
        point(fixture, heat),
        binding(fixture, &crystal),
    )
    .unwrap()
}
fn population(
    fixture: &fixture::ControlFixture,
    inventory: &PcmRecipeThermalInventory,
) -> CoupledPopulation {
    let body = CommonTemperatureBody::new(inventory.sensible_capacity_j_k().clone(), q("295"), bounds("290", "300"), q("310"), q("0.001"), r("0.01"), "SYNTHETIC whole-batch common temperature, fixed sensible capacity and fast internal relaxation").unwrap();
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
                    "SYNTHETIC exponential hazard",
                )
                .unwrap(),
            )
            .unwrap()
        })
        .collect();
    CoupledPopulation::new(
        classes,
        inventory.crystallization_energy_j().clone(),
        "SYNTHETIC declared exotherm class shares, separate from next-melt shares",
        body,
    )
    .unwrap()
}
fn controls() -> CoupledControls {
    CoupledControls {
        maximum_step_s: 2.0,
        minimum_step_s: 1e-6,
        temperature_tolerance_k: 1e-7,
        fraction_tolerance: 1e-8,
        energy_tolerance_j: 1e-6,
        maximum_work: 5_000_000,
    }
}
fn stage(name: &str, duration: &str) -> CoupledBathStage {
    CoupledBathStage::new(name, q(duration), q("295"), q("0")).unwrap()
}

#[test]
fn recipe_derives_crystallization_and_sensible_energy_from_distinct_conserved_masses() {
    let fixture = control("1");
    let inventory = inventory(&fixture, "100");
    assert_eq!(inventory.realization().core_mass_g, r("45/2"));
    assert_eq!(
        inventory.crystallization_energy_j().bounds(),
        bounds("2250", "2250")
    );
    assert_eq!(
        inventory.selected_melting_budget().total_batch_j,
        bounds("4050", "4275")
    );
    assert_eq!(
        inventory.sensible_capacity_j_k().bounds().lo(),
        inventory
            .realization()
            .final_mass_g
            .checked_mul(r("10"))
            .unwrap()
    );
    assert_eq!(
        inventory.crystallization_energy_j().kind(),
        InputKind::Derived
    );
    assert_eq!(inventory.sensible_capacity_j_k().kind(), InputKind::Derived);
    assert_eq!(
        inventory.original_melting_budget().total_batch_j,
        bounds("3780", "4560")
    );
    assert_eq!(
        inventory.composition().capsule_core_share(),
        bounds("7/10", "4/5")
    );
    assert_eq!(
        inventory.specific_sensible_capacity_j_per_g_k().bounds(),
        bounds("8", "12")
    );
    let result = inventory
        .couple(population(&fixture, &inventory))
        .unwrap()
        .coupled_recharge(&[stage("first", "60"), stage("later", "60")], controls())
        .unwrap();
    let trace = result.recharge().final_trace();
    let expected_fraction = trace
        .classes
        .iter()
        .map(|class| {
            f(inventory.binding().class_melting_shares[&class.name]) * class.crystallized_fraction
        })
        .sum::<f64>();
    within(
        result.final_capacity().available_total_j,
        4050.0 * expected_fraction,
    );
    within(
        result.final_capacity().available_total_j,
        4275.0 * expected_fraction,
    );
    assert!((trace.crystallized_energy_fraction - expected_fraction).abs() > 0.01);
    close(
        trace.sensible_energy_change_j,
        trace.released_crystallization_energy_j,
        1e-6,
    );
    assert!(trace.released_crystallization_energy_j < 2250.0);
    assert_eq!(result.capacities().len(), 2);
    within(result.final_capacity().capacity_balance_residual_j, 0.0);
    assert_eq!(result.model_status(), "Estimated");
    assert!(!result.admitted());
}

#[test]
fn no_feedback_agrees_with_independent_nucleation_curve_and_distinct_melting_weights() {
    let fixture = control("1");
    let inventory = inventory(&fixture, "0");
    let result = inventory
        .couple(population(&fixture, &inventory))
        .unwrap()
        .coupled_recharge(&[stage("hold", "60")], controls())
        .unwrap();
    let fraction = 0.25 * (-(-1.0_f64).exp_m1()) + 0.75 * (-(-60.0_f64 / 7500.0).exp_m1());
    close(result.recharge().final_trace().temperature_k, 295.0, 1e-12);
    close(
        result
            .recharge()
            .final_trace()
            .released_crystallization_energy_j,
        0.0,
        0.0,
    );
    within(result.final_capacity().available_total_j, 4050.0 * fraction);
    within(result.final_capacity().available_total_j, 4275.0 * fraction);
    assert!(result.final_capacity().available_total_j.lo() > 0.0);
}

#[test]
fn scaling_the_physical_batch_preserves_temperature_and_mass_specific_capacity() {
    let a = control("1");
    let ai = inventory(&a, "100");
    let b = control("5/2");
    let bi = inventory(&b, "100");
    let ar = ai
        .couple(population(&a, &ai))
        .unwrap()
        .coupled_recharge(&[stage("hold", "60")], controls())
        .unwrap();
    let br = bi
        .couple(population(&b, &bi))
        .unwrap()
        .coupled_recharge(&[stage("hold", "60")], controls())
        .unwrap();
    close(
        ar.recharge().final_trace().temperature_k,
        br.recharge().final_trace().temperature_k,
        1e-9,
    );
    close(
        br.recharge()
            .final_trace()
            .released_crystallization_energy_j,
        2.5 * ar
            .recharge()
            .final_trace()
            .released_crystallization_energy_j,
        1e-7,
    );
    close(
        ar.final_capacity().available_j_per_final_g.lo(),
        br.final_capacity().available_j_per_final_g.lo(),
        1e-9,
    );
    close(
        ar.final_capacity().available_j_per_final_g.hi(),
        br.final_capacity().available_j_per_final_g.hi(),
        1e-9,
    );
    assert_eq!(
        ai.composition().formulation_id(),
        bi.composition().formulation_id()
    );
}

#[test]
fn missing_extra_negative_and_renormalized_class_melting_allocations_refuse() {
    let fixture = control("1");
    for shares in [
        BTreeMap::from([("large".into(), r("1"))]),
        BTreeMap::from([("large".into(), r("1/2")), ("unknown".into(), r("1/2"))]),
        BTreeMap::from([("large".into(), r("3/4")), ("small".into(), r("3/4"))]),
        BTreeMap::from([("large".into(), r("-1/4")), ("small".into(), r("5/4"))]),
    ] {
        let crystal = card(&fixture, DscBranch::Crystallization, bounds("90", "110"));
        let mut binding = binding(&fixture, &crystal);
        binding.class_melting_shares = shares;
        let inventory =
            inventory_with(&fixture, &crystal, point(&fixture, "100"), binding).unwrap();
        assert!(inventory.couple(population(&fixture, &inventory)).is_err());
    }
}

#[test]
fn wrong_recipe_capsule_scan_branch_and_outside_support_points_refuse() {
    let fixture = control("1");
    let crystal = card(&fixture, DscBranch::Crystallization, bounds("90", "110"));
    for index in 0..9 {
        let mut point = point(&fixture, "100");
        let mut binding = binding(&fixture, &crystal);
        match index {
            0 => binding.melting.expected_formulation = FormulationId::from_full_bytes([9; 32]),
            1 => binding.melting.expected_capsule = IngredientId::from_full_bytes([9; 32]),
            2 => binding.crystallization_scan.cycle_index += 1,
            3 => binding.melting.reference_scan.scan_rate_k_per_min = r("123"),
            4 => point.escaped_co2_mass_g = r("999"),
            5 => point.capsule_core_share = r("1"),
            6 => point.crystallization_enthalpy_j_per_g_core = r("111"),
            7 => point.sensible_heat_capacity_j_per_g_k = r("13"),
            _ => point.source = "".into(),
        }
        assert!(
            inventory_with(&fixture, &crystal, point, binding).is_err(),
            "case {index}"
        );
    }
    let melt = card(&fixture, DscBranch::Melting, bounds("90", "110"));
    assert!(
        inventory_with(
            &fixture,
            &melt,
            point(&fixture, "100"),
            binding(&fixture, &melt)
        )
        .is_err()
    );
}

#[test]
fn separate_batch_budgets_and_unrelated_total_heat_inputs_cannot_shadow_recipe() {
    let fixture = control("1");
    let other = control("2");
    let crystal = card(&other, DscBranch::Crystallization, bounds("90", "110"));
    assert!(
        PcmRecipeThermalInventory::from_budgets(
            &PcmLatentBudget::from_foam(&fixture.gas, "pcm", fixture.dsc.clone()).unwrap(),
            &PcmLatentBudget::from_foam(&other.gas, "pcm", crystal.clone()).unwrap(),
            q("10"),
            point(&fixture, "100"),
            binding(&fixture, &crystal),
        )
        .is_err()
    );
    let inventory = inventory(&fixture, "100");
    let normal = population(&fixture, &inventory);
    let unrelated = CoupledPopulation::new(
        normal.classes().to_vec(),
        q("2250"),
        normal.energy_allocation_assumption(),
        normal.body().clone(),
    )
    .unwrap();
    assert!(inventory.couple(unrelated).is_err());
}

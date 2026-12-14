//! Recipe-bound next-melt capacity, checked against independent arithmetic.

#[allow(dead_code)]
#[path = "../examples/foam_recharge/fixture.rs"]
mod fixture;

use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::{
    CoreDscCard, DscBranch, DscMassBasis, FormulationId, IngredientId, PcmLatentBudget,
    QuantityInput, SpecRevisionRef,
};
use fchem_rung_meso::pcm_history::{HistoryKinetics, HistorySegment};
use fchem_rung_meso::pcm_inventory::{BoundPcmRecharge, PopulationMaterialBinding};
use fchem_rung_meso::pcm_population::{CapsuleClass, CapsulePopulation, HazardCard};

fn r(value: &str) -> Rational {
    fixture::rational(value).unwrap()
}
fn bounds(lo: &str, hi: &str) -> RationalInterval {
    fixture::bounds(lo, hi).unwrap()
}
fn q(value: &str) -> QuantityInput {
    fixture::illustrative(bounds(value, value), "synthetic queried control").unwrap()
}
fn control() -> fixture::ControlFixture {
    fixture::build(&fixture::Options::defaults().unwrap()).unwrap()
}
fn encloses(value: Interval, expected: f64) {
    assert!(
        value.lo() <= expected && expected <= value.hi(),
        "{value:?} does not enclose {expected:.17}"
    );
}
fn overlap(left: Interval, right: Interval) {
    assert!(
        left.lo() <= right.hi() && right.lo() <= left.hi(),
        "{left:?} / {right:?}"
    );
}
fn recovered(time: f64) -> f64 {
    0.5 * -(-time / 60.0).exp_m1() + 0.5 * -(-time / 7500.0).exp_m1()
}
fn bind(
    fixture: &fixture::ControlFixture,
    binding: PopulationMaterialBinding,
) -> fchem_elements::Result<BoundPcmRecharge> {
    let budget = PcmLatentBudget::from_foam(&fixture.gas, "pcm", fixture.dsc.clone())?;
    BoundPcmRecharge::from_budget(&budget, fixture.population.clone(), binding)
}

#[test]
fn conserved_core_and_population_determine_available_melting_capacity() {
    let fixture = control();
    let bound = fixture.bind().unwrap();
    let result = bound.isothermal_recharge(q("295"), q("600")).unwrap();
    // Independent mass arithmetic: 30 g capsule × [0.7, 0.8] core × [180, 190] J/g.
    assert_eq!(
        bound.full_melting_budget().total_batch_j,
        bounds("3780", "4560")
    );
    let fraction = recovered(600.0);
    encloses(result.capacity().available_total_j, 3780.0 * fraction);
    encloses(result.capacity().available_total_j, 4560.0 * fraction);
    encloses(
        result.capacity().unrecharged_total_j,
        3780.0 * (1.0 - fraction),
    );
    encloses(
        result.capacity().unrecharged_total_j,
        4560.0 * (1.0 - fraction),
    );
    encloses(result.capacity().capacity_balance_residual_j, 0.0);
    assert_eq!(bound.gas(), &fixture.gas);
    assert_eq!(bound.melting_card(), &fixture.dsc);
    assert_eq!(bound.binding(), &fixture.binding);
    assert_eq!(result.recharge().population(), &fixture.population);
    assert!(
        bound
            .melting_card()
            .enthalpy_j_per_g_core()
            .source()
            .contains("SYNTHETIC")
    );
    assert_eq!(result.model_status(), "Estimated");
    assert!(!result.admitted());
    assert_eq!(
        result.recharge().intact_shell_identified_set(),
        bounds("0", "1")
    );
    assert!(result.recharge().require_integrity().is_err());
    assert!(result.recharge().require_scalar_reduction().is_err());
}

#[test]
fn zero_hold_has_exactly_zero_available_capacity_and_long_hold_recovers_slow_tail() {
    let bound = control().bind().unwrap();
    let zero = bound.isothermal_recharge(q("295"), q("0")).unwrap();
    assert_eq!(zero.capacity().available_total_j, Interval::point(0.0));
    assert_eq!(
        zero.capacity().available_j_per_final_g,
        Interval::point(0.0)
    );
    encloses(zero.capacity().unrecharged_total_j, 3780.0);
    encloses(zero.capacity().unrecharged_total_j, 4560.0);
    let long = bound.isothermal_recharge(q("295"), q("30000")).unwrap();
    encloses(
        long.capacity().available_total_j,
        3780.0 * recovered(30000.0),
    );
    assert!(long.recharge().recovered_fraction().lo() > 0.99);
    // The small capsules still leave a strictly positive tail at a finite hold.
    assert!(long.capacity().unrecharged_total_j.lo() > 0.0);
}

#[test]
fn gas_loss_changes_normalization_but_never_creates_or_removes_core_energy() {
    let mut options = fixture::Options::defaults().unwrap();
    options.retained_co2_fraction = bounds("1", "1");
    let retained = fixture::build(&options).unwrap().bind().unwrap();
    options.retained_co2_fraction = bounds("0", "0");
    let escaped = fixture::build(&options).unwrap().bind().unwrap();
    let a = retained.isothermal_recharge(q("295"), q("600")).unwrap();
    let b = escaped.isothermal_recharge(q("295"), q("600")).unwrap();
    assert_eq!(
        retained.composition().formulation_id(),
        escaped.composition().formulation_id()
    );
    assert_eq!(
        retained.full_melting_budget().total_batch_j,
        escaped.full_melting_budget().total_batch_j
    );
    assert_eq!(
        a.capacity().available_total_j,
        b.capacity().available_total_j
    );
    assert!(b.capacity().available_j_per_final_g.hi() > a.capacity().available_j_per_final_g.hi());
    assert_eq!(
        retained.composition().escaped_co2_mass_g(),
        bounds("0", "0")
    );
}

#[test]
fn scaling_the_batch_scales_joules_but_preserves_the_recipe_and_mass_specific_capacity() {
    let mut options = fixture::Options::defaults().unwrap();
    let original = fixture::build(&options).unwrap().bind().unwrap();
    options.batch_scale = r("5/2");
    let scaled = fixture::build(&options).unwrap().bind().unwrap();
    assert_eq!(
        original.composition().formulation_id(),
        scaled.composition().formulation_id()
    );
    assert_eq!(
        original.full_melting_budget().per_final_g_j,
        scaled.full_melting_budget().per_final_g_j
    );
    assert_eq!(
        scaled.full_melting_budget().total_batch_j,
        bounds("9450", "11400")
    );
    let a = original.isothermal_recharge(q("295"), q("600")).unwrap();
    let b = scaled.isothermal_recharge(q("295"), q("600")).unwrap();
    assert_eq!(
        a.capacity().available_j_per_final_g,
        b.capacity().available_j_per_final_g
    );
    encloses(b.capacity().available_total_j, 9450.0 * recovered(600.0));
    encloses(b.capacity().available_total_j, 11400.0 * recovered(600.0));
}

#[test]
fn mismatched_recipe_capsule_dsc_record_and_scan_axes_refuse_before_evaluation() {
    let fixture = control();
    let mut binding = fixture.binding.clone();
    binding.expected_formulation = FormulationId::from_full_bytes([9; 32]);
    assert!(bind(&fixture, binding).is_err());
    let mut binding = fixture.binding.clone();
    binding.expected_capsule = IngredientId::from_full_bytes([9; 32]);
    assert!(bind(&fixture, binding).is_err());
    let mut binding = fixture.binding.clone();
    binding.capsule_slot = "water".into();
    assert!(bind(&fixture, binding).is_err());
    let mut binding = fixture.binding.clone();
    binding.reference_dsc = SpecRevisionRef::new(
        fixture.dsc.record().doc_hash(),
        "another revision",
        fixture.dsc.record().tier(),
    )
    .unwrap();
    assert!(bind(&fixture, binding).is_err());
    for change in 0..3 {
        let mut binding = fixture.binding.clone();
        match change {
            0 => binding.reference_scan.cycle_index += 1,
            1 => binding.reference_scan.scan_rate_k_per_min = r("20"),
            _ => binding.reference_scan.thermal_history = "another history".into(),
        }
        assert!(bind(&fixture, binding).is_err());
    }
    let mut binding = fixture.binding.clone();
    binding.transfer_assumption.clear();
    assert!(bind(&fixture, binding).is_err());
}

#[test]
fn crystallization_heat_cannot_be_substituted_for_next_melt_capacity() {
    let mut fixture = control();
    let mut scan = fixture.dsc.scan().clone();
    scan.branch = DscBranch::Crystallization;
    fixture.dsc = CoreDscCard::new(
        fixture.dsc.core().clone(),
        fixture.dsc.record().clone(),
        fixture.dsc.enthalpy_j_per_g_core().clone(),
        DscMassBasis::Core,
        scan.clone(),
    )
    .unwrap();
    fixture.binding.reference_scan = scan;
    assert!(
        fixture
            .bind()
            .unwrap_err()
            .reason
            .contains("melting branch")
    );
}

#[test]
fn splitting_a_class_preserves_its_capacity_and_zero_hazard_tail_is_retained() {
    let mut fixture = control();
    let original = fixture
        .bind()
        .unwrap()
        .isothermal_recharge(q("295"), q("600"))
        .unwrap();
    let large = fixture
        .population
        .classes()
        .iter()
        .find(|c| c.name() == "large")
        .unwrap();
    let small = fixture
        .population
        .classes()
        .iter()
        .find(|c| c.name() == "small")
        .unwrap()
        .clone();
    let halves = ["large-1", "large-2"].into_iter().map(|name| {
        CapsuleClass::new(
            name,
            r("1/4"),
            large.radius_m().clone(),
            large.state(),
            large.hazard().clone(),
            large.growth().clone(),
        )
        .unwrap()
    });
    fixture.population = CapsulePopulation::new(
        halves.chain([small.clone()]).collect(),
        fixture.population.thermal().clone(),
    )
    .unwrap();
    let split = fixture
        .bind()
        .unwrap()
        .isothermal_recharge(q("295"), q("600"))
        .unwrap();
    overlap(
        original.capacity().available_total_j,
        split.capacity().available_total_j,
    );
    assert_eq!(split.recharge().classes().len(), 3);
    let zero = HazardCard::new(
        small.hazard().reference_radius_m(),
        q("0"),
        q("0"),
        q("0"),
        small.hazard().valid_temperature_k(),
        small.hazard().valid_radius_m(),
    )
    .unwrap();
    let mut classes = fixture.population.classes().to_vec();
    let tail = classes.iter_mut().find(|c| c.name() == "small").unwrap();
    *tail = CapsuleClass::new(
        small.name(),
        small.latent_share(),
        small.radius_m().clone(),
        small.state(),
        zero,
        small.growth().clone(),
    )
    .unwrap();
    fixture.population =
        CapsulePopulation::new(classes, fixture.population.thermal().clone()).unwrap();
    let result = fixture
        .bind()
        .unwrap()
        .isothermal_recharge(q("295"), q("30000"))
        .unwrap();
    encloses(result.recharge().uncrystallized_fraction(), 0.5);
    assert!(result.capacity().available_total_j.hi() <= 2280.0 + 1e-8);
    assert!(result.capacity().unrecharged_total_j.lo() >= 1890.0 - 1e-8);
}

#[test]
fn history_retains_growth_memory_and_one_original_inventory_at_every_stage() {
    let mut options = fixture::Options::defaults().unwrap();
    options.growth_duration_s = Some(bounds("90", "90"));
    let bound = fixture::build(&options).unwrap().bind().unwrap();
    let stage = |name, duration| {
        HistorySegment::new(
            name,
            q("295"),
            q(duration),
            bound.population().thermal().clone(),
            bound
                .population()
                .classes()
                .iter()
                .map(|class| {
                    (
                        class.name().to_owned(),
                        HistoryKinetics::new(class.hazard().clone(), class.growth().clone()),
                    )
                })
                .collect(),
        )
        .unwrap()
    };
    let stages = vec![stage("first", "30"), stage("second", "90")];
    let history = bound.prescribed_recharge(&stages).unwrap();
    let single = bound.isothermal_recharge(q("295"), q("120")).unwrap();
    assert_eq!(history.recharge().segments(), &stages);
    assert_eq!(history.capacities().len(), 2);
    assert_eq!(
        history.inventory().full_melting_budget(),
        bound.full_melting_budget()
    );
    overlap(
        history.final_capacity().available_total_j,
        single.capacity().available_total_j,
    );
    assert!(
        history.final_capacity().available_total_j.lo()
            > history.capacities()[0].available_total_j.hi()
    );
    for capacity in history.capacities() {
        encloses(capacity.capacity_balance_residual_j, 0.0);
    }
    assert_eq!(history.model_status(), "Estimated");
    assert!(!history.admitted());
    assert!(history.recharge().require_integrity().is_err());
}

#[test]
fn zero_hazard_population_and_history_have_exactly_zero_available_inventory() {
    for growth in [None, Some(bounds("90", "90"))] {
        let mut options = fixture::Options::defaults().unwrap();
        options.growth_duration_s = growth;
        let mut fixture = fixture::build(&options).unwrap();
        let classes = fixture
            .population
            .classes()
            .iter()
            .map(|class| {
                let hazard = HazardCard::new(
                    class.hazard().reference_radius_m(),
                    q("0"),
                    q("0"),
                    q("0"),
                    class.hazard().valid_temperature_k(),
                    class.hazard().valid_radius_m(),
                )
                .unwrap();
                CapsuleClass::new(
                    class.name(),
                    class.latent_share(),
                    class.radius_m().clone(),
                    class.state(),
                    hazard,
                    class.growth().clone(),
                )
                .unwrap()
            })
            .collect();
        fixture.population =
            CapsulePopulation::new(classes, fixture.population.thermal().clone()).unwrap();
        let bound = fixture.bind().unwrap();
        let isothermal = bound.isothermal_recharge(q("295"), q("600")).unwrap();
        assert_eq!(
            isothermal.capacity().available_total_j,
            Interval::point(0.0)
        );
        assert_eq!(
            isothermal.recharge().never_nucleated_fraction(),
            Interval::point(1.0)
        );
        let stage = HistorySegment::new(
            "zero-hazard",
            q("295"),
            q("600"),
            bound.population().thermal().clone(),
            bound
                .population()
                .classes()
                .iter()
                .map(|class| {
                    (
                        class.name().to_owned(),
                        HistoryKinetics::new(class.hazard().clone(), class.growth().clone()),
                    )
                })
                .collect(),
        )
        .unwrap();
        let history = bound.prescribed_recharge(&[stage]).unwrap();
        assert_eq!(
            history.final_capacity().available_total_j,
            Interval::point(0.0)
        );
        assert_eq!(
            history.recharge().final_trace().never_nucleated_fraction,
            Interval::point(1.0)
        );
    }
}

#[test]
fn weighed_article_recharge_preserves_whole_article_mass_and_shared_scale() {
    use fchem_formulation::basis::weighed::{
        ArticleDscTransfer, ArticleRecord, BalanceCalibration, WeighedFeed, WeighingRecord,
    };
    use fchem_rung_meso::pcm_inventory::weighed::WeighedHistoryRecharge;
    use std::collections::BTreeMap;

    let f = control();
    let recipe = f.gas.bound().formulation();
    let mut readings: BTreeMap<_, _> = recipe
        .amounts()
        .iter()
        .map(|(name, mass)| (name.clone(), RationalInterval::point(*mass)))
        .collect();
    // The physical capsule feed differs from the programmed 30 g.
    readings.insert("pcm".into(), bounds("20", "20"));
    let feed = WeighedFeed::bind(
        recipe,
        WeighingRecord {
            formulation: recipe.id(),
            source: "illustrative feed A".into(),
            programmed_total_g: r("100"),
            indicated_g: readings,
            calibration: BalanceCalibration {
                source: "illustrative calibration A".into(),
                scale: bounds("1", "2"),
                offset_g: bounds("0", "0"),
            },
        },
    )
    .unwrap();
    let article = feed
        .finish_article(ArticleRecord {
            feed_source: "illustrative feed A".into(),
            calibration_source: "illustrative calibration A".into(),
            source: "illustrative finished article A".into(),
            indicated_g: bounds("80", "80"),
            retained_slots: BTreeMap::from([(
                "pcm".into(),
                "illustrative complete capsule retention".into(),
            )]),
        })
        .unwrap();
    let transfer = ArticleDscTransfer {
        branch: DscBranch::Melting,
        capsule_slot: "pcm".into(),
        core_retention_source: "illustrative conserved core".into(),
        enthalpy_transfer_source: "illustrative complete melting scan".into(),
    };
    let stage = |label, t| {
        HistorySegment::new(
            label,
            q("295"),
            q(t),
            f.population.thermal().clone(),
            f.population
                .classes()
                .iter()
                .map(|c| {
                    (
                        c.name().to_owned(),
                        HistoryKinetics::new(c.hazard().clone(), c.growth().clone()),
                    )
                })
                .collect(),
        )
        .unwrap()
    };
    let stages = [stage("first", "60"), stage("later", "540")];
    let run = WeighedHistoryRecharge::from_article(
        recipe,
        &article,
        &transfer,
        &f.dsc,
        &f.population,
        f.binding.clone(),
        &stages,
    )
    .unwrap();
    // Total energy carries the scale; 20 / 80 and thus J/g do not.
    assert_eq!(run.full_capacity().total_j, bounds("2520", "6080"));
    assert_eq!(run.full_capacity().per_finished_g_j, bounds("31.5", "38"));
    assert_eq!(run.recharge().segments(), &stages);
    for (cap, time) in run.capacities().iter().zip([60.0, 600.0]) {
        let x = recovered(time);
        assert!((cap.available_j_per_final_g.lo() - 31.5 * x).abs() < 1e-8);
        assert!((cap.available_j_per_final_g.hi() - 38.0 * x).abs() < 1e-8);
        assert!((cap.unrecharged_total_j.lo() - 2520.0 * (1.0 - x)).abs() < 1e-7);
        encloses(cap.capacity_balance_residual_j, 0.0);
        // The 3560 J spread of the one full-transition inventory cannot
        // appear as an apparent imbalance at either stage.
        let residual = cap.capacity_balance_residual_j;
        assert!(residual.hi() - residual.lo() < 1e-6, "{residual:?}");
    }
    let mut stale = f.binding.clone();
    stale.capsule_slot = "water".into();
    assert!(
        WeighedHistoryRecharge::from_article(
            recipe,
            &article,
            &transfer,
            &f.dsc,
            &f.population,
            stale,
            &stages
        )
        .is_err()
    );
}

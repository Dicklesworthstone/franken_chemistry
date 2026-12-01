//! Synthetic arithmetic fixtures. The "measured" input below exercises the
//! measurement-record path; its values are invented and imply no material data.
use std::collections::BTreeMap;

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::bound_pu::{PuBinding, compile_bound_pu};
use fchem_formulation::foam::{FoamGasSupport, WaterReaction};
use fchem_formulation::pcm_budget::{
    CoreDscCard, DscBranch, DscMassBasis, DscScan, PcmLatentBudget,
};
use fchem_formulation::recipe::{
    FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier, SpecRevisionRef,
};
use fchem_formulation::{AcidConvention, IsocyanateIndex, NcoContent, QuantityInput};

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn range(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn record(revision: &str) -> SpecRevisionRef {
    SpecRevisionRef::new(
        fs_blake3::hash_domain("fchem.pcm.synthetic-record", revision.as_bytes()).to_hex(),
        revision,
        SourceTier::QuarantinedNoRedistribute,
    )
    .unwrap()
}
fn grade(name: &str, revision: &str) -> IngredientRef {
    IngredientRef::opaque_grade("synthetic-controls", name, record(revision)).unwrap()
}
fn synthetic_scan() -> DscScan {
    DscScan {
        branch: DscBranch::Melting,
        scan_rate_k_per_min: q("5"),
        cycle_index: 2,
        thermal_history: "synthetic test history: cooling run before second heating".into(),
    }
}
fn heat() -> QuantityInput {
    QuantityInput::measured(
        range("100", "125"),
        "synthetic test record, integrated full melting peak",
    )
    .unwrap()
}
fn card(ingredient: IngredientRef) -> CoreDscCard {
    CoreDscCard::new(
        ingredient,
        record("DSC cycle 2"),
        heat(),
        DscMassBasis::Core,
        synthetic_scan(),
    )
    .unwrap()
}
fn batch() -> FoamGasSupport {
    let capsule = IngredientRef::pcm_subassembly(
        grade("core", "1"),
        grade("shell", "1"),
        range("0.6", "0.8"),
    )
    .unwrap();
    let rows = [
        ("mpcm", Role::PcmCapsule, capsule, "10"),
        ("water", Role::Water, grade("water", "1"), "18.015"),
        ("iso", Role::Isocyanate, grade("iso", "1"), "168.068"),
        ("filler", Role::Filler, grade("filler", "1"), "3.917"),
    ];
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    for (name, role, ingredient, amount) in rows {
        slots.insert(
            name.into(),
            Slot::new(ingredient, role, "feed", "mix").unwrap(),
        );
        amounts.insert(name.into(), q(amount));
    }
    let recipe = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let binding = PuBinding {
        expected_formulation: recipe.id().unwrap(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(
            QuantityInput::illustrative(I::point(q("50")), "synthetic fixture").unwrap(),
        )
        .unwrap(),
        target_index: IsocyanateIndex::new(q("100")).unwrap(),
        hydroxyl: BTreeMap::new(),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        inactive: ["mpcm", "filler"]
            .into_iter()
            .map(|n| (n.into(), "Conserved in this test".into()))
            .collect(),
        residual_water_g: Some(QuantityInput::command(R::ZERO)),
    };
    let pu = compile_bound_pu(&recipe, q("200"), &binding).unwrap();
    let retention =
        QuantityInput::illustrative(range("0", "1"), "synthetic retention support").unwrap();
    FoamGasSupport::from_bound(&pu, WaterReaction::ExhaustLimitingReagent, retention).unwrap()
}

#[test]
fn energy_and_mass_specific_budget_share_a_single_realization() {
    let gas = batch();
    assert_eq!(gas.escaped_co2_mass_g(), range("0", "44.009"));
    let card = card(grade("core", "1"));
    let budget = PcmLatentBudget::from_foam(&gas, "mpcm", card.clone()).unwrap();
    let bounds = budget.enclosure().unwrap();
    // 10 g capsule contains 6–8 g core. At 100–125 J/g core, Q is
    // 600–1000 J. One mole of CO₂ may escape from a 200 g article.
    assert_eq!(bounds.total_batch_j, range("600", "1000"));
    assert_eq!(bounds.per_final_g_j, range("3", "1000000/155991"));
    assert_eq!(budget.card(), &card);
    assert_eq!(
        budget.gas().bound().formulation_id(),
        gas.bound().formulation_id()
    );
    let full = budget.evaluate(R::ZERO, q("0.7"), q("110")).unwrap();
    let escaped = budget.evaluate(q("44.009"), q("0.7"), q("110")).unwrap();
    assert_eq!(full.total_batch_j, q("770"));
    assert_eq!(escaped.total_batch_j, full.total_batch_j);
    assert_eq!(
        escaped.per_final_g_j.checked_mul(q("155.991")).unwrap(),
        q("770")
    );
    assert!(escaped.per_final_g_j > full.per_final_g_j);
    assert!(!budget.admitted());
    assert!(budget.evaluate(q("44.01"), q("0.7"), q("110")).is_err());
    assert!(budget.evaluate(R::ZERO, q("0.9"), q("110")).is_err());
    assert!(budget.evaluate(R::ZERO, q("0.7"), q("126")).is_err());
}

#[test]
fn card_binds_to_the_ordered_core_and_its_revision() {
    let gas = batch();
    for wrong_core in [grade("shell", "1"), grade("core", "2")] {
        assert!(PcmLatentBudget::from_foam(&gas, "mpcm", card(wrong_core)).is_err());
    }
    assert!(PcmLatentBudget::from_foam(&gas, "filler", card(grade("core", "1"))).is_err());
}

#[test]
fn only_a_sourced_core_basis_integral_with_declared_scan_axes_is_accepted() {
    let make =
        |h, basis, scan| CoreDscCard::new(grade("core", "1"), record("trace"), h, basis, scan);
    for basis in [DscMassBasis::Capsule, DscMassBasis::FinalArticle] {
        assert!(make(heat(), basis, synthetic_scan()).is_err());
    }
    for h in [
        QuantityInput::command(q("100")),
        QuantityInput::illustrative(range("100", "125"), "illustrative values").unwrap(),
    ] {
        assert_eq!(
            make(h, DscMassBasis::Core, synthetic_scan())
                .unwrap_err()
                .code,
            RefusalCode::UnstatedUncertainty
        );
    }
    assert!(
        make(
            QuantityInput::measured(range("-5", "0"), "synthetic signed integral").unwrap(),
            DscMassBasis::Core,
            synthetic_scan()
        )
        .is_err()
    );
    let mut scan = synthetic_scan();
    scan.scan_rate_k_per_min = R::ZERO;
    assert_eq!(
        make(heat(), DscMassBasis::Core, scan).unwrap_err().code,
        RefusalCode::MissingAxis
    );
    let mut scan = synthetic_scan();
    scan.thermal_history.clear();
    assert!(make(heat(), DscMassBasis::Core, scan).is_err());
    let scan = DscScan {
        branch: DscBranch::Crystallization,
        cycle_index: 0,
        ..synthetic_scan()
    };
    let c = make(heat(), DscMassBasis::Core, scan.clone()).unwrap();
    assert_eq!(c.scan(), &scan);
    assert_eq!(c.record(), &record("trace"));
    assert_eq!(c.enthalpy_j_per_g_core(), &heat());
}

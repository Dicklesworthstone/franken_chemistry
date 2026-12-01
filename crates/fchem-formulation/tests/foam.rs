//! Conditional PU calculations on synthetic grades. The §31.6 oracles below
//! are reduced fractions independently evaluated from the stated input numbers.
use std::collections::BTreeMap;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::bound_pu::{BoundPuBalance, PuBinding, compile_bound_pu};
use fchem_formulation::foam::{FoamGasSupport, WaterReaction};
use fchem_formulation::recipe::{
    FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier, SpecRevisionRef,
};
use fchem_formulation::{
    AcidConvention, EquivalentWeight, IsocyanateIndex, NcoContent, OhNumber, QuantityInput,
};

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn range(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn input(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(range(lo, hi), "§31.6 synthetic fixture").unwrap()
}
const NOMINAL_DOSE: &str = "1434706003860957/31374455730100";

fn foam(water: &str, residual: QuantityInput, dose: &str, ranges: bool) -> BoundPuBalance {
    let rows = [
        ("a", Role::Polyol, "70"),
        ("b", Role::Polyol, "30"),
        ("deoa", Role::Crosslinker, "0.5"),
        ("mpcm", Role::PcmCapsule, "15"),
        ("surfactant", Role::Surfactant, "1"),
        ("catalyst", Role::Catalyst, "0.3"),
        ("water", Role::Water, water),
        ("iso", Role::Isocyanate, dose),
    ];
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    let mut total = R::ZERO;
    for (name, role, amount) in rows {
        let digest = fs_blake3::hash_domain("fchem.foam.fixture", name.as_bytes()).to_hex();
        let rev = SpecRevisionRef::new(digest, "1", SourceTier::QuarantinedNoRedistribute).unwrap();
        let ingredient = IngredientRef::opaque_grade("fixture", name, rev).unwrap();
        let slot = Slot::new(ingredient, role, "feed", "combine").unwrap();
        slots.insert(name.to_owned(), slot);
        amounts.insert(name.to_owned(), q(amount));
        total = total.checked_add(q(amount)).unwrap();
    }
    let recipe = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let (a, b, nco) = if ranges {
        (
            input("54", "58"),
            input("160", "180"),
            input("30.5", "31.5"),
        )
    } else {
        (input("56", "56"), input("170", "170"), input("31", "31"))
    };
    let binding = PuBinding {
        expected_formulation: recipe.id().unwrap(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(nco).unwrap(),
        target_index: IsocyanateIndex::new(q("90")).unwrap(),
        hydroxyl: BTreeMap::from([
            ("a".into(), OhNumber::new(a).unwrap()),
            ("b".into(), OhNumber::new(b).unwrap()),
        ]),
        active_h: BTreeMap::from([(
            "deoa".into(),
            EquivalentWeight::new(input("5257/150", "5257/150")).unwrap(),
        )]),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        inactive: ["mpcm", "catalyst", "surfactant"]
            .into_iter()
            .map(|name| {
                (
                    name.into(),
                    "Excluded in the illustrative reaction model".into(),
                )
            })
            .collect(),
        residual_water_g: Some(residual),
    };
    compile_bound_pu(&recipe, total, &binding).unwrap()
}
fn gas(bound: &BoundPuBalance, retained: QuantityInput) -> FoamGasSupport {
    FoamGasSupport::from_bound(bound, WaterReaction::ExhaustLimitingReagent, retained).unwrap()
}

#[test]
fn plan_foam_matches_the_nominal_exact_oracle() {
    let bound = foam("1.8", input("0", "0"), NOMINAL_DOSE, false);
    let out = gas(&bound, input("0", "0"));
    // Independent allocation: nonwater first leaves (N-A)/2 moles for water;
    // water first consumes its full 1.8/18.015 moles. Multiply both by 44.009.
    assert_eq!(
        out.nonwater_demand_equivalents(),
        I::point(q("1475029/8426971"))
    );
    assert_eq!(
        out.supplied_nco_equivalents(),
        I::point(q("34145845821/101207921710"))
    );
    assert_eq!(
        out.water_extent_mol(),
        range("16430747531/202415843420", "120/1201")
    );
    assert_eq!(
        out.generated_co2_mass_g(),
        range("103300109727397/28916549060000", "132027/30025")
    );
    assert_eq!(out.escaped_co2_mass_g(), out.generated_co2_mass_g());
    assert_eq!(out.retained_co2_mass_g(), I::point(R::ZERO));
    assert_eq!(out.bound(), &bound);
    assert_eq!(out.generation_receipt().convention.id, "PU-CONV-1");
    assert!(!out.admitted());
}

#[test]
fn grade_box_is_not_replaced_by_the_nominal_or_recomputed_target_dose() {
    let bound = foam("1.8", input("0", "0"), NOMINAL_DOSE, true);
    let retention = input("0.25", "0.75");
    let out = gas(&bound, retention.clone());
    assert_eq!(out.retained_fraction(), &retention);
    let generated = range("840077970414181/256118005960000", "132027/30025");
    assert_eq!(out.generated_co2_mass_g(), generated);
    assert_eq!(
        out.escaped_co2_mass_g(),
        generated.checked_mul(retention.bounds()).unwrap()
    );
    let nco = out.supplied_nco_equivalents();
    let nonwater = out.nonwater_demand_equivalents();
    let water = bound.balance().water_equivalents.lo();
    let lo = out.water_extent_mol().lo();
    let weak = out
        .evaluate(water, nonwater.hi(), nco.lo(), lo, q("0.75"))
        .unwrap();
    assert_eq!(weak.escaped_co2_mass_g, out.escaped_co2_mass_g().lo());
    assert_eq!(weak.reacted_nonwater_equivalents, nonwater.hi());
    // Globally feasible, but not with the opposite grade endpoints.
    assert!(
        out.evaluate(water, nonwater.lo(), nco.hi(), lo, q("0.75"))
            .is_err()
    );
    let strong = out
        .evaluate(
            water,
            nonwater.lo(),
            nco.hi(),
            out.water_extent_mol().hi(),
            q("0.25"),
        )
        .unwrap();
    assert_eq!(strong.escaped_co2_mass_g, out.escaped_co2_mass_g().hi());
    assert_eq!(
        strong
            .retained_co2_mass_g
            .checked_add(strong.escaped_co2_mass_g)
            .unwrap(),
        strong.generated_co2_mass_g
    );
    assert_eq!(strong.remaining_nco_equivalents, R::ZERO);
    assert!(
        out.evaluate(
            water,
            nonwater.lo(),
            nco.hi(),
            out.water_extent_mol().hi(),
            R::ONE
        )
        .is_err()
    );
}

#[test]
fn dry_starved_and_excess_nco_use_the_actual_command() {
    let zero = I::point(R::ZERO);
    let dry = foam("0", input("0", "0"), NOMINAL_DOSE, false);
    assert_eq!(gas(&dry, input("0", "0")).generated_co2_mass_g(), zero);
    let undosed = foam("1.8", input("0", "0"), "0", false);
    assert_eq!(gas(&undosed, input("0", "0")).generated_co2_mass_g(), zero);
    let starved = foam("1.8", input("0", "0"), "1", false);
    let out = gas(&starved, input("0", "0"));
    assert_eq!(out.water_extent_mol(), range("0", "155/42017"));
    // Uncertain participating moisture is already contained in the feed.
    // Excess NCO converts all water; both extent endpoints depend on it once.
    let excess = foam("1.8", input("0", "1.8"), "150", false);
    let out = gas(&excess, input("1", "1"));
    assert_eq!(out.water_extent_mol(), range("120/1201", "240/1201"));
    assert_eq!(out.escaped_co2_mass_g(), zero);
    assert_eq!(out.retained_co2_mass_g(), out.generated_co2_mass_g());
    let pt = out
        .evaluate(
            excess.balance().water_equivalents.hi(),
            out.nonwater_demand_equivalents().lo(),
            out.supplied_nco_equivalents().lo(),
            out.water_extent_mol().hi(),
            R::ONE,
        )
        .unwrap();
    assert!(pt.remaining_nco_equivalents > R::ZERO);
    assert_eq!(
        pt.reacted_nonwater_equivalents,
        out.nonwater_demand_equivalents().lo()
    );
}

#[test]
fn invalid_retention_is_refused_instead_of_clipped() {
    let bound = foam("1.8", input("0", "0"), NOMINAL_DOSE, false);
    for bad in [input("-0.1", "0.25"), input("0.25", "1.01")] {
        assert!(
            FoamGasSupport::from_bound(&bound, WaterReaction::ExhaustLimitingReagent, bad).is_err()
        );
    }
}

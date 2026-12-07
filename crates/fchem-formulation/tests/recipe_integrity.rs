//! Recipe-bound chemical accounting (BD-041.01/.03/.04).
//! These are conditional arithmetic and input-integrity checks, not evidence of a physical batch's identity,
//! purity, measured properties or suitability for use.

use std::collections::BTreeSet;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::formulation::SemanticValue;
use fchem_formulation::{
    AcidConvention, AcidNumber, AmountDecl, BasisDecl, EquivalentWeight, IngredientCard,
    IngredientRef, LicenseTier, OpaqueGrade, QuantityInput, RecipeDecl, Role, Slot,
    SpecRevisionRef, Supplier, compile_pu,
};
use fchem_molgraph::read_smiles;
use fs_blake3::hash_bytes;

const COATING: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
const REFUSAL: &str = "FCHEM-ID-COMPOSITION-UNCLOSED";

fn q(text: &str) -> R {
    text.parse().unwrap()
}

fn coating() -> RecipeDecl {
    RecipeDecl::from_toml(COATING).unwrap()
}

fn slot_mut<'a>(recipe: &'a mut RecipeDecl, name: &str) -> &'a mut fchem_formulation::SlotDecl {
    recipe.slots.iter_mut().find(|s| s.name == name).unwrap()
}

fn add_kind(recipe: &mut RecipeDecl, name: &str, value: SemanticValue) {
    let slot = slot_mut(recipe, name);
    let card = slot.card.as_ref().unwrap();
    let mut kinds = card.kinds().to_vec();
    kinds.push(value);
    slot.card = Some(
        IngredientCard::new(
            card.ingredient().clone(),
            card.roles().clone(),
            kinds,
            card.tier(),
        )
        .unwrap(),
    );
}

fn acid(lo: &str, hi: &str, nominal: &str) -> SemanticValue {
    SemanticValue::AcidNumber(
        AcidNumber::new(
            QuantityInput::measured(I::new(q(lo), q(hi)).unwrap(), "independent acid assay")
                .unwrap()
                .with_nominal(q(nominal))
                .unwrap(),
        )
        .unwrap(),
    )
}

fn rename_water(recipe: &mut RecipeDecl, ingredient: IngredientRef) {
    let water = slot_mut(recipe, "water");
    water.slot = Slot::new(ingredient, Role::Water, Some("A".into()), None).unwrap();
    // Water does not need a datasheet card; its convention is declared by the role and checked identity.
    water.card = None;
}

#[test]
fn another_ingredients_datasheet_cannot_be_used_under_the_recipe_identity() {
    let mut recipe = coating();
    let other = recipe
        .slots
        .iter()
        .find(|s| s.name == "triol")
        .unwrap()
        .card
        .clone()
        .unwrap();
    // Keep the requested role correct: the failure must be identity binding, not just role validation.
    slot_mut(&mut recipe, "polyester_diol").card = Some(
        IngredientCard::new(
            other.ingredient().clone(),
            BTreeSet::from([Role::Polyol]),
            other.kinds().to_vec(),
            other.tier(),
        )
        .unwrap(),
    );
    for refusal in [
        recipe.compile().unwrap_err(),
        recipe.counterfactual_without_water().unwrap_err(),
    ] {
        assert_eq!(refusal.code.as_str(), REFUSAL);
        assert!(refusal.reason.contains("different ingredient identity"));
    }

    // Omitting the index must not let an identity-inconsistent card enter a compiled recipe either.
    recipe.target_index = None;
    slot_mut(&mut recipe, "hdi_trimer").amount = AmountDecl::Exact(q("40"));
    assert_eq!(recipe.compile().unwrap_err().code.as_str(), REFUSAL);
}

#[test]
fn card_roles_must_include_the_slots_role_but_may_include_additional_roles() {
    let mut recipe = coating();
    let card = slot_mut(&mut recipe, "polyester_diol")
        .card
        .clone()
        .unwrap();
    slot_mut(&mut recipe, "polyester_diol").card = Some(
        IngredientCard::new(
            card.ingredient().clone(),
            BTreeSet::from([Role::Filler]),
            card.kinds().to_vec(),
            card.tier(),
        )
        .unwrap(),
    );
    let refused = recipe.compile().unwrap_err();
    assert_eq!(refused.code.as_str(), REFUSAL);
    assert!(refused.reason.contains("does not declare"));
    slot_mut(&mut recipe, "polyester_diol").card = Some(
        IngredientCard::new(
            card.ingredient().clone(),
            BTreeSet::from([Role::Polyol, Role::Crosslinker]),
            card.kinds().to_vec(),
            card.tier(),
        )
        .unwrap(),
    );
    assert!(recipe.compile().is_ok());
}

#[test]
fn explicit_nonwater_and_labelled_water_refuse_in_both_balance_paths() {
    for smiles in ["CC", "[2H]O[2H]", "[18OH2]"] {
        let mut recipe = coating();
        rename_water(
            &mut recipe,
            IngredientRef::Molecule(read_smiles(smiles).unwrap().id().unwrap()),
        );
        for refusal in [
            recipe.compile().unwrap_err(),
            recipe.counterfactual_without_water().unwrap_err(),
        ] {
            assert_eq!(refusal.code.as_str(), REFUSAL, "{smiles}");
            assert!(refusal.reason.contains("ordinary H2O"), "{smiles}");
        }
    }
    // Exercise the file reader too: explicit identity overrides are never treated as the water default.
    let text = COATING.replacen(
        "name = \"water\", role = \"water\"",
        "name = \"water\", role = \"water\", smiles = \"CC\"",
        1,
    );
    let refusal = RecipeDecl::from_toml(&text).unwrap().compile().unwrap_err();
    assert!(refusal.reason.contains("ordinary H2O"));
}

#[test]
fn ordinary_water_is_accepted_and_opaque_water_retains_its_composition_assumption() {
    let base = coating().compile().unwrap();
    let mut molecular = coating();
    rename_water(
        &mut molecular,
        IngredientRef::Molecule(read_smiles("O").unwrap().id().unwrap()),
    );
    assert_eq!(
        molecular.compile().unwrap().balance_nominal,
        base.balance_nominal
    );

    let mut opaque = coating();
    let spec = SpecRevisionRef::new(
        hash_bytes(b"ordinary process water assumption"),
        "declared-r1",
        LicenseTier::OpenRedistributable,
    )
    .unwrap();
    rename_water(
        &mut opaque,
        IngredientRef::OpaqueGrade(
            OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, "process-water", spec).unwrap(),
        ),
    );
    let compiled = opaque.compile().unwrap();
    let water = compiled
        .pu_range
        .as_ref()
        .unwrap()
        .water_g
        .as_ref()
        .unwrap();
    assert!(water.source().contains("declared wholly ordinary H2O"));
    assert!(
        compiled
            .balance_range
            .as_ref()
            .unwrap()
            .receipts
            .iter()
            .any(|receipt| {
                receipt.inputs.iter().any(|input| {
                    input
                        .value
                        .source()
                        .contains("declared wholly ordinary H2O")
                })
            })
    );
    assert_eq!(
        compiled
            .balance_nominal
            .as_ref()
            .unwrap()
            .required_isocyanate_mass_g,
        base.balance_nominal
            .as_ref()
            .unwrap()
            .required_isocyanate_mass_g
    );
    assert!(!compiled.admitted());
}

#[test]
fn hydroxyl_and_acid_sites_share_a_slot_without_double_counting() {
    let baseline = coating().compile().unwrap();
    let mut recipe = coating();
    add_kind(&mut recipe, "polyester_diol", acid("2", "2", "2"));
    let excluded = recipe.compile().unwrap();
    let excluded_balance = excluded.balance_nominal.as_ref().unwrap();
    let acid_equivalents = q("70")
        .checked_mul(q("2"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap();
    assert_eq!(
        excluded_balance.acid_convention,
        AcidConvention::ExcludeDeclared
    );
    assert_eq!(
        excluded_balance.acid_equivalents,
        I::point(acid_equivalents)
    );
    assert_eq!(
        excluded_balance.required_isocyanate_mass_g,
        baseline
            .balance_nominal
            .as_ref()
            .unwrap()
            .required_isocyanate_mass_g
    );

    recipe.target_index.as_mut().unwrap().count_acids = true;
    let included = recipe.compile().unwrap();
    let included_balance = included.balance_nominal.as_ref().unwrap();
    let added_dose = acid_equivalents
        .checked_mul(R::new(105, 100).unwrap())
        .unwrap()
        .checked_mul(q("4201.7"))
        .unwrap()
        .checked_div(q("21.8"))
        .unwrap();
    assert_eq!(
        included_balance
            .required_isocyanate_mass_g
            .lo()
            .checked_sub(excluded_balance.required_isocyanate_mass_g.lo())
            .unwrap(),
        added_dose
    );
    assert_eq!(
        included.achieved_index_nominal.as_ref().unwrap().value,
        I::point(q("105"))
    );
    assert_eq!(
        compile_pu(included.pu_nominal.as_ref().unwrap()).unwrap(),
        *included_balance
    );
    assert!(recipe.counterfactual_without_water().is_ok());
}

#[test]
fn file_compiler_preserves_distinct_nominals_and_joint_site_ranges() {
    let text = COATING
        .replacen(
            "oh_number = [108, 116], nominal = 112",
            "oh_number = [108, 116], oh_number_nominal = 112, acid_number = [1, 3], acid_number_nominal = 2",
            1,
        )
        .replacen("count_water = true", "count_water = true, count_acids = true", 1);
    let recipe = RecipeDecl::from_toml(&text).unwrap();
    let compiled = recipe.compile().unwrap();
    let acid_range = I::new(
        q("70").checked_div(q("56105")).unwrap(),
        q("210").checked_div(q("56105")).unwrap(),
    )
    .unwrap();
    let balance = compiled.balance_range.as_ref().unwrap();
    assert_eq!(balance.acid_equivalents, acid_range);
    let dose = |oh: R, triol: R, acid: R, nco: R| {
        let sites = q("70")
            .checked_mul(oh.checked_add(acid).unwrap())
            .unwrap()
            .checked_add(q("10").checked_mul(triol).unwrap())
            .unwrap()
            .checked_div(q("56105"))
            .unwrap()
            .checked_add(q("0.06").checked_div(q("9.0075")).unwrap())
            .unwrap();
        sites
            .checked_mul(q("1.05"))
            .unwrap()
            .checked_mul(q("4201.7"))
            .unwrap()
            .checked_div(nco)
            .unwrap()
    };
    assert_eq!(
        balance.required_isocyanate_mass_g.lo(),
        dose(q("108"), q("320"), q("1"), q("22.1"))
    );
    assert_eq!(
        balance.required_isocyanate_mass_g.hi(),
        dose(q("116"), q("340"), q("3"), q("21.5"))
    );
    assert_eq!(
        compiled.spec.amounts()["hdi_trimer"],
        dose(q("112"), q("330"), q("2"), q("21.8"))
    );
    assert!(
        balance
            .required_isocyanate_mass_g
            .contains(compiled.spec.amounts()["hdi_trimer"])
    );

    let ambiguous = text.replace("oh_number_nominal = 112", "nominal = 112");
    let refused = RecipeDecl::from_toml(&ambiguous).unwrap_err();
    assert_eq!(refused.code.as_str(), REFUSAL);
    assert!(refused.reason.contains("exactly one datasheet range"));
}

#[test]
fn total_equivalent_weight_cannot_overlap_with_specific_site_capacities() {
    for extra_acid in [false, true] {
        let mut recipe = coating();
        if extra_acid {
            add_kind(&mut recipe, "polyester_diol", acid("1", "2", "1.5"));
        }
        add_kind(
            &mut recipe,
            "polyester_diol",
            SemanticValue::EquivalentWeight(
                EquivalentWeight::new(QuantityInput::command(q("500"))).unwrap(),
            ),
        );
        recipe.target_index.as_mut().unwrap().count_amines = Some(true);
        let refused = recipe.compile().unwrap_err();
        assert_eq!(refused.code.as_str(), REFUSAL);
        assert!(refused.reason.contains("total active-H equivalent weight"));
    }
    let text = COATING.replacen(
        "oh_number = [108, 116], nominal = 112",
        "eq_weight = \"500\", acid_number = [1, 3], nominal = 2",
        1,
    );
    let mut recipe = RecipeDecl::from_toml(&text).unwrap();
    recipe.target_index.as_mut().unwrap().count_amines = Some(true);
    assert!(
        recipe
            .compile()
            .unwrap_err()
            .reason
            .contains("total active-H equivalent weight")
    );
}

#[test]
fn site_labels_cannot_collide_with_slot_names_and_permutations_keep_the_result() {
    let mut recipe = coating();
    add_kind(&mut recipe, "polyester_diol", acid("2", "2", "2"));
    // This is exactly the derived OH label of the other slot. Every contribution must live in the same
    // site namespace; qualifying just the multi-site slot would now collide.
    slot_mut(&mut recipe, "triol").name = "slot:02:OH:polyester_diol".into();
    let baseline = recipe.compile().unwrap();
    let inputs = baseline.pu_nominal.as_ref().unwrap();
    let labels: Vec<_> = inputs
        .polyols
        .iter()
        .map(|row| row.name.as_str())
        .chain(inputs.acids.iter().map(|row| row.name.as_str()))
        .collect();
    assert_eq!(
        labels.iter().copied().collect::<BTreeSet<_>>().len(),
        labels.len()
    );
    recipe.slots.reverse();
    let reordered = recipe.compile().unwrap();
    assert_eq!(baseline.spec.id(), reordered.spec.id());
    assert_eq!(baseline.balance_nominal, reordered.balance_nominal);
    assert_eq!(baseline.balance_range, reordered.balance_range);

    // The public low-level kernel must still reject an actual repeated channel name.
    let mut forged = inputs.clone();
    forged.acids[0].name = forged.polyols[0].name.clone();
    assert_eq!(compile_pu(&forged).unwrap_err().code.as_str(), REFUSAL);
}

#[test]
fn malformed_counterfactuals_refuse_before_reading_incomplete_amount_maps() {
    let mut recipe = coating();
    slot_mut(&mut recipe, "polyester_diol").amount = AmountDecl::FromIndex;
    slot_mut(&mut recipe, "hdi_trimer").amount = AmountDecl::Exact(q("40"));
    assert_eq!(
        recipe
            .counterfactual_without_water()
            .unwrap_err()
            .code
            .as_str(),
        REFUSAL
    );

    let mut recipe = coating();
    let duplicate = recipe.slots[0].clone();
    recipe.slots.push(duplicate);
    assert_eq!(
        recipe
            .counterfactual_without_water()
            .unwrap_err()
            .code
            .as_str(),
        REFUSAL
    );
}

#[test]
fn maximum_length_slot_names_keep_bounded_distinct_site_labels() {
    for long_name in ["a".repeat(512), "é".repeat(256)] {
        let mut recipe = coating();
        add_kind(&mut recipe, "polyester_diol", acid("2", "2", "2"));
        let expected = recipe.compile().unwrap();
        slot_mut(&mut recipe, "polyester_diol").name = long_name.clone();
        let compiled = recipe.compile().unwrap();
        assert!(compiled.spec.slots().contains_key(&long_name));
        let inputs = compiled.pu_nominal.as_ref().unwrap();
        let labels: Vec<_> = inputs
            .polyols
            .iter()
            .map(|row| row.name.as_str())
            .chain(inputs.acids.iter().map(|row| row.name.as_str()))
            .collect();
        assert!(labels.iter().all(|name| name.len() <= 512));
        assert_eq!(
            labels.iter().copied().collect::<BTreeSet<_>>().len(),
            labels.len()
        );
        assert_eq!(
            compiled
                .balance_nominal
                .as_ref()
                .unwrap()
                .required_isocyanate_mass_g,
            expected
                .balance_nominal
                .as_ref()
                .unwrap()
                .required_isocyanate_mass_g
        );
        assert!(recipe.counterfactual_without_water().is_ok());
    }
}

#[test]
fn counterfactual_inherits_mass_fraction_pphp_and_declared_total_refusals() {
    let mut fractions = coating();
    fractions.entry_basis = BasisDecl::MassFraction;
    slot_mut(&mut fractions, "hdi_trimer").amount = AmountDecl::Exact(q("40"));
    let mut pphp = coating();
    pphp.entry_basis = BasisDecl::Pphp {
        reference: BTreeSet::from(["polyester_diol".into()]),
    };
    let mut missing_reference = coating();
    missing_reference.entry_basis = BasisDecl::Pphp {
        reference: BTreeSet::from(["absent".into()]),
    };
    let mut totals = coating();
    totals.declared_totals.insert("feed".into(), q("1"));
    for recipe in [fractions, pphp, missing_reference, totals] {
        let ordinary = recipe.compile().unwrap_err();
        let counterfactual = recipe.counterfactual_without_water().unwrap_err();
        assert_eq!(counterfactual.code.as_str(), REFUSAL);
        assert_eq!(counterfactual, ordinary);
    }
}

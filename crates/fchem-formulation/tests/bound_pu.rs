//! Synthetic controls, with exact oracles independently evaluated from §31.2
//! using rational arithmetic. No fixture represents a purchased or measured grade.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::bound_pu::{PuBinding, compile_bound_pu};
use fchem_formulation::recipe::{
    FormulationSpec, IngredientRef, RecipeBasis, Role, Slot, SourceTier, SpecRevisionRef,
};
use fchem_formulation::{
    AcidConvention, AcidNumber, EquivalentWeight, InputKind, IsocyanateIndex, NcoContent, OhNumber,
    QuantityInput,
};

fn q(value: &str) -> R {
    value.parse().unwrap()
}
fn range(lo: &str, hi: &str) -> I {
    I::new(q(lo), q(hi)).unwrap()
}
fn sample(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(range(lo, hi), "synthetic arithmetic fixture, plan §31").unwrap()
}
fn ingredient(name: &str) -> IngredientRef {
    ingredient_revision(name, "1")
}
fn ingredient_revision(name: &str, revision: &str) -> IngredientRef {
    let digest = fs_blake3::hash_domain("fchem.bound-pu.fixture.v1", name.as_bytes()).to_hex();
    IngredientRef::opaque_grade(
        "synthetic-supplier",
        name,
        SpecRevisionRef::new(digest, revision, SourceTier::QuarantinedNoRedistribute).unwrap(),
    )
    .unwrap()
}
fn slot(name: &str, role: Role) -> Slot {
    let package = if role == Role::Isocyanate { "B" } else { "A" };
    Slot::new(ingredient(name), role, package, "combine").unwrap()
}
fn make_recipe(rows: &[(&str, Role, &str)], basis: RecipeBasis) -> FormulationSpec {
    let slots = rows
        .iter()
        .map(|(name, role, _)| ((*name).into(), slot(name, *role)))
        .collect();
    let amounts = rows
        .iter()
        .map(|(name, _, amount)| ((*name).into(), q(amount)))
        .collect();
    FormulationSpec::new(slots, amounts, basis).unwrap()
}
fn entered_total(recipe: &FormulationSpec) -> R {
    recipe
        .amounts()
        .values()
        .fold(R::ZERO, |a, b| a.checked_add(*b).unwrap())
}
fn coating(dose: &str, ranges: bool) -> (FormulationSpec, PuBinding) {
    let recipe = make_recipe(
        &[
            ("diol", Role::Polyol, "70"),
            ("triol", Role::Crosslinker, "10"),
            ("solvent", Role::Solvent, "40"),
            ("catalyst", Role::Catalyst, "0.05"),
            ("water", Role::Water, "0.06"),
            ("iso", Role::Isocyanate, dose),
        ],
        RecipeBasis::MassGrams,
    );
    let (diol, triol, nco) = if ranges {
        (
            sample("108", "116"),
            sample("320", "340"),
            sample("21.5", "22.1"),
        )
    } else {
        (
            sample("112", "112"),
            sample("330", "330"),
            sample("21.8", "21.8"),
        )
    };
    let binding = PuBinding {
        expected_formulation: recipe.id().unwrap(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(nco).unwrap(),
        target_index: IsocyanateIndex::new(q("105")).unwrap(),
        hydroxyl: BTreeMap::from([
            ("diol".into(), OhNumber::new(diol).unwrap()),
            ("triol".into(), OhNumber::new(triol).unwrap()),
        ]),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        inactive: BTreeMap::from([
            (
                "solvent".into(),
                "Declared nonparticipating in this illustrative equivalent balance".into(),
            ),
            (
                "catalyst".into(),
                "No participating hydrogen declared for this synthetic fixture".into(),
            ),
        ]),
        residual_water_g: Some(QuantityInput::command(R::ZERO)),
    };
    (recipe, binding)
}
fn foam() -> (FormulationSpec, PuBinding) {
    let recipe = make_recipe(
        &[
            ("polyol_a", Role::Polyol, "70"),
            ("polyol_b", Role::Polyol, "30"),
            ("water", Role::Water, "1.8"),
            ("deoa", Role::Crosslinker, "0.5"),
            ("surfactant", Role::Surfactant, "1"),
            ("catalyst", Role::Catalyst, "0.3"),
            ("capsule", Role::PcmCapsule, "15"),
            ("iso", Role::Isocyanate, "1434706003860957/31374455730100"),
        ],
        RecipeBasis::Pphp {
            polyol_reference: BTreeSet::from(["polyol_a".into(), "polyol_b".into()]),
        },
    );
    let binding = PuBinding {
        expected_formulation: recipe.id().unwrap(),
        isocyanate_slot: "iso".into(), nco_content: NcoContent::new(sample("31", "31")).unwrap(),
        target_index: IsocyanateIndex::new(q("90")).unwrap(),
        hydroxyl: BTreeMap::from([("polyol_a".into(), OhNumber::new(sample("56", "56")).unwrap()),
            ("polyol_b".into(), OhNumber::new(sample("170", "170")).unwrap())]),
        active_h: BTreeMap::from([("deoa".into(), EquivalentWeight::new(sample("5257/150", "5257/150")).unwrap())]),
        acids: BTreeMap::new(), acid_convention: AcidConvention::ExcludeDeclared,
        inactive: ["surfactant", "catalyst", "capsule"].into_iter().map(|name| (name.into(),
            "Explicitly excluded from this synthetic active-H accounting; not proof of inertness".into())).collect(),
        residual_water_g: Some(QuantityInput::command(R::ZERO)),
    };
    (recipe, binding)
}

#[test]
fn complete_coating_matches_independent_nominal_oracle_and_keeps_identity() {
    let nominal = "87151535349/2098471270";
    let (recipe, binding) = coating(nominal, false);
    let batch = entered_total(&recipe);
    let out = compile_bound_pu(&recipe, batch, &binding).unwrap();
    assert_eq!(out.formulation(), &recipe);
    assert_eq!(out.formulation_id(), recipe.id().unwrap());
    assert_eq!(out.binding(), &binding);
    assert_eq!(out.batch_mass_g(), batch);
    assert_eq!(out.slot_masses_g(), recipe.amounts());
    assert_eq!(out.commanded_water_mass_g(), q("0.06"));
    assert_eq!(out.balance().water_equivalents, I::point(q("8/1201")));
    assert_eq!(
        out.balance().hydroxyl_equivalents,
        I::point(q("2228/11221"))
    );
    assert_eq!(
        out.balance().required_isocyanate_mass_g,
        I::point(q(nominal))
    );
    assert_eq!(out.supplied_isocyanate_mass_g(), q(nominal));
    assert_eq!(out.supplied_index(), I::point(q("105")));
    assert!(!out.admitted());
    assert!(!out.water_receipt().admitted());
    assert!(!out.supplied_index_receipt().admitted());
    assert_eq!(out.supplied_index_receipt().convention.id, "PU-CONV-1");
}

#[test]
fn pphp_and_fraction_entries_share_one_explicit_batch_scale() {
    let (recipe, binding) = foam();
    let batch = entered_total(&recipe);
    let out = compile_bound_pu(&recipe, batch, &binding).unwrap();
    assert_eq!(out.slot_masses_g()["polyol_a"], q("70"));
    assert_eq!(out.slot_masses_g()["water"], q("1.8"));
    assert_eq!(
        out.balance().required_isocyanate_mass_g,
        I::point(q("1434706003860957/31374455730100"))
    );
    assert_eq!(out.supplied_index(), I::point(q("90")));
    let fraction_recipe = FormulationSpec::new(
        recipe.slots().clone(),
        recipe.feed().fractions().clone(),
        RecipeBasis::MassFraction,
    )
    .unwrap();
    let from_fraction = compile_bound_pu(&fraction_recipe, batch, &binding).unwrap();
    assert_eq!(from_fraction.formulation_id(), out.formulation_id());
    assert_eq!(from_fraction.balance(), out.balance());
    let scaled = compile_bound_pu(&recipe, batch.checked_mul(q("3")).unwrap(), &binding).unwrap();
    assert_eq!(scaled.formulation_id(), out.formulation_id());
    assert_ne!(scaled.batch_mass_g(), out.batch_mass_g());
    assert_eq!(scaled.commanded_water_mass_g(), q("5.4"));
    assert_eq!(
        scaled.balance().required_isocyanate_mass_g,
        out.balance()
            .required_isocyanate_mass_g
            .checked_mul(I::point(q("3")))
            .unwrap()
    );
    assert_eq!(scaled.supplied_index(), out.supplied_index());
}

#[test]
fn declared_ranges_do_not_select_or_replace_the_commanded_dose() {
    let (recipe, binding) = coating("42", true);
    let out = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    assert_eq!(out.supplied_isocyanate_mass_g(), q("42"));
    assert_eq!(out.formulation().amounts()["iso"], q("42"));
    assert_eq!(
        out.balance().required_isocyanate_mass_g,
        range("16855035516/425469863", "90027893118/2069593225")
    );
    assert_eq!(
        out.supplied_index(),
        range("1521151020375/15004648853", "104240116435/936390862")
    );
    assert_eq!(
        out.binding().hydroxyl["diol"].input().bounds(),
        range("108", "116")
    );
}

#[test]
fn residual_moisture_is_added_once_and_original_origin_survives() {
    let (recipe, mut binding) = coating("42", false);
    let residual = QuantityInput::measured(
        range("0.01", "0.02"),
        "synthetic test record: residual moisture excludes commanded water",
    )
    .unwrap();
    binding.residual_water_g = Some(residual.clone());
    let out = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    assert_eq!(out.water_receipt().output, range("0.07", "0.08"));
    assert_eq!(out.balance().water_equivalents, range("28/3603", "32/3603"));
    assert_eq!(out.slot_masses_g(), recipe.amounts());
    let total = out.kernel_recipe().water_g.as_ref().unwrap();
    assert_eq!(total.kind(), InputKind::Derived);
    assert_eq!(total.bounds(), range("0.07", "0.08"));
    assert_eq!(out.binding().residual_water_g.as_ref(), Some(&residual));
    assert_eq!(out.water_receipt().inputs.last().unwrap().value, residual);
    assert_eq!(
        out.water_receipt().inputs[0].value.kind(),
        InputKind::Command
    );
}

#[test]
fn multiple_water_slots_are_aggregated_without_an_extra_active_h_channel() {
    let (recipe, binding) = coating("42", false);
    let mut slots = recipe.slots().clone();
    slots.insert("water_b".into(), slot("water_b", Role::Water));
    let mut amounts = recipe.amounts().clone();
    amounts.insert("water".into(), q("0.03"));
    amounts.insert("water_b".into(), q("0.03"));
    let split = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let original = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    let mut split_binding = binding;
    split_binding.expected_formulation = split.id().unwrap();
    let out = compile_bound_pu(&split, entered_total(&split), &split_binding).unwrap();
    assert_eq!(out.balance(), original.balance());
    assert_eq!(out.water_receipt().inputs.len(), 3);
    assert!(out.kernel_recipe().additional_active_h.is_empty());
}

#[test]
fn supplied_index_is_independent_of_target_including_zero() {
    let (recipe, mut binding) = coating("42", true);
    let before = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    binding.target_index = IsocyanateIndex::new(R::ZERO).unwrap();
    let after = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    assert_eq!(after.supplied_index(), before.supplied_index());
    assert_eq!(
        after.balance().required_isocyanate_mass_g,
        I::point(R::ZERO)
    );
}

#[test]
fn explicit_zero_isocyanate_is_not_replaced_by_the_required_dose() {
    let (recipe, binding) = coating("0", false);
    let out = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    assert_eq!(out.supplied_index(), I::point(R::ZERO));
    assert_eq!(out.supplied_isocyanate_mass_g(), R::ZERO);
    assert_eq!(
        out.balance().required_isocyanate_mass_g,
        I::point(q("87151535349/2098471270"))
    );
}

#[test]
fn missing_positive_slot_assignment_is_refused_even_for_a_catalyst() {
    let (recipe, mut binding) = coating("42", false);
    binding.inactive.remove("catalyst");
    let err = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionUnclosed);
    assert!(err.reason.contains("catalyst"));
    assert!(!err.next_actions.is_empty());
}

#[test]
fn unknown_names_and_overlapping_channels_refuse() {
    let (recipe, binding) = coating("42", false);
    let mut unknown = binding.clone();
    unknown
        .inactive
        .insert("not-in-recipe".into(), "explicit exclusion".into());
    assert!(compile_bound_pu(&recipe, entered_total(&recipe), &unknown).is_err());
    let mut overlap = binding.clone();
    overlap.active_h.insert(
        "diol".into(),
        EquivalentWeight::new(sample("100", "100")).unwrap(),
    );
    assert!(compile_bound_pu(&recipe, entered_total(&recipe), &overlap).is_err());
    let mut also_inactive = binding;
    also_inactive.inactive.insert(
        "triol".into(),
        "cannot simultaneously count and exclude".into(),
    );
    assert!(compile_bound_pu(&recipe, entered_total(&recipe), &also_inactive).is_err());
}

#[test]
fn water_and_isocyanate_cannot_be_counted_twice_or_marked_inactive() {
    let (recipe, binding) = coating("42", false);
    for name in ["water", "iso"] {
        let mut repeated = binding.clone();
        repeated.active_h.insert(
            name.into(),
            EquivalentWeight::new(sample("100", "100")).unwrap(),
        );
        assert!(compile_bound_pu(&recipe, entered_total(&recipe), &repeated).is_err());
        let mut excluded = binding.clone();
        excluded
            .inactive
            .insert(name.into(), "attempt to omit automatic contribution".into());
        assert!(compile_bound_pu(&recipe, entered_total(&recipe), &excluded).is_err());
    }
}

#[test]
fn isocyanate_binding_requires_one_matching_declared_grade() {
    let (recipe, binding) = coating("42", false);
    let mut wrong = binding.clone();
    wrong.isocyanate_slot = "diol".into();
    assert!(compile_bound_pu(&recipe, entered_total(&recipe), &wrong).is_err());
    let mut slots = recipe.slots().clone();
    slots.insert("second_iso".into(), slot("second_iso", Role::Isocyanate));
    let mut amounts = recipe.amounts().clone();
    amounts.insert("second_iso".into(), q("1"));
    let multiple = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let mut multiple_binding = binding;
    multiple_binding.expected_formulation = multiple.id().unwrap();
    assert!(compile_bound_pu(&multiple, entered_total(&multiple), &multiple_binding).is_err());
}

#[test]
fn missing_negative_and_impossible_residual_water_refuse() {
    let (recipe, binding) = coating("42", false);
    let mut absent = binding.clone();
    absent.residual_water_g = None;
    assert_eq!(
        compile_bound_pu(&recipe, entered_total(&recipe), &absent)
            .unwrap_err()
            .code,
        RefusalCode::UnstatedUncertainty
    );
    for value in ["-0.01", "999"] {
        let mut invalid = binding.clone();
        invalid.residual_water_g = Some(QuantityInput::command(q(value)));
        assert!(compile_bound_pu(&recipe, entered_total(&recipe), &invalid).is_err());
    }
}

#[test]
fn batch_scale_and_exclusion_rationale_are_explicit() {
    let (recipe, binding) = coating("42", false);
    for mass in [R::ZERO, q("-1")] {
        assert!(compile_bound_pu(&recipe, mass, &binding).is_err());
    }
    let mut blank = binding;
    blank.inactive.insert("solvent".into(), "   ".into());
    assert!(compile_bound_pu(&recipe, entered_total(&recipe), &blank).is_err());
}

#[test]
fn explicit_acid_convention_and_original_properties_are_retained() {
    let (recipe, mut binding) = coating("42", false);
    binding.hydroxyl.remove("triol");
    binding
        .acids
        .insert("triol".into(), AcidNumber::new(sample("10", "10")).unwrap());
    let excluded = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    binding.acid_convention = AcidConvention::CountActiveHydrogen;
    let counted = compile_bound_pu(&recipe, entered_total(&recipe), &binding).unwrap();
    assert_eq!(counted.balance().acid_equivalents, I::point(q("20/11221")));
    assert_eq!(
        counted.balance().total_active_h_equivalents,
        excluded
            .balance()
            .total_active_h_equivalents
            .checked_add(I::point(q("20/11221")))
            .unwrap()
    );
    assert!(counted.supplied_index().hi() < excluded.supplied_index().lo());
    assert_eq!(counted.binding().acids, binding.acids);
}

#[test]
fn zero_slots_stay_in_the_recipe_without_inventing_chemical_properties() {
    let (recipe, binding) = coating("42", false);
    let mut slots = recipe.slots().clone();
    slots.insert("zero_additive".into(), slot("zero_additive", Role::Filler));
    let mut amounts = recipe.amounts().clone();
    amounts.insert("zero_additive".into(), R::ZERO);
    let extended = FormulationSpec::new(slots, amounts, RecipeBasis::MassGrams).unwrap();
    let mut extended_binding = binding.clone();
    extended_binding.expected_formulation = extended.id().unwrap();
    let out = compile_bound_pu(&extended, entered_total(&extended), &extended_binding).unwrap();
    assert_eq!(out.slot_masses_g()["zero_additive"], R::ZERO);
    assert!(out.formulation().slots().contains_key("zero_additive"));
    assert_eq!(
        out.balance(),
        compile_bound_pu(&recipe, entered_total(&recipe), &binding)
            .unwrap()
            .balance()
    );
}

#[test]
fn stale_binding_refuses_changed_spec_revision_and_changed_composition() {
    let (recipe, binding) = coating("42", false);
    let mut slots = recipe.slots().clone();
    slots.insert(
        "diol".into(),
        Slot::new(
            ingredient_revision("diol", "2"),
            Role::Polyol,
            "A",
            "combine",
        )
        .unwrap(),
    );
    let changed_spec =
        FormulationSpec::new(slots, recipe.amounts().clone(), RecipeBasis::MassGrams).unwrap();
    let err = compile_bound_pu(&changed_spec, entered_total(&changed_spec), &binding).unwrap_err();
    assert!(err.reason.contains("different formulation identity"));
    let mut amounts = recipe.amounts().clone();
    amounts.insert("diol".into(), q("71"));
    let changed_composition =
        FormulationSpec::new(recipe.slots().clone(), amounts, RecipeBasis::MassGrams).unwrap();
    assert!(
        compile_bound_pu(
            &changed_composition,
            entered_total(&changed_composition),
            &binding
        )
        .is_err()
    );
    // A deliberate rebind is an explicit caller declaration, still unadmitted.
    let mut reviewed = binding;
    reviewed.expected_formulation = changed_spec.id().unwrap();
    assert!(
        !compile_bound_pu(&changed_spec, entered_total(&changed_spec), &reviewed)
            .unwrap()
            .admitted()
    );
}

#[test]
fn water_and_nco_group_masses_must_fit_the_same_commanded_batch() {
    let (recipe, mut binding) = coating("42", false);
    let batch = entered_total(&recipe);
    binding.nco_content = NcoContent::new(sample("20", "25")).unwrap();
    // No extra feed mass is created by residual water. 25% of the 42 g grade
    // reserves 10.5 g for NCO groups even before any reaction is modeled.
    let limit = batch
        .checked_sub(q("10.5"))
        .unwrap()
        .checked_sub(q("0.06"))
        .unwrap();
    for hi in [R::ZERO, q("0.01"), limit] {
        binding.residual_water_g = Some(sample("0", &hi.to_string()));
        assert!(compile_bound_pu(&recipe, batch, &binding).is_ok());
    }
    let excessive = limit.checked_add(q("0.001")).unwrap();
    binding.residual_water_g = Some(sample("0", &excessive.to_string()));
    let err = compile_bound_pu(&recipe, batch, &binding).unwrap_err();
    assert_eq!(err.code, RefusalCode::CompositionEnclosure);
    assert!(err.reason.contains("NCO groups (21/2 g)"));
}

#[test]
fn water_equivalents_use_canonical_ordinary_h2o_or_an_explicit_opaque_grade() {
    let (base, mut binding) = foam();
    let run = |water, binding: &mut PuBinding| {
        let mut slots = base.slots().clone();
        slots.insert(
            "water".into(),
            Slot::new(water, Role::Water, "A", "feed").unwrap(),
        );
        let recipe =
            FormulationSpec::new(slots, base.amounts().clone(), base.entry_basis().clone())
                .unwrap();
        binding.expected_formulation = recipe.id().unwrap();
        compile_bound_pu(&recipe, entered_total(&recipe), binding)
    };
    for smiles in ["O", "[OH2]", "[H]O[H]"] {
        let molecule = fchem_molgraph::smiles::parse(smiles).unwrap();
        assert_eq!(
            run(IngredientRef::Molecule(molecule), &mut binding)
                .unwrap()
                .commanded_water_mass_g(),
            q("1.8")
        );
    }
    for smiles in ["C", "[18OH2]", "[2H]O", "[OH3+]", "[OH-].[H+]"] {
        let molecule = fchem_molgraph::smiles::parse(smiles).unwrap();
        assert!(
            run(IngredientRef::Molecule(molecule), &mut binding)
                .unwrap_err()
                .reason
                .contains("ordinary H2O")
        );
    }
    let capsule = IngredientRef::pcm_subassembly(
        ingredient("core"),
        ingredient("shell"),
        range("0.8", "0.9"),
    )
    .unwrap();
    assert!(run(capsule, &mut binding).is_err());
    assert!(
        run(ingredient("opaque water"), &mut binding)
            .unwrap()
            .water_receipt()
            .operation
            .contains("declared wholly ordinary H2O")
    );
}

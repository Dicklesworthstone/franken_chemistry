//! Strict recipe files reach bound PU and PCM accounting without re-entering
//! composition, replacing intervals with nominals, or granting physical authority.

use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::formulation::SemanticValue;
use fchem_formulation::recipe::RecipePuContext;
use fchem_formulation::{
    AcidNumber, AmountDecl, BasisDecl, CoreDscCard, DscBranch, DscMassBasis, DscScan,
    FoamComposition, FoamGasSupport, FormulationCode, IngredientCard, IngredientRef, LicenseTier,
    NcoContent, OhNumber, PcmLatentBudget, QuantityInput, RecipeDecl, SpecRevisionRef,
    WaterReaction, compile_pu,
};
use fs_blake3::hash_bytes;

const COATING: &str = include_str!("data/recipes/illustrative-2k-pu-a.toml");
const FOAM: &str = include_str!("data/recipes/illustrative-visco-pcm-b.toml");

fn r(value: &str) -> R {
    value.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> I {
    I::new(r(lo), r(hi)).unwrap()
}

fn context(batch_mass_g: Option<R>, inactive: &[&str]) -> RecipePuContext {
    RecipePuContext {
        batch_mass_g,
        residual_water_g: QuantityInput::illustrative(
            I::point(R::ZERO),
            "explicit zero additional moisture beyond the declared water slots",
        )
        .unwrap(),
        inactive: inactive
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    format!("synthetic {name}: no participating PU sites assumed"),
                )
            })
            .collect(),
    }
}

fn coating_context() -> RecipePuContext {
    context(None, &["solvent", "catalyst"])
}

fn foam_context(batch: Option<R>) -> RecipePuContext {
    context(batch, &["surfactant", "catalysts", "mpcm"])
}

fn add_kind(recipe: &mut RecipeDecl, name: &str, kind: SemanticValue) {
    let slot = recipe
        .slots
        .iter_mut()
        .find(|slot| slot.name == name)
        .unwrap();
    let card = slot.card.as_ref().unwrap();
    let mut kinds = card.kinds().to_vec();
    kinds.push(kind);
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

fn acid() -> SemanticValue {
    SemanticValue::AcidNumber(
        AcidNumber::new(
            QuantityInput::specified(
                interval("1", "3"),
                "separate COOH capacity on the same ingredient",
            )
            .unwrap()
            .with_nominal(r("2"))
            .unwrap(),
        )
        .unwrap(),
    )
}

#[test]
fn gram_recipe_resolves_its_exact_batch_and_retains_candidate_cards_and_ranges() {
    let recipe = RecipeDecl::from_toml(COATING).unwrap();
    let original = recipe.compile().unwrap();
    let result = recipe.bind_pu(&coating_context()).unwrap();
    assert_eq!(result.compiled(), &original);
    assert_eq!(result.compiled().candidate(), original.candidate());
    assert_eq!(result.bound().formulation(), &original.spec);
    assert_eq!(result.bound().formulation_id(), original.spec.id());
    assert_eq!(
        result.batch_mass_g(),
        original.spec.basis_total("feed").unwrap()
    );
    assert_eq!(result.scale_factor(), R::ONE);
    assert!(!result.admitted());
    assert_eq!(result.bound().slot_masses_g(), original.spec.amounts());
    assert_eq!(
        result.bound().supplied_isocyanate_mass_g(),
        r("87151535349/2098471270")
    );
    let range = original.balance_range.as_ref().unwrap();
    assert_eq!(
        result.bound().balance().total_active_h_equivalents,
        range.total_active_h_equivalents
    );
    assert_eq!(
        result.bound().balance().required_isocyanate_mass_g,
        range.required_isocyanate_mass_g
    );
    assert_eq!(
        result.bound().supplied_index(),
        original.achieved_index_range.as_ref().unwrap().value
    );
    assert_eq!(
        result.bound().binding().hydroxyl["polyester_diol"],
        *original.cards["polyester_diol"].oh_number().unwrap()
    );
    assert_eq!(
        &result.bound().binding().nco_content,
        original.cards["hdi_trimer"].nco_content().unwrap()
    );
    assert_eq!(
        result.bound().binding().hydroxyl["polyester_diol"]
            .input()
            .bounds(),
        interval("108", "116")
    );
    assert_eq!(
        result.bound().binding().hydroxyl["polyester_diol"]
            .input()
            .nominal(),
        Some(r("112"))
    );
    assert_eq!(
        result.bound().binding().residual_water_g.as_ref(),
        Some(&coating_context().residual_water_g)
    );
    assert!(!result.compiled().spec.receipts().is_empty());
}

#[test]
fn pphp_requires_a_physical_batch_and_scaling_preserves_commands_identity_and_index() {
    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let original = recipe.compile().unwrap();
    let refused = recipe.bind_pu(&foam_context(None)).unwrap_err();
    assert_eq!(
        refused.code,
        FormulationCode::Core(RefusalCode::MissingAxis)
    );
    let total = original.spec.basis_total("feed").unwrap();
    let unit = recipe.bind_pu(&foam_context(Some(total))).unwrap();
    let triple = recipe
        .bind_pu(&foam_context(Some(total.checked_mul(r("3")).unwrap())))
        .unwrap();
    assert_eq!(unit.compiled(), triple.compiled());
    assert_eq!(triple.compiled(), &original);
    assert_eq!(triple.scale_factor(), r("3"));
    assert_eq!(
        unit.bound().formulation_id(),
        triple.bound().formulation_id()
    );
    assert_eq!(
        unit.bound().supplied_index(),
        triple.bound().supplied_index()
    );
    for (name, amount) in original.spec.amounts() {
        assert_eq!(
            triple.bound().slot_masses_g()[name],
            amount.checked_mul(r("3")).unwrap()
        );
    }
    assert_eq!(triple.bound().commanded_water_mass_g(), r("5.4"));
    assert_eq!(
        triple.bound().balance().required_isocyanate_mass_g,
        unit.bound()
            .balance()
            .required_isocyanate_mass_g
            .checked_mul(I::point(r("3")))
            .unwrap()
    );
    assert_eq!(triple.compiled().core_fractions, original.core_fractions);
}

#[test]
fn mass_fraction_input_is_scaled_to_the_explicit_batch_not_the_one_gram_reference() {
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    let gram = recipe.compile().unwrap();
    let fractions = gram.spec.basis("feed").unwrap().fractions();
    for slot in &mut recipe.slots {
        slot.amount = AmountDecl::Exact(fractions[&slot.name]);
    }
    recipe.entry_basis = BasisDecl::MassFraction;
    assert_eq!(
        recipe.bind_pu(&coating_context()).unwrap_err().code,
        FormulationCode::Core(RefusalCode::MissingAxis)
    );
    let result = recipe
        .bind_pu(&context(Some(r("200")), &["solvent", "catalyst"]))
        .unwrap();
    assert_eq!(result.scale_factor(), r("200"));
    assert_eq!(result.batch_mass_g(), r("200"));
    assert_eq!(result.bound().formulation_id(), gram.spec.id());
    assert_eq!(result.compiled().candidate(), gram.candidate());
    for (name, fraction) in fractions {
        assert_eq!(
            result.bound().slot_masses_g()[name],
            fraction.checked_mul(r("200")).unwrap()
        );
    }
}

#[test]
fn additional_moisture_is_in_physical_grams_and_does_not_rewrite_the_nominal_dose() {
    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let original = recipe.compile().unwrap();
    let total = original
        .spec
        .basis_total("feed")
        .unwrap()
        .checked_mul(r("3"))
        .unwrap();
    let dry = recipe.bind_pu(&foam_context(Some(total))).unwrap();
    let mut wet_context = foam_context(Some(total));
    wet_context.residual_water_g = QuantityInput::specified(
        interval("0.01", "0.02"),
        "declared additional batch moisture",
    )
    .unwrap()
    .with_nominal(r("0.015"))
    .unwrap();
    let wet = recipe.bind_pu(&wet_context).unwrap();
    assert_eq!(wet.compiled(), dry.compiled());
    assert_eq!(
        wet.bound().supplied_isocyanate_mass_g(),
        dry.bound().supplied_isocyanate_mass_g()
    );
    assert_eq!(wet.bound().water_receipt().output, interval("5.41", "5.42"));
    assert_eq!(
        wet.bound().binding().residual_water_g.as_ref(),
        Some(&wet_context.residual_water_g)
    );
    assert_eq!(
        wet.bound().balance().water_equivalents,
        interval("5.41", "5.42")
            .checked_div(I::point(r("9.0075")))
            .unwrap()
    );
    assert!(wet.bound().supplied_index().lo() < dry.bound().supplied_index().lo());
    assert!(wet.bound().supplied_index().hi() < dry.bound().supplied_index().hi());
}

#[test]
fn every_positive_unassayed_slot_needs_an_explicit_nonoverlapping_exclusion() {
    let recipe = RecipeDecl::from_toml(COATING).unwrap();
    let mut missing = coating_context();
    missing.inactive.remove("catalyst");
    let mut unknown = coating_context();
    unknown
        .inactive
        .insert("not_a_slot".into(), "not present".into());
    let mut overlapping = coating_context();
    overlapping.inactive.insert(
        "polyester_diol".into(),
        "cannot discard its declared OH".into(),
    );
    let mut blank = coating_context();
    blank.inactive.insert("catalyst".into(), " ".into());
    for input in [missing, unknown, overlapping, blank] {
        assert_eq!(
            recipe.bind_pu(&input).unwrap_err().code,
            FormulationCode::Core(RefusalCode::CompositionUnclosed)
        );
    }
}

#[test]
fn invalid_or_conflicting_batch_totals_and_missing_target_refuse() {
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    let original = recipe.compile().unwrap();
    let total = original.spec.basis_total("feed").unwrap();
    for mass in [R::ZERO, r("-1"), total.checked_add(R::ONE).unwrap()] {
        let mut input = coating_context();
        input.batch_mass_g = Some(mass);
        assert_eq!(
            recipe.bind_pu(&input).unwrap_err().code,
            FormulationCode::Core(RefusalCode::CompositionUnclosed)
        );
    }
    let mut matching = coating_context();
    matching.batch_mass_g = Some(total);
    assert_eq!(recipe.bind_pu(&matching).unwrap().batch_mass_g(), total);
    recipe.target_index = None;
    for slot in &mut recipe.slots {
        slot.amount = AmountDecl::Exact(original.spec.amounts()[&slot.name]);
    }
    assert!(recipe.compile().is_ok());
    assert_eq!(
        recipe.bind_pu(&matching).unwrap_err().code,
        FormulationCode::Core(RefusalCode::MissingAxis)
    );
}

#[test]
fn positive_unsupported_chemistry_is_refused_even_if_the_slot_is_excluded() {
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    let nco = NcoContent::new(
        QuantityInput::illustrative(interval("1", "2"), "extra NCO outside the isocyanate slot")
            .unwrap(),
    )
    .unwrap();
    add_kind(&mut recipe, "catalyst", SemanticValue::NcoContent(nco));
    assert!(recipe.compile().is_ok());
    let refused = recipe.bind_pu(&coating_context()).unwrap_err();
    assert!(refused.reason.contains("cannot account for"));
    // A zero command carries no unmodeled reactive mass, and its card remains in the record.
    recipe
        .slots
        .iter_mut()
        .find(|slot| slot.name == "catalyst")
        .unwrap()
        .amount = AmountDecl::Exact(R::ZERO);
    let zero = recipe.bind_pu(&coating_context()).unwrap();
    assert!(zero.compiled().cards["catalyst"].nco_content().is_some());
    for slot in ["water", "hdi_trimer"] {
        let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
        add_kind(
            &mut recipe,
            slot,
            SemanticValue::OhNumber(
                OhNumber::new(
                    QuantityInput::illustrative(
                        interval("1", "1"),
                        "extra OH on a reserved channel",
                    )
                    .unwrap(),
                )
                .unwrap(),
            ),
        );
        assert!(recipe.compile().is_ok());
        assert!(
            recipe
                .bind_pu(&coating_context())
                .unwrap_err()
                .reason
                .contains("cannot account for")
        );
    }
}

#[test]
fn binding_runs_the_same_card_identity_and_role_validation_as_the_strict_compiler() {
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    let donor = recipe
        .slots
        .iter()
        .find(|slot| slot.name == "triol")
        .unwrap()
        .card
        .clone()
        .unwrap();
    let selected = recipe
        .slots
        .iter_mut()
        .find(|slot| slot.name == "polyester_diol")
        .unwrap();
    let original = selected.card.as_ref().unwrap();
    selected.card = Some(
        IngredientCard::new(
            donor.ingredient().clone(),
            original.roles().clone(),
            original.kinds().to_vec(),
            original.tier(),
        )
        .unwrap(),
    );
    assert_eq!(
        recipe.bind_pu(&coating_context()).unwrap_err(),
        recipe.compile().unwrap_err()
    );
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    recipe.target_index.as_mut().unwrap().count_water = Some(false);
    assert_eq!(
        recipe.bind_pu(&coating_context()).unwrap_err(),
        recipe.compile().unwrap_err()
    );
}

#[test]
fn one_card_keeps_disjoint_oh_and_acid_sources_and_physical_slot_accounting() {
    for count_acids in [false, true] {
        let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
        add_kind(&mut recipe, "polyester_diol", acid());
        recipe.target_index.as_mut().unwrap().count_acids = count_acids;
        let result = recipe.bind_pu(&coating_context()).unwrap();
        let oh = interval("108", "116");
        let sites = if count_acids {
            oh.checked_add(interval("1", "3")).unwrap()
        } else {
            oh
        };
        let expected = sites
            .checked_mul(I::point(r("70")))
            .unwrap()
            .checked_div(I::point(r("56105")))
            .unwrap();
        assert_eq!(
            result.bound().active_h_by_slot()["polyester_diol"],
            expected
        );
        assert_eq!(result.bound().active_h_by_slot().len(), 2);
        // The declared and physical-batch compilers must give these sites
        // identical names, assays and conversions, even for excluded COOH.
        let compiled = result.compiled().balance_range.as_ref().unwrap();
        for family in ["eq_oh", "eq_cooh"] {
            let sites = |balance: &fchem_formulation::PuBalance| {
                balance
                    .receipts
                    .iter()
                    .filter(|r| r.operation.starts_with(family))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let rows = sites(compiled);
            assert!(!rows.is_empty());
            assert_eq!(rows, sites(result.bound().balance()));
        }
        recipe.slots.reverse();
        assert_eq!(
            recipe.compile().unwrap().balance_range.as_ref(),
            Some(compiled)
        );
        assert_eq!(
            result.bound().binding().acids["polyester_diol"]
                .input()
                .source(),
            "separate COOH capacity on the same ingredient"
        );
        assert_eq!(
            result.bound().balance().required_isocyanate_mass_g,
            result
                .compiled()
                .balance_range
                .as_ref()
                .unwrap()
                .required_isocyanate_mass_g
        );
    }
}

#[test]
fn a_validated_64_slot_recipe_can_use_disjoint_sites_without_opening_the_raw_kernel_limit() {
    let mut recipe = RecipeDecl::from_toml(COATING).unwrap();
    add_kind(&mut recipe, "polyester_diol", acid());
    recipe.target_index.as_mut().unwrap().count_acids = true;
    let template = recipe
        .slots
        .iter()
        .find(|slot| slot.name == "polyester_diol")
        .unwrap()
        .clone();
    for index in 0..58 {
        let mut slot = template.clone();
        slot.name = format!("additional_{index:02}");
        slot.amount = AmountDecl::Exact(R::ONE);
        recipe.slots.push(slot);
    }
    assert_eq!(recipe.slots.len(), 64);
    let result = recipe.bind_pu(&coating_context()).unwrap();
    assert_eq!(result.bound().active_h_by_slot().len(), 60);
    assert!(recipe.counterfactual_without_water().is_ok());
    assert!(compile_pu(result.compiled().pu_range.as_ref().unwrap()).is_err());
}

#[test]
fn the_original_recipe_flows_into_gas_composition_and_a_separate_identified_dsc_card() {
    let recipe = RecipeDecl::from_toml(FOAM).unwrap();
    let original = recipe.compile().unwrap();
    let bridge = recipe
        .bind_pu(&foam_context(original.spec.basis_total("feed")))
        .unwrap();
    let gas = FoamGasSupport::from_bound(
        bridge.bound(),
        WaterReaction::ExhaustLimitingReagent,
        QuantityInput::illustrative(
            interval("0", "0"),
            "explicit synthetic complete CO2 escape assumption",
        )
        .unwrap(),
    )
    .unwrap();
    let composition = FoamComposition::from_foam(&gas, "mpcm").unwrap();
    assert_eq!(composition.formulation_id(), original.spec.id());
    assert_eq!(composition.feed_mass_g(), bridge.batch_mass_g());
    assert_eq!(composition.capsule_mass_g(), r("15"));
    assert_eq!(composition.capsule_core_share(), interval("0.8", "0.9"));
    let IngredientRef::PcmSubassembly { core, .. } = original.spec.slots()["mpcm"].ingredient()
    else {
        panic!("fixture capsule identity missing");
    };
    let card = CoreDscCard::new(
        core.as_ref().clone(),
        SpecRevisionRef::new(
            hash_bytes(b"synthetic separate DSC reference"),
            "scan-1",
            LicenseTier::OpenRedistributable,
        )
        .unwrap(),
        QuantityInput::measured(
            interval("180", "200"),
            "synthetic declared DSC control, not an acquisition",
        )
        .unwrap(),
        DscMassBasis::Core,
        DscScan {
            branch: DscBranch::Melting,
            scan_rate_k_per_min: r("10"),
            cycle_index: 1,
            thermal_history: "synthetic complete transition control".into(),
        },
    )
    .unwrap();
    let budget = PcmLatentBudget::from_foam(&gas, "mpcm", card.clone()).unwrap();
    assert_eq!(budget.card(), &card);
    assert_eq!(
        budget.enclosure().unwrap().total_batch_j,
        interval("2160", "2700")
    );
    let point = budget.evaluate(r("4"), r("0.85"), r("190")).unwrap();
    assert_eq!(point.total_batch_j, r("4845/2"));
    assert_eq!(
        point.per_final_g_j,
        r("4845/2")
            .checked_div(bridge.batch_mass_g().checked_sub(r("4")).unwrap())
            .unwrap()
    );
    assert!(!budget.admitted());
    assert_eq!(bridge.compiled().route, original.route);
}

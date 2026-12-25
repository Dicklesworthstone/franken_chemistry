//! Recipe-bound ideal network controls using the plan's illustrative coating.
use std::collections::BTreeMap;

use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::pu::bound::{BoundPuBalance, PuBinding, compile_bound_pu};
use fchem_formulation::{
    AcidConvention, AcidNumber, BasisDecl, EquivalentWeight, FormulationSpec, IngredientRef,
    IsocyanateIndex, LicenseTier, NcoContent, OhNumber, OpaqueGrade, QuantityInput, Role, Slot,
    SpecRevisionRef, Supplier,
};
use fchem_molgraph::read_smiles;
use fchem_rung_network::bound::{
    FunctionalityBin, FunctionalityProfile, NetworkBinding, WaterNetworkModel,
    compile_bound_network, compile_bound_network_at_nominals,
};
use fchem_rung_network::{gel_point, solve};
use fs_blake3::hash_bytes;

fn q(s: &str) -> R {
    s.parse().unwrap()
}
fn support(lo: R, hi: R) -> QuantityInput {
    QuantityInput::illustrative(I::new(lo, hi).unwrap(), "synthetic §31.5 input").unwrap()
}
fn a_equivalents() -> R {
    q("70")
        .checked_mul(q("112"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap()
        .checked_add(
            q("10")
                .checked_mul(q("330"))
                .unwrap()
                .checked_div(q("56105"))
                .unwrap(),
        )
        .unwrap()
        .checked_add(q("0.06").checked_div(q("9.0075")).unwrap())
        .unwrap()
}
fn fixture(ranged: bool, residual: I) -> (BoundPuBalance, NetworkBinding) {
    let nco_eq = a_equivalents().checked_mul(q("1.05")).unwrap();
    let iso_mass = nco_eq.checked_mul(q("111.1")).unwrap();
    let mut slots = BTreeMap::new();
    let mut amounts = BTreeMap::new();
    let rows = [
        ("diol", Role::Polyol, q("70")),
        ("triol", Role::Crosslinker, q("10")),
        ("solvent", Role::Solvent, q("40")),
        ("catalyst", Role::Catalyst, q("0.05")),
        ("water", Role::Water, q("0.06")),
        ("iso", Role::Isocyanate, iso_mass),
    ];
    for (name, role, mass) in rows {
        let ingredient = if role == Role::Water {
            IngredientRef::Molecule(read_smiles("O").unwrap().id().unwrap())
        } else {
            let declaration = format!("synthetic §31.5 network fixture ingredient: {name}");
            let reference = SpecRevisionRef::new(
                hash_bytes(declaration.as_bytes()),
                "synthetic-v1",
                LicenseTier::OpenRedistributable,
            )
            .unwrap();
            IngredientRef::OpaqueGrade(
                OpaqueGrade::new(Supplier::NOT_NAMED_BY_SPEC, name, reference).unwrap(),
            )
        };
        slots.insert(
            name.into(),
            Slot::new(ingredient, role, Some("feed".into()), Some("mix".into())).unwrap(),
        );
        amounts.insert(name.into(), mass);
    }
    let recipe = FormulationSpec::from_amounts(slots, amounts, BasisDecl::MassGrams).unwrap();
    let total = recipe
        .amounts()
        .values()
        .try_fold(R::ZERO, |a, b| a.checked_add(*b))
        .unwrap();
    let nco_pct = q("4201.7").checked_div(q("111.1")).unwrap();
    let property = |v: R| {
        if ranged {
            support(
                v.checked_mul(q("0.99")).unwrap(),
                v.checked_mul(q("1.01")).unwrap(),
            )
        } else {
            support(v, v)
        }
    };
    let binding = PuBinding {
        expected_formulation: recipe.id(),
        isocyanate_slot: "iso".into(),
        nco_content: NcoContent::new(property(nco_pct)).unwrap(),
        target_index: IsocyanateIndex::new(q("105")).unwrap(),
        hydroxyl: [
            ("diol".into(), OhNumber::new(property(q("112"))).unwrap()),
            ("triol".into(), OhNumber::new(property(q("330"))).unwrap()),
        ]
        .into(),
        active_h: BTreeMap::new(),
        acids: BTreeMap::new(),
        acid_convention: AcidConvention::ExcludeDeclared,
        inactive: [
            (
                "solvent".into(),
                "excluded from reactive network precursor".into(),
            ),
            ("catalyst".into(), "no sites in fixture".into()),
        ]
        .into(),
        residual_water_g: Some(
            QuantityInput::illustrative(residual, "attributed moisture fixture").unwrap(),
        ),
    };
    let pu = compile_bound_pu(&recipe, total, &binding).unwrap();
    let network = NetworkBinding {
        functionality: [
            (
                "diol".into(),
                FunctionalityProfile::uniform(2, "diol fixture").unwrap(),
            ),
            (
                "triol".into(),
                FunctionalityProfile::uniform(3, "triol fixture").unwrap(),
            ),
            (
                "iso".into(),
                FunctionalityProfile::uniform(2, "diisocyanate fixture").unwrap(),
            ),
        ]
        .into(),
        selected_equivalents: BTreeMap::new(),
        residual_water_by_slot_g: BTreeMap::new(),
        water_model: Some(WaterNetworkModel::BifunctionalLinker),
        conversion_a: support(q("0.95"), R::ONE),
    };
    (pu, network)
}

#[test]
fn nominal_recipe_reaches_the_plan_gel_and_sol_oracles() {
    let (pu, binding) = fixture(false, I::point(R::ZERO));
    let compiled = compile_bound_network(&pu, &binding).unwrap();
    let input = compiled.input();
    assert_eq!(input.side_a().group_mol(), a_equivalents());
    assert_eq!(
        input.side_b().group_mol(),
        a_equivalents().checked_mul(q("1.05")).unwrap()
    );
    assert_eq!(input.ratio_a_to_b(), q("20/21"));
    assert_eq!(compiled.water_mass_g(), q("0.06"));
    assert_eq!(compiled.excluded_mass_g()["solvent"], q("40"));
    assert_eq!(compiled.excluded_mass_g()["catalyst"], q("0.05"));
    assert_eq!(
        input.total_mass_g(),
        pu.batch_mass_g().checked_sub(q("40.05")).unwrap()
    );
    assert!(
        gel_point(input)
            .unwrap()
            .root
            .unwrap()
            .contains(0.9033799003807143)
    );
    let solved = solve(input).unwrap();
    assert!(
        solved
            .high_conversion()
            .sol_fraction()
            .contains(0.028017151559009613)
    );
    assert!(
        solved
            .low_conversion()
            .sol_fraction()
            .contains(0.3058997351210543)
    );
    assert_eq!(compiled.pu().formulation_id(), pu.formulation_id());
    assert_eq!(compiled.binding(), &binding);
}

#[test]
fn nominal_selection_respects_the_acid_convention_and_the_physical_slot() {
    let (pu, mut binding) = fixture(false, I::point(R::ZERO));
    let mut assays = pu.binding().clone();
    let labelled = |lo, hi, point| support(q(lo), q(hi)).with_nominal(q(point)).unwrap();
    assays.hydroxyl.insert(
        "diol".into(),
        OhNumber::new(labelled("108", "116", "111")).unwrap(),
    );
    assays.acids.insert(
        "diol".into(),
        AcidNumber::new(labelled("1", "5", "2")).unwrap(),
    );
    assays.hydroxyl.remove("triol");
    assays.active_h.insert(
        "triol".into(),
        EquivalentWeight::new(labelled("160", "190", "170")).unwrap(),
    );
    for (convention, oh_plus_acid) in [
        (AcidConvention::CountActiveHydrogen, "113"),
        (AcidConvention::ExcludeDeclared, "111"),
    ] {
        assays.acid_convention = convention;
        let batch = compile_bound_pu(pu.formulation(), pu.batch_mass_g(), &assays).unwrap();
        let result = compile_bound_network_at_nominals(&batch, &binding).unwrap();
        assert_eq!(result.pu(), &batch);
        assert!(result.used_labelled_nominals());
        let counts = result.selected_equivalents();
        assert_eq!(counts.len(), 3);
        assert_eq!(counts["triol"], q("1/17"));
        assert_eq!(
            counts["diol"],
            q("70/56105").checked_mul(q(oh_plus_acid)).unwrap()
        );
    }
    binding
        .selected_equivalents
        .insert("diol".into(), q("32/229"));
    assert!(compile_bound_network_at_nominals(&pu, &binding).is_err());
}

#[test]
fn nominal_selection_never_invents_an_assay_or_a_moisture_realization() {
    let (unlabelled, binding) = fixture(true, I::point(R::ZERO));
    let error = compile_bound_network_at_nominals(&unlabelled, &binding).unwrap_err();
    assert!(error.reason.contains("no labelled nominal"));
    let (pu, mut binding) = fixture(false, I::new(R::ZERO, q("0.1")).unwrap());
    let error = compile_bound_network_at_nominals(&pu, &binding).unwrap_err();
    assert!(error.reason.contains("explicit per-slot residual-water"));
    binding
        .residual_water_by_slot_g
        .insert("solvent".into(), q("0.05"));
    let selected = compile_bound_network_at_nominals(&pu, &binding).unwrap();
    assert_eq!(selected.water_mass_g(), q("0.11"));
    assert_eq!(selected.excluded_mass_g()["solvent"], q("39.95"));
    assert_eq!(selected.pu(), &pu);
}

#[test]
fn property_ranges_require_explicit_points_and_preserve_the_original_support() {
    let (pu, mut binding) = fixture(true, I::point(R::ZERO));
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("explicit equivalent-count selection")
    );
    binding.selected_equivalents.insert(
        "diol".into(),
        q("70")
            .checked_mul(q("112"))
            .unwrap()
            .checked_div(q("56105"))
            .unwrap(),
    );
    binding.selected_equivalents.insert(
        "triol".into(),
        q("10")
            .checked_mul(q("330"))
            .unwrap()
            .checked_div(q("56105"))
            .unwrap(),
    );
    binding.selected_equivalents.insert(
        "iso".into(),
        a_equivalents().checked_mul(q("1.05")).unwrap(),
    );
    let chosen = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(chosen.input().ratio_a_to_b(), q("20/21"));
    assert_eq!(chosen.pu().binding().nco_content, pu.binding().nco_content);
    binding
        .selected_equivalents
        .insert("solvent".into(), R::ZERO);
    assert_eq!(
        compile_bound_network(&pu, &binding).unwrap_err().reason,
        "equivalents are selected for an ingredient that takes none: \"solvent\" is excluded from the reaction"
    );
    binding.selected_equivalents.remove("solvent");
    binding.selected_equivalents.insert("diol".into(), q("100"));
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("outside the bound property support")
    );
}

#[test]
fn residual_water_changes_the_carrier_mass_once_and_closes_the_full_batch() {
    let (pu, mut binding) = fixture(false, I::new(R::ZERO, q("0.3")).unwrap());
    binding.conversion_a = support(R::ZERO, q("0.5"));
    binding.residual_water_by_slot_g =
        [("diol".into(), q("0.1")), ("solvent".into(), q("0.2"))].into();
    let compiled = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(compiled.water_mass_g(), q("0.36"));
    assert_eq!(compiled.excluded_mass_g()["solvent"], q("39.8"));
    let diol = compiled
        .input()
        .a()
        .iter()
        .find(|s| {
            compiled
                .species_slots()
                .get(s.name())
                .is_some_and(|name| name == "diol")
        })
        .unwrap();
    assert_eq!(diol.mass_g(), q("69.9"));
    let excluded = compiled
        .excluded_mass_g()
        .values()
        .try_fold(R::ZERO, |a, b| a.checked_add(*b))
        .unwrap();
    assert_eq!(
        compiled
            .input()
            .total_mass_g()
            .checked_add(excluded)
            .unwrap(),
        pu.batch_mass_g()
    );
    binding
        .residual_water_by_slot_g
        .insert("solvent".into(), q("0.21"));
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("outside the bound PU water support")
    );
}

#[test]
fn uncertain_residual_water_requires_an_explicit_carrier_selection_even_at_zero() {
    let (pu, mut binding) = fixture(false, I::new(R::ZERO, q("0.3")).unwrap());
    let error = compile_bound_network(&pu, &binding).unwrap_err();
    assert_eq!(error.code, fchem_elements::RefusalCode::NetworkDomain);
    assert!(
        error
            .reason
            .contains("explicit per-slot residual-water selection")
    );
    assert!(
        error
            .next_actions
            .iter()
            .any(|action| action.contains("explicit zero attribution"))
    );

    binding
        .residual_water_by_slot_g
        .insert("solvent".into(), R::ZERO);
    let selected_dry = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(
        selected_dry.binding().residual_water_by_slot_g["solvent"],
        R::ZERO
    );
    assert_eq!(selected_dry.water_mass_g(), q("0.06"));
    assert_eq!(selected_dry.excluded_mass_g()["solvent"], q("40"));
    let (exact_pu, exact_binding) = fixture(false, I::point(R::ZERO));
    let exact_dry = compile_bound_network(&exact_pu, &exact_binding).unwrap();
    assert!(exact_dry.binding().residual_water_by_slot_g.is_empty());
    assert_eq!(selected_dry.input(), exact_dry.input());

    binding.conversion_a = support(R::ZERO, q("0.5"));
    binding
        .residual_water_by_slot_g
        .insert("solvent".into(), q("0.2"));
    let selected_wet = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(selected_wet.water_mass_g(), q("0.26"));
    assert_eq!(selected_wet.excluded_mass_g()["solvent"], q("39.8"));
    let excluded = selected_wet
        .excluded_mass_g()
        .values()
        .try_fold(R::ZERO, |sum, value| sum.checked_add(*value))
        .unwrap();
    assert_eq!(
        selected_wet
            .input()
            .total_mass_g()
            .checked_add(excluded)
            .unwrap(),
        pu.batch_mass_g()
    );

    binding
        .residual_water_by_slot_g
        .insert("solvent".into(), q("0.31"));
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("outside the bound PU water support")
    );
    binding.residual_water_by_slot_g = [("invented-carrier".into(), R::ZERO)].into();
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("unknown slot")
    );
}

#[test]
fn water_connectivity_and_functionality_assignment_are_explicit() {
    let (pu, mut binding) = fixture(false, I::point(R::ZERO));
    binding.water_model = None;
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("connectivity model")
    );
    binding.water_model = Some(WaterNetworkModel::BifunctionalLinker);
    let triol = binding.functionality.remove("triol").unwrap();
    assert_eq!(
        compile_bound_network(&pu, &binding).unwrap_err().reason,
        "reactive slot \"triol\" has no functionality distribution"
    );
    // The likeliest slip: the name is misspelt.
    binding.functionality.insert("troil".into(), triol);
    assert_eq!(
        compile_bound_network(&pu, &binding).unwrap_err().reason,
        "reactive slot \"triol\" has no functionality distribution, and one is given for \"troil\", which the recipe does not have"
    );
    binding.functionality.remove("troil");
    binding.functionality.insert(
        "triol".into(),
        FunctionalityProfile::uniform(3, "source").unwrap(),
    );
    // Each ingredient that takes no functionality is named, with its own reason.
    let mut added = Vec::new();
    for (name, reason) in [
        ("cataylst", "the recipe has no ingredient \"cataylst\""),
        ("solvent", "\"solvent\" is excluded from the reaction"),
        (
            "water",
            "\"water\" is water, whose groups the network model of water already counts",
        ),
    ] {
        let profile = FunctionalityProfile::uniform(2, "source").unwrap();
        binding.functionality.insert(name.into(), profile);
        added.push((name, reason));
        let refusal = compile_bound_network(&pu, &binding).unwrap_err();
        let reasons: Vec<_> = added.iter().map(|(_, reason)| *reason).collect();
        assert_eq!(
            refusal.reason,
            format!(
                "a functionality is given for an ingredient that takes none: {}",
                reasons.join("; ")
            )
        );
        let names: Vec<_> = added.iter().map(|(name, _)| format!("{name:?}")).collect();
        let advice = format!(
            "Leave it out for {}. In this batch it belongs to \"diol\", \"iso\", \"triol\".",
            names.join(", ")
        );
        assert!(
            refusal.next_actions.contains(&advice),
            "{:?}",
            refusal.next_actions
        );
    }
    for (name, _) in added {
        binding.functionality.remove(name);
    }
    compile_bound_network(&pu, &binding).unwrap();
    binding
        .selected_equivalents
        .insert("solvent".into(), R::ONE);
    let refusal = compile_bound_network(&pu, &binding).unwrap_err();
    assert_eq!(
        refusal.reason,
        "equivalents are selected for an ingredient that takes none: \"solvent\" is excluded from the reaction"
    );
    binding.selected_equivalents.remove("solvent");
    // It has acid groups, but the recipe does not count acids. Then nobody excluded it.
    let mut acid = pu.binding().clone();
    acid.inactive.remove("solvent");
    let number = AcidNumber::new(support(q("10"), q("10"))).unwrap();
    acid.acids.insert("solvent".into(), number);
    let uncounted = compile_bound_pu(pu.formulation(), pu.batch_mass_g(), &acid).unwrap();
    let profile = FunctionalityProfile::uniform(1, "source").unwrap();
    binding.functionality.insert("solvent".into(), profile);
    assert_eq!(
        compile_bound_network(&uncounted, &binding)
            .unwrap_err()
            .reason,
        "a functionality is given for an ingredient that takes none: no reactive groups of \"solvent\" are counted in this batch"
    );
    binding.functionality.remove("solvent");
    binding
        .residual_water_by_slot_g
        .insert("water".into(), R::ZERO);
    assert!(
        compile_bound_network(&pu, &binding)
            .unwrap_err()
            .reason
            .contains("non-water ingredient")
    );
}

#[test]
fn gel_range_respects_nonbranching_and_changing_participation() {
    let (pu, mut binding) = fixture(false, I::point(R::ZERO));
    let fixed = compile_bound_network(&pu, &binding).unwrap();
    let range = fixed.assay_gel_range().unwrap();
    assert_eq!(range.lower, gel_point(fixed.input()).unwrap());
    assert_eq!(range.lower, range.upper);

    let mut assays = pu.binding().clone();
    assays.hydroxyl.insert(
        "diol".into(),
        OhNumber::new(support(R::ZERO, q("112")).with_nominal(q("111")).unwrap()).unwrap(),
    );
    let batch = compile_bound_pu(pu.formulation(), pu.batch_mass_g(), &assays).unwrap();
    let selected = compile_bound_network_at_nominals(&batch, &binding).unwrap();
    let error = selected.assay_gel_range().unwrap_err();
    assert!(error.reason.contains("changes participation"));

    binding.functionality.insert(
        "iso".into(),
        FunctionalityProfile::uniform(1, "monofunctional").unwrap(),
    );
    let capped = compile_bound_network(&pu, &binding).unwrap();
    let range = capped.assay_gel_range().unwrap();
    assert_eq!(range.lower.radicand, None);
    assert_eq!(range.upper.radicand, None);
}

#[test]
fn each_isocyanate_bin_must_hold_the_mass_of_its_own_nco_groups() {
    let (pu, mut binding) = fixture(false, I::point(R::ZERO));
    let mixed_profile = |b3_mass_fraction| {
        FunctionalityProfile::new(
            vec![
                FunctionalityBin {
                    functionality: 2,
                    number_fraction: q("1/2"),
                    mass_fraction: R::ONE.checked_sub(b3_mass_fraction).unwrap(),
                },
                FunctionalityBin {
                    functionality: 3,
                    number_fraction: q("1/2"),
                    mass_fraction: b3_mass_fraction,
                },
            ],
            "synthetic mixed isocyanate population",
        )
        .unwrap()
    };
    // The aggregate NCO assay fits the slot, but this allocation puts 60% of
    // its NCO groups in one millionth of its precursor mass.
    binding
        .functionality
        .insert("iso".into(), mixed_profile(q("1/1000000")));
    let error = compile_bound_network(&pu, &binding).unwrap_err();
    assert!(error.reason.contains("isocyanate functionality bin 3"));

    // Number weights stay fixed; a feasible mass allocation restores the
    // model without changing the total NCO assay or inventing molecular mass.
    binding
        .functionality
        .insert("iso".into(), mixed_profile(q("3/5")));
    let compiled = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(compiled.input().b().len(), 2);
    assert_eq!(
        compiled.input().side_b().group_mol(),
        a_equivalents().checked_mul(q("1.05")).unwrap()
    );

    // 60% of the NCO groups fit in 23% of the mass at the nominal
    // assay (~37.82%) but exceed it at 40%. The upper corner must refuse.
    let mut assays = pu.binding().clone();
    let nominal = assays.nco_content.input().bounds().lo();
    assays.nco_content =
        NcoContent::new(support(nominal, q("40")).with_nominal(nominal).unwrap()).unwrap();
    let batch = compile_bound_pu(pu.formulation(), pu.batch_mass_g(), &assays).unwrap();
    binding
        .functionality
        .insert("iso".into(), mixed_profile(q("0.23")));
    let selected = compile_bound_network_at_nominals(&batch, &binding).unwrap();
    let error = selected.assay_gel_range().unwrap_err();
    assert!(error.reason.contains("isocyanate functionality bin 3"));
}

#[test]
fn mixed_functionalities_separate_number_weighting_from_mass_weighting() {
    let (pu, mut binding) = fixture(false, I::point(R::ZERO));
    binding.functionality.insert(
        "diol".into(),
        FunctionalityProfile::new(
            vec![
                FunctionalityBin {
                    functionality: 2,
                    number_fraction: q("1/2"),
                    mass_fraction: q("1/5"),
                },
                FunctionalityBin {
                    functionality: 3,
                    number_fraction: q("1/2"),
                    mass_fraction: q("4/5"),
                },
            ],
            "synthetic joint population distribution",
        )
        .unwrap(),
    );
    let compiled = compile_bound_network(&pu, &binding).unwrap();
    let parts: Vec<_> = compiled
        .input()
        .a()
        .iter()
        .filter(|s| {
            compiled
                .species_slots()
                .get(s.name())
                .is_some_and(|name| name == "diol")
        })
        .collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].amount_mol(), parts[1].amount_mol());
    assert_eq!(parts[0].mass_g(), q("14"));
    assert_eq!(parts[1].mass_g(), q("56"));
    let eq = parts
        .iter()
        .try_fold(R::ZERO, |sum, s| {
            sum.checked_add(
                s.amount_mol()
                    .checked_mul(R::integer(s.functionality().into()))?,
            )
        })
        .unwrap();
    assert_eq!(eq, compiled.selected_equivalents()["diol"]);
    assert_eq!(compiled.input().side_a().group_mol(), a_equivalents());
}

#[test]
fn selected_nco_groups_fit_inside_the_isocyanate_moisture_carrier() {
    let nco_eq = a_equivalents().checked_mul(q("1.05")).unwrap();
    let iso_mass = nco_eq.checked_mul(q("111.1")).unwrap();
    let groups = nco_eq.checked_mul(q("42.017")).unwrap();
    let available = iso_mass.checked_sub(groups).unwrap();
    let (pu, mut binding) = fixture(
        false,
        I::new(R::ZERO, available.checked_add(q("0.001")).unwrap()).unwrap(),
    );
    binding.conversion_a = support(R::ZERO, R::ZERO);
    binding
        .residual_water_by_slot_g
        .insert("iso".into(), available);
    let allowed = compile_bound_network(&pu, &binding).unwrap();
    assert_eq!(allowed.input().b()[0].mass_g(), groups);
    binding
        .residual_water_by_slot_g
        .insert("iso".into(), available.checked_add(q("0.001")).unwrap());
    let refused = compile_bound_network(&pu, &binding).unwrap_err();
    assert!(refused.reason.contains("NCO"), "{}", refused.reason);
}

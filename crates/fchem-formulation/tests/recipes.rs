use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::recipe::{
    BasisScope, FormulationId, FormulationSpec, IngredientRef, LotReceipt, RecipeBasis, Role, Slot,
    SourceTier, SpecRevisionRef,
};
use std::collections::{BTreeMap, BTreeSet};

fn r(value: &str) -> Rational {
    value.parse().unwrap()
}

fn ingredient(grade: &str, revision: &str) -> IngredientRef {
    // A fixture document, not a material reference or a physical observation.
    let digest = fs_blake3::hash_domain("fchem.recipe-test.spec.v1", grade.as_bytes()).to_hex();
    IngredientRef::opaque_grade(
        "synthetic-fixture-supplier",
        grade,
        SpecRevisionRef::new(digest, revision, SourceTier::QuarantinedNoRedistribute).unwrap(),
    )
    .unwrap()
}

fn slot(grade: &str, role: Role, package: &str, stage: &str) -> Slot {
    Slot::new(ingredient(grade, "1"), role, package, stage).unwrap()
}

fn slots() -> BTreeMap<String, Slot> {
    BTreeMap::from([
        ("diol".into(), slot("diol", Role::Polyol, "A", "premix")),
        ("triol".into(), slot("triol", Role::Polyol, "A", "premix")),
        (
            "isocyanate".into(),
            slot("iso", Role::Isocyanate, "B", "combine"),
        ),
    ])
}

fn amounts(scale: i128) -> BTreeMap<String, Rational> {
    BTreeMap::from([
        ("diol".into(), Rational::integer(70 * scale)),
        ("triol".into(), Rational::integer(30 * scale)),
        ("isocyanate".into(), Rational::integer(50 * scale)),
    ])
}

fn mass_recipe() -> FormulationSpec {
    FormulationSpec::new(slots(), amounts(1), RecipeBasis::MassGrams).unwrap()
}

#[test]
fn derives_feed_package_and_stage_simplexes_with_original_basis() {
    let recipe = mass_recipe();
    assert_eq!(recipe.feed().fractions()["diol"], r("7/15"));
    assert_eq!(recipe.feed().fractions()["triol"], r("1/5"));
    assert_eq!(recipe.feed().fractions()["isocyanate"], r("1/3"));
    let package_a = &recipe.bases()[&BasisScope::Package("A".into())];
    assert_eq!(package_a.simplex().fractions()["diol"], r("7/10"));
    assert_eq!(package_a.simplex().fractions()["triol"], r("3/10"));
    assert_eq!(package_a.total(), r("100"));
    assert_eq!(package_a.source_basis(), &RecipeBasis::MassGrams);
    assert_eq!(package_a.source_amounts()["diol"], r("70"));
    assert_eq!(
        recipe.bases()[&BasisScope::Stage("premix".into())].simplex(),
        package_a.simplex()
    );
    let package_b = &recipe.bases()[&BasisScope::Package("B".into())];
    assert_eq!(package_b.simplex().fractions()["isocyanate"], Rational::ONE);
    assert_eq!(recipe.amounts(), &amounts(1));
    assert!(!recipe.admitted());
}

#[test]
fn equivalent_entry_bases_share_identity_but_keep_different_traces() {
    let mass = mass_recipe();
    let pphp_basis = RecipeBasis::Pphp {
        polyol_reference: BTreeSet::from(["diol".into(), "triol".into()]),
    };
    let pphp = FormulationSpec::new(slots(), amounts(1), pphp_basis.clone()).unwrap();
    let fractions = FormulationSpec::new(
        slots(),
        mass.feed().fractions().clone(),
        RecipeBasis::MassFraction,
    )
    .unwrap();
    assert_eq!(mass.id().unwrap(), pphp.id().unwrap());
    assert_eq!(mass.id().unwrap(), fractions.id().unwrap());
    assert_eq!(pphp.entry_basis(), &pphp_basis);
    assert_eq!(
        pphp.bases()[&BasisScope::Package("A".into())].source_basis(),
        &pphp_basis
    );
    assert_eq!(fractions.amounts()["isocyanate"], r("1/3"));
    assert_eq!(mass.amounts()["isocyanate"], r("50"));
}

#[test]
fn input_permutations_and_scaling_preserve_full_identity() {
    let original = mass_recipe();
    let expected = original.id().unwrap();
    // Deterministic 1,000-case metamorphic check over scale and insertion order.
    let mut seed = 0x91c3_ef77_4182_00c5_u64;
    for case in 0..1000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let scale = i128::from(seed % 10_000 + 1);
        let mut reordered_slots = BTreeMap::new();
        let mut reordered_amounts = BTreeMap::new();
        let source_slots = slots();
        let source_amounts = amounts(scale);
        let names = if seed & 1 == 0 {
            ["triol", "diol", "isocyanate"]
        } else {
            ["isocyanate", "triol", "diol"]
        };
        for name in names {
            reordered_slots.insert(name.into(), source_slots[name].clone());
            reordered_amounts.insert(name.into(), source_amounts[name]);
        }
        let result =
            FormulationSpec::new(reordered_slots, reordered_amounts, RecipeBasis::MassGrams)
                .unwrap();
        assert_eq!(result.id().unwrap(), expected, "case={case}, seed={seed}");
        assert_eq!(result.amounts()["diol"], Rational::integer(70 * scale));
    }
    let displayed = expected.display();
    assert!(displayed.starts_with("fchem:formulation:"));
    assert_eq!(displayed.len(), "fchem:formulation:".len() + 64);
    assert_eq!(FormulationId::parse(&displayed).unwrap(), expected);
    assert_eq!(
        FormulationId::parse(&expected.pack_safe()).unwrap(),
        expected
    );
}

#[test]
fn ingredient_revision_role_package_stage_and_fraction_each_change_identity() {
    let expected = mass_recipe().id().unwrap();
    let variants = [
        Slot::new(ingredient("diol", "2"), Role::Polyol, "A", "premix").unwrap(),
        slot("different-diol", Role::Polyol, "A", "premix"),
        slot("diol", Role::Extender, "A", "premix"),
        slot("diol", Role::Polyol, "B", "premix"),
        slot("diol", Role::Polyol, "A", "combine"),
    ];
    for replacement in variants {
        let mut changed_slots = slots();
        changed_slots.insert("diol".into(), replacement);
        let changed =
            FormulationSpec::new(changed_slots, amounts(1), RecipeBasis::MassGrams).unwrap();
        assert_ne!(changed.id().unwrap(), expected);
    }
    let mut changed_amounts = amounts(1);
    changed_amounts.insert("diol".into(), r("71"));
    let changed = FormulationSpec::new(slots(), changed_amounts, RecipeBasis::MassGrams).unwrap();
    assert_ne!(changed.id().unwrap(), expected);
}

#[test]
fn specification_hash_and_declared_tier_are_retained_and_identity_bound() {
    let grade = ingredient("diol", "1");
    let IngredientRef::OpaqueGrade(opaque) = &grade else {
        panic!("fixture is an opaque grade")
    };
    assert_eq!(opaque.supplier(), "synthetic-fixture-supplier");
    assert_eq!(opaque.grade(), "diol");
    assert_eq!(opaque.spec().revision(), "1");
    assert_eq!(opaque.spec().document_blake3().len(), 64);
    assert_eq!(opaque.spec().tier(), SourceTier::QuarantinedNoRedistribute);
    let changed_spec = SpecRevisionRef::new(
        opaque.spec().document_blake3(),
        "1",
        SourceTier::AttributedFactsBounded,
    )
    .unwrap();
    let changed =
        IngredientRef::opaque_grade(opaque.supplier(), opaque.grade(), changed_spec).unwrap();
    let mut changed_slots = slots();
    changed_slots.insert(
        "diol".into(),
        Slot::new(changed, Role::Polyol, "A", "premix").unwrap(),
    );
    assert_ne!(
        FormulationSpec::new(changed_slots, amounts(1), RecipeBasis::MassGrams)
            .unwrap()
            .id()
            .unwrap(),
        mass_recipe().id().unwrap()
    );
}

#[test]
fn lot_receipts_do_not_mutate_recipe_or_claim_resolved_composition() {
    let recipe = mass_recipe();
    let before = recipe.id().unwrap();
    let grade = recipe.slots()["diol"].ingredient().clone();
    let first = LotReceipt::new(grade.clone(), "LOT-001", None).unwrap();
    let second = LotReceipt::new(grade.clone(), "LOT-002", Some("a".repeat(64))).unwrap();
    assert_ne!(first, second);
    assert_eq!(first.ingredient(), &grade);
    assert_eq!(first.lot(), "LOT-001");
    assert_eq!(second.certificate_blake3().unwrap(), "a".repeat(64));
    assert_eq!(recipe.id().unwrap(), before);
    let refusal = grade.require_resolved_composition().unwrap_err();
    assert_eq!(refusal.code, RefusalCode::UnknownComposition);
    assert!(refusal.next_actions[0].contains("diol"));
    assert!(refusal.next_actions[0].contains("specification revision"));
}

#[test]
fn capsules_keep_core_shell_and_interval_without_inventing_structure() {
    let core = ingredient("pcm-core", "1");
    let shell = ingredient("shell", "3");
    let fraction = RationalInterval::new(r("4/5"), r("9/10")).unwrap();
    let capsule = IngredientRef::pcm_subassembly(core.clone(), shell.clone(), fraction).unwrap();
    let IngredientRef::PcmSubassembly(pcm) = &capsule else {
        panic!("expected capsule")
    };
    assert_eq!(pcm.core(), &core);
    assert_eq!(pcm.shell(), &shell);
    assert_eq!(pcm.core_mass_fraction(), fraction);
    assert_eq!(
        capsule.require_resolved_composition().unwrap_err().code,
        RefusalCode::UnknownComposition
    );
    let mut first_slots = slots();
    first_slots.insert(
        "diol".into(),
        Slot::new(capsule, Role::PcmCapsule, "A", "premix").unwrap(),
    );
    let mut second_slots = first_slots.clone();
    second_slots.insert(
        "diol".into(),
        Slot::new(
            IngredientRef::pcm_subassembly(
                core,
                shell,
                RationalInterval::new(r("4/5"), r("19/20")).unwrap(),
            )
            .unwrap(),
            Role::PcmCapsule,
            "A",
            "premix",
        )
        .unwrap(),
    );
    assert_ne!(
        FormulationSpec::new(first_slots, amounts(1), RecipeBasis::MassGrams)
            .unwrap()
            .id()
            .unwrap(),
        FormulationSpec::new(second_slots, amounts(1), RecipeBasis::MassGrams)
            .unwrap()
            .id()
            .unwrap()
    );
}

#[test]
fn typed_scopes_do_not_alias_feed_package_and_stage_names() {
    let input_slots = BTreeMap::from([("x".into(), slot("x", Role::Filler, "feed", "feed"))]);
    let recipe = FormulationSpec::new(
        input_slots,
        BTreeMap::from([("x".into(), r("1"))]),
        RecipeBasis::MassGrams,
    )
    .unwrap();
    assert_eq!(recipe.bases().len(), 3);
    assert!(recipe.bases().contains_key(&BasisScope::Feed));
    assert!(
        recipe
            .bases()
            .contains_key(&BasisScope::Package("feed".into()))
    );
    assert!(
        recipe
            .bases()
            .contains_key(&BasisScope::Stage("feed".into()))
    );
}

#[test]
fn declared_zero_group_has_no_invented_normalization() {
    let mut input_slots = slots();
    input_slots.insert("zero".into(), slot("zero", Role::Filler, "Z", "zero-stage"));
    let mut input_amounts = amounts(1);
    input_amounts.insert("zero".into(), Rational::ZERO);
    let recipe = FormulationSpec::new(input_slots, input_amounts, RecipeBasis::MassGrams).unwrap();
    assert_eq!(recipe.feed().fractions()["zero"], Rational::ZERO);
    assert!(
        !recipe
            .bases()
            .contains_key(&BasisScope::Package("Z".into()))
    );
    assert!(
        !recipe
            .bases()
            .contains_key(&BasisScope::Stage("zero-stage".into()))
    );
    assert_eq!(recipe.feed().fractions()["diol"], r("7/15"));
}

#[test]
fn refuses_mismatched_keys_nonclosure_negative_zero_and_overflow() {
    let mut wrong_keys = amounts(1);
    wrong_keys.insert("unassigned".into(), Rational::ZERO);
    let mut negative = amounts(1);
    negative.insert("diol".into(), r("-1"));
    let zeros = amounts(1)
        .into_keys()
        .map(|name| (name, Rational::ZERO))
        .collect();
    for input in [wrong_keys, negative, zeros] {
        assert_eq!(
            FormulationSpec::new(slots(), input, RecipeBasis::MassGrams)
                .unwrap_err()
                .code,
            RefusalCode::CompositionUnclosed
        );
    }
    assert_eq!(
        FormulationSpec::new(slots(), amounts(1), RecipeBasis::MassFraction)
            .unwrap_err()
            .code,
        RefusalCode::CompositionUnclosed
    );
    let mut overflow = amounts(1);
    overflow.insert("diol".into(), Rational::integer(i128::MAX));
    assert_eq!(
        FormulationSpec::new(slots(), overflow, RecipeBasis::MassGrams)
            .unwrap_err()
            .code,
        RefusalCode::Overflow
    );
}

#[test]
fn pphp_requires_present_polyols_totaling_exactly_one_hundred() {
    for names in [vec!["missing"], vec!["isocyanate"], vec!["diol"], vec![]] {
        let basis = RecipeBasis::Pphp {
            polyol_reference: names.into_iter().map(str::to_string).collect(),
        };
        assert_eq!(
            FormulationSpec::new(slots(), amounts(1), basis)
                .unwrap_err()
                .code,
            RefusalCode::CompositionUnclosed
        );
    }
}

#[test]
fn rejects_unbounded_or_ambiguous_reference_inputs() {
    for digest in ["a".repeat(16), "A".repeat(64), "g".repeat(64), "".into()] {
        assert!(SpecRevisionRef::new(digest, "1", SourceTier::QuarantinedNoRedistribute).is_err());
    }
    assert!(
        SpecRevisionRef::new("a".repeat(64), " ", SourceTier::QuarantinedNoRedistribute).is_err()
    );
    assert!(Slot::new(ingredient("diol", "1"), Role::Polyol, "", "mix").is_err());
    assert!(Slot::new(ingredient("diol", "1"), Role::Polyol, "A", "x".repeat(513)).is_err());
    assert!(LotReceipt::new(ingredient("diol", "1"), "lot", Some("abc".into())).is_err());
    assert!(
        IngredientRef::pcm_subassembly(
            ingredient("core", "1"),
            ingredient("shell", "1"),
            RationalInterval::new(r("-1/10"), r("1/2")).unwrap()
        )
        .is_err()
    );
    let mut nested = ingredient("core", "1");
    for _ in 1..8 {
        nested = IngredientRef::pcm_subassembly(
            nested,
            ingredient("shell", "1"),
            RationalInterval::point(r("4/5")),
        )
        .unwrap();
    }
    assert!(
        IngredientRef::pcm_subassembly(
            nested,
            ingredient("shell", "1"),
            RationalInterval::point(r("4/5"))
        )
        .is_err()
    );
}

#[test]
fn solids_projection_preserves_conditional_basis_and_absolute_loading() {
    let declared = BTreeMap::from([
        ("diol".into(), r("1/2")),
        ("triol".into(), r("0")),
        ("isocyanate".into(), r("1")),
    ]);
    let original = mass_recipe();
    assert!(original.nonvolatile_fractions().is_none());
    let wet = original.clone().with_solids(declared.clone()).unwrap();
    assert_eq!(wet.feed(), original.feed());
    assert_eq!(wet.nonvolatile_fractions(), Some(&declared));
    let solids = &wet.bases()[&BasisScope::Solids];
    assert_eq!(solids.source_basis(), &RecipeBasis::MassGrams);
    assert_eq!(solids.total(), r("85"));
    assert_eq!(solids.source_amounts()["diol"], r("35"));
    assert_eq!(solids.simplex().fractions()["diol"], r("7/17"));
    assert_eq!(solids.simplex().fractions()["isocyanate"], r("10/17"));
    assert_eq!(solids.simplex().fractions()["triol"], r("0"));

    let scaled = FormulationSpec::new(slots(), amounts(3), RecipeBasis::MassGrams)
        .unwrap()
        .with_solids(declared.clone())
        .unwrap();
    let pphp = FormulationSpec::new(
        slots(),
        amounts(1),
        RecipeBasis::Pphp {
            polyol_reference: BTreeSet::from(["diol".into(), "triol".into()]),
        },
    )
    .unwrap()
    .with_solids(declared.clone())
    .unwrap();
    let fraction = FormulationSpec::new(
        slots(),
        original.feed().fractions().clone(),
        RecipeBasis::MassFraction,
    )
    .unwrap()
    .with_solids(declared.clone())
    .unwrap();
    assert_eq!(fraction.bases()[&BasisScope::Solids].total(), r("17/30"));
    for recipe in [scaled, pphp, fraction] {
        assert_eq!(wet.id().unwrap(), recipe.id().unwrap());
        assert_eq!(
            solids.simplex(),
            recipe.bases()[&BasisScope::Solids].simplex()
        );
    }
    let diluted = original
        .with_solids(
            declared
                .into_iter()
                .map(|(k, v)| (k, v.checked_mul(r("1/2")).unwrap()))
                .collect(),
        )
        .unwrap();
    assert_eq!(
        diluted.bases()[&BasisScope::Solids].simplex(),
        solids.simplex()
    );
    assert_ne!(diluted.id().unwrap(), wet.id().unwrap());
}

#[test]
fn solids_require_full_slot_coverage_valid_fractions_and_positive_denominator() {
    let recipe = mass_recipe();
    for declarations in [
        vec![("diol", "1"), ("isocyanate", "1")],
        vec![("diol", "1"), ("triol", "1"), ("typo", "1")],
        vec![("diol", "0"), ("triol", "0"), ("isocyanate", "0")],
        vec![("diol", "-0.01"), ("triol", "1"), ("isocyanate", "1")],
        vec![("diol", "1.01"), ("triol", "1"), ("isocyanate", "1")],
    ] {
        let values = declarations
            .into_iter()
            .map(|(name, value)| (name.into(), r(value)))
            .collect();
        assert_eq!(
            recipe.clone().with_solids(values).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }
}

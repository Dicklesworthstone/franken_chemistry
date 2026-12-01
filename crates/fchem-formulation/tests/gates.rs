//! BD-041.08: the formulation gates, each with its planted defect (must fail) and honest control (must pass):
//! G-VV-CG0-04 exact simplex (PD-09), G-VV-CG0-03 positivity (PD-542), G-VV-CG3-07 formulation part (PD-31) and the
//! `i128` overflow check.
//!
//! What green does NOT prove: CG0-03's kinetic arm (PD-02, the BDF owners' fixture, M2); that the registry's
//! `gate_evidence` record exists (`fchem-claims.json` is not written here); or anything about realized compositions
//! (BD-554).

mod support;

use fchem_elements::Rational as R;
use fchem_formulation::basis::FEED;
use fchem_formulation::*;
use fchem_molgraph::read_smiles;
use std::collections::BTreeMap;
use std::time::Instant;
use support::{Log, fixture, q};

fn molecule(smiles: &str) -> IngredientRef {
    IngredientRef::Molecule(read_smiles(smiles).unwrap().id().unwrap())
}

fn slots(entries: &[(&str, &str)]) -> BTreeMap<String, Slot> {
    entries
        .iter()
        .map(|(name, smiles)| {
            (
                (*name).to_owned(),
                Slot::new(molecule(smiles), Role::Filler, None, None).unwrap(),
            )
        })
        .collect()
}

fn amounts(entries: &[(&str, R)]) -> BTreeMap<String, R> {
    entries
        .iter()
        .map(|(name, value)| ((*name).to_owned(), *value))
        .collect()
}

#[test]
fn pd_09_f64_mass_fractions_are_refused() {
    let started = Instant::now();
    let mut log = Log::new("gate_cg0_04.jsonl", "BD-041.08");
    // The R1 failure, unsorted f64: 0.7 + 0.2 + 0.1 = 0.9999999999999999.
    let float_sum = [0.7f64, 0.2, 0.1].iter().sum::<f64>();
    assert_ne!(float_sum, 1.0);
    let names = [("a", "O"), ("b", "CCO"), ("c", "CCCO")];
    let planted = amounts(&[
        ("a", R::from_f64_exact(0.7).unwrap()),
        ("b", R::from_f64_exact(0.2).unwrap()),
        ("c", R::from_f64_exact(0.1).unwrap()),
    ]);
    let refused =
        FormulationSpec::from_amounts(slots(&names), planted.clone(), BasisDecl::MassFraction)
            .unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    assert!(ExactSimplex::new(planted).is_err());
    log.case(
        "formulation/gate/cg0-04/planted",
        "f64 [0.7, 0.2, 0.1]",
        true,
        Some(refused.code.as_str()),
        "PD-09 refused",
        started,
    );
    // Honest control: the same composition as rationals closes exactly.
    let honest = amounts(&[("a", q("7/10")), ("b", q("1/5")), ("c", q("1/10"))]);
    let spec =
        FormulationSpec::from_amounts(slots(&names), honest, BasisDecl::MassFraction).unwrap();
    let sum = spec
        .basis(FEED)
        .unwrap()
        .fractions()
        .values()
        .try_fold(R::ZERO, |s, v| s.checked_add(*v))
        .unwrap();
    assert_eq!(sum, R::ONE);
    log.case(
        "formulation/gate/cg0-04/honest",
        "7/10, 1/5, 1/10",
        true,
        None,
        "sum exactly 1",
        started,
    );
    log.emit();
}

#[test]
fn pd_542_negative_amounts_are_refused_never_clipped() {
    let started = Instant::now();
    let mut log = Log::new("gate_cg0_03.jsonl", "BD-041.08");
    let names = [("a", "O"), ("b", "CCO")];
    let refused = FormulationSpec::from_amounts(
        slots(&names),
        amounts(&[("a", q("-1")), ("b", q("3"))]),
        BasisDecl::MassGrams,
    )
    .unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    let text = fixture("recipes/illustrative-2k-pu-a.toml").replacen(
        "amount = \"40\"",
        "amount = \"-40\"",
        1,
    );
    let file_refused = RecipeDecl::from_toml(&text)
        .and_then(|decl| decl.compile())
        .unwrap_err();
    assert_eq!(file_refused.code.as_str(), "FCHEM-ID-COMPOSITION-UNCLOSED");
    log.case(
        "formulation/gate/cg0-03/planted",
        "a=-1",
        true,
        Some(refused.code.as_str()),
        "PD-542 refused, no spec",
        started,
    );
    // Honest control: a declared zero is a valid, inert component.
    let spec = FormulationSpec::from_amounts(
        slots(&names),
        amounts(&[("a", q("0")), ("b", q("3"))]),
        BasisDecl::MassGrams,
    )
    .unwrap();
    assert_eq!(spec.basis(FEED).unwrap().fractions()["a"], R::ZERO);
    assert_eq!(spec.basis(FEED).unwrap().fractions()["b"], R::ONE);
    log.case(
        "formulation/gate/cg0-03/honest",
        "a=0",
        true,
        None,
        "zero fraction accepted",
        started,
    );
    log.emit();
}

/// Ideal mixing entropy over a component map, in units of R: −Σ x ln x (display arithmetic for the plant only).
fn mixing_entropy_over_r<K>(fractions: &BTreeMap<K, R>) -> f64 {
    fractions
        .values()
        .map(|x| x.numerator() as f64 / x.denominator() as f64)
        .filter(|x| *x > 0.0)
        .map(|x| -x * x.ln())
        .sum()
}

#[test]
fn pd_31_same_identity_slots_merge() {
    let started = Instant::now();
    let mut log = Log::new("gate_cg3_07.jsonl", "BD-041.08");
    // One ingredient (water) entered in two slots, 1:1.
    let split = FormulationSpec::from_amounts(
        slots(&[("w1", "O"), ("w2", "O")]),
        amounts(&[("w1", q("1")), ("w2", q("1"))]),
        BasisDecl::MassGrams,
    )
    .unwrap();
    let pure = FormulationSpec::from_amounts(
        slots(&[("w", "O")]),
        amounts(&[("w", q("2"))]),
        BasisDecl::MassGrams,
    )
    .unwrap();
    // Planted: identity merging skipped, each slot treated as a component, gives ΔS = R ln 2 for a pure substance.
    let per_slot = mixing_entropy_over_r(split.basis(FEED).unwrap().fractions());
    assert!(
        (per_slot - std::f64::consts::LN_2).abs() < 1e-12,
        "the plant is live: {per_slot}"
    );
    // Honest: merged by ingredient identity, the split is the pure component, bitwise.
    let merged = split.ingredient_fractions(FEED).unwrap();
    assert_eq!(merged, pure.ingredient_fractions(FEED).unwrap());
    assert_eq!(
        merged.values().copied().collect::<Vec<_>>(),
        vec![R::ONE],
        "pure endpoint recovered bitwise"
    );
    assert_eq!(mixing_entropy_over_r(&merged), 0.0);
    log.case(
        "formulation/gate/cg3-07/planted",
        "per-slot entropy",
        true,
        None,
        "R ln 2 when merging is skipped",
        started,
    );

    // The §31.5 coating with its diol split into two same-identity slots: same merged composition and same dose.
    let text = fixture("recipes/illustrative-2k-pu-a.toml");
    let start = text.find("  { name = \"polyester_diol\"").unwrap();
    let end =
        start + text[start..].find("amount = \"70\" },\n").unwrap() + "amount = \"70\" },\n".len();
    let block = &text[start..end];
    let halves = format!(
        "{}{}",
        block.replace("amount = \"70\"", "amount = \"35\""),
        block
            .replace("amount = \"70\"", "amount = \"35\"")
            .replace("\"polyester_diol\"", "\"polyester_diol_2\"")
    );
    let split_text = text.replacen(block, &halves, 1);
    let compile = |t: &str| RecipeDecl::from_toml(t).unwrap().compile().unwrap();
    let (merged_recipe, split_recipe) = (compile(&text), compile(&split_text));
    assert_eq!(
        split_recipe.spec.ingredient_fractions(FEED).unwrap(),
        merged_recipe.spec.ingredient_fractions(FEED).unwrap()
    );
    assert_eq!(
        split_recipe.spec.amounts()["hdi_trimer"],
        merged_recipe.spec.amounts()["hdi_trimer"]
    );
    for (split_balance, merged_balance) in [
        (
            &split_recipe.balance_nominal,
            &merged_recipe.balance_nominal,
        ),
        (&split_recipe.balance_range, &merged_recipe.balance_range),
    ] {
        let (s, m) = (
            split_balance.as_ref().unwrap(),
            merged_balance.as_ref().unwrap(),
        );
        assert_eq!(s.hydroxyl_equivalents, m.hydroxyl_equivalents);
        assert_eq!(s.total_active_h_equivalents, m.total_active_h_equivalents);
        assert_eq!(s.required_isocyanate_mass_g, m.required_isocyanate_mass_g);
    }
    // Zero-fraction component: inert for the other fractions and the dose; only its own slot changes the id.
    let with_zero = text.replacen(
        "  { name = \"water\"",
        "  { name = \"zz_inert\", role = \"filler\", package = \"A\", smiles = \"CCCCCCCCCCCCCCCCCCCCCC\", amount = \"0\" },\n  { name = \"water\"",
        1,
    );
    let zero = compile(&with_zero);
    assert_eq!(
        zero.spec.amounts()["hdi_trimer"],
        merged_recipe.spec.amounts()["hdi_trimer"]
    );
    for (name, fraction) in merged_recipe.spec.basis(FEED).unwrap().fractions() {
        assert_eq!(
            &zero.spec.basis(FEED).unwrap().fractions()[name],
            fraction,
            "{name}"
        );
    }
    assert_ne!(
        zero.spec.id(),
        merged_recipe.spec.id(),
        "the zero slot is still a declared slot"
    );
    log.case(
        "formulation/gate/cg3-07/honest",
        &split_text,
        true,
        None,
        "split = merged; zero inert",
        started,
    );
    log.emit();
}

#[test]
fn overflow_is_refused_and_large_recipes_within_headroom_pass() {
    let started = Instant::now();
    let mut log = Log::new("gate_overflow.jsonl", "BD-041.08");
    let names = [("a", "O"), ("b", "CCO"), ("c", "CCCO")];
    let huge = R::integer(i128::MAX / 2);
    let refused = FormulationSpec::from_amounts(
        slots(&names),
        amounts(&[("a", huge), ("b", huge), ("c", huge)]),
        BasisDecl::MassGrams,
    )
    .unwrap_err();
    assert_eq!(refused.code.as_str(), "FCHEM-NUM-OVERFLOW");
    log.case(
        "formulation/gate/overflow/planted",
        "3 x i128::MAX/2",
        true,
        Some(refused.code.as_str()),
        "refused",
        started,
    );
    // Honest: 32 slots of about 10^9 g with micro-gram resolution.
    let pool = [
        "O", "CCO", "CCCO", "CC(C)O", "OCCO", "CCCCO", "CC(=O)O", "c1ccccc1",
    ];
    let mut many_slots = BTreeMap::new();
    let mut many_amounts = BTreeMap::new();
    for index in 0..32 {
        let name = format!("s{index:02}");
        let ingredient = if index < pool.len() {
            molecule(pool[index])
        } else {
            molecule(&format!("C{}O", "C".repeat(index)))
        };
        many_slots.insert(
            name.clone(),
            Slot::new(ingredient, Role::Filler, None, None).unwrap(),
        );
        many_amounts.insert(
            name,
            R::new(1_000_000_000_000_000 + index as i128 * 7_919, 1_000_000).unwrap(),
        );
    }
    let spec =
        FormulationSpec::from_amounts(many_slots, many_amounts, BasisDecl::MassGrams).unwrap();
    let sum = spec
        .basis(FEED)
        .unwrap()
        .fractions()
        .values()
        .try_fold(R::ZERO, |s, v| s.checked_add(*v))
        .unwrap();
    assert_eq!(sum, R::ONE);
    log.case(
        "formulation/gate/overflow/honest",
        "32 slots ~1e9 g",
        true,
        None,
        "exact within headroom",
        started,
    );
    log.emit();
}

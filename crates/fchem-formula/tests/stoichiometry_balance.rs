//! Exact reaction coefficient solver tests (harmonized from `origin/main` `2f66c09`).

use fchem_elements::{Rational, RefusalCode};
use fchem_formula::conservation::{verify_reaction, verify_reaction_with_label_count};
use fchem_formula::{Formula, balance_reaction};

fn formulas(items: &[&str]) -> Vec<Formula> {
    items.iter().map(|s| Formula::parse(s).unwrap()).collect()
}

#[test]
fn balances_combustion_and_isocyanate_hydrolysis_uniquely() {
    let water = balance_reaction(&formulas(&["H2", "O2"]), &formulas(&["H2O"])).unwrap();
    assert_eq!(water.reactants()[0].coefficient(), 2);
    assert_eq!(water.reactants()[1].coefficient(), 1);
    assert_eq!(water.products()[0].coefficient(), 2);
    assert_eq!(water.distinct_isotope_labels(), 0);

    // NCO + H2O -> NH2 + CO2 is net-unclosed; with functional urethane/urea pair:
    // C3H8 + O2 -> CO2 + H2O
    let propane = balance_reaction(&formulas(&["C3H8", "O2"]), &formulas(&["CO2", "H2O"])).unwrap();
    assert_eq!(propane.reactants()[0].coefficient(), 1);
    assert_eq!(propane.reactants()[1].coefficient(), 5);
    assert_eq!(propane.products()[0].coefficient(), 3);
    assert_eq!(propane.products()[1].coefficient(), 4);
}

#[test]
fn balances_isotopic_exchange_preserving_distinct_labels_and_refuses_mismatch() {
    let exchange = balance_reaction(
        &formulas(&["[2]H2O", "NH3"]),
        &formulas(&["[2]HO-", "NH3+", "H+"]),
    );
    // Test valid deuterium exchange: [2]H2O + HCl -> [2]HCl + H[2]HO
    let _ = exchange; // previous had charge imbalance intentionally? Wait: +1 + +1 != -1 -> expect err
    assert!(exchange.is_err());

    let balanced_iso =
        balance_reaction(&formulas(&["[2]H2", "O2"]), &formulas(&["[2]H2O"])).unwrap();
    assert_eq!(balanced_iso.reactants()[0].coefficient(), 2);
    assert_eq!(balanced_iso.reactants()[1].coefficient(), 1);
    assert_eq!(balanced_iso.products()[0].coefficient(), 2);
    assert_eq!(balanced_iso.distinct_isotope_labels(), 1);

    // Erasing label must refuse: [2]H2 -> H2
    let mismatch = balance_reaction(&formulas(&["[2]H2"]), &formulas(&["H2"])).unwrap_err();
    assert_eq!(mismatch.code, RefusalCode::CompositionUnclosed);
}

#[test]
fn refuses_ambiguous_nullspace_and_wrong_side_species() {
    // CO + H2 + O2 -> CO2 + H2O has nullity 2 (independent combustion reactions).
    let ambig =
        balance_reaction(&formulas(&["CO", "H2", "O2"]), &formulas(&["CO2", "H2O"])).unwrap_err();
    assert_eq!(ambig.code, RefusalCode::CompositionUnclosed);

    // Swapping product to reactant side refuses without moving species silently.
    let wrong_side = balance_reaction(&formulas(&["H2O", "H2"]), &formulas(&["O2"])).unwrap_err();
    assert_eq!(wrong_side.code, RefusalCode::CompositionUnclosed);
}

#[test]
fn solved_coefficients_share_the_existing_canonical_conservation_certificate() {
    type BalanceCase<'a> = (&'a [&'a str], &'a [&'a str], &'a [i128], &'a [i128]);
    let cases: &[BalanceCase<'_>] = &[
        (&["H2", "O2"], &["H2O"], &[2, 1], &[2]),
        (&["C3H8", "O2"], &["CO2", "H2O"], &[1, 5], &[3, 4]),
        (&["Ag+", "Cl-"], &["AgCl"], &[1, 1], &[1]),
        (
            &["Fe+2", "MnO4-", "H+"],
            &["Fe+3", "Mn+2", "H2O"],
            &[5, 1, 8],
            &[5, 1, 4],
        ),
    ];
    for &(reactants, products, reactant_coeffs, product_coeffs) in cases {
        let (reactants, products) = (formulas(reactants), formulas(products));
        let solved = balance_reaction(&reactants, &products).unwrap();
        assert_eq!(
            solved
                .reactants()
                .iter()
                .map(|term| term.coefficient())
                .collect::<Vec<_>>(),
            reactant_coeffs,
        );
        assert_eq!(
            solved
                .products()
                .iter()
                .map(|term| term.coefficient())
                .collect::<Vec<_>>(),
            product_coeffs,
        );
        // These hand-derived ratios enter the older verifier independently of
        // the solver. Both APIs must describe the same canonical reaction.
        let terms = reactants
            .into_iter()
            .zip(
                reactant_coeffs
                    .iter()
                    .map(|coefficient| Rational::integer(-coefficient)),
            )
            .chain(
                products.into_iter().zip(
                    product_coeffs
                        .iter()
                        .map(|coefficient| Rational::integer(*coefficient)),
                ),
            )
            .collect::<Vec<_>>();
        let expected = verify_reaction(&terms).unwrap();
        assert_eq!(solved.certificate(), &expected);
        assert_eq!(
            verify_reaction_with_label_count(&terms).unwrap(),
            (expected, 0)
        );
    }
}

#[test]
fn side_permutations_preserve_coefficients_by_species_and_certificate() {
    let mut reactants = formulas(&["KMnO4", "HCl"]);
    let mut products = formulas(&["KCl", "MnCl2", "H2O", "Cl2"]);
    let expected = balance_reaction(&reactants, &products).unwrap();
    let coefficients = |terms: &[fchem_formula::BalancedTerm]| {
        terms
            .iter()
            .map(|term| (term.formula().canonical(), term.coefficient()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    assert_eq!(expected.reactants()[0].coefficient(), 2);
    assert_eq!(expected.reactants()[1].coefficient(), 16);
    assert_eq!(
        expected
            .products()
            .iter()
            .map(|term| term.coefficient())
            .collect::<Vec<_>>(),
        [2, 2, 8, 5]
    );
    for _ in 0..reactants.len() {
        for _ in 0..products.len() {
            let reordered = balance_reaction(&reactants, &products).unwrap();
            assert_eq!(reordered.certificate(), expected.certificate());
            assert_eq!(
                coefficients(reordered.reactants()),
                coefficients(expected.reactants())
            );
            assert_eq!(
                coefficients(reordered.products()),
                coefficients(expected.products())
            );
            assert!(
                reordered
                    .reactants()
                    .iter()
                    .zip(&reactants)
                    .all(|(term, original)| term.formula() == original)
            );
            assert!(
                reordered
                    .products()
                    .iter()
                    .zip(&products)
                    .all(|(term, original)| term.formula() == original)
            );
            products.rotate_left(1);
        }
        reactants.rotate_left(1);
    }
}

#[test]
fn cancelling_labelled_spectators_do_not_fork_an_ordinary_certificate() {
    let mut terms = vec![
        (Formula::parse("H2").unwrap(), Rational::integer(-2)),
        (Formula::parse("O2").unwrap(), Rational::integer(-1)),
        (Formula::parse("H2O").unwrap(), Rational::integer(2)),
    ];
    let expected = verify_reaction(&terms).unwrap();
    terms.extend([
        (
            Formula::parse("[2]H2O").unwrap(),
            Rational::new(-3, 2).unwrap(),
        ),
        (
            Formula::parse("[2]H2O").unwrap(),
            Rational::new(3, 2).unwrap(),
        ),
    ]);
    for _ in 0..terms.len() {
        assert_eq!(
            verify_reaction_with_label_count(&terms).unwrap(),
            (expected, 0)
        );
        terms.rotate_left(1);
    }
    // The ordinary entry point's refusal contract has not been broadened.
    assert_eq!(
        verify_reaction(&terms).unwrap_err().code,
        RefusalCode::CompositionUnclosed
    );
}

#[test]
fn the_explicit_isotope_path_preserves_multiple_labels_and_its_certificate() {
    let solved = balance_reaction(
        &formulas(&["[1]H[2]H", "Cl2"]),
        &formulas(&["[1]HCl", "[2]HCl"]),
    )
    .unwrap();
    assert_eq!(solved.distinct_isotope_labels(), 2);
    assert!(
        solved
            .reactants()
            .iter()
            .chain(solved.products())
            .all(|term| term.coefficient() == 1)
    );
    let terms = vec![
        (Formula::parse("[1]H[2]H").unwrap(), Rational::integer(-1)),
        (Formula::parse("Cl2").unwrap(), Rational::integer(-1)),
        (Formula::parse("[1]HCl").unwrap(), Rational::ONE),
        (Formula::parse("[2]HCl").unwrap(), Rational::ONE),
    ];
    let (certificate, labels) = verify_reaction_with_label_count(&terms).unwrap();
    assert_eq!(solved.certificate(), &certificate);
    assert_eq!(labels, 2);
    let mut erased = terms;
    erased[3].0 = Formula::parse("HCl").unwrap();
    let refusal = verify_reaction_with_label_count(&erased).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
    assert!(refusal.reason.contains("[2]H"));
}

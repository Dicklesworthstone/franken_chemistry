#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use fchem_elements::{Rational, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::balance::{BalancedReaction, MAX_BALANCE_SPECIES, balance_reaction};
use fchem_formula::conservation::verify_reaction;

fn formulas(values: &[&str]) -> Vec<Formula> {
    values
        .iter()
        .map(|value| Formula::parse(value).unwrap())
        .collect()
}

fn check(reactants: &[&str], products: &[&str], left: &[i128], right: &[i128]) -> BalancedReaction {
    let reactants = formulas(reactants);
    let products = formulas(products);
    let balance = balance_reaction(&reactants, &products).unwrap();
    assert_eq!(
        balance
            .reactants()
            .iter()
            .map(|term| term.coefficient())
            .collect::<Vec<_>>(),
        left
    );
    assert_eq!(
        balance
            .products()
            .iter()
            .map(|term| term.coefficient())
            .collect::<Vec<_>>(),
        right
    );
    for (actual, expected) in balance
        .reactants()
        .iter()
        .zip(&reactants)
        .chain(balance.products().iter().zip(&products))
    {
        assert_eq!(actual.formula(), expected);
        assert!(actual.coefficient() > 0);
    }
    let terms = reactants
        .into_iter()
        .zip(left)
        .map(|(formula, coefficient)| (formula, Rational::integer(-coefficient)))
        .chain(
            products
                .into_iter()
                .zip(right)
                .map(|(formula, coefficient)| (formula, Rational::integer(*coefficient))),
        )
        .collect::<Vec<_>>();
    assert_eq!(*balance.certificate(), verify_reaction(&terms).unwrap());
    balance
}

#[test]
fn combustion_and_multielement_balances_match_hand_reduced_integers() {
    check(&["C2H6", "O2"], &["CO2", "H2O"], &[2, 7], &[4, 6]);
    check(&["FeS2", "O2"], &["Fe2O3", "SO2"], &[4, 11], &[2, 8]);
    check(
        &["KMnO4", "HCl"],
        &["KCl", "MnCl2", "H2O", "Cl2"],
        &[2, 16],
        &[2, 2, 8, 5],
    );
}

#[test]
fn charge_row_determines_the_redox_coefficients() {
    check(
        &["MnO4-", "Fe+2", "H+"],
        &["Mn+2", "Fe+3", "H2O"],
        &[1, 5, 8],
        &[1, 5, 4],
    );
    // Elements alone permit Na+ -> Na; the charge row makes it impossible.
    let error = balance_reaction(&formulas(&["Na+"]), &formulas(&["Na"])).unwrap_err();
    assert_eq!(error.code, RefusalCode::CompositionUnclosed);
    assert!(error.reason.contains("no nonzero"));
}

#[test]
fn hydrate_and_urethane_formulas_are_balanced_without_chemical_guessing() {
    check(&["CuSO4·5H2O"], &["CuSO4", "H2O"], &[1], &[1, 5]);
    check(&["C2H3NO", "CH4O"], &["C3H7NO2"], &[1, 1], &[1]);
    let error =
        balance_reaction(&formulas(&["C2H3NO", "CH4O"]), &formulas(&["C3H6NO2"])).unwrap_err();
    assert_eq!(error.code, RefusalCode::CompositionUnclosed);
    assert!(error.reason.contains("no nonzero"));
}

fn permutations(values: &[Formula]) -> Vec<Vec<Formula>> {
    fn visit(index: usize, values: &mut [Formula], output: &mut Vec<Vec<Formula>>) {
        if index == values.len() {
            output.push(values.to_vec());
        } else {
            for next in index..values.len() {
                values.swap(index, next);
                visit(index + 1, values, output);
                values.swap(index, next);
            }
        }
    }
    let mut output = Vec::new();
    visit(0, &mut values.to_vec(), &mut output);
    output
}

fn coefficient_map(balance: &BalancedReaction) -> BTreeMap<String, i128> {
    balance
        .reactants()
        .iter()
        .chain(balance.products())
        .map(|term| (term.formula().canonical(), term.coefficient()))
        .collect()
}

#[test]
fn every_side_permutation_and_alternate_spelling_preserves_coefficients_and_certificate() {
    let reactants = formulas(&["MnO4-", "Fe+2", "H+"]);
    let products = formulas(&["Mn+2", "Fe+3", "H2O"]);
    let reference = balance_reaction(&reactants, &products).unwrap();
    for left in permutations(&reactants) {
        for right in permutations(&products) {
            let result = balance_reaction(&left, &right).unwrap();
            assert_eq!(coefficient_map(&result), coefficient_map(&reference));
            assert_eq!(result.certificate(), reference.certificate());
            assert!(
                result
                    .reactants()
                    .iter()
                    .zip(&left)
                    .all(|(term, formula)| term.formula() == formula)
            );
            assert!(
                result
                    .products()
                    .iter()
                    .zip(&right)
                    .all(|(term, formula)| term.formula() == formula)
            );
        }
    }
    let alternate = balance_reaction(
        &formulas(&["O4Mn-", "Fe+2", "H+"]),
        &formulas(&["Mn+2", "Fe+3", "OH2"]),
    )
    .unwrap();
    assert_eq!(alternate, reference);
}

#[test]
fn ambiguous_impossible_wrong_side_and_unused_species_are_distinct_refusals() {
    for (reactants, products, reason) in [
        (vec!["C", "O2"], vec!["CO", "CO2"], "dimension 2"),
        (vec!["H2"], vec!["O2"], "no nonzero"),
        (vec!["H2", "H2O"], vec!["O2"], "strictly positive sign"),
        (vec!["H2", "O2"], vec!["H2O", "CO2"], "coefficient zero"),
    ] {
        let error = balance_reaction(&formulas(&reactants), &formulas(&products)).unwrap_err();
        assert_eq!(error.code, RefusalCode::CompositionUnclosed);
        assert!(error.reason.contains(reason), "{error}");
        assert!(!error.next_actions.is_empty());
    }
}

#[test]
fn duplicates_identity_and_spectators_are_never_silently_removed() {
    for (reactants, products) in [
        (vec!["H2", "O2"], vec!["H2O", "OH2"]),
        (vec!["H2O"], vec!["OH2"]),
        (vec!["H2", "O2", "N2"], vec!["H2O", "N2"]),
    ] {
        let error = balance_reaction(&formulas(&reactants), &formulas(&products)).unwrap_err();
        assert_eq!(error.code, RefusalCode::CompositionUnclosed);
        assert!(error.reason.contains("duplicate composition"));
    }
}

#[test]
fn refused_balances_and_arithmetic_overflow_are_permutation_invariant() {
    let huge_carbon = format!("C{}", i128::MAX);
    let huge_hydrogen = format!("H{}", i128::MAX - 1);
    for (reactants, products) in [
        (vec!["C", "O2"], vec!["CO", "CO2"]),
        (vec!["H2", "H2O"], vec!["O2"]),
        (vec!["H2", "O2"], vec!["H2O", "CO2"]),
        (vec!["H2", "O2"], vec!["H2O", "OH2"]),
        (
            vec![huge_carbon.as_str(), huge_hydrogen.as_str()],
            vec!["CH"],
        ),
    ] {
        let reactants = formulas(&reactants);
        let products = formulas(&products);
        let expected = balance_reaction(&reactants, &products).unwrap_err();
        for left in permutations(&reactants) {
            for right in permutations(&products) {
                assert_eq!(balance_reaction(&left, &right).unwrap_err(), expected);
            }
        }
    }
}

#[test]
fn exact_boundary_coefficients_succeed_but_unrepresentable_scaling_refuses() {
    let product = format!("H{}O{}", i128::MAX, i128::MAX - 1);
    check(&["H", "O"], &[&product], &[i128::MAX, i128::MAX - 1], &[1]);

    let carbon = format!("C{}", i128::MAX);
    let hydrogen = format!("H{}", i128::MAX - 1);
    let error = balance_reaction(&formulas(&[&carbon, &hydrogen]), &formulas(&["CH"])).unwrap_err();
    assert_eq!(error.code, RefusalCode::Overflow);
    assert!(error.reason.contains("coefficient scaling"));

    let charge = format!("H-{}", i128::MIN.unsigned_abs());
    let error = balance_reaction(&formulas(&[&charge]), &formulas(&["H"])).unwrap_err();
    assert_eq!(error.code, RefusalCode::Overflow);
}

#[test]
fn a_positive_null_vector_never_bypasses_upstream_proof_overflow() {
    let reactant = format!("H{}", i128::MAX);
    let product = format!("H{}O", i128::MAX);
    // The primitive candidate is 2 H_MAX + O2 -> 2 H_MAX O. Elimination fits,
    // but the upstream checked proof cannot form 2 * MAX hydrogen atoms.
    let error =
        balance_reaction(&formulas(&[&reactant, "O2"]), &formulas(&[&product])).unwrap_err();
    assert_eq!(error.code, RefusalCode::Overflow);
    assert!(error.reason.starts_with("FrankenSim conservation refused:"));
}

#[test]
fn side_and_species_bounds_refuse_before_unbounded_work() {
    for (reactants, products) in [(vec![], formulas(&["H2O"])), (formulas(&["H2O"]), vec![])] {
        assert_eq!(
            balance_reaction(&reactants, &products).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }
    let reactants = (1..MAX_BALANCE_SPECIES)
        .map(|count| Formula::parse(&format!("H{count}")).unwrap())
        .collect::<Vec<_>>();
    let products = formulas(&[&format!("H{MAX_BALANCE_SPECIES}")]);
    let at_limit = balance_reaction(&reactants, &products).unwrap_err();
    assert!(at_limit.reason.contains("dimension 63"));
    let mut too_many = reactants;
    too_many.push(Formula::parse("O2").unwrap());
    let over_limit = balance_reaction(&too_many, &products).unwrap_err();
    assert_eq!(over_limit.code, RefusalCode::CompositionUnclosed);
    assert!(over_limit.reason.contains("at most 64"));
}

#[test]
fn explicit_and_unlabelled_sites_independently_constrain_the_positive_balance() {
    let exchange = check(&["H2", "[2]H2"], &["H[2]H"], &[1, 1], &[2]);
    assert_eq!(exchange.distinct_isotope_labels(), 1);
    let reordered = check(&["[2]H2", "H2"], &["[2]HH"], &[1, 1], &[2]);
    assert_eq!(exchange.certificate(), reordered.certificate());
    check(&["[2]H2", "O2"], &["[2]H2O"], &[2, 1], &[2]);
    for (left, right) in [
        ("[2]H2", "H2"),
        ("[13]C[15]N", "[15]C[13]N"),
        ("[2]H+", "[2]H"),
    ] {
        let refusal = balance_reaction(&formulas(&[left]), &formulas(&[right])).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.reason.contains("no nonzero"), "{refusal}");
    }
}

#[test]
fn isotope_axis_and_dense_cell_budgets_refuse_before_elimination() {
    let labels = |n: usize| (1..=n).map(|mass| format!("[{mass}]H")).collect::<String>();
    let many = labels(fchem_formula::conservation::MAX_REACTION_ISOTOPE_LABELS + 1);
    let err = balance_reaction(&formulas(&[&many]), &formulas(&["O"])).unwrap_err();
    assert!(err.reason.contains("budget"));
    let mut inputs: Vec<_> = (1..MAX_BALANCE_SPECIES - 1)
        .map(|n| Formula::parse(&format!("C{n}")).unwrap())
        .collect();
    inputs.push(Formula::parse(&labels(260)).unwrap());
    let err = balance_reaction(&inputs, &formulas(&["O"])).unwrap_err();
    assert!(err.reason.contains("budget"));
}

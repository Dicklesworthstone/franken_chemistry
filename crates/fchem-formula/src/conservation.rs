//! Exact reaction bookkeeping through FrankenSim's conservation verifier.
//!
//! FrankenSim proves the elemental and charge matrices. For labelled net reactions
//! this adapter also checks the exact balance of each declared nuclide label.
//! The separate balance module returns calculated coefficient candidates here for verification.

use crate::Formula;
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fs_blake3::hash_domain;
use fs_qty::chemistry::{
    ChargeVector, ChemistryError, ElementId, ElementalMatrix, ReactionId, SpeciesId,
    StoichiometricMatrix,
};
use std::collections::{BTreeMap, BTreeSet};

pub use fs_qty::chemistry::ConservationCertificate;

/// Intake bound keeps matrix preparation bounded even for untrusted requests.
pub const MAX_REACTION_TERMS: usize = 512;
/// Sparse label rows are in addition to the ordinary periodic-table rows.
pub const MAX_REACTION_ISOTOPE_LABELS: usize = 1024;
const MAX_ELEMENT_CELLS: usize = 118 * MAX_REACTION_TERMS;

/// Verify supplied signed stoichiometric coefficients exactly.
///
/// Negative coefficients denote reactants; positive coefficients denote
/// products. Equal compositions (including charge) are combined, zero terms
/// are removed, and rational coefficients are scaled to primitive integers by
/// their checked least common denominator and common numerator divisor.
/// Thus term order, duplicate splitting, and a common positive scale do not
/// change the certificate when the exact arithmetic fits `i128`.
///
/// Formula identity is composition identity, not molecular identity: two
/// isomers with the same formula are the same bookkeeping species here.
/// Each explicit (element, mass number) label must also balance. Unlabelled
/// sites are distinct from every declared mass number. Isotope existence,
/// nuclear transformations and atom-to-atom mappings are outside this proof.
///
/// # Errors
/// Returns a typed refusal for over-budget bookkeeping, a vacuous
/// reaction, overflow, or the original verifier's element/charge mismatch.
/// The certificate conveys no kinetics, physical feasibility, or colour.
pub fn verify_reaction(terms: &[(Formula, Rational)]) -> Result<ConservationCertificate> {
    Ok(verify_reaction_with_label_count(terms)?.0)
}

/// Also return the number of distinct explicit labels checked on net species.
/// A zero count preserves the original FrankenSim certificate domain exactly.
pub fn verify_reaction_with_label_count(
    terms: &[(Formula, Rational)],
) -> Result<(ConservationCertificate, usize)> {
    if terms.is_empty() || terms.len() > MAX_REACTION_TERMS {
        return Err(unclosed(
            "a reaction must contain between 1 and 512 supplied terms",
            "Supply a bounded reaction with signed exact coefficients, or verify separate reaction steps.",
        ));
    }

    let mut grouped: BTreeMap<String, (&Formula, Vec<Rational>)> = BTreeMap::new();
    for (formula, coefficient) in terms {
        grouped
            .entry(formula.canonical())
            .or_insert_with(|| (formula, Vec::new()))
            .1
            .push(*coefficient);
    }

    let mut effective = Vec::new();
    for (canonical, (formula, mut coefficients)) in grouped {
        // A fixed reduction order makes even an overflow refusal independent
        // of how the caller orders repeated composition terms.
        coefficients
            .sort_by_key(|coefficient| (coefficient.denominator(), coefficient.numerator()));
        let mut coefficient = coefficients[0];
        for next in coefficients.into_iter().skip(1) {
            coefficient = coefficient.checked_add(next)?;
        }
        if coefficient.numerator() != 0 {
            effective.push((canonical, formula, coefficient));
        }
    }
    if !effective
        .iter()
        .any(|(_, _, coefficient)| coefficient.numerator() < 0)
        || !effective
            .iter()
            .any(|(_, _, coefficient)| coefficient.numerator() > 0)
    {
        return Err(unclosed(
            "the net reaction must contain both a nonzero reactant and a nonzero product",
            "Supply negative reactant and positive product coefficients; an identity or all-zero equation is not a reaction certificate.",
        ));
    }

    let mut denominator = 1_i128;
    for (_, _, coefficient) in &effective {
        let divisor = coefficient.denominator();
        let common =
            i128::try_from(gcd(denominator as u128, divisor as u128)).map_err(|_| overflow())?;
        denominator = (denominator / common)
            .checked_mul(divisor)
            .ok_or_else(overflow)?;
    }
    let mut integers = effective
        .iter()
        .map(|(_, _, coefficient)| {
            coefficient
                .numerator()
                .checked_mul(denominator / coefficient.denominator())
                .ok_or_else(overflow)
        })
        .collect::<Result<Vec<_>>>()?;
    let common = integers
        .iter()
        .fold(0, |common, value| gcd(common, value.unsigned_abs()));
    // Both signs occur, so at least one positive value bounds the gcd by MAX.
    let common = i128::try_from(common).map_err(|_| overflow())?;
    for coefficient in &mut integers {
        *coefficient /= common;
    }

    let symbols: BTreeSet<_> = effective
        .iter()
        .flat_map(|(_, formula, _)| formula.atoms().keys().map(|atom| atom.element.symbol()))
        .collect();
    let elements = symbols
        .iter()
        .map(|symbol| ElementId::new(*symbol).map_err(from_upstream))
        .collect::<Result<Vec<_>>>()?;
    let species = effective
        .iter()
        .map(|(canonical, _, _)| {
            // The ASCII prefix meets SpeciesId's grammar even when a formula
            // writer's syntax changes. All 32 digest bytes remain in the id.
            let digest = hash_domain("fchem.formula.bookkeeping-species.v1", canonical.as_bytes());
            SpeciesId::new(format!("formula-{}", digest.to_hex())).map_err(from_upstream)
        })
        .collect::<Result<Vec<_>>>()?;
    // Upstream ElementId has an element-symbol grammar. Coalesce all isotopes
    // into real element rows and check explicit label residuals separately.
    let columns = effective.len();
    if symbols.len().saturating_mul(columns) > MAX_ELEMENT_CELLS {
        return Err(unclosed(
            "element matrix exceeds the reaction cell budget",
            "Split the verification into bounded reaction steps.",
        ));
    }
    let row_by_symbol: BTreeMap<_, _> = symbols.iter().enumerate().map(|(i, &s)| (s, i)).collect();
    let mut rows = vec![vec![0_i128; columns]; symbols.len()];
    let mut labels = BTreeMap::new();
    for (column, (_, formula, _)) in effective.iter().enumerate() {
        for (atom, &count) in formula.atoms() {
            let cell = &mut rows[row_by_symbol[atom.element.symbol()]][column];
            *cell = cell.checked_add(count).ok_or_else(overflow)?;
            if let Some(mass) = atom.isotope {
                let key = (atom.element, mass);
                if labels.len() == MAX_REACTION_ISOTOPE_LABELS && !labels.contains_key(&key) {
                    return Err(unclosed(
                        "too many distinct nuclide labels in the net reaction",
                        "Verify separate reaction steps within the explicit-label budget.",
                    ));
                }
                let residual = labels.entry(key).or_insert(0_i128);
                let signed = count.checked_mul(integers[column]).ok_or_else(overflow)?;
                *residual = residual.checked_add(signed).ok_or_else(overflow)?;
            }
        }
    }
    for (&(element, mass), &residual) in &labels {
        if residual != 0 {
            return Err(unclosed(
                format!("nuclide label [{mass}]{element} has net residual {residual}"),
                "Check the declared isotope labels and signed coefficients on both sides.",
            ));
        }
    }
    // Species identifiers commit to the full labelled formula. The reaction
    // identifier additionally commits to which verifier conventions applied.
    let reaction = if labels.is_empty() {
        "reaction"
    } else {
        "reaction-declared-isotopes-v1"
    };
    let elemental = ElementalMatrix::new(elements, species.clone(), rows).map_err(from_upstream)?;
    let stoichiometric = StoichiometricMatrix::new(
        species.clone(),
        vec![ReactionId::new(reaction).map_err(from_upstream)?],
        integers.into_iter().map(|value| vec![value]).collect(),
    )
    .map_err(from_upstream)?;
    let charge = ChargeVector::new(
        species,
        effective
            .iter()
            .map(|(_, formula, _)| formula.charge())
            .collect(),
    )
    .map_err(from_upstream)?;

    let certificate = fs_qty::chemistry::verify_conservation(&elemental, &stoichiometric, &charge)
        .map_err(from_upstream)?;
    Ok((certificate, labels.len()))
}

fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

fn unclosed(reason: impl Into<String>, next_action: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::CompositionUnclosed, reason, next_action)
}

fn overflow() -> Refusal {
    Refusal::new(
        RefusalCode::Overflow,
        "exact stoichiometric coefficient, atom count or balance exceeds i128",
        "Supply equivalent reduced coefficients that fit the bounded exact representation; do not replace the proof with floating-point tolerances.",
    )
}

fn from_upstream(error: ChemistryError) -> Refusal {
    let code = if matches!(error, ChemistryError::ArithmeticOverflow { .. }) {
        RefusalCode::Overflow
    } else {
        RefusalCode::CompositionUnclosed
    };
    Refusal::new(
        code,
        format!("FrankenSim conservation refused: {error}"),
        "Check every species formula, signed coefficient, and net charge against the specified reaction; include any omitted products or charged species.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(specification: &[(&str, i128, i128)]) -> Vec<(Formula, Rational)> {
        specification
            .iter()
            .map(|(formula, numerator, denominator)| {
                (
                    Formula::parse(formula).unwrap(),
                    Rational::new(*numerator, *denominator).unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn balanced_urethane_step_passes_and_missing_hydrogen_refuses() {
        // Methyl isocyanate + methanol -> methyl N-methylcarbamate.
        let balanced = terms(&[("C2H3NO", -1, 1), ("CH4O", -1, 1), ("C3H7NO2", 1, 1)]);
        verify_reaction(&balanced).unwrap();
        let defective = terms(&[("C2H3NO", -1, 1), ("CH4O", -1, 1), ("C3H6NO2", 1, 1)]);
        let refusal = verify_reaction(&defective).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.to_string().contains('H'));
    }

    #[test]
    fn charge_is_checked_even_when_elements_balance() {
        let refusal = verify_reaction(&terms(&[("Na+", -1, 1), ("Na", 1, 1)])).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.to_string().contains("charge"));
    }

    #[test]
    fn rational_scale_and_permutation_preserve_the_certificate() {
        let integer = terms(&[("H2", -2, 1), ("O2", -1, 1), ("H2O", 2, 1)]);
        let fractional = terms(&[("OH2", 1, 1), ("O2", -1, 2), ("H2", -1, 1)]);
        let expected = verify_reaction(&integer).unwrap();
        assert_eq!(verify_reaction(&fractional).unwrap(), expected);
        let mut reordered = integer;
        for _ in 0..reordered.len() {
            reordered.rotate_left(1);
            assert_eq!(verify_reaction(&reordered).unwrap(), expected);
        }
        reordered.reverse();
        assert_eq!(verify_reaction(&reordered).unwrap(), expected);
    }

    #[test]
    fn duplicate_splitting_spectators_and_zero_terms_are_inert() {
        let expected =
            verify_reaction(&terms(&[("H2", -2, 1), ("O2", -1, 1), ("H2O", 2, 1)])).unwrap();
        let duplicated = terms(&[
            ("H2", -1, 1),
            ("O2", -1, 1),
            ("OH2", 1, 1),
            ("H2O", 1, 1),
            ("H2", -1, 1),
            ("N2", -3, 1),
            ("N2", 3, 1),
            ("He", 0, 1),
        ]);
        assert_eq!(verify_reaction(&duplicated).unwrap(), expected);
    }

    #[test]
    fn vacuous_and_one_sided_reactions_refuse() {
        for equation in [
            vec![],
            terms(&[("H2", -1, 1), ("H2", 1, 1)]),
            terms(&[("H2", 1, 1)]),
        ] {
            assert_eq!(
                verify_reaction(&equation).unwrap_err().code,
                RefusalCode::CompositionUnclosed
            );
        }
    }

    #[test]
    fn too_many_distinct_labels_and_aggregate_count_overflow_refuse() {
        let many: String = (1..=MAX_REACTION_ISOTOPE_LABELS + 1)
            .map(|mass| format!("[{mass}]H"))
            .collect();
        let equation = terms(&[(&many, -1, 1), ("H", 1, 1)]);
        let err = verify_reaction(&equation).unwrap_err();
        assert_eq!(err.code, RefusalCode::CompositionUnclosed);
        assert!(err.reason.contains("too many distinct nuclide labels"));
        let large = format!("H{}[2]H", i128::MAX);
        let err = verify_reaction(&terms(&[(&large, -1, 1), ("H", 1, 1)])).unwrap_err();
        assert_eq!(err.code, RefusalCode::Overflow);
    }

    #[test]
    fn isotope_labels_are_never_erased_to_certify_conservation() {
        let refusal = verify_reaction(&terms(&[("[2]H2", -1, 1), ("H2", 1, 1)])).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::CompositionUnclosed);
        assert!(refusal.to_string().contains("nuclide"));
    }

    #[test]
    fn denominator_and_proof_overflow_are_typed() {
        let equation = terms(&[
            ("H2", -1, i128::MAX),
            ("O2", -1, i128::MAX - 1),
            ("H2O", 1, 1),
        ]);
        assert_eq!(
            verify_reaction(&equation).unwrap_err().code,
            RefusalCode::Overflow
        );

        let huge = format!("H{}", i128::MAX);
        let equation = terms(&[(&huge, -2, 1), ("H", 1, 1)]);
        assert_eq!(
            verify_reaction(&equation).unwrap_err().code,
            RefusalCode::Overflow
        );
    }
}

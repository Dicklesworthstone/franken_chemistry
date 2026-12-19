//! Exact reaction bookkeeping through FrankenSim's conservation verifier (BD-034.04; G-VV-CG0-01).
//!
//! This module prepares the canonical matrices; it does not reimplement their
//! proof, solve for coefficients, or grant scientific authority. A successful
//! certificate proves element and charge conservation only. It is an exact
//! algebraic fact, not an admitted claim: `Verified` is minted only by
//! `fchem-admit` (BD-050), and this crate mints no colour.

use crate::Formula;
use crate::matrix::{CompositionMatrix, FormulaId, upstream};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use fs_blake3::hash_domain;
use fs_qty::chemistry::{
    ChargeVector, ChemistryError, ElementId, ElementalMatrix, ReactionId, SpeciesId,
    StoichiometricMatrix,
};
use std::collections::{BTreeMap, BTreeSet};

pub use fs_qty::chemistry::ConservationCertificate;

pub mod crnt;

/// Intake bound keeps matrix preparation bounded even for untrusted requests.
pub const MAX_REACTION_TERMS: usize = 512;
/// Bound on the reactions in one set.
pub const MAX_REACTIONS: usize = 512;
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
/// Polymers are balanced at functional-group level (for example `NCO` + `OH`
/// -> `NHCOO`); a number-average quantity is never rounded into a count.
/// Isotope-bearing terms refuse because this adapter has no nuclide-balance
/// proof. It never erases an isotope label to claim that it was conserved.
///
/// # Errors
/// Returns a typed refusal for unsupported isotope bookkeeping, a vacuous
/// reaction, overflow, or the original verifier's element/charge mismatch,
/// with the unbalanced element named.
/// The certificate conveys no kinetics, physical feasibility, or colour.
pub fn verify_reaction(terms: &[(Formula, Rational)]) -> Result<ConservationCertificate> {
    verify_reaction_set(&[terms])
}

/// Verify a set of reactions over one shared species basis: `A·N = 0` and `zᵀ·N = 0`, with `A` the element-by-species
/// matrix, `N` one LCM-scaled primitive integer column per reaction (`reaction-0000`, `reaction-0001`, … in the
/// caller's reaction order) and `z` the charges. Species order is canonical, so permuting terms or species within a
/// reaction never changes the certificate.
///
/// # Errors
/// As [`verify_reaction`], for the first reaction that refuses; an empty or oversized set refuses.
pub fn verify_reaction_set<R: AsRef<[(Formula, Rational)]>>(
    reactions: &[R],
) -> Result<ConservationCertificate> {
    if reactions.is_empty() || reactions.len() > MAX_REACTIONS {
        return Err(unclosed(
            format!("a reaction set must contain between 1 and {MAX_REACTIONS} reactions"),
            "Supply a bounded set of reactions, or verify it in parts.",
        ));
    }
    let mut columns = Vec::with_capacity(reactions.len());
    let mut basis: BTreeMap<FormulaId, Formula> = BTreeMap::new();
    for reaction in reactions {
        let column = primitive_column(reaction.as_ref())?;
        for (id, (formula, _)) in &column {
            basis.entry(*id).or_insert_with(|| formula.clone());
        }
        columns.push(column);
    }
    let formulas: Vec<Formula> = basis.into_values().collect();
    let matrix = CompositionMatrix::build(&formulas)?;
    let species = matrix.species_ids()?;
    let rows = matrix
        .species()
        .iter()
        .map(|(id, _)| {
            columns
                .iter()
                .map(|column| column.get(id).map_or(0, |(_, coefficient)| *coefficient))
                .collect()
        })
        .collect();
    let reaction_ids = (0..reactions.len())
        .map(|index| ReactionId::new(format!("reaction-{index:04}")).map_err(upstream))
        .collect::<Result<Vec<_>>>()?;
    let stoichiometric =
        StoichiometricMatrix::new(species, reaction_ids, rows).map_err(upstream)?;
    fs_qty::chemistry::verify_conservation(
        &matrix.elemental_matrix()?,
        &stoichiometric,
        &matrix.charge_vector()?,
    )
    .map_err(from_verifier)
}

/// One reaction's terms grouped by composition, net zeros removed, scaled to primitive integers.
fn primitive_column(terms: &[(Formula, Rational)]) -> Result<BTreeMap<FormulaId, (Formula, i128)>> {
    if terms.is_empty() || terms.len() > MAX_REACTION_TERMS {
        return Err(unclosed(
            "a reaction must contain between 1 and 512 supplied terms",
            "Supply a bounded reaction with signed exact coefficients, or verify separate reaction steps.",
        ));
    }

    let mut grouped: BTreeMap<FormulaId, (&Formula, Vec<Rational>)> = BTreeMap::new();
    for (formula, coefficient) in terms {
        if formula.atoms().keys().any(|atom| atom.isotope.is_some()) {
            return Err(unclosed(
                "isotope-bearing reactions require a nuclide-conservation adapter; element balance alone cannot certify isotope closure",
                "Retain the isotope labels and supply an isotope-aware conservation proof; do not replace labelled atoms with natural-abundance elements.",
            ));
        }
        grouped
            .entry(formula.id())
            .or_insert_with(|| (formula, Vec::new()))
            .1
            .push(*coefficient);
    }

    let mut effective = Vec::new();
    for (id, (formula, mut coefficients)) in grouped {
        let coefficient = sum_duplicate_coefficients(&mut coefficients)?;
        if coefficient.numerator() != 0 {
            effective.push((id, formula, coefficient));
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
    Ok(effective
        .into_iter()
        .zip(integers)
        .map(|((id, formula, _), integer)| (id, (formula.clone(), integer)))
        .collect())
}

/// Verify a reaction while preserving and checking explicit isotope labels separately alongside
/// FrankenSim element and charge conservation (harmonized from `2f66c09`).
///
/// Each explicit `(element, mass_number)` label must balance independently; unlabelled sites
/// never merge with labelled ones. Returns `(certificate, distinct_label_count)`.
/// Ordinary reactions use [`verify_reaction`]'s canonical species basis and certificate, so
/// solving coefficients and then verifying them does not create two identities for the same balance.
/// Cancelling labelled spectators also leave an ordinary net reaction's certificate unchanged.
pub fn verify_reaction_with_label_count(
    terms: &[(Formula, Rational)],
) -> Result<(ConservationCertificate, usize)> {
    if terms.is_empty() || terms.len() > MAX_REACTION_TERMS {
        return Err(unclosed(
            "a reaction must contain between 1 and 512 supplied terms",
            "Supply a bounded reaction with signed exact coefficients, or verify separate reaction steps.",
        ));
    }
    if terms
        .iter()
        .all(|(formula, _)| formula.atoms().keys().all(|atom| atom.isotope.is_none()))
    {
        return verify_reaction(terms).map(|certificate| (certificate, 0));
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
        let coefficient = sum_duplicate_coefficients(&mut coefficients)?;
        if coefficient.numerator() != 0 {
            effective.push((canonical, formula, coefficient));
        }
    }
    if effective
        .iter()
        .all(|(_, formula, _)| formula.atoms().keys().all(|atom| atom.isotope.is_none()))
    {
        let ordinary = effective
            .into_iter()
            .map(|(_, formula, coefficient)| (formula.clone(), coefficient))
            .collect::<Vec<_>>();
        return verify_reaction(&ordinary).map(|certificate| (certificate, 0));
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
        .map(|symbol| ElementId::new(*symbol).map_err(from_verifier))
        .collect::<Result<Vec<_>>>()?;
    let species = effective
        .iter()
        .map(|(canonical, _, _)| {
            let digest = hash_domain("fchem.formula.bookkeeping-species.v1", canonical.as_bytes());
            SpeciesId::new(format!("formula-{}", digest.to_hex())).map_err(from_verifier)
        })
        .collect::<Result<Vec<_>>>()?;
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
    let reaction = if labels.is_empty() {
        "reaction"
    } else {
        "reaction-declared-isotopes-v1"
    };
    let elemental = ElementalMatrix::new(elements, species.clone(), rows).map_err(from_verifier)?;
    let stoichiometric = StoichiometricMatrix::new(
        species.clone(),
        vec![ReactionId::new(reaction).map_err(from_verifier)?],
        integers.into_iter().map(|value| vec![value]).collect(),
    )
    .map_err(from_verifier)?;
    let charge = ChargeVector::new(
        species,
        effective
            .iter()
            .map(|(_, formula, _)| formula.charge())
            .collect(),
    )
    .map_err(from_verifier)?;

    let certificate = fs_qty::chemistry::verify_conservation(&elemental, &stoichiometric, &charge)
        .map_err(from_verifier)?;
    Ok((certificate, labels.len()))
}

/// Aggregate duplicate-species coefficients after cancelling opposing signs.
///
/// Pairing opposite signs first avoids overflowing through a same-sign partial sum
/// when the actual net coefficient fits the exact representation. Sorting each
/// partition makes both the result and any genuine overflow independent of input
/// permutation. No floating-point approximation or term dropping is permitted.
fn sum_duplicate_coefficients(coefficients: &mut [Rational]) -> Result<Rational> {
    coefficients.sort_by_key(|value| (value.denominator(), value.numerator()));
    let mut negatives = coefficients.iter().copied().filter(|v| v.is_negative());
    let mut positives = coefficients.iter().copied().filter(|v| !v.is_negative());
    let mut total = Rational::ZERO;
    loop {
        match (negatives.next(), positives.next()) {
            (None, None) => break,
            (Some(negative), Some(positive)) => {
                total = total.checked_add(negative.checked_add(positive)?)?;
            }
            (Some(negative), None) => total = total.checked_add(negative)?,
            (None, Some(positive)) => total = total.checked_add(positive)?,
        }
    }
    Ok(total)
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
        "exact stoichiometric coefficient scaling exceeds i128",
        "Supply equivalent reduced coefficients that fit the bounded exact representation; do not replace the proof with floating-point tolerances.",
    )
}

/// The verifier's refusal, with the unbalanced element named first when there is one (CG0-01).
fn from_verifier(error: ChemistryError) -> Refusal {
    match &error {
        ChemistryError::ElementImbalance {
            element,
            reaction,
            residual,
        } => Refusal::new(
            RefusalCode::CompositionUnclosed,
            format!(
                "element {element} does not balance in {reaction}: exact residual {residual} (FrankenSim conservation refused: {error})"
            ),
            format!(
                "Check the {element} count of every species and every signed coefficient in {reaction}; include any omitted product."
            ),
        ),
        _ => upstream(error),
    }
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
    fn duplicate_cancellation_avoids_spurious_intermediate_overflow() {
        let expected =
            verify_reaction(&terms(&[("H2", -2, 1), ("O2", -1, 1), ("H2O", 2, 1)])).unwrap();
        let huge = i128::MAX;
        let mut equation = terms(&[
            ("H2", -huge, 1),
            ("H2", -huge, 1),
            ("H2", huge, 1),
            ("H2", huge - 2, 1),
            ("O2", -1, 1),
            ("H2O", 2, 1),
        ]);
        for _ in 0..equation.len() {
            assert_eq!(verify_reaction(&equation).unwrap(), expected);
            equation.rotate_left(1);
        }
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

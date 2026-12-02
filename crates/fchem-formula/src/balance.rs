//! Unique positive reaction coefficients from exact element and charge balance.
//!
//! Elimination constructs a candidate only. Every successful result carries the
//! unchanged FrankenSim conservation verifier's certificate, not a claim about
//! reaction feasibility, thermodynamics, kinetics, or scientific admission.

use crate::Formula;
use crate::conservation::{ConservationCertificate, MAX_REACTION_ISOTOPE_LABELS, verify_reaction};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use std::collections::BTreeSet;

/// Total number of caller-declared reactants and products accepted by the solver.
pub const MAX_BALANCE_SPECIES: usize = 64;
/// Maximum checked rational operations during elimination of one request.
pub const MAX_BALANCE_OPERATIONS: usize = 1_000_000;
/// Dense rational cells including charge. All 118 unlabelled elements at the
/// full species cap fit, while isotope-rich requests stay bounded.
pub const MAX_BALANCE_CELLS: usize = 16_384;

/// A declared composition and its strictly positive primitive integer coefficient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalancedTerm {
    formula: Formula,
    coefficient: i128,
}

impl BalancedTerm {
    pub fn formula(&self) -> &Formula {
        &self.formula
    }

    pub const fn coefficient(&self) -> i128 {
        self.coefficient
    }
}

/// An immutable exact balance, with each side retained in the caller's order.
///
/// The positive coefficients jointly have greatest common divisor one. The
/// certificate binds their signed form (negative reactants, positive products)
/// in the verifier's canonical composition order. It confers no colour or grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalancedReaction {
    reactants: Vec<BalancedTerm>,
    products: Vec<BalancedTerm>,
    certificate: ConservationCertificate,
    distinct_isotope_labels: usize,
}

impl BalancedReaction {
    pub fn reactants(&self) -> &[BalancedTerm] {
        &self.reactants
    }

    pub fn products(&self) -> &[BalancedTerm] {
        &self.products
    }

    /// Distinct declared nuclide labels whose counts enter the balance.
    pub const fn distinct_isotope_labels(&self) -> usize {
        self.distinct_isotope_labels
    }

    pub const fn certificate(&self) -> &ConservationCertificate {
        &self.certificate
    }
}

struct Column<'a> {
    canonical: String,
    formula: &'a Formula,
    reactant: bool,
    original_index: usize,
}

/// Find the unique strictly positive primitive integer balance on declared sides.
///
/// Separate rows for each (element, optional mass number) and charge are reduced with checked exact `Rational` arithmetic.
/// Formula columns are sorted before elimination, so input permutations preserve
/// both the coefficient mapping and any arithmetic refusal. No floating tolerance,
/// free-parameter choice, species omission, or automatic side change is allowed.
///
/// A one-dimensional nullspace is required. Formula identity is composition and
/// charge identity: duplicate compositions, even alternate spellings or spectators
/// across both sides, refuse. Each explicit isotope and the unlabelled population
/// of its element have independent balance equations.
///
/// # Errors
/// Refuses empty sides, more than [`MAX_BALANCE_SPECIES`] total species, duplicates,
/// excessive distinct labels or matrix cells, ambiguous or nonpositive balances, work-limit
/// exhaustion, or checked `i128` overflow. Every candidate is passed to
/// [`verify_reaction`]; its refusal is propagated and no partial balance escapes.
pub fn balance_reaction(reactants: &[Formula], products: &[Formula]) -> Result<BalancedReaction> {
    if reactants.is_empty()
        || products.is_empty()
        || reactants.len() > MAX_BALANCE_SPECIES
        || products.len() > MAX_BALANCE_SPECIES - reactants.len()
    {
        return Err(unclosed(
            "balancing requires nonempty reactant and product sides with at most 64 total species",
            "Declare both sides of one bounded reaction; split a larger reaction network into specified steps.",
        ));
    }

    let mut columns: Vec<_> = reactants
        .iter()
        .enumerate()
        .map(|(index, formula)| (true, index, formula))
        .chain(
            products
                .iter()
                .enumerate()
                .map(|(index, formula)| (false, index, formula)),
        )
        .map(|(reactant, original_index, formula)| Column {
            canonical: formula.canonical(),
            formula,
            reactant,
            original_index,
        })
        .collect();
    columns.sort_by(|left, right| left.canonical.cmp(&right.canonical));

    if let Some(pair) = columns
        .windows(2)
        .find(|pair| pair[0].canonical == pair[1].canonical)
    {
        return Err(unclosed(
            format!(
                "duplicate composition {} occurs in the declared reaction",
                pair[0].canonical
            ),
            "Declare each composition once on one side. Remove explicitly identified spectators before balancing; formula bookkeeping cannot distinguish isomers or certify an identity reaction.",
        ));
    }

    let mut atoms = BTreeSet::new();
    let mut distinct_isotope_labels = 0;
    // Reserve the final row for charge before allocating the dense matrix.
    let max_atom_rows = MAX_BALANCE_CELLS / columns.len() - 1;
    for atom in columns
        .iter()
        .flat_map(|column| column.formula.atoms().keys())
    {
        if atoms.insert(*atom) {
            if atom.isotope.is_some() {
                distinct_isotope_labels += 1;
            }
            if atoms.len() > max_atom_rows || distinct_isotope_labels > MAX_REACTION_ISOTOPE_LABELS
            {
                return Err(unclosed(
                    "declared atom classes exceed the balance matrix or nuclide-label budget",
                    "Supply a smaller independently specified step while retaining every isotope label.",
                ));
            }
        }
    }
    let mut matrix = Vec::with_capacity(atoms.len() + 1);
    for atom in atoms {
        matrix.push(
            columns
                .iter()
                .map(|column| {
                    signed(
                        *column.formula.atoms().get(&atom).unwrap_or(&0),
                        column.reactant,
                    )
                })
                .collect::<Result<Vec<_>>>()?,
        );
    }
    matrix.push(
        columns
            .iter()
            .map(|column| signed(column.formula.charge(), column.reactant))
            .collect::<Result<Vec<_>>>()?,
    );

    let pivots = reduce(&mut matrix, columns.len())?;
    let nullity = columns.len() - pivots.len();
    if nullity == 0 {
        return Err(unclosed(
            "the declared atom-count and charge equations admit no nonzero stoichiometric balance",
            "Check the species formulas, charges, and reaction products against the intended reaction; balancing cannot supply omitted chemistry.",
        ));
    }
    if nullity != 1 {
        return Err(unclosed(
            format!(
                "the conservation nullspace has dimension {nullity}; coefficient ratios are ambiguous"
            ),
            "Specify which independent reaction is intended or supply independently justified coefficients to verify_reaction; no arbitrary combination is selected.",
        ));
    }
    let free = (0..columns.len())
        .find(|column| !pivots.contains(column))
        .ok_or_else(|| {
            unclosed(
                "no free coefficient remains after exact elimination",
                "Check the declared reaction species and sides.",
            )
        })?;
    let mut ratios = vec![Rational::ZERO; columns.len()];
    ratios[free] = Rational::ONE;
    for (row, column) in pivots.iter().enumerate() {
        ratios[*column] = matrix[row][free].checked_neg()?;
    }
    if let Some((column, _)) = columns
        .iter()
        .zip(&ratios)
        .find(|(_, value)| value.is_zero())
    {
        return Err(unclosed(
            format!(
                "the unique balance gives declared species {} coefficient zero",
                column.canonical
            ),
            "Confirm whether the unused species belongs in this reaction and explicitly revise the species list; the solver never drops a declared participant.",
        ));
    }
    if ratios.iter().any(|value| value.is_negative()) {
        return Err(unclosed(
            "the unique coefficient ratios do not have one strictly positive sign on the declared sides",
            "Check which species are reactants and products; the solver never moves a species across the reaction or treats a negative amount as a participant.",
        ));
    }

    let coefficients = primitive_integers(&ratios)?;
    let signed_terms = columns
        .iter()
        .zip(&coefficients)
        .map(|(column, coefficient)| {
            Ok((
                column.formula.clone(),
                signed(*coefficient, column.reactant)?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    // Candidate construction is not the proof. Do not return without this check,
    // even if elimination found a positive exact null vector.
    let certificate = verify_reaction(&signed_terms)?;

    let mut reactant_coefficients = vec![0; reactants.len()];
    let mut product_coefficients = vec![0; products.len()];
    for (column, coefficient) in columns.iter().zip(coefficients) {
        if column.reactant {
            reactant_coefficients[column.original_index] = coefficient;
        } else {
            product_coefficients[column.original_index] = coefficient;
        }
    }
    let terms = |formulas: &[Formula], coefficients: Vec<i128>| {
        formulas
            .iter()
            .cloned()
            .zip(coefficients)
            .map(|(formula, coefficient)| BalancedTerm {
                formula,
                coefficient,
            })
            .collect()
    };
    Ok(BalancedReaction {
        reactants: terms(reactants, reactant_coefficients),
        products: terms(products, product_coefficients),
        certificate,
        distinct_isotope_labels,
    })
}

fn signed(value: i128, reactant: bool) -> Result<Rational> {
    let value = Rational::integer(value);
    if reactant {
        value.checked_neg()
    } else {
        Ok(value)
    }
}

fn reduce(matrix: &mut [Vec<Rational>], column_count: usize) -> Result<Vec<usize>> {
    let mut pivots = Vec::new();
    let mut work_remaining = MAX_BALANCE_OPERATIONS;
    for column in 0..column_count {
        let row = pivots.len();
        let Some(next) = (row..matrix.len()).find(|index| !matrix[*index][column].is_zero()) else {
            continue;
        };
        matrix.swap(row, next);
        let divisor = matrix[row][column];
        for value in matrix[row].iter_mut().skip(column) {
            spend(&mut work_remaining, 1)?;
            *value = value.checked_div(divisor)?;
        }
        let normalized = matrix[row].clone();
        for (other_index, other) in matrix.iter_mut().enumerate() {
            if other_index == row || other[column].is_zero() {
                continue;
            }
            let factor = other[column];
            for (value, pivot_value) in other.iter_mut().zip(&normalized).skip(column + 1) {
                if !pivot_value.is_zero() {
                    spend(&mut work_remaining, 2)?;
                    *value = value.checked_sub(factor.checked_mul(*pivot_value)?)?;
                }
            }
            other[column] = Rational::ZERO;
        }
        pivots.push(column);
        if pivots.len() == matrix.len() {
            break;
        }
    }
    Ok(pivots)
}

fn spend(remaining: &mut usize, operations: usize) -> Result<()> {
    *remaining = remaining.checked_sub(operations).ok_or_else(|| unclosed(
        "exact reaction balancing exceeds its arithmetic-work limit",
        "Split the declared reaction network into smaller independently specified steps; no approximate balance is substituted.",
    ))?;
    Ok(())
}

fn primitive_integers(ratios: &[Rational]) -> Result<Vec<i128>> {
    let mut denominator = 1_i128;
    for value in ratios {
        let common = gcd(denominator, value.denominator());
        denominator = (denominator / common)
            .checked_mul(value.denominator())
            .ok_or_else(overflow)?;
    }
    let mut values = ratios
        .iter()
        .map(|value| {
            value
                .numerator()
                .checked_mul(denominator / value.denominator())
                .ok_or_else(overflow)
        })
        .collect::<Result<Vec<_>>>()?;
    let common = values.iter().copied().fold(0, gcd);
    for value in &mut values {
        *value /= common;
    }
    Ok(values)
}

// Every caller supplies nonnegative inputs; denominators and coefficients are positive.
fn gcd(mut left: i128, mut right: i128) -> i128 {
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
        "primitive stoichiometric coefficient scaling exceeds i128",
        "Use a bounded exact reaction representation or explicitly specified smaller reaction steps; do not round coefficients or weaken conservation with a tolerance.",
    )
}

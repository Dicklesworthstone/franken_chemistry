//! `ExactSimplex`: exact nonnegative fractions on one commanded basis, Σ = 1 exactly, else refused (§31.1; G-VV-CG0-04,
//! CG0-03; BD-041.02). pphp is a ratio basis, never a simplex: [`ExactSimplex::from_pphp`] derives the feed simplex
//! from it and records the step. A non-unit sum or a negative amount refuses `FCHEM-ID-COMPOSITION-UNCLOSED` and is
//! never normalized or clipped; an `i128` overflow refuses `FCHEM-NUM-OVERFLOW` (OPEN-SUB-06), with no bigint fallback.
//!
//! The f64 view is derived for display only ([`ExactSimplex::f64_view`]); nothing reads it back.

use crate::MAX_SLOTS;
use crate::units::{invalid, label, nonnegative};
use fchem_elements::{Rational, Result};
use std::collections::{BTreeMap, BTreeSet};

pub mod feasibility;

/// Exact fractions on one commanded basis; construction never repairs a bad sum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSimplex(BTreeMap<String, Rational>);
impl ExactSimplex {
    pub fn new(fractions: BTreeMap<String, Rational>) -> Result<Self> {
        validate_amounts(&fractions)?;
        Self::from_validated_amounts(fractions)
    }

    pub(crate) fn from_validated_amounts(fractions: BTreeMap<String, Rational>) -> Result<Self> {
        let sum = fractions
            .values()
            .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))?;
        if sum != Rational::ONE {
            return Err(invalid(
                format!("mass fractions must sum to exactly one; received {sum}"),
                "Correct the fractions, or declare masses/pphp and explicitly derive a feed basis.",
            ));
        }
        Ok(Self(fractions))
    }
    pub(crate) fn from_validated_unit_sum(fractions: BTreeMap<String, Rational>) -> Self {
        debug_assert_eq!(
            fractions
                .values()
                .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))
                .ok(),
            Some(Rational::ONE)
        );
        Self(fractions)
    }
    pub fn fractions(&self) -> &BTreeMap<String, Rational> {
        &self.0
    }
    /// A derived binary64 view for display. It is never an input to any exact operation.
    pub fn f64_view(&self) -> BTreeMap<String, f64> {
        self.0
            .iter()
            .map(|(name, value)| {
                (
                    name.clone(),
                    value.numerator() as f64 / value.denominator() as f64,
                )
            })
            .collect()
    }
    /// Normalize commanded masses on an explicitly declared basis, not measured masses.
    pub fn from_masses(masses: BTreeMap<String, Rational>) -> Result<SimplexDerivation> {
        derive_simplex(masses, AmountBasis::MassGrams)
    }
    /// Reference slots must sum to exactly 100; pphp is never a simplex.
    pub fn from_pphp(
        parts: BTreeMap<String, Rational>,
        polyol_reference: BTreeSet<String>,
    ) -> Result<SimplexDerivation> {
        validate_amounts(&parts)?;
        if polyol_reference.is_empty() || polyol_reference.len() > MAX_SLOTS {
            return Err(invalid(
                "pphp needs a nonempty bounded polyol reference",
                "Name the polyol slots whose parts total 100.",
            ));
        }
        let mut sum = Rational::ZERO;
        for name in &polyol_reference {
            let amount = parts.get(name).ok_or_else(|| {
                invalid(
                    format!("pphp reference slot {name:?} is absent"),
                    "Declare every polyol reference slot and its commanded parts.",
                )
            })?;
            sum = sum.checked_add(*amount)?;
        }
        if sum != Rational::integer(100) {
            return Err(invalid(
                format!("pphp polyol reference totals {sum}, not 100"),
                "Express amounts as parts per hundred of the declared polyol slot set.",
            ));
        }
        derive_simplex(parts, AmountBasis::Pphp { polyol_reference })
    }
}
pub(crate) fn validate_amounts(amounts: &BTreeMap<String, Rational>) -> Result<()> {
    if amounts.is_empty() || amounts.len() > MAX_SLOTS {
        return Err(invalid(
            format!("a commanded composition needs 1..={MAX_SLOTS} slots"),
            "Supply a bounded nonempty list of named commanded amounts.",
        ));
    }
    for (name, value) in amounts {
        label(name, "slot name")?;
        nonnegative(*value, name)?;
    }
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmountBasis {
    MassGrams,
    Pphp { polyol_reference: BTreeSet<String> },
}
/// An explicit change of commanded basis with its exact inputs retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimplexDerivation {
    pub source_basis: AmountBasis,
    pub source_amounts: BTreeMap<String, Rational>,
    pub total: Rational,
    pub feed: ExactSimplex,
}
pub(crate) fn derive_simplex(
    amounts: BTreeMap<String, Rational>,
    basis: AmountBasis,
) -> Result<SimplexDerivation> {
    validate_amounts(&amounts)?;
    let total = amounts
        .values()
        .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))?;
    if total.is_zero() {
        return Err(invalid(
            "all commanded amounts are zero",
            "Declare at least one positive commanded amount.",
        ));
    }
    let fractions: Result<BTreeMap<_, _>> = amounts
        .iter()
        .map(|(name, value)| Ok((name.clone(), value.checked_div(total)?)))
        .collect();
    Ok(SimplexDerivation {
        source_basis: basis,
        source_amounts: amounts,
        total,
        feed: ExactSimplex::from_validated_amounts(fractions?)?,
    })
}

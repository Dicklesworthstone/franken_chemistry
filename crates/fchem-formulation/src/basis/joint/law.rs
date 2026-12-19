//! A probability law over a joint support, built only from its receipt (§31.8, ADR-090, INV-DATA-90).

use super::expression::{Values, Var};
use super::support::{JointSupport, RealizationPoint, Relation};
use super::{invalid, require_text};
use crate::{FormulationResult, Rational};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_DRAWS: usize = 4096;

/// Draws of every variable together, each with its positive count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointSample {
    pub source: String,
    pub draws: Vec<(RealizationPoint, u32)>,
}

/// A mean and a covariance from a named source. They fix two moments and no shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Covariance {
    pub source: String,
    pub mean: Values,
    /// One entry per pair, with the smaller variable first. A missing pair is zero.
    pub entries: BTreeMap<(Var, Var), Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LawReceipt {
    Sample(JointSample),
    Covariance(Covariance),
}

/// A law checked against the support it describes. Bounds alone never make one:
///
/// ```compile_fail,E0308
/// use fchem_formulation::basis::joint::{EnclosureReceipt, JointLaw, JointSupport};
/// fn law(support: &JointSupport, bounds: EnclosureReceipt) -> JointLaw {
///     JointLaw::new(support, bounds).unwrap()
/// }
/// ```
///
/// Its receipt cannot be swapped for an unchecked one either:
///
/// ```compile_fail,E0451
/// use fchem_formulation::basis::joint::{JointLaw, LawReceipt};
/// fn law(receipt: LawReceipt) -> JointLaw {
///     JointLaw { receipt }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointLaw {
    receipt: LawReceipt,
}

impl JointLaw {
    /// Refuses a receipt that breaks a condition every law on this support meets. The conditions on a covariance are
    /// necessary, not sufficient.
    pub fn new(support: &JointSupport, receipt: LawReceipt) -> FormulationResult<Self> {
        match &receipt {
            LawReceipt::Sample(sample) => check_sample(support, sample)?,
            LawReceipt::Covariance(covariance) => check_covariance(support, covariance)?,
        }
        Ok(Self { receipt })
    }

    pub fn receipt(&self) -> &LawReceipt {
        &self.receipt
    }

    pub fn source(&self) -> &str {
        match &self.receipt {
            LawReceipt::Sample(sample) => &sample.source,
            LawReceipt::Covariance(covariance) => &covariance.source,
        }
    }
}

fn check_sample(support: &JointSupport, sample: &JointSample) -> FormulationResult<()> {
    require_text(&sample.source, "sample source")?;
    if !(1..=MAX_DRAWS).contains(&sample.draws.len()) {
        return Err(invalid(
            format!("a joint sample needs 1 to {MAX_DRAWS} draws"),
            "Supply the recorded draws.",
        ));
    }
    let mut labels = BTreeSet::new();
    for (draw, count) in &sample.draws {
        require_text(&draw.label, "draw label")?;
        if *count == 0 || !labels.insert(&draw.label) || !support.contains(&draw.values)? {
            return Err(invalid(
                format!(
                    "draw {:?} is repeated, has no count or lies outside the joint support",
                    draw.label
                ),
                "Give each draw its own label, a positive count and one supported value per variable.",
            ));
        }
    }
    Ok(())
}

fn check_covariance(support: &JointSupport, law: &Covariance) -> FormulationResult<()> {
    require_text(&law.source, "covariance source")?;
    if !support.contains(&law.mean)? {
        return Err(invalid(
            "the mean lies outside the joint support",
            "Give the mean of every variable, inside the bounds and constraints.",
        ));
    }
    if let Some((a, b)) = law.entries.keys().find(|(a, b)| {
        a > b || !support.boxes().contains_key(a) || !support.boxes().contains_key(b)
    }) {
        return Err(invalid(
            format!("covariance entry ({a}, {b}) is out of order or uses an undeclared variable"),
            "List each pair once, smaller variable first, over the support's variables.",
        ));
    }
    let entry = |a: &Var, b: &Var| {
        let pair = if a <= b { (a, b) } else { (b, a) };
        law.entries
            .get(&(pair.0.clone(), pair.1.clone()))
            .copied()
            .unwrap_or(Rational::ZERO)
    };
    // A quantity confined to [lo, hi] with mean m has variance at most (hi - m)(m - lo).
    for (var, range) in support.boxes() {
        let mean = law.mean[var];
        let most = range
            .hi()
            .checked_sub(mean)?
            .checked_mul(mean.checked_sub(range.lo())?)?;
        if entry(var, var) > most {
            return Err(invalid(
                format!("the variance of {var} exceeds {most}, the most its bounds and mean allow"),
                "Widen the bounds if values can fall outside them, or correct the variance.",
            ));
        }
    }
    // The same limit holds for a constrained sum, which lies between its least value over the bounds and the
    // constraint's bound. An equality leaves it no room at all.
    for constraint in support.constraints() {
        let [mut spread, mut mean, mut least] = [Rational::ZERO; 3];
        for (a, x) in &constraint.terms {
            let range = support.boxes()[a];
            let end = if x.is_negative() {
                range.hi()
            } else {
                range.lo()
            };
            mean = mean.checked_add(x.checked_mul(law.mean[a])?)?;
            least = least.checked_add(x.checked_mul(end)?)?;
            for (b, y) in &constraint.terms {
                spread = spread.checked_add(x.checked_mul(*y)?.checked_mul(entry(a, b))?)?;
            }
        }
        let next =
            "Supply the covariance of the constrained variables, including their correlation.";
        if constraint.relation == Relation::Equal {
            if !spread.is_zero() {
                return Err(invalid(
                    "the covariance lets an equality constraint vary",
                    next,
                ));
            }
            continue;
        }
        let most = constraint
            .bound
            .checked_sub(mean)?
            .checked_mul(mean.checked_sub(least)?)?;
        if spread > most {
            return Err(invalid(
                format!(
                    "a constrained sum has variance {spread}, but its limit and mean allow at most {most}"
                ),
                next,
            ));
        }
    }
    let variables: BTreeSet<&Var> = law.entries.keys().flat_map(|(a, b)| [a, b]).collect();
    let matrix = variables
        .iter()
        .map(|&a| variables.iter().map(|&b| entry(a, b)).collect())
        .collect();
    if positive_semidefinite(matrix)? {
        Ok(())
    } else {
        Err(invalid(
            "the covariance is not positive semidefinite, so no law has it",
            "Check the signs and sizes of the entries against their source.",
        ))
    }
}

/// Exact symmetric elimination. A semidefinite matrix has no negative pivot, and a zero pivot only in a zero row.
fn positive_semidefinite(mut m: Vec<Vec<Rational>>) -> FormulationResult<bool> {
    for k in 0..m.len() {
        let pivot = m[k][k];
        if pivot.is_negative() || pivot.is_zero() && m[k][k..].iter().any(|value| !value.is_zero())
        {
            return Ok(false);
        }
        if pivot.is_zero() {
            continue;
        }
        let row = m[k].clone();
        for lower in m.iter_mut().skip(k + 1) {
            let factor = lower[k].checked_div(pivot)?;
            if factor.is_zero() {
                continue;
            }
            for (value, above) in lower.iter_mut().zip(&row).skip(k) {
                *value = value.checked_sub(factor.checked_mul(*above)?)?;
            }
        }
    }
    Ok(true)
}

//! The feasible set of one batch: a box per variable and linear constraints between them (§31.8, INV-DATA-90).

use super::expression::{Boxes, Values, Var};
use super::{invalid, require_text};
use crate::{FormulationResult, Rational, RationalInterval};
use std::collections::BTreeMap;

pub const MAX_VARIABLES: usize = 256;
pub const MAX_CONSTRAINTS: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    AtMost,
    Equal,
}

/// `sum(coefficient * variable) <= bound`, or `= bound`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearConstraint {
    pub terms: BTreeMap<Var, Rational>,
    pub relation: Relation,
    pub bound: Rational,
}

/// A labelled choice of every variable. It is one answer, never an estimate of the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RealizationPoint {
    pub label: String,
    pub values: Values,
}

/// Boxes and linear constraints over every variable, with one point that satisfies them all. The point proves the set
/// is not empty, so no bound on it holds vacuously. It is not a nominal and carries no probability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointSupport {
    boxes: Boxes,
    constraints: Vec<LinearConstraint>,
    witness: Values,
}

fn check_physical(var: &Var, range: RationalInterval) -> FormulationResult<()> {
    let (allowed, rule) = match var {
        Var::Weighed(_) | Var::Extent(_) => (range.lo() >= Rational::ZERO, "cannot be negative"),
        Var::Scale(_) => (range.lo() > Rational::ZERO, "must stay positive"),
        Var::Retained(_) => (
            range.lo() >= Rational::ZERO && range.hi() <= Rational::ONE,
            "must lie in [0, 1]",
        ),
        Var::Offset(_) | Var::Input(_) => (true, ""),
    };
    if allowed {
        Ok(())
    } else {
        Err(invalid(
            format!("{var} {rule}, but its bounds are {range}"),
            "Correct the declared bounds.",
        ))
    }
}

impl JointSupport {
    /// Independent bounds, with no constraint between variables.
    pub fn boxed(boxes: Boxes) -> FormulationResult<Self> {
        let witness = boxes
            .iter()
            .map(|(var, range)| (var.clone(), range.lo()))
            .collect();
        Self::new(boxes, Vec::new(), witness)
    }

    /// Bounds, linear constraints and a point that satisfies all of them.
    pub fn new(
        boxes: Boxes,
        constraints: Vec<LinearConstraint>,
        witness: Values,
    ) -> FormulationResult<Self> {
        if boxes.len() > MAX_VARIABLES || constraints.len() > MAX_CONSTRAINTS {
            return Err(invalid(
                format!(
                    "the support exceeds {MAX_VARIABLES} variables or {MAX_CONSTRAINTS} constraints"
                ),
                "Keep only the variables and constraints the streams and the law use.",
            ));
        }
        for (var, range) in &boxes {
            require_text(var.name(), "variable name")?;
            check_physical(var, *range)?;
        }
        for constraint in &constraints {
            let zero = constraint.terms.values().any(|value| value.is_zero());
            let unknown = constraint
                .terms
                .keys()
                .find(|var| !boxes.contains_key(*var));
            if constraint.terms.is_empty() || zero || unknown.is_some() {
                return Err(invalid(
                    format!(
                        "a constraint is empty, has a zero coefficient or uses an undeclared variable ({})",
                        unknown.map_or("none".to_owned(), ToString::to_string)
                    ),
                    "State each constraint over declared variables with nonzero coefficients.",
                ));
            }
        }
        let support = Self {
            boxes,
            constraints,
            witness,
        };
        if !support.contains(&support.witness)? {
            return Err(invalid(
                "the witness does not satisfy the support, so the support may be empty",
                "Supply one value per variable that meets every bound and constraint together.",
            ));
        }
        Ok(support)
    }

    pub fn boxes(&self) -> &Boxes {
        &self.boxes
    }

    pub fn constraints(&self) -> &[LinearConstraint] {
        &self.constraints
    }

    pub fn witness(&self) -> &Values {
        &self.witness
    }

    /// Whether one value per variable meets every bound and every constraint at once.
    pub fn contains(&self, values: &Values) -> FormulationResult<bool> {
        Ok(values.keys().eq(self.boxes.keys())
            && self
                .boxes
                .iter()
                .all(|(var, range)| range.contains(values[var]))
            && self.satisfies_constraints(values)?)
    }

    /// The constraints alone, for a point already known to lie in the box.
    pub(super) fn satisfies_constraints(&self, values: &Values) -> FormulationResult<bool> {
        for constraint in &self.constraints {
            let mut sum = Rational::ZERO;
            for (var, coefficient) in &constraint.terms {
                sum = sum.checked_add(coefficient.checked_mul(values[var])?)?;
            }
            let met = match constraint.relation {
                Relation::AtMost => sum <= constraint.bound,
                Relation::Equal => sum == constraint.bound,
            };
            if !met {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

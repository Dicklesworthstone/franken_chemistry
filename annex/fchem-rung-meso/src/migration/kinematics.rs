//! Explicit fixed-domain approximation and its swelling-related error floor.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use super::text_present;

/// Fixed thickness, no advection, with a sourced support for volume ratio J.
///
/// `relative_error_bound` is max |1 - J(0)/J(t)| over the supplied support, the
/// dilution omitted by a fixed mesh (§16.4). It is an error floor to report,
/// not a bound on all model discrepancy or proof of a physical swelling history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedDomain {
    initial_j: Rational,
    j_support: RationalInterval,
    max_relative_strain: Rational,
    relative_error_bound: Rational,
    source: String,
}

fn refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::TransportKinematics,
        reason,
        "Declare a positive J(0), the entire supported J(t) history and its allowed fixed-domain strain bound. Use a moving-domain transport model beyond that bound; measuring thickness or volume uptake constrains J(t).",
    )
}

impl FixedDomain {
    pub fn new(
        initial_j: Rational,
        j_support: RationalInterval,
        max_relative_strain: Rational,
        source: String,
    ) -> Result<Self> {
        if initial_j <= Rational::ZERO
            || j_support.lo() <= Rational::ZERO
            || initial_j < j_support.lo()
            || initial_j > j_support.hi()
            || max_relative_strain < Rational::ZERO
            || max_relative_strain >= Rational::ONE
        {
            return Err(refusal(
                "fixed-domain kinematics require positive J support including J(0), and an allowed relative strain in [0, 1)",
            ));
        }
        text_present(&source, "fixed-domain kinematic source").map_err(|e| refusal(e.reason))?;
        // J(0)/J is monotone. Both deviations are nonnegative because the
        // declared history contains the initial state.
        let contraction = initial_j
            .checked_div(j_support.lo())?
            .checked_sub(Rational::ONE)?;
        let expansion = Rational::ONE.checked_sub(initial_j.checked_div(j_support.hi())?)?;
        let relative_error_bound = contraction.max(expansion);
        if relative_error_bound > max_relative_strain {
            return Err(refusal(format!(
                "fixed-domain dilution error {relative_error_bound} exceeds the declared bound {max_relative_strain}"
            )));
        }
        Ok(Self {
            initial_j,
            j_support,
            max_relative_strain,
            relative_error_bound,
            source,
        })
    }

    pub fn initial_j(&self) -> Rational {
        self.initial_j
    }
    pub fn j_support(&self) -> RationalInterval {
        self.j_support
    }
    pub fn max_relative_strain(&self) -> Rational {
        self.max_relative_strain
    }
    pub fn relative_error_bound(&self) -> Rational {
        self.relative_error_bound
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

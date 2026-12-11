//! Conditional gel-threshold envelopes for two finite-support moment families.
//!
//! Family A and B are combined only under the caller's explicit Cartesian-family
//! premise and fixed sourced group ratio. Mass/functionality correlations within
//! each family remain in its polymer ambiguity set. No nonlinear sol or strand
//! observable is optimised by evaluating only the polytope vertices.

use crate::{domain, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Refusal, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_polymer::{Code, ExactMomentBounds, MwdAmbiguitySet, MwdMoment};
use fs_ivl::Interval;

/// Squared threshold extrema are exact; square roots are outward enclosures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GelThresholdRange {
    /// Every member has zero branching factor and no finite threshold.
    NoBranching,
    Finite {
        squared: RationalInterval,
        root: Interval,
    },
    /// Some members have no finite threshold. The finite thresholds have this
    /// exact lower bound and no finite upper bound as branching tends to zero.
    UnboundedAbove {
        squared_lower: Rational,
        root_lower: Interval,
    },
}

/// Quantification over the declared Cartesian model support, not physical proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GelSetVerdict {
    NoMember,
    SomeMembers,
    EveryMember,
}

/// A conditional ideal-network result retaining both set identities and premises.
#[derive(Clone, Debug, PartialEq)]
pub struct AmbiguityGelPoint {
    pub side_a: ExactMomentBounds,
    pub side_b: ExactMomentBounds,
    pub group_ratio: QuantityInput,
    pub cartesian_premise: String,
    pub branching_factor: RationalInterval,
    pub threshold: GelThresholdRange,
    pub maximum_conversion_a: Rational,
    /// Reaching the critical point does not itself imply positive gel.
    pub threshold_reachable: GelSetVerdict,
    pub positive_gel_at_maximum: GelSetVerdict,
}

impl AmbiguityGelPoint {
    pub const COLOUR: &'static str = "Estimated";
    pub const ADMITTED: bool = false;
    pub const METHOD: &'static str = "exact-moment-product-with-outward-root";

    /// Classify strictly positive ideal gel at an exact declared A conversion.
    pub fn positive_gel_at(&self, conversion: Rational) -> Result<GelSetVerdict> {
        if conversion < Rational::ZERO || conversion > self.maximum_conversion_a {
            return Err(domain(
                "conversion is outside the common stoichiometric interval",
                "Supply A conversion between zero and min(1, N_B/N_A) under the declared fixed group ratio.",
            ));
        }
        classify(self.branching_factor, conversion, true)
    }
}

fn classify(
    branching: RationalInterval,
    conversion: Rational,
    strict: bool,
) -> Result<GelSetVerdict> {
    let square = conversion.checked_mul(conversion)?;
    let lo = branching.lo().checked_mul(square)?;
    let hi = branching.hi().checked_mul(square)?;
    let (none, every) = if strict {
        (hi <= Rational::ONE, lo > Rational::ONE)
    } else {
        (hi < Rational::ONE, lo >= Rational::ONE)
    };
    Ok(if none {
        GelSetVerdict::NoMember
    } else if every {
        GelSetVerdict::EveryMember
    } else {
        GelSetVerdict::SomeMembers
    })
}

fn group_bounds(set: &MwdAmbiguitySet) -> Result<ExactMomentBounds> {
    set.moment_bounds(MwdMoment::GroupFunctionality)
        .map_err(|refusal| match refusal.code {
            Code::Exact(code) => Refusal {
                code,
                reason: refusal.reason,
                next_actions: refusal.next_actions,
            },
            _ => domain(
                refusal.reason,
                "Supply a sourced positive group-count lower bound for every member before requesting network gel bounds.",
            ),
        })
}

/// Bound ideal Flory–Stockmayer gel thresholds over two declared finite families.
///
/// `group_ratio` is N_A/N_B, strictly positive and exact for all members. If only
/// separate family evidence is available, the explicit Cartesian premise is an
/// outer relaxation, and its every/some/no verdicts concern that declared model.
pub fn gel_point_over_sets(
    a: &MwdAmbiguitySet,
    b: &MwdAmbiguitySet,
    group_ratio: QuantityInput,
    cartesian_premise: impl Into<String>,
) -> Result<AmbiguityGelPoint> {
    let ratio = group_ratio.bounds();
    if matches!(group_ratio.kind(), InputKind::Command)
        || ratio.lo() <= Rational::ZERO
        || ratio.lo() != ratio.hi()
    {
        return Err(domain(
            "ambiguity gel bounds require one sourced exact positive A/B group ratio",
            "Declare the common N_A/N_B ratio; a varying ratio needs a joint stoichiometry model and is not replaced by a midpoint.",
        ));
    }
    let cartesian_premise = cartesian_premise.into();
    if cartesian_premise.trim().is_empty() || cartesian_premise.len() > 4096 {
        return Err(domain(
            "a bounded nonblank Cartesian-family premise is required",
            "State why the two family sets may be combined independently, or label their Cartesian product as an outer relaxation.",
        ));
    }
    let side_a = group_bounds(a)?;
    let side_b = group_bounds(b)?;
    let one = RationalInterval::point(Rational::ONE);
    let branching_factor = side_a
        .bounds
        .checked_sub(one)?
        .checked_mul(side_b.bounds.checked_sub(one)?)?
        .checked_mul(ratio)?;
    let threshold = if branching_factor.hi().is_zero() {
        GelThresholdRange::NoBranching
    } else {
        let squared_lower = Rational::ONE.checked_div(branching_factor.hi())?;
        if branching_factor.lo().is_zero() {
            GelThresholdRange::UnboundedAbove {
                squared_lower,
                root_lower: rational_enclosure(squared_lower).sqrt(),
            }
        } else {
            let squared_upper = Rational::ONE.checked_div(branching_factor.lo())?;
            GelThresholdRange::Finite {
                squared: RationalInterval::new(squared_lower, squared_upper)?,
                root: Interval::new(
                    rational_enclosure(squared_lower).lo(),
                    rational_enclosure(squared_upper).hi(),
                )
                .sqrt(),
            }
        }
    };
    let maximum_conversion_a = Rational::ONE.min(Rational::ONE.checked_div(ratio.lo())?);
    let threshold_reachable = classify(branching_factor, maximum_conversion_a, false)?;
    let positive_gel_at_maximum = classify(branching_factor, maximum_conversion_a, true)?;
    Ok(AmbiguityGelPoint {
        side_a,
        side_b,
        group_ratio,
        cartesian_premise,
        branching_factor,
        threshold,
        maximum_conversion_a,
        threshold_reachable,
        positive_gel_at_maximum,
    })
}

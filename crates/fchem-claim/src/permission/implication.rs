//! The implication rules IR-1…IR-4, exactly (§6.4; BD-450.05). No other implication exists.
//!
//! - IR-1: any grant → `PriorUse`, always ([`super::GrantSet::authorize`] answers a `SeedPrior` request from any held
//!   grant with basis IR-1).
//! - IR-2 ([`order_pair`]): two absolute predictive intervals admitted under one joint guarantee, or two `Verified`
//!   enclosures (GR-7) under one pinned convention and applicability predicate → an ordering of that pair only, iff
//!   the simultaneous intervals are disjoint. Marginal intervals are combined by a union bound: a joint 95 % for two
//!   needs each at 97.5 %, z = 2.2414 ([`Z_PAIR_JOINT_95`]); at ±1 K (95 %) error disjointness needs a separation of
//!   at least 2.29 K, so a pair 0.1 K apart inherits no order.
//! - IR-3 ([`super::ContrastGrant::order_anchor_and_edit`]): a `ContrastGrant` for edit e from anchor A → an ordering
//!   of A and the edited candidate iff the band excludes zero.
//! - IR-4 ([`super::ThresholdGrant::decide`], [`super::ThresholdDecision::revalidate`]): a `ThresholdGrant` at t with
//!   margin m → a decision at t′ iff the same admitted interval clears t′ by the margin; a moved threshold re-derives
//!   the decision and otherwise invalidates it.
//!
//! A `RankGrant` never implies a contrast or threshold grant (a +100 K common offset keeps Kendall τ = 1 at 100 K
//! absolute error), and a `ContrastGrant` never implies a `ThresholdGrant` on anchor + delta without GR-4 or GR-8.
//! Every refusal here is `FCHEM-CLM-NO-IMPLICATION` (a kind no rule derives) or `FCHEM-CLM-PERMISSION-EXCEEDED` (a
//! held grant used outside its scope).

use super::UsePermission;
use super::types::{
    ContrastGrant, ContrastPurpose, GrantBasis, VerifiedEnclosure, exceeded, no_implication,
};
use crate::budget::CompiledBudget;
use crate::claim::ClaimId;
use crate::refs::JointGuaranteeRef;
use crate::refusal::{Refusal, RefusalCode, Result};

/// Φ⁻¹(0.975): the two-sided 95 % marginal half-width in standard deviations.
pub const Z_MARGINAL_95: f64 = 1.959_963_984_540_053_4;
/// Φ⁻¹(0.9875): each of two intervals at 97.5 %, so the pair holds jointly at ≥ 95 % by the union bound (§6.4: z =
/// 2.2414).
pub const Z_PAIR_JOINT_95: f64 = 2.241_402_727_604_946_4;

/// The simultaneous half-width of one interval of an IR-2 pair at joint 95 %, widened outward by four ulps so binary64
/// rounding can only withhold an order, never grant one.
pub fn simultaneous_half_width(sigma: f64) -> f64 {
    Z_PAIR_JOINT_95 * sigma * (1.0 + 4.0 * f64::EPSILON)
}

/// An absolute predictive interval admitted under a joint guarantee (a Gaussian predictive law: centre and standard
/// uncertainty). K-PROMO admits it and is deny-all at M0 (D-005): no public constructor exists, and this crate's test
/// fixture stands in for the live admission (BD-075, BD-136).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdmittedPrediction {
    pub(crate) claim: ClaimId,
    pub(crate) centre: f64,
    pub(crate) sigma: f64,
    pub(crate) guarantee: JointGuaranteeRef,
}

impl AdmittedPrediction {
    pub fn claim(&self) -> ClaimId {
        self.claim
    }

    /// The simultaneous interval at joint 95 % for a pair.
    pub fn simultaneous(&self) -> (f64, f64) {
        let h = simultaneous_half_width(self.sigma);
        (self.centre - h, self.centre + h)
    }

    /// Standard uncertainty read by IR-2 (`BD-452.06`).
    pub fn sigma(&self) -> f64 {
        self.sigma
    }

    /// Replace `sigma` directly from a [`CompiledBudget`]'s `StandardUncertainty` bucket without
    /// recomputing uncertainty (`BD-452.06`). Refuses `UnstatedUncertainty` if `budget` is `NoClaim`.
    pub fn with_compiled_budget(mut self, budget: &CompiledBudget) -> Result<Self> {
        if budget.is_no_claim() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "GR-0: compiled budget has Unstated uncertainty (NoClaim) for IR-2 interval",
                "State finite uncertainty for every load-bearing source before invoking IR-2.",
            ));
        }
        let sd = budget.standard_sd().ok_or_else(|| {
            no_implication(
                UsePermission::Rank,
                "compiled budget has no StandardUncertainty bucket for IR-2 simultaneous interval",
            )
        })?;
        self.sigma = sd;
        Ok(self)
    }
}

/// IR-2 over two admitted predictions whose standard uncertainties are read directly from their
/// [`CompiledBudget`]s (`BD-452.06`; neither side recomputes uncertainty).
pub fn order_pair_with_budgets(
    a: &AdmittedPrediction,
    budget_a: &CompiledBudget,
    b: &AdmittedPrediction,
    budget_b: &CompiledBudget,
) -> Result<PairOrder> {
    if !budget_a.output_unit.exact_unit_eq(&budget_b.output_unit) {
        return Err(Refusal::new(
            RefusalCode::UnitSensitivity,
            format!(
                "IR-2 compiled budget unit mismatch: `{}` (scale {:?}) vs `{}` (scale {:?}); never coerced",
                budget_a.output_unit.symbol(),
                budget_a.output_unit.scale_ratio(),
                budget_b.output_unit.symbol(),
                budget_b.output_unit.scale_ratio()
            ),
            "Compile both IR-2 prediction budgets in the exact same output unit before ordering.",
        ));
    }
    let pa = (*a).with_compiled_budget(budget_a)?;
    let pb = (*b).with_compiled_budget(budget_b)?;
    order_pair(
        IntervalEvidence::Predictive(&pa),
        IntervalEvidence::Predictive(&pb),
    )
}

/// One side of an IR-2 request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntervalEvidence<'a> {
    Predictive(&'a AdmittedPrediction),
    Enclosure(VerifiedEnclosure),
}

impl IntervalEvidence<'_> {
    fn claim(&self) -> ClaimId {
        match self {
            Self::Predictive(p) => p.claim,
            Self::Enclosure(e) => e.claim,
        }
    }
}

/// An ordering of one pair, and the rule it rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairOrder {
    higher: ClaimId,
    lower: ClaimId,
    basis: GrantBasis,
}

impl PairOrder {
    pub fn higher(&self) -> ClaimId {
        self.higher
    }

    pub fn lower(&self) -> ClaimId {
        self.lower
    }

    pub fn basis(&self) -> GrantBasis {
        self.basis
    }
}

/// IR-3's ordering of an anchor and its edited candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditOrder {
    EditedAbove,
    EditedBelow,
}

fn disjoint_order(
    a: ClaimId,
    (alo, ahi): (f64, f64),
    b: ClaimId,
    (blo, bhi): (f64, f64),
) -> Option<PairOrder> {
    if ahi < blo {
        Some(PairOrder {
            higher: b,
            lower: a,
            basis: GrantBasis::Ir2,
        })
    } else if bhi < alo {
        Some(PairOrder {
            higher: a,
            lower: b,
            basis: GrantBasis::Ir2,
        })
    } else {
        None
    }
}

/// IR-2: order the pair iff its simultaneous intervals are disjoint (closed intervals: touching ones overlap).
pub fn order_pair(a: IntervalEvidence<'_>, b: IntervalEvidence<'_>) -> Result<PairOrder> {
    if a.claim() == b.claim() {
        return Err(no_implication(
            UsePermission::Rank,
            "a pair needs two claims",
        ));
    }
    let order = match (a, b) {
        (IntervalEvidence::Predictive(pa), IntervalEvidence::Predictive(pb)) => {
            if pa.guarantee != pb.guarantee {
                return Err(no_implication(
                    UsePermission::Rank,
                    "the two predictive intervals are not admitted under one joint guarantee (IR-2)",
                ));
            }
            if !(pa.sigma.is_finite() && pb.sigma.is_finite() && pa.sigma >= 0.0 && pb.sigma >= 0.0)
            {
                return Err(no_implication(
                    UsePermission::Rank,
                    "a predictive interval has no finite spread",
                ));
            }
            // Disjoint iff the centres are further apart than the two simultaneous half-widths, with a slack that
            // covers binary64 rounding of the centre difference: rounding can only withhold an order.
            let (ha, hb) = (
                simultaneous_half_width(pa.sigma),
                simultaneous_half_width(pb.sigma),
            );
            let slack = 4.0 * f64::EPSILON * pa.centre.abs().max(pb.centre.abs());
            let gap = (pb.centre - pa.centre).abs();
            if gap.is_finite() && gap > (ha + hb) * (1.0 + 4.0 * f64::EPSILON) + slack {
                Some(if pb.centre > pa.centre {
                    PairOrder {
                        higher: pb.claim,
                        lower: pa.claim,
                        basis: GrantBasis::Ir2,
                    }
                } else {
                    PairOrder {
                        higher: pa.claim,
                        lower: pb.claim,
                        basis: GrantBasis::Ir2,
                    }
                })
            } else {
                None
            }
        }
        (IntervalEvidence::Enclosure(ea), IntervalEvidence::Enclosure(eb)) => {
            if ea.convention != eb.convention || ea.predicate != eb.predicate {
                return Err(no_implication(
                    UsePermission::Rank,
                    "the two Verified enclosures are not under one pinned convention and applicability predicate (IR-2)",
                ));
            }
            disjoint_order(ea.claim, (ea.lo, ea.hi), eb.claim, (eb.lo, eb.hi))
        }
        _ => {
            return Err(no_implication(
                UsePermission::Rank,
                "a predictive interval and a Verified enclosure hold under no one joint guarantee (IR-2)",
            ));
        }
    };
    order.ok_or_else(|| {
        no_implication(
            UsePermission::Rank,
            "the simultaneous intervals overlap, so no ordering follows (IR-2; PD-171)",
        )
    })
}

impl ContrastGrant {
    /// IR-3: order the anchor and the edited candidate iff the band excludes zero. An anchor-only grant (GR-5) orders
    /// nothing (`FCHEM-CLM-PERMISSION-EXCEEDED`).
    pub fn order_anchor_and_edit(&self) -> Result<EditOrder> {
        if self.purpose() != ContrastPurpose::EditedCandidate {
            return Err(exceeded(
                "an anchor-only ContrastGrant (GR-5) orders no edit",
                "Order edits only under a GR-3 ContrastGrant.",
            ));
        }
        let band = self
            .band()
            .ok_or_else(|| no_implication(UsePermission::Rank, "the ContrastGrant has no band"))?;
        if band.lower() > 0.0 {
            Ok(EditOrder::EditedAbove)
        } else if band.upper() < 0.0 {
            Ok(EditOrder::EditedBelow)
        } else {
            Err(no_implication(
                UsePermission::Rank,
                "the contrast band includes zero, so the anchor and the edited candidate have no order (IR-3)",
            ))
        }
    }
}

#[cfg(test)]
mod tests;

//! Shared-balance normalization (§31.8, ADR-090, INV-DATA-90).

use super::{WeighedFeed, invalid};
use crate::{
    EnclosureMethod, EnclosureStatus, FormulationResult, FractionEnclosure, Rational,
    RationalInterval,
};
use std::collections::BTreeSet;

/// Minimum of the denominator after division by the positive common scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositiveLowerBoundProof(Rational);

impl PositiveLowerBoundProof {
    pub fn minimum(self) -> Rational {
        self.0
    }
}

/// The transformed variables are the indicated readings and u = offset / scale.
/// Both endpoints of u are attained on this calibration box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpressionClassCertificate {
    AffineOverPositiveAffine { offset_over_scale: RationalInterval },
}

/// A feed fraction map tied to one immutable batch, with no probability law.
#[derive(Debug)]
pub struct NormalizationMap<'a> {
    feed: &'a WeighedFeed,
    class: ExpressionClassCertificate,
    denominator: PositiveLowerBoundProof,
}

impl WeighedFeed {
    pub fn normalization(&self) -> FormulationResult<NormalizationMap<'_>> {
        let cal = &self.record.calibration;
        let offset_over_scale = cal.offset_g.checked_div(cal.scale)?;
        let n = Rational::integer(self.record.indicated_g.len() as i128);
        let minimum = self
            .total_indicated_g
            .lo()
            .checked_add(n.checked_mul(offset_over_scale.lo())?)?;
        if minimum <= Rational::ZERO {
            return Err(invalid(
                "normalized total can reach zero",
                "Supply a strictly positive corrected batch mass throughout.",
            ));
        }
        Ok(NormalizationMap {
            feed: self,
            class: ExpressionClassCertificate::AffineOverPositiveAffine { offset_over_scale },
            denominator: PositiveLowerBoundProof(minimum),
        })
    }
}

/// An attained projection with its exact member set, proof and original batch.
/// Two projection endpoints need not represent the same balance selection.
#[derive(Debug)]
pub struct EnclosureReceipt<'a> {
    map: &'a NormalizationMap<'a>,
    members: &'a BTreeSet<String>,
    projection: FractionEnclosure,
}

impl EnclosureReceipt<'_> {
    pub fn map(&self) -> &NormalizationMap<'_> {
        self.map
    }

    pub fn members(&self) -> &BTreeSet<String> {
        self.members
    }

    pub fn projection(&self) -> &FractionEnclosure {
        &self.projection
    }
}

impl NormalizationMap<'_> {
    pub fn feed(&self) -> &WeighedFeed {
        self.feed
    }

    pub fn enclose<'a>(
        &'a self,
        members: &'a BTreeSet<String>,
    ) -> FormulationResult<EnclosureReceipt<'a>> {
        Ok(EnclosureReceipt {
            map: self,
            members,
            projection: self.project(members)?,
        })
    }

    pub fn certificate(&self) -> (ExpressionClassCertificate, PositiveLowerBoundProof) {
        (self.class, self.denominator)
    }

    /// Exact fraction of the entire dispensed feed occupied by these slots together.
    pub fn project(&self, members: &BTreeSet<String>) -> FormulationResult<FractionEnclosure> {
        if members.is_empty() {
            return Err(invalid(
                "empty feed group",
                "Select one or more weighed slots.",
            ));
        }
        let mut sum = RationalInterval::point(Rational::ZERO);
        for slot in members {
            let reading = self.feed.record.indicated_g.get(slot).ok_or_else(|| {
                invalid(
                    format!("unknown feed slot {slot:?}"),
                    "Use the slot names of the weighed feed.",
                )
            })?;
            sum = sum.checked_add(*reading)?;
        }
        let bounds = self.bounds(sum, members.len())?;
        Ok(FractionEnclosure {
            bounds,
            attained: bounds,
            residual_gap: Rational::ZERO,
            denominator_lower_bound: self.denominator.minimum(),
            method: EnclosureMethod::LinearFractionalEndpoints,
            status: EnclosureStatus::Exact,
            subdivisions: 1,
        })
    }

    // At fixed u the fraction increases with every member and decreases with
    // each nonmember. Fix those opposing corners first. The remaining ratio
    // of affine functions has a derivative of constant sign on the u interval.
    pub(super) fn bounds(
        &self,
        sum: RationalInterval,
        count: usize,
    ) -> FormulationResult<RationalInterval> {
        let ExpressionClassCertificate::AffineOverPositiveAffine {
            offset_over_scale: u,
        } = self.class;
        let n = Rational::integer(self.feed.record.indicated_g.len() as i128);
        let k = Rational::integer(count as i128);
        let ratio = |group: Rational, total: Rational, offset: Rational| {
            group
                .checked_add(k.checked_mul(offset)?)?
                .checked_div(total.checked_add(n.checked_mul(offset)?)?)
        };
        let width = sum.hi().checked_sub(sum.lo())?;
        let at_min = self.feed.total_indicated_g.hi().checked_sub(width)?;
        let at_max = self.feed.total_indicated_g.lo().checked_add(width)?;
        let lo = ratio(sum.lo(), at_min, u.lo())?.min(ratio(sum.lo(), at_min, u.hi())?);
        let hi = ratio(sum.hi(), at_max, u.lo())?.max(ratio(sum.hi(), at_max, u.hi())?);
        Ok(RationalInterval::new(lo, hi)?)
    }
}

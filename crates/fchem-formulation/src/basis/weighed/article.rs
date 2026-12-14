//! Whole-article mass balance after processing (§31.8). One net weighing per
//! feed slot and one net weighing of the entire article share a calibration.
//! Retention fractions are sourced conditional premises, not measured exactness
//! or inferred kinetics. Unassigned loss retains no chemical identity.

mod latent;
pub use latent::{ArticleDscTransfer, ArticleLatentCapacity};

use super::{WeighedFeed, corrected, invalid, require_source};
use crate::{FormulationResult, Rational, RationalInterval};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct ArticleRecord {
    pub feed_source: String,
    pub calibration_source: String,
    /// Identifies the final weighing and process checkpoint.
    pub source: String,
    pub indicated_g: RationalInterval,
    /// Each slot maps to the source for its assumption of complete mass retention.
    pub retained_slots: BTreeMap<String, String>,
}

/// An exact fraction of one dispensed slot retained in the finished article.
/// The fraction is a caller-declared condition with a source, not an inference
/// from the final weighing or a claim that physical retention is exact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedFraction {
    pub fraction: Rational,
    pub source: String,
}

#[derive(Debug)]
pub struct WeighedArticle<'a> {
    feed: &'a WeighedFeed,
    record: ArticleRecord,
    partial: BTreeMap<String, RetainedFraction>,
    bounds: ArticleBounds,
}

/// Exact coordinate projections. Different endpoints can be attained by
/// different realizations; use evaluate() for a joint composition.
#[derive(Clone, Debug)]
pub struct ArticleBounds {
    pub article_mass_g: RationalInterval,
    pub net_loss_g: RationalInterval,
    /// Declared full and partial retention, on the original dispensed-slot basis.
    pub retained_mass_g: BTreeMap<String, RationalInterval>,
    /// Outgoing mass assigned by those declarations; fully retained slots have zero.
    pub outgoing_mass_g: BTreeMap<String, RationalInterval>,
    pub unassigned_loss_g: RationalInterval,
    pub retained_fractions: BTreeMap<String, RationalInterval>,
    pub remainder_fraction: RationalInterval,
}

#[derive(Clone, Debug)]
pub struct ArticlePoint {
    pub article_mass_g: Rational,
    pub net_loss_g: Rational,
    pub retained_mass_g: BTreeMap<String, Rational>,
    pub outgoing_mass_g: BTreeMap<String, Rational>,
    pub unassigned_loss_g: Rational,
    pub retained_fractions: BTreeMap<String, Rational>,
    pub remainder_fraction: Rational,
}

fn retentions<'a>(
    record: &'a ArticleRecord,
    partial: &'a BTreeMap<String, RetainedFraction>,
) -> impl Iterator<Item = (&'a String, Rational)> {
    record
        .retained_slots
        .keys()
        .map(|slot| (slot, Rational::ONE))
        .chain(partial.iter().map(|(slot, value)| (slot, value.fraction)))
}

/// A weighted sum under one calibration. Readings and scale are independent;
/// offset is used once with its combined coefficient, including signed balances.
fn mass(
    feed: &WeighedFeed,
    readings: RationalInterval,
    offset_weight: Rational,
) -> FormulationResult<RationalInterval> {
    let cal = &feed.record.calibration;
    Ok(readings
        .checked_mul(cal.scale)?
        .checked_add(RationalInterval::point(offset_weight).checked_mul(cal.offset_g)?)?)
}

/// With u = offset/scale the share is (weighted readings + weight*u)/(article + u).
/// Nonnegative fixed retention weights preserve monotonicity in the readings.
/// At fixed reading endpoints the derivative in u has constant sign.
fn share(
    readings: RationalInterval,
    weight: Rational,
    article: RationalInterval,
    u: RationalInterval,
) -> FormulationResult<RationalInterval> {
    let ratio = |r: Rational, a: Rational, u: Rational| -> FormulationResult<Rational> {
        Ok(r.checked_add(weight.checked_mul(u)?)?
            .checked_div(a.checked_add(u)?)?)
    };
    let lo = ratio(readings.lo(), article.hi(), u.lo())?.min(ratio(
        readings.lo(),
        article.hi(),
        u.hi(),
    )?);
    let hi = ratio(readings.hi(), article.lo(), u.lo())?.max(ratio(
        readings.hi(),
        article.lo(),
        u.hi(),
    )?);
    Ok(RationalInterval::new(lo, hi)?)
}

impl WeighedFeed {
    /// Bind a complete article to this batch's independently dispensed slots.
    /// A sourced statement of retention is required for every component named.
    pub fn finish_article(&self, record: ArticleRecord) -> FormulationResult<WeighedArticle<'_>> {
        self.finish_article_with_partial_retention(record, BTreeMap::new())
    }

    /// Bind sourced exact retained fractions beside the existing full-retention
    /// declarations. Every point of the original shared-calibration support must
    /// conserve mass. No infeasible part of the support is silently discarded.
    pub fn finish_article_with_partial_retention(
        &self,
        record: ArticleRecord,
        partial: BTreeMap<String, RetainedFraction>,
    ) -> FormulationResult<WeighedArticle<'_>> {
        require_source(&record.source)?;
        if record.feed_source != self.record.source
            || record.calibration_source != self.record.calibration.source
        {
            return Err(invalid(
                "article and feed records identify different batch events or calibrations",
                "Supply the feed record and shared balance calibration used at this checkpoint.",
            ));
        }
        for source in record.retained_slots.values() {
            require_source(source)?;
        }
        for (slot, value) in &partial {
            require_source(&value.source)?;
            if !(Rational::ZERO..=Rational::ONE).contains(&value.fraction)
                || record.retained_slots.contains_key(slot)
            {
                return Err(invalid(
                    "invalid or overlapping retention declaration",
                    "Declare each slot once, with a sourced retained fraction from zero to one.",
                ));
            }
        }
        if record.indicated_g.lo() < Rational::ZERO {
            return Err(invalid(
                "negative indicated article mass",
                "Supply net grams for the whole article.",
            ));
        }
        let article_mass_g = mass(self, record.indicated_g, Rational::ONE)?;
        if article_mass_g.lo() <= Rational::ZERO {
            return Err(invalid(
                "corrected article mass can reach zero",
                "Supply a strictly positive whole-article mass throughout the calibration support.",
            ));
        }
        let n_minus_one = Rational::integer(self.record.indicated_g.len() as i128 - 1);
        let net_loss_g = mass(
            self,
            self.total_indicated_g.checked_sub(record.indicated_g)?,
            n_minus_one,
        )?;
        if net_loss_g.lo() < Rational::ZERO {
            return Err(invalid(
                "the article can weigh more than its dispensed feed",
                "Reconcile the indicated and calibration ranges or account for added material.",
            ));
        }
        let cal = &self.record.calibration;
        let u = cal.offset_g.checked_div(cal.scale)?;
        let mut retained_readings = RationalInterval::point(Rational::ZERO);
        let mut retained_weight = Rational::ZERO;
        let mut retained_fractions = BTreeMap::new();
        let mut retained_mass_g = BTreeMap::new();
        let mut outgoing_mass_g = BTreeMap::new();
        for (slot, fraction) in retentions(&record, &partial) {
            let reading = self.record.indicated_g.get(slot).ok_or_else(|| {
                invalid(
                    format!("retained slot {slot:?} is absent from the weighed feed"),
                    "Bind each retention declaration to its exact dispensed slot.",
                )
            })?;
            let weighted = reading.checked_mul(RationalInterval::point(fraction))?;
            retained_readings = retained_readings.checked_add(weighted)?;
            retained_weight = retained_weight.checked_add(fraction)?;
            let original = mass(self, *reading, Rational::ONE)?;
            retained_mass_g.insert(
                slot.clone(),
                original.checked_mul(RationalInterval::point(fraction))?,
            );
            outgoing_mass_g.insert(
                slot.clone(),
                original.checked_mul(RationalInterval::point(
                    Rational::ONE.checked_sub(fraction)?,
                ))?,
            );
            retained_fractions.insert(
                slot.clone(),
                share(weighted, fraction, record.indicated_g, u)?,
            );
        }
        let retained = share(retained_readings, retained_weight, record.indicated_g, u)?;
        if retained.hi() > Rational::ONE {
            return Err(invalid(
                "declared retained material can exceed the final article mass",
                "Review the retention evidence or account for transfer out of those slots.",
            ));
        }
        // Subtract assigned outgoing material before projecting the shared
        // variables. Subtracting separate loss and outgoing intervals would
        // destroy their dependence and can invent a negative residual.
        let unassigned_loss_g = if partial.is_empty() {
            net_loss_g
        } else {
            let mut readings = RationalInterval::point(Rational::ZERO);
            let mut weight = Rational::ZERO;
            for (slot, indicated) in &self.record.indicated_g {
                let q = partial
                    .get(slot)
                    .map_or(Rational::ONE, |value| value.fraction);
                readings =
                    readings.checked_add(indicated.checked_mul(RationalInterval::point(q))?)?;
                weight = weight.checked_add(q)?;
            }
            mass(
                self,
                readings.checked_sub(record.indicated_g)?,
                weight.checked_sub(Rational::ONE)?,
            )?
        };
        if unassigned_loss_g.lo() < Rational::ZERO {
            return Err(invalid(
                "assigned outgoing material can exceed the observed net loss",
                "Reconcile the retention declarations with the complete feed and article weighing support.",
            ));
        }
        let bounds = ArticleBounds {
            article_mass_g,
            net_loss_g,
            retained_mass_g,
            outgoing_mass_g,
            unassigned_loss_g,
            retained_fractions,
            remainder_fraction: RationalInterval::point(Rational::ONE).checked_sub(retained)?,
        };
        Ok(WeighedArticle {
            feed: self,
            record,
            partial,
            bounds,
        })
    }
}

impl WeighedArticle<'_> {
    /// The exact batch supporting this checkpoint, including its calibration ranges.
    pub fn feed(&self) -> &WeighedFeed {
        self.feed
    }

    pub fn record(&self) -> &ArticleRecord {
        &self.record
    }

    pub fn partial_retention(&self) -> &BTreeMap<String, RetainedFraction> {
        &self.partial
    }

    pub fn bounds(&self) -> &ArticleBounds {
        &self.bounds
    }

    /// One feasible composition using the same scale and offset at both checkpoints.
    pub fn evaluate(
        &self,
        feed_readings: &BTreeMap<String, Rational>,
        article_reading: Rational,
        scale: Rational,
        offset_g: Rational,
    ) -> FormulationResult<ArticlePoint> {
        if !self.record.indicated_g.contains(article_reading) {
            return Err(invalid(
                "article reading is outside its support",
                "Choose indicated grams within the final weighing record.",
            ));
        }
        let feed = self.feed.evaluate(feed_readings, scale, offset_g)?;
        let article_mass_g = corrected(article_reading, scale, offset_g)?;
        let mut retained_total = Rational::ZERO;
        let mut outgoing_total = Rational::ZERO;
        let mut retained_fractions = BTreeMap::new();
        let mut retained_mass_g = BTreeMap::new();
        let mut outgoing_mass_g = BTreeMap::new();
        for (slot, fraction) in retentions(&self.record, &self.partial) {
            let retained = feed.mass_g[slot].checked_mul(fraction)?;
            let outgoing = feed.mass_g[slot].checked_sub(retained)?;
            retained_total = retained_total.checked_add(retained)?;
            outgoing_total = outgoing_total.checked_add(outgoing)?;
            retained_mass_g.insert(slot.clone(), retained);
            outgoing_mass_g.insert(slot.clone(), outgoing);
            retained_fractions.insert(slot.clone(), retained.checked_div(article_mass_g)?);
        }
        let net_loss_g = feed.total_g.checked_sub(article_mass_g)?;
        Ok(ArticlePoint {
            article_mass_g,
            net_loss_g,
            retained_mass_g,
            outgoing_mass_g,
            unassigned_loss_g: net_loss_g.checked_sub(outgoing_total)?,
            retained_fractions,
            remainder_fraction: article_mass_g
                .checked_sub(retained_total)?
                .checked_div(article_mass_g)?,
        })
    }
}

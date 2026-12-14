//! Whole-article mass balance after processing (§31.8). One net weighing per
//! feed slot and one net weighing of the entire article share a calibration.
//! Outward transfer is allowed; its mechanism and species remain unspecified.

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

#[derive(Debug)]
pub struct WeighedArticle<'a> {
    feed: &'a WeighedFeed,
    record: ArticleRecord,
    bounds: ArticleBounds,
}

/// Exact coordinate projections. Different endpoints can be attained by
/// different realizations; use evaluate() for a joint composition.
#[derive(Clone, Debug)]
pub struct ArticleBounds {
    pub article_mass_g: RationalInterval,
    pub net_loss_g: RationalInterval,
    pub retained_fractions: BTreeMap<String, RationalInterval>,
    pub remainder_fraction: RationalInterval,
}

#[derive(Clone, Debug)]
pub struct ArticlePoint {
    pub article_mass_g: Rational,
    pub net_loss_g: Rational,
    pub retained_fractions: BTreeMap<String, Rational>,
    pub remainder_fraction: Rational,
}

/// With u = offset/scale the share is (readings + count*u)/(article + u).
/// For fixed readings its derivative in u has constant sign. With u fixed,
/// the numerator increases with retained readings and the denominator with
/// the article reading. All evaluated corners occur on the declared box.
fn share(
    readings: RationalInterval,
    count: usize,
    article: RationalInterval,
    u: RationalInterval,
) -> FormulationResult<RationalInterval> {
    let k = Rational::integer(count as i128);
    let ratio = |r: Rational, a: Rational, u: Rational| -> FormulationResult<Rational> {
        let numerator = r.checked_add(k.checked_mul(u)?)?;
        Ok(numerator.checked_div(a.checked_add(u)?)?)
    };
    let lo = ratio(readings.lo(), article.hi(), u.lo())?
        .min(ratio(readings.lo(), article.hi(), u.hi())?);
    let hi = ratio(readings.hi(), article.lo(), u.lo())?
        .max(ratio(readings.hi(), article.lo(), u.hi())?);
    Ok(RationalInterval::new(lo, hi)?)
}

impl WeighedFeed {
    /// Bind a complete article to this batch's independently dispensed slots.
    /// A sourced statement of retention is required for every component named.
    pub fn finish_article(&self, record: ArticleRecord) -> FormulationResult<WeighedArticle<'_>> {
        require_source(&record.source)?;
        if record.feed_source != self.record.source
            || record.calibration_source != self.record.calibration.source
        {
            return Err(invalid(
                "article and feed records identify different batch events or calibrations",
                "Supply the feed record and shared balance calibration used at this checkpoint.",
            ));
        }
        if record.indicated_g.lo() < Rational::ZERO {
            return Err(invalid("negative indicated article mass", "Supply net grams for the whole article."));
        }
        let cal = &self.record.calibration;
        let article_mass_g = record.indicated_g.checked_mul(cal.scale)?.checked_add(cal.offset_g)?;
        if article_mass_g.lo() <= Rational::ZERO {
            return Err(invalid("corrected article mass can reach zero",
                "Supply a strictly positive whole-article mass throughout the calibration support."));
        }
        // Loss = s * (sum(r_i) - a) + (n - 1) * o. The same offset
        // applies n times to the separate feed readings and once to the article.
        let n_minus_one = Rational::integer(self.record.indicated_g.len() as i128 - 1);
        let net_loss_g = self.total_indicated_g.checked_sub(record.indicated_g)?
            .checked_mul(cal.scale)?
            .checked_add(RationalInterval::point(n_minus_one).checked_mul(cal.offset_g)?)?;
        if net_loss_g.lo() < Rational::ZERO {
            return Err(invalid("the article can weigh more than its dispensed feed",
                "Reconcile the indicated and calibration ranges or account for added material."));
        }
        let u = cal.offset_g.checked_div(cal.scale)?;
        let mut retained_readings = RationalInterval::point(Rational::ZERO);
        let mut retained_fractions = BTreeMap::new();
        for (slot, source) in &record.retained_slots {
            require_source(source)?;
            let reading = self.record.indicated_g.get(slot).ok_or_else(|| {
                invalid(format!("retained slot {slot:?} is absent from the weighed feed"),
                    "Bind each retention declaration to its exact dispensed slot.")
            })?;
            retained_readings = retained_readings.checked_add(*reading)?;
            retained_fractions.insert(slot.clone(), share(*reading, 1, record.indicated_g, u)?);
        }
        let retained = share(retained_readings, record.retained_slots.len(), record.indicated_g, u)?;
        if retained.hi() > Rational::ONE {
            return Err(invalid("declared retained material can exceed the final article mass",
                "Review the retention evidence or account for transfer out of those slots."));
        }
        let bounds = ArticleBounds {
            article_mass_g,
            net_loss_g,
            retained_fractions,
            remainder_fraction: RationalInterval::point(Rational::ONE).checked_sub(retained)?,
        };
        Ok(WeighedArticle { feed: self, record, bounds })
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
            return Err(invalid("article reading is outside its support",
                "Choose indicated grams within the final weighing record."));
        }
        let feed = self.feed.evaluate(feed_readings, scale, offset_g)?;
        let article_mass_g = corrected(article_reading, scale, offset_g)?;
        let mut retained_mass_g = Rational::ZERO;
        let mut retained_fractions = BTreeMap::new();
        for slot in self.record.retained_slots.keys() {
            let mass = feed.mass_g[slot];
            retained_mass_g = retained_mass_g.checked_add(mass)?;
            retained_fractions.insert(slot.clone(), mass.checked_div(article_mass_g)?);
        }
        let remainder_g = article_mass_g.checked_sub(retained_mass_g)?;
        Ok(ArticlePoint {
            article_mass_g,
            net_loss_g: feed.total_g.checked_sub(article_mass_g)?,
            retained_fractions,
            remainder_fraction: remainder_g.checked_div(article_mass_g)?,
        })
    }
}

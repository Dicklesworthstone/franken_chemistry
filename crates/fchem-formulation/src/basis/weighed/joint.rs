//! Joint balance selections for feed and whole article (§31.8, ADR-090, INV-DATA-90).
//! A finite empirical distribution describes only the reported observations.
//! Whole-slot retention requires its own sources. No reaction or population law follows.

use super::{
    ArticlePoint, NormalizationMap, WeighedArticle, WeighedFeed, WeighedFeedPoint, WeighingRecord,
    invalid, require_source,
};
use crate::{FormulationId, FormulationResult, Rational};
use std::collections::{BTreeMap, BTreeSet};

/// The calibration box and all indication boxes of one bound weighing.
#[derive(Debug, Clone, Copy)]
pub struct JointSupport<'a> {
    feed: &'a WeighedFeed,
}

/// Raw values are retained so a selected composition can be replayed.
#[derive(Debug, Clone)]
pub struct BalanceSelection {
    pub source: String,
    pub scale: Rational,
    pub offset_g: Rational,
    pub readings_g: BTreeMap<String, Rational>,
}

/// A submitted finite sample. Construction alone does not check support or assign a law.
#[derive(Debug)]
pub struct JointSampleReceipt {
    pub weighing: WeighingRecord,
    pub source: String,
    pub observations: Vec<(BalanceSelection, u32)>,
}

/// Checked selections and positive multiplicities, never marginal projections.
///
/// ```compile_fail
/// use fchem_formulation::basis::weighed::JointLaw;
/// use fchem_formulation::FractionEnclosure;
/// fn law(bounds: FractionEnclosure) -> JointLaw<'static> {
///     JointLaw::from(bounds)
/// }
/// ```
#[derive(Debug)]
pub struct JointLaw<'a> {
    support: JointSupport<'a>,
    source: String,
    observations: Vec<(BalanceSelection, WeighedFeedPoint, u32)>,
    count: u64,
}

/// A replayed feed and final reading. Only the complete sample carries a law.
#[derive(Debug)]
pub struct FinishedObservation<'a> {
    pub selection: &'a BalanceSelection,
    pub feed: &'a WeighedFeedPoint,
    pub count: u32,
    pub indicated_g: Rational,
    pub article: ArticlePoint,
}

/// One finished reading for every label, retaining the original positive counts.
#[derive(Debug)]
pub struct FinishedLaw<'a> {
    law: &'a JointLaw<'a>,
    article: &'a WeighedArticle<'a>,
    observations: Vec<FinishedObservation<'a>>,
}

/// Conditional realization beside the recipe. The labelled point need not be
/// the empirical mean, nor even a member of an optional finite sample.
#[derive(Debug)]
pub struct RealizedComposition<'a> {
    support: JointSupport<'a>,
    nominal: Option<(BalanceSelection, WeighedFeedPoint)>,
    law: Option<JointLaw<'a>>,
}

impl WeighedFeed {
    pub fn joint_support(&self) -> JointSupport<'_> {
        JointSupport { feed: self }
    }
}

impl<'a> JointSupport<'a> {
    pub fn feed(self) -> &'a WeighedFeed {
        self.feed
    }

    pub fn normalization(self) -> FormulationResult<NormalizationMap<'a>> {
        self.feed.normalization()
    }

    fn select(self, row: &BalanceSelection) -> FormulationResult<WeighedFeedPoint> {
        require_source(&row.source)?;
        self.feed.evaluate(&row.readings_g, row.scale, row.offset_g)
    }

    /// Evaluate every selected point on this support before publishing a result.
    pub fn realize(
        self,
        nominal: Option<BalanceSelection>,
        sample: Option<JointSampleReceipt>,
    ) -> FormulationResult<RealizedComposition<'a>> {
        let nominal = nominal
            .map(|row| self.select(&row).map(|point| (row, point)))
            .transpose()?;
        let law = sample
            .map(|receipt| self.bind_sample(receipt))
            .transpose()?;
        Ok(RealizedComposition {
            support: self,
            nominal,
            law,
        })
    }

    fn bind_sample(self, receipt: JointSampleReceipt) -> FormulationResult<JointLaw<'a>> {
        let record = self.feed.record();
        require_source(&receipt.source)?;
        if receipt.source.trim() != receipt.source
            || &receipt.weighing != record
            || !(1..=64).contains(&receipt.observations.len())
        {
            return Err(invalid(
                "inconsistent or missing joint sample",
                "Supply a trimmed source and 1 to 64 complete selections for this formulation, weighing and calibration.",
            ));
        }
        let mut labels = BTreeSet::new();
        let mut observations = Vec::new();
        let mut count = 0_u64;
        for (row, times) in receipt.observations {
            let point = self.select(&row)?;
            if times == 0
                || row.source.trim() != row.source
                || row.source == "modeled-window-extreme"
                || !labels.insert(row.source.clone())
            {
                return Err(invalid(
                    "invalid joint sample label or occurrence count",
                    "Identify distinct observations and their positive counts, excluding modeled extrema.",
                ));
            }
            // At most 64 u32 counts, never expand the multiplicities.
            count += u64::from(times);
            observations.push((row, point, times));
        }
        Ok(JointLaw {
            support: self,
            source: receipt.source,
            observations,
            count,
        })
    }
}

impl<'a> RealizedComposition<'a> {
    pub fn commanded(&self) -> FormulationId {
        self.support.feed.record().formulation
    }

    pub fn support(&self) -> JointSupport<'a> {
        self.support
    }

    pub fn nominal(&self) -> Option<(&BalanceSelection, &WeighedFeedPoint)> {
        self.nominal
            .as_ref()
            .map(|(selection, point)| (selection, point))
    }

    pub fn law(&self) -> Option<&JointLaw<'a>> {
        self.law.as_ref()
    }
}

impl<'a> JointLaw<'a> {
    pub fn support(&self) -> JointSupport<'a> {
        self.support
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn observations(
        &self,
    ) -> impl Iterator<Item = (&BalanceSelection, &WeighedFeedPoint, u32)> {
        self.observations
            .iter()
            .map(|(row, point, n)| (row, point, *n))
    }

    /// Attach a whole-article checkpoint by label. Reject the entire sample if
    /// any reading is absent, extra or incompatible with this batch.
    pub fn finish_article<'s>(
        &'s self,
        article: &'s WeighedArticle<'s>,
        readings_g: &BTreeMap<String, Rational>,
    ) -> FormulationResult<FinishedLaw<'s>> {
        if article.feed().record() != self.support.feed.record()
            || readings_g.len() != self.observations.len()
        {
            return Err(invalid(
                "finished sample differs from the dispensed batch",
                "Bind the same weighing record and supply one final reading per observation.",
            ));
        }
        let mut observations = Vec::with_capacity(readings_g.len());
        for (selection, feed, count) in self.observations() {
            let &indicated_g = readings_g.get(&selection.source).ok_or_else(|| {
                invalid(
                    "unmatched finished observation",
                    "Identify the final weighing with the corresponding feed selection label.",
                )
            })?;
            let point = article.evaluate(
                &selection.readings_g,
                indicated_g,
                selection.scale,
                selection.offset_g,
            )?;
            observations.push(FinishedObservation {
                selection,
                feed,
                count,
                indicated_g,
                article: point,
            });
        }
        Ok(FinishedLaw {
            law: self,
            article,
            observations,
        })
    }

    /// Average the share in each batch, not the ratio of pooled masses.
    pub fn mean_fraction(&self, members: &BTreeSet<String>) -> FormulationResult<Rational> {
        if members.is_empty()
            || !members
                .iter()
                .all(|k| self.support.feed.programmed_g().contains_key(k))
        {
            return Err(invalid(
                "missing or unknown slot in sample fraction",
                "Select one or more weighed slots from this batch.",
            ));
        }
        mean_share(
            members,
            self.count,
            self.observations()
                .map(|(_, p, n)| (&p.mass_g, p.total_g, n)),
        )
    }
}

impl<'a> FinishedLaw<'a> {
    pub fn feed_law(&self) -> &'a JointLaw<'a> {
        self.law
    }

    pub fn article(&self) -> &'a WeighedArticle<'a> {
        self.article
    }

    pub fn observations(&self) -> &[FinishedObservation<'a>] {
        &self.observations
    }

    /// Normalize within each article, even when the final masses differ.
    pub fn mean_retained_fraction(
        &self,
        members: &BTreeSet<String>,
    ) -> FormulationResult<Rational> {
        let retained = &self.article.bounds().retained_fractions;
        if members.is_empty() || !members.iter().all(|k| retained.contains_key(k)) {
            return Err(invalid(
                "missing or unretained slot in finished sample fraction",
                "Select one or more dispensed slots with sourced complete or partial retention.",
            ));
        }
        mean_share(
            members,
            self.law.count,
            self.observations.iter().map(|r| {
                (
                    &r.article.retained_mass_g,
                    r.article.article_mass_g,
                    r.count,
                )
            }),
        )
    }
}

fn mean_share<'a>(
    members: &BTreeSet<String>,
    count: u64,
    points: impl Iterator<Item = (&'a BTreeMap<String, Rational>, Rational, u32)>,
) -> FormulationResult<Rational> {
    let mut total = Rational::ZERO;
    for (masses, denominator, times) in points {
        let mut mass = Rational::ZERO;
        for k in members {
            let value = masses.get(k).ok_or_else(|| {
                invalid(
                    "incomplete feed point",
                    "Supply all selected slot readings.",
                )
            })?;
            mass = mass.checked_add(*value)?;
        }
        let share = mass.checked_div(denominator)?;
        total = total.checked_add(share.checked_mul(Rational::integer(i128::from(times)))?)?;
    }
    Ok(total.checked_div(Rational::integer(i128::from(count)))?)
}

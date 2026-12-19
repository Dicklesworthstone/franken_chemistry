//! Dispensed feed on one balance (§31.8, BD-554). One scale and one additive offset
//! apply to all net readings, each from a separate weighing. Reading intervals are
//! a declared box conditional on that calibration. There is no probability law.

mod article;
mod check;
mod co2;
#[allow(clippy::large_enum_variant)] // Its answers are one per query, never stored in bulk.
mod command;
mod joint;
mod normalization;
mod pu_index;
mod replay;

pub use article::{
    ArticleBounds, ArticleDscTransfer, ArticleLatentCapacity, ArticlePoint, ArticleRecord,
    RetainedFraction, WeighedArticle,
};
pub use co2::{Co2LossBound, Co2LossCheck, SelectedCo2Balance};
pub use command::{
    CommandConflict, CommandMatch, CommandVerdict, OffsetLine, ScaleBound, WeighedMass,
};
pub use joint::{
    BalanceSelection, FinishedLaw, FinishedObservation, JointLaw, JointSampleReceipt, JointSupport,
    RealizedComposition,
};
pub use normalization::{
    EnclosureReceipt, ExpressionClassCertificate, NormalizationMap, PositiveLowerBoundProof,
};
pub use pu_index::WeighedPuIndex;

use std::collections::BTreeMap;

use crate::basis::FEED;
use crate::{
    BasisDecl, FormulationCode, FormulationId, FormulationRefusal, FormulationResult,
    FormulationSpec, Rational, RationalInterval,
};

/// A caller-sourced calibration support, with corrected grams = scale × indicated grams + offset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceCalibration {
    pub source: String,
    pub scale: RationalInterval,
    pub offset_g: RationalInterval,
}

/// All readings come from one batch record and one calibration. The original batch command must
/// specify its total in grams. A formulation ID can be shared by proportional recipes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeighingRecord {
    pub formulation: FormulationId,
    pub source: String,
    pub programmed_total_g: Rational,
    pub calibration: BalanceCalibration,
    pub indicated_g: BTreeMap<String, RationalInterval>,
}

#[derive(Clone, Debug)]
pub struct WeighedFeed {
    record: WeighingRecord,
    programmed_g: BTreeMap<String, Rational>,
    total_indicated_g: RationalInterval,
    total_g: RationalInterval,
}

#[derive(Clone, Debug)]
pub struct WeighedFeedPoint {
    pub mass_g: BTreeMap<String, Rational>,
    pub total_g: Rational,
    pub fractions: BTreeMap<String, Rational>,
}

fn invalid(reason: impl Into<String>, repair: &str) -> FormulationRefusal {
    FormulationRefusal::new(FormulationCode::CompositionEnclosure, reason, repair)
}

fn require_source(source: &str) -> FormulationResult<()> {
    if source.trim().is_empty() || source.len() > 4096 || source.chars().any(char::is_control) {
        return Err(invalid(
            "invalid weighing or calibration source",
            "Name the batch record and the balance calibration record using nonempty text of at most 4096 bytes.",
        ));
    }
    Ok(())
}

fn corrected(reading: Rational, scale: Rational, offset: Rational) -> FormulationResult<Rational> {
    Ok(reading.checked_mul(scale)?.checked_add(offset)?)
}

impl WeighedFeed {
    pub fn bind(recipe: &FormulationSpec, record: WeighingRecord) -> FormulationResult<Self> {
        if record.formulation != recipe.id() || record.indicated_g.keys().ne(recipe.slots().keys())
        {
            return Err(invalid(
                "weighing record does not match the recipe identity and complete slot set",
                "Use the recorded formulation ID and one net reading for every commanded slot.",
            ));
        }
        require_source(&record.source)?;
        let cal = &record.calibration;
        require_source(&cal.source)?;
        if cal.scale.lo() <= Rational::ZERO {
            return Err(invalid(
                "calibration scale can be nonpositive",
                "Supply a strictly positive scale support.",
            ));
        }
        let total = record.programmed_total_g;
        if total <= Rational::ZERO {
            return Err(invalid(
                "nonpositive programmed batch mass",
                "Supply the original programmed batch total independently of the balance readings.",
            ));
        }
        let programmed_g = match recipe.entry_basis() {
            BasisDecl::MassGrams => {
                if Some(total) != recipe.basis_total(FEED) {
                    return Err(invalid(
                        "weighing record and gram recipe have different programmed batch sizes",
                        "Use the gram recipe issued for this batch, including its original programmed total.",
                    ));
                }
                recipe.amounts().clone()
            }
            _ => {
                let feed = recipe
                    .basis(FEED)
                    .ok_or_else(|| invalid("absent feed basis", "Compile the complete recipe."))?;
                feed.fractions()
                    .iter()
                    .map(|(name, fraction)| Ok((name.clone(), fraction.checked_mul(total)?)))
                    .collect::<FormulationResult<BTreeMap<_, _>>>()?
            }
        };
        let mut total_indicated_g = RationalInterval::point(Rational::ZERO);
        for (name, reading) in &record.indicated_g {
            if reading.lo() < Rational::ZERO
                || corrected(reading.lo(), cal.scale.lo(), cal.offset_g.lo())? < Rational::ZERO
            {
                return Err(invalid(
                    format!("slot {name:?} permits a negative reading or corrected mass"),
                    "Review the indicated net grams and the common calibration support.",
                ));
            }
            total_indicated_g = total_indicated_g.checked_add(*reading)?;
        }
        let n = RationalInterval::point(Rational::integer(record.indicated_g.len() as i128));
        let total_g = total_indicated_g
            .checked_mul(cal.scale)?
            .checked_add(n.checked_mul(cal.offset_g)?)?;
        if total_g.lo() <= Rational::ZERO {
            return Err(invalid(
                "corrected batch total can reach zero",
                "Provide a support with a strictly positive corrected batch mass throughout.",
            ));
        }
        Ok(Self {
            record,
            programmed_g,
            total_indicated_g,
            total_g,
        })
    }

    pub fn record(&self) -> &WeighingRecord {
        &self.record
    }

    pub fn programmed_g(&self) -> &BTreeMap<String, Rational> {
        &self.programmed_g
    }

    /// Attainable extrema over the declared support, in grams.
    pub fn total_g(&self) -> RationalInterval {
        self.total_g
    }

    /// Evaluate the whole feed at one common calibration and one reading per slot.
    pub fn evaluate(
        &self,
        readings: &BTreeMap<String, Rational>,
        scale: Rational,
        offset_g: Rational,
    ) -> FormulationResult<WeighedFeedPoint> {
        let cal = &self.record.calibration;
        if !cal.scale.contains(scale)
            || !cal.offset_g.contains(offset_g)
            || readings.keys().ne(self.record.indicated_g.keys())
        {
            return Err(invalid(
                "weighing realization is outside the declared support",
                "Choose one supported calibration and supply every slot's indicated mass.",
            ));
        }
        let mut mass_g = BTreeMap::new();
        let mut total_g = Rational::ZERO;
        for (name, reading) in readings {
            if !self.record.indicated_g[name].contains(*reading) {
                return Err(invalid(
                    format!("reading for {name:?} is outside its support"),
                    "Choose indicated grams within the slot's declared bounds.",
                ));
            }
            let mass = corrected(*reading, scale, offset_g)?;
            total_g = total_g.checked_add(mass)?;
            mass_g.insert(name.clone(), mass);
        }
        let fractions = mass_g
            .iter()
            .map(|(name, mass)| Ok((name.clone(), mass.checked_div(total_g)?)))
            .collect::<FormulationResult<BTreeMap<_, _>>>()?;
        Ok(WeighedFeedPoint {
            mass_g,
            total_g,
            fractions,
        })
    }

    /// Sharp coordinate projections. For a group use a single normalization
    /// over all its members. Individual extrema need not occur together.
    pub fn fraction_bounds(&self) -> FormulationResult<BTreeMap<String, RationalInterval>> {
        let map = self.normalization()?;
        let mut bounds = BTreeMap::new();
        for (name, reading) in &self.record.indicated_g {
            bounds.insert(name.clone(), map.bounds(*reading, 1)?);
        }
        Ok(bounds)
    }
}

//! A necessary condition for explaining a whole-article loss by the §31.6
//! water reaction alone. Keep one calibration for the entire batch (§31.8).

use super::{WeighedArticle, WeighedPuIndex, corrected, invalid};
use crate::equivalents::pu_constants;
use crate::{FormulationResult, Rational, RationalInterval, Role};
use std::collections::BTreeMap;

/// Optimistic mass budget at one joint weighing. The ceiling gives all
/// available NCO to water first and allows all generated CO2 to escape.
/// It deliberately ignores competing reactions and retention constraints.
/// Zero excess cannot establish feasibility, identity of a loss, or conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Co2LossBound {
    pub scale: Rational,
    pub offset_g: Rational,
    /// Corrected, separately weighed water only.
    pub water_g: Rational,
    /// Upper assay in physical grams already inside the other ingredients.
    pub residual_water_g: Rational,
    pub isocyanate_g: Rational,
    pub net_loss_g: Rational,
    pub max_water_extent_mol: Rational,
    pub co2_ceiling_g: Rational,
    pub excess_loss_lower_g: Rational,
}

/// Conditional calculation beside the original article. Does not alter its
/// fractions, assign escaped species, or grant a measured property.
#[derive(Debug)]
pub struct Co2LossCheck<'a> {
    article: &'a WeighedArticle<'a>,
    iso: &'a str,
    water_slots: Vec<&'a str>,
    residual: Rational,
    /// Grams of water that can consume the NCO in one gram of supplied material.
    water_per_iso: Rational,
}

impl WeighedPuIndex<'_> {
    /// Bind the same PU assays and complete batch record at both checkpoints.
    pub fn check_co2<'a>(
        &'a self,
        article: &'a WeighedArticle<'a>,
    ) -> FormulationResult<Co2LossCheck<'a>> {
        if self.feed().record() != article.feed().record() {
            return Err(invalid(
                "PU balance and article refer to different weighings",
                "Use the same dispensed batch and balance calibration at both checkpoints.",
            ));
        }
        let chemistry = self.chemistry();
        let binding = chemistry.binding();
        let residual = binding.residual_water_g.as_ref().ok_or_else(|| {
            invalid(
                "missing residual moisture",
                "Supply a sourced residual water range.",
            )
        })?;
        Ok(Co2LossCheck {
            article,
            iso: &binding.isocyanate_slot,
            water_slots: chemistry
                .formulation()
                .slots()
                .iter()
                .filter(|(_, slot)| slot.role() == Role::Water)
                .map(|(name, _)| name.as_str())
                .collect(),
            residual: residual.bounds().hi(),
            // Two NCO equivalents per water molecule. Lower EW gives more NCO.
            water_per_iso: pu_constants()?
                .ew_water
                .checked_div(chemistry.balance().nco_equivalent_weight.lo())?,
        })
    }
}

impl Co2LossCheck<'_> {
    fn budget(
        &self,
        scale: Rational,
        offset_g: Rational,
        water_g: Rational,
        isocyanate_g: Rational,
        net_loss_g: Rational,
    ) -> FormulationResult<Co2LossBound> {
        let c = pu_constants()?;
        let max_water_extent_mol = water_g
            .checked_add(self.residual)?
            .min(isocyanate_g.checked_mul(self.water_per_iso)?)
            .checked_div(c.m_h2o)?;
        let co2_ceiling_g = max_water_extent_mol.checked_mul(c.m_co2)?;
        Ok(Co2LossBound {
            scale,
            offset_g,
            water_g,
            residual_water_g: self.residual,
            isocyanate_g,
            net_loss_g,
            max_water_extent_mol,
            co2_ceiling_g,
            excess_loss_lower_g: net_loss_g.checked_sub(co2_ceiling_g)?.max(Rational::ZERO),
        })
    }

    /// Select the indications and calibration only. Moisture and NCO retain
    /// their full declared ranges, even in a counted sample.
    pub fn at(
        &self,
        readings_g: &BTreeMap<String, Rational>,
        article_g: Rational,
        scale: Rational,
        offset_g: Rational,
    ) -> FormulationResult<Co2LossBound> {
        let point = self
            .article
            .evaluate(readings_g, article_g, scale, offset_g)?;
        let mut water = Rational::ZERO;
        for &name in &self.water_slots {
            water = water.checked_add(corrected(readings_g[name], scale, offset_g)?)?;
        }
        let iso = corrected(readings_g[self.iso], scale, offset_g)?;
        self.budget(scale, offset_g, water, iso, point.net_loss_g)
    }

    /// Exact minimum excess for the optimistic model over the complete box.
    /// All nonwater indications take their low endpoints, even isocyanate:
    /// one more gram adds one gram of loss but at most 44.009 / (2 × 42.017)
    /// grams of CO2. The article takes its high endpoint.
    pub fn minimum(&self) -> FormulationResult<Co2LossBound> {
        let record = self.article.feed().record();
        let cal = &record.calibration;
        let mut water = RationalInterval::point(Rational::ZERO);
        for &name in &self.water_slots {
            water = water.checked_add(record.indicated_g[name])?;
        }
        let other = self
            .article
            .feed()
            .total_indicated_g
            .lo()
            .checked_sub(water.lo())?
            .checked_sub(self.article.record().indicated_g.hi())?;
        let n = Rational::integer(self.water_slots.len() as i128);
        let others = Rational::integer((record.indicated_g.len() - 1) as i128).checked_sub(n)?;
        let iso = record.indicated_g[self.iso].lo();

        // For fixed scale and offset, excess decreases up to the reagent
        // switch (44.009/18.015 > 1), then increases. Every intermediate
        // total water reading is possible because the slots form a box.
        let evaluate = |s: Rational, o: Rational| -> FormulationResult<Co2LossBound> {
            let mass = corrected(iso, s, o)?;
            let switch = mass
                .checked_mul(self.water_per_iso)?
                .checked_sub(self.residual)?;
            let shift = n.checked_mul(o)?;
            let chosen = switch.clamp(
                corrected(water.lo(), s, shift)?,
                corrected(water.hi(), s, shift)?,
            );
            let loss = corrected(other, s, others.checked_mul(o)?)?.checked_add(chosen)?;
            self.budget(s, o, chosen, mass, loss)
        };
        let (s0, s1) = (cal.scale.lo(), cal.scale.hi());
        let (o0, o1) = (cal.offset_g.lo(), cal.offset_g.hi());
        let mut best = evaluate(s0, o0)?;
        let mut consider = |s, o| -> FormulationResult<()> {
            let candidate = evaluate(s, o)?;
            if candidate.excess_loss_lower_g < best.excess_loss_lower_g {
                best = candidate;
            }
            Ok(())
        };
        // Before flooring at zero the minimized difference is affine on
        // each of three regions. Their boundaries are the two lines where
        // the switch hits a water endpoint. They cannot cross for s > 0
        // unless identical. The vertices therefore consist of the rectangle
        // corners and the intersections of these lines with its four edges.
        for (s, o) in [(s0, o1), (s1, o0), (s1, o1)] {
            consider(s, o)?;
        }
        let b = n.checked_sub(self.water_per_iso)?;
        for w in [water.lo(), water.hi()] {
            let a = w.checked_sub(iso.checked_mul(self.water_per_iso)?)?;
            // a*s + b*o + residual = 0
            if o0 != o1 && !b.is_zero() {
                for s in [s0, s1] {
                    let o = a
                        .checked_mul(s)?
                        .checked_add(self.residual)?
                        .checked_neg()?
                        .checked_div(b)?;
                    if cal.offset_g.contains(o) {
                        consider(s, o)?;
                    }
                }
            }
            if s0 != s1 && !a.is_zero() {
                for o in [o0, o1] {
                    let s = b
                        .checked_mul(o)?
                        .checked_add(self.residual)?
                        .checked_neg()?
                        .checked_div(a)?;
                    if cal.scale.contains(s) {
                        consider(s, o)?;
                    }
                }
            }
        }
        Ok(best)
    }
}

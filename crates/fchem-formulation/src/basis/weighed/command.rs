//! Exact compatibility of one programmed feed with the weighing support (§31.8,
//! ADR-090, INV-DATA-90). No probabilities or new formulation identity.

use super::{BalanceCalibration, WeighedFeed};
use crate::{FormulationResult, Rational, RationalInterval};
use std::collections::BTreeMap;

/// One net weighing. All slots of this feed refer to the same balance.
#[derive(Debug, Clone, Copy)]
pub struct WeighedMass<'a> {
    pub slot: &'a str,
    pub programmed_g: Rational,
    pub indicated_g: RationalInterval,
    pub source: &'a str,
    pub balance: &'a BalanceCalibration,
}

impl WeighedMass<'_> {
    /// Marginal corrected grams. Endpoints from different slots need not coexist.
    pub fn corrected_g(&self) -> FormulationResult<RationalInterval> {
        let scaled = self.indicated_g.checked_mul(self.balance.scale)?;
        Ok(scaled.checked_add(self.balance.offset_g)?)
    }
}

/// The projection on scale and one witness at its lower endpoint. This
/// establishes possibility only, never the actual readings or calibration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandMatch {
    pub feasible_scale: RationalInterval,
    pub offset_g: Rational,
    pub readings_g: BTreeMap<String, Rational>,
}

impl WeighedFeed {
    pub fn masses(&self) -> impl Iterator<Item = WeighedMass<'_>> {
        let readings = self.record.indicated_g.iter();
        readings.map(move |(slot, &indicated_g)| WeighedMass {
            slot,
            programmed_g: self.programmed_g[slot],
            indicated_g,
            source: &self.record.source,
            balance: &self.record.calibration,
        })
    }

    /// Can one scale s and offset o reproduce every commanded mass m?
    /// Each indicated interval [l,h] imposes m - h*s <= o <= m - l*s.
    /// Intersect every lower line with every upper line, including the two
    /// constant calibration limits. The remaining scale interval is exact.
    /// None means empty support for this command. Arithmetic errors propagate.
    pub fn match_command(&self) -> FormulationResult<Option<CommandMatch>> {
        let cal = &self.record.calibration;
        let (mut lo, mut hi) = (cal.scale.lo(), cal.scale.hi());
        let mut lower = vec![(cal.offset_g.lo(), Rational::ZERO)];
        let mut upper = vec![(cal.offset_g.hi(), Rational::ZERO)];
        for mass in self.masses() {
            lower.push((mass.programmed_g, mass.indicated_g.hi()));
            upper.push((mass.programmed_g, mass.indicated_g.lo()));
        }
        for &(a, h) in &lower {
            for &(b, l) in &upper {
                let slope = l.checked_sub(h)?;
                let gap = b.checked_sub(a)?;
                if slope.is_zero() {
                    if gap.is_negative() {
                        return Ok(None);
                    }
                } else if slope.is_negative() {
                    lo = lo.max(gap.checked_div(slope)?);
                } else {
                    hi = hi.min(gap.checked_div(slope)?);
                }
                if lo > hi {
                    return Ok(None);
                }
            }
        }
        let mut offset_g = cal.offset_g.lo();
        for (mass, reading) in lower {
            offset_g = offset_g.max(mass.checked_sub(lo.checked_mul(reading)?)?);
        }
        let mut readings_g = BTreeMap::new();
        for mass in self.masses() {
            let reading = mass.programmed_g.checked_sub(offset_g)?.checked_div(lo)?;
            readings_g.insert(mass.slot.to_owned(), reading);
        }
        Ok(Some(CommandMatch {
            feasible_scale: RationalInterval::new(lo, hi)?,
            offset_g,
            readings_g,
        }))
    }
}

//! Exact compatibility of one programmed feed with the weighing support (§31.8,
//! ADR-090, INV-DATA-90). No probabilities or new formulation identity.
//!
//! The statement decided here: does some scale `s` in the calibration's scale support and some offset `o` in its
//! offset support admit, for every slot, a reading `r` inside the slot's indicated interval with `s·r + o` equal to
//! the programmed mass? A yes carries a witness `(s, o, r)`; a no carries a [`CommandConflict`] naming at most four
//! of the record's constraints that already contradict each other. Neither says what the actual readings or the
//! actual calibration were. [`WeighedFeed::check_command`] confirms either answer without this module's search.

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

/// One bound on the shared offset as a function of the scale `s`. A lower line says `o >= mass_g - reading_g·s`
/// (the slot's programmed mass and the top of its indicated interval); an upper line says
/// `o <= mass_g - reading_g·s` (the bottom of its interval). `slot: None` is the calibration's own offset bound,
/// with `reading_g` zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetLine {
    pub slot: Option<String>,
    pub mass_g: Rational,
    pub reading_g: Rational,
}

/// A bound on the scale and the record constraints it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScaleBound {
    /// One end of the calibration's scale support.
    Calibration(Rational),
    /// A lower line can sit below an upper line only on one side of `scale`.
    Pair {
        lower: OffsetLine,
        upper: OffsetLine,
        scale: Rational,
    },
}

impl ScaleBound {
    pub fn scale(&self) -> Rational {
        match self {
            Self::Calibration(scale) | Self::Pair { scale, .. } => *scale,
        }
    }
}

/// Why no shared calibration reproduces the command. Each variant cites constraints from the record that
/// contradict each other on their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandConflict {
    /// Two parallel lines with the lower one above the upper one at every scale.
    Parallel {
        lower: OffsetLine,
        upper: OffsetLine,
    },
    /// The scale would have to be at least `floor` and at most `ceiling`, and `floor > ceiling`.
    Crossing {
        floor: ScaleBound,
        ceiling: ScaleBound,
    },
}

impl CommandConflict {
    /// The slots the certificate cites, in citation order, each once.
    pub fn slots(&self) -> Vec<&str> {
        let lines: Vec<&OffsetLine> = match self {
            Self::Parallel { lower, upper } => vec![lower, upper],
            Self::Crossing { floor, ceiling } => [floor, ceiling]
                .into_iter()
                .flat_map(|bound| match bound {
                    ScaleBound::Calibration(_) => vec![],
                    ScaleBound::Pair { lower, upper, .. } => vec![lower, upper],
                })
                .collect(),
        };
        let mut out: Vec<&str> = Vec::new();
        for slot in lines.into_iter().filter_map(|line| line.slot.as_deref()) {
            if !out.contains(&slot) {
                out.push(slot);
            }
        }
        out
    }
}

/// The answer to the command-match question, with its evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandVerdict {
    Compatible(CommandMatch),
    Incompatible(CommandConflict),
}

impl CommandVerdict {
    pub fn compatible(&self) -> Option<&CommandMatch> {
        match self {
            Self::Compatible(found) => Some(found),
            Self::Incompatible(_) => None,
        }
    }

    pub fn conflict(&self) -> Option<&CommandConflict> {
        match self {
            Self::Compatible(_) => None,
            Self::Incompatible(conflict) => Some(conflict),
        }
    }
}

/// Where the current scale bound came from: a calibration end, or the pair (lower index, upper index).
#[derive(Clone, Copy)]
enum Source {
    Calibration(Rational),
    Pair(usize, usize, Rational),
}

impl Source {
    fn scale(self) -> Rational {
        match self {
            Self::Calibration(scale) | Self::Pair(_, _, scale) => scale,
        }
    }

    fn bound(self, lower: &[OffsetLine], upper: &[OffsetLine]) -> ScaleBound {
        match self {
            Self::Calibration(scale) => ScaleBound::Calibration(scale),
            Self::Pair(l, u, scale) => ScaleBound::Pair {
                lower: lower[l].clone(),
                upper: upper[u].clone(),
                scale,
            },
        }
    }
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

    /// The offset lines of this record: the calibration's bound first, then one per slot in slot order.
    pub fn offset_lines(&self) -> (Vec<OffsetLine>, Vec<OffsetLine>) {
        let cal = &self.record.calibration;
        let line = |slot: Option<&str>, mass_g, reading_g| OffsetLine {
            slot: slot.map(str::to_owned),
            mass_g,
            reading_g,
        };
        let mut lower = vec![line(None, cal.offset_g.lo(), Rational::ZERO)];
        let mut upper = vec![line(None, cal.offset_g.hi(), Rational::ZERO)];
        for mass in self.masses() {
            lower.push(line(
                Some(mass.slot),
                mass.programmed_g,
                mass.indicated_g.hi(),
            ));
            upper.push(line(
                Some(mass.slot),
                mass.programmed_g,
                mass.indicated_g.lo(),
            ));
        }
        (lower, upper)
    }

    /// Can one scale s and offset o reproduce every commanded mass m?
    /// Each indicated interval [l,h] imposes m - h*s <= o <= m - l*s.
    /// Intersect every lower line with every upper line, including the two
    /// constant calibration limits. The remaining scale interval is exact.
    /// An empty interval returns the two bounds that crossed (or the parallel
    /// pair that never meets) as the certificate. Arithmetic errors propagate.
    pub fn match_command(&self) -> FormulationResult<CommandVerdict> {
        let cal = &self.record.calibration;
        let (lower, upper) = self.offset_lines();
        let mut floor = Source::Calibration(cal.scale.lo());
        let mut ceiling = Source::Calibration(cal.scale.hi());
        for (l, low) in lower.iter().enumerate() {
            for (u, up) in upper.iter().enumerate() {
                let slope = up.reading_g.checked_sub(low.reading_g)?;
                let gap = up.mass_g.checked_sub(low.mass_g)?;
                if slope.is_zero() {
                    if gap.is_negative() {
                        return Ok(CommandVerdict::Incompatible(CommandConflict::Parallel {
                            lower: low.clone(),
                            upper: up.clone(),
                        }));
                    }
                } else {
                    let scale = gap.checked_div(slope)?;
                    // Strict comparisons keep the first pair in slot order on ties, so output is stable.
                    if slope.is_negative() {
                        if scale > floor.scale() {
                            floor = Source::Pair(l, u, scale);
                        }
                    } else if scale < ceiling.scale() {
                        ceiling = Source::Pair(l, u, scale);
                    }
                }
                if floor.scale() > ceiling.scale() {
                    return Ok(CommandVerdict::Incompatible(CommandConflict::Crossing {
                        floor: floor.bound(&lower, &upper),
                        ceiling: ceiling.bound(&lower, &upper),
                    }));
                }
            }
        }
        let (lo, hi) = (floor.scale(), ceiling.scale());
        let mut offset_g = cal.offset_g.lo();
        for line in &lower {
            offset_g = offset_g.max(line.mass_g.checked_sub(lo.checked_mul(line.reading_g)?)?);
        }
        let mut readings_g = BTreeMap::new();
        for mass in self.masses() {
            let reading = mass.programmed_g.checked_sub(offset_g)?.checked_div(lo)?;
            readings_g.insert(mass.slot.to_owned(), reading);
        }
        Ok(CommandVerdict::Compatible(CommandMatch {
            feasible_scale: RationalInterval::new(lo, hi)?,
            offset_g,
            readings_g,
        }))
    }
}

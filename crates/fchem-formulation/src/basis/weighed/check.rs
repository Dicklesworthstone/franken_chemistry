//! A separate check of command-match verdicts (FW-57.02). It reads the weighing record's own fields and confirms a
//! verdict by direct substitution: a witness must reproduce every programmed mass exactly from readings inside their
//! intervals, and a conflict must cite constraints that exist in the record and contradict each other. It never calls
//! [`WeighedFeed::match_command`] or [`WeighedFeed::offset_lines`] and shares none of their elimination code, so a
//! search bug cannot certify itself.

use super::WeighedFeed;
use super::command::{CommandConflict, CommandMatch, CommandVerdict, OffsetLine, ScaleBound};
use crate::{FormulationResult, Rational};

/// Which side of the offset an [`OffsetLine`] claims to bound.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Lower,
    Upper,
}

impl WeighedFeed {
    /// Confirm a verdict against this record. `Ok(())` means the witness or the conflict holds; `Err` says what
    /// failed. Arithmetic overflow while checking is a failure to confirm, never a pass.
    pub fn check_command(&self, verdict: &CommandVerdict) -> Result<(), String> {
        let outcome = match verdict {
            CommandVerdict::Compatible(found) => self.check_witness(found),
            CommandVerdict::Incompatible(conflict) => self.check_conflict(conflict),
        };
        outcome.unwrap_or_else(|refusal| {
            Err(format!(
                "arithmetic failed while checking: {}",
                refusal.reason
            ))
        })
    }

    fn check_witness(&self, found: &CommandMatch) -> FormulationResult<Result<(), String>> {
        let cal = &self.record.calibration;
        let scale = found.feasible_scale.lo();
        let offset = found.offset_g;
        if !cal.scale.contains(scale) || !cal.offset_g.contains(offset) {
            return Ok(Err(
                "the witness calibration is outside the declared support".into(),
            ));
        }
        if !found.readings_g.keys().eq(self.record.indicated_g.keys()) {
            return Ok(Err(
                "the witness does not give exactly one reading per slot".into(),
            ));
        }
        for (slot, reading) in &found.readings_g {
            if !self.record.indicated_g[slot].contains(*reading) {
                return Ok(Err(format!(
                    "the witness reading for {slot:?} is outside its interval"
                )));
            }
            let mass = reading.checked_mul(scale)?.checked_add(offset)?;
            if mass != self.programmed_g[slot] {
                return Ok(Err(format!(
                    "the witness does not reproduce the programmed mass of {slot:?}"
                )));
            }
        }
        // Convexity gives all intermediate scales. Feasibility of both endpoints alone would
        // also accept a truncated interval, so require a constraint blocking each extension.
        if !self.is_extreme(scale, Side::Lower)? {
            return Ok(Err(
                "the reported scale minimum is not the true minimum".into()
            ));
        }
        if !self.is_extreme(found.feasible_scale.hi(), Side::Upper)? {
            return Ok(Err(
                "the reported scale maximum is not the true maximum".into()
            ));
        }
        Ok(Ok(()))
    }

    /// At a feasible interior scale, only tight constraints can block a small change.
    /// At the minimum, reducing s must raise a tight lower line faster than a tight
    /// upper line (larger reading). At the maximum the order reverses. The balance's
    /// constant offset bounds have reading zero. This needs no pairwise search.
    fn is_extreme(&self, scale: Rational, side: Side) -> FormulationResult<bool> {
        let cal = &self.record.calibration;
        if !cal.scale.contains(scale) {
            return Ok(false);
        }
        let mut low = (cal.offset_g.lo(), Rational::ZERO);
        let mut high = (cal.offset_g.hi(), Rational::ZERO);
        for (slot, reading) in &self.record.indicated_g {
            let mass = self.programmed_g[slot];
            let key = |r: Rational| -> FormulationResult<_> {
                let value = mass.checked_sub(r.checked_mul(scale)?)?;
                let tie = if side == Side::Lower {
                    r
                } else {
                    r.checked_neg()?
                };
                Ok((value, tie))
            };
            low = low.max(key(reading.hi())?);
            high = high.min(key(reading.lo())?);
        }
        let edge = if side == Side::Lower {
            cal.scale.lo()
        } else {
            cal.scale.hi()
        };
        Ok(low.0 <= high.0 && (scale == edge || (low.0 == high.0 && low.1 > high.1)))
    }

    /// True when `line` is exactly the record's constraint for `side`.
    fn is_record_line(&self, line: &OffsetLine, side: Side) -> bool {
        let cal = &self.record.calibration;
        match &line.slot {
            None => {
                let mass = if side == Side::Lower {
                    cal.offset_g.lo()
                } else {
                    cal.offset_g.hi()
                };
                line.reading_g.is_zero() && line.mass_g == mass
            }
            Some(slot) => {
                let (Some(interval), Some(&programmed)) = (
                    self.record.indicated_g.get(slot),
                    self.programmed_g.get(slot),
                ) else {
                    return false;
                };
                let reading = if side == Side::Lower {
                    interval.hi()
                } else {
                    interval.lo()
                };
                line.mass_g == programmed && line.reading_g == reading
            }
        }
    }

    /// Recompute the scale bound a cited bound claims, or explain why it is not one of the record's.
    fn bound_value(
        &self,
        bound: &ScaleBound,
        side: Side,
    ) -> FormulationResult<Result<Rational, String>> {
        let cal = &self.record.calibration;
        match bound {
            ScaleBound::Calibration(scale) => {
                let end = if side == Side::Lower {
                    cal.scale.lo()
                } else {
                    cal.scale.hi()
                };
                Ok(if *scale == end {
                    Ok(end)
                } else {
                    Err("a cited calibration bound is not the record's".into())
                })
            }
            ScaleBound::Pair {
                lower,
                upper,
                scale,
            } => {
                if !self.is_record_line(lower, Side::Lower)
                    || !self.is_record_line(upper, Side::Upper)
                {
                    return Ok(Err("a cited line is not in the record".into()));
                }
                // lower <= upper at scale s means (upper.reading - lower.reading)·s <= upper.mass - lower.mass.
                let slope = upper.reading_g.checked_sub(lower.reading_g)?;
                let gap = upper.mass_g.checked_sub(lower.mass_g)?;
                let positive = !slope.is_negative() && !slope.is_zero();
                let wanted = if side == Side::Lower {
                    slope.is_negative()
                } else {
                    positive
                };
                if !wanted {
                    return Ok(Err(
                        "a cited pair does not bound the scale on the claimed side".into(),
                    ));
                }
                let value = gap.checked_div(slope)?;
                Ok(if value == *scale {
                    Ok(value)
                } else {
                    Err("a cited scale bound is miscomputed".into())
                })
            }
        }
    }

    fn check_conflict(&self, conflict: &CommandConflict) -> FormulationResult<Result<(), String>> {
        match conflict {
            CommandConflict::Parallel { lower, upper } => {
                if !self.is_record_line(lower, Side::Lower)
                    || !self.is_record_line(upper, Side::Upper)
                {
                    return Ok(Err("a cited line is not in the record".into()));
                }
                let parallel = upper.reading_g == lower.reading_g;
                let apart = upper.mass_g < lower.mass_g;
                Ok(if parallel && apart {
                    Ok(())
                } else {
                    Err("the cited lines can meet".into())
                })
            }
            CommandConflict::Crossing { floor, ceiling } => {
                let floor = match self.bound_value(floor, Side::Lower)? {
                    Ok(value) => value,
                    Err(why) => return Ok(Err(why)),
                };
                let ceiling = match self.bound_value(ceiling, Side::Upper)? {
                    Ok(value) => value,
                    Err(why) => return Ok(Err(why)),
                };
                Ok(if floor > ceiling {
                    Ok(())
                } else {
                    Err("the cited scale bounds do not cross".into())
                })
            }
        }
    }
}

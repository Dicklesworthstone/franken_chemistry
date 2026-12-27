//! Inverse water-vapour step on a fixed film (§§23.3 and 36.5, PROT-SORP-01).
//!
//! One humidity step, uniform initial concentration, constant surface concentration
//! on each exposed face and no flux elsewhere. Only water changes the mass.
//! The apparent diffusivity is Fick mutual in the polymer frame on a mass per
//! current volume basis. No activity law, network swelling or isotherm fit.
//!
//! Subtract the solution from the uniform final state. The deficit obeys exactly
//! the depletion problem in `super::slab`. For two exposed faces use symmetry at
//! the midplane. See docs/implementation/FILM_UPTAKE.md for the inverse bounds.

use std::collections::VecDeque;

use fchem_elements::enclosure::{
    Interval, interval_enclosure as span, rational_enclosure as enclose,
};
use fchem_elements::{Rational as Q, RationalInterval as Bounds, Refusal, RefusalCode, Result};

use super::slab;
use crate::domain;

pub const MAX_READINGS: usize = 64;
const MAX_CELLS: usize = 4096;
const MAX_RESPONSES: usize = 131_072;
const RESOLUTION: f64 = 1e-5;
const MEASURE: &str = "Weigh the same film at time zero, during uptake and through the late hold. Correct for the support and blank, check swelling and other mass loss, and bound the equilibrium mass independently.";

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub time_s: Q,
    /// Film only, including sorbate. Each interval is an independent allowance.
    pub mass_kg: Bounds,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub temperature_k: Q,
    pub initial_rh: Q,
    pub final_rh: Q,
    pub thickness_m: Bounds,
    pub exposed_faces: u8,
    pub late_start_s: Q,
    pub max_abs_rate_kg_s: Q,
    pub readings: Vec<Reading>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Last reading less first, with no extrapolation to infinite time.
    pub change_kg: Bounds,
    pub late_intervals: usize,
    pub worst_abs_rate_kg_s: Q,
    pub meets_rate_limit: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    /// k = D / (thickness / exposed_faces)^2, in inverse seconds.
    pub rate_per_s: Q,
    pub initial_kg: Q,
    pub equilibrium_kg: Q,
}

#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// Outer hull. Interior rates need not all be feasible.
    pub rate_per_s: Interval,
    pub apparent_mutual_m2_s: Interval,
    pub slow: Witness,
    pub fast: Witness,
    pub cells: usize,
}

#[derive(Debug)]
pub enum FitError {
    NotEquilibrated(Summary),
    Refused(Refusal),
}

impl From<Refusal> for FitError {
    fn from(error: Refusal) -> Self {
        Self::Refused(error)
    }
}

impl Step {
    /// Require every consecutive secant in the named window to meet the limit,
    /// for every value allowed by its two mass readings. This is a protocol
    /// check only. A small secant does not bound the residual uptake.
    pub fn summarize(&self) -> Result<Summary> {
        let rows = &self.readings;
        if !(4..=MAX_READINGS).contains(&rows.len()) || rows[0].time_s != Q::ZERO {
            return Err(domain(
                "give 4 to 64 readings starting at time zero",
                MEASURE,
            ));
        }
        if self.temperature_k <= Q::ZERO
            || self.initial_rh < Q::ZERO
            || self.final_rh > Q::ONE
            || self.initial_rh >= self.final_rh
        {
            return Err(domain(
                "expected positive absolute temperature and an increasing RH step within [0,1]",
                MEASURE,
            ));
        }
        if !(1..=2).contains(&self.exposed_faces) || self.thickness_m.lo() <= Q::ZERO {
            return Err(domain(
                "give a positive film thickness and one or two exposed faces",
                MEASURE,
            ));
        }
        if self.max_abs_rate_kg_s < Q::ZERO
            || self.late_start_s <= Q::ZERO
            || !rows.iter().any(|r| r.time_s == self.late_start_s)
        {
            return Err(domain(
                "name an observed positive late start time and a nonnegative mass rate limit",
                MEASURE,
            ));
        }
        if rows.iter().any(|r| r.mass_kg.lo() <= Q::ZERO) {
            return Err(domain(
                "all corrected film masses must be strictly positive",
                MEASURE,
            ));
        }
        let mut worst = Q::ZERO;
        let mut count = 0;
        for pair in rows.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.time_s <= a.time_s {
                return Err(domain("reading times must strictly increase", MEASURE));
            }
            if a.time_s >= self.late_start_s {
                count += 1;
                let change = b.mass_kg.checked_sub(a.mass_kg)?;
                let largest = change.hi().max(change.lo().checked_neg()?);
                worst = worst.max(largest.checked_div(b.time_s.checked_sub(a.time_s)?)?);
            }
        }
        if count < 2 {
            return Err(domain(
                "the late window needs at least two consecutive intervals",
                MEASURE,
            ));
        }
        Ok(Summary {
            change_kg: rows[rows.len() - 1].mass_kg.checked_sub(rows[0].mass_kg)?,
            late_intervals: count,
            worst_abs_rate_kg_s: worst,
            meets_rate_limit: worst <= self.max_abs_rate_kg_s,
        })
    }

    /// The equilibrium support is a separate premise, never the final reading
    /// re-used as if a finite hold guaranteed complete uptake.
    pub fn fit_constant_fick(&self, equilibrium_kg: Bounds) -> std::result::Result<Fit, FitError> {
        let measured = self.summarize()?;
        if !measured.meets_rate_limit {
            return Err(FitError::NotEquilibrated(measured));
        }
        let trace = Trace::new(&self.readings, equilibrium_kg)?;
        let distance = span(self.thickness_m) / Interval::point(f64::from(self.exposed_faces));
        Ok(trace.search(distance, MAX_CELLS)?)
    }
}

fn unresolved(reason: &str) -> Refusal {
    Refusal::new(RefusalCode::BoundUnproven, reason, MEASURE)
}

fn response(rate: Interval, time: Interval) -> Result<(Interval, Interval)> {
    let q = rate * time;
    // Both factors are nonnegative by construction, including the left limit.
    slab::fractions(Interval::new(q.lo().max(0.0), q.hi()))
}

/// The first and last constraints are the intercept and the independent
/// equilibrium range. Their uptake fractions are exactly 0 and 1.
struct Trace<'a> {
    rows: &'a [Reading],
    equilibrium: Bounds,
    times: Vec<Interval>,
    masses: Vec<Interval>,
    ceiling: f64,
}

impl<'a> Trace<'a> {
    fn new(rows: &'a [Reading], equilibrium: Bounds) -> Result<Self> {
        let initial = rows[0].mass_kg;
        if initial.hi() >= equilibrium.lo() {
            return Err(domain(
                "the equilibrium range must lie strictly above the initial mass",
                MEASURE,
            ));
        }
        // Mass must increase. Check the unrounded intervals before using floats.
        let mut largest = initial.lo();
        for row in rows {
            largest = largest.max(row.mass_kg.lo());
            if largest > row.mass_kg.hi() || largest > equilibrium.hi() {
                return Err(domain(
                    "the mass history rules out monotone uptake into the stated equilibrium range",
                    MEASURE,
                ));
            }
        }
        if largest <= initial.hi() {
            return Err(unresolved(
                "no resolved mass increase relative to the initial reading",
            ));
        }
        let times: Vec<_> = rows[1..].iter().map(|r| enclose(r.time_s)).collect();
        let mut masses: Vec<_> = rows.iter().map(|r| span(r.mass_kg)).collect();
        let end = span(equilibrium);
        masses.push(end);
        // Find a finite right boundary by proof, not by truncating the D axis.
        // For larger rates the minimum possible mass only increases.
        for (&time, &mass) in times.iter().zip(&masses[1..]).rev() {
            if mass.hi() < end.lo() {
                let ceiling = 64.0 / time.lo();
                let (up, retained) = response(Interval::point(ceiling), time)?;
                if (up * end + retained * masses[0]).lo() > mass.hi() {
                    return Ok(Self {
                        rows,
                        equilibrium,
                        times,
                        masses,
                        ceiling,
                    });
                }
            }
        }
        Err(unresolved(
            "no resolved transient below the equilibrium mass to bound fast diffusion",
        ))
    }

    fn curve(&self, rate: Interval) -> Result<Vec<(Interval, Interval)>> {
        let (zero, one) = (Interval::point(0.0), Interval::point(1.0));
        let mut curve = Vec::with_capacity(self.masses.len());
        curve.push((zero, one));
        for &t in &self.times {
            curve.push(response(rate, t)?);
        }
        curve.push((one, zero));
        Ok(curve)
    }

    /// Eliminate the common intercept a from l_i <= a + s F_i <= h_i.
    /// For i < j a necessary pair of inequalities is
    ///   l_j - h_i <= s (F_j - F_i) <= h_j - l_i .
    /// Exact F would make all these pair tests together sufficient as well.
    /// Rounding can admit extra candidates, never remove a feasible slope.
    fn slope(&self, curve: &[(Interval, Interval)]) -> Option<Interval> {
        let mut lo: f64 = 0.0;
        let mut hi = f64::INFINITY;
        for (i, &(f_i, r_i)) in curve.iter().enumerate() {
            for (j, &(f_j, r_j)) in curve[..i].iter().enumerate() {
                let change = self.masses[i] - self.masses[j];
                let (up, down) = (f_i - f_j, r_j - r_i);
                let minimum = up.lo().max(down.lo()).max(0.0);
                let maximum = up.hi().min(down.hi());
                if change.lo() > 0.0 {
                    if maximum <= 0.0 {
                        return None;
                    }
                    lo = lo.max((Interval::point(change.lo()) / Interval::point(maximum)).lo());
                }
                if minimum > 0.0 {
                    hi = hi.min((Interval::point(change.hi()) / Interval::point(minimum)).hi());
                }
                if lo > hi {
                    return None;
                }
            }
        }
        Some(Interval::new(lo, hi))
    }

    /// A point counts only after replaying its original mass constraints
    /// with inward test limits. The midpoint choices do not prune anything.
    fn witness(&self, rate: f64) -> Result<Option<Witness>> {
        let curve = self.curve(Interval::point(rate))?;
        let Some(slope) = self.slope(&curve) else {
            return Ok(None);
        };
        let uptake = slope.lo().midpoint(slope.hi());
        let (mut lo, mut hi) = (self.masses[0].lo(), self.masses[0].hi());
        for (&(f, _), &m) in curve.iter().zip(&self.masses) {
            let a = m - Interval::point(uptake) * f;
            lo = lo.max(a.lo());
            hi = hi.min(a.hi());
        }
        if lo > hi {
            return Ok(None);
        }
        let pick = |value: f64, range: Bounds| -> Result<Q> {
            Ok(Q::from_f64_exact(value)?.clamp(range.lo(), range.hi()))
        };
        let proposed = lo.midpoint(hi);
        let initial_kg = pick(proposed, self.rows[0].mass_kg)?;
        let equilibrium_kg = pick(proposed + uptake, self.equilibrium)?;
        let (a, b) = (enclose(initial_kg), enclose(equilibrium_kg));
        for (row, &(f, r)) in self.rows.iter().zip(&curve).skip(1) {
            let mass = a * r + b * f;
            if mass.lo() < enclose(row.mass_kg.lo()).hi()
                || mass.hi() > enclose(row.mass_kg.hi()).lo()
            {
                return Ok(None);
            }
        }
        Ok(Some(Witness {
            rate_per_s: Q::from_f64_exact(rate)?,
            initial_kg,
            equilibrium_kg,
        }))
    }

    fn search(&self, distance: Interval, limit: usize) -> Result<Fit> {
        let mut pending = VecDeque::from([(0.0, self.ceiling)]);
        let mut witnesses: Option<(Witness, Witness)> = None;
        let mut cells = 0;
        let limit = limit.min(MAX_RESPONSES / (2 * self.times.len()));
        // As witnesses improve the covered band can only expand. We need
        // the hull, not a claim that every interior point is realizable.
        let covered = |slow: Witness, fast: Witness| {
            let lower = enclose(slow.rate_per_s) * Interval::point((1.0 - RESOLUTION).next_down());
            let upper = enclose(fast.rate_per_s) * Interval::point((1.0 + RESOLUTION).next_up());
            Interval::new(lower.lo(), upper.hi())
        };
        while let Some((left, right)) = pending.pop_front() {
            if let Some((slow, fast)) = witnesses {
                let done = covered(slow, fast);
                if left >= done.lo() && right <= done.hi() {
                    continue;
                }
            }
            if cells >= limit {
                return Err(unresolved(
                    "the film search reached its cell budget before isolating both limits",
                ));
            }
            cells += 1;
            if self
                .slope(&self.curve(Interval::new(left, right))?)
                .is_none()
            {
                continue;
            }
            let mid = left.midpoint(right);
            if mid <= left || mid >= right {
                return Err(unresolved(
                    "the fit needs finer resolution than the supported arithmetic",
                ));
            }
            if let Some(w) = self.witness(mid)? {
                let (mut slow, mut fast) = witnesses.unwrap_or((w, w));
                if w.rate_per_s < slow.rate_per_s {
                    slow = w;
                }
                if w.rate_per_s > fast.rate_per_s {
                    fast = w;
                }
                witnesses = Some((slow, fast));
            }
            pending.push_back((left, mid));
            pending.push_back((mid, right));
        }
        let Some((slow, fast)) = witnesses else {
            return Err(domain(
                "no single constant diffusivity and common initial and equilibrium masses fit every reading",
                MEASURE,
            ));
        };
        let rate_per_s = covered(slow, fast);
        let apparent_mutual_m2_s = rate_per_s * distance * distance;
        if apparent_mutual_m2_s.lo() <= 0.0 || !apparent_mutual_m2_s.hi().is_finite() {
            return Err(unresolved(
                "the diffusivity range is not finite and strictly positive",
            ));
        }
        Ok(Fit {
            rate_per_s,
            apparent_mutual_m2_s,
            slow,
            fast,
            cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhausting_a_budget_does_not_return_a_partial_search() {
        let rows = [
            Reading {
                time_s: Q::ZERO,
                mass_kg: Bounds::point(Q::ONE),
            },
            Reading {
                time_s: Q::ONE,
                mass_kg: Bounds::point(Q::integer(2)),
            },
        ];
        let trace = Trace::new(&rows, Bounds::point(Q::integer(3))).unwrap();
        assert_eq!(
            trace.search(Interval::point(1.0), 0).unwrap_err().code,
            RefusalCode::BoundUnproven
        );
    }
}

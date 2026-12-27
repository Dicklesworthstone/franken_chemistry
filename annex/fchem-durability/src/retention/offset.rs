//! One additive thermometer correction applied to every recorded heating ramp.
//! In elapsed seconds, changing it translates both edges at the same speed.

use super::ramp::{area, elapsed, interpolate, reference};
use super::{GainMode, I, Observation, R, Result, Series, analyze, at, refuse};
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct CorrectedBand {
    /// Requested temperatures on the corrected scale.
    pub start_k: R,
    pub end_k: R,
    /// Corrected K = indicated K + offset K.
    pub offset_k: I,
    pub duration_s: R,
    pub cycles: Vec<CorrectedCycle>,
}

#[derive(Debug)]
pub struct CorrectedCycle {
    pub cycle_index: u32,
    pub indicated_mj: I,
    pub total_mj: I,
    pub j_per_g_original: I,
    pub change_j_per_g_original: I,
    /// Offsets attaining the two heat bounds and the two change bounds respectively.
    /// An extremum on one row need not be simultaneous with one on another row.
    pub min_heat_offset_k: R,
    pub max_heat_offset_k: R,
    pub min_change_offset_k: R,
    pub max_change_offset_k: R,
}

type Curve<'a> = &'a [(R, R)];

fn power(curve: Curve<'_>, time: R) -> Result<R> {
    let at = curve.partition_point(|&(t, _)| t < time);
    let (left, right) = curve.split_at(at);
    match (left.last(), right.first()) {
        (_, Some(&(t, value))) if time == t => Ok(value),
        (Some(&a), Some(&b)) => interpolate(a, b, time),
        _ => Err(refuse(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            "the corrected interval leaves the sampled heating ramp",
            "Check the thermometer correction and both recorded endpoints.",
        )),
    }
}

struct Sweep {
    starts: I,
    width: R,
    rate: R,
    max_offset: R,
}

impl Sweep {
    fn new(series: &Series, start: R, end: R, offset: I) -> Result<Self> {
        if start <= R::ZERO || start >= end {
            return Err(refuse(
                "FCHEM-PROT-EXTRACT-UNDEFINED",
                "a corrected band requires two increasing positive temperatures",
                "Give the lower corrected temperature first and the upper one second, in K.",
            ));
        }
        // Only the earliest start and the latest end need checking. Never
        // silently restrict the thermometer interval to make a scan fit.
        let first = start.checked_sub(offset.hi())?;
        let last = end.checked_sub(offset.lo())?;
        let window = series.program.window_k;
        if !window.contains(first)
            || !window.contains(last)
            || window.lo().checked_add(offset.lo())? <= R::ZERO
        {
            return Err(refuse(
                "FCHEM-PROT-EXTRACT-UNDEFINED",
                format!(
                    "the offset needs indicated temperatures from {first} to {last} K in the recorded window {window} K and a positive corrected ramp"
                ),
                "Subtract the same correction from both requested temperatures. Check its sign and extend the scan to cover every allowed setting.",
            ));
        }
        let a = elapsed(series, first)?;
        let b = elapsed(series, start.checked_sub(offset.lo())?)?;
        Ok(Self {
            starts: I::new(a, b)?,
            width: elapsed(series, last)?.checked_sub(b)?,
            rate: series.program.scan_rate_k_min,
            max_offset: offset.hi(),
        })
    }

    fn offset(&self, time: R) -> Result<R> {
        let shift = time
            .checked_sub(self.starts.lo())?
            .checked_mul(self.rate)?
            .checked_div(R::integer(60))?;
        Ok(self.max_offset.checked_sub(shift)?)
    }

    /// A derivative can change slope whenever either edge crosses a knot
    /// of either trace, even if the readings were taken at different times.
    fn cuts(&self, initial: Curve<'_>, visit: Curve<'_>) -> Result<BTreeSet<R>> {
        let mut times = BTreeSet::from([self.starts.lo(), self.starts.hi()]);
        for &(t, _) in initial.iter().chain(visit) {
            for edge in [t, t.checked_sub(self.width)?] {
                if self.starts.contains(edge) {
                    times.insert(edge);
                }
            }
        }
        Ok(times)
    }
}

// A single scan, or a signed difference of two scans with fixed gain factors.
struct Signal<'a> {
    visit: Curve<'a>,
    gain: R,
    subtract: Option<(Curve<'a>, R)>,
}

impl Signal<'_> {
    fn measure(&self, read: impl Fn(Curve<'_>) -> Result<R>) -> Result<R> {
        let later = read(self.visit)?.checked_mul(self.gain)?;
        match self.subtract {
            None => Ok(later),
            Some((first, gain)) => Ok(later.checked_sub(read(first)?.checked_mul(gain)?)?),
        }
    }
}

#[derive(Clone, Copy)]
struct Extremes {
    min: R,
    max: R,
    at_min: R,
    at_max: R,
}

impl Extremes {
    fn point(t: R, value: R) -> Self {
        Self {
            min: value,
            max: value,
            at_min: t,
            at_max: t,
        }
    }

    fn include(&mut self, t: R, value: R) {
        if value < self.min {
            self.min = value;
            self.at_min = t;
        }
        if value > self.max {
            self.max = value;
            self.at_max = t;
        }
    }
}

/// If H(t) integrates from t to t + width, H'(t) = P(t + width) - P(t).
/// Between consecutive cuts this derivative is linear. Integrate it once
/// to reach the next cut, and also to its zero if strictly inside the piece.
fn extrema(sweep: &Sweep, cuts: &BTreeSet<R>, signal: Signal<'_>) -> Result<Extremes> {
    let mut t = sweep.starts.lo();
    let mut heat = signal.measure(|curve| area(curve, t, t.checked_add(sweep.width)?))?;
    let mut found = Extremes::point(t, heat);
    if cuts.len() == 1 {
        return Ok(found);
    }
    let slope = |s: R| {
        signal.measure(|curve| {
            Ok(power(curve, s.checked_add(sweep.width)?)?.checked_sub(power(curve, s)?)?)
        })
    };
    let mut d = slope(t)?;
    for &next in cuts.iter().skip(1) {
        let e = slope(next)?;
        let span = next.checked_sub(t)?;
        if (d < R::ZERO && e > R::ZERO) || (d > R::ZERO && e < R::ZERO) {
            let step = span.checked_mul(d.checked_div(d.checked_sub(e)?)?)?;
            let increment = step.checked_mul(d)?.checked_div(R::integer(2))?;
            found.include(t.checked_add(step)?, heat.checked_add(increment)?);
        }
        let mean = d.checked_add(e)?.checked_div(R::integer(2))?;
        heat = heat.checked_add(span.checked_mul(mean)?)?;
        found.include(next, heat);
        (t, d) = (next, e);
    }
    Ok(found)
}

fn corrected_cycle(
    series: &Series,
    sweep: &Sweep,
    initial: Curve<'_>,
    row: &Observation,
) -> Result<CorrectedCycle> {
    let power = row.heating_power_mw()?;
    let visit = power.as_slice();
    let cuts = sweep.cuts(initial, visit)?;
    let heat = extrema(
        sweep,
        &cuts,
        Signal {
            visit,
            gain: R::ONE,
            subtract: None,
        },
    )?;
    let mass = series.program.original_mass_mg;
    let gain = row.scan.trace.correction_gain;
    let indicated_mj = I::new(heat.min, heat.max)?;
    let total_mj = indicated_mj.checked_mul(gain)?;
    let difference = |g, g0| {
        extrema(
            sweep,
            &cuts,
            Signal {
                visit,
                gain: g,
                subtract: Some((initial, g0)),
            },
        )
    };
    // Nonnegative signals make the adverse pair of independent gains
    // the same at every t. A shared gain instead multiplies the *difference*.
    let (change, lo, hi) = if row.scan.cycle_index == 0 {
        (I::point(R::ZERO), sweep.starts.lo(), sweep.starts.lo())
    } else if series.program.gain_mode == GainMode::Shared {
        let diff = difference(R::ONE, R::ONE)?;
        (
            I::new(diff.min, diff.max)?.checked_mul(gain)?,
            diff.at_min,
            diff.at_max,
        )
    } else {
        let g0 = reference(series)?.scan.trace.correction_gain;
        let low = difference(gain.lo(), g0.hi())?;
        let high = difference(gain.hi(), g0.lo())?;
        (I::new(low.min, high.max)?, low.at_min, high.at_max)
    };
    Ok(CorrectedCycle {
        cycle_index: row.scan.cycle_index,
        indicated_mj,
        total_mj,
        j_per_g_original: total_mj.checked_div(mass)?,
        change_j_per_g_original: change.checked_div(mass)?,
        min_heat_offset_k: sweep.offset(heat.at_min)?,
        max_heat_offset_k: sweep.offset(heat.at_max)?,
        min_change_offset_k: sweep.offset(lo)?,
        max_change_offset_k: sweep.offset(hi)?,
    })
}

/// Compare heat between corrected temperatures. All visits and both edges
/// use one unknown additive offset. No omitted heat belongs in this band.
pub fn analyze_corrected(
    text: &str,
    start_k: R,
    end_k: R,
    offset_k: I,
) -> Result<(Series, CorrectedBand)> {
    let series = analyze(text)?;
    let sweep = Sweep::new(&series, start_k, end_k, offset_k)?;
    let initial = reference(&series)?
        .heating_power_mw()
        .map_err(|e| at(0, e))?;
    let cycles = series
        .observations
        .iter()
        .map(|row| {
            corrected_cycle(&series, &sweep, &initial, row).map_err(|e| at(row.scan.cycle_index, e))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((
        series,
        CorrectedBand {
            start_k,
            end_k,
            offset_k,
            duration_s: sweep.width,
            cycles,
        },
    ))
}

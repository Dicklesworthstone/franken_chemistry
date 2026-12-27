//! Cumulative and band-limited indicated response on a programmed heating ramp.
//! No inversion for specimen temperature, instrumental lag or phase fraction.

use super::{GainMode, I, Observation, R, Result, Series, analyze, at, refuse};
use fchem_formulation::basis::pcm_budget::trace::{DscTail, HeatFlowSign};

#[derive(Debug)]
pub struct Ramp {
    pub through_k: R,
    pub elapsed_s: R,
    pub cycles: Vec<RampCycle>,
}

#[derive(Debug)]
pub struct RampCycle {
    pub cycle_index: u32,
    /// Area of the interpolated part, excluding both omitted ends.
    pub in_window_mj: R,
    /// A cumulative reading includes possible response before the first sample.
    /// A reading between two temperatures excludes all unrecorded response.
    pub indicated_mj: I,
    pub total_mj: I,
    pub j_per_g_original: I,
    /// Undefined when this visit's full heat can be zero.
    pub fraction_of_scan: Option<I>,
    /// Response in the selected portion divided by cycle zero's *full* heat.
    pub fraction_of_initial_full: I,
}

/// Signal inside a programmed temperature band, excluding *both* tails.
#[derive(Debug)]
pub struct Band {
    pub start_k: R,
    pub end_k: R,
    pub duration_s: R,
    pub cycles: Vec<BandCycle>,
}

#[derive(Debug)]
pub struct BandCycle {
    pub response: RampCycle,
    /// Heat in this band divided by the heat in the same band at visit zero.
    /// Undefined on every row if the reference signal here is zero.
    pub retention: Option<I>,
    /// Corrected heat in this band minus the reference, per original gram.
    pub change_j_per_g_original: I,
}

impl Observation {
    /// Elapsed seconds and baseline-subtracted indicated mW, endotherm positive.
    /// A cumulative or local heating law needs a nonnegative signal everywhere.
    /// Omitted response and the gain are still separate at this stage.
    pub fn heating_power_mw(&self) -> Result<Vec<(R, R)>> {
        let trace = &self.scan.trace;
        if trace.window_correction_mj != I::point(R::ZERO) {
            return Err(refuse(
                "FCHEM-PROT-EXTRACT-UNDEFINED",
                "a whole-window correction cannot locate the residual along the ramp",
                "Establish the local response or use durability retention without --through-k or --between-k for full heat only.",
            ));
        }
        let mut samples = Vec::with_capacity(trace.samples.len());
        for point in &trace.samples {
            let power = match trace.sign {
                HeatFlowSign::EndothermPositive => {
                    point.indicated_mw.checked_sub(point.baseline_mw)?
                }
                HeatFlowSign::ExothermPositive => {
                    point.baseline_mw.checked_sub(point.indicated_mw)?
                }
            };
            if power < R::ZERO {
                return Err(refuse(
                    "FCHEM-PROT-EXTRACT-UNDEFINED",
                    "negative melting excess prevents interpreting the cumulative signal as a fraction",
                    "Check the sign, baseline and event isolation or use durability retention without --through-k or --between-k for signed integration.",
                ));
            }
            samples.push((point.time_s, power));
        }
        Ok(samples)
    }
}

#[derive(Clone, Copy)]
enum Portion {
    Through(R),
    Between(R, R),
}

pub(super) fn interpolate((a, p): (R, R), (b, q): (R, R), t: R) -> Result<R> {
    if t == a {
        return Ok(p);
    }
    if t == b {
        return Ok(q);
    }
    let part = t.checked_sub(a)?.checked_div(b.checked_sub(a)?)?;
    Ok(p.checked_add(q.checked_sub(p)?.checked_mul(part)?)?)
}

/// Clip each segment before integrating. This avoids subtracting uncertain
/// cumulative areas and never asks an omitted tail to fall inside the scan.
pub(super) fn area(curve: &[(R, R)], from: R, to: R) -> Result<R> {
    let mut area = R::ZERO;
    for (&left, &right) in curve.iter().zip(curve.iter().skip(1)) {
        if left.0 >= to {
            break;
        }
        if right.0 <= from {
            continue;
        }
        let a = left.0.max(from);
        let b = right.0.min(to);
        let mean = interpolate(left, right, a)?
            .checked_add(interpolate(left, right, b)?)?
            .checked_div(R::integer(2))?;
        area = area.checked_add(mean.checked_mul(b.checked_sub(a)?)?)?;
    }
    Ok(area)
}

fn partial(row: &Observation, portion: Portion) -> Result<R> {
    let (from, to) = match portion {
        Portion::Through(end) => (R::ZERO, end),
        Portion::Between(start, end) => (start, end),
    };
    // Validate the entire profile, even where it contributes only to the denominator.
    area(&row.heating_power_mw()?, from, to)
}

fn cycle(
    series: &Series,
    first: &Observation,
    row: &Observation,
    portion: Portion,
) -> Result<RampCycle> {
    let inside = partial(row, portion)?;
    let full = row.heat.full_indicated_mj;
    let trace = &row.scan.trace;
    // For two-sided support T, the part before the window can be anywhere
    // in [0,T]. For first-order return the entire omitted area is later.
    let split = matches!(portion, Portion::Through(_))
        && matches!(trace.tail, Some(DscTail::Bounded { .. }));
    let indicated = if split {
        I::new(
            inside,
            inside.checked_add(full.hi().checked_sub(row.heat.trapezoid_mj)?)?,
        )?
    } else {
        I::point(inside)
    };
    let fraction = if full.lo() == R::ZERO {
        None
    } else if split {
        // With total window area A and prefix B, extrema over the split
        // are B/(A+T) and (B+T)/(A+T). Both are widest at the largest T.
        Some(indicated.checked_div(I::point(full.hi()))?)
    } else {
        Some(indicated.checked_div(full)?)
    };
    let total = indicated.checked_mul(trace.correction_gain)?;
    let fraction_of_initial_full = if row.scan.cycle_index == 0 {
        fraction.ok_or_else(|| {
            refuse(
                "FCHEM-PROT-EXTRACT-UNDEFINED",
                "the reference heat can be zero",
                "Establish strictly positive full melting heat at cycle zero.",
            )
        })?
    } else {
        match series.program.gain_mode {
            GainMode::Shared => indicated.checked_div(first.heat.full_indicated_mj)?,
            GainMode::PerScan => total.checked_div(first.total_mj)?,
        }
    };
    Ok(RampCycle {
        cycle_index: row.scan.cycle_index,
        in_window_mj: inside,
        indicated_mj: indicated,
        total_mj: total,
        j_per_g_original: total.checked_div(series.program.original_mass_mg)?,
        fraction_of_scan: fraction,
        fraction_of_initial_full,
    })
}

pub(super) fn elapsed(series: &Series, temperature: R) -> Result<R> {
    let p = &series.program;
    if !p.window_k.contains(temperature) {
        return Err(refuse(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!("cutoff {temperature} K is outside the programmed heating window"),
            "Use a temperature inside window_k or extend the measured scan.",
        ));
    }
    Ok(temperature
        .checked_sub(p.window_k.lo())?
        .checked_div(p.scan_rate_k_min)?
        .checked_mul(R::integer(60))?)
}

pub(super) fn reference(series: &Series) -> Result<&Observation> {
    series.observations.first().ok_or_else(|| {
        refuse(
            "FCHEM-ID-MISSING-AXIS",
            "missing reference scan",
            "Supply a full acquisition at cycle zero.",
        )
    })
}

fn band_row(
    series: &Series,
    row: &Observation,
    response: RampCycle,
    initial: Option<&BandCycle>,
) -> Result<BandCycle> {
    // An acquisition divided by itself is exact even with per-scan gains,
    // except if the reference gives no signal inside the band.
    let Some(first) = initial else {
        return Ok(BandCycle {
            retention: (!response.indicated_mj.contains_zero()).then_some(I::point(R::ONE)),
            change_j_per_g_original: I::point(R::ZERO),
            response,
        });
    };
    let initial = &first.response;
    let (delta, numerator, denominator) = match series.program.gain_mode {
        GainMode::Shared => (
            response
                .indicated_mj
                .checked_sub(initial.indicated_mj)?
                .checked_mul(row.scan.trace.correction_gain)?,
            response.indicated_mj,
            initial.indicated_mj,
        ),
        GainMode::PerScan => (
            response.total_mj.checked_sub(initial.total_mj)?,
            response.total_mj,
            initial.total_mj,
        ),
    };
    Ok(BandCycle {
        response,
        retention: if denominator.contains_zero() {
            None
        } else {
            Some(numerator.checked_div(denominator)?)
        },
        // Divide *after* differencing. The original mass is one weighing.
        change_j_per_g_original: delta.checked_div(series.program.original_mass_mg)?,
    })
}

/// Compare repeated scans over one common programmed temperature interval.
/// Both endpoints must lie on the acquired trace. Omitted response still
/// contributes to the full-heat denominators, never to the band numerator.
pub fn analyze_between(text: &str, start_k: R, end_k: R) -> Result<(Series, Band)> {
    let series = analyze(text)?;
    if start_k >= end_k {
        return Err(refuse(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            "a heating band requires two increasing temperatures",
            "Give the lower endpoint first and a higher endpoint within window_k.",
        ));
    }
    let start = elapsed(&series, start_k)?;
    let end = elapsed(&series, end_k)?;
    let portion = Portion::Between(start, end);
    let first = reference(&series)?;
    let mut cycles = Vec::with_capacity(series.observations.len());
    for row in &series.observations {
        let result = cycle(&series, first, row, portion)
            .and_then(|response| band_row(&series, row, response, cycles.first()))
            .map_err(|e| at(row.scan.cycle_index, e))?;
        cycles.push(result);
    }
    Ok((
        series,
        Band {
            start_k,
            end_k,
            duration_s: end.checked_sub(start)?,
            cycles,
        },
    ))
}

/// Evaluate full retention and cumulative ramp response on the same series.
/// Assumes the indicated excess power follows the measured polygon exactly.
/// A zero net area correction alone is not evidence for this assumption.
pub fn analyze_through(text: &str, through_k: R) -> Result<(Series, Ramp)> {
    let series = analyze(text)?;
    let elapsed_s = elapsed(&series, through_k)?;
    let first = reference(&series)?;
    let cycles = series
        .observations
        .iter()
        .map(|row| {
            cycle(&series, first, row, Portion::Through(elapsed_s))
                .map_err(|e| at(row.scan.cycle_index, e))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((
        series,
        Ramp {
            through_k,
            elapsed_s,
            cycles,
        },
    ))
}

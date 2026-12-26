//! Sampled PROT-TACK-01 withdrawal endpoints (§8.3, §23.4, §39).
//! Values describe an authored trace under piecewise-linear interpolation.
//! Neither a measurement-event registration nor an acceptance decision is made here.

use crate::{Rational, Refusal, RefusalCode, Result};
use fchem_elements::RationalInterval;

pub const MAX_TACK_SAMPLES: usize = 16_384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TackTraceOrigin {
    /// The caller identifies the source as a physical measurement.
    DeclaredMeasurement,
    /// A synthetic trace with known answers for the reduction.
    SyntheticControl,
}

impl TackTraceOrigin {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::DeclaredMeasurement => "declared-measurement",
            Self::SyntheticControl => "synthetic-control",
        }
    }
}

/// Method axes of one withdrawal. All quantities use the units in their names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTackMethod {
    pub probe_material: String,
    /// Includes shape and dimensions, e.g. "flat punch, 10 mm diameter".
    pub probe_geometry: String,
    pub probe_surface_finish: String,
    pub contact_time_s: Rational,
    pub contact_pressure_pa: Rational,
    pub debond_rate_m_s: Rational,
    pub temperature_k: Rational,
    /// Fraction from zero to one, inclusive.
    pub relative_humidity: Rational,
    pub film_thickness_m: Rational,
    pub substrate: String,
    pub contamination: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WithdrawalSample {
    pub separation_m: Rational,
    /// Baseline-corrected. Positive means tension, negative means compression.
    pub tensile_force_n: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeTackTrace {
    pub method: ProbeTackMethod,
    pub origin: TackTraceOrigin,
    pub specimen: String,
    pub checkpoint: String,
    pub trace_source: String,
    pub baseline_source: String,
    /// Original contact area, not the evolving load-bearing area.
    pub original_area_m2: Rational,
    pub area_source: String,
    pub failure_mode: String,
    pub residue: String,
    pub samples: Vec<WithdrawalSample>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TackReduction<'a> {
    pub trace: &'a ProbeTackTrace,
    /// Maximum sampled tensile force divided by original area.
    pub max_stress_pa: Rational,
    /// Integral of positive tensile force over withdrawal, per original area. A single point, unless the exact fraction
    /// is too long to keep. Then these are bounds, rounded outwards.
    pub work_j_m2: RationalInterval,
}

/// What a trace adds to the work after its force was back at the baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreeTail {
    /// The number of the first such sample behind the peak, counted from 1. The trace can end there: its force is not above
    /// the lowest baseline that the calibration allows.
    pub back_at_sample: usize,
    /// Part of [`TackReduction::work_j_m2`].
    pub work_j_m2: RationalInterval,
    /// The most that the calibration allows. Without one, the upper end of `work_j_m2`.
    pub highest_j_m2: Rational,
    /// What is left if the force below the baseline is subtracted, up to the sample at which that is most. Noise cancels that
    /// way, and a pull does not. A cut at `back_at_sample` loses about that much of a pull.
    pub pull_j_m2: Rational,
    /// The number of the first sample from there on at which the trace can end.
    pub pull_ends_at_sample: usize,
}

fn undefined(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::ExtractUndefined,
        reason,
        "Supply a complete baseline-corrected withdrawal, increasing separation in m, tension positive in N, and a sourced positive original contact area in m².",
    )
}

fn missing(axis: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MissingAxis,
        format!("missing or invalid probe-tack field: {axis}"),
        "Supply the PROT-TACK-01 method axes and the specimen, checkpoint, baseline, area and trace sources; record unknown failure mode or residue explicitly.",
    )
}

impl ProbeTackTrace {
    /// Reduce the tensile part of the complete debond segment. Starts and ends
    /// at or below the declared zero-force baseline. A segment crossing zero
    /// contributes only its tensile triangle under linear interpolation.
    pub fn reduce(&self) -> Result<TackReduction<'_>> {
        self.described()?;
        let (peak, work) = tensile_curve(&self.samples, Rational::ZERO)?;
        Ok(TackReduction {
            trace: self,
            max_stress_pa: peak.checked_div(self.original_area_m2)?,
            work_j_m2: work.checked_div(RationalInterval::point(self.original_area_m2))?,
        })
    }

    /// Whether the method, the sources and the area are given.
    fn described(&self) -> Result<()> {
        let method = &self.method;
        for (axis, value) in [
            ("probe_material", &method.probe_material),
            ("probe_geometry", &method.probe_geometry),
            ("probe_surface_finish", &method.probe_surface_finish),
            ("substrate", &method.substrate),
            ("contamination", &method.contamination),
            ("specimen", &self.specimen),
            ("checkpoint", &self.checkpoint),
            ("trace_source", &self.trace_source),
            ("baseline_source", &self.baseline_source),
            ("area_source", &self.area_source),
            ("failure_mode", &self.failure_mode),
            ("residue", &self.residue),
        ] {
            if value.trim().is_empty() || value.len() > 1024 || value.chars().any(char::is_control) {
                return Err(missing(axis));
            }
        }
        for (axis, value) in [
            ("debond_rate_m_s", method.debond_rate_m_s),
            ("temperature_k", method.temperature_k),
            ("film_thickness_m", method.film_thickness_m),
        ] {
            if value <= Rational::ZERO {
                return Err(missing(axis));
            }
        }
        if method.contact_pressure_pa.is_negative() || method.contact_time_s.is_negative() {
            return Err(missing("contact pressure or dwell time"));
        }
        if !(Rational::ZERO..=Rational::ONE).contains(&method.relative_humidity) {
            return Err(missing("relative_humidity"));
        }
        if self.original_area_m2 <= Rational::ZERO {
            return Err(undefined("original contact area must be strictly positive"));
        }
        Ok(())
    }

    /// The work that was added after the force had first come back to the baseline behind the peak, or `None` if nothing was
    /// or if the trace is not complete. The force of a probe that hangs free is noise around zero, and its positive half
    /// counts as work. A second lobe of a real pull looks alike, so [`Self::reduce`] leaves nothing out.
    pub fn free_tail(&self, calibration: Option<&TackCalibration>) -> Result<Option<FreeTail>> {
        let lowest = calibration.map_or(Rational::ZERO, |bounds| bounds.baseline_offset_n.lo());
        let Some((first, last)) = back_at(&self.samples, lowest) else {
            return Ok(None);
        };
        if first == last || last + 1 != self.samples.len() {
            return Ok(None);
        }
        let tail = Self { samples: self.samples[first..].to_vec(), ..self.clone() };
        let work_j_m2 = tail.reduce()?.work_j_m2;
        let highest_j_m2 = match calibration {
            Some(bounds) => tail.reduce_with_calibration(bounds)?.work_j_m2.hi(),
            None => work_j_m2.hi(),
        };
        if highest_j_m2.is_zero() {
            return Ok(None);
        }
        // The highest value on the way, and not the last one: a zero that drifts down would use a real pull up again.
        let (mut net, mut most, mut end) = (RationalInterval::point(Rational::ZERO), Rational::ZERO, 0);
        for (at, pair) in tail.samples.windows(2).enumerate() {
            let sum = pair[0].tensile_force_n.checked_add(pair[1].tensile_force_n)?;
            let width = pair[1].separation_m.checked_sub(pair[0].separation_m)?;
            net = add_work(net, sum.checked_div(Rational::integer(2))?.checked_mul(width)?)?;
            if net.hi() > most {
                (most, end) = (net.hi(), at + 1);
            }
        }
        end += tail.samples[end..].iter().take_while(|sample| sample.tensile_force_n > lowest).count();
        Ok(Some(FreeTail {
            back_at_sample: first + 1,
            work_j_m2,
            highest_j_m2,
            pull_j_m2: most.checked_div(self.original_area_m2)?,
            pull_ends_at_sample: first + end + 1,
        }))
    }
}

/// An exact sum of work is kept up to this size of its numerator and denominator. That leaves room for the area and the
/// calibration factors that follow.
const LONGEST_WORK: u128 = 1_000_000_000_000_000_000_000_000;
/// Beyond that, the ends of the sum are kept as multiples of 1 N m divided by two to this power. For an area of 0.1 cm²
/// and the most samples, that widens the work by less than 1e-6 J/m².
const WORK_BITS: u32 = 53;

/// The nearest multiple below `value`, or above it if `up`.
fn rounded_work(value: Rational, up: bool) -> Result<Rational> {
    let divisor = value.denominator().unsigned_abs();
    let whole = value.numerator().div_euclid(value.denominator());
    // Long division, one binary digit at a time. The rest is below 2^127, so twice the rest fits.
    let mut rest = value.numerator().rem_euclid(value.denominator()).unsigned_abs();
    let mut digits = 0_i128;
    for _ in 0..WORK_BITS {
        rest *= 2;
        digits = 2 * digits + i128::from(rest >= divisor);
        rest %= divisor;
    }
    let part = Rational::new(digits + i128::from(up && rest != 0), 1 << WORK_BITS)?;
    Rational::integer(whole).checked_add(part)
}

/// Add one piece of work. Every zero crossing brings a denominator of its own, so the exact sum of a noisy trace grows
/// without end.
fn add_work(sum: RationalInterval, piece: Rational) -> Result<RationalInterval> {
    let short = |value: Rational| {
        value.numerator().unsigned_abs().max(value.denominator().unsigned_abs()) <= LONGEST_WORK
    };
    if let (Ok(lo), Ok(hi)) = (sum.lo().checked_add(piece), sum.hi().checked_add(piece))
        && short(lo)
        && short(hi)
    {
        return RationalInterval::new(lo, hi);
    }
    RationalInterval::new(
        rounded_work(sum.lo(), false)?.checked_add(rounded_work(piece, false)?)?,
        rounded_work(sum.hi(), true)?.checked_add(rounded_work(piece, true)?)?,
    )
}

fn peak_at(samples: &[WithdrawalSample]) -> Option<usize> {
    let peak = samples.iter().map(|sample| sample.tensile_force_n).max()?;
    samples.iter().position(|sample| sample.tensile_force_n == peak)
}

/// The first and the last sample behind the peak at which the force is not above the baseline.
fn back_at(samples: &[WithdrawalSample], baseline_offset_n: Rational) -> Option<(usize, usize)> {
    let peak = peak_at(samples)?;
    let back = |sample: &WithdrawalSample| sample.tensile_force_n <= baseline_offset_n;
    let first = samples[peak..].iter().position(back)?;
    let last = samples[peak..].iter().rposition(back)?;
    Some((peak + first, peak + last))
}

/// How a refusal calls the baseline. With calibration bounds, the curve is reduced for the lowest one too.
fn named(baseline_offset_n: Rational) -> &'static str {
    if baseline_offset_n.is_negative() {
        "the lowest baseline that `baseline_offset_n` allows"
    } else {
        "the baseline"
    }
}

/// The first sample is above the baseline. The numbers of samples count from 1, and no reading is repeated.
fn no_onset(samples: &[WithdrawalSample], baseline_offset_n: Rational) -> Refusal {
    let line = named(baseline_offset_n);
    let ahead = peak_at(samples).and_then(|peak| {
        samples[..peak].iter().position(|sample| sample.tensile_force_n <= baseline_offset_n)
    });
    let (found, repair) = match ahead {
        Some(at) => (
            format!("sample {} ahead of the peak is not", at + 1),
            format!(
                "If the pull had not begun before sample {}, take out the samples ahead of it. Otherwise the record has to begin earlier, while the probe is still pressed on.",
                at + 1
            ),
        ),
        None => (
            "no sample ahead of the peak is at or below it".to_owned(),
            if back_at(samples, Rational::ZERO).is_none() {
                "The record has to begin while the probe is still pressed on. If it does, the whole curve lies too high: subtract the force of the free probe from every sample, and say so in `baseline_source`."
            } else if baseline_offset_n.is_negative() {
                "The record has to begin while the probe is still pressed on, with a force below that baseline. Or measure the force of the free probe more closely and narrow `baseline_offset_n`."
            } else {
                "The record has to begin while the probe is still pressed on, with a force below zero."
            }
            .to_owned(),
        ),
    };
    Refusal::new(
        RefusalCode::ExtractUndefined,
        format!("withdrawal omits a tensile onset: the first sample is above {line}, and {found}"),
        repair,
    )
}

/// The last sample is above the baseline.
fn no_return(samples: &[WithdrawalSample], baseline_offset_n: Rational) -> Refusal {
    let line = named(baseline_offset_n);
    let (found, repair) = match back_at(samples, baseline_offset_n) {
        Some((first, last)) => {
            let (first, last) = (first + 1, last + 1);
            let (when, more) = if first == last {
                (format!("at sample {first}"), String::new())
            } else {
                (
                    format!("at sample {first} for the first time and at sample {last} for the last time"),
                    format!(" The answer then says how much of the work was added behind sample {first}, and how to tell whether the trace can be cut there."),
                )
            };
            (
                format!("The force had come back to it {when}"),
                format!(
                    "If the probe hung free at the end, take out the samples behind sample {last}.{more} If the film still pulled at the end, record until the probe is free."
                ),
            )
        }
        None => (
            "No sample behind the peak is at or below it".to_owned(),
            if back_at(samples, Rational::ZERO).is_none() {
                "Record until the probe hangs free. If it did at the end, the whole curve lies too high: subtract the force of the free probe from every sample, and say so in `baseline_source`.".to_owned()
            } else {
                "Record until the force is below that baseline. If the probe hung free at the end, measure its force more closely and narrow `baseline_offset_n`.".to_owned()
            },
        ),
    };
    Refusal::new(
        RefusalCode::ExtractUndefined,
        format!("withdrawal omits a return to baseline: the last of {} samples is above {line}. {found}", samples.len()),
        repair,
    )
}

fn tensile_curve(samples: &[WithdrawalSample], baseline_offset_n: Rational) -> Result<(Rational, RationalInterval)> {
    if !(2..=MAX_TACK_SAMPLES).contains(&samples.len()) {
        return Err(undefined("withdrawal requires between 2 and 16384 samples"));
    }
    if samples[0].tensile_force_n > baseline_offset_n {
        return Err(no_onset(samples, baseline_offset_n));
    }
    if samples[samples.len() - 1].tensile_force_n > baseline_offset_n {
        return Err(no_return(samples, baseline_offset_n));
    }
    let mut peak = Rational::ZERO;
    let mut work = RationalInterval::point(Rational::ZERO);
    for pair in samples.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if b.separation_m <= a.separation_m {
            return Err(undefined("withdrawal separation must increase strictly"));
        }
        let high = a.tensile_force_n.max(b.tensile_force_n);
        if high <= baseline_offset_n {
            continue;
        }
        let high = high.checked_sub(baseline_offset_n)?;
        peak = peak.max(high);
        let low = a.tensile_force_n.min(b.tensile_force_n).checked_sub(baseline_offset_n)?;
        let width = b.separation_m.checked_sub(a.separation_m)?;
        let (tensile_width, force_sum) = if low.is_negative() {
            let fraction = high.checked_div(high.checked_sub(low)?)?;
            (width.checked_mul(fraction)?, high)
        } else {
            (width, high.checked_add(low)?)
        };
        let piece = force_sum.checked_div(Rational::integer(2))?.checked_mul(tensile_width)?;
        work = add_work(work, piece)?;
    }
    Ok((peak, work))
}

/// Shared instrument calibration support for a sampled withdrawal. Each
/// factor is constant across the trace. No independence assumption is needed
/// for an outer enclosure over these intervals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TackCalibration {
    /// Corrected tensile force = force_gain × (recorded force − baseline offset).
    pub baseline_offset_n: RationalInterval,
    pub force_gain: RationalInterval,
    /// Corrected separation increments = separation_gain × recorded increments.
    pub separation_gain: RationalInterval,
    pub original_area_m2: RationalInterval,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TackCalibrationReduction<'a> {
    pub nominal: TackReduction<'a>,
    pub calibration: &'a TackCalibration,
    pub max_stress_pa: RationalInterval,
    pub work_j_m2: RationalInterval,
}

impl ProbeTackTrace {
    /// Enclose the sampled extraction over an authored calibration box.
    /// At every separation the positive tensile part decreases monotonically
    /// with baseline offset. Peak and integral therefore reach their extrema
    /// on the two shared-offset traces, including changes of zero crossing.
    pub fn reduce_with_calibration<'a>(
        &'a self,
        calibration: &'a TackCalibration,
    ) -> Result<TackCalibrationReduction<'a>> {
        self.described()?;
        let source = &calibration.source;
        if source.trim().is_empty() || source.len() > 1024 || source.chars().any(char::is_control) {
            return Err(missing("calibration_source"));
        }
        for gain in [calibration.force_gain, calibration.separation_gain] {
            if gain.lo() <= Rational::ZERO || !gain.contains(Rational::ONE) {
                return Err(undefined("calibration gains must be positive and contain one"));
            }
        }
        if calibration.original_area_m2.lo() <= Rational::ZERO
            || !calibration.original_area_m2.contains(self.original_area_m2)
            || !calibration.baseline_offset_n.contains(Rational::ZERO)
        {
            return Err(undefined("area support must be positive and contain nominal area, and baseline-offset support must contain zero"));
        }
        // The lowest baseline asks most of the two ends, so a refusal names samples that fit all three.
        let (peak_high, work_high) = tensile_curve(&self.samples, calibration.baseline_offset_n.lo())?;
        let nominal = self.reduce()?;
        let (peak_low, work_low) = tensile_curve(&self.samples, calibration.baseline_offset_n.hi())?;
        let force_per_area = calibration.force_gain.checked_div(calibration.original_area_m2)?;
        let max_stress_pa = RationalInterval::new(peak_low, peak_high)?.checked_mul(force_per_area)?;
        let work_j_m2 = RationalInterval::new(work_low.lo(), work_high.hi())?
            .checked_mul(force_per_area)?
            .checked_mul(calibration.separation_gain)?;
        Ok(TackCalibrationReduction { nominal, calibration, max_stress_pa, work_j_m2 })
    }
}

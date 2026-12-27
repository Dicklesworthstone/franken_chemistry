//! Sampled PROT-TACK-01 withdrawal endpoints (§8.3, §23.4, §39).
//! Values describe an authored trace under piecewise-linear interpolation.
//! Neither a measurement-event registration nor an acceptance decision is made here.

use crate::{Rational, Refusal, RefusalCode, Result};
use fchem_elements::RationalInterval;

pub const MAX_TACK_SAMPLES: usize = 16_384;

/// Disclosure emitted when outward rounding widens a reported work interval.
pub const WORK_ROUNDED_NOTE: &str =
    "The exact work does not fit in one fraction. The bounds of the work are rounded outwards.";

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
        if self.samples.len() > MAX_TACK_SAMPLES {
            return Err(undefined("withdrawal requires between 2 and 16384 samples"));
        }
        let lowest = calibration.map_or(Rational::ZERO, |bounds| bounds.baseline_offset_n.lo());
        if self
            .samples
            .first()
            .is_none_or(|sample| sample.tensile_force_n > lowest)
        {
            return Ok(None);
        }
        let Some((first, last)) = back_at(&self.samples, lowest) else {
            return Ok(None);
        };
        if first == last || last + 1 != self.samples.len() {
            return Ok(None);
        }
        // The tail reduction checks only the suffix. Its first point also
        // closes the preceding pull, including the step into that point.
        if self.samples[..=first]
            .windows(2)
            .any(|ab| ab[1].separation_m <= ab[0].separation_m)
        {
            return Err(undefined("withdrawal separation must increase strictly"));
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

// Only the rare case where a single reduced area does not fit in a
// Rational needs wide arithmetic. The largest denominator is twice the
// product of four positive i128s, below 2^509. Most significant word first.
type AreaWords = [u64; 8];

fn area_product(factors: &[i128]) -> AreaWords {
    let mut product = [0_u64; 8];
    product[7] = 1;
    for &factor in factors {
        let mut next = [0_u64; 8];
        for (shift, digit) in [factor as u64, (factor >> 64) as u64]
            .into_iter()
            .enumerate()
        {
            let mut carry = 0;
            for i in (shift..8).rev() {
                // At most (2^64 - 1)^2 + 2(2^64 - 1).
                let value = u128::from(product[i]) * u128::from(digit)
                    + u128::from(next[i - shift])
                    + carry;
                next[i - shift] = value as u64;
                carry = value >> 64;
            }
            debug_assert_eq!(carry, 0);
        }
        product = next;
    }
    product
}

/// Divide the exact area, retaining WORK_BITS fractional bits. Returning
/// both bounds from a single remainder avoids rounding a force or width.
fn area_bounds(top: AreaWords, bottom: AreaWords) -> Option<(i128, bool)> {
    let mut rest = [0_u64; 8];
    let mut ticks = 0_i128;
    let bits = top
        .into_iter()
        .flat_map(|x| (0..64).rev().map(move |bit| (x >> bit) & 1));
    for mut bit in bits
        .skip_while(|&b| b == 0)
        .chain(std::iter::repeat_n(0, WORK_BITS as usize))
    {
        // Before every shift, rest < bottom < 2^509.
        for word in rest.iter_mut().rev() {
            let next = *word >> 63;
            *word = (*word << 1) | bit;
            bit = next;
        }
        let take = rest >= bottom;
        if take {
            let mut borrow = false;
            for (a, b) in rest.iter_mut().zip(bottom).rev() {
                let (diff, first) = a.overflowing_sub(b);
                let (diff, second) = diff.overflowing_sub(u64::from(borrow));
                *a = diff;
                borrow = first || second;
            }
            debug_assert!(!borrow);
        }
        ticks = ticks.checked_mul(2)?.checked_add(i128::from(take))?;
    }
    Some((ticks, rest != [0; 8]))
}

/// Add width × force / 2, or width × high² / (2 × span) for
/// a crossing. Only use this path when ordinary reduction overflows.
fn add_long_piece(
    sum: RationalInterval,
    width: Rational,
    force: Rational,
    factor: Rational,
    divisor: Rational,
    overflow: Refusal,
) -> Result<RationalInterval> {
    let mut top = [
        width.numerator(),
        force.numerator(),
        factor.numerator(),
        divisor.denominator(),
    ];
    let mut bottom = [
        width.denominator(),
        force.denominator(),
        factor.denominator(),
        divisor.numerator(),
        2,
    ];
    cancel_factors(&mut top, &mut bottom)?;
    let product = |a: &[i128]| a.iter().copied().try_fold(1_i128, i128::checked_mul);
    if let (Some(n), Some(d)) = (product(&top), product(&bottom)) {
        return add_work(sum, Rational::new(n, d)?);
    }
    let (ticks, remainder) =
        area_bounds(area_product(&top), area_product(&bottom)).ok_or(overflow)?;
    let lo = Rational::new(ticks, 1 << WORK_BITS)?;
    let hi = if remainder {
        lo.checked_add(Rational::new(1, 1 << WORK_BITS)?)?
    } else {
        lo
    };
    RationalInterval::new(
        rounded_work(sum.lo(), false)?.checked_add(lo)?,
        rounded_work(sum.hi(), true)?.checked_add(hi)?,
    )
}

fn cancel_factors(top: &mut [i128], bottom: &mut [i128]) -> Result<()> {
    for n in top {
        for d in bottom.iter_mut() {
            let reduced = Rational::new(*n, *d)?;
            *n = reduced.numerator();
            *d = reduced.denominator();
        }
    }
    Ok(())
}

/// All factors are nonnegative. A separation gain can cancel a factor that
/// would overflow if the force calibration were applied first.
fn work_product(
    work: Rational,
    force_per_area: Rational,
    separation: Rational,
) -> Result<Rational> {
    if let Ok(first) = work.checked_mul(force_per_area) {
        return first.checked_mul(separation);
    }
    // Reduce across all three factors before forming either product. Every
    // remaining partial numerator and denominator divides the final one.
    let factors = [work, force_per_area, separation];
    let mut top = factors.map(Rational::numerator);
    let mut bottom = factors.map(Rational::denominator);
    cancel_factors(&mut top, &mut bottom)?;
    let mut product = Rational::ONE;
    for (n, d) in top.into_iter().zip(bottom) {
        product = product.checked_mul(Rational::new(n, d)?)?;
    }
    Ok(product)
}

/// Round only an unrepresentable bound, on the same N m grid as the integrator.
/// Positive gains preserve its direction. An unrepresentable retry still refuses.
fn scale_work_bound(
    work: Rational,
    force_per_area: Rational,
    separation: Rational,
    up: bool,
) -> Result<(Rational, bool)> {
    match work_product(work, force_per_area, separation) {
        Ok(exact) => Ok((exact, false)),
        Err(e) if e.code == RefusalCode::Overflow => {
            let bound = rounded_work(work, up)?;
            Ok((
                work_product(bound, force_per_area, separation)?,
                bound != work,
            ))
        }
        Err(e) => Err(e),
    }
}

#[test]
fn crossings_on_either_side_of_one_grid_line_keep_the_correct_last_bit() {
    // The two areas straddle 2^-10 by less than 2^-200 N m.
    // A rounded width, force or zero-crossing location would lose the sign.
    let t = 1_i128 << 99;
    let step = 1_i128 << WORK_BITS;
    let half = 1_i128 << 43;
    let width = Rational::new(2 * t + 3, 1 << 108).unwrap();
    let sample = |separation_m, tensile_force_n| WithdrawalSample {
        separation_m,
        tensile_force_n,
    };
    for (base, below, ticks) in [(1, t, half - 1), (-1, t + 6, half)] {
        let negative = Rational::new(-below, t + 1).unwrap();
        let trace = [
            sample(Rational::ZERO, negative),
            sample(width, Rational::ONE),
            sample(width.checked_add(width).unwrap(), negative),
        ];
        let (peak, work) = tensile_curve(&trace, Rational::new(base, t).unwrap()).unwrap();
        assert_eq!(peak, Rational::new(t - base, t).unwrap());
        assert_eq!(work.lo(), Rational::new(2 * ticks, step).unwrap());
        assert_eq!(work.hi(), Rational::new(2 * (ticks + 1), step).unwrap());
    }
}

#[test]
fn work_scaling_cancels_before_rounding_and_refuses_true_overflow() {
    let large = Rational::integer(i128::MAX);
    let three = Rational::integer(3);
    let third = Rational::new(1, 3).unwrap();
    for up in [false, true] {
        assert_eq!(
            scale_work_bound(large, three, third, up).unwrap(),
            (large, false)
        );
    }
    assert_eq!(
        scale_work_bound(large, three, Rational::ONE, true)
            .unwrap_err()
            .code,
        RefusalCode::Overflow
    );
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
                if samples[0].tensile_force_n <= Rational::ZERO {
                    "The record has to begin while the probe is still pressed on, with a force below that baseline. Or measure the force of the free probe more closely and narrow `baseline_offset_n`."
                } else {
                    "The record has to begin while the probe is still pressed on, with a force below that baseline."
                }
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
            } else if samples[samples.len() - 1].tensile_force_n <= Rational::ZERO {
                "Record until the force is below that baseline. If the probe hung free at the end, measure its force more closely and narrow `baseline_offset_n`.".to_owned()
            } else {
                "Record until the force is below that baseline.".to_owned()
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
        let top = a.tensile_force_n.max(b.tensile_force_n);
        if top <= baseline_offset_n {
            continue;
        }
        let high = top.checked_sub(baseline_offset_n)?;
        peak = peak.max(high);
        let bottom = a.tensile_force_n.min(b.tensile_force_n);
        let width = b.separation_m.checked_sub(a.separation_m)?;
        let (force, factor, divisor, tensile_width) = if bottom < baseline_offset_n {
            // The baseline cancels from the span. The shifted negative
            // endpoint alone may be too large for one fraction.
            let span = top
                .checked_sub(bottom)
                .or_else(|_| high.checked_sub(bottom.checked_sub(baseline_offset_n)?))?;
            let extent = high.checked_div(span).and_then(|f| width.checked_mul(f));
            (high, high, span, extent)
        } else {
            let low = bottom.checked_sub(baseline_offset_n)?;
            (
                high.checked_add(low)?,
                Rational::ONE,
                Rational::ONE,
                Ok(width),
            )
        };
        let piece =
            tensile_width.and_then(|w| force.checked_div(Rational::integer(2))?.checked_mul(w));
        work = match piece {
            Ok(area) => add_work(work, area)?,
            Err(e) if e.code == RefusalCode::Overflow => {
                add_long_piece(work, width, force, factor, divisor, e)?
            }
            Err(e) => return Err(e),
        };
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
    /// True when integrating tension or scaling either work bound rounded outwards.
    pub work_rounded: bool,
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
        // Tension is clipped at zero and both gains are positive, so mixed corners cannot widen the bounds.
        let (lo, lo_rounded) = scale_work_bound(
            work_low.lo(),
            force_per_area.lo(),
            calibration.separation_gain.lo(),
            false,
        )?;
        let (hi, hi_rounded) = scale_work_bound(
            work_high.hi(),
            force_per_area.hi(),
            calibration.separation_gain.hi(),
            true,
        )?;
        let work_rounded = lo_rounded
            || hi_rounded
            || work_low.lo() != work_low.hi()
            || work_high.lo() != work_high.hi();
        let work_j_m2 = RationalInterval::new(lo, hi)?;
        Ok(TackCalibrationReduction {
            nominal,
            calibration,
            max_stress_pa,
            work_j_m2,
            work_rounded,
        })
    }
}

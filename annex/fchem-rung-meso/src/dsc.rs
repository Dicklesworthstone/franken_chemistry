//! A heating-only synthetic PCM coupon (GF-02a, plan §5 NS-04).
//!
//! The virtual instrument sees a rectangular latent pulse on an equilibrated,
//! constant sensible baseline. Its trace is reduced by the same finite-window
//! integrator as a core measurement. Neither the trace nor its reduction is a
//! measured material input. No cooling or recharge law is assumed.

use fchem_elements::{Rational as R, RationalInterval as I, Refusal};
use fchem_formulation::basis::pcm_budget::trace::{
    CoreDscTrace, DscIntegral, DscSample, DscTail, HeatFlowSign,
};
use fchem_formulation::{DscBranch, FormulationRefusal};

/// Number of equal sampling intervals in each nonempty part of the scan.
pub const INTERVALS: i128 = 16;
/// The card is synthetic. The rate range belongs only to this exercise.
pub const RATE_ERROR: &str = "FCHEM-PROT-RATE-EXTRAPOLATION";
pub const COOLING_ERROR: &str = "FCHEM-PROT-SUPERCOOL-UNMODELLED";
pub const DOMAIN: &str = "FCHEM-PROT-OUT-OF-BOX";
const TAIL: &str = "FCHEM-PROT-TAIL-UNBOUNDED";
const INTERNAL: &str = "FCHEM-SUB-INTERNAL";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub code: &'static str,
    pub reason: String,
    pub next_actions: Vec<String>,
}

impl ScanError {
    pub(crate) fn new(code: &'static str, reason: impl Into<String>, action: &str) -> Self {
        Self {
            code,
            reason: reason.into(),
            next_actions: vec![action.to_owned()],
        }
    }
}

impl From<Refusal> for ScanError {
    fn from(error: Refusal) -> Self {
        Self {
            code: error.code.as_str(),
            reason: error.reason,
            next_actions: error.next_actions,
        }
    }
}

impl From<FormulationRefusal> for ScanError {
    fn from(error: FormulationRefusal) -> Self {
        Self {
            code: error.code.as_str(),
            reason: error.reason,
            next_actions: error.next_actions,
        }
    }
}

type Result<T> = std::result::Result<T, ScanError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Heating,
    Cooling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scan {
    pub direction: Direction,
    pub pcm_fraction: R,
    pub mass_mg: R,
    pub area_mm2: R,
    pub rate_k_min: R,
    pub through_k: R,
    pub lag_s: R,
    /// Indicated power divided by true power at steady state.
    pub gain: R,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub trace: CoreDscTrace,
    pub integral: DscIntegral,
    /// First crossing of 10% of the continuous peak above baseline.
    pub onset_k: I,
    /// Includes the complete plateau for an ideal instrument.
    pub peak_k: I,
    pub peak_excess_mw: I,
    pub sensible_j_g: R,
    pub latent_j_g: I,
    pub total_j_g: I,
    pub latent_mj: I,
    pub latent_j_m2: I,
}

fn start() -> Result<R> {
    Ok(R::new(29315, 100)?)
}

impl Scan {
    fn check(self) -> Result<()> {
        if self.direction == Direction::Cooling {
            return Err(ScanError::new(
                COOLING_ERROR,
                "A melt model cannot predict crystallization.",
                "Obtain a cooling scan, hold and reheat on the same material.",
            ));
        }
        if !(R::integer(2)..=R::integer(10)).contains(&self.rate_k_min) {
            return Err(ScanError::new(
                RATE_ERROR,
                "Heating rate outside the synthetic 2 to 10 K/min window.",
                "Use a rate in this window or measure a scan at the requested rate.",
            ));
        }
        if self.through_k < R::new(30315, 100)? {
            return Err(ScanError::new(
                TAIL,
                "The melt input has not ended. An exponential return alone misses heat.",
                "Continue the scan to at least 303.15 K before using the isolated return.",
            ));
        }
        let bounds = [
            ("pcm-fraction", self.pcm_fraction, R::new(1, 1000)?, R::ONE),
            ("mass-mg", self.mass_mg, R::ONE, R::integer(1000)),
            ("area-mm2", self.area_mm2, R::ONE, R::integer(1000000)),
            (
                "through-k",
                self.through_k,
                R::new(30315, 100)?,
                R::new(31315, 100)?,
            ),
            ("lag-s", self.lag_s, R::ZERO, R::integer(120)),
            ("gain", self.gain, R::new(1, 2)?, R::integer(2)),
            ("rate-k-min", self.rate_k_min, R::integer(2), R::integer(10)),
        ];
        for (name, value, lo, hi) in bounds {
            if value < lo || value > hi || 1000 % value.denominator() != 0 {
                return Err(ScanError::new(
                    DOMAIN,
                    format!("{name} {value} needs a value from {lo} to {hi} in steps of 0.001."),
                    "Check the units and the declared synthetic scan limits.",
                ));
            }
        }
        Ok(())
    }

    pub fn temperature_k(self, time_s: R) -> Result<R> {
        Ok(start()?.checked_add(
            time_s
                .checked_mul(self.rate_k_min)?
                .checked_div(R::integer(60))?,
        )?)
    }
}

// Interval arithmetic on nonnegative fixed-point factors in [0,1]. Even the
// largest product (ONE squared) fits u128. Avoid platform-dependent libm output.
const ONE: u128 = 1_000_000_000_000_000_000;
const TICKS: i128 = 1_000_000_000;
const QUANTUM: u128 = ONE / TICKS as u128;

fn decay(x: R) -> Result<(u128, u128)> {
    if x.is_zero() {
        return Ok((ONE, ONE));
    }
    if x < R::ZERO {
        return Err(ScanError::new(
            INTERNAL,
            "Negative response age.",
            "Check the time ordering.",
        ));
    }
    if x >= R::integer(64) {
        // e > 2 and 2^64 > ONE.
        return Ok((0, 1));
    }
    // x/64 <= 1. Horner evaluation of the degree-20 alternating series
    // for exp(-x/64). Its omitted tail is negative and less than 1/21!.
    let z = x.checked_mul(R::integer((ONE / 64) as i128))?;
    let (n, d) = (z.numerator() as u128, z.denominator() as u128);
    let (a, b) = (n / d, n.div_ceil(d));
    let (mut lo, mut hi) = (ONE, ONE);
    for k in (1..=20).rev() {
        (lo, hi) = (ONE - (hi * b).div_ceil(k * ONE), ONE - (lo * a) / (k * ONE));
    }
    lo -= 1;
    for _ in 0..6 {
        lo = lo * lo / ONE;
        hi = (hi * hi).div_ceil(ONE);
    }
    Ok((lo, hi))
}

/// Fraction of the steady excess at an age relative to the start of melting.
fn response(age: R, duration: R, lag: R) -> Result<(u128, u128)> {
    if age < R::ZERO {
        return Ok((0, 0));
    }
    if lag.is_zero() {
        return Ok(if age <= duration { (ONE, ONE) } else { (0, 0) });
    }
    let rise = age.min(duration);
    let (a, b) = decay(rise.checked_div(lag)?)?;
    let (c, d) = decay(age.checked_sub(rise)?.checked_div(lag)?)?;
    Ok(((ONE - b) * c / ONE, ((ONE - a) * d).div_ceil(ONE)))
}

fn features(duration: R, lag: R, power: R) -> Result<(I, I, I)> {
    let solidus = R::new(29915, 100)?;
    let liquidus = R::new(30315, 100)?;
    if lag.is_zero() {
        return Ok((
            I::point(solidus),
            I::new(solidus, liquidus)?,
            I::point(power),
        ));
    }
    let (low, high) = response(duration, duration, lag)?;
    // Rising power is monotone. Stop if rounding prevents a certified split.
    let (mut l, mut r) = (R::ZERO, R::ONE);
    for _ in 0..24 {
        let mid = l.checked_add(r)?.checked_div(R::integer(2))?;
        let (a, b) = response(mid.checked_mul(duration)?, duration, lag)?;
        if 10 * b < low {
            l = mid;
        } else if 10 * a >= high {
            r = mid;
        } else {
            break;
        }
    }
    let temperature = |f: R| solidus.checked_add(R::integer(4).checked_mul(f)?);
    let peak = |y| power.checked_mul(R::new(y, ONE as i128)?);
    Ok((
        I::new(temperature(l)?, temperature(r)?)?,
        I::point(liquidus),
        I::new(peak(low as i128)?, peak(high as i128)?)?,
    ))
}

// Bound the trapezoid error for a uniformly sampled, monotone exponential
// segment with excursion <= one. Monotonicity bounds the area error by h/2
// times the excursion. The interpolation error kernel is at most h^2/8,
// and the integral of |y''| is the excursion divided by the lag.
fn sampling_seconds(step: R, lag: R) -> Result<R> {
    let half = step.checked_div(R::integer(2))?;
    let curvature = step
        .checked_mul(step)?
        .checked_div(lag.checked_mul(R::integer(8))?)?;
    Ok(half.min(curvature))
}

fn window_and_tail(steps: [R; 3], lag: R, power: R, end: R) -> Result<(I, DscTail)> {
    let [before, rise, fall] = steps;
    if lag.is_zero() {
        // Both step endpoints are sampled at full height. Interpolation
        // therefore adds one half-bin outside each edge of the rectangle.
        let extra = before
            .checked_add(fall)?
            .checked_mul(power)?
            .checked_div(R::integer(2))?;
        return Ok((
            I::point(extra.checked_neg()?),
            DscTail::Bounded {
                indicated_mj: I::point(R::ZERO),
                source: "Synthetic ideal instrument, complete rectangular melt".into(),
            },
        ));
    }
    // The rising part is concave, the return convex. All displayed powers
    // round down by at most two ticks. Baseline and scan times are exact.
    let rounding = power.checked_mul(R::new(2, TICKS)?)?;
    let low = power
        .checked_mul(sampling_seconds(fall, lag)?)?
        .checked_neg()?;
    let high = power
        .checked_mul(sampling_seconds(rise, lag)?)?
        .checked_add(rounding.checked_mul(end)?)?;
    Ok((
        I::new(low, high)?,
        DscTail::FirstOrderReturnWithEndpointError {
            tau_s: I::point(lag),
            terminal_correction_mw: I::new(R::ZERO, rounding)?,
            source: "Synthetic isolated melt, equilibrated start and bounded final power".into(),
        },
    ))
}

impl Scan {
    /// GF-02a constant sensible heat capacities and a linear melt fraction.
    /// Only the core melts. One J/g times one mg equals one mJ.
    pub fn run(self) -> Result<Reading> {
        self.check()?;
        let seconds_per_k = R::integer(60).checked_div(self.rate_k_min)?;
        let before = R::integer(6).checked_mul(seconds_per_k)?;
        let duration = R::integer(4).checked_mul(seconds_per_k)?;
        let span = self.through_k.checked_sub(start()?)?;
        let end = span.checked_mul(seconds_per_k)?;
        let after = end.checked_sub(before)?.checked_sub(duration)?;
        let core_mg = self.mass_mg.checked_mul(self.pcm_fraction)?;
        let matrix = R::ONE.checked_sub(self.pcm_fraction)?;
        let cp = matrix
            .checked_mul(R::new(3, 2)?)?
            .checked_add(self.pcm_fraction.checked_mul(R::integer(2))?)?;
        let baseline = cp
            .checked_mul(self.mass_mg)?
            .checked_div(seconds_per_k)?
            .checked_mul(self.gain)?;
        let power = core_mg
            .checked_mul(R::integer(200))?
            .checked_div(duration)?
            .checked_mul(self.gain)?;
        let bin = |time: R| time.checked_div(R::integer(INTERVALS));
        let steps = [bin(before)?, bin(duration)?, bin(after)?];
        let mut samples = vec![DscSample {
            time_s: R::ZERO,
            indicated_mw: baseline,
            baseline_mw: baseline,
        }];
        let mut time_s = R::ZERO;
        for step in steps {
            if step.is_zero() {
                continue;
            }
            for _ in 0..INTERVALS {
                time_s = time_s.checked_add(step)?;
                let (a, b) = response(time_s.checked_sub(before)?, duration, self.lag_s)?;
                let ticks = a / QUANTUM;
                if b > (ticks + 2) * QUANTUM {
                    return Err(ScanError::new(
                        INTERNAL,
                        "Power rounding exceeded the sampling allowance.",
                        "Retain this scan for a numerical check.",
                    ));
                }
                let excess = power.checked_mul(R::new(ticks as i128, TICKS)?)?;
                samples.push(DscSample {
                    time_s,
                    indicated_mw: baseline.checked_add(excess)?,
                    baseline_mw: baseline,
                });
            }
        }
        let (window_correction_mj, tail) = window_and_tail(steps, self.lag_s, power, end)?;
        // The matrix contributes only to the subtracted baseline. Normalize
        // by core mass here, then translate to the actual coupon below.
        let trace = CoreDscTrace {
            sign: HeatFlowSign::EndothermPositive,
            samples,
            sample_mass_mg: I::point(core_mg),
            correction_gain: I::point(R::ONE.checked_div(self.gain)?),
            window_correction_mj,
            reduction_source:
                "Synthetic GF-02a composite with known core mass and constant sensible baseline"
                    .into(),
            tail: Some(tail),
        };
        let integral = trace.integrate(DscBranch::Melting)?;
        let latent_j_g = integral
            .full_j_per_g
            .checked_mul(I::point(self.pcm_fraction))?;
        let latent_mj = latent_j_g.checked_mul(I::point(self.mass_mg))?;
        let latent_j_m2 =
            latent_mj.checked_mul(I::point(R::integer(1000).checked_div(self.area_mm2)?))?;
        let sensible_j_g = cp.checked_mul(span)?;
        let total_j_g = latent_j_g.checked_add(I::point(sensible_j_g))?;
        let (onset_k, peak_k, peak_excess_mw) = features(duration, self.lag_s, power)?;
        Ok(Reading {
            trace,
            integral,
            onset_k,
            peak_k,
            peak_excess_mw,
            sensible_j_g,
            latent_j_g,
            total_j_g,
            latent_mj,
            latent_j_m2,
        })
    }
}

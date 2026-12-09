//! Exact, cancellation-free pure-Rust Boys function `F_m(T)` (`FW-54.03`).
//!
//! Computes
//! ```text
//! F_m(T) = integral_0^1 t^(2m) exp(-T t^2) dt,    m = 0..=m_max,  T >= 0
//! ```
//! to `< 1e-14` relative accuracy across the entire domain `m = 0..=20`, `T in [0, 1e5]`
//! (and supports up to `m_max = 64` for analytic gradients/Hessians):
//!
//! - `T == 0.0`: exact `1 / (2m + 1)`.
//! - `0 < T <= T_switch(m_max)`: evaluate `F_{m_max}(T)` via the positive-term Kummer
//!   confluent hypergeometric series
//!   `exp(-T) * sum_{k=0}^K (2T)^k / ((2m+1)(2m+3)...(2m+2k+1))`
//!   (zero subtractive cancellation), followed by stable **downward** recursion
//!   `F_{m-1}(T) = (2T F_m(T) + exp(-T)) / (2m - 1)`.
//! - `T > T_switch(m_max)`: evaluate `F_0(T) = 0.5 * sqrt(pi / T) * erf(sqrt(T))`
//!   using `fsci_special::erf_scalar` (`erf(sqrt(T)) == 1.0` in IEEE-754 `f64` for `T > 40`),
//!   followed by stable **upward** recursion
//!   `F_m(T) = ((2m - 1) F_{m-1}(T) - exp(-T)) / (2T)`.
//!
//! Crucially, the `- exp(-T)` term is **retained** everywhere `exp(-T)` is representable
//! in `f64` (`T <= 745.0`), far past the conservative pure-asymptotic threshold
//! `t_asymp(m) = 38.0 + 2.3 * m`. Dropping `- exp(-T)` at `T = 30, m = 20` would introduce
//! a `~2.87%` error.

use core::f64::consts::PI;
use core::fmt;

/// Maximum supported Boys order `m_max` (covers `m = 0..=20` with generous derivative margin).
pub const MAX_BOYS_M: usize = 64;

/// Baseline switching threshold between Kummer + downward recursion and `erf` + upward recursion.
pub const BASE_T_SWITCH: f64 = 30.0;

/// Conservative threshold above which `(-t).exp()` underflows to `0.0` in IEEE-754 `f64`.
const EXP_UNDERFLOW_T: f64 = 745.2;

/// Threshold above which `erf(sqrt(t))` rounds strictly to `1.0` in IEEE-754 `f64`.
const ERF_UNIT_T: f64 = 40.0;

/// Maximum Kummer series iterations before stopping (at `m = 64, T = 79`, converges in `< 170` terms).
const MAX_KUMMER_TERMS: usize = 1024;

/// Failure returned by [`boys_array`] and [`boys_scalar`].
#[derive(Clone, Debug, PartialEq)]
pub enum BoysError {
    /// `t` is negative, `NaN`, or infinite.
    InvalidArgument { t: f64 },
    /// Requested `m_max` exceeds [`MAX_BOYS_M`].
    OrderTooLarge { m_max: usize, max_supported: usize },
    /// Output slice has length `<= m_max`.
    BufferTooSmall { needed: usize, len: usize },
}

impl fmt::Display for BoysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument { t } => {
                write!(f, "Boys function requires finite t >= 0.0, got {t}")
            }
            Self::OrderTooLarge {
                m_max,
                max_supported,
            } => write!(
                f,
                "Boys order m_max={m_max} exceeds maximum supported {max_supported}"
            ),
            Self::BufferTooSmall { needed, len } => write!(
                f,
                "Boys output buffer too small: need at least {needed} entries, got {len}"
            ),
        }
    }
}

impl std::error::Error for BoysError {}

/// Switching threshold `T_switch(m_max)` keeping upward recursion well-conditioned
/// (`(2 * m_max - 1) / (2 * T) <= 0.81` across `m_max = 0..=64`, verified `< 4e-15` relative error
/// against 50-digit `mpmath` with `-exp(-T)` retained).
///
/// - For `m_max <= 15`: `30.0`.
/// - For `m_max == 20`: `35.0`.
/// - For `m_max == 64`: `79.0`.
#[must_use]
pub fn t_switch_for(m_max: usize) -> f64 {
    BASE_T_SWITCH.max(m_max as f64 + 15.0)
}

/// Conservative threshold above which omitting `- exp(-T)` alters `F_m(T)` by `< 1e-15`.
///
/// Exposed for diagnostics/audits; [`boys_array`] retains `- exp(-T)` all the way to `T = 745.2`.
#[must_use]
pub fn t_asymptotic_bound(m: usize) -> f64 {
    38.0 + 2.3 * (m as f64)
}

/// Fill `out[0..=m_max]` with `F_0(t), F_1(t), ..., F_{m_max}(t)`.
///
/// # Errors
/// Returns [`BoysError`] if `t` is negative or non-finite, `m_max > MAX_BOYS_M`,
/// or `out.len() <= m_max`.
pub fn boys_array(m_max: usize, t: f64, out: &mut [f64]) -> Result<(), BoysError> {
    if !t.is_finite() || t < 0.0 {
        return Err(BoysError::InvalidArgument { t });
    }
    if m_max > MAX_BOYS_M {
        return Err(BoysError::OrderTooLarge {
            m_max,
            max_supported: MAX_BOYS_M,
        });
    }
    let needed = m_max + 1;
    if out.len() < needed {
        return Err(BoysError::BufferTooSmall {
            needed,
            len: out.len(),
        });
    }

    if t == 0.0 {
        for (m, slot) in out.iter_mut().take(needed).enumerate() {
            *slot = 1.0 / (2 * m + 1) as f64;
        }
        return Ok(());
    }

    if t <= t_switch_for(m_max) {
        let two_t = 2.0 * t;
        let mut denom = (2 * m_max + 1) as f64;
        let mut term = 1.0 / denom;
        let mut sum = term;
        for _ in 0..MAX_KUMMER_TERMS {
            denom += 2.0;
            term *= two_t / denom;
            let next = sum + term;
            if denom > two_t && term <= sum * (f64::EPSILON * 0.25) {
                sum = next;
                break;
            }
            sum = next;
        }
        let exp_neg_t = (-t).exp();
        out[m_max] = exp_neg_t * sum;
        for m in (1..=m_max).rev() {
            out[m - 1] = (two_t * out[m] + exp_neg_t) / (2 * m - 1) as f64;
        }
    } else {
        let inv_2t = 0.5 / t;
        let exp_neg_t = if t > EXP_UNDERFLOW_T {
            0.0
        } else {
            (-t).exp()
        };
        let erf_val = if t > ERF_UNIT_T {
            1.0
        } else {
            fsci_special::erf_scalar(t.sqrt())
        };
        // Compute sqrt(pi) / sqrt(t) rather than sqrt(pi / t) to avoid subnormal loss near f64::MAX.
        out[0] = 0.5 * PI.sqrt() / t.sqrt() * erf_val;
        for m in 1..=m_max {
            out[m] = ((2 * m - 1) as f64 * out[m - 1] - exp_neg_t) * inv_2t;
        }
    }

    Ok(())
}

/// Evaluate the single scalar Boys function `F_m(t)`.
///
/// # Errors
/// Returns [`BoysError`] if `t` is negative or non-finite or `m > MAX_BOYS_M`.
pub fn boys_scalar(m: usize, t: f64) -> Result<f64, BoysError> {
    if m > MAX_BOYS_M {
        return Err(BoysError::OrderTooLarge {
            m_max: m,
            max_supported: MAX_BOYS_M,
        });
    }
    let mut buf = [0.0_f64; MAX_BOYS_M + 1];
    boys_array(m, t, &mut buf[..=m])?;
    Ok(buf[m])
}

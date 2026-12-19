//! Infallible outward enclosures for exact inputs to conditional model kernels.
//!
//! Unlike the tight conversion in [`crate::molar_mass::outward`], these bounds
//! do not need to represent a binary64 endpoint as an `i128` rational. They
//! therefore cover the entire supported rational range, including its extrema.
//! Numerical enclosure does not give a model empirical authority.

pub mod phase_tpd;

use crate::{Rational, RationalInterval};
/// The same outward interval returned by both exact-input conversions.
pub use fs_ivl::Interval;
/// Enclose exp(−depth) for a nonnegative depth using the pinned series remainder.
/// A negative lower bound returns `None` so the model can report the invalid input.
pub use fs_ivl::decay::exp_neg as decay_enclosure;

/// Keep the same outward bracket for contact heat flux and finite-film transport.
pub fn pi_enclosure() -> Interval {
    let pi = core::f64::consts::PI;
    Interval::new(pi.next_down(), pi.next_up())
}

/// Enclose a rational while accounting for rounding of both integer casts.
/// All `i128` values are finite in binary64. Adjacent floats enclose each cast;
/// the positive denominator and outward interval division enclose their ratio.
pub fn rational_enclosure(value: Rational) -> Interval {
    if value.is_zero() {
        return Interval::point(0.0);
    }
    let numerator = value.numerator() as f64;
    let denominator = value.denominator() as f64;
    Interval::new(numerator.next_down(), numerator.next_up())
        / Interval::new(denominator.next_down(), denominator.next_up())
}

/// Enclose the exact endpoints without replacing the support with a midpoint.
pub fn interval_enclosure(value: RationalInterval) -> Interval {
    Interval::new(
        rational_enclosure(value.lo()).lo(),
        rational_enclosure(value.hi()).hi(),
    )
}

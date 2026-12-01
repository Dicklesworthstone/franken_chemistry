//! Outward numerical enclosures shared by the chemistry model kernels.
//!
//! These operations enclose their exact numerical inputs. A model using them
//! retains its own assumptions and receives no empirical authority from them.

use crate::{Rational, RationalInterval};
use fs_ivl::Interval;

/// Enclose an exact rational without treating rounded integer casts as exact.
/// Every i128 is finite in binary64. Neighbouring values enclose each cast,
/// and outward interval division encloses their ratio.
pub fn rational_enclosure(value: Rational) -> Interval {
    if value.is_zero() {
        return Interval::point(0.0);
    }
    let n = value.numerator() as f64;
    let d = value.denominator() as f64;
    Interval::new(fs_math::next_down(n), fs_math::next_up(n))
        / Interval::new(fs_math::next_down(d), fs_math::next_up(d))
}

/// Enclose both exact endpoints without selecting an interval midpoint.
pub fn interval_enclosure(value: RationalInterval) -> Interval {
    Interval::new(
        rational_enclosure(value.lo()).lo(),
        rational_enclosure(value.hi()).hi(),
    )
}

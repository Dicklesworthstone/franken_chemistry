//! Directed logarithms for mixing and partition sums, and Boltzmann factors for
//! the finite cells. All arguments are bounded by the calling kernels.

use super::{MICRO, Span, divide};

pub(super) const SCALE: i128 = 1_000_000_000_000_000_000;
pub(super) const R_NUM: i128 = 831_446_261_815_324;
pub(super) const R_DEN: i128 = 100_000_000_000_000;

/// Round n/d to 18 places for positive d and nonnegative n. The denominator is
/// at most 4 × 10^33, and the largest quotient is below 10^18 even at 1 µK.
fn ratio(n: i128, d: i128, upper: bool) -> i128 {
    if let Some(product) = n.checked_mul(SCALE) {
        return divide(product, d, upper);
    }
    // Long division in groups of three decimal places. The numerator of a
    // remainder can be much larger than a single population or temperature.
    let (mut value, mut rem) = (n / d, n % d);
    for _ in 0..6 {
        rem *= 1000;
        value = 1000 * value + rem / d;
        rem %= d;
    }
    value + i128::from(upper && rem != 0)
}

/// For 1 <= n/d <= 2, 2 atanh((n-d)/(n+d)) through degree 39 has
/// tail <= 2 (1/3)^41 (9/8) / 41 < 10^-18. All terms are positive.
fn log_unit(n: i128, d: i128, upper: bool) -> i128 {
    if n == d {
        return 0;
    }
    let y = ratio(n - d, n + d, upper);
    let square = divide(y * y, SCALE, upper);
    let mut power = y;
    let mut sum = 0;
    for k in 0..20 {
        sum += divide(2 * power, 2 * k + 1, upper);
        power = divide(power * square, SCALE, upper);
    }
    sum + i128::from(upper)
}

#[derive(Clone, Copy)]
pub(super) struct Gas {
    two: Span,
}

impl Gas {
    pub(super) fn new() -> Self {
        Self {
            two: Span {
                lo: log_unit(2, 1, false),
                hi: log_unit(2, 1, true),
            },
        }
    }

    /// Return RT ln(n/d), in trillionths of J/mol, for temperature in µK.
    /// Numerators and denominators are both positive and at most 1.024 × 10^33.
    pub(super) fn rt_log(self, n: i128, d: i128, t: i128) -> Span {
        let (high, mut low) = (n.max(d), n.min(d));
        let mut shifts = 0;
        while 2 * low <= high {
            low *= 2;
            shifts += 1;
        }
        // Exact R in units of 10^-14 J/(mol K). |ln(n/d)| < 77.
        let scale = |log: i128, upper: bool| {
            let entropy = divide(log * R_NUM, R_DEN, upper);
            divide(entropy * t, SCALE / MICRO, upper)
        };
        let lo = scale(log_unit(high, low, false) + shifts * self.two.lo, false);
        let hi = scale(log_unit(high, low, true) + shifts * self.two.hi, true);
        if n < d {
            Span { lo: -hi, hi: -lo }
        } else {
            Span { lo, hi }
        }
    }

    /// multiplicity × exp(-gap/kT). The energy gap is exact in 10^-48 joules.
    /// Shift the energy zero first so every weight increases with temperature.
    pub(super) fn weight(self, gap: i128, multiplicity: i128, t: i128, upper: bool) -> i128 {
        if gap == 0 {
            return multiplicity * SCALE;
        }
        let kt = 13_806_490_000_000_000_000 * t;
        let x = ratio(gap, kt, !upper);
        let shifts = x / self.two.hi;
        if shifts >= 112 {
            // The total multiplicity is at most 1024 × 10^12 and 2^112
            // exceeds that times SCALE. Keep the tail on the high side.
            return i128::from(upper);
        }
        let r = x - shifts * if upper { self.two.hi } else { self.two.lo };
        // 0 <= r < 1. For exp(-r) the even Taylor sum bounds from above,
        // the odd from below. Reverse rounding at each subtraction in Horner's rule.
        let mut value = SCALE;
        for k in (1..=if upper { 20 } else { 21 }).rev() {
            value = SCALE - divide(r * value, k * SCALE, (k % 2 == 1) != upper);
        }
        divide(multiplicity * value, 1_i128 << shifts, upper)
    }
}

/// A positive observable times a probability. When T varies, the numerator
/// and denominator need not reach their respective limits simultaneously.
pub(super) fn moment(value: i128, weight: i128, z: i128, upper: bool) -> i128 {
    let p = ratio(weight.min(z), z, upper);
    (value / SCALE) * p + divide((value % SCALE) * p, SCALE, upper)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directed_functions_cover_unit_and_large_arguments() {
        let g = Gas::new();
        assert!(g.two.lo <= 693_147_180_559_945_309 && g.two.hi >= 693_147_180_559_945_310);
        assert!(g.two.hi - g.two.lo < 60);
        for factor in [1, 10_i128.pow(12), 10_i128.pow(30)] {
            assert_eq!(
                ratio(2 * factor, 3 * factor, false),
                666_666_666_666_666_666
            );
            assert_eq!(ratio(2 * factor, 3 * factor, true), 666_666_666_666_666_667);
        }
        let kt = 13_806_490_000_000_000_000;
        for (x, floor) in [
            (1, 367_879_441_171_442_321),
            (2, 135_335_283_236_612_691),
            (10, 45_399_929_762_484),
            (40, 4),
            (110, 0),
        ] {
            let lo = g.weight(x * kt, 1, 1, false);
            let hi = g.weight(x * kt, 1, 1, true);
            assert!(lo <= floor && hi > floor && hi - lo < 90, "{x}, {lo}, {hi}");
        }
        // Multiplicity precedes final rounding. Per-state e^-60 would round to zero.
        assert_eq!(g.weight(60 * kt, 1_000_000_000_000, 1, false), 8756);
        assert_eq!(g.weight(60 * kt, 1_000_000_000_000, 1, true), 8757);
    }
}

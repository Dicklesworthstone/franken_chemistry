//! Checked exact arithmetic for encoded counts, recipe commands and interval endpoints.
//!
//! Exact encoding is not a statement about the uncertainty of a physical measurement.
//! This module confers no scientific authority and never converts through floating point.

use crate::{Refusal, RefusalCode, Result};
use std::{cmp::Ordering, fmt, str::FromStr};

/// A reduced signed rational with a strictly positive denominator.
/// All arithmetic is fallible; no operator silently wraps, saturates or rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational {
    numerator: i128,
    denominator: i128,
}

fn overflow() -> Refusal {
    Refusal::new(
        RefusalCode::Overflow,
        "exact rational exceeds the i128 representation",
        "Reduce the input magnitude or split the expression into exact cancellable factors.",
    )
}

fn invalid(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Supply a finite integer, decimal or rational with a nonzero denominator.",
    )
}

#[inline]
fn gcd_u64(mut u: u64, mut v: u64) -> u64 {
    if u == 0 {
        return v;
    }
    if v == 0 {
        return u;
    }
    let shift = (u | v).trailing_zeros();
    u >>= u.trailing_zeros();
    loop {
        v >>= v.trailing_zeros();
        if u > v {
            std::mem::swap(&mut u, &mut v);
        }
        v -= u;
        if v == 0 {
            return u << shift;
        }
    }
}

#[inline]
fn gcd(mut u: u128, mut v: u128) -> u128 {
    if (u | v) <= u64::MAX as u128 {
        return u128::from(gcd_u64(u as u64, v as u64));
    }
    if u == 0 {
        return v;
    }
    if v == 0 {
        return u;
    }
    let shift = (u | v).trailing_zeros();
    u >>= u.trailing_zeros();
    loop {
        v >>= v.trailing_zeros();
        if u > v {
            std::mem::swap(&mut u, &mut v);
        }
        v -= u;
        if v == 0 {
            return u << shift;
        }
        if (u | v) <= u64::MAX as u128 {
            return u128::from(gcd_u64(u as u64, v as u64)) << shift;
        }
    }
}

impl Rational {
    pub const ZERO: Self = Self::integer(0);
    pub const ONE: Self = Self::integer(1);

    pub const fn integer(value: i128) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }

    pub fn new(numerator: i128, denominator: i128) -> Result<Self> {
        if denominator == 0 {
            return Err(invalid("a rational denominator cannot be zero"));
        }
        Self::from_magnitudes(
            numerator.unsigned_abs(),
            denominator.unsigned_abs(),
            (numerator < 0) != (denominator < 0),
        )
    }

    fn from_magnitudes(n: u128, d: u128, negative: bool) -> Result<Self> {
        if d == 0 {
            return Err(invalid("division by zero"));
        }
        if n == 0 {
            return Ok(Self::ZERO);
        }
        let common = gcd(n, d);
        Self::from_magnitudes_coprime(n / common, d / common, negative)
    }

    #[inline]
    fn from_magnitudes_coprime(n: u128, d: u128, negative: bool) -> Result<Self> {
        if d == 0 {
            return Err(invalid("division by zero"));
        }
        if n == 0 {
            return Ok(Self::ZERO);
        }
        debug_assert_eq!(gcd(n, d), 1);
        let d = i128::try_from(d).map_err(|_| overflow())?;
        let n = if negative {
            if n == (1u128 << 127) {
                i128::MIN
            } else {
                -i128::try_from(n).map_err(|_| overflow())?
            }
        } else {
            i128::try_from(n).map_err(|_| overflow())?
        };
        Ok(Self {
            numerator: n,
            denominator: d,
        })
    }

    pub const fn numerator(self) -> i128 {
        self.numerator
    }
    pub const fn denominator(self) -> i128 {
        self.denominator
    }
    pub const fn is_zero(self) -> bool {
        self.numerator == 0
    }
    pub const fn is_negative(self) -> bool {
        self.numerator < 0
    }

    pub fn checked_neg(self) -> Result<Self> {
        Ok(Self {
            numerator: self.numerator.checked_neg().ok_or_else(overflow)?,
            denominator: self.denominator,
        })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self> {
        self.add_signed(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self> {
        self.add_signed(rhs, true)
    }

    #[inline]
    fn add_signed(self, rhs: Self, subtract: bool) -> Result<Self> {
        if self.denominator == rhs.denominator {
            let d = self.denominator as u128;
            if d == 1 {
                let sum = if subtract {
                    self.numerator.checked_sub(rhs.numerator)
                } else {
                    self.numerator.checked_add(rhs.numerator)
                }
                .ok_or_else(overflow)?;
                return Ok(Self::integer(sum));
            }
            let rhs_neg = if subtract {
                !rhs.is_negative()
            } else {
                rhs.is_negative()
            };
            let lhs_abs = self.numerator.unsigned_abs();
            let rhs_abs = rhs.numerator.unsigned_abs();
            let (sum_abs, negative) = if self.is_negative() == rhs_neg {
                (
                    lhs_abs.checked_add(rhs_abs).ok_or_else(overflow)?,
                    self.is_negative(),
                )
            } else if lhs_abs >= rhs_abs {
                (lhs_abs - rhs_abs, self.is_negative())
            } else {
                (rhs_abs - lhs_abs, rhs_neg)
            };
            if sum_abs == 0 {
                return Ok(Self::ZERO);
            }
            let reduction = gcd(sum_abs, d);
            return Self::from_magnitudes_coprime(sum_abs / reduction, d / reduction, negative);
        }
        let common = gcd(self.denominator as u128, rhs.denominator as u128) as i128;
        let a = self.denominator / common;
        let b = rhs.denominator / common;
        let left = self.numerator.checked_mul(b).ok_or_else(overflow)?;
        let right = rhs.numerator.checked_mul(a).ok_or_else(overflow)?;
        let sum = if subtract {
            left.checked_sub(right)
        } else {
            left.checked_add(right)
        }
        .ok_or_else(overflow)?;
        if sum == 0 {
            return Ok(Self::ZERO);
        }
        // Reduce the numerator before forming the denominator. This handles, for
        // example, 1/MAX + (MAX-1)/MAX without a needless denominator overflow,
        // and leaves (sum / reduction, a * (rhs.denominator / reduction)) coprime.
        let sum_abs = sum.unsigned_abs();
        let reduction = gcd(sum_abs, common as u128);
        let denominator = (a as u128)
            .checked_mul((rhs.denominator as u128) / reduction)
            .ok_or_else(overflow)?;
        Self::from_magnitudes_coprime(sum_abs / reduction, denominator, sum < 0)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::ZERO);
        }
        let a = self.numerator.unsigned_abs();
        let b = rhs.numerator.unsigned_abs();
        let c = self.denominator as u128;
        let d = rhs.denominator as u128;
        let g1 = if a == 1 || d == 1 { 1 } else { gcd(a, d) };
        let g2 = if b == 1 || c == 1 { 1 } else { gcd(b, c) };
        Self::from_magnitudes_coprime(
            (a / g1).checked_mul(b / g2).ok_or_else(overflow)?,
            (c / g2).checked_mul(d / g1).ok_or_else(overflow)?,
            self.is_negative() != rhs.is_negative(),
        )
    }

    /// The exact value of a finite `f64` (every finite binary64 is a dyadic rational). Refuses non-finite values,
    /// and values whose reduced numerator or denominator does not fit `i128`.
    pub fn from_f64_exact(value: f64) -> Result<Self> {
        if !value.is_finite() {
            return Err(Refusal::new(
                RefusalCode::NonFinite,
                format!("{value} has no exact rational value"),
                "Supply a finite binary64 value.",
            ));
        }
        let bits = value.to_bits();
        let negative = bits >> 63 == 1;
        let biased = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1 << 52) - 1);
        let (mut mantissa, mut exponent) = if biased == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1 << 52), biased - 1075)
        };
        if mantissa == 0 {
            return Ok(Self::ZERO);
        }
        // Strip common factors of two so a denominator is as small as the value allows.
        while exponent < 0 && mantissa & 1 == 0 {
            mantissa >>= 1;
            exponent += 1;
        }
        let significant_bits = 64 - mantissa.leading_zeros();
        let (numerator, denominator) = if exponent >= 0 {
            // mantissa · 2^exponent must stay below 2^127 to fit i128.
            if significant_bits + exponent.unsigned_abs() > 127 {
                return Err(overflow());
            }
            (u128::from(mantissa) << exponent, 1u128)
        } else {
            let shift = exponent.unsigned_abs();
            if shift > 126 {
                return Err(overflow());
            }
            (u128::from(mantissa), 1u128 << shift)
        };
        Self::from_magnitudes(numerator, denominator, negative)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self> {
        if rhs.is_zero() {
            return Err(invalid("division by zero"));
        }
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        let a = self.numerator.unsigned_abs();
        let b = rhs.numerator.unsigned_abs();
        let c = self.denominator as u128;
        let d = rhs.denominator as u128;
        let g1 = if a == 1 || b == 1 { 1 } else { gcd(a, b) };
        let g2 = if c == 1 || d == 1 { 1 } else { gcd(c, d) };
        Self::from_magnitudes_coprime(
            (a / g1).checked_mul(d / g2).ok_or_else(overflow)?,
            (c / g2).checked_mul(b / g1).ok_or_else(overflow)?,
            self.is_negative() != rhs.is_negative(),
        )
    }
}

impl FromStr for Rational {
    type Err = Refusal;

    /// Parses an integer, a finite decimal, or an integer ratio, with no exponent
    /// or whitespace. Decimal strings retain their exact base-ten value.
    fn from_str(input: &str) -> Result<Self> {
        if input.is_empty() || input.len() > 256 || !input.is_ascii() {
            return Err(invalid("invalid or overlong rational encoding"));
        }
        if let Some((n, d)) = input.split_once('/') {
            if d.contains('/') || n.contains('.') || d.contains('.') {
                return Err(invalid("a ratio requires two integers"));
            }
            // Check the complete ratio before range conversion. An
            // overflowing numerator cannot make a malformed divisor valid.
            integer_digits(n)?;
            if integer_digits(d)?.bytes().all(|digit| digit == b'0') {
                return Err(invalid("a rational denominator cannot be zero"));
            }
            return Self::new(integer_value(n)?, integer_value(d)?);
        }
        let (negative, unsigned) = match input.as_bytes()[0] {
            b'-' => (true, &input[1..]),
            b'+' => (false, &input[1..]),
            _ => (false, input),
        };
        if let Some((whole, fractional)) = unsigned.split_once('.') {
            if whole.is_empty()
                || fractional.is_empty()
                || !whole.bytes().all(|b| b.is_ascii_digit())
                || !fractional.bytes().all(|b| b.is_ascii_digit())
            {
                return Err(invalid("invalid finite decimal encoding"));
            }
            // Trailing zeroes carry no extra exact information. Removing them
            // before scaling avoids overflow for a long spelling of an integer.
            let fractional = fractional.trim_end_matches('0');
            let mut n = 0u128;
            for b in whole.bytes().chain(fractional.bytes()) {
                n = n
                    .checked_mul(10)
                    .and_then(|v| v.checked_add(u128::from(b - b'0')))
                    .ok_or_else(overflow)?;
            }
            if n == 0 {
                return Ok(Self::ZERO);
            }
            let scale = 10u128
                .checked_pow(u32::try_from(fractional.len()).map_err(|_| overflow())?)
                .ok_or_else(overflow)?;
            Self::from_magnitudes(n, scale, negative)
        } else {
            integer_digits(input)?;
            Ok(Self::integer(integer_value(input)?))
        }
    }
}

fn integer_digits(value: &str) -> Result<&str> {
    let digits = value
        .strip_prefix('-')
        .or_else(|| value.strip_prefix('+'))
        .unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid("invalid integer encoding"));
    }
    Ok(digits)
}

// The sign and every digit have been checked by integer_digits.
fn integer_value(value: &str) -> Result<i128> {
    value.parse().map_err(|_| overflow())
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

/// Compare positive fractions using continued fractions, with no potentially
/// overflowing cross products or lossy float conversions.
#[inline]
fn compare_unsigned(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    if b == d {
        return a.cmp(&c);
    }
    if (a | b | c | d) <= u64::MAX as u128 {
        return (a * d).cmp(&(c * b));
    }
    let mut reversed = false;
    loop {
        let order = (a / b).cmp(&(c / d));
        if order != Ordering::Equal {
            return if reversed { order.reverse() } else { order };
        }
        let (r1, r2) = (a % b, c % d);
        let end = match (r1 == 0, r2 == 0) {
            (true, true) => Some(Ordering::Equal),
            (true, false) => Some(Ordering::Less),
            (false, true) => Some(Ordering::Greater),
            _ => None,
        };
        if let Some(order) = end {
            return if reversed { order.reverse() } else { order };
        }
        (a, b, c, d) = (b, r1, d, r2);
        reversed = !reversed;
    }
}

impl Ord for Rational {
    fn cmp(&self, rhs: &Self) -> Ordering {
        match (self.is_negative(), rhs.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (negative, _) => {
                let order = compare_unsigned(
                    self.numerator.unsigned_abs(),
                    self.denominator as u128,
                    rhs.numerator.unsigned_abs(),
                    rhs.denominator as u128,
                );
                if negative { order.reverse() } else { order }
            }
        }
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

/// Closed exact rational interval. Endpoint arithmetic encloses all values in
/// the independent input intervals; correlations are not inferred or erased.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RationalInterval {
    lo: Rational,
    hi: Rational,
}

impl RationalInterval {
    pub fn new(lo: Rational, hi: Rational) -> Result<Self> {
        if lo > hi {
            return Err(invalid("interval lower endpoint exceeds upper endpoint"));
        }
        Ok(Self { lo, hi })
    }

    pub const fn point(value: Rational) -> Self {
        Self {
            lo: value,
            hi: value,
        }
    }
    pub const fn lo(self) -> Rational {
        self.lo
    }
    pub const fn hi(self) -> Rational {
        self.hi
    }
    pub fn contains(self, value: Rational) -> bool {
        self.lo <= value && value <= self.hi
    }
    pub fn contains_zero(self) -> bool {
        self.contains(Rational::ZERO)
    }

    #[inline]
    pub fn checked_add(self, rhs: Self) -> Result<Self> {
        if self.lo == self.hi && rhs.lo == rhs.hi {
            return Ok(Self::point(self.lo.checked_add(rhs.lo)?));
        }
        Self::new(self.lo.checked_add(rhs.lo)?, self.hi.checked_add(rhs.hi)?)
    }

    #[inline]
    pub fn checked_sub(self, rhs: Self) -> Result<Self> {
        if self.lo == self.hi && rhs.lo == rhs.hi {
            return Ok(Self::point(self.lo.checked_sub(rhs.lo)?));
        }
        Self::new(self.lo.checked_sub(rhs.hi)?, self.hi.checked_sub(rhs.lo)?)
    }

    #[inline]
    pub fn checked_mul(self, rhs: Self) -> Result<Self> {
        if self.lo == self.hi {
            if rhs.lo == rhs.hi {
                return Ok(Self::point(self.lo.checked_mul(rhs.lo)?));
            }
            if !self.lo.is_negative() {
                return Self::new(self.lo.checked_mul(rhs.lo)?, self.lo.checked_mul(rhs.hi)?);
            }
        } else if rhs.lo == rhs.hi && !rhs.lo.is_negative() {
            return Self::new(self.lo.checked_mul(rhs.lo)?, self.hi.checked_mul(rhs.lo)?);
        }
        let corners = [
            self.lo.checked_mul(rhs.lo)?,
            self.lo.checked_mul(rhs.hi)?,
            self.hi.checked_mul(rhs.lo)?,
            self.hi.checked_mul(rhs.hi)?,
        ];
        let mut lo = corners[0];
        let mut hi = corners[0];
        for value in corners {
            lo = lo.min(value);
            hi = hi.max(value);
        }
        Self::new(lo, hi)
    }

    #[inline]
    pub fn checked_div(self, rhs: Self) -> Result<Self> {
        if rhs.contains_zero() {
            return Err(invalid("interval divisor contains zero"));
        }
        if rhs.lo == rhs.hi {
            if self.lo == self.hi {
                return Ok(Self::point(self.lo.checked_div(rhs.lo)?));
            }
            if !rhs.lo.is_negative() {
                return Self::new(self.lo.checked_div(rhs.lo)?, self.hi.checked_div(rhs.lo)?);
            }
        }
        // Direct division preserves scalar cross-cancellation even when an
        // intermediate reciprocal (for example 1 / i128::MIN) cannot fit.
        let corners = [
            self.lo.checked_div(rhs.lo)?,
            self.lo.checked_div(rhs.hi)?,
            self.hi.checked_div(rhs.lo)?,
            self.hi.checked_div(rhs.hi)?,
        ];
        let mut lo = corners[0];
        let mut hi = corners[0];
        for value in corners {
            lo = lo.min(value);
            hi = hi.max(value);
        }
        Self::new(lo, hi)
    }
}

impl fmt::Display for RationalInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{},{}]", self.lo, self.hi)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(value: &str) -> Rational {
        value.parse().unwrap()
    }

    #[test]
    fn exact_decimal_and_ratio_encoding() {
        assert_eq!(r("9.0075"), Rational::new(3603, 400).unwrap());
        assert_eq!(r("105.14000"), Rational::new(5257, 50).unwrap());
        assert_eq!(r("-0.000"), Rational::ZERO);
        assert_eq!(r("-2/-4"), r("0.5"));
        for bad in [
            "", "1/0", "1.2/3", "1/2/3", "NaN", "inf", "1e3", " 1", "1 ", ".1", "1.", "1.2.3",
            "--1",
        ] {
            assert!(bad.parse::<Rational>().is_err(), "{bad}");
        }
    }

    #[test]
    fn ratio_syntax_and_zero_divisors_precede_range_checks() {
        let huge = "9".repeat(41);
        for bad in ["", "+", "wrong", "1e3", "-1x"] {
            let err = format!("{huge}/{bad}").parse::<Rational>().unwrap_err();
            assert_eq!(err.code, RefusalCode::CompositionUnclosed);
            assert_eq!(err.reason, "invalid integer encoding");
        }
        for zero in ["0", "+0", "-000"] {
            let err = format!("-{huge}/{zero}").parse::<Rational>().unwrap_err();
            assert_eq!(err.code, RefusalCode::CompositionUnclosed);
            assert_eq!(err.reason, "a rational denominator cannot be zero");
        }
        // Each integer still has to fit, even with a zero numerator.
        for ratio in [
            format!("{huge}/1"),
            format!("0/{huge}"),
            format!("{}/-1", i128::MIN),
        ] {
            assert_eq!(
                ratio.parse::<Rational>().unwrap_err().code,
                RefusalCode::Overflow
            );
        }
        assert_eq!(r(&format!("{0}/{0}", i128::MIN)), Rational::ONE);
    }

    #[test]
    fn boundary_arithmetic_cancels_before_multiplication() {
        let max = i128::MAX;
        let a = Rational::new(max, max - 1).unwrap();
        let b = Rational::new(max - 1, max).unwrap();
        assert_eq!(a.checked_mul(b).unwrap(), Rational::ONE);
        assert_eq!(a.checked_div(a).unwrap(), Rational::ONE);
        assert_eq!(Rational::new(i128::MIN, i128::MIN).unwrap(), Rational::ONE);
        assert_eq!(
            Rational::integer(i128::MIN)
                .checked_div(Rational::integer(i128::MIN))
                .unwrap(),
            Rational::ONE
        );
        assert_eq!(
            Rational::integer(i128::MIN)
                .checked_sub(Rational::integer(i128::MIN))
                .unwrap(),
            Rational::ZERO
        );
        assert_eq!(
            Rational::integer(max)
                .checked_add(Rational::ONE)
                .unwrap_err()
                .code,
            RefusalCode::Overflow
        );
        assert!(Rational::integer(i128::MIN).checked_neg().is_err());
        assert!(Rational::new(1, i128::MIN).is_err());
        assert_eq!(
            Rational::new(2, i128::MIN).unwrap(),
            Rational::new(-1, 1i128 << 126).unwrap()
        );
        assert_eq!(
            Rational::new(max, 2)
                .unwrap()
                .checked_add(Rational::new(max, 2).unwrap())
                .unwrap(),
            Rational::integer(max)
        );
        assert_eq!(
            Rational::new(max, 2)
                .unwrap()
                .checked_sub(Rational::new(-max, 2).unwrap())
                .unwrap(),
            Rational::integer(max)
        );
        assert!(Rational::ONE.checked_div(Rational::ZERO).is_err());
    }

    #[test]
    fn comparison_is_exact_at_i128_limits() {
        let max = i128::MAX;
        assert!(Rational::new(max - 1, max).unwrap() < Rational::ONE);
        assert!(Rational::new(max - 2, max - 1).unwrap() < Rational::new(max - 1, max).unwrap());
        assert!(Rational::integer(i128::MIN) < Rational::integer(-max));
        for a in -20..=20 {
            for b in 1..=15 {
                for c in -10..=10 {
                    for d in 1..=9 {
                        assert_eq!(
                            Rational::new(a, b)
                                .unwrap()
                                .cmp(&Rational::new(c, d).unwrap()),
                            (a * d).cmp(&(c * b))
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn small_arithmetic_matches_integer_reference() {
        for a in -12..=12 {
            for b in 1..=9 {
                for c in -12..=12 {
                    for d in 1..=9 {
                        let (x, y) = (Rational::new(a, b).unwrap(), Rational::new(c, d).unwrap());
                        assert_eq!(
                            x.checked_add(y).unwrap(),
                            Rational::new(a * d + c * b, b * d).unwrap()
                        );
                        assert_eq!(
                            x.checked_sub(y).unwrap(),
                            Rational::new(a * d - c * b, b * d).unwrap()
                        );
                        assert_eq!(
                            x.checked_mul(y).unwrap(),
                            Rational::new(a * c, b * d).unwrap()
                        );
                        if c != 0 {
                            assert_eq!(
                                x.checked_div(y).unwrap(),
                                Rational::new(a * d, b * c).unwrap()
                            );
                        }
                        assert_eq!(x.to_string().parse::<Rational>().unwrap(), x);
                    }
                }
            }
        }
    }

    #[test]
    fn interval_bounds_are_exact_for_all_signs() {
        let a = RationalInterval::new(r("-2"), r("3")).unwrap();
        let b = RationalInterval::new(r("-5"), r("7")).unwrap();
        assert_eq!(
            a.checked_mul(b).unwrap(),
            RationalInterval::new(r("-15"), r("21")).unwrap()
        );
        let negative = RationalInterval::new(r("-4"), r("-2")).unwrap();
        assert_eq!(
            a.checked_div(negative).unwrap(),
            RationalInterval::new(r("-3/2"), r("1")).unwrap()
        );
        assert!(a.checked_div(b).is_err());
        assert!(RationalInterval::new(r("1"), r("0")).is_err());
        let minimum = RationalInterval::point(Rational::integer(i128::MIN));
        assert_eq!(
            minimum.checked_div(minimum).unwrap(),
            RationalInterval::point(Rational::ONE)
        );
        assert_eq!(
            RationalInterval::point(Rational::ZERO)
                .checked_div(minimum)
                .unwrap(),
            RationalInterval::point(Rational::ZERO)
        );
        // Fast paths (equal/point endpoints) must agree with full 4-corner interval bounds
        // across positive, zero, and negative values (including point * interval and interval / point).
        let samples = [r("-3"), r("-1/2"), r("0"), r("1/3"), r("2")];
        let mut intervals = Vec::new();
        for &lo in &samples {
            for &hi in &samples {
                if lo <= hi {
                    intervals.push(RationalInterval::new(lo, hi).unwrap());
                }
            }
        }
        let naive_bounds = |corners: [Rational; 4]| {
            RationalInterval::new(
                *corners.iter().min().unwrap(),
                *corners.iter().max().unwrap(),
            )
            .unwrap()
        };
        for &x in &intervals {
            for &y in &intervals {
                assert_eq!(
                    x.checked_add(y).unwrap(),
                    RationalInterval::new(
                        x.lo().checked_add(y.lo()).unwrap(),
                        x.hi().checked_add(y.hi()).unwrap(),
                    )
                    .unwrap()
                );
                assert_eq!(
                    x.checked_sub(y).unwrap(),
                    RationalInterval::new(
                        x.lo().checked_sub(y.hi()).unwrap(),
                        x.hi().checked_sub(y.lo()).unwrap(),
                    )
                    .unwrap()
                );
                assert_eq!(
                    x.checked_mul(y).unwrap(),
                    naive_bounds([
                        x.lo().checked_mul(y.lo()).unwrap(),
                        x.lo().checked_mul(y.hi()).unwrap(),
                        x.hi().checked_mul(y.lo()).unwrap(),
                        x.hi().checked_mul(y.hi()).unwrap(),
                    ])
                );
                if !y.contains_zero() {
                    assert_eq!(
                        x.checked_div(y).unwrap(),
                        naive_bounds([
                            x.lo().checked_div(y.lo()).unwrap(),
                            x.lo().checked_div(y.hi()).unwrap(),
                            x.hi().checked_div(y.lo()).unwrap(),
                            x.hi().checked_div(y.hi()).unwrap(),
                        ])
                    );
                }
            }
        }
    }
}

//! Exact rationals on `i128`. Always reduced by the gcd, with a positive denominator. Every operation is
//! checked: an overflow is refused as [`XcheckError::Overflow`], never wrapped. Comparison uses a Euclid-style
//! expansion, so it cannot overflow at all.

use std::cmp::Ordering;
use std::fmt;

use crate::XcheckError;

/// An exact rational `num / den` with `den > 0` and `gcd(|num|, den) = 1`. `i128::MIN` never appears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i128,
    den: i128,
}

const fn overflow(op: &'static str) -> XcheckError {
    XcheckError::Overflow { op }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// `gcd(|a|, b)` for `b > 0`, as an `i128` (it divides `b`, so it fits).
fn gcd_i(a: i128, b: i128) -> Result<i128, XcheckError> {
    i128::try_from(gcd(a.unsigned_abs(), b.unsigned_abs())).map_err(|_| overflow("gcd"))
}

impl Rational {
    /// Zero.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// One.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// `num / den`, reduced. Refuses a zero denominator and `i128::MIN` in either place.
    pub fn new(num: i128, den: i128) -> Result<Self, XcheckError> {
        if den == 0 {
            return Err(XcheckError::ZeroDenominator);
        }
        if num == i128::MIN || den == i128::MIN {
            return Err(overflow("new"));
        }
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd_i(num, den)?;
        Ok(Self {
            num: num / g,
            den: den / g,
        })
    }

    /// The integer `n`.
    pub fn from_int(n: i128) -> Result<Self, XcheckError> {
        Self::new(n, 1)
    }

    /// The reduced numerator.
    #[must_use]
    pub const fn numer(&self) -> i128 {
        self.num
    }

    /// The reduced, positive denominator.
    #[must_use]
    pub const fn denom(&self) -> i128 {
        self.den
    }

    /// `(numerator, denominator)`, reduced.
    #[must_use]
    pub const fn to_pair(&self) -> (i128, i128) {
        (self.num, self.den)
    }

    /// True when the value is strictly positive.
    #[must_use]
    pub const fn is_positive(&self) -> bool {
        self.num > 0
    }

    /// `self + rhs`, as `(a·(d/g) + c·(b/g)) / ((b/g)·d)` with `g = gcd(b, d)`.
    pub fn checked_add(self, rhs: Self) -> Result<Self, XcheckError> {
        let g = gcd_i(self.den, rhs.den)?;
        let (bg, dg) = (self.den / g, rhs.den / g);
        let left = self.num.checked_mul(dg).ok_or(overflow("add"))?;
        let right = rhs.num.checked_mul(bg).ok_or(overflow("add"))?;
        let num = left.checked_add(right).ok_or(overflow("add"))?;
        let den = bg.checked_mul(rhs.den).ok_or(overflow("add"))?;
        Self::new(num, den)
    }

    /// `-self`. Cannot overflow, because `i128::MIN` never appears.
    pub fn checked_neg(self) -> Result<Self, XcheckError> {
        Ok(Self {
            num: self.num.checked_neg().ok_or(overflow("neg"))?,
            den: self.den,
        })
    }

    /// `self - rhs`.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, XcheckError> {
        self.checked_add(rhs.checked_neg()?)
    }

    /// `self · rhs`, cross-reduced before multiplying so that the intermediate products stay small.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, XcheckError> {
        let g1 = gcd_i(self.num, rhs.den)?;
        let g2 = gcd_i(rhs.num, self.den)?;
        let num = (self.num / g1)
            .checked_mul(rhs.num / g2)
            .ok_or(overflow("mul"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or(overflow("mul"))?;
        Self::new(num, den)
    }

    /// Parse an exact non-negative decimal: one or more ASCII digits, optionally `.` and one or more digits.
    /// No sign, exponent, whitespace or grouping. `"1.00784"` is `100784/100000`, reduced.
    pub fn parse_decimal(text: &str) -> Result<Self, XcheckError> {
        let bad = || XcheckError::Decimal {
            text: text.to_owned(),
        };
        let (int_part, frac_part) = match text.split_once('.') {
            Some((i, f)) => (i, Some(f)),
            None => (text, None),
        };
        if int_part.is_empty() || !int_part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        let frac = frac_part.unwrap_or("");
        if frac_part.is_some() && (frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit())) {
            return Err(bad());
        }
        let mut num: i128 = 0;
        for b in int_part.bytes().chain(frac.bytes()) {
            num = num
                .checked_mul(10)
                .and_then(|n| n.checked_add(i128::from(b - b'0')))
                .ok_or(overflow("parse_decimal"))?;
        }
        let places = u32::try_from(frac.len()).map_err(|_| overflow("parse_decimal"))?;
        Self::new(num, pow10(places)?)
    }

    /// The exact decimal expansion, with exactly as many fractional digits as the value needs (no trailing
    /// zeros). Refuses a value whose denominator is not `2^a·5^b`.
    pub fn to_decimal_string(&self) -> Result<String, XcheckError> {
        let den = self.den.unsigned_abs();
        let (mut rest, mut twos, mut fives) = (den, 0u32, 0u32);
        while rest % 2 == 0 {
            rest /= 2;
            twos += 1;
        }
        while rest % 5 == 0 {
            rest /= 5;
            fives += 1;
        }
        if rest != 1 {
            return Err(XcheckError::NonTerminatingDecimal);
        }
        let places = twos.max(fives);
        let n = self.num.unsigned_abs();
        let mut out = String::new();
        if self.num < 0 {
            out.push('-');
        }
        out.push_str(&(n / den).to_string());
        let mut rem = n % den;
        if places > 0 {
            out.push('.');
            for _ in 0..places {
                rem = rem.checked_mul(10).ok_or(overflow("to_decimal_string"))?;
                let digit = u32::try_from(rem / den).map_err(|_| overflow("to_decimal_string"))?;
                rem %= den;
                out.push(char::from_digit(digit, 10).ok_or(overflow("to_decimal_string"))?);
            }
        }
        Ok(out)
    }
}

/// `10^k` as an `i128`, refused above `10^38`.
pub fn pow10(k: u32) -> Result<i128, XcheckError> {
    10i128.checked_pow(k).ok_or(overflow("pow10"))
}

/// Compare `a/b` with `c/d` for `b, d > 0` without multiplying: compare integer parts, then compare the
/// reciprocals of the fractional parts with the order reversed. Each round is a Euclid step, so it ends.
fn cmp_fractions(mut a: i128, mut b: i128, mut c: i128, mut d: i128) -> Ordering {
    let mut flipped = false;
    loop {
        let (qa, ra) = (a.div_euclid(b), a.rem_euclid(b));
        let (qc, rc) = (c.div_euclid(d), c.rem_euclid(d));
        let ord = if qa != qc {
            qa.cmp(&qc)
        } else {
            match (ra == 0, rc == 0) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => {
                    // ra/b < rc/d exactly when b/ra > d/rc.
                    (a, b, c, d) = (b, ra, d, rc);
                    flipped = !flipped;
                    continue;
                }
            }
        };
        return if flipped { ord.reverse() } else { ord };
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        cmp_fractions(self.num, self.den, other.num, other.den)
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn reduces_and_normalises_sign() {
        assert_eq!(r(6, -4).to_pair(), (-3, 2));
        assert_eq!(r(0, 7).to_pair(), (0, 1));
        assert_eq!(Rational::new(1, 0), Err(XcheckError::ZeroDenominator));
        assert!(matches!(
            Rational::new(i128::MIN, 1),
            Err(XcheckError::Overflow { .. })
        ));
    }

    #[test]
    fn arithmetic_is_exact() {
        // 1/3 + 1/6 = 1/2; 1/2 - 3/4 = -1/4; (2/3)(9/4) = 3/2.
        assert_eq!(r(1, 3).checked_add(r(1, 6)).unwrap(), r(1, 2));
        assert_eq!(r(1, 2).checked_sub(r(3, 4)).unwrap(), r(-1, 4));
        assert_eq!(r(2, 3).checked_mul(r(9, 4)).unwrap(), r(3, 2));
    }

    #[test]
    fn overflow_is_refused_not_wrapped() {
        let big = Rational::from_int(i128::MAX / 2 + 1).unwrap();
        assert!(matches!(
            big.checked_add(big),
            Err(XcheckError::Overflow { op: "add" })
        ));
        assert!(matches!(
            big.checked_mul(Rational::from_int(3).unwrap()),
            Err(XcheckError::Overflow { op: "mul" })
        ));
        assert!(matches!(
            Rational::parse_decimal("1000000000000000000000000000000000000000"),
            Err(XcheckError::Overflow { .. })
        ));
        assert!(matches!(pow10(39), Err(XcheckError::Overflow { .. })));
    }

    #[test]
    fn decimal_parse_and_print_round_trip() {
        assert_eq!(
            Rational::parse_decimal("1.00784").unwrap(),
            r(100_784, 100_000)
        );
        assert_eq!(Rational::parse_decimal("0.010").unwrap(), r(1, 100));
        assert_eq!(Rational::parse_decimal("42").unwrap(), r(42, 1));
        for bad in [
            "", ".5", "5.", "-1", "+1", "1e3", "1.2.3", " 1", "1,5", "1\u{a0}0",
        ] {
            assert!(
                matches!(
                    Rational::parse_decimal(bad),
                    Err(XcheckError::Decimal { .. })
                ),
                "{bad:?}"
            );
        }
        assert_eq!(
            r(18_014_709_990_992_645, 1_000_000_000_000_000)
                .to_decimal_string()
                .unwrap(),
            "18.014709990992645"
        );
        assert_eq!(r(-1, 8).to_decimal_string().unwrap(), "-0.125");
        assert_eq!(r(7, 1).to_decimal_string().unwrap(), "7");
        assert_eq!(
            r(1, 3).to_decimal_string(),
            Err(XcheckError::NonTerminatingDecimal)
        );
    }

    #[test]
    fn comparison_never_multiplies() {
        assert!(r(1, 3) < r(1, 2));
        assert!(r(-1, 2) < r(-1, 3));
        assert!(r(7, 5) > r(4, 3));
        assert_eq!(r(2, 4).cmp(&r(1, 2)), Ordering::Equal);
        // Cross-multiplication would overflow here: (MAX-1)/MAX vs (MAX-2)/(MAX-1).
        let m = i128::MAX;
        assert!(r(m - 1, m) > r(m - 2, m - 1));
        // m/(m-1) = 1 + 1/(m-1) is below (m-1)/(m-2) = 1 + 1/(m-2).
        assert!(r(m, m - 1) < r(m - 1, m - 2));
    }
}

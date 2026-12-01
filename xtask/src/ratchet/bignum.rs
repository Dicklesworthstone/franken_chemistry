//! Exact non-negative integers and decimals for the tolerance ratchet (BD-060.01, BD-060.02).
//!
//! CGR-05 compares bounds, error enclosures and residuals ("one decade above") and recomputes binomial operating
//! characteristics; both are decided here in exact integer arithmetic, never in binary floating point, so a bound that
//! sits exactly one decade above its enclosure (1e-13 against 1e-14) is decided exactly and a probability is rounded
//! once, at the end, for display only.

use std::cmp::Ordering;
use std::fmt;

const BASE_E9: u32 = 1_000_000_000;

/// A non-negative integer of unbounded size (little-endian `u32` limbs, no trailing zero limbs).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    /// Zero.
    #[must_use]
    pub fn zero() -> BigUint {
        BigUint { limbs: Vec::new() }
    }

    /// `v` as a big integer.
    #[must_use]
    pub fn from_u64(v: u64) -> BigUint {
        let mut b = BigUint {
            limbs: vec![(v & 0xffff_ffff) as u32, (v >> 32) as u32],
        };
        b.trim();
        b
    }

    /// True for zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    /// `self *= m`.
    pub fn mul_small(&mut self, m: u32) {
        if m == 0 {
            self.limbs.clear();
            return;
        }
        let mut carry = 0u64;
        for l in &mut self.limbs {
            let v = u64::from(*l) * u64::from(m) + carry;
            *l = (v & 0xffff_ffff) as u32;
            carry = v >> 32;
        }
        if carry > 0 {
            self.limbs.push(carry as u32);
        }
    }

    /// `self += o`.
    pub fn add(&mut self, o: &BigUint) {
        if self.limbs.len() < o.limbs.len() {
            self.limbs.resize(o.limbs.len(), 0);
        }
        let mut carry = 0u64;
        for (i, l) in self.limbs.iter_mut().enumerate() {
            let v = u64::from(*l) + u64::from(o.limbs.get(i).copied().unwrap_or(0)) + carry;
            *l = (v & 0xffff_ffff) as u32;
            carry = v >> 32;
            if carry == 0 && i >= o.limbs.len() {
                break;
            }
        }
        if carry > 0 {
            self.limbs.push(carry as u32);
        }
    }

    /// `self - o`, or `None` when `o > self`.
    #[must_use]
    pub fn checked_sub(&self, o: &BigUint) -> Option<BigUint> {
        if self < o {
            return None;
        }
        let mut out = self.clone();
        let mut borrow = 0i64;
        for (i, l) in out.limbs.iter_mut().enumerate() {
            let mut v = i64::from(*l) - i64::from(o.limbs.get(i).copied().unwrap_or(0)) - borrow;
            if v < 0 {
                v += 1 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            *l = v as u32;
        }
        out.trim();
        Some(out)
    }

    /// `self /= d`, returning the remainder. `d` must be non-zero.
    pub fn div_small(&mut self, d: u32) -> u32 {
        assert!(d != 0, "division by zero");
        let mut rem = 0u64;
        for l in self.limbs.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*l);
            *l = (cur / u64::from(d)) as u32;
            rem = cur % u64::from(d);
        }
        self.trim();
        rem as u32
    }

    /// `self *= 10^k`.
    pub fn mul_pow10(&mut self, mut k: u32) {
        while k >= 9 {
            self.mul_small(BASE_E9);
            k -= 9;
        }
        if k > 0 {
            self.mul_small(10u32.pow(k));
        }
    }

    /// `base^exp`.
    #[must_use]
    pub fn pow_small(base: u32, exp: u32) -> BigUint {
        let mut out = BigUint::from_u64(1);
        for _ in 0..exp {
            out.mul_small(base);
        }
        out
    }

    /// The decimal digits (no sign, no leading zeros; `"0"` for zero).
    #[must_use]
    pub fn to_decimal(&self) -> String {
        if self.is_zero() {
            return "0".to_owned();
        }
        let mut chunks = Vec::new();
        let mut v = self.clone();
        while !v.is_zero() {
            chunks.push(v.div_small(BASE_E9));
        }
        let mut s = chunks.pop().map(|c| c.to_string()).unwrap_or_default();
        for c in chunks.iter().rev() {
            s.push_str(&format!("{c:09}"));
        }
        s
    }
}

impl Ord for BigUint {
    fn cmp(&self, o: &BigUint) -> Ordering {
        self.limbs
            .len()
            .cmp(&o.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(o.limbs.iter().rev()))
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, o: &BigUint) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// Largest decimal exponent magnitude the reader accepts (fail-closed bound on allocation).
pub const MAX_EXPONENT: i64 = 400;

/// A non-negative exact decimal `mant / 10^scale`. `scale` keeps the written number of decimal places, so `0.80` has
/// scale 2: a stated value's precision is its scale. Equality and order are by value.
#[derive(Debug, Clone)]
pub struct Dec {
    mant: BigUint,
    scale: u32,
}

impl Dec {
    /// `v` as a decimal.
    #[must_use]
    pub fn from_u64(v: u64) -> Dec {
        Dec {
            mant: BigUint::from_u64(v),
            scale: 0,
        }
    }

    /// `mant / 10^scale`.
    #[must_use]
    pub fn new(mant: BigUint, scale: u32) -> Dec {
        Dec { mant, scale }
    }

    /// The written number of decimal places.
    #[must_use]
    pub fn scale(&self) -> u32 {
        self.scale
    }

    /// True for zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.mant.is_zero()
    }

    /// Parse a TOML decimal or integer literal (`0.2`, `1e-10`, `1_000`, `+3.5E2`). Negative values are refused: every
    /// quantity CGR-05 reads is a non-negative bound, residual, enclosure, rate or probability.
    pub fn parse(tok: &str) -> Result<Dec, String> {
        let t = tok.strip_prefix('+').unwrap_or(tok);
        if t.starts_with('-') {
            return Err(format!("`{tok}` is negative"));
        }
        let (body, exp) = match t.find(['e', 'E']) {
            Some(i) => {
                let e = &t[i + 1..];
                let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(format!("`{tok}` has a malformed exponent"));
                }
                let v: i64 = e
                    .parse()
                    .map_err(|_| format!("`{tok}` has a malformed exponent"))?;
                // `unsigned_abs`: `i64::MIN.abs()` overflows (a panic in debug, a negative pass in release).
                if v.unsigned_abs() > MAX_EXPONENT.unsigned_abs() {
                    return Err(format!("`{tok}`: exponent beyond ±{MAX_EXPONENT}"));
                }
                (&t[..i], v)
            }
            None => (t, 0),
        };
        let (int, frac) = body.split_once('.').unwrap_or((body, ""));
        let clean = |s: &str, part: &str| -> Result<String, String> {
            if s.is_empty()
                || s.starts_with('_')
                || s.ends_with('_')
                || s.contains("__")
                || !s.bytes().all(|b| b.is_ascii_digit() || b == b'_')
            {
                return Err(format!("`{tok}` has a malformed {part} part"));
            }
            Ok(s.replace('_', ""))
        };
        let int = clean(int, "integer")?;
        let frac = if body.contains('.') {
            clean(frac, "fraction")?
        } else {
            String::new()
        };
        if frac.len() > 4096 || int.len() > 4096 {
            return Err(format!("`{tok}` is too long"));
        }
        let mut mant = BigUint::zero();
        for b in int.bytes().chain(frac.bytes()) {
            mant.mul_small(10);
            mant.add(&BigUint::from_u64(u64::from(b - b'0')));
        }
        let scale = i64::try_from(frac.len()).unwrap_or(i64::MAX) - exp;
        if scale < 0 {
            mant.mul_pow10(u32::try_from(-scale).unwrap_or(0));
            Ok(Dec { mant, scale: 0 })
        } else {
            Ok(Dec {
                mant,
                scale: u32::try_from(scale).map_err(|_| format!("`{tok}` is out of range"))?,
            })
        }
    }

    /// The mantissa scaled to `scale` decimal places (`scale >= self.scale`).
    fn mant_at(&self, scale: u32) -> BigUint {
        let mut m = self.mant.clone();
        m.mul_pow10(scale - self.scale);
        m
    }

    /// `self * k`.
    #[must_use]
    pub fn mul_small(&self, k: u32) -> Dec {
        let mut mant = self.mant.clone();
        mant.mul_small(k);
        Dec {
            mant,
            scale: self.scale,
        }
    }

    /// `|self - o|`.
    #[must_use]
    pub fn abs_diff(&self, o: &Dec) -> Dec {
        let s = self.scale.max(o.scale);
        let (a, b) = (self.mant_at(s), o.mant_at(s));
        let mant = a
            .checked_sub(&b)
            .or_else(|| b.checked_sub(&a))
            .unwrap_or_default();
        Dec { mant, scale: s }
    }

    /// True when `self` rounds to `stated` at `stated`'s written precision: `|self - stated| <= 0.5 * 10^-scale`.
    #[must_use]
    pub fn agrees_with_stated(&self, stated: &Dec) -> bool {
        let d = self.abs_diff(stated);
        // 2 * |d| * 10^stated.scale <= 1, all exact.
        let mut lhs = d.mant.clone();
        lhs.mul_small(2);
        lhs.mul_pow10(stated.scale);
        let mut rhs = BigUint::from_u64(1);
        rhs.mul_pow10(d.scale);
        lhs <= rhs
    }

    /// Round half up to `places` decimal places (display only; comparisons stay exact).
    #[must_use]
    pub fn to_fixed(&self, places: u32) -> String {
        let mut m = self.mant.clone();
        if self.scale > places {
            let drop = self.scale - places;
            // Divide by 10^(drop-1), keep the last digit for rounding.
            let mut k = drop - 1;
            while k >= 9 {
                m.div_small(BASE_E9);
                k -= 9;
            }
            if k > 0 {
                m.div_small(10u32.pow(k));
            }
            let last = m.div_small(10);
            if last >= 5 {
                m.add(&BigUint::from_u64(1));
            }
        } else {
            m.mul_pow10(places - self.scale);
        }
        let digits = m.to_decimal();
        let p = places as usize;
        if p == 0 {
            return digits;
        }
        let padded = if digits.len() <= p {
            format!("{}{digits}", "0".repeat(p + 1 - digits.len()))
        } else {
            digits
        };
        let (i, f) = padded.split_at(padded.len() - p);
        format!("{i}.{f}")
    }
}

impl PartialEq for Dec {
    fn eq(&self, o: &Dec) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for Dec {}

impl Ord for Dec {
    fn cmp(&self, o: &Dec) -> Ordering {
        let s = self.scale.max(o.scale);
        self.mant_at(s).cmp(&o.mant_at(s))
    }
}

impl PartialOrd for Dec {
    fn partial_cmp(&self, o: &Dec) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Dec {
    /// Exact value, trailing zeros dropped; scientific notation below 1e-4.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut digits = self.mant.to_decimal();
        let mut scale = self.scale as usize;
        while scale > 0 && digits.len() > 1 && digits.ends_with('0') {
            digits.pop();
            scale -= 1;
        }
        if digits == "0" {
            return write!(f, "0");
        }
        if scale == 0 {
            return write!(f, "{digits}");
        }
        if scale > digits.len() + 3 {
            let exp = scale - digits.len() + 1;
            let (head, tail) = digits.split_at(1);
            return if tail.is_empty() {
                write!(f, "{head}e-{exp}")
            } else {
                write!(f, "{head}.{tail}e-{exp}")
            };
        }
        if digits.len() <= scale {
            write!(f, "0.{}{digits}", "0".repeat(scale - digits.len()))
        } else {
            let (i, fr) = digits.split_at(digits.len() - scale);
            write!(f, "{i}.{fr}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Dec {
        Dec::parse(s).expect(s)
    }

    #[test]
    fn decimal_literals_parse_to_exact_values() {
        assert_eq!(d("1e-13"), d("0.0000000000001"));
        assert_eq!(d("1e-13").mul_small(1), d("10e-14"));
        assert_eq!(d("1e-14").mul_small(10), d("1e-13"));
        assert!(d("1e-15") < d("1e-14").mul_small(10));
        assert_eq!(d("1_000.5"), d("1000.50"));
        assert_eq!(d("+3.5E2"), d("350"));
        assert_eq!(d("0.80").scale(), 2);
        for bad in [
            "-1", "1e", "1.", ".5", "1__0", "_1", "1e-401", "1.2.3", "abc",
        ] {
            assert!(Dec::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn extreme_exponents_are_refused_without_overflow() {
        // `i64::MIN` as an exponent used to overflow `abs()` (a panic in a debug build of `check-tolerances`).
        for bad in [
            "1e-9223372036854775808",
            "1e9223372036854775807",
            "1e+9223372036854775807",
            "1e-99999999999999999999",
        ] {
            assert!(Dec::parse(bad).is_err(), "{bad}");
        }
        assert_eq!(d("1e-400").scale(), 400);
        assert_eq!(d("1e400"), d("1e400"));
        assert!(d("1e400") > d("9e399"));
    }

    #[test]
    fn big_integer_arithmetic_matches_independent_values() {
        // Carries across every limb: (2^96 - 1) + 1 = 2^96.
        let mut a = BigUint::from_u64(u64::MAX);
        a.mul_small(1 << 16);
        a.mul_small(1 << 16);
        a.add(&BigUint::from_u64((1 << 32) - 1));
        assert_eq!(a.to_decimal(), "79228162514264337593543950335");
        a.add(&BigUint::from_u64(1));
        assert_eq!(a.to_decimal(), "79228162514264337593543950336");
        // Borrows across every limb: 2^96 - 1.
        let b = a.checked_sub(&BigUint::from_u64(1)).expect("no underflow");
        assert_eq!(b.to_decimal(), "79228162514264337593543950335");
        assert_eq!(a.checked_sub(&a), Some(BigUint::zero()));
        assert!(BigUint::zero().is_zero() && BigUint::from_u64(0).is_zero());
        assert_eq!(BigUint::zero().to_decimal(), "0");
        // 10^30 / 7 = 142857142857142857142857142857 remainder 1 (python3: divmod(10**30, 7)).
        let mut t = BigUint::from_u64(1);
        t.mul_pow10(30);
        assert_eq!(t.div_small(7), 1);
        assert_eq!(t.to_decimal(), "142857142857142857142857142857");
        // Order is by value, not by limb count of an untrimmed value.
        let mut z = BigUint::from_u64(5);
        z.mul_small(0);
        assert_eq!(z, BigUint::zero());
        assert!(BigUint::from_u64(1 << 32) > BigUint::from_u64(u64::from(u32::MAX)));
        // 3^200 (python3: 3**200), and its decimal digit count.
        let p = BigUint::pow_small(3, 200);
        assert_eq!(
            p.to_decimal(),
            "265613988875874769338781322035779626829233452653394495974574961739092490901302182994384699044001"
        );
        assert_eq!(BigUint::pow_small(7, 0), BigUint::from_u64(1));
        assert!(BigUint::pow_small(0, 3).is_zero());
    }

    #[test]
    fn display_and_rounding_are_exact() {
        assert_eq!(d("1e-10").to_string(), "1e-10");
        assert_eq!(d("0.405465").to_string(), "0.405465");
        assert_eq!(d("0.2000").to_string(), "0.2");
        assert_eq!(d("2.5e-11").to_string(), "2.5e-11");
        assert_eq!(d("0.0052080442").to_fixed(4), "0.0052");
        assert_eq!(d("0.81928").to_fixed(4), "0.8193");
        assert_eq!(d("0.99995").to_fixed(4), "1.0000");
        assert_eq!(d("3").to_fixed(2), "3.00");
        assert!(d("0.81928").agrees_with_stated(&d("0.8193")));
        assert!(!d("0.81928").agrees_with_stated(&d("0.8192")));
        assert!(d("0.00525").agrees_with_stated(&d("0.0052")));
        assert!(!d("0.005251").agrees_with_stated(&d("0.0052")));
    }

    #[test]
    fn big_integers_round_trip_through_decimal() {
        let mut p = BigUint::pow_small(99, 500);
        let s = p.to_decimal();
        assert_eq!(s.len(), 998);
        assert!(s.starts_with("6570"));
        let mut q = p.clone();
        for _ in 0..500 {
            assert_eq!(q.div_small(99), 0);
        }
        assert_eq!(q, BigUint::from_u64(1));
        p.add(&BigUint::from_u64(1));
        assert_eq!(
            p.checked_sub(&BigUint::pow_small(99, 500)),
            Some(BigUint::from_u64(1))
        );
        assert_eq!(
            BigUint::from_u64(3).checked_sub(&BigUint::from_u64(4)),
            None
        );
    }
}

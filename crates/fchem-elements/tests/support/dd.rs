//! The double-double reference for BD-604.04 soundness, also rerun in the fchem-vv G-VV-103 honest arm (BD-604.06).
//!
//! A scaled double-double (hi + lo) times 2^e from TwoSum and Dekker TwoProduct (no fused multiply-add, no fs-math,
//! no fs-ivl, no fchem-elements type): independent of the outward-rounded path it checks (INV-VV-03). Exact for one sum
//! or product of two doubles and for a quotient that is a double; comparisons with an f64 endpoint are exact.

#![allow(dead_code)]

use std::cmp::Ordering;

/// 2^k, exactly, for k in -1022..=1023.
pub fn pow2(k: i32) -> f64 {
    assert!((-1022..=1023).contains(&k), "pow2({k})");
    f64::from_bits(((k + 1023) as u64) << 52)
}

/// x·2^k in at most two exact steps (exact whenever the result is a normal double).
pub fn scale(x: f64, k: i32) -> f64 {
    let half = k / 2;
    x * pow2(half) * pow2(k - half)
}

/// x = m·2^e with 1 ≤ |m| < 2, exactly, for finite nonzero x (subnormals included).
pub fn split_exp(x: f64) -> (f64, i32) {
    assert!(x.is_finite() && x != 0.0, "split_exp({x})");
    let bits = x.to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    if biased == 0 {
        let (m, e) = split_exp(x * pow2(64));
        return (m, e - 64);
    }
    (
        f64::from_bits((bits & !(0x7ff_u64 << 52)) | (1023_u64 << 52)),
        biased - 1023,
    )
}

/// Knuth's TwoSum: s + err = a + b exactly.
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

fn split(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let hi = c - (c - a);
    (hi, a - hi)
}

/// Dekker's TwoProduct without a fused multiply-add: p + err = a·b exactly for |a|, |b| < 2^996.
pub fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let (ah, al) = split(a);
    let (bh, bl) = split(b);
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

/// `(hi + lo)·2^e` with `hi = fl(hi + lo)` and `1 ≤ |hi| < 2`, or zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dd {
    pub hi: f64,
    pub lo: f64,
    pub e: i32,
}

pub const ZERO: Dd = Dd {
    hi: 0.0,
    lo: 0.0,
    e: 0,
};

/// 2^-1000: below every difference of two scaled operands; the sign of an addend absorbed past 900 binades.
fn sticky() -> f64 {
    pow2(-1000)
}

impl Dd {
    pub fn is_zero(self) -> bool {
        self.hi == 0.0
    }

    fn norm(hi: f64, lo: f64, e: i32) -> Dd {
        let (s, t) = two_sum(hi, lo);
        if s == 0.0 {
            return ZERO;
        }
        let (_, k) = split_exp(s);
        Dd {
            hi: scale(s, -k),
            lo: scale(t, -k),
            e: e + k,
        }
    }

    pub fn from_f64(x: f64) -> Dd {
        assert!(x.is_finite(), "the reference is real-valued: {x}");
        if x == 0.0 {
            return ZERO;
        }
        let (m, e) = split_exp(x);
        Dd { hi: m, lo: 0.0, e }
    }

    /// An `i128`, exactly below 2^106 in magnitude.
    pub fn from_i128(n: i128) -> Dd {
        let neg = n < 0;
        let m = n.unsigned_abs();
        let part = |v: u128| {
            let hi = v as f64;
            let lo = (v as i128 - hi as i128) as f64;
            Dd::from_f64(hi).add(Dd::from_f64(lo))
        };
        let mut high = part(m >> 64);
        if !high.is_zero() {
            high.e += 64;
        }
        let v = high.add(part(m & u128::from(u64::MAX)));
        if neg { v.neg() } else { v }
    }

    pub fn neg(self) -> Dd {
        Dd {
            hi: -self.hi,
            lo: -self.lo,
            e: self.e,
        }
    }

    pub fn add(self, o: Dd) -> Dd {
        if self.is_zero() {
            return o;
        }
        if o.is_zero() {
            return self;
        }
        let (big, small) = if self.e >= o.e { (self, o) } else { (o, self) };
        let gap = big.e - small.e;
        let (sh, sl) = if gap > 900 {
            (0.0, sticky().copysign(small.hi))
        } else {
            (scale(small.hi, -gap), scale(small.lo, -gap))
        };
        let (s, err) = two_sum(big.hi, sh);
        Dd::norm(s, err + (big.lo + sl), big.e)
    }

    pub fn sub(self, o: Dd) -> Dd {
        self.add(o.neg())
    }

    pub fn mul(self, o: Dd) -> Dd {
        if self.is_zero() || o.is_zero() {
            return ZERO;
        }
        let (p, pe) = two_prod(self.hi, o.hi);
        Dd::norm(p, pe + (self.hi * o.lo + self.lo * o.hi), self.e + o.e)
    }

    pub fn div(self, o: Dd) -> Dd {
        assert!(!o.is_zero(), "reference division by zero");
        if self.is_zero() {
            return ZERO;
        }
        let q1 = self.hi / o.hi;
        let (p, pe) = two_prod(q1, o.hi);
        let r = ((self.hi - p) - pe) + (self.lo - q1 * o.lo);
        Dd::norm(q1, r / o.hi, self.e - o.e)
    }

    /// Where `x` lies relative to this value, exactly (`Less`: x < value). ±∞ allowed; NaN refused.
    pub fn place(self, x: f64) -> Ordering {
        assert!(!x.is_nan(), "NaN endpoint");
        if x == f64::INFINITY {
            return Ordering::Greater;
        }
        if x == f64::NEG_INFINITY {
            return Ordering::Less;
        }
        if self.is_zero() {
            return x.partial_cmp(&0.0).unwrap();
        }
        let positive = self.hi > 0.0;
        if x == 0.0 {
            return if positive {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if (x > 0.0) != positive {
            return if x > 0.0 {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        let (mx, kx) = split_exp(x.abs());
        let d = kx - self.e;
        let magnitude = if d >= 2 {
            Ordering::Greater
        } else if d <= -2 {
            Ordering::Less
        } else {
            // hi = fl(hi + lo), so a double below hi is below the value, above hi above it, and equal to hi on
            // the side of lo's sign.
            let xs = mx * pow2(d);
            let (h, l) = if positive {
                (self.hi, self.lo)
            } else {
                (-self.hi, -self.lo)
            };
            match xs.partial_cmp(&h).unwrap() {
                Ordering::Equal => 0.0_f64.partial_cmp(&l).unwrap(),
                o => o,
            }
        };
        if positive {
            magnitude
        } else {
            magnitude.reverse()
        }
    }
}

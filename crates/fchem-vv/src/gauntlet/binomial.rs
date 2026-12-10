//! Exact binomial acceptance counts and deterministic count oracle (BD-505.02; plan §48.2, §48.10 CGR-80).
//!
//! Every tail probability and cutoff comparison runs in exact arbitrary-precision integer arithmetic over
//! rational probabilities `p = num / den` (zero normal approximation; zero floating-point rounding in
//! comparisons; zero `powi`/`powf`/`libm` calls). Values are converted to `f64` solely for display and logging.

#![forbid(unsafe_code)]

use std::cmp::Ordering;
use std::fmt;

const LIMB_BASE: u64 = 1_000_000_000;
const LIMB_BASE_U128: u128 = 1_000_000_000;

/// Exact unsigned integer in base `10^9` (little-endian limbs, canonical with no trailing zeros).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    /// Zero.
    #[must_use]
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    /// One.
    #[must_use]
    pub fn one() -> Self {
        Self { limbs: vec![1] }
    }

    /// Construct from a `u64`.
    #[must_use]
    pub fn from_u64(mut v: u64) -> Self {
        let mut limbs = Vec::new();
        while v > 0 {
            limbs.push((v % LIMB_BASE) as u32);
            v /= LIMB_BASE;
        }
        Self { limbs }
    }

    /// True iff zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    /// Exact sum `self + other`.
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let len = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(len + 1);
        let mut carry = 0_u64;
        for i in 0..len {
            let a = u64::from(self.limbs.get(i).copied().unwrap_or(0));
            let b = u64::from(other.limbs.get(i).copied().unwrap_or(0));
            let sum = a + b + carry;
            out.push((sum % LIMB_BASE) as u32);
            carry = sum / LIMB_BASE;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        Self { limbs: out }
    }

    /// Exact in-place addition `self += other`.
    pub fn add_assign(&mut self, other: &Self) {
        let sum = self.add(other);
        self.limbs = sum.limbs;
    }

    /// Exact product `self * m`.
    #[must_use]
    pub fn mul_u64(&self, m: u64) -> Self {
        if self.is_zero() || m == 0 {
            return Self::zero();
        }
        let m128 = u128::from(m);
        let mut out = Vec::with_capacity(self.limbs.len() + 3);
        let mut carry = 0_u128;
        for &limb in &self.limbs {
            let prod = u128::from(limb) * m128 + carry;
            out.push((prod % LIMB_BASE_U128) as u32);
            carry = prod / LIMB_BASE_U128;
        }
        while carry > 0 {
            out.push((carry % LIMB_BASE_U128) as u32);
            carry /= LIMB_BASE_U128;
        }
        Self { limbs: out }
    }

    /// Exact product `self * other`.
    #[must_use]
    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut acc = vec![0_u128; self.limbs.len() + other.limbs.len() + 1];
        for (i, &a) in self.limbs.iter().enumerate() {
            let a128 = u128::from(a);
            let mut carry = 0_u128;
            for (j, &b) in other.limbs.iter().enumerate() {
                let sum = acc[i + j] + a128 * u128::from(b) + carry;
                acc[i + j] = sum % LIMB_BASE_U128;
                carry = sum / LIMB_BASE_U128;
            }
            let mut idx = i + other.limbs.len();
            while carry > 0 {
                let sum = acc[idx] + carry;
                acc[idx] = sum % LIMB_BASE_U128;
                carry = sum / LIMB_BASE_U128;
                idx += 1;
            }
        }
        let mut res = Self {
            limbs: acc.into_iter().map(|v| v as u32).collect(),
        };
        res.normalize();
        res
    }

    /// Exact quotient and remainder `self / d` for `d > 0`.
    #[must_use]
    pub fn div_rem_u64(&self, d: u64) -> (Self, u64) {
        assert!(d > 0, "BigUint::div_rem_u64 divisor must be non-zero");
        if self.is_zero() {
            return (Self::zero(), 0);
        }
        let d128 = u128::from(d);
        let mut q = vec![0_u32; self.limbs.len()];
        let mut rem = 0_u128;
        for (i, &limb) in self.limbs.iter().enumerate().rev() {
            let cur = rem * LIMB_BASE_U128 + u128::from(limb);
            q[i] = (cur / d128) as u32;
            rem = cur % d128;
        }
        let mut out = Self { limbs: q };
        out.normalize();
        (out, rem as u64)
    }

    /// Exact power `base^exp` via binary exponentiation.
    #[must_use]
    pub fn pow_u32(base: u64, mut exp: u32) -> Self {
        let mut acc = Self::one();
        let mut b = Self::from_u64(base);
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(&b);
            }
            exp >>= 1;
            if exp > 0 {
                b = b.mul(&b);
            }
        }
        acc
    }

    /// Leading normalized mantissa in `[0, 1e27)` and limb shift `k` such that `self ≈ mantissa * 10^(9*k)`.
    fn top_mantissa_and_shift(&self) -> (f64, usize) {
        if self.is_zero() {
            return (0.0, 0);
        }
        let len = self.limbs.len();
        let take = len.min(3);
        let start = len - take;
        let mut val = 0.0_f64;
        for &limb in self.limbs[start..].iter().rev() {
            val = val * (LIMB_BASE as f64) + f64::from(limb);
        }
        (val, start)
    }
}

impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs.len().cmp(&other.limbs.len()).then_with(|| {
            for (a, b) in self.limbs.iter().rev().zip(other.limbs.iter().rev()) {
                match a.cmp(b) {
                    Ordering::Equal => {}
                    ord => return ord,
                }
            }
            Ordering::Equal
        })
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact rational probability `num / den` in `[0, 1]` stored in lowest terms (`den >= 1`, `num <= den`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactProb {
    num: u64,
    den: u64,
}

const fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl ExactProb {
    /// Construct an exact probability `num / den` in `[0, 1]`, reduced by `gcd`.
    #[must_use]
    pub const fn new(num: u64, den: u64) -> Option<Self> {
        if den == 0 || num > den {
            return None;
        }
        let g = gcd_u64(num, den);
        Some(Self {
            num: num / g,
            den: den / g,
        })
    }

    /// Construct from a decimal string such as `"0.01"` or `"0.90"`, or a fraction `"1/100"`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let s = text.trim();
        if let Some((a, b)) = s.split_once('/') {
            let num: u64 = a
                .trim()
                .parse()
                .map_err(|_| format!("invalid probability numerator `{s}`"))?;
            let den: u64 = b
                .trim()
                .parse()
                .map_err(|_| format!("invalid probability denominator `{s}`"))?;
            return Self::new(num, den)
                .ok_or_else(|| format!("probability `{s}` out of [0, 1]"));
        }
        if let Some((whole, frac)) = s.split_once('.') {
            if whole.is_empty()
                || frac.is_empty()
                || !whole.bytes().all(|b| b.is_ascii_digit())
                || !frac.bytes().all(|b| b.is_ascii_digit())
                || frac.len() > 12
            {
                return Err(format!("invalid decimal probability `{s}`"));
            }
            let mut scale = 1_u64;
            for _ in 0..frac.len() {
                scale = scale
                    .checked_mul(10)
                    .ok_or_else(|| format!("probability `{s}` precision overflow"))?;
            }
            let w: u64 = whole
                .parse()
                .map_err(|_| format!("invalid decimal probability `{s}`"))?;
            let f: u64 = frac
                .parse()
                .map_err(|_| format!("invalid decimal probability `{s}`"))?;
            let num = w
                .checked_mul(scale)
                .and_then(|v| v.checked_add(f))
                .ok_or_else(|| format!("probability `{s}` overflow"))?;
            return Self::new(num, scale)
                .ok_or_else(|| format!("probability `{s}` out of [0, 1]"));
        }
        let w: u64 = s
            .parse()
            .map_err(|_| format!("invalid probability `{s}`"))?;
        Self::new(w, 1).ok_or_else(|| format!("probability `{s}` out of [0, 1]"))
    }

    /// Numerator in lowest terms.
    #[must_use]
    pub const fn num(self) -> u64 {
        self.num
    }

    /// Denominator in lowest terms.
    #[must_use]
    pub const fn den(self) -> u64 {
        self.den
    }

    /// Display conversion to `f64`.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }

    /// Exact complement `1 - self`.
    #[must_use]
    pub const fn complement(self) -> Self {
        Self {
            num: self.den - self.num,
            den: self.den,
        }
    }
}

impl Ord for ExactProb {
    fn cmp(&self, other: &Self) -> Ordering {
        (u128::from(self.num) * u128::from(other.den))
            .cmp(&(u128::from(other.num) * u128::from(self.den)))
    }
}

impl PartialOrd for ExactProb {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ExactProb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

/// Exact rational probability `num / den` returned by exact binomial computations (`0 <= num <= den`, `den > 0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactRatio {
    /// Exact numerator.
    pub num: BigUint,
    /// Exact denominator (`> 0`).
    pub den: BigUint,
}

impl ExactRatio {
    /// Exact comparison `self <= p` via integer cross-multiplication (zero rounding error).
    #[must_use]
    pub fn le_prob(&self, p: ExactProb) -> bool {
        self.num.mul_u64(p.den) <= self.den.mul_u64(p.num)
    }

    /// Exact comparison `self >= p` via integer cross-multiplication (zero rounding error).
    #[must_use]
    pub fn ge_prob(&self, p: ExactProb) -> bool {
        self.num.mul_u64(p.den) >= self.den.mul_u64(p.num)
    }

    /// Exact comparison `self <= other` via integer cross-multiplication.
    #[must_use]
    pub fn le_ratio(&self, other: &Self) -> bool {
        self.num.mul(&other.den) <= other.num.mul(&self.den)
    }

    /// Convert to `f64` for display and logging without overflowing intermediate exponents or calling `powi`/`powf`.
    #[must_use]
    pub fn to_f64(&self) -> f64 {
        if self.num.is_zero() {
            return 0.0;
        }
        let (nm, ns) = self.num.top_mantissa_and_shift();
        let (dm, ds) = self.den.top_mantissa_and_shift();
        let mut val = nm / dm;
        if ns > ds {
            for _ in 0..(ns - ds) {
                val *= LIMB_BASE as f64;
            }
        } else if ds > ns {
            for _ in 0..(ds - ns) {
                val /= LIMB_BASE as f64;
            }
        }
        val
    }
}

/// Exact numerator table `[T_0, T_1, ..., T_n]` and common denominator `den^n` where
/// `P[Binomial(n, num/den) == k] = T_k / den^n`.
fn pmf_numerators_and_den(n: u32, p: ExactProb) -> (Vec<BigUint>, BigUint) {
    let n_usize = n as usize;
    let den = BigUint::pow_u32(p.den, n);
    let q = p.den - p.num;

    // Precompute powers p.num^k and q^k via incremental u64 multiplication.
    let mut p_pow = Vec::with_capacity(n_usize + 1);
    p_pow.push(BigUint::one());
    for _ in 0..n_usize {
        let next = p_pow.last().map_or_else(BigUint::one, |v| v.mul_u64(p.num));
        p_pow.push(next);
    }

    let mut q_pow = Vec::with_capacity(n_usize + 1);
    q_pow.push(BigUint::one());
    for _ in 0..n_usize {
        let next = q_pow.last().map_or_else(BigUint::one, |v| v.mul_u64(q));
        q_pow.push(next);
    }

    let mut binom = BigUint::one();
    let mut terms = Vec::with_capacity(n_usize + 1);
    for k in 0..=n_usize {
        if k > 0 {
            let scaled = binom.mul_u64((n_usize - k + 1) as u64);
            let (q_next, rem) = scaled.div_rem_u64(k as u64);
            debug_assert_eq!(rem, 0, "binomial recurrence division is always exact");
            binom = q_next;
        }
        let term = binom.mul(&p_pow[k]).mul(&q_pow[n_usize - k]);
        terms.push(term);
    }
    (terms, den)
}

/// Exact PMF `P[Binomial(n, p) == k]`.
#[must_use]
pub fn exact_pmf(n: u32, p: ExactProb, k: u32) -> ExactRatio {
    if k > n {
        return ExactRatio {
            num: BigUint::zero(),
            den: BigUint::one(),
        };
    }
    let (terms, den) = pmf_numerators_and_den(n, p);
    ExactRatio {
        num: terms[k as usize].clone(),
        den,
    }
}

/// Exact upper tail `P[Binomial(n, p) > c]`.
#[must_use]
pub fn exact_upper_tail(n: u32, p: ExactProb, c: u32) -> ExactRatio {
    if c >= n {
        return ExactRatio {
            num: BigUint::zero(),
            den: BigUint::one(),
        };
    }
    let (terms, den) = pmf_numerators_and_den(n, p);
    let mut sum = BigUint::zero();
    for term in &terms[(c as usize + 1)..] {
        sum.add_assign(term);
    }
    ExactRatio { num: sum, den }
}

/// Exact cumulative lower-or-equal tail `P[Binomial(n, p) <= c]`.
#[must_use]
pub fn exact_le_tail(n: u32, p: ExactProb, c: u32) -> ExactRatio {
    if c >= n {
        return ExactRatio {
            num: BigUint::one(),
            den: BigUint::one(),
        };
    }
    let (terms, den) = pmf_numerators_and_den(n, p);
    let mut sum = BigUint::zero();
    for term in &terms[..=(c as usize)] {
        sum.add_assign(term);
    }
    ExactRatio { num: sum, den }
}

/// Exact strict lower tail `P[Binomial(n, p) < c]`.
#[must_use]
pub fn exact_lower_tail(n: u32, p: ExactProb, c: u32) -> ExactRatio {
    if c == 0 {
        return ExactRatio {
            num: BigUint::zero(),
            den: BigUint::one(),
        };
    }
    exact_le_tail(n, p, c - 1)
}

/// Exact upper-or-equal tail `P[Binomial(n, p) >= c]`.
#[must_use]
pub fn exact_ge_tail(n: u32, p: ExactProb, c: u32) -> ExactRatio {
    if c == 0 {
        return ExactRatio {
            num: BigUint::one(),
            den: BigUint::one(),
        };
    }
    if c > n {
        return ExactRatio {
            num: BigUint::zero(),
            den: BigUint::one(),
        };
    }
    let (terms, den) = pmf_numerators_and_den(n, p);
    let mut sum = BigUint::zero();
    for term in &terms[(c as usize)..] {
        sum.add_assign(term);
    }
    ExactRatio { num: sum, den }
}

/// Exact probability that all `n` independent runs at false-failure rate `rate` pass (`(1 - rate)^n`).
#[must_use]
pub fn exact_all_pass_prob(n: u32, rate: ExactProb) -> ExactRatio {
    exact_pmf(n, rate, 0)
}

/// Honest failure cutoff: smallest `c in 0..=n` with `P[Binomial(n, rate) > c] <= max_gate_error`.
///
/// For `n = 500`, `rate = 0.01`, `max_gate_error = 0.01`, returns `11` (`P[X > 10] = 0.0132 > 0.01`,
/// `P[X > 11] = 0.0052 <= 0.01`).
#[must_use]
pub fn honest_failure_cutoff(n: u32, rate: ExactProb, max_gate_error: ExactProb) -> u32 {
    let (terms, den) = pmf_numerators_and_den(n, rate);
    let rhs = den.mul_u64(max_gate_error.num);
    // Accumulate upper tail from k = n downward: tail_gt[c] = sum_{k=c+1..=n} T_k.
    let mut upper = BigUint::zero();
    let mut best = n;
    for c in (0..=n).rev() {
        if upper.mul_u64(max_gate_error.den) <= rhs {
            best = c;
        } else {
            break;
        }
        upper.add_assign(&terms[c as usize]);
    }
    best
}

/// Planted power detection cutoff: largest `c in 0..=n` with `P[Binomial(n, power) < c] <= max_gate_error`.
///
/// For `n = 200`, `power = 0.90`, `max_gate_error = 0.01`, returns `170` (`P[X < 171] = 0.0163 > 0.01`,
/// `P[X < 170] = 0.0095 <= 0.01`).
#[must_use]
pub fn power_detection_cutoff(n: u32, power: ExactProb, max_gate_error: ExactProb) -> u32 {
    let (terms, den) = pmf_numerators_and_den(n, power);
    let rhs = den.mul_u64(max_gate_error.num);
    // Accumulate strict lower tail from k = 0 upward: tail_lt[c] = sum_{k=0..c} T_k.
    let mut lower = BigUint::zero();
    let mut best = 0_u32;
    for c in 0..=n {
        if lower.mul_u64(max_gate_error.den) <= rhs {
            best = c;
        } else {
            break;
        }
        lower.add_assign(&terms[c as usize]);
    }
    best
}

/// Deterministic count oracle for OC-envelope acceptance rules (BD-505.02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountOracle;

impl CountOracle {
    /// Honest arm passes iff observed failures `<= max_honest_failures`.
    #[must_use]
    pub const fn accept_honest_failures(observed_failures: u32, max_honest_failures: u32) -> bool {
        observed_failures <= max_honest_failures
    }

    /// Planted arm is detected iff observed detections `>= min_planted_detections`.
    #[must_use]
    pub const fn accept_planted_detections(
        observed_detections: u32,
        min_planted_detections: u32,
    ) -> bool {
        observed_detections >= min_planted_detections
    }
}

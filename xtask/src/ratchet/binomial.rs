//! Exact binomial operating characteristics for CGR-05's statistical requalification (BD-060.02; plan §48.13, §48.2).
//!
//! A statistical acceptance region "accept at most `c` honest failures over `n` independent seeds" is judged by
//! `P[K > c]` with `K ~ Binomial(n, p)`: at the registered false-failure rate `p0` this is the honest false-rejection
//! probability, and at the named alternative `p1` it is the detection probability. A rate is a decimal `a / 10^m`, so
//! `P[K <= c] = sum_k C(n,k) a^k (10^m - a)^(n-k) / 10^(mn)` is an exact integer sum over an exact power of ten: the
//! tail is an exact decimal, rounded once, at the end, for display. This is the M0 "exact-binomial recomputation inside
//! the CGR-05 test" (§48.13); BD-505's CGR-80 driver generalizes it at M1.

use super::bignum::{BigUint, Dec};

/// Largest seed count the exact sum accepts (an implementation bound: the sum is over `n * m` decimal digits).
pub const MAX_SEEDS: u32 = 10_000;
/// Largest number of decimal places in a rate.
pub const MAX_RATE_PLACES: u32 = 9;

/// A probability `num / 10^places`, strictly between 0 and 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    num: u32,
    places: u32,
}

impl Rate {
    /// A rate from an exact decimal; refuses 0, 1 and above, and more than [`MAX_RATE_PLACES`] places.
    pub fn from_dec(d: &Dec) -> Result<Rate, String> {
        let places = d.scale();
        if places > MAX_RATE_PLACES {
            return Err(format!(
                "rate {d} has more than {MAX_RATE_PLACES} decimal places"
            ));
        }
        if d.is_zero() || *d >= Dec::from_u64(1) {
            return Err(format!("rate {d} is not strictly between 0 and 1"));
        }
        let digits = d.to_fixed(places).replace('.', "");
        let num: u32 = digits
            .trim_start_matches('0')
            .parse()
            .map_err(|_| format!("rate {d} is out of range"))?;
        Ok(Rate { num, places })
    }

    /// The rate as an exact decimal.
    #[must_use]
    pub fn to_dec(self) -> Dec {
        Dec::new(BigUint::from_u64(u64::from(self.num)), self.places)
    }
}

/// `P[K > c]` for `K ~ Binomial(n, p)`, exactly.
pub fn upper_tail(n: u32, p: Rate, c: u64) -> Result<Dec, String> {
    if n == 0 || n > MAX_SEEDS {
        return Err(format!("seed count {n} is outside 1..={MAX_SEEDS}"));
    }
    let scale = n
        .checked_mul(p.places)
        .ok_or_else(|| "seed count times rate places overflows".to_owned())?;
    if c >= u64::from(n) {
        return Ok(Dec::new(BigUint::zero(), scale));
    }
    let den = 10u32.pow(p.places);
    let q = den - p.num;
    // T_0 = q^n; T_{k+1} = T_k * (n-k) * a / ((k+1) * q), every division exact.
    let mut term = BigUint::pow_small(q, n);
    let mut cdf = term.clone();
    for k in 0..u32::try_from(c).unwrap_or(u32::MAX) {
        term.mul_small(n - k);
        term.mul_small(p.num);
        let r1 = term.div_small(k + 1);
        let r2 = term.div_small(q);
        if r1 != 0 || r2 != 0 {
            return Err("internal: inexact binomial recurrence".to_owned());
        }
        cdf.add(&term);
    }
    let mut total = BigUint::from_u64(1);
    total.mul_pow10(scale);
    let tail = total
        .checked_sub(&cdf)
        .ok_or_else(|| "internal: binomial CDF above 1".to_owned())?;
    Ok(Dec::new(tail, scale))
}

/// A region's recomputed operating characteristics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recomputed {
    /// `P[K > c | n, p0]`: the honest false-rejection probability.
    pub false_rejection: Dec,
    /// `P[K > c | n, p1]`: the detection probability at the named alternative, when one is registered.
    pub detection: Option<Dec>,
}

/// Recompute a region's OC at the null rate and (when given) the alternative.
pub fn recompute(
    seeds: u32,
    accept_max: u64,
    null: Rate,
    alternative: Option<Rate>,
) -> Result<Recomputed, String> {
    Ok(Recomputed {
        false_rejection: upper_tail(seeds, null, accept_max)?,
        detection: alternative
            .map(|a| upper_tail(seeds, a, accept_max))
            .transpose()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(s: &str) -> Rate {
        Rate::from_dec(&Dec::parse(s).expect(s)).expect(s)
    }

    #[test]
    fn small_cases_match_hand_sums() {
        // n = 2, p = 0.5: P[K > 0] = 3/4, P[K > 1] = 1/4, P[K > 2] = 0.
        assert_eq!(
            upper_tail(2, rate("0.5"), 0).unwrap(),
            Dec::parse("0.75").unwrap()
        );
        assert_eq!(
            upper_tail(2, rate("0.5"), 1).unwrap(),
            Dec::parse("0.25").unwrap()
        );
        assert!(upper_tail(2, rate("0.5"), 2).unwrap().is_zero());
        // n = 3, p = 0.1: P[K > 0] = 1 - 0.9^3 = 0.271.
        assert_eq!(
            upper_tail(3, rate("0.1"), 0).unwrap(),
            Dec::parse("0.271").unwrap()
        );
    }

    #[test]
    fn rates_outside_the_open_unit_interval_are_refused() {
        for bad in ["0", "1", "1.5", "0.0000000001"] {
            assert!(Rate::from_dec(&Dec::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert!(upper_tail(0, rate("0.5"), 0).is_err());
        assert!(upper_tail(MAX_SEEDS + 1, rate("0.5"), 0).is_err());
    }
}

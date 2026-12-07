//! Finite-slab heat-content solution for a uniform initial concentration.
//!
//! With c(0,t)=0 and dc/dx(L,t)=0, the retained fraction at q=D*t/L^2 is
//! S(q) = 8/pi^2 sum_{n>=0} exp(-(2n+1)^2*pi^2*q/4)/(2n+1)^2.
//! The positive eigenfunction series and an alternating-image bound cover
//! complementary numerical regimes. Both include their omitted tails.

use fchem_elements::Result;
use fs_ivl::Interval;

use crate::domain;

const CROSSOVER: f64 = 1.0 / 64.0;
const MAX_TERMS: usize = 64;
const TAIL_TARGET: f64 = 1e-18;

fn probability(value: Interval) -> Result<Interval> {
    if !value.lo().is_finite() || !value.hi().is_finite() || value.lo() > 1.0 || value.hi() < 0.0 {
        return Err(domain(
            "finite-slab evaluation has no finite probability enclosure",
            "Use finite supported geometry, diffusivity and time scales.",
        ));
    }
    // Intersect with an analytic property of this PDE solution. This is not
    // a cap applied to the semi-infinite law after it exhausts the inventory.
    Ok(Interval::new(value.lo().max(0.0), value.hi().min(1.0)))
}

fn decay(depth: Interval) -> Result<Interval> {
    fs_ivl::decay::exp_neg(depth).ok_or_else(|| {
        domain(
            "finite-slab exponential has no finite nonnegative argument enclosure",
            "Use finite supported Fourier numbers.",
        )
    })
}

fn at(q: f64) -> Result<(Interval, Interval)> {
    let zero = Interval::point(0.0);
    let one = Interval::point(1.0);
    if q == 0.0 {
        return Ok((zero, one));
    }
    let pi = Interval::new(
        core::f64::consts::PI.next_down(),
        core::f64::consts::PI.next_up(),
    );
    let fourier = Interval::point(q);
    if q < CROSSOVER {
        // Jacobi's transform gives
        // F'(q) = [1 + 2 sum_{k>=1} (-1)^k exp(-k^2/q)]/sqrt(pi*q).
        // The integrated image terms decrease in magnitude. Thus, with
        // F0=2*sqrt(q/pi), 0 <= F0-F <= 2*F0*exp(-1/q).
        // This avoids subtracting nearly equal values in 1-S at early times.
        let leading = Interval::point(2.0) * (fourier / pi).sqrt();
        let correction = Interval::point(2.0) * leading * decay(one / fourier)?;
        let release = probability(Interval::new(
            (leading - Interval::new(0.0, correction.hi())).lo(),
            leading.hi(),
        ))?;
        return Ok((release, probability(one - release)?));
    }

    let pi_squared = pi * pi;
    let exponent = pi_squared * fourier / Interval::point(4.0);
    let coefficient = Interval::point(8.0) / pi_squared;
    let mut sum = zero;
    for n in 0..MAX_TERMS {
        // Small integer squares are exactly representable in binary64.
        let odd = (2 * n + 1) as f64;
        let square = Interval::point(odd * odd);
        sum = sum + decay(exponent * square)? / square;
        let next_odd = (2 * n + 3) as f64;
        // All omitted coefficients are positive and their sum is <=1,
        // because the full coefficient sum 8/pi^2 sum 1/(2n+1)^2 is 1.
        // Their exponentials are bounded by the first omitted exponential.
        let tail = decay(exponent * Interval::point(next_odd * next_odd))?;
        if tail.hi() <= TAIL_TARGET {
            let retained = probability(coefficient * sum + Interval::new(0.0, tail.hi()))?;
            return Ok((probability(one - retained)?, retained));
        }
    }
    Err(domain(
        "finite-slab series did not reach its bounded numerical tail target",
        "Use supported finite input scales; no unconverged point estimate is returned.",
    ))
}

/// The maximum principle makes release increasing and retention decreasing
/// in D*t/L^2. Evaluate support endpoints without losing the immobile endpoint
/// or the small positive retained tail near saturation.
pub(super) fn fractions(fourier: Interval) -> Result<(Interval, Interval)> {
    if !fourier.lo().is_finite() || !fourier.hi().is_finite() || fourier.lo() < 0.0 {
        return Err(domain(
            "finite-slab transport requires finite nonnegative Fourier support",
            "Supply nonnegative mutual diffusivity and elapsed time with positive film thickness.",
        ));
    }
    let lower = at(fourier.lo())?;
    if fourier.lo() == fourier.hi() {
        return Ok(lower);
    }
    let upper = at(fourier.hi())?;
    Ok((
        Interval::new(lower.0.lo(), upper.0.hi()),
        Interval::new(upper.1.lo(), lower.1.hi()),
    ))
}

//! Flory–Stockmayer threshold, retaining its exact rational squared conversion.

use fchem_elements::{Rational, Result};
use fs_ivl::Interval;

use crate::NetworkInput;

/// A conditional ideal-model threshold for the declared family A.
/// The squared threshold and root are absent when the input cannot branch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GelPoint {
    pub radicand: Option<Rational>,
    pub root: Option<Interval>,
    pub exact_root: Option<Rational>,
    pub maximum_conversion_a: Rational,
    /// Whether the threshold itself can be attained before either family is exhausted.
    /// Positive gel requires conversion strictly above the threshold.
    pub reachable: bool,
}

/// Enclose an exact rational without treating rounded integer casts as exact.
/// Every i128 value is finite in binary64. Neighbouring floating-point values
/// enclose each cast, and outward interval division encloses their ratio.
pub fn rational_enclosure(value: Rational) -> Interval {
    if value.is_zero() {
        return Interval::point(0.0);
    }
    let n = value.numerator() as f64;
    let d = value.denominator() as f64;
    Interval::new(fs_math::next_down(n), fs_math::next_up(n))
        / Interval::new(fs_math::next_down(d), fs_math::next_up(d))
}

pub fn gel_point(input: &NetworkInput) -> Result<GelPoint> {
    let maximum_conversion_a = Rational::ONE.min(Rational::ONE.checked_div(input.ratio_a_to_b())?);
    let a = input.side_a().group_average().checked_sub(Rational::ONE)?;
    let b = input.side_b().group_average().checked_sub(Rational::ONE)?;
    let branching = input.ratio_a_to_b().checked_mul(a)?.checked_mul(b)?;
    if branching.is_zero() {
        return Ok(GelPoint {
            radicand: None,
            root: None,
            exact_root: None,
            maximum_conversion_a,
            reachable: false,
        });
    }
    let radicand = Rational::ONE.checked_div(branching)?;
    let n = radicand.numerator() as u128;
    let d = radicand.denominator() as u128;
    let n_root = n.isqrt();
    let d_root = d.isqrt();
    let exact_root = if n_root * n_root == n && d_root * d_root == d {
        Some(Rational::new(n_root as i128, d_root as i128)?)
    } else {
        None
    };
    let root = match exact_root {
        Some(value) => rational_enclosure(value),
        None => rational_enclosure(radicand).sqrt(),
    };
    let reachable = radicand <= maximum_conversion_a.checked_mul(maximum_conversion_a)?;
    Ok(GelPoint {
        radicand: Some(radicand),
        root: Some(root),
        exact_root,
        maximum_conversion_a,
        reachable,
    })
}

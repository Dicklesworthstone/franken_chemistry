//! Tangent-plane distance of a Flory-Huggins mixture, enclosed at one exact trial composition.
//!
//! A feed `a` is stable as a single phase exactly when `TPD(x) = g(x) - g(a) - grad g(a).(x - a)` is nonnegative at
//! every composition `x` (Baker, Pierce and Luks 1982; Michelsen 1982). So one `x` whose enclosure lies below zero
//! proves the feed unstable, whoever proposed `x`. This module only evaluates; it holds no search.
//!
//! For `g = sum_i x_i ln(x_i) / N_i + sum_{i<j} chi_ij x_i x_j` and `d = x - a`, expanding the definition gives
//!
//! ```text
//! TPD(x) = sum_i (x_i ln(x_i / a_i) - x_i + a_i) / N_i + sum_{i<j} chi_ij d_i d_j
//! ```
//!
//! Each entropy term is nonnegative and equals `a_i / N_i` at `x_i = 0`, so the simplex boundary needs no limit. The
//! enclosure bounds the arithmetic for this `g`. It says nothing about whether Flory-Huggins, or the supplied `N` and
//! `chi`, describe a real mixture: a result built on it stays `Estimated`.

use super::{Interval, interval_enclosure, rational_enclosure};
use crate::{Rational, RationalInterval, Refusal, RefusalCode, Result};

fn invalid(reason: &str, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, repair)
}

/// Volume fractions in `[0, 1]` that sum to exactly one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition(Vec<Rational>);

impl Composition {
    pub fn new(fractions: Vec<Rational>) -> Result<Self> {
        let mut total = Rational::ZERO;
        for &x in &fractions {
            if x.is_negative() {
                return Err(invalid(
                    "a volume fraction is negative",
                    "Supply nonnegative volume fractions.",
                ));
            }
            total = total.checked_add(x)?;
        }
        if total != Rational::ONE {
            return Err(invalid(
                "the volume fractions do not sum to one",
                "Supply exact fractions that sum to one.",
            ));
        }
        Ok(Self(fractions))
    }

    pub fn fractions(&self) -> &[Rational] {
        &self.0
    }
}

/// Relative segment counts `N_i` and pair interactions `chi_ij`, each a closed range.
#[derive(Clone, Debug)]
pub struct FloryHuggins {
    segments: Vec<Interval>,
    chi: Vec<Interval>,
}

impl FloryHuggins {
    /// `chi` lists the pairs `(0,1), (0,2), ..., (1,2), ...` in that order.
    pub fn new(segments: &[RationalInterval], chi: &[RationalInterval]) -> Result<Self> {
        let m = segments.len();
        if m < 2
            || chi.len() != m * (m - 1) / 2
            || segments.iter().any(|n| n.lo() <= Rational::ZERO)
        {
            return Err(invalid(
                "a mixture needs two or more positive segment counts and one interaction per pair",
                "Supply N_i > 0 for each component and chi_ij for each pair i < j.",
            ));
        }
        Ok(Self {
            segments: segments.iter().map(|&n| interval_enclosure(n)).collect(),
            chi: chi.iter().map(|&x| interval_enclosure(x)).collect(),
        })
    }

    /// The enclosed segment count of each component.
    pub fn segments(&self) -> &[Interval] {
        &self.segments
    }

    /// The enclosed interaction of two distinct components, in either order. Panics when `i == j` or out of range.
    pub fn chi(&self, i: usize, j: usize) -> Interval {
        let (i, j, m) = (i.min(j), i.max(j), self.segments.len());
        assert!(i < j && j < m, "chi needs two distinct components");
        self.chi[i * (2 * m - i - 1) / 2 + (j - i - 1)]
    }

    /// Enclose `TPD(trial)` for this feed, over every `N` and `chi` in the declared ranges. An upper bound below zero
    /// proves the feed unstable in this model; no other outcome proves anything.
    pub fn tangent_plane_distance(
        &self,
        feed: &Composition,
        trial: &Composition,
    ) -> Result<Interval> {
        let m = self.segments.len();
        if feed.0.len() != m || trial.0.len() != m || feed.0.iter().any(|a| a.is_zero()) {
            return Err(invalid(
                "the feed and trial need one fraction per component, and every feed fraction must be positive",
                "Remove a component the feed does not contain, with its interactions.",
            ));
        }
        let mut total = Interval::point(0.0);
        let mut steps = Vec::with_capacity(m);
        for ((&a, &x), &n) in feed.0.iter().zip(&trial.0).zip(&self.segments) {
            let step = rational_enclosure(x.checked_sub(a)?);
            let term = if x.is_zero() {
                rational_enclosure(a)
            } else {
                let ratio = rational_enclosure(x.checked_div(a)?);
                // `fs_math::det::ln`, rounded outward.
                rational_enclosure(x) * Interval::ln(ratio) - step
            };
            total = total + term / n;
            steps.push(step);
        }
        for i in 0..m {
            for j in i + 1..m {
                total = total + self.chi(i, j) * steps[i] * steps[j];
            }
        }
        Ok(total)
    }
}

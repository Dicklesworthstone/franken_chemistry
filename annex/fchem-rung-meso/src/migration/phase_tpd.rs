//! Global phase stability of a binary or ternary Flory-Huggins feed.
//!
//! A local check asks whether the mixing energy is convex at the feed. Between the binodal and the spinodal it is, yet
//! the feed still lowers its energy by splitting. This search covers the whole composition simplex with boxes and ends
//! in one of three ways: a trial phase that [`FloryHuggins::tangent_plane_distance`] proves lies below the tangent
//! plane, a proof that none exists, or `FCHEM-CLM-BOUND-UNPROVEN`. At a critical point or on the binodal the distance
//! touches zero away from the feed, so neither proof exists and the search refuses.
//!
//! The proofs concern the declared `g`, segment counts and interactions. They are conditional model results
//! (`Estimated`), never evidence that a formulation is miscible.

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::enclosure::{Interval, rational_enclosure};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use std::collections::VecDeque;

/// The most boxes one query may examine.
pub const MAX_BOXES: usize = 8_192;
/// Corners stay exact in binary64: every width is a power of two no smaller than this.
const MIN_WIDTH: f64 = 1.0 / (1_u64 << 48) as f64;

/// The curvature of the mixing energy at the feed, along composition changes that keep the sum at one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalCurvature {
    /// Proved nonnegative in every direction. A local check would call this feed stable.
    Convex,
    /// Proved negative in some direction: the feed lies inside the spinodal.
    Spinodal,
    /// The declared ranges do not settle the sign.
    Unresolved,
}

/// What the search proved.
#[derive(Clone, Debug)]
pub enum PhaseStabilityVerdict {
    /// The feed splits: `trial` lies below its tangent plane.
    CertifiedUnstable {
        trial: Composition,
        distance: Interval,
    },
    /// No composition lies below the feed's tangent plane.
    CertifiedGloballyStable,
}

/// A proved verdict with the local check beside it.
#[derive(Clone, Debug)]
pub struct PhaseStability {
    verdict: PhaseStabilityVerdict,
    curvature: LocalCurvature,
    boxes_checked: usize,
}

impl PhaseStability {
    pub fn verdict(&self) -> &PhaseStabilityVerdict {
        &self.verdict
    }

    pub fn curvature(&self) -> LocalCurvature {
        self.curvature
    }

    pub fn boxes_checked(&self) -> usize {
        self.boxes_checked
    }

    /// Whether an ordinary diffusion transient may start from this feed (G-RUNG-51): inside the spinodal it may not.
    pub fn require_downhill_transport(&self) -> Result<()> {
        if self.curvature == LocalCurvature::Spinodal {
            return Err(Refusal::new(
                RefusalCode::SpinodalUnregularized,
                "the feed lies inside the spinodal of the declared mixing energy, where diffusion runs uphill",
                "Use an admitted regularized chemical-potential model, or a feed outside the spinodal.",
            ));
        }
        Ok(())
    }
}

/// Decide the global stability of `feed` within `max_boxes` (at most [`MAX_BOXES`]).
pub fn phase_stability(
    model: &FloryHuggins,
    feed: &Composition,
    max_boxes: usize,
) -> Result<PhaseStability> {
    let m = model.segments().len();
    if !(2..=3).contains(&m) || max_boxes == 0 || max_boxes > MAX_BOXES {
        return Err(crate::domain(
            format!("the stability search takes 2 or 3 components and 1 to {MAX_BOXES} boxes"),
            "Reduce the mixture to its active components and keep the box budget in range.",
        ));
    }
    // Also refuses a feed of the wrong length or with an absent component.
    model.tangent_plane_distance(feed, feed)?;
    let a: Vec<Interval> = feed
        .fractions()
        .iter()
        .map(|&x| rational_enclosure(x))
        .collect();
    let curvature = Form::new(model, &a).sign();
    let done = |verdict, boxes_checked| PhaseStability {
        verdict,
        curvature,
        boxes_checked,
    };

    let mut queue = VecDeque::from([Cell {
        lo: vec![0.0; m - 1],
        width: vec![1.0; m - 1],
    }]);
    let mut checked = 0;
    while let Some(cell) = queue.pop_front() {
        if checked == max_boxes {
            return Err(unproven(
                format!("{max_boxes} boxes were examined"),
                curvature,
            ));
        }
        checked += 1;
        let Some(bounds) = cell.bounds() else {
            continue;
        };
        // Below, `form` bounds the curvature everywhere under this box's upper corner.
        let upper: Vec<Interval> = bounds
            .iter()
            .zip(&a)
            .map(|(b, a)| Interval::point(b.hi().max(a.hi())))
            .collect();
        if Form::new(model, &upper).sign() == LocalCurvature::Convex
            || lower_bound(model, &a, &bounds) >= 0.0
        {
            continue;
        }
        if let Some(trial) = cell.centre()? {
            let distance = model.tangent_plane_distance(feed, &trial)?;
            if distance.hi() < 0.0 {
                return Ok(done(
                    PhaseStabilityVerdict::CertifiedUnstable { trial, distance },
                    checked,
                ));
            }
            if centred_bound(model, &a, &bounds, &trial, distance, &cell.width) >= 0.0 {
                continue;
            }
        }
        let Some(halves) = cell.split() else {
            return Err(unproven(
                "a box reached the smallest width".to_owned(),
                curvature,
            ));
        };
        queue.extend(halves);
    }
    Ok(done(
        PhaseStabilityVerdict::CertifiedGloballyStable,
        checked,
    ))
}

fn unproven(stopped: String, curvature: LocalCurvature) -> Refusal {
    Refusal::new(
        RefusalCode::BoundUnproven,
        format!(
            "global phase stability is undecided: {stopped} without a proof; local curvature is {curvature:?}"
        ),
        "Narrow the segment-count and interaction ranges, or move the feed away from the binodal or critical point.",
    )
}

/// A box in the first `m - 1` fractions. Every corner is a multiple of [`MIN_WIDTH`] in `[0, 1]`, so the sums and
/// differences below are exact in binary64.
struct Cell {
    lo: Vec<f64>,
    width: Vec<f64>,
}

impl Cell {
    /// Each component's range inside the box, the last being one minus the rest. `None` when no composition fits.
    fn bounds(&self) -> Option<Vec<Interval>> {
        let least: f64 = self.lo.iter().sum();
        let most: f64 = least + self.width.iter().sum::<f64>();
        if least > 1.0 {
            return None;
        }
        let free = self
            .lo
            .iter()
            .zip(&self.width)
            .map(|(&lo, &w)| Interval::new(lo, lo + w));
        Some(
            free.chain([Interval::new((1.0 - most).max(0.0), 1.0 - least)])
                .collect(),
        )
    }

    /// The box's centre, when it is a composition.
    fn centre(&self) -> Result<Option<Composition>> {
        let mut last = Rational::ONE;
        let mut fractions = Vec::with_capacity(self.lo.len() + 1);
        for (&lo, &w) in self.lo.iter().zip(&self.width) {
            let x = Rational::from_f64_exact(lo + w / 2.0)?;
            last = last.checked_sub(x)?;
            fractions.push(x);
        }
        if last <= Rational::ZERO {
            return Ok(None);
        }
        fractions.push(last);
        Composition::new(fractions).map(Some)
    }

    /// Halve the widest side.
    fn split(&self) -> Option<[Cell; 2]> {
        let mut k = 0;
        for i in 1..self.width.len() {
            if self.width[i] > self.width[k] {
                k = i;
            }
        }
        // The centre of a child lies half a child's width from its corner.
        if self.width[k] <= 4.0 * MIN_WIDTH {
            return None;
        }
        let mut width = self.width.clone();
        width[k] /= 2.0;
        let mut upper = self.lo.clone();
        upper[k] += width[k];
        Some([
            Cell {
                lo: self.lo.clone(),
                width: width.clone(),
            },
            Cell { lo: upper, width },
        ])
    }
}

/// The quadratic form `sum_i d_i^2 / (N_i u_i) + 2 sum_{i<j} chi_ij d_i d_j` on changes that sum to zero, written in
/// the first `m - 1` of them. At `u = a` it is the Hessian at the feed. With `u_i` no smaller than `a_i` or any `x_i`
/// in a box, half of it bounds the tangent-plane distance from below there, because
/// `x ln(x/a) - x + a >= (x - a)^2 / (2 max(x, a))`.
struct Form {
    first: Interval,
    /// `(second diagonal entry, off-diagonal entry)` for a ternary.
    rest: Option<(Interval, Interval)>,
}

impl Form {
    fn new(model: &FloryHuggins, u: &[Interval]) -> Self {
        let last = u.len() - 1;
        let weight = |i: usize| Interval::point(1.0) / (model.segments()[i] * u[i]);
        let diagonal =
            |i: usize| weight(i) + weight(last) - Interval::point(2.0) * model.chi(i, last);
        Self {
            first: diagonal(0),
            rest: (last == 2).then(|| {
                (
                    diagonal(1),
                    weight(2) + model.chi(0, 1) - model.chi(0, 2) - model.chi(1, 2),
                )
            }),
        }
    }

    fn sign(&self) -> LocalCurvature {
        let mut minors = vec![self.first];
        if let Some((second, cross)) = self.rest {
            let cross = cross.abs();
            minors.extend([second, self.first * second - cross * cross]);
        }
        if minors.iter().all(|x| x.lo() >= 0.0) {
            LocalCurvature::Convex
        } else if minors.iter().any(|x| x.hi() < 0.0) {
            LocalCurvature::Spinodal
        } else {
            LocalCurvature::Unresolved
        }
    }

    /// A lower bound of half the form over `|d_i| <= r_i`.
    fn least_half(&self, r: &[Interval]) -> Interval {
        if self.sign() == LocalCurvature::Convex {
            return Interval::point(0.0);
        }
        let negative = |x: Interval| Interval::point(x.lo().min(0.0));
        let mut least = negative(self.first) * r[0] * r[0];
        if let Some((second, cross)) = self.rest {
            least = least + negative(second) * r[1] * r[1]
                - Interval::point(2.0 * cross.abs().hi()) * r[0] * r[1];
        }
        least * Interval::point(0.5)
    }
}

/// Bound the distance over a box term by term. An entropy term is convex in `x_i` with its zero at `a_i`, so its least
/// value is at the box end nearest the feed.
fn lower_bound(model: &FloryHuggins, a: &[Interval], bounds: &[Interval]) -> f64 {
    let mut total = Interval::point(0.0);
    for ((&a, b), &n) in a.iter().zip(bounds).zip(model.segments()) {
        let nearest = if b.hi() < a.lo() {
            b.hi()
        } else if b.lo() > a.hi() {
            b.lo()
        } else {
            continue;
        };
        let x = Interval::point(nearest);
        let entropy = if nearest == 0.0 {
            a
        } else {
            x * (x / a).ln() - x + a
        };
        total = total + entropy / n;
    }
    for i in 0..a.len() {
        for j in i + 1..a.len() {
            total = total + model.chi(i, j) * (bounds[i] - a[i]) * (bounds[j] - a[j]);
        }
    }
    total.lo()
}

/// Bound the distance over a box from its value and slope at the centre `c`. Every entropy term lies above its tangent
/// at `c` by at least `(x_i - c_i)^2 / (2 N_i u_i)`, so only the form's negative part is lost.
fn centred_bound(
    model: &FloryHuggins,
    a: &[Interval],
    bounds: &[Interval],
    centre: &Composition,
    at_centre: Interval,
    width: &[f64],
) -> f64 {
    let c: Vec<Interval> = centre
        .fractions()
        .iter()
        .map(|&x| rational_enclosure(x))
        .collect();
    let slope = |i: usize| {
        let entropy = (c[i] / a[i]).ln() / model.segments()[i];
        (0..a.len())
            .filter(|&j| j != i)
            .fold(entropy, |total, j| total + model.chi(i, j) * (c[j] - a[j]))
    };
    let last = slope(a.len() - 1);
    let radius: Vec<Interval> = width.iter().map(|&w| Interval::point(w / 2.0)).collect();
    let upper: Vec<Interval> = bounds.iter().map(|b| Interval::point(b.hi())).collect();
    let mut total = at_centre + Form::new(model, &upper).least_half(&radius);
    for (i, &r) in radius.iter().enumerate() {
        total = total - (slope(i) - last).abs() * r;
    }
    total.lo()
}

//! Where do the individual chain lengths go after a split?
//!
//! With one common interaction, equality of the exchange potentials puts
//! every polymer slice on the same exponential tilt. Together with material
//! balance this leaves two unknowns, independent of the number of slices.
//! A strictly enclosed root establishes a common tangent. Separate lower
//! bounds check that no other composition touches it or falls below it.

use std::collections::VecDeque;

use fchem_elements::Result;
use fchem_elements::enclosure::{Interval, rational_enclosure as enclose};
use fchem_polymer::Mwd;
use fchem_rung_network::krawczyk_step;

use super::{MAX_SLICE_BOXES, Solution, Stability, Tangent, domain, unproven};

/// Fractions for one chemical species. All three are by volume.
#[derive(Debug, Clone, Copy)]
pub struct Distribution {
    /// Volume of the species per volume of the polymer-poor phase.
    pub in_poor: Interval,
    /// Volume of the species per volume of the polymer-rich phase.
    pub in_rich: Interval,
    /// Fraction of the original amount of this species in the rich phase.
    pub sent_to_rich: Interval,
}

/// Two distinct phases supporting all compositions of the declared fluid.
#[derive(Debug, Clone)]
pub struct PhasePair {
    /// Fraction of the entire feed volume occupied by the polymer-rich phase.
    pub rich_share: Interval,
    /// Polymer fractions of the poor and rich phases, respectively.
    pub polymer: [Interval; 2],
    pub solvent: Distribution,
    /// Same order as the positive slices in [Stability::chains].
    pub chains: Vec<Distribution>,
    /// Homogeneous feed minus the two phases, in kT per reference site.
    pub energy_decrease: Interval,
    /// Additional composition cells or equal-size bracket probes.
    pub boxes_checked: usize,
}

/// An unresolved split returns a refusal, never a one-phase result.
#[derive(Debug, Clone)]
pub struct SolutionPhases {
    pub stability: Stability,
    /// None only when the original stability check excludes every split.
    pub pair: Option<PhasePair>,
}

impl Solution {
    /// Test stability, then enclose a two-phase equilibrium if the feed splits.
    /// The feed and the supporting-plane proof share one subdivision allowance.
    pub fn phases(self, mwd: &Mwd, max_boxes: usize) -> Result<SolutionPhases> {
        if self.chi.lo() != self.chi.hi() {
            return Err(domain(
                "phase amounts need a single common interaction",
                "Give one chi at the stated conditions, or ask for stability over the range.",
            ));
        }
        let stability = self.stability(mwd, max_boxes)?;
        let pair = if stability.trial.is_some() {
            let budget = max_boxes.min(MAX_SLICE_BOXES / stability.chains.len());
            let feed = Feed {
                p: enclose(self.polymer_volume),
                solvent: enclose(super::ONE.checked_sub(self.polymer_volume)?),
                ns: enclose(self.solvent_segments),
                chi: enclose(self.chi.lo()),
                terms: stability
                    .chains
                    .iter()
                    .map(|c| (enclose(c.volume), enclose(c.segments)))
                    .collect(),
            };
            // Compare the original rationals, never rounded segment counts.
            let equal_sizes =
                matches!(stability.chains.as_slice(), [c] if c.segments == self.solvent_segments);
            Some(feed.resolve(budget - stability.boxes_checked, equal_sizes)?)
        } else {
            None
        };
        Ok(SolutionPhases { stability, pair })
    }
}

struct Feed {
    p: Interval,
    solvent: Interval,
    ns: Interval,
    chi: Interval,
    terms: Vec<(Interval, Interval)>,
}

type Pair = [Interval; 2];

struct System {
    residual: Pair,
    jacobian: [Pair; 2],
    gap: Interval,
}

fn point(x: f64) -> Interval {
    Interval::point(x)
}

/// t = log(y_i / x_i) / N_i, u = rich share, a_i = feed volume fraction.
/// Solve (1-u) x_i + u y_i = a_i before evaluating either residual.
/// Using exp(-N_i t) avoids an overflowing partition ratio on a long tail.
fn allocation(a: Interval, n: Interval, [t, u]: Pair) -> (Interval, Interval, Interval, Interval) {
    let z = (-n * t).exp();
    let d = u + (point(1.) - u) * z;
    let y = a / d;
    (y * z, y, z, d)
}

impl Feed {
    /// Let x and y be the total polymer fractions and k the log ratio
    /// of solvent fractions divided by the solvent segment count.
    /// Equal exchange potentials require t - k = 2 chi (y-x).
    /// Pressure equality then requires
    /// k + (y-x)/Ns - sum((y_i-x_i)/N_i) + chi (y²-x²) = 0.
    fn system(&self, vars: Pair) -> Option<System> {
        let [t, u] = vars;
        if t.lo() <= 0. || u.lo() <= 0. || u.hi() >= 1. {
            return None;
        }
        let one = point(1.);
        let [mut x, mut y, mut m] = [point(0.); 3];
        let [mut xt, mut yt, mut mt, mut xu, mut yu, mut mu] = [point(0.); 6];
        for &(a, n) in &self.terms {
            let (low, high, z, d) = allocation(a, n, vars);
            let w = low / d;
            let shift = (one - z) / d;
            x = x + low;
            y = y + high;
            m = m + (high - low) / n;
            // Derivatives of x, y and the chain-number difference m.
            xt = xt - n * u * w;
            yt = yt + n * (one - u) * w;
            mt = mt + w;
            xu = xu - shift * low;
            yu = yu - shift * high;
            mu = mu - shift * (high - low) / n;
        }
        let (sx, sy) = (one - x, one - y);
        let gap = y - x;
        if gap.lo() <= 0. || sy.lo() <= 0. || sx.lo() <= 0. {
            return None;
        }
        let k = (sy / sx).ln() / self.ns;
        let twice = self.chi + self.chi;
        let derivative = |dx: Interval, dy: Interval, dm: Interval| {
            let dk = (dx / sx - dy / sy) / self.ns;
            (
                -dk - twice * (dy - dx),
                dk + (dy - dx) / self.ns - dm + twice * (y * dy - x * dx),
            )
        };
        let (ft, gt) = derivative(xt, yt, mt);
        let (fu, gu) = derivative(xu, yu, mu);
        Some(System {
            residual: [
                t - k - twice * gap,
                k + gap / self.ns - m + self.chi * gap * (y + x),
            ],
            jacobian: [[one + ft, fu], [gt, gu]],
            gap,
        })
    }

    /// Damped Newton steps only propose a box. Divide the merit function
    /// by the concentration difference to discourage the trivial t = 0 root.
    fn propose(&self, start: [f64; 2], attempts: &mut usize) -> Option<[f64; 2]> {
        let mut evaluate = |v: [f64; 2]| {
            *attempts = attempts.checked_sub(1)?;
            let [t, u] = v;
            if !(t > 0. && t < 2. * self.chi.hi() && u > 0. && u < 1.) {
                return None;
            }
            let s = self.system(v.map(point))?;
            let [r, q] = s.residual.map(Interval::midpoint);
            let [[a, b], [c, d]] = s.jacobian.map(|row| row.map(Interval::midpoint));
            let det = a * d - b * c;
            let error = r.abs().max(q.abs()) / s.gap.midpoint();
            if det == 0. || !det.is_finite() || !error.is_finite() {
                return None;
            }
            Some((error, [(b * q - r * d) / det, (c * r - a * q) / det]))
        };
        let mut v = start;
        let (mut error, mut step) = evaluate(v)?;
        for _ in 0..24 {
            if error < 1e-13 {
                break;
            }
            // Start backtracking inside the physical region. Otherwise a tiny
            // phase can spend the entire step budget on negative volumes.
            let interior = |x: f64, step: f64, end: f64| {
                if step > 0. {
                    0.95 * (end - x) / step
                } else if step < 0. {
                    -0.95 * x / step
                } else {
                    1.
                }
            };
            let mut factor = 1.0_f64
                .min(interior(v[0], step[0], 2. * self.chi.hi()))
                .min(interior(v[1], step[1], 1.));
            let mut improved = false;
            for _ in 0..14 {
                let next = [v[0] + factor * step[0], v[1] + factor * step[1]];
                if let Some((e, s)) = evaluate(next)
                    && e < error
                {
                    (v, error, step) = (next, e, s);
                    improved = true;
                    break;
                }
                factor *= 0.5;
            }
            if !improved {
                break;
            }
        }
        (error < 1e-8).then_some(v)
    }

    fn certify(&self, [t, u]: [f64; 2]) -> Option<Pair> {
        for r in [1e-10, 1e-8, 1e-6, 1e-12] {
            let dt = r * t;
            let du = r * u.min(1. - u).max(0.001);
            let region = [Interval::new(t - dt, t + dt), Interval::new(u - du, u + du)];
            let Some(whole) = self.system(region) else {
                continue;
            };
            let middle = self.system(region.map(|x| point(x.midpoint())))?;
            // krawczyk_step checks contraction and strict interior inclusion.
            // These are its function at mid(X) and its derivative over X.
            if let Ok((root, _)) = krawczyk_step(region, &|_| middle.residual, &|_| whole.jacobian)
            {
                return Some(root);
            }
        }
        None
    }

    /// A dilute feed may have a tiny rich layer. Starting at u = p can
    /// then miss the basin of the root. Guess x near zero and a solvent
    /// fraction exp(-chi Ns) in the rich layer. The first slope equation
    /// gives t ≈ chi (2y - 1). For fixed t the total rich concentration
    /// falls with u, and is bounded above by p/u. Invert this sum for a
    /// *starting point only*. Neither the guess nor its accuracy is evidence.
    fn dilute_start(&self, attempts: &mut usize) -> Option<[f64; 2]> {
        let p = self.p.midpoint();
        let y = 1. - (-self.chi * self.ns).exp().midpoint();
        if p >= 0.5 || y <= 0.5 || !y.is_finite() {
            return None;
        }
        let t = self.chi.midpoint() * (2. * y - 1.);
        // Charge the exponentials and each pass over all occupied slices.
        const STEPS: usize = 15;
        *attempts = attempts.checked_sub(1 + STEPS)?;
        let terms: Vec<_> = self
            .terms
            .iter()
            .map(|&(a, n)| (a.midpoint(), (-n * point(t)).exp().midpoint()))
            .collect();
        let (mut lo, mut hi) = (0., p / y);
        for _ in 0..STEPS {
            let u = (lo + hi) * 0.5;
            let total: f64 = terms.iter().map(|&(a, z)| a / (u + (1. - u) * z)).sum();
            if total < y {
                hi = u;
            } else {
                lo = u;
            }
        }
        Some([t, hi])
    }

    fn locate(&self) -> Result<Pair> {
        let p = self.p.midpoint();
        let chi = self.chi.midpoint();
        let mut attempts = 1024.min(262_144 / self.terms.len());
        let dilute = self.dilute_start(&mut attempts);
        // Positive tilt at coexistence is below 2 chi. Try an interior
        // value and both directions of asymmetry in the phase volumes.
        let shares = [p, p * 0.5, (1. + p) * 0.5, 2. * p / (1. + p)];
        let count = if dilute.is_some() { 3 } else { 4 };
        let starts = [0.75, 0.5, 0.875, 1., 0.25, 0.125, 1.25, 1.5]
            .into_iter()
            .flat_map(|k| shares.into_iter().take(count).map(move |u| [k * chi, u]));
        for start in dilute.into_iter().chain(starts) {
            if let Some(seed) = self.propose(start, &mut attempts)
                && let Some(root) = self.certify(seed)
            {
                return Ok(root);
            }
        }
        Err(unproven(
            "the feed splits but two distinct phases with a common tangent could not be enclosed",
        ))
    }

    /// Equal segment counts, one chain size. The two strict global minima
    /// are x=(1-d)/2 and y=(1+d)/2. On 0 < x < 1/2 the sign of the free
    /// energy derivative is the sign of chi*N - H(d), where
    /// H(d) = log((1+d)/(1-d))/d = 2 sum_{n>=0} d^(2n)/(2n+1).
    /// H increases strictly from 2 to infinity. The derivative therefore
    /// goes from negative to positive exactly once on this half, and
    /// reflection covers the other half. The common support is horizontal.
    fn equal_sizes(&self, budget: usize) -> Result<(Pair, usize)> {
        let target = self.chi * self.ns;
        if target.lo() <= 2. {
            return Err(unproven(
                "the equal-size split cannot be separated from criticality",
            ));
        }
        let mut gap = Interval::new(0., 1.);
        let mut probes = 0;
        while probes < 64 {
            let m = gap.midpoint();
            if m <= gap.lo() || m >= gap.hi() {
                break;
            }
            if probes == budget {
                return Err(unproven(
                    "the equal-size bracket exhausted the phase budget",
                ));
            }
            probes += 1;
            let d = point(m);
            let residual = ((point(1.) + d) / (point(1.) - d)).ln() / d - target;
            if residual.hi() < 0. {
                gap = Interval::new(m, gap.hi());
            } else if residual.lo() > 0. {
                gap = Interval::new(gap.lo(), m);
            } else {
                // The series gives dH/d(d²) >= 2/3. If the sign is
                // undecided, bound the distance in d² instead of guessing.
                let square = unit(d * d - point(1.5) * residual)?;
                gap = gap
                    .intersect(square.sqrt())
                    .ok_or_else(|| unproven("the equal-size bracket is unresolved"))?;
                break;
            }
        }
        if gap.lo() <= 0. || gap.hi() >= 1. {
            return Err(unproven(
                "the two phase compositions cannot be separated from a limiting value",
            ));
        }
        let share = point(0.5) + (self.p - point(0.5)) / gap;
        if share.lo() <= 0. || share.hi() >= 1. {
            return Err(unproven(
                "the equal-size phases do not strictly bracket this feed",
            ));
        }
        Ok(([self.chi * gap, share], probes))
    }

    fn resolve(&self, budget: usize, equal_sizes: bool) -> Result<PhasePair> {
        let (vars, probes) = if equal_sizes {
            self.equal_sizes(budget)?
        } else {
            (self.locate()?, 0)
        };
        let share = vars[1];
        let mut low = Tangent::empty(self.ns);
        let mut high = Tangent::empty(self.ns);
        let mut chains = Vec::with_capacity(self.terms.len());
        // The energy saved equals the distance of the feed above the
        // common tangent. Evaluate at the rich end to avoid taking logs
        // of tiny concentrations of long chains in the poor phase.
        let entropy = |x: Interval, y: Interval, n: Interval| (x * (x / y).ln() - x + y) / n;
        let mut gain = point(0.);
        for &(a, n) in &self.terms {
            let (x, y, _, d) = allocation(a, n, vars);
            low.push(x, n);
            high.push(y, n);
            gain = gain + entropy(a, y, n);
            chains.push(Distribution {
                in_poor: unit(x)?,
                in_rich: unit(y)?,
                sent_to_rich: unit(share / d)?,
            });
        }
        if low.p.hi() >= self.p.lo() || high.p.lo() <= self.p.hi() || high.solvent.lo() <= 0. {
            return Err(unproven(
                "the phase compositions do not strictly bracket the feed",
            ));
        }
        let solvent = Distribution {
            in_poor: unit(low.solvent)?,
            in_rich: unit(high.solvent)?,
            sent_to_rich: unit(share * high.solvent / self.solvent)?,
        };
        let delta = high.p - self.p;
        gain = gain + entropy(self.solvent, high.solvent, self.ns) - self.chi * delta * delta;
        if gain.lo() <= 0. || !gain.hi().is_finite() {
            return Err(unproven(
                "the finite split did not resolve a positive energy decrease",
            ));
        }
        let boxes_checked = if equal_sizes {
            probes
        } else {
            support_everywhere(&low, &high, self.chi, budget)?
        };
        Ok(PhasePair {
            rich_share: share,
            polymer: [low.p, high.p],
            solvent,
            chains,
            energy_decrease: gain,
            boxes_checked,
        })
    }
}

fn unit(v: Interval) -> Result<Interval> {
    v.intersect(Interval::new(0., 1.))
        .ok_or_else(|| unproven("a phase volume lies outside the unit interval"))
}

impl Tangent {
    fn empty(ns: Interval) -> Self {
        Self {
            p: point(0.),
            solvent: point(1.),
            ns,
            moment: point(0.),
            terms: Vec::new(),
        }
    }

    fn push(&mut self, volume: Interval, segments: Interval) {
        self.terms.push((volume, segments));
        self.p = self.p + volume;
        self.solvent = point(1.) - self.p;
        self.moment = self.moment + volume * segments;
    }
}

/// Both phase tangents coincide at the enclosed root. Near either end
/// use *strict* convexity along the entropy-minimizing path. Elsewhere
/// a strictly positive lower bound excludes every composition in the
/// cell. This also rules out untested phases in a multiphase split.
fn support_everywhere(
    low: &Tangent,
    high: &Tangent,
    chi: Interval,
    budget: usize,
) -> Result<usize> {
    let mut cells = VecDeque::from([(0., 1.)]);
    let mut checked = 0;
    while let Some((lo, hi)) = cells.pop_front() {
        if checked == budget {
            return Err(unproven(
                "a common tangent was found but the global phase check exhausted its box allowance",
            ));
        }
        checked += 1;
        if low.curvature_floor(lo, hi, chi) > 0. || high.curvature_floor(lo, hi, chi) > 0. {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        if mid == lo || mid == hi || hi - lo < 1. / (1_u64 << 47) as f64 {
            return Err(unproven(
                "another composition cannot be separated from the proposed common tangent",
            ));
        }
        let bound = high.support(mid, chi, point(high.tilt(mid)));
        if bound(lo).lo() > 0. && bound(hi).lo() > 0. {
            continue;
        }
        cells.extend([(lo, mid), (mid, hi)]);
    }
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_minimum_can_fail_the_global_check() {
        // The symmetric binary at chi 2.5 has positive curvature here,
        // yet a distant composition has a strictly negative distance.
        let mut anchor = Tangent::empty(point(1.));
        anchor.push(point(0.18), point(1.));
        let chi = point(2.5);
        assert!(anchor.curvature_floor(0.17, 0.19, chi) > 0.);
        assert!(support_everywhere(&anchor, &anchor, chi, 64).is_err());
    }

    #[test]
    fn no_certificate_for_vanishing_volume_or_identical_phases() {
        let feed = Feed {
            p: point(0.5),
            solvent: point(0.5),
            ns: point(1.),
            chi: point(2.5),
            terms: vec![(point(0.5), point(1.))],
        };
        for guess in [[0., 0.5], [1., 0.], [1., 1.], [0.75, 0.25]] {
            assert!(feed.certify(guess).is_none());
        }
    }
}

//! Can different chain lengths in one solvent lower the energy by separating?
//!
//! Every positive GPC slice is a distinct species. All have the same specific
//! volume and the same interaction χ with the solvent. The FW-72 free energy
//! then depends on their *sum* except for the ideal mixing entropy. This permits
//! a global test in one dimension, without replacing the trace by one chain.
//! See docs/implementation/POLYMER_SOLUTION.md for the reduction.
//!
//! This answers a conditional equilibrium question about free, uncrosslinked
//! chains. The optional [phases] calculation checks both ends of a common
//! tangent. No calculation here fits χ or predicts uptake.

pub mod phases;

use std::collections::VecDeque;

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::enclosure::{Interval, rational_enclosure as enclose};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_polymer::{Mwd, MwdBasis, MwdForm};

use super::phase_tpd::{MAX_BOXES, PhaseStabilityVerdict, phase_stability};
use crate::domain;

/// The independent FW-72 trial check stores all distinct component pairs.
pub const MAX_SLICES: usize = 1024;
/// Limit the number of chain visits in the one-dimensional subdivision.
const MAX_SLICE_BOXES: usize = 131_072;
const ONE: Rational = Rational::ONE;
const ZERO: Rational = Rational::ZERO;

/// A common reference volume defines one segment in the polymer and solvent.
#[derive(Clone, Copy, Debug)]
pub struct Solution {
    /// Polymer mass per mole of reference sites.
    pub segment_g_mol: Rational,
    /// Solvent molecular volume divided by that of a reference site.
    pub solvent_segments: Rational,
    /// Polymer fraction of the total volume at the stated conditions.
    pub polymer_volume: Rational,
    /// One common solvent interaction per site. No preference among chains.
    pub chi: RationalInterval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chain {
    pub mass_g_mol: Rational,
    pub segments: Rational,
    pub volume: Rational,
    /// Change in this volume per unit increase in total polymer volume
    /// along the direction of least curvature. These shares sum to one.
    pub mode_share: Rational,
}

/// A composition with strictly negative tangent-plane distance (TPD).
/// This is evidence of instability, never a predicted equilibrium phase.
#[derive(Clone, Debug)]
pub struct Trial {
    /// The solvent first, followed by the positive slices in mass order.
    pub composition: Composition,
    /// Dimensionless, per reference site, for the interaction or interval tested.
    pub distance: Interval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedShape {
    Stable,
    Splits,
    Undecided,
}

#[derive(Clone, Debug)]
pub struct Stability {
    pub chains: Vec<Chain>,
    /// The local threshold, with the length distribution free to change.
    pub spinodal_chi: Rational,
    /// The counterfactual threshold when every chain changes in proportion.
    pub fixed_shape_spinodal_chi: Rational,
    /// Global stability if the chain proportions in every phase must match the feed.
    pub fixed_shape: FixedShape,
    /// Some iff the declared feed splits. None requires a global lower bound.
    pub trial: Option<Trial>,
    pub boxes_checked: usize,
}

/// Bounds on the first loss of global stability at this fixed feed.
/// The lower endpoint is stable. The upper endpoint admits the given
/// strictly negative trial. Neither endpoint identifies coexisting phases.
#[derive(Clone, Debug)]
pub struct SeparationLimit {
    pub stable_through: Rational,
    pub splits_from: Rational,
    pub chains: Vec<Chain>,
    pub spinodal_chi: Rational,
    /// Evaluated at splits_from only.
    pub trial: Trial,
    pub boxes_checked: usize,
    pub bisections: usize,
}

const MAX_BISECTIONS: usize = 32;
const MAX_FULL_TRIALS: usize = 40;

fn unproven(why: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::BoundUnproven,
        why,
        "Narrow the interaction range at the sample temperature or measure phase separation and the chain distributions in both phases.",
    )
}

impl Solution {
    fn chains(self, mwd: &Mwd, nw: Rational) -> Result<Vec<Chain>> {
        let MwdForm::Tabulated { trace, .. } = mwd.form() else {
            return Err(domain(
                "a distribution of chain lengths is required",
                "Supply the calibrated slices. Moments alone do not determine the populations.",
            ));
        };
        let mut rows = Vec::new();
        let mut total = ZERO;
        for (mass, amount) in trace.points().filter(|(_, a)| !a.is_zero()) {
            if rows.len() == MAX_SLICES {
                return Err(unproven(format!(
                    "the complete trial check supports at most {MAX_SLICES} positive slices"
                )));
            }
            let weight = match mwd.basis() {
                MwdBasis::Number => mass.checked_mul(amount)?,
                MwdBasis::Weight => amount,
            };
            total = total.checked_add(weight)?;
            rows.push((mass, weight));
        }
        rows.into_iter()
            .map(|(mass, weight)| {
                let share = weight.checked_div(total)?;
                let segments = mass.checked_div(self.segment_g_mol)?;
                Ok(Chain {
                    mass_g_mol: mass,
                    segments,
                    volume: self.polymer_volume.checked_mul(share)?,
                    mode_share: share.checked_mul(segments)?.checked_div(nw)?,
                })
            })
            .collect()
    }

    /// Check the physical inputs that are independent of the chain distribution.
    /// A client can refuse these before requesting any trace bytes.
    pub fn validate_feed(self) -> Result<()> {
        if self.segment_g_mol <= ZERO {
            return Err(domain(
                "the polymer site mass must be positive",
                "Supply a positive mass in grams per mole of polymer sites.",
            ));
        }
        if self.solvent_segments <= ZERO {
            return Err(domain(
                "the solvent segment count must be positive",
                "Supply the positive solvent molecular volume in the same sites as the polymer.",
            ));
        }
        if self.polymer_volume <= ZERO || self.polymer_volume >= ONE {
            return Err(domain(
                "the feed needs both polymer and solvent",
                "Supply the fraction of volume occupied by the polymer, strictly between zero and one.",
            ));
        }
        Ok(())
    }

    fn prepare(self, mwd: &Mwd, max_boxes: usize) -> Result<Search> {
        self.validate_feed()?;
        if !(1..=MAX_BOXES).contains(&max_boxes) {
            return Err(domain(
                "the search needs a finite box budget",
                &format!("Supply a budget of 1 to {MAX_BOXES} boxes."),
            ));
        }
        let p = self.polymer_volume;
        let nw = mwd.mw().lo().checked_div(self.segment_g_mol)?;
        let nn = mwd.mn().lo().checked_div(self.segment_g_mol)?;
        let chains = self.chains(mwd, nw)?;
        let solvent = ONE.checked_sub(p)?;
        let threshold = |n| -> Result<Rational> {
            ONE.checked_div(p.checked_mul(n)?)?
                .checked_add(ONE.checked_div(solvent.checked_mul(self.solvent_segments)?)?)?
                .checked_div(Rational::integer(2))
        };
        let Some(last) = chains.last() else {
            return Err(domain(
                "the distribution has no occupied slices",
                "Supply a calibrated GPC distribution with positive amounts.",
            ));
        };
        let p_interval = enclose(p);
        Ok(Search {
            nn,
            solvent,
            solvent_segments: self.solvent_segments,
            largest: last.segments.max(self.solvent_segments),
            spinodal_chi: threshold(nw)?,
            fixed_shape_spinodal_chi: threshold(nn)?,
            tangent: Tangent {
                p: p_interval,
                solvent: enclose(solvent),
                ns: enclose(self.solvent_segments),
                moment: p_interval * enclose(nw),
                terms: chains
                    .iter()
                    .map(|c| (enclose(c.volume), enclose(c.segments)))
                    .collect(),
            },
            budget: max_boxes.min(MAX_SLICE_BOXES / chains.len()),
            chains,
            boxes: 0,
            full_trials: 0,
        })
    }

    /// Require one verdict for the full closed χ interval. At every trial the
    /// only χ term in TPD is −χ (q−p)². A split at the low end or stability at
    /// the high end therefore suffices, even if different chains fractionate.
    pub fn stability(self, mwd: &Mwd, max_boxes: usize) -> Result<Stability> {
        let mut search = self.prepare(mwd, max_boxes)?;
        let trial = search.solve(self.chi)?;
        if trial.is_none()
            && self.chi.hi() != self.chi.lo()
            && search
                .solve(RationalInterval::point(self.chi.hi()))?
                .is_some()
        {
            return Err(unproven(format!(
                "the feed is stable at chi {} and splits at chi {}",
                self.chi.lo(),
                self.chi.hi()
            )));
        }
        let fixed_shape = if trial.is_none() {
            // The constrained trials are a subset of the ones just excluded.
            FixedShape::Stable
        } else if search.chains.len() == 1 {
            FixedShape::Splits
        } else {
            self.fixed_shape(search.nn, search.solvent, max_boxes)?
        };
        Ok(Stability {
            chains: search.chains,
            spinodal_chi: search.spinodal_chi,
            fixed_shape_spinodal_chi: search.fixed_shape_spinodal_chi,
            fixed_shape,
            trial,
            boxes_checked: search.boxes,
        })
    }

    /// Locate a transition inside the supplied χ interval. For every trial,
    /// TPD falls with χ by (q−p)² per unit increase. A global proof at lo
    /// therefore holds below lo, and a negative witness at hi holds above hi.
    /// A failed proof at any step supplies neither bound.
    pub fn separation_limit(
        self,
        mwd: &Mwd,
        width: Rational,
        max_boxes: usize,
    ) -> Result<SeparationLimit> {
        let (mut lo, mut hi) = (self.chi.lo(), self.chi.hi());
        if width <= ZERO || lo >= hi {
            return Err(domain(
                "a limit needs a positive absolute width and two distinct chi endpoints",
                "Supply a low and a high common interaction and a positive resolution in the same units.",
            ));
        }
        let mut search = self.prepare(mwd, max_boxes)?;
        if search.solve(RationalInterval::point(lo))?.is_some() {
            return Err(unproven(format!(
                "the feed already splits at lower chi {lo}. Start the search at a smaller interaction"
            )));
        }
        let Some(mut trial) = search.solve(RationalInterval::point(hi))? else {
            return Err(unproven(format!(
                "the feed remains stable at upper chi {hi}. Extend the search to a larger interaction"
            )));
        };
        let mut bisections = 0;
        while hi.checked_sub(lo)? > width {
            if bisections == MAX_BISECTIONS {
                return Err(unproven(format!(
                    "the requested width needs more than {MAX_BISECTIONS} bisections. Use a narrower range or a larger width"
                )));
            }
            let mid = lo.checked_add(hi.checked_sub(lo)?.checked_div(Rational::integer(2))?)?;
            if let Some(witness) = search.solve(RationalInterval::point(mid))? {
                hi = mid;
                trial = witness;
            } else {
                lo = mid;
            }
            bisections += 1;
        }
        Ok(SeparationLimit {
            stable_through: lo,
            splits_from: hi,
            chains: search.chains,
            spinodal_chi: search.spinodal_chi,
            trial,
            boxes_checked: search.boxes,
            bisections,
        })
    }

    /// If every trial changes the polymer amounts proportionally, the entropy
    /// coefficient is Σ wᵢ/Nᵢ = 1/Nn. This *restricted* test is exactly binary.
    fn fixed_shape(self, nn: Rational, solvent: Rational, budget: usize) -> Result<FixedShape> {
        let feed = Composition::new(vec![self.polymer_volume, solvent])?;
        let sizes = [nn, self.solvent_segments].map(RationalInterval::point);
        let model = FloryHuggins::new(&sizes, &[self.chi])?;
        match phase_stability(&model, &feed, budget) {
            Ok(result) => Ok(match result.verdict() {
                PhaseStabilityVerdict::CertifiedGloballyStable => FixedShape::Stable,
                PhaseStabilityVerdict::CertifiedUnstable { .. } => FixedShape::Splits,
            }),
            Err(e) if e.code == RefusalCode::BoundUnproven => Ok(FixedShape::Undecided),
            Err(e) => Err(e),
        }
    }
}

/// Bracket the full minimum over chain proportions at each total polymer fraction.
struct Search {
    nn: Rational,
    solvent_segments: Rational,
    largest: Rational,
    spinodal_chi: Rational,
    fixed_shape_spinodal_chi: Rational,
    chains: Vec<Chain>,
    solvent: Rational,
    tangent: Tangent,
    budget: usize,
    boxes: usize,
    full_trials: usize,
}

/// Anchor for the lower bounds. Either the feed or one end of a common tangent.
struct Tangent {
    p: Interval,
    solvent: Interval,
    ns: Interval,
    moment: Interval,
    /// (volume fraction, segments) for positive slices in increasing size order.
    terms: Vec<(Interval, Interval)>,
}

impl Tangent {
    /// At fixed total q the entropy minimum has yᵢ = aᵢ exp(Nᵢ t) and
    /// Σ yᵢ = q. Its second derivative with respect to q is 1 / Σ Nᵢ yᵢ.
    /// All yᵢ move in the same direction. Along the path from p to any
    /// point in the cell their moment grows by at most Nmax·max(0,hi−p).
    /// A convex path from the anchor cannot end below its tangent.
    fn curvature_floor(&self, lo: f64, hi: f64, chi: Interval) -> f64 {
        let one = Interval::point(1.0);
        let growth = (Interval::point(hi) - self.p).hi().max(0.0);
        let largest = self.terms[self.terms.len() - 1].1;
        let moment = self.moment + largest * Interval::point(growth);
        let solvent = one - Interval::point(lo.min(self.p.lo()));
        (one / moment + one / (self.ns * solvent) - chi - chi).lo()
    }

    /// A proposal only. Even a poor tilt gives a valid support line. The
    /// lower bound and FW-72 witness below never assume convergence here.
    fn tilt(&self, x: f64) -> f64 {
        let mut left = -128.0 / self.terms[0].1.lo();
        let mut right = 128.0 / self.terms[self.terms.len() - 1].1.hi();
        if x < self.p.midpoint() {
            right = 0.0;
        } else {
            left = 0.0;
        }
        for _ in 0..54 {
            let t = (left + right) / 2.0;
            let q: f64 = self
                .terms
                .iter()
                .map(|&(a, n)| a.midpoint() * Interval::point(t * n.midpoint()).exp().midpoint())
                .sum();
            if q < x {
                left = t;
            } else {
                right = t;
            }
        }
        (left + right) / 2.0
    }

    /// Fenchel inequality: for any t, B(y,a)/N ≥ ty − a(exp(Nt)−1)/N,
    /// where B(y,a) = y ln(y/a) − y + a. Sum at a common t and use a
    /// separate solvent tangent through 1−x. After adding −χ(q−p)² the
    /// support is concave for χ ≥ 0. Both endpoints suffice, even at q=0,1.
    fn support(&self, x: f64, chi: Interval, t: Interval) -> impl Fn(f64) -> Interval + '_ {
        let one = Interval::point(1.0);
        let mut cost = Interval::point(0.0);
        for &(a, n) in &self.terms {
            cost = cost + (a / n) * ((n * t).exp() - one);
        }
        let midpoint_solvent = one - Interval::point(x);
        let solvent = self.solvent;
        let slope = (midpoint_solvent / solvent).ln() / self.ns;
        cost = cost + (midpoint_solvent - solvent) / self.ns;
        move |q| {
            let q = Interval::point(q);
            let d = q - self.p;
            q * t + (one - q) * slope - cost - chi * d * d
        }
    }
}

impl Search {
    /// Distribute the proposed total among the chains and round *cumulative*
    /// volume to a common grid. The last boundary is exact, so this supplies
    /// an exact simplex point. FW-72 re-evaluates it without any tilt algebra.
    fn trial(&self, x: f64, t: Interval, range: RationalInterval) -> Result<Option<Trial>> {
        const SCALE: f64 = (1_u64 << 48) as f64;
        let chi = range.lo();
        let weights: Vec<f64> = self
            .tangent
            .terms
            .iter()
            .map(|&(a, n)| (a * (n * t).exp()).midpoint())
            .collect();
        let total: f64 = weights.iter().sum();
        if !total.is_finite() || total <= 0.0 {
            return Ok(None);
        }
        let q = Rational::from_f64_exact(x)?;
        let mut trial = vec![ONE.checked_sub(q)?];
        let mut cumulative = 0.0;
        let mut previous = ZERO;
        for (i, w) in weights.iter().enumerate() {
            cumulative += w;
            let next = if i + 1 == weights.len() {
                q
            } else {
                let rounded = (x * (cumulative / total) * SCALE).round() / SCALE;
                Rational::from_f64_exact(rounded)?.clamp(previous, q)
            };
            trial.push(next.checked_sub(previous)?);
            previous = next;
        }
        let composition = Composition::new(trial)?;
        let mut amounts = vec![self.solvent];
        let mut sizes = vec![RationalInterval::point(self.solvent_segments)];
        for c in &self.chains {
            amounts.push(c.volume);
            sizes.push(RationalInterval::point(c.segments));
        }
        let feed = Composition::new(amounts)?;
        // Component zero is the solvent. Only its pairs interact.
        let n = self.chains.len();
        let mut pairs = vec![RationalInterval::point(ZERO); n * (n + 1) / 2];
        pairs[..n].fill(RationalInterval::point(chi));
        let model = FloryHuggins::new(&sizes, &pairs)?;
        let at_chi = model.tangent_plane_distance(&feed, &composition)?;
        if at_chi.hi() >= 0.0 {
            return Ok(None);
        }
        // The same χ multiplies every solvent pair. Vary it once, preserving
        // that dependence even when some chains gain and others lose volume.
        let delta = enclose(q) - self.tangent.p;
        let end = at_chi - (enclose(range.hi()) - enclose(chi)) * delta * delta;
        let distance = Interval::new(end.lo().min(at_chi.lo()), at_chi.hi());
        Ok(Some(Trial {
            composition,
            distance,
        }))
    }

    fn solve(&mut self, range: RationalInterval) -> Result<Option<Trial>> {
        let chi = range.lo();
        // On the entropy-minimizing path M(q) ≤ Nmax q, where Nmax also
        // includes the solvent. Hence E'' ≥ (1/q + 1/(1−q))/Nmax ≥ 4/Nmax.
        // This proves convexity even at the symmetric critical point. If
        // multiplication overflows, the ordinary search remains available.
        if chi <= ZERO
            || chi
                .checked_mul(self.largest)
                .is_ok_and(|v| v <= Rational::integer(2))
        {
            return Ok(None);
        }
        let interaction = enclose(chi);
        let mut cells = VecDeque::from([(0.0, 1.0)]);
        let mut trials = 0;
        while let Some((lo, hi)) = cells.pop_front() {
            if self.boxes == self.budget {
                return Err(unproven(format!(
                    "the global composition search used all {} boxes without a proof",
                    self.budget
                )));
            }
            self.boxes += 1;
            if self.tangent.curvature_floor(lo, hi, interaction) >= 0.0 {
                continue;
            }
            // All midpoints through this level are exact binary fractions.
            if hi - lo < 1.0 / (1_u64 << 47) as f64 {
                return Err(unproven(
                    "a trial region still touches the tangent within numerical precision",
                ));
            }
            let x = (lo + hi) / 2.0;
            let t = Interval::point(self.tangent.tilt(x));
            let propose = {
                let bound = self.tangent.support(x, interaction, t);
                if bound(lo).lo() >= 0.0 && bound(hi).lo() >= 0.0 {
                    continue;
                }
                bound(x).hi() < 0.0
            };
            if propose {
                // A negative lower bound alone proves nothing. Keep a separate
                // lid on the quadratic-cost, all-pairs witness evaluations.
                if trials == 8 {
                    return Err(unproven(
                        "the trial compositions did not resolve the sign of the full distance",
                    ));
                }
                if self.full_trials == MAX_FULL_TRIALS {
                    return Err(unproven(
                        "the interaction search exhausted its budget of full-composition checks",
                    ));
                }
                trials += 1;
                self.full_trials += 1;
                if let Some(trial) = self.trial(x, t, range)? {
                    return Ok(Some(trial));
                }
            }
            cells.extend([(lo, x), (x, hi)]);
        }
        Ok(None)
    }
}

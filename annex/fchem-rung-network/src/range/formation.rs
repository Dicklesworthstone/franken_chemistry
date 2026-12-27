//! One recipe over all its assays. The gel test is strict, the upper limit on sol is inclusive.
//! Conversion always refers to the scarcer groups, even where the limiting ingredient changes.

use super::{RangedNetwork, SolComparison, SolRange};
use crate::{GroupSide, domain, rational_enclosure};
use fchem_elements::{Rational as Q, RationalInterval as Bounds, Result};
use fs_ivl::Interval;

/// Quantifiers over the input box. Mixed requires both outcomes to be possible.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Coverage {
    All,
    None,
    Mixed,
    Unresolved,
}

/// Within the stated conversion interval, every assay fails through one conversion
/// and every assay passes from another. Either region may be absent or unproved.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct ConversionGuide {
    pub fails_through: Option<Q>,
    pub passes_from: Option<Q>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Formation {
    /// Exact extrema of the two-generation branching factor at full limiting conversion.
    /// At conversion p a positive gel requires p² times this factor to exceed one.
    pub full_branching: Bounds,
    pub gel: Coverage,
    pub sol: SolRange,
    /// Where the result matches the ideal zero-sol foil.
    pub zero_sol: Coverage,
    pub within_limit: Option<Coverage>,
    pub formed: Option<Coverage>,
    pub guide: Option<ConversionGuide>,
}

fn square(x: Q) -> Result<Q> {
    x.checked_mul(x)
}

/// Total equivalents H and onward groups G = Σ eᵢ (fᵢ − 1) of one family.
#[derive(Clone, Copy)]
struct Total {
    h: Q,
    g: Q,
}

impl Total {
    fn add(&mut self, arms: Q, amount: Q) -> Result<()> {
        self.h = self.h.checked_add(amount)?;
        self.g = self.g.checked_add(arms.checked_mul(amount)?)?;
        Ok(())
    }
}

struct Family {
    low: Total,
    high: Q,
    /// Extra equivalents available, sorted by the number of onward groups.
    increments: Vec<(Q, Q)>,
}

impl Family {
    fn new(net: &RangedNetwork, inputs: &[Bounds], side: GroupSide) -> Result<Self> {
        let mut low = Total {
            h: Q::ZERO,
            g: Q::ZERO,
        };
        let mut high = Q::ZERO;
        let mut increments = Vec::new();
        for s in net.species.iter().filter(|s| s.side == side) {
            let mut groups = Bounds::point(s.fixed_eq);
            for &k in &s.eq_per_gram {
                groups = groups.checked_add(inputs[k].checked_mul(Bounds::point(s.mass_g))?)?;
            }
            let arms = Q::integer(i128::from(s.functionality - 1));
            low.add(arms, groups.lo())?;
            high = high.checked_add(groups.hi())?;
            if groups.lo() < groups.hi() {
                increments.push((arms, groups.hi().checked_sub(groups.lo())?));
            }
        }
        increments.sort_unstable();
        Ok(Self {
            low,
            high,
            increments,
        })
    }

    // For given H, use the lowest functionalities first to minimize G.
    // On each straight piece (aH+b)/H² can have an interior maximum only.
    fn least_ratio(&self) -> Result<Q> {
        let mut t = self.low;
        let mut least = t.g.checked_div(square(t.h)?)?;
        for &(arms, amount) in &self.increments {
            t.add(arms, amount)?;
            least = least.min(t.g.checked_div(square(t.h)?)?);
        }
        Ok(least)
    }

    // The greatest G with H <= cap. Fill the highest functionalities first.
    fn most_per_cap(&self, cap: Q) -> Result<Q> {
        let mut t = self.low;
        for &(arms, amount) in self.increments.iter().rev() {
            if t.h == cap {
                break;
            }
            t.add(arms, amount.min(cap.checked_sub(t.h)?))?;
        }
        t.g.checked_div(cap)
    }
}

// At full conversion the branching factor is G_A G_B / max(H_A,H_B)².
// Its minimum is the lesser of two separate minima, each with just one H in the denominator.
// For the maximum, cap BOTH totals at M. The two largest G/M are piecewise affine in 1/M.
// Their product may peak inside a piece, including away from every corner of the assay box.
fn branching(a: &Family, b: &Family) -> Result<Bounds> {
    let least = a
        .least_ratio()?
        .checked_mul(b.low.g)?
        .min(b.least_ratio()?.checked_mul(a.low.g)?);
    let start = a.low.h.max(b.low.h);
    let mut cuts = vec![start];
    for family in [a, b] {
        let mut cap = family.low.h;
        for &(_, amount) in family.increments.iter().rev() {
            cap = cap.checked_add(amount)?;
            if cap > start {
                cuts.push(cap);
            }
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    let (mut x, mut y) = (a.most_per_cap(start)?, b.most_per_cap(start)?);
    let mut greatest = x.checked_mul(y)?;
    for &cap in &cuts[1..] {
        let (u, v) = (a.most_per_cap(cap)?, b.most_per_cap(cap)?);
        greatest = greatest.max(u.checked_mul(v)?);
        if (u > x && v < y) || (u < x && v > y) {
            // Interpolate between the two ends in reciprocal cap. Test the vertex.
            let (dx, dy) = (u.checked_sub(x)?, v.checked_sub(y)?);
            let slope = x.checked_mul(dy)?.checked_add(y.checked_mul(dx)?)?;
            let fall = dx.checked_mul(dy)?.checked_mul(Q::integer(-2))?;
            if slope > Q::ZERO && slope < fall {
                let t = slope.checked_div(fall)?;
                let top = x
                    .checked_add(t.checked_mul(dx)?)?
                    .checked_mul(y.checked_add(t.checked_mul(dy)?)?)?;
                greatest = greatest.max(top);
            }
        }
        (x, y) = (u, v);
    }
    Bounds::new(least, greatest)
}

fn gel_at(full: Bounds, p: Bounds) -> Result<Coverage> {
    if full.hi().checked_mul(square(p.hi())?)? <= Q::ONE {
        Ok(Coverage::None)
    } else if full.lo().checked_mul(square(p.lo())?)? > Q::ONE {
        Ok(Coverage::All)
    } else {
        Ok(Coverage::Mixed)
    }
}

fn constant(w: f64) -> SolRange {
    SolRange {
        bounds: Interval::point(w),
        reached: [w, w],
    }
}

/// At zero allowance, a numerical enclosure near zero cannot establish equality.
/// Every molecule belongs to the ideal gel only at balanced full conversion,
/// with no one-group species and some branching. Otherwise a finite fragment
/// has positive probability (or there is no positive gel at all).
fn no_sol(net: &RangedNetwork, a: &Family, b: &Family) -> Coverage {
    if net.species.iter().any(|s| s.functionality == 1)
        || net.species.iter().all(|s| s.functionality == 2)
        || a.high < b.low.h
        || b.high < a.low.h
    {
        Coverage::None
    } else if a.high == b.low.h && b.high == a.low.h {
        Coverage::All
    } else {
        Coverage::Mixed
    }
}

fn sol_test(sol: SolRange, ceiling: Q, zero: Coverage) -> Coverage {
    if ceiling.is_zero() {
        return zero;
    }
    let limit = rational_enclosure(ceiling);
    if ceiling == Q::ONE || sol.bounds.hi() <= limit.lo() {
        Coverage::All
    } else if sol.bounds.lo() > limit.hi() {
        Coverage::None
    } else if sol.reached[0] <= limit.lo() && sol.reached[1] > limit.hi() {
        Coverage::Mixed
    } else {
        Coverage::Unresolved
    }
}

#[test]
fn a_loose_box_is_no_proof_of_variation() {
    let limit = Q::new(1, 8).unwrap();
    let trial = |reached| {
        let sol = SolRange {
            bounds: Interval::new(0.12, 0.13),
            reached,
        };
        sol_test(sol, limit, Coverage::None)
    };
    // An upper bound on a candidate for the minimum and a lower bound
    // on one for the maximum. Only the last pair proves both sides.
    assert_eq!(trial([0.126, 0.124]), Coverage::Unresolved);
    assert_eq!(trial([0.124, 0.124]), Coverage::Unresolved);
    assert_eq!(trial([0.126, 0.126]), Coverage::Unresolved);
    assert_eq!(trial([0.124, 0.126]), Coverage::Mixed);
}

struct Search {
    solver: SolComparison,
    full: Bounds,
    zero_at_full: Coverage,
}

impl Search {
    fn evaluate(&self, ends: [u32; 2], ceiling: Option<Q>, budget: u32) -> Result<Formation> {
        let c = self.solver.declared[0].conversion;
        let p = Bounds::new(
            self.solver.exact(c, ends[0])?,
            self.solver.exact(c, ends[1])?,
        )?;
        let gel = gel_at(self.full, p)?;
        let zero = match self.zero_at_full {
            _ if p.hi() < Q::ONE => Coverage::None,
            Coverage::All if p.lo() < Q::ONE => Coverage::Mixed,
            other => other,
        };
        let sol = if gel == Coverage::None {
            constant(1.0)
        } else if zero == Coverage::All {
            constant(0.0)
        } else {
            // With fixed assays, increasing conversion only adds links in the
            // ideal random tree. Maximize sol at the bottom, minimize it at the top.
            let mut region = self.solver.everywhere();
            region[c] = [ends[0]; 2];
            let (hi, large) = if gel == Coverage::Mixed {
                (1.0, 1.0)
            } else {
                let high = self
                    .solver
                    .greatest([Some(0), None], &region, Some(1e-6), budget);
                (high.bound.min(1.0), high.reached.clamp(0.0, 1.0))
            };
            region[c] = [ends[1]; 2];
            let (lo, small) = if zero == Coverage::Mixed {
                (0.0, 0.0)
            } else {
                let low = self
                    .solver
                    .greatest([None, Some(0)], &region, Some(1e-6), budget);
                ((-low.bound).max(0.0), (-low.reached).clamp(0.0, 1.0))
            };
            SolRange {
                bounds: Interval::new(lo, hi),
                reached: [small, large],
            }
        };
        let within_limit = ceiling.map(|limit| {
            if gel == Coverage::None && limit < Q::ONE {
                // Without gel the entire precursor mass is soluble. Even an
                // exact limit just below one must fail, regardless of f64 spacing.
                Coverage::None
            } else {
                sol_test(sol, limit, zero)
            }
        });
        // Without positive gel w = 1. Below a ceiling of one, meeting
        // the sol test therefore already implies the strict gel test.
        let formed = if ceiling == Some(Q::ONE) {
            Some(gel)
        } else {
            within_limit
        };
        Ok(Formation {
            full_branching: self.full,
            gel,
            sol,
            zero_sol: zero,
            within_limit,
            formed,
            guide: None,
        })
    }

    // Retain only proven sides. If we cannot resolve a midpoint, narrow the
    // region we are willing to certify instead of treating it as a witness.
    fn edge(&self, end: u32, ceiling: Q, side: Coverage) -> Result<Option<Q>> {
        let (mut inner, mut outer) = if side == Coverage::All {
            (end, 0)
        } else {
            (0, end)
        };
        let proven = |k| -> Result<bool> {
            Ok(self.evaluate([k; 2], Some(ceiling), 128)?.formed == Some(side))
        };
        if !proven(inner)? {
            return Ok(None);
        }
        for _ in 0..10 {
            let mid = inner.midpoint(outer);
            if mid == inner || mid == outer {
                break;
            }
            if proven(mid)? {
                inner = mid;
            } else {
                outer = mid;
            }
        }
        self.solver
            .exact(self.solver.declared[0].conversion, inner)
            .map(Some)
    }
}

/// Evaluate one independent assay box. No default acceptance limit is assumed.
/// The optional guide uses only the requested conversion range. Its endpoints
/// are sufficient conditions for this ideal model, not estimated reaction times.
pub fn assess(
    network: RangedNetwork,
    inputs: Vec<Bounds>,
    ceiling: Option<Q>,
    locate: bool,
) -> Result<Formation> {
    if ceiling.is_some_and(|v| !(Q::ZERO..=Q::ONE).contains(&v)) || locate && ceiling.is_none() {
        return Err(domain(
            "the soluble fraction limit is missing or outside zero to one",
            "Give a maximum mass fraction between 0 and 1 for the conversion search.",
        ));
    }
    // Use the single-entrant bounds of the same solver that compares two recipes.
    let solver = SolComparison::new([network.clone(), network], inputs)?;
    let net = &solver.declared[0];
    let mut used = vec![false; solver.inputs.len()];
    for &k in net.species.iter().flat_map(|s| &s.eq_per_gram) {
        if used[k] && solver.inputs[k].lo() != solver.inputs[k].hi() {
            return Err(domain(
                "the same uncertain assay enters two species",
                "Use one independent assay input per reactive slot.",
            ));
        }
        used[k] = true;
    }
    let a = Family::new(net, &solver.inputs, GroupSide::A)?;
    let b = Family::new(net, &solver.inputs, GroupSide::B)?;
    let full = branching(&a, &b)?;
    let zero_at_full = no_sol(net, &a, &b);
    let c = net.conversion;
    let ends = solver.everywhere()[c];
    let search = Search {
        solver,
        full,
        zero_at_full,
    };
    let mut answer = search.evaluate(ends, ceiling, 2_000)?;
    if locate && let Some(limit) = ceiling {
        let p = search.solver.inputs[c];
        answer.guide = Some(match answer.formed {
            Some(Coverage::All) => ConversionGuide {
                fails_through: None,
                passes_from: Some(p.lo()),
            },
            Some(Coverage::None) => ConversionGuide {
                fails_through: Some(p.hi()),
                passes_from: None,
            },
            _ => ConversionGuide {
                fails_through: search.edge(ends[1], limit, Coverage::None)?,
                passes_from: search.edge(ends[1], limit, Coverage::All)?,
            },
        });
    }
    Ok(answer)
}

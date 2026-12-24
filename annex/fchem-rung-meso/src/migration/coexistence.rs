//! The two phases that a binary Flory-Huggins feed forms when it splits, between proved bounds.
//!
//! [`phase_stability`] proves of one composition that it splits or that it stays one phase. For two components, the
//! compositions that split are one open interval: the curvature `1/(N_1 x) + 1/(N_2 (1 - x)) - 2 chi` is convex in `x`,
//! so it changes sign at most twice. The ends of that interval are the two phases. A composition proved to stay one
//! phase on one side of an end, and one proved to split on the other, enclose it. With ranges of `N` and `chi` both
//! proofs hold for every value in them, and so do the bounds.
//!
//! The bounds concern the declared mixing energy. They are conditional model results (`Estimated`), never a measured
//! phase diagram.

use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};
use fchem_elements::enclosure::{Interval, interval_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, RefusalCode, Result};

use super::phase_tpd::{MAX_BOXES, PhaseStabilityVerdict, phase_stability};

/// The most boxes for one composition on the way to a bound. One that needs more counts as undecided, which can only
/// widen the bounds.
const PROBE_BOXES: usize = 512;
/// The search for a bound looks down to a fraction of `2^-DEEPEST`. A phase with less has the lower bound zero.
const DEEPEST: u32 = 60;
/// Halvings of the last factor of two: a bound is known to about one part in 16,000.
const HALVINGS: u32 = 14;

/// One of the two phases.
#[derive(Clone, Copy, Debug)]
pub struct BinaryPhase {
    /// The volume fraction of each component in this phase.
    pub fractions: [Interval; 2],
    /// The volume of this phase per volume of the feed.
    pub share: Interval,
}

/// Enclose the two phases of a feed that splits. The first has less of component 1 than the feed, the second has more.
///
/// Refuses a mixture of three components, a feed that stays one phase, and one for which neither is proved.
pub fn coexisting_phases(model: &FloryHuggins, feed: &Composition) -> Result<[BinaryPhase; 2]> {
    if model.segments().len() != 2 {
        return Err(crate::domain(
            "the coexisting phases are calculated for two components",
            "Ask for the stability of the feed, or reduce the mixture to two components.",
        ));
    }
    let found = phase_stability(model, feed, MAX_BOXES)?;
    if matches!(
        found.verdict(),
        PhaseStabilityVerdict::CertifiedGloballyStable
    ) {
        return Err(crate::domain(
            "this feed stays one phase",
            "Give a feed between the two phases.",
        ));
    }
    // Each end is bounded by the component that the phase is poor in, which keeps a trace of it precise.
    let poor = interval_enclosure(poor_end(model, feed, 0)?);
    let rich = interval_enclosure(poor_end(model, feed, 1)?);
    let (first, second) = ([poor, rest(poor)], [rest(rich), rich]);

    // The lever rule. The share of the second phase falls when either phase gets more of component 1.
    let at = rational_enclosure(feed.fractions()[0]);
    let lever =
        |x: f64, y: f64| (at - Interval::point(x)) / (Interval::point(y) - Interval::point(x));
    let share = Interval::new(
        lever(first[0].hi(), second[0].hi()).lo().max(0.0),
        lever(first[0].lo(), second[0].lo()).hi().min(1.0),
    );
    Ok([
        BinaryPhase {
            fractions: first,
            share: rest(share),
        },
        BinaryPhase {
            fractions: second,
            share,
        },
    ])
}

/// What a fraction leaves of the whole. Rounding outward must not leave less than nothing or more than all.
fn rest(fraction: Interval) -> Interval {
    let rest = Interval::point(1.0) - fraction;
    Interval::new(rest.lo().max(0.0), rest.hi().min(1.0))
}

/// What is proved about one composition.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Probe {
    Splits,
    Stable,
    Undecided,
}

/// Bounds on component `k` in the phase that has less of it than the feed. The feed is known to split.
fn poor_end(model: &FloryHuggins, feed: &Composition, k: usize) -> Result<RationalInterval> {
    let at_feed = feed.fractions()[k];
    let probe = |x: Rational| -> Result<Probe> {
        if x >= at_feed {
            // This only steers the halving back down. The bound itself is never above the feed.
            return Ok(Probe::Splits);
        }
        let mut fractions = vec![Rational::ONE.checked_sub(x)?; 2];
        fractions[k] = x;
        match phase_stability(model, &Composition::new(fractions)?, PROBE_BOXES) {
            Ok(found) => Ok(match found.verdict() {
                PhaseStabilityVerdict::CertifiedUnstable { .. } => Probe::Splits,
                PhaseStabilityVerdict::CertifiedGloballyStable => Probe::Stable,
            }),
            Err(e) if e.code == RefusalCode::BoundUnproven => Ok(Probe::Undecided),
            Err(e) => Err(e),
        }
    };

    // Go down by factors of two to a stable composition. `split` and `stable` are proved; `not_split` and `not_stable`
    // are the nearest compositions between them for which that proof is missing.
    let mut above = Rational::ONE;
    let mut split = None;
    let (mut not_split, mut not_stable) = (None, None);
    let mut stable = None;
    for power in 1..=DEEPEST {
        let x = Rational::new(1, 1 << power)?;
        if x >= at_feed {
            above = x;
            continue;
        }
        match probe(x)? {
            Probe::Splits => {
                split = Some(x);
                not_split = None;
                not_stable = Some(x);
            }
            Probe::Undecided => {
                not_split = not_split.or(Some(x));
                not_stable = Some(x);
            }
            Probe::Stable => {
                not_split = not_split.or(Some(x));
                stable = Some(x);
                break;
            }
        }
    }
    let halve = |mut proved: Rational, mut missing: Rational, wanted: Probe| -> Result<Rational> {
        for _ in 0..HALVINGS {
            let middle = proved
                .checked_add(missing)?
                .checked_div(Rational::integer(2))?;
            if probe(middle)? == wanted {
                proved = middle;
            } else {
                missing = middle;
            }
        }
        Ok(proved)
    };
    let hi = match not_split {
        Some(missing) => halve(split.unwrap_or(above), missing, Probe::Splits)?,
        None => split.unwrap_or(above),
    };
    let lo = match stable {
        Some(proved) => halve(proved, not_stable.unwrap_or(above), Probe::Stable)?,
        None => Rational::ZERO,
    };
    RationalInterval::new(lo, hi.min(at_feed))
}

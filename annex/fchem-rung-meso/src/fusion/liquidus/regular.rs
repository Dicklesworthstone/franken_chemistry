//! For a binary liquid the other fraction is exactly 1 - x. Strict
//! convexity makes the partial chemical potential increasing in x, so
//! each pure-solid inequality still gives a scalar upper bound.

use super::{
    Bounds, Design, Fractions, Ingredient, MICRO, PhaseData, Q, Result, Span, divide, domain,
    solve_phases,
};
use crate::fusion::{
    PICO,
    boltzmann::{Gas, R_DEN, R_NUM},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liquid {
    Ideal,
    /// One binary liquid with excess Gibbs energy W x (1-x) per mole.
    /// W is constant over the supplied temperature and composition range.
    Regular {
        interaction_j_mol: Bounds,
    },
}

impl Liquid {
    /// Optimize the whole-part recipe using this liquid for all compositions.
    pub fn design(
        self,
        total: u32,
        target_k: Q,
        ingredients: &[Ingredient<PhaseData>],
    ) -> Result<Design> {
        solve_phases(total, target_k, ingredients, self).map(|(design, _)| design)
    }

    /// Also partition the returned feed at the target, using the same interaction.
    pub fn design_with_fractions(
        self,
        total: u32,
        target_k: Q,
        ingredients: &[Ingredient<PhaseData>],
    ) -> Result<(Design, Fractions)> {
        let (design, target) = solve_phases(total, target_k, ingredients, self)?;
        let phases = target.fractions(&design)?;
        Ok((design, phases))
    }

    pub(super) fn prepare(self, components: usize) -> Result<Interaction> {
        let w = match self {
            Self::Ideal => Span { lo: 0, hi: 0 },
            Self::Regular { interaction_j_mol } if components == 2 => {
                Span::read(interaction_j_mol)?
            }
            Self::Regular { .. } => {
                return Err(domain(
                    "one regular interaction describes exactly two ingredients",
                    "Supply two different molecules and one liquid_interaction_J_mol range, or provide a multicomponent liquid model.",
                ));
            }
        };
        Ok(Interaction(w))
    }
}

/// W in millionths of J/mol. The same coefficient shifts enthalpy and
/// Gibbs energy because W is constant at the supplied pressure.
#[derive(Clone, Copy)]
pub(super) struct Interaction(Span);

impl Interaction {
    pub(super) fn micro_j_mol(self) -> Span {
        self.0
    }

    pub(super) fn required_heat(self) -> i128 {
        -self.0.lo.min(0)
    }

    pub(super) fn check(self, start: i128) -> Result<()> {
        // g'' = RT/[x(1-x)] - 2W, minimized at x = 1/2. Both W and T
        // use millionths. The largest cross product is 10^32.
        if self.0.hi * R_DEN >= 2 * R_NUM * start {
            return Err(domain(
                "one stable liquid is unresolved over the temperature range",
                "Check for liquid phase separation. Supply a single-phase range with the upper interaction strictly below 2 R times the lowest temperature in K.",
            ));
        }
        Ok(())
    }

    pub(super) fn at(self, total: u32, gas: Gas, start: i128, t: i128) -> Dilution {
        // Both temperatures are positive and at most 10^12 microkelvin.
        // Products of picojoules per mole and a temperature or fraction
        // numerator are bounded by 10^36, including the inventory search.
        Dilution {
            total,
            start,
            gas,
            excess: Span {
                lo: divide(self.0.lo * MICRO * start, t, false),
                hi: divide(self.0.hi * MICRO * start, t, true),
            },
        }
    }
}

/// Mixing shift at one temperature on the same T0/T basis as the pure branches.
pub(super) struct Dilution {
    pub(super) total: u32,
    start: i128,
    gas: Gas,
    excess: Span,
}

impl Dilution {
    // Partial excess is W(1-x)^2, not the molar excess W x(1-x).
    // Scale twice to keep each product in range. The factors are nonnegative
    // even for a stabilising (negative) W. At x=1 both shifts vanish exactly.
    fn partial(&self, k: i128, total: i128) -> Span {
        let ideal = self.gas.rt_log(k, total, self.start);
        let term = |w, upper| {
            let once = divide(w * (total - k), total, upper);
            divide(once * (total - k), total, upper)
        };
        Span {
            lo: ideal.lo + term(self.excess.lo, false),
            hi: ideal.hi + term(self.excess.hi, true),
        }
    }

    pub(super) fn shift(&self, k: u32) -> Option<Span> {
        (k > 0).then(|| self.partial(i128::from(k), i128::from(self.total)))
    }

    // Only the exact chemical potential needs to be increasing. The inner
    // search keeps a sufficient lower witness and the outer search keeps a
    // proved failure above. Zero is absence and total+1 is a sentinel.
    fn bracket(&self, allowed: Span, total: i128, sufficient: bool) -> (i128, i128) {
        super::boundary(0, total + 1, |k| {
            let shift = self.partial(k, total);
            if sufficient {
                shift.hi > allowed.lo
            } else {
                shift.lo > allowed.hi
            }
        })
    }

    // A whole-part cap is too coarse for either a partition or an onset.
    // Return the last sufficient tick or the first tick above the necessary cap.
    pub(super) fn saturation(&self, allowed: Span, upper: bool) -> i128 {
        let (lo, hi) = self.bracket(allowed, PICO, !upper);
        if upper { hi.min(PICO) } else { lo }
    }

    pub(super) fn cap(&self, allowed: Span, sufficient: bool) -> u32 {
        self.bracket(allowed, i128::from(self.total), sufficient).0 as u32
    }
}

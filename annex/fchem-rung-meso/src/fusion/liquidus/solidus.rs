//! First melt in the selected charge, including the entire coexistence tie.

use super::{
    Bounds, Design, Fractions, Gas, Ingredient, Liquid, MICRO, PhaseData, Phases, Q, Result, Span,
    Target, boundary, divide, domain, solve_phases, units,
};
use crate::fusion::PICO;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstLiquid {
    pub id: String,
    /// Composition of the first liquid, not the dissolved fraction of this feed.
    pub mole_fraction: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solidus {
    pub temperature_k: Bounds,
    /// Last melt minus first melt for this recipe. The bounds can overlap.
    pub melting_span_k: Bounds,
    pub first_liquid: Vec<FirstLiquid>,
    /// At the solidus any amount from zero to this maximum can coexist.
    /// The interval bounds the maximum, not the realized liquid amount.
    pub max_liquid_mole_fraction: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeltingRange {
    pub design: Design,
    pub solidus: Solidus,
    /// Inventory at the requested temperature, which can differ from either boundary.
    pub fractions: Fractions,
}

impl Liquid {
    /// Choose the same charge as `design`. Require the first melt as well
    /// as the last to lie inside the common phase data window.
    pub fn melting_range(
        self,
        total: u32,
        target_k: Q,
        ingredients: &[Ingredient<PhaseData>],
    ) -> Result<MeltingRange> {
        let (design, mut target) = solve_phases(total, target_k, ingredients, self)?;
        let solidus = target.solidus(&design)?;
        let fractions = target.fractions(&design)?;
        Ok(MeltingRange {
            design,
            solidus,
            fractions,
        })
    }
}

impl Target<'_> {
    pub(super) fn solidus(&mut self, design: &Design) -> Result<Solidus> {
        let recipe = &design.recipe;
        if recipe.iter().filter(|r| r.parts > 0).count() == 1 {
            // There is no dilution. Even uncertain pure melting temperatures
            // coincide at the two ends of the range in every realization.
            return Ok(Solidus {
                temperature_k: design.recipe_liquidus_k,
                melting_span_k: Bounds::point(Q::ZERO),
                first_liquid: recipe
                    .iter()
                    .map(|r| FirstLiquid {
                        id: r.id.clone(),
                        mole_fraction: Bounds::point(if r.parts > 0 { Q::ONE } else { Q::ZERO }),
                    })
                    .collect(),
                max_liquid_mole_fraction: Bounds::point(Q::ONE),
            });
        }
        for (c, r) in self.components.iter().zip(recipe) {
            if r.parts > 0
                && let Phases::Cell(cell) = &c.phases
            {
                // Two searches of at most 40 probes each over <= 10^12 ticks,
                // one cold endpoint and two probes for the liquid composition.
                cell.reserve_probes(&mut self.budget, 83)?;
            }
        }

        // One stable solid of each present ingredient can coexist with the
        // first liquid when their saturations sum to one. At fixed composition
        // positive partial fusion heat makes every saturation nondecreasing.
        // The same endpoint bounds therefore enclose the first composition.
        let start = self.components[0].window.lo;
        let gas = Gas::new();
        let at = |t| self.interaction.at(self.mix.total, gas, start, t);
        let reaches = |t, upper| {
            let terms = at(t);
            let total: i128 = self
                .components
                .iter()
                .zip(recipe)
                .filter(|(_, r)| r.parts > 0)
                .map(|(c, _)| terms.saturation(c.allowed(t), upper))
                .sum();
            total >= PICO
        };
        if reaches(start, true) {
            return Err(domain(
                "first melt is not bracketed for the chosen recipe at the cold endpoint",
                "Extend the phase functions to lower temperatures or tighten their bounds. Omit --solidus to ask only about the last melt and target.",
            ));
        }
        // The chosen recipe is already proved fully liquid (or on the
        // last boundary) by last_hi, even if adding rounded lower caps
        // there falls a few ticks short of one.
        let last = design.recipe_liquidus_k;
        let last_hi = units(last.hi())?;
        let (lo, _) = boundary(start, last_hi, |t| reaches(t, true));
        let (_, hi) = boundary(lo, last_hi, |t| reaches(t, false));
        let (cold, hot) = (at(lo), at(hi));
        let bounds: Vec<_> = self
            .components
            .iter()
            .zip(recipe)
            .map(|(c, r)| {
                if r.parts == 0 {
                    Span { lo: 0, hi: 0 }
                } else {
                    Span {
                        lo: cold.saturation(c.allowed(lo), false),
                        hi: hot.saturation(c.allowed(hi), true),
                    }
                }
            })
            .collect();

        // At equality each liquid amount L x_i must fit the charge n_i.
        // Thus L can range from 0 to min_i n_i/x_i. Use the composition
        // sum to sharpen each bound before taking the ratios. A zero
        // lower bound supplies no upper constraint on the liquid amount.
        let sum_lo: i128 = bounds.iter().map(|x| x.lo).sum();
        let sum_hi: i128 = bounds.iter().map(|x| x.hi).sum();
        let total = i128::from(self.mix.total);
        let mut maximum = Span { lo: PICO, hi: PICO };
        let mut first_liquid = Vec::with_capacity(recipe.len());
        for (r, x) in recipe.iter().zip(bounds) {
            let lower = x.lo.max(PICO - (sum_hi - x.hi));
            let upper = x.hi.min(PICO - (sum_lo - x.lo));
            if lower > upper || (r.parts > 0 && upper <= 0) {
                return Err(domain(
                    "the first liquid composition could not be enclosed",
                    "Check the phase references and the mole portions and report the input recipe.",
                ));
            }
            if r.parts > 0 {
                // Products are at most 10^6 * PICO^2.
                let n = i128::from(r.parts) * PICO * PICO;
                maximum.lo = maximum.lo.min(divide(n, total * upper, false));
                if lower > 0 {
                    maximum.hi = maximum.hi.min(divide(n, total * lower, true));
                }
            }
            first_liquid.push(FirstLiquid {
                id: r.id.clone(),
                mole_fraction: Span {
                    lo: lower,
                    hi: upper,
                }
                .output(PICO)?,
            });
        }
        Ok(Solidus {
            temperature_k: Span { lo, hi }.output(MICRO)?,
            melting_span_k: Span {
                lo: (units(last.lo())? - hi).max(0),
                hi: last_hi - lo,
            }
            .output(MICRO)?,
            first_liquid,
            max_liquid_mole_fraction: maximum.output(PICO)?,
        })
    }
}

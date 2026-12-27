//! Allocate whole, equal mole portions to minimize the temperature of the last melt.
//! The liquid is homogeneous and strictly convex. Only the specified pure solids compete.
//! A smaller mole fraction lowers each liquid chemical potential by the same
//! amount relative to *all* crystals of that species.

use super::{
    Bounds, Isobar, MICRO, PhaseData, Q, REFERENCE, Result, Span, boltzmann::Gas, boundary, cell,
    divide, domain, units,
};

mod fractions;
mod heating;
mod regular;
mod solidus;
pub use fractions::{Fractions, PhaseAmount, design_with_fractions};
pub use heating::{HeatComparison, Heating};
use regular::Dilution;
pub use regular::Liquid;
pub use solidus::{FirstLiquid, MeltingRange, Solidus};

pub const MAX_COMPONENTS: usize = 16;
pub const MAX_PARTS: u32 = 1_000_000;
const RECIPE: &str = "Give 2 to 16 different components, each with minimum and maximum allowed whole mole portions, and one reachable total from 1 to 1000000.";
const GRID: &str = "Give phase functions at one absolute pressure with common lower and upper temperature limits. Extend the grid or tighten the energy bounds until the minimum liquidus is bracketed.";

#[derive(Debug, Clone)]
pub struct Ingredient<P = Isobar> {
    pub id: String,
    pub min_parts: u32,
    pub max_parts: u32,
    pub phase_data: P,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feasibility {
    /// At least one recipe meets the target throughout the input limits.
    Supported,
    /// Even the necessary conditions cannot be met.
    Excluded,
    /// The necessary conditions allow a recipe but the sufficient ones do not.
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allocation {
    pub id: String,
    pub parts: u32,
    /// Caps at the target temperature before imposing ingredient limits or the sum.
    pub sufficient_cap: u32,
    pub necessary_cap: u32,
    /// This ingredient's possible last crystals in the returned recipe, not every recipe.
    pub possible_last: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Design {
    pub at_target: Feasibility,
    pub best_liquidus_k: Bounds,
    /// A single allocation attaining the reported upper temperature bound.
    pub recipe_liquidus_k: Bounds,
    pub recipe: Vec<Allocation>,
}

struct Form<'a> {
    name: &'a str,
    initial: Span,
    enthalpy: Vec<Span>,
    heat: Vec<Span>,
}

impl Form<'_> {
    /// Work back from ΔG(T) = 0. On [a,b] the initial ΔG that reaches
    /// the later budget B is (aB + (b-a)ΔH)/b. Every step is a convex
    /// combination with a positive heat, bounded by 2 * 10^24 in pico-units.
    /// Subtract the pure ΔG(T₀) to get the allowed mixing shift.
    fn allowed(&self, grid: &[i128], t: i128) -> Span {
        let mut g = Span { lo: 0, hi: 0 };
        for (ab, h) in grid.windows(2).zip(&self.heat).rev() {
            let (a, b) = (ab[0], ab[1].min(t));
            if a < b {
                g.lo = divide(a * g.lo + (b - a) * h.lo * MICRO, b, false);
                g.hi = divide(a * g.hi + (b - a) * h.hi * MICRO, b, true);
            }
        }
        g.minus(self.initial)
    }
}

enum Phases<'a> {
    Molar {
        grid: Vec<i128>,
        liquid_h: Vec<Span>,
        forms: Vec<Form<'a>>,
    },
    Cell(cell::Model<'a>),
}

struct Component<'a> {
    pressure: Q,
    window: Span,
    phases: Phases<'a>,
}

impl<'a> Component<'a> {
    fn molar(input: &'a Isobar, required_heat: i128) -> Result<Self> {
        let p = input.prepare()?;
        let mut forms = Vec::new();
        for (name, s) in &p.solids {
            if !p.solids.iter().any(|(_, other)| s.dominated_by(other)) {
                let heat = p.liquid.heat_against(name, s)?;
                if heat.iter().any(|h| h.lo <= required_heat) {
                    return Err(domain(
                        format!("mixing may reverse the partial fusion heat for crystal {name}"),
                        "Refine the enthalpy and interaction bounds or investigate reentrant melting.",
                    ));
                }
                forms.push(Form {
                    name,
                    initial: p.liquid.g.minus(s.g),
                    enthalpy: s.h.clone(),
                    heat,
                });
            }
        }
        if forms.is_empty() {
            return Err(domain("no competing solid", REFERENCE));
        }
        Ok(Self {
            pressure: input.pressure_pa,
            window: Span {
                lo: p.grid[0],
                hi: p.grid[p.grid.len() - 1],
            },
            phases: Phases::Molar {
                grid: p.grid,
                liquid_h: p.liquid.h,
                forms,
            },
        })
    }

    fn limits(&self, t: i128, mut f: impl FnMut(&str, Span)) {
        match &self.phases {
            Phases::Molar { grid, forms, .. } => {
                for form in forms {
                    f(form.name, form.allowed(grid, t));
                }
            }
            Phases::Cell(model) => model.for_each_limit(t, f),
        }
    }

    fn allowed(&self, t: i128) -> Span {
        // Every crystal inequality must hold. The smallest budget binds.
        let mut limit = Span {
            lo: i128::MAX,
            hi: i128::MAX,
        };
        self.limits(t, |_, b| {
            limit.lo = limit.lo.min(b.lo);
            limit.hi = limit.hi.min(b.hi);
        });
        limit
    }
}

/// Minimize the last-melt temperature over bounded integer mole allocations.
/// At any T each ingredient has just an upper solubility cap. Intersect the caps
/// with the ingredient bounds. Every integer total between the two sums can be
/// realized by filling from the minima, so this tests the whole simplex.
pub fn design(total: u32, target_k: Q, ingredients: &[Ingredient]) -> Result<Design> {
    solve(
        total,
        target_k,
        ingredients,
        Liquid::Ideal,
        |p, minimum, _| Component::molar(p, minimum),
    )
    .map(|(design, _)| design)
}

/// The same optimization with either complete cell spectra or molar phase
/// functions for each ingredient. The molecule counts can differ across cells.
pub fn design_from_phases(
    total: u32,
    target_k: Q,
    ingredients: &[Ingredient<PhaseData>],
) -> Result<Design> {
    Liquid::Ideal.design(total, target_k, ingredients)
}

// Carry the prepared phases and remaining allowance forward. The target
// inventory and first melt must concern this exact recipe and liquid.
struct Target<'a> {
    mix: Dilution,
    limits: Vec<Span>,
    components: Vec<Component<'a>>,
    interaction: regular::Interaction,
    budget: cell::Budget,
}

fn solve_phases(
    total: u32,
    target_k: Q,
    ingredients: &[Ingredient<PhaseData>],
    liquid: Liquid,
) -> Result<(Design, Target<'_>)> {
    solve(
        total,
        target_k,
        ingredients,
        liquid,
        |data, minimum, budget| match data {
            PhaseData::Molar(p) => Component::molar(p, minimum),
            PhaseData::Cell(c) => {
                let model = c.prepare(budget, minimum)?;
                Ok(Component {
                    pressure: c.pressure_pa,
                    window: model.window,
                    phases: Phases::Cell(model),
                })
            }
        },
    )
}

fn solve<'a, P>(
    total: u32,
    target_k: Q,
    ingredients: &'a [Ingredient<P>],
    liquid: Liquid,
    mut prepare: impl FnMut(&'a P, i128, &mut cell::Budget) -> Result<Component<'a>>,
) -> Result<(Design, Target<'a>)> {
    if !(1..=MAX_PARTS).contains(&total)
        || !(2..=MAX_COMPONENTS).contains(&ingredients.len())
        || ingredients.iter().any(|c| {
            c.id.is_empty()
                || c.id.len() > 512
                || c.id.trim() != c.id
                || c.id.chars().any(char::is_control)
                || c.max_parts == 0
                || c.min_parts > c.max_parts
                || c.max_parts > total
        })
    {
        return Err(domain("invalid ingredient or number of parts", RECIPE));
    }
    let minimum: u32 = ingredients.iter().map(|c| c.min_parts).sum();
    if minimum > total || ingredients.iter().map(|c| c.max_parts).sum::<u32>() < total {
        return Err(domain(
            "ingredient limits cannot sum to the requested total",
            RECIPE,
        ));
    }
    let mut ordered: Vec<_> = ingredients.iter().collect();
    ordered.sort_by_key(|c| c.id.as_str());
    if ordered.windows(2).any(|ab| ab[0].id == ab[1].id) {
        return Err(domain("a component occurs more than once", RECIPE));
    }
    let interaction = liquid.prepare(ordered.len())?;
    let mut budget = cell::Budget::new();
    let components = ordered
        .iter()
        .map(|c| prepare(&c.phase_data, interaction.required_heat(), &mut budget))
        .collect::<Result<Vec<_>>>()?;
    let first = &components[0];
    let (a, b) = (first.window.lo, first.window.hi);
    let target = units(target_k)?;
    if !(a..=b).contains(&target)
        || components
            .iter()
            .any(|c| c.pressure != first.pressure || c.window.lo != a || c.window.hi != b)
    {
        return Err(domain(
            "target or components outside a common isobaric temperature range",
            GRID,
        ));
    }
    interaction.check(a)?;
    let gas = Gas::new();
    let at = |t| interaction.at(total, gas, a, t);
    let caps = |t, sufficient| {
        let mix = at(t);
        components
            .iter()
            .map(|c| mix.cap(c.allowed(t), sufficient))
            .collect::<Vec<_>>()
    };
    let fits = |limits: &[u32]| {
        let mut sum = 0;
        for (c, &limit) in ordered.iter().zip(limits) {
            if limit < c.min_parts {
                return false;
            }
            sum += limit.min(c.max_parts);
        }
        sum >= total
    };
    if fits(&caps(a, false)) || !fits(&caps(b, true)) {
        return Err(domain("minimum liquidus is not bracketed", GRID));
    }
    let (low, _) = boundary(a, b, |t| fits(&caps(t, false)));
    let (_, high) = boundary(low, b, |t| fits(&caps(t, true)));
    let mix = at(target);
    let limits: Vec<_> = components.iter().map(|c| c.allowed(target)).collect();
    let at_target_caps = |sufficient| {
        limits
            .iter()
            .map(|&x| mix.cap(x, sufficient))
            .collect::<Vec<_>>()
    };
    let inner = at_target_caps(true);
    let outer = at_target_caps(false);
    let at_target = if fits(&inner) {
        Feasibility::Supported
    } else if fits(&outer) {
        Feasibility::Unresolved
    } else {
        Feasibility::Excluded
    };

    // Fill deterministically in identity order. This recipe works at high for
    // the entire energy envelope. It need not minimize T for any one realization.
    let mut remaining = total - minimum;
    let mut recipe = Vec::with_capacity(components.len());
    for ((c, ceiling), (&sufficient_cap, &necessary_cap)) in ordered
        .iter()
        .zip(caps(high, true))
        .zip(inner.iter().zip(&outer))
    {
        let lo = c.min_parts;
        let room = ceiling
            .min(c.max_parts)
            .checked_sub(lo)
            .ok_or_else(|| domain("liquidus allocation lost a minimum", GRID))?;
        let extra = remaining.min(room);
        remaining -= extra;
        recipe.push(Allocation {
            id: c.id.clone(),
            parts: lo + extra,
            sufficient_cap,
            necessary_cap,
            possible_last: Vec::new(),
        });
    }
    if remaining != 0 {
        return Err(domain("liquidus allocation lost a portion", GRID));
    }
    let (recipe_low, _) = boundary(low, high, |t| {
        let terms = at(t);
        components
            .iter()
            .zip(&recipe)
            .all(|(c, r)| terms.shift(r.parts).is_none_or(|x| x.lo <= c.allowed(t).hi))
    });
    let terms = at(recipe_low);
    for (c, row) in components.iter().zip(&mut recipe) {
        if let Some(x) = terms.shift(row.parts) {
            c.limits(recipe_low, |name, limit| {
                if x.hi >= limit.lo {
                    row.possible_last.push(name.to_owned());
                }
            });
        }
    }
    let design = Design {
        at_target,
        best_liquidus_k: Span { lo: low, hi: high }.output(MICRO)?,
        recipe_liquidus_k: Span {
            lo: recipe_low,
            hi: high,
        }
        .output(MICRO)?,
        recipe,
    };
    Ok((
        design,
        Target {
            mix,
            limits,
            components,
            interaction,
            budget,
        },
    ))
}

//! Equilibrium enthalpy change between two temperatures on one isobar.
//! The same charge is pooled or held in separate pure compartments. No
//! assumption about heat transfer or the speed of equilibration is made.

use super::{
    Bounds, Component, Design, Fractions, Gas, Ingredient, Liquid, MICRO, PhaseData, Phases, Q,
    Result, Solidus, Span, Target, divide, domain, solve_phases, units,
};
use crate::fusion::PICO;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatComparison {
    pub start_k: Q,
    pub initial_liquid_mole_fraction: Bounds,
    pub final_liquid_mole_fraction: Bounds,
    /// J per mole of the whole feed, including changes within each phase.
    pub pooled_j_mol: Bounds,
    pub separate_j_mol: Bounds,
    /// Pooled minus separate, retaining the common liquid reference.
    pub gain_j_mol: Bounds,
    /// Already included in pooled and gain. Zero in an ideal liquid.
    pub mixing_change_j_mol: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heating {
    pub design: Design,
    pub fractions: Fractions,
    pub solidus: Option<Solidus>,
    pub heat: HeatComparison,
}

impl Liquid {
    /// Compare the selected recipe at `from_k` and `target_k`. An optional
    /// solidus search shares the same phase preparation and work allowance.
    pub fn heating(
        self,
        total: u32,
        from_k: Q,
        target_k: Q,
        ingredients: &[Ingredient<PhaseData>],
        include_solidus: bool,
    ) -> Result<Heating> {
        let (design, mut target) = solve_phases(total, target_k, ingredients, self)?;
        let (start, end) = (units(from_k)?, units(target_k)?);
        if start < target.components[0].window.lo || start >= end {
            return Err(domain(
                "heating must start on the common grid below the target",
                "Choose a start at or above the first supplied temperature and below target_K. Extend the phase data if necessary.",
            ));
        }
        let solidus = include_solidus
            .then(|| target.solidus(&design))
            .transpose()?;
        let fractions = target.fractions(&design)?;
        let heat = target.compare(&design, &fractions, from_k, start, end)?;
        Ok(Heating {
            design,
            fractions,
            solidus,
            heat,
        })
    }
}

const ZERO: Span = Span { lo: 0, hi: 0 };

fn plus(a: Span, b: Span) -> Span {
    Span {
        lo: a.lo + b.lo,
        hi: a.hi + b.hi,
    }
}

// Energy in microjoules/mol times amount in 10^-12 mole portions.
// At most 10^18 portion ticks and below 10^19 microjoules/mol even
// for a difference of cell enthalpies. Sum amounts never exceeds the feed.
fn product(a: Span, b: Span) -> Span {
    let (u, v, w, x) = (a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi);
    Span {
        lo: u.min(v).min(w).min(x),
        hi: u.max(v).max(w).max(x),
    }
}

fn portions(amount: Bounds) -> Span {
    // The phase balance outputs exact multiples of one pico-portion.
    let ticks = |q: Q| q.numerator() * (PICO / q.denominator());
    Span {
        lo: ticks(amount.lo()),
        hi: ticks(amount.hi()),
    }
}

struct Enthalpies {
    liquid: Span,
    solid: Span,
    single_form: bool,
}

impl Component<'_> {
    fn enthalpies(&self, t: i128, limit: Span) -> Result<Enthalpies> {
        // The liquid chemical potential cancels between crystals of a given
        // species. Only forms whose cap can be smallest can minimize G.
        let mut candidate: Option<Span> = None;
        let mut single_form = true;
        let mut visit = |h| {
            single_form &= candidate.is_none();
            candidate = Some(candidate.map_or(h, |v| v.hull(h)));
        };
        let liquid = match &self.phases {
            Phases::Cell(model) => model.enthalpies(t, limit.hi, &mut visit),
            Phases::Molar {
                grid,
                liquid_h,
                forms,
            } => {
                // H is nondecreasing on each phase branch. No linear interpolation.
                let left = grid.partition_point(|&x| x <= t) - 1;
                let right = left + usize::from(grid[left] < t);
                let at = |h: &[Span]| Span {
                    lo: h[left].lo,
                    hi: h[right].hi,
                };
                for f in forms {
                    if f.allowed(grid, t).lo <= limit.hi {
                        visit(at(&f.enthalpy));
                    }
                }
                at(liquid_h)
            }
        };
        let solid = candidate.ok_or_else(|| {
            domain(
                "no crystal could attain the minimum Gibbs energy",
                "Check that the crystal list and phase references cover both temperatures.",
            )
        })?;
        Ok(Enthalpies {
            liquid,
            solid,
            single_form,
        })
    }
}

impl Enthalpies {
    // Use exactly the complement of the solid amount. Bounding two phase
    // inventories independently would make the result depend on the energy zero.
    fn weighted(&self, feed: i128, solid: Span) -> Span {
        let h = |s| Span {
            lo: (feed - s) * self.liquid.lo + s * self.solid.lo,
            hi: (feed - s) * self.liquid.hi + s * self.solid.hi,
        };
        h(solid.lo).hull(h(solid.hi))
    }
}

struct State {
    pooled: Span,
    separate: Span,
    difference: Span,
    contact: Span,
}

impl Target<'_> {
    fn state(&self, t: i128, design: &Design, fractions: &Fractions) -> Result<State> {
        let mut pooled = ZERO;
        let mut separate = ZERO;
        let mut difference = ZERO;
        for (((c, &limit), row), amount) in self
            .components
            .iter()
            .zip(&self.limits)
            .zip(&design.recipe)
            .zip(&fractions.amounts)
        {
            if row.parts == 0 {
                continue;
            }
            let h = c.enthalpies(t, limit)?;
            let n = i128::from(row.parts) * PICO;
            let mixed = portions(amount.solid_parts);
            // Separate pure charges: a zero cap in energy units permits any
            // fraction to melt. Never assign a particular point on that tie.
            let pure = Span {
                lo: if limit.hi < 0 { n } else { 0 },
                hi: if limit.lo <= 0 { n } else { 0 },
            };
            let p = h.weighted(n, mixed);
            let s = h.weighted(n, pure);
            pooled = plus(pooled, p);
            separate = plus(separate, s);
            let delta = if h.single_form {
                product(pure.minus(mixed), h.liquid.minus(h.solid))
            } else {
                // Two equally stable forms may have different enthalpies.
                p.minus(s)
            };
            difference = plus(difference, delta);
        }

        // L*x*(1-x) = a*b/(a+b) is increasing in both dissolved amounts.
        // A missing liquid has exactly zero excess enthalpy.
        let contact = if let [a, b] = fractions.amounts.as_slice() {
            let a = portions(a.liquid_parts);
            let b = portions(b.liquid_parts);
            let factor = |x, y, up| {
                if x + y == 0 {
                    0
                } else {
                    divide(x * y, x + y, up)
                }
            };
            Span {
                lo: factor(a.lo, b.lo, false),
                hi: factor(a.hi, b.hi, true),
            }
        } else {
            ZERO
        };
        Ok(State {
            pooled,
            separate,
            difference,
            contact,
        })
    }

    fn compare(
        mut self,
        design: &Design,
        final_fractions: &Fractions,
        start_k: Q,
        start: i128,
        end: i128,
    ) -> Result<HeatComparison> {
        for c in &self.components {
            if let Phases::Cell(model) = &c.phases {
                // Initial saturation, two passes over crystal limits, and
                // two directed moment evaluations per endpoint (each visits
                // the spectrum twice). Cover all of them in the original cap.
                model.reserve_probes(&mut self.budget, 12)?;
            }
        }
        let hot = self.state(end, design, final_fractions)?;
        let total = self.mix.total;
        self.mix = self
            .interaction
            .at(total, Gas::new(), self.components[0].window.lo, start);
        self.limits = self.components.iter().map(|c| c.allowed(start)).collect();
        let initial = self.fractions(design)?;
        let cold = self.state(start, design, &initial)?;
        // W is a single constant across the interval. Subtract the factors
        // before multiplying so an unchanged liquid cancels even for uncertain W.
        let mixing = product(
            self.interaction.micro_j_mol(),
            hot.contact.minus(cold.contact),
        );
        let mut pooled = plus(hot.pooled.minus(cold.pooled), mixing);
        let mut separate = hot.separate.minus(cold.separate);
        // Each fixed allocation has concave G(T). The equilibrium minimum
        // is also concave, so H cannot decrease on heating at constant pressure.
        pooled.lo = pooled.lo.max(0);
        separate.lo = separate.lo.max(0);
        let direct = pooled.minus(separate);
        let paired = plus(hot.difference.minus(cold.difference), mixing);
        let gain = Span {
            lo: direct.lo.max(paired.lo),
            hi: direct.hi.min(paired.hi),
        };
        let n = i128::from(total) * PICO;
        let report = |energy: Span| {
            Span {
                lo: divide(energy.lo, n, false),
                hi: divide(energy.hi, n, true),
            }
            .output(MICRO)
        };
        Ok(HeatComparison {
            start_k,
            initial_liquid_mole_fraction: initial.liquid_mole_fraction,
            final_liquid_mole_fraction: final_fractions.liquid_mole_fraction,
            pooled_j_mol: report(pooled)?,
            separate_j_mol: report(separate)?,
            gain_j_mol: report(gain)?,
            mixing_change_j_mol: report(mixing)?,
        })
    }
}

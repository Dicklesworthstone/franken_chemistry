//! Melting at fixed pressure from complete finite-cell spectra. Each state is a
//! level of one whole cell. Kinetic terms or normalizations can be omitted only
//! if their partition factors cancel across all the phases of that substance.
//! Neither phase discovery nor extrapolation to an infinite system is performed.

use super::boltzmann::{Gas, moment};
use super::{
    Bounds, MICRO, PICO, Q, Result, Span, boundary, divide, domain, outside_grid, temperatures,
    units,
};
use std::collections::BTreeMap;

pub const MAX_STATES: usize = 1024;
const LEVELS: &str = "Give 1 to 1024 levels per phase on a common counting measure and energy reference. Identify the molecule count of a whole cell.";
const POSITIVE: &str = "Narrow the range or check for reentrant melting, a missing phase, inconsistent state counts or insufficient energy resolution.";
const SUPPORT: &str = "Use up to 20 decimal places for eV (magnitude at most 10^7), positive volumes in cubic angstroms with up to six decimal places, pressure times volume at most 10^18 Pa Å³ and multiplicity from 1 to 10^12.";

#[derive(Debug, Clone)]
pub struct State {
    pub energy_ev: Q,
    pub volume_a3: Q,
    pub degeneracy: u64,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub pressure_pa: Q,
    pub grid_k: Vec<Q>,
    pub molecules_per_cell: u32,
    pub liquid: Vec<State>,
    pub crystals: BTreeMap<String, Vec<State>>,
}

/// Local Clapeyron response of this crossing with the states held fixed.
/// A tie supplies separate derivatives, never an average across forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub crystal: String,
    pub tm_k: Bounds,
    pub heat_j_mol: Bounds,
    pub volume_cm3_mol: Bounds,
    pub slope_k_mpa: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Melting {
    pub tm_k: Bounds,
    pub heat_j_mol: Bounds,
    pub possible_last: Vec<Transition>,
    pub earlier: Vec<String>,
}

// Charge every possible temperature probe up front and any extra work to
// certify the heat sign as it occurs. One mixture shares one allowance.
pub(super) struct Budget(usize);

impl Budget {
    pub(super) fn new() -> Self {
        Self(2_097_152)
    }

    fn charge(&mut self, visits: usize) -> Result<()> {
        self.0 = self.0.checked_sub(visits).ok_or_else(|| {
            domain(
                "finite-cell work limit exceeded",
                "Narrow the temperature range or combine states with exactly equal energy and volume. The limit is 2097152 level visits.",
            )
        })?;
        Ok(())
    }
}

fn scaled(x: Span, n: i128) -> Span {
    Span {
        lo: divide(x.lo, n, false),
        hi: divide(x.hi, n, true),
    }
}

// x is an exact cell energy in 10^-48 J. Convert to 10^-12 J/mol
// using the exact Avogadro constant. Split before multiplying.
fn molar(x: i128) -> Span {
    const D: i128 = 1_000_000_000_000_000_000_000;
    let whole = x.div_euclid(D) * 602_214_076;
    let remainder = x.rem_euclid(D) * 602_214_076;
    Span {
        lo: whole + divide(remainder, D, false),
        hi: whole + divide(remainder, D, true),
    }
}

struct Level {
    gap: i128,
    count: i128,
    volume: Span,
}

struct Spectrum {
    base: i128,
    levels: Vec<Level>,
}

impl Spectrum {
    fn read(rows: &[State], p: i128) -> Result<Self> {
        if !(1..=MAX_STATES).contains(&rows.len()) {
            return Err(domain("invalid cell spectrum size", LEVELS));
        }
        const DECIMALS: i128 = 100_000_000_000_000_000_000;
        let mut states = BTreeMap::new();
        for s in rows {
            let v = units(s.volume_a3)?;
            let e = s.energy_ev;
            let n = i128::from(s.degeneracy);
            if v <= 0
                || p * v > 10_i128.pow(30)
                || !(1..=1_000_000_000_000).contains(&n)
                || e < Q::integer(-10_000_000)
                || e > Q::integer(10_000_000)
                || DECIMALS % e.denominator() != 0
            {
                return Err(domain(
                    "unsupported level energy, volume or multiplicity",
                    SUPPORT,
                ));
            }
            // 1 eV = 1.602176634 × 10^-19 J. One Pa Å³ = 10^-30 J.
            // |E| <= 1.603 × 10^36 and PV <= 10^36 at this scale.
            let energy = e.numerator() * (DECIMALS / e.denominator());
            let h = energy * 1_602_176_634 + p * v * MICRO;
            let (number, volume) = states.entry(h).or_insert((0_i128, 0_i128));
            *number += n;
            *volume += v * n;
        }
        let base = *states
            .keys()
            .next()
            .ok_or_else(|| domain("empty spectrum", LEVELS))?;
        let levels = states
            .into_iter()
            .map(|(h, (count, sum))| {
                // Two levels can have equal E+pV and different V. Preserve
                // their weighted mean volume for the pressure derivative.
                let volume = |upper| {
                    let v = (sum / count) * 602_214_076
                        + divide((sum % count) * 602_214_076, count, upper);
                    divide(v, 1000, upper)
                };
                Level {
                    gap: h - base,
                    count,
                    volume: Span {
                        lo: volume(false),
                        hi: volume(true),
                    },
                }
            })
            .collect();
        Ok(Self { base, levels })
    }

    fn partition(&self, gas: Gas, t: i128) -> Span {
        let mut sum = Span { lo: 0, hi: 0 };
        for x in &self.levels {
            sum.lo += gas.weight(x.gap, x.count, t, false);
            sum.hi += gas.weight(x.gap, x.count, t, true);
        }
        sum
    }

    /// Mean excitation energy above this phase's ground enthalpy.
    fn heat(&self, gas: Gas, t: i128, upper: bool) -> i128 {
        let z = self.partition(gas, t);
        let denominator = if upper { z.lo } else { z.hi };
        self.levels
            .iter()
            .skip(1)
            .map(|x| {
                let h = molar(x.gap);
                let weight = gas.weight(x.gap, x.count, t, upper);
                moment(if upper { h.hi } else { h.lo }, weight, denominator, upper)
            })
            .sum()
    }

    /// Each shifted weight increases with T, but average volume can turn.
    /// Bound numerator and denominator independently after removing the
    /// common minimum. A pressure-independent volume is recovered exactly.
    fn volume(&self, gas: Gas, window: Span) -> Span {
        let min = self
            .levels
            .iter()
            .map(|x| x.volume.lo)
            .min()
            .unwrap_or_default();
        let max = self
            .levels
            .iter()
            .map(|x| x.volume.hi)
            .max()
            .unwrap_or_default();
        let mut total = Span { lo: min, hi: min };
        let cold = self.partition(gas, window.lo).lo;
        let hot = self.partition(gas, window.hi).hi;
        for x in &self.levels {
            total.lo += moment(
                x.volume.lo - min,
                gas.weight(x.gap, x.count, window.lo, false),
                hot,
                false,
            );
            total.hi += moment(
                x.volume.hi - min,
                gas.weight(x.gap, x.count, window.hi, true),
                cold,
                true,
            );
        }
        total.hi = total.hi.min(max);
        total
    }

    fn common_ladder(&self, solid: &Self) -> bool {
        let (a, b) = (self.levels[0].count, solid.levels[0].count);
        self.levels.len() == solid.levels.len()
            && self
                .levels
                .iter()
                .zip(&solid.levels)
                .all(|(l, s)| l.gap == s.gap && l.count * b == s.count * a)
    }
}

/// Liquid-minus-crystal differences per mole of whole cells. Cancel a common
/// excitation spectrum analytically, before rounding or enclosing either phase.
struct Pair<'a> {
    name: &'a str,
    solid: Spectrum,
    ground: Span,
    shared: bool,
    floor: i128,
}

impl Pair<'_> {
    fn difference(&self, liquid: &Spectrum, gas: Gas, t: i128) -> Span {
        let term = if self.shared {
            gas.rt_log(liquid.levels[0].count, self.solid.levels[0].count, t)
        } else {
            let l = liquid.partition(gas, t);
            let s = self.solid.partition(gas, t);
            Span {
                lo: gas.rt_log(l.lo, s.hi, t).lo,
                hi: gas.rt_log(l.hi, s.lo, t).hi,
            }
        };
        self.ground.minus(term)
    }

    fn heat(&self, liquid: &Spectrum, gas: Gas, window: Span) -> Span {
        if self.shared {
            return self.ground;
        }
        Span {
            lo: self.ground.lo + liquid.heat(gas, window.lo, false)
                - self.solid.heat(gas, window.hi, true),
            hi: self.ground.hi + liquid.heat(gas, window.hi, true)
                - self.solid.heat(gas, window.lo, false),
        }
    }

    fn certify(
        &self,
        liquid: &Spectrum,
        gas: Gas,
        window: Span,
        minimum: i128,
        budget: &mut Budget,
    ) -> Result<i128> {
        let fail = || {
            if minimum > 0 {
                return domain(
                    format!(
                        "mixing may reverse the partial fusion heat for crystal {}",
                        self.name
                    ),
                    "Check cell sizes and state energies. Refine the interaction bounds or investigate reentrant melting.",
                );
            }
            domain(
                format!(
                    "ordinary positive fusion enthalpy is unresolved for crystal {}",
                    self.name
                ),
                POSITIVE,
            )
        };
        if self.shared {
            return if self.ground.lo > minimum {
                Ok(self.ground.lo)
            } else {
                Err(fail())
            };
        }
        // Positive heat capacity follows from the variance within each
        // ensemble, not for their difference. Check entire intervals.
        let mut floor = i128::MAX;
        let mut pending = vec![window];
        while let Some(ab) = pending.pop() {
            budget.charge(4 * (liquid.levels.len() + self.solid.levels.len()))?;
            let h = self.heat(liquid, gas, ab);
            if h.lo > minimum {
                floor = floor.min(h.lo);
            } else if h.hi <= minimum || ab.hi - ab.lo <= 1 {
                return Err(fail());
            } else {
                let mid = (ab.lo + ab.hi) / 2;
                pending.push(Span { lo: mid, hi: ab.hi });
                pending.push(Span { lo: ab.lo, hi: mid });
            }
        }
        Ok(floor)
    }

    fn transition(&self, model: &Model<'_>, window: Span) -> Result<Transition> {
        let mut h = self.heat(&model.liquid, model.gas, window);
        h.lo = h.lo.max(self.floor);
        let heat = scaled(h, model.count);
        if heat.lo <= 0 {
            return Err(domain(
                "heat below the resolution of the cell calculation",
                POSITIVE,
            ));
        }
        let dv = scaled(
            model
                .liquid
                .volume(model.gas, window)
                .minus(self.solid.volume(model.gas, window)),
            model.count,
        );
        // T ΔV / ΔH. One MPa cm³ = 1 J. The sign of ΔV decides
        // which temperature and positive denominator extremize each side.
        let slope = |v: i128, upper: bool| {
            let (t, den) = if upper == (v >= 0) {
                (window.hi, heat.lo)
            } else {
                (window.lo, heat.hi)
            };
            divide(t * v, den, upper)
        };
        Ok(Transition {
            crystal: self.name.to_owned(),
            tm_k: window.output(MICRO)?,
            heat_j_mol: heat.output(PICO)?,
            volume_cm3_mol: dv.output(PICO)?,
            slope_k_mpa: Span {
                lo: slope(dv.lo, false),
                hi: slope(dv.hi, true),
            }
            .output(MICRO)?,
        })
    }
}

pub(super) struct Model<'a> {
    pub(super) window: Span,
    count: i128,
    liquid: Spectrum,
    forms: Vec<Pair<'a>>,
    gas: Gas,
}

impl Model<'_> {
    /// Reserve additional temperature probes against the original request limit.
    pub(super) fn reserve_probes(&self, budget: &mut Budget, probes: usize) -> Result<()> {
        for form in &self.forms {
            let levels = self.liquid.levels.len() + form.solid.levels.len();
            budget.charge(probes.saturating_mul(levels))?;
        }
        Ok(())
    }

    fn limit(&self, form: &Pair<'_>, t: i128) -> Span {
        let g = form.difference(&self.liquid, self.gas, t);
        scaled(
            Span {
                lo: -g.hi * self.window.lo,
                hi: -g.lo * self.window.lo,
            },
            self.count * t,
        )
    }

    /// Maximum mixing shift at T₀ on the same per-molecule basis as the molar model.
    /// Only the pressure is shared between species. Each has its own cell size.
    pub(super) fn for_each_limit(&self, t: i128, mut f: impl FnMut(&str, Span)) {
        for form in &self.forms {
            f(form.name, self.limit(form, t));
        }
    }

    /// Mean E+pV relative to the same liquid ground state at both temperatures.
    /// Return microjoules per mole of molecules. Visit every crystal that could
    /// be lowest in Gibbs energy, including ties with different heat contents.
    pub(super) fn enthalpies(&self, t: i128, ceiling: i128, mut solid: impl FnMut(Span)) -> Span {
        let mean = |s: &Spectrum| {
            let base = molar(s.base - self.liquid.base);
            scaled(
                Span {
                    lo: base.lo + s.heat(self.gas, t, false),
                    hi: base.hi + s.heat(self.gas, t, true),
                },
                self.count * MICRO,
            )
        };
        for form in &self.forms {
            if self.limit(form, t).lo <= ceiling {
                solid(mean(&form.solid));
            }
        }
        mean(&self.liquid)
    }
}

impl Cell {
    pub(super) fn prepare(&self, budget: &mut Budget, required_heat: i128) -> Result<Model<'_>> {
        if !(1..=1_000_000).contains(&self.molecules_per_cell) {
            return Err(domain("invalid number of molecules in a cell", LEVELS));
        }
        let grid = temperatures(self.pressure_pa, &self.grid_k, &self.crystals)?;
        let window = Span {
            lo: grid[0],
            hi: grid[grid.len() - 1],
        };
        let pressure = units(self.pressure_pa)?;
        let mut liquid = Spectrum::read(&self.liquid, pressure)?;
        let gas = Gas::new();
        let mut forms = Vec::new();
        for (name, rows) in &self.crystals {
            let solid = Spectrum::read(rows, pressure)?;
            // Up to three 40-step bisections, endpoints, target, solution
            // and final moments. The same bound covers the pure calculation.
            budget.charge(144 * (liquid.levels.len() + solid.levels.len()))?;
            forms.push(Pair {
                name,
                ground: molar(liquid.base - solid.base),
                shared: liquid.common_ladder(&solid),
                solid,
                floor: 0,
            });
        }
        // A common replication of all states is invisible. Never strip an
        // independent factor from a single phase, which would change entropy.
        let common = liquid
            .levels
            .iter()
            .chain(forms.iter().flat_map(|f| &f.solid.levels))
            .fold(0, |mut a, x| {
                let mut b = x.count;
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                a
            });
        for level in liquid
            .levels
            .iter_mut()
            .chain(forms.iter_mut().flat_map(|f| &mut f.solid.levels))
        {
            level.count /= common;
        }
        // Convert microjoules per mole of molecules to picojoules per
        // mole of whole cells. The product is at most 10^30.
        let minimum = required_heat * MICRO * i128::from(self.molecules_per_cell);
        for form in &mut forms {
            form.floor = form.certify(&liquid, gas, window, minimum, budget)?;
        }
        Ok(Model {
            window,
            count: i128::from(self.molecules_per_cell),
            liquid,
            forms,
            gas,
        })
    }

    /// Enclose the last pure-crystal crossing, its fusion heat and the local
    /// slope of each possible branch at the specified pressure.
    pub fn fusion(&self) -> Result<Melting> {
        let model = self.prepare(&mut Budget::new(), 0)?;
        let (a, b) = (model.window.lo, model.window.hi);
        let mut first = a;
        let mut last = a;
        let mut roots = Vec::with_capacity(model.forms.len());
        for form in &model.forms {
            let delta = |t| form.difference(&model.liquid, model.gas, t);
            let start = delta(a);
            if delta(b).hi > 0 {
                return Err(outside_grid());
            }
            // A lower witness needs a positive difference. For the upper
            // witness the largest possible difference must be nonpositive.
            let lo = if start.lo <= 0 {
                a
            } else {
                boundary(a, b, |t| delta(t).lo <= 0).0
            };
            let hi = if start.hi <= 0 {
                a
            } else {
                boundary(lo, b, |t| delta(t).hi <= 0).1
            };
            first = first.max(lo);
            last = last.max(hi);
            roots.push((form, hi));
        }
        if first == a {
            return Err(domain(
                "cell stability at the cold endpoint is unresolved",
                "Extend the cell calculation to lower temperatures or check the competing levels.",
            ));
        }
        let mut possible_last = Vec::new();
        let mut earlier = Vec::new();
        for (form, hi) in roots {
            if hi < first {
                earlier.push(form.name.to_owned());
            } else {
                possible_last.push(form.transition(&model, Span { lo: first, hi })?);
            }
        }
        let (low, high) = possible_last
            .iter()
            .map(|p| (p.heat_j_mol.lo(), p.heat_j_mol.hi()))
            .reduce(|(a, b), (c, d)| (a.min(c), b.max(d)))
            .ok_or_else(|| domain("no last crystal", LEVELS))?;
        let heat_j_mol = Bounds::new(low, high)?;
        Ok(Melting {
            tm_k: Span {
                lo: first,
                hi: last,
            }
            .output(MICRO)?,
            heat_j_mol,
            possible_last,
            earlier,
        })
    }
}

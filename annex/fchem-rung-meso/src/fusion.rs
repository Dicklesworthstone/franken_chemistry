//! Ordinary melting of one pure substance at a stated pressure, conditional on supplied
//! molar phase functions or complete finite-cell states. See docs/delivery/BD-554/thermal_equilibrium.py.
//!
//! The caller must identify every competing crystal and supply simultaneous ranges on
//! the same energy and entropy references. No phase energy is inferred from a graph.

use crate::domain;
use fchem_elements::{Rational as Q, RationalInterval as Bounds, Result};
use std::collections::BTreeMap;

mod boltzmann;
pub mod cell;
pub mod liquidus;

pub const MAX_TEMPERATURES: usize = 256;
pub const MAX_COUPLINGS: usize = 1024;
pub const MAX_SOLIDS: usize = 32;

/// Reference Gibbs energy per mole at the first temperature. Linear coupling
/// requires normalized ensembles on one fixed phase and counting measure.
#[derive(Debug, Clone)]
pub enum Reference {
    Gibbs(Bounds),
    Linear {
        g0_j_mol: Bounds,
        lambda: Vec<Q>,
        mean_delta_u_j_mol: Vec<Bounds>,
    },
}

#[derive(Debug, Clone)]
pub struct Phase {
    pub reference: Reference,
    pub h_j_mol: Vec<Bounds>,
}

#[derive(Debug, Clone)]
pub struct Isobar {
    pub pressure_pa: Q,
    pub grid_k: Vec<Q>,
    pub liquid: Phase,
    pub crystals: BTreeMap<String, Phase>,
}

/// The ranges apply only if this form is last. They need not be jointly attainable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub crystal: String,
    pub tm_k: Bounds,
    pub heat_j_mol: Bounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fusion {
    pub tm_k: Bounds,
    pub heat_j_mol: Bounds,
    pub possible_last: Vec<Candidate>,
    pub earlier: Vec<String>,
    pub dominated: Vec<String>,
    /// Absolute values after integrating linear coupling, on the caller's reference.
    pub liquid_g_j_mol: Bounds,
    pub solid_g_j_mol: BTreeMap<String, Bounds>,
}

// Encode each input exactly in millionths. Products with coupling increments then
// fit exactly in trillionths. Use the latter scale for every Gibbs calculation.
const MICRO: i128 = 1_000_000;
const PICO: i128 = MICRO * MICRO;
const LIMIT: i128 = 1_000_000_000_000;
const REFERENCE: &str = "Supply independent molar G at the first temperature and H at every node on one reference and pressure, including all relevant crystal forms.";
const REFINE: &str = "Refine the temperature grid and phase energies, or check for a reentrant phase or a change of crystal form.";

fn units(q: Q) -> Result<i128> {
    if q < Q::integer(-LIMIT) || q > Q::integer(LIMIT) || MICRO % q.denominator() != 0 {
        return Err(domain(
            "input outside the fixed-pressure calculator range",
            "Use multiples of 0.000001 in the declared units, with magnitudes at most 10^12.",
        ));
    }
    Ok(q.numerator() * (MICRO / q.denominator()))
}

#[derive(Clone, Copy)]
struct Span {
    lo: i128,
    hi: i128,
}

impl Span {
    fn read(range: Bounds) -> Result<Self> {
        Ok(Self {
            lo: units(range.lo())?,
            hi: units(range.hi())?,
        })
    }

    fn output(self, scale: i128) -> Result<Bounds> {
        Bounds::new(Q::new(self.lo, scale)?, Q::new(self.hi, scale)?)
    }

    fn minus(self, other: Self) -> Self {
        Self {
            lo: self.lo - other.hi,
            hi: self.hi - other.lo,
        }
    }

    fn hull(self, other: Self) -> Self {
        Self {
            lo: self.lo.min(other.lo),
            hi: self.hi.max(other.hi),
        }
    }
}

/// Tighten simultaneous ranges using *all* earlier and later constraints.
fn increasing(rows: &mut [Span], reason: &str) -> Result<()> {
    let mut greatest = i128::MIN;
    for s in rows.iter_mut() {
        greatest = greatest.max(s.lo);
        s.lo = greatest;
    }
    let mut least = i128::MAX;
    for s in rows.iter_mut().rev() {
        least = least.min(s.hi);
        s.hi = least;
        if s.lo > s.hi {
            return Err(domain(
                reason,
                "Check branch identity, reference convention and simultaneous uncertainty across the entire path.",
            ));
        }
    }
    Ok(())
}

impl Reference {
    fn integrate(&self) -> Result<Span> {
        let start = match self {
            Self::Gibbs(g) => g,
            Self::Linear { g0_j_mol, .. } => g0_j_mol,
        };
        let g = Span::read(*start)?;
        let mut result = Span {
            lo: g.lo * MICRO,
            hi: g.hi * MICRO,
        };
        if let Self::Linear {
            lambda,
            mean_delta_u_j_mol,
            ..
        } = self
        {
            if !(2..=MAX_COUPLINGS).contains(&lambda.len())
                || lambda.len() != mean_delta_u_j_mol.len()
                || lambda.first() != Some(&Q::ZERO)
                || lambda.last() != Some(&Q::ONE)
                || lambda.windows(2).any(|ab| ab[0] >= ab[1])
            {
                return Err(domain(
                    "invalid linear coupling path",
                    "Give 2 to 1024 increasing couplings from 0 through 1 and one ensemble mean interval in J/mol per point.",
                ));
            }
            // G'' = -Var(U1 - U0)/(kT) for a cell. Bound the integral by the right
            // and left sums of the decreasing derivative. Widths sum to MICRO.
            let mut m = mean_delta_u_j_mol
                .iter()
                .rev()
                .copied()
                .map(Span::read)
                .collect::<Result<Vec<_>>>()?;
            increasing(&mut m, "coupling derivative contradicts concavity")?;
            m.reverse();
            for (x, y) in lambda.windows(2).zip(m.windows(2)) {
                let width = units(x[1])? - units(x[0])?;
                result.lo += width * y[1].lo;
                result.hi += width * y[0].hi;
            }
        }
        Ok(result)
    }
}

struct Branch {
    g: Span,
    h: Vec<Span>,
}

impl Branch {
    fn prepare(input: &Phase, size: usize) -> Result<Self> {
        if input.h_j_mol.len() != size {
            return Err(domain("missing or extra enthalpy node", REFERENCE));
        }
        let mut h = input
            .h_j_mol
            .iter()
            .copied()
            .map(Span::read)
            .collect::<Result<Vec<_>>>()?;
        increasing(&mut h, "enthalpy contradicts nonnegative heat capacity")?;
        Ok(Self {
            g: input.reference.integrate()?,
            h,
        })
    }

    // G_s/T starts strictly above G_r/T and cannot decrease faster than it.
    // Eliminate the liquid from this comparison, even when its support is wide.
    fn dominated_by(&self, other: &Self) -> bool {
        self.g.lo > other.g.hi
            && self
                .h
                .iter()
                .skip(1)
                .zip(&other.h)
                .all(|(s, r)| s.hi <= r.lo)
    }

    fn heat_against(&self, name: &str, solid: &Self) -> Result<Vec<Span>> {
        // A nonnegative Cp bounds each phase by its own endpoint enthalpies.
        let heat = self
            .h
            .windows(2)
            .zip(solid.h.windows(2))
            .map(|(l, s)| Span {
                lo: l[0].lo - s[1].hi,
                hi: l[1].hi - s[0].lo,
            })
            .collect::<Vec<_>>();
        if heat.iter().any(|v| v.lo <= 0) {
            return Err(domain(
                format!("positive fusion enthalpy is unresolved for crystal {name}"),
                REFINE,
            ));
        }
        Ok(heat)
    }
}

// Signed floor or ceiling, never nearest. All divisors below are strictly positive.
fn divide(n: i128, d: i128, upper: bool) -> i128 {
    n.div_euclid(d) + i128::from(upper && n.rem_euclid(d) != 0)
}

fn outside_grid() -> fchem_elements::Refusal {
    domain(
        "liquid stability at the upper endpoint is unresolved",
        "Extend the phase calculations to higher temperatures or tighten the energy ranges.",
    )
}

/// Integrate d(ΔG/T)/dT = -ΔH/T². For constant H on [a,b],
/// G(b) = ((G(a)-H)b + Ha)/a. Increasing G(a) or decreasing H moves
/// the zero later. Each step rounds outward by less than 10^-12 J/mol.
fn crossing(grid: &[i128], heat: &[Span], initial: i128, upper: bool) -> Result<i128> {
    let mut g = initial;
    if g <= 0 {
        return Ok(grid[0]); // left-censored, never reported as the last crossing
    }
    for (ab, h) in grid.windows(2).zip(heat) {
        // If even maximal heat cannot reduce ΔG, this branch cannot cross.
        // Otherwise |g|, H <= 2 * 10^24 and a,b <= 10^12, so both products
        // and their sum fit in i128 with the full declared input limits.
        if g >= 2 * LIMIT * PICO {
            return Err(outside_grid());
        }
        let h = (if upper { h.lo } else { h.hi }) * MICRO;
        let (a, b) = (ab[0], ab[1]);
        let next = (g - h) * b + h * a;
        if next <= 0 {
            return Ok(divide(a * h, h - g, upper));
        }
        g = divide(next, a, upper);
        if g == 0 {
            return Ok(b);
        }
    }
    Err(outside_grid())
}

struct Crossing<'a> {
    name: &'a str,
    solid: &'a Branch,
    range: Span,
    heat: Vec<Span>,
}

impl<'a> Crossing<'a> {
    fn solve(name: &'a str, grid: &[i128], liquid: &Branch, solid: &'a Branch) -> Result<Self> {
        let heat = liquid.heat_against(name, solid)?;
        let initial = liquid.g.minus(solid.g);
        let range = Span {
            lo: crossing(grid, &heat, initial.lo, false)?,
            hi: crossing(grid, &heat, initial.hi, true)?,
        };
        Ok(Self {
            name,
            solid,
            range,
            heat,
        })
    }

    fn final_heat(&self, grid: &[i128], liquid: &Branch, window: Span) -> Result<Span> {
        if window.lo == window.hi
            && let Ok(at) = grid.binary_search(&window.lo)
        {
            return Ok(liquid.h[at].minus(self.solid.h[at]));
        }
        // Do not count a temperature cell ending just as the possible melting
        // window starts. The enthalpy at the shared node is covered on either side.
        grid.windows(2)
            .zip(&self.heat)
            .filter(|(ab, _)| ab[0] < window.hi && ab[1] > window.lo)
            .map(|(_, &range)| range)
            .reduce(Span::hull)
            .ok_or_else(|| domain("no enthalpy support at fusion", REFINE))
    }
}

struct Prepared<'a> {
    grid: Vec<i128>,
    liquid: Branch,
    solids: Vec<(&'a str, Branch)>,
}

/// The first yes is enclosed by the final two adjacent microkelvin ticks.
/// The caller checks that both endpoints really bracket the transition.
fn boundary(mut low: i128, mut high: i128, fits: impl Fn(i128) -> bool) -> (i128, i128) {
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if fits(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    (low, high)
}

/// Molar functions and cell sums use the same pressure, temperature and
/// phase-identity constraints. The two representations are never combined
/// within one substance.
fn temperatures<T>(pressure: Q, grid: &[Q], solids: &BTreeMap<String, T>) -> Result<Vec<i128>> {
    if units(pressure)? <= 0 {
        return Err(domain(
            "expected positive absolute pressure in Pa",
            REFERENCE,
        ));
    }
    if !(2..=MAX_TEMPERATURES).contains(&grid.len())
        || grid.iter().any(|&t| t <= Q::ZERO || t > Q::integer(MICRO))
        || grid.windows(2).any(|ab| ab[0] >= ab[1])
    {
        return Err(domain(
            "invalid temperatures for the isobar",
            "Give 2 to 256 strictly increasing positive temperatures in K, up to 1000000.",
        ));
    }
    if !(1..=MAX_SOLIDS).contains(&solids.len())
        || solids.keys().any(|s| {
            s.is_empty() || s.len() > 256 || s.trim() != s || s.chars().any(char::is_control)
        })
    {
        return Err(domain(
            "identify 1 to 32 distinct competing crystal forms",
            REFERENCE,
        ));
    }
    grid.iter().copied().map(units).collect()
}

#[derive(Debug, Clone)]
pub enum PhaseData {
    Molar(Isobar),
    Cell(cell::Cell),
}

impl PhaseData {
    pub fn pressure_pa(&self) -> Q {
        match self {
            Self::Molar(m) => m.pressure_pa,
            Self::Cell(c) => c.pressure_pa,
        }
    }
}

impl Isobar {
    fn prepare(&self) -> Result<Prepared<'_>> {
        let grid = temperatures(self.pressure_pa, &self.grid_k, &self.crystals)?;
        let liquid = Branch::prepare(&self.liquid, grid.len())?;
        let solids = self
            .crystals
            .iter()
            .map(|(name, p)| Ok((name.as_str(), Branch::prepare(p, grid.len())?)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Prepared {
            grid,
            liquid,
            solids,
        })
    }

    /// Find the last of the solid crossings. Excluded forms are either
    /// dominated on the whole grid or have definitely crossed earlier.
    pub fn fusion(&self) -> Result<Fusion> {
        let Prepared {
            grid,
            liquid,
            solids,
        } = self.prepare()?;
        let mut roots = Vec::new();
        let mut dominated = Vec::new();
        let mut solid_g_j_mol = BTreeMap::new();
        for (name, solid) in &solids {
            solid_g_j_mol.insert((*name).to_owned(), solid.g.output(PICO)?);
            if solids.iter().any(|(_, other)| solid.dominated_by(other)) {
                dominated.push((*name).to_owned());
            } else {
                roots.push(Crossing::solve(name, &grid, &liquid, solid)?);
            }
        }

        // The stable solid minimizes G_s, hence maximizes G_l - G_s.
        let last = roots
            .iter()
            .map(|r| r.range)
            .reduce(|a, b| Span {
                lo: a.lo.max(b.lo),
                hi: a.hi.max(b.hi),
            })
            .ok_or_else(|| domain("no competing solid", REFERENCE))?;
        if last.lo <= grid[0] {
            return Err(domain(
                "solid stability at the lower endpoint is unresolved",
                "Extend the phase calculations to lower temperatures or tighten the energy ranges.",
            ));
        }

        let mut possible_last = Vec::new();
        let mut earlier = Vec::new();
        let mut hull: Option<Span> = None;
        for root in roots {
            if root.range.hi < last.lo {
                earlier.push(root.name.to_owned());
                continue;
            }
            let window = Span {
                lo: last.lo,
                hi: root.range.hi,
            };
            let heat = root.final_heat(&grid, &liquid, window)?;
            hull = Some(hull.map_or(heat, |prev| prev.hull(heat)));
            possible_last.push(Candidate {
                crystal: root.name.to_owned(),
                tm_k: window.output(MICRO)?,
                heat_j_mol: heat.output(MICRO)?,
            });
        }
        Ok(Fusion {
            tm_k: last.output(MICRO)?,
            heat_j_mol: hull
                .ok_or_else(|| domain("no final solid identified", REFINE))?
                .output(MICRO)?,
            possible_last,
            earlier,
            dominated,
            liquid_g_j_mol: liquid.g.output(PICO)?,
            solid_g_j_mol,
        })
    }
}

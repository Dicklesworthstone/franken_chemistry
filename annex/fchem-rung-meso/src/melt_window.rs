//! Equilibrium heat between two temperatures for a binary mixture (§38, BD-554).
//!
//! At fixed pressure the only phases are pure crystals and one ideal liquid.
//! Each heat of fusion is constant. This excludes sensible heat, nucleation,
//! cooling history and any claim about the rate of heat transfer.

use fchem_elements::enclosure::{Interval, decay_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Result};

use crate::domain;

pub mod recipes;

/// Pure properties, held fixed over the composition sweep.
#[derive(Clone, Copy, Debug)]
pub struct Component {
    pub molar_mass_g_mol: Rational,
    pub melting_k: Rational,
    pub fusion_j_g: Rational,
}

#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub first: Component,
    pub second: Component,
    /// Continuous mass fraction of the first feed in the combined core.
    pub first_share: RationalInterval,
    pub cold_k: Rational,
    pub hot_k: Rational,
}

/// At a liquidus boundary the last crystal of this component disappears.
/// If arithmetic cannot distinguish a boundary from an end of the recipe
/// range, the witness is the boundary projected onto that range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Low,
    High,
    ColdFirst,
    ColdSecond,
    HotFirst,
    HotSecond,
}

/// All masses in grams per gram of the two feeds together. No shell or foam.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub first_liquid: Interval,
    pub second_liquid: Interval,
    pub liquid: Interval,
    pub separate_liquid: Interval,
    full: [bool; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Witness {
    pub site: Site,
    pub first_share: Interval,
    pub cold: State,
    pub hot: State,
    pub pooled_j_g: Interval,
    pub separate_j_g: Interval,
    /// Pooled minus separate at this same composition.
    pub gain_j_g: Interval,
}

/// Enclose each extreme independently. In particular min.hi() still has
/// to be attainable or beaten by at least one feasible composition.
#[derive(Clone, Copy, Debug)]
pub struct Extrema {
    pub min: Interval,
    pub max: Interval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    PooledHigher,
    SeparateHigher,
    BothSigns,
    Equal,
    PooledOrEqual,
    SeparateOrEqual,
    Unresolved,
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub pooled_j_g: Extrema,
    pub separate_j_g: Extrema,
    pub gain_j_g: Extrema,
    pub comparison: Comparison,
    pub witnesses: Vec<Witness>,
}

fn zero() -> Interval {
    Interval::point(0.0)
}

fn one() -> Interval {
    Interval::point(1.0)
}

fn min(a: Interval, b: Interval) -> Interval {
    Interval::new(a.lo().min(b.lo()), a.hi().min(b.hi()))
}

fn max(a: Interval, b: Interval) -> Interval {
    Interval::new(a.lo().max(b.lo()), a.hi().max(b.hi()))
}

// Do not smear structural zeros across zero by outward rounding.
fn add(a: Interval, b: Interval) -> Interval {
    if a == zero() {
        b
    } else if b == zero() {
        a
    } else if a.lo() >= 0.0 && b.lo() >= 0.0 {
        max(zero(), a + b)
    } else if a.hi() <= 0.0 && b.hi() <= 0.0 {
        min(zero(), a + b)
    } else {
        a + b
    }
}

fn amount(factor: Interval, grams: Interval) -> Interval {
    if grams == zero() || factor == zero() {
        zero()
    } else {
        max(zero(), factor * grams)
    }
}

impl Extrema {
    fn over(first: Witness, rest: &[Witness], get: fn(&Witness) -> Interval) -> Self {
        let at = get(&first);
        rest.iter().fold(Self { min: at, max: at }, |span, row| {
            let x = get(row);
            Self {
                min: min(span.min, x),
                max: max(span.max, x),
            }
        })
    }

    fn comparison(self) -> Comparison {
        if self.min.lo() > 0.0 {
            Comparison::PooledHigher
        } else if self.max.hi() < 0.0 {
            Comparison::SeparateHigher
        } else if self.min.hi() < 0.0 && self.max.lo() > 0.0 {
            Comparison::BothSigns
        } else if self.min.lo() == 0.0 && self.max.hi() == 0.0 {
            Comparison::Equal
        } else if self.min.lo() >= 0.0 && self.max.lo() > 0.0 {
            Comparison::PooledOrEqual
        } else if self.max.hi() <= 0.0 && self.min.hi() < 0.0 {
            Comparison::SeparateOrEqual
        } else {
            Comparison::Unresolved
        }
    }
}

const ENDPOINT: &str = "Shift the temperature clear of coexistence or measure the phase fractions and integrated heat of both arrangements there.";

// Gas constant in J/(mol K), same decimal as the BD-554 reference.
fn saturation(p: Component, t: Rational) -> Result<Interval> {
    if t == p.melting_k {
        return Err(domain(
            "an endpoint is a pure melting point in the separate arrangement",
            ENDPOINT,
        ));
    }
    if t > p.melting_k {
        // Inactive upper constraint on mole fraction.
        return Ok(one());
    }
    let r = rational_enclosure(Rational::new(831_446_261_815_324, 100_000_000_000_000)?);
    let tm = rational_enclosure(p.melting_k);
    let t = rational_enclosure(t);
    let molar = rational_enclosure(p.fusion_j_g) * rational_enclosure(p.molar_mass_g_mol);
    let depth = molar * (tm - t) / (r * t * tm);
    decay_enclosure(depth)
        .filter(|s| s.hi() < 1.0)
        .ok_or_else(|| {
            domain(
                "cannot resolve the liquidus near a pure melting point",
                ENDPOINT,
            )
        })
}

#[derive(Clone, Copy)]
enum Limit {
    Solid,
    Liquid,
    /// Upper bound on liquid grams of this component per gram of the other.
    Ratio(Interval),
}

impl Limit {
    fn dissolved(self, mass: Interval, other: Interval) -> (Interval, bool) {
        match self {
            Self::Solid => (zero(), mass == zero()),
            Self::Liquid => (mass, true),
            Self::Ratio(q) => {
                let cap = amount(q, other);
                // Equality of the two enclosures alone would not establish this.
                (min(mass, cap), cap.lo() >= mass.hi())
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Equilibrium([Limit; 2]);

impl Equilibrium {
    fn at(feeds: [Component; 2], used: [bool; 2], t: Rational) -> Result<Self> {
        let [a, b] = feeds;
        // At a pure recipe the absent component places no constraint.
        let sa = if used[0] { saturation(a, t)? } else { zero() };
        let sb = if used[1] { saturation(b, t)? } else { zero() };
        if sa != one() && sb != one() {
            if !used[0] || !used[1] {
                return Ok(Self([Limit::Solid; 2]));
            }
            // Same dead band about eutectic coexistence as BD-554. No
            // lever rule fixes the amount of liquid with both solids present.
            let sum = sa + sb;
            if sum.hi() < (1.0_f64 - 1e-10).next_down() {
                return Ok(Self([Limit::Solid; 2]));
            }
            if sum.lo() <= (1.0_f64 + 1e-10).next_up() {
                return Err(domain(
                    "cannot resolve the liquid fraction at a eutectic endpoint",
                    ENDPOINT,
                ));
            }
        }
        // At most one pure solid remains. For saturated i all of j is
        // liquid, n_i = s_i n_j/(1-s_i). Convert to grams *before* applying
        // the available-mass cap. A component above its pure melt is free.
        let ma = rational_enclosure(a.molar_mass_g_mol);
        let mb = rational_enclosure(b.molar_mass_g_mol);
        let limit = |s, own: Interval, other: Interval| {
            if s == one() {
                Limit::Liquid
            } else if s == zero() {
                Limit::Solid
            } else {
                Limit::Ratio(max(zero(), own * s / (other * (one() - s))))
            }
        };
        Ok(Self([limit(sa, ma, mb), limit(sb, mb, ma)]))
    }

    fn state(self, grams: [Interval; 2], all_liquid: bool) -> State {
        let [a, b] = self.0;
        let [ma, mb] = grams;
        let separate_liquid = match (a, b) {
            (Limit::Liquid, Limit::Liquid) => one(),
            (Limit::Liquid, _) => ma,
            (_, Limit::Liquid) => mb,
            _ => zero(),
        };
        let (first_liquid, first_full) = if all_liquid {
            (ma, true)
        } else {
            a.dissolved(ma, mb)
        };
        let (second_liquid, second_full) = if all_liquid {
            (mb, true)
        } else {
            b.dissolved(mb, ma)
        };
        let full = [first_full, second_full];
        let liquid = if first_full && second_full {
            one()
        } else {
            min(one(), add(first_liquid, second_liquid))
        };
        State {
            first_liquid,
            second_liquid,
            liquid,
            separate_liquid,
            full,
        }
    }
}

fn recipe(first: Rational) -> Result<[Interval; 2]> {
    let share = |x| {
        if x == Rational::ONE {
            one()
        } else {
            min(one(), rational_enclosure(x))
        }
    };
    Ok([share(first), share(Rational::ONE.checked_sub(first)?)])
}

struct Sweep {
    heats: [Interval; 2],
    cold: Equilibrium,
    hot: Equilibrium,
}

impl Sweep {
    fn evaluate(&self, site: Site, grams: [Interval; 2], interior: bool) -> Witness {
        let cold_limit = interior && matches!(site, Site::ColdFirst | Site::ColdSecond);
        let hot_limit = interior && matches!(site, Site::HotFirst | Site::HotSecond);
        // At an interior liquidus the entire feed is liquid. Warming cannot
        // make either component recrystallize in this constant-heat model.
        let cold = self.cold.state(grams, cold_limit);
        let hot = self.hot.state(grams, hot_limit || cold_limit);
        let mut pooled = zero();
        let mut separate = zero();
        let mut gain = zero();
        for (i, (before, after)) in [
            (cold.first_liquid, hot.first_liquid),
            (cold.second_liquid, hot.second_liquid),
        ]
        .into_iter()
        .enumerate()
        {
            let delta = if cold.full[i] || after == zero() {
                zero()
            } else if before == zero() {
                after
            } else {
                min(grams[i], max(zero(), after - before))
            };
            let heat = amount(self.heats[i], delta);
            pooled = add(pooled, heat);
            // If this pure component melts in the window, the difference
            // is exactly minus its already-liquid amount at the start.
            // Subtracting two independently optimized totals loses this.
            if matches!(self.hot.0[i], Limit::Liquid) && !matches!(self.cold.0[i], Limit::Liquid) {
                separate = add(separate, amount(self.heats[i], grams[i]));
                gain = add(gain, -amount(self.heats[i], before));
            } else {
                gain = add(gain, heat);
            }
        }
        Witness {
            site,
            first_share: grams[0],
            cold,
            hot,
            pooled_j_g: pooled,
            separate_j_g: separate,
            gain_j_g: gain,
        }
    }

    fn boundaries(&self, low: [Interval; 2], high: [Interval; 2], rows: &mut Vec<Witness>) {
        for (state, sites) in [
            (self.cold, [Site::ColdFirst, Site::ColdSecond]),
            (self.hot, [Site::HotFirst, Site::HotSecond]),
        ] {
            for (i, (limit, site)) in state.0.into_iter().zip(sites).enumerate() {
                let Limit::Ratio(q) = limit else { continue };
                // At the kink m_i = q m_j and m_i + m_j = 1. Compute
                // both directly to preserve a small minority component.
                let den = one() + q;
                let mut pair = [min(one(), max(zero(), q / den)), min(one(), one() / den)];
                pair.swap(0, i);
                let [a, b] = pair;
                if a.hi() < low[0].lo() || a.lo() > high[0].hi() {
                    continue;
                }
                let interior = a.lo() > low[0].hi() && a.hi() < high[0].lo();
                let grams = [max(low[0], min(high[0], a)), max(high[1], min(low[1], b))];
                rows.push(self.evaluate(site, grams, interior));
            }
        }
    }
}

impl Window {
    /// At fixed temperature each dissolved mass is the minimum of two
    /// affine functions of first_share, or zero. The two endpoint heats
    /// and their paired difference are affine between successive kinks.
    /// Hence at most two recipe ends and four changes of slope suffice.
    pub fn compare(self) -> Result<Answer> {
        self.prepare()?.over(self.first_share)
    }

    // Freeze the endpoint equilibria for this range and any of its subsets.
    fn prepare(self) -> Result<Sweep> {
        let feeds = [self.first, self.second];
        if feeds.iter().any(|p| {
            p.molar_mass_g_mol <= Rational::ZERO
                || p.fusion_j_g <= Rational::ZERO
                || p.melting_k <= Rational::ZERO
        }) {
            return Err(domain(
                "pure molar masses, melting points and heats of fusion must be positive",
                "Supply the molar masses in g/mol and pure melting measurements in K and J/g.",
            ));
        }
        if self.cold_k <= Rational::ZERO || self.hot_k <= self.cold_k {
            return Err(domain(
                "expected a positive, increasing heating interval",
                "Supply the two endpoint temperatures in K, cold first.",
            ));
        }
        let (lo, hi) = (self.first_share.lo(), self.first_share.hi());
        if lo < Rational::ZERO || hi > Rational::ONE {
            return Err(domain(
                "the first feed must account for a share in [0, 1]",
                "Weigh the two feeds and give the mass fraction of the first in their sum.",
            ));
        }
        let used = [hi > Rational::ZERO, lo < Rational::ONE];
        Ok(Sweep {
            heats: feeds.map(|p| rational_enclosure(p.fusion_j_g)),
            cold: Equilibrium::at(feeds, used, self.cold_k)?,
            hot: Equilibrium::at(feeds, used, self.hot_k)?,
        })
    }
}

impl Sweep {
    fn over(&self, share: RationalInterval) -> Result<Answer> {
        let (lo, hi) = (share.lo(), share.hi());
        let low = recipe(lo)?;
        let first = self.evaluate(Site::Low, low, false);
        let mut witnesses = vec![first];
        if lo < hi {
            let high = recipe(hi)?;
            witnesses.push(self.evaluate(Site::High, high, false));
            self.boundaries(low, high, &mut witnesses);
        }
        let rest = &witnesses[1..];
        let gain_j_g = Extrema::over(first, rest, |w| w.gain_j_g);
        Ok(Answer {
            pooled_j_g: Extrema::over(first, rest, |w| w.pooled_j_g),
            separate_j_g: Extrema::over(first, rest, |w| w.separate_j_g),
            gain_j_g,
            comparison: gain_j_g.comparison(),
            witnesses,
        })
    }
}

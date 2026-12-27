//! One fixed binary recipe, heated with the cores pooled or kept separate.
//!
//! The endpoint check comes from the same Window used by meso melt-window.
//! Conduction needs the path between them too. A vertical segment in H(T)
//! consumes heat at constant temperature, including *part* of a eutectic jump.

use super::{Answer, Contact, Heating, Layer, Moment};
use crate::domain;
use crate::melt_window::{Component, Window};
use fchem_elements::enclosure::{Interval, rational_enclosure};
use fchem_elements::{Rational, Result};

const KELVIN: f64 = 273.15;
const GAS: f64 = 8.314_462_618_153_24;
// Resolution of the smooth part of the inverse table, separate from grid refinement.
const RESOLUTION_K: f64 = 1e-6;
const MAX_KNOTS: usize = 32768;
const REPAIR: &str = "Check the pure melting measurements and composition, or supply a complete heating scan of the foam.";

fn value(x: Rational) -> f64 {
    rational_enclosure(x).midpoint()
}

#[derive(Clone, Copy)]
struct Feed {
    melt: f64,
    // Amount of this component per gram of core, in moles.
    mol: f64,
    // Molar heat of fusion divided by R, in K.
    b: f64,
    // Heat in J/kg of foam if all of this component melts.
    heat: f64,
}

impl Feed {
    fn new(component: Component, share: Rational, loading: f64) -> Self {
        let mass = value(component.molar_mass_g_mol);
        let fusion = value(component.fusion_j_g);
        Self {
            melt: value(component.melting_k),
            mol: value(share) / mass,
            b: mass * fusion / GAS,
            heat: (1000.0 * loading) * (value(share) * fusion),
        }
    }

    // (1-s)/s for the equilibrium mole fraction s, below the pure melt.
    fn odds(self, t: f64) -> f64 {
        (self.b * (self.melt - t) / (t * self.melt)).exp_m1()
    }

    // Temperature at which the pure solid can just dissolve into the feed.
    fn liquidus(self, other: Self) -> f64 {
        1.0 / (self.melt.recip() + (other.mol / self.mol).ln_1p() / self.b)
    }
}

fn eutectic(a: Feed, b: Feed) -> f64 {
    // s_a+s_b=1 iff the product of the two odds is one. This form
    // avoids rounding an almost pure saturated solution to one.
    let (mut lo, mut hi) = (0.0_f64, a.melt.min(b.melt));
    for _ in 0..80 {
        let t = lo.midpoint(hi);
        if t == lo || t == hi {
            break;
        }
        if a.odds(t) * b.odds(t) > 1.0 {
            lo = t;
        } else {
            hi = t;
        }
    }
    lo.midpoint(hi)
}

/// The same foam and the same mass of both feeds in two arrangements.
#[derive(Clone, Debug)]
pub struct PairContact {
    pub pooled: CoreLayer,
    pub separate: CoreLayer,
}

impl PairContact {
    /// Temperatures come from the window (K). The mass fraction of the first
    /// feed is relative to the core. Loading is core mass per mass of foam.
    /// The supplied layer describes the whole foam without its transition.
    pub fn new(
        layer: Layer,
        window: Window,
        loading: Rational,
        resistance_m2_k_w: f64,
    ) -> Result<Self> {
        let first = window.first_share.lo();
        if first != window.first_share.hi() {
            return Err(domain(
                "contact requires one fixed recipe",
                "Weigh the first feed and the whole core and give their mass ratio.",
            ));
        }
        if loading <= Rational::ZERO || loading > Rational::ONE || layer.melting.is_some() {
            return Err(domain(
                "supply one active loading in (0, 1] and no other transition",
                "Give the core mass fraction and the sensible heat capacity of the whole foam.",
            ));
        }
        let endpoints = window.compare()?.witnesses[0];
        let (cold, hot) = (value(window.cold_k), value(window.hot_k));
        let contact = Contact {
            start_c: cold - KELVIN,
            skin_c: hot - KELVIN,
            resistance_m2_k_w,
        };
        if !layer.valid(&contact, 1.0) || contact.start_c >= contact.skin_c {
            return Err(domain(
                "invalid layer, contact resistance or unresolved temperature rise",
                "Measure positive layer properties, a nonnegative contact resistance and distinct endpoint temperatures.",
            ));
        }
        let loading = value(loading);
        let a = Feed::new(window.first, first, loading);
        let b = Feed::new(window.second, Rational::ONE.checked_sub(first)?, loading);
        let total = a.heat + b.heat;
        let scale = 1000.0 * loading;
        let build = |table: Table, expected: Interval| {
            let arm = CoreLayer {
                layer,
                contact,
                total,
                knots: table.knots,
            };
            let absorbed = arm.last().latent - arm.knots[0].latent;
            let slack = 1e-10 * total;
            if !absorbed.is_finite()
                || !arm.most_j_m2().is_finite()
                || arm.most_j_m2() <= 0.0
                || !expected.lo().is_finite()
                || !expected.hi().is_finite()
                || absorbed < scale * expected.lo() - slack
                || absorbed > scale * expected.hi() + slack
            {
                return Err(domain(
                    "the heating path does not resolve the endpoint heat",
                    REPAIR,
                ));
            }
            Ok(arm)
        };
        let table = || Table {
            cold,
            hot,
            cp: layer.heat_capacity_j_kg_k,
            knots: Vec::new(),
        };
        let separate = build(table().separate(a, b)?, endpoints.separate_j_g)?;
        let pooled = if a.mol == 0.0 || b.mol == 0.0 {
            separate.clone()
        } else {
            build(table().pooled(a, b)?, endpoints.pooled_j_g)?
        };
        Ok(Self { pooled, separate })
    }
}

#[derive(Clone, Copy, Debug)]
struct Knot {
    t_c: f64,
    latent: f64,
    // Enthalpy relative to the initial state, J/kg of foam.
    h: f64,
}

struct Table {
    cold: f64,
    hot: f64,
    cp: f64,
    knots: Vec<Knot>,
}

impl Table {
    fn push(&mut self, t: f64, latent: f64) -> Result<()> {
        let t_c = t - KELVIN;
        let initial = self.knots.first().map_or(latent, |k| k.latent);
        let h = self.cp * (t_c - (self.cold - KELVIN)) + (latent - initial);
        if !h.is_finite()
            || !latent.is_finite()
            || self.knots.len() >= MAX_KNOTS
            || self
                .knots
                .last()
                .is_some_and(|p| t_c < p.t_c || h <= p.h || latent < p.latent)
        {
            return Err(domain(
                "cannot resolve a monotone heating path at this precision",
                REPAIR,
            ));
        }
        self.knots.push(Knot { t_c, latent, h });
        Ok(())
    }

    fn separate(mut self, a: Feed, b: Feed) -> Result<Self> {
        let mut feeds = [a, b];
        feeds.sort_by(|a, b| a.melt.total_cmp(&b.melt));
        let mut q = 0.0;
        for feed in feeds {
            if feed.heat == 0.0 {
                continue;
            }
            if feed.melt == self.cold || feed.melt == self.hot {
                return Err(domain(
                    "cannot distinguish an endpoint from a pure melt",
                    REPAIR,
                ));
            }
            if feed.melt < self.cold {
                q += feed.heat;
            }
        }
        self.push(self.cold, q)?;
        for f in feeds {
            if f.heat > 0.0 && self.cold < f.melt && f.melt < self.hot {
                // If both pure melts coincide, continue the same plateau.
                if self.knots.last().unwrap().t_c != f.melt - KELVIN {
                    self.push(f.melt, q)?;
                }
                q += f.heat;
                self.push(f.melt, q)?;
            }
        }
        self.push(self.hot, q)?;
        Ok(self)
    }

    fn pooled(mut self, a: Feed, b: Feed) -> Result<Self> {
        let te = eutectic(a, b);
        let (ta, tb) = (a.liquidus(b), b.liquidus(a));
        let finish = ta.max(tb);
        // At the eutectic composition the whole transition is a jump.
        // The two ways of computing its temperature can round apart.
        let finish = if finish - te <= 8.0 * f64::EPSILON * te {
            te
        } else {
            finish
        };
        let total = a.heat + b.heat;
        let (solid, other) = if ta > tb { (a, b) } else { (b, a) };
        // Above the eutectic at most one solid remains. All the other
        // component is liquid. Apply the lever rule in moles, not grams.
        let liquid = |t: f64| {
            if t >= finish {
                total
            } else {
                let share = other.mol / (solid.mol * solid.odds(t));
                other.heat + solid.heat * share.min(1.0)
            }
        };
        if te == self.cold || te == self.hot {
            return Err(domain(
                "cannot distinguish an endpoint from a eutectic",
                REPAIR,
            ));
        }
        self.push(
            self.cold,
            if self.cold < te {
                0.0
            } else {
                liquid(self.cold)
            },
        )?;
        if self.cold < te && te < self.hot {
            self.push(te, 0.0)?;
            self.push(te, liquid(te))?;
        }
        let (left, right) = (self.cold.max(te), self.hot.min(finish));
        if left < right {
            self.smooth(left, right, &liquid)?;
        }
        if right < self.hot || left >= right {
            self.push(self.hot, if self.hot < te { 0.0 } else { total })?;
        }
        Ok(self)
    }

    // On the single-solid branch H(T) is convex. Its chord gap is
    // concave, zero at either end, so its maximum is at most twice
    // the midpoint gap. Division by cp bounds the inverse error in K.
    fn smooth(&mut self, lo: f64, hi: f64, liquid: &impl Fn(f64) -> f64) -> Result<()> {
        let mid = lo.midpoint(hi);
        let end = liquid(hi);
        let gap = self.knots.last().unwrap().latent.midpoint(end) - liquid(mid);
        if hi - lo <= RESOLUTION_K || 2.0 * gap.abs() <= self.cp * RESOLUTION_K {
            return self.push(hi, end);
        }
        if mid == lo || mid == hi {
            return Err(domain(
                "cannot resolve the single-solid heating branch",
                REPAIR,
            ));
        }
        self.smooth(lo, mid, liquid)?;
        self.smooth(mid, hi, liquid)
    }
}

/// One arrangement, restricted to this contact's heating interval.
#[derive(Clone, Debug)]
pub struct CoreLayer {
    layer: Layer,
    contact: Contact,
    // Fusion heat per kg of foam from fully solid to fully liquid.
    total: f64,
    knots: Vec<Knot>,
}

impl CoreLayer {
    fn last(&self) -> &Knot {
        &self.knots[self.knots.len() - 1]
    }

    /// Fusion heat per square metre, including transitions outside this contact.
    #[must_use]
    pub fn capacity_j_m2(&self) -> f64 {
        self.layer.density_kg_m3 * self.layer.thickness_m * self.total
    }

    /// Fraction of the fusion heat already spent at the initial temperature.
    /// This is heat-weighted, even when the two heats per gram differ.
    #[must_use]
    pub fn initial_share(&self) -> f64 {
        self.knots[0].latent / self.total
    }

    /// Fraction spent if the whole layer reaches the skin temperature.
    #[must_use]
    pub fn final_share(&self) -> f64 {
        self.last().latent / self.total
    }

    /// Heat above the initial state when the whole foam reaches the skin temperature.
    #[must_use]
    pub fn most_j_m2(&self) -> f64 {
        self.layer.limit(&self.contact, self)
    }

    /// Heat absorbed by melting since contact began, averaged over the whole layer.
    #[must_use]
    pub fn fusion_j_m2(&self, moment: &Moment) -> f64 {
        self.capacity_j_m2() * (moment.melted - self.initial_share()).max(0.0)
    }

    /// Temperature at the given J/kg above the cold state. Vertical jumps
    /// in enthalpy invert to plateaux. Outside this contact return None.
    #[must_use]
    pub fn temperature_c(&self, h: f64) -> Option<f64> {
        (0.0..=self.last().h)
            .contains(&h)
            .then(|| self.temperature(h))
    }

    /// Calculate with a specified grid. None for invalid time or excessive work.
    #[must_use]
    pub fn touched(&self, seconds: f64, cells: usize) -> Option<Moment> {
        self.layer
            .follow(&self.contact, seconds, cells, self)
            .map(|r| r.moment)
    }

    /// Estimate heat and flow with the same cell and time refinement as Layer.
    #[must_use]
    pub fn after(&self, seconds: f64) -> Option<Answer> {
        self.layer.refine(&self.contact, seconds, self)
    }

    fn at_heat(&self, h: f64, field: impl Fn(&Knot) -> f64) -> f64 {
        if h.is_nan() {
            return f64::NAN;
        }
        if h <= 0.0 {
            return field(&self.knots[0]);
        }
        if h >= self.last().h {
            return field(self.last());
        }
        let i = self.knots.partition_point(|k| k.h < h);
        let (a, b) = (&self.knots[i - 1], &self.knots[i]);
        field(a) + (field(b) - field(a)) * ((h - a.h) / (b.h - a.h))
    }
}

impl Heating for CoreLayer {
    fn enthalpy(&self, t_c: f64) -> f64 {
        if t_c.is_nan() {
            return f64::NAN;
        }
        if t_c <= self.contact.start_c {
            return 0.0;
        }
        if t_c >= self.contact.skin_c {
            return self.last().h;
        }
        // Take the top of a jump for the possible hidden surface front.
        let i = self.knots.partition_point(|k| k.t_c <= t_c);
        let (a, b) = (&self.knots[i - 1], &self.knots[i]);
        a.h + (b.h - a.h) * ((t_c - a.t_c) / (b.t_c - a.t_c))
    }

    fn temperature(&self, h: f64) -> f64 {
        self.at_heat(h, |k| k.t_c)
    }

    fn share(&self, h: f64) -> f64 {
        // Temperature alone loses partially consumed jumps.
        self.at_heat(h, |k| k.latent) / self.total
    }

    fn transition_j_kg(&self) -> f64 {
        self.total
    }

    fn extra_front(&self, surface: f64, first: f64) -> f64 {
        0.5 * (self.share(surface) - self.share(first)).max(0.0) * self.total
    }
}

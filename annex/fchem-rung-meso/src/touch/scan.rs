//! A sensible heat capacity plus a supplied heating curve. The ordinate is
//! excess J/(kg K) of the whole specimen, piecewise linear between samples
//! and zero outside. The scan is used as an instantaneous local law. This is
//! a conditional calculation for heating, with no kinetics or cooling law.

use super::{Answer, Contact, Heating, Layer, Moment};
use fchem_formulation::basis::pcm_budget::trace::MAX_DSC_SAMPLES;

#[derive(Clone, Debug)]
struct Knot {
    t: f64,
    excess: f64,
    area: f64,
    h: f64,
}

impl Knot {
    /// Excess area through a distance x from this knot. Integrating a
    /// trapezoid avoids subtracting two almost equal sensible heats.
    fn through(&self, next: &Self, x: f64) -> f64 {
        let right = self.excess + (next.excess - self.excess) * (x / (next.t - self.t));
        self.area + x * (self.excess + right) * 0.5
    }
}

/// A layer with exactly one measured or hypothetical excess heating profile.
#[derive(Clone, Debug)]
pub struct ScannedLayer {
    layer: Layer,
    knots: Vec<Knot>,
}

impl ScannedLayer {
    /// Pair a plain layer with ordered (°C, excess J/(kg K)) observations.
    /// The profile already accounts for the loading of the specimen.
    pub fn new(layer: Layer, profile: &[(f64, f64)]) -> Result<Self, &'static str> {
        if layer.melting.is_some() {
            return Err("the layer already includes a transition");
        }
        let c = layer.heat_capacity_j_kg_k;
        if [
            c,
            layer.thickness_m,
            layer.conductivity_w_m_k,
            layer.density_kg_m3,
        ]
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
        {
            return Err("layer properties must be finite and positive");
        }
        if !(2..=MAX_DSC_SAMPLES).contains(&profile.len()) {
            return Err("the curve needs 2 to 4096 observations");
        }
        let mut knots = Vec::<Knot>::with_capacity(profile.len());
        for &(t, excess) in profile {
            if !t.is_finite()
                || !excess.is_finite()
                || excess < 0.0
                || !(c + excess).powi(2).is_normal()
            {
                return Err("invalid temperature or excess heat capacity");
            }
            let mut area = 0.0;
            let mut h = 0.0;
            if let Some(left) = knots.last() {
                if t <= left.t {
                    return Err("sample temperatures must increase strictly at working precision");
                }
                area = left.area + 0.5 * (t - left.t) * (left.excess + excess);
                h = c * (t - profile[0].0) + area;
                if !h.is_finite() || h <= left.h {
                    return Err("enthalpy must increase strictly at working precision");
                }
            }
            knots.push(Knot { t, excess, area, h });
        }
        let curve = Self { layer, knots };
        if !curve.last().area.is_normal() {
            return Err("a curve with zero area has no defined share of signal");
        }
        Ok(curve)
    }

    fn last(&self) -> &Knot {
        &self.knots[self.knots.len() - 1]
    }

    fn area(&self, t: f64) -> f64 {
        // No knot compares less than NaN. Returning zero in that case
        // would make an unknown temperature look like a cold start.
        if t.is_nan() {
            return f64::NAN;
        }
        let at = self.knots.partition_point(|p| p.t < t);
        if at == 0 {
            0.0
        } else if at == self.knots.len() {
            self.last().area
        } else {
            let left = &self.knots[at - 1];
            left.through(&self.knots[at], t - left.t)
        }
    }

    /// J/kg relative to the first temperature of the scan.
    #[must_use]
    pub fn enthalpy_j_kg(&self, t_c: f64) -> f64 {
        self.layer.heat_capacity_j_kg_k * (t_c - self.knots[0].t) + self.area(t_c)
    }

    /// Invert the integral of each linear segment, including sensible heat.
    #[must_use]
    pub fn temperature_c(&self, h: f64) -> f64 {
        let c = self.layer.heat_capacity_j_kg_k;
        if h <= 0.0 || !h.is_finite() {
            return self.knots[0].t + h / c;
        }
        if h >= self.last().h {
            return self.last().t + (h - self.last().h) / c;
        }
        let at = self.knots.partition_point(|p| p.h <= h);
        let (left, right) = (&self.knots[at - 1], &self.knots[at]);
        // For linear capacity C, d(C²)/dh = 2 dC/dT is constant. Interpolate
        // C² in enthalpy, then divide the heat by the mean capacity. This
        // also works for flat and falling segments, without root subtraction.
        let (a, b) = (c + left.excess, c + right.excess);
        let part = (h - left.h) / (right.h - left.h);
        let here = ((1.0 - part) * a * a + part * b * b).sqrt();
        left.t + (right.t - left.t) * (part * (a + b) / (a + here)).min(1.0)
    }

    /// Integrated excess heat of the whole profile, per current kg of foam.
    #[must_use]
    pub fn transition_heat_j_kg(&self) -> f64 {
        self.last().area
    }

    /// Fraction of scan heat below this temperature. No phase assignment.
    #[must_use]
    pub fn transition_share(&self, t_c: f64) -> f64 {
        (self.area(t_c) / self.last().area).clamp(0.0, 1.0)
    }

    /// Heat taken up when the entire foam reaches the skin temperature.
    #[must_use]
    pub fn most_j_m2(&self, contact: &Contact) -> f64 {
        self.layer.limit(contact, self)
    }

    /// Heating with a fixed number of cells, subject to the same work limit as a plain layer.
    #[must_use]
    pub fn touched(&self, contact: &Contact, seconds: f64, cells: usize) -> Option<Moment> {
        self.layer
            .follow(contact, seconds, cells, self)
            .map(|run| run.moment)
    }

    /// Heating with a numerical error estimate from grid refinement.
    #[must_use]
    pub fn after(&self, contact: &Contact, seconds: f64) -> Option<Answer> {
        self.layer.refine(contact, seconds, self)
    }
}

impl Heating for ScannedLayer {
    fn enthalpy(&self, t_c: f64) -> f64 {
        self.enthalpy_j_kg(t_c)
    }

    fn temperature(&self, h: f64) -> f64 {
        self.temperature_c(h)
    }

    fn share(&self, h: f64) -> f64 {
        self.transition_share(self.temperature_c(h))
    }

    fn transition_j_kg(&self) -> f64 {
        self.last().area
    }

    fn extra_front(&self, surface: f64, first: f64) -> f64 {
        0.5 * (self.share(surface) - self.share(first)).max(0.0) * self.last().area
    }
}

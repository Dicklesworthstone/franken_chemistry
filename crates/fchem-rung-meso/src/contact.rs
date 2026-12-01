//! Ideal contact between two homogeneous semi-infinite sensible-heat bodies.
//!
//! These closed forms implement plan §16.2 and Appendix E.11: constant positive
//! conductivity, density and specific heat, perfect contact, and no phase change,
//! contact resistance, radiation or perfusion. The enclosures describe this
//! declared model. They do not establish a finite product's validity or admission.

use fchem_elements::enclosure::{interval_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;
use fs_ivl::Interval;

use crate::{domain, material_positive, positive_range};

fn finite(value: Interval, name: &str) -> Result<Interval> {
    if !value.lo().is_finite() || !value.hi().is_finite() {
        return Err(domain(
            format!("{name} exceeds the finite numerical enclosure"),
            "Check the declared property and time scales before evaluating the ideal contact model.",
        ));
    }
    Ok(value)
}

/// Constant sensible properties in SI units over a declared temperature band.
///
/// `cp` is the sensible specific heat, not latent heat divided by an invented
/// transition width. The temperature validity is a caller declaration, carrying
/// no admission grant; a contact query must stay inside both bodies' bands.
#[derive(Debug, Clone, PartialEq)]
pub struct ThermalBody {
    k_w_m_k: QuantityInput,
    rho_kg_m3: QuantityInput,
    cp_j_kg_k: QuantityInput,
    valid_temperature_k: RationalInterval,
    effusivity: Interval,
    diffusivity_m2_s: RationalInterval,
}

impl ThermalBody {
    pub fn new(
        k: QuantityInput,
        rho: QuantityInput,
        cp: QuantityInput,
        valid_temperature_k: RationalInterval,
    ) -> Result<Self> {
        material_positive(&k, "thermal conductivity in W/(m K)")?;
        material_positive(&rho, "density in kg/m³")?;
        material_positive(&cp, "sensible specific heat in J/(kg K)")?;
        positive_range(
            valid_temperature_k,
            "property-validity temperature in kelvin",
        )?;
        let effusivity = finite(
            (interval_enclosure(k.bounds())
                * interval_enclosure(rho.bounds())
                * interval_enclosure(cp.bounds()))
            .sqrt(),
            "thermal effusivity",
        )?;
        let diffusivity_m2_s = k
            .bounds()
            .checked_div(rho.bounds())?
            .checked_div(cp.bounds())?;
        Ok(Self {
            k_w_m_k: k,
            rho_kg_m3: rho,
            cp_j_kg_k: cp,
            valid_temperature_k,
            effusivity,
            diffusivity_m2_s,
        })
    }

    pub fn k_w_m_k(&self) -> &QuantityInput {
        &self.k_w_m_k
    }
    pub fn rho_kg_m3(&self) -> &QuantityInput {
        &self.rho_kg_m3
    }
    pub fn cp_j_kg_k(&self) -> &QuantityInput {
        &self.cp_j_kg_k
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    /// Thermal effusivity in W s^(1/2)/(m² K).
    pub fn effusivity(&self) -> Interval {
        self.effusivity
    }
    /// Exact interval arithmetic for α = k/(ρ c_p), in m²/s.
    pub fn diffusivity_m2_s(&self) -> RationalInterval {
        self.diffusivity_m2_s
    }
}

/// Conditional ideal-model contact outputs, retaining every sourced input.
#[derive(Debug, Clone, PartialEq)]
pub struct ContactResult {
    body1: ThermalBody,
    body2: ThermalBody,
    temperature1_k: QuantityInput,
    temperature2_k: QuantityInput,
    time_s: QuantityInput,
    contact_temperature_k: Interval,
    heat_flux_into_body2_w_m2: Interval,
    cumulative_heat_into_body2_j_m2: Interval,
    penetration_body1_m: Interval,
    penetration_body2_m: Interval,
}

impl ContactResult {
    pub fn body1(&self) -> &ThermalBody {
        &self.body1
    }
    pub fn body2(&self) -> &ThermalBody {
        &self.body2
    }
    pub fn temperature1_k(&self) -> &QuantityInput {
        &self.temperature1_k
    }
    pub fn temperature2_k(&self) -> &QuantityInput {
        &self.temperature2_k
    }
    pub fn time_s(&self) -> &QuantityInput {
        &self.time_s
    }
    /// The time-independent ideal interface temperature in kelvin.
    pub fn contact_temperature_k(&self) -> Interval {
        self.contact_temperature_k
    }
    /// Positive means heat flows from body 1 into body 2.
    pub fn heat_flux_into_body2_w_m2(&self) -> Interval {
        self.heat_flux_into_body2_w_m2
    }
    /// Signed integral of the heat flux from contact at t = 0 to the queried t.
    pub fn cumulative_heat_into_body2_j_m2(&self) -> Interval {
        self.cumulative_heat_into_body2_j_m2
    }
    /// Diffusion length √(α₁t); a characteristic scale, not a sharp thermal front.
    pub fn penetration_body1_m(&self) -> Interval {
        self.penetration_body1_m
    }
    /// Diffusion length √(α₂t); a characteristic scale, not a sharp thermal front.
    pub fn penetration_body2_m(&self) -> Interval {
        self.penetration_body2_m
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

// Each coordinate is monotone: d[e1 e2/(e1+e2)]/de1 = (e2/(e1+e2))² > 0.
// Evaluate the two endpoint pairs separately to avoid denominator dependency.
fn harmonic_effusivity(e1: Interval, e2: Interval) -> Interval {
    let at = |a, b| {
        let a = Interval::point(a);
        let b = Interval::point(b);
        a * b / (a + b)
    };
    Interval::new(at(e1.lo(), e2.lo()).lo(), at(e1.hi(), e2.hi()).hi())
}

fn weighted_temperature(t1: Rational, t2: Rational, e1: f64, e2: f64) -> Interval {
    if t1 == t2 {
        return rational_enclosure(t1);
    }
    let e1 = Interval::point(e1);
    let e2 = Interval::point(e2);
    // Symmetric under interchanging the bodies, including floating evaluation.
    (e1 * rational_enclosure(t1) + e2 * rational_enclosure(t2)) / (e1 + e2)
}

fn contact_temperature(
    t1: RationalInterval,
    t2: RationalInterval,
    e1: Interval,
    e2: Interval,
) -> Result<Interval> {
    // Temperature is increasing in both initial temperatures. At either pair
    // of temperature endpoints the sign of T1-T2 selects the effusivity corner.
    let lo = if t1.lo() >= t2.lo() {
        weighted_temperature(t1.lo(), t2.lo(), e1.lo(), e2.hi()).lo()
    } else {
        weighted_temperature(t1.lo(), t2.lo(), e1.hi(), e2.lo()).lo()
    };
    let hi = if t1.hi() >= t2.hi() {
        weighted_temperature(t1.hi(), t2.hi(), e1.hi(), e2.lo()).hi()
    } else {
        weighted_temperature(t1.hi(), t2.hi(), e1.lo(), e2.hi()).hi()
    };
    let hull = interval_enclosure(RationalInterval::new(
        t1.lo().min(t2.lo()),
        t1.hi().max(t2.hi()),
    )?);
    finite(Interval::new(lo, hi), "contact temperature")?
        .intersect(hull)
        .ok_or_else(|| {
            domain(
                "contact-temperature enclosure has no overlap with its initial-temperature hull",
                "Check the declared temperatures and property scales.",
            )
        })
}

fn signed_heat(delta: RationalInterval, positive_factor: Interval) -> Result<Interval> {
    if delta.lo().is_zero() && delta.hi().is_zero() {
        return Ok(Interval::point(0.0));
    }
    let value = finite(interval_enclosure(delta) * positive_factor, "contact heat")?;
    // Sign is known exactly even when outward rounding at zero adds a subnormal.
    Ok(Interval::new(
        if delta.lo() >= Rational::ZERO {
            value.lo().max(0.0)
        } else {
            value.lo()
        },
        if delta.hi() <= Rational::ZERO {
            value.hi().min(0.0)
        } else {
            value.hi()
        },
    ))
}

/// Evaluate the semi-infinite perfect-contact sensible-heat model.
///
/// Each body's property validity must cover the whole hull of both initial
/// temperature supports. Time is strictly positive because q(t) is singular at
/// contact. Q(t) integrates that integrable singularity analytically from zero.
/// No finite-thickness, cell-size, contact-resistance or phase-change validity
/// follows from this calculation; those need a separate domain assessment.
pub fn ideal_contact(
    body1: &ThermalBody,
    body2: &ThermalBody,
    temperature1: QuantityInput,
    temperature2: QuantityInput,
    time_s: QuantityInput,
) -> Result<ContactResult> {
    let t1 = temperature1.bounds();
    let t2 = temperature2.bounds();
    positive_range(t1, "body 1 initial temperature in kelvin")?;
    positive_range(t2, "body 2 initial temperature in kelvin")?;
    positive_range(time_s.bounds(), "contact time in seconds")?;
    let temperature_lo = t1.lo().min(t2.lo());
    let temperature_hi = t1.hi().max(t2.hi());
    for (name, body) in [("body 1", body1), ("body 2", body2)] {
        if body.valid_temperature_k.lo() > temperature_lo
            || body.valid_temperature_k.hi() < temperature_hi
        {
            return Err(domain(
                format!(
                    "{name} constant-property validity does not cover both initial-temperature supports"
                ),
                "Supply sensible conductivity, density and specific heat valid across the entire contact-temperature range, or use an enthalpy model for a transition.",
            ));
        }
    }
    let e1 = body1.effusivity();
    let e2 = body2.effusivity();
    let time = interval_enclosure(time_s.bounds());
    // The adjacent binary64 values bracket π, as in the pinned fs-ivl angle
    // provider; π is never treated as an exact floating-point number.
    let pi = Interval::new(
        fs_math::next_down(core::f64::consts::PI),
        fs_math::next_up(core::f64::consts::PI),
    );
    let harmonic = harmonic_effusivity(e1, e2);
    let delta = t1.checked_sub(t2)?;
    Ok(ContactResult {
        body1: body1.clone(),
        body2: body2.clone(),
        temperature1_k: temperature1,
        temperature2_k: temperature2,
        time_s,
        contact_temperature_k: contact_temperature(t1, t2, e1, e2)?,
        heat_flux_into_body2_w_m2: signed_heat(delta, harmonic / (pi * time).sqrt())?,
        // Evaluate √t directly: 2 q(t) t would lose the shared time dependence
        // and give a needlessly loose interval for a ranged query.
        cumulative_heat_into_body2_j_m2: signed_heat(
            delta,
            Interval::point(2.0) * harmonic * (time / pi).sqrt(),
        )?,
        penetration_body1_m: finite(
            (interval_enclosure(body1.diffusivity_m2_s()) * time).sqrt(),
            "body 1 penetration length",
        )?,
        penetration_body2_m: finite(
            (interval_enclosure(body2.diffusivity_m2_s()) * time).sqrt(),
            "body 2 penetration length",
        )?,
    })
}

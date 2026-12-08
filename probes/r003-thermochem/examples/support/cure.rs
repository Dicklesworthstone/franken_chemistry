//! Caller-parameterized 0-D cure fixture for the off-graph FW-52 workbench.
//!
//! This is a graduation-labelled local evaluator, not a production kinetics
//! owner or an admitted material model (§19 / §20A, OPEN-OWN-40). A closed,
//! incompressible, constant-pressure specimen has constant rho, cp and reaction
//! enthalpy. No mass transfer, phase change, spatial gradients or mechanical
//! work is represented. All results are Estimated, even when a solver agrees
//! with an analytical reduction. Parameters and their domain are declarations.
//!
//! alpha' = (k1 + k2 alpha^m) (1-alpha)^n f_diff,
//! rho cp T' = rho DeltaH alpha' - (UA/V) (T-T_mold).
//! DeltaH is POSITIVE heat released per total specimen kg for alpha: 0 -> 1.
//! The original remaining energy is rho DeltaH (1-alpha_0), never reinitialized.
//!
//! We integrate z and e: alpha = alpha_0 + (1-alpha_0)(1-exp(-z)),
//! T = T_0 + (DeltaH/cp)(alpha-alpha_0) + e, e' = -UA/(rho cp V)(T-T_mold).
//! The coordinate change preserves the finite reactant reservoir without
//! clipping. n>=1 avoids a singular z at finite-time exhaustion. Independent
//! composite Simpson quadrature of the dense temperature history audits the
//! heat removed; the coordinate identity alone is NOT an independent audit.

use fs_math::det::{exp, expm1, ln};

use super::condensed_runner::{
    EventDirection, IntegrationControls, IntegrationError, IntegrationStats, event_time_tolerance,
    integrate,
};
use super::mini_json::json_escape;

/// Exact SI molar gas constant, J/(mol K).
pub const GAS_CONSTANT_J_PER_MOL_K: f64 = 8.314_462_618_153_24;
pub const CURE_ENERGY_AUDIT_SUBDIVISIONS: usize = 4;
const DOMAIN: &str = "FCHEM-CLM-OUT-OF-REGIME";
const NUMERICAL: &str = "FCHEM-NUM-NONFINITE";
const BUDGET: &str = "FCHEM-WK-BUDGET";
const CANCELLED: &str = "FCHEM-WK-CANCELLED";

#[derive(Clone, Debug, PartialEq)]
pub struct CureError {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl std::fmt::Display for CureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}

impl std::error::Error for CureError {}

impl From<IntegrationError> for CureError {
    fn from(value: IntegrationError) -> Self {
        Self {
            code: value.code,
            what: value.what,
            fix: value.fix,
        }
    }
}

fn error(code: &'static str, what: impl Into<String>) -> CureError {
    CureError {
        code,
        what: what.into(),
        fix: if code == CANCELLED {
            "Start a new bounded cure run when the job is ready to continue."
        } else if code == BUDGET {
            "Reduce the declared work request or increase its explicit bounded budget."
        } else {
            "Supply finite, supported parameters and a declared temperature domain; obtain measured cure/DSC data before making material or process decisions."
        },
    }
}

fn runner_error(value: CureError) -> IntegrationError {
    IntegrationError {
        code: value.code,
        what: value.what,
        fix: value.fix,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arrhenius {
    pub pre_exponential_per_s: f64,
    pub activation_energy_j_per_mol: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CureKinetics {
    pub primary: Arrhenius,
    pub autocatalytic: Arrhenius,
    pub m: f64,
    pub n: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CureThermal {
    pub density_kg_per_m3: f64,
    pub heat_capacity_j_per_kg_k: f64,
    /// Positive exothermic heat, per total specimen kg, for alpha from 0 to 1.
    pub reaction_enthalpy_j_per_kg: f64,
    /// UA/V, not a surface transfer coefficient h; units W/(m^3 K).
    pub heat_transfer_w_per_m3_k: f64,
    pub mold_temperature_k: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiBenedetto {
    pub uncured_tg_k: f64,
    pub fully_cured_tg_k: f64,
    pub lambda: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiffusionPolicy {
    Disabled,
    /// Explicit reciprocal-rate (Rabinowitch) combination. The caller declares
    /// a phenomenological mobility coefficient k_d = k_g exp((T-Tg)/width).
    /// k_eff = (1/k_chemical + 1/k_d)^-1. The exponential mobility law is a
    /// declared fixture policy, NOT universal or calibrated thermoset physics.
    Rabinowitch {
        rate_at_tg_per_s: f64,
        transition_width_k: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CureSpec {
    pub source: String,
    pub temperature_range_k: [f64; 2],
    pub initial_conversion: f64,
    pub initial_temperature_k: f64,
    pub gel_conversion: f64,
    pub kinetics: CureKinetics,
    pub thermal: CureThermal,
    pub glass_transition: DiBenedetto,
    pub diffusion: DiffusionPolicy,
}

impl CureSpec {
    pub fn validate(&self) -> Result<(), CureError> {
        let positive = |x: f64| x.is_finite() && x > 0.0;
        let nonnegative = |x: f64| x.is_finite() && x >= 0.0;
        let [minimum, maximum] = self.temperature_range_k;
        if self.source.trim().is_empty()
            || self.source.len() > 4096
            || self.source.chars().any(char::is_control)
        {
            return Err(error(
                DOMAIN,
                "a nonempty caller parameter source is required",
            ));
        }
        if !positive(minimum)
            || !positive(maximum)
            || minimum > maximum
            || !self.initial_temperature_k.is_finite()
            || !(minimum..=maximum).contains(&self.initial_temperature_k)
            || !self.thermal.mold_temperature_k.is_finite()
            || !(minimum..=maximum).contains(&self.thermal.mold_temperature_k)
        {
            return Err(error(
                DOMAIN,
                "initial and mold temperatures must lie in the explicit positive temperature interval",
            ));
        }
        if !self.initial_conversion.is_finite()
            || !(0.0..=1.0).contains(&self.initial_conversion)
            || !self.gel_conversion.is_finite()
            || !(0.0..=1.0).contains(&self.gel_conversion)
            || !nonnegative(self.kinetics.m)
            || !self.kinetics.n.is_finite()
            || self.kinetics.n < 1.0
        {
            return Err(error(
                DOMAIN,
                "conversion and gel conversion must be in [0,1], m >= 0, n >= 1 (finite-time exhaustion with n < 1 is outside this coordinate model)",
            ));
        }
        for rate in [&self.kinetics.primary, &self.kinetics.autocatalytic] {
            if !nonnegative(rate.pre_exponential_per_s)
                || !nonnegative(rate.activation_energy_j_per_mol)
            {
                return Err(error(
                    DOMAIN,
                    "Arrhenius prefactors and activation energies must be finite and nonnegative",
                ));
            }
        }
        let thermal = &self.thermal;
        if !positive(thermal.density_kg_per_m3)
            || !positive(thermal.heat_capacity_j_per_kg_k)
            || !nonnegative(thermal.reaction_enthalpy_j_per_kg)
            || !nonnegative(thermal.heat_transfer_w_per_m3_k)
        {
            return Err(error(
                DOMAIN,
                "rho and cp must be positive; exothermic reaction enthalpy and UA/V must be nonnegative",
            ));
        }
        let g = &self.glass_transition;
        if !positive(g.uncured_tg_k)
            || !positive(g.fully_cured_tg_k)
            || g.fully_cured_tg_k < g.uncured_tg_k
            || !positive(g.lambda)
            || g.lambda > 1.0
        {
            return Err(error(
                DOMAIN,
                "DiBenedetto requires positive Tg endpoints, Tg(infinity) >= Tg(0), and lambda in (0,1]",
            ));
        }
        if let DiffusionPolicy::Rabinowitch {
            rate_at_tg_per_s,
            transition_width_k,
        } = self.diffusion
            && (!positive(rate_at_tg_per_s) || !positive(transition_width_k))
        {
            return Err(error(
                DOMAIN,
                "diffusion rate at Tg and transition width must be positive and finite",
            ));
        }
        for value in [
            self.heat_capacity_density(),
            self.total_reaction_energy(),
            self.adiabatic_rise(),
            self.cooling_rate(),
        ] {
            if !value.is_finite() {
                return Err(error(
                    NUMERICAL,
                    "cure coefficient or original energy inventory overflows",
                ));
            }
        }
        Ok(())
    }

    fn heat_capacity_density(&self) -> f64 {
        self.thermal.density_kg_per_m3 * self.thermal.heat_capacity_j_per_kg_k
    }

    fn total_reaction_energy(&self) -> f64 {
        self.thermal.density_kg_per_m3 * self.thermal.reaction_enthalpy_j_per_kg
    }

    fn adiabatic_rise(&self) -> f64 {
        self.thermal.reaction_enthalpy_j_per_kg / self.thermal.heat_capacity_j_per_kg_k
    }

    fn cooling_rate(&self) -> f64 {
        self.thermal.heat_transfer_w_per_m3_k / self.heat_capacity_density()
    }

    /// All scientific inputs, with round-trip float precision; solver controls
    /// are bound separately by the caller's run identity.
    pub fn canonical_json(&self) -> Result<String, CureError> {
        self.validate()?;
        let arrhenius = |a: &Arrhenius| {
            object(&[
                ("pre_exponential_per_s", number(a.pre_exponential_per_s)),
                (
                    "activation_energy_j_per_mol",
                    number(a.activation_energy_j_per_mol),
                ),
            ])
        };
        let diffusion = match self.diffusion {
            DiffusionPolicy::Disabled => object(&[("kind", json_escape("disabled"))]),
            DiffusionPolicy::Rabinowitch {
                rate_at_tg_per_s,
                transition_width_k,
            } => object(&[
                ("kind", json_escape("rabinowitch-exponential-mobility")),
                ("rate_at_tg_per_s", number(rate_at_tg_per_s)),
                ("transition_width_k", number(transition_width_k)),
            ]),
        };
        Ok(object(&[
            ("model", json_escape("off-graph-kamal-sourour-energy-v1")),
            ("source", json_escape(&self.source)),
            (
                "temperature_range_k",
                format!(
                    "[{},{}]",
                    number(self.temperature_range_k[0]),
                    number(self.temperature_range_k[1])
                ),
            ),
            ("initial_conversion", number(self.initial_conversion)),
            ("initial_temperature_k", number(self.initial_temperature_k)),
            ("gel_conversion", number(self.gel_conversion)),
            (
                "kinetics",
                object(&[
                    ("primary", arrhenius(&self.kinetics.primary)),
                    ("autocatalytic", arrhenius(&self.kinetics.autocatalytic)),
                    ("m", number(self.kinetics.m)),
                    ("n", number(self.kinetics.n)),
                ]),
            ),
            (
                "thermal",
                object(&[
                    ("density_kg_per_m3", number(self.thermal.density_kg_per_m3)),
                    (
                        "heat_capacity_j_per_kg_k",
                        number(self.thermal.heat_capacity_j_per_kg_k),
                    ),
                    (
                        "reaction_enthalpy_j_per_kg",
                        number(self.thermal.reaction_enthalpy_j_per_kg),
                    ),
                    (
                        "heat_transfer_w_per_m3_k",
                        number(self.thermal.heat_transfer_w_per_m3_k),
                    ),
                    (
                        "mold_temperature_k",
                        number(self.thermal.mold_temperature_k),
                    ),
                ]),
            ),
            (
                "glass_transition",
                object(&[
                    ("uncured_tg_k", number(self.glass_transition.uncured_tg_k)),
                    (
                        "fully_cured_tg_k",
                        number(self.glass_transition.fully_cured_tg_k),
                    ),
                    ("lambda", number(self.glass_transition.lambda)),
                ]),
            ),
            ("diffusion", diffusion),
        ]))
    }
}

impl DiBenedetto {
    fn at(&self, conversion: f64) -> f64 {
        self.uncured_tg_k
            + (self.fully_cured_tg_k - self.uncured_tg_k) * self.lambda * conversion
                / ((1.0 - conversion) + self.lambda * conversion)
    }
}

#[derive(Clone, Debug)]
pub struct CureSample {
    pub time_s: f64,
    pub conversion: f64,
    pub temperature_k: f64,
    pub glass_transition_temperature_k: f64,
    pub cure_rate_per_s: f64,
    pub heat_loss_w_per_m3: f64,
    pub remaining_reaction_energy_j_per_m3: f64,
}

#[derive(Clone, Debug)]
pub struct CureEvent {
    pub time_s: f64,
    pub conversion: f64,
    pub temperature_k: f64,
    pub time_tolerance_s: f64,
}

#[derive(Clone, Debug)]
pub struct CurePeak {
    pub time_s: f64,
    pub temperature_k: f64,
    pub conversion: f64,
    /// Endpoint, dense sample, or falling temperature-derivative root.
    pub location: &'static str,
    pub event_time_tolerance_s: Option<f64>,
    pub dense_sample_spacing_s: f64,
}

#[derive(Clone, Debug)]
pub struct CureEnergyAudit {
    pub initial_remaining_reaction_energy_j_per_m3: f64,
    pub final_remaining_reaction_energy_j_per_m3: f64,
    pub released_reaction_energy_j_per_m3: f64,
    pub sensible_energy_change_j_per_m3: f64,
    pub integrated_heat_to_mold_j_per_m3: f64,
    pub independent_heat_to_mold_j_per_m3: f64,
    pub independent_residual_j_per_m3: f64,
    pub relative_independent_residual: f64,
    /// Difference between nested Simpson estimates; diagnostic, not a bound.
    pub quadrature_refinement_difference_j_per_m3: f64,
    pub coordinate_closure_residual_j_per_m3: f64,
    pub audit_sample_spacing_s: f64,
}

#[derive(Debug)]
pub struct CureReport {
    pub samples: Vec<CureSample>,
    pub gel_initially_reached: bool,
    pub gel_event: Option<CureEvent>,
    pub peak: CurePeak,
    pub energy: CureEnergyAudit,
    pub stats: IntegrationStats,
    pub source: String,
}

struct PhysicalState {
    conversion: f64,
    conversion_increment: f64,
    remaining_fraction: f64,
    temperature_k: f64,
    tg_k: f64,
    rate_per_s: f64,
    hazard_rate: f64,
    thermal_rate_k_per_s: f64,
    heat_loss_w_per_m3: f64,
}

fn physical(spec: &CureSpec, state: &[f64]) -> Result<PhysicalState, CureError> {
    if state.len() != 2 || state.iter().any(|x| !x.is_finite()) || state[0] < 0.0 {
        return Err(error(
            DOMAIN,
            "cure state requires a finite nonnegative reaction hazard and finite thermal energy coordinate",
        ));
    }
    let initial_remaining = 1.0 - spec.initial_conversion;
    let increment = initial_remaining * -expm1(-state[0]);
    let conversion = spec.initial_conversion + increment;
    let remaining = initial_remaining * exp(-state[0]);
    let temperature = spec.initial_temperature_k + spec.adiabatic_rise() * increment + state[1];
    if !conversion.is_finite()
        || !(0.0..=1.0).contains(&conversion)
        || !temperature.is_finite()
        || !(spec.temperature_range_k[0]..=spec.temperature_range_k[1]).contains(&temperature)
    {
        return Err(error(
            DOMAIN,
            format!(
                "cure trajectory left its declared conversion/temperature domain: alpha={conversion}, T={temperature} K"
            ),
        ));
    }
    let tg = spec.glass_transition.at(conversion);
    let arrhenius = |a: &Arrhenius| {
        a.pre_exponential_per_s
            * exp(-a.activation_energy_j_per_mol / (GAS_CONSTANT_J_PER_MOL_K * temperature))
    };
    // m=0 gives alpha^0=1 INCLUDING alpha=0, so k2 remains active.
    let autocatalytic_factor = if spec.kinetics.m == 0.0 {
        1.0
    } else if conversion == 0.0 {
        0.0
    } else {
        exp(spec.kinetics.m * ln(conversion))
    };
    let chemical = arrhenius(&spec.kinetics.primary)
        + arrhenius(&spec.kinetics.autocatalytic) * autocatalytic_factor;
    let effective = match spec.diffusion {
        DiffusionPolicy::Disabled => chemical,
        DiffusionPolicy::Rabinowitch {
            rate_at_tg_per_s,
            transition_width_k,
        } => {
            if chemical == 0.0 {
                0.0
            } else {
                let log_ratio =
                    ln(chemical) - ln(rate_at_tg_per_s) - (temperature - tg) / transition_width_k;
                let fraction = if log_ratio >= 0.0 {
                    let ratio = exp(-log_ratio);
                    ratio / (1.0 + ratio)
                } else {
                    1.0 / (1.0 + exp(log_ratio))
                };
                chemical * fraction
            }
        }
    };
    let hazard_rate = if initial_remaining == 0.0 {
        0.0
    } else if spec.kinetics.n == 1.0 {
        effective
    } else {
        effective * exp((spec.kinetics.n - 1.0) * (ln(initial_remaining) - state[0]))
    };
    let rate = hazard_rate * remaining;
    let heat_loss =
        spec.thermal.heat_transfer_w_per_m3_k * (temperature - spec.thermal.mold_temperature_k);
    let thermal_rate = spec.adiabatic_rise() * rate - heat_loss / spec.heat_capacity_density();
    if [
        chemical,
        effective,
        hazard_rate,
        rate,
        heat_loss,
        thermal_rate,
        tg,
    ]
    .iter()
    .any(|x| !x.is_finite())
    {
        return Err(error(
            NUMERICAL,
            "nonfinite cure rate, Tg or heat-transfer rate",
        ));
    }
    Ok(PhysicalState {
        conversion,
        conversion_increment: increment,
        remaining_fraction: remaining,
        temperature_k: temperature,
        tg_k: tg,
        rate_per_s: rate,
        hazard_rate,
        thermal_rate_k_per_s: thermal_rate,
        heat_loss_w_per_m3: heat_loss,
    })
}

fn sample(time_s: f64, value: &PhysicalState, spec: &CureSpec) -> CureSample {
    CureSample {
        time_s,
        conversion: value.conversion,
        temperature_k: value.temperature_k,
        glass_transition_temperature_k: value.tg_k,
        cure_rate_per_s: value.rate_per_s,
        heat_loss_w_per_m3: value.heat_loss_w_per_m3,
        remaining_reaction_energy_j_per_m3: spec.total_reaction_energy() * value.remaining_fraction,
    }
}

/// Runs the pinned owner's solver on one continuous trajectory. The returned
/// samples follow controls.samples; an internal four-times-denser grid audits
/// heat transfer. Event roots are localized on accepted-step dense output, not
/// certified global extrema: unbracketed multiple roots inside a step may be
/// missed. Reduce max_step and compare resolutions for a peak-sensitive use.
pub fn evaluate(
    spec: &CureSpec,
    controls: &IntegrationControls,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CureReport, CureError> {
    spec.validate()?;
    if cancelled() {
        return Err(error(CANCELLED, "cure evaluation cancelled"));
    }
    if controls.atol.len() != 2 || controls.samples < 3 {
        return Err(error(
            DOMAIN,
            "cure requires two absolute tolerances (dimensionless hazard and kelvin energy coordinate), and at least three output samples",
        ));
    }
    let mut dense_controls = controls.clone();
    dense_controls.samples = controls
        .samples
        .checked_sub(1)
        .and_then(|n| n.checked_mul(CURE_ENERGY_AUDIT_SUBDIVISIONS))
        .and_then(|n| n.checked_add(1))
        .ok_or_else(|| error(BUDGET, "cure audit sample count overflows"))?;
    let initial = physical(spec, &[0.0, 0.0])?;
    let isothermal = spec.initial_temperature_k == spec.thermal.mold_temperature_k
        && (spec.thermal.reaction_enthalpy_j_per_kg == 0.0
            || spec.initial_conversion == 1.0
            || (spec.kinetics.primary.pre_exponential_per_s == 0.0
                && (spec.kinetics.autocatalytic.pre_exponential_per_s == 0.0
                    || (spec.initial_conversion == 0.0 && spec.kinetics.m > 0.0))));
    let directions = if isothermal {
        vec![EventDirection::Rising]
    } else {
        vec![EventDirection::Rising, EventDirection::Falling]
    };
    let result = integrate(
        &[0.0, 0.0],
        &dense_controls,
        |_, y| {
            let p = physical(spec, y).map_err(runner_error)?;
            Ok(vec![
                p.hazard_rate,
                -p.heat_loss_w_per_m3 / spec.heat_capacity_density(),
            ])
        },
        |_, y| physical(spec, y).map(|_| ()).map_err(runner_error),
        &directions,
        |_, y| {
            let p = physical(spec, y).map_err(runner_error)?;
            let mut values = vec![p.conversion - spec.gel_conversion];
            if !isothermal {
                values.push(p.thermal_rate_k_per_s);
            }
            Ok(values)
        },
        &mut *cancelled,
    )?;
    let spacing = controls.end_time / (dense_controls.samples - 1) as f64;
    let mut samples = Vec::with_capacity(controls.samples);
    let mut heat_loss = Vec::with_capacity(result.samples.len());
    let mut peak = CurePeak {
        time_s: 0.0,
        temperature_k: initial.temperature_k,
        conversion: initial.conversion,
        location: "initial-endpoint",
        event_time_tolerance_s: None,
        dense_sample_spacing_s: spacing,
    };
    for (index, point) in result.samples.iter().enumerate() {
        if cancelled() {
            return Err(error(CANCELLED, "cure history/energy audit cancelled"));
        }
        let p = physical(spec, &point.state)?;
        heat_loss.push(p.heat_loss_w_per_m3);
        if p.temperature_k > peak.temperature_k {
            peak = CurePeak {
                time_s: point.time,
                temperature_k: p.temperature_k,
                conversion: p.conversion,
                location: if index + 1 == result.samples.len() {
                    "final-endpoint"
                } else {
                    "dense-grid-sample"
                },
                event_time_tolerance_s: None,
                dense_sample_spacing_s: spacing,
            };
        }
        if index % CURE_ENERGY_AUDIT_SUBDIVISIONS == 0 {
            samples.push(sample(point.time, &p, spec));
        }
    }
    let mut gel_event = None;
    for event in &result.events {
        if cancelled() {
            return Err(error(CANCELLED, "cure event processing cancelled"));
        }
        let p = physical(spec, &event.state)?;
        if event.event_index == 0 && gel_event.is_none() {
            gel_event = Some(CureEvent {
                time_s: event.time,
                conversion: p.conversion,
                temperature_k: p.temperature_k,
                time_tolerance_s: event_time_tolerance(event.time),
            });
        }
        if event.event_index == 1 && p.temperature_k >= peak.temperature_k {
            peak = CurePeak {
                time_s: event.time,
                temperature_k: p.temperature_k,
                conversion: p.conversion,
                location: "falling-temperature-rate-root",
                event_time_tolerance_s: Some(event_time_tolerance(event.time)),
                dense_sample_spacing_s: spacing,
            };
        }
    }
    let last = result
        .samples
        .last()
        .ok_or_else(|| error(NUMERICAL, "solver returned no cure history"))?;
    let final_state = physical(spec, &last.state)?;
    let fine_heat = simpson(&heat_loss, spacing, 1);
    let coarse_heat = simpson(&heat_loss, spacing, 2);
    let capacity = spec.heat_capacity_density();
    let original_reservoir = spec.total_reaction_energy() * (1.0 - spec.initial_conversion);
    let released = spec.total_reaction_energy() * final_state.conversion_increment;
    // e is energy/capacity after subtracting reaction heat. This subtraction-
    // free expression retains the original first-law residual when energies
    // are large; Q_fine is independently quadrature-integrated from T(t).
    let integrated_heat = -capacity * last.state[1];
    let residual = capacity * last.state[1] + fine_heat;
    let sensible =
        capacity * (spec.adiabatic_rise() * final_state.conversion_increment + last.state[1]);
    let coordinate_residual = sensible - released + integrated_heat;
    let scale = original_reservoir
        .abs()
        .max(sensible.abs())
        .max(fine_heat.abs())
        .max(1.0);
    let energy = CureEnergyAudit {
        initial_remaining_reaction_energy_j_per_m3: original_reservoir,
        final_remaining_reaction_energy_j_per_m3: spec.total_reaction_energy()
            * final_state.remaining_fraction,
        released_reaction_energy_j_per_m3: released,
        sensible_energy_change_j_per_m3: sensible,
        integrated_heat_to_mold_j_per_m3: integrated_heat,
        independent_heat_to_mold_j_per_m3: fine_heat,
        independent_residual_j_per_m3: residual,
        relative_independent_residual: residual.abs() / scale,
        quadrature_refinement_difference_j_per_m3: (fine_heat - coarse_heat).abs(),
        coordinate_closure_residual_j_per_m3: coordinate_residual,
        audit_sample_spacing_s: spacing,
    };
    if [
        original_reservoir,
        released,
        integrated_heat,
        residual,
        sensible,
        fine_heat,
        coarse_heat,
        coordinate_residual,
        energy.final_remaining_reaction_energy_j_per_m3,
    ]
    .iter()
    .any(|x| !x.is_finite())
    {
        return Err(error(NUMERICAL, "cure energy audit is not representable"));
    }
    Ok(CureReport {
        samples,
        gel_initially_reached: spec.initial_conversion >= spec.gel_conversion,
        gel_event,
        peak,
        energy,
        stats: result.stats,
        source: spec.source.clone(),
    })
}

fn simpson(values: &[f64], spacing: f64, stride: usize) -> f64 {
    // Kahan compensated accumulation is useful for the independent signed
    // heat transfer integral when the mold first heats and then cools the mix.
    let last = values.len() - 1;
    let mut sum = 0.0;
    let mut correction = 0.0;
    for (i, index) in (0..=last).step_by(stride).enumerate() {
        let weight = if index == 0 || index == last {
            1.0
        } else if i % 2 == 1 {
            4.0
        } else {
            2.0
        };
        let contribution = weight * values[index] - correction;
        let next = sum + contribution;
        correction = (next - sum) - contribution;
        sum = next;
    }
    sum * spacing * stride as f64 / 3.0
}

fn number(x: f64) -> String {
    if x == 0.0 { "0".into() } else { x.to_string() }
}

fn object(fields: &[(&str, String)]) -> String {
    format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(key, value)| format!("{}:{value}", json_escape(key)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

impl CureReport {
    pub fn to_json(&self) -> String {
        let energy = &self.energy;
        let energy_json = object(&[
            ("units", json_escape("J/m^3")),
            (
                "initial_remaining_reaction_energy",
                number(energy.initial_remaining_reaction_energy_j_per_m3),
            ),
            (
                "final_remaining_reaction_energy",
                number(energy.final_remaining_reaction_energy_j_per_m3),
            ),
            (
                "released_reaction_energy",
                number(energy.released_reaction_energy_j_per_m3),
            ),
            (
                "sensible_energy_change",
                number(energy.sensible_energy_change_j_per_m3),
            ),
            (
                "integrated_heat_to_mold",
                number(energy.integrated_heat_to_mold_j_per_m3),
            ),
            (
                "independent_heat_to_mold",
                number(energy.independent_heat_to_mold_j_per_m3),
            ),
            (
                "independent_residual",
                number(energy.independent_residual_j_per_m3),
            ),
            (
                "relative_independent_residual",
                number(energy.relative_independent_residual),
            ),
            (
                "quadrature_refinement_difference",
                number(energy.quadrature_refinement_difference_j_per_m3),
            ),
            (
                "coordinate_closure_residual",
                number(energy.coordinate_closure_residual_j_per_m3),
            ),
            (
                "audit_sample_spacing_s",
                number(energy.audit_sample_spacing_s),
            ),
            (
                "audit_method",
                json_escape(
                    "independent nested composite-Simpson heat-loss quadrature; refinement difference is a diagnostic, not an error bound; coordinate closure is enforced algebraically",
                ),
            ),
        ]);
        let rows = self
            .samples
            .iter()
            .map(|p| {
                object(&[
                    ("time_s", number(p.time_s)),
                    ("conversion", number(p.conversion)),
                    ("temperature_k", number(p.temperature_k)),
                    (
                        "glass_transition_temperature_k",
                        number(p.glass_transition_temperature_k),
                    ),
                    ("cure_rate_per_s", number(p.cure_rate_per_s)),
                    ("heat_loss_w_per_m3", number(p.heat_loss_w_per_m3)),
                    (
                        "remaining_reaction_energy_j_per_m3",
                        number(p.remaining_reaction_energy_j_per_m3),
                    ),
                ])
            })
            .collect::<Vec<_>>()
            .join(",");
        let gel = self
            .gel_event
            .as_ref()
            .map(|event| {
                object(&[
                    ("time_s", number(event.time_s)),
                    ("conversion", number(event.conversion)),
                    ("temperature_k", number(event.temperature_k)),
                    ("time_tolerance_s", number(event.time_tolerance_s)),
                ])
            })
            .unwrap_or_else(|| "null".into());
        object(&[
            ("evidence", json_escape("Estimated")),
            ("admitted", "false".into()),
            (
                "model",
                json_escape(
                    "graduation-labelled off-graph Kamal-Sourour / DiBenedetto lumped cure",
                ),
            ),
            ("source", json_escape(&self.source)),
            (
                "energy_convention",
                json_escape(
                    "closed incompressible fixed-pressure specimen; positive DeltaH per total specimen kg for alpha 0 to 1; constant rho/cp/DeltaH; signed heat to fixed-temperature mold",
                ),
            ),
            (
                "scope",
                json_escape(
                    "uniform temperature and conversion assumed; no spatial, transport, material validation, vitrification admission, safety or scorch claim",
                ),
            ),
            (
                "gel_initially_reached",
                self.gel_initially_reached.to_string(),
            ),
            ("gel_event", gel),
            (
                "temperature_peak",
                object(&[
                    ("time_s", number(self.peak.time_s)),
                    ("temperature_k", number(self.peak.temperature_k)),
                    ("conversion", number(self.peak.conversion)),
                    ("location", json_escape(self.peak.location)),
                    (
                        "event_time_tolerance_s",
                        self.peak
                            .event_time_tolerance_s
                            .map(number)
                            .unwrap_or_else(|| "null".into()),
                    ),
                    (
                        "dense_sample_spacing_s",
                        number(self.peak.dense_sample_spacing_s),
                    ),
                    (
                        "resolution",
                        json_escape(
                            "maximum of endpoints, uniform dense samples and bracketed falling Tdot roots; multiple roots within an accepted step can be missed; no certified global maximum",
                        ),
                    ),
                ]),
            ),
            ("energy", energy_json),
            (
                "integration",
                object(&[
                    ("accepted_steps", self.stats.accepted_steps.to_string()),
                    ("rhs_evaluations", self.stats.rhs_evaluations.to_string()),
                    ("owner_nfev", self.stats.owner_nfev.to_string()),
                    ("owner_njev", self.stats.owner_njev.to_string()),
                    ("owner_nlu", self.stats.owner_nlu.to_string()),
                ]),
            ),
            ("trajectory", format!("[{rows}]")),
        ])
    }
}

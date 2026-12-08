//! Bounded Peng–Robinson PT screening and flash for the off-graph workbench.
//!
//! All EOS, tangent-plane searches and flash iterations belong to the pinned
//! fs-thermochem owner. This adapter validates caller-owned parameters, orders
//! identities, audits returned phases with fresh EOS evaluations, and refuses
//! unresolved phase amounts. Two converged Wilson-seeded searches are finite
//! evidence, not a certificate of the global Gibbs minimum or of three-phase
//! stability. No measured critical constants or interaction parameters are
//! supplied, inferred, fitted, or admitted by this module.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use fs_qty::{MolarMass, Pressure, Temperature};
use fs_thermochem::eos::peng_robinson::flash::{
    PengRobinsonFlashErrorV1, PengRobinsonFlashOptionsV1,
};
use fs_thermochem::eos::peng_robinson::phase_screen::PengRobinsonPhaseScreenOptionsV1;
use fs_thermochem::eos::peng_robinson::stability::{
    PengRobinsonStabilityOptionsV1, PengRobinsonStabilityTrialV1,
};
use fs_thermochem::eos::peng_robinson::{
    PENG_ROBINSON_EVALUATOR_VERSION_V1, PengRobinsonComponentV1, PengRobinsonErrorV1,
    PengRobinsonMixtureV1, PengRobinsonPhaseRootV1, PengRobinsonPhaseV1,
};

pub const MAX_FLASH_COMPONENTS: usize = 16;
const DOMAIN: &str = "FCHEM-CLM-OUT-OF-REGIME";
const BUDGET: &str = "FCHEM-WK-BUDGET";
const NONFINITE: &str = "FCHEM-NUM-NONFINITE";
const BALANCE: &str = "FCHEM-NUM-BALANCE";
const SOLVER: &str = "FCHEM-NUM-SOLVER-FAILURE";
const UNRESOLVED: &str = "FCHEM-PHASE-NEAR-CRITICAL-UNRESOLVED";
const UNDERDETERMINED: &str = "FCHEM-PHASE-PT-UNDERDETERMINED";
const STABILITY_ITERATIONS: usize = 256;
const FLASH_ITERATIONS: usize = 128;
const RACHFORD_RICE_ITERATIONS: usize = 128;
const ITERATION_TOLERANCE: f64 = 1e-12;
const AUDIT_TOLERANCE: f64 = 1e-10;
const MIN_PHASE_SEPARATION: f64 = 1e-6;
const MIN_MECHANICAL_STIFFNESS: f64 = 1e-6;
const WALL_SECONDS: u64 = 15;

#[derive(Clone, Debug, PartialEq)]
pub struct FlashError {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl std::fmt::Display for FlashError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.what)
    }
}

impl std::error::Error for FlashError {}

fn error(code: &'static str, what: impl Into<String>) -> FlashError {
    FlashError {
        code,
        what: what.into(),
        fix: match code {
            BUDGET => "Use a smaller declared work request within the shared run budget.",
            UNDERDETERMINED => {
                "PT alone cannot determine the amounts of distinct equal-Gibbs phases; supply an additional volume or energy constraint to an appropriate solver."
            }
            UNRESOLVED => {
                "Choose a state with numerically separated phases and resolved mechanical stiffness, or use a validated critical-region method."
            }
            BALANCE | SOLVER | NONFINITE => {
                "Review the declared model parameters and state; no unresolved equilibrium or homogeneous fallback is published."
            }
            _ => {
                "Supply distinct component identities, a normalized nonnegative feed, explicit critical constants and symmetric kij, and caller-declared temperature and pressure domains."
            }
        },
    }
}

fn eos_error(value: PengRobinsonErrorV1) -> FlashError {
    let code = match &value {
        PengRobinsonErrorV1::Unrepresentable { .. } => NONFINITE,
        PengRobinsonErrorV1::NoMechanicalRoot | PengRobinsonErrorV1::MechanicallyUnstable => SOLVER,
        _ => DOMAIN,
    };
    error(code, value.to_string())
}

fn flash_error(value: PengRobinsonFlashErrorV1) -> FlashError {
    use PengRobinsonFlashErrorV1 as E;
    match value {
        E::Cancelled => error(
            BUDGET,
            "Peng–Robinson evaluation cancelled or exceeded 15 s",
        ),
        E::Eos(e) => eos_error(e),
        E::NoSeparatedPhases => error(
            UNRESOLVED,
            "NEAR_CRITICAL_UNRESOLVED: a nontrivial split could not be resolved; this is not a critical-point identification",
        ),
        E::Unrepresentable("equal-Gibbs phase amount is undetermined") => error(
            UNDERDETERMINED,
            "distinct mechanically stable equal-Gibbs roots have undetermined amounts at the supplied PT",
        ),
        E::Unrepresentable(what) => error(SOLVER, what),
        other => error(SOLVER, other.to_string()),
    }
}

fn poll(cancelled: &mut dyn FnMut() -> bool) -> Result<(), FlashError> {
    if cancelled() {
        Err(error(
            BUDGET,
            "Peng–Robinson evaluation cancelled or exceeded 15 s",
        ))
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashComponent {
    pub id: String,
    pub mole_fraction: f64,
    pub critical_temperature_k: f64,
    pub critical_pressure_pa: f64,
    pub acentric_factor: f64,
    pub molar_mass_kg_mol: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashSpec {
    pub components: Vec<FlashComponent>,
    pub temperature_k: f64,
    pub pressure_pa: f64,
    pub temperature_range_k: [f64; 2],
    pub pressure_range_pa: [f64; 2],
    /// Explicit symmetric full matrix, indexed by the component order.
    pub binary_interaction: Vec<Vec<f64>>,
    /// Caller-supplied provenance label; neither verified nor data admission.
    pub parameter_source: String,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut total = 0.0_f64;
    let mut correction = 0.0_f64;
    for value in values {
        let next = total + value;
        correction += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    total + correction
}

fn valid_range(value: f64, range: [f64; 2]) -> bool {
    positive(value)
        && positive(range[0])
        && positive(range[1])
        && range[0] <= range[1]
        && (range[0]..=range[1]).contains(&value)
}

impl FlashSpec {
    /// Canonicalizes identity and both matrix axes. Fractions are not normalized
    /// and asymmetric interactions are not averaged. Signed zeros carry no
    /// distinct physical meaning and have one canonical positive-zero encoding.
    pub fn canonicalized(&self) -> Result<Self, FlashError> {
        let n = self.components.len();
        if !(1..=MAX_FLASH_COMPONENTS).contains(&n) {
            return Err(error(DOMAIN, "flash requires 1 through 16 components"));
        }
        if self.parameter_source.trim().is_empty()
            || self.parameter_source.len() > 4096
            || self.parameter_source.chars().any(char::is_control)
        {
            return Err(error(
                DOMAIN,
                "a nonblank bounded parameter_source label is required",
            ));
        }
        if !valid_range(self.temperature_k, self.temperature_range_k)
            || !valid_range(self.pressure_pa, self.pressure_range_pa)
        {
            return Err(error(
                DOMAIN,
                "PT is outside the explicit positive finite parameter domains",
            ));
        }
        if self.binary_interaction.len() != n
            || self.binary_interaction.iter().any(|row| row.len() != n)
        {
            return Err(error(
                DOMAIN,
                "binary_interaction must be an explicit full N by N matrix",
            ));
        }
        for (i, c) in self.components.iter().enumerate() {
            if c.id.is_empty()
                || c.id.len() > 128
                || c.id.trim() != c.id
                || c.id.chars().any(char::is_control)
                || !c.mole_fraction.is_finite()
                || !(0.0..=1.0).contains(&c.mole_fraction)
                || !positive(c.critical_temperature_k)
                || !positive(c.critical_pressure_pa)
                || !positive(c.molar_mass_kg_mol)
                || !c.acentric_factor.is_finite()
            {
                return Err(error(
                    DOMAIN,
                    format!("invalid identity, fraction, or PR parameters for component {i}"),
                ));
            }
            for j in 0..n {
                let kij = self.binary_interaction[i][j];
                if !kij.is_finite()
                    || kij > 1.0
                    || (i == j && kij != 0.0)
                    || kij != self.binary_interaction[j][i]
                {
                    return Err(error(
                        DOMAIN,
                        format!(
                            "kij[{i}][{j}] must be finite, <=1, exactly symmetric, and zero on the diagonal"
                        ),
                    ));
                }
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| self.components[*a].id.cmp(&self.components[*b].id));
        if order
            .windows(2)
            .any(|w| self.components[w[0]].id == self.components[w[1]].id)
        {
            return Err(error(DOMAIN, "duplicate component identity"));
        }
        let components: Vec<_> = order
            .iter()
            .map(|i| {
                let mut c = self.components[*i].clone();
                c.mole_fraction = zero(c.mole_fraction);
                c.acentric_factor = zero(c.acentric_factor);
                c
            })
            .collect();
        // Match the owner's representational simplex tolerance, without changing
        // any fraction. Summation order is canonical even at the tolerance edge.
        let total = sum(components.iter().map(|c| c.mole_fraction));
        if !total.is_finite() || (total - 1.0).abs() > 256.0 * f64::EPSILON * n as f64 {
            return Err(error(
                DOMAIN,
                format!("feed is not normalized: sum(z)={total:.17e}"),
            ));
        }
        Ok(Self {
            components,
            binary_interaction: order
                .iter()
                .map(|i| {
                    order
                        .iter()
                        .map(|j| zero(self.binary_interaction[*i][*j]))
                        .collect()
                })
                .collect(),
            temperature_k: self.temperature_k,
            pressure_pa: self.pressure_pa,
            temperature_range_k: self.temperature_range_k,
            pressure_range_pa: self.pressure_range_pa,
            parameter_source: self.parameter_source.clone(),
        })
    }

    /// Identity-ready input includes every caller parameter and fixed numerical
    /// policy. It deliberately excludes run timing and mutable process state.
    pub fn canonical_json(&self) -> Result<String, FlashError> {
        Ok(spec_json(&self.canonicalized()?))
    }
}

fn owner(spec: &FlashSpec, composition: &[f64]) -> Result<PengRobinsonMixtureV1, FlashError> {
    PengRobinsonMixtureV1::new(
        spec.components
            .iter()
            .map(|c| PengRobinsonComponentV1 {
                critical_temperature: Temperature::new(c.critical_temperature_k),
                critical_pressure: Pressure::new(c.critical_pressure_pa),
                acentric_factor: c.acentric_factor,
                molar_mass: MolarMass::new(c.molar_mass_kg_mol),
            })
            .collect(),
        composition.to_vec(),
        spec.binary_interaction.iter().flatten().copied().collect(),
    )
    .map_err(eos_error)
}

fn options() -> PengRobinsonPhaseScreenOptionsV1 {
    PengRobinsonPhaseScreenOptionsV1 {
        stability: PengRobinsonStabilityOptionsV1 {
            maximum_iterations: STABILITY_ITERATIONS,
            stationarity_tolerance: ITERATION_TOLERANCE,
            tangent_plane_tolerance: ITERATION_TOLERANCE,
        },
        flash: PengRobinsonFlashOptionsV1 {
            maximum_iterations: FLASH_ITERATIONS,
            rachford_rice_iterations: RACHFORD_RICE_ITERATIONS,
            log_k_tolerance: ITERATION_TOLERANCE,
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashPhase {
    pub mole_fractions: Vec<f64>,
    pub compressibility_factor: f64,
    pub molar_volume_m3_per_mol: f64,
    pub mass_density_kg_per_m3: f64,
    pub log_fugacity_coefficients: Vec<f64>,
    /// -(v/P)(dP/dv)_T; this dimensionless numerical guard is not a critical locus.
    pub mechanical_stiffness: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashTrial {
    pub seed: &'static str,
    pub mole_fractions: Vec<f64>,
    pub tangent_plane_distance_over_rt: f64,
    pub stationarity_residual: f64,
    pub iterations: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashAudit {
    pub maximum_material_residual: f64,
    pub maximum_simplex_residual: f64,
    pub maximum_log_fugacity_residual: Option<f64>,
    pub maximum_relative_fugacity_residual: Option<f64>,
    pub rachford_rice_residual: Option<f64>,
    pub phase_separation_inf: Option<f64>,
    pub gibbs_change_over_rt: Option<f64>,
    pub maximum_tpd_recompute_residual: f64,
    pub minimum_mechanical_stiffness: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlashReport {
    pub spec: FlashSpec,
    pub phase_count: usize,
    pub phase_status: &'static str,
    pub vapor_fraction_mol: Option<f64>,
    pub homogeneous: Option<FlashPhase>,
    pub liquid: Option<FlashPhase>,
    pub vapor: Option<FlashPhase>,
    pub stability_trials: Vec<FlashTrial>,
    pub instability_witness_seed: Option<&'static str>,
    pub audit: FlashAudit,
    pub flash_iterations: Option<usize>,
    pub source_eos_evaluation_upper_bound: usize,
    pub independent_audit_eos_evaluations: usize,
}

fn check_composition(values: &[f64], feed: &[f64]) -> Result<f64, FlashError> {
    if values.len() != feed.len()
        || values.iter().zip(feed).any(|(x, z)| {
            !x.is_finite()
                || !(0.0..=1.0).contains(x)
                || (*z == 0.0 && *x != 0.0)
                || (*z > 0.0 && *x <= 0.0)
        })
    {
        return Err(error(
            BALANCE,
            "phase composition has invalid support, dimensions, or fractions",
        ));
    }
    let residual = (sum(values.iter().copied()) - 1.0).abs();
    if !residual.is_finite() || residual > AUDIT_TOLERANCE {
        return Err(error(
            BALANCE,
            format!("phase simplex residual {residual:e} exceeds tolerance"),
        ));
    }
    Ok(residual)
}

fn fresh_root(
    spec: &FlashSpec,
    composition: &[f64],
    phase: PengRobinsonPhaseV1,
    cancelled: &mut dyn FnMut() -> bool,
) -> Result<PengRobinsonPhaseRootV1, FlashError> {
    poll(cancelled)?;
    let evaluated = owner(spec, composition)?
        .evaluate_pt(
            Temperature::new(spec.temperature_k),
            Pressure::new(spec.pressure_pa),
        )
        .map_err(eos_error)?;
    poll(cancelled)?;
    let root = evaluated.select(phase);
    if root.log_fugacity_coefficients().len() != composition.len()
        || root
            .log_fugacity_coefficients()
            .iter()
            .any(|x| !x.is_finite())
        || !root.residual_gibbs_over_rt().is_finite()
    {
        return Err(error(
            NONFINITE,
            "fresh EOS produced nonfinite or incorrectly sized fugacity data",
        ));
    }
    Ok(root.clone())
}

fn phase_state(
    root: &PengRobinsonPhaseRootV1,
    composition: &[f64],
    pressure: f64,
) -> Result<FlashPhase, FlashError> {
    let v = root.molar_volume_m3_per_mol();
    let stiffness = -(v / pressure) * root.pressure_derivatives().1;
    if !positive(root.compressibility_factor())
        || !positive(v)
        || !positive(root.mass_density_kg_per_m3())
        || !stiffness.is_finite()
    {
        return Err(error(
            NONFINITE,
            "nonfinite or nonpositive published phase properties",
        ));
    }
    if stiffness <= MIN_MECHANICAL_STIFFNESS {
        return Err(error(
            UNRESOLVED,
            format!(
                "NEAR_CRITICAL_UNRESOLVED: dimensionless mechanical stiffness {stiffness:e} does not exceed the declared numerical-resolution guard; no critical-point identification is made"
            ),
        ));
    }
    Ok(FlashPhase {
        mole_fractions: composition.to_vec(),
        compressibility_factor: root.compressibility_factor(),
        molar_volume_m3_per_mol: v,
        mass_density_kg_per_m3: root.mass_density_kg_per_m3(),
        log_fugacity_coefficients: root.log_fugacity_coefficients().to_vec(),
        mechanical_stiffness: stiffness,
    })
}

fn audit_trial(
    spec: &FlashSpec,
    feed: &[f64],
    feed_root: &PengRobinsonPhaseRootV1,
    seed: &'static str,
    trial: &PengRobinsonStabilityTrialV1,
    cancelled: &mut dyn FnMut() -> bool,
) -> Result<(FlashTrial, f64, f64), FlashError> {
    let w = trial.mole_fractions();
    let simplex = check_composition(w, feed)?;
    let root = fresh_root(spec, w, PengRobinsonPhaseV1::Stable, cancelled)?;
    let mut forces = Vec::with_capacity(w.len());
    for i in 0..w.len() {
        forces.push(if feed[i] == 0.0 {
            0.0
        } else {
            w[i].ln() + root.log_fugacity_coefficients()[i]
                - feed[i].ln()
                - feed_root.log_fugacity_coefficients()[i]
        });
    }
    let tpd = sum(w.iter().zip(&forces).map(|(wi, force)| wi * force));
    let stationarity = w
        .iter()
        .zip(forces)
        .filter(|(wi, _)| **wi > 0.0)
        .map(|(_, force)| (force - tpd).abs())
        .fold(0.0, f64::max);
    let discrepancy = (tpd - trial.tangent_plane_distance_over_rt()).abs();
    if !tpd.is_finite()
        || !stationarity.is_finite()
        || !discrepancy.is_finite()
        || discrepancy > AUDIT_TOLERANCE
        || stationarity > AUDIT_TOLERANCE
        || !trial.stationarity_residual().is_finite()
        || trial.stationarity_residual() > ITERATION_TOLERANCE
    {
        return Err(error(
            BALANCE,
            format!(
                "independent {seed} TPD audit failed: stationarity={stationarity:e}, TPD discrepancy={discrepancy:e}"
            ),
        ));
    }
    Ok((
        FlashTrial {
            seed,
            mole_fractions: w.to_vec(),
            tangent_plane_distance_over_rt: tpd,
            stationarity_residual: stationarity,
            iterations: trial.iterations(),
        },
        discrepancy,
        simplex,
    ))
}

fn dimensionless_gibbs(composition: &[f64], root: &PengRobinsonPhaseRootV1) -> f64 {
    sum(composition
        .iter()
        .zip(root.log_fugacity_coefficients())
        .filter(|(x, _)| **x > 0.0)
        .map(|(x, phi)| x * (x.ln() + phi)))
}

/// Run the original finite two-seed stability screen, and flash only when its
/// converged tangent-plane search supplies a negative witness. Failed splits
/// never become homogeneous successes. Cancellation is shared with the caller;
/// the additional local cap is cooperative and polled by the upstream owner.
pub fn evaluate(
    spec: &FlashSpec,
    mut cancelled: impl FnMut() -> bool,
) -> Result<FlashReport, FlashError> {
    let started = Instant::now();
    let mut bounded = || started.elapsed() >= Duration::from_secs(WALL_SECONDS) || cancelled();
    let cancellation: &mut dyn FnMut() -> bool = &mut bounded;
    poll(cancellation)?;
    let spec = spec.canonicalized()?;
    let feed: Vec<_> = spec.components.iter().map(|c| c.mole_fraction).collect();
    let model = owner(&spec, &feed)?;
    poll(cancellation)?;
    let screened = model
        .phase_screen_pt_cancellable(
            Temperature::new(spec.temperature_k),
            Pressure::new(spec.pressure_pa),
            options(),
            &mut *cancellation,
        )
        .map_err(flash_error)?;
    poll(cancellation)?;
    let feed_root = fresh_root(&spec, &feed, PengRobinsonPhaseV1::Stable, cancellation)?;
    let mut maximum_simplex_residual = check_composition(&feed, &feed)?;
    let mut maximum_tpd_recompute_residual = 0.0_f64;
    let mut trials = Vec::with_capacity(2);
    for (seed, trial) in [
        ("wilson_vapor", screened.stability().vapor_seed()),
        ("wilson_liquid", screened.stability().liquid_seed()),
    ] {
        let (audited, discrepancy, simplex) =
            audit_trial(&spec, &feed, &feed_root, seed, trial, cancellation)?;
        maximum_tpd_recompute_residual = maximum_tpd_recompute_residual.max(discrepancy);
        maximum_simplex_residual = maximum_simplex_residual.max(simplex);
        trials.push(audited);
    }
    let witness = trials
        .iter()
        .filter(|t| t.tangent_plane_distance_over_rt < -ITERATION_TOLERANCE)
        .min_by(|a, b| {
            a.tangent_plane_distance_over_rt
                .total_cmp(&b.tangent_plane_distance_over_rt)
        })
        .map(|t| t.seed);
    if witness.is_some() != screened.stability().instability_witness().is_some() {
        return Err(error(
            SOLVER,
            "independent TPD evaluation crosses the declared negative-witness threshold",
        ));
    }
    let mut report = FlashReport {
        spec,
        phase_count: 1,
        phase_status: "homogeneous_screened",
        vapor_fraction_mol: None,
        homogeneous: None,
        liquid: None,
        vapor: None,
        stability_trials: trials,
        instability_witness_seed: witness,
        audit: FlashAudit {
            maximum_material_residual: 0.0,
            maximum_simplex_residual,
            maximum_log_fugacity_residual: None,
            maximum_relative_fugacity_residual: None,
            rachford_rice_residual: None,
            phase_separation_inf: None,
            gibbs_change_over_rt: None,
            maximum_tpd_recompute_residual,
            minimum_mechanical_stiffness: 0.0,
        },
        flash_iterations: None,
        source_eos_evaluation_upper_bound: screened.eos_evaluation_upper_bound(),
        independent_audit_eos_evaluations: 3,
    };
    if let Some(split) = screened.two_phase() {
        let beta = split.vapor_fraction_mol();
        if !beta.is_finite() || beta <= 0.0 || beta >= 1.0 || witness.is_none() {
            return Err(error(
                BALANCE,
                "a two-phase result requires an instability witness and 0 < beta < 1",
            ));
        }
        let x = split.liquid_mole_fractions();
        let y = split.vapor_mole_fractions();
        for phase in [x, y] {
            report.audit.maximum_simplex_residual = report
                .audit
                .maximum_simplex_residual
                .max(check_composition(phase, &feed)?);
        }
        let separation = x
            .iter()
            .zip(y)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f64::max);
        if separation <= MIN_PHASE_SEPARATION {
            return Err(error(
                UNRESOLVED,
                format!(
                    "NEAR_CRITICAL_UNRESOLVED: phase separation {separation:e} does not exceed 1e-6; no nontrivial split is published"
                ),
            ));
        }
        let liquid = fresh_root(&report.spec, x, PengRobinsonPhaseV1::Liquid, cancellation)?;
        let vapor = fresh_root(&report.spec, y, PengRobinsonPhaseV1::Vapor, cancellation)?;
        let mut material = 0.0_f64;
        let mut log_fugacity = 0.0_f64;
        let mut rr_terms = Vec::with_capacity(feed.len());
        for i in 0..feed.len() {
            let reconstructed = (1.0 - beta) * x[i] + beta * y[i];
            material = material.max((reconstructed - feed[i]).abs());
            if feed[i] > 0.0 {
                // Logs avoid overflow/underflow in the actual fugacities. The
                // equivalent RR expression avoids forming a huge ratio y/x.
                let gap = x[i].ln() + liquid.log_fugacity_coefficients()[i]
                    - y[i].ln()
                    - vapor.log_fugacity_coefficients()[i];
                if !gap.is_finite() || !positive(reconstructed) {
                    return Err(error(
                        NONFINITE,
                        "unrepresentable fugacity or material audit",
                    ));
                }
                log_fugacity = log_fugacity.max(gap.abs());
                rr_terms.push(feed[i] * ((y[i] - x[i]) / reconstructed));
            }
        }
        let rr = sum(rr_terms).abs();
        let dg = (1.0 - beta) * dimensionless_gibbs(x, &liquid)
            + beta * dimensionless_gibbs(y, &vapor)
            - dimensionless_gibbs(&feed, &feed_root);
        if !material.is_finite()
            || !rr.is_finite()
            || !dg.is_finite()
            || material > AUDIT_TOLERANCE
            || rr > AUDIT_TOLERANCE
            || log_fugacity > AUDIT_TOLERANCE
            || dg > ITERATION_TOLERANCE
            || (dg - split.gibbs_change_over_rt()).abs() > AUDIT_TOLERANCE
        {
            return Err(error(
                BALANCE,
                format!(
                    "independent flash audit failed: material={material:e}, RR={rr:e}, log fugacity={log_fugacity:e}, Gibbs change/RT={dg:e}"
                ),
            ));
        }
        let liquid = phase_state(&liquid, x, report.spec.pressure_pa)?;
        let vapor = phase_state(&vapor, y, report.spec.pressure_pa)?;
        report.audit.minimum_mechanical_stiffness =
            liquid.mechanical_stiffness.min(vapor.mechanical_stiffness);
        report.audit.maximum_material_residual = material;
        report.audit.maximum_log_fugacity_residual = Some(log_fugacity);
        report.audit.maximum_relative_fugacity_residual = Some(-(-log_fugacity).exp_m1());
        report.audit.rachford_rice_residual = Some(rr);
        report.audit.phase_separation_inf = Some(separation);
        report.audit.gibbs_change_over_rt = Some(dg);
        report.phase_count = 2;
        report.phase_status = "two_phase";
        report.vapor_fraction_mol = Some(beta);
        report.liquid = Some(liquid);
        report.vapor = Some(vapor);
        report.flash_iterations = Some(split.iterations());
        report.independent_audit_eos_evaluations += 2;
    } else {
        let homogeneous = phase_state(&feed_root, &feed, report.spec.pressure_pa)?;
        report.audit.minimum_mechanical_stiffness = homogeneous.mechanical_stiffness;
        report.homogeneous = Some(homogeneous);
    }
    poll(cancellation)?;
    Ok(report)
}

fn string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c <= '\u{001f}' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn number(value: f64) -> String {
    if value.is_finite() {
        zero(value).to_string()
    } else {
        "null".into()
    }
}

fn optional(value: Option<f64>) -> String {
    value.map(number).unwrap_or_else(|| "null".into())
}

fn vector(values: &[f64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|v| number(*v))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn controls_json() -> String {
    format!(
        concat!(
            "{{\"stability_seed_policy\":\"wilson_vapor_and_liquid\",",
            "\"stability_maximum_iterations_per_seed\":{},\"stationarity_tolerance\":{},",
            "\"negative_tpd_threshold\":{},\"flash_maximum_iterations\":{},",
            "\"rachford_rice_iterations\":{},\"log_k_tolerance\":{},",
            "\"independent_audit_tolerance\":{},\"minimum_phase_separation_inf\":{},",
            "\"minimum_dimensionless_mechanical_stiffness\":{},",
            "\"cooperative_wall_seconds\":{},\"maximum_components\":{},",
            "\"maximum_source_eos_evaluations\":{},\"maximum_audit_eos_evaluations\":5,",
            "\"feed_normalization\":\"none\",\"volume_translation\":\"none\"}}"
        ),
        STABILITY_ITERATIONS,
        number(ITERATION_TOLERANCE),
        number(-ITERATION_TOLERANCE),
        FLASH_ITERATIONS,
        RACHFORD_RICE_ITERATIONS,
        number(ITERATION_TOLERANCE),
        number(AUDIT_TOLERANCE),
        number(MIN_PHASE_SEPARATION),
        number(MIN_MECHANICAL_STIFFNESS),
        WALL_SECONDS,
        MAX_FLASH_COMPONENTS,
        1 + 2 * STABILITY_ITERATIONS + 6 * FLASH_ITERATIONS + 2
    )
}

fn spec_json(spec: &FlashSpec) -> String {
    let components = spec
        .components
        .iter()
        .map(|c| {
            format!(
                concat!(
                    "{{\"id\":{},\"mole_fraction\":{},\"critical_temperature_k\":{},",
                    "\"critical_pressure_pa\":{},\"acentric_factor\":{},\"molar_mass_kg_mol\":{}}}"
                ),
                string(&c.id),
                number(c.mole_fraction),
                number(c.critical_temperature_k),
                number(c.critical_pressure_pa),
                number(c.acentric_factor),
                number(c.molar_mass_kg_mol)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let matrix = spec
        .binary_interaction
        .iter()
        .map(|row| vector(row))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        concat!(
            "{{\"model\":\"peng_robinson_original_1976\",\"evaluator_version\":{},",
            "\"components\":[{}],\"temperature_k\":{},\"pressure_pa\":{},",
            "\"temperature_range_k\":{},\"pressure_range_pa\":{},",
            "\"binary_interaction\":[{}],\"parameter_source\":{},\"solver_controls\":{}}}"
        ),
        PENG_ROBINSON_EVALUATOR_VERSION_V1,
        components,
        number(spec.temperature_k),
        number(spec.pressure_pa),
        vector(&spec.temperature_range_k),
        vector(&spec.pressure_range_pa),
        matrix,
        string(&spec.parameter_source),
        controls_json()
    )
}

fn phase_json(phase: Option<&FlashPhase>) -> String {
    phase.map(|p| format!(concat!(
        "{{\"mole_fractions\":{},\"compressibility_factor\":{},\"molar_volume_m3_per_mol\":{},",
        "\"mass_density_kg_per_m3\":{},\"log_fugacity_coefficients\":{},\"mechanical_stiffness\":{}}}"
    ), vector(&p.mole_fractions), number(p.compressibility_factor), number(p.molar_volume_m3_per_mol),
        number(p.mass_density_kg_per_m3), vector(&p.log_fugacity_coefficients), number(p.mechanical_stiffness)))
        .unwrap_or_else(|| "null".into())
}

impl FlashReport {
    pub fn to_json(&self) -> String {
        let ids = self
            .spec
            .components
            .iter()
            .map(|c| string(&c.id))
            .collect::<Vec<_>>()
            .join(",");
        let trials = self.stability_trials.iter().map(|t| format!(concat!(
            "{{\"seed\":{},\"mole_fractions\":{},\"tangent_plane_distance_over_rt\":{},",
            "\"stationarity_residual\":{},\"iterations\":{}}}"
        ), string(t.seed), vector(&t.mole_fractions), number(t.tangent_plane_distance_over_rt),
            number(t.stationarity_residual), t.iterations)).collect::<Vec<_>>().join(",");
        let a = &self.audit;
        format!(
            concat!(
                "{{\"schema\":\"fchem.peng-robinson-flash.v1\",\"class\":\"Estimated\",",
                "\"admitted\":false,\"grants\":[],\"input\":{},\"component_ids\":[{}],",
                "\"phase_count\":{},\"phase_status\":{},\"vapor_fraction_mol\":{},",
                "\"homogeneous\":{},\"liquid\":{},\"vapor\":{},",
                "\"stability\":{{\"global_minimum_certified\":false,",
                "\"seed_policy\":\"two Wilson seeds: normalized z*K and z/K\",",
                "\"scope\":\"finite two-start PT screening and at most two fluid phases; no three-phase, solid, electrolyte, or global stability certificate\",",
                "\"trials\":[{}],\"instability_witness_seed\":{}}},",
                "\"audit\":{{\"maximum_material_residual\":{},\"maximum_simplex_residual\":{},",
                "\"maximum_log_fugacity_residual\":{},\"maximum_relative_fugacity_residual\":{},",
                "\"rachford_rice_residual\":{},\"phase_separation_inf\":{},\"gibbs_change_over_rt\":{},",
                "\"maximum_tpd_recompute_residual\":{},\"minimum_mechanical_stiffness\":{}}},",
                "\"work\":{{\"flash_iterations\":{},\"source_eos_evaluation_upper_bound\":{},",
                "\"independent_audit_eos_evaluations\":{},\"source_count_is_upper_bound\":true}},",
                "\"parameter_provenance\":\"caller label and validity box; no measured-data admission or validation of parameter accuracy\"}}"
            ),
            spec_json(&self.spec),
            ids,
            self.phase_count,
            string(self.phase_status),
            optional(self.vapor_fraction_mol),
            phase_json(self.homogeneous.as_ref()),
            phase_json(self.liquid.as_ref()),
            phase_json(self.vapor.as_ref()),
            trials,
            self.instability_witness_seed
                .map(string)
                .unwrap_or_else(|| "null".into()),
            number(a.maximum_material_residual),
            number(a.maximum_simplex_residual),
            optional(a.maximum_log_fugacity_residual),
            optional(a.maximum_relative_fugacity_residual),
            optional(a.rachford_rice_residual),
            optional(a.phase_separation_inf),
            optional(a.gibbs_change_over_rt),
            number(a.maximum_tpd_recompute_residual),
            number(a.minimum_mechanical_stiffness),
            self.flash_iterations
                .map(|x| x.to_string())
                .unwrap_or_else(|| "null".into()),
            self.source_eos_evaluation_upper_bound,
            self.independent_audit_eos_evaluations
        )
    }
}

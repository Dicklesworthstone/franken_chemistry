//! Conditional population crystallization with finite specimen thermal feedback.
//!
//! Common-temperature, initially fully remelted subset of
//! plan §16.8. Explicit exponential temperature laws modulate radius-scaled class
//! hazards. A prescribed or finite-capacity bath exchanges sensible heat. Crystallization releases its
//! own declared energy, never a substituted melting DSC endotherm. Class identity,
//! original inventories and sources survive every bath transition.
//!
//! Sourced point inputs only: local step-doubling estimates are numerical
//! diagnostics, not physical uncertainty enclosures or global error guarantees.
//! Linear growth advances in physical seconds or in equivalent seconds at a
//! sourced reference temperature. Every nucleus carries its progress through
//! bath transitions and latent self-heating. This common-temperature model
//! covers sub-melting histories of a conserved capsule population.
use crate::domain;
use crate::pcm_population::{CapsuleClass, GrowthLaw, MAX_CLASSES, contains, label, sourced};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;
pub const MAX_COUPLED_STAGES: usize = 64;
pub const MAX_COUPLED_WORK: u64 = 20_000_000;
/// Total retained class/birth-interval cohorts. Mature cohorts are discarded;
/// this is a storage limit, not a licence to discard an unfinished cohort.
pub const MAX_COUPLED_COHORTS: usize = 131_072;
const MAX_SCALAR_ITERATIONS: usize = 80;
fn number(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
fn point(value: &QuantityInput, name: &str, positive: bool) -> Result<f64> {
    sourced(value, name)?;
    if value.bounds().lo() != value.bounds().hi() {
        return Err(domain(
            format!("{name} has uncertain support, outside the coupled point-input subset"),
            "Retain the complete uncertainty in a suitable solver; do not select a midpoint or silently use a labelled nominal.",
        ));
    }
    let exact = value.bounds().lo();
    if positive && exact <= Rational::ZERO {
        return Err(domain(
            format!("{name} must be strictly positive"),
            "Supply a positive sourced point value in the stated units.",
        ));
    }
    let converted = number(exact);
    if !converted.is_finite() || (positive && converted <= 0.0) {
        return Err(numerical(
            "a point input is outside finite numerical resolution",
        ));
    }
    Ok(converted)
}
fn numerical(reason: &str) -> fchem_elements::Refusal {
    domain(
        reason,
        "Use supported temperature/rate scales and numerical tolerances, or a solver that can represent this regime; no partial trajectory is returned as success.",
    )
}
/// Explicit assumption: lambda(T)=lambda(T_ref)*exp(-(T-T_ref)/theta), theta>0.
/// All volume/surface/nucleant reference contributions share this multiplier.
/// This is not a universal PCM fit or an inference from a melting endotherm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExponentialTemperatureHazard {
    reference_temperature_k: QuantityInput,
    temperature_scale_k: QuantityInput,
    valid_temperature_k: RationalInterval,
    assumption: String,
}
impl ExponentialTemperatureHazard {
    pub fn new(
        reference_temperature_k: QuantityInput,
        temperature_scale_k: QuantityInput,
        valid_temperature_k: RationalInterval,
        assumption: impl Into<String>,
    ) -> Result<Self> {
        point(
            &reference_temperature_k,
            "hazard reference temperature",
            true,
        )?;
        point(&temperature_scale_k, "hazard temperature scale theta", true)?;
        crate::positive_range(valid_temperature_k, "hazard temperature domain")?;
        contains(
            valid_temperature_k,
            reference_temperature_k.bounds(),
            "hazard reference temperature",
        )?;
        let assumption = assumption.into();
        label(&assumption, "exponential hazard model assumption")?;
        Ok(Self {
            reference_temperature_k,
            temperature_scale_k,
            valid_temperature_k,
            assumption,
        })
    }
    pub fn reference_temperature_k(&self) -> &QuantityInput {
        &self.reference_temperature_k
    }
    pub fn temperature_scale_k(&self) -> &QuantityInput {
        &self.temperature_scale_k
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn assumption(&self) -> &str {
        &self.assumption
    }
}
/// Growth speed multiplier exp(-(T - T_ref)/theta) over a class's declared
/// sub-melting domain. At T_ref, the class grows over its reference duration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExponentialGrowthClock {
    pub reference_temperature_k: QuantityInput,
    pub temperature_scale_k: QuantityInput,
    pub assumption: String,
}
/// The retained class's latent share allocates the supplied crystallization
/// exotherm under the population's explicit allocation assumption. It is never
/// inferred to be a number fraction, core-mass share or melting-capacity share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupledClass {
    class: CapsuleClass,
    temperature_hazard: ExponentialTemperatureHazard,
    growth_clock: Option<ExponentialGrowthClock>,
}
impl CoupledClass {
    pub fn new(
        class: CapsuleClass,
        temperature_hazard: ExponentialTemperatureHazard,
    ) -> Result<Self> {
        if let GrowthLaw::Linear { duration_s, .. } = class.growth() {
            point(duration_s, "linear crystal-growth duration", true)?;
        }
        point(class.radius_m(), "coupled capsule radius", true)?;
        for (name, value) in [
            (
                "volume reference hazard",
                class.hazard().volume_at_reference_per_s(),
            ),
            (
                "surface reference hazard",
                class.hazard().surface_at_reference_per_s(),
            ),
            ("nucleant reference hazard", class.hazard().nucleant_per_s()),
        ] {
            point(value, name, false)?;
        }
        contains(
            class.hazard().valid_temperature_k(),
            temperature_hazard.valid_temperature_k(),
            "reference hazard's declared temperature applicability",
        )?;
        Ok(Self {
            class,
            temperature_hazard,
            growth_clock: None,
        })
    }
    /// Bind a separate temperature sensitivity for growth after nucleation.
    pub fn with_growth_clock(mut self, clock: ExponentialGrowthClock) -> Result<Self> {
        let GrowthLaw::Linear {
            valid_temperature_k,
            ..
        } = self.class.growth()
        else {
            return Err(domain(
                "an exponential growth clock requires a finite linear growth duration",
                "Supply a sourced finite duration at the clock's reference temperature.",
            ));
        };
        point(
            &clock.reference_temperature_k,
            "growth reference temperature",
            true,
        )?;
        point(&clock.temperature_scale_k, "growth temperature scale", true)?;
        contains(
            *valid_temperature_k,
            clock.reference_temperature_k.bounds(),
            "growth reference temperature",
        )?;
        label(&clock.assumption, "growth clock assumption")?;
        self.growth_clock = Some(clock);
        Ok(self)
    }
    pub fn growth_clock(&self) -> Option<&ExponentialGrowthClock> {
        self.growth_clock.as_ref()
    }
    pub fn class(&self) -> &CapsuleClass {
        &self.class
    }
    pub fn temperature_hazard(&self) -> &ExponentialTemperatureHazard {
        &self.temperature_hazard
    }
}
/// Constant sensible C of the whole specimen, including inert matrix and shell
/// dilution. Latent energy must not be folded into C. Core/shell/matrix share T
/// only under the sourced relaxation declaration at the actual operating bath
/// boundaries. The whole temperature domain is strictly below a sourced melting
/// onset: heating within it is allowed, but no population remelting/reset occurs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonTemperatureBody {
    sensible_heat_capacity_j_k: QuantityInput,
    initial_temperature_k: QuantityInput,
    valid_temperature_k: RationalInterval,
    melting_onset_k: QuantityInput,
    relaxation_ratio: QuantityInput,
    maximum_relaxation_ratio: Rational,
    declaration: String,
}
impl CommonTemperatureBody {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sensible_heat_capacity_j_k: QuantityInput,
        initial_temperature_k: QuantityInput,
        valid_temperature_k: RationalInterval,
        melting_onset_k: QuantityInput,
        relaxation_ratio: QuantityInput,
        maximum_relaxation_ratio: Rational,
        declaration: impl Into<String>,
    ) -> Result<Self> {
        point(
            &sensible_heat_capacity_j_k,
            "total sensible heat capacity",
            true,
        )?;
        point(&initial_temperature_k, "initial specimen temperature", true)?;
        point(&melting_onset_k, "melting onset temperature", true)?;
        point(
            &relaxation_ratio,
            "common-temperature relaxation ratio",
            false,
        )?;
        crate::positive_range(valid_temperature_k, "common-temperature body domain")?;
        contains(
            valid_temperature_k,
            initial_temperature_k.bounds(),
            "initial body temperature",
        )?;
        if valid_temperature_k.hi() >= melting_onset_k.bounds().lo() {
            return Err(domain(
                "the coupled body temperature domain reaches the declared melting onset",
                "Declare a strictly sub-melting domain or use a model with explicit remelting and retained-seed state; this model never resets a population on heating.",
            ));
        }
        if maximum_relaxation_ratio < Rational::ZERO
            || maximum_relaxation_ratio > Rational::ONE
            || relaxation_ratio.bounds().hi() > maximum_relaxation_ratio
        {
            return Err(domain(
                "the common-temperature relaxation ratio exceeds its declared admissible limit",
                "Use a coupled core/shell/matrix model for appreciable internal resistance, or supply a valid small-ratio declaration for the actual specimen and boundary.",
            ));
        }
        let declaration = declaration.into();
        label(
            &declaration,
            "common-temperature sensible-capacity and relaxation declaration",
        )?;
        Ok(Self {
            sensible_heat_capacity_j_k,
            initial_temperature_k,
            valid_temperature_k,
            melting_onset_k,
            relaxation_ratio,
            maximum_relaxation_ratio,
            declaration,
        })
    }
    pub fn sensible_heat_capacity_j_k(&self) -> &QuantityInput {
        &self.sensible_heat_capacity_j_k
    }
    pub fn initial_temperature_k(&self) -> &QuantityInput {
        &self.initial_temperature_k
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn melting_onset_k(&self) -> &QuantityInput {
        &self.melting_onset_k
    }
    pub fn relaxation_ratio(&self) -> &QuantityInput {
        &self.relaxation_ratio
    }
    pub fn maximum_relaxation_ratio(&self) -> Rational {
        self.maximum_relaxation_ratio
    }
    pub fn declaration(&self) -> &str {
        &self.declaration
    }
}
/// Immutable original whole-specimen crystallization-energy inventory.
/// Q_p=Q_total*latent_share is allocated exactly before numerical conversion.
/// The assumption identifies the specimen/basis and justifies those shares for
/// its exotherm. Q_total=0 is a decoupled limit, not zero melting-capacity evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupledPopulation {
    classes: Vec<CoupledClass>,
    crystallization_energy_j: QuantityInput,
    energy_allocation_assumption: String,
    body: CommonTemperatureBody,
}
impl CoupledPopulation {
    pub fn new(
        mut classes: Vec<CoupledClass>,
        crystallization_energy_j: QuantityInput,
        energy_allocation_assumption: impl Into<String>,
        body: CommonTemperatureBody,
    ) -> Result<Self> {
        point(
            &crystallization_energy_j,
            "full specimen crystallization energy",
            false,
        )?;
        if classes.is_empty() || classes.len() > MAX_CLASSES {
            return Err(domain(
                format!("a coupled population requires 1..={MAX_CLASSES} classes"),
                "Supply a bounded explicit population without collapsing its slow classes.",
            ));
        }
        let energy_allocation_assumption = energy_allocation_assumption.into();
        label(
            &energy_allocation_assumption,
            "crystallization-energy allocation assumption",
        )?;
        classes.sort_by(|a, b| a.class.name().cmp(b.class.name()));
        let mut share = Rational::ZERO;
        for (index, class) in classes.iter().enumerate() {
            if index > 0 && classes[index - 1].class.name() == class.class.name() {
                return Err(domain(
                    "coupled population class names must be unique",
                    "Retain a unique identity for every class; duplicates cannot overwrite an inventory.",
                ));
            }
            share = share.checked_add(class.class.latent_share())?;
            contains(
                class.temperature_hazard.valid_temperature_k,
                body.valid_temperature_k,
                "whole common-temperature body domain",
            )?;
            if let GrowthLaw::Linear {
                valid_temperature_k,
                ..
            } = class.class.growth()
            {
                contains(
                    *valid_temperature_k,
                    body.valid_temperature_k,
                    "whole body domain for the fixed linear-growth law",
                )?;
            }
            crystallization_energy_j
                .bounds()
                .lo()
                .checked_mul(class.class.latent_share())?;
        }
        if share != Rational::ONE {
            return Err(domain(
                "coupled class crystallization-energy shares must sum exactly to one",
                "Specify the complete original crystallization-energy inventory, including slow or zero-hazard classes; never renormalize a truncated population.",
            ));
        }
        Ok(Self {
            classes,
            crystallization_energy_j,
            energy_allocation_assumption,
            body,
        })
    }
    pub fn classes(&self) -> &[CoupledClass] {
        &self.classes
    }
    pub fn crystallization_energy_j(&self) -> &QuantityInput {
        &self.crystallization_energy_j
    }
    pub fn energy_allocation_assumption(&self) -> &str {
        &self.energy_allocation_assumption
    }
    pub fn body(&self) -> &CommonTemperatureBody {
        &self.body
    }
    pub fn class_crystallization_energy_j(&self, class_index: usize) -> Result<Rational> {
        let class = self.classes.get(class_index).ok_or_else(|| {
            domain(
                "class index is outside this coupled population",
                "Use an index from the retained original class list.",
            )
        })?;
        self.crystallization_energy_j
            .bounds()
            .lo()
            .checked_mul(class.class.latent_share())
    }
}
/// Only external bath T and conductance change at boundaries. Temperature,
/// nucleation exposure, source identity and all original class energies persist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupledBathStage {
    label: String,
    duration_s: QuantityInput,
    bath_temperature_k: QuantityInput,
    conductance_w_k: QuantityInput,
}
impl CoupledBathStage {
    pub fn new(
        name: impl Into<String>,
        duration_s: QuantityInput,
        bath_temperature_k: QuantityInput,
        conductance_w_k: QuantityInput,
    ) -> Result<Self> {
        let name = name.into();
        label(&name, "coupled bath stage")?;
        point(&duration_s, "coupled stage duration", true)?;
        point(&bath_temperature_k, "bath temperature", true)?;
        point(&conductance_w_k, "bath conductance", false)?;
        Ok(Self {
            label: name,
            duration_s,
            bath_temperature_k,
            conductance_w_k,
        })
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn duration_s(&self) -> &QuantityInput {
        &self.duration_s
    }
    pub fn bath_temperature_k(&self) -> &QuantityInput {
        &self.bath_temperature_k
    }
    pub fn conductance_w_k(&self) -> &QuantityInput {
        &self.conductance_w_k
    }
}
/// One retained, well-mixed receiver with finite sensible heat capacity.
///
/// It exchanges heat only with the specimen. No thermostat, replacement,
/// phase change or heat leak is implicit. Its temperature and energy carry
/// through every contact stage, under the sourced constant-capacity premise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiniteBath {
    sensible_heat_capacity_j_k: QuantityInput,
    initial_temperature_k: QuantityInput,
    valid_temperature_k: RationalInterval,
    declaration: String,
}
impl FiniteBath {
    pub fn new(
        sensible_heat_capacity_j_k: QuantityInput,
        initial_temperature_k: QuantityInput,
        valid_temperature_k: RationalInterval,
        declaration: impl Into<String>,
    ) -> Result<Self> {
        point(
            &sensible_heat_capacity_j_k,
            "finite bath sensible heat capacity",
            true,
        )?;
        point(
            &initial_temperature_k,
            "finite bath initial temperature",
            true,
        )?;
        crate::positive_range(valid_temperature_k, "finite bath temperature domain")?;
        contains(
            valid_temperature_k,
            initial_temperature_k.bounds(),
            "finite bath initial temperature",
        )?;
        let declaration = declaration.into();
        label(
            &declaration,
            "finite bath constant-capacity and mixing premise",
        )?;
        Ok(Self {
            sensible_heat_capacity_j_k,
            initial_temperature_k,
            valid_temperature_k,
            declaration,
        })
    }
    pub fn sensible_heat_capacity_j_k(&self) -> &QuantityInput {
        &self.sensible_heat_capacity_j_k
    }
    pub fn initial_temperature_k(&self) -> &QuantityInput {
        &self.initial_temperature_k
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn declaration(&self) -> &str {
        &self.declaration
    }
}
/// A contact interval with the same finite receiver. Only conductance changes;
/// zero conductance detaches it without resetting either thermal state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiniteBathStage {
    label: String,
    duration_s: QuantityInput,
    conductance_w_k: QuantityInput,
}
impl FiniteBathStage {
    pub fn new(
        name: impl Into<String>,
        duration_s: QuantityInput,
        conductance_w_k: QuantityInput,
    ) -> Result<Self> {
        let name = name.into();
        label(&name, "finite bath contact stage")?;
        point(&duration_s, "finite bath contact duration", true)?;
        point(&conductance_w_k, "finite bath conductance", false)?;
        Ok(Self {
            label: name,
            duration_s,
            conductance_w_k,
        })
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn duration_s(&self) -> &QuantityInput {
        &self.duration_s
    }
    pub fn conductance_w_k(&self) -> &QuantityInput {
        &self.conductance_w_k
    }
}
/// Local step-doubling tolerances, not confidence intervals or certified/global
/// truncation bounds. Energy tolerance bounds both step and cumulative ledgers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoupledControls {
    pub maximum_step_s: f64,
    pub minimum_step_s: f64,
    pub temperature_tolerance_k: f64,
    pub fraction_tolerance: f64,
    pub energy_tolerance_j: f64,
    pub maximum_work: u64,
}
impl CoupledControls {
    fn validate(self) -> Result<()> {
        if [
            self.maximum_step_s,
            self.minimum_step_s,
            self.temperature_tolerance_k,
            self.fraction_tolerance,
            self.energy_tolerance_j,
        ]
        .iter()
        .any(|x| !x.is_finite() || *x <= 0.0)
            || self.minimum_step_s > self.maximum_step_s
            || self.fraction_tolerance > 1.0
            || self.maximum_work == 0
            || self.maximum_work > MAX_COUPLED_WORK
        {
            return Err(domain(
                "coupled integration controls require finite positive tolerances/steps, min step <= max step, fraction tolerance <= 1, and a bounded work allowance",
                "Declare explicit numerical controls and maximum_work in 1..=20,000,000.",
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct CoupledClassTrace {
    pub name: String,
    /// Elapsed seconds at the reference growth speed for this thermal history.
    /// Instantaneous growth and a temperature-sensitive class with identically
    /// zero nucleation hazard have no evaluated growth clock.
    pub effective_growth_time_s: Option<f64>,
    /// Fraction of capsules that have never nucleated.
    pub survival: f64,
    /// Fraction of the class's crystallization energy already released.
    pub crystallized_fraction: f64,
    /// Never-nucleated plus the still-uncrystallized part of growing capsules.
    /// Computed directly, so a small remaining tail is not lost in 1-X.
    pub uncrystallized_fraction: f64,
    /// Fraction of capsules that have nucleated but have not finished growing.
    /// This is a population fraction, not their remaining energy fraction.
    pub nucleated_growing_fraction: f64,
    /// Still-uncrystallized part of those growing capsules, on the class's
    /// energy basis. Zero for instantaneous growth.
    pub nucleated_uncrystallized_fraction: f64,
    pub full_crystallization_energy_j: f64,
    pub released_crystallization_energy_j: f64,
    pub remaining_crystallization_energy_j: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoupledDiagnostics {
    /// Every accepted trial commits two half steps.
    pub accepted_substeps: u64,
    pub attempted_steps: u64,
    pub work_evaluations: u64,
    /// Largest specimen or finite-receiver temperature discrepancy, where present.
    pub maximum_accepted_local_temperature_error_k: f64,
    pub maximum_accepted_local_fraction_error: f64,
    pub maximum_latent_solve_residual_j: f64,
    pub maximum_absolute_energy_residual_j: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CoupledTrace {
    pub label: String,
    pub elapsed_s: Rational,
    pub temperature_k: f64,
    pub classes: Vec<CoupledClassTrace>,
    /// Weighted by declared crystallization-energy shares, not capsule counts.
    pub crystallized_energy_fraction: f64,
    pub uncrystallized_energy_fraction: f64,
    pub released_crystallization_energy_j: f64,
    pub remaining_crystallization_energy_j: f64,
    pub sensible_energy_change_j: f64,
    /// Cumulative heat entering the specimen; cooling is negative.
    pub boundary_heat_j: f64,
    /// C(T-T_initial)-released_crystallization_energy-boundary_heat.
    pub energy_residual_j: f64,
    pub diagnostics: CoupledDiagnostics,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CoupledRecharge {
    population: CoupledPopulation,
    stages: Vec<CoupledBathStage>,
    controls: CoupledControls,
    traces: Vec<CoupledTrace>,
    // Public traces omit cohort ages, hazard depth and compensated sums, so
    // they cannot serve as restart states for the numerical evolution.
    checkpoint: Checkpoint,
}
impl CoupledRecharge {
    pub fn population(&self) -> &CoupledPopulation {
        &self.population
    }
    pub fn stages(&self) -> &[CoupledBathStage] {
        &self.stages
    }
    pub fn controls(&self) -> CoupledControls {
        self.controls
    }
    pub fn traces(&self) -> &[CoupledTrace] {
        &self.traces
    }
    pub fn final_trace(&self) -> &CoupledTrace {
        &self.traces[self.traces.len() - 1]
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    /// Append chronological bath stages to this exact in-memory checkpoint.
    ///
    /// The original population, sensible-energy reference and numerical controls
    /// remain bound. Cohorts, integrated hazard, compensated crystal/growth-clock
    /// sums and the cumulative energy/work ledgers continue without a remelt or
    /// renormalization. Stage and work budgets cover the complete retained history.
    /// Any failed extension leaves this result available for another continuation.
    /// This is a numerical checkpoint, not measured state or scientific admission.
    pub fn continue_recharge(&self, stages: &[CoupledBathStage]) -> Result<Self> {
        validate_stages(&self.population, stages, self.stages.len())?;
        let model = Prepared::new(&self.population)?;
        let (additional_traces, checkpoint) = integrate_stages(
            &model,
            &self.population,
            stages,
            self.controls,
            self.checkpoint.clone(),
        )?;
        let mut full_stages = self.stages.clone();
        full_stages.extend_from_slice(stages);
        let mut traces = self.traces.clone();
        traces.extend(additional_traces);
        Ok(Self {
            population: self.population.clone(),
            stages: full_stages,
            controls: self.controls,
            traces,
            checkpoint,
        })
    }
}
/// The specimen's original ledger, plus the separately evolved receiver.
#[derive(Debug, Clone, PartialEq)]
pub struct FiniteBathTrace {
    pub specimen: CoupledTrace,
    pub bath_temperature_k: f64,
    /// Compensated change relative to the original receiver temperature.
    pub bath_temperature_change_k: f64,
    /// C_b times a compensated temperature change, retained relative to the
    /// original temperature. The displayed absolute temperature rounds separately.
    pub bath_sensible_energy_change_j: f64,
    /// Receiver sensible change plus heat entering the specimen.
    pub bath_energy_residual_j: f64,
    /// Specimen and receiver sensible change minus crystallization heat.
    pub joint_energy_residual_j: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct FiniteBathRecharge {
    population: CoupledPopulation,
    bath: FiniteBath,
    stages: Vec<FiniteBathStage>,
    controls: CoupledControls,
    traces: Vec<FiniteBathTrace>,
    // Retain the receiver's compensated increment and all specimen kinetics;
    // rounded output temperatures and crystal fractions cannot restart a run.
    checkpoint: Checkpoint,
}
impl FiniteBathRecharge {
    pub fn population(&self) -> &CoupledPopulation {
        &self.population
    }
    pub fn bath(&self) -> &FiniteBath {
        &self.bath
    }
    pub fn stages(&self) -> &[FiniteBathStage] {
        &self.stages
    }
    pub fn controls(&self) -> CoupledControls {
        self.controls
    }
    pub fn traces(&self) -> &[FiniteBathTrace] {
        &self.traces
    }
    pub fn final_trace(&self) -> &FiniteBathTrace {
        &self.traces[self.traces.len() - 1]
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    /// Append contact stages while retaining the same specimen and receiver.
    ///
    /// Both energy references, the receiver's compensated temperature change,
    /// nucleation depth, unfinished growth cohorts and growth clocks survive.
    /// Controls, unique stage labels and stage/work allowances apply to the
    /// complete history. A refused extension leaves this checkpoint unchanged.
    pub fn continue_recharge(&self, stages: &[FiniteBathStage]) -> Result<Self> {
        validate_finite_stages(stages, &self.stages)?;
        let model = Prepared::new(&self.population)?;
        let (additional_traces, checkpoint) = integrate_finite_stages(
            &model,
            &self.population,
            &self.bath,
            stages,
            self.controls,
            self.checkpoint.clone(),
        )?;
        let mut full_stages = self.stages.clone();
        full_stages.extend_from_slice(stages);
        let mut traces = self.traces.clone();
        traces.extend(additional_traces);
        Ok(Self {
            population: self.population.clone(),
            bath: self.bath.clone(),
            stages: full_stages,
            controls: self.controls,
            traces,
            checkpoint,
        })
    }
}
struct NumericClass {
    rate_at_reference: f64,
    reference_temperature: f64,
    theta: f64,
    energy: f64,
    weight: f64,
    growth_duration: Option<f64>,
    growth_clock: Option<(f64, f64)>,
}
struct Prepared {
    classes: Vec<NumericClass>,
    capacity: f64,
    initial_temperature: f64,
    temperature_lo: f64,
    temperature_hi: f64,
}
impl NumericClass {
    fn rate(&self, temperature: f64) -> f64 {
        self.rate_at_reference * (-(temperature - self.reference_temperature) / self.theta).exp()
    }
    fn clock_speed(&self, temperature: f64) -> f64 {
        self.growth_clock.map_or(1.0, |(reference, scale)| {
            (-(temperature - reference) / scale).exp()
        })
    }
}
/// A number in the text of a refusal.
fn short(value: f64) -> String {
    if value == 0.0 || (1e-3..1e6).contains(&value.abs()) {
        format!("{value:.4}")
    } else {
        format!("{value:.3e}")
    }
}
impl Prepared {
    fn new(population: &CoupledPopulation) -> Result<Self> {
        let mut classes = Vec::with_capacity(population.classes.len());
        for (index, entry) in population.classes.iter().enumerate() {
            let class = &entry.class;
            let rate = class.hazard().hazard_per_s(class.radius_m().bounds())?;
            if rate.lo() != rate.hi() {
                return Err(numerical(
                    "a coupled reference hazard unexpectedly has non-point support",
                ));
            }
            // With a complete initial remelt and an identically zero hazard no
            // crystal can ever grow, even in a changing bath. Keep the sourced
            // class and its full inventory; omit its inactive numerical kinetics.
            let growth_duration = match class.growth() {
                GrowthLaw::Linear { duration_s, .. } if !rate.lo().is_zero() => {
                    Some(point(duration_s, "linear crystal-growth duration", true)?)
                }
                _ => None,
            };
            classes.push(NumericClass {
                rate_at_reference: number(rate.lo()),
                reference_temperature: number(
                    entry
                        .temperature_hazard
                        .reference_temperature_k
                        .bounds()
                        .lo(),
                ),
                theta: number(entry.temperature_hazard.temperature_scale_k.bounds().lo()),
                energy: number(population.class_crystallization_energy_j(index)?),
                weight: number(class.latent_share()),
                growth_clock: entry
                    .growth_clock
                    .as_ref()
                    .filter(|_| growth_duration.is_some())
                    .map(|clock| {
                        (
                            number(clock.reference_temperature_k.bounds().lo()),
                            number(clock.temperature_scale_k.bounds().lo()),
                        )
                    }),
                growth_duration,
            });
        }
        let body = &population.body;
        Ok(Self {
            classes,
            capacity: number(body.sensible_heat_capacity_j_k.bounds().lo()),
            initial_temperature: number(body.initial_temperature_k.bounds().lo()),
            temperature_lo: number(body.valid_temperature_k.lo()),
            temperature_hi: number(body.valid_temperature_k.hi()),
        })
    }
    fn check_temperature(&self, temperature: f64) -> Result<()> {
        if !temperature.is_finite()
            || temperature < self.temperature_lo
            || temperature > self.temperature_hi
        {
            return Err(domain(
                "a coupled specimen temperature leaves the complete declared sub-melting domain",
                "Supply applicable thermal and hazard cards or a model with remelting/internal temperature states; do not extrapolate a card or reset surviving classes.",
            ));
        }
        Ok(())
    }
    /// Whether the surroundings keep the specimen inside its domain for the rest of a stage, although all the remaining
    /// heat at once (`at_once`) would not. `bath` is the warmest that the surroundings can get.
    ///
    /// Suppose the specimen reached the upper end. No capsule solidifies faster there than now or later: the rates fall
    /// with temperature, and the unfinished part only shrinks. If the surroundings take up at least that much heat, the
    /// temperature cannot rise further. A growing capsule releases its heat over its growth time, whenever it nucleated,
    /// so with finite growth the bound counts every unfinished capsule as growing.
    fn check_held(&self, state: &State, bath: f64, conductance: f64, at_once: f64) -> Result<()> {
        let end = self.temperature_hi;
        let release: f64 = self
            .classes
            .iter()
            .enumerate()
            .filter(|(_, class)| class.rate_at_reference > 0.0)
            .map(|(index, class)| {
                let survival = (-state.depth[index]).exp();
                class.energy
                    * match class.growth_duration {
                        None => survival * class.rate(end),
                        Some(tau) => {
                            (survival + state.growing[index]).min(1.0) * class.clock_speed(end)
                                / tau
                        }
                    }
            })
            .sum();
        // Without contact, a warm bound gives minus zero, and the text below would print the sign.
        let loss = conductance * (end - bath) + 0.0;
        if release <= loss {
            return Ok(());
        }
        let why = if loss < 0.0 {
            format!(
                "the surroundings themselves can get as warm as {} K",
                short(bath)
            )
        } else {
            format!(
                "at the end of the domain the surroundings take up {} W while the capsules can still release up to {} W",
                short(loss),
                short(release)
            )
        };
        Err(domain(
            format!(
                "a coupled specimen temperature leaves the complete declared sub-melting domain, or this cannot be excluded: the domain ends at {} K, the remaining heat released at once gives {} K, and {why}",
                short(end),
                short(at_once)
            ),
            "Check the heat capacity in J/K, the crystallization energy in J and the conductance in W/K. A specimen that really gets this warm needs a model with remelting; do not declare a wider domain than the sources of the cards cover.",
        ))
    }
    fn released(&self, state: &State) -> f64 {
        self.classes
            .iter()
            .enumerate()
            .map(|(index, c)| c.energy * state.crystallized(index))
            .sum()
    }
    fn ledger(&self, state: &State) -> f64 {
        self.capacity * (state.temperature - self.initial_temperature)
            - self.released(state)
            - state.boundary_heat
    }
}
struct PreparedBath {
    capacity: f64,
    initial_temperature: f64,
    temperature_change_lo: f64,
    temperature_change_hi: f64,
    specimen_weight: f64,
    bath_weight: f64,
}
impl PreparedBath {
    fn new(bath: &FiniteBath, population: &CoupledPopulation, model: &Prepared) -> Result<Self> {
        // Match the prescribed-bath contract: even a detached receiver needs a
        // supported initial temperature; a boundary must not silently widen a
        // material's thermal domain.
        contains(
            population.body.valid_temperature_k,
            bath.initial_temperature_k.bounds(),
            "finite bath initial temperature in the specimen's thermal domain",
        )?;
        let capacity = number(bath.sensible_heat_capacity_j_k.bounds().lo());
        // Ratios avoid overflow of C_s + C_b. Neither capacity is discarded.
        let (specimen_weight, bath_weight) = if model.capacity <= capacity {
            let ratio = model.capacity / capacity;
            (ratio / (1.0 + ratio), 1.0 / (1.0 + ratio))
        } else {
            let ratio = capacity / model.capacity;
            (1.0 / (1.0 + ratio), ratio / (1.0 + ratio))
        };
        Ok(Self {
            capacity,
            initial_temperature: number(bath.initial_temperature_k.bounds().lo()),
            // Subtract exactly before conversion: a supported receiver change
            // can be much smaller than one ulp of its absolute kelvin value.
            temperature_change_lo: number(
                bath.valid_temperature_k
                    .lo()
                    .checked_sub(bath.initial_temperature_k.bounds().lo())?,
            ),
            temperature_change_hi: number(
                bath.valid_temperature_k
                    .hi()
                    .checked_sub(bath.initial_temperature_k.bounds().lo())?,
            ),
            specimen_weight,
            bath_weight,
        })
    }
    fn temperature(&self, state: &State) -> f64 {
        self.initial_temperature + state.bath_temperature_change.value()
    }
    fn sensible_change(&self, state: &State) -> f64 {
        self.capacity * state.bath_temperature_change.value()
    }
    fn ledger(&self, state: &State) -> f64 {
        self.sensible_change(state) + state.boundary_heat
    }
    fn joint_ledger(&self, model: &Prepared, state: &State) -> f64 {
        model.capacity * (state.temperature - model.initial_temperature)
            + self.sensible_change(state)
            - model.released(state)
    }
    fn check_temperature_change(&self, change: f64) -> Result<()> {
        if !change.is_finite()
            || change < self.temperature_change_lo
            || change > self.temperature_change_hi
        {
            return Err(domain(
                "the finite receiver temperature leaves its declared constant-capacity domain",
                "Supply a receiver capacity and mixing premise covering the complete thermal history; do not hold a finite receiver at its initial temperature or silently replace it.",
            ));
        }
        Ok(())
    }
}
/// Signed compensated temperature increments retain the finite receiver's
/// sensible-energy change when it is small beside its absolute kelvin value.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct TemperatureChange {
    sum: f64,
    correction: f64,
}
impl TemperatureChange {
    fn add(&mut self, increment: f64) {
        let next = self.sum + increment;
        self.correction += if self.sum.abs() >= increment.abs() {
            (self.sum - next) + increment
        } else {
            (increment - next) + self.sum
        };
        self.sum = next;
    }
    fn value(&self) -> f64 {
        self.sum + self.correction
    }
}
#[derive(Debug, Clone, PartialEq)]
struct State {
    temperature: f64,
    bath_temperature_change: TemperatureChange,
    /// Integrated hazard; exp(-depth) and -expm1(-depth) retain small tails and
    /// small crystallized fractions without repeatedly subtracting them from one.
    depth: Vec<f64>,
    crystals: Vec<PositiveSum>,
    /// Only cohorts that retain unfinished growth are kept. Their ages are
    /// relative to the current state, avoiding subtraction of large absolute
    /// times to recover a short growth duration.
    cohorts: Vec<Vec<Cohort>>,
    growing: Vec<f64>,
    pending: Vec<f64>,
    boundary_heat: f64,
}
/// Only the solver constructs a restart state. Rounded trace fields cannot
/// substitute for birth intervals, hazard depth or compensated accumulators.
#[derive(Debug, Clone, PartialEq)]
struct Checkpoint {
    state: State,
    growth_times: Vec<PositiveSum>,
    elapsed: Rational,
    diagnostics: CoupledDiagnostics,
}
impl Checkpoint {
    fn initial(model: &Prepared) -> Self {
        let count = model.classes.len();
        Self {
            state: State {
                temperature: model.initial_temperature,
                bath_temperature_change: TemperatureChange::default(),
                depth: vec![0.0; count],
                crystals: vec![PositiveSum::default(); count],
                cohorts: vec![Vec::new(); count],
                growing: vec![0.0; count],
                pending: vec![0.0; count],
                boundary_heat: 0.0,
            },
            growth_times: vec![PositiveSum::default(); count],
            elapsed: Rational::ZERO,
            diagnostics: CoupledDiagnostics::default(),
        }
    }
}
impl State {
    fn crystallized(&self, index: usize) -> f64 {
        // Only binary64 overshoot is intersected; evaluations check the full
        // fraction balance before a state can reach this accessor.
        self.crystals[index].value().min(1.0)
    }
    fn uncrystallized(&self, index: usize) -> f64 {
        ((-self.depth[index]).exp() + self.pending[index]).min(1.0)
    }
}
/// Compensated positive accumulation retains small newly crystallized amounts
/// when a much larger part of the class has already crystallized.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct PositiveSum {
    sum: f64,
    correction: f64,
}
impl PositiveSum {
    fn from(value: f64) -> Self {
        Self {
            sum: value,
            correction: 0.0,
        }
    }
    fn add(&mut self, value: f64) {
        let next = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - next) + value
        } else {
            (value - next) + self.sum
        };
        self.sum = next;
    }
    fn value(self) -> f64 {
        self.sum + self.correction
    }
}
/// First-nucleation density exp(-depth_at_start)*rate*exp(-rate*u),
/// u in [0, duration], measured in seconds at the reference growth speed.
/// Rate is hazard per reference-growth second. The last birth's clock age is
/// age_at_end. Keeping this coordinate preserves progress as specimen T varies.
/// Trimming a matured prefix retains its exact conditional survival depth.
#[derive(Debug, Clone, PartialEq)]
struct Cohort {
    duration: f64,
    age_at_end: f64,
    depth_at_start: f64,
    rate: f64,
}
#[derive(Default)]
struct GrowthCarry {
    released: f64,
    pending: f64,
    growing: f64,
    cohorts: Vec<Cohort>,
}

/// phi(z)-exp(-z) = integral_0^1 u*z*exp(-z*u) du. The series keeps
/// the first birth-time moment positive and accurate for tiny nucleation.
fn birth_moment(z: f64) -> f64 {
    if z < 1e-3 {
        z * (0.5
            + z * (-1.0 / 3.0
                + z * (1.0 / 8.0
                    + z * (-1.0 / 30.0 + z * (1.0 / 144.0 + z * (-1.0 / 840.0 + z / 5760.0))))))
    } else {
        phi_and_loss(z).0 - (-z).exp()
    }
}
fn births(depth: f64, rate: f64, duration: f64) -> f64 {
    (-depth).exp() * fraction(rate * duration)
}
/// Birth mass, first birth-time moment/tau, and reversed moment/tau. Every
/// expression is nonnegative; no near-unit crystallized fractions are subtracted.
fn birth_integrals(depth: f64, rate: f64, duration: f64, tau: f64) -> (f64, f64, f64) {
    let survival = (-depth).exp();
    let z = rate * duration;
    let scale = survival * (duration / tau);
    (
        survival * fraction(z),
        scale * birth_moment(z),
        scale * phi_and_loss(z).1,
    )
}
fn carry_growth(cohorts: &[Cohort], dt: f64, tau: f64, work: &mut Work) -> Result<GrowthCarry> {
    work.spend(cohorts.len() as u64)?;
    let mut released = PositiveSum::default();
    let mut pending = PositiveSum::default();
    let mut growing = PositiveSum::default();
    let mut retained = Vec::with_capacity(cohorts.len());
    for cohort in cohorts {
        let new_age = cohort.age_at_end + dt;
        let retained_duration = (tau - new_age).max(0.0).min(cohort.duration);
        let matured_duration = cohort.duration - retained_duration;
        // The oldest births finish during this step. They release exactly the
        // amount that was still uncrystallized at the preceding state.
        if matured_duration > 0.0 {
            let (mass, first_moment, _) =
                birth_integrals(cohort.depth_at_start, cohort.rate, matured_duration, tau);
            let old_remaining_at_start =
                (1.0 - (cohort.age_at_end + cohort.duration) / tau).max(0.0);
            released.add(old_remaining_at_start * mass + first_moment);
        }
        if retained_duration > 0.0 {
            let next_depth = cohort.depth_at_start + cohort.rate * matured_duration;
            let (mass, first_moment, _) =
                birth_integrals(next_depth, cohort.rate, retained_duration, tau);
            released.add((dt / tau) * mass);
            let remaining_at_start = (1.0 - (new_age + retained_duration) / tau).max(0.0);
            pending.add(remaining_at_start * mass + first_moment);
            growing.add(mass);
            if mass > 0.0 {
                retained.push(Cohort {
                    duration: retained_duration,
                    age_at_end: new_age,
                    depth_at_start: next_depth,
                    rate: cohort.rate,
                });
            }
        }
    }
    Ok(GrowthCarry {
        released: released.value(),
        pending: pending.value(),
        growing: growing.value(),
        cohorts: retained,
    })
}
/// Births in a frozen midpoint trial, expressed in its linear growth clock.
fn new_growth(depth: f64, rate: f64, dt: f64, tau: f64) -> GrowthCarry {
    let recent = dt.min(tau);
    let matured = dt - recent;
    let recent_depth = depth + rate * matured;
    let (mass, first_moment, reversed_moment) = birth_integrals(recent_depth, rate, recent, tau);
    let pending = (1.0 - recent / tau) * mass + first_moment;
    GrowthCarry {
        released: births(depth, rate, matured) + reversed_moment,
        pending,
        growing: mass,
        cohorts: if mass > 0.0 {
            vec![Cohort {
                duration: recent,
                age_at_end: 0.0,
                depth_at_start: recent_depth,
                rate,
            }]
        } else {
            Vec::new()
        },
    }
}
fn fraction(depth: f64) -> f64 {
    -(-depth).exp_m1()
}
struct Work {
    used: u64,
    maximum: u64,
}
impl Work {
    fn spend(&mut self, amount: u64) -> Result<()> {
        if amount > self.maximum - self.used {
            return Err(domain(
                "coupled population integration exhausted its declared work allowance",
                "Increase the bounded work allowance or use less demanding valid numerical controls; an unfinished trajectory is not a successful prediction.",
            ));
        }
        self.used += amount;
        Ok(())
    }
}
/// Stable phi(z)=(1-exp(-z))/z and 1-phi(z), including exactly z=0.
/// A series prevents cancellation in weak bath heat transfer.
fn phi_and_loss(z: f64) -> (f64, f64) {
    if z < 1e-4 {
        let loss = z * (0.5 + z * (-1.0 / 6.0 + z * (1.0 / 24.0 + z * (-1.0 / 120.0 + z / 720.0))));
        (1.0 - loss, loss)
    } else {
        let phi = -(-z).exp_m1() / z;
        (phi, 1.0 - phi)
    }
}
fn heat_state(old: f64, bath: f64, capacity: f64, z: f64, latent: f64) -> f64 {
    old + (bath - old) * -(-z).exp_m1() + latent / capacity * phi_and_loss(z).0
}
/// Exact two-capacity thermal response to a constant mean latent power.
/// The difference relaxes at G(1/C_s + 1/C_b); the weighted mean gains
/// latent/(C_s + C_b). Receiver increments and the integrated interface flux
/// are evaluated independently rather than deriving one from the other.
#[allow(clippy::too_many_arguments)]
fn finite_heat_state(
    old: f64,
    bath_temperature: f64,
    capacity: f64,
    bath: &PreparedBath,
    conductance: f64,
    dt: f64,
    z: f64,
    latent: f64,
) -> (f64, f64, f64) {
    if conductance == 0.0 {
        return (old + latent / capacity, 0.0, 0.0);
    }
    let (phi, loss) = phi_and_loss(z);
    let decay_loss = -(-z).exp_m1();
    let latent_rise = latent / capacity;
    let temperature = old
        + (bath_temperature - old) * bath.bath_weight * decay_loss
        + latent_rise * (bath.specimen_weight + bath.bath_weight * phi);
    let bath_change = (old - bath_temperature) * bath.specimen_weight * decay_loss
        + latent_rise * bath.specimen_weight * loss;
    let boundary_heat =
        -conductance * dt * (old - bath_temperature) * phi - latent * bath.bath_weight * loss;
    (temperature, bath_change, boundary_heat)
}
struct Step {
    state: State,
    /// The actual frozen rates, retained independently of rounded hazard-depth
    /// increments so the new birth-time history can participate in error control.
    rates: Vec<f64>,
    clock_speeds: Vec<f64>,
    latent_solve_residual: f64,
    energy_residual: f64,
}
struct PopulationUpdate {
    depth: Vec<f64>,
    rates: Vec<f64>,
    clock_speeds: Vec<f64>,
    crystals: Vec<PositiveSum>,
    pending: Vec<f64>,
    growing: Vec<f64>,
    newborn: Vec<Vec<Cohort>>,
}
/// One implicit step. `None`: it would end outside the specimen's domain, although the model stays inside. Take a shorter one.
#[allow(clippy::too_many_arguments)]
fn step(
    model: &Prepared,
    old: &State,
    dt: f64,
    bath: f64,
    conductance: f64,
    finite_bath: Option<&PreparedBath>,
    controls: CoupledControls,
    work: &mut Work,
) -> Result<Option<Step>> {
    work.spend(1)?;
    let bath = finite_bath.map_or(bath, |receiver| receiver.temperature(old));
    let z = finite_bath.map_or_else(
        || conductance * dt / model.capacity,
        |receiver| (conductance / model.capacity + conductance / receiver.capacity) * dt,
    );
    if !z.is_finite() || dt <= 0.0 {
        return Err(numerical(
            "the thermal time scale or time step is not finitely representable",
        ));
    }
    let remaining: f64 = model
        .classes
        .iter()
        .enumerate()
        .filter(|(_, class)| class.rate_at_reference > 0.0)
        .map(|(index, c)| c.energy * old.uncrystallized(index))
        .sum();
    // Fixed-duration growth of existing nuclei is independent of trial temperature.
    // Compute it once before the scalar thermal root, and retain all unfinished
    // cohorts. Current births are integrated anew at each trial temperature.
    let carry = model
        .classes
        .iter()
        .enumerate()
        .map(|(index, class)| match class.growth_duration {
            Some(tau) if class.growth_clock.is_none() => {
                carry_growth(&old.cohorts[index], dt, tau, work)
            }
            _ => Ok(GrowthCarry::default()),
        })
        .collect::<Result<Vec<_>>>()?;
    // The whole remaining release at once is the simplest bound, and it covers
    // every bisection query. If it is too warm, the heat loss must hold the
    // specimen inside the domain, and the queries are limited to the domain.
    model.check_temperature(old.temperature.min(bath))?;
    let at_once = old.temperature.max(bath) + remaining / model.capacity;
    let covered = model.check_temperature(at_once).is_ok();
    if !covered {
        model.check_temperature(old.temperature.max(bath))?;
        let warmest = finite_bath.map_or(bath, |receiver| {
            let mean_rise = old.temperature - bath + remaining / model.capacity;
            bath + (receiver.specimen_weight * mean_rise).max(0.0)
        });
        model.check_held(old, warmest, conductance, at_once)?;
    }
    if let Some(receiver) = finite_bath {
        let bath_change = old.bath_temperature_change.value();
        receiver.check_temperature_change(bath_change)?;
        if conductance > 0.0 {
            // A receiver extremum occurs at equal temperatures. The joint mean
            // only increases as latent energy is released, bounding the entire
            // receiver path without relying on numerical endpoint samples.
            // Keep the envelope in the same relative coordinates as the
            // receiver's compensated state and exact domain offsets.
            let mean_change = bath_change + receiver.specimen_weight * (old.temperature - bath);
            let upper_change =
                mean_change + receiver.specimen_weight * (remaining / model.capacity);
            receiver.check_temperature_change(bath_change.min(mean_change))?;
            receiver.check_temperature_change(bath_change.max(upper_change))?;
        }
    }
    let midpoint_at = |latent: f64| match finite_bath {
        Some(receiver) => {
            finite_heat_state(
                old.temperature,
                bath,
                model.capacity,
                receiver,
                conductance,
                dt * 0.5,
                z * 0.5,
                latent * 0.5,
            )
            .0
        }
        None => heat_state(old.temperature, bath, model.capacity, z * 0.5, latent * 0.5),
    };
    let mut evaluate = |latent: f64| -> Result<(f64, PopulationUpdate)> {
        work.spend(model.classes.len() as u64)?;
        let midpoint = midpoint_at(latent);
        model.check_temperature(midpoint)?;
        let mut released = 0.0;
        let mut update = PopulationUpdate {
            depth: Vec::with_capacity(model.classes.len()),
            rates: Vec::with_capacity(model.classes.len()),
            clock_speeds: Vec::with_capacity(model.classes.len()),
            crystals: Vec::with_capacity(model.classes.len()),
            pending: Vec::with_capacity(model.classes.len()),
            growing: Vec::with_capacity(model.classes.len()),
            newborn: Vec::with_capacity(model.classes.len()),
        };
        for (index, (class, previous)) in model.classes.iter().zip(&old.depth).enumerate() {
            let rate = if class.rate_at_reference == 0.0 {
                0.0
            } else {
                class.rate(midpoint)
            };
            if !rate.is_finite() || rate < 0.0 {
                return Err(numerical(
                    "the declared exponential hazard overflows at the specimen temperature",
                ));
            }
            // Infinite integrated hazard has the zero-survival numerical limit;
            // the supplied/evaluated material rate itself must remain finite.
            let next = previous + rate * dt;
            if next.is_nan() || next < *previous {
                return Err(numerical(
                    "a coupled integrated hazard left its physical range",
                ));
            }
            let speed = class.clock_speed(midpoint);
            let (increment, crystals, pending, growing, newborn) = if let Some(tau) =
                class.growth_duration
            {
                // At a frozen T, d(clock)/dt = speed. Transform both time and
                // birth density to keep the probability of nucleation intact.
                let clock_dt = dt * speed;
                let clock_rate = rate / speed;
                if !clock_dt.is_finite()
                    || clock_dt <= 0.0
                    || !clock_rate.is_finite()
                    || (clock_rate == 0.0 && rate > 0.0)
                {
                    return Err(numerical(
                        "the growth clock or transformed birth density is outside numerical resolution",
                    ));
                }
                let dynamic = if class.growth_clock.is_some() {
                    Some(carry_growth(&old.cohorts[index], clock_dt, tau, work)?)
                } else {
                    None
                };
                let prior = dynamic.as_ref().unwrap_or(&carry[index]);
                let mut birth = new_growth(*previous, clock_rate, clock_dt, tau);
                let increment = prior.released + birth.released;
                let mut crystals = old.crystals[index];
                crystals.add(increment);
                let pending = prior.pending + birth.pending;
                let growing = prior.growing + birth.growing;
                // Once the crystal fraction is appreciable relative to
                // all nuclei, N-pending is well conditioned and prevents
                // accumulated cohort roundoff from exceeding unit mass.
                // Earlier, positive increments retain tiny growing X.
                if crystals.value() >= 0.25 * fraction(next) {
                    crystals = PositiveSum::from(fraction(next) - pending);
                }
                let balance = crystals.value() + (-next).exp() + pending;
                if !balance.is_finite()
                    || crystals.value() < 0.0
                    || crystals.value() > 1.0
                    || pending < 0.0
                    || growing < pending
                    || growing > 1.0 + 64.0 * f64::EPSILON
                    || (balance - 1.0).abs() > controls.fraction_tolerance
                {
                    return Err(numerical(
                        "finite-growth survival, crystal and pending-cohort fractions failed their numerical balance",
                    ));
                }
                let retained = if let Some(prior) = dynamic {
                    let mut retained = prior.cohorts;
                    retained.append(&mut birth.cohorts);
                    retained
                } else {
                    birth.cohorts
                };
                (increment, crystals, pending, growing, retained)
            } else {
                // This original instantaneous formula preserves tiny
                // releases and the scalar root's complete-tail bracket.
                (
                    (-previous).exp() * -(-rate * dt).exp_m1(),
                    PositiveSum::from(fraction(next)),
                    0.0,
                    0.0,
                    Vec::new(),
                )
            };
            released += class.energy * increment;
            update.depth.push(next);
            update.rates.push(rate);
            update.clock_speeds.push(speed);
            update.crystals.push(crystals);
            update.pending.push(pending);
            update.growing.push(growing);
            update.newborn.push(newborn);
        }
        Ok((released, update))
    };
    let (at_zero, zero_update) = evaluate(0.0)?;
    let (latent, update, solve_residual) = if at_zero == 0.0 {
        (0.0, zero_update, 0.0)
    } else {
        // F(L)=L-sum(Q*dX(L)) is strictly increasing: theta>0 makes every
        // hazard decrease with midpoint T and T_mid increases with L. Growth
        // of previous cohorts also slows or stays fixed; earlier births release no less
        // heat than later ones. The complete remaining inventory brackets it.
        let minimum_theta = model
            .classes
            .iter()
            .filter(|class| class.rate_at_reference > 0.0)
            .map(|class| {
                class
                    .growth_clock
                    .map_or(class.theta, |(_, scale)| class.theta.min(scale))
            })
            .fold(f64::INFINITY, f64::min);
        // |dS/dT| <= 1/(e*theta) over a step, so this also keeps the
        // inner-solve error below every class's local fraction tolerance.
        // Long after the last capsule has frozen, a tolerance relative to `remaining` is smaller than any number with full
        // digits. No solution can meet it, so it stops at the smallest such number, 2.2e-308 J.
        let relative = (remaining * 1e-12).max(f64::MIN_POSITIVE);
        let tolerance = (controls.energy_tolerance_j * 0.01)
            .min(relative)
            .min(model.capacity * controls.temperature_tolerance_k * 0.05)
            .min(model.capacity * minimum_theta * controls.fraction_tolerance * 0.05);
        let mut lo = 0.0;
        let mut hi = remaining;
        if !covered {
            // The midpoint temperature is linear in the release, so this is the
            // largest one that keeps the laws inside the domain. The margin of
            // 1e-9 is for rounding.
            let (none, all) = (midpoint_at(0.0), midpoint_at(remaining));
            if all > model.temperature_hi {
                hi *= (model.temperature_hi - none) / (all - none) * (1.0 - 1e-9);
                if hi < evaluate(hi)?.0 {
                    return Ok(None);
                }
            }
        }
        let mut answer = None;
        for _ in 0..MAX_SCALAR_ITERATIONS {
            let trial = lo + (hi - lo) * 0.5;
            let (actual, update) = evaluate(trial)?;
            let residual = trial - actual;
            if residual.abs() <= tolerance {
                answer = Some((actual, update, residual.abs()));
                break;
            }
            if trial == lo || trial == hi {
                return Err(numerical(
                    "the implicit latent-release solve cannot meet the declared local tolerances at floating-point resolution",
                ));
            }
            if residual > 0.0 {
                hi = trial;
            } else {
                lo = trial;
            }
        }
        answer.ok_or_else(|| numerical("the implicit latent-release solve did not converge"))?
    };
    let (temperature, bath_change, boundary_heat) = match finite_bath {
        Some(receiver) => finite_heat_state(
            old.temperature,
            bath,
            model.capacity,
            receiver,
            conductance,
            dt,
            z,
            latent,
        ),
        None => {
            let temperature = heat_state(old.temperature, bath, model.capacity, z, latent);
            // Independently integrate the bath flux for the same constant mean
            // latent power; never define it as C*delta_T-latent.
            let (phi, phi_loss) = phi_and_loss(z);
            let heat = -conductance * dt * (old.temperature - bath) * phi - latent * phi_loss;
            (temperature, 0.0, heat)
        }
    };
    if !covered && temperature > model.temperature_hi {
        return Ok(None);
    }
    model.check_temperature(temperature)?;
    let energy_residual = model.capacity * (temperature - old.temperature) - latent - boundary_heat;
    let mut bath_temperature_change = old.bath_temperature_change;
    bath_temperature_change.add(bath_change);
    let mut cohorts = Vec::with_capacity(model.classes.len());
    let mut retained_count = 0usize;
    for (prior, mut births) in carry.into_iter().zip(update.newborn) {
        let mut retained = prior.cohorts;
        retained.append(&mut births);
        retained_count += retained.len();
        if retained_count > MAX_COUPLED_COHORTS {
            return Err(domain(
                "coupled linear growth exceeds its retained-cohort storage allowance",
                "Use a bounded supported history and numerical resolution; unfinished growth cohorts cannot be discarded or replaced by instantaneous crystallization.",
            ));
        }
        cohorts.push(retained);
    }
    let state = State {
        temperature,
        bath_temperature_change,
        depth: update.depth,
        crystals: update.crystals,
        pending: update.pending,
        growing: update.growing,
        cohorts,
        boundary_heat: old.boundary_heat + boundary_heat,
    };
    let cumulative = model.ledger(&state);
    let mut receiver_residual = 0.0_f64;
    if let Some(receiver) = finite_bath {
        receiver.check_temperature_change(state.bath_temperature_change.value())?;
        for residual in [
            receiver.capacity * bath_change + boundary_heat,
            receiver.ledger(&state),
            receiver.joint_ledger(model, &state),
        ] {
            if !residual.is_finite() || residual.abs() > controls.energy_tolerance_j {
                return Err(numerical(
                    "the finite receiver or joint specimen/receiver energy ledger exceeds its declared tolerance",
                ));
            }
            receiver_residual = receiver_residual.max(residual.abs());
        }
    }
    if !boundary_heat.is_finite()
        || !energy_residual.is_finite()
        || !cumulative.is_finite()
        || energy_residual.abs() > controls.energy_tolerance_j
        || cumulative.abs() > controls.energy_tolerance_j
    {
        return Err(numerical(
            "the coupled sensible/latent/boundary energy ledger exceeds its declared tolerance",
        ));
    }
    Ok(Some(Step {
        state,
        rates: update.rates,
        clock_speeds: update.clock_speeds,
        latent_solve_residual: solve_residual,
        energy_residual: energy_residual
            .abs()
            .max(cumulative.abs())
            .max(receiver_residual),
    }))
}
/// Half of a step that was too long.
fn halved(dt: f64, controls: CoupledControls) -> Result<f64> {
    let shorter = dt * 0.5;
    if shorter < controls.minimum_step_s {
        return Err(domain(
            "coupled integration cannot meet its local numerical error tolerances above the minimum step",
            "Reduce the declared minimum step or use suitable numerical tolerances and bounded work; the current trajectory is not returned as successful.",
        ));
    }
    Ok(shorter)
}
/// Supremum discrepancy between two frozen-rate survival histories on a local
/// interval. Their difference has at most one interior stationary point. Both
/// exp and expm1 forms preserve late surviving tails and tiny newly born mass.
fn survival_history_error(
    depth_a: f64,
    rate_a: f64,
    depth_b: f64,
    rate_b: f64,
    duration: f64,
) -> f64 {
    let difference = |time: f64| {
        let a = depth_a + rate_a * time;
        let b = depth_b + rate_b * time;
        ((-a).exp() - (-b).exp())
            .abs()
            .max((fraction(a) - fraction(b)).abs())
    };
    let mut error = difference(0.0).max(difference(duration));
    if rate_a > 0.0 && rate_b > 0.0 && rate_a != rate_b {
        let stationary = (rate_a.ln() - rate_b.ln() - depth_a + depth_b) / (rate_a - rate_b);
        if stationary.is_finite() && stationary > 0.0 && stationary < duration {
            error = error.max(difference(stationary));
        }
    }
    error
}
/// Check only the new survival history that can still drive growth after this
/// step. Earlier, fully mature births have no remaining cohort memory. The two
/// half steps and full step have common interval boundaries at h/2.
fn retained_history_error(
    old_depth: f64,
    full: &Step,
    half: &Step,
    fine: &Step,
    index: usize,
    dt: f64,
    tau: f64,
) -> f64 {
    let recent_start = (dt - tau).max(0.0);
    let middle = dt * 0.5;
    let full_rate = full.rates[index];
    let mut error = 0.0_f64;
    if recent_start < middle {
        error = survival_history_error(
            old_depth + full_rate * recent_start,
            full_rate,
            old_depth + half.rates[index] * recent_start,
            half.rates[index],
            middle - recent_start,
        );
    }
    let start = recent_start.max(middle);
    error.max(survival_history_error(
        old_depth + full_rate * start,
        full_rate,
        half.state.depth[index] + fine.rates[index] * (start - middle),
        fine.rates[index],
        dt - start,
    ))
}
/// Integrate chronological bath stages without resets or inventory changes.
/// Every accepted trial commits two half steps. Instantaneous-only populations
/// use a smooth second-order local estimate divided by three. Finite growth uses
/// unscaled full/half discrepancies, including retained survival history: a
/// maturation front need not have a smooth second-order local error expansion.
/// These are local numerical estimates, never a rigorous global error bound.
pub fn coupled_recharge(
    population: &CoupledPopulation,
    stages: &[CoupledBathStage],
    controls: CoupledControls,
) -> Result<CoupledRecharge> {
    controls.validate()?;
    validate_stages(population, stages, 0)?;
    let model = Prepared::new(population)?;
    let (traces, checkpoint) = integrate_stages(
        &model,
        population,
        stages,
        controls,
        Checkpoint::initial(&model),
    )?;
    Ok(CoupledRecharge {
        population: population.clone(),
        stages: stages.to_vec(),
        controls,
        traces,
        checkpoint,
    })
}

fn validate_stages(
    population: &CoupledPopulation,
    stages: &[CoupledBathStage],
    previous_count: usize,
) -> Result<()> {
    if stages.is_empty() || stages.len() > MAX_COUPLED_STAGES.saturating_sub(previous_count) {
        return Err(domain(
            format!(
                "a coupled recharge requires a nonempty extension and at most {MAX_COUPLED_STAGES} chronological stages in total"
            ),
            "Supply a bounded complete bath history; continuing a checkpoint does not reset its stage allowance.",
        ));
    }
    for stage in stages {
        // Exact support check before conversion, even for an adiabatic bath.
        contains(
            population.body.valid_temperature_k,
            stage.bath_temperature_k.bounds(),
            "bath temperature",
        )?;
    }
    Ok(())
}

/// Recharge against one isolated finite-capacity receiver retained through all
/// contact stages. Both temperatures participate in step-doubling acceptance.
/// The specimen, receiver and joint energy ledgers share the declared tolerance
/// and all stages share one work/cohort allowance. No cooling bath is reset at
/// a stage boundary, and no partial history is returned on a later refusal.
pub fn coupled_recharge_finite_bath(
    population: &CoupledPopulation,
    bath: &FiniteBath,
    stages: &[FiniteBathStage],
    controls: CoupledControls,
) -> Result<FiniteBathRecharge> {
    controls.validate()?;
    validate_finite_stages(stages, &[])?;
    let model = Prepared::new(population)?;
    let (traces, checkpoint) = integrate_finite_stages(
        &model,
        population,
        bath,
        stages,
        controls,
        Checkpoint::initial(&model),
    )?;
    Ok(FiniteBathRecharge {
        population: population.clone(),
        bath: bath.clone(),
        stages: stages.to_vec(),
        controls,
        traces,
        checkpoint,
    })
}

fn validate_finite_stages(stages: &[FiniteBathStage], previous: &[FiniteBathStage]) -> Result<()> {
    if stages.is_empty() || stages.len() > MAX_COUPLED_STAGES.saturating_sub(previous.len()) {
        return Err(domain(
            format!(
                "a finite-bath recharge requires a nonempty extension and at most {MAX_COUPLED_STAGES} chronological stages in total"
            ),
            "Supply a bounded complete contact history; continuing a checkpoint does not reset its stage allowance.",
        ));
    }
    for (index, stage) in stages.iter().enumerate() {
        if previous
            .iter()
            .chain(stages[..index].iter())
            .any(|prior| prior.label == stage.label)
        {
            return Err(domain(
                "finite bath stage labels must be unique",
                "Give each chronological contact interval its own label; the receiver is retained regardless of the label.",
            ));
        }
    }
    Ok(())
}

fn integrate_finite_stages(
    model: &Prepared,
    population: &CoupledPopulation,
    bath: &FiniteBath,
    stages: &[FiniteBathStage],
    controls: CoupledControls,
    checkpoint: Checkpoint,
) -> Result<(Vec<FiniteBathTrace>, Checkpoint)> {
    let schedule = stages
        .iter()
        .map(|stage| IntegrationStage {
            label: &stage.label,
            duration_s: &stage.duration_s,
            bath_temperature_k: None,
            conductance_w_k: &stage.conductance_w_k,
        })
        .collect::<Vec<_>>();
    let integrated = integrate(
        model,
        population,
        &schedule,
        Some(bath),
        controls,
        checkpoint,
    )?;
    if integrated.traces.len() != integrated.bath_traces.len() {
        return Err(numerical("the finite receiver history is incomplete"));
    }
    let traces = integrated
        .traces
        .into_iter()
        .zip(integrated.bath_traces)
        .map(|(specimen, bath)| FiniteBathTrace {
            specimen,
            bath_temperature_k: bath.temperature_k,
            bath_temperature_change_k: bath.temperature_change_k,
            bath_sensible_energy_change_j: bath.sensible_change_j,
            bath_energy_residual_j: bath.energy_residual_j,
            joint_energy_residual_j: bath.joint_energy_residual_j,
        })
        .collect();
    Ok((traces, integrated.checkpoint))
}
struct IntegrationStage<'a> {
    label: &'a str,
    duration_s: &'a QuantityInput,
    bath_temperature_k: Option<&'a QuantityInput>,
    conductance_w_k: &'a QuantityInput,
}
struct BathTrace {
    temperature_k: f64,
    temperature_change_k: f64,
    sensible_change_j: f64,
    energy_residual_j: f64,
    joint_energy_residual_j: f64,
}
struct Integrated {
    traces: Vec<CoupledTrace>,
    bath_traces: Vec<BathTrace>,
    checkpoint: Checkpoint,
}
fn integrate_stages(
    model: &Prepared,
    population: &CoupledPopulation,
    stages: &[CoupledBathStage],
    controls: CoupledControls,
    checkpoint: Checkpoint,
) -> Result<(Vec<CoupledTrace>, Checkpoint)> {
    let schedule = stages
        .iter()
        .map(|stage| IntegrationStage {
            label: &stage.label,
            duration_s: &stage.duration_s,
            bath_temperature_k: Some(&stage.bath_temperature_k),
            conductance_w_k: &stage.conductance_w_k,
        })
        .collect::<Vec<_>>();
    let integrated = integrate(model, population, &schedule, None, controls, checkpoint)?;
    Ok((integrated.traces, integrated.checkpoint))
}
fn integrate(
    model: &Prepared,
    population: &CoupledPopulation,
    stages: &[IntegrationStage<'_>],
    finite_bath: Option<&FiniteBath>,
    controls: CoupledControls,
    checkpoint: Checkpoint,
) -> Result<Integrated> {
    let receiver = finite_bath
        .map(|bath| PreparedBath::new(bath, population, model))
        .transpose()?;
    let finite_growth = model
        .classes
        .iter()
        .any(|class| class.growth_duration.is_some());
    let Checkpoint {
        mut state,
        mut growth_times,
        mut elapsed,
        mut diagnostics,
    } = checkpoint;
    let mut work = Work {
        used: diagnostics.work_evaluations,
        maximum: controls.maximum_work,
    };
    // Accumulate clock exposure only on accepted half steps. Rejected trials
    // and bisection evaluations must never advance the reported history. The
    // compensation terms remain intact across a successful continuation.
    let mut traces = Vec::with_capacity(stages.len());
    let mut bath_traces = Vec::with_capacity(if receiver.is_some() { stages.len() } else { 0 });
    for stage in stages {
        let bath = if let Some(temperature) = stage.bath_temperature_k {
            // Exact support check before conversion, even for an adiabatic bath.
            contains(
                population.body.valid_temperature_k,
                temperature.bounds(),
                "bath temperature",
            )?;
            number(temperature.bounds().lo())
        } else {
            receiver
                .as_ref()
                .ok_or_else(|| numerical("a finite stage has no retained receiver"))?
                .initial_temperature
        };
        let duration = number(stage.duration_s.bounds().lo());
        let conductance = number(stage.conductance_w_k.bounds().lo());
        let mut local_time = 0.0;
        let mut next_dt = controls.maximum_step_s.min(duration);
        while local_time < duration {
            let dt = next_dt.min(duration - local_time);
            if !dt.is_finite() || dt <= 0.0 || local_time + dt == local_time || dt * 0.5 == 0.0 {
                return Err(numerical(
                    "the coupled stage cannot advance at finite time resolution",
                ));
            }
            diagnostics.attempted_steps += 1;
            let Some(full) = step(
                model,
                &state,
                dt,
                bath,
                conductance,
                receiver.as_ref(),
                controls,
                &mut work,
            )?
            else {
                next_dt = halved(dt, controls)?;
                continue;
            };
            let Some(half) = step(
                model,
                &state,
                dt * 0.5,
                bath,
                conductance,
                receiver.as_ref(),
                controls,
                &mut work,
            )?
            else {
                next_dt = halved(dt, controls)?;
                continue;
            };
            let Some(fine) = step(
                model,
                &half.state,
                dt * 0.5,
                bath,
                conductance,
                receiver.as_ref(),
                controls,
                &mut work,
            )?
            else {
                next_dt = halved(dt, controls)?;
                continue;
            };
            let divisor = if finite_growth { 1.0 } else { 3.0 };
            let temperature_error = (fine.state.temperature - full.state.temperature).abs().max(
                if receiver.is_some() {
                    (fine.state.bath_temperature_change.value()
                        - full.state.bath_temperature_change.value())
                    .abs()
                } else {
                    0.0
                },
            ) / divisor;
            if finite_growth {
                work.spend(2 * model.classes.len() as u64)?;
            }
            let fraction_error = fine
                .state
                .depth
                .iter()
                .zip(&full.state.depth)
                .enumerate()
                .map(|(index, (a, b))| {
                    let endpoint = ((-a).exp() - (-b).exp())
                        .abs()
                        .max((fraction(*a) - fraction(*b)).abs())
                        .max(
                            (fine.state.crystallized(index) - full.state.crystallized(index)).abs(),
                        )
                        .max((fine.state.pending[index] - full.state.pending[index]).abs())
                        .max((fine.state.growing[index] - full.state.growing[index]).abs())
                        .max(
                            (fine.state.uncrystallized(index) - full.state.uncrystallized(index))
                                .abs(),
                        )
                        .max(
                            ((fraction(*a) - fine.state.growing[index])
                                - (fraction(*b) - full.state.growing[index]))
                                .abs(),
                        )
                        / divisor;
                    match model.classes[index].growth_duration {
                        Some(tau) if model.classes[index].growth_clock.is_some() => {
                            // Full vs split clock paths are piecewise linear:
                            // extrema of their difference occur at step bounds
                            // or midpoint, including for nuclei born this step.
                            let first = (half.clock_speeds[index] - full.clock_speeds[index])
                                * (dt * 0.5)
                                / tau;
                            let second = (fine.clock_speeds[index] - full.clock_speeds[index])
                                * (dt * 0.5)
                                / tau;
                            // Progress changes can affect only nuclei. Its
                            // capped linear growth map is 1-Lipschitz and
                            // bounded by one. Keep the survival-history error
                            // separate, since different births also change X.
                            let clock_error = first
                                .abs()
                                .max(second.abs())
                                .max((first + second).abs())
                                .min(1.0);
                            let nucleated = fraction(*a).max(fraction(*b));
                            endpoint
                                .max(clock_error * nucleated)
                                .max(retained_history_error(
                                    state.depth[index],
                                    &full,
                                    &half,
                                    &fine,
                                    index,
                                    dt,
                                    dt,
                                ))
                        }
                        Some(tau) => endpoint.max(retained_history_error(
                            state.depth[index],
                            &full,
                            &half,
                            &fine,
                            index,
                            dt,
                            tau,
                        )),
                        None => endpoint,
                    }
                })
                .fold(0.0_f64, f64::max);
            if temperature_error <= controls.temperature_tolerance_k
                && fraction_error <= controls.fraction_tolerance
            {
                diagnostics.accepted_substeps += 2;
                diagnostics.maximum_accepted_local_temperature_error_k = diagnostics
                    .maximum_accepted_local_temperature_error_k
                    .max(temperature_error);
                diagnostics.maximum_accepted_local_fraction_error = diagnostics
                    .maximum_accepted_local_fraction_error
                    .max(fraction_error);
                diagnostics.maximum_latent_solve_residual_j = diagnostics
                    .maximum_latent_solve_residual_j
                    .max(half.latent_solve_residual)
                    .max(fine.latent_solve_residual);
                diagnostics.maximum_absolute_energy_residual_j = diagnostics
                    .maximum_absolute_energy_residual_j
                    .max(half.energy_residual)
                    .max(fine.energy_residual);
                for (index, clock) in growth_times.iter_mut().enumerate() {
                    if model.classes[index].growth_clock.is_some() {
                        clock.add((dt * 0.5) * half.clock_speeds[index]);
                        clock.add((dt * 0.5) * fine.clock_speeds[index]);
                        if !clock.value().is_finite() {
                            return Err(numerical(
                                "cumulative growth-clock time exceeds finite numerical resolution",
                            ));
                        }
                    }
                }
                state = fine.state;
                local_time = if dt == duration - local_time {
                    duration
                } else {
                    local_time + dt
                };
                let ratio = (temperature_error / controls.temperature_tolerance_k)
                    .max(fraction_error / controls.fraction_tolerance);
                next_dt = if ratio < 0.125 {
                    (dt * 2.0).min(controls.maximum_step_s)
                } else {
                    dt
                };
            } else {
                next_dt = halved(dt, controls)?;
            }
        }
        elapsed = elapsed.checked_add(stage.duration_s.bounds().lo())?;
        diagnostics.work_evaluations = work.used;
        let classes = population
            .classes
            .iter()
            .zip(&model.classes)
            .zip(&state.depth)
            .enumerate()
            .map(|(index, ((entry, numeric), depth))| CoupledClassTrace {
                name: entry.class.name().to_owned(),
                effective_growth_time_s: match entry.class.growth() {
                    GrowthLaw::Instantaneous => None,
                    GrowthLaw::Linear { .. } if entry.growth_clock.is_none() => {
                        Some(number(elapsed))
                    }
                    GrowthLaw::Linear { .. } => {
                        numeric.growth_clock.map(|_| growth_times[index].value())
                    }
                },
                survival: (-depth).exp(),
                crystallized_fraction: state.crystallized(index),
                uncrystallized_fraction: state.uncrystallized(index),
                nucleated_growing_fraction: state.growing[index],
                nucleated_uncrystallized_fraction: state.pending[index],
                full_crystallization_energy_j: numeric.energy,
                released_crystallization_energy_j: numeric.energy * state.crystallized(index),
                remaining_crystallization_energy_j: numeric.energy * state.uncrystallized(index),
            })
            .collect::<Vec<_>>();
        let recovered: f64 = model
            .classes
            .iter()
            .enumerate()
            .map(|(index, c)| c.weight * state.crystallized(index))
            .sum();
        let tail: f64 = model
            .classes
            .iter()
            .enumerate()
            .map(|(index, c)| c.weight * state.uncrystallized(index))
            .sum();
        traces.push(CoupledTrace {
            label: stage.label.to_owned(),
            elapsed_s: elapsed,
            temperature_k: state.temperature,
            classes,
            crystallized_energy_fraction: recovered,
            uncrystallized_energy_fraction: tail,
            released_crystallization_energy_j: model.released(&state),
            remaining_crystallization_energy_j: model
                .classes
                .iter()
                .enumerate()
                .map(|(index, c)| c.energy * state.uncrystallized(index))
                .sum(),
            sensible_energy_change_j: model.capacity
                * (state.temperature - model.initial_temperature),
            boundary_heat_j: state.boundary_heat,
            energy_residual_j: model.ledger(&state),
            diagnostics: diagnostics.clone(),
        });
        if let Some(receiver) = &receiver {
            bath_traces.push(BathTrace {
                temperature_k: receiver.temperature(&state),
                temperature_change_k: state.bath_temperature_change.value(),
                sensible_change_j: receiver.sensible_change(&state),
                energy_residual_j: receiver.ledger(&state),
                joint_energy_residual_j: receiver.joint_ledger(model, &state),
            });
        }
    }
    Ok(Integrated {
        traces,
        bath_traces,
        checkpoint: Checkpoint {
            state,
            growth_times,
            elapsed,
            diagnostics,
        },
    })
}

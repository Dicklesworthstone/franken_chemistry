//! Conditional recharge of a fully remelted, fixed capsule population (§16.8).
//!
//! The current slice is isothermal. A sourced rate at a reference radius is
//! scaled by volume or surface area; the nucleant contribution is separate.
//! Nucleation is convolved with instantaneous or finite linear growth. This
//! model neither infers capsule integrity from DSC nor predicts thermal feedback.

use std::collections::BTreeSet;

use fchem_elements::enclosure::{
    Interval, decay_enclosure, interval_enclosure, rational_enclosure,
};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};

use fchem_rung_network::digits;

use crate::{domain, positive_range};

pub const MAX_CLASSES: usize = 256;

pub(crate) fn label(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 512 {
        return Err(domain(
            format!("{name} needs a nonblank label of at most 512 bytes"),
            "Identify the population, physical state and source explicitly.",
        ));
    }
    Ok(())
}

fn nonnegative(value: RationalInterval, name: &str) -> Result<()> {
    if value.lo() < Rational::ZERO {
        return Err(domain(
            format!("{name} must be nonnegative"),
            "Supply nonnegative physical bounds without clipping them.",
        ));
    }
    Ok(())
}

fn span(band: RationalInterval, unit: &str) -> String {
    let suffix = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    if band.lo() == band.hi() {
        format!("{}{suffix}", digits(band.lo()))
    } else {
        format!("{} to {}{suffix}", digits(band.lo()), digits(band.hi()))
    }
}

pub(crate) fn sourced(value: &QuantityInput, name: &str) -> Result<()> {
    if value.kind() == InputKind::Command {
        return Err(domain(
            format!("{name} requires a sourced declaration"),
            "Supply the calibration, observation or explicitly illustrative source with its bounds.",
        ));
    }
    nonnegative(value.bounds(), name)
}

/// Temperature whose value actually drives the nucleation hazard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrivingTemperature {
    Furnace,
    Pan,
    Matrix,
    Shell,
    Core,
}

impl DrivingTemperature {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Furnace => "furnace",
            Self::Pan => "pan",
            Self::Matrix => "matrix",
            Self::Shell => "shell",
            Self::Core => "core",
        }
    }
}

/// Explicit caller-declared support for the prescribed-temperature reduction.
///
/// Feedback is ΔT_ad / θ, with ΔT_ad = w_core L / cp and
/// θ = |d ln λ/dT|^-1. Relaxation is a conservative maximum over the relevant
/// core/shell/matrix relaxation times divided by induction, growth and forcing
/// times at the actual operating boundary. The source must identify that
/// derivation; this kernel does not authenticate it or create an admission grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThermalReduction {
    driving_temperature: DrivingTemperature,
    temperature_k: RationalInterval,
    hold_s: RationalInterval,
    feedback_ratio: QuantityInput,
    relaxation_ratio: QuantityInput,
    max_feedback_ratio: Rational,
    max_relaxation_ratio: Rational,
    declaration: String,
}

impl ThermalReduction {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        driving_temperature: DrivingTemperature,
        temperature_k: RationalInterval,
        hold_s: RationalInterval,
        feedback_ratio: QuantityInput,
        relaxation_ratio: QuantityInput,
        max_feedback_ratio: Rational,
        max_relaxation_ratio: Rational,
        declaration: impl Into<String>,
    ) -> Result<Self> {
        positive_range(temperature_k, "thermal reduction temperature in kelvin")?;
        nonnegative(hold_s, "thermal reduction hold in seconds")?;
        sourced(&feedback_ratio, "latent-feedback ratio")?;
        sourced(&relaxation_ratio, "thermal-relaxation ratio")?;
        let declaration = declaration.into();
        label(&declaration, "thermal reduction declaration")?;
        for (name, value, maximum, action) in [
            (
                "latent-feedback",
                &feedback_ratio,
                max_feedback_ratio,
                "Use `fchem meso coupled-recharge` to calculate how the heat of freezing warms the capsules, use a coupled capsule/matrix thermal provider, or measure the ratios at this specimen mass, shell resistance and operating boundary.",
            ),
            (
                "thermal-relaxation",
                &relaxation_ratio,
                max_relaxation_ratio,
                "Use a coupled capsule/matrix thermal provider or measure the ratios at this specimen mass, shell resistance and operating boundary.",
            ),
        ] {
            if maximum < Rational::ZERO || maximum > Rational::ONE {
                return Err(domain(
                    format!("{name} ratio tolerance must lie in [0, 1]"),
                    "Declare a small-ratio tolerance and its source for this thermal reduction.",
                ));
            }
            if value.bounds().hi() > maximum {
                return Err(domain(
                    format!(
                        "the {name} ratio of {} exceeds its declared limit of {}",
                        span(value.bounds(), ""),
                        digits(maximum)
                    ),
                    action,
                ));
            }
        }
        Ok(Self {
            driving_temperature,
            temperature_k,
            hold_s,
            feedback_ratio,
            relaxation_ratio,
            max_feedback_ratio,
            max_relaxation_ratio,
            declaration,
        })
    }

    pub fn driving_temperature(&self) -> DrivingTemperature {
        self.driving_temperature
    }
    pub fn temperature_k(&self) -> RationalInterval {
        self.temperature_k
    }
    pub fn hold_s(&self) -> RationalInterval {
        self.hold_s
    }
    pub fn feedback_ratio(&self) -> &QuantityInput {
        &self.feedback_ratio
    }
    pub fn relaxation_ratio(&self) -> &QuantityInput {
        &self.relaxation_ratio
    }
    pub fn max_feedback_ratio(&self) -> Rational {
        self.max_feedback_ratio
    }
    pub fn max_relaxation_ratio(&self) -> Rational {
        self.max_relaxation_ratio
    }
    pub fn declaration(&self) -> &str {
        &self.declaration
    }
}

/// Three separately declared contributions, in s^-1 at the reference radius.
///
/// The volume contribution equals J_v V_ref and the surface contribution
/// equals J_s A_ref. Scaling by (R/R_ref)^3 and (R/R_ref)^2 avoids treating π
/// as exact. These declarations do not identify J_v versus J_s from a bulk curve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HazardCard {
    reference_radius_m: Rational,
    volume_at_reference_per_s: QuantityInput,
    surface_at_reference_per_s: QuantityInput,
    nucleant_per_s: QuantityInput,
    valid_temperature_k: RationalInterval,
    valid_radius_m: RationalInterval,
}

impl HazardCard {
    pub fn new(
        reference_radius_m: Rational,
        volume_at_reference_per_s: QuantityInput,
        surface_at_reference_per_s: QuantityInput,
        nucleant_per_s: QuantityInput,
        valid_temperature_k: RationalInterval,
        valid_radius_m: RationalInterval,
    ) -> Result<Self> {
        positive_range(
            RationalInterval::point(reference_radius_m),
            "reference radius",
        )?;
        positive_range(valid_temperature_k, "hazard temperature domain")?;
        positive_range(valid_radius_m, "hazard radius domain")?;
        sourced(&volume_at_reference_per_s, "volume hazard contribution")?;
        sourced(&surface_at_reference_per_s, "surface hazard contribution")?;
        sourced(&nucleant_per_s, "nucleant hazard contribution")?;
        if !valid_radius_m.contains(reference_radius_m) {
            return Err(domain(
                format!(
                    "the reference radius of {} m is outside the rate card's declared radius domain of {}",
                    digits(reference_radius_m),
                    span(valid_radius_m, "m")
                ),
                "Use a rate card whose reference and queried capsule radii are supported.",
            ));
        }
        Ok(Self {
            reference_radius_m,
            volume_at_reference_per_s,
            surface_at_reference_per_s,
            nucleant_per_s,
            valid_temperature_k,
            valid_radius_m,
        })
    }
    pub fn reference_radius_m(&self) -> Rational {
        self.reference_radius_m
    }
    pub fn volume_at_reference_per_s(&self) -> &QuantityInput {
        &self.volume_at_reference_per_s
    }
    pub fn surface_at_reference_per_s(&self) -> &QuantityInput {
        &self.surface_at_reference_per_s
    }
    pub fn nucleant_per_s(&self) -> &QuantityInput {
        &self.nucleant_per_s
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn valid_radius_m(&self) -> RationalInterval {
        self.valid_radius_m
    }

    /// λ = λ_v,ref (R/R_ref)^3 + λ_s,ref (R/R_ref)^2 + λ_n.
    pub fn hazard_per_s(&self, radius_m: RationalInterval) -> Result<RationalInterval> {
        contains(self.valid_radius_m, radius_m, "capsule radius")?;
        let ratio = radius_m.checked_div(RationalInterval::point(self.reference_radius_m))?;
        let square = ratio.checked_mul(ratio)?;
        self.volume_at_reference_per_s
            .bounds()
            .checked_mul(square.checked_mul(ratio)?)?
            .checked_add(
                self.surface_at_reference_per_s
                    .bounds()
                    .checked_mul(square)?,
            )?
            .checked_add(self.nucleant_per_s.bounds())
    }
}

/// A conditional growth law following a nucleation event.
#[derive(Debug, Clone, PartialEq, Eq)]
// Keep `Linear` inline to preserve ergonomic pattern matching on the public enum.
#[allow(clippy::large_enum_variant)]
pub enum GrowthLaw {
    Instantaneous,
    /// Each nucleated capsule grows linearly from zero to one over this time.
    Linear {
        duration_s: QuantityInput,
        valid_temperature_k: RationalInterval,
    },
}

/// One fixed spherical class and its exact share of the population latent budget.
/// For differing core enthalpies this is an energy-capacity share, not a core
/// mass fraction or number fraction. No weighting conversion is inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapsuleClass {
    name: String,
    latent_share: Rational,
    radius_m: QuantityInput,
    state: String,
    hazard: HazardCard,
    growth: GrowthLaw,
}

impl CapsuleClass {
    pub fn new(
        name: impl Into<String>,
        latent_share: Rational,
        radius_m: QuantityInput,
        state: impl Into<String>,
        hazard: HazardCard,
        growth: GrowthLaw,
    ) -> Result<Self> {
        let name = name.into();
        let state = state.into();
        label(&name, "class name")?;
        label(&state, "core/shell/nucleant state and remelt history")?;
        if latent_share <= Rational::ZERO || latent_share > Rational::ONE {
            return Err(domain(
                "a class's exact latent-capacity share must lie in (0, 1]",
                "Supply positive shares that sum exactly to one on the declared latent-capacity basis.",
            ));
        }
        sourced(&radius_m, "capsule radius")?;
        positive_range(radius_m.bounds(), "capsule radius")?;
        hazard.hazard_per_s(radius_m.bounds())?;
        if let GrowthLaw::Linear {
            duration_s,
            valid_temperature_k,
        } = &growth
        {
            sourced(duration_s, "linear growth duration")?;
            positive_range(duration_s.bounds(), "linear growth duration")?;
            positive_range(*valid_temperature_k, "linear growth temperature domain")?;
        }
        Ok(Self {
            name,
            latent_share,
            radius_m,
            state,
            hazard,
            growth,
        })
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn latent_share(&self) -> Rational {
        self.latent_share
    }
    pub fn radius_m(&self) -> &QuantityInput {
        &self.radius_m
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn hazard(&self) -> &HazardCard {
        &self.hazard
    }
    pub fn growth(&self) -> &GrowthLaw {
        &self.growth
    }
}

pub(crate) fn contains(
    domain_: RationalInterval,
    query: RationalInterval,
    name: &str,
) -> Result<()> {
    if query.lo() < domain_.lo() || query.hi() > domain_.hi() {
        // A radius is in m and a duration in s. Every other quantity checked here is a temperature, in K.
        let unit = if name.contains("radius") {
            "m"
        } else if name.contains("duration") {
            "s"
        } else {
            "K"
        };
        return Err(domain(
            format!(
                "the {name} of {} extends outside its declared domain of {}",
                span(query, unit),
                span(domain_, unit)
            ),
            "Measure or calibrate this population at the queried temperature, radius and hold protocol; extrapolation is refused.",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapsulePopulation {
    classes: Vec<CapsuleClass>,
    thermal: ThermalReduction,
}

impl CapsulePopulation {
    pub fn new(mut classes: Vec<CapsuleClass>, thermal: ThermalReduction) -> Result<Self> {
        if classes.is_empty() || classes.len() > MAX_CLASSES {
            return Err(domain(
                format!("a population requires 1..={MAX_CLASSES} classes"),
                "Supply a bounded measured size/state discretization without silently dropping classes.",
            ));
        }
        // Canonicalize before checked accumulation: even an overflow refusal
        // must be independent of the caller's permutation of class records.
        classes.sort_by(|a, b| a.name.cmp(&b.name));
        let mut names = BTreeSet::new();
        let mut total = Rational::ZERO;
        for class in &classes {
            if !names.insert(&class.name) {
                return Err(domain(
                    "capsule class names must be unique",
                    "Name every class explicitly; merging duplicate labels would lose population information.",
                ));
            }
            total = total.checked_add(class.latent_share)?;
        }
        if total != Rational::ONE {
            return Err(domain(
                "class latent-capacity shares do not sum exactly to one",
                "Supply a closed population on the declared latent budget, including slow and noncrystallizing classes.",
            ));
        }
        Ok(Self { classes, thermal })
    }
    pub fn classes(&self) -> &[CapsuleClass] {
        &self.classes
    }
    pub fn thermal(&self) -> &ThermalReduction {
        &self.thermal
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassRecharge {
    pub name: String,
    pub hazard_per_s: RationalInterval,
    /// Not yet nucleated at the end of the hold.
    pub survival: Interval,
    /// Expected crystallized fraction, including finite growth after nucleation.
    pub crystallized_fraction: Interval,
    /// Total fraction not yet crystallized, including growth lag.
    pub uncrystallized_fraction: Interval,
}

/// Expected one-cycle fractions, conditional on the supplied fixed population.
/// Both quenched and annealed populations share this marginal mean. No cycle
/// correlation, shell integrity, core retention or empirical grant follows.
#[derive(Debug, Clone, PartialEq)]
pub struct PopulationRecharge {
    population: CapsulePopulation,
    temperature_k: QuantityInput,
    hold_s: QuantityInput,
    classes: Vec<ClassRecharge>,
    recovered_fraction: Interval,
    uncrystallized_fraction: Interval,
    never_nucleated_fraction: Interval,
}

impl PopulationRecharge {
    pub fn population(&self) -> &CapsulePopulation {
        &self.population
    }
    pub fn temperature_k(&self) -> &QuantityInput {
        &self.temperature_k
    }
    pub fn hold_s(&self) -> &QuantityInput {
        &self.hold_s
    }
    pub fn classes(&self) -> &[ClassRecharge] {
        &self.classes
    }
    pub fn recovered_fraction(&self) -> Interval {
        self.recovered_fraction
    }
    pub fn uncrystallized_fraction(&self) -> Interval {
        self.uncrystallized_fraction
    }
    pub fn never_nucleated_fraction(&self) -> Interval {
        self.never_nucleated_fraction
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    /// DSC or a kinetic model cannot identify either weighting of shell integrity.
    pub fn intact_shell_identified_set(&self) -> RationalInterval {
        RationalInterval::new(Rational::ZERO, Rational::ONE).expect("ordered constants")
    }
    /// Conditional latent ledger on an independently supplied initial capacity.
    /// The residual interval includes zero by construction; it is a bookkeeping
    /// check, not a comparison against an observed DSC exotherm or sensible heat.
    pub fn latent_ledger(&self, initial_capacity_j: QuantityInput) -> Result<LatentLedger> {
        sourced(&initial_capacity_j, "initial population latent capacity")?;
        let capacity = interval_enclosure(initial_capacity_j.bounds());
        let released_j = capacity * self.recovered_fraction;
        let unrecovered_j = capacity * self.uncrystallized_fraction;
        let closure_residual_j = capacity - released_j - unrecovered_j;
        for value in [released_j, unrecovered_j, closure_residual_j] {
            finite(value)?;
        }
        Ok(LatentLedger {
            initial_capacity_j,
            released_j,
            unrecovered_j,
            closure_residual_j,
        })
    }
    pub fn require_integrity(&self) -> Result<()> {
        Err(Refusal::new(
            RefusalCode::CapsuleIntegrity,
            "recharge and DSC do not identify capsule-shell integrity or retained-core reservoirs",
            "Supply an independently eligible orthogonal integrity assay on the actual specimen, retaining method, weighting, capsule state and sampled volume, or keep the identified set [0, 1].",
        ))
    }
    pub fn require_scalar_reduction(&self) -> Result<()> {
        Err(Refusal::new(
            RefusalCode::ScalarReductionUnadmitted,
            "this population diagnostic supplies no task-specific scalar-reduction admission",
            "Compare the scalar against the population at the task's hold conditions and a held-out hold time through G-RUNG-61 before spatial use.",
        ))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LatentLedger {
    pub initial_capacity_j: QuantityInput,
    pub released_j: Interval,
    pub unrecovered_j: Interval,
    pub closure_residual_j: Interval,
}

pub(crate) fn finite(value: Interval) -> Result<Interval> {
    if !value.lo().is_finite() || !value.hi().is_finite() {
        return Err(domain(
            "the recharge calculation exceeded finite numerical support",
            "Check the declared rates, radii, times and capacity before evaluating the population.",
        ));
    }
    Ok(value)
}

pub(crate) fn probability(value: Interval) -> Result<Interval> {
    finite(value)?
        .intersect(Interval::new(0.0, 1.0))
        .ok_or_else(|| {
            domain(
                "probability enclosure missed [0, 1]",
                "Check rate and time scales.",
            )
        })
}

pub(crate) fn complement(value: Interval) -> Result<Interval> {
    // Preserve exact endpoints proved by the analytic kernel. Directed
    // subtraction otherwise widens 1-1 and can invent a subnormal slow tail.
    if value.lo() == 0.0 && value.hi() == 0.0 {
        return Ok(Interval::point(1.0));
    }
    if value.lo() == 1.0 && value.hi() == 1.0 {
        return Ok(Interval::point(0.0));
    }
    probability(Interval::point(1.0) - value)
}

pub(crate) fn attenuation(depth: Interval) -> Result<Interval> {
    // Every caller constructs this from nonnegative physical factors. Remove
    // only the outward subnormal below mathematical zero, never an input value.
    let depth = finite(depth)?;
    decay_enclosure(Interval::new(depth.lo().max(0.0), depth.hi().max(0.0))).ok_or_else(|| {
        domain(
            "negative integrated hazard",
            "Supply nonnegative rates and times.",
        )
    })
}

// An alternating series avoids catastrophic cancellation in
// 1 - (1-exp(-x))/x near x=0. The analytic branch is used away from zero,
// where interval dependency is mild. All exponentials use the upstream
// bounded-series decay primitive, not an assumed libm ULP budget.
pub(crate) fn linear_early(rate: Interval, time: Interval, duration: Interval) -> Result<Interval> {
    let x = finite(rate * time)?;
    if x.hi() < 0.25 {
        // 1 - (1-e^-x)/x = x/2 - x²/6 + x³/24 - ... . Alternating
        // terms decrease for 0 <= x <= 1/4. Enclose the remainder by the
        // next term, retaining directed interval operations throughout.
        let mut term = x / Interval::point(2.0);
        let mut sum = term;
        for n in 2..=12 {
            term = term * x / Interval::point(f64::from(n + 1));
            if n % 2 == 0 {
                sum = sum - term;
            } else {
                sum = sum + term;
            }
        }
        let next = term * x / Interval::point(14.0);
        return probability((sum + Interval::new(0.0, next.hi())) * time / duration);
    }
    probability(
        (Interval::point(1.0) - (Interval::point(1.0) - attenuation(x)?) / x) * time / duration,
    )
}

pub(crate) fn fraction_at(
    rate: Rational,
    time: Rational,
    growth: Option<Rational>,
) -> Result<Interval> {
    if rate.is_zero() || time.is_zero() {
        return Ok(Interval::point(0.0));
    }
    let rate_i = rational_enclosure(rate);
    let time_i = rational_enclosure(time);
    let Some(duration) = growth else {
        return probability(Interval::point(1.0) - attenuation(rate_i * time_i)?);
    };
    let duration_i = rational_enclosure(duration);
    if time <= duration {
        return linear_early(rate_i, time_i, duration_i);
    }
    // X(t) = 1 - e^-λ(t-τ) (1-e^-λτ)/(λτ).
    // Reuse the stable early fraction at τ for the small-λτ regime.
    let at_end = linear_early(rate_i, duration_i, duration_i)?;
    let lag = rational_enclosure(time.checked_sub(duration)?);
    probability(Interval::point(1.0) - attenuation(rate_i * lag)? * complement(at_end)?)
}

/// Evaluate one isothermal hold after a complete remelt. Temperature uncertainty
/// selects no fitted rate: the caller's rate bounds must cover the complete query
/// temperature support. Time/rate/radius/growth supports remain intervals.
pub fn isothermal_recharge(
    population: &CapsulePopulation,
    temperature_k: QuantityInput,
    hold_s: QuantityInput,
) -> Result<PopulationRecharge> {
    positive_range(temperature_k.bounds(), "hold temperature")?;
    nonnegative(hold_s.bounds(), "hold duration")?;
    contains(
        population.thermal.temperature_k,
        temperature_k.bounds(),
        "thermal-limit temperature",
    )?;
    contains(population.thermal.hold_s, hold_s.bounds(), "hold duration")?;
    let mut classes = Vec::with_capacity(population.classes.len());
    let mut recovered = Interval::point(0.0);
    let mut survival_total = Interval::point(0.0);
    for class in &population.classes {
        contains(
            class.hazard.valid_temperature_k,
            temperature_k.bounds(),
            "rate-card temperature",
        )?;
        let rate = class.hazard.hazard_per_s(class.radius_m.bounds())?;
        let growth = match &class.growth {
            GrowthLaw::Instantaneous => None,
            GrowthLaw::Linear {
                duration_s,
                valid_temperature_k,
            } => {
                contains(
                    *valid_temperature_k,
                    temperature_k.bounds(),
                    "growth-card temperature",
                )?;
                Some(duration_s.bounds())
            }
        };
        // Crystallization increases with rate and time, decreases with the
        // linear-growth duration. Corner evaluation preserves those dependencies.
        let low = fraction_at(rate.lo(), hold_s.bounds().lo(), growth.map(|g| g.hi()))?;
        let high = fraction_at(rate.hi(), hold_s.bounds().hi(), growth.map(|g| g.lo()))?;
        let fraction = probability(Interval::new(low.lo(), high.hi()))?;
        let survival = if rate.hi().is_zero() || hold_s.bounds().hi().is_zero() {
            Interval::point(1.0)
        } else {
            probability(attenuation(
                interval_enclosure(rate) * interval_enclosure(hold_s.bounds()),
            )?)?
        };
        let weight = rational_enclosure(class.latent_share);
        recovered = recovered + weight * fraction;
        survival_total = survival_total + weight * survival;
        classes.push(ClassRecharge {
            name: class.name.clone(),
            hazard_per_s: rate,
            survival,
            crystallized_fraction: fraction,
            uncrystallized_fraction: complement(fraction)?,
        });
    }
    // Population construction proves exact normalization. Preserve the
    // mathematical endpoints when every class proves them; multiplying and
    // adding zero in outward arithmetic must not create available capacity.
    let recovered_fraction = if classes
        .iter()
        .all(|class| class.crystallized_fraction.hi() == 0.0)
    {
        Interval::point(0.0)
    } else {
        probability(recovered)?
    };
    let never_nucleated_fraction = if classes.iter().all(|class| class.survival.lo() == 1.0) {
        Interval::point(1.0)
    } else {
        probability(survival_total)?
    };
    Ok(PopulationRecharge {
        population: population.clone(),
        temperature_k,
        hold_s,
        classes,
        recovered_fraction,
        uncrystallized_fraction: complement(recovered_fraction)?,
        never_nucleated_fraction,
    })
}

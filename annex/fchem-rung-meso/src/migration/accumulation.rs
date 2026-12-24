//! Species-resolved release into one perfect sink.
//!
//! The model is the semi-infinite constant-D solution applied to a declared
//! fixed-thickness film: m_i(t) = m_i(0) 2 sqrt(D_i t / pi) / L. Its Fourier
//! cutoff is a caller premise, not a certified finite-film error estimate.
//! The separately selected finite-slab model resolves depletion with the
//! opposite face sealed, retaining a numerical enclosure of its series tail.
//! Numerical enclosures and inventory extrema remain conditional estimates.

use fchem_elements::enclosure::{Interval, interval_enclosure, pi_enclosure, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use super::{Face, FixedDomain, MobileOrigin, MobileSpeciesInventory};
use crate::domain;

const ASSAY: &str = "Resolve the mobile chemistry and fragment-size split with extract GPC or LC-MS, then supply the corresponding mutual diffusivities.";

/// The transport law is an explicit premise, never inferred from elapsed time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkModel {
    /// Semi-infinite approximation, restricted to the caller's Fourier cutoff.
    EarlyTime { max_fourier_number: Rational },
    /// Finite homogeneous slab, uniform initial concentration, one absorbing
    /// face and one reflecting face. No finite-inventory clipping is used.
    FiniteSlab,
}

impl SinkModel {
    pub const fn name(self) -> &'static str {
        match self {
            Self::EarlyTime { .. } => "early-time",
            Self::FiniteSlab => "finite-slab",
        }
    }

    pub const fn law(self) -> &'static str {
        match self {
            Self::EarlyTime { .. } => "early-time perfect sink: M_i/A = 2 c_i0 sqrt(D_i t / pi)",
            Self::FiniteSlab => {
                "finite slab: retained fraction = 8/pi^2 sum_n exp(-(2n+1)^2 pi^2 D_i t/(4 L^2))/(2n+1)^2"
            }
        }
    }
}

/// A homogeneous film with one perfect absorbing face and no flux through the
/// opposite face under an explicit transport model. The initial mobile
/// species are already in the bulk, including any previously entered migrant.
#[derive(Debug, Clone, PartialEq)]
pub struct SinkExperiment {
    area_m2: Rational,
    thickness_m: Rational,
    temperature_k: Rational,
    state: String,
    face: Face,
    model: SinkModel,
    kinematics: FixedDomain,
    source: String,
}

impl SinkExperiment {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        area_m2: Rational,
        thickness_m: Rational,
        temperature_k: Rational,
        state: String,
        face: Face,
        max_fourier_number: Rational,
        kinematics: FixedDomain,
        source: String,
    ) -> Result<Self> {
        Self::with_model(
            area_m2,
            thickness_m,
            temperature_k,
            state,
            face,
            SinkModel::EarlyTime { max_fourier_number },
            kinematics,
            source,
        )
    }

    /// Select finite-slab depletion without a short-time Fourier cutoff.
    #[allow(clippy::too_many_arguments)]
    pub fn finite_slab(
        area_m2: Rational,
        thickness_m: Rational,
        temperature_k: Rational,
        state: String,
        face: Face,
        kinematics: FixedDomain,
        source: String,
    ) -> Result<Self> {
        Self::with_model(
            area_m2,
            thickness_m,
            temperature_k,
            state,
            face,
            SinkModel::FiniteSlab,
            kinematics,
            source,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_model(
        area_m2: Rational,
        thickness_m: Rational,
        temperature_k: Rational,
        state: String,
        face: Face,
        model: SinkModel,
        kinematics: FixedDomain,
        source: String,
    ) -> Result<Self> {
        if area_m2 <= Rational::ZERO
            || thickness_m <= Rational::ZERO
            || temperature_k <= Rational::ZERO
            || state.trim().is_empty()
            || state.len() > 512
            || source.trim().is_empty()
            || source.len() > 512
        {
            return Err(domain(
                "a sink experiment needs positive area, thickness and kelvin temperature, and bounded state and source declarations",
                "Declare the homogeneous film geometry, state, one perfect-sink face, opposite sealed face and fixed-domain kinematics.",
            ));
        }
        if let SinkModel::EarlyTime { max_fourier_number } = model
            && (max_fourier_number <= Rational::ZERO || max_fourier_number >= Rational::ONE)
        {
            return Err(domain(
                "the early-time Fourier cutoff must lie strictly between zero and one",
                "Declare a supported early-time cutoff, or explicitly select finite-slab transport. The cutoff is a premise, not a finite-film error certificate.",
            ));
        }
        Ok(Self {
            area_m2,
            thickness_m,
            temperature_k,
            state,
            face,
            model,
            kinematics,
            source,
        })
    }

    pub fn area_m2(&self) -> Rational {
        self.area_m2
    }
    pub fn thickness_m(&self) -> Rational {
        self.thickness_m
    }
    pub fn temperature_k(&self) -> Rational {
        self.temperature_k
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn face(&self) -> Face {
        self.face
    }
    pub fn model(&self) -> SinkModel {
        self.model
    }
    /// Only the semi-infinite approximation has a caller-imposed time cutoff.
    pub fn max_fourier_number(&self) -> Option<Rational> {
        match self.model {
            SinkModel::EarlyTime { max_fourier_number } => Some(max_fourier_number),
            SinkModel::FiniteSlab => None,
        }
    }
    pub fn kinematics(&self) -> &FixedDomain {
        &self.kinematics
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Marginal amount enclosures for one bin. The surface amount is m*f and the
/// remaining bulk amount is m*(1-f), using the same m and f; these intervals are
/// not independent reservoirs to resample. Their joint sum is the retained
/// initial amount. Wipe, counterface, external medium and vapour transfers are
/// zero in this particular experiment; no reaction or binding is booked.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesAccumulation {
    id: String,
    initial_mass_kg: RationalInterval,
    fraction_transferred: Interval,
    transferred_mass_kg: Interval,
    bulk_mass_kg: Interval,
    accumulation_kg_m2: Interval,
    fourier_number: Interval,
}

impl SpeciesAccumulation {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn initial_mass_kg(&self) -> RationalInterval {
        self.initial_mass_kg
    }
    pub fn fraction_transferred(&self) -> Interval {
        self.fraction_transferred
    }
    pub fn transferred_mass_kg(&self) -> Interval {
        self.transferred_mass_kg
    }
    pub fn bulk_mass_kg(&self) -> Interval {
        self.bulk_mass_kg
    }
    pub fn accumulation_kg_m2(&self) -> Interval {
        self.accumulation_kg_m2
    }
    pub fn fourier_number(&self) -> Interval {
        self.fourier_number
    }
}

/// A conditional estimate, retaining the complete inventory and experiment.
/// Total extrema preserve the chemical-sol shared-total constraint. Each
/// species' marginal interval alone does not encode this dependence.
#[derive(Debug, Clone, PartialEq)]
pub struct AccumulationResult {
    inventory: MobileSpeciesInventory,
    experiment: SinkExperiment,
    time_s: Rational,
    species: Vec<SpeciesAccumulation>,
    transferred_mass_kg: Interval,
    accumulation_kg_m2: Interval,
    bulk_mass_kg: Interval,
    max_fourier_number: Interval,
}

impl AccumulationResult {
    pub fn inventory(&self) -> &MobileSpeciesInventory {
        &self.inventory
    }
    pub fn experiment(&self) -> &SinkExperiment {
        &self.experiment
    }
    pub fn time_s(&self) -> Rational {
        self.time_s
    }
    pub fn species(&self) -> &[SpeciesAccumulation] {
        &self.species
    }
    pub fn transferred_mass_kg(&self) -> Interval {
        self.transferred_mass_kg
    }
    pub fn accumulation_kg_m2(&self) -> Interval {
        self.accumulation_kg_m2
    }
    pub fn bulk_mass_kg(&self) -> Interval {
        self.bulk_mass_kg
    }
    pub fn max_fourier_number(&self) -> Interval {
        self.max_fourier_number
    }
    /// Separate model-approximation bound from the fixed-domain declaration;
    /// this is not folded into, or concealed by, numerical rounding intervals.
    pub fn kinematic_relative_error_bound(&self) -> Rational {
        self.experiment.kinematics.relative_error_bound()
    }
    pub fn is_underidentified(&self) -> bool {
        self.inventory.is_underidentified()
    }
    pub fn assay_recommendation(&self) -> Option<&'static str> {
        self.is_underidentified().then_some(ASSAY)
    }
    pub fn admitted(&self) -> bool {
        false
    }
}

fn nonnegative(value: Interval, name: &str) -> Result<Interval> {
    if !value.lo().is_finite() || !value.hi().is_finite() || value.hi() < 0.0 {
        return Err(domain(
            format!("{name} has no finite nonnegative numerical enclosure"),
            "Use finite supported mass, geometry, diffusivity and time scales.",
        ));
    }
    // Intersection with the analytically known sign, never a depletion cap.
    Ok(Interval::new(value.lo().max(0.0), value.hi().max(0.0)))
}

// Preserve mathematical zero before outward arithmetic can turn it into a
// subnormal enclosure. These are identities, never small-value cutoffs.
fn add_amounts(left: Interval, right: Interval) -> Interval {
    if left == Interval::point(0.0) {
        right
    } else if right == Interval::point(0.0) {
        left
    } else {
        left + right
    }
}

fn scale_amount(mass: RationalInterval, coefficient: Interval, name: &str) -> Result<Interval> {
    if mass.hi().is_zero() || coefficient == Interval::point(0.0) {
        Ok(Interval::point(0.0))
    } else {
        nonnegative(interval_enclosure(mass) * coefficient, name)
    }
}

/// Optimize a positive linear objective over amount boxes with one fixed sum.
/// The objective endpoint coefficients are exact binary64 values, while all
/// mass allocations and comparisons use checked rational arithmetic. Sorting
/// lower coefficients for the minimum and upper coefficients for the maximum
/// remains sound when their numerical enclosures overlap: it optimizes an
/// enclosing objective rather than pretending to order the exact roots.
fn constrained_endpoint(
    masses: &[RationalInterval],
    coefficients: &[Interval],
    total: Rational,
    maximize: bool,
) -> Result<f64> {
    let mut amounts: Vec<Rational> = masses.iter().map(|m| m.lo()).collect();
    let lower_total = amounts
        .iter()
        .try_fold(Rational::ZERO, |sum, value| sum.checked_add(*value))?;
    let mut remaining = total.checked_sub(lower_total)?;
    if remaining < Rational::ZERO {
        return Err(domain(
            "the chemical-sol total lies below its bin minima",
            "Supply a feasible chemical-sol inventory before transport.",
        ));
    }
    let endpoint = |index: usize| {
        if maximize {
            coefficients[index].hi()
        } else {
            coefficients[index].lo()
        }
    };
    let mut order: Vec<usize> = (0..masses.len()).collect();
    order.sort_by(|a, b| {
        let comparison = endpoint(*a).total_cmp(&endpoint(*b));
        if maximize {
            comparison.reverse()
        } else {
            comparison
        }
    });
    for index in order {
        let capacity = masses[index].hi().checked_sub(masses[index].lo())?;
        let addition = remaining.min(capacity);
        amounts[index] = amounts[index].checked_add(addition)?;
        remaining = remaining.checked_sub(addition)?;
    }
    if !remaining.is_zero() {
        return Err(domain(
            "the chemical-sol total exceeds its bin capacities",
            "Supply a feasible chemical-sol inventory before transport.",
        ));
    }
    let objective =
        amounts
            .iter()
            .enumerate()
            .fold(Interval::point(0.0), |sum, (index, amount)| {
                let coefficient = endpoint(index);
                if amount.is_zero() || coefficient == 0.0 {
                    sum
                } else {
                    add_amounts(
                        sum,
                        rational_enclosure(*amount) * Interval::point(coefficient),
                    )
                }
            });
    let objective = nonnegative(objective, "constrained inventory objective")?;
    Ok(if maximize {
        objective.hi()
    } else {
        objective.lo()
    })
}

fn total_extrema(
    inventory: &MobileSpeciesInventory,
    coefficients: &[Interval],
) -> Result<Interval> {
    let mut chemical_masses = Vec::new();
    let mut chemical_coefficients = Vec::new();
    let mut independent = Interval::point(0.0);
    for (species, coefficient) in inventory.species().iter().zip(coefficients) {
        if matches!(species.origin(), MobileOrigin::ChemicalSol) {
            chemical_masses.push(species.bulk_mass_kg());
            chemical_coefficients.push(*coefficient);
        } else {
            independent = add_amounts(
                independent,
                scale_amount(
                    species.bulk_mass_kg(),
                    *coefficient,
                    "independent mobile amount",
                )?,
            );
        }
    }
    let support = inventory.chemical_sol_mass_kg();
    let chemical = Interval::new(
        constrained_endpoint(
            &chemical_masses,
            &chemical_coefficients,
            support.lo(),
            false,
        )?,
        constrained_endpoint(&chemical_masses, &chemical_coefficients, support.hi(), true)?,
    );
    nonnegative(add_amounts(independent, chemical), "total mobile amount")
}

/// Propagate the entire declared inventory support. Underidentified bin splits
/// yield extremal ranges and an assay recommendation, never an invented point.
pub fn accumulate(
    inventory: &MobileSpeciesInventory,
    experiment: &SinkExperiment,
    time_s: Rational,
) -> Result<AccumulationResult> {
    if time_s < Rational::ZERO {
        return Err(domain(
            "migration time cannot be negative",
            "Supply a nonnegative elapsed time after the perfect sink is applied.",
        ));
    }
    let volume = experiment.area_m2.checked_mul(experiment.thickness_m)?;
    let thickness_squared = experiment.thickness_m.checked_mul(experiment.thickness_m)?;
    let pi = pi_enclosure();
    let area = rational_enclosure(experiment.area_m2);
    let mut species_results = Vec::with_capacity(inventory.species().len());
    let mut fractions = Vec::with_capacity(inventory.species().len());
    let mut retained_fractions = Vec::with_capacity(inventory.species().len());
    let mut max_fourier = Interval::point(0.0);
    for species in inventory.species() {
        let maximum_concentration = species.bulk_mass_kg().hi().checked_div(volume)?;
        species
            .diffusion()
            .validate_query_exact(
                experiment.temperature_k,
                RationalInterval::new(Rational::ZERO, maximum_concentration)?,
                &experiment.state,
            )
            .map_err(|error| Refusal {
                reason: format!("bin {:?}: {}", species.id(), error.reason),
                ..error
            })?;
        let fourier_support = species
            .diffusion()
            .d_m2_s()
            .bounds()
            .checked_mul(RationalInterval::point(time_s))?
            .checked_div(RationalInterval::point(thickness_squared))?;
        if let Some(cutoff) = experiment.max_fourier_number()
            && fourier_support.hi() > cutoff
        {
            return Err(domain(
                format!(
                    "bin {:?} exceeds the declared early-time Fourier cutoff",
                    species.id()
                ),
                "Shorten the time or use a finite-film transport solver with the declared boundary conditions; do not extend the early-time law by capping its release.",
            ));
        }
        let fourier = nonnegative(interval_enclosure(fourier_support), "Fourier number")?;
        max_fourier = Interval::new(
            max_fourier.lo().max(fourier.lo()),
            max_fourier.hi().max(fourier.hi()),
        );
        let (fraction, retained) = match experiment.model {
            SinkModel::FiniteSlab => super::slab::fractions(fourier)?,
            SinkModel::EarlyTime { .. } => {
                let fraction = if fourier_support.hi().is_zero() {
                    Interval::point(0.0)
                } else {
                    nonnegative(
                        Interval::point(2.0) * (fourier / pi).sqrt(),
                        "released fraction",
                    )?
                };
                if fraction.hi() > 1.0 {
                    return Err(domain(
                        format!(
                            "bin {:?} early-time release cannot be enclosed within its available mass",
                            species.id()
                        ),
                        "Use an earlier supported time or explicitly select finite-slab transport; mass must not be created or silently clipped.",
                    ));
                }
                let retained = if fraction == Interval::point(0.0) {
                    Interval::point(1.0)
                } else {
                    nonnegative(Interval::point(1.0) - fraction, "retained fraction")?
                };
                (fraction, retained)
            }
        };
        let transferred = scale_amount(species.bulk_mass_kg(), fraction, "transferred bin mass")?;
        species_results.push(SpeciesAccumulation {
            id: species.id().to_owned(),
            initial_mass_kg: species.bulk_mass_kg(),
            fraction_transferred: fraction,
            transferred_mass_kg: transferred,
            bulk_mass_kg: scale_amount(species.bulk_mass_kg(), retained, "remaining bin mass")?,
            accumulation_kg_m2: if transferred == Interval::point(0.0) {
                Interval::point(0.0)
            } else {
                nonnegative(transferred / area, "surface accumulation")?
            },
            fourier_number: fourier,
        });
        fractions.push(fraction);
        retained_fractions.push(retained);
    }
    let transferred_mass_kg = if fractions.iter().all(|f| *f == Interval::point(0.0)) {
        Interval::point(0.0)
    } else {
        total_extrema(inventory, &fractions)?
    };
    Ok(AccumulationResult {
        inventory: inventory.clone(),
        experiment: experiment.clone(),
        time_s,
        species: species_results,
        transferred_mass_kg,
        accumulation_kg_m2: if transferred_mass_kg == Interval::point(0.0) {
            Interval::point(0.0)
        } else {
            nonnegative(transferred_mass_kg / area, "total surface accumulation")?
        },
        bulk_mass_kg: total_extrema(inventory, &retained_fractions)?,
        max_fourier_number: max_fourier,
    })
}

/// Request a resolved-inventory calculation. Numerical and property intervals
/// remain intervals; this convenience never picks a split for unresolved mass.
pub fn point_accumulation(
    inventory: &MobileSpeciesInventory,
    experiment: &SinkExperiment,
    time_s: Rational,
) -> Result<AccumulationResult> {
    if inventory.is_underidentified() {
        return Err(Refusal::new(
            RefusalCode::SourceUnresolved,
            "a point migration result cannot be obtained from an underidentified mobile inventory",
            format!("Use accumulate to propagate the admissible extremal range. {ASSAY}"),
        ));
    }
    accumulate(inventory, experiment, time_s)
}

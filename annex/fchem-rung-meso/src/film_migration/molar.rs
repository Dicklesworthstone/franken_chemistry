//! Passive finite-film transport in mol, without a mass-to-mole conversion.
//!
//! This is a selected, sourced fixed-domain scenario, not reaction kinetics.
//! The same conservative chain core used by the kg model advances each species.
//! Exact initial declarations remain distinct from numerical final profiles.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use fchem_claim::slot::{ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::enclosure::rational_enclosure;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};

use super::model::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use super::run::{face_conductance, numeric};
use super::solver::{ChainRates, integrate_molar_with_upper_bounds, sum};
pub use super::solver::{MolarChainEvolution, MolarTimeControl};
pub use super::model::RetainedBoundaryConditions;
use crate::domain;
use crate::migration::text_present;

pub const MAX_MOLAR_SPECIES: usize = 64;

#[path = "molar_history.rs"]
mod history;
pub use history::{
    MolarBoundaryChange, MolarConditionsChange, MolarFilmAdvance, MolarFilmEvent, MolarFilmHistory,
    MolarHistorySpecies, MolarReceiverExchange, MolarReceiverReplacement,
};

#[path = "molar_phase.rs"]
mod phase;
pub use phase::MolarTransportPhase;

fn invalid(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Declare named species, exact initial molar profiles and receiver charges, mol/current-volume mutual diffusion with complete T/c/state support, both faces, and sourced nonreacting independent-transport premises. Do not reconstruct moles from a nominal molecular weight.",
    )
}

/// Sourced constant Fick mutual diffusion on a mol/current-m³ basis.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarDiffusion {
    spec: DiffusionSpec,
    d_m2_s: QuantityInput,
    valid_temperature_k: RationalInterval,
    valid_concentration_mol_m3: RationalInterval,
    state: String,
    source: String,
}

impl MolarDiffusion {
    pub fn new(
        spec: DiffusionSpec,
        d_m2_s: QuantityInput,
        valid_temperature_k: RationalInterval,
        valid_concentration_mol_m3: RationalInterval,
        state: String,
        source: String,
    ) -> Result<Self> {
        if spec.kind() != DiffusionKind::FickMutual
            || spec.frame() != FluxFrame::Polymer
            || spec.basis() != ConcentrationBasis::MolesPerCurrentVolume
            || spec
                .dependence()
                .iter()
                .map(|axis| axis.as_str())
                .collect::<Vec<_>>()
                != ["T", "c", "state"]
            || d_m2_s.kind() == InputKind::Command
            || d_m2_s.bounds().lo() < Rational::ZERO
        {
            return Err(Refusal::new(
                RefusalCode::DiffusionKind,
                "molar film transport requires a sourced nonnegative Fick-mutual D in the polymer frame, on mol/current-m³ with exactly T/c/state dependence",
                "Supply matching mutual-diffusion semantics and support. Self/tracer, other flux frames, mass concentration and commanded values do not establish a molar transport coefficient.",
            ));
        }
        if valid_temperature_k.lo() <= Rational::ZERO
            || valid_concentration_mol_m3.lo() < Rational::ZERO
        {
            return Err(invalid(
                "diffusion validity needs positive kelvin and nonnegative mol/current-m³",
            ));
        }
        text_present(&state, "molar diffusion state")?;
        text_present(&source, "molar constant-D premise source")?;
        Ok(Self {
            spec,
            d_m2_s,
            valid_temperature_k,
            valid_concentration_mol_m3,
            state,
            source,
        })
    }

    pub fn spec(&self) -> &DiffusionSpec {
        &self.spec
    }
    pub fn d_m2_s(&self) -> &QuantityInput {
        &self.d_m2_s
    }
    pub fn valid_temperature_k(&self) -> RationalInterval {
        self.valid_temperature_k
    }
    pub fn valid_concentration_mol_m3(&self) -> RationalInterval {
        self.valid_concentration_mol_m3
    }
    pub fn state(&self) -> &str {
        &self.state
    }
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn validate_query_exact(
        &self,
        temperature_k: Rational,
        concentration_mol_m3: RationalInterval,
        state: &str,
    ) -> Result<()> {
        if state != self.state
            || !self.valid_temperature_k.contains(temperature_k)
            || concentration_mol_m3.lo() < self.valid_concentration_mol_m3.lo()
            || concentration_mol_m3.hi() > self.valid_concentration_mol_m3.hi()
        {
            return Err(invalid(
                "the complete molar T/c/state trajectory domain exceeds the diffusion declaration",
            ));
        }
        Ok(())
    }
}

/// Exact declared amounts, never a rationalization of an evolved float profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MolarProfile {
    Uniform { total_mol: Rational },
    CellAmounts(Vec<Rational>),
}

impl MolarProfile {
    pub fn resolve(&self, cells: usize) -> Result<Vec<Rational>> {
        let profile = match self {
            Self::Uniform { total_mol } if cells > 0 => {
                vec![total_mol.checked_div(Rational::integer(cells as i128))?; cells]
            }
            Self::CellAmounts(values) if values.len() == cells => values.clone(),
            _ => {
                return Err(invalid(
                    "a molar profile must cover every cell of the declared mesh",
                ));
            }
        };
        if profile.iter().any(|amount| *amount < Rational::ZERO) {
            return Err(invalid("initial cell moles must be nonnegative"));
        }
        Ok(profile)
    }
}

/// The receiver remains part of the closed molar accounting. An existing sink
/// or vapour collection may start nonzero; it never returns material.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MolarBoundary {
    Sealed {
        source: String,
    },
    PerfectSink {
        reservoir: FilmReservoir,
        initial_mol: Rational,
        source: String,
    },
    Partition {
        reservoir: FilmReservoir,
        volume_m3: Rational,
        initial_mol: Rational,
        partition: SelectedCoefficient,
        transfer_m_s: SelectedCoefficient,
        source: String,
    },
    /// Effective film-side linear evaporation, j = h*c, into zero ambient
    /// concentration. This declares a model; it does not infer vapour pressure.
    Evaporating {
        initial_mol: Rational,
        transfer_m_s: SelectedCoefficient,
        ambient_concentration_mol_m3: Rational,
        source: String,
    },
}

impl MolarBoundary {
    pub fn source(&self) -> &str {
        match self {
            Self::Sealed { source }
            | Self::PerfectSink { source, .. }
            | Self::Partition { source, .. }
            | Self::Evaporating { source, .. } => source,
        }
    }
    pub fn reservoir(&self) -> Option<FilmReservoir> {
        match self {
            Self::Sealed { .. } => None,
            Self::PerfectSink { reservoir, .. } | Self::Partition { reservoir, .. } => {
                Some(*reservoir)
            }
            Self::Evaporating { .. } => Some(FilmReservoir::Vapour),
        }
    }
    pub fn initial_mol(&self) -> Rational {
        match self {
            Self::Sealed { .. } => Rational::ZERO,
            Self::PerfectSink { initial_mol, .. }
            | Self::Partition { initial_mol, .. }
            | Self::Evaporating { initial_mol, .. } => *initial_mol,
        }
    }
    pub fn initial_film_equivalent_concentration_mol_m3(&self) -> Result<Rational> {
        match self {
            Self::Partition {
                volume_m3,
                initial_mol,
                partition,
                ..
            } => initial_mol.checked_div(volume_m3.checked_mul(partition.selected())?),
            Self::Sealed { .. } | Self::PerfectSink { .. } | Self::Evaporating { .. } => {
                Ok(Rational::ZERO)
            }
        }
    }
    fn validate(&self) -> Result<()> {
        text_present(self.source(), "molar face source")?;
        if self.initial_mol() < Rational::ZERO {
            return Err(invalid("initial receiver moles must be nonnegative"));
        }
        if let Self::Partition { volume_m3, .. } = self
            && *volume_m3 <= Rational::ZERO
        {
            return Err(invalid(
                "a molar partition receiver needs positive fixed current volume",
            ));
        }
        if let Self::Evaporating {
            ambient_concentration_mol_m3,
            ..
        } = self
            && !ambient_concentration_mol_m3.is_zero()
        {
            return Err(invalid(
                "the supported linear evaporation member requires exactly zero ambient molar concentration",
            ));
        }
        Ok(())
    }
    fn rates(&self, geometry: &FilmGeometry, d: Rational) -> Result<(f64, f64)> {
        if d.is_zero() || matches!(self, Self::Sealed { .. }) {
            return Ok((0.0, 0.0));
        }
        match self {
            Self::Sealed { .. } => Ok((0.0, 0.0)),
            Self::PerfectSink { .. } => {
                let rate = Rational::integer(2).checked_mul(d)?.checked_div(
                    geometry
                        .cell_width_m()
                        .checked_mul(geometry.cell_width_m())?,
                )?;
                Ok((numeric(rate, "molar perfect-sink departure rate")?, 0.0))
            }
            Self::Partition {
                volume_m3,
                partition,
                transfer_m_s,
                ..
            } => {
                let conductance = face_conductance(geometry, d, transfer_m_s.selected())?;
                Ok((
                    numeric(
                        conductance.checked_div(geometry.cell_volume_m3())?,
                        "molar outward face rate",
                    )?,
                    numeric(
                        conductance.checked_div(volume_m3.checked_mul(partition.selected())?)?,
                        "molar inward face rate",
                    )?,
                ))
            }
            Self::Evaporating { transfer_m_s, .. } => Ok((
                numeric(
                    face_conductance(geometry, d, transfer_m_s.selected())?
                        .checked_div(geometry.cell_volume_m3())?,
                    "molar evaporation departure rate",
                )?,
                0.0,
            )),
        }
    }
}

/// Complete explicit realization for one independently transported species.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarSpeciesInput {
    pub id: String,
    pub profile: MolarProfile,
    pub diffusion: MolarDiffusion,
    pub diffusivity_m2_s: Rational,
    pub gamma: QuantityInput,
    pub substrate: MolarBoundary,
    pub top: MolarBoundary,
    pub source: String,
}

/// Selected passive molar scenario. Formula/ledger binding belongs to the
/// durability adapter, which also rejects charged and network-bound transport.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarFilmProblem {
    geometry: FilmGeometry,
    species: Vec<MolarSpeciesInput>,
    // Source-derived passive maximum-principle envelopes. These remain
    // separate from numerical profiles and never become measured inputs.
    maximum_concentration_mol_m3: BTreeMap<String, Rational>,
    source: String,
    nonreacting_premise: String,
    independent_transport_premise: String,
}

impl MolarFilmProblem {
    pub fn new(
        geometry: FilmGeometry,
        mut species: Vec<MolarSpeciesInput>,
        source: String,
        nonreacting_premise: String,
        independent_transport_premise: String,
    ) -> Result<Self> {
        text_present(&source, "molar transport scenario source")?;
        text_present(
            &nonreacting_premise,
            "no continuing reaction or binding premise",
        )?;
        text_present(
            &independent_transport_premise,
            "independent passive transport premise",
        )?;
        if species.is_empty() || species.len() > MAX_MOLAR_SPECIES {
            return Err(invalid(
                "a molar film scenario requires 1..=64 mobile species",
            ));
        }
        let mut names = BTreeSet::new();
        let mut maximum_concentration_mol_m3 = BTreeMap::new();
        for input in &species {
            text_present(&input.id, "molar species identifier")?;
            text_present(&input.source, "molar species selection source")?;
            if !names.insert(&input.id) {
                return Err(invalid(format!("duplicate molar species {:?}", input.id)));
            }
            validate_transport_values(&input.diffusion, input.diffusivity_m2_s, &input.gamma)?;
            input.substrate.validate()?;
            input.top.validate()?;
            let mut maximum = Rational::ZERO;
            let mut total = input
                .substrate
                .initial_mol()
                .checked_add(input.top.initial_mol())?;
            for amount in input.profile.resolve(geometry.cells())? {
                maximum = maximum.max(amount.checked_div(geometry.cell_volume_m3())?);
                total = total.checked_add(amount)?;
            }
            numeric(total, "total declared molar inventory")?;
            for face in [&input.substrate, &input.top] {
                maximum = maximum.max(face.initial_film_equivalent_concentration_mol_m3()?);
            }
            input.diffusion.validate_query_exact(
                geometry.temperature_k(),
                RationalInterval::new(Rational::ZERO, maximum)?,
                geometry.state(),
            )?;
            maximum_concentration_mol_m3.insert(input.id.clone(), maximum);
        }
        species.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            geometry,
            species,
            maximum_concentration_mol_m3,
            source,
            nonreacting_premise,
            independent_transport_premise,
        })
    }

    pub fn geometry(&self) -> &FilmGeometry {
        &self.geometry
    }
    pub fn species(&self) -> &[MolarSpeciesInput] {
        &self.species
    }
    /// Conservative passive concentration envelope retained from the original
    /// declarations and later sourced charges/partition changes. It can exceed
    /// the current numerical maximum; it is never an acquired measurement.
    pub fn maximum_concentration_mol_m3(&self, species: &str) -> Option<Rational> {
        self.maximum_concentration_mol_m3.get(species).copied()
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn nonreacting_premise(&self) -> &str {
        &self.nonreacting_premise
    }
    pub fn independent_transport_premise(&self) -> &str {
        &self.independent_transport_premise
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

fn validate_transport_values(
    diffusion: &MolarDiffusion,
    diffusivity_m2_s: Rational,
    gamma: &QuantityInput,
) -> Result<()> {
    if diffusivity_m2_s < Rational::ZERO
        || !diffusion.d_m2_s().bounds().contains(diffusivity_m2_s)
        || gamma.kind() == InputKind::Command
    {
        return Err(invalid(
            "selected D must belong to its sourced support and Gamma must be a material declaration",
        ));
    }
    if gamma.bounds().lo() <= Rational::ZERO {
        return Err(Refusal::new(
            RefusalCode::SpinodalUnregularized,
            "molar transport requires Gamma > 0 over the entire declared T/c/state domain",
            "Supply a sourced strictly positive thermodynamic-factor support. An unstable region requires an admitted regularized chemical-potential model, never negative-D Fick evolution.",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
pub struct MolarSpeciesEvolution {
    id: String,
    audit: MolarChainEvolution,
    cell_volume_m3: f64,
    cells: usize,
}

impl MolarSpeciesEvolution {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn initial_cell_amounts_mol(&self) -> &[f64] {
        &self.audit.initial_amount_mol()[1..=self.cells]
    }
    pub fn final_cell_amounts_mol(&self) -> &[f64] {
        &self.audit.final_amount_mol()[1..=self.cells]
    }
    pub fn final_cell_concentrations_mol_m3(&self) -> Vec<f64> {
        self.final_cell_amounts_mol()
            .iter()
            .map(|n| n / self.cell_volume_m3)
            .collect()
    }
    pub fn bulk_amount_mol(&self) -> f64 {
        sum(self.final_cell_amounts_mol().iter().copied())
    }
    pub fn substrate_amount_mol(&self) -> f64 {
        self.audit.final_amount_mol()[0]
    }
    pub fn top_amount_mol(&self) -> f64 {
        self.audit.final_amount_mol()[self.cells + 1]
    }
    pub fn total_amount_mol(&self) -> f64 {
        sum(self.audit.final_amount_mol().iter().copied())
    }
    /// Signed net transfer out of the film, substrate then top; influx is negative.
    pub fn face_net_transfers_mol(&self) -> [f64; 2] {
        [
            -self.audit.edge_transfers_mol()[0],
            self.audit.edge_transfers_mol()[self.cells],
        ]
    }
    pub fn audit(&self) -> &MolarChainEvolution {
        &self.audit
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MolarFilmEvolution {
    problem: MolarFilmProblem,
    duration_s: Rational,
    control: MolarTimeControl,
    species: Vec<MolarSpeciesEvolution>,
}

impl MolarFilmEvolution {
    pub fn problem(&self) -> &MolarFilmProblem {
        &self.problem
    }
    pub fn duration_s(&self) -> Rational {
        self.duration_s
    }
    pub fn control(&self) -> &MolarTimeControl {
        &self.control
    }
    pub fn species(&self) -> &[MolarSpeciesEvolution] {
        &self.species
    }
    pub fn kinematic_relative_error_floor(&self) -> Rational {
        self.problem.geometry().kinematics().relative_error_bound()
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub const fn all_source_uncertainty_propagated(&self) -> bool {
        false
    }
}

/// Evolve an explicit molar scenario without modifying its exact declarations.
/// Numerical endpoints are not an exact reaction-ledger continuation.
pub fn evolve_molar(
    problem: &MolarFilmProblem,
    duration_s: Rational,
    control: &MolarTimeControl,
) -> Result<MolarFilmEvolution> {
    if duration_s < Rational::ZERO {
        return Err(invalid("molar transport duration must be nonnegative"));
    }
    let seconds = numeric(duration_s, "molar transport duration")?;
    let mut remaining = control.max_attempts();
    let mut evolved = Vec::with_capacity(problem.species.len());
    for input in &problem.species {
        evolved.push(evolve_species(
            problem,
            input,
            None,
            seconds,
            control,
            &mut remaining,
        )?);
    }
    Ok(MolarFilmEvolution {
        problem: problem.clone(),
        duration_s,
        control: control.clone(),
        species: evolved,
    })
}

// Transport rates and physical cell caps are independent of the historical
// profile or receiver charge. A history passes its actual numerical amounts.
fn assemble_transport(
    problem: &MolarFilmProblem,
    input: &MolarSpeciesInput,
) -> Result<(ChainRates, Vec<f64>)> {
    let geometry = problem.geometry();
    let count = geometry.cells();
    let d = input.diffusivity_m2_s;
    let internal = numeric(
        d.checked_div(
            geometry
                .cell_width_m()
                .checked_mul(geometry.cell_width_m())?,
        )?,
        "molar interior diffusion rate",
    )?;
    let mut forward = vec![internal; count + 1];
    let mut reverse = vec![internal; count + 1];
    let (outward, inward) = input.substrate.rates(geometry, d)?;
    forward[0] = inward;
    reverse[0] = outward;
    let (outward, inward) = input.top.rates(geometry, d)?;
    forward[count] = outward;
    reverse[count] = inward;
    let cell_cap = input
        .diffusion
        .valid_concentration_mol_m3()
        .hi()
        .checked_mul(geometry.cell_volume_m3())?;
    Ok((
        ChainRates::new(forward, reverse)?,
        vec![rational_enclosure(cell_cap).hi(); count + 2],
    ))
}

fn assemble(
    problem: &MolarFilmProblem,
    input: &MolarSpeciesInput,
) -> Result<(ChainRates, Vec<f64>, Vec<f64>)> {
    let (rates, mut upper) = assemble_transport(problem, input)?;
    let count = problem.geometry().cells();
    let mut exact = vec![input.substrate.initial_mol()];
    exact.extend(input.profile.resolve(count)?);
    exact.push(input.top.initial_mol());
    let total = exact
        .iter()
        .try_fold(Rational::ZERO, |n, x| n.checked_add(*x))?;
    let initial = exact
        .into_iter()
        .map(|n| numeric(n, "initial molar amount"))
        .collect::<Result<Vec<_>>>()?;
    let total_upper = rational_enclosure(total).hi();
    upper[0] = receiver_amount_upper(&input.substrate, &input.diffusion, total_upper);
    upper[count + 1] = receiver_amount_upper(&input.top, &input.diffusion, total_upper);
    Ok((rates, initial, upper))
}

// Use the same numerical applicability bound for exact initial declarations,
// continuing profiles and mixed receiver refills. The finite receiver's
// film-equivalent concentration is n/(V*K). Enclosing each exact input before
// multiplication avoids overflowing an intermediate exact rational product.
// This bounds represented numerical amounts, not the solution's total error.
fn receiver_amount_upper(
    boundary: &MolarBoundary,
    diffusion: &MolarDiffusion,
    total_upper: f64,
) -> f64 {
    match boundary {
        MolarBoundary::Sealed { .. } => 0.0,
        MolarBoundary::Partition {
            volume_m3,
            partition,
            ..
        } => {
            let cap = rational_enclosure(*volume_m3)
                * rational_enclosure(partition.selected())
                * rational_enclosure(diffusion.valid_concentration_mol_m3().hi());
            total_upper.min(cap.hi())
        }
        MolarBoundary::PerfectSink { .. } | MolarBoundary::Evaporating { .. } => total_upper,
    }
}

// Outward rounding encloses the represented numerical amounts only. It never
// converts an evolved profile into an exact physical source declaration.
fn live_total_upper(amounts: &[f64]) -> Result<f64> {
    let mut upper = 0.0_f64;
    for &amount in amounts {
        if !amount.is_finite() || amount < 0.0 {
            return Err(invalid(
                "live molar amounts must remain finite and nonnegative",
            ));
        }
        if amount > 0.0 {
            upper = (upper + amount).next_up();
            if !upper.is_finite() {
                return Err(invalid("the live molar total exceeds numerical capacity"));
            }
        }
    }
    Ok(upper)
}

fn evolve_species(
    problem: &MolarFilmProblem,
    input: &MolarSpeciesInput,
    live_initial: Option<&[f64]>,
    seconds: f64,
    control: &MolarTimeControl,
    remaining: &mut u32,
) -> Result<MolarSpeciesEvolution> {
    let (rates, initial, upper) = match live_initial {
        Some(live) => {
            let (rates, mut upper) = assemble_transport(problem, input)?;
            let total_upper = live_total_upper(live)?;
            upper[0] = receiver_amount_upper(&input.substrate, &input.diffusion, total_upper);
            let last = upper.len() - 1;
            upper[last] = receiver_amount_upper(&input.top, &input.diffusion, total_upper);
            (rates, Cow::Borrowed(live), upper)
        }
        None => {
            let (rates, initial, upper) = assemble(problem, input)?;
            (rates, Cow::Owned(initial), upper)
        }
    };
    let needs_steps = seconds > 0.0
        && initial.iter().any(|n| *n > 0.0)
        && rates
            .forward_s_inv()
            .iter()
            .chain(rates.reverse_s_inv())
            .any(|rate| *rate > 0.0);
    if *remaining == 0 && needs_steps {
        return Err(domain(
            "the molar scenario exhausted its shared attempt budget",
            "Reduce the requested duration or grid; splitting a history does not reset its cumulative numerical work cap.",
        ));
    }
    // Zero-time, empty and immobile species use no attempts. They remain
    // available when another species has used exactly the shared budget.
    let audit = integrate_molar_with_upper_bounds(
        &rates,
        initial.as_ref(),
        seconds,
        &control.with_attempts((*remaining).max(1))?,
        &upper,
    )?;
    *remaining -= audit.attempted_steps();
    Ok(MolarSpeciesEvolution {
        id: input.id.clone(),
        audit,
        cell_volume_m3: numeric(problem.geometry().cell_volume_m3(), "cell volume")?,
        cells: problem.geometry().cells(),
    })
}

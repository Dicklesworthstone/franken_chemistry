//! Physical finite-volume assembly over the selected, sourced film problem.

use std::borrow::Cow;

use fchem_elements::enclosure::rational_enclosure;
use fchem_elements::{Rational, Result};

use super::model::{FilmBoundary, FilmGeometry, FilmProblem, FilmSpecies};
use super::solver::{ChainEvolution, ChainRates, TimeControl, integrate_with_upper_bounds};
use crate::domain;

/// Numerical results for one selected species. The first/last chain nodes are
/// the substrate/top reservoirs; the interior nodes are physical film cells.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesEvolution {
    id: String,
    audit: ChainEvolution,
    cells: usize,
    cell_volume_m3: f64,
}

impl SpeciesEvolution {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn initial_cell_masses_kg(&self) -> &[f64] {
        &self.audit.initial_mass_kg()[1..=self.cells]
    }
    pub fn final_cell_masses_kg(&self) -> &[f64] {
        &self.audit.final_mass_kg()[1..=self.cells]
    }
    pub fn final_cell_concentrations_kg_m3(&self) -> Vec<f64> {
        self.final_cell_masses_kg()
            .iter()
            .map(|mass| mass / self.cell_volume_m3)
            .collect()
    }
    pub fn bulk_mass_kg(&self) -> f64 {
        self.final_cell_masses_kg().iter().sum()
    }
    pub fn substrate_mass_kg(&self) -> f64 {
        self.audit.final_mass_kg()[0]
    }
    pub fn top_mass_kg(&self) -> f64 {
        self.audit.final_mass_kg()[self.cells + 1]
    }
    /// Signed transfer OUT of the film: substrate first, top second. Negative
    /// transfer means entry from a declared reservoir, not a negative amount.
    pub fn face_net_transfers_kg(&self) -> [f64; 2] {
        [
            -self.audit.edge_transfers_kg()[0],
            self.audit.edge_transfers_kg()[self.cells],
        ]
    }
    pub fn audit(&self) -> &ChainEvolution {
        &self.audit
    }
}

/// The selected scenario and numerical evolution, with the complete original
/// input supports retained. These are numerical estimates for explicit point
/// selections, not an enclosure over the original uncertain coefficients.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmEvolution {
    problem: FilmProblem,
    duration_s: Rational,
    control: TimeControl,
    species: Vec<SpeciesEvolution>,
}

impl FilmEvolution {
    pub fn problem(&self) -> &FilmProblem {
        &self.problem
    }
    pub fn duration_s(&self) -> Rational {
        self.duration_s
    }
    pub fn control(&self) -> &TimeControl {
        &self.control
    }
    pub fn species(&self) -> &[SpeciesEvolution] {
        &self.species
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub const fn all_source_uncertainty_propagated(&self) -> bool {
        false
    }
    pub fn kinematic_relative_error_floor(&self) -> Rational {
        self.problem.geometry().kinematics().relative_error_bound()
    }
}

pub(crate) fn numeric(value: Rational, label: &str) -> Result<f64> {
    let result = value.numerator() as f64 / value.denominator() as f64;
    if !result.is_finite() || (result == 0.0 && !value.is_zero()) {
        return Err(domain(
            format!("{label} is outside finite numerical capacity"),
            "Use representable physical scales; the finite-film solver does not round a positive coefficient or amount to zero.",
        ));
    }
    Ok(result)
}

/// Conductance in m³/s, with cell-to-face diffusion and the declared film-side
/// transfer resistance in series. Called only for positive D and h.
pub(super) fn face_conductance(
    geometry: &FilmGeometry,
    d: Rational,
    h: Rational,
) -> Result<Rational> {
    let film_resistance = geometry
        .cell_width_m()
        .checked_div(Rational::integer(2).checked_mul(d)?)?;
    let surface_resistance = Rational::ONE.checked_div(h)?;
    geometry
        .area_m2()
        .checked_div(film_resistance.checked_add(surface_resistance)?)
}

/// Rates (cell -> reservoir, reservoir -> cell), in inverse seconds.
fn face_rates(boundary: &FilmBoundary, geometry: &FilmGeometry, d: Rational) -> Result<(f64, f64)> {
    if d.is_zero() || matches!(boundary, FilmBoundary::Sealed { .. }) {
        return Ok((0.0, 0.0));
    }
    let dx = geometry.cell_width_m();
    let cell_volume = geometry.cell_volume_m3();
    match boundary {
        FilmBoundary::Sealed { .. } => Ok((0.0, 0.0)),
        FilmBoundary::PerfectSink { .. } => {
            let outward = Rational::integer(2)
                .checked_mul(d)?
                .checked_div(dx.checked_mul(dx)?)?;
            Ok((numeric(outward, "perfect-sink rate")?, 0.0))
        }
        FilmBoundary::Evaporating { transfer_m_s, .. } => {
            // Ambient concentration is exactly zero, and escaped mass is a
            // cumulative ledger rather than a finite gas concentration.
            let outward =
                face_conductance(geometry, d, transfer_m_s.selected())?.checked_div(cell_volume)?;
            Ok((numeric(outward, "film-to-vapour evaporation rate")?, 0.0))
        }
        FilmBoundary::Partition {
            volume_m3,
            partition,
            transfer_m_s,
            ..
        } => {
            // g = A / (dx/(2D) + 1/h). K = c_reservoir/c_film, so
            // the receiving capacity in film-equivalent units is K * V_r.
            let conductance = face_conductance(geometry, d, transfer_m_s.selected())?;
            let outward = conductance.checked_div(cell_volume)?;
            let inward = conductance.checked_div(partition.selected().checked_mul(*volume_m3)?)?;
            Ok((
                numeric(outward, "film-to-reservoir rate")?,
                numeric(inward, "reservoir-to-film rate")?,
            ))
        }
    }
}

/// Rates and provider-domain cell caps are properties of the current phase,
/// independent of either the original or the live mass profile. Endpoint caps
/// are supplied separately from the applicable fresh or continuing inventory.
fn assemble_transport(
    problem: &FilmProblem,
    species: &FilmSpecies,
) -> Result<(ChainRates, Vec<f64>)> {
    let geometry = problem.geometry();
    let count = geometry.cells();
    let d = species.selection().diffusivity_m2_s;
    let internal = numeric(
        d.checked_div(
            geometry
                .cell_width_m()
                .checked_mul(geometry.cell_width_m())?,
        )?,
        "interior diffusion rate",
    )?;
    let mut forward = vec![internal; count + 1];
    let mut reverse = vec![internal; count + 1];
    let (outward, inward) = face_rates(&species.selection().substrate, geometry, d)?;
    forward[0] = inward;
    reverse[0] = outward;
    let (outward, inward) = face_rates(&species.selection().top, geometry, d)?;
    forward[count] = outward;
    reverse[count] = inward;
    // The physical problem is checked exactly before conversion. Guard every
    // numerical trial against the provider's full concentration support. The
    // outward conversion here accounts only for representation of its edge;
    // it does not enlarge the original declared physical domain.
    let cell_cap = species
        .diffusion()
        .valid_concentration_kg_m3()
        .hi()
        .checked_mul(geometry.cell_volume_m3())?;
    let upper = vec![rational_enclosure(cell_cap).hi(); count + 2];
    Ok((ChainRates::new(forward, reverse)?, upper))
}

pub(crate) fn assemble(
    problem: &FilmProblem,
    species: &FilmSpecies,
) -> Result<(ChainRates, Vec<f64>, Vec<f64>)> {
    let (rates, mut upper) = assemble_transport(problem, species)?;
    let count = problem.geometry().cells();
    let mut exact_initial = Vec::with_capacity(count + 2);
    exact_initial.push(species.selection().substrate.initial_mass_kg());
    exact_initial.extend_from_slice(species.profile_masses_kg());
    exact_initial.push(species.selection().top.initial_mass_kg());
    let total = exact_initial
        .iter()
        .try_fold(Rational::ZERO, |sum, mass| sum.checked_add(*mass))?;
    let initial = exact_initial
        .into_iter()
        .map(|mass| numeric(mass, "initial species mass"))
        .collect::<Result<Vec<_>>>()?;
    upper[0] = rational_enclosure(total).hi();
    upper[count + 1] = upper[0];
    Ok((rates, initial, upper))
}

fn remaining_control(control: &TimeControl, attempts: u32) -> Result<TimeControl> {
    TimeControl::new(
        control.initial_step_s(),
        control.max_step_s(),
        control.min_step_s(),
        control.relative_tolerance(),
        control.absolute_tolerance_kg(),
        control.mass_balance_relative_tolerance(),
        attempts,
    )
}

/// Outward upper bound on the current numerical chain's total. This does not
/// reinterpret floating solver output as exact physical source data. Rounding
/// each nonnegative addition upward encloses the sum of the represented
/// amounts, including charges introduced after the original declaration.
fn live_total_upper(initial: &[f64]) -> Result<f64> {
    let mut upper = 0.0_f64;
    for &mass in initial {
        if !mass.is_finite() || mass < 0.0 {
            return Err(domain(
                "live film states require finite nonnegative mass in every node",
                "Continue a successfully audited history; invalid numerical states are never converted into new physical inputs.",
            ));
        }
        if mass > 0.0 {
            upper = (upper + mass).next_up();
            if !upper.is_finite() {
                return Err(domain(
                    "the live film mass total exceeds the finite outward numerical domain",
                    "Use representable inventory and receiver-charge scales; no introduced or retained mass is omitted to fit the cap.",
                ));
            }
        }
    }
    Ok(upper)
}

pub(crate) fn evolve_species(
    problem: &FilmProblem,
    species: &FilmSpecies,
    live_initial: Option<&[f64]>,
    seconds: f64,
    control: &TimeControl,
    remaining: &mut u32,
) -> Result<SpeciesEvolution> {
    let (rates, initial, upper) = match live_initial {
        Some(live) => {
            // A phase configuration retains original profiles as provenance.
            // Combining those obsolete profiles with a fresh receiver charge
            // would invent an unused initial state and can overflow exact
            // arithmetic even when the actual live chain is representable.
            let (rates, mut upper) = assemble_transport(problem, species)?;
            let total_upper = live_total_upper(live)?;
            upper[0] = total_upper;
            let last = upper.len() - 1;
            upper[last] = total_upper;
            (rates, Cow::Borrowed(live), upper)
        }
        None => {
            // Fresh evolution keeps the original exact physical-source sum.
            let (rates, initial, upper) = assemble(problem, species)?;
            (rates, Cow::Owned(initial), upper)
        }
    };
    let needs_steps = seconds > 0.0
        && initial.iter().any(|mass| *mass > 0.0)
        && rates
            .forward_s_inv()
            .iter()
            .chain(rates.reverse_s_inv())
            .any(|rate| *rate > 0.0);
    if *remaining == 0 && needs_steps {
        return Err(domain(
            "the shared finite-film integration work budget is exhausted",
            "Reduce the requested time/grid or provide a separately reviewed larger numerical budget.",
        ));
    }
    // Identity cases use no attempts and remain available after another bin
    // has used exactly the budget. A positive-time active solve cannot do so.
    let audit = integrate_with_upper_bounds(
        &rates,
        initial.as_ref(),
        seconds,
        &remaining_control(control, (*remaining).max(1))?,
        &upper,
    )?;
    *remaining = remaining
        .checked_sub(audit.attempted_steps())
        .ok_or_else(|| {
            domain(
                "the numerical work receipt exceeds its allocated budget",
                "Check the requested integration budget.",
            )
        })?;
    Ok(SpeciesEvolution {
        id: species.id().to_owned(),
        audit,
        cells: problem.geometry().cells(),
        cell_volume_m3: numeric(problem.geometry().cell_volume_m3(), "cell volume")?,
    })
}

/// Evolve all selected species without an early-time approximation. Boundary
/// reservoirs are solved in the same conservative system as the film cells.
/// The attempt budget is shared across species, not multiplied by their count.
pub fn evolve(
    problem: &FilmProblem,
    duration_s: Rational,
    control: &TimeControl,
) -> Result<FilmEvolution> {
    if duration_s < Rational::ZERO {
        return Err(domain(
            "finite-film duration cannot be negative",
            "Declare a nonnegative duration in seconds.",
        ));
    }
    let seconds = numeric(duration_s, "evolution duration")?;
    let mut remaining = control.max_attempts();
    let mut results = Vec::with_capacity(problem.species().len());
    for species in problem.species() {
        results.push(evolve_species(
            problem,
            species,
            None,
            seconds,
            control,
            &mut remaining,
        )?);
    }
    Ok(FilmEvolution {
        problem: problem.clone(),
        duration_s,
        control: control.clone(),
        species: results,
    })
}

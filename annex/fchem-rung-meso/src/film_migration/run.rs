//! Physical finite-volume assembly over the selected, sourced film problem.

use std::borrow::Cow;

use fchem_elements::enclosure::rational_enclosure;
use fchem_elements::{Rational, Result};

use super::model::{FilmBoundary, FilmGeometry, FilmProblem, FilmSpecies};
use super::solver::{
    ChainEvolution, ChainRates, TimeControl, attempt_budget_advice, integrate_with_upper_bounds,
    sum, with_attempt_budget_advice,
};
use crate::domain;

/// Maximum Richardson relative transfer error (`(4/3)|q_2N - q_N| / |q_2N|`)
/// for a species to be marked spatially resolved on the declared mesh.
pub const MAX_RESOLVED_RELATIVE_GRID_ERROR: f64 = 0.01;
/// Minimum diffusive penetration length in cells (`sqrt(D * t) / dx`)
/// required alongside the Richardson transfer check to mark a species resolved.
pub const MIN_DIFFUSION_LENGTH_CELLS: f64 = 3.0;

/// Spatial-discretization error estimate from solving one independent species
/// on both `N` and `2N` cells and scaling `|q_2N - q_N|` by `4/3` (second-order
/// finite-volume Richardson estimate). This estimates grid error; it is not a
/// rigorous enclosure or a physical model-error bound.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmGridError {
    refined_cells: usize,
    bulk_kg: f64,
    substrate_kg: f64,
    top_kg: f64,
    face_net_transfers_kg: [f64; 2],
    relative_transfer_error: f64,
    diffusion_length_cells: Option<f64>,
    resolved: bool,
    recommended_cells: Option<usize>,
}

impl FilmGridError {
    pub fn refined_cells(&self) -> usize {
        self.refined_cells
    }
    pub fn bulk_kg(&self) -> f64 {
        self.bulk_kg
    }
    pub fn substrate_kg(&self) -> f64 {
        self.substrate_kg
    }
    pub fn top_kg(&self) -> f64 {
        self.top_kg
    }
    pub fn face_net_transfers_kg(&self) -> [f64; 2] {
        self.face_net_transfers_kg
    }
    pub fn relative_transfer_error(&self) -> f64 {
        self.relative_transfer_error
    }
    pub fn diffusion_length_cells(&self) -> Option<f64> {
        self.diffusion_length_cells
    }
    pub fn resolved(&self) -> bool {
        self.resolved
    }
    pub fn recommended_cells(&self) -> Option<usize> {
        self.recommended_cells
    }
}

/// Numerical results for one selected species. The first/last chain nodes are
/// the substrate/top reservoirs; the interior nodes are physical film cells.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesEvolution {
    id: String,
    audit: ChainEvolution,
    cells: usize,
    cell_volume_m3: f64,
    grid_error: Option<FilmGridError>,
    refined_audit: Option<ChainEvolution>,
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
    pub fn grid_error(&self) -> Option<&FilmGridError> {
        self.grid_error.as_ref()
    }
    pub(crate) fn refined_audit(&self) -> Option<&ChainEvolution> {
        self.refined_audit.as_ref()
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
    pub(crate) fn check_duration(duration_s: Rational) -> Result<()> {
        if duration_s < Rational::ZERO {
            return Err(domain(
                "finite-film duration cannot be negative",
                "Declare a nonnegative duration in seconds.",
            ));
        }
        Ok(())
    }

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
    pub fn grid_resolved(&self) -> bool {
        self.species
            .iter()
            .all(|s| s.grid_error().is_none_or(FilmGridError::resolved))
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
fn assemble_transport_for_geometry(
    geometry: &FilmGeometry,
    species: &FilmSpecies,
    refined: bool,
) -> Result<(ChainRates, Vec<f64>)> {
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
    let rates = if refined {
        ChainRates::new_refined(forward, reverse)?
    } else {
        ChainRates::new(forward, reverse)?
    };
    Ok((rates, upper))
}

fn assemble_transport(
    problem: &FilmProblem,
    species: &FilmSpecies,
) -> Result<(ChainRates, Vec<f64>)> {
    assemble_transport_for_geometry(problem.geometry(), species, false)
}

pub(crate) fn assemble_for_geometry(
    geometry: &FilmGeometry,
    species: &FilmSpecies,
    refined: bool,
) -> Result<(ChainRates, Vec<f64>, Vec<f64>)> {
    let (rates, mut upper) = assemble_transport_for_geometry(geometry, species, refined)?;
    let count = geometry.cells();
    let mut exact_initial = Vec::with_capacity(count + 2);
    exact_initial.push(species.selection().substrate.initial_mass_kg());
    if refined {
        let two = Rational::integer(2);
        for mass in species.profile_masses_kg() {
            let half = mass.checked_div(two)?;
            exact_initial.push(half);
            exact_initial.push(half);
        }
    } else {
        exact_initial.extend_from_slice(species.profile_masses_kg());
    }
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

pub(crate) fn assemble(
    problem: &FilmProblem,
    species: &FilmSpecies,
) -> Result<(ChainRates, Vec<f64>, Vec<f64>)> {
    assemble_for_geometry(problem.geometry(), species, false)
}

fn refined_diagnostic_control(control: &TimeControl) -> Result<TimeControl> {
    let min_step = control
        .min_step_s()
        .min(1.0e-12)
        .min(control.initial_step_s());
    TimeControl::new(
        control.initial_step_s(),
        control.max_step_s(),
        min_step,
        control.relative_tolerance(),
        control.absolute_tolerance_kg(),
        control.mass_balance_relative_tolerance(),
        100_000,
    )
}

pub(crate) fn evolve_species_refined(
    refined_geometry: &FilmGeometry,
    species: &FilmSpecies,
    live_initial: Option<&[f64]>,
    seconds: f64,
    control: &TimeControl,
) -> Result<ChainEvolution> {
    let (rates, initial, upper) = match live_initial {
        Some(live) => {
            let (rates, mut upper) =
                assemble_transport_for_geometry(refined_geometry, species, true)?;
            let total_upper = live_total_upper(live)?;
            upper[0] = total_upper;
            let last = upper.len() - 1;
            upper[last] = total_upper;
            (rates, Cow::Borrowed(live), upper)
        }
        None => {
            let (rates, initial, upper) = assemble_for_geometry(refined_geometry, species, true)?;
            (rates, Cow::Owned(initial), upper)
        }
    };
    let diagnostic_control = refined_diagnostic_control(control)?;
    integrate_with_upper_bounds(
        &rates,
        initial.as_ref(),
        seconds,
        &diagnostic_control,
        &upper,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_grid_error(
    geometry: &FilmGeometry,
    refined_cells: usize,
    coarse_bulk_kg: f64,
    refined_bulk_kg: f64,
    coarse_substrate_kg: f64,
    refined_substrate_kg: f64,
    coarse_top_kg: f64,
    refined_top_kg: f64,
    coarse_transfers_kg: [f64; 2],
    refined_transfers_kg: [f64; 2],
    extra_compartment_diff_kg: f64,
    epoch_transfer_scale_kg: f64,
    extra_compartment_scale_kg: f64,
    min_dt_d_m2: Option<f64>,
    inactive_hint: bool,
) -> Result<FilmGridError> {
    let richardson = |a: f64, b: f64| (4.0 / 3.0) * (b - a).abs();
    let bulk_kg = richardson(coarse_bulk_kg, refined_bulk_kg);
    let substrate_kg = richardson(coarse_substrate_kg, refined_substrate_kg);
    let top_kg = richardson(coarse_top_kg, refined_top_kg);
    let face_net_transfers_kg = [
        richardson(coarse_transfers_kg[0], refined_transfers_kg[0]),
        richardson(coarse_transfers_kg[1], refined_transfers_kg[1]),
    ];
    let err_transfer = face_net_transfers_kg[0]
        .max(face_net_transfers_kg[1])
        .max((4.0 / 3.0) * extra_compartment_diff_kg);
    let primary_scale = refined_transfers_kg[0]
        .abs()
        .max(refined_transfers_kg[1].abs())
        .max(epoch_transfer_scale_kg);
    let scale = if primary_scale > 0.0 {
        primary_scale
    } else {
        extra_compartment_scale_kg
    };
    let relative_transfer_error = if scale > 0.0 {
        err_transfer / scale
    } else if err_transfer == 0.0 {
        0.0
    } else {
        1.0
    };
    let dx_m = numeric(geometry.cell_width_m(), "cell width")?;
    let thickness_m = numeric(geometry.thickness_m(), "film thickness")?;
    let diffusion_length_cells = min_dt_d_m2.and_then(|dt_d| {
        if dt_d > 0.0 {
            let len = dt_d.sqrt() / dx_m;
            len.is_finite().then_some(len)
        } else {
            None
        }
    });
    let inactive = inactive_hint
        || (err_transfer == 0.0 && bulk_kg == 0.0 && substrate_kg == 0.0 && top_kg == 0.0);
    let length_ok = diffusion_length_cells.is_none_or(|len| len >= MIN_DIFFUSION_LENGTH_CELLS);
    let resolved =
        inactive || (relative_transfer_error <= MAX_RESOLVED_RELATIVE_GRID_ERROR && length_ok);
    let recommended_cells = if resolved {
        None
    } else {
        let by_length = match min_dt_d_m2 {
            Some(dt_d) if dt_d > 0.0 => {
                let needed = (MIN_DIFFUSION_LENGTH_CELLS * thickness_m / dt_d.sqrt()).ceil();
                if needed.is_finite() && needed > 0.0 && needed < (usize::MAX as f64) {
                    needed as usize
                } else {
                    usize::MAX
                }
            }
            _ => geometry.cells(),
        };
        let by_error = if relative_transfer_error > MAX_RESOLVED_RELATIVE_GRID_ERROR {
            let needed = ((geometry.cells() as f64)
                * (relative_transfer_error / MAX_RESOLVED_RELATIVE_GRID_ERROR).sqrt())
            .ceil();
            if needed.is_finite() && needed > 0.0 && needed < (usize::MAX as f64) {
                needed as usize
            } else {
                usize::MAX
            }
        } else {
            geometry.cells()
        };
        Some(
            by_length
                .max(by_error)
                .max(geometry.cells().saturating_add(1)),
        )
    };
    Ok(FilmGridError {
        refined_cells,
        bulk_kg,
        substrate_kg,
        top_kg,
        face_net_transfers_kg,
        relative_transfer_error,
        diffusion_length_cells,
        resolved,
        recommended_cells,
    })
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
            &attempt_budget_advice(control.max_attempts()),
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
    )
    .map_err(|error| with_attempt_budget_advice(error, control.max_attempts()))?;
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
        grid_error: None,
        refined_audit: None,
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
    FilmEvolution::check_duration(duration_s)?;
    let seconds = numeric(duration_s, "evolution duration")?;
    let refined_geometry = problem.geometry().refined_double()?;
    let refined_cells = refined_geometry.cells();
    let mut remaining = control.max_attempts();
    let mut results = Vec::with_capacity(problem.species().len());
    for species in problem.species() {
        let mut coarse = evolve_species(problem, species, None, seconds, control, &mut remaining)?;
        let refined = evolve_species_refined(&refined_geometry, species, None, seconds, control)?;
        let refined_bulk = sum(refined.final_mass_kg()[1..=refined_cells].iter().copied());
        let refined_sub = refined.final_mass_kg()[0];
        let refined_top = refined.final_mass_kg()[refined_cells + 1];
        let refined_transfers = [
            -refined.edge_transfers_kg()[0],
            refined.edge_transfers_kg()[refined_cells],
        ];
        let d_m2_s = numeric(species.selection().diffusivity_m2_s, "species diffusivity")?;
        let min_dt_d = (d_m2_s > 0.0 && seconds > 0.0).then_some(d_m2_s * seconds);
        let grid_error = compute_grid_error(
            problem.geometry(),
            refined_cells,
            sum(coarse.final_cell_masses_kg().iter().copied()),
            refined_bulk,
            coarse.substrate_mass_kg(),
            refined_sub,
            coarse.top_mass_kg(),
            refined_top,
            coarse.face_net_transfers_kg(),
            refined_transfers,
            0.0,
            0.0,
            0.0,
            min_dt_d,
            seconds == 0.0 || d_m2_s == 0.0,
        )?;
        coarse.grid_error = Some(grid_error);
        coarse.refined_audit = Some(refined);
        results.push(coarse);
    }
    Ok(FilmEvolution {
        problem: problem.clone(),
        duration_s,
        control: control.clone(),
        species: results,
    })
}

//! Sequential film evolution, receiver replacement and exposure-boundary changes.
//!
//! Film profiles and receiver charges persist between segments. Replacement
//! removes a declared fraction of a well-mixed receiver and supplies the same
//! volume of species-free carrier; it does not erase the film boundary cell or
//! declare a desorption/tack law. Removed material remains in a per-face ledger.

use std::collections::BTreeMap;

use fchem_elements::{Rational, Result};

use super::model::{
    FilmBoundary, FilmGeometry, FilmProblem, FilmReservoir, RetainedBoundaryConditions,
    TransportPhase,
};
use super::run::{
    FilmEvolution, FilmGridError, SpeciesEvolution, assemble, assemble_for_geometry,
    compute_grid_error, evolve_species, evolve_species_refined, numeric,
};
use super::solver::{
    BALANCE_ADVICE, ChainEvolution, CompensatedSum, TimeControl, attempt_budget_advice, sum,
    with_attempt_budget_advice,
};
use crate::domain;
use crate::migration::{Face, text_present};

const MAX_HISTORY_EVENTS: usize = 128;
const MAX_HISTORY_ATTEMPTS: u32 = 100_000;

/// Current compartments plus the full original species ledger.
#[derive(Clone, Debug, PartialEq)]
pub struct HistorySpecies {
    id: String,
    original_mass_kg: Vec<f64>,
    current_mass_kg: Vec<f64>,
    edge_transfers_kg: Vec<CompensatedSum>,
    wiped_by_face_kg: [CompensatedSum; 2],
    retired_by_face_kg: [CompensatedSum; 2],
    introduced_by_face_kg: [CompensatedSum; 2],
    initial_accounted_mass_kg: f64,
    grid_error: FilmGridError,
}

/// Dimensionless face operator in diffusive-time coordinates `tau = integral(D dt)`
/// for positive `D`. Two consecutive active segments share one diffusive epoch iff
/// both faces preserve this operator (so no new surface jump or Biot-number kink forms).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaceRegime {
    Sealed,
    PerfectSink,
    Evaporating {
        transfer_m_s: Rational,
        diffusivity_m2_s: Rational,
    },
    Partition {
        volume_m3: Rational,
        partition: Rational,
        transfer_m_s: Rational,
        diffusivity_m2_s: Rational,
    },
}

fn same_transfer_ratio(h1: Rational, d1: Rational, h2: Rational, d2: Rational) -> bool {
    if d1 == d2 {
        return h1 == h2;
    }
    match (h1.checked_div(d1), h2.checked_div(d2)) {
        (Ok(r1), Ok(r2)) => r1 == r2,
        // Fail closed (start a fresh epoch) if exact ratio arithmetic overflows.
        _ => false,
    }
}

impl FaceRegime {
    fn from_boundary(boundary: &FilmBoundary, diffusivity_m2_s: Rational) -> Self {
        match boundary {
            FilmBoundary::Sealed { .. } => Self::Sealed,
            FilmBoundary::PerfectSink { .. } => Self::PerfectSink,
            FilmBoundary::Evaporating { transfer_m_s, .. } => Self::Evaporating {
                transfer_m_s: transfer_m_s.selected(),
                diffusivity_m2_s,
            },
            FilmBoundary::Partition {
                volume_m3,
                partition,
                transfer_m_s,
                ..
            } => Self::Partition {
                volume_m3: *volume_m3,
                partition: partition.selected(),
                transfer_m_s: transfer_m_s.selected(),
                diffusivity_m2_s,
            },
        }
    }

    fn same_operator(self, other: Self) -> bool {
        match (self, other) {
            (Self::Sealed, Self::Sealed) | (Self::PerfectSink, Self::PerfectSink) => true,
            (
                Self::Evaporating {
                    transfer_m_s: h1,
                    diffusivity_m2_s: d1,
                },
                Self::Evaporating {
                    transfer_m_s: h2,
                    diffusivity_m2_s: d2,
                },
            ) => same_transfer_ratio(h1, d1, h2, d2),
            (
                Self::Partition {
                    volume_m3: v1,
                    partition: k1,
                    transfer_m_s: h1,
                    diffusivity_m2_s: d1,
                },
                Self::Partition {
                    volume_m3: v2,
                    partition: k2,
                    transfer_m_s: h2,
                    diffusivity_m2_s: d2,
                },
            ) => v1 == v2 && k1 == k2 && same_transfer_ratio(h1, d1, h2, d2),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct RefinedHistorySpecies {
    current_mass_kg: Vec<f64>,
    edge_transfers_kg: Vec<CompensatedSum>,
    wiped_by_face_kg: [CompensatedSum; 2],
    retired_by_face_kg: [CompensatedSum; 2],
    introduced_by_face_kg: [CompensatedSum; 2],
    epoch_dt_d_m2: f64,
    min_epoch_dt_d_m2: Option<f64>,
    epoch_regime: Option<[FaceRegime; 2]>,
    epoch_coarse_face_transfers_kg: [CompensatedSum; 2],
    epoch_refined_face_transfers_kg: [CompensatedSum; 2],
    max_completed_epoch_transfer_diff_kg: f64,
    max_completed_epoch_transfer_kg: f64,
}

impl RefinedHistorySpecies {
    fn bulk_mass_kg(&self) -> f64 {
        sum(self.current_mass_kg[1..self.current_mass_kg.len() - 1]
            .iter()
            .copied())
    }
    fn substrate_mass_kg(&self) -> f64 {
        self.current_mass_kg[0]
    }
    fn top_mass_kg(&self) -> f64 {
        self.current_mass_kg[self.current_mass_kg.len() - 1]
    }
    fn wiped_mass_kg(&self) -> f64 {
        sum(self.wiped_by_face_kg.map(CompensatedSum::value))
    }
    fn retired_mass_kg(&self) -> f64 {
        sum(self.retired_by_face_kg.map(CompensatedSum::value))
    }
    fn face_net_transfers_kg(&self) -> [f64; 2] {
        [
            -self.edge_transfers_kg[0].value(),
            self.edge_transfers_kg[self.edge_transfers_kg.len() - 1].value(),
        ]
    }
    fn current_epoch_transfer_metrics(&self) -> (f64, f64) {
        let mut max_diff = 0.0_f64;
        let mut max_scale = 0.0_f64;
        for face in 0..2 {
            let coarse = self.epoch_coarse_face_transfers_kg[face].value();
            let refined = self.epoch_refined_face_transfers_kg[face].value();
            max_diff = max_diff.max((refined - coarse).abs());
            max_scale = max_scale.max(refined.abs());
        }
        (max_diff, max_scale)
    }
    fn epoch_transfer_metrics(&self) -> (f64, f64) {
        let (current_diff, current_scale) = self.current_epoch_transfer_metrics();
        (
            self.max_completed_epoch_transfer_diff_kg.max(current_diff),
            self.max_completed_epoch_transfer_kg.max(current_scale),
        )
    }
    fn finalize_epoch(&mut self) {
        if self.epoch_dt_d_m2 > 0.0 {
            self.min_epoch_dt_d_m2 = Some(
                self.min_epoch_dt_d_m2
                    .map_or(self.epoch_dt_d_m2, |prev| prev.min(self.epoch_dt_d_m2)),
            );
            self.epoch_dt_d_m2 = 0.0;
        }
        let (epoch_diff, epoch_scale) = self.current_epoch_transfer_metrics();
        self.max_completed_epoch_transfer_diff_kg =
            self.max_completed_epoch_transfer_diff_kg.max(epoch_diff);
        self.max_completed_epoch_transfer_kg =
            self.max_completed_epoch_transfer_kg.max(epoch_scale);
        self.epoch_coarse_face_transfers_kg = [CompensatedSum::default(); 2];
        self.epoch_refined_face_transfers_kg = [CompensatedSum::default(); 2];
        self.epoch_regime = None;
    }
    fn min_dt_d_m2(&self) -> Option<f64> {
        let current = (self.epoch_dt_d_m2 > 0.0).then_some(self.epoch_dt_d_m2);
        match (self.min_epoch_dt_d_m2, current) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }
}

impl HistorySpecies {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn grid_error(&self) -> &FilmGridError {
        &self.grid_error
    }
    pub fn cell_masses_kg(&self) -> &[f64] {
        &self.current_mass_kg[1..self.current_mass_kg.len() - 1]
    }
    pub fn substrate_mass_kg(&self) -> f64 {
        self.current_mass_kg[0]
    }
    pub fn top_mass_kg(&self) -> f64 {
        self.current_mass_kg[self.current_mass_kg.len() - 1]
    }
    pub fn wiped_by_face_kg(&self) -> [f64; 2] {
        self.wiped_by_face_kg.map(CompensatedSum::value)
    }
    pub fn wiped_mass_kg(&self) -> f64 {
        sum(self.wiped_by_face_kg())
    }
    /// Material detached/collected when an old boundary is replaced. Its
    /// original receiver role is retained in the boundary-change receipt.
    pub fn retired_by_face_kg(&self) -> [f64; 2] {
        self.retired_by_face_kg.map(CompensatedSum::value)
    }
    pub fn retired_mass_kg(&self) -> f64 {
        sum(self.retired_by_face_kg())
    }
    /// Explicit new charges brought in by boundary changes, excluding the
    /// original problem's receiver charges. This is not a film-interface flux.
    pub fn introduced_by_face_kg(&self) -> [f64; 2] {
        self.introduced_by_face_kg.map(CompensatedSum::value)
    }
    pub fn introduced_mass_kg(&self) -> f64 {
        sum(self.introduced_by_face_kg())
    }
    pub fn initial_accounted_mass_kg(&self) -> f64 {
        self.initial_accounted_mass_kg
    }
    pub fn expected_accounted_mass_kg(&self) -> f64 {
        sum(std::iter::once(self.initial_accounted_mass_kg).chain(self.introduced_by_face_kg()))
    }
    pub fn accounted_mass_kg(&self) -> f64 {
        sum(self
            .current_mass_kg
            .iter()
            .copied()
            .chain(self.wiped_by_face_kg())
            .chain(self.retired_by_face_kg()))
    }
    /// Signed cumulative transfer out of the film, substrate then top.
    /// Wiping a receiver does not itself contribute a film-interface flux.
    pub fn face_net_transfers_kg(&self) -> [f64; 2] {
        [
            -self.edge_transfers_kg[0].value(),
            self.edge_transfers_kg[self.edge_transfers_kg.len() - 1].value(),
        ]
    }
    pub fn mass_balance_relative_error(&self) -> f64 {
        let expected = self.expected_accounted_mass_kg();
        if expected == 0.0 {
            return if self.accounted_mass_kg() == 0.0 {
                0.0
            } else {
                f64::INFINITY
            };
        }
        (self.accounted_mass_kg() - expected).abs() / expected
    }
    fn node_balance_relative_error(&self) -> f64 {
        let total = self.expected_accounted_mass_kg();
        if total == 0.0 {
            return self.mass_balance_relative_error();
        }
        (0..self.current_mass_kg.len())
            .map(|node| {
                let incoming = if node > 0 {
                    self.edge_transfers_kg[node - 1].value()
                } else {
                    0.0
                };
                let outgoing = self
                    .edge_transfers_kg
                    .get(node)
                    .copied()
                    .unwrap_or_default()
                    .value();
                let wiped = if node == 0 {
                    self.wiped_by_face_kg[0].value()
                } else if node == self.current_mass_kg.len() - 1 {
                    self.wiped_by_face_kg[1].value()
                } else {
                    0.0
                };
                let (retired, introduced) = if node == 0 {
                    (
                        self.retired_by_face_kg[0].value(),
                        self.introduced_by_face_kg[0].value(),
                    )
                } else if node == self.current_mass_kg.len() - 1 {
                    (
                        self.retired_by_face_kg[1].value(),
                        self.introduced_by_face_kg[1].value(),
                    )
                } else {
                    (0.0, 0.0)
                };
                let residual = sum([
                    self.current_mass_kg[node] / total,
                    -self.original_mass_kg[node] / total,
                    -incoming / total,
                    outgoing / total,
                    wiped / total,
                    retired / total,
                    -introduced / total,
                ])
                .abs();
                if residual.is_finite() {
                    residual
                } else {
                    f64::INFINITY
                }
            })
            .fold(0.0, f64::max)
    }
}

/// An instantaneous change of contacting environment at one physical face.
/// Every old boundary inventory is retained as retired material, including
/// previously collected sink/vapour mass. New charges are separately sourced.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryChange {
    time_s: Rational,
    face: Face,
    source: String,
    previous_boundaries: BTreeMap<String, FilmBoundary>,
    boundaries: BTreeMap<String, FilmBoundary>,
    retired_by_species_kg: BTreeMap<String, f64>,
    introduced_by_species_kg: BTreeMap<String, f64>,
}

impl BoundaryChange {
    pub fn time_s(&self) -> Rational {
        self.time_s
    }
    pub fn face(&self) -> Face {
        self.face
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn previous_boundaries(&self) -> &BTreeMap<String, FilmBoundary> {
        &self.previous_boundaries
    }
    pub fn boundaries(&self) -> &BTreeMap<String, FilmBoundary> {
        &self.boundaries
    }
    pub fn retired_by_species_kg(&self) -> &BTreeMap<String, f64> {
        &self.retired_by_species_kg
    }
    pub fn introduced_by_species_kg(&self) -> &BTreeMap<String, f64> {
        &self.introduced_by_species_kg
    }
}

/// A sourced uniform-temperature/interface-coefficient change on retained
/// physical compartments. No amount is transferred, removed, or introduced.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionsChange {
    time_s: Rational,
    previous_temperature_k: Rational,
    temperature_k: Rational,
    source: String,
    fixed_geometry_premise: String,
    previous_boundaries: BTreeMap<String, [FilmBoundary; 2]>,
    boundaries: BTreeMap<String, [FilmBoundary; 2]>,
    previous_transport: Option<BTreeMap<String, TransportPhase>>,
    transport: Option<BTreeMap<String, TransportPhase>>,
}

impl ConditionsChange {
    pub fn time_s(&self) -> Rational {
        self.time_s
    }
    pub fn previous_temperature_k(&self) -> Rational {
        self.previous_temperature_k
    }
    pub fn temperature_k(&self) -> Rational {
        self.temperature_k
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn fixed_geometry_premise(&self) -> &str {
        &self.fixed_geometry_premise
    }
    /// Boundary order is substrate, then top. Initial-charge fields remain
    /// historical declarations; actual receiver amounts are retained live.
    pub fn previous_boundaries(&self) -> &BTreeMap<String, [FilmBoundary; 2]> {
        &self.previous_boundaries
    }
    pub fn boundaries(&self) -> &BTreeMap<String, [FilmBoundary; 2]> {
        &self.boundaries
    }
    /// Present only for an explicitly declared transport-phase change.
    pub fn previous_transport(&self) -> Option<&BTreeMap<String, TransportPhase>> {
        self.previous_transport.as_ref()
    }
    pub fn transport(&self) -> Option<&BTreeMap<String, TransportPhase>> {
        self.transport.as_ref()
    }
}

/// A completed temporal segment, retaining its controls and per-species audits.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmAdvance {
    start_time_s: Rational,
    duration_s: Rational,
    control: TimeControl,
    species: Vec<SpeciesEvolution>,
}
impl FilmAdvance {
    pub fn start_time_s(&self) -> Rational {
        self.start_time_s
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
}

/// A sourced, instantaneous clean-carrier replacement at one physical face.
#[derive(Clone, Debug, PartialEq)]
pub struct ReceiverReplacement {
    time_s: Rational,
    face: Face,
    fraction: Rational,
    source: String,
    removed_by_species_kg: BTreeMap<String, f64>,
}
impl ReceiverReplacement {
    pub fn time_s(&self) -> Rational {
        self.time_s
    }
    pub fn face(&self) -> Face {
        self.face
    }
    pub fn fraction(&self) -> Rational {
        self.fraction
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn removed_by_species_kg(&self) -> &BTreeMap<String, f64> {
        &self.removed_by_species_kg
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FilmEvent {
    Advance(FilmAdvance),
    ReceiverReplacement(ReceiverReplacement),
    BoundaryChange(BoundaryChange),
    ConditionsChange(ConditionsChange),
}

/// Immutable history on the original fixed mesh and sourced constant diffusion.
/// Each successful action returns the complete new state; refusal leaves the
/// caller's prior state intact. New boundary charges are explicit; no reaction,
/// refill composition or diffusion law is inferred.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmHistory {
    problem: FilmProblem,
    active_problem: FilmProblem,
    refined_geometry: FilmGeometry,
    elapsed_s: Rational,
    species: Vec<HistorySpecies>,
    refined_species: Vec<RefinedHistorySpecies>,
    events: Vec<FilmEvent>,
    attempted_steps: u32,
    mass_balance_relative_tolerance: f64,
    max_mass_balance_relative_error: f64,
    max_node_balance_relative_error: f64,
}

impl FilmHistory {
    pub fn new(problem: &FilmProblem) -> Result<Self> {
        let refined_geometry = problem.geometry().refined_double()?;
        let refined_cells = refined_geometry.cells();
        let mut species = Vec::with_capacity(problem.species().len());
        let mut refined_species = Vec::with_capacity(problem.species().len());
        for decl in problem.species() {
            let (_, initial, _) = assemble(problem, decl)?;
            let (_, refined_initial, _) = assemble_for_geometry(&refined_geometry, decl, true)?;
            let grid_error = compute_grid_error(
                problem.geometry(),
                refined_cells,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                [0.0, 0.0],
                [0.0, 0.0],
                0.0,
                0.0,
                0.0,
                None,
                true,
            )?;
            species.push(HistorySpecies {
                id: decl.id().to_owned(),
                original_mass_kg: initial.clone(),
                initial_accounted_mass_kg: sum(initial.iter().copied()),
                edge_transfers_kg: vec![CompensatedSum::default(); initial.len() - 1],
                current_mass_kg: initial,
                wiped_by_face_kg: [CompensatedSum::default(); 2],
                retired_by_face_kg: [CompensatedSum::default(); 2],
                introduced_by_face_kg: [CompensatedSum::default(); 2],
                grid_error,
            });
            refined_species.push(RefinedHistorySpecies {
                edge_transfers_kg: vec![CompensatedSum::default(); refined_initial.len() - 1],
                current_mass_kg: refined_initial,
                wiped_by_face_kg: [CompensatedSum::default(); 2],
                retired_by_face_kg: [CompensatedSum::default(); 2],
                introduced_by_face_kg: [CompensatedSum::default(); 2],
                epoch_dt_d_m2: 0.0,
                min_epoch_dt_d_m2: None,
                epoch_regime: None,
                epoch_coarse_face_transfers_kg: [CompensatedSum::default(); 2],
                epoch_refined_face_transfers_kg: [CompensatedSum::default(); 2],
                max_completed_epoch_transfer_diff_kg: 0.0,
                max_completed_epoch_transfer_kg: 0.0,
            });
        }
        Ok(Self {
            problem: problem.clone(),
            active_problem: problem.clone(),
            refined_geometry,
            elapsed_s: Rational::ZERO,
            species,
            refined_species,
            events: vec![],
            attempted_steps: 0,
            mass_balance_relative_tolerance: 1.0e-12,
            max_mass_balance_relative_error: 0.0,
            max_node_balance_relative_error: 0.0,
        })
    }

    /// Continue an already completed run without solving it again or resetting
    /// its reservoirs, profile, initial-source declaration or numerical audit.
    pub fn from_evolution(evolution: &FilmEvolution) -> Result<Self> {
        let mut result = Self::new(evolution.problem())?;
        result.mass_balance_relative_tolerance =
            evolution.control().mass_balance_relative_tolerance();
        let seconds = numeric(evolution.duration_s(), "initial evolution duration")?;
        let mut refined_results = Vec::with_capacity(evolution.species().len());
        for (species_result, decl) in evolution
            .species()
            .iter()
            .zip(evolution.problem().species())
        {
            let refined = match species_result.refined_audit() {
                Some(audit) => audit.clone(),
                None => evolve_species_refined(
                    &result.refined_geometry,
                    decl,
                    None,
                    seconds,
                    evolution.control(),
                )?,
            };
            refined_results.push(refined);
        }
        result.accept_advance(
            evolution.duration_s(),
            evolution.control(),
            evolution.species().to_vec(),
            refined_results,
        )?;
        Ok(result)
    }

    pub fn grid_resolved(&self) -> bool {
        self.species
            .iter()
            .all(|species| species.grid_error().resolved())
    }

    pub fn problem(&self) -> &FilmProblem {
        &self.problem
    }
    /// The latest temperature and boundary configuration; the original input remains in
    /// `problem()`. Its original profile is never used to reset live masses.
    pub fn active_problem(&self) -> &FilmProblem {
        &self.active_problem
    }
    pub fn elapsed_s(&self) -> Rational {
        self.elapsed_s
    }
    pub fn species(&self) -> &[HistorySpecies] {
        &self.species
    }
    pub fn events(&self) -> &[FilmEvent] {
        &self.events
    }
    pub fn attempted_steps(&self) -> u32 {
        self.attempted_steps
    }
    pub fn max_mass_balance_relative_error(&self) -> f64 {
        self.max_mass_balance_relative_error
    }
    pub fn max_node_balance_relative_error(&self) -> f64 {
        self.max_node_balance_relative_error
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    fn check_event_budget(&self) -> Result<()> {
        Self::check_next_event(self.events.len())
    }

    pub(crate) fn check_next_event(previous: usize) -> Result<()> {
        if previous >= MAX_HISTORY_EVENTS {
            return Err(domain(
                "the finite-film history has reached its 128-event work cap",
                "Use a separately reviewed history size; an event is never silently discarded.",
            ));
        }
        Ok(())
    }

    pub fn advance(&self, duration_s: Rational, control: &TimeControl) -> Result<Self> {
        self.advance_with_attempt_budget(duration_s, control, control.max_attempts())
    }

    /// Apply one attempt limit across the whole history, including any imported
    /// initial evolution. Other controls remain unchanged. Zero-work identity
    /// cases remain available at an exhausted budget; active solves refuse.
    pub fn advance_with_cumulative_budget(
        &self,
        duration_s: Rational,
        control: &TimeControl,
    ) -> Result<Self> {
        let remaining = control.max_attempts().checked_sub(self.attempted_steps).ok_or_else(|| {
            domain(
                "the history has already exceeded the requested cumulative attempt budget",
                "Retain a total budget that covers the recorded work; existing attempts cannot be discarded or reset.",
            )
        })?;
        self.advance_with_attempt_budget(duration_s, control, remaining)
    }

    pub(crate) fn check_advance(duration_s: Rational) -> Result<()> {
        if duration_s < Rational::ZERO {
            return Err(domain(
                "a film history cannot advance by negative time",
                "Supply a nonnegative duration for the next segment.",
            ));
        }
        Ok(())
    }

    fn advance_with_attempt_budget(
        &self,
        duration_s: Rational,
        control: &TimeControl,
        attempt_budget: u32,
    ) -> Result<Self> {
        self.check_event_budget()?;
        Self::check_advance(duration_s)?;
        self.elapsed_s.checked_add(duration_s)?;
        let seconds = numeric(duration_s, "history segment duration")?;
        let mut remaining = attempt_budget.min(MAX_HISTORY_ATTEMPTS - self.attempted_steps);
        let advice_cap = self.attempted_steps.saturating_add(remaining);
        let mut results = Vec::with_capacity(self.species.len());
        for (declaration, state) in self.active_problem.species().iter().zip(&self.species) {
            results.push(
                evolve_species(
                    &self.active_problem,
                    declaration,
                    Some(&state.current_mass_kg),
                    seconds,
                    control,
                    &mut remaining,
                )
                .map_err(|error| with_attempt_budget_advice(error, advice_cap))?,
            );
        }
        let mut refined_results = Vec::with_capacity(self.species.len());
        for (declaration, refined_state) in self
            .active_problem
            .species()
            .iter()
            .zip(&self.refined_species)
        {
            refined_results.push(evolve_species_refined(
                &self.refined_geometry,
                declaration,
                Some(&refined_state.current_mass_kg),
                seconds,
                control,
            )?);
        }
        let mut next = self.clone();
        next.mass_balance_relative_tolerance = next
            .mass_balance_relative_tolerance
            .min(control.mass_balance_relative_tolerance());
        next.accept_advance(duration_s, control, results, refined_results)?;
        Ok(next)
    }

    fn refresh_grid_errors(&mut self) -> Result<()> {
        let geometry = self.active_problem.geometry();
        let refined_cells = self.refined_geometry.cells();
        for (state, refined) in self.species.iter_mut().zip(&self.refined_species) {
            let (epoch_diff, epoch_scale) = refined.epoch_transfer_metrics();
            let coarse_wiped = state.wiped_by_face_kg();
            let refined_wiped = refined.wiped_by_face_kg.map(CompensatedSum::value);
            let coarse_retired = state.retired_by_face_kg();
            let refined_retired = refined.retired_by_face_kg.map(CompensatedSum::value);
            let extra_diff = (refined.wiped_mass_kg() - state.wiped_mass_kg())
                .abs()
                .max((refined_wiped[0] - coarse_wiped[0]).abs())
                .max((refined_wiped[1] - coarse_wiped[1]).abs())
                .max((refined.retired_mass_kg() - state.retired_mass_kg()).abs())
                .max((refined_retired[0] - coarse_retired[0]).abs())
                .max((refined_retired[1] - coarse_retired[1]).abs())
                .max((refined.top_mass_kg() - state.top_mass_kg()).abs())
                .max((refined.substrate_mass_kg() - state.substrate_mass_kg()).abs())
                .max(epoch_diff);
            let extra_scale = refined
                .wiped_mass_kg()
                .max(refined.retired_mass_kg())
                .max(refined.top_mass_kg())
                .max(refined.substrate_mass_kg());
            let min_dt_d = refined.min_dt_d_m2();
            state.grid_error = compute_grid_error(
                geometry,
                refined_cells,
                sum(state.cell_masses_kg().iter().copied()),
                refined.bulk_mass_kg(),
                state.substrate_mass_kg(),
                refined.substrate_mass_kg(),
                state.top_mass_kg(),
                refined.top_mass_kg(),
                state.face_net_transfers_kg(),
                refined.face_net_transfers_kg(),
                extra_diff,
                epoch_scale,
                extra_scale,
                min_dt_d,
                min_dt_d.is_none(),
            )?;
        }
        Ok(())
    }

    fn accept_advance(
        &mut self,
        duration_s: Rational,
        control: &TimeControl,
        results: Vec<SpeciesEvolution>,
        refined_results: Vec<ChainEvolution>,
    ) -> Result<()> {
        self.check_event_budget()?;
        let seconds = numeric(duration_s, "history segment duration")?;
        for (((state, refined_state), (result, refined_audit)), decl) in self
            .species
            .iter_mut()
            .zip(&mut self.refined_species)
            .zip(results.iter().zip(&refined_results))
            .zip(self.active_problem.species())
        {
            let audit = result.audit();
            if result.id() != state.id || audit.initial_mass_kg() != state.current_mass_kg {
                return Err(domain(
                    "a segment does not continue the live species ledger",
                    "Continue the same history without replacing its original inventory or receiver charge.",
                ));
            }
            let expected = state.expected_accounted_mass_kg();
            let scale = if expected == 0.0 {
                0.0
            } else {
                sum(state.current_mass_kg.iter().copied()) / expected
            };
            // Retain a conservative residual diagnostic for the intermediate
            // accepted states too: original-ledger residual before this segment
            // plus its worst segment residual scaled to the original mass basis.
            self.max_mass_balance_relative_error = self.max_mass_balance_relative_error.max(
                state.mass_balance_relative_error()
                    + scale * audit.max_mass_balance_relative_error(),
            );
            self.max_node_balance_relative_error = self.max_node_balance_relative_error.max(
                state.node_balance_relative_error()
                    + scale * audit.max_node_balance_relative_error(),
            );
            let d_m2_s = numeric(decl.selection().diffusivity_m2_s, "species diffusivity")?;
            let dt_d = d_m2_s * seconds;
            let active_regime = (dt_d > 0.0).then(|| {
                let d_exact = decl.selection().diffusivity_m2_s;
                [
                    FaceRegime::from_boundary(&decl.selection().substrate, d_exact),
                    FaceRegime::from_boundary(&decl.selection().top, d_exact),
                ]
            });
            if let Some(regime) = active_regime
                && refined_state.epoch_regime.is_some_and(|prev| {
                    !prev[0].same_operator(regime[0]) || !prev[1].same_operator(regime[1])
                })
            {
                refined_state.finalize_epoch();
            }
            for (cumulative, transfer) in state
                .edge_transfers_kg
                .iter_mut()
                .zip(audit.edge_transfers_kg())
            {
                cumulative.add(*transfer);
            }
            state.current_mass_kg = audit.final_mass_kg().to_vec();
            for (cumulative, transfer) in refined_state
                .edge_transfers_kg
                .iter_mut()
                .zip(refined_audit.edge_transfers_kg())
            {
                cumulative.add(*transfer);
            }
            refined_state.current_mass_kg = refined_audit.final_mass_kg().to_vec();
            let coarse_face_delta = [
                -audit.edge_transfers_kg()[0],
                audit.edge_transfers_kg()[audit.edge_transfers_kg().len() - 1],
            ];
            let refined_face_delta = [
                -refined_audit.edge_transfers_kg()[0],
                refined_audit.edge_transfers_kg()[refined_audit.edge_transfers_kg().len() - 1],
            ];
            for face in 0..2 {
                refined_state.epoch_coarse_face_transfers_kg[face].add(coarse_face_delta[face]);
                refined_state.epoch_refined_face_transfers_kg[face].add(refined_face_delta[face]);
            }
            if let Some(regime) = active_regime {
                refined_state.epoch_dt_d_m2 += dt_d;
                refined_state.epoch_regime = Some(regime);
            }
            self.attempted_steps = self
                .attempted_steps
                .checked_add(audit.attempted_steps())
                .ok_or_else(|| {
                    domain(
                        "history attempt count overflowed",
                        "Reduce the history work budget.",
                    )
                })?;
        }
        if self.attempted_steps > MAX_HISTORY_ATTEMPTS {
            return Err(domain(
                "the finite-film history exhausted its cumulative 100000-attempt budget",
                &attempt_budget_advice(MAX_HISTORY_ATTEMPTS),
            ));
        }
        self.refresh_grid_errors()?;
        self.audit()?;
        self.events.push(FilmEvent::Advance(FilmAdvance {
            start_time_s: self.elapsed_s,
            duration_s,
            control: control.clone(),
            species: results,
        }));
        self.elapsed_s = self.elapsed_s.checked_add(duration_s)?;
        Ok(())
    }

    pub(crate) fn check_replacement(fraction: Rational, source: &str) -> Result<()> {
        text_present(source, "receiver replacement source")?;
        if fraction < Rational::ZERO || fraction > Rational::ONE {
            return Err(domain(
                "receiver replacement needs a fraction in [0,1]",
                "Declare the removed well-mixed carrier fraction; it is not a film desorption efficiency.",
            ));
        }
        Ok(())
    }

    /// Replace a selected fraction of a common finite contact receiver with
    /// clean carrier of the same volume. Sealed species have no receiver mass;
    /// every participating species must share the receiver's role and volume.
    pub fn replace_receiver(&self, face: Face, fraction: Rational, source: String) -> Result<Self> {
        self.check_event_budget()?;
        Self::check_replacement(fraction, &source)?;
        let face_index = match face {
            Face::Substrate => 0,
            Face::Top => 1,
        };
        let mut common: Option<(FilmReservoir, Rational)> = None;
        for species in self.active_problem.species() {
            let boundary = match face {
                Face::Substrate => &species.selection().substrate,
                Face::Top => &species.selection().top,
            };
            match boundary {
                FilmBoundary::Sealed { .. } => {}
                FilmBoundary::Partition {
                    reservoir,
                    volume_m3,
                    ..
                } if *reservoir != FilmReservoir::Vapour => {
                    let identity = (*reservoir, *volume_m3);
                    if common.is_some_and(|previous| previous != identity) {
                        return Err(domain(
                            "species at the replaced face do not share one receiver role and volume",
                            "Declare one physical well-mixed receiver before applying a common carrier replacement.",
                        ));
                    }
                    common = Some(identity);
                }
                _ => {
                    return Err(domain(
                        "receiver replacement requires a finite non-vapour contact reservoir",
                        "Supply a finite partition receiver. An absorbing sink or vapour ledger is not a replaceable contact layer.",
                    ));
                }
            }
        }
        if common.is_none() {
            return Err(domain(
                "the selected face has no finite receiver to replace",
                "Declare a finite partition receiver at the selected face.",
            ));
        }
        let mut next = self.clone();
        let mut removed_by_species_kg = BTreeMap::new();
        for ((state, refined_state), decl) in next
            .species
            .iter_mut()
            .zip(&mut next.refined_species)
            .zip(self.active_problem.species())
        {
            let node = if face_index == 0 {
                0
            } else {
                state.current_mass_kg.len() - 1
            };
            let (remaining, removed) = split_replacement(state.current_mass_kg[node], fraction)?;
            state.current_mass_kg[node] = remaining;
            state.wiped_by_face_kg[face_index].add(removed);
            removed_by_species_kg.insert(state.id.clone(), removed);

            let refined_node = if face_index == 0 {
                0
            } else {
                refined_state.current_mass_kg.len() - 1
            };
            let (refined_remaining, refined_removed) =
                split_replacement(refined_state.current_mass_kg[refined_node], fraction)?;
            refined_state.current_mass_kg[refined_node] = refined_remaining;
            refined_state.wiped_by_face_kg[face_index].add(refined_removed);
            let boundary = match face {
                Face::Substrate => &decl.selection().substrate,
                Face::Top => &decl.selection().top,
            };
            if !fraction.is_zero() && !matches!(boundary, FilmBoundary::Sealed { .. }) {
                refined_state.finalize_epoch();
            }
        }
        next.refresh_grid_errors()?;
        next.audit()?;
        next.events
            .push(FilmEvent::ReceiverReplacement(ReceiverReplacement {
                time_s: self.elapsed_s,
                face,
                fraction,
                source,
                removed_by_species_kg,
            }));
        Ok(next)
    }

    /// Switch one face's exposure without resetting the evolved film profile.
    ///
    /// Supply exactly one new boundary for every existing species. This action
    /// closes each old receiver/collector and retires its whole current amount;
    /// a new finite receiver then introduces its explicitly declared charge.
    /// Even when the role/volume is unchanged this is a complete replacement,
    /// not a rate change on a retained receiver. Use `replace_receiver` for
    /// partial removal with clean same-volume carrier.
    ///
    /// Geometry, temperature, state, diffusion, species identities, elapsed
    /// time and cumulative transport flux remain attached to the same history.
    /// Refusal never changes the caller's previous state.
    pub fn change_boundary(
        &self,
        face: Face,
        boundaries: BTreeMap<String, FilmBoundary>,
        source: String,
    ) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "exposure boundary-change source")?;
        let active_problem = self
            .active_problem
            .with_face_boundaries(face, &boundaries)?;
        let previous_boundaries = self
            .active_problem
            .species()
            .iter()
            .map(|species| {
                let boundary = match face {
                    Face::Substrate => &species.selection().substrate,
                    Face::Top => &species.selection().top,
                };
                (species.id().to_owned(), boundary.clone())
            })
            .collect();
        let introduced_by_species_kg = boundaries
            .iter()
            .map(|(id, boundary)| {
                Ok((
                    id.clone(),
                    numeric(boundary.initial_mass_kg(), "new boundary receiver charge")?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        let face_index = match face {
            Face::Substrate => 0,
            Face::Top => 1,
        };
        let mut next = self.clone();
        let mut retired_by_species_kg = BTreeMap::new();
        for (state, refined_state) in next.species.iter_mut().zip(&mut next.refined_species) {
            let node = if face_index == 0 {
                0
            } else {
                state.current_mass_kg.len() - 1
            };
            let old_mass = state.current_mass_kg[node];
            let new_mass = *introduced_by_species_kg.get(&state.id).ok_or_else(|| domain(
                "a boundary change omitted an existing species charge",
                "Declare exactly one boundary, including sealed or zero-charge boundaries, for every species.",
            ))?;
            state.retired_by_face_kg[face_index].add(old_mass);
            state.introduced_by_face_kg[face_index].add(new_mass);
            state.current_mass_kg[node] = new_mass;
            retired_by_species_kg.insert(state.id.clone(), old_mass);

            let refined_node = if face_index == 0 {
                0
            } else {
                refined_state.current_mass_kg.len() - 1
            };
            let refined_old = refined_state.current_mass_kg[refined_node];
            refined_state.retired_by_face_kg[face_index].add(refined_old);
            refined_state.introduced_by_face_kg[face_index].add(new_mass);
            refined_state.current_mass_kg[refined_node] = new_mass;
            refined_state.finalize_epoch();
        }
        next.active_problem = active_problem;
        next.refresh_grid_errors()?;
        next.audit()?;
        next.events.push(FilmEvent::BoundaryChange(BoundaryChange {
            time_s: self.elapsed_s,
            face,
            source,
            previous_boundaries,
            boundaries,
            retired_by_species_kg,
            introduced_by_species_kg,
        }));
        Ok(next)
    }

    /// Impose a sourced uniform temperature and interface coefficients without
    /// replacing any physical receiver. The two conditions per species are in
    /// substrate/top order and must match the active boundary variants.
    ///
    /// Live profiles, receiver masses, fluxes, all transfer ledgers, elapsed
    /// time, and work counters are unchanged. The existing constant-D and Gamma
    /// declarations must cover the new condition; dimensions and material state
    /// remain fixed under the supplied approximation premise. Temperature is an
    /// imposed isothermal condition, not a calculated heating trajectory.
    pub fn change_conditions(
        &self,
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.change_phase(
            temperature_k,
            conditions,
            None,
            source,
            fixed_geometry_premise,
        )
    }

    /// Change independently sourced mutual diffusion and stable-phase support
    /// along with imposed temperature and retained interface coefficients.
    /// No Arrhenius law is inferred and no uncertain D is silently selected.
    /// Every live amount, geometry, material-state identity, transfer ledger and
    /// numerical audit persists. The new cards must cover the complete retained
    /// concentration envelope, including repartitioning at both retained faces.
    pub fn change_transport(
        &self,
        temperature_k: Rational,
        transport: BTreeMap<String, TransportPhase>,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.change_phase(
            temperature_k,
            conditions,
            Some(transport),
            source,
            fixed_geometry_premise,
        )
    }

    fn change_phase(
        &self,
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        transport: Option<BTreeMap<String, TransportPhase>>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "temperature/interface conditions source")?;
        text_present(
            &fixed_geometry_premise,
            "fixed-geometry temperature-excursion premise",
        )?;
        let active_problem = match &transport {
            Some(phases) => {
                self.active_problem
                    .with_transport_conditions(temperature_k, &conditions, phases)?
            }
            None => self
                .active_problem
                .with_retained_conditions(temperature_k, &conditions)?,
        };
        let previous_transport = transport.as_ref().map(|_| {
            self.active_problem
                .species()
                .iter()
                .map(|species| {
                    (
                        species.id().to_owned(),
                        TransportPhase::from_species(species),
                    )
                })
                .collect()
        });
        let capture = |problem: &FilmProblem| {
            problem
                .species()
                .iter()
                .map(|species| {
                    (
                        species.id().to_owned(),
                        [
                            species.selection().substrate.clone(),
                            species.selection().top.clone(),
                        ],
                    )
                })
                .collect::<BTreeMap<_, _>>()
        };
        let previous_boundaries = capture(&self.active_problem);
        let boundaries = capture(&active_problem);
        let mut next = self.clone();
        next.active_problem = active_problem;
        next.refined_geometry = next.active_problem.geometry().refined_double()?;
        next.audit()?;
        next.events
            .push(FilmEvent::ConditionsChange(ConditionsChange {
                time_s: self.elapsed_s,
                previous_temperature_k: self.active_problem.geometry().temperature_k(),
                temperature_k,
                source,
                fixed_geometry_premise,
                previous_boundaries,
                boundaries,
                previous_transport,
                transport,
            }));
        Ok(next)
    }

    fn audit(&mut self) -> Result<()> {
        for state in &self.species {
            let total_error = state.mass_balance_relative_error();
            let node_error = state.node_balance_relative_error();
            if !total_error.is_finite()
                || !node_error.is_finite()
                || state
                    .current_mass_kg
                    .iter()
                    .chain(state.wiped_by_face_kg().iter())
                    .chain(state.retired_by_face_kg().iter())
                    .chain(state.introduced_by_face_kg().iter())
                    .any(|mass| !mass.is_finite() || *mass < 0.0)
            {
                return Err(domain(
                    "a film history left the nonnegative finite mass domain",
                    "Use supported numerical scales; no history amount is clipped or repaired.",
                ));
            }
            self.max_mass_balance_relative_error =
                self.max_mass_balance_relative_error.max(total_error);
            self.max_node_balance_relative_error =
                self.max_node_balance_relative_error.max(node_error);
        }
        if self.max_mass_balance_relative_error > self.mass_balance_relative_tolerance
            || self.max_node_balance_relative_error > self.mass_balance_relative_tolerance
        {
            return Err(domain(
                "film history no longer closes against its original inventory, introduced charges and per-species transfer/removal ledger",
                BALANCE_ADVICE,
            ));
        }
        Ok(())
    }
}

fn split_replacement(mass: f64, fraction: Rational) -> Result<(f64, f64)> {
    if mass == 0.0 || fraction.is_zero() {
        return Ok((mass, 0.0));
    }
    if fraction == Rational::ONE {
        return Ok((0.0, mass));
    }
    // Compute the smaller arm directly. In particular, an exactly positive
    // 1-f must survive even when f itself would round to 1 in binary64.
    let (remaining, removed) = if fraction <= Rational::new(1, 2)? {
        let removed = mass * numeric(fraction, "replacement fraction")?;
        (mass - removed, removed)
    } else {
        let remaining =
            mass * numeric(Rational::ONE.checked_sub(fraction)?, "unreplaced fraction")?;
        (remaining, mass - remaining)
    };
    if !remaining.is_finite() || !removed.is_finite() || remaining <= 0.0 || removed <= 0.0 {
        return Err(domain(
            "a partial receiver replacement cannot preserve both positive mass portions numerically",
            "Use representable mass and fraction scales; no small retained or removed amount is rounded to zero.",
        ));
    }
    Ok((remaining, removed))
}

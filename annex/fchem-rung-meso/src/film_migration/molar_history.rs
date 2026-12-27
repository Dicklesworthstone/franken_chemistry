//! Continuing numerical molar profiles with receiver replacement and wet/dry boundaries.
//!
//! Original exact declarations stay attached to the whole history. Evolved
//! amounts remain numerical; no float is rationalized into a new source or
//! reaction checkpoint. Removed, retired and introduced material have separate
//! ledgers, and every successful action returns an independently audited state.

use std::collections::BTreeMap;

use fchem_elements::{Rational, RationalInterval, RefusalCode, Result};

use super::super::model::FilmReservoir;
use super::super::solver::{
    BALANCE_ADVICE, CompensatedSum, attempt_budget_advice, sum, with_attempt_budget_advice,
};
use super::{
    MolarBoundary, MolarFilmEvolution, MolarFilmProblem, MolarSpeciesEvolution, MolarTimeControl,
    MolarTransportPhase, RetainedBoundaryConditions, assemble, evolve_species, invalid, numeric,
    receiver_amount_upper,
};
use crate::domain;
use crate::migration::{Face, text_present};

const MAX_HISTORY_EVENTS: usize = 128;
const MAX_HISTORY_ATTEMPTS: u32 = 100_000;
const MIXED_DOMAIN: &str = "the combined retained and incoming receiver moles exceed the declared molar diffusion concentration domain";

// Only a complete source calculation can tighten the upper envelope for a later phase.
// After transport, keep the sign of the numerical remainder without rationalizing its value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ReceiverCharge {
    Exact(Rational),
    AtLeast(Rational),
    Above(Rational),
}

impl ReceiverCharge {
    fn after_transport(amount: f64) -> Self {
        if amount > 0.0 {
            Self::Above(Rational::ZERO)
        } else {
            Self::AtLeast(Rational::ZERO)
        }
    }

    fn floor_mol(self) -> Rational {
        match self {
            Self::Exact(n) | Self::AtLeast(n) | Self::Above(n) => n,
        }
    }

    fn exceeds(self, limit: Rational) -> bool {
        self.floor_mol() > limit || (self.floor_mol() == limit && matches!(self, Self::Above(_)))
    }

    fn refilled(
        self,
        fraction: Rational,
        incoming: Rational,
        limit_mol: Option<Rational>,
    ) -> Result<Self> {
        let retained = Rational::ONE.checked_sub(fraction)?;
        let remaining = representable(self.floor_mol().checked_mul(retained))?;
        let mixed = match remaining {
            Some(old) => representable(old.checked_add(incoming))?,
            None => None,
        };
        let charge = match mixed {
            Some(n) if retained.is_zero() || matches!(self, Self::Exact(_)) => Self::Exact(n),
            Some(n) if matches!(self, Self::Above(_)) => Self::Above(n),
            Some(n) => Self::AtLeast(n),
            None => {
                // The sum may need a larger denominator than either operand. Compare
                // against the room left after the refill before dropping the old bound.
                if let Some(limit) = limit_mol
                    && let Some(room) = representable(limit.checked_sub(incoming))?
                {
                    let excess = match remaining {
                        Some(old) => old > room || (old == room && matches!(self, Self::Above(_))),
                        None => representable(room.checked_div(retained))?
                            .is_some_and(|max_old| self.exceeds(max_old)),
                    };
                    if excess {
                        return Err(invalid(MIXED_DOMAIN));
                    }
                }
                // A zero retained contribution cannot overflow when added to incoming.
                Self::Above(incoming)
            }
        };
        if limit_mol.is_some_and(|limit| charge.exceeds(limit)) {
            return Err(invalid(MIXED_DOMAIN));
        }
        Ok(charge)
    }

    fn exchange(
        self,
        fraction: Rational,
        incoming: Rational,
        capacity: Rational,
        limit: Rational,
        prior: Rational,
    ) -> Result<(Self, Rational)> {
        // Test the mixed bath in moles first. Either V*K*limit or n/(V*K) can
        // overflow even when the other comparison is exactly representable.
        let limit_mol = representable(capacity.checked_mul(limit))?;
        let next = self.refilled(fraction, incoming, limit_mol)?;
        let minimum = representable(next.floor_mol().checked_div(capacity))?;
        if let Some(bound) = minimum {
            if bound > limit || (bound == limit && matches!(next, Self::Above(_))) {
                return Err(invalid(MIXED_DOMAIN));
            }
            // The film and opposite face keep their prior envelope. When the bath
            // amount is known, the film maximum is not also a retained bath charge.
            if matches!(next, Self::Exact(_)) {
                return Ok((next, prior.max(bound)));
            }
        } else if limit_mol.is_some() && matches!(next, Self::Exact(_)) {
            // The exact amount passed the test in moles, so the card bounds it.
            return Ok((next, prior.max(limit)));
        }

        // With an unknown remainder the prior envelope still bounds the old
        // bath. Never use a numerical endpoint as a source-derived maximum.
        let incoming_bound = incoming.checked_div(capacity)?;
        if incoming_bound > limit || (incoming_bound == limit && matches!(next, Self::Above(_))) {
            return Err(invalid(MIXED_DOMAIN));
        }
        let retained = Rational::ONE.checked_sub(fraction)?;
        let mixed = prior
            .checked_mul(retained)
            .and_then(|old| old.checked_add(incoming_bound));
        // When long chains exhaust i128, (1-f)C + a is between C and a/f.
        let maximum = match mixed {
            Ok(bound) => prior.max(bound),
            Err(error) if error.code == RefusalCode::Overflow && !fraction.is_zero() => {
                prior.max(incoming_bound.checked_div(fraction)?)
            }
            Err(error) => return Err(error),
        };
        Ok((next, maximum))
    }
}

fn representable(value: Result<Rational>) -> Result<Option<Rational>> {
    match value {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.code == RefusalCode::Overflow => Ok(None),
        Err(error) => Err(error),
    }
}

/// Current compartments plus the full original species ledger.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarHistorySpecies {
    id: String,
    original_amount_mol: Vec<f64>,
    current_amount_mol: Vec<f64>,
    receiver_charge: [ReceiverCharge; 2],
    edge_transfers_mol: Vec<CompensatedSum>,
    wiped_by_face_mol: [CompensatedSum; 2],
    retired_by_face_mol: [CompensatedSum; 2],
    introduced_by_face_mol: [CompensatedSum; 2],
    initial_accounted_amount_mol: f64,
}

impl MolarHistorySpecies {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn cell_amounts_mol(&self) -> &[f64] {
        &self.current_amount_mol[1..self.current_amount_mol.len() - 1]
    }
    pub fn bulk_amount_mol(&self) -> f64 {
        sum(self.cell_amounts_mol().iter().copied())
    }
    pub fn substrate_amount_mol(&self) -> f64 {
        self.current_amount_mol[0]
    }
    pub fn top_amount_mol(&self) -> f64 {
        self.current_amount_mol[self.current_amount_mol.len() - 1]
    }
    pub fn wiped_by_face_mol(&self) -> [f64; 2] {
        self.wiped_by_face_mol.map(CompensatedSum::value)
    }
    pub fn wiped_amount_mol(&self) -> f64 {
        sum(self.wiped_by_face_mol())
    }
    /// Material detached/collected when an old boundary is replaced. Its
    /// original receiver role is retained in the boundary-change receipt.
    pub fn retired_by_face_mol(&self) -> [f64; 2] {
        self.retired_by_face_mol.map(CompensatedSum::value)
    }
    pub fn retired_amount_mol(&self) -> f64 {
        sum(self.retired_by_face_mol())
    }
    /// Explicit new charges brought in by boundary changes, excluding the
    /// original problem's receiver charges. This is not a film-interface flux.
    pub fn introduced_by_face_mol(&self) -> [f64; 2] {
        self.introduced_by_face_mol.map(CompensatedSum::value)
    }
    pub fn introduced_amount_mol(&self) -> f64 {
        sum(self.introduced_by_face_mol())
    }
    pub fn initial_accounted_amount_mol(&self) -> f64 {
        self.initial_accounted_amount_mol
    }
    pub fn expected_accounted_amount_mol(&self) -> f64 {
        sum(std::iter::once(self.initial_accounted_amount_mol).chain(self.introduced_by_face_mol()))
    }
    pub fn accounted_amount_mol(&self) -> f64 {
        sum(self
            .current_amount_mol
            .iter()
            .copied()
            .chain(self.wiped_by_face_mol())
            .chain(self.retired_by_face_mol()))
    }
    /// Signed cumulative transfer out of the film, substrate then top.
    /// Wiping a receiver does not itself contribute a film-interface flux.
    pub fn face_net_transfers_mol(&self) -> [f64; 2] {
        [
            -self.edge_transfers_mol[0].value(),
            self.edge_transfers_mol[self.edge_transfers_mol.len() - 1].value(),
        ]
    }
    pub fn amount_balance_relative_error(&self) -> f64 {
        let expected = self.expected_accounted_amount_mol();
        if expected == 0.0 {
            return if self.accounted_amount_mol() == 0.0 {
                0.0
            } else {
                f64::INFINITY
            };
        }
        (self.accounted_amount_mol() - expected).abs() / expected
    }
    fn node_balance_relative_error(&self) -> f64 {
        let total = self.expected_accounted_amount_mol();
        if total == 0.0 {
            return self.amount_balance_relative_error();
        }
        (0..self.current_amount_mol.len())
            .map(|node| {
                let incoming = if node > 0 {
                    self.edge_transfers_mol[node - 1].value()
                } else {
                    0.0
                };
                let outgoing = self
                    .edge_transfers_mol
                    .get(node)
                    .copied()
                    .unwrap_or_default()
                    .value();
                let wiped = if node == 0 {
                    self.wiped_by_face_mol[0].value()
                } else if node == self.current_amount_mol.len() - 1 {
                    self.wiped_by_face_mol[1].value()
                } else {
                    0.0
                };
                let (retired, introduced) = if node == 0 {
                    (
                        self.retired_by_face_mol[0].value(),
                        self.introduced_by_face_mol[0].value(),
                    )
                } else if node == self.current_amount_mol.len() - 1 {
                    (
                        self.retired_by_face_mol[1].value(),
                        self.introduced_by_face_mol[1].value(),
                    )
                } else {
                    (0.0, 0.0)
                };
                let residual = sum([
                    self.current_amount_mol[node] / total,
                    -self.original_amount_mol[node] / total,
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
/// previously collected sink/vapour amounts. New charges are separately sourced.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarBoundaryChange {
    time_s: Rational,
    face: Face,
    source: String,
    previous_boundaries: BTreeMap<String, MolarBoundary>,
    boundaries: BTreeMap<String, MolarBoundary>,
    retired_by_species_mol: BTreeMap<String, f64>,
    introduced_by_species_mol: BTreeMap<String, f64>,
}

impl MolarBoundaryChange {
    pub fn time_s(&self) -> Rational {
        self.time_s
    }
    pub fn face(&self) -> Face {
        self.face
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn previous_boundaries(&self) -> &BTreeMap<String, MolarBoundary> {
        &self.previous_boundaries
    }
    pub fn boundaries(&self) -> &BTreeMap<String, MolarBoundary> {
        &self.boundaries
    }
    pub fn retired_by_species_mol(&self) -> &BTreeMap<String, f64> {
        &self.retired_by_species_mol
    }
    pub fn introduced_by_species_mol(&self) -> &BTreeMap<String, f64> {
        &self.introduced_by_species_mol
    }
}

/// An imposed uniform-temperature/interface change on retained compartments.
/// Old/new transport cards are present only when separately supplied. This
/// event neither moves material nor turns numerical amounts into exact inputs.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarConditionsChange {
    time_s: Rational,
    previous_temperature_k: Rational,
    temperature_k: Rational,
    source: String,
    fixed_geometry_premise: String,
    previous_boundaries: BTreeMap<String, [MolarBoundary; 2]>,
    boundaries: BTreeMap<String, [MolarBoundary; 2]>,
    previous_transport: Option<BTreeMap<String, MolarTransportPhase>>,
    transport: Option<BTreeMap<String, MolarTransportPhase>>,
}

impl MolarConditionsChange {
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
    /// Substrate then top. Initial amounts remain historical declarations;
    /// live receiver amounts are retained in the history's numerical state.
    pub fn previous_boundaries(&self) -> &BTreeMap<String, [MolarBoundary; 2]> {
        &self.previous_boundaries
    }
    pub fn boundaries(&self) -> &BTreeMap<String, [MolarBoundary; 2]> {
        &self.boundaries
    }
    pub fn previous_transport(&self) -> Option<&BTreeMap<String, MolarTransportPhase>> {
        self.previous_transport.as_ref()
    }
    pub fn transport(&self) -> Option<&BTreeMap<String, MolarTransportPhase>> {
        self.transport.as_ref()
    }
}

/// A completed temporal segment, retaining its controls and per-species audits.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarFilmAdvance {
    start_time_s: Rational,
    duration_s: Rational,
    control: MolarTimeControl,
    species: Vec<MolarSpeciesEvolution>,
}
impl MolarFilmAdvance {
    pub fn start_time_s(&self) -> Rational {
        self.start_time_s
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
}

/// A sourced, instantaneous clean-carrier replacement at one physical face.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarReceiverReplacement {
    time_s: Rational,
    face: Face,
    fraction: Rational,
    source: String,
    removed_by_species_mol: BTreeMap<String, f64>,
}
impl MolarReceiverReplacement {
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
    pub fn removed_by_species_mol(&self) -> &BTreeMap<String, f64> {
        &self.removed_by_species_mol
    }
}

/// Partial withdrawal from a well-mixed finite receiver followed by a refill.
/// Incoming amounts are exact declared total moles in the replacement volume;
/// they are not multiplied by the removed fraction a second time. The surviving
/// old contents remain numerical and are never reclassified as a fresh charge.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarReceiverExchange {
    time_s: Rational,
    face: Face,
    fraction: Rational,
    source: String,
    removed_by_species_mol: BTreeMap<String, f64>,
    incoming_by_species_mol: BTreeMap<String, Rational>,
}

impl MolarReceiverExchange {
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
    pub fn removed_by_species_mol(&self) -> &BTreeMap<String, f64> {
        &self.removed_by_species_mol
    }
    pub fn incoming_by_species_mol(&self) -> &BTreeMap<String, Rational> {
        &self.incoming_by_species_mol
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MolarFilmEvent {
    Advance(MolarFilmAdvance),
    ReceiverReplacement(MolarReceiverReplacement),
    ReceiverExchange(MolarReceiverExchange),
    BoundaryChange(MolarBoundaryChange),
    ConditionsChange(MolarConditionsChange),
}

/// Immutable history on the original fixed mesh with sourced transport phases.
/// Each successful action returns the complete new state; refusal leaves the
/// caller's prior state intact. New boundary charges are explicit; no reaction,
/// refill composition or diffusion law is inferred.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarFilmHistory {
    problem: MolarFilmProblem,
    active_problem: MolarFilmProblem,
    elapsed_s: Rational,
    species: Vec<MolarHistorySpecies>,
    events: Vec<MolarFilmEvent>,
    attempted_steps: u32,
    attempt_limit: u32,
    amount_balance_relative_tolerance: f64,
    max_amount_balance_relative_error: f64,
    max_node_balance_relative_error: f64,
}

impl MolarFilmHistory {
    pub fn new(problem: &MolarFilmProblem) -> Result<Self> {
        let species = problem
            .species()
            .iter()
            .map(|species| {
                let (_, initial, _) = assemble(problem, species)?;
                Ok(MolarHistorySpecies {
                    id: species.id.clone(),
                    original_amount_mol: initial.clone(),
                    initial_accounted_amount_mol: sum(initial.iter().copied()),
                    edge_transfers_mol: vec![CompensatedSum::default(); initial.len() - 1],
                    current_amount_mol: initial,
                    receiver_charge: [
                        ReceiverCharge::Exact(species.substrate.initial_mol()),
                        ReceiverCharge::Exact(species.top.initial_mol()),
                    ],
                    wiped_by_face_mol: [CompensatedSum::default(); 2],
                    retired_by_face_mol: [CompensatedSum::default(); 2],
                    introduced_by_face_mol: [CompensatedSum::default(); 2],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            problem: problem.clone(),
            active_problem: problem.clone(),
            elapsed_s: Rational::ZERO,
            species,
            events: vec![],
            attempted_steps: 0,
            attempt_limit: MAX_HISTORY_ATTEMPTS,
            amount_balance_relative_tolerance: 1.0e-12,
            max_amount_balance_relative_error: 0.0,
            max_node_balance_relative_error: 0.0,
        })
    }

    /// Continue an already completed run without solving it again or resetting
    /// its reservoirs, profile, initial-source declaration or numerical audit.
    pub fn from_evolution(evolution: &MolarFilmEvolution) -> Result<Self> {
        let mut result = Self::new(evolution.problem())?;
        result.amount_balance_relative_tolerance =
            evolution.control().amount_balance_relative_tolerance();
        result.attempt_limit = evolution.control().max_attempts().min(MAX_HISTORY_ATTEMPTS);
        result.accept_advance(
            evolution.duration_s(),
            evolution.control(),
            evolution.species().to_vec(),
        )?;
        Ok(result)
    }

    pub fn problem(&self) -> &MolarFilmProblem {
        &self.problem
    }
    /// The current fixed temperature and boundary configuration; the original input remains in
    /// `problem()`. Its original profile is never used to reset live amounts.
    /// Use `advance` on this history to continue, not `evolve_molar` on this
    /// provenance/configuration view.
    pub fn active_problem(&self) -> &MolarFilmProblem {
        &self.active_problem
    }
    pub fn elapsed_s(&self) -> Rational {
        self.elapsed_s
    }
    pub fn species(&self) -> &[MolarHistorySpecies] {
        &self.species
    }
    pub fn events(&self) -> &[MolarFilmEvent] {
        &self.events
    }
    pub fn attempted_steps(&self) -> u32 {
        self.attempted_steps
    }
    /// Shared cap for all accepted segments and all species. It can only
    /// decrease: the first control fixes it and later controls may tighten it.
    pub fn attempt_limit(&self) -> u32 {
        self.attempt_limit
    }
    pub fn max_amount_balance_relative_error(&self) -> f64 {
        self.max_amount_balance_relative_error
    }
    pub fn max_node_balance_relative_error(&self) -> f64 {
        self.max_node_balance_relative_error
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub const fn all_source_uncertainty_propagated(&self) -> bool {
        false
    }

    fn check_event_budget(&self) -> Result<()> {
        if self.events.len() >= MAX_HISTORY_EVENTS {
            return Err(domain(
                "the molar film history has reached its 128-event work cap",
                "Use a separately reviewed history size; an event is never silently discarded.",
            ));
        }
        Ok(())
    }

    /// Advance actual numerical profiles and receiver amounts. The smallest
    /// `max_attempts` declared in the accepted history is a cumulative cap,
    /// bounded above by 100000; splitting a solve cannot refresh it. Refused
    /// calls publish no state and their work belongs to the caller's runtime
    /// accounting, not this immutable history's accepted-event diagnostics.
    pub fn advance(&self, duration_s: Rational, control: &MolarTimeControl) -> Result<Self> {
        self.check_event_budget()?;
        if duration_s < Rational::ZERO {
            return Err(domain(
                "a film history cannot advance by negative time",
                "Supply a nonnegative duration for the next segment.",
            ));
        }
        self.elapsed_s.checked_add(duration_s)?;
        let seconds = numeric(duration_s, "history segment duration")?;
        let attempt_limit = self.attempt_limit.min(control.max_attempts());
        let mut remaining = attempt_limit.saturating_sub(self.attempted_steps);
        let mut results = Vec::with_capacity(self.species.len());
        for (declaration, state) in self.active_problem.species().iter().zip(&self.species) {
            results.push(
                evolve_species(
                    &self.active_problem,
                    declaration,
                    Some(&state.current_amount_mol),
                    seconds,
                    control,
                    &mut remaining,
                )
                .map_err(|error| with_attempt_budget_advice(error, attempt_limit))?,
            );
        }
        let mut next = self.clone();
        next.attempt_limit = attempt_limit;
        next.amount_balance_relative_tolerance = next
            .amount_balance_relative_tolerance
            .min(control.amount_balance_relative_tolerance());
        next.accept_advance(duration_s, control, results)?;
        Ok(next)
    }

    fn accept_advance(
        &mut self,
        duration_s: Rational,
        control: &MolarTimeControl,
        results: Vec<MolarSpeciesEvolution>,
    ) -> Result<()> {
        self.check_event_budget()?;
        for ((state, input), result) in self
            .species
            .iter_mut()
            .zip(self.active_problem.species())
            .zip(&results)
        {
            let audit = result.audit();
            if result.id() != state.id || audit.initial_amount_mol() != state.current_amount_mol {
                return Err(domain(
                    "a segment does not continue the live species ledger",
                    "Continue the same history without replacing its original inventory or receiver charge.",
                ));
            }
            let expected = state.expected_accounted_amount_mol();
            let scale = if expected == 0.0 {
                0.0
            } else {
                sum(state.current_amount_mol.iter().copied()) / expected
            };
            // Retain a conservative residual diagnostic for the intermediate
            // accepted states too: original-ledger residual before this segment
            // plus its worst segment residual scaled to the original molar basis.
            self.max_amount_balance_relative_error = self.max_amount_balance_relative_error.max(
                state.amount_balance_relative_error()
                    + scale * audit.max_amount_balance_relative_error(),
            );
            self.max_node_balance_relative_error = self.max_node_balance_relative_error.max(
                state.node_balance_relative_error()
                    + scale * audit.max_node_balance_relative_error(),
            );
            for (cumulative, transfer) in state
                .edge_transfers_mol
                .iter_mut()
                .zip(audit.edge_transfers_mol())
            {
                cumulative.add(*transfer);
            }
            state.current_amount_mol = audit.final_amount_mol().to_vec();
            // Only an active partition can transfer a retained charge back to the film.
            if !duration_s.is_zero() && !input.diffusivity_m2_s.is_zero() {
                if matches!(input.substrate, MolarBoundary::Partition { .. }) {
                    state.receiver_charge[0] =
                        ReceiverCharge::after_transport(state.substrate_amount_mol());
                }
                if matches!(input.top, MolarBoundary::Partition { .. }) {
                    state.receiver_charge[1] =
                        ReceiverCharge::after_transport(state.top_amount_mol());
                }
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
        if self.attempted_steps > self.attempt_limit {
            return Err(domain(
                "the molar film history exhausted its cumulative attempt budget",
                &attempt_budget_advice(self.attempt_limit),
            ));
        }
        self.audit()?;
        self.events.push(MolarFilmEvent::Advance(MolarFilmAdvance {
            start_time_s: self.elapsed_s,
            duration_s,
            control: control.clone(),
            species: results,
        }));
        self.elapsed_s = self.elapsed_s.checked_add(duration_s)?;
        Ok(())
    }

    /// Replace a selected fraction of a common finite contact receiver with
    /// clean carrier of the same volume. Sealed species have no receiver amount;
    /// every participating species must share the receiver's role and volume.
    /// That role must be absent at the opposite face for every species; a
    /// shared cross-face bath needs a coupled withdrawal model.
    /// The new carrier contains none of the transported species. If the refill
    /// supplies a tracked species, including water, use `exchange_receiver` with
    /// explicit incoming moles, or replace the whole environment with
    /// `change_boundary`.
    pub fn replace_receiver(&self, face: Face, fraction: Rational, source: String) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "receiver replacement source")?;
        if fraction < Rational::ZERO || fraction > Rational::ONE {
            return Err(domain(
                "receiver replacement needs a fraction in [0,1]",
                "Declare the removed well-mixed carrier fraction; it is not a film desorption efficiency.",
            ));
        }
        let face_index = replaceable_face(&self.active_problem, face)?;
        let mut next = self.clone();
        let mut removed_by_species_mol = BTreeMap::new();
        for state in &mut next.species {
            let node = if face_index == 0 {
                0
            } else {
                state.current_amount_mol.len() - 1
            };
            let (remaining, removed) = split_replacement(state.current_amount_mol[node], fraction)?;
            state.current_amount_mol[node] = remaining;
            state.receiver_charge[face_index] =
                state.receiver_charge[face_index].refilled(fraction, Rational::ZERO, None)?;
            state.wiped_by_face_mol[face_index].add(removed);
            removed_by_species_mol.insert(state.id.clone(), removed);
        }
        next.audit()?;
        next.events.push(MolarFilmEvent::ReceiverReplacement(
            MolarReceiverReplacement {
                time_s: self.elapsed_s,
                face,
                fraction,
                source,
                removed_by_species_mol,
            },
        ));
        Ok(next)
    }

    /// Withdraw a fraction of a common finite receiver and refill its volume
    /// with explicitly declared tracked molecules. `incoming_mol` gives total
    /// moles in the refill, not a concentration or the final receiver amount.
    /// Every existing species needs an entry, including explicit zeros; sealed
    /// species cannot receive material. The same receiver role at the opposite
    /// face of any species refuses this face-scoped withdrawal. A zero removed
    /// fraction admits no new moles. The unchanged volume and instantaneous complete mixing are the
    /// caller's physical premises, not a density or solvent-volume calculation.
    ///
    /// The unremoved numerical contents survive. Removed amounts enter the
    /// wipe ledger and exact incoming charges enter the introduced ledger.
    /// Film profiles, interface fluxes, boundary declarations, elapsed time and
    /// solver work are unchanged. The mixed receiver must fit the existing
    /// diffusion concentration support. No numerical amount becomes an exact
    /// source declaration or reaction-checkpoint entry.
    pub fn exchange_receiver(
        &self,
        face: Face,
        fraction: Rational,
        incoming_mol: BTreeMap<String, Rational>,
        source: String,
    ) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "receiver exchange source")?;
        if fraction < Rational::ZERO || fraction > Rational::ONE {
            return Err(domain(
                "receiver exchange needs a fraction in [0,1]",
                "Declare the withdrawn fraction of one well-mixed finite receiver and the total incoming moles in its replacement volume.",
            ));
        }
        if incoming_mol.len() != self.species.len()
            || !incoming_mol
                .keys()
                .eq(self.species.iter().map(|state| &state.id))
        {
            return Err(invalid(
                "a receiver exchange needs exactly one incoming amount for every existing species, including explicit zeros",
            ));
        }
        if incoming_mol.values().any(|amount| *amount < Rational::ZERO) {
            return Err(invalid("incoming receiver moles must be nonnegative"));
        }
        if fraction.is_zero() && incoming_mol.values().any(|amount| !amount.is_zero()) {
            return Err(invalid(
                "a zero-fraction receiver exchange cannot introduce new moles",
            ));
        }
        let face_index = replaceable_face(&self.active_problem, face)?;
        let mut next = self.clone();
        let mut removed_by_species_mol = BTreeMap::new();
        for (state, input) in next.species.iter_mut().zip(self.active_problem.species()) {
            let boundary = match face {
                Face::Substrate => &input.substrate,
                Face::Top => &input.top,
            };
            let incoming = incoming_mol[&state.id];
            if matches!(boundary, MolarBoundary::Sealed { .. }) && !incoming.is_zero() {
                return Err(invalid(
                    "a sealed species cannot receive incoming receiver moles",
                ));
            }
            let node = if face_index == 0 {
                0
            } else {
                state.current_amount_mol.len() - 1
            };
            let (remaining, removed) = split_replacement(state.current_amount_mol[node], fraction)?;
            let added = numeric(incoming, "incoming receiver charge")?;
            let mixed = sum([remaining, added]);
            if !mixed.is_finite()
                || mixed < 0.0
                || mixed > receiver_amount_upper(boundary, &input.diffusion, f64::MAX)
            {
                return Err(invalid(MIXED_DOMAIN));
            }
            if let MolarBoundary::Partition {
                volume_m3,
                partition,
                ..
            } = boundary
            {
                let (charge, maximum) = state.receiver_charge[face_index].exchange(
                    fraction,
                    incoming,
                    volume_m3.checked_mul(partition.selected())?,
                    input.diffusion.valid_concentration_mol_m3().hi(),
                    self.active_problem.maximum_concentration_mol_m3[&input.id],
                )?;
                state.receiver_charge[face_index] = charge;
                next.active_problem
                    .maximum_concentration_mol_m3
                    .insert(input.id.clone(), maximum);
            }
            state.current_amount_mol[node] = mixed;
            state.wiped_by_face_mol[face_index].add(removed);
            state.introduced_by_face_mol[face_index].add(added);
            removed_by_species_mol.insert(state.id.clone(), removed);
        }
        next.audit()?;
        next.events
            .push(MolarFilmEvent::ReceiverExchange(MolarReceiverExchange {
                time_s: self.elapsed_s,
                face,
                fraction,
                source,
                removed_by_species_mol,
                incoming_by_species_mol: incoming_mol,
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
    /// partial removal with clean same-volume carrier, or `exchange_receiver`
    /// for a partial refill with explicitly declared tracked molecules.
    ///
    /// Geometry, temperature, state, diffusion, species identities, elapsed
    /// time and cumulative transport flux remain attached to the same history.
    /// Refusal never changes the caller's previous state.
    pub fn change_boundary(
        &self,
        face: Face,
        boundaries: BTreeMap<String, MolarBoundary>,
        source: String,
    ) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "exposure boundary-change source")?;
        let active_problem = with_face_boundaries(&self.active_problem, face, &boundaries)?;
        let previous_boundaries = self
            .active_problem
            .species()
            .iter()
            .map(|species| {
                let boundary = match face {
                    Face::Substrate => &species.substrate,
                    Face::Top => &species.top,
                };
                (species.id.clone(), boundary.clone())
            })
            .collect();
        let introduced_by_species_mol = boundaries
            .iter()
            .map(|(id, boundary)| {
                Ok((
                    id.clone(),
                    numeric(boundary.initial_mol(), "new boundary receiver charge")?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        let face_index = match face {
            Face::Substrate => 0,
            Face::Top => 1,
        };
        let mut next = self.clone();
        let mut retired_by_species_mol = BTreeMap::new();
        for state in &mut next.species {
            let node = if face_index == 0 {
                0
            } else {
                state.current_amount_mol.len() - 1
            };
            let old_amount = state.current_amount_mol[node];
            let new_amount = *introduced_by_species_mol.get(&state.id).ok_or_else(|| domain(
                "a boundary change omitted an existing species charge",
                "Declare exactly one boundary, including sealed or zero-charge boundaries, for every species.",
            ))?;
            state.retired_by_face_mol[face_index].add(old_amount);
            state.introduced_by_face_mol[face_index].add(new_amount);
            state.current_amount_mol[node] = new_amount;
            state.receiver_charge[face_index] =
                ReceiverCharge::Exact(boundaries[&state.id].initial_mol());
            retired_by_species_mol.insert(state.id.clone(), old_amount);
        }
        next.active_problem = active_problem;
        next.audit()?;
        next.events
            .push(MolarFilmEvent::BoundaryChange(MolarBoundaryChange {
                time_s: self.elapsed_s,
                face,
                source,
                previous_boundaries,
                boundaries,
                retired_by_species_mol,
                introduced_by_species_mol,
            }));
        Ok(next)
    }

    /// Impose temperature and sourced coefficients on the same physical
    /// receivers. Existing D/Gamma declarations must cover the complete new
    /// T/c/state domain, including both retained partition reservoirs. The
    /// model calculates no heating or swelling; dimensions and material state
    /// stay fixed under the explicit approximation premise.
    pub fn change_conditions(
        &self,
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.change_phase(temperature_k, conditions, None, source, fixed_geometry_premise)
    }

    /// Declare new molar D/Gamma supports and explicit selections for every
    /// species. Profiles, receiver amounts, inventories, elapsed time, fluxes,
    /// audits and cumulative work remain unchanged. No D(T) law is inferred.
    pub fn change_transport(
        &self,
        temperature_k: Rational,
        transport: BTreeMap<String, MolarTransportPhase>,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.change_phase(
            temperature_k, conditions, Some(transport), source, fixed_geometry_premise,
        )
    }

    fn change_phase(
        &self,
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        transport: Option<BTreeMap<String, MolarTransportPhase>>,
        source: String,
        fixed_geometry_premise: String,
    ) -> Result<Self> {
        self.check_event_budget()?;
        text_present(&source, "molar temperature/interface conditions source")?;
        text_present(&fixed_geometry_premise, "fixed-geometry temperature-excursion premise")?;
        let active_problem = self.active_problem.with_phase_conditions(
            temperature_k, &conditions, transport.as_ref(),
        )?;
        let previous_transport = transport.as_ref().map(|_| {
            self.active_problem.species().iter().map(|input| {
                (input.id.clone(), MolarTransportPhase::from_species(input))
            }).collect()
        });
        let capture = |problem: &MolarFilmProblem| {
            problem.species().iter().map(|input| {
                (input.id.clone(), [input.substrate.clone(), input.top.clone()])
            }).collect()
        };
        let previous_boundaries = capture(&self.active_problem);
        let boundaries = capture(&active_problem);
        let mut next = self.clone();
        next.active_problem = active_problem;
        next.audit()?;
        next.events.push(MolarFilmEvent::ConditionsChange(MolarConditionsChange {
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
            let total_error = state.amount_balance_relative_error();
            let node_error = state.node_balance_relative_error();
            if !total_error.is_finite()
                || !node_error.is_finite()
                || state
                    .current_amount_mol
                    .iter()
                    .chain(state.wiped_by_face_mol().iter())
                    .chain(state.retired_by_face_mol().iter())
                    .chain(state.introduced_by_face_mol().iter())
                    .any(|amount| !amount.is_finite() || *amount < 0.0)
            {
                return Err(domain(
                    "a film history left the nonnegative finite molar amount domain",
                    "Use supported numerical scales; no history amount is clipped or repaired.",
                ));
            }
            self.max_amount_balance_relative_error =
                self.max_amount_balance_relative_error.max(total_error);
            self.max_node_balance_relative_error =
                self.max_node_balance_relative_error.max(node_error);
        }
        if self.max_amount_balance_relative_error > self.amount_balance_relative_tolerance
            || self.max_node_balance_relative_error > self.amount_balance_relative_tolerance
        {
            return Err(domain(
                "film history no longer closes against its original inventory, introduced charges and per-species transfer/removal ledger",
                BALANCE_ADVICE,
            ));
        }
        Ok(())
    }
}

fn replaceable_face(problem: &MolarFilmProblem, face: Face) -> Result<usize> {
    let mut common: Option<(FilmReservoir, Rational)> = None;
    for species in problem.species() {
        let boundary = match face {
            Face::Substrate => &species.substrate,
            Face::Top => &species.top,
        };
        match boundary {
            MolarBoundary::Sealed { .. } => {}
            MolarBoundary::Partition {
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
    let Some((receiver, _)) = common else {
        return Err(domain(
            "the selected face has no finite receiver to replace",
            "Declare a finite partition receiver at the selected face.",
        ));
    };
    if problem.species().iter().any(|species| {
        let opposite = match face {
            Face::Substrate => &species.top,
            Face::Top => &species.substrate,
        };
        opposite.reservoir() == Some(receiver)
    }) {
        return Err(domain(
            "a face-scoped receiver withdrawal cannot use a receiver role also present at the opposite face",
            "Declare distinct physical receiver roles for independent faces. A shared cross-face bath needs an explicitly coupled withdrawal model covering every species.",
        ));
    }
    Ok(match face {
        Face::Substrate => 0,
        Face::Top => 1,
    })
}

fn split_replacement(amount: f64, fraction: Rational) -> Result<(f64, f64)> {
    if amount == 0.0 || fraction.is_zero() {
        return Ok((amount, 0.0));
    }
    if fraction == Rational::ONE {
        return Ok((0.0, amount));
    }
    // Compute the smaller arm directly. In particular, an exactly positive
    // 1-f must survive even when f itself would round to 1 in binary64.
    let (remaining, removed) = if fraction <= Rational::new(1, 2)? {
        let removed = amount * numeric(fraction, "replacement fraction")?;
        (amount - removed, removed)
    } else {
        let remaining =
            amount * numeric(Rational::ONE.checked_sub(fraction)?, "unreplaced fraction")?;
        (remaining, amount - remaining)
    };
    if !remaining.is_finite() || !removed.is_finite() || remaining <= 0.0 || removed <= 0.0 {
        return Err(domain(
            "a partial receiver replacement cannot preserve both positive molar portions numerically",
            "Use representable molar amount and fraction scales; no small retained or removed amount is rounded to zero.",
        ));
    }
    Ok((remaining, removed))
}

// Validate only the newly introduced physical boundary and retain old source
// profiles as provenance. Adding an obsolete original profile to a fresh charge
// would invent a new initial inventory and can overflow even when the actual
// continuing numerical chain is representable.
fn with_face_boundaries(
    problem: &MolarFilmProblem,
    face: Face,
    boundaries: &BTreeMap<String, MolarBoundary>,
) -> Result<MolarFilmProblem> {
    if boundaries.len() != problem.species().len()
        || !boundaries
            .keys()
            .eq(problem.species().iter().map(|input| &input.id))
    {
        return Err(invalid(
            "a molar boundary change needs exactly one boundary for every existing species",
        ));
    }
    let mut next = problem.clone();
    for input in &mut next.species {
        let boundary = &boundaries[&input.id];
        boundary.validate()?;
        numeric(boundary.initial_mol(), "new molar receiver charge")?;
        input.diffusion.validate_query_exact(
            next.geometry.temperature_k(),
            RationalInterval::new(
                Rational::ZERO,
                boundary.initial_film_equivalent_concentration_mol_m3()?,
            )?,
            next.geometry.state(),
        )?;
        let previous_maximum = next.maximum_concentration_mol_m3[&input.id];
        let maximum = previous_maximum
            .max(boundary.initial_film_equivalent_concentration_mol_m3()?);
        next.maximum_concentration_mol_m3.insert(input.id.clone(), maximum);
        match face {
            Face::Substrate => input.substrate = boundary.clone(),
            Face::Top => input.top = boundary.clone(),
        }
    }
    Ok(next)
}

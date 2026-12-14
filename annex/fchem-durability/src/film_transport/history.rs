//! Passive exposure histories retaining their exact reaction checkpoint.

use std::collections::BTreeMap;

use fchem_formula::Atom;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarFilmEvent, MolarFilmHistory, MolarFilmProblem, MolarTimeControl,
    MolarTransportPhase, RetainedBoundaryConditions,
};
use fchem_rung_meso::migration::Face;

use super::{
    CheckpointTransport, CheckpointTransportEvolution, moles, numeric, relative_error,
    reservoir_location,
};
use crate::{Location, Rational, Result, SpeciesBasis, undeclared};

/// An old contacting compartment, kept under its former physical role.
/// Its contents are numerical and never become an exact reaction-ledger entry.
#[derive(Clone, Debug, PartialEq)]
pub struct RetiredMolarCompartment {
    pub species: String,
    pub face: Face,
    pub location: Location,
    pub amount_mol: f64,
    pub event_index: usize,
}

/// A separately supplied, exact declared charge of new contacting material.
/// The source is a caller declaration; this record grants no measured authority.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntroducedMolarCompartment {
    pub species: String,
    pub face: Face,
    pub location: Location,
    pub amount_mol: Rational,
    pub source: String,
    pub event_index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumericalHistorySpeciesBalance {
    pub species: String,
    pub initial_mol: Rational,
    pub introduced_mol: Rational,
    pub expected_mol: Rational,
    /// All current, retained, wiped and retired compartments together.
    pub final_mol: f64,
    pub residual_mol: f64,
    pub relative_error: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumericalHistoryElementBalance {
    pub atom: Atom,
    pub initial_mol: Rational,
    pub introduced_mol: Rational,
    pub expected_mol: Rational,
    pub final_mol: f64,
    pub relative_error: f64,
}

/// Conservation diagnostics for a selected numerical exposure history.
/// Exact declarations plus new external charges determine the expected totals;
/// diagnostics do not certify total discretization error or physical accuracy.
#[derive(Clone, Debug, PartialEq)]
pub struct NumericalMolarHistoryAudit {
    pub species: Vec<NumericalHistorySpeciesBalance>,
    pub elements: Vec<NumericalHistoryElementBalance>,
    pub unchanged_charge_moles: Rational,
    pub unchanged_nonreacting_mass_kg: BTreeMap<String, Rational>,
}

/// A fixed-control passive history from one unchanged exact reaction checkpoint.
/// Each method returns a new audited value or refuses without modifying `self`.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckpointTransportHistory {
    binding: CheckpointTransport,
    transport: MolarFilmHistory,
    control: MolarTimeControl,
    retired: Vec<RetiredMolarCompartment>,
    introduced: Vec<IntroducedMolarCompartment>,
    audit: NumericalMolarHistoryAudit,
}

impl CheckpointTransport {
    /// Start a continuing passive scenario. Controls and the shared work budget
    /// are fixed for this history, including every subsequent temporal segment.
    pub fn history(&self, control: &MolarTimeControl) -> Result<CheckpointTransportHistory> {
        CheckpointTransportHistory::from_parts(self, MolarFilmHistory::new(&self.problem)?, control)
    }
}

impl CheckpointTransportEvolution {
    /// Continue the current numerical endpoint, preserving the original exact
    /// declarations and already spent solver work. No endpoint is rationalized.
    pub fn history(&self) -> Result<CheckpointTransportHistory> {
        CheckpointTransportHistory::from_parts(
            &self.binding,
            MolarFilmHistory::from_evolution(&self.transport)?,
            self.transport.control(),
        )
    }
}

fn check_receivers(problem: &MolarFilmProblem) -> Result<()> {
    let mut receiver_volumes = BTreeMap::new();
    for input in problem.species() {
        let mut previous = None;
        for boundary in [&input.substrate, &input.top] {
            if let Some(role) = boundary.reservoir() {
                let location = reservoir_location(role)?;
                if previous.as_ref() == Some(&location) {
                    return Err(undeclared(
                        "the same named receiver cannot be two independent face compartments for one species",
                    ));
                }
                previous = Some(location.clone());
                if let MolarBoundary::Partition { volume_m3, .. } = boundary
                    && let Some(volume) = receiver_volumes.insert(location, *volume_m3)
                    && volume != *volume_m3
                {
                    return Err(undeclared(
                        "a shared named finite receiver must have one physical volume across all species throughout the history",
                    ));
                }
            }
        }
    }
    Ok(())
}

impl CheckpointTransportHistory {
    fn from_parts(
        binding: &CheckpointTransport,
        transport: MolarFilmHistory,
        control: &MolarTimeControl,
    ) -> Result<Self> {
        check_receivers(transport.active_problem())?;
        let totals = binding.checkpoint.inventory().composition_totals()?;
        let mut history = Self {
            binding: binding.clone(),
            transport,
            control: control.clone(),
            retired: vec![],
            introduced: vec![],
            audit: NumericalMolarHistoryAudit {
                species: vec![],
                elements: vec![],
                unchanged_charge_moles: totals.charge_moles,
                unchanged_nonreacting_mass_kg: totals.mass_bins_kg,
            },
        };
        history.reconcile()?;
        Ok(history)
    }

    pub fn binding(&self) -> &CheckpointTransport {
        &self.binding
    }
    pub fn transport(&self) -> &MolarFilmHistory {
        &self.transport
    }
    pub fn control(&self) -> &MolarTimeControl {
        &self.control
    }
    pub fn audit(&self) -> &NumericalMolarHistoryAudit {
        &self.audit
    }
    pub fn retired(&self) -> &[RetiredMolarCompartment] {
        &self.retired
    }
    pub fn introduced(&self) -> &[IntroducedMolarCompartment] {
        &self.introduced
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    pub fn advance(&self, duration_s: Rational) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self.transport.advance(duration_s, &self.control)?;
        next.reconcile()?;
        Ok(next)
    }

    /// Replace the same fraction of every finite receiver at this face with a
    /// clean carrier. Removed molecules remain in the cumulative wipe inventory.
    pub fn replace_receiver(&self, face: Face, fraction: Rational, source: &str) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self
            .transport
            .replace_receiver(face, fraction, source.into())?;
        next.reconcile()?;
        Ok(next)
    }

    /// Exchange a well-mixed fraction of one finite receiver for the same
    /// carrier volume with an explicitly declared molecular composition.
    ///
    /// `incoming_mol` supplies the total moles in the incoming volume, with
    /// one entry for every transported species, including explicit zeros.
    /// Those amounts are not multiplied by `fraction` again. Removed material
    /// stays in the wipe inventory; new charges retain exact caller provenance.
    /// The surviving numerical receiver is never made into an exact checkpoint.
    pub fn exchange_receiver(
        &self,
        face: Face,
        fraction: Rational,
        incoming_mol: BTreeMap<String, Rational>,
        source: &str,
    ) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self
            .transport
            .exchange_receiver(face, fraction, incoming_mol, source.into())?;
        let event_index = next.transport.events().len() - 1;
        let Some(MolarFilmEvent::ReceiverExchange(event)) = next.transport.events().last() else {
            return Err(undeclared(
                "a receiver exchange did not retain its numerical event receipt",
            ));
        };
        for input in next.transport.active_problem().species() {
            let amount_mol = *event
                .incoming_by_species_mol()
                .get(&input.id)
                .ok_or_else(|| {
                    undeclared("a receiver exchange receipt omitted a transported species")
                })?;
            if amount_mol.is_zero() {
                continue;
            }
            let boundary = match event.face() {
                Face::Substrate => &input.substrate,
                Face::Top => &input.top,
            };
            let role = boundary.reservoir().ok_or_else(|| {
                undeclared("a positive receiver exchange charge has no physical reservoir")
            })?;
            next.introduced.push(IntroducedMolarCompartment {
                species: input.id.clone(),
                face: event.face(),
                location: reservoir_location(role)?,
                amount_mol,
                source: event.source().to_owned(),
                event_index,
            });
        }
        next.reconcile()?;
        Ok(next)
    }

    /// Replace one contacting environment with a complete species-wise map.
    /// Old face contents are retired under their original roles. New exact
    /// charges enter separately and cannot borrow an earlier retained inventory.
    pub fn change_boundary(
        &self,
        face: Face,
        boundaries: BTreeMap<String, MolarBoundary>,
        source: &str,
    ) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self
            .transport
            .change_boundary(face, boundaries, source.into())?;
        check_receivers(next.transport.active_problem())?;
        let event_index = next.transport.events().len() - 1;
        let Some(MolarFilmEvent::BoundaryChange(event)) = next.transport.events().last() else {
            return Err(undeclared(
                "a boundary change did not retain its numerical event receipt",
            ));
        };
        for (species, boundary) in event.previous_boundaries() {
            if let Some(role) = boundary.reservoir() {
                next.retired.push(RetiredMolarCompartment {
                    species: species.clone(),
                    face,
                    location: reservoir_location(role)?,
                    amount_mol: event.retired_by_species_mol()[species],
                    event_index,
                });
            }
        }
        for (species, boundary) in event.boundaries() {
            if let Some(role) = boundary.reservoir()
                && !boundary.initial_mol().is_zero()
            {
                next.introduced.push(IntroducedMolarCompartment {
                    species: species.clone(),
                    face,
                    location: reservoir_location(role)?,
                    amount_mol: boundary.initial_mol(),
                    source: boundary.source().to_owned(),
                    event_index,
                });
            }
        }
        next.reconcile()?;
        Ok(next)
    }

    /// Impose a new uniform temperature and interface coefficients while
    /// retaining the same physical receivers and their numerical contents.
    /// The current sourced diffusion and stable-phase declarations must cover
    /// the complete new condition. The exact reaction checkpoint, water
    /// identity, damage and all material ledgers are retained unchanged.
    pub fn change_conditions(
        &self,
        temperature_k: Rational,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: &str,
        fixed_geometry_premise: &str,
    ) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self.transport.change_conditions(
            temperature_k,
            conditions,
            source.into(),
            fixed_geometry_premise.into(),
        )?;
        check_receivers(next.transport.active_problem())?;
        next.reconcile()?;
        Ok(next)
    }

    /// Continue with explicitly selected, independently sourced molar mutual
    /// diffusivity and Gamma cards for every transported species. Changing a
    /// card does not move molecules, restart the profile, refill a receiver or
    /// refresh the history's numerical budget. No temperature dependence is
    /// inferred between the declared phases.
    pub fn change_transport(
        &self,
        temperature_k: Rational,
        transport: BTreeMap<String, MolarTransportPhase>,
        conditions: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
        source: &str,
        fixed_geometry_premise: &str,
    ) -> Result<Self> {
        let mut next = self.clone();
        next.transport = self.transport.change_transport(
            temperature_k,
            transport,
            conditions,
            source.into(),
            fixed_geometry_premise.into(),
        )?;
        check_receivers(next.transport.active_problem())?;
        next.reconcile()?;
        Ok(next)
    }

    /// Total numerical amount under one named role, including independently
    /// retained and retired compartments. Use `transport().species()` for live
    /// face amounts alone; retired liquid never becomes the new vapour receiver.
    pub fn amount_mol(&self, species: &str, location: &Location) -> Result<f64> {
        let original = moles(
            self.binding
                .checkpoint
                .inventory()
                .amount(species, location)?,
        )?;
        let Some((index, output)) = self
            .transport
            .species()
            .iter()
            .enumerate()
            .find(|(_, output)| output.id() == species)
        else {
            return numeric(original);
        };
        let mut amounts = Vec::new();
        if self.binding.retained.iter().any(|entry| {
            entry.declaration.species == species && entry.declaration.location == *location
        }) {
            amounts.push(numeric(original)?);
        }
        if *location == Location::Bulk {
            amounts.push(output.bulk_amount_mol());
        }
        if *location == Location::Wipe {
            amounts.push(output.wiped_amount_mol());
        }
        let input = &self.transport.active_problem().species()[index];
        for (boundary, amount) in [
            (&input.substrate, output.substrate_amount_mol()),
            (&input.top, output.top_amount_mol()),
        ] {
            if let Some(role) = boundary.reservoir()
                && reservoir_location(role)? == *location
            {
                amounts.push(amount);
            }
        }
        amounts.extend(self.retired.iter().filter_map(|entry| {
            (entry.species == species && entry.location == *location).then_some(entry.amount_mol)
        }));
        checked_sum(&amounts)
    }

    /// Water aliases the same species/compartment view, with no independent store.
    pub fn water_amount_mol(&self, location: &Location) -> Result<f64> {
        let id = self
            .binding
            .checkpoint
            .water_species()
            .ok_or_else(|| undeclared("this checkpoint has no declared water identity"))?;
        self.amount_mol(id, location)
    }

    fn reconcile(&mut self) -> Result<()> {
        let inventory = self.binding.checkpoint.inventory();
        let initial_atoms = inventory.composition_totals()?.atoms;
        let mut introduced_atoms = BTreeMap::<Atom, Rational>::new();
        let mut final_atoms = BTreeMap::<Atom, Vec<f64>>::new();
        let mut species_rows = Vec::new();
        let tolerance = self.control.amount_balance_relative_tolerance();
        for (id, declaration) in inventory.species() {
            let formula = match &declaration.basis {
                SpeciesBasis::Molecular { formula } | SpeciesBasis::BoundGroup { formula, .. } => {
                    formula
                }
                SpeciesBasis::NonreactingMass { .. } => continue,
            };
            let initial = moles(inventory.total(id)?)?;
            let introduced = self
                .introduced
                .iter()
                .filter(|entry| &entry.species == id)
                .try_fold(Rational::ZERO, |sum, entry| {
                    sum.checked_add(entry.amount_mol)
                })?;
            let expected = initial.checked_add(introduced)?;
            let final_mol =
                if let Some(output) = self.transport.species().iter().find(|s| s.id() == id) {
                    let mut amounts = vec![output.accounted_amount_mol()];
                    for entry in self
                        .binding
                        .retained
                        .iter()
                        .filter(|entry| &entry.declaration.species == id)
                    {
                        amounts.push(numeric(moles(entry.amount)?)?);
                    }
                    checked_sum(&amounts)?
                } else {
                    numeric(initial)?
                };
            let expected_numeric = numeric(expected)?;
            let error = relative_error(expected_numeric, final_mol);
            if !final_mol.is_finite() || final_mol < 0.0 || error > tolerance {
                return Err(undeclared(format!(
                    "numerical history does not close the full {id:?} inventory including new charges and removed material within the declared tolerance"
                )));
            }
            species_rows.push(NumericalHistorySpeciesBalance {
                species: id.clone(),
                initial_mol: initial,
                introduced_mol: introduced,
                expected_mol: expected,
                final_mol,
                residual_mol: final_mol - expected_numeric,
                relative_error: error,
            });
            for (atom, count) in formula.atoms() {
                let added = introduced.checked_mul(Rational::integer(*count as i128))?;
                let previous = introduced_atoms
                    .get(atom)
                    .copied()
                    .unwrap_or(Rational::ZERO);
                introduced_atoms.insert(*atom, previous.checked_add(added)?);
                final_atoms
                    .entry(*atom)
                    .or_default()
                    .push(final_mol * (*count as f64));
            }
        }
        let mut element_rows = Vec::new();
        for (atom, values) in final_atoms {
            let initial = initial_atoms.get(&atom).copied().unwrap_or(Rational::ZERO);
            let introduced = introduced_atoms
                .get(&atom)
                .copied()
                .unwrap_or(Rational::ZERO);
            let expected = initial.checked_add(introduced)?;
            let final_mol = checked_sum(&values)?;
            let error = relative_error(numeric(expected)?, final_mol);
            if error > tolerance {
                return Err(undeclared(
                    "numerical history does not close an elemental/isotope inventory including new external charges within the declared tolerance",
                ));
            }
            element_rows.push(NumericalHistoryElementBalance {
                atom,
                initial_mol: initial,
                introduced_mol: introduced,
                expected_mol: expected,
                final_mol,
                relative_error: error,
            });
        }
        self.audit.species = species_rows;
        self.audit.elements = element_rows;
        Ok(())
    }
}

fn checked_sum(values: &[f64]) -> Result<f64> {
    let (mut total, mut correction) = (0.0, 0.0);
    for &value in values {
        if !value.is_finite() || value < 0.0 {
            return Err(undeclared(
                "a numerical molar compartment is negative or nonfinite",
            ));
        }
        let corrected = value - correction;
        let next = total + corrected;
        correction = (next - total) - corrected;
        total = next;
    }
    if !total.is_finite() {
        return Err(undeclared("the accounted numerical molar sum is nonfinite"));
    }
    Ok(total)
}

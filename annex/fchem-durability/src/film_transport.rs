//! Bind an exact reaction checkpoint to a separate numerical molar transient.
//!
//! The checkpoint, its water identity, declarations, receipts and residue are
//! retained unchanged. There is no float-to-exact ledger continuation. Every
//! positive inventory entry is either transported or explicitly retained.

mod history;
pub use history::*;

use std::collections::{BTreeMap, BTreeSet};

use fchem_formula::Atom;
use fchem_rung_meso::film_migration::FilmReservoir;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarFilmEvolution, MolarFilmProblem, MolarTimeControl, evolve_molar,
};

use crate::{
    InventoryAmount, Location, MigrantState, Rational, Result, SpeciesBasis, text_field, undeclared,
};

/// Explicitly leave one complete checkpoint entry outside this transient.
/// The amount is derived from the checkpoint, never supplied a second time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedLocation {
    pub species: String,
    pub location: Location,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedInventoryEntry {
    pub declaration: RetainedLocation,
    pub amount: InventoryAmount,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportLocationBinding {
    pub species: String,
    pub substrate: Option<Location>,
    pub top: Option<Location>,
}

/// The complete exact input and explicitly bound numerical model.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckpointTransport {
    checkpoint: MigrantState,
    problem: MolarFilmProblem,
    locations: Vec<TransportLocationBinding>,
    retained: Vec<RetainedInventoryEntry>,
}

fn reservoir_location(role: FilmReservoir) -> Result<Location> {
    match role {
        FilmReservoir::Surface => Ok(Location::Surface),
        FilmReservoir::Counterface => Ok(Location::Counterface),
        FilmReservoir::ExternalMedium => Ok(Location::Medium),
        FilmReservoir::Vapour => Ok(Location::Vapour),
        FilmReservoir::Substrate => Err(undeclared(
            "the checkpoint has no separate substrate reservoir: choose its explicit counterface/medium/surface location at the substrate face",
        )),
    }
}

fn moles(amount: InventoryAmount) -> Result<Rational> {
    match amount {
        InventoryAmount::Moles(n) => Ok(n),
        InventoryAmount::MassKg(_) => Err(undeclared(
            "a nonreacting kg bin cannot be cast to moles; retain it explicitly outside the molar transient",
        )),
    }
}

fn numeric(value: Rational) -> Result<f64> {
    let number = value.numerator() as f64 / value.denominator() as f64;
    if !number.is_finite() || (number == 0.0 && !value.is_zero()) {
        return Err(undeclared(
            "a checkpoint amount is outside finite numerical capacity",
        ));
    }
    Ok(number)
}

fn relative_error(initial: f64, final_value: f64) -> f64 {
    if initial == 0.0 {
        if final_value == 0.0 {
            0.0
        } else {
            f64::INFINITY
        }
    } else {
        (final_value - initial).abs() / initial.abs()
    }
}

impl CheckpointTransport {
    pub fn new(
        checkpoint: &MigrantState,
        problem: MolarFilmProblem,
        retained: Vec<RetainedLocation>,
    ) -> Result<Self> {
        checkpoint.audit()?;
        if retained.len() > crate::MAX_INVENTORY_ENTRIES {
            return Err(undeclared(
                "retained declarations exceed the 2048-entry inventory bound",
            ));
        }
        let inventory = checkpoint.inventory();
        let mut assigned = BTreeSet::new();
        let mut receiver_volumes = BTreeMap::new();
        let mut locations = Vec::with_capacity(problem.species().len());
        for input in problem.species() {
            let declaration = inventory
                .species()
                .get(&input.id)
                .ok_or_else(|| undeclared(format!("unknown transported species {:?}", input.id)))?;
            match &declaration.basis {
                SpeciesBasis::Molecular { formula } if formula.charge() == 0 => {}
                SpeciesBasis::Molecular { .. } => {
                    return Err(undeclared(
                        "charged species require a coupled electrochemical transport provider; this checkpoint adapter transports neutral molecules only",
                    ));
                }
                SpeciesBasis::BoundGroup { .. } => {
                    return Err(undeclared(
                        "network-bound groups cannot be independently diffused; declare their unchanged retained inventory",
                    ));
                }
                SpeciesBasis::NonreactingMass { .. } => {
                    return Err(undeclared(
                        "a kg bin is not a molecular molar inventory; retain it explicitly without a molecular-weight conversion",
                    ));
                }
            }
            let bulk = input
                .profile
                .resolve(problem.geometry().cells())?
                .into_iter()
                .try_fold(Rational::ZERO, |total, n| total.checked_add(n))?;
            if bulk != moles(inventory.amount(&input.id, &Location::Bulk)?)? {
                return Err(undeclared(format!(
                    "the selected cell moles for {:?} do not equal its exact checkpoint bulk amount",
                    input.id,
                )));
            }
            assigned.insert((input.id.clone(), Location::Bulk));
            let mut faces = [None, None];
            for (index, boundary) in [&input.substrate, &input.top].into_iter().enumerate() {
                if let Some(role) = boundary.reservoir() {
                    let location = reservoir_location(role)?;
                    if let MolarBoundary::Partition { volume_m3, .. } = boundary {
                        if let Some(previous) =
                            receiver_volumes.insert(location.clone(), *volume_m3)
                            && previous != *volume_m3
                        {
                            return Err(undeclared(
                                "a shared named finite receiver must have one physical volume across all species",
                            ));
                        }
                    }
                    if !assigned.insert((input.id.clone(), location.clone())) {
                        return Err(undeclared(format!(
                            "the same {:?} inventory at {location} cannot supply two face compartments",
                            input.id,
                        )));
                    }
                    if boundary.initial_mol() != moles(inventory.amount(&input.id, &location)?)? {
                        return Err(undeclared(format!(
                            "the initial receiver moles for {:?} at {location} disagree with the checkpoint",
                            input.id,
                        )));
                    }
                    faces[index] = Some(location);
                }
            }
            locations.push(TransportLocationBinding {
                species: input.id.clone(),
                substrate: faces[0].clone(),
                top: faces[1].clone(),
            });
        }
        let mut retained_entries = Vec::with_capacity(retained.len());
        for declaration in retained {
            text_field(&declaration.reason, "retained-inventory reason")?;
            let amount = inventory.amount(&declaration.species, &declaration.location)?;
            if !assigned.insert((declaration.species.clone(), declaration.location.clone())) {
                return Err(undeclared(
                    "an inventory entry cannot be both transported and retained, or retained twice",
                ));
            }
            retained_entries.push(RetainedInventoryEntry {
                declaration,
                amount,
            });
        }
        for ((species, location), amount) in inventory.entries() {
            if !amount.value().is_zero() && !assigned.contains(&(species.clone(), location.clone()))
            {
                return Err(undeclared(format!(
                    "positive checkpoint entry {species:?} at {location} has no transport or explicit retention declaration",
                )));
            }
        }
        retained_entries.sort_by(|a, b| {
            (&a.declaration.species, &a.declaration.location)
                .cmp(&(&b.declaration.species, &b.declaration.location))
        });
        Ok(Self {
            checkpoint: checkpoint.clone(),
            problem,
            locations,
            retained: retained_entries,
        })
    }

    pub fn checkpoint(&self) -> &MigrantState {
        &self.checkpoint
    }
    pub fn problem(&self) -> &MolarFilmProblem {
        &self.problem
    }
    pub fn locations(&self) -> &[TransportLocationBinding] {
        &self.locations
    }
    pub fn retained(&self) -> &[RetainedInventoryEntry] {
        &self.retained
    }

    pub fn evolve(
        &self,
        duration_s: Rational,
        control: &MolarTimeControl,
    ) -> Result<CheckpointTransportEvolution> {
        let transport = evolve_molar(&self.problem, duration_s, control)?;
        let mut result = CheckpointTransportEvolution {
            binding: self.clone(),
            transport,
            audit: NumericalMolarAudit {
                species: vec![],
                elements: vec![],
                unchanged_charge_moles: self
                    .checkpoint
                    .inventory()
                    .composition_totals()?
                    .charge_moles,
                unchanged_nonreacting_mass_kg: self
                    .checkpoint
                    .inventory()
                    .composition_totals()?
                    .mass_bins_kg,
            },
        };
        result.reconcile(control.amount_balance_relative_tolerance())?;
        Ok(result)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumericalSpeciesBalance {
    pub species: String,
    pub initial_mol: Rational,
    pub final_mol: f64,
    pub residual_mol: f64,
    pub relative_error: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumericalElementBalance {
    pub atom: Atom,
    pub initial_mol: Rational,
    pub final_mol: f64,
    pub relative_error: f64,
}

/// Numerical conservation checks, not exact reaction closure or certified error.
/// Charge is exactly unchanged because every transported molecule is neutral;
/// all charged/bound groups and opaque kg bins remain at their original entries.
#[derive(Clone, Debug, PartialEq)]
pub struct NumericalMolarAudit {
    pub species: Vec<NumericalSpeciesBalance>,
    pub elements: Vec<NumericalElementBalance>,
    pub unchanged_charge_moles: Rational,
    pub unchanged_nonreacting_mass_kg: BTreeMap<String, Rational>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckpointTransportEvolution {
    binding: CheckpointTransport,
    transport: MolarFilmEvolution,
    audit: NumericalMolarAudit,
}

impl CheckpointTransportEvolution {
    pub fn binding(&self) -> &CheckpointTransport {
        &self.binding
    }
    pub fn transport(&self) -> &MolarFilmEvolution {
        &self.transport
    }
    pub fn audit(&self) -> &NumericalMolarAudit {
        &self.audit
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    /// One numerical view of the transported and explicitly retained molecular
    /// inventory. A missing legal checkpoint entry remains declared zero.
    pub fn amount_mol(&self, species: &str, location: &Location) -> Result<f64> {
        // Validate the species, location and molar basis even for sparse zeros.
        let original = moles(
            self.binding
                .checkpoint
                .inventory()
                .amount(species, location)?,
        )?;
        if let Some((index, at)) = self
            .binding
            .locations
            .iter()
            .enumerate()
            .find(|(_, at)| at.species == species)
        {
            let evolved = &self.transport.species()[index];
            if *location == Location::Bulk {
                return Ok(evolved.bulk_amount_mol());
            }
            if at.substrate.as_ref() == Some(location) {
                return Ok(evolved.substrate_amount_mol());
            }
            if at.top.as_ref() == Some(location) {
                return Ok(evolved.top_amount_mol());
            }
        }
        numeric(original)
    }

    /// Water borrows the same numerical inventory view; it has no second store.
    pub fn water_amount_mol(&self, location: &Location) -> Result<f64> {
        let id = self
            .binding
            .checkpoint
            .water_species()
            .ok_or_else(|| undeclared("this checkpoint has no declared water identity"))?;
        self.amount_mol(id, location)
    }

    fn reconcile(&mut self, tolerance: f64) -> Result<()> {
        let inventory = self.binding.checkpoint.inventory();
        let mut atoms = BTreeMap::<Atom, f64>::new();
        for (id, declaration) in inventory.species() {
            let formula = match &declaration.basis {
                SpeciesBasis::Molecular { formula } | SpeciesBasis::BoundGroup { formula, .. } => {
                    formula
                }
                SpeciesBasis::NonreactingMass { .. } => continue,
            };
            let initial = moles(inventory.total(id)?)?;
            let mut final_mol = 0.0;
            let mut locations: BTreeSet<Location> = inventory
                .entries()
                .keys()
                .filter(|(species, _)| species == id)
                .map(|(_, at)| at.clone())
                .collect();
            if let Some(binding) = self.binding.locations.iter().find(|at| &at.species == id) {
                locations.insert(Location::Bulk);
                locations.extend(binding.substrate.clone());
                locations.extend(binding.top.clone());
            }
            for at in locations {
                final_mol += self.amount_mol(id, &at)?;
            }
            let initial_numeric = numeric(initial)?;
            let error = relative_error(initial_numeric, final_mol);
            if !final_mol.is_finite() || final_mol < 0.0 || error > tolerance {
                return Err(undeclared(format!(
                    "numerical transport does not close the full {id:?} molar inventory within the declared tolerance"
                )));
            }
            self.audit.species.push(NumericalSpeciesBalance {
                species: id.clone(),
                initial_mol: initial,
                final_mol,
                residual_mol: final_mol - initial_numeric,
                relative_error: error,
            });
            for (atom, count) in formula.atoms() {
                *atoms.entry(*atom).or_default() += final_mol * (*count as f64);
            }
        }
        for (atom, initial) in inventory.composition_totals()?.atoms {
            let final_mol = atoms.get(&atom).copied().unwrap_or(0.0);
            let error = relative_error(numeric(initial)?, final_mol);
            if !final_mol.is_finite() || error > tolerance {
                return Err(undeclared(
                    "numerical transport does not close an elemental/isotope inventory within the declared tolerance",
                ));
            }
            self.audit.elements.push(NumericalElementBalance {
                atom,
                initial_mol: initial,
                final_mol,
                relative_error: error,
            });
        }
        Ok(())
    }
}

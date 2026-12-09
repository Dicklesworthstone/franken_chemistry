//! Transactional history and exact inventory reconciliation.

use crate::{
    BookedExtent, CompositionTotals, Direction, InventoryAmount, InventoryEntry, Location,
    MigrantTransition, MobileSpeciesInventory, PersistentChange, Rational, Result, WaterView,
    undeclared,
};
use std::collections::BTreeMap;

pub const MAX_HISTORY_STEPS: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionStep {
    pub transition: MigrantTransition,
    pub direction: Direction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionReceipt {
    /// One-based position in this history. Order is significant.
    pub step: usize,
    pub declaration: MigrantTransition,
    pub direction: Direction,
    pub extent: BookedExtent,
    /// Signed changes in the authoritative inventory, in mol or kg as declared.
    pub deltas: Vec<InventoryEntry>,
    pub element_and_charge_closed: bool,
}

/// Exact accounting for one named species at one location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceRow {
    pub species: String,
    pub location: Location,
    pub initial: InventoryAmount,
    pub current: InventoryAmount,
    pub transfer_delta: InventoryAmount,
    pub binding_delta: InventoryAmount,
    pub reaction_delta: InventoryAmount,
    pub residual: InventoryAmount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceReport {
    pub rows: Vec<BalanceRow>,
    /// Includes every free reservoir and the bound network groups; opaque,
    /// nonreacting mass bins close independently by their named species.
    pub initial_composition: CompositionTotals,
    pub final_composition: CompositionTotals,
    pub steps: usize,
}

/// Immutable, bounded history with one authoritative inventory.
///
/// Removed material stays in its medium, wipe, counterface or vapour reservoir.
/// A damage record is separate and cannot absorb mass. Water is borrowed from
/// the same inventory consumed by reactions; there is no independently writable
/// water amount. The full CoatingState response/coupling schema is not inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrantState {
    initial: MobileSpeciesInventory,
    inventory: MobileSpeciesInventory,
    water_species: Option<String>,
    ledger: Vec<TransitionReceipt>,
    residue: Vec<PersistentChange>,
}

impl MigrantState {
    pub fn new(inventory: MobileSpeciesInventory, water_species: Option<String>) -> Result<Self> {
        if let Some(id) = &water_species {
            inventory.water_view(id)?;
        }
        // Refuse an unrepresentable elemental inventory at intake, before any
        // history can be created. Exact arithmetic is checked throughout.
        inventory.composition_totals()?;
        Ok(Self {
            initial: inventory.clone(),
            inventory,
            water_species,
            ledger: Vec::new(),
            residue: Vec::new(),
        })
    }

    pub fn inventory(&self) -> &MobileSpeciesInventory {
        &self.inventory
    }

    pub fn initial_inventory(&self) -> &MobileSpeciesInventory {
        &self.initial
    }

    pub fn water(&self) -> Result<WaterView<'_>> {
        let id = self.water_species.as_deref().ok_or_else(|| {
            undeclared("this history has no declared water species; bind a molecular H2O entry")
        })?;
        self.inventory.water_view(id)
    }

    pub fn water_species(&self) -> Option<&str> {
        self.water_species.as_deref()
    }

    pub fn ledger(&self) -> &[TransitionReceipt] {
        &self.ledger
    }

    pub fn residue(&self) -> &[PersistentChange] {
        &self.residue
    }

    /// Apply one declared step, publishing no partial mutation on refusal.
    pub fn apply(&self, transition: &MigrantTransition, direction: Direction) -> Result<Self> {
        if self.ledger.len() >= MAX_HISTORY_STEPS {
            return Err(undeclared(format!(
                "migrant history exceeds its {MAX_HISTORY_STEPS}-step budget"
            )));
        }
        let (extent, deltas) = transition.prepare(&self.inventory, direction)?;
        let mut next_inventory = self.inventory.clone();
        // Mechanisms reject duplicate species/location terms. Physical transfer
        // has distinct endpoints. No ordering can hide net over-consumption.
        for delta in &deltas {
            next_inventory.add_delta(&delta.species, &delta.location, delta.amount)?;
        }
        if next_inventory.composition_totals()? != self.inventory.composition_totals()? {
            return Err(undeclared(format!(
                "transition {} does not close element, isotope-label, charge or nonreacting-bin inventories",
                transition.id()
            )));
        }
        let mut next = self.clone();
        next.inventory = next_inventory;
        if let MigrantTransition::PersistentDamage(event) = transition {
            next.residue.push(event.change.clone());
        }
        next.ledger.push(TransitionReceipt {
            step: self.ledger.len() + 1,
            declaration: transition.clone(),
            direction,
            extent,
            deltas,
            element_and_charge_closed: true,
        });
        // A sequence can keep small live amounts while accumulating very large
        // cancelling transfer/reaction channels. Refuse before publishing a
        // state whose required exact audit no longer fits the numeric budget.
        next.audit()?;
        Ok(next)
    }

    /// An all-or-nothing ordered batch; the original state survives any refusal.
    pub fn apply_sequence(&self, steps: &[TransitionStep]) -> Result<Self> {
        if steps.len() > MAX_HISTORY_STEPS.saturating_sub(self.ledger.len()) {
            return Err(undeclared(
                "transition batch exceeds the remaining history budget",
            ));
        }
        steps.iter().try_fold(self.clone(), |state, step| {
            state.apply(&step.transition, step.direction)
        })
    }

    /// Reconcile an externally supplied exact checkpoint against the booked
    /// history. Measurement uncertainty is not silently treated as exact data.
    /// Missing acid after hydrolysis, a stale second water store or an unbooked
    /// removal refuses even if someone attaches a persistent-damage label.
    pub fn audit_candidate(&self, candidate: &MobileSpeciesInventory) -> Result<()> {
        self.inventory.audit_same_amounts(candidate)
    }

    /// Reconstruct the per-location stoichiometric balance independently of the
    /// live inventory: current − initial = transfer + binding + reaction.
    pub fn audit(&self) -> Result<BalanceReport> {
        let mut rows = BTreeMap::<(String, Location), BalanceRow>::new();
        for ((species, location), amount) in self.initial.entries() {
            row(&mut rows, species, location, *amount).initial = *amount;
        }
        for ((species, location), amount) in self.inventory.entries() {
            row(&mut rows, species, location, *amount).current = *amount;
        }
        for receipt in &self.ledger {
            for delta in &receipt.deltas {
                let entry = row(&mut rows, &delta.species, &delta.location, delta.amount);
                match receipt.extent {
                    BookedExtent::Transfer(_) => {
                        entry.transfer_delta = entry.transfer_delta.checked_add(delta.amount)?;
                    }
                    BookedExtent::BindingMoles(_) => {
                        entry.binding_delta = entry.binding_delta.checked_add(delta.amount)?;
                    }
                    BookedExtent::ReactionMoles(_) => {
                        entry.reaction_delta = entry.reaction_delta.checked_add(delta.amount)?;
                    }
                    BookedExtent::Structural => {
                        return Err(undeclared(
                            "a structural event cannot contain a material delta",
                        ));
                    }
                }
            }
        }
        for entry in rows.values_mut() {
            entry.residual = residual(entry)?;
            if !entry.residual.value().is_zero() {
                return Err(undeclared(format!(
                    "unbooked amount for species {} at {:?}: exact residual {}",
                    entry.species,
                    entry.location,
                    entry.residual.value()
                )));
            }
        }
        let initial_composition = self.initial.composition_totals()?;
        let final_composition = self.inventory.composition_totals()?;
        if initial_composition != final_composition {
            return Err(undeclared(
                "history does not close element, charge or nonreacting-bin totals",
            ));
        }
        Ok(BalanceReport {
            rows: rows.into_values().collect(),
            initial_composition,
            final_composition,
            steps: self.ledger.len(),
        })
    }
}

/// Cancel opposite contributions before adding like signs. In particular,
/// `current - transfer` must not overflow before a compensating reaction is
/// subtracted. Keep subtraction as an operation, so a valid i128::MIN channel
/// need not first be negated into an unrepresentable positive rational.
fn residual(entry: &BalanceRow) -> Result<InventoryAmount> {
    let terms = [
        (entry.current.value(), false),
        (entry.initial.value(), true),
        (entry.transfer_delta.value(), true),
        (entry.binding_delta.value(), true),
        (entry.reaction_delta.value(), true),
    ];
    let (mut negative, mut positive): (Vec<_>, Vec<_>) = terms
        .into_iter()
        .partition(|(value, subtract)| !value.is_zero() && value.is_negative() != *subtract);
    let mut sum = Rational::ZERO;
    while !negative.is_empty() || !positive.is_empty() {
        let term = if sum.is_negative() {
            positive.pop().or_else(|| negative.pop())
        } else {
            negative.pop().or_else(|| positive.pop())
        };
        if let Some((value, subtract)) = term {
            sum = if subtract {
                sum.checked_sub(value)?
            } else {
                sum.checked_add(value)?
            };
        }
    }
    Ok(match entry.current {
        InventoryAmount::Moles(_) => InventoryAmount::Moles(sum),
        InventoryAmount::MassKg(_) => InventoryAmount::MassKg(sum),
    })
}

fn row<'a>(
    rows: &'a mut BTreeMap<(String, Location), BalanceRow>,
    species: &str,
    location: &Location,
    amount: InventoryAmount,
) -> &'a mut BalanceRow {
    rows.entry((species.to_owned(), location.clone()))
        .or_insert_with(|| {
            let zero = amount.zero_like();
            BalanceRow {
                species: species.to_owned(),
                location: location.clone(),
                initial: zero,
                current: zero,
                transfer_delta: zero,
                binding_delta: zero,
                reaction_delta: zero,
                residual: zero,
            }
        })
}

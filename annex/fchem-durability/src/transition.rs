//! Typed declarations. Reversibility belongs to a transition, never a species.

use crate::{
    InventoryAmount, InventoryEntry, Location, Mechanism, MobileSpeciesInventory, Rational, Result,
    text_field, undeclared,
};

/// Semantics and provenance of a caller-supplied extent/rate. No kinetic algebra is inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredLaw {
    pub source: String,
    pub semantics: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReverseLaw {
    Declared(DeclaredLaw),
    Irreversible { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionLaws {
    pub forward: DeclaredLaw,
    pub reverse: ReverseLaw,
}

impl TransitionLaws {
    fn validate(&self, direction: Direction) -> Result<()> {
        text_field(&self.forward.source, "forward-law source")?;
        text_field(&self.forward.semantics, "forward-law semantics")?;
        match &self.reverse {
            ReverseLaw::Declared(law) => {
                text_field(&law.source, "reverse-law source")?;
                text_field(&law.semantics, "reverse-law semantics")?;
            }
            ReverseLaw::Irreversible { reason } => {
                text_field(reason, "irreversibility reason")?;
                if direction == Direction::Reverse {
                    return Err(undeclared("an irreversible transition has no reverse law"));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalTransfer {
    pub id: String,
    pub species: String,
    pub from: Location,
    pub to: Location,
    pub amount: InventoryAmount,
    /// Named contacting face and boundary conditions for the declared transfer.
    pub boundary: String,
    pub laws: TransitionLaws,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChemicalChange {
    pub id: String,
    pub mechanism: Mechanism,
    /// Nonnegative forward extent in mol. The direction chooses the sign.
    pub extent_mol: Rational,
    pub laws: TransitionLaws,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    Crazing,
    ExtractionVoids,
    PlasticizerLoss,
}

/// A persistent structural record, not an additional material reservoir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistentChange {
    pub kind: DamageKind,
    pub description: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamageEvent {
    pub id: String,
    pub change: PersistentChange,
    pub laws: TransitionLaws,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrantTransition {
    Sorption(PhysicalTransfer),
    Desorption(PhysicalTransfer),
    Evaporation {
        transfer: PhysicalTransfer,
        volatility_source: String,
        face_mass_transfer_source: String,
    },
    ExtractionToMedium(PhysicalTransfer),
    WipeTransfer(PhysicalTransfer),
    CounterfaceTransfer(PhysicalTransfer),
    SurfaceMigration(PhysicalTransfer),
    Binding(ChemicalChange),
    Reaction(ChemicalChange),
    PersistentDamage(DamageEvent),
}

/// Separate signed extent channels; structural events never carry an amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookedExtent {
    Transfer(InventoryAmount),
    BindingMoles(Rational),
    ReactionMoles(Rational),
    Structural,
}

impl MigrantTransition {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Sorption(_) => "sorption",
            Self::Desorption(_) => "desorption",
            Self::Evaporation { .. } => "evaporation",
            Self::ExtractionToMedium(_) => "extraction-to-medium",
            Self::WipeTransfer(_) => "wipe-transfer",
            Self::CounterfaceTransfer(_) => "counterface-transfer",
            Self::SurfaceMigration(_) => "surface-migration",
            Self::Binding(_) => "binding",
            Self::Reaction(_) => "reaction",
            Self::PersistentDamage(_) => "persistent-damage",
        }
    }

    fn physical(&self) -> Option<&PhysicalTransfer> {
        match self {
            Self::Sorption(t)
            | Self::Desorption(t)
            | Self::ExtractionToMedium(t)
            | Self::WipeTransfer(t)
            | Self::CounterfaceTransfer(t)
            | Self::SurfaceMigration(t)
            | Self::Evaporation { transfer: t, .. } => Some(t),
            _ => None,
        }
    }

    pub fn id(&self) -> &str {
        if let Some(transfer) = self.physical() {
            return &transfer.id;
        }
        match self {
            Self::Binding(change) | Self::Reaction(change) => &change.id,
            Self::PersistentDamage(event) => &event.id,
            _ => unreachable!("physical transitions handled above"),
        }
    }

    pub fn laws(&self) -> &TransitionLaws {
        if let Some(transfer) = self.physical() {
            return &transfer.laws;
        }
        match self {
            Self::Binding(change) | Self::Reaction(change) => &change.laws,
            Self::PersistentDamage(event) => &event.laws,
            _ => unreachable!("physical transitions handled above"),
        }
    }

    pub(crate) fn prepare(
        &self,
        inventory: &MobileSpeciesInventory,
        direction: Direction,
    ) -> Result<(BookedExtent, Vec<InventoryEntry>)> {
        text_field(self.id(), "transition id")?;
        self.laws().validate(direction)?;
        if let Some(transfer) = self.physical() {
            return self.prepare_transfer(inventory, transfer, direction);
        }
        match self {
            Self::Binding(change) | Self::Reaction(change) => {
                if change.extent_mol.is_negative() {
                    return Err(undeclared(
                        "reaction/binding extent must be nonnegative mol",
                    ));
                }
                if matches!(self, Self::Binding(_)) && !change.mechanism.touches_network() {
                    return Err(undeclared(
                        "binding must explicitly book a bound network group",
                    ));
                }
                let mut deltas = change.mechanism.deltas(inventory, change.extent_mol)?;
                let signed = match direction {
                    Direction::Forward => change.extent_mol,
                    Direction::Reverse => {
                        for delta in &mut deltas {
                            delta.amount = negate(delta.amount)?;
                        }
                        change.extent_mol.checked_neg()?
                    }
                };
                let extent = if matches!(self, Self::Binding(_)) {
                    BookedExtent::BindingMoles(signed)
                } else {
                    BookedExtent::ReactionMoles(signed)
                };
                Ok((extent, deltas))
            }
            Self::PersistentDamage(event) => {
                text_field(&event.change.description, "persistent-change description")?;
                text_field(&event.change.source, "persistent-change source")?;
                if !matches!(event.laws.reverse, ReverseLaw::Irreversible { .. }) {
                    return Err(undeclared(
                        "persistent damage must explicitly be irreversible",
                    ));
                }
                Ok((BookedExtent::Structural, Vec::new()))
            }
            _ => unreachable!("physical transitions handled above"),
        }
    }

    fn prepare_transfer(
        &self,
        inventory: &MobileSpeciesInventory,
        transfer: &PhysicalTransfer,
        direction: Direction,
    ) -> Result<(BookedExtent, Vec<InventoryEntry>)> {
        text_field(&transfer.boundary, "transfer face and boundary")?;
        if transfer.amount.value().is_negative() {
            return Err(undeclared("physical transfer amount must be nonnegative"));
        }
        if transfer.from == transfer.to {
            return Err(undeclared(
                "physical transfer requires different reservoirs",
            ));
        }
        // Looking up both endpoints also checks the declared species/location basis.
        inventory.amount(&transfer.species, &transfer.from)?;
        inventory.amount(&transfer.species, &transfer.to)?;
        inventory.check_unit(&transfer.species, &transfer.from, transfer.amount)?;
        let film = |location: &Location| matches!(location, Location::Bulk | Location::Surface);
        let contacting = |location: &Location| {
            matches!(
                location,
                Location::Medium | Location::Counterface | Location::Vapour
            )
        };
        let endpoints_valid = match self {
            Self::Sorption(_) => contacting(&transfer.from) && film(&transfer.to),
            Self::Desorption(_) => film(&transfer.from) && contacting(&transfer.to),
            Self::Evaporation {
                volatility_source,
                face_mass_transfer_source,
                ..
            } => {
                text_field(volatility_source, "volatility source")?;
                text_field(face_mass_transfer_source, "face mass-transfer source")?;
                film(&transfer.from) && transfer.to == Location::Vapour
            }
            Self::ExtractionToMedium(_) => film(&transfer.from) && transfer.to == Location::Medium,
            Self::WipeTransfer(_) => film(&transfer.from) && transfer.to == Location::Wipe,
            Self::CounterfaceTransfer(_) => {
                film(&transfer.from) && transfer.to == Location::Counterface
            }
            Self::SurfaceMigration(_) => {
                transfer.from == Location::Bulk && transfer.to == Location::Surface
            }
            _ => false,
        };
        if !endpoints_valid {
            return Err(undeclared(format!(
                "{} has incompatible forward reservoirs",
                self.kind()
            )));
        }
        if matches!(self, Self::Sorption(_) | Self::Desorption(_))
            && !matches!(transfer.laws.reverse, ReverseLaw::Declared(_))
        {
            return Err(undeclared(
                "sorption/desorption requires a declared reverse law to the same reservoir",
            ));
        }
        let signed = match direction {
            Direction::Forward => transfer.amount,
            Direction::Reverse => negate(transfer.amount)?,
        };
        Ok((
            BookedExtent::Transfer(signed),
            vec![
                InventoryEntry {
                    species: transfer.species.clone(),
                    location: transfer.from.clone(),
                    amount: negate(signed)?,
                },
                InventoryEntry {
                    species: transfer.species.clone(),
                    location: transfer.to.clone(),
                    amount: signed,
                },
            ],
        ))
    }
}

pub(crate) fn negate(amount: InventoryAmount) -> Result<InventoryAmount> {
    Ok(match amount {
        InventoryAmount::Moles(value) => InventoryAmount::Moles(value.checked_neg()?),
        InventoryAmount::MassKg(value) => InventoryAmount::MassKg(value.checked_neg()?),
    })
}

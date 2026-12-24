//! Exact amounts in the coating's six mobile reservoirs and named network groups.
//!
//! Species identity is caller-declared identity, not formula identity: two isomers
//! may have the same elemental composition without sharing an inventory entry.
//! Molar amounts never pass through a molecular-weight conversion. Opaque mass
//! bins can be transferred, but carry no invented elemental composition.

use crate::undeclared;
use fchem_elements::{Rational, Result};
use fchem_formula::{Atom, Formula};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const MAX_INVENTORY_SPECIES: usize = 256;
pub const MAX_INVENTORY_ENTRIES: usize = 2048;
pub const MAX_INVENTORY_TEXT_BYTES: usize = 1024;

/// A quantity and its accounting basis. Signed values are useful for ledger
/// deltas; stored inventory amounts must be nonnegative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryAmount {
    Moles(Rational),
    MassKg(Rational),
}

impl InventoryAmount {
    pub const fn value(self) -> Rational {
        match self {
            Self::Moles(value) | Self::MassKg(value) => value,
        }
    }

    pub const fn zero_like(self) -> Self {
        match self {
            Self::Moles(_) => Self::Moles(Rational::ZERO),
            Self::MassKg(_) => Self::MassKg(Rational::ZERO),
        }
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self> {
        match (self, rhs) {
            (Self::Moles(a), Self::Moles(b)) => a.checked_add(b).map(Self::Moles),
            (Self::MassKg(a), Self::MassKg(b)) => a.checked_add(b).map(Self::MassKg),
            _ => Err(undeclared(
                "inventory arithmetic cannot mix molar and mass accounting bases".to_owned(),
            )),
        }
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self> {
        match (self, rhs) {
            (Self::Moles(a), Self::Moles(b)) => a.checked_sub(b).map(Self::Moles),
            (Self::MassKg(a), Self::MassKg(b)) => a.checked_sub(b).map(Self::MassKg),
            _ => Err(undeclared(
                "inventory arithmetic cannot mix molar and mass accounting bases".to_owned(),
            )),
        }
    }
}

/// The six physical reservoirs, plus the named network for a bound group.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum Location {
    Bulk,
    Surface,
    Wipe,
    Counterface,
    Medium,
    Vapour,
    Network(String),
}

impl Location {
    /// The reservoir kind; use `Display` to retain a network's identifier.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Bulk => "bulk",
            Self::Surface => "surface",
            Self::Wipe => "wipe",
            Self::Counterface => "counterface",
            Self::Medium => "medium",
            Self::Vapour => "vapour",
            Self::Network(_) => "network",
        }
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(network) => write!(f, "network:{network}"),
            _ => f.write_str(self.as_str()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpeciesBasis {
    Molecular { formula: Formula },
    BoundGroup { formula: Formula, network: String },
    NonreactingMass { description: String },
}

impl SpeciesBasis {
    fn zero(&self) -> InventoryAmount {
        match self {
            Self::Molecular { .. } | Self::BoundGroup { .. } => {
                InventoryAmount::Moles(Rational::ZERO)
            }
            Self::NonreactingMass { .. } => InventoryAmount::MassKg(Rational::ZERO),
        }
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::Molecular { formula } => validate_formula(formula),
            Self::BoundGroup { formula, network } => {
                validate_formula(formula)?;
                validate_text("bound-group network", network)
            }
            Self::NonreactingMass { description } => {
                validate_text("nonreacting mass description", description)
            }
        }
    }

    fn validate_location(&self, location: &Location) -> Result<()> {
        if let Location::Network(network) = location {
            validate_text("inventory network location", network)?;
        }
        match (self, location) {
            (Self::BoundGroup { network, .. }, Location::Network(at)) if network == at => Ok(()),
            (Self::BoundGroup { .. }, _) => Err(undeclared(
                "a bound group can occur only in its declared network".to_owned(),
            )),
            (_, Location::Network(_)) => Err(undeclared(
                "only a declared bound group can occupy a network location".to_owned(),
            )),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Species {
    pub id: String,
    pub basis: SpeciesBasis,
    pub source: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryEntry {
    pub species: String,
    pub location: Location,
    pub amount: InventoryAmount,
}

/// An authoritative inventory with immutable declarations and canonical sparse
/// entries. A missing entry is exactly zero in its species' declared basis.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MobileSpeciesInventory {
    species: BTreeMap<String, Species>,
    entries: BTreeMap<(String, Location), InventoryAmount>,
}

impl MobileSpeciesInventory {
    pub fn new(species: Vec<Species>, entries: Vec<InventoryEntry>) -> Result<Self> {
        if species.len() > MAX_INVENTORY_SPECIES || entries.len() > MAX_INVENTORY_ENTRIES {
            return Err(undeclared(format!(
                "inventory exceeds {MAX_INVENTORY_SPECIES} species or {MAX_INVENTORY_ENTRIES} entries"
            )));
        }
        let mut result = Self {
            species: BTreeMap::new(),
            entries: BTreeMap::new(),
        };
        for declaration in species {
            validate_text("species identifier", &declaration.id)?;
            validate_text("species source", &declaration.source)?;
            declaration.basis.validate()?;
            if result.species.contains_key(&declaration.id) {
                return Err(undeclared(format!(
                    "duplicate inventory species declaration: {}",
                    declaration.id
                )));
            }
            result.species.insert(declaration.id.clone(), declaration);
        }
        let mut seen = BTreeSet::new();
        for entry in entries {
            let key = (entry.species.clone(), entry.location.clone());
            if !seen.insert(key) {
                return Err(undeclared(format!(
                    "duplicate initial inventory entry for {} at {}",
                    entry.species, entry.location
                )));
            }
            result.add_delta(&entry.species, &entry.location, entry.amount)?;
        }
        Ok(result)
    }

    pub fn species(&self) -> &BTreeMap<String, Species> {
        &self.species
    }

    pub fn entries(&self) -> &BTreeMap<(String, Location), InventoryAmount> {
        &self.entries
    }

    pub fn amount(&self, species: &str, location: &Location) -> Result<InventoryAmount> {
        let declaration = self.declaration(species)?;
        declaration.basis.validate_location(location)?;
        Ok(self
            .entries
            .get(&(species.to_owned(), location.clone()))
            .copied()
            .unwrap_or_else(|| declaration.basis.zero()))
    }

    pub fn total(&self, species: &str) -> Result<InventoryAmount> {
        let mut total = self.declaration(species)?.basis.zero();
        for ((entry_species, _), amount) in &self.entries {
            if entry_species == species {
                total = total.checked_add(*amount)?;
            }
        }
        Ok(total)
    }

    /// A species is counted in one unit, mol or kg. An amount in the other one is refused with both units named.
    pub(crate) fn check_unit(
        &self,
        species: &str,
        location: &Location,
        amount: InventoryAmount,
    ) -> Result<()> {
        let reason = match (&self.declaration(species)?.basis, amount) {
            (SpeciesBasis::NonreactingMass { .. }, InventoryAmount::Moles(_)) => format!(
                "{species} is declared as a mass and counted in kg, but an amount at {location} is in mol"
            ),
            (
                SpeciesBasis::Molecular { .. } | SpeciesBasis::BoundGroup { .. },
                InventoryAmount::MassKg(_),
            ) => format!(
                "{species} is declared with a formula and counted in mol, but an amount at {location} is in kg; divide it by the molar mass, or declare {species} as a mass"
            ),
            _ => return Ok(()),
        };
        Err(undeclared(reason))
    }

    /// Apply one signed ledger delta transactionally. An overdraw, incompatible
    /// basis, illegal location, or arithmetic overflow leaves this inventory intact.
    pub(crate) fn add_delta(
        &mut self,
        species: &str,
        location: &Location,
        delta: InventoryAmount,
    ) -> Result<()> {
        let previous = self.amount(species, location)?;
        self.check_unit(species, location, delta)?;
        let next = previous.checked_add(delta)?;
        if next.value().is_negative() {
            return Err(undeclared(format!(
                "inventory delta overdraws {species} at {location}"
            )));
        }
        let key = (species.to_owned(), location.clone());
        if next.value().is_zero() {
            self.entries.remove(&key);
        } else {
            if self.entries.len() >= MAX_INVENTORY_ENTRIES && !self.entries.contains_key(&key) {
                return Err(undeclared(format!(
                    "inventory exceeds {MAX_INVENTORY_ENTRIES} nonzero entries"
                )));
            }
            self.entries.insert(key, next);
        }
        Ok(())
    }

    /// Compare an observed state with the ledger's expected state, including
    /// species declarations and every reservoir. Totals alone cannot detect an
    /// undeclared transfer, a renamed species, or an altered amount basis.
    pub fn audit_same_amounts(&self, other: &Self) -> Result<()> {
        if self.species != other.species {
            return Err(undeclared(
                "inventory species declarations differ from the declared ledger state".to_owned(),
            ));
        }
        if self.entries != other.entries {
            return Err(undeclared(
                "inventory reservoir amounts differ from the declared ledger state".to_owned(),
            ));
        }
        Ok(())
    }

    /// Exact molar atom and charge totals, including network groups. Mass-only
    /// bins remain separate by species and are never assigned a guessed formula.
    pub fn composition_totals(&self) -> Result<CompositionTotals> {
        let mut totals = CompositionTotals {
            atoms: BTreeMap::new(),
            charge_moles: Rational::ZERO,
            mass_bins_kg: BTreeMap::new(),
        };
        for ((species, _), amount) in &self.entries {
            let declaration = self.declaration(species)?;
            match (&declaration.basis, *amount) {
                (
                    SpeciesBasis::Molecular { formula } | SpeciesBasis::BoundGroup { formula, .. },
                    InventoryAmount::Moles(moles),
                ) => {
                    for (atom, count) in formula.atoms() {
                        let contribution = moles.checked_mul(Rational::integer(*count))?;
                        let total = totals.atoms.entry(*atom).or_insert(Rational::ZERO);
                        *total = total.checked_add(contribution)?;
                    }
                    totals.charge_moles = totals
                        .charge_moles
                        .checked_add(moles.checked_mul(Rational::integer(formula.charge()))?)?;
                }
                (SpeciesBasis::NonreactingMass { .. }, InventoryAmount::MassKg(mass)) => {
                    let total = totals
                        .mass_bins_kg
                        .entry(species.clone())
                        .or_insert(Rational::ZERO);
                    *total = total.checked_add(mass)?;
                }
                _ => {
                    return Err(undeclared(format!(
                        "inventory amount basis disagrees with species {species}"
                    )));
                }
            }
        }
        Ok(totals)
    }

    /// Borrow the authoritative neutral, ordinary-isotope water species. The
    /// view stores no water quantity and cannot diverge from this inventory.
    pub fn water_view(&self, species: &str) -> Result<WaterView<'_>> {
        let declaration = self.declaration(species)?;
        let water_formula = Formula::parse("H2O")?;
        match &declaration.basis {
            SpeciesBasis::Molecular { formula } if *formula == water_formula => {
                // Two ordinary molecular-water identities could make the view
                // remain stale while a reaction consumes its hidden alias.
                // Even a currently empty alias is an independently writable
                // future store, so uniqueness applies to declarations.
                if self.species.values().any(|other| {
                    other.id != declaration.id
                        && matches!(
                            &other.basis,
                            SpeciesBasis::Molecular { formula } if *formula == water_formula
                        )
                }) {
                    return Err(undeclared(
                        "water view requires one authoritative molecular H2O declaration; merge ordinary-water aliases into its reservoir entries".to_owned(),
                    ));
                }
                Ok(WaterView {
                    inventory: self,
                    species: &declaration.id,
                })
            }
            _ => Err(undeclared(format!(
                "water view requires a neutral molecular H2O species, not {species}"
            ))),
        }
    }

    fn declaration(&self, species: &str) -> Result<&Species> {
        validate_text("species identifier", species)?;
        self.species
            .get(species)
            .ok_or_else(|| undeclared(format!("undeclared inventory species: {species}")))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositionTotals {
    pub atoms: BTreeMap<Atom, Rational>,
    pub charge_moles: Rational,
    pub mass_bins_kg: BTreeMap<String, Rational>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WaterView<'a> {
    inventory: &'a MobileSpeciesInventory,
    species: &'a str,
}

impl WaterView<'_> {
    pub fn at(&self, location: &Location) -> Result<Rational> {
        match self.inventory.amount(self.species, location)? {
            InventoryAmount::Moles(value) => Ok(value),
            InventoryAmount::MassKg(_) => Err(undeclared(
                "water view cannot read a mass-only amount".to_owned(),
            )),
        }
    }

    pub fn total(&self) -> Result<Rational> {
        match self.inventory.total(self.species)? {
            InventoryAmount::Moles(value) => Ok(value),
            InventoryAmount::MassKg(_) => Err(undeclared(
                "water view cannot read a mass-only amount".to_owned(),
            )),
        }
    }
}

fn validate_text(field: &str, value: &str) -> Result<()> {
    crate::text_field(value, field)
}

fn validate_formula(formula: &Formula) -> Result<()> {
    validate_text("inventory formula", &formula.canonical())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fchem_elements::Element;

    fn q(n: i128, d: i128) -> Rational {
        Rational::new(n, d).unwrap()
    }

    fn molecular(id: &str, formula: &str) -> Species {
        Species {
            id: id.to_owned(),
            basis: SpeciesBasis::Molecular {
                formula: Formula::parse(formula).unwrap(),
            },
            source: "declared synthetic fixture".to_owned(),
        }
    }

    fn entry(species: &str, location: Location, amount: InventoryAmount) -> InventoryEntry {
        InventoryEntry {
            species: species.to_owned(),
            location,
            amount,
        }
    }

    #[test]
    fn signed_deltas_keep_their_exact_basis() {
        let a = InventoryAmount::Moles(q(1, 3));
        let b = InventoryAmount::Moles(q(1, 2));
        assert_eq!(a.checked_sub(b).unwrap(), InventoryAmount::Moles(q(-1, 6)));
        assert_eq!(a.checked_add(b).unwrap(), InventoryAmount::Moles(q(5, 6)));
        assert!(a.checked_add(InventoryAmount::MassKg(q(1, 3))).is_err());
        assert!(
            a.checked_sub(InventoryAmount::MassKg(Rational::ZERO))
                .is_err()
        );
        assert_eq!(
            InventoryAmount::MassKg(q(-7, 3)).zero_like(),
            InventoryAmount::MassKg(Rational::ZERO)
        );
    }

    #[test]
    fn distinct_species_with_the_same_formula_do_not_merge() {
        let inventory = MobileSpeciesInventory::new(
            vec![
                molecular("ethanol", "C2H6O"),
                molecular("dimethyl-ether", "C2H6O"),
            ],
            vec![
                entry("ethanol", Location::Bulk, InventoryAmount::Moles(q(1, 3))),
                entry(
                    "dimethyl-ether",
                    Location::Bulk,
                    InventoryAmount::Moles(q(2, 3)),
                ),
            ],
        )
        .unwrap();
        assert_eq!(inventory.species().len(), 2);
        assert_eq!(
            inventory.total("ethanol").unwrap(),
            InventoryAmount::Moles(q(1, 3))
        );
        assert_eq!(
            inventory.total("dimethyl-ether").unwrap(),
            InventoryAmount::Moles(q(2, 3))
        );
        assert_eq!(
            inventory.amount("ethanol", &Location::Vapour).unwrap(),
            InventoryAmount::Moles(Rational::ZERO)
        );
        assert!(inventory.amount("missing", &Location::Bulk).is_err());
    }

    #[test]
    fn initial_duplicates_refuse_even_if_the_first_entry_is_zero() {
        let water = molecular("water", "H2O");
        assert!(MobileSpeciesInventory::new(vec![water.clone(), water.clone()], vec![]).is_err());
        assert!(
            MobileSpeciesInventory::new(
                vec![water],
                vec![
                    entry(
                        "water",
                        Location::Bulk,
                        InventoryAmount::Moles(Rational::ZERO)
                    ),
                    entry(
                        "water",
                        Location::Bulk,
                        InventoryAmount::Moles(Rational::ONE)
                    ),
                ],
            )
            .is_err()
        );
    }

    #[test]
    fn deltas_are_atomic_and_zero_entries_are_canonical() {
        let mut inventory = MobileSpeciesInventory::new(
            vec![molecular("water", "H2O")],
            vec![entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(q(1, 2)),
            )],
        )
        .unwrap();
        let original = inventory.clone();
        for invalid in [
            InventoryAmount::Moles(q(-3, 4)),
            InventoryAmount::MassKg(q(1, 4)),
        ] {
            assert!(
                inventory
                    .add_delta("water", &Location::Bulk, invalid)
                    .is_err()
            );
            assert_eq!(inventory, original);
        }
        inventory
            .add_delta("water", &Location::Bulk, InventoryAmount::Moles(q(-1, 2)))
            .unwrap();
        assert!(inventory.entries().is_empty());
        let empty = MobileSpeciesInventory::new(vec![molecular("water", "H2O")], vec![]).unwrap();
        inventory.audit_same_amounts(&empty).unwrap();
        assert!(
            MobileSpeciesInventory::new(
                vec![molecular("water", "H2O")],
                vec![entry(
                    "water",
                    Location::Bulk,
                    InventoryAmount::Moles(q(-1, 2))
                )],
            )
            .is_err()
        );
    }

    #[test]
    fn network_groups_and_free_species_have_distinct_locations() {
        let bound = Species {
            id: "ester".to_owned(),
            basis: SpeciesBasis::BoundGroup {
                formula: Formula::parse("C2H4O2").unwrap(),
                network: "coating".to_owned(),
            },
            source: "declared reacting-group fixture".to_owned(),
        };
        let mass = Species {
            id: "sol".to_owned(),
            basis: SpeciesBasis::NonreactingMass {
                description: "opaque oligomer bin".to_owned(),
            },
            source: "declared mass fixture".to_owned(),
        };
        let inventory =
            MobileSpeciesInventory::new(vec![molecular("water", "H2O"), bound, mass], vec![])
                .unwrap();
        for location in [
            Location::Bulk,
            Location::Surface,
            Location::Wipe,
            Location::Counterface,
            Location::Medium,
            Location::Vapour,
        ] {
            assert_eq!(
                inventory.amount("water", &location).unwrap(),
                InventoryAmount::Moles(Rational::ZERO)
            );
            assert_eq!(
                inventory.amount("sol", &location).unwrap(),
                InventoryAmount::MassKg(Rational::ZERO)
            );
            assert!(inventory.amount("ester", &location).is_err());
        }
        let network = Location::Network("coating".to_owned());
        assert_eq!(
            inventory.amount("ester", &network).unwrap(),
            InventoryAmount::Moles(Rational::ZERO)
        );
        assert!(inventory.amount("water", &network).is_err());
        assert!(inventory.amount("sol", &network).is_err());
        assert!(
            inventory
                .amount("ester", &Location::Network("different".to_owned()))
                .is_err()
        );
    }

    #[test]
    fn composition_includes_bound_groups_labels_charge_and_separate_mass_bins() {
        let bound = Species {
            id: "labelled-group".to_owned(),
            basis: SpeciesBasis::BoundGroup {
                formula: Formula::parse("[13]CO2-").unwrap(),
                network: "coating".to_owned(),
            },
            source: "synthetic group fixture".to_owned(),
        };
        let mass = Species {
            id: "sol".to_owned(),
            basis: SpeciesBasis::NonreactingMass {
                description: "opaque oligomer bin".to_owned(),
            },
            source: "synthetic mass fixture".to_owned(),
        };
        let inventory = MobileSpeciesInventory::new(
            vec![
                molecular("water", "H2O"),
                molecular("sodium", "Na+"),
                bound,
                mass,
            ],
            vec![
                entry(
                    "water",
                    Location::Bulk,
                    InventoryAmount::Moles(Rational::integer(2)),
                ),
                entry("sodium", Location::Medium, InventoryAmount::Moles(q(1, 2))),
                entry(
                    "labelled-group",
                    Location::Network("coating".to_owned()),
                    InventoryAmount::Moles(q(1, 2)),
                ),
                entry("sol", Location::Bulk, InventoryAmount::MassKg(q(1, 5))),
                entry(
                    "sol",
                    Location::Counterface,
                    InventoryAmount::MassKg(q(1, 5)),
                ),
            ],
        )
        .unwrap();
        let totals = inventory.composition_totals().unwrap();
        let atom = |symbol, isotope| Atom {
            element: Element::parse(symbol).unwrap(),
            isotope,
        };
        assert_eq!(totals.atoms[&atom("H", None)], Rational::integer(4));
        assert_eq!(totals.atoms[&atom("O", None)], Rational::integer(3));
        assert_eq!(totals.atoms[&atom("C", Some(13))], q(1, 2));
        assert!(!totals.atoms.contains_key(&atom("C", None)));
        assert_eq!(totals.charge_moles, Rational::ZERO);
        assert_eq!(totals.mass_bins_kg["sol"], q(2, 5));
    }

    #[test]
    fn water_is_a_borrowed_view_after_uptake_and_consumption() {
        let mut inventory = MobileSpeciesInventory::new(
            vec![
                molecular("water", "H2O"),
                molecular("heavy-water", "[2]H2O"),
                molecular("hydronium", "H3O+"),
            ],
            vec![entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(q(5, 10_000)),
            )],
        )
        .unwrap();
        assert_eq!(
            inventory.water_view("water").unwrap().total().unwrap(),
            q(5, 10_000)
        );
        inventory
            .add_delta(
                "water",
                &Location::Bulk,
                InventoryAmount::Moles(q(-2, 10_000)),
            )
            .unwrap();
        let view = inventory.water_view("water").unwrap();
        assert_eq!(view.at(&Location::Bulk).unwrap(), q(3, 10_000));
        assert_eq!(view.at(&Location::Vapour).unwrap(), Rational::ZERO);
        assert_eq!(
            view.total().unwrap(),
            inventory.total("water").unwrap().value()
        );
        assert!(inventory.water_view("heavy-water").is_err());
        assert!(inventory.water_view("hydronium").is_err());
    }

    #[test]
    fn water_view_refuses_duplicate_molecular_water_even_when_alias_is_empty() {
        for alias_amount in [Rational::ZERO, q(5, 10_000)] {
            let inventory = MobileSpeciesInventory::new(
                vec![
                    molecular("water-display", "H2O"),
                    molecular("water-reactive", "H2O"),
                ],
                vec![
                    entry(
                        "water-display",
                        Location::Bulk,
                        InventoryAmount::Moles(q(5, 10_000)),
                    ),
                    entry(
                        "water-reactive",
                        Location::Bulk,
                        InventoryAmount::Moles(alias_amount),
                    ),
                ],
            )
            .unwrap();
            for name in ["water-display", "water-reactive"] {
                assert_eq!(
                    inventory.water_view(name).unwrap_err().code,
                    fchem_elements::RefusalCode::DurabilityTransitionUndeclared
                );
            }
        }
        let bound_water = Species {
            id: "bound-water-group".to_owned(),
            basis: SpeciesBasis::BoundGroup {
                formula: Formula::parse("H2O").unwrap(),
                network: "coating".to_owned(),
            },
            source: "synthetic bound-group fixture".to_owned(),
        };
        let distinct = MobileSpeciesInventory::new(
            vec![
                molecular("water", "H2O"),
                molecular("heavy-water", "[2]H2O"),
                bound_water,
            ],
            vec![entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(q(5, 10_000)),
            )],
        )
        .unwrap();
        assert_eq!(
            distinct.water_view("water").unwrap().total().unwrap(),
            q(5, 10_000)
        );
        assert!(distinct.water_view("bound-water-group").is_err());
    }

    #[test]
    fn audit_rejects_unbooked_relocation_and_changed_declarations() {
        let species = molecular("water", "H2O");
        let initial = MobileSpeciesInventory::new(
            vec![species.clone()],
            vec![entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(Rational::ONE),
            )],
        )
        .unwrap();
        let moved = MobileSpeciesInventory::new(
            vec![species.clone()],
            vec![entry(
                "water",
                Location::Wipe,
                InventoryAmount::Moles(Rational::ONE),
            )],
        )
        .unwrap();
        assert_eq!(
            initial.total("water").unwrap(),
            moved.total("water").unwrap()
        );
        assert!(initial.audit_same_amounts(&moved).is_err());
        let mut changed = species;
        changed.source = "different declaration".to_owned();
        let changed = MobileSpeciesInventory::new(
            vec![changed],
            vec![entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(Rational::ONE),
            )],
        )
        .unwrap();
        assert!(initial.audit_same_amounts(&changed).is_err());
    }

    #[test]
    fn input_limits_are_checked_before_accepting_state() {
        let mut long = molecular("water", "H2O");
        long.source = "x".repeat(MAX_INVENTORY_TEXT_BYTES + 1);
        assert!(MobileSpeciesInventory::new(vec![long], vec![]).is_err());
        let declarations = (0..=MAX_INVENTORY_SPECIES)
            .map(|i| molecular(&format!("water-{i}"), "H2O"))
            .collect();
        assert!(MobileSpeciesInventory::new(declarations, vec![]).is_err());
        let entries = vec![
            entry(
                "water",
                Location::Bulk,
                InventoryAmount::Moles(Rational::ZERO)
            );
            MAX_INVENTORY_ENTRIES + 1
        ];
        assert!(MobileSpeciesInventory::new(vec![molecular("water", "H2O")], entries).is_err());
    }
}

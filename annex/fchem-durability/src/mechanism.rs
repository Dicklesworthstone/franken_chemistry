//! Conservation checks for declared molecular and reacting-group mechanisms.
//!
//! Formula conservation does not identify a molecule, establish a mechanism, or
//! supply a reaction rate. Named species and their locations survive into every
//! delta, including isomers and network-bound groups with the same formula.

use crate::inventory::{
    InventoryAmount, InventoryEntry, Location, MobileSpeciesInventory, SpeciesBasis,
};
use crate::{MigrantTransition, ReverseLaw, text_field, undeclared};
use fchem_elements::{Rational, Result};
use fchem_formula::conservation::crnt::{NetworkReaction, NetworkStructure};
use fchem_formula::conservation::verify_reaction_with_label_count;
use std::collections::{BTreeMap, BTreeSet};

/// Maximum number of named species/location terms in a declared mechanism.
pub const MAX_MECHANISM_TERMS: usize = 128;

/// A signed exact stoichiometric coefficient: negative consumes, positive forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoichiometricTerm {
    pub species: String,
    pub location: Location,
    pub coefficient: Rational,
}

/// Authored stoichiometry, without an inferred direction, rate, or feasibility.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mechanism {
    pub id: String,
    pub source: String,
    pub terms: Vec<StoichiometricTerm>,
}

/// One consuming species/location that attains the forward extent bound.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LimitingReactant {
    pub species: String,
    pub location: Location,
}

/// Exact available forward extent in the original authored coefficient scale.
/// This is an inventory bound, not a kinetic or equilibrium prediction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtentLimit {
    pub maximum_mol: Rational,
    /// Every tied consuming entry, ordered by species and location.
    pub limiting: Vec<LimitingReactant>,
}

/// The conservation laws and deficiency of the reactions and bindings among `transitions`, or `None` if there are none.
///
/// A declared reverse law adds the reverse reaction. A species in two locations counts as two, named
/// `species@location`. Physical transfers are left out, because the theorem behind
/// [`NetworkStructure::mass_action_verdict`] covers only mass-action reactions.
pub fn reaction_structure<'a>(
    inventory: &MobileSpeciesInventory,
    transitions: impl IntoIterator<Item = &'a MigrantTransition>,
) -> Result<Option<NetworkStructure>> {
    let mut species = BTreeMap::new();
    let mut reactions = Vec::new();
    for transition in transitions {
        let (MigrantTransition::Binding(change) | MigrantTransition::Reaction(change)) = transition
        else {
            continue;
        };
        change.mechanism.validate(inventory)?;
        let (mut reactants, mut products) = (Vec::new(), Vec::new());
        for term in &change.mechanism.terms {
            let name = format!("{}@{}", term.species, term.location);
            if let Some(
                SpeciesBasis::Molecular { formula } | SpeciesBasis::BoundGroup { formula, .. },
            ) = inventory.species().get(&term.species).map(|s| &s.basis)
            {
                species.insert(name.clone(), formula.clone());
            }
            if term.coefficient.is_negative() {
                reactants.push((name, term.coefficient.checked_neg()?));
            } else {
                products.push((name, term.coefficient));
            }
        }
        let id = &change.mechanism.id;
        let mut steps = vec![NetworkReaction {
            id: id.clone(),
            reactants: reactants.clone(),
            products: products.clone(),
        }];
        if matches!(change.laws.reverse, ReverseLaw::Declared(_)) {
            steps.push(NetworkReaction {
                id: format!("{id} reversed"),
                reactants: products,
                products: reactants,
            });
        }
        for step in steps {
            if !reactions.contains(&step) {
                reactions.push(step);
            }
        }
    }
    if reactions.is_empty() {
        return Ok(None);
    }
    NetworkStructure::analyze(&species, &reactions).map(Some)
}

impl Mechanism {
    /// Check declarations, amount bases, elements, charge, and isotope labels.
    ///
    /// A species need not have an existing nonzero entry: products may be absent
    /// initially. Availability and atomic application belong to the ledger.
    pub fn validate(&self, inventory: &MobileSpeciesInventory) -> Result<()> {
        text_field(&self.id, "mechanism id")?;
        text_field(&self.source, "mechanism source")?;
        if self.terms.is_empty() || self.terms.len() > MAX_MECHANISM_TERMS {
            return Err(undeclared(
                "a mechanism needs between 1 and 128 named stoichiometric terms",
            ));
        }
        let mut identities = BTreeSet::new();
        let mut reactant = false;
        let mut product = false;
        let mut formula_terms = Vec::with_capacity(self.terms.len());
        let mut formula_groups: BTreeMap<String, Vec<Rational>> = BTreeMap::new();
        let mut species_groups: BTreeMap<String, Vec<Rational>> = BTreeMap::new();
        for term in &self.terms {
            if term.coefficient.is_zero() {
                return Err(undeclared(
                    "a stoichiometric term cannot have zero coefficient",
                ));
            }
            if !identities.insert((&term.species, &term.location)) {
                return Err(undeclared(format!(
                    "mechanism {} repeats species {} at the same location",
                    self.id, term.species
                )));
            }
            let species = inventory.species().get(&term.species).ok_or_else(|| {
                undeclared(format!(
                    "mechanism names undeclared species {}",
                    term.species
                ))
            })?;
            let formula = match &species.basis {
                SpeciesBasis::Molecular { formula } | SpeciesBasis::BoundGroup { formula, .. } => {
                    formula
                }
                SpeciesBasis::NonreactingMass { .. } => {
                    return Err(undeclared(format!(
                        "mass-only species {} cannot participate in a molar mechanism",
                        term.species
                    )));
                }
            };
            // This also checks that bound groups use their declared network and
            // free species use a free reservoir, even for an absent/zero entry.
            if !matches!(
                inventory.amount(&term.species, &term.location)?,
                InventoryAmount::Moles(_)
            ) {
                return Err(undeclared(
                    "a mechanism requires mole-based inventory entries",
                ));
            }
            reactant |= term.coefficient.is_negative();
            product |= !term.coefficient.is_negative();
            formula_groups
                .entry(formula.canonical())
                .or_default()
                .push(term.coefficient);
            species_groups
                .entry(term.species.clone())
                .or_default()
                .push(term.coefficient);
            formula_terms.push((formula.clone(), term.coefficient));
        }
        if !reactant || !product {
            return Err(undeclared("a mechanism needs both reactants and products"));
        }

        if all_groups_cancel(formula_groups)? {
            // The reaction owner deliberately refuses a composition identity.
            // Exact canonical cancellation (including charge/isotope labels)
            // also permits a declared isomer or bound-group identity change.
            // Net named species must change: relocation alone is a transfer.
            if all_groups_cancel(species_groups)? {
                return Err(undeclared(
                    "a mechanism must change named species; reservoir relocation is a physical transfer",
                ));
            }
            Ok(())
        } else {
            // Every nonzero composition column remains subject to the existing
            // elemental/charge/explicit-isotope owner; no balancing is inferred.
            verify_reaction_with_label_count(&formula_terms).map(|_| ())
        }
    }

    /// Find the maximum nonnegative forward extent allowed by the present
    /// inventory, without applying any transition or inferring a rate.
    ///
    /// The complete mechanism is validated first. Each original negative
    /// coefficient constrains its own species/location entry; equal species at
    /// different locations are not pooled. Missing legal entries retain the
    /// inventory's declared sparse-zero semantics. Coefficients are never
    /// normalized, so a common rescaling changes the extent convention.
    /// A positive bound neither authorizes a reverse step nor establishes
    /// physical accessibility of the forward reaction.
    pub fn forward_extent_limit(&self, inventory: &MobileSpeciesInventory) -> Result<ExtentLimit> {
        self.validate(inventory)?;
        let consuming = self
            .terms
            .iter()
            .filter(|term| term.coefficient.is_negative())
            .map(|term| {
                let InventoryAmount::Moles(available) =
                    inventory.amount(&term.species, &term.location)?
                else {
                    return Err(undeclared(
                        "an extent limit requires mole-based inventory entries",
                    ));
                };
                Ok((term, available))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut limiting = consuming
            .iter()
            .filter(|(_, available)| available.is_zero())
            .map(|(term, _)| LimitingReactant {
                species: term.species.clone(),
                location: term.location.clone(),
            })
            .collect::<Vec<_>>();
        if !limiting.is_empty() {
            // A known absent reactant proves a zero maximum without computing
            // irrelevant potentially unrepresentable positive ratio bounds.
            limiting.sort();
            return Ok(ExtentLimit {
                maximum_mol: Rational::ZERO,
                limiting,
            });
        }
        let mut maximum: Option<Rational> = None;
        for (term, available) in consuming {
            // Divide before negation: i128::MIN has no representable positive
            // counterpart, while an exact available/consumption ratio may fit.
            let limit = available.checked_div(term.coefficient)?.checked_neg()?;
            let participant = LimitingReactant {
                species: term.species.clone(),
                location: term.location.clone(),
            };
            match maximum {
                None => {
                    maximum = Some(limit);
                    limiting.push(participant);
                }
                Some(current) if limit < current => {
                    maximum = Some(limit);
                    limiting.clear();
                    limiting.push(participant);
                }
                Some(current) if limit == current => limiting.push(participant),
                _ => {}
            }
        }
        limiting.sort();
        Ok(ExtentLimit {
            maximum_mol: maximum
                .ok_or_else(|| undeclared("a forward extent limit needs a consuming term"))?,
            limiting,
        })
    }

    /// Return signed exact mole deltas without changing the supplied inventory.
    ///
    /// The caller supplies a nonnegative extent in moles and, for a declared
    /// reverse step, explicitly reverses the signs before atomic application.
    pub fn deltas(
        &self,
        inventory: &MobileSpeciesInventory,
        extent_mol: Rational,
    ) -> Result<Vec<InventoryEntry>> {
        if extent_mol.is_negative() {
            return Err(undeclared("a declared mechanism extent cannot be negative"));
        }
        self.validate(inventory)?;
        self.terms
            .iter()
            .map(|term| {
                Ok(InventoryEntry {
                    species: term.species.clone(),
                    location: term.location.clone(),
                    amount: InventoryAmount::Moles(term.coefficient.checked_mul(extent_mol)?),
                })
            })
            .collect()
    }

    /// Whether any declared participant is located in a bound network group.
    /// The matching species/network declaration is checked by `validate`.
    pub fn touches_network(&self) -> bool {
        self.terms
            .iter()
            .any(|term| matches!(&term.location, Location::Network(_)))
    }
}

fn all_groups_cancel(groups: BTreeMap<String, Vec<Rational>>) -> Result<bool> {
    let mut all_zero = true;
    for mut coefficients in groups.into_values() {
        // Match the conservation owner's deterministic checked summation order.
        coefficients.sort_by_key(|value| (value.denominator(), value.numerator()));
        let sum = coefficients
            .into_iter()
            .try_fold(Rational::ZERO, Rational::checked_add)?;
        all_zero &= sum.is_zero();
    }
    Ok(all_zero)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::Species;
    use fchem_elements::RefusalCode;
    use fchem_formula::Formula;

    fn molecule(id: &str, formula: &str) -> Species {
        Species {
            id: id.into(),
            basis: SpeciesBasis::Molecular {
                formula: Formula::parse(formula).unwrap(),
            },
            source: "declared unit fixture".into(),
        }
    }

    fn inventory(species: Vec<Species>) -> MobileSpeciesInventory {
        MobileSpeciesInventory::new(species, vec![]).unwrap()
    }

    fn term(species: &str, location: Location, coefficient: i128) -> StoichiometricTerm {
        StoichiometricTerm {
            species: species.into(),
            location,
            coefficient: Rational::integer(coefficient),
        }
    }

    fn mechanism(terms: Vec<StoichiometricTerm>) -> Mechanism {
        Mechanism {
            id: "declared-mechanism".into(),
            source: "declared unit fixture; no rate or feasibility claim".into(),
            terms,
        }
    }

    fn isomer_fixture() -> (MobileSpeciesInventory, Mechanism) {
        let inventory = inventory(vec![
            molecule("ethanol", "C2H6O"),
            molecule("dimethyl-ether", "C2H6O"),
        ]);
        let mechanism = mechanism(vec![
            term("ethanol", Location::Bulk, -1),
            term("dimethyl-ether", Location::Bulk, 1),
        ]);
        (inventory, mechanism)
    }

    #[test]
    fn ions_use_exact_mole_deltas_without_mutating_inventory() {
        let inventory = inventory(vec![
            molecule("sodium", "Na+"),
            molecule("chloride", "Cl-"),
            molecule("salt", "NaCl"),
        ]);
        let mechanism = mechanism(vec![
            term("sodium", Location::Bulk, -1),
            term("chloride", Location::Medium, -1),
            term("salt", Location::Surface, 1),
        ]);
        let deltas = mechanism
            .deltas(&inventory, Rational::new(3, 2).unwrap())
            .unwrap();
        for (index, expected) in [-3, -3, 3].into_iter().enumerate() {
            assert_eq!(
                deltas[index].amount,
                InventoryAmount::Moles(Rational::new(expected, 2).unwrap())
            );
            assert_eq!(deltas[index].species, mechanism.terms[index].species);
            assert_eq!(deltas[index].location, mechanism.terms[index].location);
        }
        assert_eq!(
            inventory.amount("sodium", &Location::Bulk).unwrap(),
            InventoryAmount::Moles(Rational::ZERO)
        );
        assert!(!mechanism.touches_network());
    }

    #[test]
    fn balanced_atoms_do_not_bypass_charge_conservation() {
        let inventory = inventory(vec![
            molecule("sodium", "Na+"),
            molecule("chlorine", "Cl"),
            molecule("salt", "NaCl"),
        ]);
        let mechanism = mechanism(vec![
            term("sodium", Location::Bulk, -1),
            term("chlorine", Location::Bulk, -1),
            term("salt", Location::Bulk, 1),
        ]);
        assert_eq!(
            mechanism.validate(&inventory).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }

    #[test]
    fn isomer_identity_survives_equal_composition_cancellation() {
        let (inventory, mechanism) = isomer_fixture();
        let deltas = mechanism.deltas(&inventory, Rational::ONE).unwrap();
        assert_eq!(deltas.len(), 2);
        assert_eq!(deltas[0].species, "ethanol");
        assert_eq!(deltas[1].species, "dimethyl-ether");
        assert_eq!(
            deltas[0].amount,
            InventoryAmount::Moles(Rational::integer(-1))
        );
        assert_eq!(deltas[1].amount, InventoryAmount::Moles(Rational::ONE));
    }

    #[test]
    fn same_species_relocation_is_a_transfer_not_a_mechanism() {
        let inventory = inventory(vec![molecule("water", "H2O")]);
        let mechanism = mechanism(vec![
            term("water", Location::Bulk, -1),
            term("water", Location::Surface, 1),
        ]);
        assert!(mechanism.validate(&inventory).is_err());
    }

    #[test]
    fn same_formula_with_wrong_coefficients_is_not_an_identity_change() {
        let (inventory, mut mechanism) = isomer_fixture();
        mechanism.terms[1].coefficient = Rational::integer(2);
        assert_eq!(
            mechanism.validate(&inventory).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }

    #[test]
    fn isotope_identity_cannot_be_erased_by_a_species_change() {
        let inventory = inventory(vec![
            molecule("labelled-ethanol", "[13]C2H6O"),
            molecule("unlabelled-ether", "C2H6O"),
        ]);
        let mechanism = mechanism(vec![
            term("labelled-ethanol", Location::Bulk, -1),
            term("unlabelled-ether", Location::Bulk, 1),
        ]);
        assert_eq!(
            mechanism.validate(&inventory).unwrap_err().code,
            RefusalCode::CompositionUnclosed
        );
    }

    #[test]
    fn bound_reacting_groups_participate_with_their_exact_formulas() {
        let bound = |id: &str, formula: &str| Species {
            id: id.into(),
            basis: SpeciesBasis::BoundGroup {
                formula: Formula::parse(formula).unwrap(),
                network: "film".into(),
            },
            source: "declared reacting-group fixture".into(),
        };
        let inventory = inventory(vec![
            bound("nco-group", "NCO"),
            molecule("oh-group", "OH"),
            bound("urethane-group", "NHCOO"),
        ]);
        let mut mechanism = mechanism(vec![
            term("nco-group", Location::Network("film".into()), -1),
            term("oh-group", Location::Bulk, -1),
            term("urethane-group", Location::Network("film".into()), 1),
        ]);
        let deltas = mechanism.deltas(&inventory, Rational::ONE).unwrap();
        assert!(mechanism.touches_network());
        assert_eq!(deltas[2].species, "urethane-group");
        mechanism.terms[0].location = Location::Network("other-film".into());
        assert!(mechanism.validate(&inventory).is_err());
    }

    #[test]
    fn equal_formula_binding_keeps_the_bound_identity() {
        let inventory = inventory(vec![
            molecule("free-water", "H2O"),
            Species {
                id: "bound-water".into(),
                basis: SpeciesBasis::BoundGroup {
                    formula: Formula::parse("H2O").unwrap(),
                    network: "film".into(),
                },
                source: "declared identity; no kinetic claim".into(),
            },
        ]);
        let mechanism = mechanism(vec![
            term("free-water", Location::Bulk, -1),
            term("bound-water", Location::Network("film".into()), 1),
        ]);
        let deltas = mechanism.deltas(&inventory, Rational::ONE).unwrap();
        assert_eq!(deltas[1].species, "bound-water");
        assert_eq!(deltas[1].location, Location::Network("film".into()));
    }

    #[test]
    fn mass_only_bins_cannot_drive_even_a_formally_cancelling_mechanism() {
        let inventory = inventory(vec![Species {
            id: "unresolved-bin".into(),
            basis: SpeciesBasis::NonreactingMass {
                description: "extractables without a reacting-group formula".into(),
            },
            source: "declared mass-only fixture".into(),
        }]);
        let mechanism = mechanism(vec![
            term("unresolved-bin", Location::Bulk, -1),
            term("unresolved-bin", Location::Surface, 1),
        ]);
        let refusal = mechanism.validate(&inventory).unwrap_err();
        assert!(refusal.reason.contains("mass-only"));
    }

    #[test]
    fn duplicate_and_zero_terms_are_refused_before_cancellation() {
        let (inventory, mut mechanism) = isomer_fixture();
        mechanism.terms.push(mechanism.terms[0].clone());
        assert!(mechanism.validate(&inventory).is_err());
        mechanism.terms.pop();
        mechanism.terms[0].coefficient = Rational::ZERO;
        assert!(mechanism.validate(&inventory).is_err());
    }

    #[test]
    fn missing_source_and_negative_extent_are_refused() {
        let (inventory, mut mechanism) = isomer_fixture();
        assert!(mechanism.deltas(&inventory, Rational::integer(-1)).is_err());
        mechanism.source.clear();
        assert!(mechanism.validate(&inventory).is_err());
    }

    #[test]
    fn exact_delta_overflow_is_a_typed_refusal() {
        let (inventory, mut mechanism) = isomer_fixture();
        mechanism.terms[0].coefficient = Rational::integer(-2);
        mechanism.terms[1].coefficient = Rational::integer(2);
        assert_eq!(
            mechanism
                .deltas(&inventory, Rational::integer(i128::MAX))
                .unwrap_err()
                .code,
            RefusalCode::Overflow
        );
    }
}

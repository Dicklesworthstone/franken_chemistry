//! Forward availability bounds use authored coefficients and exact named locations.
//! Queries do not execute a transition or establish kinetic accessibility.

use fchem_durability::{
    Formula, InventoryAmount, InventoryEntry, LimitingReactant, Location, Mechanism, MigrantState,
    MobileSpeciesInventory, Rational, RefusalCode, Species, SpeciesBasis, StoichiometricTerm,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn molecule(id: &str, formula: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::Molecular {
            formula: Formula::parse(formula).unwrap(),
        },
        source: "synthetic named molecular control".into(),
    }
}

fn entry(species: &str, location: Location, moles: &str) -> InventoryEntry {
    InventoryEntry {
        species: species.into(),
        location,
        amount: InventoryAmount::Moles(q(moles)),
    }
}

fn term(species: &str, location: Location, coefficient: &str) -> StoichiometricTerm {
    StoichiometricTerm {
        species: species.into(),
        location,
        coefficient: q(coefficient),
    }
}

fn mechanism(terms: Vec<StoichiometricTerm>) -> Mechanism {
    Mechanism {
        id: "declared-stoichiometry".into(),
        source: "synthetic stoichiometry; no rate or feasibility claim".into(),
        terms,
    }
}

fn limiting(species: &str, location: Location) -> LimitingReactant {
    LimitingReactant {
        species: species.into(),
        location,
    }
}

fn hydrolysis(ester: &str, water: Option<&str>) -> (MobileSpeciesInventory, Mechanism) {
    let mut entries = vec![entry("ester", Location::Bulk, ester)];
    if let Some(water) = water {
        entries.push(entry("water", Location::Bulk, water));
    }
    let inventory = MobileSpeciesInventory::new(
        vec![
            molecule("ester", "C3H6O2"),
            molecule("water", "H2O"),
            molecule("acid", "C2H4O2"),
            molecule("alcohol", "CH4O"),
        ],
        entries,
    )
    .unwrap();
    let mechanism = mechanism(vec![
        term("ester", Location::Bulk, "-1"),
        term("water", Location::Bulk, "-1"),
        term("acid", Location::Bulk, "1"),
        term("alcohol", Location::Bulk, "1"),
    ]);
    (inventory, mechanism)
}

#[test]
fn water_limits_hydrolysis_without_changing_inventory_or_history() {
    let (inventory, mechanism) = hydrolysis("1/1000", Some("1/2000"));
    let state = MigrantState::new(inventory, Some("water".into())).unwrap();
    let saved = state.clone();
    let limit = mechanism.forward_extent_limit(state.inventory()).unwrap();
    assert_eq!(limit.maximum_mol, q("1/2000"));
    assert_eq!(limit.limiting, vec![limiting("water", Location::Bulk)]);
    assert_eq!(state, saved);
    assert!(state.ledger().is_empty());
    assert_eq!(state.water().unwrap().total().unwrap(), q("1/2000"));
    assert_eq!(
        state.inventory().amount("acid", &Location::Bulk).unwrap(),
        InventoryAmount::Moles(Rational::ZERO)
    );
}

#[test]
fn all_ties_are_canonical_and_do_not_depend_on_term_order() {
    let (inventory, mut mechanism) = hydrolysis("1/1000", Some("1/1000"));
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, q("1/1000"));
    assert_eq!(
        limit.limiting,
        vec![
            limiting("ester", Location::Bulk),
            limiting("water", Location::Bulk),
        ]
    );
    mechanism.terms.reverse();
    assert_eq!(mechanism.forward_extent_limit(&inventory).unwrap(), limit);
}

#[test]
fn original_coefficient_scale_controls_extent_without_normalization() {
    let (inventory, original) = hydrolysis("1/1000", Some("1/2000"));
    let mut scaled = original.clone();
    for term in &mut scaled.terms {
        term.coefficient = term.coefficient.checked_mul(q("7/3")).unwrap();
    }
    let saved = scaled.clone();
    let ordinary = original.forward_extent_limit(&inventory).unwrap();
    let rescaled = scaled.forward_extent_limit(&inventory).unwrap();
    assert_eq!(ordinary.maximum_mol, q("1/2000"));
    assert_eq!(rescaled.maximum_mol, q("3/14000"));
    assert_eq!(ordinary.limiting, rescaled.limiting);
    assert_eq!(scaled, saved);
    assert_eq!(
        original.deltas(&inventory, ordinary.maximum_mol).unwrap(),
        scaled.deltas(&inventory, rescaled.maximum_mol).unwrap()
    );
}

#[test]
fn the_same_species_at_two_locations_is_two_independent_constraints() {
    let inventory = MobileSpeciesInventory::new(
        vec![
            molecule("hydrogen", "H2"),
            molecule("oxygen", "O2"),
            molecule("water", "H2O"),
        ],
        vec![
            entry("hydrogen", Location::Bulk, "1/2"),
            entry("hydrogen", Location::Surface, "1/2"),
            entry("oxygen", Location::Bulk, "1"),
        ],
    )
    .unwrap();
    let mechanism = mechanism(vec![
        term("hydrogen", Location::Surface, "-1"),
        term("hydrogen", Location::Bulk, "-1"),
        term("oxygen", Location::Bulk, "-1"),
        term("water", Location::Bulk, "2"),
    ]);
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, q("1/2"));
    assert_eq!(
        limit.limiting,
        vec![
            limiting("hydrogen", Location::Bulk),
            limiting("hydrogen", Location::Surface),
        ]
    );
    assert_eq!(
        inventory.total("hydrogen").unwrap(),
        InventoryAmount::Moles(Rational::ONE)
    );
    // The whole-system hydrogen total is unchanged, but moving some of it
    // away from the surface lowers the local availability bound.
    let uneven = MobileSpeciesInventory::new(
        inventory.species().values().cloned().collect(),
        vec![
            entry("hydrogen", Location::Bulk, "3/4"),
            entry("hydrogen", Location::Surface, "1/4"),
            entry("oxygen", Location::Bulk, "1"),
        ],
    )
    .unwrap();
    let uneven_limit = mechanism.forward_extent_limit(&uneven).unwrap();
    assert_eq!(
        uneven.total("hydrogen").unwrap(),
        inventory.total("hydrogen").unwrap()
    );
    assert_eq!(uneven_limit.maximum_mol, q("1/4"));
    assert_eq!(
        uneven_limit.limiting,
        vec![limiting("hydrogen", Location::Surface)]
    );
}

#[test]
fn bound_groups_limit_the_extent_only_at_their_declared_network() {
    let network = Location::Network("coating".into());
    let bound = |id: &str, formula: &str| Species {
        id: id.into(),
        basis: SpeciesBasis::BoundGroup {
            formula: Formula::parse(formula).unwrap(),
            network: "coating".into(),
        },
        source: "synthetic network group".into(),
    };
    let inventory = MobileSpeciesInventory::new(
        vec![
            molecule("carbon-dioxide", "CO2"),
            bound("hydroxyl-site", "OH-"),
            bound("bicarbonate-site", "HCO3-"),
        ],
        vec![
            entry("carbon-dioxide", Location::Bulk, "1/1000"),
            entry("hydroxyl-site", network.clone(), "1/5000"),
        ],
    )
    .unwrap();
    let mut mechanism = mechanism(vec![
        term("carbon-dioxide", Location::Bulk, "-1"),
        term("hydroxyl-site", network.clone(), "-1"),
        term("bicarbonate-site", network.clone(), "1"),
    ]);
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, q("1/5000"));
    assert_eq!(limit.limiting, vec![limiting("hydroxyl-site", network)]);
    mechanism.terms[1].location = Location::Network("another-network".into());
    assert_eq!(
        mechanism.forward_extent_limit(&inventory).unwrap_err().code,
        RefusalCode::DurabilityTransitionUndeclared
    );
}

#[test]
fn absent_known_reactants_use_existing_sparse_zero_semantics() {
    let (inventory, mechanism) = hydrolysis("1/1000", None);
    assert!(
        !inventory
            .entries()
            .contains_key(&("water".into(), Location::Bulk))
    );
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, Rational::ZERO);
    assert_eq!(limit.limiting, vec![limiting("water", Location::Bulk)]);
}

#[test]
fn the_whole_mechanism_is_validated_even_when_a_known_reactant_is_absent() {
    let (inventory, original) = hydrolysis("1/1000", None);
    let mut unknown = original.clone();
    unknown.terms[3].species = "undeclared-product".into();
    let mut zero = original.clone();
    zero.terms[2].coefficient = Rational::ZERO;
    let mut imbalanced = original.clone();
    imbalanced.terms[2].coefficient = q("2");
    let mut duplicate = original.clone();
    duplicate.terms.push(duplicate.terms[0].clone());
    for invalid in [unknown, zero, imbalanced, duplicate] {
        assert!(invalid.forward_extent_limit(&inventory).is_err());
    }
    let mut species = inventory.species().values().cloned().collect::<Vec<_>>();
    let water = species
        .iter_mut()
        .find(|species| species.id == "water")
        .unwrap();
    water.basis = SpeciesBasis::NonreactingMass {
        description: "opaque mass cannot be assigned exact reacting moles".into(),
    };
    let mass_inventory =
        MobileSpeciesInventory::new(species, vec![entry("ester", Location::Bulk, "1/1000")])
            .unwrap();
    assert_eq!(
        original
            .forward_extent_limit(&mass_inventory)
            .unwrap_err()
            .code,
        RefusalCode::DurabilityTransitionUndeclared
    );
}

#[test]
fn an_unrepresentable_extent_bound_refuses_without_mutating_the_inventory() {
    let (inventory, mut mechanism) = hydrolysis("2", Some("2"));
    let scale = Rational::new(1, i128::MAX).unwrap();
    for term in &mut mechanism.terms {
        term.coefficient = term.coefficient.checked_mul(scale).unwrap();
    }
    let saved = inventory.clone();
    mechanism.validate(&inventory).unwrap();
    assert_eq!(
        mechanism.forward_extent_limit(&inventory).unwrap_err().code,
        RefusalCode::Overflow
    );
    assert_eq!(inventory, saved);
}

#[test]
fn the_most_negative_coefficient_can_have_a_representable_extent_bound() {
    let inventory = MobileSpeciesInventory::new(
        vec![
            molecule("reactant", "H2"),
            molecule("product-a", "H2"),
            molecule("product-b", "H2"),
        ],
        vec![entry("reactant", Location::Bulk, "2")],
    )
    .unwrap();
    // Named same-composition conversion is supported by this algebraic owner.
    // -2^127 A + 2^126 B + 2^126 C has a finite extent 1/2^126;
    // taking the absolute value of the consuming coefficient would overflow.
    let mechanism = mechanism(vec![
        term("reactant", Location::Bulk, &i128::MIN.to_string()),
        term("product-a", Location::Bulk, &(1_i128 << 126).to_string()),
        term("product-b", Location::Bulk, &(1_i128 << 126).to_string()),
    ]);
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, Rational::new(1, 1_i128 << 126).unwrap());
    assert_eq!(limit.limiting, vec![limiting("reactant", Location::Bulk)]);
    let deltas = mechanism.deltas(&inventory, limit.maximum_mol).unwrap();
    assert_eq!(deltas[0].amount, InventoryAmount::Moles(q("-2")));
    assert_eq!(deltas[1].amount, InventoryAmount::Moles(Rational::ONE));
    assert_eq!(deltas[2].amount, InventoryAmount::Moles(Rational::ONE));
}

#[test]
fn a_known_zero_bound_does_not_need_irrelevant_unrepresentable_positive_ratios() {
    let (inventory, mut mechanism) = hydrolysis("2", None);
    let scale = Rational::new(1, i128::MAX).unwrap();
    for term in &mut mechanism.terms {
        term.coefficient = term.coefficient.checked_mul(scale).unwrap();
    }
    let limit = mechanism.forward_extent_limit(&inventory).unwrap();
    assert_eq!(limit.maximum_mol, Rational::ZERO);
    assert_eq!(limit.limiting, vec![limiting("water", Location::Bulk)]);
}

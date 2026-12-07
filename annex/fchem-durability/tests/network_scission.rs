use fchem_durability::{
    BondPopulation, BookedExtent, ChemicalChange, DeclaredLaw, Direction, Formula, InventoryAmount,
    InventoryEntry, Location, Mechanism, MigrantState, MigrantTransition, MobileSpeciesInventory,
    NetworkScissionMapping, Rational, RefusalCode, Result, ReverseLaw, Species, SpeciesBasis,
    StoichiometricTerm, TransitionLaws, solve_history_scission,
};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, NetworkRegime, NetworkSpecies, ReverseGelPoint, solve};

const SOURCE: &str =
    "synthetic exact stoichiometry and topology fixture; no kinetic or experimental claim";

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn network(lo: Rational, hi: Rational) -> NetworkInput {
    NetworkInput::new(
        vec![NetworkSpecies::new("a3", 3, Rational::ONE, Rational::integer(300)).unwrap()],
        vec![NetworkSpecies::new("b3", 3, Rational::ONE, Rational::integer(600)).unwrap()],
        QuantityInput::illustrative(RationalInterval::new(lo, hi).unwrap(), SOURCE).unwrap(),
    )
    .unwrap()
}

fn perfect_network() -> NetworkInput {
    network(Rational::ONE, Rational::ONE)
}

fn mapping() -> NetworkScissionMapping {
    NetworkScissionMapping::uniform_independent_formed_ab(
        "coating".into(), "intact-edge".into(), SOURCE.into(),
        "One non-overlapping intact group per initially formed A-B edge in the same precursor batch; deletion is uniform and independent; bound products are terminal remnants without added connectivity; precursor masses are separate declared weights".into(),
    ).unwrap()
}

fn bound(id: &str, formula: &str, network: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::BoundGroup {
            formula: Formula::parse(formula).unwrap(),
            network: network.into(),
        },
        source: SOURCE.into(),
    }
}

fn molecular(id: &str, formula: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::Molecular {
            formula: Formula::parse(formula).unwrap(),
        },
        source: SOURCE.into(),
    }
}

fn entry(species: &str, location: Location, amount: Rational) -> InventoryEntry {
    InventoryEntry {
        species: species.into(),
        location,
        amount: InventoryAmount::Moles(amount),
    }
}

fn initial_inventory(intact: Rational) -> MobileSpeciesInventory {
    MobileSpeciesInventory::new(
        vec![
            bound("intact-edge", "C4H8O2", "coating"),
            bound("acid-end", "C2H4O2", "coating"),
            molecular("ethanol", "C2H6O"),
            molecular("water", "H2O"),
        ],
        vec![
            entry("intact-edge", Location::Network("coating".into()), intact),
            entry("water", Location::Bulk, Rational::integer(6)),
        ],
    )
    .unwrap()
}

fn state(intact: Rational) -> MigrantState {
    MigrantState::new(initial_inventory(intact), Some("water".into())).unwrap()
}

fn term(species: &str, location: Location, coefficient: i128) -> StoichiometricTerm {
    StoichiometricTerm {
        species: species.into(),
        location,
        coefficient: Rational::integer(coefficient),
    }
}

fn laws() -> TransitionLaws {
    TransitionLaws {
        forward: DeclaredLaw {
            source: "authored forward extent".into(),
            semantics: SOURCE.into(),
        },
        reverse: ReverseLaw::Declared(DeclaredLaw {
            source: "authored reverse extent".into(),
            semantics: SOURCE.into(),
        }),
    }
}

fn cleavage_change(extent: Rational) -> ChemicalChange {
    let at = Location::Network("coating".into());
    ChemicalChange {
        id: "explicit-bond-deletion".into(),
        mechanism: Mechanism {
            id: "authored-ester-cleavage".into(),
            source: SOURCE.into(),
            terms: vec![
                term("intact-edge", at.clone(), -1),
                term("water", Location::Bulk, -1),
                term("acid-end", at, 1),
                term("ethanol", Location::Bulk, 1),
            ],
        },
        extent_mol: extent,
        laws: laws(),
    }
}

fn cleave(state: &MigrantState, extent: Rational) -> MigrantState {
    state
        .apply(
            &MigrantTransition::Reaction(cleavage_change(extent)),
            Direction::Forward,
        )
        .unwrap()
}

fn assert_undeclared<T>(result: Result<T>) {
    match result {
        Err(error) => assert_eq!(
            error.code,
            RefusalCode::DurabilityTransitionUndeclared,
            "{error}"
        ),
        Ok(_) => panic!("an unsupported topology coupling unexpectedly succeeded"),
    }
}

fn extend_initial(extra_species: Vec<Species>, extra_entries: Vec<InventoryEntry>) -> MigrantState {
    let base = initial_inventory(Rational::integer(3));
    let mut species: Vec<_> = base.species().values().cloned().collect();
    species.extend(extra_species);
    let mut entries: Vec<_> = base
        .entries()
        .iter()
        .map(|((id, at), amount)| InventoryEntry {
            species: id.clone(),
            location: at.clone(),
            amount: *amount,
        })
        .collect();
    entries.extend(extra_entries);
    MigrantState::new(
        MobileSpeciesInventory::new(species, entries).unwrap(),
        Some("water".into()),
    )
    .unwrap()
}

#[test]
fn booked_quarter_loss_matches_independent_a3_b3_solution_and_retains_sources() {
    let initial = state(Rational::integer(3));
    let reacted = cleave(&initial, q(3, 4));
    let network = perfect_network();
    let map = mapping();
    let result = solve_history_scission(&reacted, &network, &map).unwrap();
    assert_eq!(result.initial(), &network);
    assert_eq!(result.mapping(), &map);
    assert_eq!(
        result.mapping().population(),
        BondPopulation::InitiallyFormedAb
    );
    assert_eq!(result.initial_intact_mol(), Rational::integer(3));
    assert_eq!(result.current_intact_mol(), q(9, 4));
    assert_eq!(result.lost_bond_mol(), q(3, 4));
    assert_eq!(result.scission_fraction(), q(1, 4));
    assert_eq!(
        result.network().occupied_bond_probability_a(),
        RationalInterval::point(q(3, 4))
    );
    assert_eq!(
        result.network().occupied_bond_probability_b(),
        RationalInterval::point(q(3, 4))
    );
    // For p=3/4 the nontrivial branch is q=(1-p)/p=1/3.
    // Thus sol=q^3, junctions=2(1-q)^3 and strands=3*junctions/2.
    let topology = result.network().surviving_network();
    assert!(topology.sol_fraction().contains(1.0 / 27.0));
    assert!(topology.junction_mol().contains(16.0 / 27.0));
    assert!(topology.strand_mol().contains(8.0 / 9.0));
    assert!(topology.phantom_strand_mol().contains(8.0 / 27.0));
    assert!(topology.dangling_fraction().unwrap().contains(2.0 / 9.0));
    assert!(topology.sol_fraction().width() < 1e-8);
    assert_eq!(topology.total_mass_g(), Rational::integer(900));
    assert_eq!(reacted.water().unwrap().total().unwrap(), q(21, 4));
    assert_eq!(
        reacted.inventory().composition_totals().unwrap(),
        initial.inventory().composition_totals().unwrap()
    );

    let contribution = &result.contributions()[0];
    assert_eq!(contribution.step, 1);
    assert_eq!(contribution.transition_id, "explicit-bond-deletion");
    assert_eq!(contribution.mechanism.source, SOURCE);
    assert_eq!(contribution.mechanism, cleavage_change(q(3, 4)).mechanism);
    assert_eq!(contribution.signed_extent_mol, q(3, 4));
    assert_eq!(contribution.lost_bond_mol, q(3, 4));
    assert_eq!(contribution.law.source, "authored forward extent");
}

#[test]
fn unchanged_and_cumulative_deletion_reach_reverse_gel_without_resetting_mass() {
    let network = perfect_network();
    let map = mapping();
    let mut history = state(Rational::integer(3));
    let baseline = solve(&network).unwrap();
    let untouched = solve_history_scission(&history, &network, &map).unwrap();
    assert_eq!(untouched.scission_fraction(), Rational::ZERO);
    assert!(untouched.contributions().is_empty());
    assert_eq!(
        untouched.network().surviving_network().sol_fraction(),
        baseline.sol_fraction()
    );
    assert_eq!(
        untouched.network().surviving_network().strand_mol(),
        baseline.strand_mol()
    );
    let mut prior_sol = baseline.sol_fraction().lo();
    let mut prior_strands = baseline.strand_mol().hi();
    for quarter in 1..=4 {
        history = cleave(&history, q(3, 4));
        let result = solve_history_scission(&history, &network, &map).unwrap();
        assert_eq!(result.lost_bond_mol(), q(3 * quarter, 4));
        assert_eq!(result.scission_fraction(), q(quarter, 4));
        assert_eq!(result.contributions().len(), quarter as usize);
        let topology = result.network().surviving_network();
        assert!(topology.sol_fraction().lo() >= prior_sol);
        assert!(topology.strand_mol().hi() <= prior_strands);
        prior_sol = topology.sol_fraction().lo();
        prior_strands = topology.strand_mol().hi();
        assert_eq!(topology.total_mass_g(), Rational::integer(900));
        if quarter >= 2 {
            assert_eq!(topology.regime(), NetworkRegime::NoGel);
            assert_eq!(topology.sol_fraction().lo(), 1.0);
            assert_eq!(topology.strand_mol().hi(), 0.0);
        }
        if quarter == 4 {
            assert_eq!(result.current_intact_mol(), Rational::ZERO);
            assert_eq!(
                result.network().occupied_bond_probability_a(),
                RationalInterval::point(Rational::ZERO)
            );
        }
    }
    let result = solve_history_scission(&history, &network, &map).unwrap();
    let ReverseGelPoint::Threshold { exact_fraction, .. } = result.network().reverse_gel() else {
        panic!("a perfect trifunctional network must have a reverse-gel threshold");
    };
    assert_eq!(exact_fraction, Some(q(1, 2)));
}

#[test]
fn the_denominator_counts_formed_bonds_not_all_unreacted_functional_groups() {
    let network = network(q(3, 4), q(3, 4));
    // Three mol A groups at 75% initial conversion means 2.25 mol formed bonds.
    let reacted = cleave(&state(q(9, 4)), q(3, 4));
    let result = solve_history_scission(&reacted, &network, &mapping()).unwrap();
    assert_eq!(result.initial_intact_mol(), q(9, 4));
    assert_eq!(result.scission_fraction(), q(1, 3));
    assert_eq!(
        result.network().occupied_bond_probability_a(),
        RationalInterval::point(q(1, 2))
    );
    assert_eq!(
        result.network().surviving_network().regime(),
        NetworkRegime::NoGel
    );
}

#[test]
fn signed_receipt_deltas_control_loss_and_preserve_reverse_law_provenance() {
    let initial = state(Rational::integer(3));
    let mut formation = cleavage_change(q(3, 4));
    formation.id = "reverse-directed-cleavage".into();
    formation.mechanism.id = "authored-forward-formation-reverse-cleavage".into();
    for term in &mut formation.mechanism.terms {
        term.coefficient = term.coefficient.checked_neg().unwrap();
    }
    let reacted = initial
        .apply(&MigrantTransition::Reaction(formation), Direction::Reverse)
        .unwrap();
    let result = solve_history_scission(&reacted, &perfect_network(), &mapping()).unwrap();
    assert_eq!(result.scission_fraction(), q(1, 4));
    assert_eq!(result.contributions()[0].direction, Direction::Reverse);
    assert_eq!(result.contributions()[0].signed_extent_mol, q(-3, 4));
    assert_eq!(result.contributions()[0].lost_bond_mol, q(3, 4));
    assert_eq!(
        result.contributions()[0].law.source,
        "authored reverse extent"
    );

    // Rescaling the written stoichiometry and its extent changes no bond census.
    let mut doubled = cleavage_change(q(3, 8));
    for term in &mut doubled.mechanism.terms {
        term.coefficient = term.coefficient.checked_mul(Rational::integer(2)).unwrap();
    }
    let equivalent = initial
        .apply(&MigrantTransition::Reaction(doubled), Direction::Forward)
        .unwrap();
    assert_eq!(reacted.inventory(), equivalent.inventory());
    let result = solve_history_scission(&equivalent, &perfect_network(), &mapping()).unwrap();
    assert_eq!(result.scission_fraction(), q(1, 4));
    assert_eq!(result.contributions()[0].signed_extent_mol, q(3, 8));
    assert_eq!(result.contributions()[0].lost_bond_mol, q(3, 4));
}

#[test]
fn uncertain_zero_or_mismatched_initial_bond_censuses_refuse() {
    let full = state(Rational::integer(3));
    assert_undeclared(solve_history_scission(
        &full,
        &network(q(3, 4), Rational::ONE),
        &mapping(),
    ));
    assert_undeclared(solve_history_scission(
        &state(Rational::ZERO),
        &network(Rational::ZERO, Rational::ZERO),
        &mapping(),
    ));
    assert_undeclared(solve_history_scission(
        &state(Rational::integer(2)),
        &perfect_network(),
        &mapping(),
    ));
    let unknown_network = NetworkScissionMapping::uniform_independent_formed_ab(
        "another-network".into(),
        "intact-edge".into(),
        SOURCE.into(),
        "explicit independent-deletion premise".into(),
    )
    .unwrap();
    assert_undeclared(solve_history_scission(
        &full,
        &perfect_network(),
        &unknown_network,
    ));
    let unknown_group = NetworkScissionMapping::uniform_independent_formed_ab(
        "coating".into(),
        "unknown".into(),
        SOURCE.into(),
        "explicit independent-deletion premise".into(),
    )
    .unwrap();
    assert_undeclared(solve_history_scission(
        &full,
        &perfect_network(),
        &unknown_group,
    ));
}

#[test]
fn molecular_names_mass_bins_and_unsupported_bond_classes_do_not_establish_edges() {
    for (basis, amount) in [
        (
            SpeciesBasis::Molecular {
                formula: Formula::parse("C4H8O2").unwrap(),
            },
            InventoryAmount::Moles(Rational::integer(3)),
        ),
        (
            SpeciesBasis::NonreactingMass {
                description: "opaque ester-rich sol fraction".into(),
            },
            InventoryAmount::MassKg(Rational::integer(3)),
        ),
    ] {
        let free = MigrantState::new(
            MobileSpeciesInventory::new(
                vec![Species {
                    id: "intact-edge".into(),
                    basis,
                    source: SOURCE.into(),
                }],
                vec![InventoryEntry {
                    species: "intact-edge".into(),
                    location: Location::Bulk,
                    amount,
                }],
            )
            .unwrap(),
            None,
        )
        .unwrap();
        assert_undeclared(solve_history_scission(
            &free,
            &perfect_network(),
            &mapping(),
        ));
    }
    for population in [BondPopulation::PrecursorInternal, BondPopulation::Pendant] {
        assert_undeclared(NetworkScissionMapping::for_population(
            population,
            "coating".into(),
            "intact-edge".into(),
            SOURCE.into(),
            "explicit but unsupported bond-class premise".into(),
        ));
    }
    assert_undeclared(NetworkScissionMapping::uniform_independent_formed_ab(
        "coating".into(),
        "intact-edge".into(),
        SOURCE.into(),
        String::new(),
    ));
}

#[test]
fn positive_regeneration_refuses_even_when_final_bond_count_is_still_lower() {
    let initial = state(Rational::integer(3));
    let reacted = cleave(&initial, q(3, 4));
    let partially_reversed = reacted
        .apply(
            &MigrantTransition::Reaction(cleavage_change(q(1, 4))),
            Direction::Reverse,
        )
        .unwrap();
    assert_eq!(
        partially_reversed.inventory().total("intact-edge").unwrap(),
        InventoryAmount::Moles(q(5, 2))
    );
    assert_undeclared(solve_history_scission(
        &partially_reversed,
        &perfect_network(),
        &mapping(),
    ));
    // The exact chemistry owner still accepts the balanced reverse reaction.
    assert!(partially_reversed.audit().is_ok());
}

#[test]
fn binding_in_the_mapped_network_is_not_relabelled_as_scission() {
    let at = Location::Network("coating".into());
    let initial = extend_initial(vec![bound("bound-adduct", "C4H8O2", "coating")], vec![]);
    let binding = MigrantTransition::Binding(ChemicalChange {
        id: "same-composition-bound-adduct".into(),
        mechanism: Mechanism {
            id: "declared-binding-identity-change".into(),
            source: SOURCE.into(),
            terms: vec![
                term("intact-edge", at.clone(), -1),
                term("bound-adduct", at, 1),
            ],
        },
        extent_mol: q(1, 4),
        laws: laws(),
    });
    let bound_state = initial.apply(&binding, Direction::Forward).unwrap();
    assert_eq!(
        bound_state.ledger()[0].extent,
        BookedExtent::BindingMoles(q(1, 4))
    );
    assert_undeclared(solve_history_scission(
        &bound_state,
        &perfect_network(),
        &mapping(),
    ));
    let reversed = bound_state.apply(&binding, Direction::Reverse).unwrap();
    assert_eq!(reversed.inventory(), initial.inventory());
    assert_undeclared(solve_history_scission(
        &reversed,
        &perfect_network(),
        &mapping(),
    ));
}

#[test]
fn unclassified_changes_and_additional_consumed_network_groups_refuse() {
    let at = Location::Network("coating".into());
    let initial = extend_initial(
        vec![
            bound("sidechain-a", "C2H6O", "coating"),
            bound("sidechain-b", "C2H6O", "coating"),
        ],
        vec![entry("sidechain-a", at.clone(), Rational::ONE)],
    );
    let other_change = MigrantTransition::Reaction(ChemicalChange {
        id: "sidechain-isomerization".into(),
        mechanism: Mechanism {
            id: "unclassified-network-change".into(),
            source: SOURCE.into(),
            terms: vec![
                term("sidechain-a", at.clone(), -1),
                term("sidechain-b", at.clone(), 1),
            ],
        },
        extent_mol: q(1, 4),
        laws: laws(),
    });
    let changed = initial.apply(&other_change, Direction::Forward).unwrap();
    assert_undeclared(solve_history_scission(
        &changed,
        &perfect_network(),
        &mapping(),
    ));

    let initial = extend_initial(
        vec![bound("internal-hydrated-group", "H2O", "coating")],
        vec![entry("internal-hydrated-group", at.clone(), Rational::ONE)],
    );
    let mut additional = cleavage_change(q(1, 4));
    additional.mechanism.terms[1] = term("internal-hydrated-group", at, -1);
    let changed = initial
        .apply(&MigrantTransition::Reaction(additional), Direction::Forward)
        .unwrap();
    assert_undeclared(solve_history_scission(
        &changed,
        &perfect_network(),
        &mapping(),
    ));
}

#[test]
fn a_cleavage_that_changes_a_second_network_refuses() {
    let base = initial_inventory(Rational::integer(3));
    let species = base
        .species()
        .values()
        .cloned()
        .map(|mut species| {
            if species.id == "acid-end" {
                species.basis = SpeciesBasis::BoundGroup {
                    formula: Formula::parse("C2H4O2").unwrap(),
                    network: "other-network".into(),
                };
            }
            species
        })
        .collect();
    let entries = base
        .entries()
        .iter()
        .map(|((id, at), amount)| InventoryEntry {
            species: id.clone(),
            location: at.clone(),
            amount: *amount,
        })
        .collect();
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(species, entries).unwrap(),
        Some("water".into()),
    )
    .unwrap();
    let mut change = cleavage_change(q(1, 4));
    change.mechanism.terms[2].location = Location::Network("other-network".into());
    let changed = initial
        .apply(&MigrantTransition::Reaction(change), Direction::Forward)
        .unwrap();
    assert_undeclared(solve_history_scission(
        &changed,
        &perfect_network(),
        &mapping(),
    ));
}

#[test]
fn unrelated_free_molecule_reactions_do_not_change_topology_and_zero_extent_is_identity() {
    let initial = extend_initial(
        vec![
            molecular("free-ester", "C4H8O2"),
            molecular("free-acid", "C2H4O2"),
        ],
        vec![entry("free-ester", Location::Bulk, Rational::ONE)],
    );
    let mut free = cleavage_change(q(1, 4));
    free.id = "free-molecule-hydrolysis".into();
    free.mechanism.id = "free-ester-hydrolysis-does-not-identify-edges".into();
    free.mechanism.terms[0] = term("free-ester", Location::Bulk, -1);
    free.mechanism.terms[2] = term("free-acid", Location::Bulk, 1);
    let changed = initial
        .apply(&MigrantTransition::Reaction(free), Direction::Forward)
        .unwrap();
    let changed = cleave(&changed, Rational::ZERO);
    let result = solve_history_scission(&changed, &perfect_network(), &mapping()).unwrap();
    assert_eq!(result.lost_bond_mol(), Rational::ZERO);
    assert_eq!(result.current_intact_mol(), Rational::integer(3));
    assert!(result.contributions().is_empty());
    let sol = result.network().surviving_network().sol_fraction();
    assert!(sol.contains(0.0));
    assert!(sol.width() < 1e-8);
}

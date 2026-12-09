//! Scientific accounting scenarios for declared extents, not kinetic predictions.

use fchem_durability::{
    BookedExtent, ChemicalChange, DamageEvent, DamageKind, DeclaredLaw, Direction, Formula,
    InventoryAmount, InventoryEntry, Location, Mechanism, MigrantState, MigrantTransition,
    MobileSpeciesInventory, PersistentChange, PhysicalTransfer, Rational, RefusalCode, Result,
    ReverseLaw, Species, SpeciesBasis, StoichiometricTerm, TransitionLaws, TransitionStep,
};
use fchem_formula::{Atom, Element};
use std::collections::BTreeSet;

const FIXTURE_SOURCE: &str = "synthetic declared-extent accounting fixture; no kinetic claim";

fn q(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn mol(n: i128, d: i128) -> InventoryAmount {
    InventoryAmount::Moles(q(n, d))
}

fn kg(n: i128, d: i128) -> InventoryAmount {
    InventoryAmount::MassKg(q(n, d))
}

fn molecule(id: &str, formula: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::Molecular {
            formula: Formula::parse(formula).unwrap(),
        },
        source: FIXTURE_SOURCE.into(),
    }
}

fn bound(id: &str, formula: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::BoundGroup {
            formula: Formula::parse(formula).unwrap(),
            network: "coating".into(),
        },
        source: FIXTURE_SOURCE.into(),
    }
}

fn mass_species(id: &str) -> Species {
    Species {
        id: id.into(),
        basis: SpeciesBasis::NonreactingMass {
            description: "opaque nonreacting sol fraction without an assigned molecular weight"
                .into(),
        },
        source: FIXTURE_SOURCE.into(),
    }
}

fn entry(species: &str, location: Location, amount: InventoryAmount) -> InventoryEntry {
    InventoryEntry {
        species: species.into(),
        location,
        amount,
    }
}

fn term(species: &str, location: Location, coefficient: i128) -> StoichiometricTerm {
    StoichiometricTerm {
        species: species.into(),
        location,
        coefficient: Rational::integer(coefficient),
    }
}

fn law() -> DeclaredLaw {
    DeclaredLaw {
        source: FIXTURE_SOURCE.into(),
        semantics: "apply the explicitly supplied exact step extent; infer no time-dependent rate"
            .into(),
    }
}

fn laws(reversible: bool) -> TransitionLaws {
    TransitionLaws {
        forward: law(),
        reverse: if reversible {
            ReverseLaw::Declared(law())
        } else {
            ReverseLaw::Irreversible {
                reason: "this authored step declares no reverse operation".into(),
            }
        },
    }
}

fn transfer(
    id: &str,
    species: &str,
    from: Location,
    to: Location,
    amount: InventoryAmount,
    reversible: bool,
) -> PhysicalTransfer {
    PhysicalTransfer {
        id: id.into(),
        species: species.into(),
        from,
        to,
        amount,
        boundary: "top face; explicitly prescribed contacting reservoir and extent".into(),
        laws: laws(reversible),
    }
}

fn evaporation(id: &str, amount: InventoryAmount) -> MigrantTransition {
    MigrantTransition::Evaporation {
        transfer: transfer(
            id,
            "ethanol",
            Location::Bulk,
            Location::Vapour,
            amount,
            false,
        ),
        volatility_source: "synthetic ethanol volatility declaration for a prescribed extent"
            .into(),
        face_mass_transfer_source: "synthetic top-face mass-transfer declaration; no rate inferred"
            .into(),
    }
}

fn extraction_damage() -> MigrantTransition {
    MigrantTransition::PersistentDamage(DamageEvent {
        id: "record-extraction-voids".into(),
        change: PersistentChange {
            kind: DamageKind::ExtractionVoids,
            description: "authored persistent structural consequence of the booked sol extraction"
                .into(),
            source: FIXTURE_SOURCE.into(),
        },
        laws: laws(false),
    })
}

fn hydrolysis(extent: Rational) -> MigrantTransition {
    MigrantTransition::Reaction(ChemicalChange {
        id: "ester-hydrolysis".into(),
        mechanism: Mechanism {
            id: "ethyl-acetate-water-acetic-acid-ethanol".into(),
            source: FIXTURE_SOURCE.into(),
            terms: vec![
                term("ester", Location::Bulk, -1),
                term("water", Location::Bulk, -1),
                term("acid", Location::Bulk, 1),
                term("ethanol", Location::Bulk, 1),
            ],
        },
        extent_mol: extent,
        laws: laws(true),
    })
}

fn binding(extent: Rational) -> MigrantTransition {
    let network = Location::Network("coating".into());
    MigrantTransition::Binding(ChemicalChange {
        id: "declared-carbonate-binding".into(),
        mechanism: Mechanism {
            id: "carbon-dioxide-bound-hydroxyl-bicarbonate".into(),
            source: FIXTURE_SOURCE.into(),
            terms: vec![
                term("carbon-dioxide", Location::Bulk, -1),
                term("hydroxyl-site", network.clone(), -1),
                term("bicarbonate-site", network, 1),
            ],
        },
        extent_mol: extent,
        laws: laws(true),
    })
}

fn hydrolysis_species() -> Vec<Species> {
    vec![
        molecule("ester", "C4H8O2"),
        molecule("water", "H2O"),
        molecule("acid", "C2H4O2"),
        molecule("ethanol", "C2H6O"),
    ]
}

fn hydrolysis_state() -> MigrantState {
    let inventory = MobileSpeciesInventory::new(
        hydrolysis_species(),
        vec![
            entry("ester", Location::Bulk, mol(1, 1000)),
            entry("water", Location::Bulk, mol(1, 2000)),
        ],
    )
    .unwrap();
    MigrantState::new(inventory, Some("water".into())).unwrap()
}

fn apply(state: &MigrantState, transition: &MigrantTransition) -> MigrantState {
    state.apply(transition, Direction::Forward).unwrap()
}

fn assert_closed(state: &MigrantState) {
    let report = state.audit().unwrap();
    assert_eq!(report.initial_composition, report.final_composition);
    assert!(report.rows.iter().all(|row| row.residual.value().is_zero()));
    assert!(
        state
            .ledger()
            .iter()
            .all(|step| step.element_and_charge_closed)
    );
}

fn assert_undeclared<T>(result: Result<T>) {
    match result {
        Err(refusal) => assert_eq!(refusal.code, RefusalCode::DurabilityTransitionUndeclared),
        Ok(_) => panic!("an undeclared transition unexpectedly succeeded"),
    }
}

fn altered_checkpoint(
    state: &MigrantState,
    species: &str,
    location: Location,
    amount: InventoryAmount,
) -> MobileSpeciesInventory {
    let mut entries: Vec<_> = state
        .inventory()
        .entries()
        .iter()
        .filter(|((id, at), _)| id != species || *at != location)
        .map(|((id, at), amount)| entry(id, at.clone(), *amount))
        .collect();
    entries.push(entry(species, location, amount));
    MobileSpeciesInventory::new(
        state.inventory().species().values().cloned().collect(),
        entries,
    )
    .unwrap()
}

#[test]
fn hydrolysis_consumes_one_water_store_and_product_wipe_preserves_composition() {
    let initial = hydrolysis_state();
    let reacted = apply(&initial, &hydrolysis(q(1, 5000)));
    for (species, expected) in [
        ("ester", mol(8, 10_000)),
        ("water", mol(3, 10_000)),
        ("acid", mol(2, 10_000)),
        ("ethanol", mol(2, 10_000)),
    ] {
        assert_eq!(
            reacted
                .inventory()
                .amount(species, &Location::Bulk)
                .unwrap(),
            expected
        );
    }
    assert_eq!(
        reacted.water().unwrap().at(&Location::Bulk).unwrap(),
        q(3, 10_000)
    );
    assert_eq!(reacted.water().unwrap().total().unwrap(), q(3, 10_000));
    assert_eq!(
        reacted.ledger()[0].extent,
        BookedExtent::ReactionMoles(q(1, 5000))
    );
    // Honest reaction changes species totals; unconditional conservation would fail.
    assert_ne!(
        initial.inventory().total("water").unwrap(),
        reacted.inventory().total("water").unwrap()
    );
    assert_eq!(
        initial.inventory().composition_totals().unwrap(),
        reacted.inventory().composition_totals().unwrap()
    );

    let wiped = apply(
        &reacted,
        &MigrantTransition::WipeTransfer(transfer(
            "wipe-produced-ethanol",
            "ethanol",
            Location::Bulk,
            Location::Wipe,
            mol(1, 10_000),
            false,
        )),
    );
    assert_eq!(
        wiped
            .inventory()
            .amount("ethanol", &Location::Bulk)
            .unwrap(),
        mol(1, 10_000)
    );
    assert_eq!(
        wiped
            .inventory()
            .amount("ethanol", &Location::Wipe)
            .unwrap(),
        mol(1, 10_000)
    );
    assert_eq!(wiped.inventory().total("ethanol").unwrap(), mol(2, 10_000));
    assert_closed(&wiped);
}

#[test]
fn unbooked_acid_loss_and_stale_second_water_store_refuse() {
    let reacted = apply(&hydrolysis_state(), &hydrolysis(q(1, 5000)));
    // 0.20 mmol acid minus an unexplained 0.05 mmol loss.
    let missing_acid = altered_checkpoint(&reacted, "acid", Location::Bulk, mol(3, 20_000));
    assert_undeclared(reacted.audit_candidate(&missing_acid));

    let stale_water = altered_checkpoint(&reacted, "water", Location::Bulk, mol(1, 2000));
    assert_undeclared(reacted.audit_candidate(&stale_water));
    let correct = reacted.inventory().composition_totals().unwrap();
    let stale = stale_water.composition_totals().unwrap();
    let h = Atom {
        element: Element::parse("H").unwrap(),
        isotope: None,
    };
    let o = Atom {
        element: Element::parse("O").unwrap(),
        isotope: None,
    };
    assert_eq!(
        stale.atoms[&h].checked_sub(correct.atoms[&h]).unwrap(),
        q(4, 10_000)
    );
    assert_eq!(
        stale.atoms[&o].checked_sub(correct.atoms[&o]).unwrap(),
        q(2, 10_000)
    );
    assert_eq!(reacted.water().unwrap().total().unwrap(), q(3, 10_000));
    assert_closed(&reacted);
}

#[test]
fn sorption_reverse_and_separately_declared_desorption_restore_inventory() {
    let inventory = MobileSpeciesInventory::new(
        vec![molecule("ethanol", "C2H6O")],
        vec![entry("ethanol", Location::Medium, mol(2, 1000))],
    )
    .unwrap();
    let initial = MigrantState::new(inventory, None).unwrap();
    let sorption = MigrantTransition::Sorption(transfer(
        "contact-uptake",
        "ethanol",
        Location::Medium,
        Location::Bulk,
        mol(1, 1000),
        true,
    ));
    let sorbed = apply(&initial, &sorption);
    let reversed = sorbed.apply(&sorption, Direction::Reverse).unwrap();
    assert_eq!(reversed.inventory(), initial.inventory());
    assert_eq!(reversed.ledger()[1].declaration, sorption);
    assert_eq!(
        reversed.ledger()[1].extent,
        BookedExtent::Transfer(mol(-1, 1000))
    );
    assert_closed(&reversed);

    let desorbed = apply(
        &sorbed,
        &MigrantTransition::Desorption(transfer(
            "back-to-contact-medium",
            "ethanol",
            Location::Bulk,
            Location::Medium,
            mol(1, 1000),
            true,
        )),
    );
    assert_eq!(desorbed.inventory(), initial.inventory());
    assert_closed(&desorbed);
}

#[test]
fn extraction_then_drying_keeps_extracted_sol_and_persistent_residue() {
    let inventory = MobileSpeciesInventory::new(
        vec![molecule("ethanol", "C2H6O"), mass_species("sol")],
        vec![
            entry("ethanol", Location::Medium, mol(2, 1000)),
            entry("sol", Location::Bulk, kg(1, 1000)),
        ],
    )
    .unwrap();
    let initial = MigrantState::new(inventory, None).unwrap();
    let steps = [
        MigrantTransition::Sorption(transfer(
            "solvent-exposure",
            "ethanol",
            Location::Medium,
            Location::Bulk,
            mol(1, 1000),
            true,
        )),
        MigrantTransition::ExtractionToMedium(transfer(
            "sol-extraction",
            "sol",
            Location::Bulk,
            Location::Medium,
            kg(1, 5000),
            false,
        )),
        extraction_damage(),
        evaporation("dry-after-extraction", mol(1, 1000)),
    ];
    let final_state = steps
        .iter()
        .fold(initial.clone(), |state, step| apply(&state, step));
    assert_eq!(
        final_state
            .inventory()
            .amount("ethanol", &Location::Bulk)
            .unwrap(),
        mol(0, 1)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("ethanol", &Location::Vapour)
            .unwrap(),
        mol(1, 1000)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("sol", &Location::Bulk)
            .unwrap(),
        kg(4, 5000)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("sol", &Location::Medium)
            .unwrap(),
        kg(1, 5000)
    );
    assert_eq!(final_state.inventory().total("sol").unwrap(), kg(1, 1000));
    assert_eq!(final_state.residue().len(), 1);
    assert_eq!(final_state.residue()[0].kind, DamageKind::ExtractionVoids);
    assert_ne!(final_state.inventory(), initial.inventory());
    assert_undeclared(final_state.audit_candidate(initial.inventory()));
    let retained_ethanol =
        altered_checkpoint(&final_state, "ethanol", Location::Bulk, mol(1, 1000));
    assert_undeclared(final_state.audit_candidate(&retained_ethanol));
    assert_closed(&final_state);
}

#[test]
fn surface_bloom_counterface_and_wipe_are_distinct_conserved_reservoirs() {
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(
            vec![mass_species("oil")],
            vec![entry("oil", Location::Medium, kg(3, 1000))],
        )
        .unwrap(),
        None,
    )
    .unwrap();
    let steps = [
        MigrantTransition::Sorption(transfer(
            "oil-contact",
            "oil",
            Location::Medium,
            Location::Bulk,
            kg(1, 1000),
            true,
        )),
        MigrantTransition::SurfaceMigration(transfer(
            "rest-bloom",
            "oil",
            Location::Bulk,
            Location::Surface,
            kg(1, 1000),
            false,
        )),
        MigrantTransition::CounterfaceTransfer(transfer(
            "contact-transfer",
            "oil",
            Location::Surface,
            Location::Counterface,
            kg(1, 4000),
            false,
        )),
        MigrantTransition::WipeTransfer(transfer(
            "wipe-surface",
            "oil",
            Location::Surface,
            Location::Wipe,
            kg(3, 4000),
            false,
        )),
    ];
    let final_state = steps
        .iter()
        .fold(initial, |state, step| apply(&state, step));
    assert_eq!(
        final_state
            .inventory()
            .amount("oil", &Location::Counterface)
            .unwrap(),
        kg(1, 4000)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("oil", &Location::Wipe)
            .unwrap(),
        kg(3, 4000)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("oil", &Location::Surface)
            .unwrap(),
        kg(0, 1)
    );
    assert_eq!(
        final_state
            .inventory()
            .amount("oil", &Location::Medium)
            .unwrap(),
        kg(2, 1000)
    );
    assert_eq!(final_state.inventory().total("oil").unwrap(), kg(3, 1000));
    let omitted_counterface =
        altered_checkpoint(&final_state, "oil", Location::Counterface, kg(0, 1));
    assert_undeclared(final_state.audit_candidate(&omitted_counterface));
    assert_closed(&final_state);
}

#[test]
fn reversible_binding_accounts_for_network_groups_and_charge() {
    let network = Location::Network("coating".into());
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(
            vec![
                molecule("carbon-dioxide", "CO2"),
                bound("hydroxyl-site", "OH-"),
                bound("bicarbonate-site", "HCO3-"),
            ],
            vec![
                entry("carbon-dioxide", Location::Bulk, mol(4, 10_000)),
                entry("hydroxyl-site", network.clone(), mol(1, 1000)),
            ],
        )
        .unwrap(),
        None,
    )
    .unwrap();
    let declared = binding(q(2, 10_000));
    let bound_state = apply(&initial, &declared);
    assert_eq!(
        bound_state
            .inventory()
            .amount("carbon-dioxide", &Location::Bulk)
            .unwrap(),
        mol(2, 10_000)
    );
    assert_eq!(
        bound_state
            .inventory()
            .amount("hydroxyl-site", &network)
            .unwrap(),
        mol(8, 10_000)
    );
    assert_eq!(
        bound_state
            .inventory()
            .amount("bicarbonate-site", &network)
            .unwrap(),
        mol(2, 10_000)
    );
    assert_eq!(
        bound_state
            .inventory()
            .composition_totals()
            .unwrap()
            .charge_moles,
        q(-1, 1000)
    );
    assert_eq!(
        bound_state.ledger()[0].extent,
        BookedExtent::BindingMoles(q(2, 10_000))
    );
    assert_closed(&bound_state);
    let restored = bound_state.apply(&declared, Direction::Reverse).unwrap();
    assert_eq!(restored.inventory(), initial.inventory());
    assert_eq!(
        restored.ledger()[1].extent,
        BookedExtent::BindingMoles(q(-2, 10_000))
    );
    assert_closed(&restored);
}

#[test]
fn oxygen_uptake_and_oxidation_consume_reactants_by_declared_stoichiometry() {
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(
            vec![
                molecule("ethanol", "C2H6O"),
                molecule("oxygen", "O2"),
                molecule("acetaldehyde", "C2H4O"),
                molecule("water", "H2O"),
            ],
            vec![
                entry("ethanol", Location::Bulk, mol(1, 1000)),
                entry("oxygen", Location::Medium, mol(5, 10_000)),
            ],
        )
        .unwrap(),
        Some("water".into()),
    )
    .unwrap();
    let oxygenated = apply(
        &initial,
        &MigrantTransition::Sorption(transfer(
            "oxygen-uptake",
            "oxygen",
            Location::Medium,
            Location::Bulk,
            mol(3, 10_000),
            true,
        )),
    );
    let oxidized = apply(
        &oxygenated,
        &MigrantTransition::Reaction(ChemicalChange {
            id: "declared-ethanol-oxidation".into(),
            mechanism: Mechanism {
                id: "two-ethanol-plus-oxygen".into(),
                source: FIXTURE_SOURCE.into(),
                terms: vec![
                    term("ethanol", Location::Bulk, -2),
                    term("oxygen", Location::Bulk, -1),
                    term("acetaldehyde", Location::Bulk, 2),
                    term("water", Location::Bulk, 2),
                ],
            },
            extent_mol: q(2, 10_000),
            laws: laws(false),
        }),
    );
    assert_eq!(
        oxidized
            .inventory()
            .amount("ethanol", &Location::Bulk)
            .unwrap(),
        mol(6, 10_000)
    );
    assert_eq!(
        oxidized
            .inventory()
            .amount("oxygen", &Location::Bulk)
            .unwrap(),
        mol(1, 10_000)
    );
    assert_eq!(
        oxidized
            .inventory()
            .amount("oxygen", &Location::Medium)
            .unwrap(),
        mol(2, 10_000)
    );
    assert_eq!(
        oxidized.inventory().total("acetaldehyde").unwrap(),
        mol(4, 10_000)
    );
    assert_eq!(oxidized.water().unwrap().total().unwrap(), q(4, 10_000));
    assert_closed(&oxidized);
}

#[test]
fn mass_bins_cannot_react_or_bind_and_refusals_leave_state_unchanged() {
    let network = Location::Network("coating".into());
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(
            vec![mass_species("opaque-sol"), bound("adduct", "C2H6O")],
            vec![entry("opaque-sol", Location::Bulk, kg(1, 1000))],
        )
        .unwrap(),
        None,
    )
    .unwrap();
    let original = initial.clone();
    let change = ChemicalChange {
        id: "invalid-mass-to-bound-adduct".into(),
        mechanism: Mechanism {
            id: "missing-molar-composition".into(),
            source: FIXTURE_SOURCE.into(),
            terms: vec![
                term("opaque-sol", Location::Bulk, -1),
                term("adduct", network, 1),
            ],
        },
        extent_mol: q(1, 10_000),
        laws: laws(true),
    };
    for invalid in [
        MigrantTransition::Reaction(change.clone()),
        MigrantTransition::Binding(change),
    ] {
        assert_undeclared(initial.apply(&invalid, Direction::Forward));
        assert_eq!(initial, original);
    }
}

#[test]
fn missing_laws_impossible_extents_and_failed_batches_are_atomic() {
    let initial = hydrolysis_state();
    let original = initial.clone();
    let mut missing_law = hydrolysis(q(1, 5000));
    if let MigrantTransition::Reaction(change) = &mut missing_law {
        change.laws.forward.source.clear();
    }
    assert_undeclared(initial.apply(&missing_law, Direction::Forward));
    assert_undeclared(initial.apply(&hydrolysis(q(6, 10_000)), Direction::Forward));
    assert_undeclared(initial.apply(&hydrolysis(q(-1, 10_000)), Direction::Forward));
    assert_undeclared(initial.apply(&hydrolysis(q(1, 10_000)), Direction::Reverse));
    assert_eq!(initial, original);
    let steps = [
        TransitionStep {
            transition: hydrolysis(q(2, 10_000)),
            direction: Direction::Forward,
        },
        TransitionStep {
            transition: hydrolysis(q(4, 10_000)),
            direction: Direction::Forward,
        },
    ];
    assert_undeclared(initial.apply_sequence(&steps));
    assert_eq!(initial, original);
    assert!(initial.ledger().is_empty());

    let reacted = apply(&initial, &hydrolysis(q(2, 10_000)));
    let dry = evaporation("irreversible-drying", mol(1, 10_000));
    let dried = apply(&reacted, &dry);
    assert_undeclared(dried.apply(&dry, Direction::Reverse));
    let missing_volatility = MigrantTransition::Evaporation {
        transfer: transfer(
            "unidentified-evaporation",
            "ethanol",
            Location::Bulk,
            Location::Vapour,
            mol(1, 10_000),
            false,
        ),
        volatility_source: String::new(),
        face_mass_transfer_source: FIXTURE_SOURCE.into(),
    };
    assert_undeclared(reacted.apply(&missing_volatility, Direction::Forward));
    assert_closed(&dried);
}

struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn between(&mut self, low: i128, high: i128) -> i128 {
        low + i128::from(self.next() % u64::try_from(high - low + 1).unwrap())
    }
}

#[test]
fn seeded_mixed_histories_close_independently_predicted_amounts() {
    const MASTER_SEED: u64 = 0x8b31_6ca4_d270_ef59;
    const CASES: usize = 256;
    const UNIT: i128 = 1_000_000;
    eprintln!("mixed migrant histories: seed={MASTER_SEED:#018x}; cases={CASES}; steps=12");
    let mut master = Seeded(MASTER_SEED);
    let network = Location::Network("coating".into());
    let mut species = hydrolysis_species();
    species.extend([
        molecule("carbon-dioxide", "CO2"),
        bound("hydroxyl-site", "OH-"),
        bound("bicarbonate-site", "HCO3-"),
        mass_species("sol"),
    ]);
    let initial = MigrantState::new(
        MobileSpeciesInventory::new(
            species,
            vec![
                entry("ester", Location::Bulk, mol(1000, UNIT)),
                entry("water", Location::Bulk, mol(500, UNIT)),
                entry("ethanol", Location::Medium, mol(2000, UNIT)),
                entry("carbon-dioxide", Location::Bulk, mol(400, UNIT)),
                entry("hydroxyl-site", network.clone(), mol(1000, UNIT)),
                entry("sol", Location::Bulk, kg(1000, UNIT)),
            ],
        )
        .unwrap(),
        Some("water".into()),
    )
    .unwrap();

    for case in 0..CASES {
        let seed = master.next();
        let mut random = Seeded(seed);
        // Positive micromole/microkilogram extents with ample available matter.
        // Expectations below come directly from these authored scenario amounts.
        let reaction = random.between(120, 300);
        let reaction_reverse = random.between(1, reaction / 3);
        let uptake = random.between(2, 30);
        let bloom = random.between(2, uptake);
        let counterface = random.between(1, bloom - 1);
        let wipe = bloom - counterface;
        let desorption = random.between(1, uptake);
        let evaporated = random.between(1, uptake);
        let bound_amount = random.between(10, 200);
        let unbound = random.between(1, bound_amount);
        let extracted = random.between(1, 300);
        let steps = [
            TransitionStep {
                transition: MigrantTransition::Sorption(transfer(
                    "uptake",
                    "ethanol",
                    Location::Medium,
                    Location::Bulk,
                    mol(uptake, UNIT),
                    true,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: hydrolysis(q(reaction, UNIT)),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: binding(q(bound_amount, UNIT)),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: MigrantTransition::SurfaceMigration(transfer(
                    "bloom",
                    "ethanol",
                    Location::Bulk,
                    Location::Surface,
                    mol(bloom, UNIT),
                    false,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: MigrantTransition::CounterfaceTransfer(transfer(
                    "counterface",
                    "ethanol",
                    Location::Surface,
                    Location::Counterface,
                    mol(counterface, UNIT),
                    false,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: MigrantTransition::WipeTransfer(transfer(
                    "wipe",
                    "ethanol",
                    Location::Surface,
                    Location::Wipe,
                    mol(wipe, UNIT),
                    false,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: MigrantTransition::Desorption(transfer(
                    "desorb",
                    "ethanol",
                    Location::Bulk,
                    Location::Medium,
                    mol(desorption, UNIT),
                    true,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: MigrantTransition::ExtractionToMedium(transfer(
                    "extract",
                    "sol",
                    Location::Bulk,
                    Location::Medium,
                    kg(extracted, UNIT),
                    false,
                )),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: evaporation("evaporate", mol(evaporated, UNIT)),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: extraction_damage(),
                direction: Direction::Forward,
            },
            TransitionStep {
                transition: binding(q(unbound, UNIT)),
                direction: Direction::Reverse,
            },
            TransitionStep {
                transition: hydrolysis(q(reaction_reverse, UNIT)),
                direction: Direction::Reverse,
            },
        ];
        let final_state = initial.apply_sequence(&steps).unwrap_or_else(|error| {
            panic!("seed={seed:#018x} case={case}: history refused: {error}")
        });
        let net_reaction = reaction - reaction_reverse;
        let net_bound = bound_amount - unbound;
        for (id, expected) in [
            ("ester", mol(1000 - net_reaction, UNIT)),
            ("water", mol(500 - net_reaction, UNIT)),
            ("acid", mol(net_reaction, UNIT)),
            ("ethanol", mol(2000 + net_reaction, UNIT)),
            ("carbon-dioxide", mol(400 - net_bound, UNIT)),
            ("hydroxyl-site", mol(1000 - net_bound, UNIT)),
            ("bicarbonate-site", mol(net_bound, UNIT)),
            ("sol", kg(1000, UNIT)),
        ] {
            let actual = final_state.inventory().total(id).unwrap_or_else(|error| {
                panic!("seed={seed:#018x} case={case}: {id} total refused: {error}")
            });
            assert_eq!(
                actual, expected,
                "seed={seed:#018x} case={case} species={id}"
            );
        }
        for (location, expected) in [
            (
                Location::Bulk,
                uptake + net_reaction - bloom - desorption - evaporated,
            ),
            (Location::Surface, 0),
            (Location::Wipe, wipe),
            (Location::Counterface, counterface),
            (Location::Medium, 2000 - uptake + desorption),
            (Location::Vapour, evaporated),
        ] {
            let actual = final_state
                .inventory()
                .amount("ethanol", &location)
                .unwrap_or_else(|error| {
                    panic!("seed={seed:#018x} case={case}: ethanol at {location} refused: {error}")
                });
            assert_eq!(
                actual,
                mol(expected, UNIT),
                "seed={seed:#018x} case={case} location={location}"
            );
        }
        let sol_bulk = final_state
            .inventory()
            .amount("sol", &Location::Bulk)
            .unwrap_or_else(|error| {
                panic!("seed={seed:#018x} case={case}: sol amount refused: {error}")
            });
        assert_eq!(
            sol_bulk,
            kg(1000 - extracted, UNIT),
            "seed={seed:#018x} case={case}"
        );
        let report = final_state.audit().unwrap_or_else(|error| {
            panic!("seed={seed:#018x} case={case}: audit refused: {error}")
        });
        assert_eq!(
            report.initial_composition, report.final_composition,
            "seed={seed:#018x} case={case}"
        );
        assert!(
            report.rows.iter().all(|row| row.residual.value().is_zero()),
            "seed={seed:#018x} case={case}"
        );
        assert_eq!(report.steps, 12, "seed={seed:#018x} case={case}");
        assert_eq!(
            final_state.residue().len(),
            1,
            "seed={seed:#018x} case={case}"
        );
        let kinds: BTreeSet<_> = final_state
            .ledger()
            .iter()
            .map(|receipt| receipt.declaration.kind())
            .collect();
        assert_eq!(
            kinds.len(),
            10,
            "seed={seed:#018x} case={case}: every transition kind must execute"
        );
        let water = final_state
            .water()
            .and_then(|view| view.total())
            .unwrap_or_else(|error| {
                panic!("seed={seed:#018x} case={case}: water view refused: {error}")
            });
        assert_eq!(
            water,
            q(500 - net_reaction, UNIT),
            "seed={seed:#018x} case={case}"
        );
    }
}

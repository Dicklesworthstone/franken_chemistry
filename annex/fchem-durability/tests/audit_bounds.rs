//! Exact representation limits across history channels, without kinetic claims.

use fchem_durability::{
    ChemicalChange, DeclaredLaw, Direction, Formula, InventoryAmount, InventoryEntry, Location,
    Mechanism, MigrantState, MigrantTransition, MobileSpeciesInventory, PhysicalTransfer, Rational,
    RefusalCode, ReverseLaw, Species, SpeciesBasis, StoichiometricTerm, TransitionLaws,
};

const SOURCE: &str = "synthetic representation-bound fixture; no physical feasibility claim";
const MAX: Rational = Rational::integer(i128::MAX);

fn laws() -> TransitionLaws {
    let law = DeclaredLaw {
        source: SOURCE.into(),
        semantics: "apply the declared exact extent without predicting a rate".into(),
    };
    TransitionLaws {
        forward: law.clone(),
        reverse: ReverseLaw::Declared(law),
    }
}

fn species(id: &str, bound: bool) -> Species {
    let formula = Formula::parse("H").unwrap();
    Species {
        id: id.into(),
        basis: if bound {
            SpeciesBasis::BoundGroup {
                formula,
                network: "film".into(),
            }
        } else {
            SpeciesBasis::Molecular { formula }
        },
        source: SOURCE.into(),
    }
}

fn initial(species: Vec<Species>) -> MigrantState {
    let inventory = MobileSpeciesInventory::new(
        species,
        vec![InventoryEntry {
            species: "a".into(),
            location: Location::Bulk,
            amount: InventoryAmount::Moles(MAX),
        }],
    )
    .unwrap();
    MigrantState::new(inventory, None).unwrap()
}

fn change(id: &str, from: (&str, Location), to: (&str, Location)) -> ChemicalChange {
    ChemicalChange {
        id: id.into(),
        mechanism: Mechanism {
            id: format!("{id}-mechanism"),
            source: SOURCE.into(),
            terms: vec![
                StoichiometricTerm {
                    species: from.0.into(),
                    location: from.1,
                    coefficient: Rational::integer(-1),
                },
                StoichiometricTerm {
                    species: to.0.into(),
                    location: to.1,
                    coefficient: Rational::ONE,
                },
            ],
        },
        extent_mol: MAX,
        laws: laws(),
    }
}

fn surface_transfer() -> MigrantTransition {
    MigrantTransition::SurfaceMigration(PhysicalTransfer {
        id: "a-bulk-to-surface".into(),
        species: "a".into(),
        from: Location::Bulk,
        to: Location::Surface,
        amount: InventoryAmount::Moles(MAX),
        boundary: "declared internal bulk/surface exchange".into(),
        laws: laws(),
    })
}

#[test]
fn unrepresentable_cumulative_channel_refuses_before_publishing_history() {
    let initial = initial(vec![species("a", false), species("b", false)]);
    let transfer = surface_transfer();
    let surface_to_b = MigrantTransition::Reaction(change(
        "surface-a-to-b",
        ("a", Location::Surface),
        ("b", Location::Bulk),
    ));
    let b_to_a = MigrantTransition::Reaction(change(
        "b-to-bulk-a",
        ("b", Location::Bulk),
        ("a", Location::Bulk),
    ));
    let state = initial
        .apply(&transfer, Direction::Forward)
        .unwrap()
        .apply(&surface_to_b, Direction::Forward)
        .unwrap()
        .apply(&b_to_a, Direction::Forward)
        .unwrap();
    assert_eq!(state.inventory(), initial.inventory());
    assert!(state.audit().is_ok());

    // The next live inventory would fit, but the transfer channel would contain
    // -2*MAX at a/bulk. A successful state must remain exactly auditable.
    let before = state.clone();
    assert_eq!(
        state.apply(&transfer, Direction::Forward).unwrap_err().code,
        RefusalCode::Overflow
    );
    assert_eq!(state, before);
    assert_eq!(state.ledger().len(), 3);
    assert!(state.audit().is_ok());
}

#[test]
fn minimum_signed_channel_cancels_without_negation_and_its_limit_is_atomic() {
    let initial = initial(vec![species("a", false), species("b", false)]);
    let surface_to_b = MigrantTransition::Reaction(change(
        "surface-a-to-b",
        ("a", Location::Surface),
        ("b", Location::Bulk),
    ));
    let b_to_a = MigrantTransition::Reaction(change(
        "b-to-bulk-a",
        ("b", Location::Bulk),
        ("a", Location::Bulk),
    ));
    let cycle = initial
        .apply(&surface_transfer(), Direction::Forward)
        .unwrap()
        .apply(&surface_to_b, Direction::Forward)
        .unwrap()
        .apply(&b_to_a, Direction::Forward)
        .unwrap();
    // Use another destination: its positive channel is 1, while the existing
    // surface channel remains MAX. Only the bulk channel reaches i128::MIN.
    let unit_extraction = MigrantTransition::ExtractionToMedium(PhysicalTransfer {
        id: "unit-extraction".into(),
        species: "a".into(),
        from: Location::Bulk,
        to: Location::Medium,
        amount: InventoryAmount::Moles(Rational::ONE),
        boundary: "declared contacting medium".into(),
        laws: laws(),
    });
    let state = cycle.apply(&unit_extraction, Direction::Forward).unwrap();
    let report = state.audit().unwrap();
    let row = report
        .rows
        .iter()
        .find(|row| row.species == "a" && row.location == Location::Bulk)
        .unwrap();
    assert_eq!(
        row.transfer_delta,
        InventoryAmount::Moles(Rational::integer(i128::MIN))
    );
    assert_eq!(
        row.current,
        InventoryAmount::Moles(Rational::integer(i128::MAX - 1))
    );
    assert_eq!(row.reaction_delta, InventoryAmount::Moles(MAX));
    assert_eq!(row.residual, InventoryAmount::Moles(Rational::ZERO));

    let before = state.clone();
    assert_eq!(
        state
            .apply(&unit_extraction, Direction::Forward)
            .unwrap_err()
            .code,
        RefusalCode::Overflow
    );
    assert_eq!(state, before);
    assert_eq!(state.ledger().len(), 4);
    assert!(state.audit().is_ok());
}

#[test]
fn opposite_large_channels_close_without_intermediate_residual_overflow() {
    let initial = initial(vec![
        species("a", false),
        species("bound", true),
        species("c", false),
    ]);
    let bind = MigrantTransition::Binding(change(
        "bind-a",
        ("a", Location::Bulk),
        ("bound", Location::Network("film".into())),
    ));
    let unbind_at_surface = MigrantTransition::Binding(change(
        "unbind-at-surface",
        ("bound", Location::Network("film".into())),
        ("a", Location::Surface),
    ));
    let react = MigrantTransition::Reaction(change(
        "bulk-a-to-c",
        ("a", Location::Bulk),
        ("c", Location::Bulk),
    ));
    let state = initial
        .apply(&bind, Direction::Forward)
        .unwrap()
        .apply(&unbind_at_surface, Direction::Forward)
        .unwrap()
        .apply(&surface_transfer(), Direction::Reverse)
        .unwrap()
        .apply(&react, Direction::Forward)
        .unwrap();
    let report = state.audit().unwrap();
    let row = report
        .rows
        .iter()
        .find(|row| row.species == "a" && row.location == Location::Bulk)
        .unwrap();
    let negative_max = InventoryAmount::Moles(Rational::integer(-i128::MAX));
    assert_eq!(row.initial, InventoryAmount::Moles(MAX));
    assert_eq!(row.current, InventoryAmount::Moles(Rational::ZERO));
    assert_eq!(row.transfer_delta, InventoryAmount::Moles(MAX));
    assert_eq!(row.binding_delta, negative_max);
    assert_eq!(row.reaction_delta, negative_max);
    assert_eq!(row.residual, InventoryAmount::Moles(Rational::ZERO));
    assert_eq!(report.initial_composition, report.final_composition);
}

//! Partial carrier exchange preserves exact incoming composition and all old material.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_durability::*;
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmEvent, MolarFilmProblem, MolarProfile,
    MolarSpeciesInput, MolarTimeControl,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::{Face, FixedDomain};

const SOURCE: &str = "declared synthetic receiver-exchange control";

fn q(value: &str) -> Rational {
    value.parse().unwrap()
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

fn entry(id: &str, location: Location, amount: Rational) -> InventoryEntry {
    InventoryEntry {
        species: id.into(),
        location,
        amount: InventoryAmount::Moles(amount),
    }
}

fn amount(state: &MigrantState, id: &str, location: Location) -> Rational {
    match state.inventory().amount(id, &location).unwrap() {
        InventoryAmount::Moles(value) => value,
        InventoryAmount::MassKg(_) => panic!("expected a molecular test inventory"),
    }
}

fn point(value: Rational) -> QuantityInput {
    QuantityInput::illustrative(RationalInterval::point(value), SOURCE).unwrap()
}

fn coefficient(value: Rational) -> SelectedCoefficient {
    SelectedCoefficient::new(point(value), value, SOURCE.into()).unwrap()
}

fn partition(initial: Rational) -> MolarBoundary {
    MolarBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: Rational::ONE,
        initial_mol: initial,
        partition: coefficient(Rational::ONE),
        transfer_m_s: coefficient(q("10")),
        source: "original finite receiver declaration".into(),
    }
}

fn mobile(state: &MigrantState, id: &str, maximum_concentration: Rational) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: id.into(),
        profile: MolarProfile::Uniform {
            total_mol: amount(state, id, Location::Bulk),
        },
        diffusion: MolarDiffusion::new(
            DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Polymer,
                ConcentrationBasis::MolesPerCurrentVolume,
                ["T", "c", "state"]
                    .map(|axis| AxisId::new(axis).unwrap())
                    .to_vec(),
            )
            .unwrap(),
            point(Rational::ONE),
            RationalInterval::point(q("300")),
            RationalInterval::new(Rational::ZERO, maximum_concentration).unwrap(),
            "fixed".into(),
            "constant mutual D over the declared synthetic support".into(),
        )
        .unwrap(),
        diffusivity_m2_s: Rational::ONE,
        gamma: point(Rational::ONE),
        substrate: MolarBoundary::Sealed {
            source: "sealed backing".into(),
        },
        top: partition(amount(state, id, Location::Medium)),
        source: "uniform realization of the unchanged exact checkpoint".into(),
    }
}

fn bind(
    state: &MigrantState,
    species: Vec<MolarSpeciesInput>,
    retained: Vec<RetainedLocation>,
) -> CheckpointTransport {
    let geometry = FilmGeometry::new(
        Rational::ONE,
        Rational::ONE,
        4,
        q("300"),
        "fixed".into(),
        FixedDomain::new(
            Rational::ONE,
            RationalInterval::point(Rational::ONE),
            Rational::ZERO,
            SOURCE.into(),
        )
        .unwrap(),
        SOURCE.into(),
    )
    .unwrap();
    let problem = MolarFilmProblem::new(
        geometry,
        species,
        SOURCE.into(),
        "no continuing reaction or binding".into(),
        "independent passive neutral transport".into(),
    )
    .unwrap();
    CheckpointTransport::new(state, problem, retained).unwrap()
}

fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.005, 0.05, 1e-12, 1e-7, 1e-13, 1e-12, 100_000).unwrap()
}

fn incoming(water: &str, acid: &str, labelled: &str) -> BTreeMap<String, Rational> {
    BTreeMap::from([
        ("water".into(), q(water)),
        ("acid".into(), q(acid)),
        ("labelled".into(), q(labelled)),
    ])
}

fn retained(id: &str, location: Location) -> RetainedLocation {
    RetainedLocation {
        species: id.into(),
        location,
        reason: "existing inventory stays outside the active film and bath".into(),
    }
}

fn binding() -> CheckpointTransport {
    let mut species = vec![
        molecular("water", "H2O"),
        molecular("acid", "C2H4O2"),
        molecular("labelled", "[13]CH4"),
        molecular("ion", "Na+"),
    ];
    species.push(Species {
        id: "network".into(),
        basis: SpeciesBasis::BoundGroup {
            formula: Formula::parse("CHNO2").unwrap(),
            network: "film".into(),
        },
        source: SOURCE.into(),
    });
    species.push(Species {
        id: "host".into(),
        basis: SpeciesBasis::NonreactingMass {
            description: "opaque nonreacting host".into(),
        },
        source: SOURCE.into(),
    });
    let state = MigrantState::new(
        MobileSpeciesInventory::new(
            species,
            vec![
                entry("water", Location::Bulk, q("1/4")),
                entry("water", Location::Medium, q("1/2")),
                entry("acid", Location::Bulk, q("1/10")),
                entry("acid", Location::Medium, q("1/20")),
                entry("acid", Location::Wipe, q("1/20")),
                entry("ion", Location::Bulk, q("1/10")),
                entry("network", Location::Network("film".into()), q("1/20")),
                InventoryEntry {
                    species: "host".into(),
                    location: Location::Bulk,
                    amount: InventoryAmount::MassKg(q("1/10")),
                },
            ],
        )
        .unwrap(),
        Some("water".into()),
    )
    .unwrap()
    .apply(
        &MigrantTransition::PersistentDamage(DamageEvent {
            id: "earlier-extraction-damage".into(),
            change: PersistentChange {
                kind: DamageKind::ExtractionVoids,
                description: "existing structural history without a response magnitude".into(),
                source: SOURCE.into(),
            },
            laws: TransitionLaws {
                forward: DeclaredLaw {
                    source: SOURCE.into(),
                    semantics: "retain damage without changing material amounts".into(),
                },
                reverse: ReverseLaw::Irreversible {
                    reason: "no healing law supplied".into(),
                },
            },
        }),
        Direction::Forward,
    )
    .unwrap();
    bind(
        &state,
        ["water", "acid", "labelled"]
            .map(|id| mobile(&state, id, q("10")))
            .to_vec(),
        vec![
            retained("acid", Location::Wipe),
            retained("ion", Location::Bulk),
            retained("network", Location::Network("film".into())),
            retained("host", Location::Bulk),
        ],
    )
}

fn water_state(bulk: Rational, medium: Rational) -> MigrantState {
    MigrantState::new(
        MobileSpeciesInventory::new(
            vec![molecular("water", "H2O")],
            vec![
                entry("water", Location::Bulk, bulk),
                entry("water", Location::Medium, medium),
            ],
        )
        .unwrap(),
        Some("water".into()),
    )
    .unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12,
        "{actual:e} != {expected:e}"
    );
}

#[test]
fn partial_water_refill_preserves_the_checkpoint_and_changes_the_next_transport_segment() {
    let binding = binding();
    let before = binding
        .history(&control())
        .unwrap()
        .advance(q("1/10"))
        .unwrap();
    let added = incoming("1/2", "0", "0");
    let after = before
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            added.clone(),
            "fresh water-bearing refill",
        )
        .unwrap();
    for (old, new) in before
        .transport()
        .species()
        .iter()
        .zip(after.transport().species())
    {
        let extra = if old.id() == "water" { 0.5 } else { 0.0 };
        close(new.top_amount_mol(), old.top_amount_mol() / 2.0 + extra);
        close(new.wiped_amount_mol(), old.top_amount_mol() / 2.0);
        assert_eq!(new.cell_amounts_mol(), old.cell_amounts_mol());
        assert_eq!(new.face_net_transfers_mol(), old.face_net_transfers_mol());
    }
    assert_eq!(
        after.transport().elapsed_s(),
        before.transport().elapsed_s()
    );
    assert_eq!(
        after.transport().attempted_steps(),
        before.transport().attempted_steps()
    );
    assert_eq!(after.transport().problem(), before.transport().problem());
    let old = before.transport().active_problem();
    let new = after.transport().active_problem();
    assert_eq!(new.geometry(), old.geometry());
    assert_eq!(new.species(), old.species());
    assert_eq!(new.source(), old.source());
    assert_eq!(new.nonreacting_premise(), old.nonreacting_premise());
    assert_eq!(
        new.independent_transport_premise(),
        old.independent_transport_premise()
    );
    // The original receiver declaration stays fixed. Its derived bound
    // must cover the retained half plus the fresh half mole of water.
    assert_eq!(old.maximum_concentration_mol_m3("water"), Some(q("1/2")));
    assert_eq!(new.maximum_concentration_mol_m3("water"), Some(q("3/4")));
    for id in ["acid", "labelled"] {
        assert_eq!(
            new.maximum_concentration_mol_m3(id),
            old.maximum_concentration_mol_m3(id)
        );
    }
    assert_eq!(after.control(), before.control());
    assert_eq!(after.binding().checkpoint(), binding.checkpoint());
    assert_eq!(after.binding().checkpoint().residue().len(), 1);
    assert_eq!(after.audit().unchanged_charge_moles, q("1/10"));
    assert_eq!(
        after.audit().unchanged_nonreacting_mass_kg["host"],
        q("1/10")
    );
    close(
        after
            .amount_mol("network", &Location::Network("film".into()))
            .unwrap(),
        0.05,
    );
    assert!(after.amount_mol("acid", &Location::Wipe).unwrap() > 0.05);
    assert!(after.retired().is_empty());
    assert_eq!(after.introduced().len(), 1);
    let supplied = &after.introduced()[0];
    assert_eq!(supplied.species, "water");
    assert_eq!(supplied.location, Location::Medium);
    assert_eq!(supplied.face, Face::Top);
    assert_eq!(supplied.amount_mol, q("1/2"));
    assert_eq!(supplied.source, "fresh water-bearing refill");
    assert_eq!(supplied.event_index, 1);
    let MolarFilmEvent::ReceiverExchange(receipt) = after.transport().events().last().unwrap()
    else {
        panic!("missing receiver exchange receipt");
    };
    assert_eq!(receipt.incoming_by_species_mol(), &added);
    assert_eq!(receipt.fraction(), q("1/2"));
    assert_eq!(receipt.time_s(), q("1/10"));

    let continued = after.advance(q("1/10")).unwrap();
    assert!(
        continued.amount_mol("water", &Location::Bulk).unwrap()
            > after.amount_mol("water", &Location::Bulk).unwrap()
    );
    assert!(
        continued.amount_mol("acid", &Location::Bulk).unwrap()
            < after.amount_mol("acid", &Location::Bulk).unwrap()
    );
    for location in [
        Location::Bulk,
        Location::Medium,
        Location::Wipe,
        Location::Vapour,
    ] {
        assert_eq!(
            continued.water_amount_mol(&location),
            continued.amount_mol("water", &location)
        );
    }
    let water = continued
        .audit()
        .species
        .iter()
        .find(|row| row.species == "water")
        .unwrap();
    assert_eq!(water.initial_mol, q("3/4"));
    assert_eq!(water.introduced_mol, q("1/2"));
    assert_eq!(water.expected_mol, q("5/4"));
    close(water.final_mol, 1.25);
    assert!(
        continued
            .audit()
            .species
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(
        continued
            .audit()
            .elements
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(!continued.admitted());
}

#[test]
fn repeated_refills_can_introduce_an_initially_absent_tracked_isotope_without_renaming_it() {
    let original = binding();
    let first = original
        .history(&control())
        .unwrap()
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming("1/2", "0", "1/8"),
            "first sourced mixture",
        )
        .unwrap();
    let second = first
        .exchange_receiver(
            Face::Top,
            q("1/3"),
            incoming("0", "0", "1/10"),
            "second sourced mixture",
        )
        .unwrap()
        .advance(q("1/10"))
        .unwrap();
    let labelled = second
        .audit()
        .species
        .iter()
        .find(|row| row.species == "labelled")
        .unwrap();
    assert_eq!(labelled.initial_mol, Rational::ZERO);
    assert_eq!(labelled.introduced_mol, q("9/40"));
    assert_eq!(labelled.expected_mol, q("9/40"));
    close(labelled.final_mol, 0.225);
    let carbon = second
        .audit()
        .elements
        .iter()
        .find(|row| row.atom.isotope == Some(13))
        .unwrap();
    assert_eq!(carbon.initial_mol, Rational::ZERO);
    assert_eq!(carbon.introduced_mol, q("9/40"));
    assert_eq!(carbon.expected_mol, q("9/40"));
    let hydrogen = second
        .audit()
        .elements
        .iter()
        .find(|row| row.atom.element.symbol() == "H" && row.atom.isotope.is_none())
        .unwrap();
    assert_eq!(hydrogen.introduced_mol, q("19/10"));
    let oxygen = second
        .audit()
        .elements
        .iter()
        .find(|row| row.atom.element.symbol() == "O" && row.atom.isotope.is_none())
        .unwrap();
    assert_eq!(oxygen.introduced_mol, q("1/2"));
    assert!(second.amount_mol("labelled", &Location::Bulk).unwrap() > 0.0);
    assert_eq!(second.binding().checkpoint(), original.checkpoint());
    assert_eq!(second.introduced().len(), 3);
    let labelled_receipts: Vec<_> = second
        .introduced()
        .iter()
        .filter(|row| row.species == "labelled")
        .collect();
    assert_eq!(labelled_receipts[0].amount_mol, q("1/8"));
    assert_eq!(labelled_receipts[0].source, "first sourced mixture");
    assert_eq!(labelled_receipts[0].event_index, 0);
    assert_eq!(labelled_receipts[1].amount_mol, q("1/10"));
    assert_eq!(labelled_receipts[1].source, "second sourced mixture");
    assert_eq!(labelled_receipts[1].event_index, 1);
}

#[test]
fn exchange_keeps_detached_original_liquid_and_later_retired_liquid_separate() {
    let exact = water_state(q("1/4"), q("2"));
    let mut selected = mobile(&exact, "water", q("10"));
    selected.top = MolarBoundary::Sealed {
        source: "old medium is detached".into(),
    };
    let bound = bind(
        &exact,
        vec![selected],
        vec![retained("water", Location::Medium)],
    );
    let wet = bound
        .history(&control())
        .unwrap()
        .change_boundary(
            Face::Top,
            BTreeMap::from([("water".into(), partition(q("1/2")))]),
            "new contacting bath",
        )
        .unwrap();
    let exchanged = wet
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            BTreeMap::from([("water".into(), q("1/4"))]),
            "new quarter-mole refill",
        )
        .unwrap();
    close(exchanged.transport().species()[0].top_amount_mol(), 0.5);
    close(
        exchanged.amount_mol("water", &Location::Medium).unwrap(),
        2.5,
    );
    close(
        exchanged.amount_mol("water", &Location::Wipe).unwrap(),
        0.25,
    );
    let dry = exchanged
        .change_boundary(
            Face::Top,
            BTreeMap::from([(
                "water".into(),
                MolarBoundary::Evaporating {
                    initial_mol: Rational::ZERO,
                    transfer_m_s: coefficient(Rational::ONE),
                    ambient_concentration_mol_m3: Rational::ZERO,
                    source: "dry ambient with its separate vapour collector".into(),
                },
            )]),
            "drain exchanged bath and dry",
        )
        .unwrap();
    close(dry.amount_mol("water", &Location::Medium).unwrap(), 2.5);
    close(dry.amount_mol("water", &Location::Vapour).unwrap(), 0.0);
    assert_eq!(dry.retired().len(), 1);
    assert_eq!(dry.retired()[0].location, Location::Medium);
    assert_eq!(dry.retired()[0].event_index, 2);
    assert_eq!(dry.introduced()[1].location, Location::Medium);
    assert_eq!(dry.introduced()[1].event_index, 1);
    assert_eq!(dry.introduced()[1].source, "new quarter-mole refill");
    assert_eq!(dry.audit().species[0].initial_mol, q("9/4"));
    assert_eq!(dry.audit().species[0].introduced_mol, q("3/4"));
    assert_eq!(dry.audit().species[0].expected_mol, q("3"));
    close(dry.audit().species[0].final_mol, 3.0);
    assert_eq!(dry.binding().checkpoint(), &exact);

    let mut counterface = partition(q("1/4"));
    if let MolarBoundary::Partition { reservoir, .. } = &mut counterface {
        *reservoir = FilmReservoir::Counterface;
    }
    let substrate_contact = dry
        .change_boundary(
            Face::Substrate,
            BTreeMap::from([("water".into(), counterface)]),
            "distinct substrate counterface",
        )
        .unwrap()
        .exchange_receiver(
            Face::Substrate,
            q("1/2"),
            BTreeMap::from([("water".into(), q("1/8"))]),
            "substrate counterface refill",
        )
        .unwrap();
    let receipt = substrate_contact.introduced().last().unwrap();
    assert_eq!(receipt.face, Face::Substrate);
    assert_eq!(receipt.location, Location::Counterface);
    assert_eq!(receipt.event_index, 4);
    assert_eq!(receipt.source, "substrate counterface refill");
    close(
        substrate_contact
            .amount_mol("water", &Location::Counterface)
            .unwrap(),
        0.25,
    );
    close(
        substrate_contact
            .amount_mol("water", &Location::Medium)
            .unwrap(),
        2.5,
    );
    assert_eq!(substrate_contact.audit().species[0].expected_mol, q("27/8"));
}

#[test]
fn zero_incoming_exchange_matches_clean_replacement_and_full_exchange_books_only_new_material() {
    let before = binding().history(&control()).unwrap();
    let clean = before
        .replace_receiver(Face::Top, q("1/2"), "clean replacement")
        .unwrap();
    let exchanged = before
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming("0", "0", "0"),
            "explicit zero-charge refill",
        )
        .unwrap();
    assert_eq!(clean.transport().species(), exchanged.transport().species());
    assert_eq!(clean.audit(), exchanged.audit());
    assert!(exchanged.introduced().is_empty());
    let noop = before
        .exchange_receiver(
            Face::Top,
            Rational::ZERO,
            incoming("0", "0", "0"),
            "record a zero exchange",
        )
        .unwrap();
    assert_eq!(noop.transport().species(), before.transport().species());
    assert_eq!(noop.transport().events().len(), 1);
    assert!(noop.introduced().is_empty());
    let full = before
        .exchange_receiver(
            Face::Top,
            Rational::ONE,
            incoming("1/4", "0", "0"),
            "full finite bath exchange",
        )
        .unwrap();
    close(full.amount_mol("water", &Location::Medium).unwrap(), 0.25);
    close(full.amount_mol("water", &Location::Wipe).unwrap(), 0.5);
    close(full.amount_mol("acid", &Location::Medium).unwrap(), 0.0);
    close(full.amount_mol("acid", &Location::Wipe).unwrap(), 0.1);
    assert_eq!(full.introduced().len(), 1);
    assert!(full.retired().is_empty());
}

#[test]
fn invalid_composition_and_sources_refuse_without_borrowing_retained_or_charged_species() {
    let before = binding().history(&control()).unwrap();
    let saved = before.clone();
    let mut extra_retained_ion = incoming("0", "0", "0");
    extra_retained_ion.insert("ion".into(), q("1/10"));
    for (fraction, charge, source) in [
        (q("1/2"), BTreeMap::new(), "missing complete composition"),
        (
            q("1/2"),
            extra_retained_ion,
            "retained charge cannot join neutral transport",
        ),
        (
            q("1/2"),
            incoming("-1/10", "0", "0"),
            "negative incoming water",
        ),
        (
            Rational::ZERO,
            incoming("1/10", "0", "0"),
            "no displaced volume",
        ),
        (q("2"), incoming("0", "0", "0"), "invalid removed fraction"),
        (q("1/2"), incoming("0", "0", "0"), "invalid\tsource"),
    ] {
        assert!(
            before
                .exchange_receiver(Face::Top, fraction, charge, source)
                .is_err()
        );
        assert_eq!(before, saved);
    }
    assert!(
        before
            .exchange_receiver(
                Face::Substrate,
                q("1/2"),
                incoming("1/10", "0", "0"),
                "sealed face has no carrier",
            )
            .is_err()
    );
    assert_eq!(before, saved);
}

#[test]
fn combined_receiver_concentration_checks_partition_support_before_publishing_the_exchange() {
    let exact = water_state(Rational::ZERO, q("3/8"));
    let mut selected = mobile(&exact, "water", Rational::ONE);
    if let MolarBoundary::Partition { partition, .. } = &mut selected.top {
        *partition = coefficient(q("1/2"));
    }
    let history = bind(&exact, vec![selected], vec![])
        .history(&control())
        .unwrap();
    let before = history.clone();
    // Remaining 9/32 and incoming 1/4 each fit V*K*c_max = 1/2;
    // their combined receiver amount 17/32 does not.
    assert!(
        history
            .exchange_receiver(
                Face::Top,
                q("1/4"),
                BTreeMap::from([("water".into(), q("1/4"))]),
                "combined concentration outside support",
            )
            .is_err()
    );
    assert_eq!(history, before);
    // The incoming subvolume itself may be concentrated: only the resulting
    // mixed bath, 77/160 mol, is presented to the film's declared D model.
    let accepted = history
        .exchange_receiver(
            Face::Top,
            q("1/4"),
            BTreeMap::from([("water".into(), q("1/5"))]),
            "mixed bath remains inside support",
        )
        .unwrap();
    close(
        accepted.transport().species()[0].top_amount_mol(),
        77.0 / 160.0,
    );
    assert_eq!(accepted.introduced()[0].amount_mol, q("1/5"));
    assert_eq!(accepted.audit().species[0].expected_mol, q("23/40"));
}

#[test]
fn exchange_does_not_refresh_solver_work_and_still_consumes_the_event_budget() {
    let exact = water_state(Rational::ONE, Rational::ZERO);
    let bound = bind(&exact, vec![mobile(&exact, "water", q("10"))], vec![]);
    let one_step = MolarTimeControl::new(1e-4, 1e-4, 1e-12, 1e-4, 1e-10, 1e-12, 1).unwrap();
    let spent = bound
        .history(&one_step)
        .unwrap()
        .advance(q("1/10000"))
        .unwrap();
    assert_eq!(spent.transport().attempted_steps(), 1);
    let exchanged = spent
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            BTreeMap::from([("water".into(), q("1/10"))]),
            "new source cannot buy fresh solver work",
        )
        .unwrap();
    assert_eq!(exchanged.transport().attempted_steps(), 1);
    assert_eq!(exchanged.control(), &one_step);
    assert!(
        exchanged
            .advance(q("1/10000"))
            .unwrap_err()
            .reason
            .contains("budget")
    );

    let mut bounded = bound.history(&control()).unwrap();
    for _ in 0..128 {
        bounded = bounded
            .exchange_receiver(
                Face::Top,
                Rational::ZERO,
                BTreeMap::from([("water".into(), Rational::ZERO)]),
                "bounded zero-charge inspection",
            )
            .unwrap();
    }
    assert_eq!(bounded.transport().events().len(), 128);
    assert_eq!(bounded.transport().attempted_steps(), 0);
    let before = bounded.clone();
    assert!(
        bounded
            .exchange_receiver(
                Face::Top,
                Rational::ZERO,
                BTreeMap::from([("water".into(), Rational::ZERO)]),
                "one event too many",
            )
            .is_err()
    );
    assert_eq!(bounded, before);
}

#[test]
fn exact_total_overflow_refuses_even_when_the_new_live_receiver_is_small_and_numerically_finite() {
    let maximum = Rational::integer(i128::MAX);
    let exact = MigrantState::new(
        MobileSpeciesInventory::new(
            vec![molecular("probe", "He")],
            vec![entry("probe", Location::Medium, maximum)],
        )
        .unwrap(),
        None,
    )
    .unwrap();
    let history = bind(&exact, vec![mobile(&exact, "probe", maximum)], vec![])
        .history(&control())
        .unwrap();
    let before = history.clone();
    let refusal = history
        .exchange_receiver(
            Face::Top,
            Rational::ONE,
            BTreeMap::from([("probe".into(), Rational::ONE)]),
            "incoming exact total exceeds the bounded representation",
        )
        .unwrap_err();
    assert_eq!(refusal.code, RefusalCode::Overflow);
    assert_eq!(history, before);
    assert!(history.introduced().is_empty());
}

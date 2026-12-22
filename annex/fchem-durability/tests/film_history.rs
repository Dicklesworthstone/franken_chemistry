//! The exact reaction checkpoint survives continuing numerical exposure histories.

use fchem_durability::cli::migrant_ledger as ledger_command;

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_durability::{
    CheckpointTransport, DamageEvent, DamageKind, DeclaredLaw, Direction, InventoryAmount,
    Location, MigrantState, MigrantTransition, PersistentChange, Rational, RetainedLocation,
    ReverseLaw, TransitionLaws,
};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmProblem, MolarProfile, MolarSpeciesInput,
    MolarTimeControl, MolarTransportPhase, RetainedBoundaryConditions,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::{Face, FixedDomain};

const HYDROLYSIS: &str = include_str!("../examples/inputs/hydrolysis.ledger");

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn input(value: &str) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(q(value)),
        "explicit synthetic history control",
    )
    .unwrap()
}

fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(input(value), q(value), "declared point".into()).unwrap()
}

fn mol(state: &MigrantState, species: &str, at: &Location) -> Rational {
    match state.inventory().amount(species, at).unwrap() {
        InventoryAmount::Moles(amount) => amount,
        InventoryAmount::MassKg(_) => panic!("molar test requested a kg inventory"),
    }
}

fn hydrolysis_checkpoint() -> MigrantState {
    let document = HYDROLYSIS.replacen(
        "reaction | hydrolyse",
        concat!(
            "mass | filler | nonreacting retained host | synthetic source\n",
            "amount | filler | bulk | kg | 1/10\n",
            "bound | intact | CHNO2 | film | synthetic retained network census\n",
            "amount | intact | network:film | mol | 3/1000\n",
            "reaction | hydrolyse"
        ),
        1,
    );
    let result = ledger_command::execute_document(&document);
    assert_eq!(result.exit_code, 0, "{}", result.output);
    result
        .checkpoint()
        .unwrap()
        .apply(
            &MigrantTransition::PersistentDamage(DamageEvent {
                id: "retained-damage".into(),
                change: PersistentChange {
                    kind: DamageKind::ExtractionVoids,
                    description: "declared persistent change; no response magnitude inferred"
                        .into(),
                    source: "synthetic structural-history control".into(),
                },
                laws: TransitionLaws {
                    forward: DeclaredLaw {
                        source: "synthetic damage declaration".into(),
                        semantics: "retain the record without changing matter".into(),
                    },
                    reverse: ReverseLaw::Irreversible {
                        reason: "no structural recovery declared".into(),
                    },
                },
            }),
            Direction::Forward,
        )
        .unwrap()
}

fn partition(role: FilmReservoir, initial: Rational) -> MolarBoundary {
    MolarBoundary::Partition {
        reservoir: role,
        volume_m3: q("1"),
        initial_mol: initial,
        partition: coefficient("1"),
        transfer_m_s: coefficient("10"),
        source: "one finite well-mixed synthetic receiver".into(),
    }
}

fn mobile(state: &MigrantState, id: &str) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: id.into(),
        profile: MolarProfile::Uniform {
            total_mol: mol(state, id, &Location::Bulk),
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
            input("1"),
            RationalInterval::point(q("300")),
            RationalInterval::new(q("0"), q("10")).unwrap(),
            "fixed".into(),
            "constant mutual D covers the whole synthetic trajectory".into(),
        )
        .unwrap(),
        diffusivity_m2_s: q("1"),
        gamma: input("1"),
        substrate: MolarBoundary::Sealed {
            source: "sealed backing".into(),
        },
        top: partition(
            FilmReservoir::ExternalMedium,
            mol(state, id, &Location::Medium),
        ),
        source: "uniform spatial realization of the exact checkpoint bulk".into(),
    }
}

fn problem(species: Vec<MolarSpeciesInput>) -> MolarFilmProblem {
    MolarFilmProblem::new(
        FilmGeometry::new(
            q("1"),
            q("1"),
            4,
            q("300"),
            "fixed".into(),
            FixedDomain::new(
                q("1"),
                RationalInterval::point(q("1")),
                q("0"),
                "fixed geometry through all phases".into(),
            )
            .unwrap(),
            "synthetic unit film".into(),
        )
        .unwrap(),
        species,
        "passive continuation of an exact checkpoint".into(),
        "no further reactions or binding during this history".into(),
        "independent neutral molecular diffusion".into(),
    )
    .unwrap()
}

fn hydrolysis_binding() -> CheckpointTransport {
    let state = hydrolysis_checkpoint();
    CheckpointTransport::new(
        &state,
        problem(
            ["ester", "water", "acid", "alcohol"]
                .map(|id| mobile(&state, id))
                .to_vec(),
        ),
        vec![
            RetainedLocation {
                species: "filler".into(),
                location: Location::Bulk,
                reason: "opaque host remains outside the molecular model".into(),
            },
            RetainedLocation {
                species: "intact".into(),
                location: Location::Network("film".into()),
                reason: "bound groups do not independently diffuse".into(),
            },
            RetainedLocation {
                species: "acid".into(),
                location: Location::Wipe,
                reason: "earlier used wipe remains outside the current receiver".into(),
            },
        ],
    )
    .unwrap()
}

fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.005, 0.25, 1e-12, 1e-7, 1e-14, 1e-12, 100_000).unwrap()
}

fn water_binding() -> CheckpointTransport {
    let result = ledger_command::execute_document(concat!(
        "schema | fchem.migrant-ledger.v1\nrun | one-water-store\n",
        "molecule | water | H2O | synthetic water inventory\n",
        "amount | water | bulk | mol | 1\nwater | water\n"
    ));
    assert_eq!(result.exit_code, 0, "{}", result.output);
    let state = result.checkpoint().unwrap();
    CheckpointTransport::new(state, problem(vec![mobile(state, "water")]), vec![]).unwrap()
}

fn evaporation() -> MolarBoundary {
    MolarBoundary::Evaporating {
        initial_mol: Rational::ZERO,
        transfer_m_s: coefficient("1"),
        ambient_concentration_mol_m3: Rational::ZERO,
        source: "illustrative effective evaporation into a zero-ambient sink".into(),
    }
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a:e} != {b:e}");
}

#[test]
fn hydrolysis_then_rinse_and_drying_preserves_water_residue_and_removed_material() {
    let binding = hydrolysis_binding();
    let exact = binding.checkpoint().clone();
    let wet = binding
        .history(&control())
        .unwrap()
        .advance(q("5"))
        .unwrap();
    let wet_water = wet.amount_mol("water", &Location::Medium).unwrap();
    assert!(wet_water > 0.0);
    let wet_profiles: Vec<_> = wet
        .transport()
        .species()
        .iter()
        .map(|species| species.cell_amounts_mol().to_vec())
        .collect();
    let rinsed = wet
        .replace_receiver(
            Face::Top,
            q("1/2"),
            "half of the well-mixed carrier replaced",
        )
        .unwrap();
    close(
        rinsed.amount_mol("water", &Location::Medium).unwrap(),
        wet_water / 2.0,
        1e-18,
    );
    close(
        rinsed.amount_mol("water", &Location::Wipe).unwrap(),
        wet_water / 2.0,
        1e-18,
    );
    for (species, before) in rinsed.transport().species().iter().zip(wet_profiles) {
        assert_eq!(species.cell_amounts_mol(), before);
    }
    let boundaries = ["ester", "water", "acid", "alcohol"]
        .map(|id| (id.into(), evaporation()))
        .into_iter()
        .collect();
    let drying = rinsed
        .change_boundary(
            Face::Top,
            boundaries,
            "drain liquid and expose the same film to drying",
        )
        .unwrap();
    let final_state = drying.advance(q("20")).unwrap();
    assert!(final_state.amount_mol("water", &Location::Vapour).unwrap() > 0.0);
    assert!(
        final_state.amount_mol("water", &Location::Bulk).unwrap()
            < rinsed.amount_mol("water", &Location::Bulk).unwrap()
    );
    // The drained receiver retains its old role after vapour becomes active.
    close(
        final_state.amount_mol("water", &Location::Medium).unwrap(),
        wet_water / 2.0,
        1e-18,
    );
    assert!(final_state.amount_mol("acid", &Location::Wipe).unwrap() >= 0.00005);
    for location in [
        Location::Bulk,
        Location::Medium,
        Location::Wipe,
        Location::Vapour,
    ] {
        assert_eq!(
            final_state.water_amount_mol(&location).unwrap(),
            final_state.amount_mol("water", &location).unwrap()
        );
    }
    assert_eq!(final_state.binding().checkpoint(), &exact);
    assert_eq!(exact.ledger().len(), 3);
    assert_eq!(exact.residue().len(), 1);
    assert_eq!(
        final_state.audit().unchanged_nonreacting_mass_kg["filler"],
        q("1/10")
    );
    assert_eq!(final_state.audit().unchanged_charge_moles, Rational::ZERO);
    assert_eq!(final_state.transport().elapsed_s(), q("25"));
    assert!(
        final_state
            .audit()
            .species
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(
        final_state
            .audit()
            .elements
            .iter()
            .all(|row| row.relative_error <= 1e-12)
    );
    assert!(
        final_state
            .audit()
            .species
            .iter()
            .all(|row| row.introduced_mol.is_zero())
    );
    assert_eq!(final_state.retired().len(), 4);
    assert!(!final_state.admitted());
}

#[test]
fn isotope_labelled_new_charge_is_counted_without_upgrading_or_rewriting_the_checkpoint() {
    let command = ledger_command::execute_document(concat!(
        "schema | fchem.migrant-ledger.v1\nrun | labelled-history\n",
        "molecule | labelled | [13]CH4 | supplied isotope identity\n",
        "molecule | ion | Na+ | retained charge\n",
        "amount | labelled | bulk | mol | 1\n",
        "amount | ion | bulk | mol | 1/10\n"
    ));
    assert_eq!(command.exit_code, 0, "{}", command.output);
    let exact = command.checkpoint().unwrap();
    let binding = CheckpointTransport::new(
        exact,
        problem(vec![mobile(exact, "labelled")]),
        vec![RetainedLocation {
            species: "ion".into(),
            location: Location::Bulk,
            reason: "charged species stays outside this neutral transport model".into(),
        }],
    )
    .unwrap();
    let wet = binding
        .history(&control())
        .unwrap()
        .advance(q("1"))
        .unwrap();
    let prior_medium = wet.amount_mol("labelled", &Location::Medium).unwrap();
    let changed = wet
        .change_boundary(
            Face::Top,
            BTreeMap::from([(
                "labelled".into(),
                partition(FilmReservoir::ExternalMedium, q("1/4")),
            )]),
            "fresh independently supplied labelled methane receiver charge",
        )
        .unwrap();
    close(
        changed.amount_mol("labelled", &Location::Medium).unwrap(),
        prior_medium + 0.25,
        1e-14,
    );
    let final_state = changed.advance(q("2")).unwrap();
    let species = final_state
        .audit()
        .species
        .iter()
        .find(|row| row.species == "labelled")
        .unwrap();
    assert_eq!(species.initial_mol, q("1"));
    assert_eq!(species.introduced_mol, q("1/4"));
    assert_eq!(species.expected_mol, q("5/4"));
    close(species.final_mol, 1.25, 1e-12);
    let labelled_carbon = final_state
        .audit()
        .elements
        .iter()
        .find(|row| row.atom.isotope == Some(13))
        .unwrap();
    assert_eq!(labelled_carbon.initial_mol, q("1"));
    assert_eq!(labelled_carbon.introduced_mol, q("1/4"));
    assert_eq!(labelled_carbon.expected_mol, q("5/4"));
    assert!(labelled_carbon.relative_error <= 1e-12);
    assert_eq!(final_state.audit().unchanged_charge_moles, q("1/10"));
    assert_eq!(final_state.binding().checkpoint(), exact);
    assert_eq!(final_state.introduced().len(), 1);
    assert_eq!(final_state.introduced()[0].amount_mol, q("1/4"));
    assert!(!final_state.admitted());
}

#[test]
fn new_receivers_never_borrow_retained_material_or_reclassify_old_compartments() {
    let command = ledger_command::execute_document(concat!(
        "schema | fchem.migrant-ledger.v1\nrun | retained-and-new-receivers\n",
        "molecule | water | H2O | one water identity\nwater | water\n",
        "amount | water | bulk | mol | 1\n",
        "amount | water | medium | mol | 2\n"
    ));
    assert_eq!(command.exit_code, 0, "{}", command.output);
    let exact = command.checkpoint().unwrap();
    let mut selected = mobile(exact, "water");
    selected.top = MolarBoundary::Sealed {
        source: "film starts isolated from the separately retained old liquid".into(),
    };
    let binding = CheckpointTransport::new(
        exact,
        problem(vec![selected]),
        vec![RetainedLocation {
            species: "water".into(),
            location: Location::Medium,
            reason: "the old liquid is detached, outside this active scenario".into(),
        }],
    )
    .unwrap();
    let first = binding
        .history(&control())
        .unwrap()
        .change_boundary(
            Face::Top,
            BTreeMap::from([(
                "water".into(),
                partition(FilmReservoir::ExternalMedium, q("1/4")),
            )]),
            "introduce a distinct quarter-mole receiver",
        )
        .unwrap();
    assert_eq!(first.transport().species()[0].top_amount_mol(), 0.25);
    assert_eq!(first.amount_mol("water", &Location::Medium).unwrap(), 2.25);
    assert!(first.retired().is_empty());
    let wet = first.advance(q("1")).unwrap();
    let old_live_medium = wet.transport().species()[0].top_amount_mol();
    let dry = wet
        .change_boundary(
            Face::Top,
            BTreeMap::from([("water".into(), evaporation())]),
            "retire the first finite receiver and expose the same film to dry ambient",
        )
        .unwrap()
        .advance(q("1"))
        .unwrap();
    let old_vapour = dry.transport().species()[0].top_amount_mol();
    assert!(old_vapour > 0.0);
    let second = dry
        .change_boundary(
            Face::Top,
            BTreeMap::from([(
                "water".into(),
                partition(FilmReservoir::ExternalMedium, q("1/2")),
            )]),
            "introduce a distinct half-mole receiver after collecting vapour",
        )
        .unwrap();
    assert_eq!(second.transport().species()[0].top_amount_mol(), 0.5);
    close(
        second.amount_mol("water", &Location::Medium).unwrap(),
        2.0 + old_live_medium + 0.5,
        1e-14,
    );
    assert_eq!(
        second.amount_mol("water", &Location::Vapour).unwrap(),
        old_vapour
    );
    assert_eq!(second.retired().len(), 2);
    assert_eq!(second.retired()[0].location, Location::Medium);
    assert_eq!(second.retired()[0].event_index, 2);
    assert_eq!(second.retired()[1].location, Location::Vapour);
    assert_eq!(second.retired()[1].event_index, 4);
    assert_eq!(second.audit().species[0].initial_mol, q("3"));
    assert_eq!(second.audit().species[0].introduced_mol, q("3/4"));
    assert_eq!(second.audit().species[0].expected_mol, q("15/4"));
    assert!(second.audit().species[0].relative_error <= 1e-12);
    assert_eq!(second.binding().checkpoint(), exact);
}

#[test]
fn changed_face_cannot_duplicate_the_other_physical_reservoir() {
    let history = hydrolysis_binding().history(&control()).unwrap();
    let before = history.clone();
    let duplicate_medium = ["ester", "water", "acid", "alcohol"]
        .map(|id| {
            (
                id.into(),
                partition(FilmReservoir::ExternalMedium, Rational::ZERO),
            )
        })
        .into_iter()
        .collect();
    let error = history
        .change_boundary(
            Face::Substrate,
            duplicate_medium,
            "invalid second copy of the same medium",
        )
        .unwrap_err();
    assert!(error.reason.contains("face") || error.reason.contains("receiver"));
    assert_eq!(history, before);
}

#[test]
fn incomplete_conflicting_and_out_of_domain_boundary_changes_are_transactional() {
    let history = hydrolysis_binding()
        .history(&control())
        .unwrap()
        .advance(q("1"))
        .unwrap();
    let before = history.clone();
    let incomplete = BTreeMap::from([("water".into(), evaporation())]);
    assert!(
        history
            .change_boundary(Face::Top, incomplete, "incomplete receiver declaration")
            .is_err()
    );
    let mut inconsistent: BTreeMap<_, _> = ["ester", "water", "acid", "alcohol"]
        .map(|id| {
            (
                id.into(),
                partition(FilmReservoir::ExternalMedium, Rational::ZERO),
            )
        })
        .into_iter()
        .collect();
    if let MolarBoundary::Partition { volume_m3, .. } = inconsistent.get_mut("acid").unwrap() {
        *volume_m3 = q("2");
    }
    assert!(
        history
            .change_boundary(
                Face::Top,
                inconsistent,
                "conflicting physical receiver volumes"
            )
            .is_err()
    );
    let concentrated = ["ester", "water", "acid", "alcohol"]
        .map(|id| (id.into(), partition(FilmReservoir::ExternalMedium, q("11"))))
        .into_iter()
        .collect();
    assert!(
        history
            .change_boundary(
                Face::Top,
                concentrated,
                "outside declared concentration support"
            )
            .is_err()
    );
    assert!(
        history
            .replace_receiver(Face::Top, q("2"), "invalid replacement fraction")
            .is_err()
    );
    assert!(
        history
            .replace_receiver(Face::Substrate, q("1"), "sealed backing has no receiver")
            .is_err()
    );
    assert_eq!(history, before);
}

#[test]
fn existing_evolution_continues_without_resetting_the_profile_or_work_count() {
    let binding = hydrolysis_binding();
    let evolution = binding.evolve(q("2"), &control()).unwrap();
    let history = evolution.history().unwrap();
    assert_eq!(history.binding(), &binding);
    assert_eq!(history.transport().elapsed_s(), q("2"));
    assert!(history.transport().attempted_steps() > 0);
    for location in [Location::Bulk, Location::Medium, Location::Wipe] {
        for id in ["ester", "water", "acid", "alcohol"] {
            assert_eq!(
                history.amount_mol(id, &location).unwrap(),
                evolution.amount_mol(id, &location).unwrap()
            );
        }
    }
    let continued = history.advance(q("2")).unwrap();
    let direct = binding.evolve(q("4"), &control()).unwrap();
    assert!(continued.transport().attempted_steps() > history.transport().attempted_steps());
    for id in ["ester", "water", "acid", "alcohol"] {
        close(
            continued.amount_mol(id, &Location::Bulk).unwrap(),
            direct.amount_mol(id, &Location::Bulk).unwrap(),
            2e-9,
        );
    }
    assert_eq!(continued.binding().checkpoint(), binding.checkpoint());
}

#[test]
fn continuing_a_history_cannot_refresh_its_declared_attempt_budget() {
    let binding = water_binding();
    let one_attempt = MolarTimeControl::new(1e-4, 1e-4, 1e-12, 1e-4, 1e-10, 1e-12, 1).unwrap();
    let history = binding.history(&one_attempt).unwrap();
    let first = history.advance(q("1/10000")).unwrap();
    assert_eq!(first.transport().attempted_steps(), 1);
    assert_eq!(first.control(), &one_attempt);
    let before = first.clone();
    let refusal = first.advance(q("1/10000")).unwrap_err();
    assert!(refusal.reason.contains("budget") || refusal.reason.contains("attempt"));
    assert_eq!(first, before);
    // An inspection event needs no solver attempts and preserves all live amounts.
    let inspected = first.advance(Rational::ZERO).unwrap();
    assert_eq!(inspected.transport().attempted_steps(), 1);
    assert_eq!(
        inspected.amount_mol("water", &Location::Bulk),
        first.amount_mol("water", &Location::Bulk)
    );
}

#[test]
fn zero_duration_actions_still_consume_the_bounded_event_budget() {
    let mut history = water_binding().history(&control()).unwrap();
    for _ in 0..128 {
        history = history.advance(Rational::ZERO).unwrap();
    }
    assert_eq!(history.transport().events().len(), 128);
    assert_eq!(history.transport().attempted_steps(), 0);
    let before = history.clone();
    assert!(history.advance(Rational::ZERO).is_err());
    assert_eq!(history, before);
}

fn retained_conditions(
    history: &fchem_durability::CheckpointTransportHistory,
) -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    history
        .transport()
        .active_problem()
        .species()
        .iter()
        .map(|species| {
            (
                species.id.clone(),
                [
                    RetainedBoundaryConditions::Sealed {
                        source: "same physical backing".into(),
                    },
                    RetainedBoundaryConditions::Partition {
                        partition: coefficient("1"),
                        transfer_m_s: coefficient("10"),
                        source: "same finite receiver during imposed temperature change".into(),
                    },
                ],
            )
        })
        .collect()
}

fn replacement_transport(
    history: &fchem_durability::CheckpointTransportHistory,
    d: &str,
) -> BTreeMap<String, MolarTransportPhase> {
    history
        .transport()
        .active_problem()
        .species()
        .iter()
        .map(|species| {
            let diffusion = MolarDiffusion::new(
                species.diffusion.spec().clone(),
                input(d),
                RationalInterval::new(q("320"), q("340")).unwrap(),
                RationalInterval::new(q("0"), q("10")).unwrap(),
                "fixed".into(),
                "independently supplied hot-phase constant mutual diffusion".into(),
            )
            .unwrap();
            (
                species.id.clone(),
                MolarTransportPhase::new(
                    diffusion,
                    q(d),
                    input("1"),
                    "selected sourced hot-phase coefficient".into(),
                )
                .unwrap(),
            )
        })
        .collect()
}

#[test]
fn molecular_phase_changes_preserve_reaction_water_damage_and_full_material_ledger() {
    let binding = hydrolysis_binding();
    let wet = binding
        .history(&control())
        .unwrap()
        .advance(q("1"))
        .unwrap();
    let incoming = wet
        .transport()
        .active_problem()
        .species()
        .iter()
        .map(|species| {
            (
                species.id.clone(),
                if species.id == "water" {
                    q("1/10000")
                } else {
                    Rational::ZERO
                },
            )
        })
        .collect();
    let refilled = wet
        .exchange_receiver(
            Face::Top,
            q("1/2"),
            incoming,
            "explicit tracked-water refill",
        )
        .unwrap();
    let hot = refilled
        .change_transport(
            q("330"),
            replacement_transport(&refilled, "2"),
            retained_conditions(&refilled),
            "imposed hot phase",
            "identical physical mesh, volume and state",
        )
        .unwrap();
    assert_eq!(hot.binding(), &binding);
    assert_eq!(hot.transport().problem(), binding.problem());
    assert_eq!(hot.transport().species(), refilled.transport().species());
    assert_eq!(
        hot.transport().elapsed_s(),
        refilled.transport().elapsed_s()
    );
    assert_eq!(
        hot.transport().attempted_steps(),
        refilled.transport().attempted_steps()
    );
    assert_eq!(hot.retired(), refilled.retired());
    assert_eq!(hot.introduced(), refilled.introduced());
    assert_eq!(hot.audit(), refilled.audit());
    assert_eq!(
        hot.binding().checkpoint().residue(),
        binding.checkpoint().residue()
    );
    assert!(!hot.admitted());
    for at in [Location::Bulk, Location::Medium, Location::Wipe] {
        assert_eq!(hot.water_amount_mol(&at), refilled.water_amount_mol(&at));
        assert_eq!(hot.water_amount_mol(&at), hot.amount_mol("water", &at));
    }
    let continued = hot.advance(q("1")).unwrap();
    assert_ne!(continued.transport().species(), hot.transport().species());
    assert_eq!(continued.binding().checkpoint(), binding.checkpoint());
    for row in &continued.audit().species {
        assert!(row.relative_error <= 1e-12);
    }
    for row in &continued.audit().elements {
        assert!(row.relative_error <= 1e-12);
    }
    assert_eq!(
        continued.audit().unchanged_nonreacting_mass_kg,
        hot.audit().unchanged_nonreacting_mass_kg
    );
    assert_eq!(
        continued.audit().unchanged_charge_moles,
        hot.audit().unchanged_charge_moles
    );
}

#[test]
fn conditions_use_active_transport_cards_and_refused_changes_are_atomic() {
    let original = hydrolysis_binding().history(&control()).unwrap();
    let snapshot = original.clone();
    assert!(
        original
            .change_conditions(
                q("330"),
                retained_conditions(&original),
                "unsupported temperature",
                "fixed geometry"
            )
            .is_err()
    );
    assert_eq!(original, snapshot);
    let hot = original
        .change_transport(
            q("330"),
            replacement_transport(&original, "2"),
            retained_conditions(&original),
            "new sourced phase",
            "fixed geometry",
        )
        .unwrap();
    let cooler = hot
        .change_conditions(
            q("325"),
            retained_conditions(&hot),
            "inside active card",
            "fixed geometry",
        )
        .unwrap();
    assert_eq!(
        cooler
            .transport()
            .active_problem()
            .geometry()
            .temperature_k(),
        q("325")
    );
    assert_eq!(cooler.transport().species(), original.transport().species());
    assert_eq!(cooler.binding(), original.binding());
    let snapshot = cooler.clone();
    assert!(
        cooler
            .change_conditions(
                q("300"),
                retained_conditions(&cooler),
                "stale original card",
                "fixed geometry"
            )
            .is_err()
    );
    let mut missing = retained_conditions(&cooler);
    missing.remove("water");
    assert!(
        cooler
            .change_conditions(
                q("325"),
                missing,
                "missing water declaration",
                "fixed geometry"
            )
            .is_err()
    );
    assert_eq!(cooler, snapshot);
}

#[test]
fn phase_changes_never_refresh_the_checkpoint_history_attempt_budget() {
    let control = MolarTimeControl::new(1e-4, 1e-4, 1e-12, 1e-4, 1e-10, 1e-12, 1).unwrap();
    let initial = water_binding()
        .history(&control)
        .unwrap()
        .advance(q("1/10000"))
        .unwrap();
    assert_eq!(initial.transport().attempted_steps(), 1);
    let hot = initial
        .change_transport(
            q("330"),
            replacement_transport(&initial, "2"),
            retained_conditions(&initial),
            "new phase after spent budget",
            "fixed geometry",
        )
        .unwrap();
    assert_eq!(hot.control(), &control);
    assert_eq!(hot.transport().attempted_steps(), 1);
    assert!(hot.advance(q("1/10000")).is_err());
    assert_eq!(
        hot.advance(Rational::ZERO).unwrap().transport().species(),
        hot.transport().species()
    );
}

//! Stateful transport, clean receiver replacement, and original-inventory closure.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmEvent, FilmGeometry, FilmHistory, FilmProblem,
    FilmReservoir, FilmSelection, SelectedCoefficient, TimeControl, evolve,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn point(value: &str) -> RationalInterval {
    RationalInterval::new(q(value), q(value)).unwrap()
}

fn input(value: &str) -> QuantityInput {
    QuantityInput::illustrative(point(value), "synthetic history control").unwrap()
}

fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        input(value),
        q(value),
        "explicit control realization".into(),
    )
    .unwrap()
}

fn diffusion() -> ConstantDiffusion {
    ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .map(|axis| AxisId::new(axis).unwrap())
                .to_vec(),
        )
        .unwrap(),
        input("0.25"),
        RationalInterval::new(q("290"), q("310")).unwrap(),
        RationalInterval::new(q("0"), q("100")).unwrap(),
        "fixed-film".into(),
        "constant mutual-D support throughout the declared history".into(),
    )
    .unwrap()
}

fn geometry() -> FilmGeometry {
    FilmGeometry::new(
        q("1"),
        q("1"),
        4,
        q("300"),
        "fixed-film".into(),
        FixedDomain::new(q("1"), point("1"), q("0"), "fixed volume".into()).unwrap(),
        "unit-volume film with a constant carrier and geometry".into(),
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "impermeable face".into(),
    }
}

fn reservoir(role: FilmReservoir, mass: &str, volume: &str) -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: role,
        volume_m3: q(volume),
        initial_mass_kg: q(mass),
        partition: coefficient("1"),
        transfer_m_s: coefficient("1"),
        source: "well-mixed contact with unchanged clean carrier on replacement".into(),
    }
}

fn selection(mass: &str, substrate: FilmBoundary, top: FilmBoundary) -> FilmSelection {
    FilmSelection {
        profile: BulkProfile::Uniform(q(mass)),
        diffusivity_m2_s: q("0.25"),
        gamma: input("1"),
        substrate,
        top,
        source: "fixed physical realization for all history segments".into(),
    }
}

fn problem(rows: Vec<(&str, &str, FilmBoundary, FilmBoundary)>) -> FilmProblem {
    let mut bins = Vec::new();
    let mut selections = BTreeMap::new();
    for (id, mass, substrate, top) in rows {
        bins.push(
            MobileSpecies::new(
                id,
                MobileOrigin::Additive,
                point(mass),
                diffusion(),
                "named nonreacting history species",
                "no reaction or binding in this history",
            )
            .unwrap(),
        );
        selections.insert(id.into(), selection(mass, substrate, top));
    }
    let inventory = MobileSpeciesInventory::new(
        q("100"),
        point("0"),
        bins,
        "explicit initial history inventory",
    )
    .unwrap();
    FilmProblem::from_inventory(&inventory, geometry(), selections, vec![]).unwrap()
}

fn one_receiver(mass: &str) -> FilmProblem {
    problem(vec![(
        "a",
        "1",
        sealed(),
        reservoir(FilmReservoir::ExternalMedium, mass, "1"),
    )])
}

fn control() -> TimeControl {
    // A fixed binary timestep makes splitting the same episode into segments
    // an independent continuation check, with no adaptive-grid differences.
    TimeControl::new(
        1.0 / 128.0,
        1.0 / 128.0,
        1.0e-12,
        1.0,
        1.0,
        1.0e-12,
        100_000,
    )
    .unwrap()
}

fn assert_closed(history: &FilmHistory) {
    assert!(history.max_mass_balance_relative_error() <= 1.0e-12);
    assert!(history.max_node_balance_relative_error() <= 1.0e-12);
    assert!(!history.admitted());
    for species in history.species() {
        assert!(species.cell_masses_kg().iter().all(|mass| *mass >= 0.0));
        assert!(species.substrate_mass_kg() >= 0.0);
        assert!(species.top_mass_kg() >= 0.0);
        assert!(
            species
                .wiped_by_face_kg()
                .into_iter()
                .all(|mass| mass >= 0.0)
        );
        assert!(species.mass_balance_relative_error() <= 1.0e-12);
        let total = species.initial_accounted_mass_kg();
        if total == 0.0 {
            assert_eq!(species.accounted_mass_kg(), 0.0);
        } else {
            assert!((species.accounted_mass_kg() - total).abs() / total <= 1.0e-12);
        }
    }
}

#[test]
fn continuing_a_history_and_importing_an_evolution_keep_the_actual_state() {
    let problem = one_receiver("0");
    let fresh = FilmHistory::new(&problem).unwrap();
    let first = fresh.advance(q("0.25"), &control()).unwrap();
    let continued = first.advance(q("0.25"), &control()).unwrap();
    let whole = evolve(&problem, q("0.5"), &control()).unwrap();
    assert_eq!(fresh.elapsed_s(), q("0"));
    assert_eq!(fresh.events().len(), 0);
    assert_eq!(first.elapsed_s(), q("0.25"));
    assert_eq!(continued.elapsed_s(), q("0.5"));
    assert_eq!(continued.problem(), &problem);
    assert_eq!(continued.events().len(), 2);
    for (actual, expected) in continued.species()[0]
        .cell_masses_kg()
        .iter()
        .zip(whole.species()[0].final_cell_masses_kg())
    {
        assert!((actual - expected).abs() < 1.0e-12);
    }
    assert!(
        (continued.species()[0].top_mass_kg() - whole.species()[0].top_mass_kg()).abs() < 1.0e-12
    );
    assert!(continued.species()[0].top_mass_kg() > first.species()[0].top_mass_kg());
    let FilmEvent::Advance(second) = &continued.events()[1] else {
        panic!("missing advance receipt")
    };
    assert_eq!(second.start_time_s(), q("0.25"));
    assert_eq!(second.duration_s(), q("0.25"));
    assert_eq!(second.control(), &control());
    assert_eq!(
        second.species()[0].audit().initial_mass_kg()[1..5],
        *first.species()[0].cell_masses_kg()
    );
    let first_evolution = evolve(&problem, q("0.25"), &control()).unwrap();
    let imported = FilmHistory::from_evolution(&first_evolution).unwrap();
    assert_eq!(imported.elapsed_s(), q("0.25"));
    assert_eq!(
        imported.attempted_steps(),
        first_evolution.species()[0].audit().attempted_steps()
    );
    assert_eq!(
        imported.species()[0].cell_masses_kg(),
        first_evolution.species()[0].final_cell_masses_kg()
    );
    let imported_continuation = imported.advance(q("0.25"), &control()).unwrap();
    assert_eq!(
        imported_continuation.species()[0].cell_masses_kg(),
        continued.species()[0].cell_masses_kg()
    );
    assert_closed(&continued);
    assert_closed(&imported_continuation);
}

#[test]
fn replacing_a_receiver_changes_only_that_reservoir_and_books_a_sourced_receipt() {
    let original = FilmHistory::new(&one_receiver("2")).unwrap();
    let changed = original
        .replace_receiver(
            Face::Top,
            q("0.25"),
            "replace a quarter with identical clean carrier".into(),
        )
        .unwrap();
    assert_eq!(changed.elapsed_s(), original.elapsed_s());
    assert_eq!(
        changed.species()[0].cell_masses_kg(),
        original.species()[0].cell_masses_kg()
    );
    assert_eq!(
        changed.species()[0].substrate_mass_kg(),
        original.species()[0].substrate_mass_kg()
    );
    assert_eq!(changed.species()[0].top_mass_kg(), 1.5);
    assert_eq!(changed.species()[0].wiped_by_face_kg(), [0.0, 0.5]);
    assert_eq!(changed.species()[0].wiped_mass_kg(), 0.5);
    assert_eq!(changed.species()[0].face_net_transfers_kg(), [0.0, 0.0]);
    assert_eq!(original.species()[0].top_mass_kg(), 2.0);
    assert_eq!(original.species()[0].wiped_mass_kg(), 0.0);
    let FilmEvent::ReceiverReplacement(receipt) = &changed.events()[0] else {
        panic!("missing replacement receipt")
    };
    assert_eq!(receipt.time_s(), q("0"));
    assert_eq!(receipt.face(), Face::Top);
    assert_eq!(receipt.fraction(), q("0.25"));
    assert_eq!(
        receipt.source(),
        "replace a quarter with identical clean carrier"
    );
    assert_eq!(receipt.removed_by_species_kg().get("a"), Some(&0.5));
    assert_closed(&changed);
}

#[test]
fn full_replacement_has_no_instantaneous_desorption_but_later_transport_replenishes_it() {
    let initial = FilmHistory::new(&one_receiver("0")).unwrap();
    let exposed = initial.advance(q("0.5"), &control()).unwrap();
    let received = exposed.species()[0].top_mass_kg();
    assert!(received > 0.0);
    let wiped = exposed
        .replace_receiver(
            Face::Top,
            q("1"),
            "complete clean receiver replacement".into(),
        )
        .unwrap();
    assert_eq!(wiped.species()[0].top_mass_kg(), 0.0);
    assert_eq!(wiped.species()[0].wiped_mass_kg(), received);
    assert_eq!(
        wiped.species()[0].cell_masses_kg(),
        exposed.species()[0].cell_masses_kg()
    );
    assert_eq!(
        wiped.species()[0].face_net_transfers_kg(),
        exposed.species()[0].face_net_transfers_kg()
    );
    let resumed = wiped.advance(q("0.5"), &control()).unwrap();
    assert!(resumed.species()[0].top_mass_kg() > 0.0);
    assert_eq!(resumed.species()[0].wiped_mass_kg(), received);
    assert!(
        resumed.species()[0].cell_masses_kg().iter().sum::<f64>()
            < wiped.species()[0].cell_masses_kg().iter().sum::<f64>()
    );
    assert_closed(&exposed);
    assert_closed(&wiped);
    assert_closed(&resumed);
}

#[test]
fn a_removed_external_source_is_not_recreated_from_the_original_problem() {
    let inventory =
        MobileSpeciesInventory::new(q("100"), point("0"), vec![], "initially migrant-free film")
            .unwrap();
    let external = ExternalFilmBin {
        id: "incoming".into(),
        diffusion: diffusion(),
        selection: selection(
            "0",
            sealed(),
            reservoir(FilmReservoir::ExternalMedium, "1", "1"),
        ),
        intake_face: Some(Face::Top),
        bin_assumption: "source-only external species".into(),
        nonreacting_source: "nonreacting source-only exposure".into(),
    };
    let problem =
        FilmProblem::from_inventory(&inventory, geometry(), BTreeMap::new(), vec![external])
            .unwrap();
    let removed = FilmHistory::new(&problem)
        .unwrap()
        .replace_receiver(Face::Top, q("1"), "remove source before exposure".into())
        .unwrap();
    let later = removed.advance(q("1000"), &control()).unwrap();
    assert_eq!(later.species()[0].cell_masses_kg(), &[0.0; 4]);
    assert_eq!(later.species()[0].top_mass_kg(), 0.0);
    assert_eq!(later.species()[0].wiped_mass_kg(), 1.0);
    assert_eq!(later.species()[0].accounted_mass_kg(), 1.0);
    assert_eq!(later.problem(), &problem);
    assert_eq!(later.elapsed_s(), q("1000"));
    assert_eq!(later.attempted_steps(), 0);
    assert_closed(&later);
}

#[test]
fn two_face_replacements_keep_separate_wipe_ledgers_and_signed_transport() {
    let problem = problem(vec![(
        "a",
        "1",
        reservoir(FilmReservoir::Substrate, "2", "1"),
        reservoir(FilmReservoir::Counterface, "3", "1"),
    )]);
    let initial = FilmHistory::new(&problem).unwrap();
    let substrate = initial
        .replace_receiver(
            Face::Substrate,
            q("0.5"),
            "replace substrate contact".into(),
        )
        .unwrap();
    let both = substrate
        .replace_receiver(Face::Top, q("1/3"), "replace counterface contact".into())
        .unwrap();
    assert_eq!(both.species()[0].wiped_by_face_kg(), [1.0, 1.0]);
    assert_eq!(both.species()[0].substrate_mass_kg(), 1.0);
    assert_eq!(both.species()[0].top_mass_kg(), 2.0);
    assert_eq!(both.species()[0].initial_accounted_mass_kg(), 6.0);
    let continued = both.advance(q("0.25"), &control()).unwrap();
    let species = &continued.species()[0];
    let [substrate_out, top_out] = species.face_net_transfers_kg();
    assert!((species.substrate_mass_kg() - (2.0 + substrate_out - 1.0)).abs() < 1.0e-12);
    assert!((species.top_mass_kg() - (3.0 + top_out - 1.0)).abs() < 1.0e-12);
    assert!(
        (species.cell_masses_kg().iter().sum::<f64>() - (1.0 - substrate_out - top_out)).abs()
            < 1.0e-12
    );
    assert_eq!(species.wiped_by_face_kg(), [1.0, 1.0]);
    assert_closed(&continued);
}

#[test]
fn repeated_advance_and_wipe_cycles_close_against_the_original_inventory() {
    let mut history = FilmHistory::new(&one_receiver("0")).unwrap();
    let initial_total = history.species()[0].initial_accounted_mass_kg();
    let mut previous_wiped = 0.0;
    for cycle in 0..32 {
        history = history.advance(q("0.0625"), &control()).unwrap();
        assert_closed(&history);
        history = history
            .replace_receiver(
                Face::Top,
                q("0.25"),
                format!("clean receiver cycle {cycle}"),
            )
            .unwrap();
        assert_eq!(
            history.species()[0].initial_accounted_mass_kg(),
            initial_total
        );
        assert!(history.species()[0].wiped_mass_kg() >= previous_wiped);
        previous_wiped = history.species()[0].wiped_mass_kg();
        assert_closed(&history);
    }
    assert_eq!(history.events().len(), 64);
    assert_eq!(history.elapsed_s(), q("2"));
    assert!(history.species()[0].wiped_mass_kg() > 0.0);
    assert!(
        history.species()[0].accounted_mass_kg() - history.species()[0].wiped_mass_kg()
            < initial_total
    );
}

#[test]
fn sealed_species_are_skipped_when_other_species_share_a_replaceable_receiver() {
    let problem = problem(vec![
        (
            "a",
            "1",
            sealed(),
            reservoir(FilmReservoir::Surface, "2", "1"),
        ),
        ("b", "1", sealed(), sealed()),
    ]);
    let history = FilmHistory::new(&problem).unwrap();
    let replaced = history
        .replace_receiver(
            Face::Top,
            q("0.5"),
            "replace the accessible surface contact".into(),
        )
        .unwrap();
    assert_eq!(replaced.species()[0].top_mass_kg(), 1.0);
    assert_eq!(replaced.species()[0].wiped_mass_kg(), 1.0);
    assert_eq!(replaced.species()[1].top_mass_kg(), 0.0);
    assert_eq!(replaced.species()[1].wiped_mass_kg(), 0.0);
    assert_eq!(
        replaced.species()[1].cell_masses_kg(),
        history.species()[1].cell_masses_kg()
    );
    assert_closed(&replaced);
}

#[test]
fn inconsistent_or_noncontact_receivers_refuse_atomically() {
    let sink = FilmBoundary::PerfectSink {
        reservoir: FilmReservoir::ExternalMedium,
        source: "absorbing boundary".into(),
    };
    let combinations = [
        (
            reservoir(FilmReservoir::Surface, "1", "1"),
            reservoir(FilmReservoir::Counterface, "1", "1"),
        ),
        (
            reservoir(FilmReservoir::ExternalMedium, "1", "1"),
            reservoir(FilmReservoir::ExternalMedium, "1", "2"),
        ),
        (reservoir(FilmReservoir::ExternalMedium, "1", "1"), sink),
        (
            reservoir(FilmReservoir::ExternalMedium, "1", "1"),
            reservoir(FilmReservoir::Vapour, "1", "1"),
        ),
        (sealed(), sealed()),
    ];
    for (first, second) in combinations {
        let problem = problem(vec![
            ("a", "1", sealed(), first),
            ("b", "1", sealed(), second),
        ]);
        let history = FilmHistory::new(&problem).unwrap();
        let before: Vec<f64> = history.species().iter().map(|s| s.top_mass_kg()).collect();
        assert!(
            history
                .replace_receiver(
                    Face::Top,
                    q("0.5"),
                    "unsupported contact replacement".into()
                )
                .is_err()
        );
        assert_eq!(
            history
                .species()
                .iter()
                .map(|s| s.top_mass_kg())
                .collect::<Vec<_>>(),
            before
        );
        assert_eq!(history.events().len(), 0);
        assert!(history.species().iter().all(|s| s.wiped_mass_kg() == 0.0));
        assert_closed(&history);
    }
}

#[test]
fn exact_zero_one_and_near_endpoint_fractions_do_not_erase_small_amounts() {
    let initial = FilmHistory::new(&one_receiver("1")).unwrap();
    let zero = initial
        .replace_receiver(Face::Top, q("0"), "declared zero replacement".into())
        .unwrap();
    assert_eq!(zero.species()[0].top_mass_kg(), 1.0);
    assert_eq!(zero.species()[0].wiped_mass_kg(), 0.0);
    let full = initial
        .replace_receiver(Face::Top, q("1"), "complete replacement".into())
        .unwrap();
    assert_eq!(full.species()[0].top_mass_kg(), 0.0);
    assert_eq!(full.species()[0].wiped_mass_kg(), 1.0);
    let tiny = q("1/1000000000000000000000000000000");
    let near_one = Rational::ONE.checked_sub(tiny).unwrap();
    let almost_all = initial
        .replace_receiver(
            Face::Top,
            near_one,
            "retain a very small declared fraction".into(),
        )
        .unwrap();
    assert!(almost_all.species()[0].top_mass_kg() > 0.0);
    assert!((almost_all.species()[0].top_mass_kg() / 1.0e-30 - 1.0).abs() < 1.0e-14);
    let almost_none = initial
        .replace_receiver(
            Face::Top,
            tiny,
            "remove a very small declared fraction".into(),
        )
        .unwrap();
    assert!(almost_none.species()[0].wiped_mass_kg() > 0.0);
    assert!((almost_none.species()[0].wiped_mass_kg() / 1.0e-30 - 1.0).abs() < 1.0e-14);
    assert_closed(&zero);
    assert_closed(&full);
    assert_closed(&almost_all);
    assert_closed(&almost_none);
}

#[test]
fn invalid_replacements_and_an_exhausted_shared_advance_leave_the_history_unchanged() {
    let initial = FilmHistory::new(&one_receiver("1")).unwrap();
    for (fraction, source) in [
        (q("-0.1"), "invalid"),
        (q("1.1"), "invalid"),
        (q("0.5"), ""),
    ] {
        assert!(
            initial
                .replace_receiver(Face::Top, fraction, source.into())
                .is_err()
        );
    }
    assert!(initial.advance(q("-1"), &control()).is_err());
    assert_eq!(initial.events().len(), 0);
    assert_eq!(initial.species()[0].top_mass_kg(), 1.0);
    let multi = problem(vec![
        (
            "a",
            "1",
            sealed(),
            reservoir(FilmReservoir::ExternalMedium, "0", "1"),
        ),
        (
            "b",
            "1",
            sealed(),
            reservoir(FilmReservoir::ExternalMedium, "0", "1"),
        ),
    ]);
    let history = FilmHistory::new(&multi).unwrap();
    let insufficient = TimeControl::new(0.125, 0.125, 1.0e-12, 1.0, 1.0, 1.0e-12, 3).unwrap();
    assert!(history.advance(q("0.25"), &insufficient).is_err());
    assert_eq!(history.attempted_steps(), 0);
    assert_eq!(history.events().len(), 0);
    assert_eq!(history.elapsed_s(), q("0"));
    assert!(history.species().iter().all(|s| s.top_mass_kg() == 0.0));
    let enough = TimeControl::new(0.125, 0.125, 1.0e-12, 1.0, 1.0, 1.0e-12, 4).unwrap();
    let advanced = history.advance(q("0.25"), &enough).unwrap();
    assert_eq!(advanced.attempted_steps(), 4);
    assert_closed(&advanced);
}

#[test]
fn a_history_refuses_an_event_beyond_its_declared_lifetime_limit() {
    let mut history = FilmHistory::new(&one_receiver("1")).unwrap();
    for event in 0..128 {
        history = history
            .replace_receiver(
                Face::Top,
                q("0"),
                format!("zero replacement control {event}"),
            )
            .unwrap();
    }
    assert_eq!(history.events().len(), 128);
    assert!(
        history
            .replace_receiver(Face::Top, q("0"), "event 129".into())
            .is_err()
    );
    assert!(history.advance(q("0"), &control()).is_err());
    assert_eq!(history.events().len(), 128);
    assert_closed(&history);
}

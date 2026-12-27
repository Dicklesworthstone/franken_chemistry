//! Contact changes keep retired material, introduced charge and live film state distinct.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmEvent, FilmGeometry, FilmHistory, FilmProblem,
    FilmReservoir, FilmSelection, SelectedCoefficient, TimeControl,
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
    QuantityInput::illustrative(point(value), "synthetic boundary-history control").unwrap()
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
    diffusion_with_limit("100")
}

fn diffusion_with_limit(maximum: &str) -> ConstantDiffusion {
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
        RationalInterval::new(q("0"), q(maximum)).unwrap(),
        "fixed-film".into(),
        "mutual D supports every concentration in the declared region".into(),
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
        "unit-volume fixed-film boundary-change control".into(),
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "impermeable control face".into(),
    }
}

fn reservoir(role: FilmReservoir, mass: &str, volume: &str) -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: role,
        volume_m3: q(volume),
        initial_mass_kg: q(mass),
        partition: coefficient("1"),
        transfer_m_s: coefficient("1"),
        source: "sourced fresh finite contact and its explicit species charge".into(),
    }
}

fn selection(mass: &str, substrate: FilmBoundary, top: FilmBoundary) -> FilmSelection {
    FilmSelection {
        profile: BulkProfile::Uniform(q(mass)),
        diffusivity_m2_s: q("0.25"),
        gamma: input("1"),
        substrate,
        top,
        source: "original transport realization retained through contact changes".into(),
    }
}

fn boundaries(rows: Vec<(&str, FilmBoundary)>) -> BTreeMap<String, FilmBoundary> {
    rows.into_iter()
        .map(|(id, boundary)| (id.into(), boundary))
        .collect()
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
                "no reaction or binding in this transport control",
            )
            .unwrap(),
        );
        selections.insert(id.into(), selection(mass, substrate, top));
    }
    let inventory = MobileSpeciesInventory::new(
        q("100"),
        point("0"),
        bins,
        "explicit initial boundary-history inventory",
    )
    .unwrap();
    FilmProblem::from_inventory(&inventory, geometry(), selections, vec![]).unwrap()
}

fn external_problem() -> FilmProblem {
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
        bin_assumption: "source-only species at the declared top face".into(),
        nonreacting_source: "nonreacting exposure and drying control".into(),
    };
    FilmProblem::from_inventory(&inventory, geometry(), BTreeMap::new(), vec![external]).unwrap()
}

fn control() -> TimeControl {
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

fn near(actual: f64, expected: f64, scale: f64) {
    assert!(
        (actual - expected).abs() <= 1.0e-12 * scale.max(1.0),
        "{actual} differs from {expected} on scale {scale}"
    );
}

fn assert_closed(history: &FilmHistory) {
    assert!(!history.admitted());
    assert!(history.max_mass_balance_relative_error() <= 1.0e-12);
    assert!(history.max_node_balance_relative_error() <= 1.0e-12);
    let original = FilmHistory::new(history.problem()).unwrap();
    for (species, initial) in history.species().iter().zip(original.species()) {
        assert_eq!(species.id(), initial.id());
        let expected = species.expected_accounted_mass_kg();
        near(
            expected,
            species.initial_accounted_mass_kg() + species.introduced_mass_kg(),
            expected,
        );
        near(species.accounted_mass_kg(), expected, expected);
        assert!(species.mass_balance_relative_error() <= 1.0e-12);
        let current_faces = [species.substrate_mass_kg(), species.top_mass_kg()];
        let initial_faces = [initial.substrate_mass_kg(), initial.top_mass_kg()];
        let wiped = species.wiped_by_face_kg();
        let retired = species.retired_by_face_kg();
        let introduced = species.introduced_by_face_kg();
        let flux = species.face_net_transfers_kg();
        for face in 0..2 {
            for amount in [
                current_faces[face],
                wiped[face],
                retired[face],
                introduced[face],
            ] {
                assert!(amount.is_finite() && amount >= 0.0);
            }
            near(
                current_faces[face] + wiped[face] + retired[face],
                initial_faces[face] + introduced[face] + flux[face],
                expected,
            );
        }
        near(
            species.cell_masses_kg().iter().sum::<f64>() + flux.iter().sum::<f64>(),
            initial.cell_masses_kg().iter().sum::<f64>(),
            expected,
        );
        assert!(
            species
                .cell_masses_kg()
                .iter()
                .all(|mass| mass.is_finite() && *mass >= 0.0)
        );
    }
}

#[test]
fn cleanup_and_loaded_refills_keep_each_species_face_and_source_distinct() {
    let original_problem = problem(vec![
        (
            "a",
            "1",
            reservoir(FilmReservoir::Substrate, "2", "1"),
            reservoir(FilmReservoir::ExternalMedium, "3", "1"),
        ),
        (
            "b",
            "2",
            reservoir(FilmReservoir::Substrate, "4", "1"),
            reservoir(FilmReservoir::ExternalMedium, "6", "1"),
        ),
    ]);
    let exposed = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("0.125"), &control())
        .unwrap();
    let wiped = exposed
        .replace_receiver(
            Face::Top,
            q("0.5"),
            "remove half the contacting liquid".into(),
        )
        .unwrap();
    let prior_boundaries = wiped
        .active_problem()
        .species()
        .iter()
        .map(|species| (species.id().to_owned(), species.selection().top.clone()))
        .collect::<BTreeMap<_, _>>();
    let refills = boundaries(vec![
        ("a", reservoir(FilmReservoir::Counterface, "5", "2")),
        ("b", reservoir(FilmReservoir::Counterface, "7", "2")),
    ]);
    let changed = wiped
        .change_boundary(
            Face::Top,
            refills.clone(),
            "fresh loaded counterface contact".into(),
        )
        .unwrap();
    assert_eq!(changed.problem(), &original_problem);
    assert_eq!(changed.elapsed_s(), wiped.elapsed_s());
    assert_eq!(changed.attempted_steps(), wiped.attempted_steps());
    assert_eq!(
        changed.active_problem().geometry(),
        original_problem.geometry()
    );
    for (index, (now, before)) in changed.species().iter().zip(wiped.species()).enumerate() {
        assert_eq!(now.cell_masses_kg(), before.cell_masses_kg());
        assert_eq!(now.substrate_mass_kg(), before.substrate_mass_kg());
        assert_eq!(now.face_net_transfers_kg(), before.face_net_transfers_kg());
        assert_eq!(now.wiped_by_face_kg(), before.wiped_by_face_kg());
        assert_eq!(now.retired_by_face_kg(), [0.0, before.top_mass_kg()]);
        assert_eq!(now.introduced_by_face_kg(), [0.0, [5.0, 7.0][index]]);
        assert_eq!(now.top_mass_kg(), [5.0, 7.0][index]);
        assert_eq!(now.expected_accounted_mass_kg(), [11.0, 19.0][index]);
    }
    let FilmEvent::BoundaryChange(receipt) = changed.events().last().unwrap() else {
        panic!("missing boundary-change receipt")
    };
    assert_eq!(receipt.time_s(), q("0.125"));
    assert_eq!(receipt.face(), Face::Top);
    assert_eq!(receipt.source(), "fresh loaded counterface contact");
    assert_eq!(receipt.previous_boundaries(), &prior_boundaries);
    assert_eq!(receipt.boundaries(), &refills);
    assert_eq!(receipt.introduced_by_species_kg().get("a"), Some(&5.0));
    assert_eq!(receipt.introduced_by_species_kg().get("b"), Some(&7.0));
    for previous in wiped.species() {
        assert_eq!(
            receipt.retired_by_species_kg()[previous.id()],
            previous.top_mass_kg()
        );
    }
    for (active, original) in changed
        .active_problem()
        .species()
        .iter()
        .zip(original_problem.species())
    {
        assert_eq!(active.diffusion(), original.diffusion());
        assert_eq!(active.selection().source, original.selection().source);
        assert_eq!(active.selection().gamma, original.selection().gamma);
        assert_eq!(active.selection().top, refills[active.id()]);
    }
    let detached = changed
        .change_boundary(
            Face::Substrate,
            boundaries(vec![("a", sealed()), ("b", sealed())]),
            "remove the entire substrate contact".into(),
        )
        .unwrap();
    for (now, before) in detached.species().iter().zip(changed.species()) {
        assert_eq!(now.substrate_mass_kg(), 0.0);
        assert_eq!(now.retired_by_face_kg()[0], before.substrate_mass_kg());
        assert_eq!(now.cell_masses_kg(), before.cell_masses_kg());
        assert_eq!(now.face_net_transfers_kg(), before.face_net_transfers_kg());
    }
    let continued = detached.advance(q("0.25"), &control()).unwrap();
    assert_eq!(continued.elapsed_s(), q("0.375"));
    assert_eq!(continued.problem(), &original_problem);
    assert_closed(&changed);
    assert_closed(&detached);
    assert_closed(&continued);
}

#[test]
fn external_uptake_can_switch_to_evaporation_and_dry_without_recreating_the_source() {
    let original_problem = external_problem();
    let wet = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("0.5"), &control())
        .unwrap();
    let wet_film = wet.species()[0].cell_masses_kg().iter().sum::<f64>();
    assert!(wet_film > 0.0 && wet_film < 1.0);
    let old_receiver = wet.species()[0].top_mass_kg();
    let drying = wet
        .change_boundary(
            Face::Top,
            boundaries(vec![(
                "incoming",
                FilmBoundary::Evaporating {
                    transfer_m_s: coefficient("1"),
                    ambient_concentration_kg_m3: q("0"),
                    source: "sourced linear evaporation into zero ambient concentration".into(),
                },
            )]),
            "remove contacting liquid and expose film to dry ambient".into(),
        )
        .unwrap();
    assert_eq!(
        drying.species()[0].cell_masses_kg(),
        wet.species()[0].cell_masses_kg()
    );
    assert_eq!(
        drying.species()[0].face_net_transfers_kg(),
        wet.species()[0].face_net_transfers_kg()
    );
    assert_eq!(drying.species()[0].top_mass_kg(), 0.0);
    assert_eq!(
        drying.species()[0].retired_by_face_kg(),
        [0.0, old_receiver]
    );
    assert_eq!(drying.species()[0].introduced_mass_kg(), 0.0);
    let dry = drying.advance(q("32"), &control()).unwrap();
    assert_eq!(dry.elapsed_s(), q("32.5"));
    assert!(dry.species()[0].cell_masses_kg().iter().sum::<f64>() < wet_film * 1.0e-3);
    assert!(dry.species()[0].top_mass_kg() > 0.0);
    assert_eq!(dry.species()[0].retired_mass_kg(), old_receiver);
    let isolated = dry
        .change_boundary(
            Face::Top,
            boundaries(vec![("incoming", sealed())]),
            "retire collected vapour and isolate the dry film".into(),
        )
        .unwrap();
    assert_eq!(isolated.species()[0].top_mass_kg(), 0.0);
    near(
        isolated.species()[0].retired_mass_kg(),
        old_receiver + dry.species()[0].top_mass_kg(),
        1.0,
    );
    assert_eq!(
        isolated.species()[0].cell_masses_kg(),
        dry.species()[0].cell_masses_kg()
    );
    assert_eq!(isolated.problem(), &original_problem);
    assert_closed(&drying);
    assert_closed(&dry);
    assert_closed(&isolated);
}

#[test]
fn a_new_finite_receiver_cannot_recycle_mass_from_an_old_absorbing_sink() {
    let original_problem = problem(vec![(
        "a",
        "1",
        sealed(),
        FilmBoundary::PerfectSink {
            reservoir: FilmReservoir::ExternalMedium,
            source: "initial non-returning absorbing contact".into(),
        },
    )]);
    let absorbed = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("1"), &control())
        .unwrap();
    let retired_sink = absorbed.species()[0].top_mass_kg();
    let live_mass = absorbed.species()[0].cell_masses_kg().iter().sum::<f64>();
    assert!(retired_sink > 0.0);
    let changed = absorbed
        .change_boundary(
            Face::Top,
            boundaries(vec![(
                "a",
                reservoir(FilmReservoir::ExternalMedium, "0", "1"),
            )]),
            "detach absorbed material and install a clean finite receiver".into(),
        )
        .unwrap();
    assert_eq!(changed.species()[0].top_mass_kg(), 0.0);
    assert_eq!(changed.species()[0].retired_mass_kg(), retired_sink);
    assert_eq!(changed.species()[0].introduced_mass_kg(), 0.0);
    assert_eq!(
        changed.species()[0].cell_masses_kg(),
        absorbed.species()[0].cell_masses_kg()
    );
    let continued = changed.advance(q("1"), &control()).unwrap();
    assert!(continued.species()[0].top_mass_kg() > 0.0);
    near(
        continued.species()[0].cell_masses_kg().iter().sum::<f64>()
            + continued.species()[0].top_mass_kg(),
        live_mass,
        1.0,
    );
    assert_eq!(continued.species()[0].retired_mass_kg(), retired_sink);
    assert_closed(&changed);
    assert_closed(&continued);
}

#[test]
fn partial_unknown_unsourced_and_out_of_domain_changes_refuse_atomically() {
    let original_problem = problem(vec![
        (
            "a",
            "1",
            sealed(),
            reservoir(FilmReservoir::ExternalMedium, "0", "1"),
        ),
        (
            "b",
            "2",
            sealed(),
            reservoir(FilmReservoir::ExternalMedium, "0", "1"),
        ),
    ]);
    let history = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("0.125"), &control())
        .unwrap();
    let before = history.clone();
    for invalid in [
        BTreeMap::new(),
        boundaries(vec![("a", sealed())]),
        boundaries(vec![("a", sealed()), ("unknown", sealed())]),
        boundaries(vec![
            ("a", sealed()),
            ("b", sealed()),
            ("unknown", sealed()),
        ]),
        boundaries(vec![
            ("a", reservoir(FilmReservoir::ExternalMedium, "3", "1")),
            ("b", reservoir(FilmReservoir::ExternalMedium, "101", "1")),
        ]),
    ] {
        assert!(
            history
                .change_boundary(Face::Top, invalid, "invalid declaration control".into())
                .is_err()
        );
        assert_eq!(history, before);
    }
    for source in ["", "invalid\nsource"] {
        assert!(
            history
                .change_boundary(
                    Face::Top,
                    boundaries(vec![("a", sealed()), ("b", sealed())]),
                    source.into(),
                )
                .is_err()
        );
        assert_eq!(history, before);
    }
    assert_eq!(history.problem(), &original_problem);
    assert_eq!(history.active_problem(), &original_problem);
    assert_closed(&history);
}

#[test]
fn repeated_loaded_refills_continue_above_the_original_inventory_cap() {
    let original_problem = external_problem();
    let mut history = FilmHistory::new(&original_problem).unwrap();
    let initial_total = history.species()[0].initial_accounted_mass_kg();
    assert_eq!(initial_total, 1.0);
    for cycle in 0..6 {
        let before = history.clone();
        history = history
            .change_boundary(
                Face::Top,
                boundaries(vec![(
                    "incoming",
                    reservoir(FilmReservoir::ExternalMedium, "3", "1"),
                )]),
                format!("loaded receiver cycle {cycle}"),
            )
            .unwrap();
        assert_eq!(
            history.species()[0].cell_masses_kg(),
            before.species()[0].cell_masses_kg()
        );
        assert_eq!(
            history.species()[0].face_net_transfers_kg(),
            before.species()[0].face_net_transfers_kg()
        );
        assert_eq!(history.elapsed_s(), before.elapsed_s());
        assert_eq!(
            history.species()[0].initial_accounted_mass_kg(),
            initial_total
        );
        assert_eq!(
            history.species()[0].introduced_mass_kg(),
            3.0 * (cycle + 1) as f64
        );
        assert_eq!(
            history.species()[0].expected_accounted_mass_kg(),
            initial_total + 3.0 * (cycle + 1) as f64
        );
        if cycle > 0 {
            assert!(
                history.species()[0].cell_masses_kg().iter().sum::<f64>()
                    + history.species()[0].top_mass_kg()
                    > 3.0
            );
        }
        history = history.advance(q("0.5"), &control()).unwrap();
        assert_closed(&history);
    }
    assert_eq!(history.elapsed_s(), q("3"));
    assert_eq!(history.events().len(), 12);
    assert_eq!(history.problem(), &original_problem);
    assert!(history.species()[0].cell_masses_kg().iter().sum::<f64>() > initial_total);
    assert!(history.species()[0].retired_mass_kg() > initial_total);
    assert_closed(&history);
}

#[test]
fn live_continuation_does_not_sum_the_obsolete_exact_profile_with_a_new_charge() {
    // Each declared physical amount fits the exact type. Their hypothetical
    // t=0 sum does not, while this numerical history's separate live/refill
    // ledger and concentration caps remain finite and representable.
    let high = Rational::integer(1_i128 << 126);
    let high_text = high.to_string();
    assert!(high.checked_add(high).is_err());
    let species = MobileSpecies::new(
        "large",
        MobileOrigin::Additive,
        point(&high_text),
        diffusion_with_limit(&high_text),
        "synthetic numerical-scale boundary control",
        "nonreacting scale control; no physical material prediction",
    )
    .unwrap();
    let inventory = MobileSpeciesInventory::new(
        high,
        point("0"),
        vec![species],
        "declared numerical-scale inventory",
    )
    .unwrap();
    let original_problem = FilmProblem::from_inventory(
        &inventory,
        geometry(),
        BTreeMap::from([("large".into(), selection(&high_text, sealed(), sealed()))]),
        vec![],
    )
    .unwrap();
    let original = FilmHistory::new(&original_problem).unwrap();
    let changed = original
        .change_boundary(
            Face::Top,
            boundaries(vec![(
                "large",
                reservoir(FilmReservoir::ExternalMedium, &high_text, "1"),
            )]),
            "explicit charged contact on the numerical-scale control".into(),
        )
        .unwrap();
    let continued = changed.advance(q("0"), &control()).unwrap();
    assert_eq!(continued.problem(), &original_problem);
    assert_eq!(continued.elapsed_s(), q("0"));
    assert_eq!(continued.attempted_steps(), 0);
    assert_eq!(
        continued.species()[0].cell_masses_kg(),
        original.species()[0].cell_masses_kg()
    );
    assert_eq!(
        continued.species()[0].top_mass_kg(),
        changed.species()[0].top_mass_kg()
    );
    assert_eq!(continued.species()[0].face_net_transfers_kg(), [0.0, 0.0]);
    assert!(
        continued.species()[0]
            .expected_accounted_mass_kg()
            .is_finite()
    );
    assert!(
        continued.species()[0].expected_accounted_mass_kg()
            > continued.species()[0].initial_accounted_mass_kg()
    );
    assert_closed(&continued);
}

#[test]
fn uptake_followed_by_drying_uses_epoch_transfer_scale_instead_of_cancelled_net_transfer() {
    let inventory =
        MobileSpeciesInventory::new(q("100"), point("0"), vec![], "initially migrant-free film")
            .unwrap();
    let geometry_16 = FilmGeometry::new(
        q("1"),
        q("1"),
        16,
        q("300"),
        "fixed-film".into(),
        FixedDomain::new(q("1"), point("1"), q("0"), "fixed volume".into()).unwrap(),
        "unit-volume 16-cell uptake-drying control".into(),
    )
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
        bin_assumption: "source-only species at the declared top face".into(),
        nonreacting_source: "nonreacting exposure and drying control".into(),
    };
    let original_problem =
        FilmProblem::from_inventory(&inventory, geometry_16, BTreeMap::new(), vec![external])
            .unwrap();
    let adaptive =
        TimeControl::new(1.0 / 64.0, 1.0, 1.0e-12, 1.0e-6, 1.0e-12, 1.0e-12, 100_000).unwrap();
    let wet = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("0.5"), &adaptive)
        .unwrap();
    assert!(wet.grid_resolved());
    let dry = wet
        .change_boundary(
            Face::Top,
            boundaries(vec![(
                "incoming",
                FilmBoundary::Evaporating {
                    transfer_m_s: coefficient("1"),
                    ambient_concentration_kg_m3: q("0"),
                    source: "sourced linear evaporation into zero ambient concentration".into(),
                },
            )]),
            "switch from finite uptake receiver to dry evaporation".into(),
        )
        .unwrap()
        .advance(q("32"), &adaptive)
        .unwrap();
    assert!(dry.species()[0].face_net_transfers_kg()[1].abs() < 1.0e-5);
    assert!(
        dry.grid_resolved(),
        "converged 16-cell uptake+drying cycle falsely unresolved: {:?}",
        dry.species()[0].grid_error()
    );
    assert!(dry.species()[0].grid_error().relative_transfer_error() < 0.005);
    assert_eq!(dry.species()[0].grid_error().recommended_cells(), None);
    assert_closed(&dry);
}

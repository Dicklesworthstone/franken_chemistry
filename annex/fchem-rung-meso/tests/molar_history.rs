//! Independent controls for continuing numerical molecular film histories.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmEvent, MolarFilmHistory, MolarFilmProblem,
    MolarProfile, MolarSpeciesInput, MolarTimeControl, evolve_molar,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::{Face, FixedDomain};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn input(value: Rational) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(value),
        "independent synthetic control",
    )
    .unwrap()
}
fn spec(kind: DiffusionKind, frame: FluxFrame, basis: ConcentrationBasis) -> DiffusionSpec {
    DiffusionSpec::new(
        kind,
        frame,
        basis,
        ["T", "c", "state"]
            .map(|a| AxisId::new(a).unwrap())
            .to_vec(),
    )
    .unwrap()
}
fn diffusion(d: Rational) -> MolarDiffusion {
    MolarDiffusion::new(
        spec(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MolesPerCurrentVolume,
        ),
        input(d),
        RationalInterval::point(q("300")),
        RationalInterval::new(q("0"), q("100")).unwrap(),
        "fixed".into(),
        "D constant throughout the synthetic T/c/state region".into(),
    )
    .unwrap()
}
fn geometry(cells: usize) -> FilmGeometry {
    FilmGeometry::new(
        q("1"),
        q("1"),
        cells,
        q("300"),
        "fixed".into(),
        FixedDomain::new(
            q("1"),
            RationalInterval::point(q("1")),
            q("0"),
            "fixed mathematical domain".into(),
        )
        .unwrap(),
        "unit-area unit-thickness film".into(),
    )
    .unwrap()
}
fn sealed() -> MolarBoundary {
    MolarBoundary::Sealed {
        source: "no-flux control".into(),
    }
}
fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(input(q(value)), q(value), "explicit control point".into()).unwrap()
}
fn partition(volume: &str, amount: &str, k: &str) -> MolarBoundary {
    MolarBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: q(volume),
        initial_mol: q(amount),
        partition: coefficient(k),
        transfer_m_s: coefficient("10"),
        source: "finite molar partition receiver".into(),
    }
}
fn species(
    profile: MolarProfile,
    d: &str,
    substrate: MolarBoundary,
    top: MolarBoundary,
) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: "neutral".into(),
        profile,
        diffusion: diffusion(q(d)),
        diffusivity_m2_s: q(d),
        gamma: input(q("1")),
        substrate,
        top,
        source: "explicit synthetic molar point".into(),
    }
}
fn problem(cells: usize, inputs: Vec<MolarSpeciesInput>) -> MolarFilmProblem {
    MolarFilmProblem::new(
        geometry(cells),
        inputs,
        "synthetic control".into(),
        "no reactions or binding during this transient".into(),
        "independent passive neutral transport throughout this control".into(),
    )
    .unwrap()
}
fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.001, 0.2, 1e-12, 1e-8, 1e-12, 1e-12, 100_000).unwrap()
}
fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b}");
}

fn one(top: MolarBoundary, amount: &str) -> MolarFilmProblem {
    problem(
        8,
        vec![species(
            MolarProfile::Uniform {
                total_mol: q(amount),
            },
            "1",
            sealed(),
            top,
        )],
    )
}
fn map(boundary: MolarBoundary) -> BTreeMap<String, MolarBoundary> {
    BTreeMap::from([("neutral".into(), boundary)])
}
fn evaporating() -> MolarBoundary {
    MolarBoundary::Evaporating {
        initial_mol: Rational::ZERO,
        transfer_m_s: coefficient("10"),
        ambient_concentration_mol_m3: Rational::ZERO,
        source: "sourced linear drying control into zero ambient".into(),
    }
}
fn audit(history: &MolarFilmHistory) {
    for state in history.species() {
        close(
            state.accounted_amount_mol(),
            state.expected_accounted_amount_mol(),
            2e-12,
        );
        assert!(state.amount_balance_relative_error() <= 1e-12);
        assert!(
            state
                .cell_amounts_mol()
                .iter()
                .all(|n| n.is_finite() && *n >= 0.0)
        );
    }
    assert!(history.max_amount_balance_relative_error() <= 1e-12);
    assert!(history.max_node_balance_relative_error() <= 1e-12);
    assert!(!history.admitted());
    assert!(!history.all_source_uncertainty_propagated());
}

#[test]
fn advancing_continues_the_evolved_profile_and_matches_an_unsplit_run() {
    let model = one(partition("1", "0", "2"), "1");
    let first = evolve_molar(&model, q("0.2"), &control()).unwrap();
    let continued = MolarFilmHistory::from_evolution(&first).unwrap();
    assert_eq!(continued.problem(), &model);
    assert_eq!(continued.elapsed_s(), q("0.2"));
    assert_eq!(
        continued.species()[0].cell_amounts_mol(),
        first.species()[0].final_cell_amounts_mol()
    );
    assert_eq!(
        continued.attempted_steps(),
        first.species()[0].audit().attempted_steps()
    );
    let second = continued.advance(q("0.2"), &control()).unwrap();
    let whole = evolve_molar(&model, q("0.4"), &control()).unwrap();
    for (a, b) in second.species()[0]
        .cell_amounts_mol()
        .iter()
        .zip(whole.species()[0].final_cell_amounts_mol())
    {
        close(*a, *b, 3e-7);
    }
    close(
        second.species()[0].top_amount_mol(),
        whole.species()[0].top_amount_mol(),
        3e-7,
    );
    let MolarFilmEvent::Advance(step) = &second.events()[1] else {
        panic!("advance receipt")
    };
    assert_eq!(step.start_time_s(), q("0.2"));
    assert_eq!(
        step.species()[0].initial_cell_amounts_mol(),
        continued.species()[0].cell_amounts_mol()
    );
    assert_eq!(second.elapsed_s(), q("0.4"));
    audit(&second);
}

#[test]
fn replacement_removes_only_the_receiver_and_books_the_same_moles() {
    let model = one(partition("1", "0", "2"), "1");
    let before = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("1"), &control())
        .unwrap();
    assert!(before.species()[0].top_amount_mol() > 0.0);
    let after = before
        .replace_receiver(Face::Top, q("0.5"), "half-volume clean rinse".into())
        .unwrap();
    assert_eq!(
        after.species()[0].cell_amounts_mol(),
        before.species()[0].cell_amounts_mol()
    );
    assert_eq!(
        after.species()[0].face_net_transfers_mol(),
        before.species()[0].face_net_transfers_mol()
    );
    close(
        after.species()[0].top_amount_mol(),
        before.species()[0].top_amount_mol() * 0.5,
        0.0,
    );
    close(
        after.species()[0].wiped_amount_mol(),
        before.species()[0].top_amount_mol() * 0.5,
        0.0,
    );
    assert_eq!(after.elapsed_s(), before.elapsed_s());
    assert_eq!(after.attempted_steps(), before.attempted_steps());
    let MolarFilmEvent::ReceiverReplacement(receipt) = after.events().last().unwrap() else {
        panic!("rinse receipt")
    };
    assert_eq!(receipt.fraction(), q("0.5"));
    assert_eq!(receipt.source(), "half-volume clean rinse");
    close(
        receipt.removed_by_species_mol()["neutral"],
        after.species()[0].wiped_amount_mol(),
        0.0,
    );
    let final_state = after.advance(q("0.5"), &control()).unwrap();
    assert!(final_state.species()[0].top_amount_mol() > after.species()[0].top_amount_mol());
    close(
        final_state.species()[0].wiped_amount_mol(),
        after.species()[0].wiped_amount_mol(),
        0.0,
    );
    audit(&final_state);
}

#[test]
fn wet_rinse_dry_preserves_retired_liquid_and_new_vapour_separately() {
    let model = one(partition("1", "2", "1"), "0");
    let wet = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.5"), &control())
        .unwrap();
    assert!(wet.species()[0].bulk_amount_mol() > 0.0);
    assert!(wet.species()[0].face_net_transfers_mol()[1] < 0.0);
    let rinsed = wet
        .replace_receiver(Face::Top, q("0.5"), "clean-carrier rinse".into())
        .unwrap();
    let drying = rinsed
        .change_boundary(
            Face::Top,
            map(evaporating()),
            "remove liquid and expose to dry gas".into(),
        )
        .unwrap();
    assert_eq!(
        drying.species()[0].cell_amounts_mol(),
        rinsed.species()[0].cell_amounts_mol()
    );
    assert_eq!(drying.species()[0].top_amount_mol(), 0.0);
    assert_eq!(
        drying.species()[0].retired_by_face_mol()[1],
        rinsed.species()[0].top_amount_mol()
    );
    assert_eq!(drying.species()[0].introduced_amount_mol(), 0.0);
    let MolarFilmEvent::BoundaryChange(receipt) = drying.events().last().unwrap() else {
        panic!("boundary receipt")
    };
    assert_eq!(
        receipt.previous_boundaries()["neutral"].reservoir(),
        Some(FilmReservoir::ExternalMedium)
    );
    assert_eq!(
        receipt.boundaries()["neutral"].reservoir(),
        Some(FilmReservoir::Vapour)
    );
    assert_eq!(
        receipt.retired_by_species_mol()["neutral"],
        rinsed.species()[0].top_amount_mol()
    );
    let dry = drying.advance(q("1"), &control()).unwrap();
    assert!(dry.species()[0].bulk_amount_mol() < drying.species()[0].bulk_amount_mol());
    assert!(dry.species()[0].top_amount_mol() > 0.0);
    assert_eq!(
        dry.species()[0].retired_amount_mol(),
        drying.species()[0].retired_amount_mol()
    );
    assert_eq!(
        dry.species()[0].wiped_amount_mol(),
        rinsed.species()[0].wiped_amount_mol()
    );
    audit(&dry);
}

#[test]
fn a_fresh_boundary_charge_is_an_input_not_an_interface_flux() {
    let model = one(sealed(), "1");
    let initial = MolarFilmHistory::new(&model).unwrap();
    let introduced = initial
        .change_boundary(
            Face::Top,
            map(partition("1", "3", "1")),
            "new sourced bath".into(),
        )
        .unwrap();
    assert_eq!(introduced.species()[0].initial_accounted_amount_mol(), 1.0);
    assert_eq!(introduced.species()[0].introduced_by_face_mol(), [0.0, 3.0]);
    assert_eq!(introduced.species()[0].expected_accounted_amount_mol(), 4.0);
    assert_eq!(introduced.species()[0].face_net_transfers_mol(), [0.0, 0.0]);
    let wet = introduced.advance(q("0.5"), &control()).unwrap();
    assert!(wet.species()[0].bulk_amount_mol() > 1.0);
    let retired = wet
        .change_boundary(Face::Top, map(sealed()), "remove bath and seal".into())
        .unwrap();
    let dry = retired.advance(q("0.5"), &control()).unwrap();
    assert_eq!(dry.species()[0].top_amount_mol(), 0.0);
    close(
        dry.species()[0].bulk_amount_mol(),
        retired.species()[0].bulk_amount_mol(),
        1e-12,
    );
    assert_eq!(
        dry.species()[0].retired_amount_mol(),
        wet.species()[0].top_amount_mol()
    );
    audit(&dry);
}

#[test]
fn refusing_an_incomplete_or_out_of_domain_change_preserves_every_byte_of_state() {
    let model = one(partition("1", "1", "1"), "0");
    let history = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    let saved = history.clone();
    assert!(
        history
            .change_boundary(Face::Top, BTreeMap::new(), "missing species".into())
            .is_err()
    );
    assert!(
        history
            .change_boundary(
                Face::Top,
                BTreeMap::from([("unknown".into(), sealed())]),
                "wrong species".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_boundary(
                Face::Top,
                map(partition("1", "101", "1")),
                "outside concentration support".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_boundary(
                Face::Top,
                map(partition("1", "-1", "1")),
                "negative charge".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_boundary(
                Face::Top,
                map(partition("0", "1", "1")),
                "zero receiver volume".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_boundary(Face::Top, map(sealed()), String::new())
            .is_err()
    );
    assert!(
        history
            .replace_receiver(Face::Top, q("1.01"), "invalid fraction".into())
            .is_err()
    );
    assert!(history.advance(q("-1"), &control()).is_err());
    assert_eq!(history, saved);
    audit(&history);
}

#[test]
fn receiver_replacement_requires_one_common_finite_contact_layer() {
    let mut a = species(
        MolarProfile::Uniform { total_mol: q("0") },
        "1",
        sealed(),
        partition("1", "1", "1"),
    );
    a.id = "a".into();
    let mut b = a.clone();
    b.id = "b".into();
    b.top = partition("2", "1", "1");
    let history = MolarFilmHistory::new(&problem(8, vec![a, b])).unwrap();
    assert!(
        history
            .replace_receiver(Face::Top, q("0.5"), "one rinse".into())
            .is_err()
    );
    for boundary in [
        sealed(),
        evaporating(),
        MolarBoundary::PerfectSink {
            reservoir: FilmReservoir::ExternalMedium,
            initial_mol: q("0"),
            source: "sink".into(),
        },
    ] {
        let history = MolarFilmHistory::new(&one(boundary, "1")).unwrap();
        assert!(
            history
                .replace_receiver(Face::Top, q("0.5"), "not a finite carrier".into())
                .is_err()
        );
    }
}

#[test]
fn rinse_order_changes_the_profile_without_changing_the_closed_amount() {
    let initial = MolarFilmHistory::new(&one(partition("1", "1", "1"), "0")).unwrap();
    let after_exposure = initial
        .advance(q("0.5"), &control())
        .unwrap()
        .replace_receiver(Face::Top, q("1"), "complete clean rinse".into())
        .unwrap()
        .advance(q("0.5"), &control())
        .unwrap();
    let before_exposure = initial
        .replace_receiver(Face::Top, q("1"), "complete clean rinse".into())
        .unwrap()
        .advance(q("1"), &control())
        .unwrap();
    assert!(after_exposure.species()[0].bulk_amount_mol() > 0.0);
    assert_eq!(before_exposure.species()[0].bulk_amount_mol(), 0.0);
    assert_eq!(after_exposure.elapsed_s(), before_exposure.elapsed_s());
    audit(&after_exposure);
    audit(&before_exposure);
}

#[test]
fn work_is_shared_across_species_and_segments_and_cannot_be_refreshed() {
    let tiny = MolarTimeControl::new(0.001, 0.001, 1e-12, 1.0, 1.0, 1e-12, 2).unwrap();
    let model = one(evaporating(), "1");
    let first = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.001"), &tiny)
        .unwrap();
    assert_eq!(first.attempted_steps(), 1);
    let second = first.advance(q("0.001"), &tiny).unwrap();
    assert_eq!(second.attempted_steps(), 2);
    assert_eq!(second.attempt_limit(), 2);
    assert!(second.advance(q("0.001"), &tiny).is_err());
    assert!(second.advance(q("0.001"), &control()).is_err());
    let zero = second.advance(Rational::ZERO, &control()).unwrap();
    assert_eq!(zero.attempted_steps(), 2);
    assert_eq!(zero.species(), second.species());
    let three = (0..3)
        .map(|i| {
            let mut s = model.species()[0].clone();
            s.id = format!("species-{i}");
            s
        })
        .collect();
    assert!(
        MolarFilmHistory::new(&problem(8, three))
            .unwrap()
            .advance(q("0.001"), &tiny)
            .is_err()
    );
    audit(&second);
}

#[test]
fn zero_work_events_still_obey_the_history_size_cap() {
    let mut history = MolarFilmHistory::new(&one(sealed(), "0")).unwrap();
    for _ in 0..128 {
        history = history.advance(Rational::ZERO, &control()).unwrap();
    }
    assert_eq!(history.events().len(), 128);
    assert_eq!(history.attempted_steps(), 0);
    assert!(history.advance(Rational::ZERO, &control()).is_err());
    assert!(
        history
            .change_boundary(Face::Top, map(sealed()), "one event too many".into())
            .is_err()
    );
}

#[test]
fn almost_complete_replacement_preserves_a_positive_unreplaced_tail() {
    let history = MolarFilmHistory::new(&one(partition("1", "1", "1"), "0")).unwrap();
    let fraction = q("99999999999999999999/100000000000000000000");
    let rinsed = history
        .replace_receiver(Face::Top, fraction, "nearly complete clean rinse".into())
        .unwrap();
    assert!(rinsed.species()[0].top_amount_mol() > 0.0);
    close(rinsed.species()[0].top_amount_mol(), 1e-20, 1e-35);
    assert_eq!(rinsed.species()[0].wiped_amount_mol(), 1.0);
    audit(&rinsed);
}

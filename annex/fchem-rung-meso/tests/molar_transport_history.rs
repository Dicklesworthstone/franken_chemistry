//! Independently conserved molar profiles through declared transport phases.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmEvent, MolarFilmHistory, MolarFilmProblem,
    MolarProfile, MolarSpeciesInput, MolarTimeControl, MolarTransportPhase,
    RetainedBoundaryConditions, evolve_molar,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::{Face, FixedDomain};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn input(value: &str, source: &str) -> QuantityInput {
    QuantityInput::illustrative(RationalInterval::point(q(value)), source).unwrap()
}
fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        input(value, "synthetic coefficient support"),
        q(value),
        "explicit coefficient selection".into(),
    )
    .unwrap()
}
fn diffusion(d: &str, t_lo: &str, t_hi: &str, c_max: &str) -> MolarDiffusion {
    MolarDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MolesPerCurrentVolume,
            ["T", "c", "state"]
                .map(|name| AxisId::new(name).unwrap())
                .to_vec(),
        )
        .unwrap(),
        input(d, "separately sourced molar D"),
        RationalInterval::new(q(t_lo), q(t_hi)).unwrap(),
        RationalInterval::new(q("0"), q(c_max)).unwrap(),
        "fixed".into(),
        "constant D over this declared phase".into(),
    )
    .unwrap()
}
fn sealed() -> MolarBoundary {
    MolarBoundary::Sealed {
        source: "sealed face".into(),
    }
}
fn sink() -> MolarBoundary {
    MolarBoundary::PerfectSink {
        reservoir: FilmReservoir::ExternalMedium,
        initial_mol: q("0"),
        source: "absorbing face".into(),
    }
}
fn partition(amount: &str, k: &str, reservoir: FilmReservoir) -> MolarBoundary {
    MolarBoundary::Partition {
        reservoir,
        volume_m3: q("1"),
        initial_mol: q(amount),
        partition: coefficient(k),
        transfer_m_s: coefficient("10"),
        source: "same physical receiver".into(),
    }
}
fn species(
    id: &str,
    total: &str,
    substrate: MolarBoundary,
    top: MolarBoundary,
) -> MolarSpeciesInput {
    MolarSpeciesInput {
        id: id.into(),
        profile: MolarProfile::Uniform {
            total_mol: q(total),
        },
        diffusion: diffusion("1", "300", "310", "100"),
        diffusivity_m2_s: q("1"),
        gamma: input("1", "initial stable-phase support"),
        substrate,
        top,
        source: "original molar selection".into(),
    }
}
fn problem(inputs: Vec<MolarSpeciesInput>) -> MolarFilmProblem {
    MolarFilmProblem::new(
        FilmGeometry::new(
            q("1"),
            q("1"),
            12,
            q("300"),
            "fixed".into(),
            FixedDomain::new(
                q("1"),
                RationalInterval::point(q("1")),
                q("0"),
                "fixed synthetic domain".into(),
            )
            .unwrap(),
            "original geometry".into(),
        )
        .unwrap(),
        inputs,
        "original exact molar source".into(),
        "no reactions".into(),
        "independent passive neutral transport".into(),
    )
    .unwrap()
}
fn control() -> MolarTimeControl {
    MolarTimeControl::new(0.001, 0.1, 1e-12, 1e-8, 1e-12, 1e-12, 100_000).unwrap()
}
fn retain(boundary: &MolarBoundary) -> RetainedBoundaryConditions {
    match boundary {
        MolarBoundary::Sealed { .. } => RetainedBoundaryConditions::Sealed {
            source: "retained sealed".into(),
        },
        MolarBoundary::PerfectSink { .. } => RetainedBoundaryConditions::PerfectSink {
            source: "retained collector".into(),
        },
        MolarBoundary::Partition {
            partition,
            transfer_m_s,
            ..
        } => RetainedBoundaryConditions::Partition {
            partition: partition.clone(),
            transfer_m_s: transfer_m_s.clone(),
            source: "retained liquid".into(),
        },
        MolarBoundary::Evaporating { transfer_m_s, .. } => {
            RetainedBoundaryConditions::Evaporating {
                transfer_m_s: transfer_m_s.clone(),
                source: "retained vapour".into(),
            }
        }
    }
}
fn conditions(model: &MolarFilmProblem) -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    model
        .species()
        .iter()
        .map(|input| {
            (
                input.id.clone(),
                [retain(&input.substrate), retain(&input.top)],
            )
        })
        .collect()
}
fn phases(
    model: &MolarFilmProblem,
    d: &str,
    t_lo: &str,
    t_hi: &str,
    c_max: &str,
) -> BTreeMap<String, MolarTransportPhase> {
    model
        .species()
        .iter()
        .map(|input| {
            (
                input.id.clone(),
                MolarTransportPhase::new(
                    diffusion(d, t_lo, t_hi, c_max),
                    q(d),
                    input_gamma(),
                    "explicit phase selection".into(),
                )
                .unwrap(),
            )
        })
        .collect()
}
fn input_gamma() -> QuantityInput {
    input("2", "independently sourced positive Gamma support")
}
fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} != {b}");
}
fn unchanged_material(before: &MolarFilmHistory, after: &MolarFilmHistory) {
    assert_eq!(before.problem(), after.problem());
    assert_eq!(before.species(), after.species());
    assert_eq!(before.elapsed_s(), after.elapsed_s());
    assert_eq!(before.attempted_steps(), after.attempted_steps());
    assert_eq!(before.attempt_limit(), after.attempt_limit());
    assert_eq!(
        before.max_amount_balance_relative_error(),
        after.max_amount_balance_relative_error()
    );
    assert_eq!(
        before.max_node_balance_relative_error(),
        after.max_node_balance_relative_error()
    );
}

#[test]
fn changed_diffusion_matches_integrated_diffusive_time_without_resetting_the_profile() {
    let model = problem(vec![species("solute", "1", sealed(), sink())]);
    let first = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.2"), &control())
        .unwrap();
    let changed = first
        .change_transport(
            q("330"),
            phases(&model, "2", "330", "340", "1"),
            conditions(&model),
            "separately sourced hotter phase".into(),
            "fixed geometry".into(),
        )
        .unwrap();
    unchanged_material(&first, &changed);
    let continued = changed.advance(q("0.1"), &control()).unwrap();
    let equivalent = evolve_molar(&model, q("0.4"), &control()).unwrap();
    for (actual, expected) in continued.species()[0]
        .cell_amounts_mol()
        .iter()
        .zip(equivalent.species()[0].final_cell_amounts_mol())
    {
        close(*actual, *expected, 3e-7);
    }
    close(
        continued.species()[0].top_amount_mol(),
        equivalent.species()[0].top_amount_mol(),
        3e-7,
    );
    close(continued.species()[0].accounted_amount_mol(), 1.0, 1e-12);
    assert_eq!(continued.elapsed_s(), q("0.3"));
    assert_eq!(
        continued.active_problem().geometry().temperature_k(),
        q("330")
    );
    assert_eq!(continued.problem(), &model);
    let MolarFilmEvent::ConditionsChange(event) = &continued.events()[1] else {
        panic!("phase event")
    };
    assert_eq!(event.previous_temperature_k(), q("300"));
    assert_eq!(event.temperature_k(), q("330"));
    assert_eq!(event.time_s(), q("0.2"));
    assert_eq!(event.source(), "separately sourced hotter phase");
    assert_eq!(event.fixed_geometry_premise(), "fixed geometry");
    assert_eq!(
        event.previous_transport().unwrap()["solute"].diffusivity_m2_s(),
        q("1")
    );
    assert_eq!(
        event.transport().unwrap()["solute"].diffusivity_m2_s(),
        q("2")
    );
    assert_eq!(
        event.transport().unwrap()["solute"].gamma().bounds(),
        RationalInterval::point(q("2"))
    );
    // Gamma is a stability declaration, not an extra multiplier on mutual D.
    assert!(!continued.admitted());
}

#[test]
fn conditions_keep_the_active_cards_and_zero_diffusion_preserves_spent_state() {
    let model = problem(vec![species("solute", "1", sealed(), sink())]);
    let history = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    assert!(
        history
            .change_conditions(
                q("330"),
                conditions(&model),
                "new temperature".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
    let frozen = history
        .change_transport(
            q("330"),
            phases(&model, "0", "330", "340", "1"),
            conditions(&model),
            "zero-D phase".into(),
            "fixed geometry".into(),
        )
        .unwrap();
    let warmer = frozen
        .change_conditions(
            q("335"),
            conditions(frozen.active_problem()),
            "within the new phase".into(),
            "fixed geometry".into(),
        )
        .unwrap();
    unchanged_material(&frozen, &warmer);
    let MolarFilmEvent::ConditionsChange(event) = warmer.events().last().unwrap() else {
        panic!("conditions event")
    };
    assert!(event.transport().is_none());
    assert!(event.previous_transport().is_none());
    let held = warmer.advance(q("1"), &control()).unwrap();
    assert_eq!(held.species(), warmer.species());
    assert_eq!(held.attempted_steps(), warmer.attempted_steps());
    assert!(
        warmer
            .change_conditions(
                q("300"),
                conditions(warmer.active_problem()),
                "old temperature outside new card".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
}

#[test]
fn retained_receivers_repartition_without_recharging_or_losing_moles() {
    let model = problem(vec![species(
        "solute",
        "1",
        sealed(),
        partition("0", "2", FilmReservoir::ExternalMedium),
    )]);
    let before = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("2"), &control())
        .unwrap()
        .exchange_receiver(
            Face::Top,
            q("0.5"),
            BTreeMap::from([("solute".into(), q("0.1"))]),
            "explicit molar refill".into(),
        )
        .unwrap();
    let mut changed_conditions = conditions(before.active_problem());
    changed_conditions.get_mut("solute").unwrap()[1] = RetainedBoundaryConditions::Partition {
        partition: coefficient("1"),
        transfer_m_s: coefficient("10"),
        source: "new partition coefficient".into(),
    };
    let changed = before
        .change_conditions(
            q("305"),
            changed_conditions,
            "new imposed condition".into(),
            "same receiver volume and fixed film".into(),
        )
        .unwrap();
    unchanged_material(&before, &changed);
    let MolarFilmEvent::ConditionsChange(event) = changed.events().last().unwrap() else {
        panic!("conditions event")
    };
    assert_eq!(
        event.previous_boundaries()["solute"][1].initial_mol(),
        q("0")
    );
    assert_eq!(event.boundaries()["solute"][1].initial_mol(), q("0"));
    assert!(changed.species()[0].top_amount_mol() > 0.0);
    let held = changed.advance(q("10"), &control()).unwrap();
    let state = &held.species()[0];
    let expected = 1.1 - state.wiped_amount_mol();
    // K=1 and equal film/receiver volume: each receives half the live inventory.
    close(state.bulk_amount_mol(), expected / 2.0, 2e-7);
    close(state.top_amount_mol(), expected / 2.0, 2e-7);
    close(state.accounted_amount_mol(), 1.1, 1e-12);
    assert_eq!(
        state.wiped_by_face_mol(),
        before.species()[0].wiped_by_face_mol()
    );
    assert_eq!(
        state.introduced_by_face_mol(),
        before.species()[0].introduced_by_face_mol()
    );
}

#[test]
fn both_face_ratios_use_the_same_previous_envelope_and_no_float_source() {
    let model = problem(vec![species(
        "solute",
        "1",
        partition("0", "10", FilmReservoir::Substrate),
        partition("0", "5", FilmReservoir::ExternalMedium),
    )]);
    let history = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.2"), &control())
        .unwrap();
    let mut changed_conditions = conditions(&model);
    changed_conditions.insert(
        "solute".into(),
        std::array::from_fn(|_| RetainedBoundaryConditions::Partition {
            partition: coefficient("1"),
            transfer_m_s: coefficient("10"),
            source: "independent retained face".into(),
        }),
    );
    let changed = history
        .change_transport(
            q("330"),
            phases(&model, "2", "330", "330", "10"),
            changed_conditions.clone(),
            "both faces".into(),
            "fixed geometry".into(),
        )
        .unwrap();
    unchanged_material(&history, &changed);
    assert_eq!(
        changed
            .active_problem()
            .maximum_concentration_mol_m3("solute"),
        Some(q("10"))
    );
    // A domain valid only up to nine cannot cover the conservative future
    // repartitioning envelope even though current cell concentrations are lower.
    let original = history.clone();
    assert!(
        history
            .change_transport(
                q("330"),
                phases(&model, "2", "330", "330", "9"),
                changed_conditions,
                "insufficient phase domain".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
    assert_eq!(history, original);
}

#[test]
fn phase_checks_include_new_boundary_charges_and_receiver_refills() {
    let model = problem(vec![species("solute", "1", sealed(), sink())]);
    let history = MolarFilmHistory::new(&model)
        .unwrap()
        .change_boundary(
            Face::Top,
            BTreeMap::from([(
                "solute".into(),
                partition("10", "1", FilmReservoir::ExternalMedium),
            )]),
            "new exact receiver charge".into(),
        )
        .unwrap();
    assert_eq!(
        history
            .active_problem()
            .maximum_concentration_mol_m3("solute"),
        Some(q("10"))
    );
    assert!(
        history
            .change_transport(
                q("330"),
                phases(&model, "2", "330", "330", "1"),
                conditions(history.active_problem()),
                "narrow card".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
    let refilled = history
        .exchange_receiver(
            Face::Top,
            q("0.5"),
            BTreeMap::from([("solute".into(), q("10"))]),
            "retained plus fresh moles".into(),
        )
        .unwrap();
    assert_eq!(
        refilled
            .active_problem()
            .maximum_concentration_mol_m3("solute"),
        Some(q("15"))
    );
    assert!(
        refilled
            .change_transport(
                q("330"),
                phases(&model, "2", "330", "330", "14"),
                conditions(refilled.active_problem()),
                "narrow refilled card".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
    let changed = refilled
        .change_transport(
            q("330"),
            phases(&model, "2", "330", "330", "15"),
            conditions(refilled.active_problem()),
            "full refilled domain".into(),
            "fixed geometry".into(),
        )
        .unwrap();
    unchanged_material(&refilled, &changed);
}

#[test]
fn long_refill_history_keeps_a_source_bound_for_later_phases() {
    let model = problem(vec![species(
        "solute",
        "0",
        sealed(),
        partition("1", "2", FilmReservoir::ExternalMedium),
    )]);
    let mut history = MolarFilmHistory::new(&model).unwrap();
    // C' = 3C/4 + 1/2 on the film basis. By step 64 the exact
    // denominator no longer fits, but the fixed point 2 still bounds C'.
    for _ in 0..64 {
        history = history
            .exchange_receiver(
                Face::Top,
                q("1/4"),
                BTreeMap::from([("solute".into(), q("1"))]),
                "declared replacement charge".into(),
            )
            .unwrap();
    }
    assert_eq!(
        history
            .active_problem()
            .maximum_concentration_mol_m3("solute"),
        Some(q("2"))
    );
    assert_eq!(history.problem(), &model);
    assert_eq!(history.attempted_steps(), 0);
    let change = |maximum| {
        history.change_transport(
            q("330"),
            phases(&model, "2", "330", "330", maximum),
            conditions(history.active_problem()),
            "new phase after refills".into(),
            "fixed geometry".into(),
        )
    };
    let original = history.clone();
    assert!(change("1.99").is_err());
    assert_eq!(history, original);
    unchanged_material(&history, &change("2").unwrap());
}

#[test]
fn complete_species_faces_sources_and_applicability_are_required_atomically() {
    let model = problem(vec![
        species("solute", "1", sealed(), sink()),
        species(
            "incoming",
            "0",
            sealed(),
            partition("2", "1", FilmReservoir::ExternalMedium),
        ),
    ]);
    let history = MolarFilmHistory::new(&model).unwrap();
    let original = history.clone();
    let mut incomplete = conditions(&model);
    incomplete.remove("incoming");
    assert!(
        history
            .change_conditions(q("305"), incomplete, "source".into(), "fixed".into())
            .is_err()
    );
    let mut wrong_face = conditions(&model);
    wrong_face.get_mut("solute").unwrap()[0] = RetainedBoundaryConditions::PerfectSink {
        source: "wrong type".into(),
    };
    assert!(
        history
            .change_conditions(q("305"), wrong_face, "source".into(), "fixed".into())
            .is_err()
    );
    let mut missing_phase = phases(&model, "2", "330", "340", "100");
    missing_phase.remove("incoming");
    assert!(
        history
            .change_transport(
                q("330"),
                missing_phase,
                conditions(&model),
                "source".into(),
                "fixed".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_conditions(q("305"), conditions(&model), "".into(), "fixed".into())
            .is_err()
    );
    assert!(
        history
            .change_conditions(q("305"), conditions(&model), "source".into(), "".into())
            .is_err()
    );
    assert!(
        history
            .change_conditions(q("0"), conditions(&model), "source".into(), "fixed".into())
            .is_err()
    );
    assert_eq!(history, original);
    assert!(
        MolarTransportPhase::new(
            diffusion("1", "300", "400", "100"),
            q("2"),
            input_gamma(),
            "out-of-support selection".into()
        )
        .is_err()
    );
    assert!(
        MolarTransportPhase::new(
            diffusion("1", "300", "400", "100"),
            q("1"),
            input("0", "unstable phase"),
            "zero Gamma".into()
        )
        .is_err()
    );
    assert!(
        MolarTransportPhase::new(
            diffusion("1", "300", "400", "100"),
            q("1"),
            input_gamma(),
            "".into()
        )
        .is_err()
    );
}

#[test]
fn phase_events_cannot_reset_attempts_or_bypass_the_event_cap() {
    let model = problem(vec![species("solute", "1", sealed(), sink())]);
    let mut history = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    let attempts = history.attempted_steps();
    for _ in 0..127 {
        history = history
            .change_conditions(
                q("300"),
                conditions(history.active_problem()),
                "retained condition".into(),
                "fixed geometry".into(),
            )
            .unwrap();
    }
    assert_eq!(history.attempted_steps(), attempts);
    assert_eq!(history.events().len(), 128);
    let original = history.clone();
    assert!(
        history
            .change_transport(
                q("330"),
                phases(&model, "2", "330", "340", "1"),
                conditions(history.active_problem()),
                "event 129".into(),
                "fixed geometry".into()
            )
            .is_err()
    );
    assert_eq!(history, original);
}

#[test]
fn phase_changes_keep_preexisting_sink_and_vapour_collection_separate() {
    let mut collected = sink();
    if let MolarBoundary::PerfectSink { initial_mol, .. } = &mut collected {
        *initial_mol = q("3");
    }
    let vapour = MolarBoundary::Evaporating {
        initial_mol: q("2"),
        transfer_m_s: coefficient("4"),
        ambient_concentration_mol_m3: q("0"),
        source: "preexisting vapour collection".into(),
    };
    let model = problem(vec![
        species("solute", "1", sealed(), collected),
        species("solvent", "1", sealed(), vapour),
    ]);
    let before = MolarFilmHistory::new(&model)
        .unwrap()
        .advance(q("0.1"), &control())
        .unwrap();
    let changed = before
        .change_transport(
            q("330"),
            phases(&model, "0", "330", "340", "1"),
            conditions(&model),
            "stopped diffusion".into(),
            "same geometry and collectors".into(),
        )
        .unwrap();
    unchanged_material(&before, &changed);
    let MolarFilmEvent::ConditionsChange(event) = changed.events().last().unwrap() else {
        panic!("phase event")
    };
    assert_eq!(event.boundaries()["solute"][1].initial_mol(), q("3"));
    assert_eq!(event.boundaries()["solvent"][1].initial_mol(), q("2"));
    let held = changed.advance(q("1"), &control()).unwrap();
    assert_eq!(held.species(), before.species());
    close(held.species()[0].accounted_amount_mol(), 4.0, 1e-12);
    close(held.species()[1].accounted_amount_mol(), 3.0, 1e-12);
}

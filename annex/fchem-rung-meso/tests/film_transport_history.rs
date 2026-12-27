//! Independently sourced D phases preserve the actual film and its receivers.
use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, FilmBoundary, FilmEvent, FilmGeometry, FilmHistory, FilmProblem, FilmReservoir,
    FilmSelection, RetainedBoundaryConditions, SelectedCoefficient, TimeControl, TransportPhase,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

fn r(s: &str) -> Rational {
    s.parse().unwrap()
}
fn iv(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(r(lo), r(hi)).unwrap()
}
fn q(value: &str) -> QuantityInput {
    QuantityInput::illustrative(iv(value, value), "SYNTHETIC transport phase control").unwrap()
}
fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(q(value), r(value), "SYNTHETIC selected coefficient".into()).unwrap()
}
fn diffusion(d: &str, tlo: &str, thi: &str, cmax: &str) -> ConstantDiffusion {
    ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .map(|s| AxisId::new(s).unwrap())
                .to_vec(),
        )
        .unwrap(),
        q(d),
        iv(tlo, thi),
        iv("0", cmax),
        "fixed-film".into(),
        "SYNTHETIC independent constant-D card over the stated phase".into(),
    )
    .unwrap()
}
fn phase(d: &str, cmax: &str) -> TransportPhase {
    TransportPhase::new(
        diffusion(d, "320", "340", cmax),
        r(d),
        q("2"),
        "SYNTHETIC explicitly selected warm-phase D and stability".into(),
    )
    .unwrap()
}
fn phases(d: &str, cmax: &str) -> BTreeMap<String, TransportPhase> {
    BTreeMap::from([("one".into(), phase(d, cmax))])
}
fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "SYNTHETIC sealed backing".into(),
    }
}
fn sink() -> FilmBoundary {
    FilmBoundary::PerfectSink {
        reservoir: FilmReservoir::ExternalMedium,
        source: "SYNTHETIC perfect sink".into(),
    }
}
fn receiver() -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: r("1"),
        initial_mass_kg: r("0"),
        partition: coefficient("1"),
        transfer_m_s: coefficient("4"),
        source: "SYNTHETIC empty unit receiver".into(),
    }
}
fn conditions(
    top: RetainedBoundaryConditions,
) -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    BTreeMap::from([(
        "one".into(),
        [
            RetainedBoundaryConditions::Sealed {
                source: "same backing".into(),
            },
            top,
        ],
    )])
}
fn keep_sink() -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    conditions(RetainedBoundaryConditions::PerfectSink {
        source: "same sink".into(),
    })
}
fn keep_receiver(k: &str) -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    conditions(RetainedBoundaryConditions::Partition {
        partition: coefficient(k),
        transfer_m_s: coefficient("4"),
        source: "SYNTHETIC retained receiver coefficients".into(),
    })
}
fn problem(top: FilmBoundary) -> FilmProblem {
    let d = diffusion("1", "290", "310", "100");
    let geometry = FilmGeometry::new(
        r("1"),
        r("1"),
        16,
        r("300"),
        "fixed-film".into(),
        FixedDomain::new(r("1"), iv("1", "1"), r("0"), "SYNTHETIC fixed mesh".into()).unwrap(),
        "SYNTHETIC unit-volume film".into(),
    )
    .unwrap();
    let bin = MobileSpecies::new(
        "one",
        MobileOrigin::Additive,
        iv("1", "1"),
        d,
        "SYNTHETIC one molecular mass bin",
        "SYNTHETIC no reaction or species conversion",
    )
    .unwrap();
    let inventory = MobileSpeciesInventory::new(
        r("100"),
        iv("0", "0"),
        vec![bin],
        "SYNTHETIC original inventory",
    )
    .unwrap();
    FilmProblem::from_inventory(
        &inventory,
        geometry,
        BTreeMap::from([(
            "one".into(),
            FilmSelection {
                profile: BulkProfile::Uniform(r("1")),
                diffusivity_m2_s: r("1"),
                gamma: q("1"),
                substrate: sealed(),
                top,
                source: "SYNTHETIC original selected phase".into(),
            },
        )]),
        vec![],
    )
    .unwrap()
}
fn control() -> TimeControl {
    TimeControl::new(0.001, 0.1, 1e-12, 1e-9, 1e-12, 1e-12, 100_000).unwrap()
}
fn change(
    history: &FilmHistory,
    d: &str,
    faces: BTreeMap<String, [RetainedBoundaryConditions; 2]>,
) -> FilmHistory {
    history
        .change_transport(
            r("330"),
            phases(d, "100"),
            faces,
            "SYNTHETIC new independently sourced transport phase".into(),
            "SYNTHETIC fixed geometry and same physical material state despite imposed temperature"
                .into(),
        )
        .unwrap()
}
fn close(a: &FilmHistory, b: &FilmHistory, tolerance: f64) {
    for (a, b) in a.species()[0]
        .cell_masses_kg()
        .iter()
        .zip(b.species()[0].cell_masses_kg())
    {
        assert!((a - b).abs() < tolerance, "{a} != {b}");
    }
    assert!((a.species()[0].top_mass_kg() - b.species()[0].top_mass_kg()).abs() < tolerance);
}

#[test]
fn two_diffusion_phases_equal_the_independent_integrated_diffusion_time() {
    let problem = problem(sink());
    let initial = FilmHistory::new(&problem).unwrap();
    let first = initial.advance(r("1/20"), &control()).unwrap();
    // D1*t1 + D2*t2 = 1/20 + 4*(3/80) = 1/5. Same linear generator.
    let second = change(&first, "4", keep_sink())
        .advance(r("3/80"), &control())
        .unwrap();
    let reference = initial.advance(r("1/5"), &control()).unwrap();
    close(&second, &reference, 2e-7);
    assert_eq!(second.elapsed_s(), r("7/80"));
    assert!(second.species()[0].mass_balance_relative_error() < 1e-12);
}

#[test]
fn new_domain_can_cover_a_temperature_where_old_d_is_inapplicable_without_resetting_state() {
    let first = FilmHistory::new(&problem(sink()))
        .unwrap()
        .advance(r("1/20"), &control())
        .unwrap();
    assert!(
        first
            .change_conditions(
                r("330"),
                keep_sink(),
                "new T".into(),
                "same geometry".into()
            )
            .is_err()
    );
    let next = change(&first, "4", keep_sink());
    assert_eq!(first.species(), next.species());
    assert_eq!(first.elapsed_s(), next.elapsed_s());
    assert_eq!(first.attempted_steps(), next.attempted_steps());
    assert_eq!(first.problem(), next.problem());
    assert_eq!(
        next.active_problem().species()[0]
            .selection()
            .diffusivity_m2_s,
        r("4")
    );
    assert_eq!(next.active_problem().selections()["one"].gamma, q("2"));
    let FilmEvent::ConditionsChange(event) = next.events().last().unwrap() else {
        panic!("missing phase receipt")
    };
    assert_eq!(
        event.previous_transport().unwrap()["one"].diffusivity_m2_s(),
        r("1")
    );
    assert_eq!(event.transport().unwrap()["one"].diffusivity_m2_s(), r("4"));
    assert_eq!(event.previous_temperature_k(), r("300"));
    assert_eq!(event.temperature_k(), r("330"));
}

#[test]
fn zero_diffusion_hold_freezes_the_profile_then_resumes_from_that_same_profile() {
    let first = FilmHistory::new(&problem(sink()))
        .unwrap()
        .advance(r("1/20"), &control())
        .unwrap();
    let paused = change(&first, "0", keep_sink())
        .advance(r("1/5"), &control())
        .unwrap();
    assert_eq!(paused.species(), first.species());
    let resumed = change(&paused, "4", keep_sink())
        .advance(r("3/80"), &control())
        .unwrap();
    let direct = change(&first, "4", keep_sink())
        .advance(r("3/80"), &control())
        .unwrap();
    close(&resumed, &direct, 1e-12);
    assert_eq!(
        resumed.elapsed_s().checked_sub(direct.elapsed_s()).unwrap(),
        r("1/5")
    );
}

#[test]
fn new_d_changes_relaxation_speed_but_not_partition_equilibrium_or_total_mass() {
    let first = FilmHistory::new(&problem(receiver()))
        .unwrap()
        .advance(r("1/100"), &control())
        .unwrap();
    let fast = change(&first, "4", keep_receiver("1"))
        .advance(r("1/10"), &control())
        .unwrap();
    let slow = change(&first, "1/4", keep_receiver("1"))
        .advance(r("1/10"), &control())
        .unwrap();
    assert!(fast.species()[0].top_mass_kg() > slow.species()[0].top_mass_kg());
    for value in [fast, slow] {
        let final_state = value.advance(r("20"), &control()).unwrap();
        assert!((final_state.species()[0].top_mass_kg() - 0.5).abs() < 2e-7);
        assert!((final_state.species()[0].accounted_mass_kg() - 1.0).abs() < 1e-12);
        assert_eq!(final_state.species()[0].introduced_mass_kg(), 0.0);
        assert_eq!(final_state.species()[0].retired_mass_kg(), 0.0);
    }
}

#[test]
fn new_transport_must_cover_both_retained_partition_envelopes_and_every_species() {
    let history = FilmHistory::new(&problem(receiver()))
        .unwrap()
        .advance(r("1"), &control())
        .unwrap();
    let original = history.clone();
    // Original maximum c=1, K changes 1→1/4, requiring new c support through4.
    assert!(
        history
            .change_transport(
                r("330"),
                phases("4", "2"),
                keep_receiver("1/4"),
                "SYNTHETIC short domain".into(),
                "same geometry".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_transport(
                r("330"),
                BTreeMap::new(),
                keep_receiver("1"),
                "SYNTHETIC incomplete map".into(),
                "same geometry".into()
            )
            .is_err()
    );
    let mut unknown = phases("4", "100");
    unknown.insert("unknown".into(), phase("4", "100"));
    assert!(
        history
            .change_transport(
                r("330"),
                unknown,
                keep_receiver("1"),
                "SYNTHETIC extra ID".into(),
                "same geometry".into()
            )
            .is_err()
    );
    assert_eq!(history, original);
}

#[test]
fn phase_support_selection_stability_state_and_required_sources_are_enforced() {
    let d = diffusion("4", "320", "340", "100");
    assert!(TransportPhase::new(d.clone(), r("3"), q("1"), "outside D".into()).is_err());
    assert!(TransportPhase::new(d.clone(), r("4"), q("0"), "spinodal".into()).is_err());
    assert!(
        TransportPhase::new(
            d.clone(),
            r("4"),
            QuantityInput::command(r("1")),
            "unstated Gamma".into()
        )
        .is_err()
    );
    assert!(TransportPhase::new(d, r("4"), q("1"), "".into()).is_err());
    let history = FilmHistory::new(&problem(sink())).unwrap();
    assert!(
        history
            .change_transport(
                r("350"),
                phases("4", "100"),
                keep_sink(),
                "outside T".into(),
                "same geometry".into()
            )
            .is_err()
    );
    assert!(
        history
            .change_transport(
                r("330"),
                phases("4", "100"),
                keep_sink(),
                "source".into(),
                "".into()
            )
            .is_err()
    );
}

#[test]
fn transport_epoch_splits_only_when_dimensionless_boundary_operator_changes() {
    let adaptive = TimeControl::new(1.0e-5, 1.0, 1.0e-12, 1.0e-6, 1.0e-12, 1.0e-12, 100_000)
        .unwrap();

    // Witness 1d: dropping D (1 -> 1/100) at fixed Evaporating h = 1/2 raises Biot number
    // h*L/D from 0.5 to 50 and forms a sub-cell skin during t2 = 1/10 s (D2*t2 = 1/1000).
    let evap_problem = |cells| {
        let d = diffusion("1", "290", "310", "100");
        let geometry = FilmGeometry::new(
            r("1"),
            r("1"),
            cells,
            r("300"),
            "fixed-film".into(),
            FixedDomain::new(r("1"), iv("1", "1"), r("0"), "SYNTHETIC fixed mesh".into()).unwrap(),
            "SYNTHETIC unit-volume film".into(),
        )
        .unwrap();
        let bin = MobileSpecies::new(
            "one",
            MobileOrigin::Additive,
            iv("1", "1"),
            d,
            "SYNTHETIC one molecular mass bin",
            "SYNTHETIC no reaction or species conversion",
        )
        .unwrap();
        let inventory = MobileSpeciesInventory::new(
            r("100"),
            iv("0", "0"),
            vec![bin],
            "SYNTHETIC original inventory",
        )
        .unwrap();
        FilmProblem::from_inventory(
            &inventory,
            geometry,
            BTreeMap::from([(
                "one".into(),
                FilmSelection {
                    profile: BulkProfile::Uniform(r("1")),
                    diffusivity_m2_s: r("1"),
                    gamma: q("1"),
                    substrate: sealed(),
                    top: FilmBoundary::Evaporating {
                        transfer_m_s: coefficient("1/2"),
                        ambient_concentration_kg_m3: r("0"),
                        source: "SYNTHETIC moderate evaporation".into(),
                    },
                    source: "SYNTHETIC original selected phase".into(),
                },
            )]),
            vec![],
        )
        .unwrap()
    };
    let keep_evap = conditions(RetainedBoundaryConditions::Evaporating {
        transfer_m_s: coefficient("1/2"),
        source: "SYNTHETIC unchanged h at lowered D".into(),
    });
    let stage1 = FilmHistory::new(&evap_problem(4))
        .unwrap()
        .advance(r("4"), &adaptive)
        .unwrap();
    assert!(stage1.grid_resolved());
    let cooled = change(&stage1, "1/100", keep_evap.clone());
    assert_eq!(cooled.species(), stage1.species());
    let stage2 = cooled.advance(r("1/10"), &adaptive).unwrap();
    let grid = stage2.species()[0].grid_error();
    assert!(grid.relative_transfer_error() <= 0.01);
    assert!(!stage2.grid_resolved());
    assert!(
        (grid.diffusion_length_cells().unwrap() - 0.001_f64.sqrt() / 0.25).abs() < 1.0e-12
    );
    let rec = grid.recommended_cells().unwrap();
    assert_eq!(rec, 95);

    let fine1 = FilmHistory::new(&evap_problem(rec))
        .unwrap()
        .advance(r("4"), &adaptive)
        .unwrap();
    let fine2 = change(&fine1, "1/100", keep_evap)
        .advance(r("1/10"), &adaptive)
        .unwrap();
    assert!(fine2.grid_resolved());
    let coarse_dq2 = stage2.species()[0].top_mass_kg() - stage1.species()[0].top_mass_kg();
    let fine_dq2 = fine2.species()[0].top_mass_kg() - fine1.species()[0].top_mass_kg();
    assert!((fine_dq2 - coarse_dq2).abs() / fine_dq2 > 0.5);
    assert!(fine2.max_mass_balance_relative_error() <= 1.0e-12);

    // Pure D change under Sealed + PerfectSink is an exact tau = integral(D dt) rescaling:
    // two halves of D*t = 1/32 each (len = 2.83 < 3) combine into tau = 1/16 (len = 4.0 >= 3).
    let p_sink = problem(sink());
    let sink_direct = FilmHistory::new(&p_sink)
        .unwrap()
        .advance(r("1/16"), &control())
        .unwrap();
    let sink_part1 = FilmHistory::new(&p_sink)
        .unwrap()
        .advance(r("1/32"), &control())
        .unwrap();
    assert!(!sink_part1.grid_resolved());
    let sink_combined = change(&sink_part1, "4", keep_sink())
        .advance(r("1/128"), &control())
        .unwrap();
    assert!(sink_combined.grid_resolved());
    assert!(
        (sink_combined.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );
    close(&sink_combined, &sink_direct, 2e-7);

    // Proportional (D, h) scaling preserving h/D = 4 and K = 1 also preserves one epoch.
    let p_recv = problem(receiver());
    let recv_direct = FilmHistory::new(&p_recv)
        .unwrap()
        .advance(r("1/16"), &control())
        .unwrap();
    let recv_part1 = FilmHistory::new(&p_recv)
        .unwrap()
        .advance(r("1/32"), &control())
        .unwrap();
    assert!(!recv_part1.grid_resolved());
    let scaled_faces = conditions(RetainedBoundaryConditions::Partition {
        partition: coefficient("1"),
        transfer_m_s: coefficient("16"),
        source: "SYNTHETIC h scaled proportionally with D so h/D is unchanged".into(),
    });
    let recv_scaled = change(&recv_part1, "4", scaled_faces)
        .advance(r("1/128"), &control())
        .unwrap();
    assert!(recv_scaled.grid_resolved());
    assert!(
        (recv_scaled.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );
    close(&recv_scaled, &recv_direct, 2e-7);

    // Zero-D freeze & resume on Partition: resuming with identical (K, h/D) continues the epoch,
    // whereas changing K across the freeze starts a fresh epoch when diffusion resumes.
    let frozen_same = change(&recv_part1, "0", keep_receiver("1"))
        .advance(r("1"), &control())
        .unwrap();
    assert_eq!(frozen_same.species(), recv_part1.species());
    let resumed_same = change(&frozen_same, "1", keep_receiver("1"))
        .advance(r("1/32"), &control())
        .unwrap();
    assert!(resumed_same.grid_resolved());
    assert!(
        (resumed_same.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );
    close(&resumed_same, &recv_direct, 2e-7);

    let resolved1 = FilmHistory::new(&p_recv)
        .unwrap()
        .advance(r("1/4"), &control())
        .unwrap();
    assert!(resolved1.grid_resolved());
    let frozen_new_k = change(&resolved1, "0", keep_receiver("10"))
        .advance(r("1"), &control())
        .unwrap();
    assert_eq!(frozen_new_k.species(), resolved1.species());
    let resumed_new_k = change(&frozen_new_k, "1", keep_receiver("10"))
        .advance(r("1/4096"), &adaptive)
        .unwrap();
    assert!(!resumed_new_k.grid_resolved());
    assert!(
        (resumed_new_k.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 0.25)
            .abs()
            < 1.0e-12
    );
    assert!(resumed_new_k.max_mass_balance_relative_error() <= 1.0e-12);
}

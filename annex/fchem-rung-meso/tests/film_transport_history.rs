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

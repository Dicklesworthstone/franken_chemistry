//! Retained contacts repartition after declared condition changes without creating mass.

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, FilmBoundary, FilmEvent, FilmGeometry, FilmHistory, FilmProblem, FilmReservoir,
    FilmSelection, RetainedBoundaryConditions, SelectedCoefficient, TimeControl,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

const FIXED_GEOMETRY: &str =
    "synthetic prescribed temperature cycle with no thermal expansion, swelling or advection";

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn input(value: &str) -> QuantityInput {
    QuantityInput::illustrative(interval(value, value), "declared condition-control input").unwrap()
}

fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        input(value),
        q(value),
        "explicit coefficient realization".into(),
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "original impermeable substrate face".into(),
    }
}

fn receiver(mass: &str) -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: q("1"),
        initial_mass_kg: q(mass),
        partition: coefficient("1"),
        transfer_m_s: coefficient("4"),
        source: "original finite contacting medium with explicit charge".into(),
    }
}

fn problem(
    rows: Vec<(&str, &str, FilmBoundary, FilmBoundary)>,
    concentration_max: &str,
) -> FilmProblem {
    let diffusion = ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .map(|axis| AxisId::new(axis).unwrap())
                .to_vec(),
        )
        .unwrap(),
        input("1"),
        interval("290", "310"),
        interval("0", concentration_max),
        "fixed-film".into(),
        "constant mutual D over the complete declared T/c/state region".into(),
    )
    .unwrap();
    let geometry = FilmGeometry::new(
        q("1"),
        q("1"),
        4,
        q("300"),
        "fixed-film".into(),
        FixedDomain::new(q("1"), interval("1", "1"), q("0"), FIXED_GEOMETRY.into()).unwrap(),
        "original unit-volume four-cell fixed geometry".into(),
    )
    .unwrap();
    let mut bins = Vec::new();
    let mut selections = BTreeMap::new();
    for (id, mass, substrate, top) in rows {
        bins.push(
            MobileSpecies::new(
                id,
                MobileOrigin::Additive,
                interval(mass, mass),
                diffusion.clone(),
                "named nonreacting condition-control species",
                "no reaction, binding or species creation during the temperature cycle",
            )
            .unwrap(),
        );
        selections.insert(
            id.into(),
            FilmSelection {
                profile: BulkProfile::Uniform(q(mass)),
                diffusivity_m2_s: q("1"),
                gamma: input("1"),
                substrate,
                top,
                source: "original fixed transport realization".into(),
            },
        );
    }
    let inventory = MobileSpeciesInventory::new(
        q("100"),
        interval("0", "0"),
        bins,
        "original condition-control inventory",
    )
    .unwrap();
    FilmProblem::from_inventory(&inventory, geometry, selections, vec![]).unwrap()
}

fn equilibrium_problem(concentration_max: &str) -> FilmProblem {
    problem(
        vec![("a", "0.5", sealed(), receiver("0.5"))],
        concentration_max,
    )
}

fn conditions(k: &str) -> [RetainedBoundaryConditions; 2] {
    [
        RetainedBoundaryConditions::Sealed {
            source: "retained impermeable substrate at the new condition".into(),
        },
        RetainedBoundaryConditions::Partition {
            partition: coefficient(k),
            transfer_m_s: coefficient("4"),
            source: "sourced partition and transfer coefficients at the new condition".into(),
        },
    ]
}

fn one_conditions(k: &str) -> BTreeMap<String, [RetainedBoundaryConditions; 2]> {
    BTreeMap::from([("a".into(), conditions(k))])
}

fn boundary_pairs(history: &FilmHistory) -> BTreeMap<String, [FilmBoundary; 2]> {
    history
        .active_problem()
        .species()
        .iter()
        .map(|species| {
            (
                species.id().to_owned(),
                [
                    species.selection().substrate.clone(),
                    species.selection().top.clone(),
                ],
            )
        })
        .collect()
}

fn control() -> TimeControl {
    TimeControl::new(1.0 / 64.0, 1.0 / 64.0, 1.0e-12, 1.0, 1.0, 1.0e-12, 100_000).unwrap()
}

fn assert_instantaneous_retention(before: &FilmHistory, after: &FilmHistory) {
    assert_eq!(after.species(), before.species());
    assert_eq!(after.elapsed_s(), before.elapsed_s());
    assert_eq!(after.attempted_steps(), before.attempted_steps());
    assert_eq!(after.problem(), before.problem());
    assert_eq!(&after.events()[..before.events().len()], before.events());
    assert_eq!(after.events().len(), before.events().len() + 1);
    assert_eq!(
        after.max_mass_balance_relative_error(),
        before.max_mass_balance_relative_error()
    );
    assert_eq!(
        after.max_node_balance_relative_error(),
        before.max_node_balance_relative_error()
    );
}

fn assert_closed(history: &FilmHistory) {
    assert!(!history.admitted());
    assert!(history.max_mass_balance_relative_error() <= 1.0e-12);
    assert!(history.max_node_balance_relative_error() <= 1.0e-12);
    for species in history.species() {
        let expected = species.expected_accounted_mass_kg();
        assert!(species.mass_balance_relative_error() <= 1.0e-12);
        assert!((species.accounted_mass_kg() - expected).abs() <= 1.0e-12 * expected.max(1.0));
        assert!(
            species
                .cell_masses_kg()
                .iter()
                .all(|mass| mass.is_finite() && *mass >= 0.0)
        );
        assert!(species.substrate_mass_kg() >= 0.0 && species.top_mass_kg() >= 0.0);
    }
}

fn assert_equilibrium(history: &FilmHistory, film: f64, receiver: f64) {
    let species = &history.species()[0];
    assert!((species.cell_masses_kg().iter().sum::<f64>() - film).abs() < 1.0e-8);
    assert!((species.top_mass_kg() - receiver).abs() < 1.0e-8);
    for cell in species.cell_masses_kg() {
        assert!((*cell - film / 4.0).abs() < 1.0e-8);
    }
    assert_eq!(species.substrate_mass_kg(), 0.0);
    assert_eq!(species.initial_accounted_mass_kg(), 1.0);
    assert_eq!(species.wiped_mass_kg(), 0.0);
    assert_eq!(species.retired_mass_kg(), 0.0);
    assert_eq!(species.introduced_mass_kg(), 0.0);
    assert_closed(history);
}

#[test]
fn a_closed_contact_repartitions_and_returns_without_resetting_any_mass() {
    let original_problem = equilibrium_problem("10");
    let initial = FilmHistory::new(&original_problem).unwrap();
    assert_equilibrium(&initial, 0.5, 0.5);
    let hot = initial
        .change_conditions(
            q("310"),
            one_conditions("4"),
            "declared hot-state partition K=4".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&initial, &hot);
    assert_eq!(hot.active_problem().geometry().temperature_k(), q("310"));
    let FilmEvent::ConditionsChange(receipt) = hot.events().last().unwrap() else {
        panic!("missing conditions-change receipt")
    };
    assert_eq!(receipt.time_s(), q("0"));
    assert_eq!(receipt.previous_temperature_k(), q("300"));
    assert_eq!(receipt.temperature_k(), q("310"));
    assert_eq!(receipt.source(), "declared hot-state partition K=4");
    assert_eq!(receipt.fixed_geometry_premise(), FIXED_GEOMETRY);
    assert_eq!(receipt.previous_boundaries(), &boundary_pairs(&initial));
    assert_eq!(receipt.boundaries(), &boundary_pairs(&hot));
    let before_geometry = original_problem.geometry();
    let after_geometry = hot.active_problem().geometry();
    assert_eq!(after_geometry.area_m2(), before_geometry.area_m2());
    assert_eq!(after_geometry.thickness_m(), before_geometry.thickness_m());
    assert_eq!(after_geometry.cells(), before_geometry.cells());
    assert_eq!(after_geometry.state(), before_geometry.state());
    assert_eq!(after_geometry.kinematics(), before_geometry.kinematics());
    assert_eq!(after_geometry.source(), before_geometry.source());
    let original_species = &original_problem.species()[0];
    let active_species = &hot.active_problem().species()[0];
    assert_eq!(active_species.diffusion(), original_species.diffusion());
    assert_eq!(
        active_species.selection().gamma,
        original_species.selection().gamma
    );
    assert_eq!(
        active_species.selection().diffusivity_m2_s,
        original_species.selection().diffusivity_m2_s
    );
    assert_eq!(
        active_species.selection().source,
        original_species.selection().source
    );
    let FilmBoundary::Partition {
        reservoir,
        volume_m3,
        initial_mass_kg,
        partition,
        ..
    } = &active_species.selection().top
    else {
        panic!("contact type changed")
    };
    assert_eq!(*reservoir, FilmReservoir::ExternalMedium);
    assert_eq!(*volume_m3, q("1"));
    assert_eq!(*initial_mass_kg, q("0.5"));
    assert_eq!(partition, &coefficient("4"));

    // Independent equilibrium: M = c_f V_f + K c_f V_r, with M=V_f=V_r=1.
    // Hence K=4 gives c_f=1/5 and receiver mass=4/5.
    let hot_equilibrium = hot.advance(q("32"), &control()).unwrap();
    assert_equilibrium(&hot_equilibrium, 0.2, 0.8);
    let cooled = hot_equilibrium
        .change_conditions(
            q("300"),
            one_conditions("1"),
            "declared return to original temperature and partition".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&hot_equilibrium, &cooled);
    assert_eq!(cooled.elapsed_s(), q("32"));
    let returned = cooled.advance(q("32"), &control()).unwrap();
    assert_equilibrium(&returned, 0.5, 0.5);
    assert_eq!(returned.elapsed_s(), q("64"));
    assert_eq!(returned.problem(), &original_problem);
    assert_eq!(
        returned.active_problem().geometry().temperature_k(),
        q("300")
    );
    assert!(returned.species()[0].face_net_transfers_kg()[1].abs() < 1.0e-8);
}

#[test]
fn temperature_endpoints_and_the_full_conservative_concentration_domain_are_checked() {
    let original = FilmHistory::new(&equilibrium_problem("10")).unwrap();
    for endpoint in ["290", "310"] {
        let changed = original
            .change_conditions(
                q(endpoint),
                one_conditions("1"),
                "valid endpoint".into(),
                FIXED_GEOMETRY.into(),
            )
            .unwrap();
        assert_instantaneous_retention(&original, &changed);
        assert_eq!(
            changed.active_problem().geometry().temperature_k(),
            q(endpoint)
        );
    }
    for outside in ["289.999", "310.001", "0"] {
        assert!(
            original
                .change_conditions(
                    q(outside),
                    one_conditions("1"),
                    "outside T support".into(),
                    FIXED_GEOMETRY.into()
                )
                .is_err()
        );
        assert_eq!(original.events().len(), 0);
        assert_eq!(
            original.active_problem().geometry().temperature_k(),
            q("300")
        );
    }
    let narrow = FilmHistory::new(&equilibrium_problem("1")).unwrap();
    assert!(
        narrow
            .change_conditions(
                q("300"),
                one_conditions("1/4"),
                "K change exceeds concentration support".into(),
                FIXED_GEOMETRY.into()
            )
            .is_err()
    );
    let raised_k = narrow
        .change_conditions(
            q("305"),
            one_conditions("4"),
            "supported larger K".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    // The exact retained envelope is 0.5 * (4/1) = 2 on returning K to 1.
    // The provider covers only [0,1]; unchanged instantaneous masses do not
    // license narrowing a sourced trajectory envelope to a numerical point.
    let before = raised_k.clone();
    assert!(
        raised_k
            .change_conditions(
                q("300"),
                one_conditions("1"),
                "unsupported return envelope".into(),
                FIXED_GEOMETRY.into()
            )
            .is_err()
    );
    assert_eq!(raised_k, before);
    assert_closed(&raised_k);
}

#[test]
fn species_coverage_contact_variants_and_required_premises_refuse_atomically() {
    let original_problem = problem(
        vec![
            ("a", "0.5", sealed(), receiver("0.5")),
            ("b", "0.5", sealed(), receiver("0.5")),
        ],
        "10",
    );
    let history = FilmHistory::new(&original_problem).unwrap();
    let before = history.clone();
    let valid = BTreeMap::from([("a".into(), conditions("2")), ("b".into(), conditions("2"))]);
    for invalid in [
        BTreeMap::new(),
        one_conditions("2"),
        BTreeMap::from([
            ("a".into(), conditions("2")),
            ("unknown".into(), conditions("2")),
        ]),
        BTreeMap::from([
            ("a".into(), conditions("2")),
            ("b".into(), conditions("2")),
            ("unknown".into(), conditions("2")),
        ]),
    ] {
        assert!(
            history
                .change_conditions(
                    q("305"),
                    invalid,
                    "invalid coverage".into(),
                    FIXED_GEOMETRY.into()
                )
                .is_err()
        );
        assert_eq!(history, before);
    }
    let mut wrong_substrate = valid.clone();
    wrong_substrate.get_mut("b").unwrap()[0] = RetainedBoundaryConditions::PerfectSink {
        source: "would replace a sealed contact".into(),
    };
    let mut wrong_top = valid.clone();
    wrong_top.get_mut("b").unwrap()[1] = RetainedBoundaryConditions::Evaporating {
        transfer_m_s: coefficient("4"),
        source: "would replace a finite receiver".into(),
    };
    let mut missing_boundary_source = valid.clone();
    missing_boundary_source.get_mut("b").unwrap()[0] = RetainedBoundaryConditions::Sealed {
        source: String::new(),
    };
    for invalid in [wrong_substrate, wrong_top, missing_boundary_source] {
        assert!(
            history
                .change_conditions(
                    q("305"),
                    invalid,
                    "invalid retained contact".into(),
                    FIXED_GEOMETRY.into()
                )
                .is_err()
        );
        assert_eq!(history, before);
    }
    for (source, fixed_geometry) in [
        ("", FIXED_GEOMETRY),
        ("declared new conditions", ""),
        ("bad\nsource", FIXED_GEOMETRY),
    ] {
        assert!(
            history
                .change_conditions(
                    q("305"),
                    valid.clone(),
                    source.into(),
                    fixed_geometry.into()
                )
                .is_err()
        );
        assert_eq!(history, before);
    }
    assert_closed(&history);
}

#[test]
fn a_conditions_change_preserves_prior_wipes_retirements_refills_and_transport() {
    let history = FilmHistory::new(&equilibrium_problem("10"))
        .unwrap()
        .change_boundary(
            Face::Top,
            BTreeMap::from([("a".into(), receiver("2"))]),
            "earlier loaded receiver replacement".into(),
        )
        .unwrap()
        .advance(q("0.25"), &control())
        .unwrap()
        .replace_receiver(Face::Top, q("0.5"), "earlier partial clean renewal".into())
        .unwrap();
    assert!(history.species()[0].wiped_mass_kg() > 0.0);
    assert_eq!(history.species()[0].retired_mass_kg(), 0.5);
    assert_eq!(history.species()[0].introduced_mass_kg(), 2.0);
    assert!(history.species()[0].face_net_transfers_kg()[1] < 0.0);
    let changed = history
        .change_conditions(
            q("305"),
            one_conditions("2"),
            "new coefficients on the same remaining carrier".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&history, &changed);
    let continued = changed.advance(q("0.25"), &control()).unwrap();
    assert_eq!(
        continued.species()[0].wiped_by_face_kg(),
        history.species()[0].wiped_by_face_kg()
    );
    assert_eq!(
        continued.species()[0].retired_by_face_kg(),
        history.species()[0].retired_by_face_kg()
    );
    assert_eq!(
        continued.species()[0].introduced_by_face_kg(),
        history.species()[0].introduced_by_face_kg()
    );
    assert_eq!(continued.elapsed_s(), q("0.5"));
    assert_closed(&continued);
}

#[test]
fn retained_sink_and_evaporation_conditions_keep_collected_material_in_place() {
    let original_problem = problem(
        vec![(
            "a",
            "1",
            FilmBoundary::PerfectSink {
                reservoir: FilmReservoir::Substrate,
                source: "original absorbing substrate".into(),
            },
            FilmBoundary::Evaporating {
                transfer_m_s: coefficient("4"),
                ambient_concentration_kg_m3: q("0"),
                source: "original evaporation into zero ambient".into(),
            },
        )],
        "10",
    );
    let exposed = FilmHistory::new(&original_problem)
        .unwrap()
        .advance(q("0.125"), &control())
        .unwrap();
    assert!(exposed.species()[0].substrate_mass_kg() > 0.0);
    assert!(exposed.species()[0].top_mass_kg() > 0.0);
    let changed = exposed
        .change_conditions(
            q("305"),
            BTreeMap::from([(
                "a".into(),
                [
                    RetainedBoundaryConditions::PerfectSink {
                        source: "retained absorbing substrate at new temperature".into(),
                    },
                    RetainedBoundaryConditions::Evaporating {
                        transfer_m_s: coefficient("2"),
                        source: "sourced revised film-side evaporation coefficient".into(),
                    },
                ],
            )]),
            "changed exposure conditions without opening either collector".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&exposed, &changed);
    let FilmBoundary::Evaporating {
        transfer_m_s,
        ambient_concentration_kg_m3,
        ..
    } = &changed.active_problem().species()[0].selection().top
    else {
        panic!("evaporation type changed")
    };
    assert_eq!(transfer_m_s, &coefficient("2"));
    assert_eq!(*ambient_concentration_kg_m3, q("0"));
    assert_eq!(
        changed.active_problem().species()[0]
            .selection()
            .substrate
            .reservoir(),
        Some(FilmReservoir::Substrate)
    );
    let continued = changed.advance(q("0.125"), &control()).unwrap();
    assert!(continued.species()[0].substrate_mass_kg() > exposed.species()[0].substrate_mass_kg());
    assert!(continued.species()[0].top_mass_kg() > exposed.species()[0].top_mass_kg());
    assert_eq!(continued.species()[0].retired_mass_kg(), 0.0);
    assert_eq!(continued.species()[0].introduced_mass_kg(), 0.0);
    assert_eq!(continued.species()[0].wiped_mass_kg(), 0.0);
    assert_closed(&continued);
}

fn problem_with_cells(
    cells: usize,
    rows: Vec<(&str, &str, FilmBoundary, FilmBoundary)>,
    concentration_max: &str,
) -> FilmProblem {
    let diffusion = ConstantDiffusion::new(
        DiffusionSpec::new(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
            ["T", "c", "state"]
                .map(|axis| AxisId::new(axis).unwrap())
                .to_vec(),
        )
        .unwrap(),
        input("1"),
        interval("290", "310"),
        interval("0", concentration_max),
        "fixed-film".into(),
        "constant mutual D over the complete declared T/c/state region".into(),
    )
    .unwrap();
    let geometry = FilmGeometry::new(
        q("1"),
        q("1"),
        cells,
        q("300"),
        "fixed-film".into(),
        FixedDomain::new(q("1"), interval("1", "1"), q("0"), FIXED_GEOMETRY.into()).unwrap(),
        "unit-volume fixed geometry with explicit cell count".into(),
    )
    .unwrap();
    let mut bins = Vec::new();
    let mut selections = BTreeMap::new();
    for (id, mass, substrate, top) in rows {
        bins.push(
            MobileSpecies::new(
                id,
                MobileOrigin::Additive,
                interval(mass, mass),
                diffusion.clone(),
                "named nonreacting condition-control species",
                "no reaction, binding or species creation during the temperature cycle",
            )
            .unwrap(),
        );
        selections.insert(
            id.into(),
            FilmSelection {
                profile: BulkProfile::Uniform(q(mass)),
                diffusivity_m2_s: q("1"),
                gamma: input("1"),
                substrate,
                top,
                source: "original fixed transport realization".into(),
            },
        );
    }
    let inventory = MobileSpeciesInventory::new(
        q("100"),
        interval("0", "0"),
        bins,
        "original condition-control inventory",
    )
    .unwrap();
    FilmProblem::from_inventory(&inventory, geometry, selections, vec![]).unwrap()
}

fn adaptive_control() -> TimeControl {
    TimeControl::new(1.0e-5, 1.0, 1.0e-12, 1.0e-6, 1.0e-12, 1.0e-12, 100_000).unwrap()
}

#[test]
fn condition_changes_that_alter_partition_or_transfer_rate_start_a_new_grid_epoch() {
    let adaptive = adaptive_control();

    // Witness 1: resolved Stage 1 (K=1, h=100, t1=4 -> len=8 cells), then K jumps 1->10
    // for a brief t2=1/1024 s (len=0.125 cells on N=4). Cumulative relative_transfer_error
    // is diluted below 1% (~0.67%) even though coarse Stage 2 transfer is ~74% too low.
    let k_problem = |cells| {
        problem_with_cells(
            cells,
            vec![(
                "a",
                "1",
                sealed(),
                FilmBoundary::Partition {
                    reservoir: FilmReservoir::ExternalMedium,
                    volume_m3: q("1"),
                    initial_mass_kg: q("0"),
                    partition: coefficient("1"),
                    transfer_m_s: coefficient("100"),
                    source: "fast-exchange finite receiver".into(),
                },
            )],
            "100",
        )
    };
    let jump_k = BTreeMap::from([(
        "a".into(),
        [
            RetainedBoundaryConditions::Sealed {
                source: "retained impermeable substrate".into(),
            },
            RetainedBoundaryConditions::Partition {
                partition: coefficient("10"),
                transfer_m_s: coefficient("100"),
                source: "jumped partition K=10 at unchanged transfer rate".into(),
            },
        ],
    )]);
    let stage1 = FilmHistory::new(&k_problem(4))
        .unwrap()
        .advance(q("4"), &adaptive)
        .unwrap();
    assert!(stage1.grid_resolved());
    let changed = stage1
        .change_conditions(
            q("310"),
            jump_k.clone(),
            "partition jump K=1->10".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&stage1, &changed);
    let stage2 = changed.advance(q("1/1024"), &adaptive).unwrap();
    let grid = stage2.species()[0].grid_error();
    assert!(
        grid.relative_transfer_error() <= 0.01,
        "cumulative dilution premise: got {}",
        grid.relative_transfer_error()
    );
    assert!(!stage2.grid_resolved());
    assert!(!grid.resolved());
    assert!((grid.diffusion_length_cells().unwrap() - 0.125).abs() < 1.0e-12);
    let rec = grid.recommended_cells().unwrap();
    assert_eq!(rec, 96);

    let fine1 = FilmHistory::new(&k_problem(rec))
        .unwrap()
        .advance(q("4"), &adaptive)
        .unwrap();
    let fine2 = fine1
        .change_conditions(
            q("310"),
            jump_k,
            "partition jump K=1->10 on recommended mesh".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap()
        .advance(q("1/1024"), &adaptive)
        .unwrap();
    assert!(fine2.grid_resolved());
    assert_eq!(fine2.species()[0].grid_error().recommended_cells(), None);
    assert!(
        (fine2.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 3.0)
            .abs()
            < 1.0e-12
    );
    let coarse_dq2 = stage2.species()[0].top_mass_kg() - stage1.species()[0].top_mass_kg();
    let fine_dq2 = fine2.species()[0].top_mass_kg() - fine1.species()[0].top_mass_kg();
    assert!((fine_dq2 - coarse_dq2).abs() / fine_dq2 > 0.5);
    assert_closed(&stage2);
    assert_closed(&fine2);

    // Witness 1c: Evaporating boundary where only h jumps (1/20 -> 100) after resolved Stage 1.
    let evap_problem = |cells| {
        problem_with_cells(
            cells,
            vec![(
                "a",
                "1",
                sealed(),
                FilmBoundary::Evaporating {
                    transfer_m_s: coefficient("1/20"),
                    ambient_concentration_kg_m3: q("0"),
                    source: "slow surface-limited evaporation".into(),
                },
            )],
            "100",
        )
    };
    let jump_h = BTreeMap::from([(
        "a".into(),
        [
            RetainedBoundaryConditions::Sealed {
                source: "retained impermeable substrate".into(),
            },
            RetainedBoundaryConditions::Evaporating {
                transfer_m_s: coefficient("100"),
                source: "fast diffusion-limited evaporation".into(),
            },
        ],
    )]);
    let evap1 = FilmHistory::new(&evap_problem(4))
        .unwrap()
        .advance(q("16"), &adaptive)
        .unwrap();
    assert!(evap1.grid_resolved());
    let evap_changed = evap1
        .change_conditions(
            q("310"),
            jump_h.clone(),
            "evaporation h jump".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&evap1, &evap_changed);
    let evap2 = evap_changed.advance(q("1/1024"), &adaptive).unwrap();
    let evap_grid = evap2.species()[0].grid_error();
    assert!(evap_grid.relative_transfer_error() <= 0.01);
    assert!(!evap2.grid_resolved());
    assert!((evap_grid.diffusion_length_cells().unwrap() - 0.125).abs() < 1.0e-12);
    let evap_rec = evap_grid.recommended_cells().unwrap();
    assert_eq!(evap_rec, 96);

    let fine_evap1 = FilmHistory::new(&evap_problem(evap_rec))
        .unwrap()
        .advance(q("16"), &adaptive)
        .unwrap();
    let fine_evap2 = fine_evap1
        .change_conditions(
            q("310"),
            jump_h,
            "evaporation h jump on recommended mesh".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap()
        .advance(q("1/1024"), &adaptive)
        .unwrap();
    assert!(fine_evap2.grid_resolved());
    let coarse_evap_dq2 = evap2.species()[0].top_mass_kg() - evap1.species()[0].top_mass_kg();
    let fine_evap_dq2 =
        fine_evap2.species()[0].top_mass_kg() - fine_evap1.species()[0].top_mass_kg();
    assert!((fine_evap_dq2 - coarse_evap_dq2).abs() / fine_evap_dq2 > 0.5);
    assert_closed(&evap2);
    assert_closed(&fine_evap2);
}

#[test]
fn identical_conditions_zero_time_bounce_and_reversible_cycles_preserve_grid_resolution() {
    // Split/restart invariance under identical K and h (even at a new in-domain temperature):
    // each 0.5 s half has sqrt(D*t)/dx = 2.83 < 3.0, while the unsplit 1 s run has 4.0 >= 3.0.
    let p = problem(vec![("a", "1", sealed(), receiver("0"))], "100");
    let whole = FilmHistory::new(&p)
        .unwrap()
        .advance(q("1"), &control())
        .unwrap();
    assert!(whole.grid_resolved());
    assert!(
        (whole.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );

    let first = FilmHistory::new(&p)
        .unwrap()
        .advance(q("0.5"), &control())
        .unwrap();
    assert!(!first.grid_resolved());
    let checkpoint = first
        .change_conditions(
            q("305"),
            one_conditions("1"),
            "identical interface coefficients at a second in-domain temperature".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap();
    assert_instantaneous_retention(&first, &checkpoint);
    let split = checkpoint.advance(q("0.5"), &control()).unwrap();
    assert!(split.grid_resolved());
    assert!(
        (split.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );
    assert!((split.species()[0].top_mass_kg() - whole.species()[0].top_mass_kg()).abs() < 1.0e-12);
    assert!(
        (split.species()[0].grid_error().relative_transfer_error()
            - whole.species()[0].grid_error().relative_transfer_error())
        .abs()
            < 1.0e-12
    );
    assert_closed(&split);

    // Changing K and immediately restoring K before any advance never evolves under the
    // intermediate K, so it must not spuriously split the active epoch.
    let bounced = first
        .change_conditions(
            q("310"),
            one_conditions("10"),
            "transient un-evolved K declaration".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap()
        .change_conditions(
            q("300"),
            one_conditions("1"),
            "immediate restoration before advancing".into(),
            FIXED_GEOMETRY.into(),
        )
        .unwrap()
        .advance(q("0.5"), &control())
        .unwrap();
    assert!(bounced.grid_resolved());
    assert!(
        (bounced.species()[0]
            .grid_error()
            .diffusion_length_cells()
            .unwrap()
            - 4.0)
            .abs()
            < 1.0e-12
    );
    assert!(
        (bounced.species()[0].top_mass_kg() - whole.species()[0].top_mass_kg()).abs() < 1.0e-12
    );
    assert_closed(&bounced);

    // Witness 2: reversible K cycle (1 -> 4 -> 1) cancels cumulative net face transfer toward 0,
    // yet both epochs transferred ~0.3 kg accurately and must stay grid-resolved instead of
    // dividing residual transfer error by the cancelled net transfer.
    let eq = equilibrium_problem("10");
    for duration in ["2", "32"] {
        let hot = FilmHistory::new(&eq)
            .unwrap()
            .change_conditions(
                q("310"),
                one_conditions("4"),
                "hot K=4 leg".into(),
                FIXED_GEOMETRY.into(),
            )
            .unwrap()
            .advance(q(duration), &control())
            .unwrap();
        assert!(hot.grid_resolved(), "hot leg failed for t={duration}");
        let returned = hot
            .change_conditions(
                q("300"),
                one_conditions("1"),
                "return K=1 leg".into(),
                FIXED_GEOMETRY.into(),
            )
            .unwrap()
            .advance(q(duration), &control())
            .unwrap();
        assert!(
            returned.grid_resolved(),
            "reversible cycle at t={duration} falsely unresolved: {:?}",
            returned.species()[0].grid_error()
        );
        assert!(returned.species()[0].grid_error().relative_transfer_error() <= 0.01);
        assert_eq!(returned.species()[0].grid_error().recommended_cells(), None);
        assert_closed(&returned);
    }
}

//! Molar transport controls independent of the reaction-checkpoint adapter.

use std::f64::consts::PI;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::molar::{
    MolarBoundary, MolarDiffusion, MolarFilmProblem, MolarProfile, MolarSpeciesInput,
    MolarTimeControl, evolve_molar,
};
use fchem_rung_meso::film_migration::{FilmGeometry, FilmReservoir, SelectedCoefficient};
use fchem_rung_meso::migration::FixedDomain;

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

#[test]
fn molar_domains_reject_mass_tracer_and_other_flux_frames() {
    for s in [
        spec(
            DiffusionKind::FickMutual,
            FluxFrame::Polymer,
            ConcentrationBasis::MassPerCurrentVolume,
        ),
        spec(
            DiffusionKind::SelfTracer,
            FluxFrame::Polymer,
            ConcentrationBasis::MolesPerCurrentVolume,
        ),
        spec(
            DiffusionKind::FickMutual,
            FluxFrame::Molar,
            ConcentrationBasis::MolesPerCurrentVolume,
        ),
    ] {
        assert_eq!(
            MolarDiffusion::new(
                s,
                input(q("1")),
                RationalInterval::point(q("300")),
                RationalInterval::new(q("0"), q("10")).unwrap(),
                "fixed".into(),
                "supplied model".into()
            )
            .unwrap_err()
            .code,
            RefusalCode::DiffusionKind
        );
    }
}

#[test]
fn sealed_molar_cosine_matches_the_continuum_and_second_order_spatial_convergence() {
    let mut errors = Vec::new();
    for cells in [8, 16, 32, 64] {
        let dx = 1.0 / cells as f64;
        let averages: Vec<f64> = (0..cells)
            .map(|j| ((PI * (j + 1) as f64 * dx).sin() - (PI * j as f64 * dx).sin()) / (PI * dx))
            .collect();
        let initial: Vec<Rational> = averages
            .iter()
            .map(|a| Rational::from_f64_exact((1.0 + 0.4 * a) * dx).unwrap())
            .collect();
        let model = problem(
            cells,
            vec![species(
                MolarProfile::CellAmounts(initial),
                "1",
                sealed(),
                sealed(),
            )],
        );
        let fixed = MolarTimeControl::new(0.0001, 0.0001, 1e-12, 1.0, 1.0, 1e-12, 100_000).unwrap();
        let result = evolve_molar(&model, q("0.1"), &fixed).unwrap();
        let output = &result.species()[0];
        let error = output
            .final_cell_concentrations_mol_m3()
            .iter()
            .zip(&averages)
            .map(|(c, a)| (c - (1.0 + 0.4 * (-PI * PI * 0.1).exp() * a)).powi(2) * dx)
            .sum::<f64>()
            .sqrt();
        errors.push(error);
        close(output.total_amount_mol(), 1.0, 2e-13);
        assert_eq!(output.face_net_transfers_mol(), [0.0, 0.0]);
        assert!(output.audit().max_amount_balance_relative_error() <= 1e-12);
    }
    for pair in errors.windows(2) {
        let ratio = pair[0] / pair[1];
        assert!(
            (3.8..4.2).contains(&ratio),
            "errors {errors:?}, ratio {ratio}"
        );
    }
}

#[test]
fn finite_receiver_obeys_the_independent_molar_partition_capacity() {
    let model = problem(
        16,
        vec![species(
            MolarProfile::Uniform { total_mol: q("1") },
            "1",
            sealed(),
            partition("2", "0", "3"),
        )],
    );
    let result = evolve_molar(&model, q("20"), &control()).unwrap();
    let output = &result.species()[0];
    // V_f=1, V_r=2, K=c_r/c_f=3; n_f=1/(1+3*2).
    close(output.bulk_amount_mol(), 1.0 / 7.0, 2e-7);
    close(output.top_amount_mol(), 6.0 / 7.0, 2e-7);
    close(output.total_amount_mol(), 1.0, 2e-13);
    close(
        output.face_net_transfers_mol()[1],
        output.top_amount_mol(),
        2e-13,
    );
}

#[test]
fn zero_time_and_zero_diffusivity_preserve_profiles_and_existing_collections() {
    let sink = MolarBoundary::PerfectSink {
        reservoir: FilmReservoir::Surface,
        initial_mol: q("0.3"),
        source: "already collected nonreturning material".into(),
    };
    let model = problem(
        2,
        vec![species(
            MolarProfile::CellAmounts(vec![q("0.2"), q("0.8")]),
            "0",
            sealed(),
            sink,
        )],
    );
    for time in [q("0"), q("100")] {
        let result = evolve_molar(&model, time, &control()).unwrap();
        let output = &result.species()[0];
        assert_eq!(output.final_cell_amounts_mol(), [0.2, 0.8]);
        assert_eq!(output.top_amount_mol(), 0.3);
        assert_eq!(output.face_net_transfers_mol(), [0.0, 0.0]);
    }
}

#[test]
fn named_species_keep_their_distinct_diffusivities_and_zero_species_is_legal() {
    let sink = || MolarBoundary::PerfectSink {
        reservoir: FilmReservoir::ExternalMedium,
        initial_mol: q("0"),
        source: "ideal sink control".into(),
    };
    let slow = species(
        MolarProfile::Uniform { total_mol: q("1") },
        "0.01",
        sealed(),
        sink(),
    );
    let mut fast = species(
        MolarProfile::Uniform { total_mol: q("1") },
        "1",
        sealed(),
        sink(),
    );
    fast.id = "fast".into();
    let mut zero = species(
        MolarProfile::Uniform { total_mol: q("0") },
        "1",
        sealed(),
        sink(),
    );
    zero.id = "zero".into();
    let result = evolve_molar(&problem(16, vec![slow, fast, zero]), q("0.1"), &control()).unwrap();
    assert!(result.species()[0].top_amount_mol() > result.species()[1].top_amount_mol() * 5.0);
    assert_eq!(result.species()[2].total_amount_mol(), 0.0);
    assert!(!result.all_source_uncertainty_propagated());
}

#[test]
fn invalid_profiles_unsupported_states_and_unstable_gamma_refuse_before_evolution() {
    let good = species(
        MolarProfile::Uniform { total_mol: q("1") },
        "1",
        sealed(),
        sealed(),
    );
    let create = |input| {
        MolarFilmProblem::new(
            geometry(2),
            vec![input],
            "source".into(),
            "no reactions".into(),
            "independent model".into(),
        )
    };
    let mut wrong = good.clone();
    wrong.profile = MolarProfile::CellAmounts(vec![q("1")]);
    assert!(create(wrong).is_err());
    let mut wrong = good.clone();
    wrong.diffusivity_m2_s = q("2");
    assert!(create(wrong).is_err());
    let mut wrong = good.clone();
    wrong.gamma = input(q("0"));
    assert_eq!(
        create(wrong).unwrap_err().code,
        RefusalCode::SpinodalUnregularized
    );
    let mut wrong = good.clone();
    wrong.profile = MolarProfile::CellAmounts(vec![q("100"), q("0")]);
    assert!(create(wrong).is_err());
    let mut wrong = good;
    wrong.top = MolarBoundary::Evaporating {
        initial_mol: q("0"),
        transfer_m_s: coefficient("1"),
        ambient_concentration_mol_m3: q("1"),
        source: "nonzero ambient unsupported".into(),
    };
    assert!(create(wrong).is_err());
}

#[test]
fn molar_absolute_tolerance_and_attempt_budget_are_explicit() {
    let control = MolarTimeControl::new(0.1, 0.1, 1e-12, 1e-8, 1e-14, 1e-12, 1).unwrap();
    assert_eq!(control.absolute_tolerance_mol(), 1e-14);
    let model = problem(
        8,
        vec![species(
            MolarProfile::Uniform { total_mol: q("1") },
            "1",
            sealed(),
            partition("1", "0", "1"),
        )],
    );
    assert!(evolve_molar(&model, q("10"), &control).is_err());
    assert!(evolve_molar(&model, q("-1"), &control).is_err());
}

/// The comparison on twice as many cells needs more tries than the answer itself. They do not count against the limit.
#[test]
fn a_limit_that_is_enough_for_the_answer_is_enough_for_its_grid_error() {
    let film = |cells| {
        problem(
            cells,
            vec![species(
                MolarProfile::Uniform { total_mol: q("1") },
                "1",
                sealed(),
                partition("1", "0", "1"),
            )],
        )
    };
    let ask = |cells, first_step, smallest_step, limit| {
        let control =
            MolarTimeControl::new(first_step, 0.2, smallest_step, 1e-8, 1e-12, 1e-12, limit)
                .unwrap();
        evolve_molar(&film(cells), q("1"), &control)
    };
    let run = |cells, limit| ask(cells, 0.001, 1e-12, limit);
    let tries = |cells| {
        let done = run(cells, 100_000).unwrap();
        done.species()[0].audit().attempted_steps()
    };
    let (declared, doubled) = (tries(8), tries(16));
    assert!(
        doubled > declared,
        "{doubled} tries on 16 cells, {declared} on 8"
    );
    let done = run(8, declared).unwrap();
    assert_eq!(done.species()[0].grid_error().unwrap().refined_cells(), 16);
    assert!(run(8, declared - 1).is_err());

    // The same for the smallest step: 16 cells need a smaller first one than 8.
    let refused = ask(16, 1e-5, 1e-5, 100_000).unwrap_err();
    assert!(refused.reason.contains("cannot reduce step"), "{refused:?}");
    let done = ask(8, 1e-5, 1e-5, 100_000).unwrap();
    assert_eq!(done.species()[0].grid_error().unwrap().refined_cells(), 16);
}

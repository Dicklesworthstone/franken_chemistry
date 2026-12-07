//! Independent continuum and physical-balance controls for finite-film transport.
//!
//! These fixtures validate the conditional local solver. They do not replace
//! the separately planned, sourced partition-jump MMS gate or admit a material.

use std::f64::consts::PI;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, FilmBoundary, FilmGeometry, FilmProblem, FilmReservoir, FilmSelection,
    SelectedCoefficient, TimeControl, evolve,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn encoded(value: f64) -> Rational {
    Rational::from_f64_exact(value).unwrap()
}

fn input(value: Rational, source: &str) -> QuantityInput {
    QuantityInput::illustrative(RationalInterval::point(value), source).unwrap()
}

fn coefficient(value: &str) -> SelectedCoefficient {
    SelectedCoefficient::new(
        input(q(value), "synthetic boundary coefficient"),
        q(value),
        "explicit analytical-fixture realization".into(),
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "analytical no-flux face".into(),
    }
}

fn sink() -> FilmBoundary {
    FilmBoundary::PerfectSink {
        reservoir: FilmReservoir::ExternalMedium,
        source: "zero-concentration receiving boundary".into(),
    }
}

fn reservoir(volume: &str, mass: Rational, partition: &str, transfer: &str) -> FilmBoundary {
    FilmBoundary::Partition {
        reservoir: FilmReservoir::ExternalMedium,
        volume_m3: q(volume),
        initial_mass_kg: mass,
        partition: coefficient(partition),
        transfer_m_s: coefficient(transfer),
        source: "finite well-mixed analytical-fixture reservoir".into(),
    }
}

fn problem(
    area: Rational,
    thickness: Rational,
    cells: usize,
    profile: BulkProfile,
    d: Rational,
    substrate: FilmBoundary,
    top: FilmBoundary,
) -> FilmProblem {
    let mass = profile
        .resolve(cells)
        .unwrap()
        .into_iter()
        .try_fold(Rational::ZERO, |sum, amount| sum.checked_add(amount))
        .unwrap();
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
        input(d, "synthetic constant mutual diffusivity"),
        RationalInterval::point(q("300")),
        RationalInterval::new(q("0"), q("100")).unwrap(),
        "cured-film".into(),
        "constant mutual diffusivity over this complete analytical region".into(),
    )
    .unwrap();
    let inventory = MobileSpeciesInventory::new(
        q("1000"),
        RationalInterval::point(q("0")),
        vec![
            MobileSpecies::new(
                "tracer",
                MobileOrigin::Additive,
                RationalInterval::point(mass),
                diffusion,
                "synthetic identified nonreacting mass species",
                "no chemical reaction or binding in this model fixture",
            )
            .unwrap(),
        ],
        "synthetic selected initial film inventory",
    )
    .unwrap();
    let geometry = FilmGeometry::new(
        area,
        thickness,
        cells,
        q("300"),
        "cured-film".into(),
        FixedDomain::new(
            q("1"),
            RationalInterval::point(q("1")),
            q("0"),
            "exactly fixed geometry in the mathematical fixture".into(),
        )
        .unwrap(),
        "synthetic one-dimensional geometry".into(),
    )
    .unwrap();
    FilmProblem::from_inventory(
        &inventory,
        geometry,
        [(
            "tracer".into(),
            FilmSelection {
                profile,
                diffusivity_m2_s: d,
                gamma: input(
                    q("1"),
                    "stable ideal-mixture premise throughout the fixture",
                ),
                substrate,
                top,
                source: "explicit analytical-fixture point realization".into(),
            },
        )]
        .into(),
        vec![],
    )
    .unwrap()
}

fn fixed_step(step: f64) -> TimeControl {
    // Loose error controls and a fixed maximum isolate the spatial error.
    // Positivity, applicability, and conservation guards remain enabled.
    TimeControl::new(step, step, 1.0e-12, 1.0, 1.0, 1.0e-12, 100_000).unwrap()
}

fn order_tolerance() -> f64 {
    let ledger = include_str!("../../../crates/fchem-vv/fchem-gate-tolerances.toml");
    ledger
        .split("[gate.\"G-VV-CG1-02\"]")
        .nth(1)
        .unwrap()
        .split("[gate.")
        .next()
        .unwrap()
        .lines()
        .find_map(|line| {
            line.strip_prefix("bound")
                .and_then(|rest| rest.split_once('='))
                .map(|(_, value)| value.split('#').next().unwrap().trim().parse().unwrap())
        })
        .unwrap()
}

fn assert_second_order(errors: &[f64]) {
    assert_eq!(errors.len(), 4);
    let orders: Vec<f64> = errors
        .windows(2)
        .map(|pair| fs_math::det::ln(pair[0] / pair[1]) / fs_math::det::ln(2.0))
        .collect();
    let tolerance = order_tolerance();
    for order in &orders {
        assert!(
            (order - 2.0).abs() <= tolerance,
            "errors={errors:?}, observed orders={orders:?}"
        );
    }
    assert!(
        (orders[1] - orders[2]).abs() <= tolerance,
        "last two refinement orders disagree: {orders:?}"
    );
}

#[test]
fn finite_slab_release_matches_the_series_after_the_early_time_limit_has_failed() {
    let model = problem(
        q("1"),
        q("1"),
        64,
        BulkProfile::Uniform(q("1")),
        q("1"),
        sealed(),
        sink(),
    );
    let evolved = evolve(&model, q("1"), &fixed_step(0.001)).unwrap();
    let result = &evolved.species()[0];
    // Neumann at x=0, Dirichlet at x=L, uniform initial concentration:
    // M(t)/M(0) = 8/pi² sum exp(-(2n+1)²*pi²*Fo/4)/(2n+1)².
    // At Fo=1 the omitted terms after n=23 are far below binary64 resolution.
    let remaining = 8.0 / (PI * PI)
        * (0..24)
            .map(|n| {
                let odd = (2 * n + 1) as f64;
                fs_math::det::exp(-odd * odd * PI * PI / 4.0) / (odd * odd)
            })
            .sum::<f64>();
    let released = 1.0 - remaining;
    assert!(2.0 * fs_math::det::sqrt(1.0 / PI) > 1.0);
    assert!((result.bulk_mass_kg() - remaining).abs() < 3.0e-5);
    assert!((result.top_mass_kg() - released).abs() < 3.0e-5);
    assert_eq!(result.substrate_mass_kg(), 0.0);
    assert_eq!(result.face_net_transfers_kg()[0], 0.0);
    assert!((result.face_net_transfers_kg()[1] - released).abs() < 3.0e-5);
    assert!((result.bulk_mass_kg() + result.top_mass_kg() - 1.0).abs() < 1.0e-11);
    assert!(
        result
            .final_cell_masses_kg()
            .iter()
            .all(|mass| *mass >= 0.0)
    );
    assert!(!evolved.admitted());
    assert!(!evolved.all_source_uncertainty_propagated());
}

#[test]
fn sealed_continuum_cosine_has_second_order_cell_average_spatial_convergence() {
    let time = 0.1;
    let decay = fs_math::det::exp(-PI * PI * time);
    let mut errors = Vec::new();
    for cells in [8, 16, 32, 64] {
        let dx = 1.0 / cells as f64;
        let sinc = fs_math::det::sin(PI * dx * 0.5) / (PI * dx * 0.5);
        let modes: Vec<f64> = (0..cells)
            .map(|index| sinc * fs_math::det::cos(PI * (index as f64 + 0.5) * dx))
            .collect();
        let masses = modes
            .iter()
            .map(|mode| encoded(dx * (1.0 + 0.2 * mode)))
            .collect();
        let model = problem(
            q("1"),
            q("1"),
            cells,
            BulkProfile::Cells(masses),
            q("1"),
            sealed(),
            sealed(),
        );
        let evolved = evolve(&model, q("0.1"), &fixed_step(0.0001)).unwrap();
        let result = &evolved.species()[0];
        // This is the continuum eigenvalue pi², not the mesh eigenvalue.
        let error = result
            .final_cell_concentrations_kg_m3()
            .iter()
            .zip(modes)
            .map(|(actual, mode)| (actual - (1.0 + 0.2 * decay * mode)).abs())
            .fold(0.0, f64::max);
        errors.push(error);
        assert_eq!(result.substrate_mass_kg(), 0.0);
        assert_eq!(result.top_mass_kg(), 0.0);
        assert_eq!(result.face_net_transfers_kg(), [0.0, 0.0]);
    }
    assert_second_order(&errors);
}

#[test]
fn finite_transfer_partition_reservoir_matches_an_independent_continuum_eigenmode() {
    // A=L=D=h=1 and K=2, V_r=1/2, so kappa=K*V_r/A=1.
    // For c=C+a*cos(k*x)*exp(-k²*t), the reservoir balance demands
    // u_r=c_r/K=C+a*b*exp(-k²*t), b=-sin(k)/k. The finite-h law
    // -D*c_x(L)=h*(c(L)-u_r) then gives
    //        (k²-1)*sin(k) - k*cos(k) = 0.
    // This is derived from the continuum laws, not from the mesh matrix.
    let characteristic = |k: f64| (k * k - 1.0) * fs_math::det::sin(k) - k * fs_math::det::cos(k);
    let (mut lo, mut hi) = (1.0, PI * 0.5);
    assert!(characteristic(lo) < 0.0 && characteristic(hi) > 0.0);
    for _ in 0..64 {
        let middle = 0.5 * (lo + hi);
        if characteristic(middle) < 0.0 {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    let k = 0.5 * (lo + hi);
    let b = -fs_math::det::sin(k) / k;
    assert!(characteristic(k).abs() < 2.0e-14);
    assert!((k * fs_math::det::sin(k) - (fs_math::det::cos(k) - b)).abs() < 2.0e-14);
    assert!((-k * k * b - k * fs_math::det::sin(k)).abs() < 2.0e-14);
    let (baseline, amplitude, time) = (2.0, 0.2, 0.3);
    let decay = fs_math::det::exp(-k * k * time);
    let initial_reservoir = baseline + amplitude * b;
    let exact_reservoir = baseline + amplitude * b * decay;
    let mut errors = Vec::new();
    for cells in [8, 16, 32, 64] {
        let dx = 1.0 / cells as f64;
        let sinc = fs_math::det::sin(k * dx * 0.5) / (k * dx * 0.5);
        let modes: Vec<f64> = (0..cells)
            .map(|index| sinc * fs_math::det::cos(k * (index as f64 + 0.5) * dx))
            .collect();
        let masses = modes
            .iter()
            .map(|mode| encoded(dx * (baseline + amplitude * mode)))
            .collect();
        let model = problem(
            q("1"),
            q("1"),
            cells,
            BulkProfile::Cells(masses),
            q("1"),
            sealed(),
            reservoir("0.5", encoded(initial_reservoir), "2", "1"),
        );
        let evolved = evolve(&model, q("0.3"), &fixed_step(0.0001)).unwrap();
        let result = &evolved.species()[0];
        let film_error = result
            .final_cell_concentrations_kg_m3()
            .iter()
            .zip(modes)
            .map(|(actual, mode)| (actual - (baseline + amplitude * mode * decay)).abs())
            .fold(0.0, f64::max);
        let reservoir_error = (result.top_mass_kg() - exact_reservoir).abs();
        errors.push(film_error.max(reservoir_error));
        assert_eq!(result.substrate_mass_kg(), 0.0);
        assert!((result.bulk_mass_kg() + result.top_mass_kg() - 4.0).abs() < 1.0e-10);
        assert!(
            (result.face_net_transfers_kg()[1] - (result.top_mass_kg() - initial_reservoir)).abs()
                < 1.0e-11
        );
    }
    assert_second_order(&errors);
}

#[test]
fn two_finite_reservoirs_reach_the_partition_weighted_closed_system_equilibrium() {
    let model = problem(
        q("2"),
        q("0.5"),
        16,
        BulkProfile::Uniform(q("1")),
        q("1"),
        reservoir("1", q("2"), "2", "2"),
        reservoir("0.5", q("3"), "4", "3"),
    );
    let control = TimeControl::new(0.001, 0.1, 1.0e-12, 1.0e-8, 1.0e-12, 1.0e-12, 100_000).unwrap();
    let evolved = evolve(&model, q("100"), &control).unwrap();
    let result = &evolved.species()[0];
    // Total species mass is 6 kg; film volume is 1 m³ and both reservoir
    // capacities K*V are 2 m³. Thus c_f=6/(1+2+2), m_r=2*c_f.
    for concentration in result.final_cell_concentrations_kg_m3() {
        assert!((concentration - 1.2).abs() < 1.0e-8);
    }
    assert!((result.bulk_mass_kg() - 1.2).abs() < 1.0e-8);
    assert!((result.substrate_mass_kg() - 2.4).abs() < 1.0e-8);
    assert!((result.top_mass_kg() - 2.4).abs() < 1.0e-8);
    assert!((result.face_net_transfers_kg()[0] - 0.4).abs() < 1.0e-8);
    assert!((result.face_net_transfers_kg()[1] + 0.6).abs() < 1.0e-8);
    assert!(
        (result.bulk_mass_kg() + result.substrate_mass_kg() + result.top_mass_kg() - 6.0).abs()
            < 1.0e-10
    );
}

#[test]
fn swapping_faces_and_reversing_the_profile_mirrors_fluxes_and_reservoir_amounts() {
    let masses: Vec<Rational> = (1..=12)
        .map(|value| Rational::new(value, 78).unwrap())
        .collect();
    let mut reversed = masses.clone();
    reversed.reverse();
    let left = reservoir("0.5", q("0.25"), "2", "0.3333333333333333");
    let right = sink();
    let original = problem(
        q("1"),
        q("1"),
        12,
        BulkProfile::Cells(masses),
        q("1"),
        left.clone(),
        right.clone(),
    );
    let mirrored = problem(
        q("1"),
        q("1"),
        12,
        BulkProfile::Cells(reversed),
        q("1"),
        right,
        left,
    );
    let control = fixed_step(0.001);
    let forward = evolve(&original, q("0.2"), &control).unwrap();
    let backward = evolve(&mirrored, q("0.2"), &control).unwrap();
    let first = &forward.species()[0];
    let second = &backward.species()[0];
    for (a, b) in first
        .final_cell_masses_kg()
        .iter()
        .zip(second.final_cell_masses_kg().iter().rev())
    {
        assert!((a - b).abs() < 1.0e-11);
    }
    assert!((first.substrate_mass_kg() - second.top_mass_kg()).abs() < 1.0e-11);
    assert!((first.top_mass_kg() - second.substrate_mass_kg()).abs() < 1.0e-11);
    assert!((first.face_net_transfers_kg()[0] - second.face_net_transfers_kg()[1]).abs() < 1.0e-11);
    assert!((first.face_net_transfers_kg()[1] - second.face_net_transfers_kg()[0]).abs() < 1.0e-11);
}

#[test]
fn zero_diffusivity_preserves_nonuniform_film_and_both_initial_reservoir_charges() {
    let model = problem(
        q("1"),
        q("1"),
        4,
        BulkProfile::Cells(["0.1", "0.2", "0.3", "0.4"].map(q).to_vec()),
        q("0"),
        reservoir("1", q("2"), "2", "1"),
        reservoir("1", q("3"), "3", "1"),
    );
    let evolved = evolve(&model, q("1000000"), &fixed_step(1.0)).unwrap();
    let result = &evolved.species()[0];
    assert_eq!(
        result.audit().initial_mass_kg(),
        result.audit().final_mass_kg()
    );
    assert_eq!(result.substrate_mass_kg(), 2.0);
    assert_eq!(result.top_mass_kg(), 3.0);
    assert_eq!(result.face_net_transfers_kg(), [0.0, 0.0]);
    assert_eq!(result.audit().attempted_steps(), 0);
}

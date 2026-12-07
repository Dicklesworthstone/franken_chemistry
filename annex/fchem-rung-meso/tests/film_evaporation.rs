//! Effective, sourced linear evaporation and its conservative vapour ledger.

#[allow(dead_code)]
#[path = "../examples/film_migration.rs"]
mod cli;

use std::collections::BTreeMap;

use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::{Rational, RationalInterval, RefusalCode, Result};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::film_migration::{
    BulkProfile, ExternalFilmBin, FilmBoundary, FilmGeometry, FilmHistory, FilmProblem,
    FilmReservoir, FilmSelection, SelectedCoefficient, TimeControl, evolve,
};
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn sourced(lo: &str, hi: &str) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::new(q(lo), q(hi)).unwrap(),
        "synthetic boundary coefficient over the declared T/c/state region",
    )
    .unwrap()
}

fn sealed() -> FilmBoundary {
    FilmBoundary::Sealed {
        source: "sealed synthetic backing".into(),
    }
}

fn evaporating(h: &str) -> FilmBoundary {
    FilmBoundary::Evaporating {
        transfer_m_s: SelectedCoefficient::new(
            sourced(h, h),
            q(h),
            "explicit effective film-side h".into(),
        )
        .unwrap(),
        ambient_concentration_kg_m3: Rational::ZERO,
        source: "synthetic zero-ambient linear evaporation premise".into(),
    }
}

fn make_problem(
    profile: BulkProfile,
    d: Rational,
    substrate: FilmBoundary,
    top: FilmBoundary,
    cells: usize,
) -> Result<FilmProblem> {
    let masses = profile.resolve(cells)?;
    let total = masses
        .iter()
        .try_fold(Rational::ZERO, |sum, mass| sum.checked_add(*mass))?;
    let spec = DiffusionSpec::new(
        DiffusionKind::FickMutual,
        FluxFrame::Polymer,
        ConcentrationBasis::MassPerCurrentVolume,
        ["T", "c", "state"]
            .map(|axis| AxisId::new(axis).unwrap())
            .to_vec(),
    )
    .unwrap();
    let diffusion = ConstantDiffusion::new(
        spec,
        QuantityInput::illustrative(RationalInterval::point(d), "synthetic mutual D")?,
        RationalInterval::new(q("290"), q("310"))?,
        RationalInterval::new(q("0"), q("2"))?,
        "dry".into(),
        "synthetic constant-D region".into(),
    )?;
    let bin = MobileSpecies::new(
        "volatile-bin",
        MobileOrigin::ChemicalSol,
        RationalInterval::point(total),
        diffusion,
        "one explicitly declared nonreacting species",
        "no reaction touches this bin",
    )?;
    let inventory = MobileSpeciesInventory::new(
        q("2"),
        RationalInterval::point(total),
        vec![bin],
        "synthetic initial inventory",
    )?;
    let geometry = FilmGeometry::new(
        q("1"),
        q("1"),
        cells,
        q("300"),
        "dry".into(),
        FixedDomain::new(
            q("1"),
            RationalInterval::point(q("1")),
            q("0"),
            "fixed nonswelling fixture".into(),
        )?,
        "unit-area unit-thickness synthetic film".into(),
    )?;
    FilmProblem::from_inventory(
        &inventory,
        geometry,
        BTreeMap::from([(
            "volatile-bin".into(),
            FilmSelection {
                profile,
                diffusivity_m2_s: d,
                gamma: sourced("1", "1"),
                substrate,
                top,
                source: "explicit synthetic realization".into(),
            },
        )]),
        vec![],
    )
}

fn uniform(d: &str, substrate: FilmBoundary, top: FilmBoundary) -> FilmProblem {
    make_problem(BulkProfile::Uniform(q("1")), q(d), substrate, top, 8).unwrap()
}

fn control() -> TimeControl {
    TimeControl::new(0.0001, 0.001, 1e-12, 1e-6, 1e-12, 1e-12, 100000).unwrap()
}

#[test]
fn finite_surface_resistance_controls_release_and_converges_to_the_perfect_sink_limit() {
    let slow = evolve(
        &uniform("1", sealed(), evaporating("0.01")),
        q("0.3"),
        &control(),
    )
    .unwrap();
    let fast = evolve(
        &uniform("1", sealed(), evaporating("1000000000")),
        q("0.3"),
        &control(),
    )
    .unwrap();
    let sink = evolve(
        &uniform(
            "1",
            sealed(),
            FilmBoundary::PerfectSink {
                reservoir: FilmReservoir::Vapour,
                source: "zero-surface-concentration limit".into(),
            },
        ),
        q("0.3"),
        &control(),
    )
    .unwrap();
    let slow_mass = slow.species()[0].top_mass_kg();
    let fast_mass = fast.species()[0].top_mass_kg();
    let sink_mass = sink.species()[0].top_mass_kg();
    assert!(slow_mass > 0.0 && slow_mass < 0.01);
    assert!(fast_mass > slow_mass);
    assert!(
        (fast_mass - sink_mass).abs() < 2e-6,
        "{fast_mass} {sink_mass}"
    );
    for result in [&slow, &fast, &sink] {
        let row = &result.species()[0];
        assert!(row.final_cell_masses_kg().iter().all(|mass| *mass >= 0.0));
        assert!((row.bulk_mass_kg() + row.top_mass_kg() - 1.0).abs() < 1e-12);
        assert!((row.face_net_transfers_kg()[1] - row.top_mass_kg()).abs() < 1e-12);
        assert!(row.audit().max_mass_balance_relative_error() <= 1e-12);
    }
}

#[test]
fn zero_diffusion_prevents_evaporation_despite_positive_surface_transfer() {
    let result = evolve(
        &uniform("0", sealed(), evaporating("1")),
        q("10"),
        &control(),
    )
    .unwrap();
    let row = &result.species()[0];
    assert_eq!(row.initial_cell_masses_kg(), row.final_cell_masses_kg());
    assert_eq!(row.top_mass_kg(), 0.0);
    assert_eq!(row.substrate_mass_kg(), 0.0);
    assert_eq!(row.face_net_transfers_kg(), [0.0, 0.0]);
    assert_eq!(row.audit().accepted_steps(), 0);
}

#[test]
fn evaporation_mirrors_faces_without_changing_the_outward_sign_or_mass() {
    let top = evolve(
        &uniform("1", sealed(), evaporating("1")),
        q("0.3"),
        &control(),
    )
    .unwrap();
    let substrate = evolve(
        &uniform("1", evaporating("1"), sealed()),
        q("0.3"),
        &control(),
    )
    .unwrap();
    let a = &top.species()[0];
    let b = &substrate.species()[0];
    for (left, right) in a
        .final_cell_masses_kg()
        .iter()
        .zip(b.final_cell_masses_kg().iter().rev())
    {
        assert!((left - right).abs() < 1e-12);
    }
    assert!((a.top_mass_kg() - b.substrate_mass_kg()).abs() < 1e-12);
    assert!(b.face_net_transfers_kg()[0] > 0.0);
    assert_eq!(b.face_net_transfers_kg()[1], 0.0);
    assert_eq!(
        substrate.problem().species()[0]
            .selection()
            .substrate
            .reservoir(),
        Some(FilmReservoir::Vapour)
    );
}

#[test]
fn evaporation_retains_sourced_h_support_and_requires_explicit_zero_ambient() {
    let boundary = FilmBoundary::Evaporating {
        transfer_m_s: SelectedCoefficient::new(
            sourced("0.5", "1.5"),
            q("1"),
            "selected effective h".into(),
        )
        .unwrap(),
        ambient_concentration_kg_m3: Rational::ZERO,
        source: "explicit zero ambient at the fixed temperature and state".into(),
    };
    let problem = uniform("1", sealed(), boundary);
    let FilmBoundary::Evaporating { transfer_m_s, .. } = &problem.species()[0].selection().top
    else {
        panic!("evaporation declaration retained")
    };
    assert_eq!(
        transfer_m_s.support().bounds(),
        RationalInterval::new(q("0.5"), q("1.5")).unwrap()
    );
    assert_eq!(transfer_m_s.selected(), q("1"));
    assert_eq!(
        problem.species()[0].selection().top.initial_mass_kg(),
        Rational::ZERO
    );
    for ambient in ["0.1", "-0.1"] {
        let mut boundary = evaporating("1");
        let FilmBoundary::Evaporating {
            ambient_concentration_kg_m3,
            ..
        } = &mut boundary
        else {
            unreachable!()
        };
        *ambient_concentration_kg_m3 = q(ambient);
        let error =
            make_problem(BulkProfile::Uniform(q("1")), q("1"), sealed(), boundary, 8).unwrap_err();
        assert_eq!(error.code, RefusalCode::NetworkDomain);
        assert!(error.reason.contains("zero ambient"));
    }
    let empty = MobileSpeciesInventory::new(
        q("2"),
        RationalInterval::point(q("0")),
        vec![],
        "no initial migrant",
    )
    .unwrap();
    let mut selected = problem.species()[0].selection().clone();
    selected.profile = BulkProfile::Uniform(Rational::ZERO);
    let external = ExternalFilmBin {
        id: "outside-only".into(),
        diffusion: problem.species()[0].diffusion().clone(),
        selection: selected,
        intake_face: Some(Face::Top),
        bin_assumption: "declared outside species".into(),
        nonreacting_source: "nonreacting".into(),
    };
    let error = FilmProblem::from_inventory(
        &empty,
        problem.geometry().clone(),
        BTreeMap::new(),
        vec![external],
    )
    .unwrap_err();
    assert_eq!(error.code, RefusalCode::SourceUnresolved);
}

#[test]
fn continuation_preserves_escaped_vapour_and_does_not_make_it_a_replaceable_receiver() {
    let initial = evolve(
        &uniform("1", sealed(), evaporating("1")),
        q("0.15"),
        &control(),
    )
    .unwrap();
    let history = FilmHistory::from_evolution(&initial).unwrap();
    let continued = history.advance(q("0.15"), &control()).unwrap();
    let whole = evolve(initial.problem(), q("0.3"), &control()).unwrap();
    assert!(continued.species()[0].top_mass_kg() > history.species()[0].top_mass_kg());
    assert!((continued.species()[0].top_mass_kg() - whole.species()[0].top_mass_kg()).abs() < 1e-7);
    assert!((continued.species()[0].accounted_mass_kg() - 1.0).abs() < 1e-12);
    assert_eq!(continued.species()[0].wiped_mass_kg(), 0.0);
    let error = continued
        .replace_receiver(Face::Top, q("1"), "attempted vapour wipe".into())
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::NetworkDomain);
    assert!(error.reason.contains("non-vapour"));
}

#[test]
fn robin_eigenmode_verifies_second_order_spatial_convergence_with_half_cell_resistance() {
    // Independent continuum mode: c = cos(k*x) exp(-k²*t), A=L=D=h=1.
    // Sealed at x=0 and -c_x(1)=c(1) imply k*sin(k)-cos(k)=0.
    let characteristic = |k: f64| k * fs_math::det::sin(k) - fs_math::det::cos(k);
    let (mut low, mut high) = (0.0, std::f64::consts::FRAC_PI_2);
    for _ in 0..64 {
        let middle = (low + high) * 0.5;
        if characteristic(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    let k = (low + high) * 0.5;
    assert!(characteristic(k).abs() < 2e-14);
    let time = 0.3;
    let decay = fs_math::det::exp(-k * k * time);
    let analytic_total = fs_math::det::sin(k) / k;
    let expected_vapour = analytic_total * (1.0 - decay);
    let tight_step = TimeControl::new(0.0001, 0.0001, 1e-12, 1e-3, 1e-10, 1e-12, 100000).unwrap();
    let mut errors = Vec::new();
    for cells in [8, 16, 32, 64] {
        let dx = 1.0 / cells as f64;
        let sinc = fs_math::det::sin(k * dx * 0.5) / (k * dx * 0.5);
        let averages = (0..cells)
            .map(|index| sinc * fs_math::det::cos(k * (index as f64 + 0.5) * dx))
            .collect::<Vec<_>>();
        let masses = averages
            .iter()
            .map(|average| Rational::from_f64_exact(dx * average).unwrap())
            .collect();
        let problem = make_problem(
            BulkProfile::Cells(masses),
            q("1"),
            sealed(),
            evaporating("1"),
            cells,
        )
        .unwrap();
        let result = evolve(&problem, q("0.3"), &tight_step).unwrap();
        let row = &result.species()[0];
        let profile_error = row
            .final_cell_masses_kg()
            .iter()
            .zip(&averages)
            .map(|(mass, initial)| (mass / dx - initial * decay).abs())
            .fold(0.0, f64::max);
        let vapour_error = (row.top_mass_kg() - expected_vapour).abs();
        assert!((row.face_net_transfers_kg()[1] - row.top_mass_kg()).abs() < 1e-12);
        errors.push((profile_error, vapour_error));
    }
    for pair in errors.windows(2) {
        let profile_order = fs_math::det::ln(pair[0].0 / pair[1].0) / fs_math::det::ln(2.0);
        let vapour_order = fs_math::det::ln(pair[0].1 / pair[1].1) / fs_math::det::ln(2.0);
        assert!(
            (1.8..2.2).contains(&profile_order),
            "profile orders: {errors:?}"
        );
        assert!(
            (1.8..2.2).contains(&vapour_order),
            "vapour orders: {errors:?}"
        );
    }
}

fn cli_arguments() -> Vec<String> {
    [
        "--film-mass-kg",
        "1",
        "--chemical-sol-mass-kg",
        "0.05",
        "0.05",
        "--inventory-source",
        "synthetic evaporation inventory",
        "--diffusion-semantics",
        "fick-mutual",
        "polymer",
        "mass-per-current-volume",
        "--area-m2",
        "1",
        "--thickness-m",
        "1",
        "--cells",
        "8",
        "--temperature-k",
        "300",
        "--state",
        "dry",
        "--geometry-source",
        "unit-volume fixture",
        "--fixed-domain",
        "1",
        "1",
        "1",
        "0",
        "fixed nonswelling fixture",
        "--bin",
        "volatile-bin",
        "chemical-sol",
        "0.05",
        "0.05",
        "0.1",
        "0.1",
        "illustrative",
        "synthetic mutual D",
        "--bin-support",
        "volatile-bin",
        "290",
        "310",
        "0",
        "1000",
        "dry",
        "synthetic constant-D domain",
        "--bin-assumption",
        "volatile-bin",
        "one nonreacting species",
        "no reaction",
        "--select",
        "volatile-bin",
        "0.05",
        "0.1",
        "explicit synthetic realization",
        "--stable-gamma",
        "volatile-bin",
        "1",
        "1",
        "illustrative",
        "positive thermodynamic support",
        "--sealed",
        "volatile-bin",
        "substrate",
        "sealed backing",
        "--evaporating",
        "volatile-bin",
        "top",
        "0.3",
        "0",
        "effective film-side h with zero ambient",
        "--time-s",
        "10",
        "--time-control",
        "0.01",
        "0.1",
        "1e-10",
        "1e-5",
        "1e-12",
        "1e-12",
        "100000",
    ]
    .iter()
    .map(|value| (*value).to_owned())
    .collect()
}

#[test]
fn evaporation_cli_reports_the_effective_law_and_refuses_nonzero_ambient_or_zero_h() {
    let arguments = cli_arguments();
    let outcome = cli::execute(&arguments);
    assert_eq!(outcome.exit_code, 0, "{}", outcome.output);
    assert_eq!(outcome.output.lines().count(), 1);
    assert!(outcome.output.contains(r#""kind":"linear-evaporation""#));
    assert!(outcome.output.contains(r#""destination":"vapour""#));
    assert!(outcome.output.contains(r#""vapour_is_cumulative":true"#));
    assert!(
        outcome
            .output
            .contains(r#""concentration_basis":"film-side kg/m^3""#)
    );
    assert!(
        outcome
            .output
            .contains(r#""ambient_concentration":{"lo":"0","hi":"0","unit":"kg/m^3"}"#)
    );
    assert!(
        outcome
            .output
            .contains("effective film-side h with zero ambient")
    );
    let index = arguments
        .iter()
        .position(|flag| flag == "--evaporating")
        .unwrap();
    for (offset, value) in [(4, "0.01"), (3, "0")] {
        let mut invalid = arguments.clone();
        invalid[index + offset] = value.into();
        let outcome = cli::execute(&invalid);
        assert_eq!(outcome.exit_code, 2, "{}", outcome.output);
        assert!(outcome.output.contains("FCHEM-RUNG-OUT-OF-DOMAIN"));
    }
    let help = cli::execute(&["--help".into()]);
    assert!(
        help.output
            .contains("--evaporating ID FACE H_M_PER_S AMBIENT_C_KG_M3 SOURCE")
    );
    assert!(help.output.contains("not a gas-side coefficient"));
}

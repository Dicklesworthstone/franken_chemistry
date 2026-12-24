//! Conditional mechanics checks on synthetic ideal networks and Tg records.

use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_network::plateau::{
    GAS_CONSTANT_J_PER_MOL_K, MeasuredTg, NetworkDensity, PlateauQuery, PlateauResponse,
    StrandMolarMass,
};
use fchem_rung_network::recursion::solve;
use fchem_rung_network::{NetworkInput, NetworkSpecies};

fn q(text: &str) -> Rational {
    text.parse().unwrap()
}

fn range(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn fixture(lo: &str, hi: &str) -> NetworkInput {
    NetworkInput::new(
        vec![NetworkSpecies::new("A3", 3, q("1"), q("1000")).unwrap()],
        vec![NetworkSpecies::new("B3", 3, q("1"), q("1000")).unwrap()],
        QuantityInput::illustrative(range(lo, hi), "synthetic conversion").unwrap(),
    )
    .unwrap()
}

fn tg(lo: &str, hi: &str) -> MeasuredTg {
    MeasuredTg::new(
        "synthetic uniform network",
        "DSC midpoint",
        QuantityInput::measured(range(lo, hi), "synthetic Tg test record").unwrap(),
    )
    .unwrap()
}

fn query() -> PlateauQuery {
    PlateauQuery::new(
        "synthetic uniform network",
        QuantityInput::command(q("300")),
        range("1", "100"),
        Some(tg("230", "240")),
        Some(q("40")),
    )
    .unwrap()
}

fn reference_volume(value: Rational) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(value),
        "synthetic dry reference volume",
    )
    .unwrap()
}

fn reference_mass(value: Rational) -> QuantityInput {
    QuantityInput::illustrative(
        RationalInterval::point(value),
        "synthetic retained dry mass",
    )
    .unwrap()
}

#[test]
fn perfect_trifunctional_network_keeps_strands_junctions_and_phantom_amount_distinct() {
    let input = fixture("1", "1");
    let solution = solve(&input).unwrap();
    let density = NetworkDensity::from_solution_with_mass(
        &solution,
        reference_volume(q("1")),
        reference_mass(q("2000")),
    )
    .unwrap();
    assert_eq!(density.input(), &input);
    assert!(density.strand_mol_m3().contains(3.0));
    assert!(density.junction_mol_m3().contains(2.0));
    assert!(density.phantom_strand_mol_m3().contains(1.0));
    assert!(density.mass_density_kg_m3().unwrap().contains(2.0));
    let StrandMolarMass::Finite(mc) = density.strand_molar_mass() else {
        panic!("the full network needs a finite molar mass");
    };
    assert!(mc.contains(2.0 / 3.0));
    let response = PlateauResponse::from_density(density, query()).unwrap();
    let rt = 8.314_462_618_153_24 * 300.0;
    assert!(response.affine_permanent_shear_pa().contains(3.0 * rt));
    assert!(response.phantom_permanent_shear_pa().contains(rt));
    assert!(response.phantom_permanent_shear_pa().hi() < response.affine_permanent_shear_pa().lo());
    assert!(!response.admitted());
    assert_eq!(response.query().scope(), "synthetic uniform network");
}

#[test]
fn no_network_has_zero_permanent_shear_and_no_finite_strand_molar_mass() {
    let solution = solve(&fixture("0", "0.4")).unwrap();
    let density = NetworkDensity::from_solution(&solution, reference_volume(q("1"))).unwrap();
    assert_eq!(density.strand_molar_mass(), StrandMolarMass::NoNetwork);
    let response = PlateauResponse::from_density(density, query()).unwrap();
    assert_eq!(response.affine_permanent_shear_pa().lo(), 0.0);
    assert_eq!(response.affine_permanent_shear_pa().hi(), 0.0);
    assert_eq!(response.phantom_permanent_shear_pa().hi(), 0.0);

    let crossing = solve(&fixture("0.4", "1")).unwrap();
    let crossing = NetworkDensity::from_solution_with_mass(
        &crossing,
        reference_volume(q("1")),
        reference_mass(q("2000")),
    )
    .unwrap();
    assert!(matches!(
        crossing.strand_molar_mass(),
        StrandMolarMass::IncludesNoNetwork { .. }
    ));
}

#[test]
fn volume_scales_densities_but_cancels_from_molar_mass_and_si_constant_matches_gf05() {
    let solution = solve(&fixture("1", "1")).unwrap();
    let first = NetworkDensity::from_solution_with_mass(
        &solution,
        reference_volume(q("1")),
        reference_mass(q("2000")),
    )
    .unwrap();
    let doubled = NetworkDensity::from_solution_with_mass(
        &solution,
        reference_volume(q("2")),
        reference_mass(q("2000")),
    )
    .unwrap();
    assert!(doubled.strand_mol_m3().contains(1.5));
    assert!(doubled.mass_density_kg_m3().unwrap().contains(1.0));
    assert_eq!(first.strand_molar_mass(), doubled.strand_molar_mass());
    let uncertain = NetworkDensity::from_solution_with_mass(
        &solution,
        QuantityInput::specified(range("1", "2"), "synthetic volume tolerance").unwrap(),
        reference_mass(q("2000")),
    )
    .unwrap();
    assert_eq!(first.strand_molar_mass(), uncertain.strand_molar_mass());

    let volume = q(GAS_CONSTANT_J_PER_MOL_K)
        .checked_mul(q("900"))
        .unwrap()
        .checked_div(q("1000000"))
        .unwrap();
    let density = NetworkDensity::from_solution(&solution, reference_volume(volume)).unwrap();
    assert!((density.strand_mol_m3().midpoint() - 400.9078501424201).abs() < 1e-9);
    let response = PlateauResponse::from_density(density, query()).unwrap();
    assert!(response.affine_permanent_shear_pa().contains(1_000_000.0));
}

#[test]
fn dry_mass_requires_its_own_supported_source_and_does_not_change_strand_mechanics() {
    let solution = solve(&fixture("1", "1")).unwrap();
    let volume = reference_volume(q("1"));
    let volume_only = NetworkDensity::from_solution(&solution, volume.clone()).unwrap();
    assert!(volume_only.reference_mass_g().is_none());
    assert!(volume_only.mass_density_kg_m3().is_none());
    assert_eq!(
        volume_only.strand_molar_mass(),
        StrandMolarMass::MissingReferenceMass
    );

    let mass =
        QuantityInput::measured(range("1500", "1600"), "retained specimen dry mass").unwrap();
    let retained =
        NetworkDensity::from_solution_with_mass(&solution, volume.clone(), mass.clone()).unwrap();
    assert_eq!(retained.reference_mass_g(), Some(&mass));
    let density = retained.mass_density_kg_m3().unwrap();
    assert!(density.contains(1.5));
    assert!(density.contains(1.6));
    assert!(density.hi() < 2.0); // The 2 kg precursor inventory is not reused.
    let StrandMolarMass::Finite(mc) = retained.strand_molar_mass() else {
        panic!("a supported dry mass and positive strands should produce finite M_c");
    };
    assert!(mc.contains(0.5));
    assert!(mc.contains(1.6 / 3.0));
    let unweighted = PlateauResponse::from_density(volume_only, query()).unwrap();
    let weighted = PlateauResponse::from_density(retained, query()).unwrap();
    assert_eq!(
        unweighted.affine_permanent_shear_pa(),
        weighted.affine_permanent_shear_pa()
    );
    assert_eq!(
        unweighted.phantom_permanent_shear_pa(),
        weighted.phantom_permanent_shear_pa()
    );

    for invalid_mass in ["0", "-1", "2001"] {
        assert!(
            NetworkDensity::from_solution_with_mass(
                &solution,
                volume.clone(),
                reference_mass(q(invalid_mass)),
            )
            .is_err()
        );
    }
}

#[test]
fn plateau_premise_needs_the_matching_measured_method_and_explicit_temperature_margin() {
    let make = |tg, margin| {
        PlateauQuery::new(
            "synthetic uniform network",
            QuantityInput::command(q("300")),
            range("1", "100"),
            tg,
            margin,
        )
    };
    for failure in [
        make(None, Some(q("40"))),
        make(Some(tg("230", "240")), None),
        make(Some(tg("230", "240")), Some(q("0"))),
        make(Some(tg("230", "240")), Some(q("60"))),
        make(Some(tg("230", "240")), Some(q("61"))),
        make(Some(tg("234.15", "330.15")), Some(q("1"))),
    ] {
        assert_eq!(failure.unwrap_err().code, RefusalCode::PlateauPremise);
    }
    assert!(make(Some(tg("230", "240")), Some(q("59"))).is_ok());

    let estimated = QuantityInput::illustrative(range("230", "240"), "estimated Tg").unwrap();
    assert_eq!(
        MeasuredTg::new("synthetic uniform network", "DSC midpoint", estimated)
            .unwrap_err()
            .code,
        RefusalCode::PlateauPremise,
    );
    // 50 K would be far below the use temperature. 50 °C is not.
    let celsius = QuantityInput::measured(range("50", "60"), "DSC sheet").unwrap();
    let refused =
        MeasuredTg::new("synthetic uniform network", "DSC midpoint", celsius).unwrap_err();
    assert_eq!(refused.code, RefusalCode::PlateauPremise);
    assert!(refused.reason.contains("of 50 K"), "{refused:?}");
    assert!(refused.next_actions[0].contains("50 °C is 323.15 K"));
    // An epoxy cured to 120 °C is glassy at the use temperature.
    let celsius = QuantityInput::measured(range("120", "130"), "DSC sheet").unwrap();
    let refused =
        MeasuredTg::new("synthetic uniform network", "DSC midpoint", celsius).unwrap_err();
    assert!(refused.next_actions[0].contains("120 °C is 393.15 K"));

    // A use temperature in °C beside a glass transition in kelvin.
    let used_at = |kelvin| {
        PlateauQuery::new(
            "synthetic uniform network",
            QuantityInput::command(q(kelvin)),
            range("1", "100"),
            Some(tg("230", "240")),
            Some(q("40")),
        )
        .unwrap_err()
    };
    for (celsius, kelvin) in [
        ("27", "300.15 K"),
        ("-10", "263.15 K"),
        ("99.9", "373.05 K"),
    ] {
        let refused = used_at(celsius);
        assert_eq!(refused.code, RefusalCode::PlateauPremise);
        let what = format!("use temperature of {celsius} K");
        assert!(refused.reason.contains(&what), "{refused:?}");
        let fix = format!("{celsius} °C is {kelvin}");
        assert!(refused.next_actions[0].contains(&fix), "{refused:?}");
    }
    assert!(used_at("100").reason.contains("margin requires"));

    let measured = QuantityInput::measured(range("230", "240"), "synthetic record").unwrap();
    assert!(MeasuredTg::new("synthetic uniform network", "", measured.clone()).is_err());
    let wrong_phase = MeasuredTg::new("separate soft phase", "DSC midpoint", measured).unwrap();
    assert_eq!(
        make(Some(wrong_phase), Some(q("40"))).unwrap_err().code,
        RefusalCode::PlateauPremise
    );
}

#[test]
fn invalid_reference_volume_and_frequency_refuse() {
    let solution = solve(&fixture("1", "1")).unwrap();
    for volume in ["0", "-1"] {
        assert!(NetworkDensity::from_solution(&solution, reference_volume(q(volume))).is_err());
    }
    assert!(
        PlateauQuery::new(
            "synthetic uniform network",
            QuantityInput::command(q("300")),
            range("0", "100"),
            Some(tg("230", "240")),
            Some(q("40")),
        )
        .is_err()
    );
}

#[test]
fn equilibrium_young_uses_relaxed_bulk_and_only_permanent_shear() {
    use fchem_rung_network::equilibrium::{EquilibriumBulk, PermanentMember};

    let bulk = |scope, temps, conversions, low, high| {
        EquilibriumBulk::isotropic_dry(
            scope,
            temps,
            conversions,
            QuantityInput::specified(range(low, high), "synthetic relaxed bulk modulus").unwrap(),
        )
    };
    let scope = "synthetic uniform network";
    let temps = range("299", "301");
    let conversions = range("0", "1");
    let compressible = bulk(scope, temps, conversions, "2000", "4000").unwrap();
    let response = |lo, hi| {
        let solution = solve(&fixture(lo, hi)).unwrap();
        let density = NetworkDensity::from_solution(&solution, reference_volume(q("1"))).unwrap();
        PlateauResponse::from_density(density, query()).unwrap()
    };
    let full = response("1", "1");
    let rt = 8.314_462_618_153_24 * 300.0;
    for (member, shear) in [
        (PermanentMember::Affine(&full), 3.0 * rt),
        (PermanentMember::Phantom(&full), rt),
    ] {
        let band = compressible.young_pa(member).unwrap();
        let expected = |k| 9.0 * k * shear / (3.0 * k + shear);
        assert!(band.contains(expected(2000.0)));
        assert!(band.contains(expected(4000.0)));
        assert!((band.lo() - expected(2000.0)).abs() < 1e-7);
        assert!((band.hi() - expected(4000.0)).abs() < 1e-7);
        assert!(band.hi() < 3.0 * shear);
    }
    let no_gel = response("0", "0.4");
    let zero = compressible
        .young_pa(PermanentMember::Affine(&no_gel))
        .unwrap();
    assert_eq!((zero.lo(), zero.hi()), (0.0, 0.0));
    let crossing = response("0.4", "1");
    let mixed = compressible
        .young_pa(PermanentMember::Affine(&crossing))
        .unwrap();
    assert_eq!(mixed.lo(), 0.0);
    assert!(mixed.hi() > 0.0);
    for unsupported in [
        bulk("other phase", temps, conversions, "2", "4"),
        bulk(scope, range("301", "305"), conversions, "2", "4"),
        bulk(scope, temps, range("0", "0.9"), "2", "4"),
    ] {
        let refusal = unsupported
            .unwrap()
            .young_pa(PermanentMember::Affine(&full))
            .unwrap_err();
        assert_eq!(refusal.code, RefusalCode::RungSlotSemantics);
    }
    assert!(bulk(scope, temps, conversions, "0", "100").is_err());
    let celsius = bulk(scope, range("20", "30"), conversions, "2", "4").unwrap_err();
    assert_eq!(celsius.code, RefusalCode::RungSlotSemantics);
    assert!(celsius.next_actions[0].contains("20 °C is 293.15 K"));
    assert!(bulk(scope, range("100", "301"), conversions, "2", "4").is_ok());
    assert!(bulk(scope, temps, range("0", "1.1"), "2", "4").is_err());
    assert!(
        EquilibriumBulk::isotropic_dry(scope, temps, conversions, QuantityInput::command(q("2")))
            .is_err()
    );
}

#[test]
fn undrained_shear_resolves_the_constrained_film_in_its_current_frame() {
    use fchem_rung_network::deformation::{GaussianMember, NetworkPrestate};

    let solution = solve(&fixture("1", "1")).unwrap();
    let density = NetworkDensity::from_solution(&solution, reference_volume(q("1"))).unwrap();
    let response = PlateauResponse::from_density(density, query()).unwrap();
    let state = |rows: [[&str; 3]; 3]| NetworkPrestate {
        scope: query().scope().to_owned(),
        frame: "laboratory XYZ".into(),
        checkpoint: "after conditioning".into(),
        source: "synthetic imposed gradient".into(),
        gradient: rows.map(|row| row.map(q)),
    };
    let rt = 8.314_462_618_153_24 * 300.0;
    let iso = state([["2", "0", "0"], ["0", "2", "0"], ["0", "0", "2"]]);
    let iso = iso.apply(&response, GaussianMember::Phantom).unwrap();
    assert_eq!(iso.jacobian(), q("8"));
    let g12 = iso.simple_shear(0, 1).unwrap().tangent_pa;
    assert!(g12.contains(0.5 * rt));
    assert!(!g12.contains(rt / 8.0));

    let film = state([["1", "0", "0"], ["0", "1", "0"], ["0", "0", "3"]]);
    let g0 = 3.0 * rt;
    let film = film.apply(&response, GaussianMember::Affine).unwrap();
    let xz = film.simple_shear(0, 2).unwrap();
    let zx = film.simple_shear(2, 0).unwrap();
    assert!(xz.tangent_pa.contains(3.0 * g0));
    assert!(zx.tangent_pa.contains(g0 / 3.0));
    assert!(xz.normal_stress_difference_pa.contains(8.0 * g0 / 3.0));
    assert!(zx.normal_stress_difference_pa.contains(-8.0 * g0 / 3.0));
    assert_eq!(xz.initial_shear_stress_pa.hi(), 0.0);

    // Rotate the same film about y with cos=4/5, sin=3/5. Its volume is
    // invariant, but its xz response in the laboratory frame changes.
    let rotated = state([["4/5", "0", "9/5"], ["0", "1", "0"], ["-3/5", "0", "12/5"]]);
    let rotated = rotated.apply(&response, GaussianMember::Affine).unwrap();
    assert_eq!(rotated.jacobian(), q("3"));
    let xz = rotated.simple_shear(0, 2).unwrap();
    assert!(xz.tangent_pa.contains(g0 * 51.0 / 25.0));
    assert!(xz.initial_shear_stress_pa.contains(g0 * 32.0 / 25.0));
    assert!(rotated.simple_shear(1, 1).is_err());
    assert!(rotated.simple_shear(3, 1).is_err());

    for bad in [
        state([["0", "0", "0"], ["0", "1", "0"], ["0", "0", "1"]]),
        state([["-1", "0", "0"], ["0", "1", "0"], ["0", "0", "1"]]),
        NetworkPrestate {
            scope: "other phase".into(),
            ..rotated.prestate().clone()
        },
    ] {
        assert_eq!(
            bad.apply(&response, GaussianMember::Affine)
                .unwrap_err()
                .code,
            RefusalCode::RungSlotSemantics
        );
    }
}

#[test]
fn loaded_bonded_film_resolves_stress_per_current_and_dry_area() {
    use fchem_rung_network::deformation::{FaceNormalLoad, GaussianMember, NetworkPrestate};

    let solution = solve(&fixture("1", "1")).unwrap();
    let density = NetworkDensity::from_solution(&solution, reference_volume(q("1"))).unwrap();
    let response = PlateauResponse::from_density(density, query()).unwrap();
    let state = |rows: [[&str; 3]; 3]| NetworkPrestate {
        scope: query().scope().to_owned(),
        frame: "lab xyz".into(),
        checkpoint: "conditioned film".into(),
        source: "synthetic geometry".into(),
        gradient: rows.map(|row| row.map(q)),
    };
    let film = state([["1", "0", "0"], ["0", "1", "0"], ["0", "0", "3"]]);
    let model = film.apply(&response, GaussianMember::Phantom).unwrap();
    let mut load = FaceNormalLoad {
        frame: "lab xyz".into(),
        checkpoint: "conditioned film".into(),
        outward: [q("0"), q("0"), q("2")],
        normal_stress_pa: QuantityInput::specified(range("-120", "-80"), "external pressure")
            .unwrap(),
    };
    let g = 8.314_462_618_153_24 * 300.0;
    let stress = model.under_normal_load(&load).unwrap();
    for t in [-120.0, -80.0] {
        assert!(stress.cauchy_pa[0][0].contains(t - 8.0 * g / 3.0));
        assert!(stress.first_piola_pa[0][0].contains(3.0 * t - 8.0 * g));
        assert!(stress.cauchy_pa[2][2].contains(t));
        assert!(stress.first_piola_pa[2][2].contains(t));
        assert!(stress.face_traction_pa[2].contains(t));
    }
    assert_eq!(stress.face_traction_pa[0].hi(), 0.0);

    // A sheared state and oblique face have nonzero tangential traction. Only
    // the normal component is prescribed. P·Fᵀ = Jσ in every component.
    let sheared = state([["1", "1", "0"], ["0", "1", "0"], ["0", "0", "2"]]);
    let model = sheared.apply(&response, GaussianMember::Phantom).unwrap();
    load.outward = [q("3"), q("4"), q("0")];
    load.normal_stress_pa = QuantityInput::measured(range("17", "17"), "normal load cell").unwrap();
    let oblique = model.under_normal_load(&load).unwrap();
    let t = oblique.face_traction_pa;
    assert!((0.6 * t[0].midpoint() + 0.8 * t[1].midpoint() - 17.0).abs() < 1e-8);
    assert!((0.8 * t[0].midpoint() - 0.6 * t[1].midpoint()).abs() > 1.0);
    let f = [[1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 2.0]];
    for i in 0..3 {
        for j in 0..3 {
            let pullback: f64 = (0..3)
                .map(|k| oblique.first_piola_pa[i][k].midpoint() * f[j][k])
                .sum();
            assert!((pullback - 2.0 * oblique.cauchy_pa[i][j].midpoint()).abs() < 1e-8);
        }
    }
    load.outward = [q("-6"), q("-8"), q("0")];
    let reverse = model.under_normal_load(&load).unwrap();
    assert_eq!(reverse.cauchy_pa, oblique.cauchy_pa);
    assert!((reverse.face_traction_pa[0].midpoint() + t[0].midpoint()).abs() < 1e-8);
    load.outward = [Rational::ZERO; 3];
    assert!(model.under_normal_load(&load).is_err());
    load.outward[2] = Rational::ONE;
    load.checkpoint = "different checkpoint".into();
    assert!(model.under_normal_load(&load).is_err());
}

#[test]
fn commands_cannot_establish_reference_volume_or_retained_mass_even_without_a_network() {
    for (low, high) in [("1", "1"), ("0", "0.4")] {
        let solution = solve(&fixture(low, high)).unwrap();
        let volume = reference_volume(q("1"));
        let mass = reference_mass(q("2000"));
        for (field, result) in [
            (
                "reference volume",
                NetworkDensity::from_solution(&solution, QuantityInput::command(q("1"))),
            ),
            (
                "reference volume",
                NetworkDensity::from_solution_with_mass(
                    &solution,
                    QuantityInput::command(q("1")),
                    mass.clone(),
                ),
            ),
            (
                "retained dry mass",
                NetworkDensity::from_solution_with_mass(
                    &solution,
                    volume.clone(),
                    QuantityInput::command(q("2000")),
                ),
            ),
        ] {
            let error = result.unwrap_err();
            assert_eq!(error.code, RefusalCode::RungSlotSemantics);
            assert!(error.reason.contains(field), "{}", error.reason);
            assert!(error.reason.contains("command"), "{}", error.reason);
            assert!(!error.next_actions.is_empty());
        }
    }
}

#[test]
fn sourced_reference_supports_preserve_their_kind_and_provenance() {
    let solution = solve(&fixture("1", "1")).unwrap();
    let volumes = [
        QuantityInput::specified(range("1", "2"), "synthetic volume specification").unwrap(),
        QuantityInput::measured(range("1", "2"), "synthetic volume measurement fixture").unwrap(),
        QuantityInput::illustrative(range("1", "2"), "synthetic volume model support").unwrap(),
        QuantityInput::derived(
            range("1", "2"),
            "synthetic independent geometry calculation",
        )
        .unwrap(),
    ];
    let masses = [
        QuantityInput::specified(
            range("1500", "1600"),
            "synthetic retained-mass specification",
        )
        .unwrap(),
        QuantityInput::measured(
            range("1500", "1600"),
            "synthetic dry-mass measurement fixture",
        )
        .unwrap(),
        QuantityInput::illustrative(
            range("1500", "1600"),
            "synthetic retained-mass model support",
        )
        .unwrap(),
        QuantityInput::derived(
            range("1500", "1600"),
            "synthetic independent retained-mass balance",
        )
        .unwrap(),
    ];
    for volume in &volumes {
        let without_mass = NetworkDensity::from_solution(&solution, volume.clone()).unwrap();
        assert_eq!(without_mass.reference_volume_m3(), volume);
        assert!(without_mass.reference_mass_g().is_none());
        assert!(without_mass.mass_density_kg_m3().is_none());
        assert_eq!(
            without_mass.strand_molar_mass(),
            StrandMolarMass::MissingReferenceMass
        );
        for mass in &masses {
            let density =
                NetworkDensity::from_solution_with_mass(&solution, volume.clone(), mass.clone())
                    .unwrap();
            assert_eq!(density.reference_volume_m3(), volume);
            assert_eq!(density.reference_mass_g(), Some(mass));
            assert_eq!(density.strand_mol_m3(), without_mass.strand_mol_m3());
            assert!(density.mass_density_kg_m3().unwrap().contains(0.75));
            assert!(density.mass_density_kg_m3().unwrap().contains(1.6));
            let StrandMolarMass::Finite(molar_mass) = density.strand_molar_mass() else {
                panic!("positive supported dry mass and strands require finite M_c");
            };
            assert!(molar_mass.contains(0.5));
            assert!(molar_mass.contains(1.6 / 3.0));
            assert!(
                !PlateauResponse::from_density(density, query())
                    .unwrap()
                    .admitted()
            );
        }
    }
}

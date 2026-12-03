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

#[test]
fn perfect_trifunctional_network_keeps_strands_junctions_and_phantom_amount_distinct() {
    let input = fixture("1", "1");
    let solution = solve(&input).unwrap();
    let density = NetworkDensity::from_solution_with_mass(
        &solution,
        QuantityInput::command(q("1")),
        QuantityInput::command(q("2000")),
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
    let density = NetworkDensity::from_solution(&solution, QuantityInput::command(q("1"))).unwrap();
    assert_eq!(density.strand_molar_mass(), StrandMolarMass::NoNetwork);
    let response = PlateauResponse::from_density(density, query()).unwrap();
    assert_eq!(response.affine_permanent_shear_pa().lo(), 0.0);
    assert_eq!(response.affine_permanent_shear_pa().hi(), 0.0);
    assert_eq!(response.phantom_permanent_shear_pa().hi(), 0.0);

    let crossing = solve(&fixture("0.4", "1")).unwrap();
    let crossing = NetworkDensity::from_solution_with_mass(
        &crossing,
        QuantityInput::command(q("1")),
        QuantityInput::command(q("2000")),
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
        QuantityInput::command(q("1")),
        QuantityInput::command(q("2000")),
    )
    .unwrap();
    let doubled = NetworkDensity::from_solution_with_mass(
        &solution,
        QuantityInput::command(q("2")),
        QuantityInput::command(q("2000")),
    )
    .unwrap();
    assert!(doubled.strand_mol_m3().contains(1.5));
    assert!(doubled.mass_density_kg_m3().unwrap().contains(1.0));
    assert_eq!(first.strand_molar_mass(), doubled.strand_molar_mass());
    let uncertain = NetworkDensity::from_solution_with_mass(
        &solution,
        QuantityInput::specified(range("1", "2"), "synthetic volume tolerance").unwrap(),
        QuantityInput::command(q("2000")),
    )
    .unwrap();
    assert_eq!(first.strand_molar_mass(), uncertain.strand_molar_mass());

    let volume = q(GAS_CONSTANT_J_PER_MOL_K)
        .checked_mul(q("900"))
        .unwrap()
        .checked_div(q("1000000"))
        .unwrap();
    let density = NetworkDensity::from_solution(&solution, QuantityInput::command(volume)).unwrap();
    assert!((density.strand_mol_m3().midpoint() - 400.9078501424201).abs() < 1e-9);
    let response = PlateauResponse::from_density(density, query()).unwrap();
    assert!(response.affine_permanent_shear_pa().contains(1_000_000.0));
}

#[test]
fn dry_mass_requires_its_own_supported_source_and_does_not_change_strand_mechanics() {
    let solution = solve(&fixture("1", "1")).unwrap();
    let volume = QuantityInput::command(q("1"));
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
                QuantityInput::command(q(invalid_mass)),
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
        assert!(
            NetworkDensity::from_solution(&solution, QuantityInput::command(q(volume))).is_err()
        );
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

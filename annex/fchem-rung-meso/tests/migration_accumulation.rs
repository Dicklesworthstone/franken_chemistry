//! Independent mass-allocation and GF-52 controls for the early-time screen.
use fchem_claim::slot::{AxisId, ConcentrationBasis, DiffusionKind, DiffusionSpec, FluxFrame};
use fchem_elements::enclosure::Interval;
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use fchem_formulation::QuantityInput;
use fchem_rung_meso::migration::{
    ConstantDiffusion, Face, FixedDomain, MobileOrigin, MobileSpecies, MobileSpeciesInventory,
    SinkExperiment, accumulate, point_accumulation,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}
fn r(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}
fn as_f64(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
fn diffusivity(lo: &str, hi: &str) -> ConstantDiffusion {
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
        QuantityInput::illustrative(r(lo, hi), "synthetic mutual-D support").unwrap(),
        r("280", "320"),
        r("0", "1000"),
        "dry".to_owned(),
        "constant-D numerical control over the declared region".to_owned(),
    )
    .unwrap()
}
fn bin(
    id: &str,
    origin: MobileOrigin,
    mass: RationalInterval,
    d: ConstantDiffusion,
) -> MobileSpecies {
    MobileSpecies::new(
        id,
        origin,
        mass,
        d,
        "explicit synthetic chemistry and fragment bin",
        "no reaction or binding in this numerical control",
    )
    .unwrap()
}
fn inventory(chemical: RationalInterval, bins: Vec<MobileSpecies>) -> MobileSpeciesInventory {
    MobileSpeciesInventory::new(q("1"), chemical, bins, "synthetic initial film inventory").unwrap()
}
fn experiment(cutoff: &str) -> SinkExperiment {
    SinkExperiment::new(
        q("1"),
        q("0.001"),
        q("298"),
        "dry".to_owned(),
        Face::Top,
        q(cutoff),
        FixedDomain::new(
            q("1"),
            r("1", "1"),
            q("0"),
            "fixed-volume control".to_owned(),
        )
        .unwrap(),
        "uniform initial film and one perfect absorbing face".to_owned(),
    )
    .unwrap()
}
fn gf52_a() -> MobileSpeciesInventory {
    inventory(
        r("0.05", "0.05"),
        vec![bin(
            "fast",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            diffusivity("1/10000000000000", "1/10000000000000"),
        )],
    )
}
fn gf52_b() -> MobileSpeciesInventory {
    inventory(
        r("0.05", "0.05"),
        vec![
            bin(
                "fast",
                MobileOrigin::ChemicalSol,
                r("0.025", "0.025"),
                diffusivity("1/10000000000000", "1/10000000000000"),
            ),
            bin(
                "slow",
                MobileOrigin::ChemicalSol,
                r("0.025", "0.025"),
                diffusivity("1/1000000000000000", "1/1000000000000000"),
            ),
        ],
    )
}

#[test]
fn gf52_equal_sol_inventories_give_ratio_055_at_every_supported_time() {
    let a = gf52_a();
    let b = gf52_b();
    let setup = experiment("0.01");
    for time in ["1", "4", "25", "100", "1000"] {
        let first = point_accumulation(&a, &setup, q(time)).unwrap();
        let second = point_accumulation(&b, &setup, q(time)).unwrap();
        let ratio = second.transferred_mass_kg() / first.transferred_mass_kg();
        assert!(ratio.contains(0.55), "{time}: {ratio:?}");
        assert!(ratio.width() < 1e-12);
        let expected = 2.0 * 50.0 * (1e-13 * as_f64(q(time)) / std::f64::consts::PI).sqrt();
        assert!(first.accumulation_kg_m2().contains(expected));
        assert!(first.transferred_mass_kg().lo() > second.transferred_mass_kg().hi());
        assert_eq!(first.inventory(), &a);
        assert_eq!(first.experiment(), &setup);
        assert_eq!(first.time_s(), q(time));
        assert!(!first.admitted());
        assert!(!first.is_underidentified());
        assert_eq!(first.assay_recommendation(), None);
    }
}

#[test]
fn zero_time_and_zero_diffusion_have_exactly_zero_release() {
    let zero_time = accumulate(&gf52_a(), &experiment("0.01"), q("0")).unwrap();
    assert_eq!(zero_time.transferred_mass_kg(), Interval::point(0.0));
    assert_eq!(zero_time.accumulation_kg_m2(), Interval::point(0.0));
    assert_eq!(
        zero_time.species()[0].fraction_transferred(),
        Interval::point(0.0)
    );
    assert!(zero_time.bulk_mass_kg().contains(0.05));

    let immobile = inventory(
        r("0.05", "0.05"),
        vec![bin(
            "immobile",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            diffusivity("0", "0"),
        )],
    );
    let no_release = accumulate(&immobile, &experiment("0.01"), q("1000000")).unwrap();
    assert_eq!(no_release.transferred_mass_kg(), Interval::point(0.0));
    assert_eq!(no_release.max_fourier_number(), Interval::point(0.0));
    assert_eq!(
        accumulate(&immobile, &experiment("0.01"), q("-1"))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

#[test]
fn identical_bin_splitting_preserves_release_and_each_species_ledger() {
    let split = inventory(
        r("0.05", "0.05"),
        vec![
            bin(
                "one",
                MobileOrigin::ChemicalSol,
                r("0.01", "0.01"),
                diffusivity("1/10000000000000", "1/10000000000000"),
            ),
            bin(
                "two",
                MobileOrigin::ChemicalSol,
                r("0.04", "0.04"),
                diffusivity("1/10000000000000", "1/10000000000000"),
            ),
        ],
    );
    let combined = accumulate(&gf52_a(), &experiment("0.01"), q("100")).unwrap();
    let divided = accumulate(&split, &experiment("0.01"), q("100")).unwrap();
    assert!((combined.transferred_mass_kg() - divided.transferred_mass_kg()).contains(0.0));
    assert!((combined.bulk_mass_kg() - divided.bulk_mass_kg()).contains(0.0));
    for row in divided.species() {
        let initial = as_f64(row.initial_mass_kg().lo());
        assert!((row.transferred_mass_kg() + row.bulk_mass_kg()).contains(initial));
        assert!(row.bulk_mass_kg().lo() > 0.0);
        assert!(row.fraction_transferred().lo() > 0.0);
    }
}

#[test]
fn empty_and_exactly_absent_mobile_inventories_keep_zero_mass_without_subnormal_ghosts() {
    let empty = inventory(r("0", "0"), vec![]);
    for time in ["0", "1", "1000000"] {
        let result = accumulate(&empty, &experiment("0.01"), q(time)).unwrap();
        assert!(result.species().is_empty());
        assert_eq!(result.transferred_mass_kg(), Interval::point(0.0));
        assert_eq!(result.accumulation_kg_m2(), Interval::point(0.0));
        assert_eq!(result.bulk_mass_kg(), Interval::point(0.0));
        assert_eq!(result.max_fourier_number(), Interval::point(0.0));
    }
    // A declared possible bin can also be forced to exact absence by the
    // chemical-sol total. Its identity and provider remain, its mass does not.
    let absent = inventory(
        r("0", "0"),
        vec![bin(
            "absent",
            MobileOrigin::ChemicalSol,
            r("0", "0.05"),
            diffusivity("1/10000000000000", "1/10000000000000"),
        )],
    );
    let result = accumulate(&absent, &experiment("0.01"), q("100")).unwrap();
    assert_eq!(result.transferred_mass_kg(), Interval::point(0.0));
    assert_eq!(result.accumulation_kg_m2(), Interval::point(0.0));
    assert_eq!(result.bulk_mass_kg(), Interval::point(0.0));
    assert_eq!(
        result.species()[0].transferred_mass_kg(),
        Interval::point(0.0)
    );
    assert_eq!(result.species()[0].bulk_mass_kg(), Interval::point(0.0));
}

#[test]
fn diffusion_support_including_zero_retains_the_immobile_tail_and_finite_positive_release() {
    let uncertain = inventory(
        r("0.05", "0.05"),
        vec![bin(
            "possibly-immobile",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            diffusivity("0", "1/10000000000000"),
        )],
    );
    let result = accumulate(&uncertain, &experiment("0.01"), q("100")).unwrap();
    let positive_endpoint = accumulate(&gf52_a(), &experiment("0.01"), q("100")).unwrap();
    assert_eq!(result.transferred_mass_kg().lo(), 0.0);
    assert_eq!(result.species()[0].fraction_transferred().lo(), 0.0);
    assert!(result.transferred_mass_kg().hi().is_finite());
    assert!(result.transferred_mass_kg().hi() > 0.0);
    assert!(
        result
            .transferred_mass_kg()
            .contains(positive_endpoint.transferred_mass_kg().midpoint())
    );
    assert!(result.bulk_mass_kg().contains(0.05));
    assert!(result.bulk_mass_kg().lo() > 0.0);
    assert!(!result.is_underidentified());
}

#[test]
fn unresolved_split_returns_true_simplex_extrema_and_refuses_a_point() {
    let unresolved = inventory(
        r("0.05", "0.05"),
        vec![
            bin(
                "fast",
                MobileOrigin::ChemicalSol,
                r("0", "0.05"),
                diffusivity("1/10000000000000", "1/10000000000000"),
            ),
            bin(
                "slow",
                MobileOrigin::ChemicalSol,
                r("0", "0.05"),
                diffusivity("1/1000000000000000", "1/1000000000000000"),
            ),
        ],
    );
    let result = accumulate(&unresolved, &experiment("0.01"), q("100")).unwrap();
    let fast = 0.05 * 2.0 * (1e-13_f64 * 100.0 / std::f64::consts::PI).sqrt() / 0.001;
    let slow = fast / 10.0;
    assert!(result.transferred_mass_kg().contains(slow));
    assert!(result.transferred_mass_kg().contains(fast));
    assert!(result.transferred_mass_kg().lo() > slow * 0.999999999);
    assert!(result.transferred_mass_kg().hi() < fast * 1.000000001);
    // Independent [0,0.05] bin boxes would falsely allow zero or both maxima.
    assert!(result.transferred_mass_kg().lo() > 0.0);
    assert!(result.transferred_mass_kg().hi() < fast + slow);
    assert!(result.is_underidentified());
    assert!(result.assay_recommendation().unwrap().contains("LC-MS"));
    let refusal = point_accumulation(&unresolved, &experiment("0.01"), q("100")).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::SourceUnresolved);
    assert!(refusal.next_actions[0].contains("extremal range"));
}

#[test]
fn constrained_three_bin_range_contains_seeded_allocations_and_independent_additive() {
    let uncertain = inventory(
        r("0.04", "0.06"),
        vec![
            bin(
                "a",
                MobileOrigin::ChemicalSol,
                r("0.005", "0.025"),
                diffusivity("1/10000000000000", "1/10000000000000"),
            ),
            bin(
                "b",
                MobileOrigin::ChemicalSol,
                r("0.01", "0.03"),
                diffusivity("4/100000000000000", "4/100000000000000"),
            ),
            bin(
                "c",
                MobileOrigin::ChemicalSol,
                r("0", "0.025"),
                diffusivity("1/1000000000000000", "1/1000000000000000"),
            ),
            bin(
                "additive",
                MobileOrigin::Additive,
                r("0.002", "0.004"),
                diffusivity("4/10000000000000", "4/10000000000000"),
            ),
        ],
    );
    let result = accumulate(&uncertain, &experiment("0.01"), q("100")).unwrap();
    let factors = [1e-13_f64, 4e-14, 1e-15, 4e-13]
        .map(|d| 2.0 * (d * 100.0 / std::f64::consts::PI).sqrt() / 0.001);
    let mut state = 0x3530_0252_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as u32
    };
    let mut tested = 0;
    for _ in 0..10000 {
        let ticks = [
            50 + next() % 201,
            100 + next() % 201,
            next() % 251,
            20 + next() % 21,
        ];
        let chemical = ticks[0] + ticks[1] + ticks[2];
        if !(400..=600).contains(&chemical) {
            continue;
        }
        let released: f64 = ticks
            .iter()
            .zip(factors)
            .map(|(m, f)| *m as f64 / 10000.0 * f)
            .sum();
        let retained: f64 = ticks
            .iter()
            .zip(factors)
            .map(|(m, f)| *m as f64 / 10000.0 * (1.0 - f))
            .sum();
        assert!(
            result.transferred_mass_kg().contains(released),
            "seed 0x35300252, ticks {ticks:?}"
        );
        assert!(
            result.bulk_mass_kg().contains(retained),
            "seed 0x35300252, ticks {ticks:?}"
        );
        tested += 1;
        if tested == 256 {
            break;
        }
    }
    assert_eq!(tested, 256);
}

#[test]
fn property_uncertainty_is_propagated_without_inventing_an_unknown_mass_split() {
    let property_range = inventory(
        r("0.05", "0.05"),
        vec![bin(
            "resolved",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            diffusivity("1/1000000000000000", "1/10000000000000"),
        )],
    );
    let result = point_accumulation(&property_range, &experiment("0.01"), q("100")).unwrap();
    assert!(!result.is_underidentified());
    assert!(result.transferred_mass_kg().hi() > result.transferred_mass_kg().lo() * 9.9);
    assert_eq!(result.assay_recommendation(), None);
}

#[test]
fn early_time_cutoff_and_inventory_depletion_are_refused_without_clipping() {
    let control = gf52_a();
    assert!(accumulate(&control, &experiment("0.01"), q("100000")).is_ok());
    let beyond = accumulate(&control, &experiment("0.01"), q("100001")).unwrap_err();
    assert_eq!(beyond.code, RefusalCode::NetworkDomain);
    assert!(beyond.reason.contains("Fourier"));
    let depleted = inventory(
        r("0.05", "0.05"),
        vec![bin(
            "depleted",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            diffusivity("8/10000000", "8/10000000"),
        )],
    );
    let refusal = accumulate(&depleted, &experiment("0.9"), q("1")).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::NetworkDomain);
    assert!(refusal.reason.contains("available mass"));
}

#[test]
fn query_checks_whole_depletion_concentration_path_temperature_and_state() {
    let control = gf52_a();
    let ordinary = diffusivity("1/10000000000000", "1/10000000000000");
    // The exact initial concentration is 0.05 kg / 0.001 m3 = 50 kg/m3.
    // Supporting that closed boundary must work without expanding it by an
    // arbitrary numerical tolerance; even a slightly smaller upper bound fails.
    for (upper, expected) in [("50", true), ("49.999999999", false)] {
        let edge = ConstantDiffusion::new(
            ordinary.spec().clone(),
            ordinary.d_m2_s().clone(),
            r("280", "320"),
            r("0", upper),
            "dry".to_owned(),
            "exact loading boundary control".to_owned(),
        )
        .unwrap();
        assert_eq!(
            edge.validate_query_exact(q("298"), r("0", "50"), "dry")
                .is_ok(),
            expected
        );
        let edge_inventory = inventory(
            r("0.05", "0.05"),
            vec![bin(
                "edge",
                MobileOrigin::ChemicalSol,
                r("0.05", "0.05"),
                edge,
            )],
        );
        assert_eq!(
            accumulate(&edge_inventory, &experiment("0.01"), q("1")).is_ok(),
            expected
        );
    }
    let partial_path = ConstantDiffusion::new(
        ordinary.spec().clone(),
        ordinary.d_m2_s().clone(),
        r("280", "320"),
        r("1", "1000"),
        "dry".to_owned(),
        "supports initial loading but excludes the depleted boundary".to_owned(),
    )
    .unwrap();
    let incomplete_support = inventory(
        r("0.05", "0.05"),
        vec![bin(
            "partial",
            MobileOrigin::ChemicalSol,
            r("0.05", "0.05"),
            partial_path,
        )],
    );
    assert!(accumulate(&incomplete_support, &experiment("0.01"), q("1")).is_err());
    let kinematics = FixedDomain::new(q("1"), r("1", "1"), q("0"), "fixed".to_owned()).unwrap();
    for (area, temperature, state) in [
        ("1", "500", "dry"),
        ("1", "298", "wet"),
        ("0.01", "298", "dry"),
    ] {
        let setup = SinkExperiment::new(
            q(area),
            q("0.001"),
            q(temperature),
            state.to_owned(),
            Face::Top,
            q("0.01"),
            kinematics.clone(),
            "validity refusal control".to_owned(),
        )
        .unwrap();
        assert!(
            accumulate(&control, &setup, q("1")).is_err(),
            "{area}, {temperature}, {state}"
        );
    }
}

#[test]
fn fixed_domain_error_is_preserved_separately_from_numerical_enclosures() {
    let bounded = FixedDomain::new(
        q("1"),
        r("1", "1.5"),
        q("0.4"),
        "declared volume-change support".to_owned(),
    )
    .unwrap();
    let setup = SinkExperiment::new(
        q("1"),
        q("0.001"),
        q("298"),
        "dry".to_owned(),
        Face::Substrate,
        q("0.01"),
        bounded.clone(),
        "early-time approximation".to_owned(),
    )
    .unwrap();
    let result = accumulate(&gf52_a(), &setup, q("100")).unwrap();
    assert_eq!(result.kinematic_relative_error_bound(), q("1/3"));
    assert_eq!(result.experiment().kinematics(), &bounded);
    assert_eq!(result.experiment().face(), Face::Substrate);
    assert_eq!(
        FixedDomain::new(
            q("1"),
            r("1", "1.5"),
            q("0.3"),
            "insufficient bound".to_owned()
        )
        .unwrap_err()
        .code,
        RefusalCode::TransportKinematics
    );
}

#[test]
fn invalid_geometry_early_time_declaration_or_source_cannot_construct() {
    let kinematics = FixedDomain::new(q("1"), r("1", "1"), q("0"), "fixed".to_owned()).unwrap();
    for (area, thickness, temperature, cutoff, state, source) in [
        ("0", "0.001", "298", "0.01", "dry", "control"),
        ("1", "0", "298", "0.01", "dry", "control"),
        ("1", "0.001", "0", "0.01", "dry", "control"),
        ("1", "0.001", "298", "0", "dry", "control"),
        ("1", "0.001", "298", "1", "dry", "control"),
        ("1", "0.001", "298", "0.01", "", "control"),
        ("1", "0.001", "298", "0.01", "dry", ""),
    ] {
        assert!(
            SinkExperiment::new(
                q(area),
                q(thickness),
                q(temperature),
                state.to_owned(),
                Face::Top,
                q(cutoff),
                kinematics.clone(),
                source.to_owned()
            )
            .is_err()
        );
    }
}

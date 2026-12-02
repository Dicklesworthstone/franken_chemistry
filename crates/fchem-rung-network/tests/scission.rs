use fchem_elements::{Rational as R, RationalInterval as I, RefusalCode};
use fchem_formulation::{InputKind, QuantityInput};
use fchem_rung_network::{
    NetworkInput, NetworkRegime, NetworkSpecies, RandomBondScission, ReverseGelPoint, solve,
    solve_scission,
};
use fs_ivl::Interval;

fn q(value: &str) -> R {
    value.parse().unwrap()
}

fn input(f: u32, lo: &str, hi: &str) -> NetworkInput {
    NetworkInput::new(
        vec![NetworkSpecies::new("a", f, R::ONE, q("10")).unwrap()],
        vec![NetworkSpecies::new("b", f, R::ONE, q("20")).unwrap()],
        QuantityInput::measured(I::new(q(lo), q(hi)).unwrap(), "initial conversion assay").unwrap(),
    )
    .unwrap()
}

fn loss(lo: &str, hi: &str) -> RandomBondScission {
    RandomBondScission::uniform_independent_ab(
        QuantityInput::illustrative(I::new(q(lo), q(hi)).unwrap(), "declared bond loss").unwrap(),
    )
    .unwrap()
}

fn near(interval: Interval, value: f64) {
    assert!(interval.contains(value), "{value} outside {interval:?}");
    assert!(interval.width() < 1e-8, "unexpectedly wide {interval:?}");
}

#[test]
fn exact_a3_b3_scission_matches_independent_closed_form_and_preserves_sources() {
    let initial = input(3, "1", "1");
    let scission = loss("1/4", "1/4");
    let result = solve_scission(&initial, &scission).unwrap();
    assert_eq!(result.initial(), &initial);
    assert_eq!(result.scission(), &scission);
    assert_eq!(
        result.initial().conversion_a().kind(),
        InputKind::Measurement
    );
    assert_eq!(result.occupied_bond_probability_a(), I::point(q("3/4")));
    assert_eq!(
        result.surviving_network().input().conversion_a().kind(),
        InputKind::Derived
    );

    // After losing 1/4 of a perfect A3+B3 network's bonds, the independent
    // branching solution is q = s/(1-s) = 1/3. Hence w_sol=q^3, μ=2(1-q)^3,
    // ν=3μ/2 and the dangling fraction is 3(1-q)q^2.
    let network = result.surviving_network();
    near(network.sol_fraction(), 1.0 / 27.0);
    near(network.junction_mol(), 16.0 / 27.0);
    near(network.strand_mol(), 8.0 / 9.0);
    near(network.phantom_strand_mol(), 8.0 / 27.0);
    near(network.dangling_fraction().unwrap(), 2.0 / 9.0);
    near(network.species_sol()["a"].sol_fraction(), 1.0 / 81.0);
    near(network.species_sol()["b"].sol_fraction(), 2.0 / 81.0);
    assert_eq!(network.total_mass_g(), q("30"));
    let ReverseGelPoint::Threshold {
        fraction,
        exact_fraction,
        includes_initial_no_network,
    } = result.reverse_gel()
    else {
        panic!("a perfect trifunctional network must have a reverse-gel threshold");
    };
    near(fraction, 0.5);
    assert_eq!(exact_fraction, Some(q("1/2")));
    assert!(!includes_initial_no_network);
}

#[test]
fn zero_loss_is_identity_and_complete_loss_preserves_all_precursor_mass_in_sol() {
    let initial = input(3, "3/4", "1");
    let baseline = solve(&initial).unwrap();
    let unchanged = solve_scission(&initial, &loss("0", "0")).unwrap();
    assert_eq!(
        unchanged.occupied_bond_probability_a(),
        I::new(q("3/4"), R::ONE).unwrap()
    );
    assert_eq!(
        unchanged.surviving_network().sol_fraction(),
        baseline.sol_fraction()
    );
    assert_eq!(
        unchanged.surviving_network().strand_mol(),
        baseline.strand_mol()
    );
    assert_eq!(
        unchanged.surviving_network().species_sol(),
        baseline.species_sol()
    );
    let destroyed = solve_scission(&initial, &loss("1", "1")).unwrap();
    let network = destroyed.surviving_network();
    assert_eq!(destroyed.occupied_bond_probability_a(), I::point(R::ZERO));
    assert_eq!(network.regime(), NetworkRegime::NoGel);
    assert_eq!(network.sol_fraction(), Interval::point(1.0));
    assert_eq!(network.strand_mol(), Interval::point(0.0));
    assert_eq!(network.junction_mol(), Interval::point(0.0));
    assert_eq!(network.dangling_fraction(), None);
    assert_eq!(network.total_mass_g(), q("30"));
    near(network.species_sol()["a"].sol_fraction(), 1.0 / 3.0);
    near(network.species_sol()["b"].sol_fraction(), 2.0 / 3.0);
}

#[test]
fn initial_conversion_uncertainty_and_scission_uncertainty_both_propagate() {
    let result = solve_scission(&input(3, "3/5", "9/10"), &loss("1/10", "2/5")).unwrap();
    assert_eq!(
        result.occupied_bond_probability_a(),
        I::new(q("9/25"), q("81/100")).unwrap()
    );
    assert_eq!(
        result.surviving_network().regime(),
        NetworkRegime::CrossesGel
    );
    let ReverseGelPoint::Threshold {
        fraction,
        exact_fraction,
        includes_initial_no_network,
    } = result.reverse_gel()
    else {
        panic!("initial support is above gel");
    };
    assert!(fraction.contains(1.0 / 6.0));
    assert!(fraction.contains(4.0 / 9.0));
    assert!(fraction.width() < 0.278);
    assert_eq!(exact_fraction, None);
    assert!(!includes_initial_no_network);

    // Check interior physical realizations against closed-form q and sol, not
    // another endpoint-only execution of the implementation under test.
    for p0 in [0.6_f64, 0.75, 0.9] {
        for s in [0.1_f64, 0.25, 0.4] {
            let occupied = p0 * (1.0 - s);
            let expected = if occupied <= 0.5 {
                1.0
            } else {
                ((1.0 - occupied) / occupied).powi(3)
            };
            assert!(result.surviving_network().sol_fraction().contains(expected));
        }
    }
}

#[test]
fn reverse_gel_distinguishes_existing_no_network_from_loss_of_network() {
    for initial in [input(2, "0", "1"), input(3, "0.1", "0.5")] {
        let result = solve_scission(&initial, &loss("0", "1")).unwrap();
        assert_eq!(result.reverse_gel(), ReverseGelPoint::NoInitialNetwork);
        assert_eq!(
            result.surviving_network().sol_fraction(),
            Interval::point(1.0)
        );
    }
    let result = solve_scission(&input(3, "0", "1"), &loss("0.1", "0.1")).unwrap();
    let ReverseGelPoint::Threshold {
        fraction,
        includes_initial_no_network,
        ..
    } = result.reverse_gel()
    else {
        panic!("some initial conversions form a network");
    };
    assert!(includes_initial_no_network);
    assert_eq!(fraction.lo(), 0.0);
    assert!(fraction.contains(0.5));
    let at_threshold = solve_scission(&input(3, "3/4", "3/4"), &loss("1/3", "1/3")).unwrap();
    assert_eq!(
        at_threshold.surviving_network().regime(),
        NetworkRegime::NoGel
    );
    assert_eq!(
        at_threshold.surviving_network().sol_fraction(),
        Interval::point(1.0)
    );
}

#[test]
fn irrational_reverse_gel_is_enclosed_without_rational_fabrication() {
    let initial = NetworkInput::new(
        vec![NetworkSpecies::new("a3", 3, q("2"), q("30")).unwrap()],
        vec![NetworkSpecies::new("b2", 2, q("3"), q("20")).unwrap()],
        QuantityInput::illustrative(I::point(R::ONE), "synthetic full conversion").unwrap(),
    )
    .unwrap();
    let result = solve_scission(&initial, &loss("0", "0")).unwrap();
    let ReverseGelPoint::Threshold {
        fraction,
        exact_fraction,
        ..
    } = result.reverse_gel()
    else {
        panic!("A3+B2 branches at full conversion");
    };
    near(fraction, 1.0 - 1.0 / 2.0_f64.sqrt());
    assert_eq!(exact_fraction, None);
}

#[test]
fn nonstoichiometric_and_excess_a_networks_preserve_group_balance_at_reverse_gel() {
    // A3+B3 with N_A/N_B = 4/9 has p_A,c=3/4; the reciprocal population
    // ratio has p_A,c=1/3 and maximal p_A=4/9. Both lose their network at
    // s=1/4 when starting at their maximal feasible conversion.
    for (a_mol, b_mol, initial_p, critical_p) in [("4", "9", "1", "3/4"), ("9", "4", "4/9", "1/3")]
    {
        let make_input = |p| {
            NetworkInput::new(
                vec![NetworkSpecies::new("a3", 3, q(a_mol), q("30")).unwrap()],
                vec![NetworkSpecies::new("b3", 3, q(b_mol), q("20")).unwrap()],
                QuantityInput::illustrative(I::point(q(p)), "asymmetric control").unwrap(),
            )
            .unwrap()
        };
        let initial = make_input(initial_p);
        let result = solve_scission(&initial, &loss("1/4", "1/4")).unwrap();
        let ReverseGelPoint::Threshold {
            exact_fraction,
            includes_initial_no_network,
            ..
        } = result.reverse_gel()
        else {
            panic!("maximal conversion is above this network's threshold");
        };
        assert_eq!(exact_fraction, Some(q("1/4")));
        assert!(!includes_initial_no_network);
        assert_eq!(
            result.occupied_bond_probability_a(),
            I::point(q(critical_p))
        );
        assert_eq!(
            result.occupied_bond_probability_b(),
            I::point(q(critical_p).checked_mul(initial.ratio_a_to_b()).unwrap())
        );
        assert_eq!(result.surviving_network().regime(), NetworkRegime::NoGel);

        let at_initial_threshold =
            solve_scission(&make_input(critical_p), &loss("0", "0")).unwrap();
        assert_eq!(
            at_initial_threshold.reverse_gel(),
            ReverseGelPoint::NoInitialNetwork
        );
    }
}

#[test]
fn increasing_scission_increases_sol_and_decreases_effective_strands() {
    let initial = input(3, "4/5", "4/5");
    let mut previous_sol = 0.0_f64;
    let mut previous_strands = f64::INFINITY;
    for numerator in 0..=20 {
        let s = R::new(numerator, 20).unwrap().to_string();
        let result = solve_scission(&initial, &loss(&s, &s)).unwrap();
        let network = result.surviving_network();
        assert!(network.sol_fraction().hi() >= previous_sol);
        assert!(network.strand_mol().lo() <= previous_strands);
        previous_sol = network.sol_fraction().lo();
        previous_strands = network.strand_mol().hi();
    }
}

#[test]
fn scission_fraction_rejects_out_of_domain_and_commanded_conversion() {
    for bounds in [
        I::new(q("-0.1"), R::ZERO).unwrap(),
        I::new(R::ZERO, q("1.1")).unwrap(),
    ] {
        let invalid = QuantityInput::illustrative(bounds, "invalid loss").unwrap();
        assert_eq!(
            RandomBondScission::uniform_independent_ab(invalid)
                .unwrap_err()
                .code,
            RefusalCode::NetworkDomain
        );
    }
    assert_eq!(
        RandomBondScission::uniform_independent_ab(QuantityInput::command(q("1/2")))
            .unwrap_err()
            .code,
        RefusalCode::NetworkDomain
    );
}

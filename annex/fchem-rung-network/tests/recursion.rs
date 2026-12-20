use fchem_elements::{Rational as R, RationalInterval as I};
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, NetworkRegime, NetworkSpecies, solve, solve_at};
use fs_ivl::Interval;

fn q(value: &str) -> R {
    value.parse().unwrap()
}

fn species(name: &str, f: u32, moles: R, mass: R) -> NetworkSpecies {
    NetworkSpecies::new(name, f, moles, mass).unwrap()
}

fn input(a: Vec<NetworkSpecies>, b: Vec<NetworkSpecies>, lo: R, hi: R) -> NetworkInput {
    NetworkInput::new(
        a,
        b,
        QuantityInput::illustrative(I::new(lo, hi).unwrap(), "synthetic recursion control")
            .unwrap(),
    )
    .unwrap()
}

fn trifunctional(lo: R, hi: R) -> NetworkInput {
    input(
        vec![species("a", 3, R::ONE, R::ONE)],
        vec![species("b", 3, R::ONE, R::ONE)],
        lo,
        hi,
    )
}

fn near(interval: Interval, value: f64, tolerance: f64) {
    assert!(interval.contains(value), "{value:.16} outside {interval:?}");
    assert!(interval.width() < tolerance, "{interval:?}");
}

fn section_31_5() -> NetworkInput {
    let diol = q("70")
        .checked_mul(q("112"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap();
    let triol = q("10")
        .checked_mul(q("330"))
        .unwrap()
        .checked_div(q("56105"))
        .unwrap();
    let water = q("0.06").checked_div(q("9.0075")).unwrap();
    let nco = diol
        .checked_add(triol)
        .unwrap()
        .checked_add(water)
        .unwrap()
        .checked_mul(q("1.05"))
        .unwrap();
    input(
        vec![
            species("diol", 2, diol.checked_div(q("2")).unwrap(), q("70")),
            species("triol", 3, triol.checked_div(q("3")).unwrap(), q("10")),
            species("water", 2, water.checked_div(q("2")).unwrap(), q("0.06")),
        ],
        vec![species(
            "diisocyanate",
            2,
            nco.checked_div(q("2")).unwrap(),
            nco.checked_mul(q("111.1")).unwrap(),
        )],
        R::ZERO,
        R::ONE,
    )
}

#[test]
fn plan_network_sol_includes_water_and_preserves_species_inventory() {
    let recipe = section_31_5();
    // Solved separately in 60-digit arithmetic. The bracket is a few ulps wide, so a reference good to 1e-13 is not enough.
    for (p, expected) in [
        ("1", 0.028_017_151_559_010_882),
        ("0.95", 0.305_899_735_121_063_99),
    ] {
        let point = solve_at(&recipe, q(p)).unwrap();
        assert!(point.gelled());
        near(point.sol_fraction(), expected, 1e-9);
        let sum = point
            .species_sol()
            .values()
            .fold(Interval::point(0.0), |s, row| s + row.sol_fraction());
        assert!(sum.encloses(point.sol_fraction()));
        assert_eq!(point.species_sol().len(), 4);
        assert!(point.receipt().survival_root_width <= 1.01e-11);
        assert!(point.receipt().midpoint_residual_upper < 1e-9);
    }
    assert_eq!(
        solve_at(&recipe, q("0.9")).unwrap().sol_fraction(),
        Interval::point(1.0)
    );
    assert!(solve_at(&recipe, q("1.0001")).is_err());
}

#[test]
fn closed_form_f3_network_counts_strands_junctions_and_dangling_units() {
    let recipe = trifunctional(q("0.75"), q("0.75"));
    let point = solve_at(&recipe, q("0.75")).unwrap();
    // For A3+B3, q= (1−p)/p. At p=3/4, q=1/3; two moles of
    // trifunctional units supply μ=2(2/3)^3, ν=3μ/2, and ν−μ=μ/2.
    near(point.finite_a(), 1.0 / 3.0, 1e-10);
    near(point.finite_b(), 1.0 / 3.0, 1e-10);
    near(point.sol_fraction(), 1.0 / 27.0, 1e-10);
    near(point.dangling_fraction().unwrap(), 2.0 / 9.0, 1e-9);
    near(point.junction_mol(), 16.0 / 27.0, 1e-9);
    near(point.strand_mol(), 8.0 / 9.0, 1e-9);
    near(point.phantom_strand_mol(), 8.0 / 27.0, 1e-9);
}

#[test]
fn asymmetric_f3_f2_network_matches_its_exact_probability_polynomial() {
    let recipe = input(
        vec![species("a3", 3, q("2"), q("30"))],
        vec![species("b2", 2, q("3"), q("20"))],
        q("0.8"),
        q("0.8"),
    );
    let point = solve_at(&recipe, q("0.8")).unwrap();
    // qA=(1−p²)/p²=9/16 and qB=1−p+p*qA²=29/64.
    near(point.finite_a(), 9.0 / 16.0, 1e-10);
    near(point.finite_b(), 29.0 / 64.0, 1e-10);
    near(point.sol_fraction(), 3869.0 / 20480.0, 1e-9);
    near(point.dangling_fraction().unwrap(), 9163.0 / 20480.0, 1e-9);
    near(point.junction_mol(), 343.0 / 2048.0, 1e-9);
    near(point.strand_mol(), 1029.0 / 4096.0, 1e-9);
    near(point.phantom_strand_mol(), 343.0 / 4096.0, 1e-9);
}

#[test]
fn threshold_is_exact_and_approaching_it_is_continuous() {
    let recipe = trifunctional(R::ZERO, R::ONE);
    for p in [R::ZERO, q("0.49"), q("0.5")] {
        let point = solve_at(&recipe, p).unwrap();
        assert!(!point.gelled());
        assert_eq!(point.finite_a(), Interval::point(1.0));
        assert_eq!(point.sol_fraction(), Interval::point(1.0));
        assert_eq!(point.junction_mol(), Interval::point(0.0));
        assert_eq!(point.strand_mol(), Interval::point(0.0));
        assert_eq!(point.phantom_strand_mol(), Interval::point(0.0));
        assert_eq!(point.dangling_fraction(), None);
    }
    for p in [q("0.51"), q("0.5001"), q("0.500001"), q("0.500000001")] {
        let point = solve_at(&recipe, p).unwrap();
        let finite = R::ONE.checked_sub(p).unwrap().checked_div(p).unwrap();
        let finite_float = finite.numerator() as f64 / finite.denominator() as f64;
        near(point.finite_a(), finite_float, 1e-9);
        assert!(point.gelled());
    }
}

#[test]
fn conversion_ranges_include_the_interior_maximum_of_dangling_mass() {
    // q runs from one to zero. The maximum of 3(1−q)q² is 4/9 at q=2/3,
    // p=3/5. Its endpoint values at p=.5 and p=1 are both zero.
    let range = solve(&trifunctional(q("0.5"), R::ONE)).unwrap();
    assert_eq!(range.regime(), NetworkRegime::CrossesGel);
    assert!(range.sol_fraction().encloses(Interval::new(0.0, 1.0)));
    assert!(range.dangling_fraction().unwrap().contains(4.0 / 9.0));
    assert!(range.dangling_fraction().unwrap().hi() < 4.0 / 9.0 + 1e-12);
    assert_eq!(range.low_conversion().dangling_fraction(), None);
    assert!(
        range
            .high_conversion()
            .dangling_fraction()
            .unwrap()
            .contains(0.0)
    );
}

#[test]
fn perfect_network_preserves_exact_zero_sol_through_point_and_range_solutions() {
    let net = trifunctional(R::ONE, R::ONE);
    let point = solve_at(&net, R::ONE).unwrap();
    let solution = solve(&net).unwrap();
    assert!(point.gelled());
    assert_eq!(point.finite_a(), Interval::point(0.0));
    assert_eq!(point.finite_b(), Interval::point(0.0));
    assert_eq!(point.sol_fraction(), Interval::point(0.0));
    assert_eq!(solution.sol_fraction(), Interval::point(0.0));
    assert_eq!(
        solution.low_conversion().sol_fraction(),
        Interval::point(0.0)
    );
    assert_eq!(
        solution.high_conversion().sol_fraction(),
        Interval::point(0.0)
    );
    for share in point
        .species_sol()
        .values()
        .chain(solution.species_sol().values())
    {
        assert_eq!(share.sol_fraction(), Interval::point(0.0));
    }
}

#[test]
fn perfect_network_retains_inert_sol_even_at_a_positive_tiny_mass() {
    for inert_mass in [q("3"), q("1/1000000000000000000000000000000")] {
        let net = input(
            vec![
                species("a", 3, R::ONE, R::ONE),
                species("inert", 0, R::ONE, inert_mass),
                species("absent", 64, R::ZERO, R::ZERO),
            ],
            vec![species("b", 3, R::ONE, R::ONE)],
            R::ONE,
            R::ONE,
        );
        let solution = solve(&net).unwrap();
        let exact_fraction = inert_mass
            .checked_div(q("2").checked_add(inert_mass).unwrap())
            .unwrap();
        let fraction = exact_fraction.numerator() as f64 / exact_fraction.denominator() as f64;
        assert!(solution.sol_fraction().contains(fraction));
        assert!(
            solution.sol_fraction().lo() > 0.0,
            "positive inert mass {inert_mass} was discarded"
        );
        assert_eq!(
            solution.sol_fraction(),
            solution.species_sol()["inert"].sol_fraction()
        );
        for name in ["a", "b", "absent"] {
            assert_eq!(
                solution.species_sol()[name].sol_fraction(),
                Interval::point(0.0)
            );
        }
    }
}

#[test]
fn inert_and_zero_species_and_excess_a_groups_keep_their_original_basis() {
    let a = vec![
        species("a", 3, q("2"), q("30")),
        species("inert", 0, R::ONE, q("100")),
        species("zero", 64, R::ZERO, R::ZERO),
    ];
    let b = vec![species("b", 3, R::ONE, q("20"))];
    let net = input(a, b, q("0.5"), q("0.5"));
    let point = solve_at(&net, q("0.5")).unwrap();
    assert_eq!(point.conversion_b(), R::ONE);
    assert!(point.gelled());
    near(
        point.species_sol()["inert"].sol_fraction(),
        2.0 / 3.0,
        1e-12,
    );
    assert_eq!(
        point.species_sol()["zero"].sol_fraction(),
        Interval::point(0.0)
    );
    assert!(point.sol_fraction().lo() >= 2.0 / 3.0 - 1e-12);
}

#[test]
fn seeded_distributions_keep_probability_and_density_bounds_and_permutation_identity() {
    let initial_seed = 0x1160_3004_u64;
    let mut seed = initial_seed;
    let mut draw = |limit: u32| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as u32) % limit
    };
    for case in 0..1000 {
        let mut a = Vec::new();
        let mut b = Vec::new();
        let mut groups_a = R::ZERO;
        let mut groups_b = R::ZERO;
        for n in 0..3 {
            let f = 1 + draw(6);
            let g = 1 + draw(6);
            let na = R::integer(i128::from(1 + draw(10)));
            let nb = R::integer(i128::from(1 + draw(10)));
            groups_a = groups_a
                .checked_add(na.checked_mul(R::integer(f.into())).unwrap())
                .unwrap();
            groups_b = groups_b
                .checked_add(nb.checked_mul(R::integer(g.into())).unwrap())
                .unwrap();
            a.push(species(
                &format!("a{n}"),
                f,
                na,
                R::integer(i128::from(1 + draw(100))),
            ));
            b.push(species(
                &format!("b{n}"),
                g,
                nb,
                R::integer(i128::from(1 + draw(100))),
            ));
        }
        let max_p = R::ONE.min(groups_b.checked_div(groups_a).unwrap());
        let p = max_p
            .checked_mul(R::new(i128::from(draw(101)), 100).unwrap())
            .unwrap();
        let recipe = input(a.clone(), b.clone(), p, p);
        let point = solve_at(&recipe, p)
            .unwrap_or_else(|e| panic!("seed {initial_seed:x}, case {case}: {e}"));
        assert!(
            point.sol_fraction().lo() >= 0.0 && point.sol_fraction().hi() <= 1.0,
            "seed {initial_seed:x}, case {case}"
        );
        assert!(point.junction_mol().lo() >= 0.0);
        assert!(point.strand_mol().hi() >= 1.5 * point.junction_mol().lo());
        assert!(point.phantom_strand_mol().lo() >= 0.0);
        if let Some(dangling) = point.dangling_fraction() {
            assert!(
                dangling.lo() >= 0.0 && dangling.hi() <= 1.0 - point.sol_fraction().lo() + 1e-14
            );
        }
        a.reverse();
        b.reverse();
        assert_eq!(
            point,
            solve_at(&input(a, b, p, p), p).unwrap(),
            "seed {initial_seed:x}, case {case}"
        );
    }
}

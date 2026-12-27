//! TASK-J-B-01-01 in the ideal tree model, separately from the journey and its receipts.
use fchem_elements::{Rational as Q, RationalInterval as Bounds};
use fchem_rung_network::GroupSide::{self, A, B};
use fchem_rung_network::range::formation::{Coverage, Formation, assess};
use fchem_rung_network::range::{RangedNetwork, RangedSpecies, STEPS, SolComparison};

fn q(n: i128, d: i128) -> Q {
    Q::new(n, d).unwrap()
}

fn band(low: Q, high: Q) -> Bounds {
    Bounds::new(low, high).unwrap()
}

fn ingredient(side: GroupSide, functionality: u32, i: usize) -> RangedSpecies {
    RangedSpecies {
        side,
        functionality,
        mass_g: Q::ONE,
        fixed_eq: Q::ZERO,
        eq_per_gram: vec![i],
    }
}

fn pair(a: u32, b: u32) -> RangedNetwork {
    RangedNetwork {
        species: vec![ingredient(A, a, 0), ingredient(B, b, 1)],
        conversion: 2,
    }
}

fn balanced(p: Bounds, max: Option<Q>, guide: bool) -> Formation {
    let one = Bounds::point(Q::ONE);
    assess(pair(3, 3), vec![one, one, p], max, guide).unwrap()
}

#[test]
fn balanced_trimers_respect_strict_gel_and_inclusive_sol() {
    let half = q(1, 2);
    let single = Bounds::point;
    let at = balanced(single(half), Some(Q::ONE), false);
    assert_eq!(at.full_branching, single(Q::integer(4)));
    assert_eq!(at.gel, Coverage::None);
    assert_eq!(at.within_limit, Some(Coverage::All));
    assert_eq!(at.formed, Some(Coverage::None));
    assert_eq!(at.sol.bounds.lo(), 1.0);
    let full = balanced(single(Q::ONE), Some(Q::ZERO), true);
    assert_eq!(full.formed, Some(Coverage::All));
    assert_eq!(full.sol.bounds.hi(), 0.0);
    assert_eq!(full.guide.unwrap().passes_from, Some(Q::ONE));
    let before = balanced(band(half, Q::ONE), None, false);
    assert_eq!(before.gel, Coverage::Mixed);
    assert_eq!(before.formed, None);
    assert_eq!(before.within_limit, None);
    assert_eq!(before.guide, None);
    assert_eq!(before.sol.reached, [0., 1.]);
    for k in 51..100 {
        let p = f64::from(k) / 100.;
        let w = ((1. - p) / p).powi(3);
        let trial = balanced(single(q(k.into(), 100)), Some(q(1, 50)), false);
        assert_eq!(trial.gel, Coverage::All);
        assert!(trial.sol.bounds.lo() <= w + 1e-14 && trial.sol.bounds.hi() >= w - 1e-14);
        assert_eq!(
            trial.formed,
            Some(if w <= 0.02 {
                Coverage::All
            } else {
                Coverage::None
            })
        );
    }
}

#[test]
fn conversion_guide_is_two_sufficient_limits_in_the_declared_range() {
    let limit = q(1, 50);
    let r = balanced(band(q(7, 10), q(9, 10)), Some(limit), true);
    assert_eq!(r.formed, Some(Coverage::Mixed));
    let guide = r.guide.unwrap();
    let low = guide.fails_through.unwrap();
    let high = guide.passes_from.unwrap();
    // w = (1/p - 1)^3. Test both claimed sides with exact rationals.
    let w = |p: Q| {
        let root = Q::ONE.checked_div(p).unwrap().checked_sub(Q::ONE).unwrap();
        root.checked_mul(root).unwrap().checked_mul(root).unwrap()
    };
    assert!(w(low) > limit && w(high) <= limit);
    assert!(high.checked_sub(low).unwrap() <= q(1, 5000));
    let at_limit = balanced(Bounds::point(q(2, 3)), Some(q(1, 8)), false);
    assert!(matches!(
        at_limit.formed,
        Some(Coverage::Unresolved | Coverage::All)
    ));
    let entire = balanced(band(q(1, 2), q(2, 3)), Some(limit), true)
        .guide
        .unwrap();
    assert_eq!(entire.fails_through, Some(q(2, 3)));
    assert_eq!(entire.passes_from, None);
}

#[test]
fn tight_limits_require_evidence_on_the_correct_side() {
    let limit = q(10_i128.pow(20) - 1, 10_i128.pow(20));
    let incomplete = balanced(Bounds::point(q(1, 2)), Some(limit), false);
    assert_eq!(incomplete.within_limit, Some(Coverage::None));
    let full = balanced(Bounds::point(Q::ONE), Some(Q::ZERO), false);
    assert_eq!(full.zero_sol, Coverage::All);
    assert_eq!(incomplete.zero_sol, Coverage::None);
}

#[test]
fn both_assay_corners_can_miss_a_gel_inside() {
    // A chain stopper at .7 and a five-arm grade with .3 to 1.3 equivalents.
    // As total A varies from 1 to 2, the factor is 4(A-.7)/A² and peaks at A=1.4.
    for (a, b) in [(A, B), (B, A)] {
        let net = RangedNetwork {
            species: vec![
                ingredient(a, 1, 0),
                ingredient(a, 5, 1),
                ingredient(b, 2, 2),
            ],
            conversion: 3,
        };
        let run = |arms| {
            let point = Bounds::point;
            assess(
                net.clone(),
                vec![point(q(7, 10)), arms, point(Q::ONE), point(q(17, 20))],
                Some(Q::ONE),
                false,
            )
            .unwrap()
        };
        let trial = run(band(q(3, 10), q(13, 10)));
        assert_eq!(trial.full_branching, band(q(6, 5), q(10, 7)));
        assert_eq!(trial.gel, Coverage::Mixed);
        assert_eq!(trial.formed, Some(Coverage::Mixed));
        assert_eq!(trial.sol.reached[1], 1.0);
        for (n, gel) in [
            (3, Coverage::None),
            (7, Coverage::All),
            (13, Coverage::None),
        ] {
            assert_eq!(run(Bounds::point(q(n, 10))).gel, gel);
        }
    }
}

#[test]
fn zero_sol_demands_the_balance_point_and_no_chain_stopper() {
    let one = Bounds::point(Q::ONE);
    let assays = vec![band(q(4, 5), q(6, 5)), one, one];
    let result = assess(pair(3, 2), assays.clone(), Some(Q::ZERO), false).unwrap();
    assert_eq!(result.gel, Coverage::All);
    assert_eq!(result.formed, Some(Coverage::Mixed));
    assert_eq!(result.sol.reached[0], 0.0);
    let linear = assess(pair(2, 2), assays, Some(Q::ONE), false).unwrap();
    assert_eq!(linear.gel, Coverage::None);
    assert_eq!(linear.sol.reached, [1., 1.]);
    let imbalance = vec![band(q(4, 5), q(9, 10)), one, one];
    let guide = assess(pair(3, 4), imbalance, Some(Q::ZERO), true)
        .unwrap()
        .guide
        .unwrap();
    assert_eq!(
        (guide.fails_through, guide.passes_from),
        (Some(Q::ONE), None)
    );
}

#[test]
fn assay_boxes_enclose_the_independent_point_solver_when_either_side_can_limit() {
    let net = RangedNetwork {
        species: vec![
            ingredient(A, 2, 0),
            ingredient(A, 4, 1),
            ingredient(B, 2, 2),
            ingredient(B, 3, 3),
        ],
        conversion: 4,
    };
    let inputs = vec![band(q(4, 10), q(6, 10)); 4]
        .into_iter()
        .chain([band(q(4, 5), q(9, 10))])
        .collect::<Vec<_>>();
    let fixed = SolComparison::new([net.clone(), net.clone()], inputs.clone()).unwrap();
    let trial = assess(net, inputs, Some(q(1, 3)), false).unwrap();
    // Four independent assays plus the limiting conversion. Include interior
    // values and equal group counts, where the direction of stoichiometric excess switches.
    for mut n in 0..243 {
        let point: Vec<_> = (0..5)
            .map(|_| {
                let i = n % 3;
                n /= 3;
                i * (STEPS / 2)
            })
            .collect();
        let sol = fixed.solve_at(0, &point).unwrap().sol_fraction();
        assert!(trial.sol.bounds.lo() <= sol.hi() && sol.lo() <= trial.sol.bounds.hi());
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| 4 + i128::from(point[i] / (STEPS / 2)));
        let den = (a + b).max(c + d);
        let gain = q((a + 3 * b) * (c + 2 * d), den * den);
        assert!(trial.full_branching.contains(gain));
    }
}

#[test]
fn the_coating_uses_the_actual_dose_and_both_water_groups() {
    let mut water = ingredient(A, 2, 0);
    water.eq_per_gram.clear();
    water.mass_g = q(6, 100);
    water.fixed_eq = q(600, 90075);
    let mut net = RangedNetwork {
        species: vec![
            ingredient(A, 2, 0),
            ingredient(A, 3, 1),
            ingredient(B, 3, 2),
            water,
        ],
        conversion: 3,
    };
    net.species[0].mass_g = Q::integer(70);
    net.species[1].mass_g = Q::integer(10);
    net.species[2].mass_g = q(4153, 100);
    let predict = |lo, hi| {
        let inputs = vec![
            band(q(108, 56105), q(116, 56105)),
            band(q(320, 56105), q(340, 56105)),
            band(q(215, 42017), q(221, 42017)),
            band(q(lo, 100), q(hi, 100)),
        ];
        assess(net.clone(), inputs, Some(q(1, 50)), false).unwrap()
    };
    let earlier = predict(60, 60);
    assert_eq!(earlier.gel, Coverage::None);
    assert_eq!(predict(64, 64).gel, Coverage::Mixed);
    assert_eq!(predict(84, 100).formed, Some(Coverage::Mixed));
    let later = predict(95, 100);
    assert_eq!(later.gel, Coverage::All);
    assert_eq!(later.formed, Some(Coverage::All));
    assert!(later.sol.bounds.lo() < 0.0037141 && later.sol.bounds.hi() > 0.0037141);
}

#[test]
fn refuse_missing_invalid_or_reused_uncertainty() {
    let one = Bounds::point(Q::ONE);
    let inputs = vec![one; 3];
    assert!(assess(pair(2, 3), inputs.clone(), None, true).is_err());
    for max in [q(-1, 2), q(11, 10)] {
        assert!(assess(pair(2, 3), inputs.clone(), Some(max), false).is_err());
    }
    let mut bad = pair(2, 3);
    bad.species[0].eq_per_gram.push(1);
    let varied = vec![one, band(q(1, 2), Q::ONE), one];
    assert!(assess(bad, varied, None, false).is_err());
    assert!(
        assess(
            pair(2, 3),
            vec![one, one, Bounds::point(Q::ZERO)],
            None,
            false
        )
        .is_err()
    );
}

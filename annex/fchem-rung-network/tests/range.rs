//! The bounds over whole ranges against the point solver, which shares no code with them, and against a network with a
//! closed form.

use fchem_elements::{Rational, RationalInterval};
use fchem_rung_network::GroupSide;
use fchem_rung_network::range::{
    Part, RangedNetwork, RangedSpecies, STEPS, Settles, SolComparison, SolOrder,
};

const BUDGET: u32 = 4000;

fn q(numerator: i128, denominator: i128) -> Rational {
    Rational::new(numerator, denominator).unwrap()
}

fn range(lo: Rational, hi: Rational) -> RationalInterval {
    RationalInterval::new(lo, hi).unwrap()
}

/// A fixed linear congruential sequence, so every run tests the same recipes.
struct Draw(u64);

impl Draw {
    fn bits(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn within(&mut self, lo: i128, hi: i128) -> i128 {
        lo + i128::from(self.bits()) % (hi - lo + 1)
    }
    fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[usize::try_from(self.bits()).unwrap() % items.len()]
    }
}

fn assayed(side: GroupSide, functionality: u32, mass_g: Rational, input: usize) -> RangedSpecies {
    RangedSpecies {
        side,
        functionality,
        mass_g,
        fixed_eq: Rational::ZERO,
        eq_per_gram: vec![input],
    }
}

/// Two batches from one list of ingredients: a diol or a chain stopper, a branched polyol, sometimes water, and an
/// isocyanate. Each ingredient may be one lot for both batches or a lot for each.
fn recipes(seed: u64) -> SolComparison {
    let mut draw = Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66);
    let groups = [
        draw.one_of(&[2, 2, 1]),
        draw.one_of(&[3, 3, 4]),
        draw.one_of(&[2, 3, 3]),
    ];
    // Equivalents per tonne.
    let base = [
        draw.within(900, 1200),
        draw.within(1800, 4000),
        draw.within(4500, 5500),
    ];
    let error = [0; 3].map(|_: i32| draw.one_of(&[0, 1, 3, 6]));
    let index = draw.within(90, 115);
    // Some first polyols have acid groups too, which are a second assay of the same lot.
    let acid = draw.one_of(&[0, 0, 40]);
    let mut inputs = Vec::new();
    let mut add = |value: i128, percent: i128| {
        let scale = 100 * 1_000_000;
        inputs.push(range(
            q(value * (100 - percent), scale),
            q(value * (100 + percent), scale),
        ));
        inputs.len() - 1
    };
    let shared: Vec<Option<usize>> = (0..3)
        .map(|i| (draw.bits().is_multiple_of(2)).then(|| add(base[i], error[i])))
        .collect();
    let shared_acid = (acid > 0 && shared[0].is_some()).then(|| add(acid, 60));
    let mut networks = Vec::new();
    for _ in 0..2 {
        let mut slot = |i: usize| shared[i].unwrap_or_else(|| add(base[i], error[i]));
        let used = [slot(0), slot(1), slot(2)];
        let own_acid = (acid > 0).then(|| shared_acid.unwrap_or_else(|| add(acid, 60)));
        let polyols = [draw.within(55, 65), draw.within(25, 35)];
        let water = draw.one_of(&[0, 0, 5]);
        // Water is in hundredths of a gram, at one equivalent per 9 g.
        let water_eq = q(water, 900);
        let active = q(
            polyols[0] * (base[0] + acid) + polyols[1] * base[1],
            1_000_000,
        );
        let wanted = active.checked_add(water_eq).unwrap();
        let iso = wanted
            .checked_mul(q(index * draw.within(98, 102) * 100, base[2]))
            .unwrap();
        // Weighed to a hundredth of a gram.
        let iso = q((iso.numerator() * 100) / iso.denominator(), 100);
        let mut species = vec![
            assayed(
                GroupSide::A,
                groups[0],
                Rational::integer(polyols[0]),
                used[0],
            ),
            assayed(
                GroupSide::A,
                groups[1],
                Rational::integer(polyols[1]),
                used[1],
            ),
            assayed(GroupSide::B, groups[2], iso, used[2]),
        ];
        species[0].eq_per_gram.extend(own_acid);
        if water > 0 {
            species.push(RangedSpecies {
                side: GroupSide::A,
                functionality: 2,
                mass_g: q(water, 100),
                fixed_eq: water_eq,
                eq_per_gram: Vec::new(),
            });
        }
        networks.push(species);
    }
    let one_cure = draw.bits().is_multiple_of(2);
    let lo = draw.within(900, 1000);
    let cure = range(q(lo, 1000), q(draw.within(lo, 1000), 1000));
    inputs.push(cure);
    let first = inputs.len() - 1;
    if !one_cure {
        inputs.push(cure);
    }
    let second = inputs.len() - 1;
    let [a, b] = <[_; 2]>::try_from(networks).unwrap();
    SolComparison::new(
        [
            RangedNetwork {
                species: a,
                conversion: first,
            },
            RangedNetwork {
                species: b,
                conversion: second,
            },
        ],
        inputs,
    )
    .unwrap()
}

/// The certified sol fractions of both networks at one point.
fn sols(pair: &SolComparison, point: &[u32]) -> [[f64; 2]; 2] {
    [0, 1].map(|n| {
        let sol = pair.solve_at(n, point).unwrap().sol_fraction();
        [sol.lo(), sol.hi()]
    })
}

/// Corners and coarse interior points of the ranges.
fn some_points(pair: &SolComparison, draw: &mut Draw, count: usize) -> Vec<Vec<u32>> {
    (0..count)
        .map(|_| {
            let steps = draw.one_of(&[1, 1, 8]);
            pair.everywhere()
                .iter()
                .map(|[_, hi]| hi / steps * u32::try_from(draw.within(0, steps.into())).unwrap())
                .collect()
        })
        .collect()
}

/// Check one stretch of the random recipes. Returns how often each answer came up.
fn agree(seeds: std::ops::Range<u64>) -> [usize; 5] {
    let mut seen = [0; 5];
    for seed in seeds {
        let pair = recipes(seed);
        let mut draw = Draw(seed ^ 0xABCD);
        let points = some_points(&pair, &mut draw, 24);
        let order = pair.order(&pair.everywhere(), BUDGET);
        let ranges = [0, 1].map(|n| pair.range(n, 1e-3, 150));
        let apart = pair.difference_range(1e-3, 150);
        for point in &points {
            let [a, b] = sols(&pair, point);
            for (n, exact) in [a, b].iter().enumerate() {
                let near = pair.solve_near(n, point).unwrap().sol_fraction();
                assert!(
                    near.lo() <= exact[1] + 1e-6 && near.hi() >= exact[0] - 1e-6,
                    "seed {seed} at {point:?}: {near:?} is not {exact:?}"
                );
            }
            match order {
                SolOrder::FirstHigher => assert!(a[1] > b[0], "seed {seed} at {point:?}"),
                SolOrder::SecondHigher => assert!(b[1] > a[0], "seed {seed} at {point:?}"),
                SolOrder::Equal => assert!(a[1] >= b[0] && b[1] >= a[0], "seed {seed}"),
                _ => {}
            }
            for (sol, range) in [a, b].iter().zip(&ranges) {
                assert!(
                    range.bounds.lo() <= sol[1] && sol[0] <= range.bounds.hi(),
                    "seed {seed} at {point:?}: {sol:?} outside {range:?}"
                );
            }
            assert!(
                apart.bounds.lo() <= a[1] - b[0] && a[0] - b[1] <= apart.bounds.hi(),
                "seed {seed} at {point:?}: {a:?} - {b:?} outside {apart:?}"
            );
        }
        seen[match &order {
            SolOrder::FirstHigher => 0,
            SolOrder::SecondHigher => 1,
            SolOrder::Equal => 2,
            SolOrder::NotSeparated { first, second } => {
                let [a, b] = sols(&pair, first);
                assert!(a[1] >= b[0], "seed {seed}: {a:?} below {b:?}");
                let [a, b] = sols(&pair, second);
                assert!(b[1] >= a[0], "seed {seed}: {b:?} below {a:?}");
                3
            }
            SolOrder::Undecided => 4,
        }] += 1;
    }
    seen
}

fn mostly_decided(seen: [usize; 5]) {
    println!("first, second, equal, not separated, undecided: {seen:?}");
    let all: usize = seen.iter().sum();
    assert!(seen[4] * 20 <= all, "{seen:?}");
    assert!(seen[0] + seen[1] > 0 && seen[3] > 0, "{seen:?}");
}

#[test]
fn verdicts_and_ranges_hold_at_sampled_points_of_the_first_recipes() {
    mostly_decided(agree(0..50));
}

#[test]
fn verdicts_and_ranges_hold_at_sampled_points_of_the_second_recipes() {
    mostly_decided(agree(50..100));
}

#[test]
fn verdicts_and_ranges_hold_at_sampled_points_of_the_third_recipes() {
    mostly_decided(agree(100..150));
}

#[test]
fn what_an_assay_settles_holds_at_sampled_points() {
    let (mut settling, mut useless) = (0, 0);
    for seed in 200..230 {
        let pair = recipes(seed);
        let everywhere = pair.everywhere();
        if !matches!(
            pair.order(&everywhere, BUDGET),
            SolOrder::NotSeparated { .. }
        ) {
            continue;
        }
        let mut draw = Draw(seed);
        for (input, [_, hi]) in everywhere.iter().enumerate() {
            if *hi == 0 {
                continue;
            }
            let parts = pair.settles(input, 100);
            assert_eq!(parts.first().unwrap().from, 0);
            assert_eq!(parts.last().unwrap().to, STEPS);
            assert!(parts.windows(2).all(|w| w[0].to == w[1].from));
            for Part { from, to, settles } in parts {
                match settles {
                    Settles::FirstHigher | Settles::SecondHigher | Settles::Equal => settling += 1,
                    Settles::Nothing => useless += 1,
                    Settles::Open => continue,
                }
                if settles == Settles::Nothing {
                    for value in [from, from.midpoint(to), to] {
                        let mut known = everywhere.clone();
                        known[input] = [value, value];
                        let order = pair.order(&known, BUDGET);
                        assert!(
                            matches!(order, SolOrder::NotSeparated { .. }),
                            "seed {seed}: input {input} at {value} gives {order:?}"
                        );
                    }
                }
                for mut point in some_points(&pair, &mut draw, 8) {
                    point[input] = draw.one_of(&[from, to, from.midpoint(to)]);
                    let [a, b] = sols(&pair, &point);
                    match settles {
                        Settles::FirstHigher => assert!(a[1] > b[0], "seed {seed} at {point:?}"),
                        Settles::SecondHigher => assert!(b[1] > a[0], "seed {seed} at {point:?}"),
                        Settles::Equal => {
                            assert!(a[0] <= b[1] && b[0] <= a[1], "seed {seed} at {point:?}");
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    assert!(settling > 0 && useless > 0, "{settling} {useless}");
}

/// A triol with a diisocyanate in balance. With both conversions `p`, the finite chance looking out of the triol is
/// `(1-p²)/p²`, and looking out of the diisocyanate `1-p+p·((1-p²)/p²)²`.
fn balanced(conversion: usize, lot: usize) -> RangedNetwork {
    RangedNetwork {
        species: vec![
            assayed(GroupSide::A, 3, Rational::integer(60), lot),
            assayed(GroupSide::B, 2, Rational::integer(60), lot),
        ],
        conversion,
    }
}

/// The gel point of this pair is a conversion of `1/√2`. Below it both sols are 1, so an exact conversion there settles the
/// question, and above it the two lots allow either order.
#[test]
fn an_exact_conversion_below_the_gel_point_settles_a_tie() {
    let lot = || range(q(99, 100_000), q(101, 100_000));
    let mut networks = [balanced(2, 0), balanced(2, 1)];
    // Only the triol's assay is uncertain. The other side has 60 g at 1 eq/kg.
    for network in &mut networks {
        network.species[1].eq_per_gram = Vec::new();
        network.species[1].fixed_eq = q(60, 1000);
    }
    let pair = SolComparison::new(networks, vec![lot(), lot(), range(q(1, 2), q(9, 10))]).unwrap();
    let parts = pair.settles(2, 300);
    println!("{parts:?}");
    let (first, last) = (parts.first().unwrap(), parts.last().unwrap());
    assert_eq!((first.from, first.settles), (0, Settles::Equal));
    assert_eq!((last.to, last.settles), (STEPS, Settles::Nothing));
    // Between them lies the gel point, at 0.5177 of the range for balanced groups.
    let share = |step: u32| f64::from(step) / f64::from(STEPS);
    assert!((0.4..0.5178).contains(&share(first.to)), "{parts:?}");
    assert!((0.5177..0.6).contains(&share(last.from)), "{parts:?}");
}

#[test]
fn one_composition_in_two_batch_sizes_is_equal() {
    let inputs = vec![
        range(q(99, 100_000), q(101, 100_000)),
        range(q(9, 10), q(95, 100)),
    ];
    let water = |mass_g: i128| RangedSpecies {
        side: GroupSide::A,
        functionality: 2,
        mass_g: q(mass_g, 10),
        fixed_eq: q(mass_g, 90),
        eq_per_gram: Vec::new(),
    };
    let batch = |times: i128| {
        let mut network = balanced(1, 0);
        for s in &mut network.species {
            s.mass_g = s.mass_g.checked_mul(Rational::integer(times)).unwrap();
        }
        network.species.push(water(times));
        network
    };
    let pair = SolComparison::new([batch(1), batch(3)], inputs.clone()).unwrap();
    assert_eq!(pair.order(&pair.everywhere(), 100), SolOrder::Equal);
    assert_eq!(pair.difference_range(1e-9, 1).reached, [0.0; 2]);
    // One batch with a third more water is another composition.
    let mut wetter = batch(3);
    wetter.species.pop();
    wetter.species.push(water(4));
    let pair = SolComparison::new([batch(1), wetter], inputs).unwrap();
    assert_ne!(pair.order(&pair.everywhere(), BUDGET), SolOrder::Equal);
}

#[test]
fn a_balanced_network_has_the_closed_form_sol() {
    let inputs = vec![
        range(q(1, 1000), q(1, 1000)),
        range(q(9, 10), q(9, 10)),
        range(q(95, 100), q(95, 100)),
    ];
    let pair = SolComparison::new([balanced(1, 0), balanced(2, 0)], inputs).unwrap();
    for (network, p) in [(0, 0.9_f64), (1, 0.95)] {
        let triol = (1.0 - p * p) / (p * p);
        let diisocyanate = 1.0 - p + p * triol * triol;
        let expected = f64::midpoint(triol.powi(3), diisocyanate.powi(2));
        let found = pair.range(network, 1e-9, 100);
        assert!(
            (found.bounds.lo() - expected).abs() < 1e-12
                && (found.bounds.hi() - expected).abs() < 1e-12,
            "{found:?} is not {expected}"
        );
    }
    assert_eq!(
        pair.order(&pair.everywhere(), BUDGET),
        SolOrder::FirstHigher
    );
}

#[test]
fn a_shared_lot_and_a_shared_cure_separate_what_separate_ones_do_not() {
    // One polyol lot and one isocyanate lot, weighed out at two indices. The leaner batch keeps more sol.
    let assays = [
        range(q(29, 10_000), q(31, 10_000)),
        range(q(50, 10_000), q(53, 10_000)),
    ];
    let cure = range(q(97, 100), q(99, 100));
    let network = |iso: i128, inputs: [usize; 3]| RangedNetwork {
        species: vec![
            assayed(GroupSide::A, 3, Rational::integer(100), inputs[0]),
            assayed(GroupSide::B, 2, Rational::integer(iso), inputs[1]),
        ],
        conversion: inputs[2],
    };
    let together = SolComparison::new(
        [network(48, [0, 1, 2]), network(54, [0, 1, 2])],
        vec![assays[0], assays[1], cure],
    )
    .unwrap();
    assert_eq!(
        together.order(&together.everywhere(), BUDGET),
        SolOrder::FirstHigher
    );
    let swapped = SolComparison::new(
        [network(54, [0, 1, 2]), network(48, [0, 1, 2])],
        vec![assays[0], assays[1], cure],
    )
    .unwrap();
    assert_eq!(
        swapped.order(&swapped.everywhere(), BUDGET),
        SolOrder::SecondHigher
    );
    let apart = SolComparison::new(
        [network(48, [0, 1, 2]), network(54, [3, 4, 5])],
        vec![assays[0], assays[1], cure, assays[0], assays[1], cure],
    )
    .unwrap();
    assert!(matches!(
        apart.order(&apart.everywhere(), BUDGET),
        SolOrder::NotSeparated { .. }
    ));
    let [a, b] = [0, 1].map(|n| together.range(n, 1e-4, 1000).reached);
    assert!(a[0] < b[1], "the separate ranges {a:?} and {b:?} overlap");
}

#[test]
fn two_recipes_that_do_not_gel_are_equal_and_one_that_may_is_not() {
    let lot = range(q(9, 10_000), q(11, 10_000));
    let below = range(q(50, 100), q(60, 100));
    let across = range(q(50, 100), q(90, 100));
    let pair = |second| {
        let second_batch = RangedNetwork {
            species: vec![
                assayed(GroupSide::A, 3, Rational::integer(60), 0),
                assayed(GroupSide::B, 2, Rational::integer(61), 0),
            ],
            conversion: 2,
        };
        SolComparison::new([balanced(1, 0), second_batch], vec![lot, below, second]).unwrap()
    };
    let none = pair(below);
    assert_eq!(none.order(&none.everywhere(), BUDGET), SolOrder::Equal);
    assert_eq!(none.range(0, 1e-6, 10).bounds.lo(), 1.0);
    // The gel point of the second lies inside its range of conversions, so the two are equal below it.
    let some = pair(across);
    assert!(matches!(
        some.order(&some.everywhere(), BUDGET),
        SolOrder::NotSeparated { .. }
    ));
    let conversion = some.settles(2, 200);
    assert_eq!(conversion.first().unwrap().settles, Settles::Equal);
    assert_eq!(conversion.last().unwrap().settles, Settles::FirstHigher);
}

#[test]
fn equal_exact_values_are_equal_whichever_input_holds_them() {
    let inputs = vec![
        range(q(1, 1000), q(2, 1000)),
        range(q(95, 100), q(95, 100)),
        range(q(95, 100), q(95, 100)),
        range(q(95, 100), q(96, 100)),
    ];
    let order = |second| {
        let pair = SolComparison::new([balanced(1, 0), balanced(second, 0)], inputs.clone());
        let pair = pair.unwrap();
        pair.order(&pair.everywhere(), BUDGET)
    };
    assert_eq!(order(2), SolOrder::Equal);
    assert_ne!(order(3), SolOrder::Equal);
}

#[test]
fn a_point_with_long_fractions_is_still_solved_again() {
    // Equivalent weights of about 450 and 410 g for the polyols, 190 g for the isocyanate.
    let weights = [[44_021, 44_977], [40_993, 41_981], [18_979, 19_013]];
    let mut inputs = weights
        .map(|[lo, hi]| range(q(100, hi), q(100, lo)))
        .to_vec();
    inputs.push(range(q(95, 100), q(97, 100)));
    let network = |iso: i128| RangedNetwork {
        species: vec![
            assayed(GroupSide::A, 2, Rational::integer(60), 0),
            assayed(GroupSide::A, 3, Rational::integer(40), 1),
            assayed(GroupSide::B, 2, Rational::integer(iso), 2),
        ],
        conversion: 3,
    };
    let pair = SolComparison::new([network(44), network(45)], inputs).unwrap();
    let point = [12_345, 54_321, 33_333, 11_111];
    for n in [0, 1] {
        assert!(pair.solve_at(n, &point).is_err());
        let near = pair.solve_near(n, &point).unwrap().sol_fraction();
        let bounds = pair.sol_at(n, &point);
        assert!(bounds.hi() - bounds.lo() < 1e-9 && bounds.lo() > 1e-4);
        assert!(near.lo() <= bounds.hi() + 1e-6 && near.hi() >= bounds.lo() - 1e-6);
    }
}

#[test]
fn unusable_networks_are_refused() {
    let lot = range(q(1, 1000), q(2, 1000));
    let cure = range(q(9, 10), Rational::ONE);
    let build = |change: &dyn Fn(&mut RangedNetwork), inputs: Vec<RationalInterval>| {
        let mut network = balanced(1, 0);
        change(&mut network);
        SolComparison::new([network, balanced(1, 0)], inputs)
    };
    assert!(build(&|_| {}, vec![lot, cure]).is_ok());
    let none = range(Rational::ZERO, q(2, 1000));
    let too_far = range(q(9, 10), q(11, 10));
    assert!(build(&|_| {}, vec![none, cure]).is_err());
    assert!(build(&|_| {}, vec![lot, too_far]).is_err());
    let changes: [&dyn Fn(&mut RangedNetwork); 7] = [
        &|n| n.conversion = 0,
        &|n| n.conversion = 7,
        &|n| n.species[0].functionality = 0,
        &|n| n.species[0].functionality = 65,
        &|n| n.species[0].eq_per_gram = vec![9],
        // One assay cannot count the groups of a species twice.
        &|n| n.species[0].eq_per_gram = vec![0, 0],
        &|n| {
            n.species.pop();
        },
    ];
    for (index, change) in changes.iter().enumerate() {
        assert!(build(change, vec![lot, cure]).is_err(), "change {index}");
    }
}

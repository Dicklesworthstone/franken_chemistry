//! BD-554.01. Compare the scale projection with the vertices of the full
//! two-dimensional feasible polygon, independently of offset elimination.

use super::support::{Input, Log, Rng, input_of, master_seed};
use super::{BasisDecl, Rational, RationalInterval, WeighedFeed, interval, q, recipe, record};
use std::time::Instant;

#[test]
fn an_interior_calibration_can_be_the_only_witness() {
    let spec = recipe(BasisDecl::MassFraction, "3/10", "7/10");
    let mut input = record(&spec);
    input
        .indicated_g
        .insert("solvent".into(), interval("2", "2"));
    input
        .indicated_g
        .insert("catalyst".into(), interval("5", "5"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let witness = feed.match_command().unwrap().unwrap();
    assert_eq!(witness.feasible_scale, interval("4/3", "4/3"));
    assert_eq!(witness.offset_g, q("1/3"));
    for mass in feed.masses() {
        assert!(std::ptr::eq(mass.balance, &feed.record().calibration));
        assert_eq!(mass.source, feed.record().source);
        assert_eq!(mass.indicated_g, feed.record().indicated_g[mass.slot]);
        assert_eq!(mass.programmed_g, feed.programmed_g()[mass.slot]);
        assert!(mass.corrected_g().unwrap().contains(mass.programmed_g));
    }
    let point = feed
        .evaluate(&witness.readings_g, q("4/3"), witness.offset_g)
        .unwrap();
    assert_eq!(&point.mass_g, feed.programmed_g());
    assert_eq!(point.fractions, *spec.amounts());
}

#[test]
fn matching_total_and_each_projection_can_hide_parallel_contradictions() {
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let mut input = record(&spec);
    input.calibration.scale = interval("1/2", "2");
    input.calibration.offset_g = interval("-1", "1");
    input
        .indicated_g
        .values_mut()
        .for_each(|r| *r = interval("4", "4"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    assert!(feed.total_g().contains(q("10")));
    for mass in feed.masses() {
        assert_eq!(mass.corrected_g().unwrap(), interval("1", "9"));
        assert!(mass.corrected_g().unwrap().contains(mass.programmed_g));
    }
    assert_eq!(feed.match_command().unwrap(), None);
}

#[test]
fn zero_indication_fixes_the_offset_and_can_leave_an_interval_of_scales() {
    let spec = recipe(BasisDecl::MassGrams, "1", "9");
    let mut input = record(&spec);
    input
        .indicated_g
        .insert("solvent".into(), interval("0", "0"));
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let found = feed.match_command().unwrap().unwrap();
    assert_eq!(found.feasible_scale, interval("1", "4/3"));
    assert_eq!(found.offset_g, q("1"));
    assert_eq!(found.readings_g["solvent"], Rational::ZERO);
    assert_eq!(found.readings_g["catalyst"], q("8"));
}

#[test]
fn exhaustion_is_a_typed_error_and_never_an_empty_intersection() {
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let mut input = record(&spec);
    input.calibration.scale = interval("1", "1");
    input.calibration.offset_g = interval("0", "0");
    let tiny = RationalInterval::point(Rational::new(1, i128::MAX).unwrap());
    input.indicated_g.values_mut().for_each(|r| *r = tiny);
    let feed = WeighedFeed::bind(&spec, input).unwrap();
    let refusal = feed.match_command().unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-NUM-OVERFLOW");
}

// Half-planes a*s + b*o <= c for the calibration and the two slots.
// Small integer inputs allow exact cross products with no library arithmetic.
fn vertex_scales([al, ah]: [i128; 2], [bl, bh]: [i128; 2]) -> Option<RationalInterval> {
    let lines = [
        (-1, 0, -1),
        (1, 0, 2),
        (0, -1, 1),
        (0, 1, 1),
        (al, 1, 3),
        (-ah, -1, -3),
        (bl, 1, 7),
        (-bh, -1, -7),
    ];
    let mut scales = Vec::new();
    for (i, &(a, b, c)) in lines.iter().enumerate() {
        for &(d, e, f) in &lines[..i] {
            let det = a * e - b * d;
            if det == 0 {
                continue;
            }
            let s = (c * e - b * f) * det.signum();
            let o = (a * f - c * d) * det.signum();
            if lines
                .iter()
                .all(|&(x, y, z)| x * s + y * o <= z * det.abs())
            {
                scales.push(Rational::new(s, det.abs()).unwrap());
            }
        }
    }
    Some(RationalInterval::new(*scales.iter().min()?, *scales.iter().max()?).unwrap())
}

#[test]
fn seeded_scale_extrema_and_exact_witnesses_preserve_the_command() {
    const CASES: usize = 1_000;
    let start = Instant::now();
    let seed = master_seed(554011);
    let mut rng = Rng::new(seed);
    let spec = recipe(BasisDecl::MassGrams, "3", "7");
    let id = spec.id();
    let report = |count: usize, outcome: &str| {
        let mut log = Log::new("weighed_command.jsonl", "BD-554.01");
        log.record(
            "solvent-catalyst-command",
            vec![
                ("generator".into(), input_of(include_str!("command.rs"))),
                ("formulation".into(), input_of(&id.display())),
                ("seed".into(), Input::Seed(seed)),
                ("cases".into(), input_of(&CASES.to_string())),
            ],
            vec![("cases".into(), count.to_string())],
            outcome,
            None,
            start,
        );
        log.emit();
    };
    for case in 0..CASES {
        let mut draw = |base: i128, count: usize| {
            let lo = base + rng.below(count) as i128;
            [lo, lo + rng.below(4) as i128]
        };
        let a = draw(1, 5);
        let b = draw(2, 8);
        let mut input = record(&spec);
        input.calibration.offset_g = interval("-1", "1");
        for (name, [lo, hi]) in [("solvent", a), ("catalyst", b)] {
            input.indicated_g.insert(
                name.into(),
                RationalInterval::new(Rational::integer(lo), Rational::integer(hi)).unwrap(),
            );
        }
        let expected = vertex_scales(a, b);
        let actual = WeighedFeed::bind(&spec, input).and_then(|feed| {
            let found = feed.match_command()?;
            let replayed = found.as_ref().is_none_or(|m| {
                feed.evaluate(&m.readings_g, m.feasible_scale.lo(), m.offset_g)
                    .is_ok_and(|p| p.mass_g == *spec.amounts() && p.total_g == q("10"))
            });
            Ok((
                found.map(|m| m.feasible_scale),
                replayed,
                feed.record().formulation,
            ))
        });
        if actual.as_ref().ok() != Some(&(expected, true, id)) || spec.id() != id {
            report(case + 1, "FAIL");
            panic!(
                "seed={seed} case={case} a={a:?} b={b:?} before={id:?} after={:?} expected={expected:?} got={actual:?}",
                spec.id()
            );
        }
    }
    report(CASES, "PASS");
}

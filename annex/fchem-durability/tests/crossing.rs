use fchem_durability::crossing::{
    FailureEvent::{First, Persistent, Terminal},
    FailureLaw, FailureSchedule, InspectionPath,
    InspectionRule::{Continuous, Discrete},
};
use fchem_durability::{Rational, RefusalCode};
use fchem_elements::RationalInterval;

fn q(s: &str) -> Rational {
    s.parse().unwrap()
}
fn band(a: &str, b: &str) -> RationalInterval {
    RationalInterval::new(q(a), q(b)).unwrap()
}
fn schedule(probabilities: &[&str], absorbing: bool) -> FailureSchedule {
    FailureSchedule {
        times_s: (1..=probabilities.len())
            .map(|i| Rational::integer(i as i128 * 10))
            .collect(),
        maximum_horizon_s: q("40"),
        absorbing,
        law: FailureLaw::Marginals(probabilities.iter().map(|s| q(s)).collect()),
    }
}

fn joint(rows: &[(&str, &str)]) -> FailureSchedule {
    let mut s = schedule(&["0", "0"], false);
    s.law = FailureLaw::WeightedInspections(
        rows.iter()
            .map(|(weight, bits)| InspectionPath {
                weight: q(weight),
                failed: bits.bytes().map(|bit| bit == b'1').collect(),
            })
            .collect(),
    );
    s
}

#[test]
fn identical_marginals_admit_three_distinct_first_crossing_probabilities() {
    let worlds: &[(&[(&str, &str)], &str)] = &[
        (&[("0.9", "00"), ("0.1", "11")], "0.10"),
        (
            &[
                ("0.81", "00"),
                ("0.09", "01"),
                ("0.09", "10"),
                ("0.01", "11"),
            ],
            "0.19",
        ),
        (&[("0.8", "00"), ("0.1", "10"), ("0.1", "01")], "0.20"),
    ];
    for (rows, expected) in worlds {
        let s = joint(rows);
        assert_eq!(
            s.probability(First, Discrete, q("20")).unwrap(),
            band(expected, expected)
        );
        assert_eq!(
            s.probability(Terminal, Discrete, q("20")).unwrap(),
            band("0.1", "0.1")
        );
    }
    let s = schedule(&["0.1", "0.1"], false);
    assert_eq!(
        s.probability(First, Discrete, q("20")).unwrap(),
        band("0.1", "0.2")
    );
    assert_eq!(
        s.probability(First, Continuous, q("20")).unwrap(),
        band("0.1", "1")
    );
}

#[test]
fn recovered_excursion_and_dwell_depend_on_cadence_and_horizon() {
    let s = joint(&[("1", "10")]);
    assert_eq!(
        s.probability(First, Discrete, q("20")).unwrap(),
        band("1", "1")
    );
    assert_eq!(
        s.probability(Terminal, Discrete, q("20")).unwrap(),
        band("0", "0")
    );
    let dwell = Persistent { dwell_s: q("10") };
    assert_eq!(
        s.probability(dwell, Discrete, q("20")).unwrap(),
        band("0", "0")
    );
    let s = schedule(&["0.1", "0.05"], false);
    assert_eq!(
        s.probability(Terminal, Continuous, q("20")).unwrap(),
        band("0.05", "0.05")
    );
    assert_eq!(
        s.probability(Terminal, Discrete, q("15")).unwrap(),
        band("0", "1")
    );
    assert_eq!(
        s.probability(dwell, Discrete, q("20")).unwrap(),
        band("0", "0.05")
    );
    assert_eq!(
        s.probability(dwell, Continuous, q("20")).unwrap(),
        band("0", "1")
    );
}

#[test]
fn absorbing_checks_even_outside_query_and_uses_dwell_onset() {
    let s = schedule(&["0.1", "0.2", "0.3"], true);
    let dwell = Persistent { dwell_s: q("10") };
    for rule in [Discrete, Continuous] {
        assert_eq!(
            s.probability(dwell, rule, q("30")).unwrap(),
            band("0.2", "0.2")
        );
        assert_eq!(s.probability(dwell, rule, q("5")).unwrap(), band("0", "0"));
    }
    assert_eq!(
        s.probability(dwell, Continuous, q("35")).unwrap(),
        band("0.2", "0.3")
    );
    assert_eq!(
        s.probability(First, Continuous, q("5")).unwrap(),
        band("0", "0.1")
    );
    assert_eq!(
        s.probability(First, Continuous, q("11")).unwrap(),
        band("0.1", "0.2")
    );
    assert_eq!(
        s.probability(Terminal, Discrete, q("11")).unwrap(),
        band("0.1", "0.1")
    );
    for mut s in [schedule(&["0.2", "0.1"], true), joint(&[("1", "10")])] {
        s.absorbing = true;
        assert_eq!(
            s.probability(First, Discrete, q("5")).unwrap_err().code,
            RefusalCode::DurabilityPathLawUndeclared
        );
    }
}

#[test]
fn irregular_time_grid_exhaustively_recovers_dwell_on_deterministic_paths() {
    let times = [0, 2, 8, 9, 17];
    for mask in 0..32 {
        let indicators: Vec<_> = (0..5).map(|i| mask & (1 << i) != 0).collect();
        let mut s = FailureSchedule {
            times_s: times.iter().map(|&t| Rational::integer(t)).collect(),
            absorbing: false,
            maximum_horizon_s: q("17"),
            law: FailureLaw::Marginals(
                indicators
                    .iter()
                    .map(|&x| if x { q("1") } else { q("0") })
                    .collect(),
            ),
        };
        for dwell in [1, 3, 8, 16] {
            let observed = (0..5).any(|a| {
                (a..5).any(|b| times[b] - times[a] >= dwell && indicators[a..=b].iter().all(|&x| x))
            });
            let event = Persistent {
                dwell_s: Rational::integer(dwell),
            };
            assert_eq!(
                s.probability(event, Discrete, q("17")).unwrap(),
                RationalInterval::point(if observed { q("1") } else { q("0") }),
            );
        }
        let m = s.clone();
        s.law = FailureLaw::WeightedInspections(vec![InspectionPath {
            weight: q("1"),
            failed: indicators.clone(),
        }]);
        let hit = RationalInterval::point(if indicators[..4].contains(&true) { q("1") } else { q("0") });
        assert_eq!(m.probability(First, Discrete, q("10")).unwrap(), hit);
        assert_eq!(s.probability(First, Discrete, q("10")).unwrap(), hit);
        for dwell in [1, 7, 9, 10] {
            let ok = (0..4).any(|a| (a..4).any(|b| times[b] - times[a] >= dwell && indicators[a..=b].iter().all(|&x| x)));
            let event = Persistent { dwell_s: Rational::integer(dwell) };
            let point = RationalInterval::point(if ok { q("1") } else { q("0") });
            assert_eq!(m.probability(event, Discrete, q("10")).unwrap(), point);
            assert_eq!(s.probability(event, Discrete, q("10")).unwrap(), point);
        }
        assert_eq!(m.probability(Terminal, Discrete, q("10")).unwrap(), band("0", "1"));
        assert_eq!(s.probability(Terminal, Discrete, q("10")).unwrap(), band("0", "1"));
        assert!(s.probability(First, Continuous, q("17")).is_err());
    }
}

#[test]
fn refuses_malformed_and_out_of_horizon_requests() {
    for s in [
        joint(&[("0.5", "11")]),
        joint(&[("1", "1")]),
        schedule(&["1.01"], false),
    ] {
        assert!(s.probability(First, Discrete, q("10")).is_err());
    }
    let mut s = schedule(&["1", "1"], true);
    assert!(s.probability(First, Discrete, q("41")).is_err());
    assert!(
        s.probability(Persistent { dwell_s: q("0") }, Discrete, q("20"))
            .is_err()
    );
    s.times_s[1] = q("10");
    assert!(s.probability(First, Discrete, q("10")).is_err());
}

#[test]
fn point_only_requires_identification_under_the_declared_path_rule() {
    let s = schedule(&["0.1", "0.2"], false);
    let error = s.point_probability(First, Discrete, q("20")).unwrap_err();
    assert_eq!(error.code, RefusalCode::DurabilityPathLawUndeclared);
    assert!(error.reason.contains("[1/5, 3/10]"));
    assert_eq!(
        s.point_probability(Terminal, Discrete, q("20")).unwrap(),
        q("0.2")
    );
    let all_failed = schedule(&["1", "0.3"], false);
    assert_eq!(
        all_failed
            .point_probability(First, Discrete, q("20"))
            .unwrap(),
        q("1")
    );
}

/// A small repeatable generator (xorshift).
struct Draw(u64);

impl Draw {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % limit as u64).unwrap()
    }
}

fn seconds(value: usize) -> Rational {
    Rational::integer(value as i128)
}

/// Failed for at least `dwell` seconds without a break by `horizon`. `states[k]` holds from second k to second k + 1.
fn lasts(states: &[bool], dwell: usize, horizon: usize) -> bool {
    (0..=horizon.saturating_sub(dwell))
        .any(|start| start + dwell <= horizon && states[start..start + dwell].iter().all(|s| *s))
}

/// Draw populations second by second, look at them only at a few inspections, and ask for the bounds. The true share
/// must lie inside. It is counted here from the states themselves, without the library.
#[test]
fn the_bounds_hold_the_true_share_of_random_populations() {
    const END: usize = 16;
    let mut draw = Draw(20_261_225);
    let (mut open, mut fixed) = (0, 0);
    for case in 0..4000 {
        let absorbing = draw.below(3) == 0;
        let histories: Vec<(usize, Vec<bool>)> = (0..=draw.below(5))
            .map(|_| {
                let mut state = draw.below(3) == 0;
                let states = (0..=END).map(|_| {
                    let turns = draw.below(4) == 0;
                    state = if absorbing {
                        state || turns
                    } else {
                        state != turns
                    };
                    state
                });
                let states = states.collect();
                (1 + draw.below(9), states)
            })
            .collect();
        let parts: usize = histories.iter().map(|(count, _)| count).sum();
        let share = |failed: &dyn Fn(&[bool]) -> bool| {
            let count: usize = histories
                .iter()
                .filter(|(_, states)| failed(states))
                .map(|(count, _)| count)
                .sum();
            seconds(count).checked_div(seconds(parts)).unwrap()
        };
        let times: Vec<usize> = (0..=END).filter(|_| draw.below(4) == 0).collect();
        if times.is_empty() {
            continue;
        }
        let schedule = FailureSchedule {
            times_s: times.iter().map(|t| seconds(*t)).collect(),
            maximum_horizon_s: seconds(END),
            absorbing,
            law: FailureLaw::Marginals(times.iter().map(|t| share(&|s| s[*t])).collect()),
        };
        let horizon = draw.below(END + 1);
        let dwell = 1 + draw.below(8);
        let seen: Vec<usize> = times.iter().copied().filter(|t| *t <= horizon).collect();
        let runs = |s: &[bool]| {
            let at = |from: usize| seen[from..].iter().take_while(|t| s[**t]).last();
            (0..seen.len()).any(|i| at(i).is_some_and(|last| last - seen[i] >= dwell))
        };
        let lasting = Persistent {
            dwell_s: seconds(dwell),
        };
        let mut ask = |event, rule, truth: Rational| {
            let bounds = schedule.probability(event, rule, seconds(horizon)).unwrap();
            assert!(
                bounds.lo() <= truth && truth <= bounds.hi(),
                "case {case}: {event:?} {rule:?} by {horizon}: {truth} outside {bounds:?}, inspected {times:?}, {histories:?}"
            );
            if bounds.lo() == bounds.hi() {
                fixed += 1;
            } else {
                open += 1;
            }
        };
        ask(First, Continuous, share(&|s| s[..=horizon].contains(&true)));
        ask(Terminal, Continuous, share(&|s| s[horizon]));
        ask(lasting, Continuous, share(&|s| lasts(s, dwell, horizon)));
        ask(First, Discrete, share(&|s| seen.iter().any(|t| s[*t])));
        ask(lasting, Discrete, share(&runs));
        if seen.last() == Some(&horizon) {
            ask(Terminal, Discrete, share(&|s| s[horizon]));
        }
    }
    // Both kinds of answer have to occur, or the comparison shows little.
    assert!(open > 2000 && fixed > 2000, "{open} open, {fixed} fixed");
}

#[test]
fn overlapping_nonabsorbing_dwell_keeps_conservative_marginal_bounds() {
    let event = Persistent { dwell_s: q("10") };
    let horizon = q("30");
    let marginals = schedule(&["1", "2/5", "1"], false);
    assert_eq!(
        marginals.probability(event, Discrete, horizon).unwrap(),
        band("2/5", "4/5")
    );
    let error = marginals
        .point_probability(event, Discrete, horizon)
        .unwrap_err();
    assert_eq!(error.code, RefusalCode::DurabilityPathLawUndeclared);
    assert!(error.reason.contains("bounds"), "{}", error.reason);
    assert!(error.reason.contains("[2/5, 4/5]"), "{}", error.reason);

    let mut weighted = marginals;
    weighted.law = FailureLaw::WeightedInspections(vec![
        InspectionPath {
            weight: q("2/5"),
            failed: vec![true, true, true],
        },
        InspectionPath {
            weight: q("3/5"),
            failed: vec![true, false, true],
        },
    ]);
    assert_eq!(
        weighted.probability(event, Discrete, horizon).unwrap(),
        band("2/5", "2/5")
    );
    assert_eq!(
        weighted
            .point_probability(event, Discrete, horizon)
            .unwrap(),
        q("2/5")
    );
}

#[test]
fn cutoff_dwell_excludes_recovery_at_cutoff_and_strictly_larger_dwell() {
    let grid = |mut s: FailureSchedule| {
        s.times_s = [0, 5, 10, 15].map(seconds).to_vec();
        s.maximum_horizon_s = q("15");
        s
    };
    let (h, d10, d11) = (
        q("10"),
        Persistent { dwell_s: q("10") },
        Persistent { dwell_s: q("11") },
    );
    for (bits, probs, at_10) in [
        ("1101", ["1", "1", "0", "1"], "0"),
        ("1110", ["1", "1", "1", "0"], "1"),
    ] {
        let path = grid(joint(&[("1", bits)]));
        assert_eq!(path.point_probability(d10, Discrete, h).unwrap(), q(at_10));
        assert_eq!(path.point_probability(d11, Discrete, h).unwrap(), q("0"));
        let marg = grid(schedule(&probs, false));
        assert_eq!(
            marg.probability(d10, Discrete, h).unwrap(),
            band(at_10, at_10)
        );
        assert_eq!(marg.probability(d11, Discrete, h).unwrap(), band("0", "0"));
    }
}

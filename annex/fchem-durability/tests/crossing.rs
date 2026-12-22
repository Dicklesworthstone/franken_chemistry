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
        s.law = FailureLaw::WeightedInspections(vec![InspectionPath {
            weight: q("1"),
            failed: indicators,
        }]);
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

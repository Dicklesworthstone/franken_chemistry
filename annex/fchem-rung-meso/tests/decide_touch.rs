//! FW-77.02: the two J-A questions on the table of `docs/delivery/FW-77/touch_grid.py`. The comparison with `decision.py`
//! on 227 questions runs through the binary, in `annex/fchem-cli/tests/decide.rs`.

use fchem_elements::{Rational, RefusalCode, Result};
use fchem_rung_meso::decide_touch::{
    Decision, Dwell, Foam, Input, Limit, Standing, Stop, Study, Unknown, Verdict,
};

const GRID: &str = include_str!("../../../docs/delivery/FW-77/touch_grid.json");
const SCENARIO: &str = include_str!("../../../docs/delivery/FW-73/scenario.toml");
const NONE: (Rational, Rational) = (Rational::ZERO, Rational::ZERO);

fn study() -> &'static Study {
    Study::published().unwrap()
}

fn n(text: &str) -> Rational {
    text.parse().unwrap()
}

fn foam(melting: &str, fusion: &str, errors: [&str; 2]) -> Foam {
    Foam {
        melting_c: n(melting),
        fusion_j_g: n(fusion),
        melting_error_k: n(errors[0]),
        fusion_error_j_g: n(errors[1]),
    }
}

fn exact(melting: &str, fusion: &str) -> Foam {
    foam(melting, fusion, ["0", "0"])
}

fn limit(decision: &Decision, input: Input) -> Limit {
    *decision.limits.iter().find(|l| l.input == input).unwrap()
}

fn unknown(decision: &Decision, input: Input) -> Unknown {
    *decision.unknowns.iter().find(|u| u.input == input).unwrap()
}

fn refused(result: Result<Decision>) -> String {
    let refusal = result.unwrap_err();
    assert_eq!(refusal.code, RefusalCode::NetworkDomain, "{refusal:?}");
    assert!(!refusal.next_actions.join("").is_empty(), "{refusal:?}");
    refusal.reason
}

#[test]
fn hand_computed_contact() {
    // Table rows for 1800 s: 59.0509 and 60.4758 at 26 °C, 58.9216 and 60.3356 at 26.1 °C, for 100 and 112.5 J/g. At
    // 27 °C and 150 J/g it is 62.7501. The allowance is 0.048 for each foam.
    let base = exact("26", "100");
    let ask = |rival: &Foam| study().contact(rival, &base, Dwell::HalfHour).unwrap();
    let at_knots = ask(&exact("27", "150"));
    assert_eq!(at_knots.difference, n("3.6992"));
    assert_eq!(at_knots.allowance, n("0.096"));
    assert_eq!(at_knots.range.lo(), n("3.6032"));
    assert_eq!(at_knots.range.hi(), n("3.7952"));
    assert_eq!(at_knots.standing, Standing::Rival);
    assert_eq!(at_knots.verdict, Verdict::Satisfied);
    // The middle of the cell is the mean of its corners, 59.695975.
    assert_eq!(ask(&exact("26.05", "106.25")).difference, n("0.645075"));

    // Along 100 J/g the heat falls by 0.1293 in the first 0.1 K. Half of that is lost after 0.05 K. It is less than the
    // allowance, so it settles nothing even without any stated error.
    let half = exact("26.05", "100");
    let near = study().contact(&base, &half, Dwell::HalfHour).unwrap();
    assert_eq!(near.difference, n("0.06465"));
    let up = limit(&near, Input::Melting).up;
    assert_eq!((up.distance, up.stop), (n("0.05"), Stop::Boundary));
    assert_eq!(near.verdict, Verdict::Indeterminate);
    assert!(near.unknowns.is_empty());

    // At 26 °C, 12.5 J/g more are worth 1.4249. An error of 12.5 * 1.3289 / 1.4249 J/g uses up all but the allowance, so
    // the range touches zero, which settles nothing (plan §22.3). It is 11.6578 J/g, not a whole number of steps.
    let mut rival = exact("26", "112.5");
    rival.fusion_error_j_g = n("332225/28498");
    let touch = ask(&rival);
    assert_eq!(touch.range.lo(), Rational::ZERO);
    assert_eq!(touch.verdict, Verdict::Indeterminate);
    let error = unknown(&touch, Input::Fusion);
    assert_eq!(
        (error.settles_at, error.open_at),
        (Some(n("11.6")), n("332225/28498"))
    );
}

#[test]
fn a_question_that_the_coarse_grid_settled_the_wrong_way() {
    // The slab model itself, at half its cell size and time step on nine points of this box, has the rival ahead by
    // 0.315 to 0.819 kJ/m². The grid with one row per kelvin has it behind by 0.252 to 0.706.
    let rival = foam("23.5", "88", ["0.1", "1"]);
    let answer = study()
        .contact(&rival, &study().reference, Dwell::HalfHour)
        .unwrap();
    assert_eq!(answer.verdict, Verdict::Satisfied);
    assert!(answer.range.lo() < n("0.315") && n("0.819") < answer.range.hi());
}

#[test]
fn hand_computed_recharge() {
    // At 50 J/g the table gives 0.87963 at 23.00 °C, 0.89864 at 23.05 °C and 0.91764 at 23.10 °C, so 0.9 is reached
    // after 0.05 * (1 + 136/1900) K.
    let to_target = n("509/9500");
    let short = study()
        .recharge(&exact("23", "50"), NONE, n("0.9"))
        .unwrap();
    assert_eq!(short.difference, n("-0.02037"));
    assert_eq!(short.allowance, n("0.003"));
    assert_eq!(short.range.hi(), n("-0.01737"));
    assert_eq!(short.standing, Standing::Below);
    assert_eq!(short.verdict, Verdict::Violated);
    assert_eq!(limit(&short, Input::Melting).up.distance, to_target);

    // Exactly on the target the foam meets it, and the requirement to give back more stays open.
    let mut equal = exact("23", "50");
    equal.melting_c = equal.melting_c.checked_add(to_target).unwrap();
    let equal = study().recharge(&equal, NONE, n("0.9")).unwrap();
    assert_eq!(equal.difference, Rational::ZERO);
    assert_eq!(equal.standing, Standing::Meets);
    assert_eq!(equal.verdict, Verdict::Indeterminate);

    // Four kelvin of supercooling on a melting point four kelvin higher is the same freezing temperature.
    let shifted = study()
        .recharge(&exact("27", "50"), (n("4"), Rational::ZERO), n("0.9"))
        .unwrap();
    assert_eq!(shifted.difference, short.difference);
    let less = limit(&shifted, Input::Supercooling).down;
    assert_eq!((less.distance, less.stop), (to_target, Stop::Boundary));

    // The planted defect: the same foam without its supercooling reads as recharged.
    let dropped = study()
        .recharge(&exact("27", "50"), NONE, n("0.9"))
        .unwrap();
    assert_eq!(dropped.verdict, Verdict::Satisfied);
}

#[test]
fn the_readme_questions_are_open_only_because_of_their_errors() {
    let reference = study().reference;
    let ask = |errors| {
        study()
            .contact(&foam("26.19", "113.4", errors), &reference, Dwell::HalfHour)
            .unwrap()
    };
    let both = ask(["0.20", "2"]);
    assert_eq!(both.standing, Standing::Rival);
    assert_eq!(both.verdict, Verdict::Indeterminate);
    assert!(both.unknowns.iter().all(|u| u.matters));
    assert_eq!(unknown(&both, Input::Melting).settles_at, Some(n("0.1")));
    assert_eq!(unknown(&both, Input::Fusion).settles_at, Some(n("0.7")));
    // The planted defect: a program that ignores the errors calls it for the rival. So does either error alone.
    for errors in [["0", "0"], ["0.20", "0"], ["0", "2"]] {
        let settled = ask(errors);
        assert_eq!(settled.verdict, Verdict::Satisfied, "{errors:?}");
        assert!(settled.unknowns.is_empty());
    }

    let recharge = study()
        .recharge(&exact("27.10", "100"), (n("4"), n("0.10")), n("0.9"))
        .unwrap();
    assert_eq!(recharge.standing, Standing::Meets);
    assert_eq!(recharge.verdict, Verdict::Indeterminate);
    assert_eq!(recharge.unknowns.len(), 1);
    assert_eq!(
        unknown(&recharge, Input::Supercooling).settles_at,
        Some(n("0.02"))
    );
}

/// Points across the study at a fixed stride, so the cases are the same on every run.
fn foams(errors: [&'static str; 2]) -> Vec<Foam> {
    (0..12_i128)
        .map(|i| Foam {
            melting_c: Rational::new(1900 + 137 * i, 100).unwrap(),
            fusion_j_g: Rational::new(600 + 1510 * (i % 12), 100)
                .unwrap()
                .max(n("60")),
            melting_error_k: n(errors[0]),
            fusion_error_j_g: n(errors[1]),
        })
        .collect()
}

#[test]
fn swapping_the_two_foams_negates_the_difference() {
    let foams = foams(["0.3", "2.5"]);
    for a in &foams {
        for b in &foams {
            for dwell in Dwell::ALL {
                let ab = study().contact(a, b, dwell).unwrap();
                let ba = study().contact(b, a, dwell).unwrap();
                assert_eq!(ab.difference, ba.difference.checked_neg().unwrap());
                assert_eq!(ab.range.lo(), ba.range.hi().checked_neg().unwrap());
                let opposite = match ba.verdict {
                    Verdict::Satisfied => Verdict::Violated,
                    Verdict::Violated => Verdict::Satisfied,
                    Verdict::Indeterminate => Verdict::Indeterminate,
                };
                assert_eq!(ab.verdict, opposite);
            }
        }
    }
}

/// The verdicts that a growing error opened, as (Satisfied, Violated). An open question must stay open.
fn opened(ask: impl Fn(Rational) -> Decision) -> (usize, usize) {
    let mut count = (0, 0);
    let mut before: Option<Decision> = None;
    for width in ["0", "0.05", "0.2", "0.45", "0.9"].map(n) {
        let now = ask(width);
        if let Some(before) = before {
            assert!(now.range.lo() <= before.range.lo());
            assert!(now.range.hi() >= before.range.hi());
            if now.verdict != before.verdict {
                assert_eq!(now.verdict, Verdict::Indeterminate, "{width:?}");
                match before.verdict {
                    Verdict::Satisfied => count.0 += 1,
                    Verdict::Violated => count.1 += 1,
                    Verdict::Indeterminate => {}
                }
            }
        }
        before = Some(now);
    }
    count
}

fn sum(counts: impl Iterator<Item = (usize, usize)>) -> (usize, usize) {
    counts.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// A melting error of `width`, or a fusion error of ten times that.
fn widened(foam: &Foam, melting: bool, width: Rational) -> Foam {
    let mut foam = *foam;
    if melting {
        foam.melting_error_k = width;
    } else {
        foam.fusion_error_j_g = width.checked_mul(n("10")).unwrap();
    }
    foam
}

/// The counts come from the same table by a separate Python calculation.
#[test]
fn a_wider_error_never_settles_an_open_question() {
    // The first twelve are far from the reference, 25.69 °C and 103.4 J/g. The rest are near.
    let near = ["25.09", "25.39", "25.59", "25.79", "25.99", "26.29"]
        .into_iter()
        .flat_map(|melting| ["97.4", "103.4", "109.4"].map(|fusion| exact(melting, fusion)));
    let starts: Vec<Foam> = foams(["0", "0"]).into_iter().chain(near).collect();
    for (dwell, expected) in Dwell::ALL.into_iter().zip([(9, 13), (14, 16), (8, 8)]) {
        let counts = starts.iter().flat_map(|start| {
            [true, false].map(|melting| {
                opened(|width| {
                    let rival = widened(start, melting, width);
                    study().contact(&rival, &study().reference, dwell).unwrap()
                })
            })
        });
        assert_eq!(sum(counts), expected, "{dwell:?}");
    }

    let freezing = [
        "22.71", "22.91", "23.01", "23.09", "23.11", "23.19", "23.31", "23.51",
    ];
    let counts = freezing.into_iter().flat_map(|at| {
        ["60", "103.4", "200"].into_iter().flat_map(move |fusion| {
            let mut start = exact(at, fusion);
            start.melting_c = start.melting_c.checked_add(n("2")).unwrap();
            let ask =
                |foam: &Foam, error| study().recharge(foam, (n("2"), error), n("0.9")).unwrap();
            [
                opened(|width| ask(&widened(&start, true, width), Rational::ZERO)),
                opened(|width| ask(&widened(&start, false, width), Rational::ZERO)),
                opened(|width| ask(&start, width)),
            ]
        })
    });
    assert_eq!(sum(counts), (24, 22));
}

#[test]
fn questions_outside_the_study_are_refused() {
    let reference = study().reference;
    let ask = |foam: Foam| refused(study().contact(&foam, &reference, Dwell::HalfHour));
    assert!(ask(exact("17.99", "100")).contains("melting point"));
    assert!(ask(exact("26", "251")).contains("fusion heat"));
    assert!(ask(foam("38", "100", ["0.1", "0"])).contains("melting point"));
    assert!(ask(foam("26", "100", ["-0.1", "0"])).contains("negative"));

    let cool = |foam: Foam, cold, error, target| {
        refused(study().recharge(&foam, (n(cold), n(error)), n(target)))
    };
    let plain = exact("27", "100");
    assert!(cool(plain, "0", "0", "0.85").contains("targets"));
    assert!(cool(plain, "1", "1.5", "0.9").contains("supercooling"));
    assert!(cool(plain, "8", "0.1", "0.9").contains("supercooling"));
    // 34 °C less half of the 2.63 K melting range is 32.685 °C.
    assert!(cool(exact("32.6851", "100"), "8", "0", "0.9").contains("fully liquid"));
    assert!(
        study()
            .recharge(&exact("32.685", "100"), (n("8"), n("0")), n("0.9"))
            .is_ok()
    );
}

#[test]
fn an_edited_study_is_refused() {
    let edited = [
        (GRID.replacen("59.0509", "59.0508", 1), SCENARIO.to_owned()),
        (
            GRID.replacen("\"allowance\": 0.048", "\"allowance\": 0.000", 1),
            SCENARIO.to_owned(),
        ),
        (GRID.to_owned(), SCENARIO.replacen("25.69", "25.70", 1)),
        (format!("{GRID}\n"), SCENARIO.to_owned()),
    ];
    for (grid, scenario) in edited {
        assert!(grid != GRID || scenario != SCENARIO);
        let refusal = Study::read(&grid, &scenario).unwrap_err();
        assert_eq!(refusal.code, RefusalCode::SourceUnresolved);
        assert!(refusal.reason.contains("digest"), "{refusal:?}");
    }
    assert!(Study::read(GRID, SCENARIO).is_ok());
}

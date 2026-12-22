//! FW-77.02: the two J-A questions on the published FW-73.01 grid. The comparison with `decision.py` on 215 questions
//! runs through the binary, in `annex/fchem-cli/tests/decide.rs`.

use fchem_elements::{Rational, RefusalCode, Result};
use fchem_rung_meso::decide_touch::{
    Decision, Dwell, Foam, Input, Limit, Standing, Stop, Study, Unknown, Verdict,
};

const GRID: &str = include_str!("../../../docs/delivery/FW-73/result.json");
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
    // Grid rows for 1800 s: 59.051 and 64.482 at 26 °C, 57.733 and 62.750 at 27 °C, for 100 and 150 J/g.
    let base = exact("26", "100");
    let at_knots = study()
        .contact(&exact("27", "150"), &base, Dwell::HalfHour)
        .unwrap();
    assert_eq!(at_knots.difference, n("3.699"));
    assert_eq!(at_knots.standing, Standing::Rival);
    assert_eq!(at_knots.verdict, Verdict::Satisfied);
    // The middle of the cell is the mean of its corners, 61.004.
    let middle = study()
        .contact(&exact("26.5", "125"), &base, Dwell::HalfHour)
        .unwrap();
    assert_eq!(middle.difference, n("1.953"));

    // Along 100 J/g the heat falls by 1.318 per kelvin above 26 °C. A lead of 0.659 is lost after half a kelvin.
    let half = exact("26.5", "100");
    let near = study().contact(&base, &half, Dwell::HalfHour).unwrap();
    assert_eq!(near.difference, n("0.659"));
    let up = limit(&near, Input::Melting).up;
    assert_eq!((up.distance, up.stop), (n("0.5"), Stop::Boundary));

    // Half a kelvin more on the rival makes it an exact touch, which settles nothing (plan §22.3).
    let mut rival = base;
    rival.melting_error_k = n("0.5");
    let touch = study().contact(&rival, &half, Dwell::HalfHour).unwrap();
    assert_eq!(touch.range.lo(), Rational::ZERO);
    assert_eq!(touch.verdict, Verdict::Indeterminate);
    let error = unknown(&touch, Input::Melting);
    assert_eq!(
        (error.settles_at, error.open_at),
        (Some(n("0.49")), n("0.5"))
    );
}

#[test]
fn hand_computed_recharge() {
    // At 50 J/g the grid gives 0.880 at 23.00 °C and 0.975 at 23.25 °C, so 0.9 is reached after 0.25 * 20/95 K.
    let short = study()
        .recharge(&exact("23", "50"), NONE, n("0.9"))
        .unwrap();
    assert_eq!(short.difference, n("-0.02"));
    assert_eq!(short.standing, Standing::Below);
    assert_eq!(short.verdict, Verdict::Violated);
    assert_eq!(limit(&short, Input::Melting).up.distance, n("1/19"));

    // Four kelvin of supercooling on a melting point four kelvin higher is the same freezing temperature.
    let shifted = study()
        .recharge(&exact("27", "50"), (n("4"), Rational::ZERO), n("0.9"))
        .unwrap();
    assert_eq!(shifted.difference, short.difference);
    let less = limit(&shifted, Input::Supercooling).down;
    assert_eq!((less.distance, less.stop), (n("1/19"), Stop::Boundary));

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
    assert_eq!(unknown(&both, Input::Melting).settles_at, Some(n("0.14")));
    assert_eq!(unknown(&both, Input::Fusion).settles_at, Some(n("1.2")));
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

#[test]
fn a_wider_error_never_settles_an_open_question() {
    let widths = ["0", "0.05", "0.2", "0.45", "0.9"].map(n);
    // The first twelve are far from the reference, 25.69 °C and 103.4 J/g, and no error here reaches it. The rest are near.
    let near = ["25.09", "25.39", "25.59", "25.79", "25.99", "26.29"]
        .into_iter()
        .flat_map(|melting| ["97.4", "103.4", "109.4"].map(|fusion| exact(melting, fusion)));
    let mut opened = Vec::new();
    for start in foams(["0", "0"]).into_iter().chain(near) {
        for axis in 0..2 {
            let mut before: Option<Decision> = None;
            for width in widths {
                let mut rival = start;
                if axis == 0 {
                    rival.melting_error_k = width;
                } else {
                    rival.fusion_error_j_g = width.checked_mul(n("10")).unwrap();
                }
                let now = study()
                    .contact(&rival, &study().reference, Dwell::Minute)
                    .unwrap();
                if let Some(before) = before {
                    assert!(now.range.lo() <= before.range.lo());
                    assert!(now.range.hi() >= before.range.hi());
                    if now.verdict != before.verdict {
                        assert_eq!(now.verdict, Verdict::Indeterminate, "{rival:?}");
                        opened.push(before.verdict);
                    }
                }
                before = Some(now);
            }
        }
    }
    // Counted from the same grid by a separate Python calculation.
    let count = |verdict| opened.iter().filter(|v| **v == verdict).count();
    assert_eq!(
        (count(Verdict::Satisfied), count(Verdict::Violated)),
        (15, 14)
    );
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
    assert!(cool(exact("32.69", "100"), "8", "0", "0.9").contains("fully liquid"));
    assert!(
        study()
            .recharge(&exact("32.68", "100"), (n("8"), n("0")), n("0.9"))
            .is_ok()
    );
}

#[test]
fn an_edited_study_is_refused() {
    let edited = [
        (GRID.replacen("59.051", "59.052", 1), SCENARIO.to_owned()),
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

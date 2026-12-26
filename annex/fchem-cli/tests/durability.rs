//! `fchem durability screen` with questions that a user would write (fc-bd-001-q2ivn). Every value here is made up.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::path::Path;

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem};

const EXAMPLE: &str = "annex/fchem-cli/examples/inputs/after-exposure.req";
const QUESTION: &str = include_str!("../examples/inputs/after-exposure.req");
const HORIZON: &str = "(horizon (after-exposure E))";
const TEMPERATURES: &str =
    "  (use-temperature-k 313.15)\n  (tested-temperatures-k 298.15 333.15)\n";
const UNREADABLE: &str = "FCHEM-IO-SCHEMA-INVALID";
const SERVICE_LIFE: &str = "FCHEM-DUR-SERVICE-LIFE";
const BELOW_TESTED: &str = "FCHEM-DUR-BELOW-TESTED-T";

fn log(ran: &Ran, case: &str) {
    common::Line {
        bead: "fc-bd-001-q2ivn",
        stage: "durability",
        detail: format!("\"case\":{},\"exit\":{}", json::string(case), ran.exit),
        inputs: ran.text("inputs_blake3").map_or_else(
            || "{}".to_owned(),
            |digest| format!("{{\"arguments\":{}}}", json::string(digest)),
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        elapsed_ms: ran.elapsed_ms,
        git_rev: ran.text("git_rev"),
    }
    .print();
}

fn ask_with(name: &str, text: &str, options: &[&str]) -> Ran {
    let file = format!("durability-{name}.req");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    std::fs::write(&path, text).unwrap();
    let ran = fchem(&[&["durability", "screen", path.to_str().unwrap()], options].concat());
    log(&ran, name);
    ran
}

fn ask(name: &str, text: &str) -> Ran {
    ask_with(name, text, &[])
}

/// The example with one part of it replaced.
fn with(name: &str, old: &str, new: &str) -> Ran {
    assert_eq!(QUESTION.matches(old).count(), 1, "{old}");
    ask(name, &QUESTION.replace(old, new))
}

fn at_with(name: &str, used: &str, tested: &str, options: &[&str]) -> Ran {
    let clauses = format!("  (use-temperature-k {used})\n  (tested-temperatures-k {tested})\n");
    assert_eq!(QUESTION.matches(TEMPERATURES).count(), 1);
    ask_with(name, &QUESTION.replace(TEMPERATURES, &clauses), options)
}

fn at(name: &str, used: &str, tested: &str) -> Ran {
    at_with(name, used, tested, &[])
}

fn layout() -> String {
    let help = fchem(&["durability", "screen", "--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    help.text("payload.command_help.input_format")
        .unwrap()
        .to_owned()
}

/// The file that the help shows is one that the command reads, and so is the example.
#[test]
fn the_layout_in_the_help_and_the_example_are_questions_with_an_answer() {
    let help = layout();
    let (file, _) = help.split_once("\n\n").unwrap();
    let answers = [
        ask("layout", file),
        fchem(&["durability", "screen", EXAMPLE]),
    ];
    for answer in &answers {
        assert_eq!(answer.exit, 0, "{}", answer.line);
        let screen = answer.payload().get("screen").and_then(Value::as_str);
        assert_eq!(screen, Some("clear"));
        let horizon = answer.text("payload.horizon");
        assert_eq!(horizon, Some("(after-exposure E)"));
    }
    assert_valid(&answers.map(|answer| answer.line));
}

/// Each horizon that the help lists is one that the command knows, and the advice for an unknown one lists the same.
#[test]
fn the_horizons_in_the_help_and_in_the_advice_are_the_ones_the_command_knows() {
    let help = layout();
    let (_, list) = help.split_once("The horizon is one of these:\n").unwrap();
    let clauses: Vec<&str> = list
        .lines()
        .map(|line| line.trim_start().split("  ").next().unwrap())
        .collect();
    assert_eq!(clauses.len(), 6, "{clauses:?}");
    for (index, clause) in clauses.iter().enumerate() {
        let name = format!("known-{index}");
        let answer = with(&name, HORIZON, &format!("(horizon {clause})"));
        assert_eq!(answer.text("payload.horizon"), Some(*clause));
        let clear = clause.starts_with("(after-exposure ");
        assert_eq!(answer.exit, if clear { 0 } else { 2 }, "{}", answer.line);
        assert_eq!(answer.code(), if clear { "none" } else { SERVICE_LIFE });
    }
    // What a user tried before the help said how.
    for (index, guess) in ["after-exposure", "declared-exposure", "(hours 500)", "none"]
        .iter()
        .enumerate()
    {
        let name = format!("guess-{index}");
        let refused = with(&name, HORIZON, &format!("(horizon {guess})"));
        assert_eq!((refused.exit, refused.code()), (1, UNREADABLE));
        let fix = refused.text("refusal.fix").unwrap();
        for clause in &clauses {
            assert!(fix.contains(clause), "{clause} is missing: {fix}");
        }
    }
}

/// The advice of a service-life refusal is a clause that gets an answer.
#[test]
fn the_advice_for_a_service_life_can_be_followed() {
    let refused = with("years", HORIZON, "(horizon (years 3))");
    assert_eq!((refused.exit, refused.code()), (2, SERVICE_LIFE));
    let fix = refused.text("refusal.fix").unwrap();
    let clause = fix.split('`').nth(1).unwrap();
    let followed = with("years-followed", HORIZON, clause);
    assert_eq!(followed.exit, 0, "{clause}: {}", followed.line);
}

/// Use at 40 °C and tests at 60 and 85 °C: the tests are too warm to answer, in whatever unit they are typed.
#[test]
fn a_test_temperature_in_celsius_does_not_clear_the_question() {
    for (name, used, tested) in [
        ("tests", "313.15", "60 85"),
        ("hot-tests", "313.15", "110 120.5"),
        ("tests-beside-a-cold-use", "193.15", "20 60"),
        ("everything", "40.5", "25 85"),
    ] {
        let refused = at(name, used, tested);
        assert_eq!((refused.exit, refused.code()), (1, UNREADABLE), "{name}");
        let what = refused.text("refusal.what").unwrap();
        assert!(what.contains("`tested-temperatures-k` has "), "{what}");
    }
    let refused = at("tests-in-celsius", "313.15", "85 60");
    let what = refused.text("refusal.what").unwrap();
    assert!(
        what.ends_with("only tests below 200 K clear this question, and `tested-temperatures-k` has 60 K, which is -213.15 °C"),
        "{what}"
    );
    let fix = refused.text("refusal.fix").unwrap();
    assert!(fix.contains(" 60 °C is 333.15 K."), "{fix}");
    // A service life is refused for its own reason.
    let clauses = "  (use-temperature-k 313.15)\n  (tested-temperatures-k 60 85)\n";
    let years = QUESTION.replace(TEMPERATURES, clauses);
    let years = ask(
        "years-in-celsius",
        &years.replace(HORIZON, "(horizon (years 3))"),
    );
    assert_eq!((years.exit, years.code()), (2, SERVICE_LIFE));
}

/// Tests in a freezer or in liquid nitrogen are real. If a warmer test clears the question too, they do not matter. If only
/// they clear it, `--kelvin` confirms them.
#[test]
fn a_question_about_the_cold_gets_an_answer() {
    for (name, used, tested) in [
        ("cold-and-room", "313.15", "298.15 60"),
        ("limit", "313.15", "200"),
    ] {
        let clear = at(name, used, tested);
        assert_eq!(clear.exit, 0, "{name}: {}", clear.line);
    }
    let plan = "data/journeys/j-b-02-coating-refusal/protocols.toml";
    for (name, used, tested) in [
        ("liquefied-gas", "111", "77 111 200"),
        ("freezer", "193.15", "193.15 293.15"),
        ("cold-transport", "255", "77 193.15 296"),
    ] {
        let asked = at(name, used, tested);
        assert_eq!((asked.exit, asked.code()), (1, UNREADABLE), "{name}");
        let fix = asked.text("refusal.fix").unwrap();
        let option = fix.split_once("add ").unwrap().1.trim_end_matches('.');
        for options in [
            &[option][..],
            &["--plan", plan, option],
            &[option, "--plan", plan],
        ] {
            let clear = at_with(name, used, tested, options);
            assert_eq!(clear.exit, 0, "{}", clear.line);
        }
        // The option confirms the unit. It does not switch the comparison off.
        let refused = at_with("too-warm-in-kelvin", used, "298.15", &[option]);
        assert_eq!((refused.exit, refused.code()), (2, BELOW_TESTED));
        let first = fchem(&["durability", "screen", option, EXAMPLE]);
        assert_eq!((first.exit, first.code()), (1, UNREADABLE));
        assert_valid(&[asked.line, refused.line]);
    }
}

/// The advice names the temperature of use exactly. A test at that temperature has to be cold enough.
#[test]
fn a_test_at_the_temperature_in_the_advice_clears_the_question() {
    let refused = at("use-with-many-digits", "310.927777", "333.15");
    let fix = refused.text("refusal.fix").unwrap();
    let there = fix.strip_prefix("Measure at ").unwrap();
    let (there, _) = there.split_once(" K or below.").unwrap();
    let clear = at("test-at-that-temperature", "310.927777", there);
    assert_eq!(clear.exit, 0, "{there}: {}", clear.line);
}

/// Without one of the temperatures the question is clear, and the answer says that nothing was compared.
#[test]
fn a_clear_question_without_a_temperature_says_so() {
    let used = "  (use-temperature-k 313.15)\n";
    let tested = "  (tested-temperatures-k 333.15 358.15)\n";
    for (name, clauses) in [("no-tests", used), ("no-use", tested), ("neither", "")] {
        let clear = with(name, TEMPERATURES, clauses);
        assert_eq!(clear.exit, 0, "{}", clear.line);
        assert!(
            clear
                .line
                .contains("nothing compared the use with the tests"),
            "{name}"
        );
    }
    let compared = ask("compared", QUESTION);
    assert!(
        !compared.line.contains("nothing compared"),
        "{}",
        compared.line
    );
}

/// The same question in kelvin is refused because of the tests. The user has already asked about an exposure, so the
/// advice is to measure at the temperature of use.
#[test]
fn tests_above_the_temperature_of_use_are_answered_with_that_temperature() {
    let refused = at("too-warm", "313.15", "333.15 358.15");
    assert_eq!((refused.exit, refused.code()), (2, BELOW_TESTED));
    let what = refused.text("refusal.what").unwrap();
    assert!(
        what.contains("the use temperature 313.15 K") && what.contains("temperature 333.15 K"),
        "{what}"
    );
    let fix = refused.text("refusal.fix").unwrap();
    assert!(fix.starts_with("Measure at 313.15 K or below."), "{fix}");
    assert!(!fix.contains("after a declared exposure"), "{fix}");
    let deciding = refused.text("refusal.deciding_experiment").unwrap();
    assert!(deciding.ends_with(", at 313.15 K or below"), "{deciding}");
    assert!(
        refused
            .line
            .contains("behaviour at 313.15 K, below the lowest tested 333.15 K"),
        "{}",
        refused.line
    );
    // The use in °C, the tests in kelvin.
    let slip = at("use-in-celsius", "40", "333.15 358.15");
    assert_eq!((slip.exit, slip.code()), (2, BELOW_TESTED));
    let fix = slip.text("refusal.fix").unwrap();
    assert!(
        fix.contains("If the use is at 40 °C, write 313.15."),
        "{fix}"
    );
    assert!(
        !refused.line.contains("If the use is at"),
        "{}",
        refused.line
    );
    assert_valid(&[refused.line]);
}

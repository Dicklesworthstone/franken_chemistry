//! `fchem durability screen` through the binary: kelvin screening, refusal advice, help layout,
//! and the worked clear checkpoint example.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::path::{Path, PathBuf};

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem};

fn ask(args: &[&str]) -> Ran {
    fchem(&[&["durability", "screen"], args].concat())
}

fn save(name: &str, text: &str) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("durability-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

fn requirement(horizon: &str, temperatures: &str) -> String {
    format!(
        concat!(
            "(task TASK-TEST-01\n",
            "  (mode bounds-only)\n",
            "  (source \"Test coating tack requirement\")\n",
            "  (horizon {horizon})\n",
            "{temperatures}",
            "  (requirement (atom no-tack (<= (obs probe_tack_work :after E) W_max))))\n",
        ),
        horizon = horizon,
        temperatures = temperatures,
    )
}

const EXAMPLE: &str = "annex/fchem-cli/examples/inputs/after-exposure.req";
const QUESTION: &str = include_str!("../examples/inputs/after-exposure.req");
const HORIZON: &str = "(horizon (after-exposure E))";
const TEMPERATURES: &str =
    "  (use-temperature-k 333.15)\n  (tested-temperatures-k 333.15 358.15)\n";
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

fn ask_text(name: &str, text: &str) -> Ran {
    ask_with(name, text, &[])
}

/// The example with one part of it replaced.
fn with(name: &str, old: &str, new: &str) -> Ran {
    assert_eq!(QUESTION.matches(old).count(), 1, "{old}");
    ask_text(name, &QUESTION.replace(old, new))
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
        ask_text("layout", file),
        fchem(&["durability", "screen", EXAMPLE]),
    ];
    for answer in &answers {
        assert_eq!(answer.exit, 0, "{}", answer.line);
        assert_eq!(answer.text("claim_class"), Some("NoClaim"));
        let screen = answer.payload().get("screen").and_then(Value::as_str);
        assert_eq!(screen, Some("clear"));
        let horizon = answer.text("payload.horizon");
        assert_eq!(horizon, Some("(after-exposure E)"));
    }
    assert_valid(&answers.map(|answer| answer.line));
}

fn retention_requirement(horizon: &str, extra: &str) -> String {
    // Keep the coating wording to check that the parsed observable drives the advice.
    requirement(horizon, extra).replace(
        "no-tack (<= (obs probe_tack_work :after E) W_max",
        "retention (>= (obs PROT-DSC-03 pcm_latent_retention :after E) R",
    )
}

#[test]
fn retention_suggests_only_checkpoint_dsc_and_preserves_the_mr47_refusal() {
    let mut lines = Vec::new();
    let req = retention_requirement("over-time", "  (owner-input duty unset OPEN-OWN-11)\n");
    for input in [&req, &req.replace("PROT-DSC-03 ", "")] {
        let ran = ask(&[&save("retention.req", input)]);
        assert_eq!(ran.exit, 2, "{}", ran.line);
        assert_eq!(ran.code(), "FCHEM-DUR-SERVICE-LIFE");
        assert_eq!(ran.text("refusal.protocol_ids.0"), Some("PROT-DSC-03"));
        assert!(ran.envelope.at("refusal.protocol_ids.1").is_none());
        assert_eq!(
            ran.envelope.at("refusal.deciding_experiment"),
            Some(&Value::Null)
        );
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains("fixed original composite mass"), "{fix}");
        assert!(fix.contains("Q_N/Q_0"), "{fix}");
        assert!(fix.contains("fchem durability retention"), "{fix}");
        assert!(!ran.line.contains("dry-and-retest"), "{}", ran.line);
        assert_eq!(ran.text("payload.plan_source"), Some("none"));
        let rule = ran.text("payload.still_open.0").unwrap();
        let duty = ran.text("payload.still_open.1").unwrap();
        assert!(rule.contains("field time"), "{rule}");
        assert!(duty.contains("OPEN-OWN-11"), "{duty}");
        let saved = save("retention.json", &ran.line);
        let replay = fchem(&["replay", &saved]);
        assert_eq!(replay.exit, 0, "{}", replay.line);
        assert_eq!(replay.text("payload.claim_class"), Some("Refused"));
        lines.push(replay.line);
        lines.push(ran.line);
    }
    let cold = retention_requirement(
        "(after-exposure E)",
        "  (use-temperature-k 283.15)\n  (tested-temperatures-k 293.15)\n",
    );
    let below = ask(&[&save("retention-cold.req", &cold)]);
    assert_eq!(below.code(), "FCHEM-DUR-BELOW-TESTED-T", "{}", below.line);
    let fix = below.text("refusal.fix").unwrap();
    assert!(
        fix.contains("283.15 K") && fix.contains("PROT-DSC-03"),
        "{fix}"
    );
    lines.push(below.line);
    let checkpoint = req.replace("over-time", "(after-exposure E)");
    let clear = ask(&[&save("retention-clear.req", &checkpoint)]);
    assert_eq!(clear.exit, 0, "{}", clear.line);
    assert_eq!(clear.text("payload.screen"), Some("clear"));
    lines.push(clear.line);
    assert_valid(&lines);
}

#[test]
fn mixed_unknown_and_mismatched_observables_get_no_unrelated_experiment() {
    let mut lines = Vec::new();
    let single = requirement("over-time", "");
    for input in [
        requirement(
            "over-time",
            "  (requirement (atom r (>= (obs PROT-DSC-03 pcm_latent_retention :after E) R)))\n",
        ),
        single.replace("probe_tack_work", "unknown_endpoint"),
        single.replace("probe_tack_work", "PROT-TACK-01 pcm_latent_retention"),
        single.replace("probe_tack_work", "PROT-DSC-03 probe_tack_work"),
    ] {
        let ran = ask(&[&save("no-default.req", &input)]);
        assert_eq!(ran.exit, 2, "{}", ran.line);
        assert_eq!(ran.code(), "FCHEM-DUR-SERVICE-LIFE");
        assert!(ran.text("refusal.fix").unwrap().contains("--plan PLAN"));
        assert_eq!(
            ran.envelope.at("refusal.deciding_experiment"),
            Some(&Value::Null)
        );
        assert!(ran.envelope.at("refusal.protocol_ids").is_none());
        for key in ["steps", "contingencies"] {
            let items = ran.payload().get(key).unwrap().as_array().unwrap();
            assert!(items.is_empty(), "{}", ran.line);
        }
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn probe_tack_keeps_the_coating_plan_and_an_explicit_plan_still_takes_priority() {
    let coating = "data/journeys/j-b-02-coating-refusal/protocols.toml";
    let task = "data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req";
    let default = ask(&[task]);
    let supplied = ask(&[task, "--plan", coating]);
    assert_eq!(default.exit, 2, "{}", default.line);
    assert_eq!(default.text("payload.plan_source"), Some(coating));
    assert_eq!(default.payload(), supplied.payload());
    assert_eq!(
        default.envelope.get("refusal"),
        supplied.envelope.get("refusal")
    );

    let req = save("custom.req", &retention_requirement("over-time", ""));
    let plan = save(
        "custom.toml",
        r#"schema_version = "fchem.journey-protocols.v2"
cost_basis = "illustrative"
cost_unit = "relative cost units"
[[protocol]]
id = "PROT-DSC-03"
[[step]]
label = "paired melting scans"
protocols = ["PROT-DSC-03"]
cost_expected = "1"
cost_lo = "1/2"
cost_hi = "2"
[[contingency]]
after = "paired melting scans"
if_observed = "lower melting heat"
then = "check the mass record"
"#,
    );
    let custom = ask(&[&req, "--plan", &plan]);
    assert_eq!(custom.exit, 2, "{}", custom.line);
    assert_eq!(custom.code(), "FCHEM-DUR-SERVICE-LIFE");
    assert_eq!(custom.text("payload.plan_source"), Some(plan.as_str()));
    assert_eq!(
        custom.text("payload.steps.0.measure"),
        Some("paired melting scans")
    );
    let invalid = ask(&[&req, "--plan", &req]);
    assert_eq!(invalid.exit, 1, "{}", invalid.line);
    assert_eq!(invalid.code(), "FCHEM-IO-SCHEMA-INVALID");
    assert_valid(&[default.line, supplied.line, custom.line, invalid.line]);
}

#[test]
fn a_checkpoint_without_a_plan_has_the_same_temperature_guard_as_probe_tack() {
    let checkpoint = retention_requirement(
        "(after-exposure E)",
        "  (use-temperature-k 313.15)\n  (tested-temperatures-k 60 85)\n",
    );
    let file = save("dsc-kelvin.req", &checkpoint);
    let unconfirmed = ask(&[&file]);
    assert_eq!((unconfirmed.exit, unconfirmed.code()), (1, UNREADABLE));
    let confirmed = ask(&[&file, "--kelvin"]);
    assert_eq!(confirmed.exit, 0, "{}", confirmed.line);
    let lifetime = save(
        "dsc-life.req",
        &checkpoint.replace("(after-exposure E)", "over-time"),
    );
    let refused = ask(&[&lifetime]);
    assert_eq!((refused.exit, refused.code()), (2, SERVICE_LIFE));
    assert_eq!(refused.text("refusal.protocol_ids.0"), Some("PROT-DSC-03"));
    assert_valid(&[unconfirmed.line, confirmed.line, refused.line]);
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
    assert!(fix.contains("85 °C is 358.15 K."), "{fix}");
    // A service life is refused for its own reason.
    let clauses = "  (use-temperature-k 313.15)\n  (tested-temperatures-k 60 85)\n";
    let years = QUESTION.replace(TEMPERATURES, clauses);
    let years = ask_text(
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
    let compared = ask_text("compared", QUESTION);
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
    assert!(!what.contains("6263/20"), "{what}");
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

#[test]
fn help_lists_every_horizon_clause_which_parses_and_unknown_horizon_lists_them_too() {
    let mut lines = Vec::new();
    let help = ask(&["--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    let horizons: Vec<String> = help
        .payload()
        .at("command_help.horizons")
        .and_then(Value::as_array)
        .expect("command_help.horizons array")
        .iter()
        .map(|v| v.as_str().expect("horizon string").to_owned())
        .collect();
    assert!(!horizons.is_empty());
    let layout = help
        .payload()
        .at("command_help.layout")
        .and_then(Value::as_str)
        .expect("command_help.layout");
    assert!(layout.contains("(after-exposure ROUTE_ID)"), "{layout}");
    lines.push(help.line);

    // Every clause listed in --help must parse (never "unknown horizon").
    for (index, clause) in horizons.iter().enumerate() {
        let concrete = clause.replace("N", "2").replace("ROUTE_ID", "E");
        let file = save(&format!("horizon-{index}.req"), &requirement(&concrete, ""));
        let ran = ask(&[&file]);
        if clause.contains("after-exposure") {
            assert_eq!(ran.exit, 0, "{clause}: {}", ran.line);
            assert_eq!(ran.text("payload.screen"), Some("clear"), "{}", ran.line);
        } else {
            assert_eq!(ran.exit, 2, "{clause}: {}", ran.line);
            assert_eq!(
                ran.code(),
                "FCHEM-DUR-SERVICE-LIFE",
                "{clause}: {}",
                ran.line
            );
            let what = ran.text("refusal.what").unwrap();
            assert!(!what.contains("unknown horizon"), "{clause}: {what}");
            let fix = ran.text("refusal.fix").unwrap();
            assert!(fix.contains("(horizon (after-exposure E))"), "{fix}");
        }
        lines.push(ran.line);
    }

    // An unknown horizon refuses and lists every same clause from --help in its advice.
    let bad = save("unknown-horizon.req", &requirement("declared-exposure", ""));
    let unknown = ask(&[&bad]);
    assert_eq!(unknown.exit, 1, "{}", unknown.line);
    assert_eq!(
        unknown.code(),
        "FCHEM-IO-SCHEMA-INVALID",
        "{}",
        unknown.line
    );
    let what = unknown.text("refusal.what").unwrap();
    assert!(what.contains("unknown horizon"), "{what}");
    let fix = unknown.text("refusal.fix").unwrap();
    for clause in &horizons {
        assert!(
            fix.contains(clause),
            "unknown-horizon advice missing {clause:?}: {fix}"
        );
    }
    lines.push(unknown.line);

    assert_valid(&lines);
}

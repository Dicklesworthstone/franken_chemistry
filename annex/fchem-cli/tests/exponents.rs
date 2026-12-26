//! Numbers with an exponent on the command line: `1e-15` is the usual way to write a diffusion coefficient.
#![forbid(unsafe_code)]

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::VERBS;
use run::{Ran, assert_valid, fchem};

const FOAM: &str = "annex/fchem-cli/examples/inputs/slabstock/recipe.toml";

fn log(ran: &Ran, case: &str) {
    common::Line {
        bead: "fc-bd-001-4ktr8",
        stage: "exponents",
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

fn example(path: &[&str]) -> Vec<&'static str> {
    let verb = VERBS.iter().find(|verb| verb.path == path).unwrap();
    [verb.path, verb.example].concat()
}

/// `args` with every word `old` replaced.
fn instead<'a>(args: &[&'a str], old: &str, new: &'a str) -> Vec<&'a str> {
    assert!(args.contains(&old), "{old} is not in the example");
    args.iter()
        .map(|word| if *word == old { new } else { *word })
        .collect()
}

/// The record without its lists of arguments, which hold every number as the calculation got it.
fn results(value: &Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(name, _)| name != "arguments")
                .map(|(name, value)| (name.clone(), results(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(results).collect()),
        other => other.clone(),
    }
}

#[test]
fn a_number_with_an_exponent_is_the_same_number() {
    let film: &[(&str, &str)] = &[
        ("1/100000000000000000", "1e-17"),
        ("1/1000000000000000", "1E-15"),
        ("1/5000000000000000", "2.0e-16"),
        ("0.00005", "5e-5"),
        ("2592000", "2.592e+6"),
    ];
    let capsules: &[(&str, &str)] = &[("0.000005", "5e-6"), ("30000", "3e4")];
    let mut lines = Vec::new();
    for (path, numbers) in [
        (&["migrate", "recipe-history"][..], film),
        (&["meso", "recharge"], capsules),
    ] {
        let plain = example(path);
        let before = fchem(&plain);
        assert_eq!(before.exit, 0, "{}", before.line);
        let mut args = plain.clone();
        for (long, short) in numbers {
            args = instead(&args, long, short);
        }
        let ran = fchem(&args);
        log(&ran, &path.join(" "));
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(
            results(ran.payload()).to_json(),
            results(before.payload()).to_json()
        );
        // The record says what was typed.
        let argv = ran.envelope.at("replay_handle.argv").unwrap().to_json();
        for (_, short) in numbers {
            assert!(argv.contains(&json::string(short)), "{short}: {argv}");
        }
        lines.extend([before.line, ran.line]);
    }
    assert_valid(&lines);
}

#[test]
fn every_way_to_write_an_exponent_gives_the_same_batch() {
    let batch = |grams| fchem(&["formulate", "recipe", FOAM, "--batch-g", grams]);
    let whole = batch("1500");
    let half = batch("0.5");
    assert_eq!((whole.exit, half.exit), (0, 0), "{}", whole.line);
    let mut lines = Vec::new();
    for (size, same) in [
        ("1.5e3", &whole),
        ("15E2", &whole),
        ("+0.15e+4", &whole),
        ("1500e0", &whole),
        ("150000e-2", &whole),
        ("1500.0e0", &whole),
        ("5e-1", &half),
        ("0.005e2", &half),
        ("50e-02", &half),
    ] {
        let ran = batch(size);
        log(&ran, size);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(ran.payload().to_json(), same.payload().to_json(), "{size}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_source_that_looks_like_a_number_stays_as_it_was_typed() {
    let source = "made up: share of the groups that have reacted";
    let args = instead(&example(&["migrate", "recipe-history"]), source, "5E12");
    let ran = fchem(&instead(&args, "1/1000000000000000", "1e-15"));
    log(&ran, "a source called 5E12");
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let payload = ran.payload().to_json();
    assert!(payload.contains("\"5E12\""), "{payload}");
    assert!(!payload.contains("5000000000000\""), "{payload}");
    assert_valid(&[ran.line]);
}

#[test]
fn a_word_that_is_no_number_is_named() {
    let plain = example(&["migrate", "recipe-history"]);
    // Before and after it stand numbers with an exponent that can be read. They are not to blame.
    let args = instead(&plain, "1/1000000000000000", "1e-15");
    let args = instead(&args, "2592000", "2.592e6");
    let mut lines = Vec::new();
    for wrong in [
        "1e", "e5", "1e1.5", "5e-5m", "5e-5 m", "--5e-5", "1e-300", ".5e-4", "5.e-5", "1/2e4",
        "5e5e5",
    ] {
        let ran = fchem(&instead(&args, "0.00005", wrong));
        log(&ran, wrong);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(&format!("{wrong:?}")), "{what}");
        assert!(!what.contains("1e-15") && !what.contains("0.000"), "{what}");
        lines.push(ran.line);
    }
    // More digits than an exact number has.
    let ran = fchem(&instead(&args, "0.00005", "5e-50"));
    log(&ran, "5e-50");
    assert_eq!(
        (ran.exit, ran.code()),
        (2, "FCHEM-NUM-OVERFLOW"),
        "{}",
        ran.line
    );
    let what = ran.text("refusal.what").unwrap();
    assert!(what.starts_with("\"5e-50\" needs more digits"), "{what}");
    lines.push(ran.line);
    assert_valid(&lines);
}

/// `fchem` reads the numbers written out. The user finds the own words in the refusal.
#[test]
fn a_refusal_shows_the_numbers_as_they_were_typed() {
    let mut args = example(&["migrate", "recipe-history"]);
    // The first of the two ends of a range, above the second.
    let lower = args.iter().position(|w| *w == "1/100000000000000000");
    args[lower.unwrap()] = "1e-14";
    let ran = fchem(&args);
    log(&ran, "a swapped range");
    assert_eq!(ran.exit, 1, "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("1e-14 1/1000000000000000"), "{what}");
    let fix = ran.text("refusal.fix").unwrap();
    assert!(fix.contains("1/1000000000000000 1e-14."), "{fix}");
    let texts = [what, fix].concat();
    assert!(!texts.contains("0.00000000000001"), "{texts}");
    assert_valid(&[ran.line]);
    // These texts have a 1e-15, an SO4-2 and a byte 2 of their own. They are not the number that was typed.
    for (typed, plain, rest) in [
        ("1.5e1", "15", ["H2", "x", "O2"]),
        ("2e0", "2", ["H2e", "-1", "O2"]),
    ] {
        let ask = |number| fchem(&[&["formula", "reaction", number][..], &rest[..]].concat());
        let (ran, plain) = (ask(typed), ask(plain));
        log(&ran, "a reaction that is refused");
        for key in ["refusal.code", "refusal.what", "refusal.fix"] {
            assert!(plain.text(key).is_some(), "{}", plain.line);
            assert_eq!(ran.text(key), plain.text(key));
        }
        assert_valid(&[ran.line, plain.line]);
    }
}

/// The balance of a reaction is checked again from the words on the command line.
#[test]
fn a_reaction_with_an_exponent_keeps_its_residuals() {
    let ask = |two| fchem(&["formula", "reaction", two, "H2", "-1", "O2", "2", "H2O"]);
    let (plain, ran) = (ask("-2"), ask("-2e0"));
    log(&ran, "formula reaction");
    assert_eq!((plain.exit, ran.exit), (0, 0), "{}", ran.line);
    let residuals = |ran: &Ran| ran.envelope.at("conservation_residuals").unwrap().to_json();
    assert_ne!(residuals(&plain), "null");
    assert_eq!(residuals(&ran), residuals(&plain));
    assert_valid(&[plain.line, ran.line]);
}

/// The film before the history can take seconds to calculate, and here it needs more than its one try.
#[test]
fn a_wrong_word_after_the_history_is_refused_before_the_film_is_calculated() {
    let plain = example(&["migrate", "recipe-history"]);
    let tries = plain.iter().position(|w| *w == "--time-control").unwrap() + 7;
    let mut args = plain.clone();
    args[tries] = "1";
    let ran = fchem(&args);
    log(&ran, "one try");
    assert_eq!(ran.exit, 2, "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("exhausted 1 attempts"), "{what}");
    let history = plain.iter().position(|w| *w == "--history").unwrap();
    let advance = history
        + args[history..]
            .iter()
            .position(|w| *w == "--advance")
            .unwrap();
    args[advance + 1] = "a day";
    let wrong = fchem(&args);
    log(&wrong, "one try and a wrong word");
    assert_eq!(wrong.exit, 1, "{}", wrong.line);
    let what = wrong.text("refusal.what").unwrap();
    assert!(what.contains("\"a day\" after --advance"), "{what}");
    assert_valid(&[ran.line, wrong.line]);
}

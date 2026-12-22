//! FW-77.02: `fchem decide touch` through the binary, against `docs/delivery/FW-73/decision.py`.
//!
//! `docs/delivery/FW-77/decide_parity.py` wrote the answers from the unmodified Python program.

mod common;
mod run;

use std::collections::BTreeMap;

use fchem_cli::json::{self, Value};
use fchem_elements::Rational;
use run::{Ran, assert_valid, fchem};

const PARITY: &str = include_str!("data/decide_touch_parity.tsv");
const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const CONTACT: &str = "contact 26.19 113.4 --errors 0.20 2";
const RECHARGE: &str = "recharge 27.10 100 --supercooling 4 --supercooling-error 0.10";

fn ask(question: &str) -> Ran {
    let words: Vec<&str> = ["decide", "touch"]
        .into_iter()
        .chain(question.split_whitespace())
        .collect();
    fchem(&words)
}

/// One row of the table. The Python program refused the question when `answer` is empty.
struct Row {
    question: &'static str,
    answer: Option<[&'static str; 6]>,
}

fn rows() -> Vec<Row> {
    PARITY
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let &[question, nominal, whole, low, high, limits, single] = fields.as_slice() else {
                panic!("{line:?}");
            };
            Row {
                question,
                answer: (nominal != "refused")
                    .then_some([nominal, whole, low, high, limits, single]),
            }
        })
        .collect()
}

fn number(value: Option<&Value>) -> Result<Rational, String> {
    match value {
        Some(Value::Number(text) | Value::Text(text)) => {
            text.parse().map_err(|_| format!("not a number: {text}"))
        }
        other => Err(format!("not a number: {other:?}")),
    }
}

/// The Python program's label for a range of the difference.
fn label(question: &str, low: Rational, high: Rational) -> &'static str {
    let one = |v: Rational| match (question.starts_with("contact"), v.cmp(&Rational::ZERO)) {
        (true, std::cmp::Ordering::Greater) => "rival",
        (true, std::cmp::Ordering::Equal) => "tie",
        (true, std::cmp::Ordering::Less) => "reference",
        (false, std::cmp::Ordering::Less) => "below",
        (false, _) => "meets",
    };
    if one(low) == one(high) {
        one(low)
    } else {
        "unresolved"
    }
}

/// `axis:side=distance@stop`, as the table writes it.
fn distances(payload: &Value) -> Result<BTreeMap<String, (Rational, String)>, String> {
    let Some(Value::Object(axes)) = payload.get("distance_to_change") else {
        return Err("distance_to_change is missing".to_owned());
    };
    let mut found = BTreeMap::new();
    for (axis, sides) in axes {
        for side in ["down", "up"] {
            let end = sides.get(side).ok_or("a side is missing")?;
            let at = end.get("at").and_then(Value::as_str).ok_or("no `at`")?;
            let distance = number(end.get("distance"))?;
            found.insert(format!("{axis}:{side}"), (distance, at.to_owned()));
        }
    }
    Ok(found)
}

/// The first way in which an answer differs from the Python program's.
fn difference(row: &Row, ran: &Ran) -> Result<(), String> {
    let Some([nominal, whole, low, high, limits, single]) = row.answer else {
        return if ran.exit == 2 && ran.code() == OUTSIDE {
            Ok(())
        } else {
            Err(format!("expected a refusal, got exit {}", ran.exit))
        };
    };
    if ran.exit != 0 {
        return Err(format!("exit {} with {}", ran.exit, ran.code()));
    }
    let payload = ran.payload();
    let same = |what: &str, got: &dyn std::fmt::Debug, expected: &dyn std::fmt::Debug| {
        let (got, expected) = (format!("{got:?}"), format!("{expected:?}"));
        if got == expected {
            Ok(())
        } else {
            Err(format!("{what}: {got}, Python {expected}"))
        }
    };
    same(
        "at_center",
        &payload.get("at_center").and_then(Value::as_str),
        &Some(nominal),
    )?;
    let ends = ["exact_lo", "exact_hi"].map(|key| number(payload.at(&format!("difference.{key}"))));
    let [lo, hi] = ends;
    let (lo, hi) = (lo?, hi?);
    same(
        "range",
        &(lo, hi),
        &(
            low.parse::<Rational>().unwrap(),
            high.parse::<Rational>().unwrap(),
        ),
    )?;
    same("label", &label(row.question, lo, hi), &whole)?;
    // Plan §22.3 is stricter than the Python label: a range that touches zero is open.
    let verdict = if lo > Rational::ZERO {
        "Satisfied"
    } else if hi < Rational::ZERO {
        "Violated"
    } else {
        "Indeterminate"
    };
    same(
        "verdict",
        &payload.get("verdict").and_then(Value::as_str),
        &Some(verdict),
    )?;
    let expected: BTreeMap<String, (Rational, String)> = limits
        .split(' ')
        .map(|entry| {
            let (axis, rest) = entry.split_once('=').unwrap();
            let (distance, at) = rest.split_once('@').unwrap();
            (axis.to_owned(), (distance.parse().unwrap(), at.to_owned()))
        })
        .collect();
    same("distance_to_change", &distances(payload)?, &expected)?;
    let flipping = payload.get("flipping").and_then(Value::as_array);
    let flipping = flipping.ok_or("flipping is missing")?;
    if whole != "unresolved" {
        return Ok(());
    }
    let mut got: Vec<(String, Option<Rational>, Rational)> = Vec::new();
    for entry in flipping {
        let name = entry
            .get("input")
            .and_then(Value::as_str)
            .ok_or("no name")?;
        let settles = match entry.get("settles_at") {
            Some(Value::Null) => None,
            value => Some(number(value)?),
        };
        got.push((name.to_owned(), settles, number(entry.get("open_at"))?));
    }
    got.sort();
    let mut expected: Vec<(String, Option<Rational>, Rational)> = single
        .split(' ')
        .map(|entry| {
            let (axis, rest) = entry.split_once(':').unwrap();
            let parts: Vec<&str> = rest.split(',').collect();
            (
                axis.to_owned(),
                parts[1].parse().ok(),
                parts[2].parse().unwrap(),
            )
        })
        .collect();
    expected.sort();
    same("flipping", &got, &expected)
}

#[test]
fn every_question_agrees_with_the_python_program() {
    let rows = rows();
    let (mut refused, mut open, mut failures) = (0, 0, Vec::new());
    let mut lines = Vec::new();
    for row in &rows {
        let ran = ask(row.question);
        let found = difference(row, &ran);
        refused += usize::from(row.answer.is_none());
        open += usize::from(ran.text("payload.verdict") == Some("Indeterminate"));
        let digest = json::string(ran.text("inputs_blake3").unwrap());
        common::Line {
            bead: "FW-77.02",
            stage: "parity",
            detail: format!(
                "\"question\":{},\"verdict\":{},\"difference\":{}",
                json::string(row.question),
                json::optional(ran.text("payload.verdict")),
                json::optional(found.as_ref().err().map(String::as_str))
            ),
            inputs: format!("{{\"arguments\":{digest}}}"),
            outcome: if found.is_ok() { "PASS" } else { "FAIL" },
            refusal: ran.text("refusal.code"),
            git_rev: ran.text("git_rev"),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        if let Err(what) = found {
            failures.push(format!("{}: {what}", row.question));
        }
        lines.push(ran.line);
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_eq!((rows.len(), refused), (215, 10));
    assert!(open >= 16, "{open} open questions");
    assert_valid(&lines);
}

/// Planted defects: a program that drops an input must not pass the comparison above.
#[test]
fn a_dropped_input_fails_the_comparison() {
    let without = |question: &str, flag: &str, values: usize| {
        let mut words: Vec<&str> = question.split(' ').collect();
        let at = words.iter().position(|word| *word == flag)?;
        words.drain(at..=at + values);
        Some(words.join(" "))
    };
    for (flag, values) in [
        ("--errors", 2),
        ("--supercooling", 1),
        ("--reference-errors", 2),
    ] {
        let (mut asked, mut caught) = (0, 0);
        for row in rows().iter().filter(|row| row.answer.is_some()) {
            // Without its supercooling, a question about its error would be refused for another reason.
            if flag == "--supercooling" && row.question.contains("--supercooling-error") {
                continue;
            }
            let Some(changed) = without(row.question, flag, values) else {
                continue;
            };
            asked += 1;
            caught += usize::from(difference(row, &ask(&changed)).is_err());
            if asked == 12 {
                break;
            }
        }
        assert_eq!(asked, 12, "{flag}");
        assert!(caught >= 10, "{flag}: caught {caught} of {asked}");
    }
    // The documented question becomes settled when its errors are ignored.
    let honest = rows()
        .into_iter()
        .find(|row| row.question == CONTACT)
        .unwrap();
    let ignored = ask("contact 26.19 113.4");
    assert_eq!(ignored.text("payload.verdict"), Some("Satisfied"));
    assert!(difference(&honest, &ignored).is_err());
}

#[test]
fn the_readme_questions_say_what_would_settle_them() {
    let contact = ask(CONTACT);
    assert_eq!(contact.exit, 0, "{}", contact.line);
    assert_eq!(contact.text("claim_class"), Some("Estimated"));
    assert_eq!(contact.envelope.get("admitted"), Some(&Value::Bool(false)));
    for expected in [
        "\"verdict\":\"Indeterminate\",\"at_center\":\"rival\"",
        "\"lo\":-0.082907,\"hi\":0.916284",
        "{\"input\":\"melting_K\",\"error\":0.200000,\"matters\":true,\"settles_at\":0.140000,\"open_at\":0.150000}",
        "{\"input\":\"fusion_J_g\",\"error\":2.000000,\"matters\":true,\"settles_at\":1.200000,\"open_at\":1.300000}",
        "\"up\":{\"distance\":0.289,\"at\":\"boundary\"}",
        "no Rust kernel did",
        "The error of that model is unknown",
    ] {
        assert!(
            contact.line.contains(expected),
            "{expected}: {}",
            contact.line
        );
    }
    let recharge = ask(RECHARGE);
    for expected in [
        "\"verdict\":\"Indeterminate\",\"at_center\":\"meets\"",
        "\"lo\":-0.027000,\"hi\":0.048200",
        "OPEN-OWN-11",
    ] {
        assert!(
            recharge.line.contains(expected),
            "{expected}: {}",
            recharge.line
        );
    }
    assert_valid(&[contact.line, recharge.line]);
}

#[test]
fn bad_questions_are_refused_by_kind() {
    let mut lines = Vec::new();
    for (question, exit, code) in [
        ("contact 40 100", 2, OUTSIDE),
        ("contact 26 100 --seconds 90", 2, OUTSIDE),
        ("recharge 27 100 --threshold 0.85", 2, OUTSIDE),
        ("recharge 33 100 --supercooling 8", 2, OUTSIDE),
        ("contact 26 100 --errors -0.1 0", 2, OUTSIDE),
        ("contact 26", 1, USAGE),
        ("contact 26 100 5", 1, USAGE),
        ("contact 26C 100", 1, USAGE),
        ("contact 26 100 --errors 0.1", 1, USAGE),
        ("contact 26 100 --errors 0.1 1 --errors 0.1 1", 1, USAGE),
        ("contact 26 100 --supercooling 1", 1, USAGE),
        ("recharge 27 100 --seconds 60", 1, USAGE),
    ] {
        let ran = ask(question);
        assert_eq!(
            (ran.exit, ran.code()),
            (exit, code),
            "{question}: {}",
            ran.line
        );
        assert_eq!(ran.text("claim_class"), Some("Refused"), "{}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

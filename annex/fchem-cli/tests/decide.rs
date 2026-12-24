//! FW-77.02: `fchem decide touch` through the binary, against `docs/delivery/FW-73/decision.py`.
//!
//! Compare the exact margins before display rounding. Both implementations use the refined slab table.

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
const RECHARGE: &str = "recharge 27.10 100 --errors 0 0 --supercooling 4 --supercooling-error 0.10";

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
    answer: Option<[&'static str; 7]>,
}

fn rows() -> Vec<Row> {
    PARITY
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            let (question, answer) = fields.split_first().unwrap();
            let answer: [&str; 7] = answer.try_into().unwrap_or_else(|_| panic!("{line:?}"));
            Row {
                question,
                answer: (answer[0] != "refused").then_some(answer),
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
    match (
        question.starts_with("contact"),
        low > Rational::ZERO,
        high < Rational::ZERO,
    ) {
        (true, true, _) => "rival",
        (true, _, true) => "reference",
        (false, true, _) => "meets",
        (false, _, true) => "below",
        _ => "unresolved",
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

/// Whether a printed number is `exact` in steps of a millionth, rounded down or up.
fn rounded(payload: &Value, key: &str, exact: Rational, up: bool) -> Result<(), String> {
    let printed = number(payload.at(&format!("difference.{key}")))?;
    let step = Rational::new(1, 1_000_000).unwrap();
    let whole = printed.checked_div(step).unwrap().denominator() == 1;
    let (small, large) = if up {
        (exact, printed)
    } else {
        (printed, exact)
    };
    let gap = large.checked_sub(small).unwrap();
    if whole && !gap.is_negative() && gap < step {
        Ok(())
    } else {
        Err(format!("{key} is {printed}, exactly {exact}"))
    }
}

/// The first way in which an answer differs from the Python program's.
fn difference(row: &Row, ran: &Ran) -> Result<(), String> {
    let Some([nominal, whole, center, low, high, limits, single]) = row.answer else {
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
    let exact = |key: &str| number(payload.at(&format!("difference.{key}")));
    let (middle, lo, hi) = (
        exact("exact_center")?,
        exact("exact_lo")?,
        exact("exact_hi")?,
    );
    let expected = [center, low, high].map(|text| text.parse::<Rational>().unwrap());
    same("center and range", &[middle, lo, hi], &expected)?;
    rounded(payload, "center", middle, false)?;
    rounded(payload, "lo", lo, false)?;
    rounded(payload, "hi", hi, true)?;
    same("label", &label(row.question, lo, hi), &whole)?;
    // Check the typed verdict separately. Any range touching zero stays open (§22.3).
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
    let mut got: Vec<(String, Option<Rational>, Rational, bool)> = Vec::new();
    for entry in flipping {
        let name = entry
            .get("input")
            .and_then(Value::as_str)
            .ok_or("no name")?;
        let settles = match entry.get("settles_at") {
            Some(Value::Null) => None,
            value => Some(number(value)?),
        };
        let matters = entry.get("matters") == Some(&Value::Bool(true));
        let open_at = number(entry.get("open_at"))?;
        got.push((name.to_owned(), settles, open_at, matters));
    }
    got.sort();
    // Without any stated error the allowance alone can leave a question open. Then there is nothing to list.
    let mut expected: Vec<(String, Option<Rational>, Rational, bool)> = single
        .split_whitespace()
        .map(|entry| {
            let (axis, rest) = entry.split_once(':').unwrap();
            let parts: Vec<&str> = rest.split(',').collect();
            (
                axis.to_owned(),
                parts[1].parse().ok(),
                parts[2].parse().unwrap(),
                parts[3] == "matters",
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
    assert_eq!((rows.len(), refused), (227, 9));
    assert!(open >= 36, "{open} open questions");
    assert_valid(&lines);
}

/// Planted defects: a program that takes an input as zero must not pass the comparison above.
#[test]
fn an_input_taken_as_zero_fails_the_comparison() {
    let without = |question: &str, flag: &str, values: usize| {
        let mut words: Vec<&str> = question.split(' ').collect();
        let at = words.iter().position(|word| *word == flag)?;
        words[at + 1..=at + values].fill("0");
        Some(words.join(" ")).filter(|changed| changed != question)
    };
    for (flag, values) in [
        ("--errors", 2),
        ("--supercooling", 1),
        ("--reference-errors", 2),
    ] {
        let (mut asked, mut caught) = (0, 0);
        for row in rows().iter().filter(|row| row.answer.is_some()) {
            // Without its supercooling, a question about its error would be refused for another reason.
            if flag == "--supercooling"
                && !row.question.contains("--supercooling-error 0 ")
                && !row.question.ends_with("--supercooling-error 0")
            {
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
    let ignored = ask("contact 26.19 113.4 --errors 0 0");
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
        "\"allowance\":0.096000,\"lo\":-0.136805,\"hi\":1.060156",
        "{\"input\":\"melting_K\",\"error\":0.200000,\"matters\":true,\"settles_at\":0.100000,\"open_at\":0.110000}",
        "{\"input\":\"fusion_J_g\",\"error\":2.000000,\"matters\":true,\"settles_at\":0.700000,\"open_at\":0.800000}",
        "\"up\":{\"distance\":0.323,\"at\":\"boundary\"}",
        "no Rust kernel did",
        "is not a bound",
        "The error of the model itself is unknown",
        "\"computed_by\":\"docs/delivery/FW-77/touch_grid.py\",\"model\":\"docs/delivery/BD-554/slab.py\"",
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
        "\"allowance\":0.003000,\"lo\":-0.030030,\"hi\":0.051580",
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

/// fc-bd-001-9oke9: a missing error and a missing supercooling counted as zero, and the verdict looked firm.
#[test]
fn a_value_that_is_not_given_is_asked_for() {
    let (unstated, cold) = (
        "FCHEM-CLM-UNSTATED-UNCERTAINTY",
        "FCHEM-PROT-SUPERCOOL-UNMODELLED",
    );
    let mut lines = Vec::new();
    for (question, code, missing) in [
        ("contact 26.19 103.4", unstated, &["--errors"][..]),
        (
            "contact 26.19 103.4 --reference-errors 0.1 1",
            unstated,
            &["--errors"],
        ),
        (
            "recharge 27.10 103.4",
            cold,
            &["--errors", "--supercooling", "--supercooling-error"],
        ),
        (
            "recharge 27.10 103.4 --errors 0.1 1",
            cold,
            &["--supercooling", "--supercooling-error"],
        ),
        (
            "recharge 27.10 103.4 --errors 0.1 1 --supercooling 4",
            unstated,
            &["--supercooling-error"],
        ),
        (
            "recharge 27.10 103.4 --supercooling 4 --supercooling-error 0.1",
            unstated,
            &["--errors"],
        ),
    ] {
        let ran = ask(question);
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        let named: Vec<String> = missing.iter().map(|flag| format!("`{flag}`")).collect();
        let fix = ran.text("refusal.fix").unwrap();
        let start = format!("Add {}. ", named.join(", "));
        assert!(fix.starts_with(&start), "{question}: {fix}");
        assert!(ran.line.contains("PROT-DSC-02"), "{}", ran.line);
        assert_eq!(
            ran.line.contains("PROT-DSC-60"),
            question.starts_with("recharge"),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }
    // A caller who wants to know what holds for exact values says so.
    for (question, verdict) in [
        ("contact 26.19 103.4 --errors 0 0", "Violated"),
        ("contact 26.19 103.4 --errors 0.5 5", "Indeterminate"),
        (
            "recharge 27.10 103.4 --errors 0 0 --supercooling 0 --supercooling-error 0",
            "Satisfied",
        ),
    ] {
        let ran = ask(question);
        assert_eq!(ran.text("payload.verdict"), Some(verdict), "{}", ran.line);
        lines.push(ran.line);
    }
    // The answer says that the reference foam counts as exact, unless it was given errors.
    let declared = "its values count as exact";
    assert!(ask(CONTACT).line.contains(declared));
    let measured = ask(&format!("{CONTACT} --reference-errors 0.1 1"));
    assert_eq!(measured.exit, 0, "{}", measured.line);
    assert!(!measured.line.contains(declared), "{}", measured.line);
    assert_valid(&lines);
}

#[test]
fn bad_questions_are_refused_by_kind() {
    let mut lines = Vec::new();
    for (question, exit, code) in [
        ("contact 40 100 --errors 0 0", 2, OUTSIDE),
        ("contact 26 100 --errors 0 0 --seconds 90", 2, OUTSIDE),
        (
            "recharge 27 100 --errors 0 0 --supercooling 4 --supercooling-error 0 --threshold 0.85",
            2,
            OUTSIDE,
        ),
        (
            "recharge 33 100 --errors 0 0 --supercooling 8 --supercooling-error 0",
            2,
            OUTSIDE,
        ),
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

//! BD-038.06: the committed BigSMILES grammar suite (`tests/oracles/bigsmiles_suite/`, source in its SOURCE.md) runs
//! in both directions: every `valid` string parses; every `outside` string refuses `FCHEM-IO-BIGSMILES-DESC`; every
//! `invalid` string refuses `FCHEM-IO-BIGSMILES-DESC` or a typed SMILES refusal. One §56.0 line per string.
//!
//! Green does NOT prove full BigSMILES parity (G-ID-07, M3): the suite covers the M0 subset and its refusals only.

mod support;

use fchem_polymer::{Code, parse_bigsmiles};
use std::path::Path;
use std::time::Instant;
use support::Log;

struct Row {
    verdict: String,
    text: String,
    origin: String,
}

fn rows() -> (String, Vec<Row>) {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/oracles/bigsmiles_suite/suite.tsv");
    let raw = std::fs::read_to_string(&path).unwrap();
    let rows = raw
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            assert_eq!(
                cells.len(),
                4,
                "suite row {line:?} has {} cells",
                cells.len()
            );
            Row {
                verdict: cells[0].to_owned(),
                text: cells[1].to_owned(),
                origin: cells[2].to_owned(),
            }
        })
        .collect();
    (raw, rows)
}

/// The verdict a row's string earns: `None` when it meets its expectation, else what was observed.
fn check(row: &Row) -> Result<Option<&'static str>, String> {
    let result = parse_bigsmiles(&row.text);
    let code = result.as_ref().err().map(|r| r.code.as_str());
    let ok = match (row.verdict.as_str(), &result) {
        ("valid", Ok(_)) => true,
        ("outside", Err(r)) => r.code == Code::BigsmilesDesc,
        ("invalid", Err(r)) => {
            r.code == Code::BigsmilesDesc || r.code.as_str().starts_with("FCHEM-IO-SMILES-")
        }
        _ => false,
    };
    if ok {
        Ok(code)
    } else {
        Err(format!(
            "{} string {:?}: observed {}",
            row.verdict,
            row.text,
            match &result {
                Ok(_) => "a parse".to_owned(),
                Err(r) => format!("{} ({})", r.code.as_str(), r.reason),
            }
        ))
    }
}

#[test]
fn grammar_suite_passes_in_both_directions() {
    let (raw, rows) = rows();
    let mut log = Log::new("bd038_06_bigsmiles_suite.jsonl", "BD-038.06");
    let mut failures = Vec::new();
    for row in &rows {
        let started = Instant::now();
        let verdict = check(row);
        let direction = if row.verdict == "valid" {
            "valid"
        } else {
            "invalid"
        };
        log.case(
            &format!("polymer/bigsmiles-suite/{direction}"),
            &row.text,
            verdict.is_ok(),
            verdict.as_ref().ok().copied().flatten(),
            &format!(
                "expected {}; {}",
                row.verdict,
                verdict.as_ref().err().map_or("met", String::as_str)
            ),
            started,
        );
        if let Err(failure) = verdict {
            failures.push(failure);
        }
    }
    let digest = log.emit();
    println!(
        "suite {} strings, suite.tsv blake3 {}, log blake3 {digest}",
        rows.len(),
        support::digest(raw.as_bytes())
    );
    assert!(
        failures.is_empty(),
        "suite failures:\n{}",
        failures.join("\n")
    );
}

#[test]
fn suite_is_well_formed_and_covers_both_directions() {
    let (_, rows) = rows();
    let count = |verdict: &str| rows.iter().filter(|r| r.verdict == verdict).count();
    assert!(count("valid") >= 10 && count("invalid") >= 10 && count("outside") >= 3);
    assert_eq!(
        count("valid") + count("invalid") + count("outside"),
        rows.len(),
        "unknown verdict"
    );
    assert!(
        rows.iter()
            .all(|r| r.origin == "spec" || r.origin == "local")
    );
    assert!(
        rows.iter().filter(|r| r.origin == "spec").count() >= 13,
        "the published examples are in the suite"
    );
    let mut texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    texts.sort_unstable();
    texts.dedup();
    assert_eq!(texts.len(), rows.len(), "duplicate suite string");
    // Planted: a refused string marked valid, and a valid string marked invalid, both fail the check.
    let flip = |verdict: &str, text: &str| Row {
        verdict: verdict.to_owned(),
        text: text.to_owned(),
        origin: String::new(),
    };
    assert!(check(&flip("valid", "{[][<]CC[<][]}")).is_err());
    assert!(check(&flip("invalid", "{[][<]CCO[>][]}")).is_err());
    assert!(
        check(&flip("outside", "{[][$]C(C[$][]}")).is_err(),
        "a SMILES error is not an out-of-subset refusal"
    );
}

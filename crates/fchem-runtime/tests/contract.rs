//! BD-028.03 and BD-029.07: `CONTRACT.md` shape.
//!
//! Green proves the file has the ten headings verbatim, in order, once each; names "all journeys"; has a
//! per-operation determinism table with the five §45.5 columns and rows for `enter`, `run_bounded` and
//! `lab::run` (no crate-level class); and lists the seven first owned gates with their planted defects. This is
//! a local stand-in, not `xtask check-contracts` (BD-022, not built), and it cannot judge whether a row's values
//! are true.

mod common;

use common::{CONTRACT_HEADINGS, Case, crate_dir, read, section};

const COLUMNS: [&str; 5] = [
    "Numerical semantics",
    "Bound provenance",
    "Replay scope",
    "Stochastic estimand",
    "Portability",
];
const ROWS: [&str; 3] = ["`enter`", "`run_bounded`", "`lab::run`"];
const GATES: [(&str, &str); 7] = [
    ("G-VV-CG4-01", "PD-34"),
    ("G-VV-CG4-05", "PD-38"),
    ("G-SUB-08", "PD-250"),
    ("G-SUB-101", "mutants"),
    ("G-SUB-102", "FCHEM-SUB-CAMPAIGN-UNAPPROVED"),
    ("G-SUB-09", "inline-fallback"),
    ("G-VV-CG5-01", "PD-39"),
];

/// Every shape violation in a contract text.
fn violations(contract: &str) -> Vec<String> {
    let mut out = Vec::new();
    let headings: Vec<&str> = contract
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .collect();
    if headings != CONTRACT_HEADINGS {
        out.push(format!(
            "headings {headings:?} are not the ten, in order, once each"
        ));
    }
    if !section(contract, "Purpose and layer").is_some_and(|s| s.contains("all journeys")) {
        out.push("Purpose and layer does not name \"all journeys\"".to_string());
    }
    match section(contract, "Determinism class") {
        None => out.push("no Determinism class section".to_string()),
        Some(det) => {
            let header = det.lines().find(|l| l.starts_with("| Operation"));
            match header {
                None => out.push("no per-operation table".to_string()),
                Some(h) => {
                    for c in COLUMNS {
                        if !h.contains(c) {
                            out.push(format!("determinism table lacks column {c}"));
                        }
                    }
                }
            }
            for r in ROWS {
                if !det.lines().any(|l| l.starts_with(&format!("| {r} "))) {
                    out.push(format!("no determinism row for {r}"));
                }
            }
            if det
                .lines()
                .any(|l| !l.starts_with('|') && !l.trim().is_empty())
            {
                out.push("text outside the per-operation table (a crate-level class?)".to_string());
            }
        }
    }
    match section(contract, "Conformance tests") {
        None => out.push("no Conformance tests section".to_string()),
        Some(conf) => {
            for (gate, defect) in GATES {
                if !conf
                    .lines()
                    .any(|l| l.starts_with(&format!("| {gate} ")) && l.contains(defect))
                {
                    out.push(format!("gate {gate} with {defect} not listed"));
                }
            }
        }
    }
    out
}

#[test]
fn contract_has_the_ten_headings_rows_and_gates() {
    let path = crate_dir().join("CONTRACT.md");
    let case = Case::new("BD-029.07", "runtime/contract/honest").input_file("CONTRACT.md", &path);
    let v = violations(&read(&path));
    case.check(v.is_empty(), "no violation", format!("{v:?}"), None);
    case.pass(None);
}

#[test]
fn a_renamed_heading_or_a_crate_level_class_fails() {
    let contract = read(&crate_dir().join("CONTRACT.md"));
    let case = Case::new("BD-029.07", "runtime/contract/planted");
    let renamed = contract.replace("## Cancellation behavior", "## Cancellation");
    case.check(
        !violations(&renamed).is_empty(),
        "renamed heading fails",
        "passed",
        None,
    );
    let crate_level = contract.replace(
        "## Determinism class\n",
        "## Determinism class\n\nC1 for the whole crate.\n",
    );
    case.check(
        !violations(&crate_level).is_empty(),
        "crate-level class fails",
        "passed",
        None,
    );
    let no_lab_row = contract.replace("| `lab::run` |", "| `lab_run` |");
    case.check(
        !violations(&no_lab_row).is_empty(),
        "missing lab::run row fails",
        "passed",
        None,
    );
    let no_gate = contract.replace("| G-VV-CG4-05 ", "| G-VV-CG4-55 ");
    case.check(
        !violations(&no_gate).is_empty(),
        "missing gate fails",
        "passed",
        None,
    );
    case.pass(None);
}

//! Conformance read-back (§48.2) for BD-036.10 to BD-036.14 and the BD-035.02 headings.
//!
//! `CONTRACT.md` `## Conformance tests` must hold a row per gate (G-RUNG-01, G-VV-CG3-01,
//! G-VV-CG3-02, G-VV-CG3-11, G-VV-CGX-04) naming its planted defect, planted tests and
//! honest tests, and every named test must exist. The planted cases below prove the check
//! can fail. Green does NOT prove the named tests pass (the test run does) and is not
//! `xtask check-contracts`, which checks the headings but not these rows.

use std::path::Path;

const HEADINGS: [&str; 10] = [
    "## Purpose and layer",
    "## Public types and semantics",
    "## Invariants",
    "## Error model",
    "## Determinism class",
    "## Cancellation behavior",
    "## Unsafe boundary",
    "## Feature flags",
    "## Conformance tests",
    "## No-claim boundaries",
];

const GATES: [(&str, &str); 5] = [
    ("G-RUNG-01", "isotope-dropping"),
    ("G-VV-CG3-01", "PD-27"),
    ("G-VV-CG3-02", "PD-27"),
    ("G-VV-CG3-11", "PD-541"),
    ("G-VV-CGX-04", "PD-47"),
];

fn read_back(contract: &str, root: &Path) -> Result<(), String> {
    for heading in HEADINGS {
        if !contract.lines().any(|line| line == heading) {
            return Err(format!("missing heading {heading}"));
        }
    }
    let section = contract
        .split("## Conformance tests")
        .nth(1)
        .ok_or("no ## Conformance tests section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    for (gate, defect) in GATES {
        let row = section
            .lines()
            .find(|line| line.starts_with(&format!("| {gate} |")))
            .ok_or_else(|| format!("no conformance row for {gate}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() < 6 || !cells[2].contains(defect) {
            return Err(format!(
                "{gate}: the row must name its planted defect {defect}"
            ));
        }
        for column in [3, 4] {
            let names: Vec<&str> = cells[column].split('`').skip(1).step_by(2).collect();
            if names.is_empty() {
                return Err(format!("{gate}: column {column} names no test"));
            }
            for name in names {
                resolve(root, name).map_err(|e| format!("{gate}: {e}"))?;
            }
        }
    }
    Ok(())
}

/// `file::function` is a `#[test]` fn in `tests/file.rs`; `src/<path>.rs::function` is a
/// `#[test]` fn inside that source file; a bare `src/<path>.rs` holds a `compile_fail`
/// doctest.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
    if let Some(path) = name.strip_prefix("src/") {
        let (file, function) = match path.split_once("::") {
            Some((file, function)) => (file, Some(function)),
            None => (path, None),
        };
        let text = std::fs::read_to_string(root.join("src").join(file))
            .map_err(|_| format!("src/{file} does not exist"))?;
        return match function {
            None if text.contains("```compile_fail") => Ok(()),
            None => Err(format!("src/{file} holds no compile_fail doctest")),
            Some(function) => {
                let lines: Vec<&str> = text.lines().map(str::trim).collect();
                let found = lines
                    .windows(2)
                    .any(|w| w[0] == "#[test]" && w[1].starts_with(&format!("fn {function}(")));
                if found {
                    Ok(())
                } else {
                    Err(format!("src/{file} has no #[test] fn {function}"))
                }
            }
        };
    }
    let (file, function) = name
        .split_once("::")
        .ok_or_else(|| format!("{name} is not file::function"))?;
    let text = std::fs::read_to_string(root.join("tests").join(format!("{file}.rs")))
        .map_err(|_| format!("tests/{file}.rs does not exist"))?;
    if text.contains(&format!("#[test]\nfn {function}(")) {
        Ok(())
    } else {
        Err(format!("tests/{file}.rs has no #[test] fn {function}"))
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).unwrap()
}

#[test]
fn contract_conformance_rows_name_existing_tests() {
    read_back(&contract(), root()).unwrap();
}

#[test]
fn planted_contract_defects_fail_the_read_back() {
    let text = contract();
    let without_row: String = text
        .lines()
        .filter(|line| !line.starts_with("| G-VV-CG3-11 |"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        read_back(&without_row, root())
            .unwrap_err()
            .contains("G-VV-CG3-11")
    );
    let renamed = text.replace(
        "cg3_01_permutation::cg3_01_honest_one_thousand_permutations_give_one_id",
        "cg3_01_permutation::no_such_test",
    );
    assert_ne!(renamed, text);
    assert!(
        read_back(&renamed, root())
            .unwrap_err()
            .contains("no_such_test")
    );
    let in_crate = text.replace(
        "src/perceive.rs::cg3_11_planted_pd541_unperceived_aromaticity_fails",
        "src/perceive.rs::no_such_test",
    );
    assert_ne!(in_crate, text);
    assert!(
        read_back(&in_crate, root())
            .unwrap_err()
            .contains("no_such_test")
    );
    let no_heading = text.replace("## Cancellation behavior", "## Cancellation");
    assert!(
        read_back(&no_heading, root())
            .unwrap_err()
            .contains("Cancellation behavior")
    );
}

mod support;

fn check_determinism_rows(contract: &str) -> Result<(), String> {
    let section = contract
        .split("## Determinism class")
        .nth(1)
        .ok_or("no ## Determinism class section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    for op in ["parse_smarts", "match_smarts", "write_canonical_smiles"] {
        let row = section
            .lines()
            .find(|line| line.starts_with('|') && line.contains(op))
            .ok_or_else(|| format!("missing ## Determinism class row for `{op}`"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() < 7 || cells[2] != "ExactValue" || cells[4] != "cross-isa" {
            return Err(format!(
                "`{op}` determinism row must declare ExactValue and cross-isa; found: {row}"
            ));
        }
    }
    Ok(())
}

#[test]
fn determinism_class_table_covers_all_bd182_operations() {
    use std::time::Instant;
    use support::{Log, input_digest};

    let mut log = Log::new("bd182_07_determinism_rows.jsonl", "BD-182.07");
    let started = Instant::now();
    let text = contract();
    check_determinism_rows(&text).unwrap();

    // Planted check: removing or downgrading a row fails.
    let dropped: String = text
        .lines()
        .filter(|l| !l.contains("parse_smarts"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(
        check_determinism_rows(&dropped)
            .unwrap_err()
            .contains("parse_smarts")
    );
    let downgraded = text.replace(
        "| `match_smarts`, `SmartsPattern::matches` (BD-182.02) | ExactValue | none | cross-isa |",
        "| `match_smarts`, `SmartsPattern::matches` (BD-182.02) | ExactValue | none | same-isa |",
    );
    assert!(
        check_determinism_rows(&downgraded)
            .unwrap_err()
            .contains("match_smarts")
    );

    log.record(
        "determinism-rows",
        vec![("contract".to_owned(), input_digest(&text))],
        Vec::new(),
        "PASS",
        None,
        started,
    );
    log.emit();
}

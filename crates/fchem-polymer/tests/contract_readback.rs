//! BD-038.08 read-back (§48.2): `CONTRACT.md` `## Conformance tests` holds the G-VV-CG0-12 and G-VV-CG0-01 rows, and
//! every test they name exists as a `#[test]` under `tests/`. A missing row, or a named test that does not exist,
//! fails; the planted cases below prove the check can fail. Also checks the `## Determinism class` table has the
//! five BD-038.07 operation rows. Green does NOT prove the named tests pass (the test run does that).

mod support;

use std::path::Path;
use std::time::Instant;

fn read_back(contract: &str, root: &Path, gates: &[&str]) -> Result<(), String> {
    let section = contract
        .split("## Conformance tests")
        .nth(1)
        .ok_or("no ## Conformance tests section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    for gate in gates {
        let row = section
            .lines()
            .find(|line| line.starts_with(&format!("| {gate} |")))
            .ok_or_else(|| format!("no conformance row for {gate}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() < 6 || cells[2].is_empty() {
            return Err(format!(
                "{gate}: the row must name its planted defect and its tests"
            ));
        }
        for column in [3, 4] {
            let names: Vec<&str> = cells[column].split('`').skip(1).step_by(2).collect();
            if names.is_empty() {
                return Err(format!("{gate}: column {column} names no test"));
            }
            for name in names {
                let (file, function) = name
                    .split_once("::")
                    .ok_or_else(|| format!("{gate}: {name} is not file::function"))?;
                let text = std::fs::read_to_string(root.join("tests").join(format!("{file}.rs")))
                    .map_err(|_| format!("{gate}: tests/{file}.rs does not exist"))?;
                if !text.contains(&format!("#[test]\nfn {function}(")) {
                    return Err(format!(
                        "{gate}: tests/{file}.rs has no #[test] fn {function}"
                    ));
                }
            }
        }
    }
    Ok(())
}

const GATES: &[&str] = &["G-VV-CG0-12", "G-VV-CG0-01"];

/// The BD-038.07 operations, each of which needs a determinism row.
const OPERATIONS: &[&str] = &[
    "(spec construction)",
    "(MWD validation)",
    "(`PolymerSpecId`)",
    "(`NetworkModelId`)",
    "(BigSMILES parse)",
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).unwrap()
}

fn determinism_rows(contract: &str) -> Result<(), String> {
    let section = contract
        .split("## Determinism class")
        .nth(1)
        .ok_or("no ## Determinism class section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    for operation in OPERATIONS {
        let row = section
            .lines()
            .find(|l| l.starts_with("| ") && l.contains(operation))
            .ok_or_else(|| format!("no determinism row for {operation}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() != 8
            || !["ExactValue", "CertifiedEnclosure"].contains(&cells[2])
            || cells[4] != "cross-isa"
        {
            return Err(format!(
                "{operation}: row {row:?} lacks the five §45.5 properties"
            ));
        }
    }
    Ok(())
}

#[test]
fn contract_conformance_rows_name_existing_tests() {
    read_back(&contract(), root(), GATES).unwrap();
}

#[test]
fn contract_has_a_determinism_row_per_public_operation() {
    // BD-038.07's §56.0 line: one per run, stage polymer/contract.
    let started = Instant::now();
    let text = contract();
    let verdict = determinism_rows(&text);
    let mut log = support::Log::new("bd038_07_contract.jsonl", "BD-038.07");
    log.case(
        "polymer/contract",
        &text,
        verdict.is_ok(),
        None,
        &format!("expected a §45.5 row per public operation; {verdict:?}"),
        started,
    );
    log.emit();
    verdict.unwrap();
}

#[test]
fn planted_missing_row_and_missing_test_fail_the_read_back() {
    let text = contract();
    let without: String = text
        .lines()
        .filter(|line| !line.starts_with("| G-VV-CG0-12 |"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        read_back(&without, root(), GATES)
            .unwrap_err()
            .contains("G-VV-CG0-12")
    );
    let renamed = text.replace(
        "cg0_01_polymer::cg0_01_honest_rational_and_interval_mn_accepted",
        "cg0_01_polymer::no_such_test",
    );
    assert_ne!(renamed, text);
    assert!(
        read_back(&renamed, root(), GATES)
            .unwrap_err()
            .contains("no_such_test")
    );
    let no_parse_row: String = text
        .lines()
        .filter(|line| !line.contains("(BigSMILES parse)"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        determinism_rows(&no_parse_row)
            .unwrap_err()
            .contains("BigSMILES parse")
    );
}

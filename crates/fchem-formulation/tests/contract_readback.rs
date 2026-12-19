//! BD-041 / §48.2 read-back: `CONTRACT.md` names this crate's gates and public operations, and the names are real.
//!
//! Two ways: every gate row in `## Conformance tests` names `file::function` tests that exist as `#[test]` fns, and
//! every `#[test]` fn in `tests/gates.rs` is named by some conformance row. `## Determinism class` has a row for each
//! listed public operation family, and each row names its numerical semantics and replay scope. The planted cases
//! (a dropped row, a renamed test, an unlisted gate test, a dropped determinism row) prove each check can fail.
//!
//! What green does NOT prove: that the named tests pass (the test run does that), that a determinism row's class is
//! right (review does that), or that `cargo xtask check-contracts` accepts the file (the runner applies it).

use std::path::Path;

const GATES: &[&str] = &[
    "G-VV-CG0-04",
    "G-VV-CG0-03",
    "G-VV-CG3-07",
    "G-DATA-15",
    "G-DATA-90",
];

/// Public operations that must each appear in a `## Determinism class` row.
const OPERATIONS: &[&str] = &[
    "IngredientRef::id",
    "pcm_subassembly",
    "resolved_composition",
    "require_resolved",
    "IngredientCard::new",
    "conventional_weight_checks",
    "`equivalents` conversions",
    "RecipeDecl::from_toml",
    "FormulationSpec::from_amounts",
    "RecipeDecl::compile",
    "final_after_co2_rows",
    "CandidateDesign",
    "RealizedComposition::bind",
    "PU equivalent and dosage compilation",
];

fn section<'a>(contract: &'a str, heading: &str) -> Result<&'a str, String> {
    let body = contract
        .split(&format!("{heading}\n"))
        .nth(1)
        .ok_or_else(|| format!("no {heading} section"))?;
    Ok(body.split("\n## ").next().unwrap_or(body))
}

/// The backticked `file::function` names in a table cell.
fn test_names(cell: &str) -> Vec<&str> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .filter(|n| n.contains("::"))
        .collect()
}

/// Check `contract` against the crate at `root`, reading `tests/gates.rs` from `gates_text`. Returns the first problem.
fn read_back(contract: &str, root: &Path, gates_text: &str) -> Result<(), String> {
    let conformance = section(contract, "## Conformance tests")?;
    let mut named = Vec::new();
    for gate in GATES {
        let start = format!("| {gate} ");
        let rows: Vec<&str> = conformance
            .lines()
            .filter(|line| line.starts_with(&start))
            .collect();
        if rows.is_empty() {
            return Err(format!("no conformance row for {gate}"));
        }
        for row in rows {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            if cells.len() < 6 || cells[2].is_empty() {
                return Err(format!(
                    "{gate}: the row must name its planted defect and its tests"
                ));
            }
            for column in [3, 4] {
                let names = test_names(cells[column]);
                if names.is_empty() {
                    return Err(format!("{gate}: column {column} names no test"));
                }
                for name in names {
                    resolve(root, name).map_err(|e| format!("{gate}: {e}"))?;
                    named.push(name.to_owned());
                }
            }
        }
    }
    // Every row's test columns (planted test, honest control); the defect column is free text.
    for line in conformance.lines().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        for cell in cells.iter().skip(3).take(2) {
            for name in test_names(cell) {
                resolve(root, name)?;
                named.push(name.to_owned());
            }
        }
    }
    for function in gates_text
        .split("#[test]\nfn ")
        .skip(1)
        .filter_map(|rest| rest.split('(').next())
    {
        let name = format!("gates::{function}");
        if !named.contains(&name) {
            return Err(format!(
                "{name} is a gate test that no conformance row names"
            ));
        }
    }
    let determinism = section(contract, "## Determinism class")?;
    for operation in OPERATIONS {
        let row = determinism
            .lines()
            .find(|line| line.starts_with('|') && line.contains(operation))
            .ok_or_else(|| format!("no determinism row for {operation}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let ok = cells.len() >= 8
            && ["ExactValue", "CertifiedEnclosure"]
                .iter()
                .any(|s| cells[2].contains(s))
            && ["cross-isa", "same-isa", "one-host"]
                .iter()
                .any(|s| cells[4].contains(s));
        if !ok {
            return Err(format!(
                "{operation}: the row lacks a numerical semantics or a replay scope"
            ));
        }
    }
    Ok(())
}

/// `file::function` must be a `#[test]` fn in `tests/file.rs`.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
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

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

#[test]
fn contract_rows_name_existing_tests_and_every_gate_test_is_named() {
    read_back(&read("CONTRACT.md"), root(), &read("tests/gates.rs")).unwrap();
}

#[test]
fn contract_planted_rows_and_names_fail_the_read_back() {
    let text = read("CONTRACT.md");
    let gates = read("tests/gates.rs");

    let without_row: String = text
        .lines()
        .filter(|l| !l.starts_with("| G-DATA-15 "))
        .map(|l| format!("{l}\n"))
        .collect();
    let err = read_back(&without_row, root(), &gates).unwrap_err();
    assert!(err.contains("no conformance row for G-DATA-15"), "{err}");

    let renamed = text.replace(
        "g_data_15::the_three_planted_recipes_are_refused",
        "g_data_15::the_three_planted_recipes_that_do_not_exist",
    );
    let err = read_back(&renamed, root(), &gates).unwrap_err();
    assert!(
        err.contains("has no #[test] fn the_three_planted_recipes_that_do_not_exist"),
        "{err}"
    );

    let unlisted = format!("{gates}\n#[test]\nfn an_unlisted_gate_arm() {{}}\n");
    let err = read_back(&text, root(), &unlisted).unwrap_err();
    assert!(
        err.contains("gates::an_unlisted_gate_arm is a gate test that no conformance row names"),
        "{err}"
    );

    let without_det: String = text
        .lines()
        .filter(|l| !(l.starts_with('|') && l.contains("final_after_co2_rows")))
        .map(|l| format!("{l}\n"))
        .collect();
    // That row also names `RecipeDecl::compile`, the first of its operations in `OPERATIONS` order.
    let err = read_back(&without_det, root(), &gates).unwrap_err();
    assert!(
        err.contains("no determinism row for RecipeDecl::compile"),
        "{err}"
    );
}

#[test]
fn contract_lists_the_ten_template_headings_and_the_module_families() {
    let text = read("CONTRACT.md");
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        headings,
        [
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
        ]
    );
    let families = text
        .lines()
        .find_map(|l| l.strip_prefix("Module families: "))
        .expect("Module families line")
        .trim_end_matches('.');
    let mut modules: Vec<String> = std::fs::read_dir(root().join("src"))
        .unwrap()
        .filter_map(|e| {
            let e = e.ok()?;
            let name = e.file_name().into_string().ok()?;
            if e.file_type().ok()?.is_dir() {
                Some(name)
            } else {
                name.strip_suffix(".rs").map(str::to_owned)
            }
        })
        .filter(|m| m != "lib")
        .collect();
    modules.sort();
    modules.dedup();
    assert_eq!(families, format!("[{}]", modules.join(", ")));
}

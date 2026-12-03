//! BD-032.07 read-back (§48.2): `CONTRACT.md` `## Conformance tests` holds the G-VV-CG3-04 and CGX-04 rows, and every
//! test they name exists. A missing row, or a named test that does not exist, fails; the planted cases below prove
//! the check can fail. Green does NOT prove the named tests pass (the test run does that).

use std::path::Path;

/// Check `contract` (the CONTRACT.md text) against the crate at `root`. Returns the first problem.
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
                resolve(root, name).map_err(|e| format!("{gate}: {e}"))?;
            }
        }
    }
    Ok(())
}

/// `file::function` must be a `#[test]` fn in `tests/file.rs`; `src/...rs` must hold a `compile_fail` doctest.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
    if name.starts_with("src/") && name.ends_with(".rs") {
        let text = std::fs::read_to_string(root.join(name))
            .map_err(|_| format!("{name} does not exist"))?;
        return if text.contains("```compile_fail") {
            Ok(())
        } else {
            Err(format!("{name} holds no compile_fail doctest"))
        };
    }
    let (file, function) = name
        .split_once("::")
        .ok_or_else(|| format!("{name} is not file::function"))?;
    let text = std::fs::read_to_string(root.join("tests").join(format!("{file}.rs")))
        .map_err(|_| format!("tests/{file}.rs does not exist"))?;
    let signature = format!("#[test]\nfn {function}(");
    if text.contains(&signature) {
        Ok(())
    } else {
        Err(format!("tests/{file}.rs has no #[test] fn {function}"))
    }
}

// G-VV-103 (BD-604.07): the soundness and replay tests of BD-604.04 and BD-604.05. G-ID-92 (BD-551.05): this crate's
// isotope-convention and distinct-claims tests.
const GATES: &[&str] = &["G-VV-CG3-04", "CGX-04", "G-VV-103", "G-ID-92"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).unwrap()
}

#[test]
fn contract_conformance_rows_name_existing_tests() {
    read_back(&contract(), root(), GATES).unwrap();
}

#[test]
fn planted_missing_row_and_missing_test_fail_the_read_back() {
    let text = contract();
    let without_cgx: String = text
        .lines()
        .filter(|line| !line.starts_with("| CGX-04 |"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        read_back(&without_cgx, root(), GATES)
            .unwrap_err()
            .contains("CGX-04")
    );
    let renamed = text.replace(
        "cg3_04::cg3_04_honest_si_and_gram_inputs_agree_through_runtime_paths",
        "cg3_04::no_such_test",
    );
    assert_ne!(renamed, text);
    assert!(
        read_back(&renamed, root(), GATES)
            .unwrap_err()
            .contains("no_such_test")
    );
    let no_doctest = text.replace("`src/codec/id.rs`", "`src/table.rs`");
    assert!(
        read_back(&no_doctest, root(), GATES)
            .unwrap_err()
            .contains("compile_fail")
    );
}

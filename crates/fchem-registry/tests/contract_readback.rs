//! BD-042.03 / §48.2 read-back: `CONTRACT.md` `## Conformance tests` holds the rows for the gates this crate runs at
//! M0 (G-ID-05, G-WEDGE-00 row 3, G-VV-CGX-04), and every test or lint file they name exists. A missing row, or a named
//! test that does not exist, fails; the planted cases below prove the check can fail.
//! Green does NOT prove the named tests pass (the test run does that), nor that the lint matches (ast-grep does).

use std::path::Path;

/// The M0 gates, then the BD-055 rows (BD-055.01–.03) and the BD-056.04 registry seal.
const GATES: &[&str] = &[
    "G-ID-05",
    "G-ID-70 relabelled convention",
    "G-ID-70 software revision",
    "G-ID-70 uncalibrated axis",
    "G-ID-90",
    "G-WEDGE-00 row 3",
    "G-VV-CGX-04",
    "Tg key family",
    "rekey.v1 record type",
    "rekey.v1 seed-v1 records",
    "data/chemreg seal",
];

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
            .find(|line| line.starts_with(&format!("| {gate} ")))
            .ok_or_else(|| format!("no conformance row for {gate}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() < 6 || cells[2].is_empty() {
            return Err(format!(
                "{gate}: the row must name its planted defect and its tests"
            ));
        }
        for column in [3, 4] {
            let names: Vec<&str> = cells[column].split('`').skip(1).step_by(2).collect();
            if !names.iter().any(|n| n.contains("::")) {
                return Err(format!("{gate}: column {column} names no test"));
            }
            for name in names {
                resolve(root, name).map_err(|e| format!("{gate}: {e}"))?;
            }
        }
    }
    Ok(())
}

/// `file::function` must be a `#[test]` fn in `tests/file.rs`; `lints/*.yml` must be an ast-grep rule file.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
    if name.starts_with("lints/") && name.ends_with(".yml") {
        let text = std::fs::read_to_string(root.join(name))
            .map_err(|_| format!("{name} does not exist"))?;
        return if text.contains("\nid: ") && text.contains("\nrule:") {
            Ok(())
        } else {
            Err(format!("{name} is not an ast-grep rule"))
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
    read_back(&contract(), root(), GATES).unwrap();
}

#[test]
fn contract_planted_missing_row_and_missing_test_fail_the_read_back() {
    let text = contract();
    let without_row: String = text
        .lines()
        .filter(|l| !l.starts_with("| G-ID-05 "))
        .map(|l| format!("{l}\n"))
        .collect();
    let err = read_back(&without_row, root(), GATES).unwrap_err();
    assert!(err.contains("no conformance row for G-ID-05"), "{err}");

    let renamed = text.replace(
        "g_id_05::g_id_05_honest_arm_full_width_join_lookup_and_seal",
        "g_id_05::g_id_05_honest_arm_that_does_not_exist",
    );
    let err = read_back(&renamed, root(), GATES).unwrap_err();
    assert!(
        err.contains("has no #[test] fn g_id_05_honest_arm_that_does_not_exist"),
        "{err}"
    );

    let lint = text.replace("`lints/g_id_05.yml`", "`lints/g_id_05_missing.yml`");
    let err = read_back(&lint, root(), GATES).unwrap_err();
    assert!(
        err.contains("lints/g_id_05_missing.yml does not exist"),
        "{err}"
    );
}

#[test]
fn contract_lists_the_ten_template_headings_and_the_module_families() {
    let text = contract();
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
    assert!(text.contains("\nJourney step served: "));
    let families = text
        .lines()
        .find_map(|l| l.strip_prefix("Module families: "))
        .expect("Module families line");
    let mut modules: Vec<String> = std::fs::read_dir(root().join("src"))
        .unwrap()
        .filter_map(|e| {
            e.ok()?
                .file_name()
                .into_string()
                .ok()?
                .strip_suffix(".rs")
                .map(str::to_owned)
        })
        .filter(|m| m != "lib")
        .collect();
    modules.sort();
    assert_eq!(families, format!("[{}].", modules.join(", ")));
    for code in [
        "FCHEM-ID-STATE-REQUIRED",
        "FCHEM-ID-UNKNOWN-COMPOSITION",
        "FCHEM-ID-SOURCE-AMBIGUOUS",
    ] {
        assert!(text.contains(code), "the error model lost {code}");
    }
}

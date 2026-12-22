//! BD-047.06 / BD-047.07 read-back (§48.2): `CONTRACT.md` `## Conformance tests` holds the live G-CLM-02, G-CLM-03,
//! metamorphic, NL-01, NL-06 and INV-CLM-05 rows, and every test they name exists. A missing row, or a named test that
//! does not exist, fails; the planted cases below prove the check can fail. Green does NOT prove the named tests pass
//! (the test run does that), nor that `check-contracts` passes (run separately).

use std::path::Path;

const GATES: &[&str] = &[
    "G-CLM-02",
    "G-CLM-03",
    "Metamorphic weakening",
    "NL-01",
    "NL-06",
    "INV-CLM-05",
    // BD-048: the slot rows.
    "G-VV-CGX-06",
    "INV-RUNG-50 types",
    "INV-RUNG-02 cache key",
    "Slot registry",
    "Verdict tombstones",
    // BD-066: the refusal rows.
    "MR47 refusal",
    "Resolvable fix",
    "MR47 rephrasing",
    // BD-068.06: the proxy-transfer rows.
    "INV-WEDGE-05 / KILL-WEDGE-14",
    "FCHEM-CLM-GATE-AS-EVIDENCE",
    // BD-450: G-CLM-70's five arms, G-CLM-03's grant arms and the NL-07 metamorphic, G-VV-CGX-06's PD-49 arm 2.
    "G-CLM-70 order",
    "G-CLM-70 common bias",
    "G-CLM-70 threshold move",
    "G-CLM-70 enclosures",
    "G-CLM-70 compile-fail",
    "G-CLM-03 grant arms",
    "G-CLM-03 NL-07 metamorphic",
    "G-VV-CGX-06 PD-49 arm 2",
    // BD-452: G-CLM-73's five arms in both directions (§48.2, CGR-06).
    "G-CLM-73 shared anchor",
    "G-CLM-73 independent anchors",
    "G-CLM-73 covariance deletion",
    "G-CLM-73 double count",
    "G-CLM-73 mis-scaling",
    // BD-350: G-RUNG-53's five runtime arms and the G-RUNG-09 mandatory-semantics lint extension (§48.2, CGR-06).
    "G-RUNG-53 G-RUNG-09 extension",
    "G-RUNG-53 GF-56 shear to Young",
    "G-RUNG-53 GF-56 plateau / melt",
    "G-RUNG-53 GF-56 volume basis",
    "G-RUNG-53 GF-70 tangent",
    "G-RUNG-53 diffusion kind",
    // BD-451: G-CLM-71's five M1 arms in both directions (§48.2, CGR-06; ADR-072).
    "G-CLM-71 island",
    "G-CLM-71 winner's curse deterministic",
    "G-CLM-71 winner's curse envelope",
    "G-CLM-71 selection episodes",
    "G-CLM-71 pool growth",
];

/// Check `contract` against the crate at `root`. Returns the first problem.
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

/// `<file>::<fn>` must be a `#[test]` fn in that file; a bare `src/...rs` must hold a `compile_fail` doctest.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
    match name.split_once("::") {
        None => {
            let text = std::fs::read_to_string(root.join(name))
                .map_err(|_| format!("{name} does not exist"))?;
            if text.contains("```compile_fail") {
                Ok(())
            } else {
                Err(format!("{name} holds no compile_fail doctest"))
            }
        }
        Some((file, function)) => {
            let text = std::fs::read_to_string(root.join(file))
                .map_err(|_| format!("{file} does not exist"))?;
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            let found = lines
                .windows(2)
                .any(|w| w[0] == "#[test]" && w[1].starts_with(&format!("fn {function}(")));
            if found {
                Ok(())
            } else {
                Err(format!("{file} has no #[test] fn {function}"))
            }
        }
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).expect("CONTRACT.md")
}

#[test]
fn contract_conformance_rows_name_existing_tests() {
    read_back(&contract(), root(), GATES).unwrap();
}

#[test]
fn planted_missing_row_and_missing_test_fail_the_read_back() {
    let text = contract();
    let without_row: String = text
        .lines()
        .filter(|line| !line.starts_with("| G-CLM-03 |"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        read_back(&without_row, root(), GATES)
            .unwrap_err()
            .contains("G-CLM-03")
    );
    let renamed = text.replace(
        "g_clm_03_claim_dag_arm_over_1e5_dags`",
        "g_clm_03_claim_dag_arm_that_does_not_exist`",
    );
    assert!(
        read_back(&renamed, root(), GATES)
            .unwrap_err()
            .contains("does_not_exist")
    );
    let no_doctest = text.replace("`src/form.rs`, ", "`src/refs.rs`, ");
    assert!(
        read_back(&no_doctest, root(), GATES)
            .unwrap_err()
            .contains("compile_fail")
    );
}

//! BD-051.02 / BD-052 read-back (§48.2): `CONTRACT.md` `## Conformance tests` holds a live row for every BD-052 gate
//! and every test it names exists as a `#[test] fn` in the named file; the owned-gate list matches BD-051.02's table
//! row by row. Planted cases prove the check can fail. Green does NOT prove the named tests pass (the test run does
//! that), nor that `cargo xtask check-contracts` passes (run separately).

use std::path::Path;

/// The BD-052 rows, then the BD-055 re-key rows (BD-055.04–.06), then the BD-053 lint rows (BD-053.01–.08).
const LIVE: &[&str] = &[
    "Tiers (BD-052.01)",
    "Licence map (BD-052.02)",
    "Quarantine (BD-052.03)",
    "Seal tamper (BD-052.04)",
    "MVC manifest (BD-052.06)",
    "Upstream import (BD-052.07)",
    "Emit round trip (BD-052.08)",
    "G-DATA-01 LAUNDER (BD-052.09)",
    "G-VV-CG3-04 (BD-052.10)",
    "E2e J0-touch identity (BD-052.11)",
    "Re-key on read (BD-055.04)",
    "G-ID-02 (BD-055.05)",
    "KILL-ID-01 (BD-055.05)",
    "E2e J0-touch identity re-key (BD-055.06)",
    "Lint harness (BD-053.01)",
    "NL-01, NL-08 (BD-053.02)",
    "NL-02, NL-03, NL-04 (BD-053.03)",
    "NL-05 lineage walk (BD-053.04)",
    "Card lint (BD-053.05)",
    "G-DATA-01 (BD-053.06)",
    "G-DATA-02 (BD-053.07)",
    "G-VV-CG0-09 lint (BD-053.08)",
    "Upstream lock (BD-056.01)",
    "NL-03 at the seal (BD-056.02)",
    "Census and refusal baseline (BD-056.03)",
    "Seal (BD-056.04)",
    "Seal record (BD-056.05)",
    "Rights types & default-deny eval (BD-550.01–.02)",
    "Rights joins, tiers, records & audit (BD-550.03–.07)",
    "G-DATA-93 arms (a)–(h) & KILL-DATA-90 (BD-550.09)",
    "E2e internal-only evidence CI validation (BD-550.10)",
    "G-DATA-91 Event key",
    "G-DATA-91 Reprint",
    "G-DATA-91 Groupings",
    "G-DATA-91 Split",
    "G-DATA-03 lineage",
    "KILL-DATA-01 trigger",
    "G-DATA-03 independent clusters",
    "G-ID-03 (BD-126.04)",
    "G-DATA-13 (BD-126.05)",
    "G-ID-04 lint arm (BD-126.06)",
    "G-DATA-18 Month-4 tripwire (BD-124.03)",
    "G-DATA-16 (BD-127.08)",
    "G-DATA-05 re-ordered claims (BD-127.08)",
    "G-DATA-05 dropped normalization receipt (BD-127.08)",
    "G-DATA-92 strip extension (BD-556.06)",
    "G-DATA-92 covariance-only change (BD-556.06)",
    "G-DATA-92 old-schema round trip (BD-556.06)",
];

/// BD-051.02's owned-gate list, first cell of each row, in order.
const OWNED: &[&str] = &[
    "G-VV-CG0-09 card lint",
    "G-VV-CG3-04 units",
    "G-VV-CGO-03 independent check",
    "G-DATA-01 LAUNDER",
    "G-DATA-02 chemdb purity (A-9)",
    "G-DATA-06; G-DATA-93 rights & licences",
    "G-DATA-13; G-ID-03; G-DATA-91; G-DATA-97",
    "G-VV-CG5-01; G-VV-CGO-01",
];

fn section(contract: &str) -> Result<&str, String> {
    let s = contract
        .split("## Conformance tests")
        .nth(1)
        .ok_or("no ## Conformance tests section")?;
    Ok(s.split("\n## ").next().unwrap_or(s))
}

fn read_back(contract: &str, root: &Path) -> Result<(), String> {
    let section = section(contract)?;
    for gate in LIVE {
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
    let owned: Vec<&str> = section
        .split("Owned gates")
        .nth(1)
        .ok_or("no owned-gate list")?
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Gate |"))
        .map(|l| l.split('|').nth(1).unwrap_or("").trim())
        .collect();
    if owned != OWNED {
        return Err(format!("owned-gate list differs from BD-051.02: {owned:?}"));
    }
    Ok(())
}

/// `<file>::<fn>` must be a `#[test]` fn in that file.
fn resolve(root: &Path, name: &str) -> Result<(), String> {
    let (file, function) = name
        .split_once("::")
        .ok_or_else(|| format!("{name} is not <file>::<fn>"))?;
    let text =
        std::fs::read_to_string(root.join(file)).map_err(|_| format!("{file} does not exist"))?;
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let found = lines
        .windows(2)
        .any(|w| w[0] == "#[test]" && w[1].starts_with(&format!("fn {function}(")))
        || lines.windows(3).any(|w| {
            w[0] == "#[cfg(unix)]"
                && w[1] == "#[test]"
                && w[2].starts_with(&format!("fn {function}("))
                || w[0] == "#[test]"
                    && w[1].starts_with("#[")
                    && w[2].starts_with(&format!("fn {function}("))
        });
    if found {
        Ok(())
    } else {
        Err(format!("{file} has no #[test] fn {function}"))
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
    read_back(&contract(), root()).unwrap();
}

#[test]
fn contract_module_families_match_the_loc_budget_row() {
    let text = contract();
    let line = text
        .lines()
        .find(|l| l.starts_with("Module families: "))
        .expect("Module families line");
    assert_eq!(
        line,
        "Module families: [emit, identity, import, licence, lint, manifest, pack, quarantine, refusal, rights, seal]."
    );
    let budget = std::fs::read_to_string(root().join("../../registries/loc_budget.toml"))
        .expect("loc_budget.toml");
    let row = budget
        .split("[[crate]]")
        .find(|r| r.contains("name = \"fchem-packs\""))
        .expect("fchem-packs row");
    assert!(
        row.contains(r#"families = ["emit", "identity", "import", "licence", "lint", "manifest", "pack", "quarantine", "refusal", "rights", "seal"]"#),
        "loc_budget families changed: {row}"
    );
}

#[test]
fn planted_missing_row_missing_test_and_owned_drift_fail_the_read_back() {
    let text = contract();
    let without_row: String = text
        .lines()
        .filter(|l| !l.starts_with("| Quarantine (BD-052.03) |"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(
        read_back(&without_row, root())
            .unwrap_err()
            .contains("Quarantine")
    );
    let renamed = text.replace(
        "staged_quarantine_file_is_caught`",
        "staged_quarantine_file_that_does_not_exist`",
    );
    assert!(
        read_back(&renamed, root())
            .unwrap_err()
            .contains("does_not_exist")
    );
    let drifted = text.replace(
        "| G-DATA-02 chemdb purity (A-9) |",
        "| G-DATA-02 chemdb purity |",
    );
    assert!(
        read_back(&drifted, root())
            .unwrap_err()
            .contains("owned-gate list")
    );
}

#[test]
fn g_data_91_live_arms() {
    live_arms(
        "G-DATA-91 ",
        &[
            ("Event key", "old-key", "honest_scans"),
            ("Reprint", "reprint-counted", "honest_reprint"),
            ("Groupings", "merged-groupings", "honest_groupings"),
            (
                "Split",
                "split-shared-calibration, split-two-scans",
                "honest_splits",
            ),
        ],
    );
}

#[test]
fn g_data_03_live_arms() {
    live_arms(
        "",
        &[
            ("G-DATA-03 lineage", "PD-547", "honest_shared_lineage"),
            ("KILL-DATA-01 trigger", "kill-ignored", "honest_kill"),
            (
                "G-DATA-03 independent clusters",
                "row-inflation",
                "honest_row_count",
            ),
        ],
    );
}

#[test]
fn g_data_14_live_arms() {
    live_arms(
        "G-DATA-14 ",
        &[
            ("Unit", "unit-swap", "unit_swap"),
            ("Decimal shift", "decimal-shift", "decimal_shift"),
            ("Swapped axes", "swapped-axes", "swapped_axes"),
            (
                "Missing uncertainty",
                "missing-uncertainty",
                "missing_uncertainty",
            ),
            (
                "Honest agreeing pair",
                "honest-agreeing-pair",
                "honest_agreeing_pair",
            ),
        ],
    );
}

fn live_arms(prefix: &str, arms: &[(&str, &str, &str)]) {
    let text = contract();
    let source = include_str!("measurement_events.rs");
    for &(gate, planted, honest) in arms {
        let row = section(&text)
            .unwrap()
            .lines()
            .find(|l| l.starts_with(&format!("| {prefix}{gate} |")))
            .unwrap();
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells[2], planted);
        for (name, col) in planted
            .split(", ")
            .map(|p| (p.to_ascii_lowercase().replace('-', "_"), 3))
            .chain([(honest.to_owned(), 4)])
        {
            assert!(cells[col].contains(&format!("`tests/measurement_events.rs::{name}`")));
            let (prefix, _) = source
                .split_once(&format!("\n#[test]\nfn {name}()"))
                .expect("missing live arm");
            assert!(
                !prefix
                    .trim_end()
                    .lines()
                    .last()
                    .unwrap()
                    .trim_start()
                    .starts_with("#["),
                "disabled {name}"
            );
        }
    }
}

//! BD-044.02 read-back of `CONTRACT.md`. Checks: the ten template headings in order; `Journey step served:` naming
//! J-B-02 and A-4; `Module families:` equal to the `src/*.rs` stems; the error-model codes; a per-operation
//! determinism table using the §45.5 vocabularies; the owned-gate list matching the BD-044 parent table row by row;
//! the live-arm rows naming `#[test]` functions that exist. Planted cases (a dropped gate row, a changed planted
//! defect, a renamed test, a crate-level determinism class) prove each check can fail.
//! Green does NOT prove the named tests pass (the test run does that), nor that `cargo xtask check-contracts` accepts
//! the file (run separately and logged).

mod support;

use std::path::Path;
use std::time::Instant;
use support::{LogLine, b3};

const BEAD: &str = "BD-044.02";

/// The BD-044 parent's gate table (bead fc-bd-044-nrw.2, step 6), cell by cell.
const PARENT_GATES: &[[&str; 4]] = &[
    [
        "G-ID-01 order-reversal identity (A-4)",
        "`fchem-specimen`",
        "Additive dose used as identity (§30.7)",
        "Commit 1; an exit item of G-WEDGE-01 (BD-045 at M0)",
    ],
    [
        "G-ID-06 state distinctness",
        "`fchem-specimen`",
        "A specimen cut changes `MaterialStateId`",
        "M0 (BD-045)",
    ],
    [
        "G-ID-90 immutable versioned identities",
        "`fchem-registry`, `fchem-specimen`",
        "PD-444, PD-445",
        "M0 (BD-552)",
    ],
    [
        "G-ID-04 scoped reference uncertainty",
        "`fchem-specimen` (§8.7)",
        "PD-175",
        "M1 (BD-453)",
    ],
    [
        "G-DATA-97 transformation-role trace",
        "`fchem-specimen`, `fchem-packs`",
        "A forward trace offered as an observation; a prediction relabelled `ObservableExtraction`; a role-bound \
         latent-state record offered to `Chemdb`",
        "M1 (BD-557)",
    ],
    [
        "G-VV-CG5-01; G-VV-CGO-01",
        "every crate",
        "PD-39; PD-60",
        "M0",
    ],
];

const LIVE_ARMS: &[&str] = &["G-ID-01", "G-ID-06"];
const LATER_GATES: &[&str] = &["G-DUR-60", "G-GYM-530", "G-GYM-531"];
const CODES: &[&str] = &[
    "FCHEM-ID-HISTORY-MISMATCH",
    "FCHEM-ID-MISSING-AXIS",
    "FCHEM-PROT-NO-CONDITIONING",
    "FCHEM-ID-REFERENCE-SCOPE",
];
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

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).expect("CONTRACT.md")
}

/// The body of `## heading` up to the next `## ` heading.
fn section<'a>(text: &'a str, heading: &str) -> Result<&'a str, String> {
    let body = text
        .split(&format!("\n{heading}\n"))
        .nth(1)
        .ok_or_else(|| format!("no {heading} section"))?;
    Ok(body.split("\n## ").next().unwrap_or(body))
}

/// The rows (cells trimmed) of the first table in `body` whose header row starts with `header`.
fn rows(body: &str, header: &str) -> Result<Vec<Vec<String>>, String> {
    let mut lines = body.lines().skip_while(|l| !l.starts_with(header));
    lines.next().ok_or_else(|| format!("no table `{header}`"))?;
    Ok(lines
        .skip(1)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            let inner = l.trim().trim_start_matches('|').trim_end_matches('|');
            inner.split(" | ").map(|c| c.trim().to_owned()).collect()
        })
        .collect())
}

/// The rows of the first `header` table after the line containing `marker`.
fn table(body: &str, marker: &str, header: &str) -> Result<Vec<Vec<String>>, String> {
    let after = body
        .split(marker)
        .nth(1)
        .ok_or_else(|| format!("no `{marker}`"))?;
    rows(after, header)
}

/// `file::function` must be a `#[test]` fn in `tests/file.rs`.
fn resolve(name: &str) -> Result<(), String> {
    let (file, function) = name
        .split_once("::")
        .ok_or_else(|| format!("{name} is not file::function"))?;
    let text = std::fs::read_to_string(root().join("tests").join(format!("{file}.rs")))
        .map_err(|_| format!("tests/{file}.rs does not exist"))?;
    if text.contains(&format!("#[test]\nfn {function}(")) {
        Ok(())
    } else {
        Err(format!("tests/{file}.rs has no #[test] fn {function}"))
    }
}

fn read_back(text: &str) -> Result<usize, String> {
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("## ")).collect();
    if headings != HEADINGS {
        return Err(format!("headings differ from the template: {headings:?}"));
    }
    let purpose = section(text, "## Purpose and layer")?;
    let journey = purpose
        .split("\nJourney step served: ")
        .nth(1)
        .ok_or("no `Journey step served:` line")?;
    let journey = journey.split("\n\n").next().unwrap_or(journey);
    for needle in ["J-B-02", "A-4"] {
        if !journey.contains(needle) {
            return Err(format!("the journey step does not name {needle}"));
        }
    }
    let families = purpose
        .lines()
        .find_map(|l| l.strip_prefix("Module families: "))
        .ok_or("no Module families line")?;
    let mut modules: Vec<String> = std::fs::read_dir(root().join("src"))
        .map_err(|e| e.to_string())?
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
    if families != format!("[{}].", modules.join(", ")) {
        return Err(format!(
            "Module families {families} differ from src/ {modules:?}"
        ));
    }
    let errors = section(text, "## Error model")?;
    for code in CODES {
        if !errors.contains(code) {
            return Err(format!("the error model lost {code}"));
        }
    }
    let operations = rows(section(text, "## Determinism class")?, "| Operation")?;
    if operations.len() < 2 {
        return Err(format!(
            "{} determinism row(s): one per operation, never one crate-level class",
            operations.len()
        ));
    }
    for row in &operations {
        let ok = row.len() == 6
            && [
                "ExactValue",
                "CertifiedEnclosure",
                "BoundedApproximation",
                "EmpiricalEstimate",
            ]
            .contains(&row[1].as_str())
            && ["cross-isa", "same-isa", "one-host", "none"].contains(&row[3].as_str());
        if !ok {
            return Err(format!(
                "determinism row outside the §45.5 vocabularies: {row:?}"
            ));
        }
    }
    let conformance = section(text, "## Conformance tests")?;
    let gates = table(conformance, "Owned gates", "| Gate | Owner(s)")?;
    if gates.len() != PARENT_GATES.len() {
        return Err(format!(
            "{} owned gate rows, the parent table has {}",
            gates.len(),
            PARENT_GATES.len()
        ));
    }
    for (k, (row, want)) in gates.iter().zip(PARENT_GATES).enumerate() {
        if row.iter().map(String::as_str).ne(want.iter().copied()) {
            return Err(format!(
                "gate row {k} differs from the parent:\n  have {row:?}\n  want {want:?}"
            ));
        }
    }
    for gate in LATER_GATES {
        if !conformance.contains(gate) {
            return Err(format!("the later gate {gate} is not listed"));
        }
    }
    let arms = table(conformance, "Live arms", "| Gate | Planted defect")?;
    for gate in LIVE_ARMS {
        let row = arms
            .iter()
            .find(|r| r[0].starts_with(&format!("{gate} ")))
            .ok_or_else(|| format!("no live-arm row for {gate}"))?;
        for column in [2, 3] {
            let names: Vec<&str> = row[column].split('`').skip(1).step_by(2).collect();
            if names.is_empty() {
                return Err(format!("{gate}: column {column} names no test"));
            }
            for name in names {
                resolve(name).map_err(|e| format!("{gate}: {e}"))?;
            }
        }
    }
    let no_claim = section(text, "## No-claim boundaries")?;
    for needle in ["INV-ID-11", "synthetic", "NL-05"] {
        if !no_claim.contains(needle) {
            return Err(format!("the no-claim boundaries lost {needle}"));
        }
    }
    Ok(gates.len())
}

#[test]
fn contract_reads_back_headings_journey_families_codes_and_gate_rows() {
    let started = Instant::now();
    let text = contract();
    let gates = read_back(&text).unwrap();
    let line = LogLine::check(BEAD, "contract/read-back", started)
        .input("contract", b3(text.as_bytes()))
        .extra("gate_rows", gates.to_string());
    support::emit("bd-044-02-contract-readback.jsonl", &[line.render()]);
}

#[test]
fn contract_planted_drift_fails_the_read_back() {
    let started = Instant::now();
    let text = contract();
    let planted: Vec<(&str, String, &str)> = vec![
        (
            "dropped-gate-row",
            text.lines()
                .filter(|l| !l.starts_with("| G-ID-04 scoped"))
                .map(|l| format!("{l}\n"))
                .collect(),
            "owned gate rows, the parent table has 6",
        ),
        (
            "changed-planted-defect",
            text.replace("| PD-444, PD-445 |", "| PD-444 |"),
            "gate row 2 differs from the parent",
        ),
        (
            "renamed-test",
            text.replace(
                "g_id_06_state::g_id_06_planted_arm_specimen_cut_in_material_state_fails",
                "g_id_06_state::g_id_06_planted_arm_that_does_not_exist",
            ),
            "has no #[test] fn g_id_06_planted_arm_that_does_not_exist",
        ),
        (
            "crate-level-determinism-class",
            {
                let body = section(&text, "## Determinism class").unwrap();
                let rows: Vec<&str> = body.lines().filter(|l| l.starts_with("| `")).collect();
                let mut out = text.clone();
                for row in &rows[1..] {
                    out = out.replace(&format!("{row}\n"), "");
                }
                out
            },
            "one per operation, never one crate-level class",
        ),
        (
            "renamed-heading",
            text.replace("## Determinism class", "## Determinism Class"),
            "headings differ from the template",
        ),
        (
            "journey-without-a-4",
            text.replace("and A-4, the wet", "and the wet"),
            "the journey step does not name A-4",
        ),
    ];
    let mut lines = Vec::new();
    for (case, bad, want) in planted {
        assert_ne!(bad, text, "{case}: the plant did not change the contract");
        let err = read_back(&bad).expect_err(case);
        assert!(err.contains(want), "{case}: {err}");
        lines.push(
            LogLine::check(BEAD, format!("contract/planted/{case}"), started)
                .input("contract", b3(bad.as_bytes()))
                .extra("caught", support::json_str(&err))
                .render(),
        );
    }
    support::emit("bd-044-02-contract-planted.jsonl", &lines);
}

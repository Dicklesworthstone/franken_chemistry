//! BD-602.06, BD-030.07, BD-602.07 and BD-030.08: `CONTRACT.md` read-back for the resource layer.
//!
//! - Determinism rows: every `pub fn` in the BD-602/BD-030 modules is named in a `## Determinism class` row whose five
//!   property cells are non-empty and whose replay scope leads with a §45.5 token other than `cross-isa`. The list of
//!   operations is read from the source (`pub fn <name>`), not from rustdoc JSON (BD-602.06's [U] default needs a
//!   nightly toolchain); a name matches when it occurs as a whole word in a row's Operation cell.
//! - Conformance entries: the nine entries name their gate id, their planted defect or fixture, and tests that exist
//!   in `tests/` (§48.2); a missing entry or a named test that does not exist fails.
//!
//! Green proves the rows and entries exist and are well formed; it cannot judge whether a row's values are true of
//! the code (CG5-02 and CG5-03 own that), and it is a local stand-in for `xtask check-contracts`.

mod common;

use common::{Case, crate_dir, read, read_back_entry, section};

const MODULES: [&str; 10] = [
    "src/currency/mod.rs",
    "src/currency/accounting.rs",
    "src/currency/allocator.rs",
    "src/currency/measure.rs",
    "src/host.rs",
    "src/campaign.rs",
    "src/lineage.rs",
    "src/budget/kernel.rs",
    "src/envelope/threads.rs",
    "src/profile/reserve.rs",
];

const ENTRIES: [(&str, &str); 9] = [
    ("G-SUB-101/accounting", "mutants"),
    ("G-SUB-101/threads", "9 runnable threads on an 8-core grant"),
    ("G-SUB-101/host-capacity", "two fragments of one lineage"),
    ("G-SUB-102/pre-ruling", "FCHEM-SUB-CAMPAIGN-UNAPPROVED"),
    ("G-SUB-08/threads", "a 9-thread pool"),
    ("G-SUB-08/retry-storm", "a retry storm past 3600 s"),
    ("G-SUB-08/resumed-chain", "a resumed chain"),
    ("G-SUB-08/thread-env", "RAYON_NUM_THREADS"),
    ("G-VV-CG4-05", "PD-38"),
];

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
}

fn pub_fns(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim_start();
        let rest = t
            .strip_prefix("pub fn ")
            .or_else(|| t.strip_prefix("pub const fn "));
        if let Some(rest) = rest {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                out.push(name);
            }
        }
    }
    out
}

/// `(operation cell, five property cells)` of every data row under `## Determinism class`.
fn rows(contract: &str) -> Vec<(String, Vec<String>)> {
    let Some(det) = section(contract, "Determinism class") else {
        return Vec::new();
    };
    det.lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Operation") && !l.starts_with("|---"))
        .map(|l| {
            let cells: Vec<String> = l
                .trim()
                .trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect();
            (cells[0].clone(), cells[1..].to_vec())
        })
        .collect()
}

fn determinism_violations(contract: &str, sources: &[(&str, String)]) -> Vec<String> {
    let rows = rows(contract);
    let mut out = Vec::new();
    for (op, cells) in &rows {
        if cells.len() != 5 || cells.iter().any(|c| c.replace('`', "").trim().is_empty()) {
            out.push(format!("row {op}: not five non-empty property cells"));
        }
        let replay = cells
            .get(2)
            .map(|c| c.trim_start_matches('`'))
            .unwrap_or("");
        let lead: String = replay
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        if !["none", "one-host", "same-isa", "cross-isa"].contains(&lead.as_str()) {
            out.push(format!(
                "row {op}: replay scope {replay:?} has no §45.5 leading token"
            ));
        }
        if lead == "cross-isa" && !replay.contains("fails closed to same-isa until OPEN-SUB-102") {
            out.push(format!(
                "row {op}: cross-isa without the single-ISA fail-closed text"
            ));
        }
    }
    for (file, src) in sources {
        for name in pub_fns(src) {
            if !rows.iter().any(|(op, _)| words(op).any(|w| w == name)) {
                out.push(format!("{file}: pub fn {name} has no determinism row"));
            }
        }
    }
    out
}

#[test]
fn every_new_public_operation_has_a_five_property_row() {
    let path = crate_dir().join("CONTRACT.md");
    let mut case =
        Case::new("BD-602.06", "contract/determinism_rows").input_file("CONTRACT.md", &path);
    let sources: Vec<(&str, String)> = MODULES
        .iter()
        .map(|m| (*m, read(&crate_dir().join(m))))
        .collect();
    for (m, src) in &sources {
        case = case.input_bytes(m, src.as_bytes());
    }
    let contract = read(&path);
    let v = determinism_violations(&contract, &sources);
    case.check(v.is_empty(), "no violation", format!("{v:?}"), None);
    case.pass(None);
}

#[test]
fn a_missing_row_or_an_empty_cell_fails_the_determinism_read_back() {
    let case = Case::new("BD-030.07", "contract/determinism_rows_planted");
    let contract = read(&crate_dir().join("CONTRACT.md"));
    let sources = vec![(
        "planted.rs",
        "pub fn an_operation_without_a_row() {}\n".to_string(),
    )];
    case.check(
        !determinism_violations(&contract, &sources).is_empty(),
        "an unlisted pub fn fails",
        "passed",
        None,
    );
    let emptied = contract.replace(
        "| None | `/proc` read on x86_64 Linux (rch) only; `None` elsewhere |",
        "| None |  |",
    );
    case.check(
        emptied != contract && !determinism_violations(&emptied, &[]).is_empty(),
        "an empty property cell fails",
        "passed",
        None,
    );
    let crossed = contract.replace(
        "| `same-isa` (integer only) | None |",
        "| `cross-isa` (integer only) | None |",
    );
    case.check(
        crossed != contract && !determinism_violations(&crossed, &[]).is_empty(),
        "a bare cross-isa row fails",
        "passed",
        None,
    );
    case.pass(None);
}

#[test]
fn the_resource_conformance_entries_read_back() {
    let path = crate_dir().join("CONTRACT.md");
    let mut case =
        Case::new("BD-030.08", "contract/conformance_read_back").input_file("CONTRACT.md", &path);
    let contract = read(&path);
    let mut named = Vec::new();
    for (gate, defect) in ENTRIES {
        let r = read_back_entry(&contract, gate, defect, &crate_dir());
        case.check(
            r.is_ok(),
            format!("{gate} names {defect} and existing tests"),
            format!("{r:?}"),
            None,
        );
        named.extend(r.unwrap_or_default());
    }
    case.field("named_tests", format!("{}", named.len()));
    case.pass(None);
}

#[test]
fn a_missing_entry_or_a_missing_test_fails_the_conformance_read_back() {
    let case = Case::new("BD-602.07", "contract/conformance_read_back_planted");
    let contract = read(&crate_dir().join("CONTRACT.md"));
    let no_entry = contract.replace(
        "Conformance entry G-SUB-102/pre-ruling",
        "Conformance entry G-SUB-102/pre-rulng",
    );
    case.check(
        read_back_entry(
            &no_entry,
            "G-SUB-102/pre-ruling",
            "FCHEM-SUB-CAMPAIGN-UNAPPROVED",
            &crate_dir(),
        )
        .is_err(),
        "a missing entry fails",
        "passed",
        None,
    );
    let no_test = contract.replace(
        "cg4_05_planted_pd38_an_uncharged_retry_fails_the_gate`",
        "cg4_05_planted_pd38_renamed`",
    );
    case.check(
        read_back_entry(&no_test, "G-VV-CG4-05", "PD-38", &crate_dir()).is_err(),
        "a named test that does not exist fails",
        "passed",
        None,
    );
    case.pass(None);
}

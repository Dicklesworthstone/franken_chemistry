//! G-VV-CGR-05, the tolerance ratchet (plan §48.10, §48.13; BD-060.05): PD-56, PD-451 (both forms) and PD-452 each fail
//! for the right reason against a base revision of the tolerance file, and the honest controls pass.
//!
//! The base and candidates are on-disk fixtures (`tests/fixtures/ratchet/cgr05_*.toml`, OC records under `oc/`); the
//! base revision is injected as text, so no case calls git. The library half asserts each arm's exact rule set; the CLI
//! half runs `cargo xtask check-tolerances --base-file` on the same fixtures against the real gate register and claims
//! registry and validates the §56.0 lines it writes (`CARGO_TARGET_TMPDIR`). What green does not prove: that the
//! committed tolerance file's history matches its git history (the `--base REV` arm is local-only).

mod ratchet_support;

use std::collections::BTreeSet;
use std::time::Instant;

use ratchet_support::{
    case_line, cgr05, cli, fixture, fixtures, js, rules, scratch, write_log, ws_root,
};
use xtask::ratchet::gate_tolerances::{Change, TolVerdict};
use xtask::ratchet::tol_file::EntryKey;

const BASE: &str = "cgr05_base.toml";

fn key(gate: &str, arm: Option<&str>) -> EntryKey {
    EntryKey {
        gate: gate.to_owned(),
        arm: arm.map(str::to_owned),
    }
}

fn arm_ii() -> EntryKey {
    key("G-VV-CG0-05", Some("ii"))
}

fn arm_i() -> EntryKey {
    key("G-VV-CG0-05", Some("i"))
}

fn stat() -> EntryKey {
    key("G-VV-CG5-05", None)
}

fn run(candidate: &str) -> TolVerdict {
    cgr05(Some(&fixture(BASE)), &fixture(candidate))
}

/// The rules on `k`, and that no other entry or the file carries a finding.
fn only_on(v: &TolVerdict, k: &EntryKey) -> BTreeSet<&'static str> {
    let r = v.report(k).expect("entry reported");
    assert_eq!(r.change, Change::Changed, "{k} changed");
    let elsewhere: Vec<String> = v
        .findings()
        .filter(|f| f.subject != k.to_string())
        .map(ToString::to_string)
        .collect();
    assert!(elsewhere.is_empty(), "findings outside {k}: {elsewhere:?}");
    rules(r.findings.iter())
}

#[test]
fn cgr_05_base_fixture_passes_against_itself() {
    let v = run(BASE);
    assert!(v.is_ok(), "{:?}", v.findings().collect::<Vec<_>>());
    assert!(v.reports.iter().all(|r| r.change == Change::Unchanged));
}

#[test]
fn cgr_05_planted_pd56_loosened_bound_without_history_row_fails() {
    let v = run("cgr05_pd56_planted.toml");
    assert_eq!(
        only_on(&v, &arm_ii()),
        BTreeSet::from(["cgr-05/no-history-row"])
    );
}

#[test]
fn cgr_05_honest_pd56_loosening_with_history_row_and_margin_passes() {
    let v = run("cgr05_pd56_honest.toml");
    assert!(v.is_ok(), "{:?}", v.findings().collect::<Vec<_>>());
    assert_eq!(v.report(&arm_ii()).expect("ii").change, Change::Changed);
    assert_eq!(v.report(&arm_i()).expect("i").change, Change::Unchanged);
}

#[test]
fn cgr_05_planted_pd451_binomial_tightening_fails_requalification() {
    let v = run("cgr05_pd451_k5_planted.toml");
    assert_eq!(
        only_on(&v, &stat()),
        BTreeSet::from(["cgr-05/oc-false-rejection"])
    );
    let rc = v
        .report(&stat())
        .and_then(|r| r.recomputed.clone())
        .expect("recomputed");
    assert_eq!(rc.false_rejection.to_fixed(10), "0.3840378682");
    assert_eq!(rc.detection.expect("power").to_fixed(10), "0.9974894210");
}

#[test]
fn cgr_05_planted_pd451_threshold_change_without_power_analysis_fails() {
    let v = run("cgr05_pd451_no_power_planted.toml");
    assert_eq!(
        only_on(&v, &stat()),
        BTreeSet::from(["cgr-05/no-power-analysis"])
    );
    let rc = v
        .report(&stat())
        .and_then(|r| r.recomputed.clone())
        .expect("recomputed");
    assert_eq!(rc.false_rejection.to_fixed(10), "0.0006463479");
    assert!(rc.detection.is_none());
}

#[test]
fn cgr_05_honest_pd451_thousand_seeds_k18_on_recomputed_record_passes() {
    let v = run("cgr05_pd451_honest.toml");
    assert!(v.is_ok(), "{:?}", v.findings().collect::<Vec<_>>());
    let r = v.report(&stat()).expect("stat");
    assert_eq!(r.change, Change::Changed);
    let rc = r.recomputed.clone().expect("recomputed");
    assert_eq!(rc.false_rejection.to_fixed(4), "0.0069");
    assert_eq!(rc.detection.expect("power").to_fixed(4), "0.9881");
}

#[test]
fn cgr_05_planted_pd452_bound_below_enclosure_fails() {
    let v = run("cgr05_pd452_planted.toml");
    assert_eq!(
        only_on(&v, &arm_i()),
        BTreeSet::from(["cgr-05/below-enclosure-margin"])
    );
}

#[test]
fn cgr_05_honest_pd452_bound_a_decade_above_enclosure_passes() {
    let v = run("cgr05_pd452_honest.toml");
    assert!(v.is_ok(), "{:?}", v.findings().collect::<Vec<_>>());
    assert_eq!(v.report(&arm_i()).expect("i").change, Change::Changed);
}

/// The arm table the CLI half runs: candidate, expected verdict, the rule that is the right reason.
const ARMS: [(&str, &str, bool, Option<&str>); 7] = [
    (
        "pd56-planted",
        "cgr05_pd56_planted.toml",
        false,
        Some("cgr-05/no-history-row"),
    ),
    ("pd56-honest", "cgr05_pd56_honest.toml", true, None),
    (
        "pd451-tightening-planted",
        "cgr05_pd451_k5_planted.toml",
        false,
        Some("cgr-05/oc-false-rejection"),
    ),
    (
        "pd451-no-power-planted",
        "cgr05_pd451_no_power_planted.toml",
        false,
        Some("cgr-05/no-power-analysis"),
    ),
    ("pd451-honest", "cgr05_pd451_honest.toml", true, None),
    (
        "pd452-planted",
        "cgr05_pd452_planted.toml",
        false,
        Some("cgr-05/below-enclosure-margin"),
    ),
    ("pd452-honest", "cgr05_pd452_honest.toml", true, None),
];

#[test]
fn cgr_05_cli_runs_every_arm_against_the_real_register_and_logs_each_changed_entry() {
    let dir = scratch("cgr05-cli");
    let ws = ws_root();
    let fx = fixtures();
    let mut lines = Vec::new();
    for (arm, file, honest, rule) in ARMS {
        let started = Instant::now();
        let log = dir.join(format!("{arm}.jsonl"));
        let (cand, base) = (fx.join(file), fx.join(BASE));
        let args = [
            "check-tolerances",
            "--workspace-root",
            ws.to_str().expect("utf-8"),
            "--file",
            cand.to_str().expect("utf-8"),
            "--base-file",
            base.to_str().expect("utf-8"),
            "--base-oc-dir",
            fx.to_str().expect("utf-8"),
            "--oc-dir",
            fx.to_str().expect("utf-8"),
            "--log",
            log.to_str().expect("utf-8"),
        ];
        let (code, out, err) = cli(&args);
        let all = format!("{out}{err}");
        let observed_pass = code == 0;
        assert_eq!(observed_pass, honest, "{arm}: exit {code}\n{out}\n{err}");
        if let Some(rule) = rule {
            assert!(
                all.contains(&format!("[{rule}]")),
                "{arm}: no `{rule}` in\n{out}"
            );
        }
        assert!(
            all.contains("NOT checked:"),
            "{arm}: the run names what it does not check"
        );
        let text = std::fs::read_to_string(&log).expect("log written");
        ratchet_support::assert_log_valid(&log, arm);
        let entry_lines: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("\"stage\":\"cgr-05/G-"))
            .collect();
        assert_eq!(
            entry_lines.len(),
            1,
            "{arm}: one line per changed entry\n{text}"
        );
        assert!(entry_lines[0].contains("\"bead\":\"BD-060.01\""));
        assert!(
            text.lines()
                .any(|l| l.contains("\"stage\":\"cgr-05/summary\""))
        );
        lines.push(case_line(
            "BD-060.05",
            &format!("cgr-05/{arm}"),
            started,
            observed_pass,
            &[
                ("base", fixture(BASE).as_bytes()),
                ("candidate", fixture(file).as_bytes()),
                ("cli_log", text.as_bytes()),
            ],
            &[
                ("expected", js(if honest { "PASS" } else { "FAIL" })),
                ("reason", rule.map_or_else(|| "null".to_owned(), js)),
            ],
        ));
    }
    write_log("cgr_05.jsonl", &lines);
}

mod null_support;

#[test]
fn fw60_null_tolerances() {
    let base = fixture(BASE);
    let original = fixture("cgr05_pd56_honest.toml");
    let expected = ratchet_support::tol(&original);
    // Exchange the two arm tables and the first two scalar keys within each.
    // Array order (especially history) is significant and stays untouched.
    let mut blocks: Vec<_> = original.split("\n[gate.").map(str::to_owned).collect();
    blocks.swap(1, 2);
    for block in &mut blocks[1..=2] {
        let mut lines: Vec<_> = block.lines().collect();
        lines.swap(1, 2);
        *block = lines.join("\n");
    }
    let swapped = blocks
        .join("\n[gate.")
        .replace("\"numerical\"", "'numerical'");
    null_support::check(
        "G-VV-CGR-05",
        include_bytes!("cgr_05.rs"),
        &original,
        |i| {
            null_support::lines(
                if i % 2 == 0 { &original } else { &swapped },
                i,
                "# control",
            )
        },
        |text| {
            let v = cgr05(Some(&base), text);
            v.is_ok()
                && v.report(&arm_ii())
                    .is_some_and(|r| r.change == Change::Changed)
                && ratchet_support::tol(text) == expected
        },
    );
}

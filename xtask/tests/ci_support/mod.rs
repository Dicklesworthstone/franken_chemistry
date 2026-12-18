//! Shared fixtures for the `cargo xtask ci` tests (BD-027.01–.06, BD-068.01): scratch directories under
//! `CARGO_TARGET_TMPDIR`, executable `/bin/sh` stand-ins for `cargo`, `sbh` and `xtask journey run` (planted processes,
//! so the aggregator's process handling is exercised for real), lane configurations, and the check of every log line
//! with `check-log`'s reader. Tests never call git.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use xtask::ci::lanes::Lane;
use xtask::ci::registry::{Arm, Entry};
use xtask::ci::run::{LaneConfig, LaneReport};

/// The repository root.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

/// Claim a fresh directory atomically. A pooled target may still contain earlier evidence
/// with the same label and process ID, including a directory left by an interrupted run.
pub fn scratch(name: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(parent).expect("scratch parent");
    let pid = std::process::id();
    let mut attempt = 0_u64;
    loop {
        let dir = parent.join(format!("ci-{name}-{pid}-{attempt}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => attempt += 1,
            Err(e) => panic!("cannot create {}: {e}", dir.display()),
        }
    }
}

/// Write an executable `/bin/sh` script `dir/name` with `body`.
pub fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("script");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    path
}

/// A stand-in `cargo` that reports `test <name> ... <status>` for each `(name, status)` and exits `code`.
pub fn fake_cargo(dir: &Path, name: &str, reports: &[(&str, &str)], code: i32) -> PathBuf {
    let mut body = String::from("echo \"running tests\"\n");
    for (test, status) in reports {
        body.push_str(&format!("echo \"test {test} ... {status}\"\n"));
    }
    body.push_str(&format!("exit {code}"));
    script(dir, name, &body)
}

/// Every arm of `entries` reported `ok`.
pub fn all_ok(entries: &[Entry]) -> Vec<(&'static str, &'static str)> {
    entries
        .iter()
        .flat_map(|e| e.arms.iter())
        .map(|a: &Arm| (a.test, "ok"))
        .collect()
}

/// A lane configuration over `root` with `registry` (and the same names expected), run with `xtask` and `cargo`.
pub fn lane(
    lane: Lane,
    root: &Path,
    out_root: &Path,
    registry: &[Entry],
    xtask: &Path,
    cargo: &Path,
    sbh: &Path,
) -> LaneConfig {
    LaneConfig {
        lane,
        registry: registry.to_vec(),
        expected: registry.iter().map(|e| (e.lane, e.name)).collect(),
        root: root.to_path_buf(),
        out_root: out_root.to_path_buf(),
        xtask: xtask.to_path_buf(),
        cargo: cargo.to_path_buf(),
        sbh: sbh.to_path_buf(),
        jobs: 2,
        lane_timeout: Duration::from_secs(600),
        git_rev: None,
        only: None,
        phase: "M0".to_owned(),
    }
}

/// Every line passes `check-log`'s reader (an `unrecorded` `git_rev` is the convention for a run without one).
pub fn assert_lines_validate(lines: &[String]) {
    assert!(!lines.is_empty(), "no log lines");
    for (i, line) in lines.iter().enumerate() {
        let findings: Vec<String> = xtask::journey::log::validate_log_line(i + 1, line)
            .into_iter()
            .filter(|f| !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\"")))
            .map(|f| format!("{} {}", f.rule, f.detail))
            .collect();
        assert!(
            findings.is_empty(),
            "line {} fails check-log: {findings:?}\n{line}",
            i + 1
        );
    }
}

/// Every line of a lane rendered (no line was dropped for failing `check-log`'s reader) and every line validates.
pub fn assert_report_lines(report: &LaneReport) {
    assert!(
        report.log_errors.is_empty(),
        "lines failed check-log's reader: {:?}",
        report.log_errors
    );
    assert_lines_validate(&report.lines);
}

/// A §37.2 receipt JSON for the journeys step: `stages` is `(name, outcome JSON, verdict JSON)`.
pub fn receipt_json(
    journey: &str,
    integrity: &str,
    run: &str,
    colour: &str,
    stages: &[(&str, &str, &str)],
    invalidations: &str,
) -> String {
    let stages: Vec<String> = stages
        .iter()
        .map(|(name, outcome, verdict)| {
            format!("{{\"name\":\"{name}\",\"outcome\":{outcome},\"verdict\":{verdict}}}")
        })
        .collect();
    let reasons = if integrity == "pass" {
        "[]"
    } else {
        "[\"planted integrity failure\"]"
    };
    format!(
        "{{\"journey\":\"{journey}\",\"profile\":null,\"phase\":\"M0\",\"stages\":[{}],\"invalidations\":[{invalidations}],\
         \"integrity\":{{\"status\":\"{integrity}\",\"reasons\":{reasons}}},\"run_outcome\":{{\"status\":\"{run}\",\
         \"reason\":null}},\"verdict\":{{\"colour\":\"{colour}\",\"reasons\":[]}}}}",
        stages.join(",")
    )
}

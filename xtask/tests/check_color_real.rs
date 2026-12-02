//! `cargo xtask check-color` over this repository, every rule (BD-023.04: "run both lints over the real
//! workspace"). The findings must be exactly the recorded OPEN list, each against its owning bead: a new finding
//! fails here, and so does fixing a listed one until its row is removed. The literal rule and the no-promotion lint
//! (empty set at M0) find nothing; the handle rule reads every `fchem-*` package's rustdoc JSON with private items.
//!
//! Lines: the CLI's (`check-color/literal/*`, `check-color/handle/*`, `no-promotion/scope`) plus one summary line
//! (`bead` BD-023.04, `stage` `check-color/real-workspace`). What green does NOT prove: that a listed finding is
//! acceptable (each is a real INV-CLM-01 instance awaiting its owner), or anything in the CLI's NOT-checked line.

mod color_support;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use color_support::{cli, finding_lines, keep_log, log_lines, repo_root};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

/// Findings on the real tree at this revision, each OPEN against its owning bead: `(finding prefix, owner)`.
const OPEN_FINDINGS: &[(&str, &str)] = &[
    (
        "[cgr-03/raw-colour] fchem-admit: `fchem_admit::verifier::KVerRequest` field `proposed` (public)",
        "BD-050.03 (K-VER request)",
    ),
    (
        "[cgr-03/raw-colour] fchem-admit: `fchem_admit::verifier::evidence::EvidenceRequest` field `proposed` (public)",
        "BD-050.01 (K-OBS / K-PROMO request)",
    ),
];

#[test]
fn real_workspace_findings_are_exactly_the_recorded_open_list() {
    let started = Instant::now();
    let repo = repo_root();
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let pid = std::process::id();
    let log = tmp.join(format!("check-color-real-{pid}.jsonl"));
    let target = tmp.join(format!("check-color-real-target-{pid}"));
    let (code, out, err) = cli(&[
        "check-color",
        "--workspace-root",
        repo.to_str().expect("utf-8"),
        "--target-dir",
        target.to_str().expect("utf-8"),
        "--log",
        log.to_str().expect("utf-8"),
    ]);
    println!("{out}{err}");
    let mut lines = keep_log(&log, "bd023_04_real_workspace_cli.jsonl");
    let found = finding_lines(&format!("{out}{err}"));
    for f in &found {
        println!("real-workspace finding: {f}");
    }
    for (f, owner) in OPEN_FINDINGS {
        println!("OPEN: {f}, owner {owner}");
    }
    assert!(
        !found
            .iter()
            .any(|f| f.starts_with("[check-color/rustdoc-unavailable]")
                || f.starts_with("[cgr-03/untokenisable]")),
        "every package must be read in full: {found:?}"
    );
    let unexplained: Vec<&String> = found
        .iter()
        .filter(|f| !OPEN_FINDINGS.iter().any(|(p, _)| f.starts_with(p)))
        .collect();
    let fixed: Vec<&str> = OPEN_FINDINGS
        .iter()
        .filter(|(p, _)| !found.iter().any(|f| f.starts_with(p)))
        .map(|(p, _)| *p)
        .collect();
    assert!(
        unexplained.is_empty(),
        "real-workspace findings not on the OPEN list: {unexplained:?}"
    );
    assert!(
        fixed.is_empty(),
        "listed OPEN findings no longer reported (remove their rows): {fixed:?}"
    );
    assert_eq!(
        found.len(),
        OPEN_FINDINGS.len(),
        "one finding per OPEN row: {found:?}"
    );
    assert_eq!(
        code,
        i32::from(!OPEN_FINDINGS.is_empty()),
        "exit code follows the findings"
    );
    let packages: BTreeSet<&str> = lines
        .iter()
        .filter_map(|l| {
            l.split("\"stage\":\"check-color/handle/")
                .nth(1)?
                .split('"')
                .next()
        })
        .collect();
    assert!(
        packages.contains("fchem-admit")
            && packages.contains("fchem-claim")
            && packages.contains("fchem-vv")
    );
    lines.push(
        RunLine::check("BD-023.04", "check-color/real-workspace", started)
            .input("stdout", digest(out.as_bytes()))
            .input("stderr", digest(err.as_bytes()))
            .outcome(if code == 0 { "PASS" } else { "FAIL" })
            .extra(
                "open_findings",
                format!(
                    "[{}]",
                    OPEN_FINDINGS
                        .iter()
                        .map(|(f, o)| xtask::json::format_json_string(&format!("{f} -> {o}")))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            )
            .render()
            .expect("summary line"),
    );
    log_lines("bd023_04_real_workspace.jsonl", &lines);
}

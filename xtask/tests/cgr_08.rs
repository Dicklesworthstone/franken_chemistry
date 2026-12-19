//! G-VV-CGR-08, closure evidence (plan §48.10, §56.0 rule 1; BD-060.07): PD-59, a bead closed with a generic reason,
//! fails for the right reason, a reason shared between two beads fails both, and the honest control (every closure
//! cites its test, gate record, receipt or resolving disposition) passes.
//!
//! The tracker logs and disposition registry are fixtures (`tests/fixtures/ratchet/cgr08_*`); the real
//! `.beads/issues.jsonl` is never read or written here. The CLI half runs `cargo xtask check-closures` on the fixtures
//! with `--write-counts` into `CARGO_TARGET_TMPDIR` and validates its §56.0 lines. What green does not prove: that a
//! cited test or receipt exists or supports the closure (a reviewer's call), or KILL-VV-05's verdict (BD-137).

mod ratchet_support;

use std::collections::BTreeSet;
use std::time::Instant;

use ratchet_support::{case_line, cli, fixture, fixtures, gates, js, scratch, write_log, ws_root};
use xtask::ratchet::closures::{
    ClosureInput, ClosureVerdict, check_closures, parse_dispositions, parse_issues,
};

fn run(issues_file: &str) -> ClosureVerdict {
    let issues = parse_issues(&fixture(issues_file)).expect("issues");
    let disp = parse_dispositions(&fixture("cgr08_dispositions.json")).expect("dispositions");
    let g = gates();
    let first = check_closures(&ClosureInput {
        issues: &issues,
        dispositions: Some(&disp),
        dispositions_digest: None,
        gates: &g,
        published_counts: None,
    });
    let counts = first.counts_json();
    check_closures(&ClosureInput {
        issues: &issues,
        dispositions: Some(&disp),
        dispositions_digest: None,
        gates: &g,
        published_counts: Some(&counts),
    })
}

fn findings(v: &ClosureVerdict) -> BTreeSet<(&'static str, String)> {
    v.findings().map(|f| (f.rule, f.subject.clone())).collect()
}

#[test]
fn cgr_08_planted_pd59_generic_close_reason_fails() {
    let v = run("cgr08_issues_pd59_planted.jsonl");
    assert_eq!(
        findings(&v),
        BTreeSet::from([("cgr-08/generic-reason", "fx-007".to_owned())])
    );
}

#[test]
fn cgr_08_planted_pd59_shared_close_reason_fails_both_beads() {
    let v = run("cgr08_issues_shared_planted.jsonl");
    assert_eq!(
        findings(&v),
        BTreeSet::from([
            ("cgr-08/shared-reason", "fx-004".to_owned()),
            ("cgr-08/shared-reason", "fx-008".to_owned()),
        ])
    );
}

#[test]
fn cgr_08_honest_cited_closures_pass_and_counts_attribute_the_ci_catch() {
    let v = run("cgr08_issues_honest.jsonl");
    assert!(v.is_ok(), "{:?}", findings(&v));
    assert_eq!(
        v.checked.iter().filter(|c| c.kind == "bead").count(),
        4,
        "open beads are not closures"
    );
    assert_eq!(
        (
            v.counts["G-VV-CG0"].eligible_incidents,
            v.counts["G-VV-CG0"].attributed_catches
        ),
        (1, 1)
    );
    assert_eq!(
        (
            v.counts["G-RUNG"].eligible_incidents,
            v.counts["G-RUNG"].attributed_catches
        ),
        (1, 0)
    );
}

#[test]
fn closure_inventory_matches_on_checkout_and_export_and_rejects_substitution() {
    use std::{fs, path::Path, process::Command};

    let repo = scratch("cgr08-committed");
    let export = scratch("cgr08-export");
    let file = ".beads/issues.jsonl";
    // Use the standalone test citation. The disposition cases need their
    // separate registry and counts, exercised by the full fixture below.
    let issues = fixture("cgr08_issues_honest.jsonl");
    let honest = issues.lines().next().unwrap();
    fs::create_dir_all(repo.join(".beads")).unwrap();
    fs::write(repo.join(file), honest).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(&repo)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["commit", "--allow-empty", "-qm", "missing tracker"]);
    let missing = git(&["rev-parse", "HEAD"]);
    let counts = scratch("cgr08-published").join("counts.json");
    let (code, stdout, stderr) = cli(&[
        "check-closures",
        "--workspace-root",
        repo.to_str().unwrap(),
        "--gates",
        ws_root()
            .join("crates/fchem-vv/registers/gates.txt")
            .to_str()
            .unwrap(),
        "--counts",
        counts.to_str().unwrap(),
        "--write-counts",
    ]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let check = |dir: &Path, rev: &str| {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(dir)
            .env("GIT_DIR", repo.join(".git"))
            .env("GIT_WORK_TREE", dir)
            .env_remove("GIT_INDEX_FILE")
            .args(["check-closures", "--json", "--target-rev", rev, "--gates"])
            .arg(ws_root().join("crates/fchem-vv/registers/gates.txt"))
            .arg("--counts")
            .arg(&counts)
            .output()
            .unwrap()
    };
    assert!(!check(&export, &missing).status.success());
    git(&["add", "-f", "--", file]);
    git(&["commit", "-qm", "tracker"]);
    let head = git(&["rev-parse", "HEAD"]);
    let local = check(&repo, &head);
    let remote = check(&export, &head);
    assert!(local.status.success(), "{local:?}");
    assert!(remote.status.success(), "{remote:?}");
    assert_eq!(local.stdout, remote.stdout);
    assert!(!export.join(".beads").exists());
    for rev in [&missing[..], "HEAD", &head[..12]] {
        assert!(!check(&export, rev).status.success());
    }
    fs::create_dir_all(export.join(".beads")).unwrap();
    fs::write(export.join(file), format!("{honest}\n")).unwrap();
    let bad = check(&export, &head);
    assert!(!bad.status.success());
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("differs from"),
        "{bad:?}"
    );
}

#[test]
fn cgr_08_cli_runs_every_arm_writes_counts_and_logs_each_closure() {
    let fx = fixtures();
    let gates_path = ws_root().join("crates/fchem-vv/registers/gates.txt");
    let mut lines = Vec::new();
    for (arm, file, honest, rule) in [
        (
            "pd59-generic-planted",
            "cgr08_issues_pd59_planted.jsonl",
            false,
            Some("cgr-08/generic-reason"),
        ),
        (
            "pd59-shared-planted",
            "cgr08_issues_shared_planted.jsonl",
            false,
            Some("cgr-08/shared-reason"),
        ),
        ("pd59-honest", "cgr08_issues_honest.jsonl", true, None),
    ] {
        let started = Instant::now();
        let dir = scratch(&format!("cgr08-{arm}"));
        let counts = dir.join("cgr08_counts.json");
        let log = dir.join("cgr08.jsonl");
        let issues_path = fx.join(file);
        let disp_path = fx.join("cgr08_dispositions.json");
        let common = [
            "check-closures",
            "--workspace-root",
            dir.to_str().expect("utf-8"),
            "--issues",
            issues_path.to_str().expect("utf-8"),
            "--dispositions",
            disp_path.to_str().expect("utf-8"),
            "--gates",
            gates_path.to_str().expect("utf-8"),
            "--counts",
            counts.to_str().expect("utf-8"),
        ];
        let (c0, o0, e0) = cli(&common);
        let out0 = format!("{o0}{e0}");
        assert_ne!(c0, 0, "{arm}: unpublished counts fail\n{out0}");
        assert!(
            out0.contains("[cgr-08/counts-unpublished]"),
            "{arm}:\n{out0}"
        );
        let mut args = common.to_vec();
        args.extend(["--write-counts", "--log", log.to_str().expect("utf-8")]);
        let (code, out, err) = cli(&args);
        let all = format!("{out}{err}");
        assert_eq!(code == 0, honest, "{arm}: exit {code}\n{out}\n{err}");
        if let Some(rule) = rule {
            assert!(all.contains(&format!("[{rule}]")), "{arm}:\n{all}");
        }
        assert!(all.contains("NOT checked:"));
        let written = std::fs::read_to_string(&counts).expect("counts written");
        assert!(
            written
                .contains("\"G-VV-CG0\": { \"eligible_incidents\": 1, \"attributed_catches\": 1 }"),
            "{written}"
        );
        let (again, o2, e2) = cli(&common);
        let out2 = format!("{o2}{e2}");
        assert_eq!(
            again == 0,
            honest,
            "{arm}: the published counts are current\n{out2}"
        );
        assert!(!out2.contains("counts-"), "{arm}:\n{out2}");
        let text = std::fs::read_to_string(&log).expect("log written");
        ratchet_support::assert_log_valid(&log, arm);
        assert_eq!(
            text.lines()
                .filter(|l| l.contains("\"stage\":\"cgr-08/bead\""))
                .count(),
            if arm.contains("honest") { 4 } else { 5 }
        );
        assert_eq!(
            text.lines()
                .filter(|l| l.contains("\"stage\":\"cgr-08/disposition\""))
                .count(),
            4
        );
        assert!(
            text.lines()
                .any(|l| l.contains("\"stage\":\"cgr-08/counts\""))
        );
        lines.push(case_line(
            "BD-060.07",
            &format!("cgr-08/{arm}"),
            started,
            code == 0,
            &[
                ("issues", fixture(file).as_bytes()),
                ("cli_log", text.as_bytes()),
                ("counts", written.as_bytes()),
            ],
            &[
                ("expected", js(if honest { "PASS" } else { "FAIL" })),
                ("reason", rule.map_or_else(|| "null".to_owned(), js)),
            ],
        ));
    }
    write_log("cgr_08.jsonl", &lines);
}

/// BD-027.24: `--check-reason` gives, before `br close`, the verdict the check gives after it. Every closed bead of
/// the three fixture trackers is judged both ways.
#[test]
fn bd_027_24_check_reason_agrees_with_the_check_on_every_fixture_closure() {
    let honest = fixtures().join("cgr08_issues_honest.jsonl");
    let disp = fixtures().join("cgr08_dispositions.json");
    let judge = |reason: &str, bug: bool, issues: &std::path::Path| {
        let mut args = vec![
            "check-closures",
            "--issues",
            issues.to_str().expect("utf-8"),
            "--dispositions",
            disp.to_str().expect("utf-8"),
            "--check-reason",
            reason,
        ];
        if bug {
            args.push("--bug");
        }
        let (code, out, err) = cli(&args);
        (code, out + &err)
    };
    // An empty tracker, so a fixture reason is not shared with itself.
    let empty = scratch("cgr08-check-reason").join("issues.jsonl");
    std::fs::write(&empty, "").expect("empty tracker");
    let (mut passed, mut failed) = (0, 0);
    for file in [
        "cgr08_issues_honest.jsonl",
        "cgr08_issues_pd59_planted.jsonl",
        "cgr08_issues_shared_planted.jsonl",
    ] {
        let after = run(file);
        for i in parse_issues(&fixture(file)).expect("issues") {
            let Some(reason) = i.close_reason.as_deref().filter(|_| i.status == "closed") else {
                continue;
            };
            let rules: BTreeSet<&str> = after
                .about(&i.id)
                .map(|f| f.rule)
                .filter(|r| *r != "cgr-08/shared-reason")
                .collect();
            let (code, text) = judge(reason, i.issue_type == "bug", &empty);
            assert_eq!(
                code,
                i32::from(!rules.is_empty()),
                "{file} {}\n{text}",
                i.id
            );
            for rule in &rules {
                assert!(text.contains(rule), "{file} {}: {rule}\n{text}", i.id);
            }
            if rules.is_empty() {
                passed += 1
            } else {
                failed += 1
            }
        }
    }
    assert!(
        passed >= 4 && failed >= 1,
        "{passed} passed, {failed} failed"
    );

    // A short path is the mistake the preflight exists for; the full path passes for a task but not for a bug.
    let (code, text) = judge("See BD-554/BATH.md; all 20 tests passed.", false, &honest);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("cites nothing CGR-08 reads"), "{text}");
    let full = "See docs/delivery/BD-554/BATH.md; all 20 tests passed.";
    assert_eq!(judge(full, false, &honest).0, 0);
    let (code, text) = judge(full, true, &honest);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("cgr-08/bug-no-citation"), "{text}");
    let tested = "Fixed; crates/fchem-formula/tests/parse.rs::leading_zero_refuses passes.";
    assert_eq!(judge(tested, true, &honest).0, 0);

    // Another bead's reason is refused before it is reused.
    let reused = parse_issues(&fixture("cgr08_issues_honest.jsonl"))
        .expect("issues")
        .into_iter()
        .find_map(|i| i.close_reason)
        .expect("a closed bead");
    let (code, text) = judge(&reused, false, &honest);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("cgr-08/shared-reason"), "{text}");
}

mod null_support;

#[test]
fn fw60_null_closures() {
    let original = fixture("cgr08_issues_honest.jsonl");
    let expected = parse_issues(&original).expect("honest closures");
    let counts = run("cgr08_issues_honest.jsonl").counts_json();
    let disp = parse_dispositions(&fixture("cgr08_dispositions.json")).expect("dispositions");
    let g = gates();
    let swapped = original.replacen(
        r#""id": "fx-001", "title": "fixture bead""#,
        r#""title": "fixture bead", "id": "fx-001""#,
        1,
    );
    assert_ne!(original, swapped);
    null_support::check(
        "G-VV-CGR-08",
        include_bytes!("cgr_08.rs"),
        &original,
        |i| null_support::json(if i % 2 == 0 { &original } else { &swapped }, i),
        |text| {
            let Ok(issues) = parse_issues(text) else {
                return false;
            };
            let v = check_closures(&ClosureInput {
                issues: &issues,
                dispositions: Some(&disp),
                dispositions_digest: None,
                gates: &g,
                published_counts: Some(&counts),
            });
            issues == expected && v.is_ok() && v.counts_json() == counts
        },
    );
}

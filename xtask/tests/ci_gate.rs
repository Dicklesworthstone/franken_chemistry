//! BD-027.01, .02, .05, .06: one lane of `cargo xtask ci` end to end on planted trees (plan §46.1, §47.5, §47.6,
//! §48.10 CGR-06, §56.0).
//!
//! Each test builds a scratch workspace (the repository's `.cargo/config.toml`, an arm suite
//! `xtask/tests/fixture_arms.rs`) and runs `run_lane` with planted `/bin/sh` stand-ins for the xtask binary and for
//! `cargo` (which reports the arms' libtest lines). Planted: a failing check is named and the lane exits 1; a check that
//! cannot start fails, never skips; a MISSING check fails naming its owner; a planted arm that did not catch its plant,
//! an honest arm that did not run and an `#[ignore]`d arm each fail; a `.github/workflows/` file fails; an rch refusal
//! is `Unavailable` (exit 3, never green). Honest: the same lanes with passing checks and arms exit 0. Every log line
//! passes `check-log`'s reader and shows each arm's direction and verdict.
//!
//! Green does NOT prove anything about the real checks (their own suites do), or that a real candidate's run is green
//! (BD-027.07).

mod ci_support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use ci_support::{assert_report_lines, fake_cargo, lane, repo_root, scratch, script};
use xtask::ci::aggregate::Outcome;
use xtask::ci::lanes::Lane;
use xtask::ci::registry::{Arm, Dirs, Entry, Kind};
use xtask::ci::run::run_lane;
use xtask::ci::workflows;

const P: Arm = Arm {
    package: "xtask",
    target: "fixture_arms",
    test: "planted_defect_is_caught",
    dirs: Dirs::Planted,
};
const H: Arm = Arm {
    package: "xtask",
    target: "fixture_arms",
    test: "honest_control_passes",
    dirs: Dirs::Honest,
};

const fn check(name: &'static str, args: &'static [&'static str]) -> Entry {
    Entry {
        name,
        lane: Lane::Merge,
        kind: Kind::Xtask(args),
        bead: "BD-027.01",
        ids: "fixture",
        timeout_s: 60,
        arms: &[P, H],
    }
}

const PASSING: Entry = check("planted-pass", &["pass"]);
const FAILING: Entry = check("planted-fail", &["fail"]);
const MISSING: Entry = Entry {
    name: "planted-missing",
    lane: Lane::Merge,
    kind: Kind::Missing { owner: "BD-999" },
    bead: "BD-999",
    ids: "fixture",
    timeout_s: 1,
    arms: &[],
};
const NO_GHA: Entry = Entry {
    name: "no-github-actions",
    lane: Lane::Merge,
    kind: Kind::NoGithubActions,
    bead: "BD-027",
    ids: "§47.6 rule 1",
    timeout_s: 60,
    arms: &[P, H],
};

const ARMS: &str =
    "#[test]\nfn planted_defect_is_caught() {}\n\n#[test]\nfn honest_control_passes() {}\n";

/// A scratch workspace: the repository's `.cargo/config.toml` and the arm suite.
fn workspace(name: &str, arms: &str) -> PathBuf {
    let root = scratch(name);
    std::fs::create_dir_all(root.join(".cargo")).unwrap();
    std::fs::copy(
        repo_root().join(".cargo/config.toml"),
        root.join(".cargo/config.toml"),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("xtask/tests")).unwrap();
    std::fs::write(root.join("xtask/tests/fixture_arms.rs"), arms).unwrap();
    root
}

/// A stand-in xtask: `pass` exits 0, `fail` prints a finding and exits 1, `rch` prints the shim's refusal, `sleep`
/// outlives any lane here. It lives in `<dir>/bin/` (`<dir>/xtask/` is the arm suite's package directory).
fn fake_xtask(dir: &Path) -> PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).expect("bin dir");
    script(
        &bin,
        "xtask",
        "case \"$1\" in\n  pass) echo \"PASS planted\"; exit 0;;\n  fail) echo \"finding: planted defect\" >&2; exit 1;;\n  \
         rch) echo \"[RCH] remote required; refusing local fallback (planted)\" >&2; exit 103;;\n  sleep) sleep 60;;\nesac\n\
         exit 2",
    )
}

fn arms_ok(dir: &Path) -> PathBuf {
    fake_cargo(dir, "cargo", &[(P.test, "ok"), (H.test, "ok")], 0)
}

/// fc-bd-001-9oq0o: the other threads start children all the time, as the other tests of a program do.
#[test]
fn a_new_stand_in_starts_while_other_threads_start_children() {
    struct Stop<'a>(&'a AtomicBool);
    impl Drop for Stop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let dir = scratch("busy");
    let child = script(&dir, "child", "exit 0");
    // A long file is open for longer.
    let body = format!("exit 0\n{}", "#".repeat(1 << 18));
    let stop = AtomicBool::new(false);
    let refused = std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    assert!(Command::new(&child).status().expect("a child").success());
                }
            });
        }
        let _stop = Stop(&stop);
        let new = (0..100).map(|n| script(&dir, &format!("stand-in-{n}"), &body));
        new.filter_map(|program| Command::new(program).status().err())
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
    });
    assert!(refused.is_empty(), "{} of 100: {refused:?}", refused.len());
}

#[test]
fn a_failing_check_is_named_and_the_lane_exits_1() {
    let root = workspace("failing", ARMS);
    let (xtask, cargo) = (fake_xtask(&root), arms_ok(&root));
    let cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[PASSING, FAILING, MISSING],
        &xtask,
        &cargo,
        &root.join("sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    assert_eq!(
        report.failed().into_iter().collect::<Vec<_>>(),
        ["planted-fail", "planted-missing"]
    );
    let by = |n: &str| report.judged.iter().find(|j| j.entry.name == n).unwrap();
    assert_eq!(by("planted-pass").outcome, Outcome::Pass);
    assert_eq!(by("planted-fail").outcome, Outcome::Fail { code: 1 });
    assert!(
        by("planted-fail")
            .result
            .stderr
            .contains("finding: planted defect")
    );
    assert_eq!(
        by("planted-missing").outcome,
        Outcome::Missing {
            owner: "BD-999".into()
        }
    );
    assert!(by("planted-missing").cause.contains("owner BD-999"));
    assert_report_lines(&report);
    let lane_line = report.lines.last().unwrap();
    assert!(
        lane_line.contains("\"failed\":[\"planted-fail\",\"planted-missing\"]"),
        "{lane_line}"
    );
    // Each arm and direction is a line of its own: the log shows the plant failing and the control passing.
    for dir in ["planted", "honest"] {
        let stage = format!(
            "ci/planted-pass/fixture_arms::{}/{dir}",
            if dir == "planted" { P.test } else { H.test }
        );
        assert!(
            report
                .lines
                .iter()
                .any(|l| l.contains(&format!("\"stage\":\"{stage}\""))
                    && l.contains("\"outcome\":\"PASS\"")),
            "no PASS line for {stage}"
        );
    }
}

#[test]
fn passing_checks_with_live_arms_pass_the_lane() {
    let root = workspace("passing", ARMS);
    let (xtask, cargo) = (fake_xtask(&root), arms_ok(&root));
    let cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[PASSING, NO_GHA],
        &xtask,
        &cargo,
        &root.join("sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 0, "{:?}", report.judged);
    assert!(report.failed().is_empty());
    assert_report_lines(&report);
}

#[test]
fn a_check_that_cannot_start_fails_and_is_never_skipped() {
    let root = workspace("cannot-start", ARMS);
    let cargo = arms_ok(&root);
    let cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[PASSING],
        &root.join("no-such-xtask"),
        &cargo,
        &root.join("sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    assert!(
        matches!(report.judged[0].outcome, Outcome::CannotStart(_)),
        "{:?}",
        report.judged[0].outcome
    );
    assert_report_lines(&report);
    assert!(
        report
            .lines
            .iter()
            .any(|l| l.contains("\"stage\":\"ci/planted-pass\"")
                && l.contains("\"outcome\":\"FAIL\""))
    );
}

#[test]
fn an_arm_that_misses_its_plant_or_does_not_run_fails_its_check() {
    let root = workspace("arm-failed", ARMS);
    let xtask = fake_xtask(&root);
    let cargo = fake_cargo(&root, "cargo", &[(P.test, "FAILED")], 101);
    let cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[PASSING],
        &xtask,
        &cargo,
        &root.join("sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    let j = &report.judged[0];
    assert_eq!(
        j.result.outcome,
        Outcome::Pass,
        "the check's own run passed"
    );
    assert!(
        j.cause.contains("plant not detected")
            && j.cause.contains("honest_control_passes: did not run"),
        "{}",
        j.cause
    );
    assert_eq!(j.arms.counts(), (0, 1, 0, 1));
}

#[test]
fn incomplete_arm_runs_cannot_certify_a_check_from_partial_output() {
    // The reports never change. Only the way the reporting process ends varies.
    for (name, end, exit, expected) in [
        ("finished", "exit 0", 0, "PASS"),
        (
            "sibling",
            "echo 'test another ... FAILED'; exit 101",
            1,
            "PASS",
        ),
        (
            "panic",
            "echo 'thread main panicked at fixture.rs:1:1' >&2; exit 101",
            1,
            "FAIL",
        ),
        (
            "disk",
            "echo '[RCH] remote worker stopped [RCH-E330]: remote_build_disk_budget_exceeded: admission' >&2; exit 120",
            3,
            "Unavailable",
        ),
    ] {
        let root = workspace(name, ARMS);
        let cargo = script(
            &root,
            "cargo",
            &format!(
                "echo 'test {} ... ok'\necho 'test {} ... ok'\n{end}",
                P.test, H.test
            ),
        );
        let report = run_lane(&lane(
            Lane::Merge,
            &root,
            &root,
            &[PASSING],
            &fake_xtask(&root),
            &cargo,
            &root.join("sbh"),
        ));
        assert_report_lines(&report);
        let judged = &report.judged[0];
        assert_eq!(judged.result.outcome, Outcome::Pass);
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(judged.outcome.log_outcome(), expected, "{name}");
        let lane_status = match exit {
            0 => "PASS",
            3 => "Unavailable",
            _ => "FAIL",
        };
        let status = format!("\"outcome\":\"{lane_status}\"");
        assert!(report.lines.last().unwrap().contains(&status), "{name}");
        let suites: Vec<_> = report
            .lines
            .iter()
            .filter(|line| line.contains("ci/merge/arms/xtask"))
            .collect();
        assert_eq!(suites.len(), 1, "{name}");
        assert!(suites[0].contains(&status), "{name}");
        let mut failed_tests = r#""failed_tests":[]"#;
        if name == "sibling" {
            assert!(report.failed().contains("arms:xtask"));
            failed_tests = r#""failed_tests":["another"]"#;
        }
        assert!(suites[0].contains(failed_tests), "{name}: {}", suites[0]);
        let credit = usize::from(expected == "PASS");
        assert_eq!(judged.arms.counts(), (credit, 1, credit, 1), "{name}");
        let arms: Vec<_> = report
            .lines
            .iter()
            .filter(|line| line.contains("ci/planted-pass/fixture_arms::"))
            .collect();
        assert_eq!(arms.len(), 2, "{name}");
        for line in arms {
            assert!(
                line.contains(&format!("\"outcome\":\"{expected}\"")),
                "{name} {line}"
            );
        }
    }
}

#[test]
fn web_gates_require_all_four_rejections_and_the_clean_candidate() {
    use xtask::journey::run_log::{RunLine, git_rev};

    let revision = "a".repeat(40);
    let detail = format!(
        r#"{{"exit_code":0,"caught":4,"expected":4,"site_digest":"b3:{}","exit_codes":{{"baseline":0,"claims":1,"language":1,"priority":1,"module":1}}}}"#,
        "b".repeat(64)
    );
    let clean = RunLine::check("BD-001", "FW-68.01/web-gates", std::time::Instant::now())
        .input("fixture", format!("b3:{}", "c".repeat(64)))
        .outcome("PASS")
        .extra("detail", detail)
        .render()
        .unwrap()
        .replace(
            &format!("\"git_rev\":\"{}\"", git_rev()),
            &format!("\"git_rev\":\"{revision}\""),
        );
    let entry = Entry {
        name: "web-gates",
        kind: Kind::WebGates,
        ..PASSING
    };
    // The child exits zero even on the planted records. The lane must verify its evidence.
    for (case, row, exit) in [
        ("clean", clean.clone(), 0),
        ("empty", String::new(), 1),
        ("duplicate", format!("{clean}\n{clean}"), 1),
        ("stale", clean.replace(&revision, &"d".repeat(40)), 1),
        (
            "bad-baseline",
            clean.replace("\"baseline\":0", "\"baseline\":1"),
            1,
        ),
        ("missing-gate", clean.replace("\"priority\":1,", ""), 1),
        (
            "missed-plant",
            clean.replace("\"module\":1", "\"module\":0"),
            1,
        ),
    ] {
        let root = workspace(&format!("site-{case}"), ARMS);
        let out = root.join("candidate output");
        let site = out.join("web/out");
        std::fs::create_dir_all(&site).unwrap();
        std::fs::write(site.join("record"), row).unwrap();
        let tools = root.join("planning/tools");
        std::fs::create_dir_all(&tools).unwrap();
        std::fs::write(
            tools.join("check_web_gates.py"),
            "import sys, pathlib\nassert sys.argv[1:3] == ['--emit-log', '--site']\nprint((pathlib.Path(sys.argv[3]) / 'record').read_text())\n",
        ).unwrap();
        let mut cfg = lane(
            Lane::Merge,
            &root,
            &out,
            &[entry],
            &fake_xtask(&root),
            &arms_ok(&root),
            &root.join("sbh"),
        );
        cfg.git_rev = Some(revision.clone());
        let report = run_lane(&cfg);
        assert_report_lines(&report);
        assert_eq!(report.exit, exit, "{case}: {:?}", report.judged);
        assert_eq!(report.judged[0].outcome.is_failure(), exit != 0, "{case}");
        assert_eq!(report.lines.contains(&clean), exit == 0, "{case}");
    }
}

#[test]
fn an_ignored_arm_fails_the_registry_step() {
    let root = workspace(
        "arm-ignored",
        "#[test]\n#[ignore]\nfn planted_defect_is_caught() {}\n\n#[test]\nfn honest_control_passes() {}\n",
    );
    let (xtask, cargo) = (fake_xtask(&root), arms_ok(&root));
    let cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[PASSING],
        &xtask,
        &cargo,
        &root.join("sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    let registry = report.steps.iter().find(|s| s.name == "registry").unwrap();
    assert!(
        registry.stderr.contains("is #[ignore]d (CGR-06)"),
        "{}",
        registry.stderr
    );
}

#[test]
fn no_github_actions_arm_a_workflow_file_fails() {
    let root = workspace("gha-planted", ARMS);
    std::fs::create_dir_all(root.join(".github/workflows")).unwrap();
    std::fs::write(root.join(".github/workflows/ci.yml"), "on: push\n").unwrap();
    let out = workflows::check(&root);
    assert_eq!(out.code, 1);
    assert!(
        out.stderr.contains(".github/workflows/ci.yml"),
        "{}",
        out.stderr
    );
    let (xtask, cargo) = (fake_xtask(&root), arms_ok(&root));
    let report = run_lane(&lane(
        Lane::Merge,
        &root,
        &root,
        &[NO_GHA],
        &xtask,
        &cargo,
        &root.join("sbh"),
    ));
    assert_eq!(report.exit, 1);
    assert_eq!(
        report.failed().into_iter().collect::<Vec<_>>(),
        ["no-github-actions"]
    );
}

#[test]
fn no_github_actions_arm_no_workflow_passes() {
    let root = workspace("gha-honest", ARMS);
    std::fs::create_dir_all(root.join(".github")).unwrap();
    std::fs::write(root.join(".github/CODEOWNERS"), "* owner\n").unwrap();
    assert_eq!(workflows::check(&root).code, 0);
    assert_eq!(
        workflows::check(&repo_root()).code,
        0,
        "this repository has no GitHub Actions workflow"
    );
}

#[test]
fn an_rch_refusal_is_unavailable_and_the_lane_is_blocked_not_green() {
    let root = workspace("rch", ARMS);
    let (xtask, cargo) = (fake_xtask(&root), arms_ok(&root));
    let report = run_lane(&lane(
        Lane::Merge,
        &root,
        &root,
        &[check("planted-rch", &["rch"])],
        &xtask,
        &cargo,
        &root.join("sbh"),
    ));
    assert_eq!(report.exit, 3);
    assert!(matches!(report.judged[0].outcome, Outcome::Unavailable(_)));
    assert_report_lines(&report);
    assert!(report.failed().is_empty());
    assert!(
        report
            .lines
            .last()
            .unwrap()
            .contains("\"outcome\":\"Unavailable\"")
    );
}

#[test]
fn ci_cli_refuses_bad_lanes_jobs_timeouts_and_unknown_checks() {
    let cli = |args: &[&str]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = xtask::run_cli(args.iter().copied(), &mut out, &mut err);
        (
            code,
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )
    };
    for args in [
        &["ci", "--lane", "hourly"][..],
        &["ci", "--jobs", "9"],
        &["ci", "--jobs", "0"],
        &["ci", "--lane-timeout", "3601"],
        &["ci", "--only", "no-such-check"],
        &["ci", "--bogus"],
    ] {
        let (code, _, err) = cli(args);
        assert_eq!(code, 2, "{args:?}: {err}");
    }
    let (code, out, _) = cli(&["ci", "--lane", "weekly", "--list"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("upstream-audit")
            && out.contains("check-stack-lock-integrity")
            && !out.contains("MISSING"),
        "{out}"
    );
    let (code, out, _) = cli(&["ci", "--lane", "nightly", "--list"]);
    assert_eq!(code, 0);
    assert!(
        out.contains("cancel-storm-and-worker-batteries") && out.contains("MISSING (owner BD-183)"),
        "{out}"
    );
    let (code, out, _) = cli(&["ci", "--list"]);
    assert_eq!(code, 0);
    for name in [
        "check-substrate",
        "check-color",
        "journeys",
        "check-stack-lock",
        "check-licenses",
        "check-journey-coverage",
        "plan-check",
        "plan-schedule",
    ] {
        assert!(out.contains(name), "{name} not listed:\n{out}");
    }
}

//! BD-027.03: the lanes of `cargo xtask ci` under RULE 1.1 (plan §46.5, §47.5; RULE 1.1).
//!
//! What each lane selects (merge: every per-merge check and the journeys; nightly: the batteries; weekly: the upstream
//! audit), the 3600 s cap (a longer lane is refused: split it), the shared lane deadline that stops a check and names
//! the lane, the `.cargo/config.toml` thread caps a lane requires, and the heavy-lane disk preflight
//! (`sbh check --need 20G`): a failing preflight starts nothing and fails every check of the lane. Planted processes
//! are `/bin/sh` stand-ins.
//!
//! Green does NOT prove that a check stays inside 16 GiB (memory is the rch worker's), or that a real nightly lane
//! fits in 3600 s.

mod ci_support;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use ci_support::{fake_cargo, lane, repo_root, scratch, script};
use xtask::ci::aggregate::Outcome;
use xtask::ci::lanes::{self, Lane};
use xtask::ci::registry::{self, Arm, Dirs, Entry, Kind, REGISTRY};
use xtask::ci::run::run_lane;

#[test]
fn remote_log_is_the_saved_log_even_when_the_check_fails() {
    let out = scratch("emit-log");
    let target = out.join("lane.jsonl");
    let entry = *REGISTRY
        .iter()
        .find(|e| e.name == "check-stack-lock")
        .unwrap();
    let cargo = fake_cargo(&out, "cargo", &ci_support::all_ok(&[entry]), 0);
    let child = std::process::Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(repo_root())
        .env_remove("FCHEM_MERGE_BASE")
        .args([
            "ci",
            "--lane",
            "merge",
            "--only",
            "check-stack-lock",
            "--emit-log",
            "--out-root",
        ])
        .arg(&out)
        .arg("--log")
        .arg(&target)
        .arg("--cargo")
        .arg(cargo)
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(1), "{child:?}");
    let stdout = String::from_utf8(child.stdout).unwrap();
    let disk = std::fs::read_to_string(target).unwrap();
    assert!(!disk.is_empty());
    assert_eq!(stdout.matches(&disk).count(), 1, "{stdout}");
    let hash = xtask::journey::b3::digest(disk.as_bytes());
    assert!(stdout.contains(&format!(
        "lines {} blake3 {}",
        disk.lines().count(),
        &hash[3..]
    )));
    ci_support::assert_lines_validate(&disk.lines().map(str::to_owned).collect::<Vec<_>>());
}

#[test]
fn merge_never_runs_an_unbound_stack_comparison() {
    let root = repo_root();
    let out = scratch("stack-revisions");
    let entry = *REGISTRY
        .iter()
        .find(|e| e.name == "check-stack-lock")
        .unwrap();
    let cargo = fake_cargo(&out, "cargo", &ci_support::all_ok(&[entry]), 0);
    let mut cfg = lane(
        Lane::Merge,
        &root,
        &out,
        &[entry],
        std::path::Path::new(env!("CARGO_BIN_EXE_xtask")),
        &cargo,
        &out.join("unused"),
    );
    cfg.git_rev = None;
    let report = run_lane(&cfg);
    assert_eq!(report.judged.len(), 1);
    let text = report.judged[0].result.tail(20);
    assert_eq!(report.exit, 1, "{text}");
    assert!(text.contains("distinct full FCHEM_MERGE_BASE"), "{text}");
    ci_support::assert_lines_validate(&report.lines);
}

/// Plant: the lane at 1b94d7bc handed `check-stack-lock` its shared metadata. A comparison between revisions refuses
/// that (`g_sub_03_stack_lock` holds the refusal), so the check stopped before it compared anything.
#[test]
fn the_stack_comparison_resolves_live_while_other_checks_share_metadata() {
    let root = workspace("live-stack-metadata");
    std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
    let cargo = script(
        &root,
        "cargo",
        "if [ \"$1\" = metadata ]; then\n\
         echo '{\"packages\":[],\"workspace_members\":[],\"workspace_root\":\"/w\",\"resolve\":null}'\n\
         exit 0\nfi\n\
         echo 'test planted_defect_is_caught ... ok'\n\
         echo 'test honest_control_passes ... ok'",
    );
    let echo = script(&root, "fake-xtask", "echo \"args: $*\"");
    let check = |name: &'static str, kind| Entry {
        kind,
        ..battery(Lane::Merge, name)
    };
    let entries = [
        check("check-stack-lock", Kind::Xtask(&["check-stack-lock"])),
        check("check-substrate", Kind::Xtask(&["check-substrate"])),
    ];
    let mut cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &entries,
        &echo,
        &cargo,
        &root.join("unused"),
    );
    let rev = "c".repeat(40);
    cfg.git_rev = Some(rev.clone());
    let report = run_lane(&cfg);
    let args = |name: &str| {
        let judged = report.judged.iter().find(|j| j.entry.name == name).unwrap();
        judged.result.tail(20)
    };
    let (stack, substrate) = (args("check-stack-lock"), args("check-substrate"));
    assert!(substrate.contains("--metadata main="), "{substrate}");
    assert!(stack.contains(&format!("--git-rev {rev}")), "{stack}");
    assert!(!stack.contains("--metadata"), "{stack}");
    ci_support::assert_report_lines(&report);
}

#[test]
fn merge_compares_gate_records_to_the_requested_revision_even_when_arms_pass() {
    let root = repo_root();
    let out = scratch("gate-revisions");
    let entry = *REGISTRY.iter().find(|e| e.name == "check-gates").unwrap();
    // Only the independent arm reports are fixtures. Execute the real child check.
    let cargo = fake_cargo(&out, "cargo", &ci_support::all_ok(&[entry]), 0);
    let mut cfg = lane(
        Lane::Merge,
        &root,
        &out,
        &[entry],
        std::path::Path::new(env!("CARGO_BIN_EXE_xtask")),
        &cargo,
        &out.join("unused"),
    );
    let raw = std::fs::read_to_string(root.join("fchem-claims.json")).unwrap();
    let registry = xtask::json::parse_json_strict(&raw).unwrap();
    let records = registry.as_object().unwrap()["gate_evidence"]
        .as_object()
        .unwrap();
    let recorded = records["G-RUNG-01"].as_object().unwrap()["commit"]
        .as_str()
        .unwrap();
    let stale = "a".repeat(40);
    assert_ne!(recorded, stale);
    // A different SHA alone does not make a receipt stale. A Git-free export can
    // reuse matching inputs, and a checkout cannot resolve this invented SHA.
    // Require an exact commit for the planted mismatch only. Keep the registered
    // policy for the positive control and for a missing target.
    assert_eq!(entry.kind, Kind::Xtask(&["check-gates"]));
    for (rev, exit, message) in [
        (
            Some(recorded),
            0,
            format!("target={recorded} met=29 pending=0"),
        ),
        (
            Some(stale.as_str()),
            1,
            format!("target={stale} met=0 pending=29"),
        ),
        (None, 1, "--target-rev `unrecorded`".to_owned()),
    ] {
        cfg.registry[0].kind = if rev == Some(stale.as_str()) {
            Kind::Xtask(&["check-gates", "--require-exact-commit"])
        } else {
            entry.kind
        };
        cfg.git_rev = rev.map(str::to_owned);
        let report = run_lane(&cfg);
        assert_eq!(report.judged.len(), 1);
        let check = &report.judged[0];
        assert_eq!(check.arms.counts(), (3, 3, 4, 4));
        let text = check.result.tail(20);
        assert!(text.contains(&message), "{text}");
        assert_eq!(report.exit, exit, "{text}");
        if rev == Some(stale.as_str()) {
            assert!(text.contains("historical met=29 pending=0"), "{text}");
            assert!(text.contains("g-rung-01-false-pass"), "{text}");
        }
        ci_support::assert_lines_validate(&report.lines);
    }
}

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

fn battery(lane: Lane, name: &'static str) -> Entry {
    Entry {
        name,
        lane,
        kind: Kind::Battery {
            package: "xtask",
            tests: &["fixture_arms"],
        },
        bead: "BD-027.03",
        ids: "fixture",
        timeout_s: 600,
        arms: &[P, H],
    }
}

fn workspace(name: &str) -> PathBuf {
    let root = scratch(name);
    std::fs::create_dir_all(root.join(".cargo")).unwrap();
    std::fs::copy(
        repo_root().join(".cargo/config.toml"),
        root.join(".cargo/config.toml"),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("xtask/tests")).unwrap();
    std::fs::write(
        root.join("xtask/tests/fixture_arms.rs"),
        "#[test]\nfn planted_defect_is_caught() {}\n\n#[test]\nfn honest_control_passes() {}\n",
    )
    .unwrap();
    root
}

#[test]
fn each_lane_selects_its_checks() {
    let names = |lane| {
        registry::lane_entries(REGISTRY, lane)
            .iter()
            .map(|e| e.name)
            .collect::<Vec<_>>()
    };
    let merge = names(Lane::Merge);
    for n in [
        "check-schedule",
        "check-substrate",
        "check-color",
        "journeys",
        "no-github-actions",
        "check-stack-lock",
        "plan-check",
        "plan-schedule",
    ] {
        assert!(merge.contains(&n), "merge lane lacks {n}");
    }
    assert!(!merge.contains(&"envelope-battery") && !merge.contains(&"upstream-audit"));
    let nightly = names(Lane::Nightly);
    assert!(
        nightly.contains(&"envelope-battery") && nightly.contains(&"lab-battery"),
        "{nightly:?}"
    );
    assert!(!nightly.contains(&"check-color"));
    assert_eq!(
        names(Lane::Weekly),
        ["upstream-audit", "check-stack-lock-integrity"]
    );
    assert!(!Lane::Merge.heavy() && Lane::Nightly.heavy() && Lane::Weekly.heavy());
}

#[test]
fn a_lane_longer_than_3600_s_is_refused() {
    assert_eq!(lanes::lane_timeout(3600), Ok(Duration::from_secs(3600)));
    assert!(
        lanes::lane_timeout(3601)
            .unwrap_err()
            .contains("split the lane")
    );
    assert!(lanes::lane_timeout(0).is_err());
}

#[test]
fn children_run_under_the_thread_caps_and_the_candidate_rev() {
    let env = lanes::child_env(Some("0123456789abcdef"));
    let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    assert_eq!(get("RUST_TEST_THREADS"), Some("8"));
    assert_eq!(get("RAYON_NUM_THREADS"), Some("8"));
    assert_eq!(get("CARGO_PROFILE_DEV_DEBUG"), Some("0"));
    assert_eq!(get("CARGO_PROFILE_TEST_DEBUG"), Some("0"));
    assert_eq!(get("FCHEM_GIT_REV"), Some("0123456789abcdef"));
    for forwarded in [
        "FCHEM_GIT_REV",
        "CARGO_PROFILE_DEV_DEBUG",
        "CARGO_PROFILE_TEST_DEBUG",
    ] {
        assert!(
            get("RCH_ENV_ALLOWLIST").is_some_and(|v| v.split(',').any(|n| n == forwarded)),
            "RCH_ENV_ALLOWLIST missing {forwarded}"
        );
    }
}

#[test]
fn the_config_check_requires_jobs_8_and_both_thread_caps() {
    let real = std::fs::read_to_string(repo_root().join(".cargo/config.toml")).unwrap();
    assert_eq!(lanes::check_config_text(&real), Vec::<String>::new());
    assert!(
        real.lines().any(|line| line == "jobs = 8"),
        "shipped §46.5 default"
    );
    for jobs in [1, 2, 4, 8] {
        let valid = real.replace("jobs = 8", &format!("jobs = {jobs}"));
        assert_eq!(
            lanes::check_config_text(&valid),
            Vec::<String>::new(),
            "jobs = {jobs} must pass"
        );
    }
    for bad in ["jobs = 0", "jobs = 9", "jobs = 16"] {
        let planted = real.replace("jobs = 8", bad);
        assert!(
            !lanes::check_config_text(&planted).is_empty(),
            "{bad} must fail"
        );
    }
    let planted: String = real
        .lines()
        .filter(|l| !l.contains("RUST_TEST_THREADS"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(
        !lanes::check_config_text(&planted).is_empty(),
        "a missing RUST_TEST_THREADS must fail"
    );
}

#[test]
fn the_lane_deadline_stops_a_check_and_names_the_lane() {
    let root = workspace("lane-deadline");
    let sleeper = script(&root, "cargo", "sleep 60");
    let mut cfg = lane(
        Lane::Merge,
        &root,
        &root,
        &[battery(Lane::Merge, "planted-slow")],
        &root.join("x"),
        &sleeper,
        &root.join("sbh"),
    );
    cfg.lane_timeout = Duration::from_secs(2);
    let t = Instant::now();
    let report = run_lane(&cfg);
    assert!(
        t.elapsed() < Duration::from_secs(30),
        "the lane outlived its deadline: {:?}",
        t.elapsed()
    );
    assert_eq!(report.exit, 1);
    assert_eq!(
        report.judged[0].outcome,
        Outcome::TimedOut("lane `merge` timeout 2 s".into())
    );
    assert!(report.log_errors.is_empty(), "{:?}", report.log_errors);
}

#[test]
fn a_failing_disk_preflight_starts_nothing_on_a_heavy_lane() {
    let root = workspace("sbh-fail");
    let cargo = fake_cargo(&root, "cargo", &[(P.test, "ok"), (H.test, "ok")], 0);
    let sbh = script(
        &root,
        "sbh",
        &format!("echo \"$@\" > {}\nexit 1", root.join("sbh.args").display()),
    );
    let report = run_lane(&lane(
        Lane::Nightly,
        &root,
        &root,
        &[battery(Lane::Nightly, "planted-battery")],
        &root.join("x"),
        &cargo,
        &sbh,
    ));
    assert_eq!(report.exit, 1);
    let args = std::fs::read_to_string(root.join("sbh.args")).unwrap();
    assert_eq!(args.trim(), format!("check --need 20G {}", root.display()));
    assert!(report.failed().contains("sbh-preflight"));
    assert!(
        matches!(&report.judged[0].outcome, Outcome::CannotStart(w) if w.contains("did not start"))
    );
}

#[test]
fn a_passing_disk_preflight_runs_the_heavy_lane() {
    let root = workspace("sbh-pass");
    let cargo = fake_cargo(&root, "cargo", &[(P.test, "ok"), (H.test, "ok")], 0);
    let sbh = script(&root, "sbh", "exit 0");
    let report = run_lane(&lane(
        Lane::Nightly,
        &root,
        &root,
        &[battery(Lane::Nightly, "planted-battery")],
        &root.join("x"),
        &cargo,
        &sbh,
    ));
    assert_eq!(
        report.exit, 0,
        "{:?} {:?} {:?}",
        report.steps, report.judged, report.log_errors
    );
    // A battery's own run carries its arms.
    assert_eq!(report.judged[0].arms.counts(), (1, 1, 1, 1));
    // The merge lane needs no preflight.
    let merge = run_lane(&lane(
        Lane::Merge,
        &root,
        &root,
        &[battery(Lane::Merge, "planted-battery")],
        &root.join("x"),
        &cargo,
        &root.join("no-sbh"),
    ));
    assert_eq!(merge.exit, 0);
    assert!(merge.steps.iter().all(|s| s.name != "sbh-preflight"));
}

#![forbid(unsafe_code)]
//! G-SUB-07 (PD-252) integration tests and real CLI gate arms (BD-021.01–BD-021.07).
//!
//! Every planted arm MUST fail naming its rule; every honest control MUST pass. No test is
//! `#[ignore]`d (CGR-06).
//!
//! What green does NOT prove:
//! - Passing these tests does NOT wire CI (BD-027), implement `fchem doctor`'s 80 % warning
//!   surface (BD-111), enforce the 14-day `crates_exercised` freeze (G-SUB-06; BD-068), perform
//!   the operator's KILL-SUB-04 architecture review, or calibrate R1's TARGET ranges at M1 (§44.4).
//! - Fixture tests use static budgets, metrics, and merge deltas under `xtask/tests/fixtures/loc/`
//!   plus ephemeral temp fixture directories under `CARGO_TARGET_TMPDIR` so they never mutate the
//!   real repository.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::check_scope::ScopeRuleKind;
use xtask::json::{JsonValue, parse_json};
use xtask::loc::thresholds::{LocRuleKind, validate_kill_sub_04_json};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("loc")
        .join(name)
}

fn run_xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("failed to execute xtask binary")
}

#[test]
fn g_sub_07_arm1_ceiling_feature_overrun_fails_and_net_negative_refactor_passes() {
    let budget = fixture("budget_with_open_debt.toml");
    let metrics = fixture("metrics_at_ceiling.json");
    let planted_delta = fixture("delta_feature_growth.json");
    let honest_delta = fixture("delta_net_negative_refactor.json");

    // Planted: synthetic feature overrun at the ceiling blocks merge.
    let out_planted = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        planted_delta.to_str().unwrap(),
        "--eval-date",
        "2026-12-10",
        "--git-rev",
        "fixture-rev-arm1",
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "PD-252 plant not detected: ceiling feature overrun must exit 1; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(LocRuleKind::CeilingFeatureOverrun.code()),
        "planted ceiling overrun must name rule: {stderr}"
    );

    // Honest control: deletion or net-negative refactor at the ceiling passes.
    let out_honest = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        honest_delta.to_str().unwrap(),
        "--eval-date",
        "2026-12-10",
        "--git-rev",
        "fixture-rev-arm1",
        "--json",
    ]);
    assert!(
        out_honest.status.success(),
        "honest net-negative refactor at ceiling must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
    let parsed = parse_json(String::from_utf8_lossy(&out_honest.stdout).trim())
        .expect("JSON receipt must parse");
    let root = parsed.as_object().unwrap();
    assert_eq!(root["ok"], JsonValue::Bool(true));
    assert_eq!(root["eval_date_utc"].as_str(), Some("2026-12-10"));
    validate_kill_sub_04_json(&root["kill_sub_04"]).expect("KILL-SUB-04 satisfies §54.0 rule 7");
    // Missing build/test timing in metrics_at_ceiling.json must stay null, never 0.
    let crates = root["crates"].as_array().unwrap();
    let elem = crates
        .iter()
        .find(|c| c.as_object().unwrap()["name"].as_str() == Some("fchem-elements"))
        .unwrap()
        .as_object()
        .unwrap();
    assert_eq!(elem["build_time_ms"], JsonValue::Null);
    assert_eq!(elem["test_time_ms"], JsonValue::Null);
}

#[test]
fn g_sub_07_arm2_pd_252_debt_due_date_passes_on_due_date_and_fails_day_after() {
    let budget = fixture("budget_with_open_debt.toml"); // DEBT-001 due_date = 2026-12-15
    let metrics = fixture("metrics_with_headroom.json"); // LOC = 1500 < 3000 target_high
    let delta = fixture("delta_feature_growth.json");

    // Honest control: with budget headroom and fixed UTC date ON due_date (2026-12-15), feature growth passes.
    let out_on_due = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        delta.to_str().unwrap(),
        "--eval-date",
        "2026-12-15",
        "--git-rev",
        "fixture-rev-arm2",
    ]);
    assert!(
        out_on_due.status.success(),
        "honest feature growth ON due_date with headroom must pass; stderr={}",
        String::from_utf8_lossy(&out_on_due.stderr)
    );

    // Planted: day AFTER due_date (2026-12-16) with open debt MUST fail even with headroom (PD-252).
    let out_day_after = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        delta.to_str().unwrap(),
        "--eval-date",
        "2026-12-16",
        "--git-rev",
        "fixture-rev-arm2",
    ]);
    assert_eq!(
        out_day_after.status.code(),
        Some(1),
        "PD-252 plant not detected: feature growth day after due_date must fail; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_day_after.stdout),
        String::from_utf8_lossy(&out_day_after.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_day_after.stderr);
    assert!(
        stderr.contains(LocRuleKind::DebtOverdue.code()),
        "overdue debt plant must name rule: {stderr}"
    );
    assert!(stderr.contains("DEBT-001"));
}

#[test]
fn g_sub_07_arm3_pd_252_correctness_fix_at_ceiling_with_overdue_debt() {
    let budget = fixture("budget_with_overdue_and_new_fix_debt.toml");
    let metrics = fixture("metrics_at_ceiling.json"); // LOC = 3450 (ceiling)
    let planted_no_debt = fixture("delta_fix_no_debt.json");
    let honest_with_debt = fixture("delta_fix_with_debt.json");

    // Planted: positive-LOC correctness fix at ceiling with overdue DEBT-001 and NO record of its own -> fails.
    let out_planted = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        planted_no_debt.to_str().unwrap(),
        "--eval-date",
        "2026-12-20",
        "--git-rev",
        "fixture-rev-arm3",
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "PD-252 plant not detected: correctness fix at ceiling without own DEBT record must fail; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(LocRuleKind::FixMissingDebtRecord.code()),
        "missing fix debt record must name rule: {stderr}"
    );

    // Honest control: the SAME positive-LOC correctness fix at ceiling with overdue DEBT-001,
    // carrying its OWN valid DEBT-002 record -> MUST PASS (ADR-118; PD-252)!
    let out_honest = run_xtask(&[
        "loc",
        "--budget",
        budget.to_str().unwrap(),
        "--metrics",
        metrics.to_str().unwrap(),
        "--merge-deltas",
        honest_with_debt.to_str().unwrap(),
        "--eval-date",
        "2026-12-20",
        "--git-rev",
        "fixture-rev-arm3",
    ]);
    assert!(
        out_honest.status.success(),
        "ADR-118 violation: valid DEBT-recorded correctness fix at ceiling with overdue prior debt must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
}

#[test]
fn g_sub_07_arm4_scope_smuggled_module_family_fails_and_in_charter_passes() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("g_sub_07_arm4_scope_{}", std::process::id()));
    let budget = fixture("budget_with_open_debt.toml");

    // 1. Honest crate fixture: only in-charter modules (`exact`, `table`) + matching CONTRACT.md.
    let honest_ws = tmp.join("honest");
    let honest_src = honest_ws.join("crates/fchem-elements/src");
    std::fs::create_dir_all(&honest_src).unwrap();
    let honest_manifest = honest_ws.join("crates/fchem-elements/Cargo.toml");
    std::fs::write(
        &honest_manifest,
        "[package]\nname = \"fchem-elements\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        honest_ws.join("crates/fchem-elements/CONTRACT.md"),
        "# fchem-elements\n\n## Purpose and layer\n\nL0.\nJourney step served: J0-network.\nModule families: [codec, exact, molar_mass, refusal, table].\n",
    )
    .unwrap();
    std::fs::write(
        honest_src.join("lib.rs"),
        "pub mod exact;\npub mod table;\n",
    )
    .unwrap();
    std::fs::write(honest_src.join("exact.rs"), "pub fn zero() -> i64 { 0 }\n").unwrap();
    std::fs::write(
        honest_src.join("table.rs"),
        "pub fn count() -> usize { 118 }\n",
    )
    .unwrap();

    let honest_meta = tmp.join("honest_meta.json");
    std::fs::write(
        &honest_meta,
        format!(
            "{{\"workspace_root\":\"{}\",\"workspace_members\":[\"fchem-elements 0.1.0\"],\"packages\":[{{\"id\":\"fchem-elements 0.1.0\",\"name\":\"fchem-elements\",\"manifest_path\":\"{}\",\"dependencies\":[]}}],\"resolve\":null}}",
            honest_ws.display(),
            honest_manifest.display()
        ),
    )
    .unwrap();

    let out_honest = run_xtask(&[
        "check-scope",
        "--budget",
        budget.to_str().unwrap(),
        "--metadata",
        honest_meta.to_str().unwrap(),
    ]);
    assert!(
        out_honest.status.success(),
        "honest in-charter modules must pass check-scope; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );

    // 2. Planted crate fixture: smuggled `quantum_dft` module family outside charter.
    let planted_ws = tmp.join("planted");
    let planted_src = planted_ws.join("crates/fchem-elements/src");
    std::fs::create_dir_all(&planted_src).unwrap();
    let planted_manifest = planted_ws.join("crates/fchem-elements/Cargo.toml");
    std::fs::write(
        &planted_manifest,
        "[package]\nname = \"fchem-elements\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(
        planted_src.join("lib.rs"),
        "pub mod exact;\npub mod quantum_dft;\n",
    )
    .unwrap();
    std::fs::write(planted_src.join("exact.rs"), "pub fn zero() -> i64 { 0 }\n").unwrap();
    std::fs::write(
        planted_src.join("quantum_dft.rs"),
        "pub fn sneak_domain() -> f64 { 0.0 }\n",
    )
    .unwrap();

    let planted_meta = tmp.join("planted_meta.json");
    std::fs::write(
        &planted_meta,
        format!(
            "{{\"workspace_root\":\"{}\",\"workspace_members\":[\"fchem-elements 0.1.0\"],\"packages\":[{{\"id\":\"fchem-elements 0.1.0\",\"name\":\"fchem-elements\",\"manifest_path\":\"{}\",\"dependencies\":[]}}],\"resolve\":null}}",
            planted_ws.display(),
            planted_manifest.display()
        ),
    )
    .unwrap();

    let out_planted = run_xtask(&[
        "check-scope",
        "--budget",
        budget.to_str().unwrap(),
        "--metadata",
        planted_meta.to_str().unwrap(),
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "PD-252 plant not detected: smuggled module family must fail check-scope; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(ScopeRuleKind::SmuggledModuleFamily.code()),
        "smuggled module must name rule: {stderr}"
    );
    assert!(
        stderr.contains("src/quantum_dft.rs"),
        "smuggled module must print module path: {stderr}"
    );
}

#[test]
fn cli_loc_runs_on_real_workspace_and_writes_dated_receipt() {
    let root = repo_root();
    let receipt_path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("live_loc_receipt_{}.json", std::process::id()));
    let out = run_xtask(&[
        "loc",
        "--workspace-root",
        root.to_str().unwrap(),
        "--eval-date",
        "2026-11-30",
        "--no-git-churn",
        "--receipt",
        receipt_path.to_str().unwrap(),
        "--json",
    ]);
    assert!(
        out.status.success(),
        "live workspace `xtask loc` must pass; stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let receipt_text = std::fs::read_to_string(&receipt_path).expect("receipt file written");
    let parsed = parse_json(receipt_text.trim()).expect("receipt must be valid JSON");
    let obj = parsed.as_object().unwrap();
    assert_eq!(obj["ok"], JsonValue::Bool(true));
    assert_eq!(obj["eval_date_utc"].as_str(), Some("2026-11-30"));
    validate_kill_sub_04_json(&obj["kill_sub_04"])
        .expect("live KILL-SUB-04 satisfies §54.0 rule 7");
    let crates = obj["crates"].as_array().unwrap();
    // The 36 rows of §44.2 plus fchem-xcheck, admitted by owner ruling 2026-12-15 (FW-58.02).
    assert_eq!(crates.len(), 37, "all 36 §44.2 rows and fchem-xcheck must appear in receipt");
}

/// BD-027.20. Use two actual commits, including a module move, with no
/// dependency on the history (or Git environment) of the outer checkout.
#[test]
fn merge_binds_growth_to_the_candidate_and_all_touched_paths() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "loc-history-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dir = root.join("crates/fchem-elements");
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(root.join("registries")).unwrap();
    std::fs::copy(
        fixture("budget_with_overdue_and_new_fix_debt.toml"),
        root.join("registries/loc_budget.toml"),
    )
    .unwrap();
    let clean = |cmd: &mut Command| {
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
        ] {
            cmd.env_remove(key);
        }
        cmd.current_dir(&root);
    };
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        clean(&mut cmd);
        let out = cmd
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "main"]);
    let record = || {
        git(&["add", "--", "registries", "crates"]);
        git(&["commit", "--allow-empty", "-qm", "fixture"]);
        git(&["rev-parse", "HEAD"])
    };
    let lines = |n| {
        (0..n)
            .map(|i| format!("pub const X{i}: usize = {i};\n"))
            .collect::<String>()
    };
    std::fs::write(
        src.join("lib.rs"),
        "mod original;\n#[cfg(test)]\nmod checks;\n",
    )
    .unwrap();
    std::fs::write(src.join("original.rs"), lines(3440)).unwrap();
    std::fs::write(src.join("checks.rs"), lines(500)).unwrap();
    let base = record();
    let check = |from: &str, to: &str, extra: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
        clean(&mut cmd);
        cmd.args([
            "loc",
            "--no-git-churn",
            "--merge-base",
            from,
            "--git-rev",
            to,
            "--eval-date",
            "2026-12-22",
            "--json",
        ])
        .args(extra)
        .output()
        .unwrap()
    };
    let no_change = record();
    assert!(check(&base, &no_change, &[]).status.success());
    std::fs::write(src.join("original.rs"), lines(3400)).unwrap();
    std::fs::write(src.join("exact.rs"), lines(70)).unwrap();
    let tip = record();
    let excess = check(&base, &tip, &[]);
    assert_eq!(excess.status.code(), Some(1), "{excess:?}");
    let stdout = String::from_utf8(excess.stdout).unwrap();
    assert!(
        stdout.contains("ceiling-feature-overrun")
            && stdout.contains("+30 LOC")
            && stdout.contains("\"loc\":3471"),
        "{stdout}"
    );
    for (a, b) in [
        ("", tip.as_str()),
        (&tip, &tip),
        (&tip, &base),
        (&base, &no_change),
        ("1111111111111111111111111111111111111111", &tip),
    ] {
        assert!(!check(a, b, &[]).status.success(), "{a} {b}");
    }
    let raw = std::fs::read_to_string(fixture("delta_fix_with_debt.json")).unwrap();
    let delta = |s: &str| {
        std::fs::write(root.join("merge.json"), s).unwrap();
        check(&base, &tip, &["--merge-deltas", "merge.json"])
    };
    let missing = delta(&raw);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("mismatch"));
    let x = "\"crates/fchem-elements/src/exact.rs\"";
    let y = "\"crates/fchem-elements/src/original.rs\"";
    let full = raw.replace(x, &format!("{x},{y}"));
    let approved = delta(&full);
    assert!(approved.status.success(), "{approved:?}");
    assert_eq!(
        approved.stdout,
        delta(&raw.replace(x, &format!("{y},{x}"))).stdout
    );
    assert!(!delta(&full.replace(": 30", ": 29")).status.success());
    assert!(!delta("{\"deltas\":[]}").status.success());
    assert!(
        !delta(&full.replace("DEBT-002", "DEBT-001"))
            .status
            .success()
    );
    assert!(
        !check(&base, &tip, &["--metrics", "merge.json"])
            .status
            .success()
    );
    std::fs::write(src.join("original.rs"), lines(3399)).unwrap();
    assert!(!delta(&full).status.success());
    let reduction = record();
    let reduced = check(&tip, &reduction, &[]);
    assert!(reduced.status.success(), "{reduced:?}");
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(dir.join("tests/only.rs"), "#[test] fn honest() {}\n").unwrap();
    let tests = record();
    assert!(check(&reduction, &tests, &[]).status.success());
    std::fs::write(src.join("untracked.rs"), "pub const X: u8=1;\n").unwrap();
    assert!(!check(&reduction, &tests, &[]).status.success());
}

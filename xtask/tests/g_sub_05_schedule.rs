#![forbid(unsafe_code)]
//! G-SUB-05 integration tests and real CLI arms (BD-017.01, BD-017.04, BD-017.05, BD-017.06).
//!
//! Every planted arm MUST fail naming its rule; every honest control MUST pass. No test is
//! `#[ignore]`d (CGR-06).
//!
//! What green does NOT prove:
//! - Passing these tests does NOT run or certify `check-stack-lock` (BD-020), `check-substrate`
//!   (BD-019), `check-contracts`/`check-layers` (BD-022), `xtask loc` (BD-021),
//!   `check-journey-coverage` (G-SUB-06; BD-068), `check-licenses` (BD-026), or DSR qualification
//!   (BD-603).
//! - Fixture tests use static `cargo metadata` JSON snapshots under `xtask/tests/fixtures/schedule/`
//!   so they never mutate the real workspace; live workspace verification runs separately via
//!   `cargo xtask check-schedule` on the repository.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::check_schedule::{
    RuleKind, WorkspaceMetadata, discover_probes_on_disk, evaluate_schedule,
    validate_kill_port_02_json,
};
use xtask::schedule::Schedule;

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
        .join("schedule")
        .join(name)
}

fn committed_schedule_path() -> PathBuf {
    repo_root().join("registries").join("schedule.toml")
}

fn run_xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("failed to execute xtask binary")
}

#[test]
fn cli_no_subcommand_prints_usage_and_exits_zero() {
    let out = run_xtask(&[]);
    assert!(
        out.status.success(),
        "expected exit 0 for no subcommand, got {:?}: stderr={}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Usage: cargo xtask"));
    assert!(stdout.contains("check-schedule"));
}

#[test]
fn cli_unknown_subcommand_exits_nonzero_with_usage() {
    let out = run_xtask(&["not-a-subcommand"]);
    assert!(
        !out.status.success(),
        "unknown subcommand must exit non-zero"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown xtask subcommand `not-a-subcommand`"));
    assert!(stderr.contains("Usage: cargo xtask"));
}

#[test]
fn g_sub_05_arm1_off_row_crate_planted_fails_and_honest_skeleton_passes() {
    let sched_path = committed_schedule_path();
    let planted = fixture("planted_off_row_crate.json");
    let honest = fixture("honest_skeleton.json");

    let out_planted = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        planted.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "planted off-row crate must fail with exit 1; stdout={}, stderr={}",
        String::from_utf8_lossy(&out_planted.stdout),
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(RuleKind::OffRowCrate.code()),
        "planted off-row crate must name rule: {stderr}"
    );
    assert!(
        stderr.contains(RuleKind::KillPort02.code()),
        "planted off-row crate must also emit KILL-PORT-02: {stderr}"
    );

    let out_honest = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert!(
        out_honest.status.success(),
        "honest skeleton must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
    assert!(String::from_utf8_lossy(&out_honest.stdout).contains("PASS check-schedule"));
}

#[test]
fn g_sub_05_arm2_unopened_edge_planted_fails_and_downward_open_edge_passes() {
    let sched_m1 = fixture("schedule_m0_m1_open.toml");
    let sched_m2 = fixture("schedule_m0_m2_open.toml");
    let planted = fixture("planted_unopened_edge.json");
    let honest = fixture("honest_downward_open_edge.json");

    let out_planted = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_m1.to_str().unwrap(),
        "--metadata",
        planted.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(
        out_planted.status.code(),
        Some(1),
        "planted edge to unopened M2 must fail; stderr={}",
        String::from_utf8_lossy(&out_planted.stderr)
    );
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(RuleKind::UnopenedOrLaterRowEdge.code()),
        "must name unopened-or-later-row-edge rule: {stderr}"
    );

    let out_honest = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_m2.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert!(
        out_honest.status.success(),
        "honest downward edge to open M2 must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
}

#[test]
fn g_sub_05_arm3_probe_and_harness_deps_fail_and_clean_passes() {
    let sched_path = committed_schedule_path();
    let planted_probe = fixture("planted_probe_dep.json");
    let planted_harness = fixture("planted_harness_dep.json");
    let honest = fixture("honest_skeleton.json");

    let out_probe = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        planted_probe.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_probe.status.code(), Some(1));
    let stderr_probe = String::from_utf8_lossy(&out_probe.stderr);
    assert!(
        stderr_probe.contains(RuleKind::ProbeOrHarnessDependency.code()),
        "probe dep must name rule: {stderr_probe}"
    );

    let out_harness = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        planted_harness.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_harness.status.code(), Some(1));
    let stderr_harness = String::from_utf8_lossy(&out_harness.stderr);
    assert!(
        stderr_harness.contains(RuleKind::ProbeOrHarnessDependency.code()),
        "harness dep must name rule: {stderr_harness}"
    );

    let out_honest = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert!(out_honest.status.success());
}

#[test]
fn g_sub_05_arm4_third_live_probe_fails_and_two_live_probes_pass() {
    let sched_two = committed_schedule_path();
    let sched_three = fixture("schedule_third_live_probe.toml");
    let honest = fixture("honest_skeleton.json");

    // Planted third live probe in schedule.toml must fail.
    let out_planted = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_three.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_planted.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out_planted.stderr);
    assert!(
        stderr.contains(RuleKind::ThirdLiveProbe.code()),
        "third live probe must name rule: {stderr}"
    );

    // Honest two live probes pass both via CLI and when matched on disk.
    let out_honest = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_two.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert!(out_honest.status.success());

    // Direct library check for disk-observed probes (2 pass vs 3 fail) without mutating repo.
    let parsed_sched =
        Schedule::parse(&std::fs::read_to_string(&sched_two).unwrap()).expect("schedule parses");
    let parsed_meta =
        WorkspaceMetadata::parse_json(&std::fs::read_to_string(&honest).unwrap()).unwrap();
    let two_probes: BTreeSet<String> = [
        "probes/r002-tierb".to_string(),
        "probes/w7-md-pilot".to_string(),
    ]
    .into_iter()
    .collect();
    assert!(evaluate_schedule(&parsed_sched, &parsed_meta, &two_probes).is_ok());

    let mut three_probes = two_probes;
    three_probes.insert("probes/third-live-disk-probe".to_string());
    let v3 = evaluate_schedule(&parsed_sched, &parsed_meta, &three_probes);
    assert!(!v3.is_ok());
    assert!(v3.has_rule(RuleKind::ThirdLiveProbe));
}

#[test]
fn g_sub_05_arm5_alias_names_adr_001_002_fail_and_canonical_names_pass() {
    let sched_m1 = fixture("schedule_m0_m1_open.toml");
    let planted_gc = fixture("planted_alias_gc.json");
    let planted_graph = fixture("planted_alias_graph.json");
    let honest_adr = fixture("honest_adr_names.json");

    let out_gc = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_m1.to_str().unwrap(),
        "--metadata",
        planted_gc.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_gc.status.code(), Some(1));
    let stderr_gc = String::from_utf8_lossy(&out_gc.stderr);
    assert!(stderr_gc.contains(RuleKind::OffRowCrate.code()));
    assert!(stderr_gc.contains("ADR-001"));
    assert!(stderr_gc.contains("fchem-rung-gc"));

    let out_graph = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_m1.to_str().unwrap(),
        "--metadata",
        planted_graph.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_graph.status.code(), Some(1));
    let stderr_graph = String::from_utf8_lossy(&out_graph.stderr);
    assert!(stderr_graph.contains(RuleKind::OffRowCrate.code()));
    assert!(stderr_graph.contains("ADR-002"));
    assert!(stderr_graph.contains("fchem-molgraph"));

    let out_honest = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_m1.to_str().unwrap(),
        "--metadata",
        honest_adr.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert!(
        out_honest.status.success(),
        "canonical ADR-001/ADR-002 names on open rows must pass; stderr={}",
        String::from_utf8_lossy(&out_honest.stderr)
    );
}

#[test]
fn cli_refuses_malformed_schedule_naming_line_and_refuses_truncated_metadata() {
    let malformed_sched = fixture("schedule_malformed.toml");
    let honest = fixture("honest_skeleton.json");

    let out_malformed = run_xtask(&[
        "check-schedule",
        "--schedule",
        malformed_sched.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_malformed.status.code(), Some(2));
    let stderr_m = String::from_utf8_lossy(&out_malformed.stderr);
    assert!(
        stderr_m.contains("line 4"),
        "malformed schedule error must name line 4: {stderr_m}"
    );
    assert!(
        !String::from_utf8_lossy(&out_malformed.stdout).contains("PASS"),
        "malformed schedule must never emit a PASS verdict"
    );

    let sched_path = committed_schedule_path();
    let truncated = fixture("planted_truncated_metadata.json");
    let out_trunc = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        truncated.to_str().unwrap(),
        "--no-disk-probes",
    ]);
    assert_eq!(out_trunc.status.code(), Some(2));
    let stderr_t = String::from_utf8_lossy(&out_trunc.stderr);
    assert!(
        stderr_t.contains("unreadable workspace metadata"),
        "truncated metadata must be refused: {stderr_t}"
    );
    assert!(!String::from_utf8_lossy(&out_trunc.stdout).contains("PASS"));
}

#[test]
fn cli_json_output_is_valid_json_for_both_pass_and_fail() {
    let sched_path = committed_schedule_path();
    let honest = fixture("honest_skeleton.json");
    let planted = fixture("planted_off_row_crate.json");

    let out_ok = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        honest.to_str().unwrap(),
        "--no-disk-probes",
        "--json",
    ]);
    assert!(out_ok.status.success());
    let parsed_ok = xtask::json::parse_json(String::from_utf8_lossy(&out_ok.stdout).trim())
        .expect("PASS --json output must parse as valid JSON");
    assert_eq!(
        parsed_ok.as_object().unwrap()["ok"],
        xtask::json::JsonValue::Bool(true)
    );
    let ok_kill = &parsed_ok.as_object().unwrap()["kill_port_02"];
    validate_kill_port_02_json(ok_kill).expect("honest KILL-PORT-02 must satisfy §54.0 rule 7");
    let ok_kill_obj = ok_kill.as_object().unwrap();
    assert_eq!(ok_kill_obj["fired"], xtask::json::JsonValue::Bool(false));
    assert_eq!(
        ok_kill_obj["test_disposition"].as_str(),
        Some("CriterionMet")
    );
    assert_eq!(
        ok_kill_obj["scientific_conclusion"].as_str(),
        Some("Inconclusive")
    );
    assert_eq!(ok_kill_obj["portfolio_action"].as_str(), Some("Continue"));
    assert!(!ok_kill_obj.contains_key("status"));

    let out_fail = run_xtask(&[
        "check-schedule",
        "--schedule",
        sched_path.to_str().unwrap(),
        "--metadata",
        planted.to_str().unwrap(),
        "--no-disk-probes",
        "--json",
    ]);
    assert_eq!(out_fail.status.code(), Some(1));
    let parsed_fail = xtask::json::parse_json(String::from_utf8_lossy(&out_fail.stdout).trim())
        .expect("FAIL --json output must parse as valid JSON");
    assert_eq!(
        parsed_fail.as_object().unwrap()["ok"],
        xtask::json::JsonValue::Bool(false)
    );
    let fail_kill = &parsed_fail.as_object().unwrap()["kill_port_02"];
    validate_kill_port_02_json(fail_kill).expect("fired KILL-PORT-02 must satisfy §54.0 rule 7");
    let fail_kill_obj = fail_kill.as_object().unwrap();
    assert_eq!(fail_kill_obj["fired"], xtask::json::JsonValue::Bool(true));
    assert_eq!(
        fail_kill_obj["test_disposition"].as_str(),
        Some("CriterionNotMet")
    );
    assert_eq!(
        fail_kill_obj["scientific_conclusion"].as_str(),
        Some("Inconclusive")
    );
    assert_eq!(fail_kill_obj["portfolio_action"].as_str(), Some("Shelve"));
    assert!(
        fail_kill_obj["re_entry_criterion"]
            .as_str()
            .is_some_and(|s| s.contains("operator"))
    );
    assert!(!fail_kill_obj.contains_key("status"));

    // Planted BD-068.05 §54.0 rule 7 rejections: merged `status` or `Shelve` without re-entry criterion.
    let merged =
        xtask::json::parse_json(r#"{"kill_id":"KILL-PORT-02","status":"Shelve"}"#).unwrap();
    assert!(
        validate_kill_port_02_json(&merged)
            .unwrap_err()
            .contains("§54.0 rule 7")
    );
    let missing_reentry = xtask::json::parse_json(
        r#"{"kill_id":"KILL-PORT-02","test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":"Shelve","re_entry_criterion":""}"#,
    )
    .unwrap();
    assert!(
        validate_kill_port_02_json(&missing_reentry)
            .unwrap_err()
            .contains("re_entry_criterion")
    );
    let inconsistent = xtask::json::parse_json(
        r#"{"kill_id":"KILL-PORT-02","fired":true,"test_disposition":"CriterionMet","scientific_conclusion":"Inconclusive","portfolio_action":"Continue"}"#,
    )
    .unwrap();
    assert!(
        validate_kill_port_02_json(&inconsistent)
            .unwrap_err()
            .contains("fired=true")
    );
    let frozen_mismatch = xtask::json::parse_json(
        r#"{"kill_id":"KILL-PORT-02","fired":true,"test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":"Shelve","re_entry_criterion":"operator rules","new_crates_frozen":false}"#,
    )
    .unwrap();
    assert!(
        validate_kill_port_02_json(&frozen_mismatch)
            .unwrap_err()
            .contains("new_crates_frozen")
    );
}

#[test]
fn discover_probes_on_disk_handles_missing_and_present_cargo_dirs() {
    let root = repo_root();
    // Non-existent probes dir returns empty set without error.
    let empty = discover_probes_on_disk(&root.join("probes_nonexistent_dir"), "probes")
        .expect("missing probes dir returns empty");
    assert!(empty.is_empty());

    // Scanning repo_root discovers immediate subdirectories with Cargo.toml (including `xtask`).
    let found = discover_probes_on_disk(&root, "scan_root").expect("repo root scan succeeds");
    assert!(
        found.contains("scan_root/xtask"),
        "expected scan_root/xtask in {found:?}"
    );
}

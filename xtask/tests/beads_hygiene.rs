#![forbid(unsafe_code)]
//! BD-074.08: Planted and honest CGR-06 arms for `cargo xtask check-beads-hygiene` (BD-074.07).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::json::{JsonValue, parse_json};
use xtask::ratchet::beads_hygiene::{
    SCHEMA, evaluate_jsonl, parse_rfc3339_utc_secs,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("beads_hygiene_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

/// Where the real tracker is. rch never sends `.beads/` to a worker, so there it is read from the commit in
/// `FCHEM_GIT_REV`, as the merge lane does (`GIT_DIR` names the repository).
fn tracker_args(root: &Path, flag: &str) -> Vec<String> {
    let file = root.join(".beads/issues.jsonl");
    if file.is_file() {
        return vec![flag.to_owned(), file.display().to_string()];
    }
    let rev = std::env::var("FCHEM_GIT_REV")
        .expect("no .beads/issues.jsonl here: set FCHEM_GIT_REV, and GIT_DIR to a repository that has it");
    vec!["--target-rev".to_owned(), rev]
}

#[test]
fn planted_stale_wetlab_dangling_and_closed_open_blocker_fail() {
    let now = parse_rfc3339_utc_secs("2026-12-19T00:00:00Z").expect("valid now");
    let synth = concat!(
        r#"{"id":"b-open","external_ref":"BD-001","title":"BD-001 Base","status":"open","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":[],"dependencies":[]}"#, "\n",
        r#"{"id":"b-stale","external_ref":"BD-002","title":"BD-002 Stale","status":"in_progress","issue_type":"task","updated_at":"2026-12-15T00:00:00Z","labels":[],"dependencies":[]}"#, "\n",
        r#"{"id":"b-lab","external_ref":"","title":"Wet-lab DSC measurement","status":"open","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":["kind:external-lab"],"dependencies":[]}"#, "\n",
        r#"{"id":"b-dangling","external_ref":"BD-003","title":"BD-003 Dangling","status":"open","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":[],"dependencies":[{"type":"blocks","depends_on_id":"ghost-id"}]}"#, "\n",
        r#"{"id":"b-closed-bad","external_ref":"BD-004","title":"BD-004 Premature","status":"closed","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":[],"dependencies":[{"type":"blocks","depends_on_id":"b-open"}]}"#, "\n",
    );

    let rep = evaluate_jsonl(synth, now, 48).expect("evaluate_jsonl");
    assert!(!rep.is_ok(false), "structural defects must fail default mode");
    assert!(!rep.is_ok(true), "strict mode must also fail");
    assert_eq!(rep.stale_in_progress(), 1);
    assert_eq!(rep.ready_external_lab(), 1);
    assert_eq!(rep.dangling_deps(), 1);
    assert_eq!(rep.closed_with_open_blocker(), 1);

    let rules: Vec<(&str, &str)> = rep.findings().iter().map(|f| (f.rule(), f.issue_id())).collect();
    assert!(rules.contains(&("beads-hygiene/stale-in-progress", "BD-002")));
    assert!(rules.contains(&("beads-hygiene/ready-external-lab", "b-lab")));
    assert!(rules.contains(&("beads-hygiene/dangling-dependency", "BD-003")));
    assert!(rules.contains(&("beads-hygiene/closed-with-open-blocker", "BD-004")));

    // Advisory-only case (stale + ready external-lab, zero structural errors) fails under `--strict-hygiene`
    let advisory_only = concat!(
        r#"{"id":"b-stale","external_ref":"BD-002","title":"BD-002 Stale","status":"in_progress","issue_type":"task","updated_at":"2026-12-15T00:00:00Z","labels":[],"dependencies":[]}"#, "\n",
        r#"{"id":"b-lab","external_ref":"","title":"Physical measurement assay","status":"open","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":["kind:external-lab"],"dependencies":[]}"#, "\n",
    );
    let tmp = unique_tmp_dir("strict_advisory");
    let jp = tmp.join("issues.jsonl");
    fs::write(&jp, advisory_only).expect("write jsonl");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-beads-hygiene",
            "--jsonl",
            jp.to_str().expect("utf8"),
            "--now-epoch",
            &now.to_string(),
            "--strict-hygiene",
            "--json",
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 1, "strict-hygiene must exit 1 on stale in_progress + ready external-lab");
}

#[test]
fn honest_clean_beads_graph_and_live_workspace_pass() {
    let now = parse_rfc3339_utc_secs("2026-12-19T00:00:00Z").expect("valid now");
    // 1. Clean synthetic graph (deferred external-lab, fresh in_progress, closed blocker) passes strict mode
    let clean = concat!(
        r#"{"id":"b-done","external_ref":"BD-001","title":"BD-001 Done","status":"closed","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":[],"dependencies":[]}"#, "\n",
        r#"{"id":"b-wip","external_ref":"BD-002","title":"BD-002 Fresh WIP","status":"in_progress","issue_type":"task","updated_at":"2026-12-18T22:00:00Z","labels":[],"dependencies":[{"type":"blocks","depends_on_id":"b-done"}]}"#, "\n",
        r#"{"id":"b-lab-def","external_ref":"","title":"Wet-lab DSC measurement","status":"deferred","issue_type":"task","updated_at":"2026-12-18T20:00:00Z","labels":["kind:external-lab"],"dependencies":[]}"#, "\n",
    );
    let rep = evaluate_jsonl(clean, now, 48).expect("clean evaluate");
    assert!(rep.is_ok(true), "clean graph must pass strict mode: {:?}", rep.findings());

    // 2. Live repo passes default structural mode and emits valid §56.0 log
    let log_dir = unique_tmp_dir("live_log");
    let log_path = log_dir.join("beads_hygiene.jsonl");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let root = repo_root();
    let mut argv: Vec<String> = ["check-beads-hygiene", "--workspace-root", root.to_str().expect("utf8"), "--json", "--log"]
        .map(str::to_owned)
        .to_vec();
    argv.push(log_path.display().to_string());
    argv.extend(tracker_args(&root, "--jsonl"));
    let code = xtask::run_cli(argv, &mut out, &mut err);
    assert_eq!(
        code,
        0,
        "live repo check-beads-hygiene must pass structural checks; out={} err={}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("json");
    let obj = parsed.as_object().expect("obj");
    assert_eq!(obj.get("schema").and_then(JsonValue::as_str), Some(SCHEMA));
    assert_eq!(obj.get("dangling_deps").and_then(JsonValue::as_u64), Some(0));

    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    if recorded {
        let (mut lout, mut lerr) = (Vec::new(), Vec::new());
        let lcode = xtask::run_cli(
            ["check-log", log_path.to_str().expect("utf8")],
            &mut lout,
            &mut lerr,
        );
        assert_eq!(lcode, 0, "check-log failed: {}", String::from_utf8_lossy(&lerr));
    }
    let body = fs::read_to_string(&log_path).expect("read log");
    assert_eq!(body.lines().count(), 1);
    for (idx, line) in body.lines().enumerate() {
        let findings: Vec<_> = xtask::journey::log::validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .collect();
        assert!(findings.is_empty(), "log findings: {findings:?}");
    }
}

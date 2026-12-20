#![forbid(unsafe_code)]
//! FW-71.06: Planted 1-byte Rust-drift rejection and honest workspace verification for `cargo xtask check-formal-pins`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::check_contracts::formal_pins::{PINS_PATH, SCHEMA, check_workspace};
use xtask::json::{JsonValue, parse_json};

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
        .join(format!("formal_pins_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn planted_rust_drift_pin_fails() {
    let real = repo_root();
    let scratch = unique_tmp_dir("planted_exact_drift");

    // Copy every pinned Rust file, Lean module, review doc, and the pin registry into scratch
    let pins_text = fs::read_to_string(real.join(PINS_PATH)).expect("read pins");
    let pins = xtask::check_contracts::formal_pins::parse_pins(&pins_text).expect("parse pins");
    let copy_rel = |rel: &str| {
        let src = real.join(rel);
        let dst = scratch.join(rel);
        if let Some(p) = dst.parent() {
            fs::create_dir_all(p).expect("mkdir");
        }
        fs::copy(&src, &dst).expect("copy");
    };
    copy_rel(PINS_PATH);
    copy_rel("docs/rigor/STATEMENTS.md");
    for pin in &pins {
        copy_rel(pin.rust_path());
        copy_rel(pin.lean_module());
    }

    // Sanity check: unmodified scratch copy passes
    let ok_rep = check_workspace(&scratch, &scratch.join(PINS_PATH)).expect("honest scratch");
    assert!(ok_rep.is_ok(), "unmodified scratch failed: {:?}", ok_rep.findings());

    // Planted 1-byte comment edit to `crates/fchem-elements/src/exact.rs`
    let exact_dst = scratch.join("crates/fchem-elements/src/exact.rs");
    let mut exact_bytes = fs::read(&exact_dst).expect("read exact.rs");
    exact_bytes.push(b' ');
    fs::write(&exact_dst, &exact_bytes).expect("mutate exact.rs");

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-formal-pins",
            "--workspace-root",
            scratch.to_str().expect("utf8"),
            "--json",
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 1, "1-byte edit to exact.rs must fail check-formal-pins");
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("json");
    let findings = parsed
        .as_object()
        .and_then(|o| o.get("findings"))
        .and_then(JsonValue::as_array)
        .expect("findings array");
    assert!(
        findings.iter().any(|f| {
            let m = f.as_object().expect("obj");
            m.get("rule").and_then(JsonValue::as_str) == Some("formal-pins/rust-source-drift")
                && m.get("rust_path").and_then(JsonValue::as_str)
                    == Some("crates/fchem-elements/src/exact.rs")
                && m.get("lean_module").and_then(JsonValue::as_str)
                    == Some("formal/FChem/Interval.lean")
        }),
        "expected drift finding naming formal/FChem/Interval.lean, got {findings:?}"
    );
}

#[test]
fn honest_workspace_formal_pins_pass() {
    let real = repo_root();
    let log_dir = unique_tmp_dir("honest_log");
    let log_path = log_dir.join("formal_pins.jsonl");

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-formal-pins",
            "--workspace-root",
            real.to_str().expect("utf8"),
            "--json",
            "--log",
            log_path.to_str().expect("utf8"),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(
        code,
        0,
        "live workspace check-formal-pins must pass; out={} err={}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("valid json");
    let obj = parsed.as_object().expect("obj");
    assert_eq!(obj.get("schema").and_then(JsonValue::as_str), Some(SCHEMA));
    assert_eq!(obj.get("ok"), Some(&JsonValue::Bool(true)));
    assert!(obj.get("pins_checked").and_then(JsonValue::as_u64).unwrap_or(0) >= 12);

    // Validate emitted §56.0 JSON-lines log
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
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines.len(), 1);
    for (idx, line) in lines.iter().enumerate() {
        let findings: Vec<_> = xtask::journey::log::validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .collect();
        assert!(findings.is_empty(), "log findings: {findings:?}");
    }
}

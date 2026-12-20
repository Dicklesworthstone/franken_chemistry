#![forbid(unsafe_code)]
//! BD-027.34: Unit, planted low-disk/degraded-rch, read-only invariance, and §56.0 check-log tests
//! for `cargo xtask check-infra-preflight` (BD-027.33).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use xtask::ci::infra_preflight::{
    PreflightInputs, PreflightLevel, PreflightThresholds, RchReading, SCHEMA, SbhReading,
    VolumeReading, evaluate_preflight, parse_df_kp_output, parse_rch_status_json,
};
use xtask::json::{JsonValue, parse_json};

fn mk_inputs(
    local_gib: Option<f64>,
    ssd_gib: Option<Option<f64>>,
    sbh_ok: bool,
    rch: RchReading,
) -> PreflightInputs {
    PreflightInputs {
        local: VolumeReading {
            path: "/dp/franken_chemistry".to_owned(),
            free_gib: local_gib,
            capacity_pct: local_gib.map(|_| 81),
            note: "synthetic".to_owned(),
        },
        build_ssd: ssd_gib.map(|opt| VolumeReading {
            path: "/Volumes/SANDISK_SSD".to_owned(),
            free_gib: opt,
            capacity_pct: opt.map(|_| 95),
            note: if opt.is_some() {
                "mounted".to_owned()
            } else {
                "path does not exist".to_owned()
            },
        }),
        sbh: SbhReading {
            checked: true,
            passed: sbh_ok,
            detail: if sbh_ok {
                "pass".to_owned()
            } else {
                "free 12.4 GiB < 20G".to_owned()
            },
        },
        rch,
    }
}

fn rch_reading(healthy: u64, total: u64) -> RchReading {
    RchReading {
        checked: true,
        available: true,
        workers_healthy: healthy,
        workers_total: total,
        posture: if healthy == total {
            "healthy".to_owned()
        } else {
            "degraded".to_owned()
        },
        note: "synthetic".to_owned(),
    }
}

fn unique_tmp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("infra_preflight_{tag}_{}_{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn snapshot_tree(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, cur: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let mut ents: Vec<_> = fs::read_dir(cur)
            .expect("read dir")
            .map(|e| e.expect("dir entry").path())
            .collect();
        ents.sort();
        for p in ents {
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .expect("rel")
                    .to_string_lossy()
                    .into_owned();
                out.push((rel, fs::read(&p).expect("read file")));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn threshold_boundaries_local_ssd_and_rch() {
    let t = PreflightThresholds::default();

    // 19.9 GiB local -> FAIL, 20.0 GiB local -> OK
    let low_local = evaluate_preflight(mk_inputs(Some(19.9), Some(Some(150.0)), true, rch_reading(16, 20)), t);
    assert_eq!(low_local.local_level(), PreflightLevel::Fail);
    assert_eq!(low_local.level(), PreflightLevel::Fail);
    assert_eq!(low_local.exit_code(false), 1);
    assert_eq!(low_local.exit_code(true), 1);

    let ok_local = evaluate_preflight(mk_inputs(Some(20.0), Some(Some(100.0)), true, rch_reading(12, 20)), t);
    assert_eq!(ok_local.local_level(), PreflightLevel::Ok);
    assert_eq!(ok_local.ssd_level(), PreflightLevel::Ok);
    assert_eq!(ok_local.rch_level(), PreflightLevel::Ok);
    assert_eq!(ok_local.level(), PreflightLevel::Ok);
    assert_eq!(ok_local.exit_code(false), 0);
    assert_eq!(ok_local.exit_code(true), 0);

    // $BUILD_SSD unmounted vs low (36 GiB) vs healthy (100 GiB)
    let unmounted = evaluate_preflight(mk_inputs(Some(50.0), Some(None), true, rch_reading(16, 20)), t);
    assert_eq!(unmounted.ssd_level(), PreflightLevel::Warn);
    assert!(unmounted.findings().iter().any(|f| f.code == "infra/build-ssd-unmounted"));
    assert_eq!(unmounted.exit_code(false), 0);
    assert_eq!(unmounted.exit_code(true), 1);

    let low_ssd = evaluate_preflight(mk_inputs(Some(50.0), Some(Some(36.0)), true, rch_reading(16, 20)), t);
    assert_eq!(low_ssd.ssd_level(), PreflightLevel::Warn);
    assert!(low_ssd.findings().iter().any(|f| f.code == "infra/build-ssd-low-headroom"));
    assert_eq!(low_ssd.exit_code(false), 0);
    assert_eq!(low_ssd.exit_code(true), 1);

    // rch ratio: 8/20 (0.4 < 0.6) -> WARN/strict-FAIL; 15/20 (0.75 >= 0.6) -> OK; 15/20 under 0.8 -> WARN
    let degraded = evaluate_preflight(mk_inputs(Some(50.0), Some(Some(150.0)), true, rch_reading(8, 20)), t);
    assert_eq!(degraded.rch_level(), PreflightLevel::Warn);
    assert_eq!(degraded.exit_code(true), 1);

    let healthy_15 = evaluate_preflight(mk_inputs(Some(50.0), Some(Some(150.0)), true, rch_reading(15, 20)), t);
    assert_eq!(healthy_15.rch_level(), PreflightLevel::Ok);
    assert_eq!(healthy_15.exit_code(true), 0);

    let strict_ratio = PreflightThresholds {
        min_rch_ratio: 0.8,
        ..t
    };
    let under_strict = evaluate_preflight(
        mk_inputs(Some(50.0), Some(Some(150.0)), true, rch_reading(15, 20)),
        strict_ratio,
    );
    assert_eq!(under_strict.rch_level(), PreflightLevel::Warn);
    assert_eq!(under_strict.exit_code(true), 1);
}

#[test]
fn planted_low_disk_and_degraded_rch_fail_with_remediation() {
    let t = PreflightThresholds::default();
    let crisis = evaluate_preflight(
        mk_inputs(Some(12.4), Some(Some(36.0)), false, rch_reading(8, 20)),
        t,
    );
    assert_eq!(crisis.level(), PreflightLevel::Fail);
    assert_eq!(crisis.exit_code(true), 1);
    let codes: Vec<&str> = crisis.findings().iter().map(|f| f.code.as_str()).collect();
    assert!(codes.contains(&"infra/local-disk-below-floor"));
    assert!(codes.contains(&"infra/build-ssd-low-headroom"));
    assert!(codes.contains(&"infra/rch-fleet-degraded"));
    for f in crisis.findings() {
        assert!(!f.remediation.trim().is_empty(), "empty remediation for {}", f.code);
    }
    assert!(crisis
        .findings()
        .iter()
        .any(|f| f.remediation.contains("sbh status") && f.remediation.contains("RULE 1")));
    assert!(crisis
        .findings()
        .iter()
        .any(|f| f.remediation.contains("rch workers probe --all")));

    // CLI planted low-disk via impossible floor -> non-zero exit + structured JSON naming deficit
    let ws = unique_tmp_dir("planted_cli");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-infra-preflight",
            "--workspace-root",
            ws.to_str().expect("utf8"),
            "--build-ssd",
            "none",
            "--min-local-gib",
            "999999",
            "--skip-sbh",
            "--skip-rch",
            "--strict-infra",
            "--json",
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 1, "planted low disk must exit 1; stderr={}", String::from_utf8_lossy(&err));
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("valid json");
    let obj = parsed.as_object().expect("json object");
    assert_eq!(obj.get("schema").and_then(JsonValue::as_str), Some(SCHEMA));
    assert_eq!(obj.get("status").and_then(JsonValue::as_str), Some("fail"));
    let findings = obj
        .get("findings")
        .and_then(JsonValue::as_array)
        .expect("findings array");
    assert!(findings.iter().any(|f| {
        f.as_object()
            .and_then(|m| m.get("code"))
            .and_then(JsonValue::as_str)
            == Some("infra/local-disk-below-floor")
    }));
}

#[test]
fn honest_boundaries_and_readonly_invariance_pass() {
    let ws = unique_tmp_dir("readonly");
    fs::write(ws.join("sentinel.txt"), b"immutable-content\n").expect("write sentinel");
    let before = snapshot_tree(&ws);

    let log_dir = unique_tmp_dir("log");
    let log_path = log_dir.join("infra_preflight.jsonl");

    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(
        [
            "check-infra-preflight",
            "--workspace-root",
            ws.to_str().expect("utf8"),
            "--build-ssd",
            "none",
            "--min-local-gib",
            "0",
            "--skip-sbh",
            "--skip-rch",
            "--json",
            "--log",
            log_path.to_str().expect("utf8"),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, 0, "honest preflight must exit 0; stderr={}", String::from_utf8_lossy(&err));
    let parsed = parse_json(&String::from_utf8(out).expect("utf8")).expect("valid json");
    let obj = parsed.as_object().expect("json object");
    assert_eq!(obj.get("schema").and_then(JsonValue::as_str), Some(SCHEMA));
    assert_eq!(obj.get("status").and_then(JsonValue::as_str), Some("ok"));
    assert_eq!(obj.get("strict_ok"), Some(&JsonValue::Bool(true)));

    // Read-only invariance: zero bytes changed or files added in ws
    let after = snapshot_tree(&ws);
    assert_eq!(before, after, "check-infra-preflight must never mutate workspace files");

    // Validate emitted §56.0 JSON-lines log with `check-log`'s reader (and CLI when FCHEM_GIT_REV is set)
    let recorded = std::env::var("FCHEM_GIT_REV").is_ok_and(|r| r.len() == 40);
    if recorded {
        let (mut lout, mut lerr) = (Vec::new(), Vec::new());
        let lcode = xtask::run_cli(
            ["check-log", log_path.to_str().expect("utf8")],
            &mut lout,
            &mut lerr,
        );
        assert_eq!(
            lcode,
            0,
            "emitted §56.0 log must pass check-log; out={} err={}",
            String::from_utf8_lossy(&lout),
            String::from_utf8_lossy(&lerr)
        );
    }
    let body = fs::read_to_string(&log_path).expect("read emitted §56.0 log");
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines.len(), 1, "expected 1 §56.0 log line");
    for (idx, line) in lines.iter().enumerate() {
        let findings: Vec<_> = xtask::journey::log::validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| {
                recorded || !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\""))
            })
            .collect();
        assert!(
            findings.is_empty(),
            "emitted §56.0 log line {} failed schema validation: {findings:?}\n{line}",
            idx + 1
        );
    }
}

#[test]
fn parsers_handle_df_kp_and_rch_status_json() {
    let df_sample = "\
Filesystem     1024-blocks       Used  Available Capacity  Mounted on
/dev/disk3s5    3859071000 3091660000  767411000      81%  /System/Volumes/Data
";
    let (gib, pct) = parse_df_kp_output(df_sample).expect("parse df -kP");
    assert!((gib - 731.86).abs() < 0.1, "expected ~731.86 GiB, got {gib}");
    assert_eq!(pct, 81);
    assert!(parse_df_kp_output("header only\n").is_none());

    let rch_sample = r#"{
      "api_version": "1.0",
      "success": true,
      "data": {
        "posture": "degraded",
        "daemon": {
          "daemon": {
            "workers_total": 20,
            "workers_healthy": 16
          }
        }
      }
    }"#;
    let r = parse_rch_status_json(rch_sample).expect("parse rch status");
    assert!(r.available);
    assert_eq!(r.workers_healthy, 16);
    assert_eq!(r.workers_total, 20);
    assert_eq!(r.posture, "degraded");
    assert!(parse_rch_status_json("{}").is_none());
}

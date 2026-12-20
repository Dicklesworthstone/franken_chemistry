#![forbid(unsafe_code)]
//! BD-069.01 & BD-069.02 (G-WEDGE-00 row 5 / KILL-WEDGE-01): boundary classifier, §54.0 rule 7
//! three-field validation, CGR-06 mutant-classifier liveness, 1,000-case seeded permutation
//! invariance property, RAII semantic edit revert, and two-crate fixture dry-run e2e.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use xtask::ci::build_time::{
    AMENDED_FALLBACK, Band, BuildRunOutput, BuildTimeRecord, EditGuard, GATE_ID, MeasureOpts,
    MeasurementState, aggregate_edit_timings, classify, classify_seconds, median_ms,
    run_measurement_with, validate_kill_wedge_01_json,
};
use xtask::journey::b3;
use xtask::journey::log::validate_log_line;
use xtask::journey::run_log::{RunLine, UNRECORDED_REV};
use xtask::json::{JsonValue, parse_json};
use xtask::loc::thresholds::{PortfolioAction, ScientificConclusion, TestDisposition};

struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fchem_bd069_{label}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir scratch");
        Self(dir)
    }

    fn as_path(&self) -> &Path {
        self.0.as_path()
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        self.0.as_path()
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        self.0.as_path()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture_workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("build_time")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for entry in std::fs::read_dir(from).expect("read_dir") {
        let entry = entry.expect("dir entry");
        let dst = to.join(entry.file_name());
        if entry.file_type().expect("ft").is_dir() {
            copy_dir(&entry.path(), &dst);
        } else {
            std::fs::copy(entry.path(), dst).expect("copy");
        }
    }
}

/// BD-069.01 boundary, unmeasured states, merged-status rejection, and CGR-06 liveness arm.
#[test]
fn bd_069_01_boundaries_rule7_fields_unmeasured_and_cgr06_liveness() {
    let started = Instant::now();
    let cases = [
        (
            "59s",
            MeasurementState::MeasuredMs(59_000),
            Band::TargetMet,
            TestDisposition::CriterionMet,
            PortfolioAction::Continue,
            false,
            "PASS",
        ),
        (
            "60s",
            MeasurementState::MeasuredMs(60_000),
            Band::TargetMet,
            TestDisposition::CriterionMet,
            PortfolioAction::Continue,
            false,
            "PASS",
        ),
        (
            "60.001s",
            MeasurementState::MeasuredMs(60_001),
            Band::TargetMissed,
            TestDisposition::CriterionNotMet,
            PortfolioAction::Continue,
            false,
            "FAIL",
        ),
        (
            "61s",
            MeasurementState::MeasuredMs(61_000),
            Band::TargetMissed,
            TestDisposition::CriterionNotMet,
            PortfolioAction::Continue,
            false,
            "FAIL",
        ),
        (
            "90s",
            MeasurementState::MeasuredMs(90_000),
            Band::TargetMissed,
            TestDisposition::CriterionNotMet,
            PortfolioAction::Continue,
            false,
            "FAIL",
        ),
        (
            "90.001s",
            MeasurementState::MeasuredMs(90_001),
            Band::KillFired,
            TestDisposition::CriterionNotMet,
            PortfolioAction::Stop,
            true,
            "FAIL",
        ),
        (
            "91s",
            MeasurementState::MeasuredMs(91_000),
            Band::KillFired,
            TestDisposition::CriterionNotMet,
            PortfolioAction::Stop,
            true,
            "FAIL",
        ),
        (
            "rch_unreachable_before_deadline",
            MeasurementState::RchUnreachable {
                reason: "queue_timeout".to_owned(),
                at_deadline: false,
            },
            Band::Unavailable,
            TestDisposition::Unavailable,
            PortfolioAction::Continue,
            false,
            "Unavailable",
        ),
        (
            "rch_unreachable_at_deadline_e036",
            MeasurementState::RchUnreachable {
                reason: "queue_timeout".to_owned(),
                at_deadline: true,
            },
            Band::UnmeasuredKilled,
            TestDisposition::Unavailable,
            PortfolioAction::Stop,
            true,
            "FAIL",
        ),
        (
            "desk_estimate",
            MeasurementState::DeskEstimate {
                note: "desk estimate".to_owned(),
            },
            Band::Pending,
            TestDisposition::Pending,
            PortfolioAction::Continue,
            false,
            "PENDING",
        ),
    ];

    for (label, state, exp_band, exp_disp, exp_action, exp_fired, exp_log) in cases {
        let out = classify(&state);
        assert_eq!(out.band, exp_band, "case `{label}` band mismatch");
        assert_eq!(
            out.test_disposition, exp_disp,
            "case `{label}` test_disposition mismatch"
        );
        assert_eq!(
            out.scientific_conclusion,
            ScientificConclusion::Inconclusive,
            "case `{label}` scientific_conclusion must be Inconclusive"
        );
        assert_eq!(
            out.portfolio_action, exp_action,
            "case `{label}` portfolio_action mismatch"
        );
        assert_eq!(out.fired, exp_fired, "case `{label}` fired mismatch");
        assert_eq!(out.log_outcome(), exp_log, "case `{label}` log_outcome");
        if exp_fired {
            assert_eq!(out.fallback.as_deref(), Some(AMENDED_FALLBACK));
        } else {
            assert!(out.fallback.is_none());
        }

        let value_ms = match state {
            MeasurementState::MeasuredMs(ms) => Some(ms),
            _ => None,
        };
        let rec = BuildTimeRecord {
            gate_id: GATE_ID.to_owned(),
            value_ms,
            artefact: format!("fixture:{label}"),
            commit: "0".repeat(40),
            date: "2026-12-03T00:00:00Z".to_owned(),
            host_class: "rch-x86_64-linux".to_owned(),
            host_isa: "x86_64".to_owned(),
            toolchain: "nightly-2026-08-31".to_owned(),
            edit_set: vec!["crates/fchem-elements/src/lib.rs".to_owned()],
            run_count: 5,
            rch_sync_ms: Some(2_000),
            rch_compile_ms: value_ms.map(|v| v.saturating_sub(2_000)),
            outcome: out.clone(),
        };
        let parsed = parse_json(&rec.to_json()).expect("valid record JSON");
        validate_kill_wedge_01_json(&parsed)
            .unwrap_or_else(|e| panic!("case `{label}` record failed validation: {e}"));

        // Emit and validate §56.0 log line (`bead = "BD-069.01"`, `stage = "classify"`).
        let line = RunLine::check("BD-069.01", "classify", started)
            .input("record", b3::digest(rec.to_json().as_bytes()))
            .outcome(out.log_outcome())
            .render()
            .unwrap_or_else(|e| panic!("case `{label}` invalid §56.0 log: {e}"));
        assert!(line.contains("\"bead\":\"BD-069.01\""));
        assert!(line.contains("\"journey\":null"));
        assert!(line.contains("\"refusal\":null"));
        assert!(line.contains("\"policy\":null"));
    }

    // Planted §54.0 rule 7 rejections: merged `status`, `Unavailable`/`Pending` -> `PASS`,
    // and CGR-06 mutant classifier failing to fire at 91 s.
    let merged = parse_json(r#"{"kill_id":"KILL-WEDGE-01","status":"Stop"}"#).unwrap();
    assert!(
        validate_kill_wedge_01_json(&merged)
            .unwrap_err()
            .contains("§54.0 rule 7")
    );

    let unavail_pass = parse_json(
        r#"{"value_ms":null,"outcome_log":"PASS","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","fired":false,"test_disposition":"Unavailable","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&unavail_pass)
            .unwrap_err()
            .contains("never coerce to `PASS`")
    );

    let pending_pass = parse_json(
        r#"{"value_ms":null,"outcome_log":"PASS","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","fired":false,"test_disposition":"Pending","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&pending_pass)
            .unwrap_err()
            .contains("never coerce to `PASS`")
    );

    // Mutant classifier failing to fire on a planted 91 s record must be rejected by validator.
    let mutant_91s = parse_json(
        r#"{"value_ms":91000,"outcome_log":"FAIL","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","fired":false,"test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&mutant_91s)
            .unwrap_err()
            .contains("disagrees with measured 91000 ms")
    );

    // Non-integer `value_ms`, mismatched `band`, and `outcome_log: "PASS"` on TARGET-MISS must fail.
    let str_value = parse_json(
        r#"{"value_ms":"91000","outcome_log":"FAIL","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","fired":false,"test_disposition":"Pending","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&str_value)
            .unwrap_err()
            .contains("non-negative integer")
    );
    let bad_band = parse_json(
        r#"{"value_ms":65000,"outcome_log":"FAIL","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","band":"TARGET-MET","fired":false,"test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&bad_band)
            .unwrap_err()
            .contains("disagrees with measured 65000 ms")
    );
    let bad_outcome_log = parse_json(
        r#"{"value_ms":65000,"outcome_log":"PASS","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","band":"TARGET-MISS","fired":false,"test_disposition":"CriterionNotMet","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(
        validate_kill_wedge_01_json(&bad_outcome_log)
            .unwrap_err()
            .contains("outcome_log")
    );
}

/// BD-069.02 1,000-case seeded permutation-invariance property: reordering edits or runs never
/// changes the median per edit, the maximum across edits, or the KILL-WEDGE-01 classification.
#[test]
fn bd_069_02_property_permutation_invariance_1000_seeded_cases() {
    const MASTER_SEED: u64 = 0xBD69_0200_CAFE_BABE;
    let started = Instant::now();
    let mut state = MASTER_SEED;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };

    let boundary_pool: [u64; 8] = [
        59_000, 60_000, 60_001, 61_000, 90_000, 90_001, 91_000, 120_000,
    ];

    for case in 0..1_000u64 {
        let case_seed = next_u64();
        let n_edits = 2 + ((case_seed % 4) as usize);
        let mut original: Vec<(String, Vec<u64>)> = Vec::with_capacity(n_edits);
        for e in 0..n_edits {
            let mut runs = Vec::with_capacity(5);
            for _ in 0..5 {
                let r = next_u64();
                let val = if r % 3 == 0 {
                    boundary_pool[(r as usize) % boundary_pool.len()]
                } else {
                    (r % 130_000) + 1_000
                };
                runs.push(val);
            }
            original.push((format!("edit_{e}"), runs));
        }

        // Permute runs inside each edit AND permute the edit list itself.
        let mut permuted = original.clone();
        for (_, runs) in &mut permuted {
            for i in (1..runs.len()).rev() {
                let j = (next_u64() as usize) % (i + 1);
                runs.swap(i, j);
            }
        }
        for i in (1..permuted.len()).rev() {
            let j = (next_u64() as usize) % (i + 1);
            permuted.swap(i, j);
        }

        let agg_a = aggregate_edit_timings(&original).unwrap();
        let agg_b = aggregate_edit_timings(&permuted).unwrap();
        assert_eq!(
            agg_a, agg_b,
            "case {case} master_seed={MASTER_SEED} case_seed={case_seed}: permutation changed aggregation\norig={original:?}\nperm={permuted:?}"
        );
        assert_eq!(
            classify(&MeasurementState::MeasuredMs(agg_a.max_median_ms)),
            classify(&MeasurementState::MeasuredMs(agg_b.max_median_ms)),
            "case {case} case_seed={case_seed}: permutation changed classification"
        );
    }

    // Verify exact median edge cases (odd, even, ties).
    assert_eq!(
        median_ms(&[91_000, 59_000, 60_000, 90_000, 61_000]).unwrap(),
        61_000
    );
    assert_eq!(
        median_ms(&[60_000, 60_000, 90_000, 90_000]).unwrap(),
        75_000
    );
    assert!(median_ms(&[]).is_err());

    // Log the seeded property run per §56.0 rule 3 (`seed:<u64>` in `inputs`).
    let line = RunLine::check("BD-069.02", "property/permutation-1000", started)
        .input("seed", format!("seed:{MASTER_SEED}"))
        .outcome("PASS")
        .render()
        .expect("valid property log line");
    assert!(line.contains(&format!("seed:{MASTER_SEED}")));
}

/// BD-069.02 e2e dry-run on the two-crate fixture workspace: verifies edit-apply, byte-exact
/// revert (including on RAII drop), `Pending` classification (never `PASS`), and valid §56.0 log.
#[test]
fn bd_069_02_fixture_dry_run_edit_revert_and_56_0_log() {
    let tmp = ScratchDir::new("fixture");
    copy_dir(&fixture_workspace(), tmp.as_path());

    let file_a = tmp.join("crate_a/src/lib.rs");
    let file_b = tmp.join("crate_b/src/lib.rs");
    let orig_a = std::fs::read(&file_a).unwrap();
    let orig_b = std::fs::read(&file_b).unwrap();

    // RAII drop guard restores original bytes even without calling `.revert()`.
    {
        let _guard = EditGuard::apply_semantic_edit(&file_a, 777).unwrap();
        let mutated = std::fs::read(&file_a).unwrap();
        assert_ne!(mutated, orig_a, "semantic edit must mutate file");
        let mutated_str = String::from_utf8_lossy(&mutated);
        assert!(
            mutated_str.contains("__fchem_build_time_probe")
                && mutated_str.contains("core::hint::black_box"),
            "semantic probe function missing or not no_std-safe"
        );
        // Second apply while probe is still present must refuse dirty prior residue.
        assert!(
            EditGuard::apply_semantic_edit(&file_a, 778)
                .err()
                .is_some_and(|e| e.contains("dirty prior run"))
        );
    }
    assert_eq!(
        std::fs::read(&file_a).unwrap(),
        orig_a,
        "RAII Drop must revert file byte-for-byte"
    );

    // Run CLI `build-time --dry-run` against the two-crate fixture workspace.
    let rec_path = tmp.join("out/record.json");
    let log_path = tmp.join("out/measure.jsonl");
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "build-time",
            "--workspace-root",
            tmp.to_str().unwrap(),
            "--edit",
            "crate_a/src/lib.rs",
            "--edit",
            "crate_b/src/lib.rs",
            "--runs",
            "5",
            "--dry-run",
            "--json",
            "--out-record",
            rec_path.to_str().unwrap(),
            "--out-log",
            log_path.to_str().unwrap(),
        ])
        .output()
        .expect("spawn xtask build-time");
    assert!(
        out.status.success(),
        "dry-run failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    // Both edited files must be byte-identical to their originals.
    assert_eq!(std::fs::read(&file_a).unwrap(), orig_a);
    assert_eq!(std::fs::read(&file_b).unwrap(), orig_b);

    let parsed = parse_json(String::from_utf8_lossy(&out.stdout).trim()).expect("valid JSON");
    validate_kill_wedge_01_json(&parsed).expect("dry-run record satisfies §54.0 rule 7");
    let obj = parsed.as_object().unwrap();
    assert_eq!(obj["gate_id"].as_str(), Some(GATE_ID));
    assert_eq!(obj["value_ms"], JsonValue::Null);
    assert_eq!(obj["outcome_log"].as_str(), Some("PENDING"));
    let kw = obj["kill_wedge_01"].as_object().unwrap();
    assert_eq!(kw["test_disposition"].as_str(), Some("Pending"));
    assert_eq!(kw["scientific_conclusion"].as_str(), Some("Inconclusive"));
    assert_eq!(kw["portfolio_action"].as_str(), Some("Continue"));
    assert_eq!(kw["fired"], JsonValue::Bool(false));
    assert!(!kw.contains_key("status"));
    assert_eq!(
        std::fs::read_to_string(&rec_path).unwrap().trim(),
        String::from_utf8_lossy(&out.stdout).trim()
    );

    // Every emitted §56.0 log line validates cleanly via `validate_log_line`.
    let log_text = std::fs::read_to_string(&log_path).unwrap();
    let lines: Vec<&str> = log_text.lines().collect();
    assert_eq!(lines.len(), 2, "one log line per edit in dry-run");
    for (idx, line) in lines.iter().enumerate() {
        let findings: Vec<_> = validate_log_line(idx + 1, line)
            .into_iter()
            .filter(|f| !(f.field == "git_rev" && line.contains(UNRECORDED_REV)))
            .collect();
        assert!(findings.is_empty(), "invalid log line {idx}: {findings:?}");
        assert!(line.contains("\"bead\":\"BD-069.02\""));
        assert!(line.contains("\"outcome\":\"PENDING\""));
    }

    // Whole-second convenience helper sanity check.
    assert!(!classify_seconds(60).fired);
    assert!(classify_seconds(91).fired);

    // Simulated measured run across both edits: median(edit_a)=59s, median(edit_b)=92s -> max=92s fires KILL-WEDGE-01.
    // Crucially, `rch_sync_ms` and `rch_compile_ms` must report the worst edit (`crate_b`), not a pooled median across edits.
    let a_runs = [55_000u64, 62_000, 58_000, 60_000, 59_000];
    let b_runs = [95_000u64, 91_000, 92_000, 88_000, 93_000];
    let meas_opts = MeasureOpts {
        workspace_root: tmp.as_path().to_path_buf(),
        edits: vec!["crate_a/src/lib.rs".into(), "crate_b/src/lib.rs".into()],
        runs: 5,
        ..MeasureOpts::default()
    };
    let sim = run_measurement_with(&meas_opts, |_ws, edit, run_idx| {
        let (wall_ms, out_line) = if edit.contains("crate_a") {
            (
                a_runs[run_idx],
                "Remote build completed (sync 1.0s, build 58.0s, artifacts 0.1s)\n",
            )
        } else {
            (
                b_runs[run_idx],
                "Remote build completed (sync 4.0s, build 88.0s, artifacts 0.1s)\n",
            )
        };
        Ok(BuildRunOutput {
            exit_code: Some(0),
            wall_ms,
            combined_output: out_line.into(),
        })
    })
    .expect("simulated measurement succeeds");
    assert_eq!(sim.record.value_ms, Some(92_000));
    assert_eq!(sim.record.rch_sync_ms, Some(4_000));
    assert_eq!(sim.record.rch_compile_ms, Some(88_000));
    assert!(sim.record.outcome.fired);
    assert_eq!(sim.record.outcome.band, Band::KillFired);
    assert_eq!(sim.log_lines.len(), 10);
    validate_kill_wedge_01_json(&parse_json(&sim.record.to_json()).unwrap()).unwrap();
    assert_eq!(std::fs::read(&file_a).unwrap(), orig_a);
    assert_eq!(std::fs::read(&file_b).unwrap(), orig_b);

    // Simulated rch unreachable (exit 103 and RCH-E330 exit 120) yields Unavailable (never PASS) and reverts edited file.
    for (code, msg) in [
        (
            103,
            "[RCH] remote required; refusing local fallback (queue_timeout)",
        ),
        (120, "RCH-E330: disk admission refused"),
    ] {
        let unavail = run_measurement_with(&meas_opts, |_ws, _edit, _run| {
            Ok(BuildRunOutput {
                exit_code: Some(code),
                wall_ms: 1_200,
                combined_output: msg.into(),
            })
        })
        .expect("rch unreachable returns Unavailable record");
        assert_eq!(unavail.record.value_ms, None);
        assert_eq!(unavail.record.outcome.band, Band::Unavailable);
        assert_eq!(
            unavail.record.outcome.test_disposition,
            TestDisposition::Unavailable
        );
        assert_eq!(unavail.record.outcome.log_outcome(), "Unavailable");
        assert!(!unavail.record.outcome.fired);
        assert_eq!(std::fs::read(&file_a).unwrap(), orig_a);
        validate_kill_wedge_01_json(&parse_json(&unavail.record.to_json()).unwrap()).unwrap();
    }

    // Planted unmeasured-band drift (UNMEASURED-KILLED with fired=false or measured band with null value_ms) is rejected.
    let bad_unmeas = parse_json(
        r#"{"value_ms":null,"outcome_log":"PASS","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","band":"UNMEASURED-KILLED","fired":false,"test_disposition":"Unavailable","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(validate_kill_wedge_01_json(&bad_unmeas).is_err());
    let bad_null_meas = parse_json(
        r#"{"value_ms":null,"outcome_log":"PASS","kill_wedge_01":{"kill_id":"KILL-WEDGE-01","band":"TARGET-MET","fired":false,"test_disposition":"CriterionMet","scientific_conclusion":"Inconclusive","portfolio_action":"Continue","fallback":null}}"#,
    )
    .unwrap();
    assert!(validate_kill_wedge_01_json(&bad_null_meas).is_err());

    // Duplicate edit target or parent-dir path traversal is refused up front.
    let mut dup_opts = meas_opts.clone();
    dup_opts.edits = vec!["crate_a/src/lib.rs".into(), "crate_a/src/lib.rs".into()];
    assert!(
        run_measurement_with(&dup_opts, |_, _, _| unreachable!())
            .unwrap_err()
            .contains("duplicate edit target")
    );
    let mut esc_opts = meas_opts;
    esc_opts.edits = vec!["../outside.rs".into()];
    assert!(
        run_measurement_with(&esc_opts, |_, _, _| unreachable!())
            .unwrap_err()
            .contains("relative path inside workspace root")
    );
}

/// BD-069.06: exact millisecond boundaries (`59_999`, `60_000`, `60_001`, `90_000`, `90_001`),
/// planted `full=95.0s / exclude_xtask=35.0s` anti-disguise attribution, and stale-SHA freshness refusal.
#[test]
fn bd_069_06_threshold_boundaries_xtask_drag_and_sha_freshness() {
    use xtask::ci::build_time::{
        MeasurementState, classify, classify_with_xtask_drag, validate_build_time_record_freshness,
    };

    // 1. Exact integer-millisecond boundary sweep under §54.0 rule 7.
    let cases = [
        (59_999, Band::TargetMet, false, TestDisposition::CriterionMet, PortfolioAction::Continue),
        (60_000, Band::TargetMet, false, TestDisposition::CriterionMet, PortfolioAction::Continue),
        (60_001, Band::TargetMissed, false, TestDisposition::CriterionNotMet, PortfolioAction::Continue),
        (90_000, Band::TargetMissed, false, TestDisposition::CriterionNotMet, PortfolioAction::Continue),
        (90_001, Band::KillFired, true, TestDisposition::CriterionNotMet, PortfolioAction::Stop),
    ];
    for (ms, band, fired, disp, action) in cases {
        let o = classify(&MeasurementState::MeasuredMs(ms));
        assert_eq!(o.band, band, "ms={ms}");
        assert_eq!(o.fired, fired, "ms={ms}");
        assert_eq!(o.test_disposition, disp, "ms={ms}");
        assert_eq!(o.scientific_conclusion, ScientificConclusion::Inconclusive, "ms={ms}");
        assert_eq!(o.portfolio_action, action, "ms={ms}");
        assert_eq!(o.fallback.is_some(), fired, "ms={ms}");
    }

    // 2. Planted 1: full_workspace = 95.0 s, exclude_xtask = 35.0 s -> MUST fire KILL-WEDGE-01
    //    while accurately reporting xtask_delta = 60.0 s (60_000 ms).
    let (outcome, drag) = classify_with_xtask_drag(95_000, 35_000);
    assert!(outcome.fired, "95.0s full workspace MUST fire KILL-WEDGE-01");
    assert_eq!(outcome.band, Band::KillFired);
    assert_eq!(outcome.test_disposition, TestDisposition::CriterionNotMet);
    assert_eq!(outcome.portfolio_action, PortfolioAction::Stop);
    assert_eq!(drag.xtask_delta_ms, 60_000);
    assert!(
        outcome.detail.contains("exclude_xtask=35000 ms")
            && outcome.detail.contains("xtask_delta=60000 ms"),
        "detail must preserve attribution: {}",
        outcome.detail
    );

    // Planted disguise attempt: using exclude_xtask_ms (35_000) as `value_ms` while full is 95_000 -> REJECTED!
    let disguised_json = format!(
        r#"{{"value_ms":35000,"commit":"{}","outcome_log":"PASS","xtask_drag":{},"kill_wedge_01":{}}}"#,
        "a".repeat(40),
        drag.to_json_object(),
        classify(&MeasurementState::MeasuredMs(35_000)).to_json_object()
    );
    let disguised = parse_json(&disguised_json).unwrap();
    assert!(
        validate_kill_wedge_01_json(&disguised)
            .unwrap_err()
            .contains("exclude-xtask timing cannot replace"),
        "disguised exclude_xtask record must fail validation"
    );

    // 3. Planted 2: stale commit SHA in `build_time_record.json` -> fails freshness validator;
    //    matching commit SHA -> passes!
    let candidate = "b".repeat(40);
    let stale = "a".repeat(40);
    let fresh_json = format!(
        r#"{{"value_ms":95000,"commit":"{candidate}","outcome_log":"FAIL","xtask_drag":{},"kill_wedge_01":{}}}"#,
        drag.to_json_object(),
        outcome.to_json_object()
    );
    let stale_json = fresh_json.replace(&candidate, &stale);
    validate_build_time_record_freshness(&parse_json(&fresh_json).unwrap(), &candidate)
        .expect("matching candidate commit passes freshness validation");
    assert!(
        validate_build_time_record_freshness(&parse_json(&stale_json).unwrap(), &candidate)
            .unwrap_err()
            .contains("stale build_time_record.json"),
        "stale commit SHA must fail freshness validation"
    );
}

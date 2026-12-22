#![forbid(unsafe_code)]
//! Integration tests and PD-455 planted/honest arms for BD-018.01–BD-018.06
//! (`data/journeys/` layout, `journey.toml` schema, `xtask journey --check-schema`,
//! INV-WEDGE-01 identifier and constant-and-branch lints, and `xtask check-log`).
//!
//! Every planted arm MUST fail naming its rule; every honest control MUST pass. No test is
//! `#[ignore]`d (CGR-06).
//!
//! What green does NOT prove:
//! - Passing these tests does NOT implement the `xtask journey` execution runner, the `fchem-vv`
//!   M0 journey target, or `JourneyReceipt` emission (BD-064); every-merge CI or the 14-day freeze
//!   (BD-068); the physics/stoichiometry/refusal stage contents (BD-065, BD-066, BD-067); or the
//!   M1 `fchem-gym` runtime `JourneySpec` harness types (§37.2).
//! - Fixture tests run against `xtask/tests/fixtures/inv_wedge_01/` and ephemeral temp directories
//!   under `CARGO_TARGET_TMPDIR` and never mutate workspace crates or `Cargo.toml`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::journey::lint::{IdentifierList, WedgeRuleKind, lint_crate_dir};
use xtask::journey::schema::{
    Cadence, Phase, REQUIRED_JOURNEY_FILES, parse_and_validate_index, parse_and_validate_journey,
};
use xtask::json::{JsonValue, parse_json};
use xtask::schedule::Schedule;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("inv_wedge_01")
}

fn committed_schedule() -> Schedule {
    let raw = std::fs::read_to_string(repo_root().join("registries/schedule.toml")).unwrap();
    Schedule::parse(&raw).unwrap()
}

fn run_xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("failed to execute xtask binary")
}

#[test]
fn bd_018_01_data_journeys_layout_and_index_match_spec() {
    let jroot = repo_root().join("data/journeys");
    let index_raw = std::fs::read_to_string(jroot.join("INDEX.toml")).unwrap();
    let index = parse_and_validate_index("INDEX.toml", &index_raw).expect("valid INDEX.toml");

    // OPEN items and future M1 WEDGE-1A are documented in comments, and WEDGE-1A is not created.
    for note in [
        "OPEN-WEDGE-01",
        "OPEN-WEDGE-06",
        "OPEN-WEDGE-08",
        "WEDGE-1A",
    ] {
        assert!(index_raw.contains(note), "INDEX.toml missing note `{note}`");
    }
    assert!(
        !jroot.join("wedge-1a-tg-coupon").exists(),
        "M1 WEDGE-1A dir must not be created at M0"
    );
    assert!(
        jroot.join("recipes").is_dir(),
        "data/journeys/recipes/ missing"
    );
    assert!(
        jroot.join("SCHEMA.md").is_file(),
        "data/journeys/SCHEMA.md missing"
    );

    let ids: Vec<&str> = index.journeys.iter().map(|j| j.id.as_str()).collect();
    assert_eq!(ids, vec!["J-A-01", "J-B-01", "J-B-02"]);
    assert_eq!(index.journeys[0].aliases, vec!["J0-touch"]);
    assert_eq!(index.journeys[1].aliases, vec!["J0-network"]);
    assert_eq!(index.journeys[0].cadence, Cadence::EveryMerge);
    assert_eq!(index.journeys[1].cadence, Cadence::EveryMerge);
    assert_eq!(index.journeys[2].cadence, Cadence::EveryMerge);
    assert_eq!(index.journeys[0].first_phase, Phase::M0);
    assert_eq!(index.journeys[1].first_phase, Phase::M0);
    assert_eq!(index.journeys[2].first_phase, Phase::M0);
    assert_eq!(index.journeys[0].owning_gate, "G-WEDGE-01");
    assert_eq!(index.journeys[1].owning_gate, "G-WEDGE-00");
    assert_eq!(index.journeys[2].owning_gate, "G-WEDGE-00");

    for entry in &index.journeys {
        let dir = jroot.join(&entry.dir);
        assert!(dir.is_dir(), "missing dir {}", dir.display());
        for req in REQUIRED_JOURNEY_FILES {
            assert!(
                dir.join(req).is_file(),
                "missing required file {}/{}",
                entry.dir,
                req
            );
        }
        assert!(dir.join("tasks").is_dir());
        assert!(dir.join("expected").is_dir());
    }
}

#[test]
fn bd_018_03_check_schema_accepts_real_tree_and_honest_metadata() {
    let out = run_xtask(&[
        "journey",
        "--check-schema",
        "--journeys-dir",
        repo_root().join("data/journeys").to_str().unwrap(),
        "--schedule",
        repo_root()
            .join("registries/schedule.toml")
            .to_str()
            .unwrap(),
        "--metadata",
        fixture_dir()
            .join("honest_crate_path_metadata.json")
            .to_str()
            .unwrap(),
        "--json",
    ]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "real data/journeys failed --check-schema: stdout={stdout} stderr={stderr}"
    );
    let parsed = parse_json(stdout.trim()).expect("valid JSON verdict");
    let obj = parsed.as_object().unwrap();
    assert_eq!(obj.get("ok"), Some(&JsonValue::Bool(true)));
    assert_eq!(
        obj.get("journeys_checked").and_then(JsonValue::as_u64),
        Some(3)
    );
}

#[test]
fn bd_018_03_check_schema_rejects_all_six_defects_with_file_field_rule() {
    let sched = committed_schedule();
    let base_valid =
        std::fs::read_to_string(repo_root().join("data/journeys/j-b-01-network/journey.toml"))
            .unwrap();
    assert!(parse_and_validate_journey("j-b-01-network/journey.toml", &base_valid, &sched).is_ok());

    // 1. Missing required field (`cadence`).
    // Every defect must change the journey: a data edit that turns a mutation into a no-op fails here, not silently.
    let changed = |mutated: &str, defect: &str| {
        assert_ne!(
            mutated, base_valid,
            "defect {defect} no longer changes j-b-01-network/journey.toml"
        );
    };
    let missing_field = base_valid.replace("cadence = \"EveryMerge\"", "");
    changed(&missing_field, "1 (missing cadence)");
    let e1 = parse_and_validate_journey("missing.toml", &missing_field, &sched).unwrap_err();
    assert!(
        e1.iter().any(|f| f.file == "missing.toml"
            && f.field == "cadence"
            && f.rule == "journey-schema/missing-field"),
        "expected missing-field finding: {e1:?}"
    );

    // 2. Stage with empty `produces` (INV-WEDGE-02).
    let empty_prod = base_valid.replace(
        "produces = [\"formulation_id\", \"ingredient_licence_status\"]",
        "produces = []",
    );
    changed(&empty_prod, "2 (empty produces)");
    let e2 = parse_and_validate_journey("stub.toml", &empty_prod, &sched).unwrap_err();
    assert!(
        e2.iter().any(|f| f.file == "stub.toml"
            && f.field.contains("produces")
            && f.rule == "INV-WEDGE-02"),
        "expected INV-WEDGE-02 finding: {e2:?}"
    );

    // 3. Owner crate with no schedule row (the identity stage's owner, fchem-formulation since BD-065.03).
    let bad_owner = base_valid.replacen(
        "owner_crate = \"fchem-formulation\"",
        "owner_crate = \"fchem-ghost\"",
        1,
    );
    changed(&bad_owner, "3 (unscheduled owner)");
    let e3 = parse_and_validate_journey("ghost.toml", &bad_owner, &sched).unwrap_err();
    assert!(
        e3.iter().any(|f| f.file == "ghost.toml"
            && f.field.contains("owner_crate")
            && f.rule == "journey-schema/unscheduled-owner-crate"),
        "expected unscheduled-owner-crate finding: {e3:?}"
    );

    // 4. Outcome not in the enum (INV-WEDGE-03).
    let bad_outcome = base_valid.replace("M0 = [\"Evaluated\"]", "M0 = [\"BogusOutcome\"]");
    changed(&bad_outcome, "4 (bogus outcome)");
    let e4 = parse_and_validate_journey("bad_out.toml", &bad_outcome, &sched).unwrap_err();
    assert!(
        e4.iter().any(|f| f.file == "bad_out.toml"
            && f.field.contains("allowed")
            && f.rule == "INV-WEDGE-03"),
        "expected INV-WEDGE-03 finding: {e4:?}"
    );

    // 5. Journey with no null arms claiming a non-Indeterminate outcome (INV-WEDGE-06).
    let no_nulls = base_valid.replace("nulls = [\"NULL-0\", \"NULL-R\"]", "nulls = []");
    changed(&no_nulls, "5 (no nulls)");
    let e5 = parse_and_validate_journey("no_nulls.toml", &no_nulls, &sched).unwrap_err();
    assert!(
        e5.iter().any(|f| f.file == "no_nulls.toml"
            && f.field.contains("allowed")
            && f.rule == "INV-WEDGE-06"),
        "expected INV-WEDGE-06 finding: {e5:?}"
    );

    // 6. Flagship name in a crate path (INV-WEDGE-01) via real CLI.
    let out6 = run_xtask(&[
        "journey",
        "--check-schema",
        "--journeys-dir",
        repo_root().join("data/journeys").to_str().unwrap(),
        "--schedule",
        repo_root()
            .join("registries/schedule.toml")
            .to_str()
            .unwrap(),
        "--metadata",
        fixture_dir()
            .join("planted_crate_path_metadata.json")
            .to_str()
            .unwrap(),
    ]);
    assert!(
        !out6.status.success(),
        "PD-455 plant not detected: flagship crate path passed"
    );
    let err6 = String::from_utf8_lossy(&out6.stderr);
    assert!(
        err6.contains("INV-WEDGE-01/crate-path") && err6.contains("fchem-softtouch"),
        "expected crate-path finding naming file and rule, got: {err6}"
    );
}

#[test]
fn bd_018_03_missing_or_unreadable_schedule_refuses_nonzero() {
    let missing = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nonexistent_schedule_{}.toml", std::process::id()));
    let out = run_xtask(&[
        "journey",
        "--check-schema",
        "--journeys-dir",
        repo_root().join("data/journeys").to_str().unwrap(),
        "--schedule",
        missing.to_str().unwrap(),
        "--metadata",
        fixture_dir()
            .join("honest_crate_path_metadata.json")
            .to_str()
            .unwrap(),
    ]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "missing schedule.toml must exit 2, got {:?} stderr={}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bd_018_04_workspace_inv_wedge_01_lint_passes_real_repo() {
    let out = run_xtask(&["journey", "--check-schema", "--lint"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "live workspace failed `journey --check-schema --lint`: stdout={stdout} stderr={stderr}"
    );
}

#[test]
fn bd_018_05_pd_455_arm1_constant_branch_planted_fails_and_foam_morphology_passes() {
    let sched = committed_schedule();
    let ids = IdentifierList::load(
        Some(&repo_root().join("data/journeys")),
        Some(&repo_root().join("registries/confidential_labels.toml")),
    )
    .unwrap();

    // Two unrelated fixture journeys (not in INDEX.toml) consume FoamMorphology via explicit inputs.
    let index_raw = std::fs::read_to_string(repo_root().join("data/journeys/INDEX.toml")).unwrap();
    for consumer in ["consumer_journey_alpha", "consumer_journey_beta"] {
        let jraw =
            std::fs::read_to_string(fixture_dir().join(consumer).join("journey.toml")).unwrap();
        let spec = parse_and_validate_journey(consumer, &jraw, &sched)
            .expect("fixture consumer journey must validate");
        assert!(
            !index_raw.contains(&spec.id),
            "fixture journey `{}` must not live in INDEX.toml",
            spec.id
        );
        assert!(
            spec.stages
                .iter()
                .any(|s| s.inputs.iter().any(|inp| inp.contains("FoamMorphology("))),
            "fixture journey `{}` must consume FoamMorphology through explicit inputs",
            spec.id
        );
    }

    // Honest control: FoamMorphology passes both identifier and constant-and-branch lints.
    let honest = lint_crate_dir(
        "fchem-cellular-solid-fixture",
        &fixture_dir().join("honest_foam_morphology"),
        Some("crates/fchem-cellular-solid-fixture"),
        true,
        &ids,
    )
    .unwrap();
    assert!(
        honest.is_empty(),
        "honest FoamMorphology control falsely flagged: {honest:?}"
    );

    // Planted defect: generic model branching on TaskId == "TASK-J-A-01-02" MUST fail.
    let planted = lint_crate_dir(
        "fchem-thermal-model-fixture",
        &fixture_dir().join("planted_task_id_branch"),
        Some("crates/fchem-thermal-model-fixture"),
        true,
        &ids,
    )
    .unwrap();
    assert!(
        planted
            .iter()
            .any(|f| f.rule == WedgeRuleKind::ConstantOrBranch),
        "PD-455 plant not detected: TaskId branch passed ({planted:?})"
    );
}

#[test]
fn bd_018_05_pd_455_arm2_cfg_softtouch_fails_and_scientific_names_pass() {
    let ids = IdentifierList::load(
        Some(&repo_root().join("data/journeys")),
        Some(&repo_root().join("registries/confidential_labels.toml")),
    )
    .unwrap();

    // Planted defect: cfg(feature = "softtouch") MUST fail the identifier lint.
    let planted = lint_crate_dir(
        "fchem-surface-fixture",
        &fixture_dir().join("planted_cfg_softtouch"),
        Some("crates/fchem-surface-fixture"),
        true,
        &ids,
    )
    .unwrap();
    assert!(
        planted.iter().any(|f| f.rule == WedgeRuleKind::CfgFeature),
        "PD-455 plant not detected: cfg(feature = \"softtouch\") passed ({planted:?})"
    );

    // Honest control: all six permitted scientific names pass.
    let honest = lint_crate_dir(
        "fchem-polymer-network-fixture",
        &fixture_dir().join("honest_scientific_names"),
        Some("crates/fchem-polymer-network-fixture"),
        true,
        &ids,
    )
    .unwrap();
    assert!(
        honest.is_empty(),
        "honest scientific-names fixture falsely flagged: {honest:?}"
    );
}

#[test]
fn bd_018_05_pd_455_arm4_malformed_journey_fails_cli_check_schema() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd_018_malformed_tree_{}", std::process::id()));
    let bad_dir = tmp.join("j-a-01-touch");
    std::fs::create_dir_all(bad_dir.join("tasks")).unwrap();
    std::fs::create_dir_all(bad_dir.join("expected")).unwrap();
    std::fs::create_dir_all(tmp.join("recipes")).unwrap();
    std::fs::copy(
        repo_root().join("data/journeys/INDEX.toml"),
        tmp.join("INDEX.toml"),
    )
    .unwrap();
    std::fs::copy(
        fixture_dir().join("planted_malformed_journey.toml"),
        bad_dir.join("journey.toml"),
    )
    .unwrap();

    let out = run_xtask(&[
        "journey",
        "--check-schema",
        "--journeys-dir",
        tmp.to_str().unwrap(),
        "--schedule",
        repo_root()
            .join("registries/schedule.toml")
            .to_str()
            .unwrap(),
        "--metadata",
        fixture_dir()
            .join("honest_crate_path_metadata.json")
            .to_str()
            .unwrap(),
    ]);
    assert!(
        !out.status.success(),
        "PD-455 plant not detected: malformed journey.toml passed --check-schema"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("INV-WEDGE-02")
            && stderr.contains("INV-WEDGE-03")
            && stderr.contains("journey-schema/unscheduled-owner-crate"),
        "malformed journey.toml missed expected rules: {stderr}"
    );
}

#[test]
fn bd_018_06_check_log_cli_validates_samples_and_rejects_planted_bad_lines() {
    let valid_path = fixture_dir().join("sample_logs_valid.jsonl");
    let ok = run_xtask(&["check-log", valid_path.to_str().unwrap(), "--json"]);
    let ok_out = String::from_utf8_lossy(&ok.stdout);
    let ok_err = String::from_utf8_lossy(&ok.stderr);
    assert!(
        ok.status.success(),
        "valid sample log failed check-log: stdout={ok_out} stderr={ok_err}"
    );
    let v = parse_json(ok_out.trim()).unwrap();
    let vo = v.as_object().unwrap();
    assert_eq!(vo.get("ok"), Some(&JsonValue::Bool(true)));
    assert_eq!(vo.get("lines_checked").and_then(JsonValue::as_u64), Some(5));

    // Also verify `log --check` alias matches.
    let alias = run_xtask(&["log", "--check", valid_path.to_str().unwrap()]);
    assert!(alias.status.success());

    // Planted bad lines MUST fail and flag every planted line (1..=7).
    let bad_path = fixture_dir().join("sample_logs_planted_bad.jsonl");
    let bad = run_xtask(&["check-log", bad_path.to_str().unwrap(), "--json"]);
    assert_eq!(
        bad.status.code(),
        Some(1),
        "planted bad log must exit 1, got {:?}",
        bad.status.code()
    );
    let bad_out = String::from_utf8_lossy(&bad.stdout);
    let bv = parse_json(bad_out.trim()).unwrap();
    let bo = bv.as_object().unwrap();
    assert_eq!(bo.get("ok"), Some(&JsonValue::Bool(false)));
    assert_eq!(bo.get("lines_checked").and_then(JsonValue::as_u64), Some(7));
    assert_eq!(bo.get("failed_lines").and_then(JsonValue::as_u64), Some(7));
    for needle in [
        "log-schema/missing-field",
        "log-schema/invalid-git-rev",
        "log-schema/invalid-outcome",
        "log-schema/invalid-policy",
        "log-schema/invalid-inputs",
        "log-schema/refusal-required",
        "log-schema/invalid-budget",
    ] {
        assert!(
            bad_out.contains(needle),
            "planted bad log missing expected rule `{needle}`: {bad_out}"
        );
    }

    // Empty file fails closed (exit 1); missing file exits 2. The empty file is a scratch one: the checked-in journey
    // transcript is populated since BD-067.08, and it must pass the same check.
    let empty_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("g_inv_wedge_01_empty.jsonl");
    std::fs::write(&empty_path, b"").expect("write scratch empty log");
    let empty = run_xtask(&["check-log", empty_path.to_str().unwrap()]);
    assert_eq!(empty.status.code(), Some(1));
    let transcript = repo_root().join("data/journeys/j-a-01-touch/transcript.jsonl");
    let checked = run_xtask(&["check-log", transcript.to_str().unwrap()]);
    assert_eq!(
        checked.status.code(),
        Some(0),
        "the checked-in transcript fails check-log: {}",
        String::from_utf8_lossy(&checked.stdout)
    );
    let missing = run_xtask(&["check-log", "/no/such/path/missing.jsonl"]);
    assert_eq!(missing.status.code(), Some(2));
}

#[test]
fn bd_078_01_check_log_validates_gated_outcome_and_delivery_logs() {
    for rel in [
        "docs/delivery/BD-027/bd_027_18_log.jsonl",
        "docs/delivery/BD-027/bd_027_19_log.jsonl",
        "docs/delivery/BD-078/bd_078_01_log.jsonl",
        "docs/delivery/BD-128/bd_128_01_log.jsonl",
        "docs/delivery/BD-453/bd_453_01_log.jsonl",
        "docs/delivery/BD-453/bd_453_02_log.jsonl",
        "docs/delivery/BD-453/bd_453_03_log.jsonl",
        "docs/delivery/BD-453/bd_453_04_log.jsonl",
        "docs/delivery/BD-453/bd_453_05_log.jsonl",
        "docs/delivery/BD-453/bd_453_06_log.jsonl",
        "docs/delivery/BD-557/bd_557_01_log.jsonl",
        "docs/delivery/FW-68/log.jsonl",
        "docs/delivery/FW-70/log.jsonl",
    ] {
        let p = repo_root().join(rel);
        let res = run_xtask(&["check-log", p.to_str().unwrap(), "--json"]);
        let out = String::from_utf8_lossy(&res.stdout);
        let err = String::from_utf8_lossy(&res.stderr);
        assert!(
            res.status.success(),
            "delivery log `{rel}` failed check-log: stdout={out} stderr={err}"
        );
    }
    for dir in [
        "docs/delivery/BD-096",
        "docs/delivery/BD-120",
        "docs/delivery/BD-124",
        "docs/delivery/BD-125",
        "docs/delivery/BD-127",
        "docs/delivery/BD-131",
        "docs/delivery/BD-140",
        "docs/delivery/BD-158",
        "docs/delivery/BD-451",
        "docs/delivery/BD-453",
        "docs/delivery/BD-459",
        "docs/delivery/BD-502",
        "docs/delivery/BD-556",
        "docs/delivery/BD-557",
        "docs/delivery/BD-559",
        "docs/delivery/BD-560",
    ] {
        let full = repo_root().join(dir);
        let Ok(rd) = std::fs::read_dir(&full) else {
            continue;
        };
        let mut logs: Vec<_> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
            .collect();
        logs.sort();
        for p in logs {
            let res = run_xtask(&["check-log", p.to_str().unwrap(), "--json"]);
            let out = String::from_utf8_lossy(&res.stdout);
            let err = String::from_utf8_lossy(&res.stderr);
            assert!(
                res.status.success(),
                "delivery log `{}` failed check-log: stdout={out} stderr={err}",
                p.display()
            );
        }
    }
}

#![forbid(unsafe_code)]
//! `BD-131.01`: Declare `J-B-02` under the `J0-touch` contract (one `journey.toml` schema,
//! §37.1 rules, §37.3 RULE 1.1 envelope, `INDEX.toml` id/alias, `fchem.passport.v1`, one-schema
//! planted rejection of a J-B-02-only key, and double-hash `spec_hash` determinism).

use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::journey::b3;
use xtask::journey::run::{bundle_files, encode_bundle};
use xtask::journey::schema::{
    AllowedOutcome, Cadence, Phase, RULE_1_1_MAX_CORES, RULE_1_1_MAX_RSS_MIB, RULE_1_1_MAX_WALL_S,
    parse_and_validate_index, parse_and_validate_journey,
};
use xtask::schedule::Schedule;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

fn committed_schedule() -> Schedule {
    let raw = std::fs::read_to_string(repo_root().join("registries/schedule.toml")).unwrap();
    Schedule::parse(&raw).unwrap()
}

#[test]
fn bd_131_01_jb02_and_j0_touch_share_one_schema_and_rule_1_1_contract() {
    let root = repo_root();
    let sched = committed_schedule();

    // 1. Real CLI `xtask journey --check-schema` accepts BOTH J-B-02 and J0-touch under one schema.
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "journey",
            "--check-schema",
            "--journeys-dir",
            root.join("data/journeys").to_str().unwrap(),
            "--schedule",
            root.join("registries/schedule.toml").to_str().unwrap(),
            "--metadata",
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/inv_wedge_01/honest_crate_path_metadata.json")
                .to_str()
                .unwrap(),
            "--json",
        ])
        .current_dir(&root)
        .output()
        .expect("run xtask journey --check-schema");
    assert!(
        out.status.success(),
        "journey --check-schema failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    // 2. Parse INDEX.toml, J-B-02, and J-A-01 (J0-touch) through the exact same validator.
    let index_raw = std::fs::read_to_string(root.join("data/journeys/INDEX.toml")).unwrap();
    let index = parse_and_validate_index("INDEX.toml", &index_raw).expect("valid INDEX.toml");
    let jb02_entry = index
        .journeys
        .iter()
        .find(|j| j.id == "J-B-02")
        .expect("J-B-02 row in INDEX.toml");
    assert_eq!(jb02_entry.dir, "j-b-02-coating-refusal");
    assert_eq!(jb02_entry.cadence, Cadence::EveryMerge);
    assert_eq!(jb02_entry.owning_gate, "G-WEDGE-00");

    let jb02_raw =
        std::fs::read_to_string(root.join("data/journeys/j-b-02-coating-refusal/journey.toml"))
            .unwrap();
    let ja01_raw =
        std::fs::read_to_string(root.join("data/journeys/j-a-01-touch/journey.toml")).unwrap();

    let jb02 =
        parse_and_validate_journey("j-b-02-coating-refusal/journey.toml", &jb02_raw, &sched)
            .expect("J-B-02 validates");
    let ja01 = parse_and_validate_journey("j-a-01-touch/journey.toml", &ja01_raw, &sched)
        .expect("J0-touch validates");

    assert_eq!(jb02.schema_version, ja01.schema_version);
    assert_eq!(jb02.schema_version, "fchem.journey.v1");
    assert_eq!(jb02.id, jb02_entry.id);
    assert_eq!(jb02.aliases, jb02_entry.aliases);
    assert_eq!(jb02.cadence, Cadence::EveryMerge);

    // 3. §37.3 RULE 1.1 envelope per run stage, retries charged cumulatively.
    assert!(jb02.budget.per_run_wall_s <= RULE_1_1_MAX_WALL_S);
    assert!(jb02.budget.per_run_rss_mib <= RULE_1_1_MAX_RSS_MIB);
    assert!(jb02.budget.per_run_cores <= RULE_1_1_MAX_CORES);
    assert!(jb02.budget.retries_charged);
    // J-B-02 has no worker or child-process stage.
    assert!(
        !jb02
            .stages
            .iter()
            .any(|s| s.owner_crate.contains("worker") || s.owner_crate.contains("fsim-client")),
        "J-B-02 must declare no worker stage"
    );

    // 4. M1 allowed outcomes per stage (expected Refused(FCHEM-DUR-SERVICE-LIFE) green).
    let stage = |name: &str| {
        jb02.stages
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("missing J-B-02 stage `{name}`"))
    };
    assert_eq!(
        stage("requirement_parse").allowed.get(&Phase::M1),
        Some(&vec![AllowedOutcome::Evaluated])
    );
    assert_eq!(
        stage("mr47_refusal").allowed.get(&Phase::M1),
        Some(&vec![AllowedOutcome::Refused(
            "FCHEM-DUR-SERVICE-LIFE".to_owned()
        )])
    );
    assert_eq!(stage("dur0_screen").first_phase, Phase::M2);
    assert_eq!(
        stage("measurement_plan").allowed.get(&Phase::M1),
        Some(&vec![AllowedOutcome::Evaluated])
    );
    let passport = stage("passport");
    assert_eq!(passport.owner_crate, "fchem-gym");
    assert_eq!(passport.first_phase, Phase::M1);
    assert_eq!(
        passport.allowed.get(&Phase::M1),
        Some(&vec![AllowedOutcome::Evaluated])
    );
}

#[test]
fn bd_131_01_planted_jb02_only_key_fails_shared_schema() {
    let sched = committed_schedule();
    let jb02_raw = std::fs::read_to_string(
        repo_root().join("data/journeys/j-b-02-coating-refusal/journey.toml"),
    )
    .unwrap();
    let planted = format!(
        "jb02_coating_special_knob = \"forked\"\n{jb02_raw}"
    );
    let errs = parse_and_validate_journey("j-b-02-planted/journey.toml", &planted, &sched)
        .expect_err("planted J-B-02-only key must be rejected by shared schema (CGR-06)");
    assert!(
        errs.iter()
            .any(|f| f.field == "jb02_coating_special_knob"
                && f.rule == "journey-schema/unknown-field"),
        "expected journey-schema/unknown-field on planted key, got: {errs:?}"
    );
}

#[test]
fn bd_131_01_determinism_spec_hash_stable_and_matches_contract_record() {
    let root = repo_root();
    let jb02_dir = root.join("data/journeys/j-b-02-coating-refusal");

    let hash_once = || {
        let files = bundle_files(&jb02_dir).expect("bundle J-B-02");
        let encoded = encode_bundle(&files);
        format!("b3:{}", b3::hex(&b3::hash(&encoded)))
    };
    let h1 = hash_once();
    let h2 = hash_once();
    assert_eq!(h1, h2, "J-B-02 spec_hash must be deterministic across hashes");

    let rec = std::fs::read_to_string(root.join("docs/delivery/BD-131/jb02_contract_record.toml"))
        .expect("read jb02_contract_record.toml");
    assert!(
        rec.contains(&format!("spec_hash = \"{h1}\"")),
        "contract record spec_hash must match live bundle hash `{h1}`"
    );
    for needle in [
        "passport_schema = \"fchem.passport.v1\"",
        "cadence = \"EveryMerge\"",
        "mr47_refusal = \"Refused(FCHEM-DUR-SERVICE-LIFE)\"",
        "max_rss_mib = 16384",
        "max_cores = 8",
        "max_wall_s = 3600",
    ] {
        assert!(rec.contains(needle), "contract record missing `{needle}`");
    }
}

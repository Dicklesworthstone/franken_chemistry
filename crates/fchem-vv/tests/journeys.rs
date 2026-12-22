//! The `fchem-vv` journey target (BD-064.03, BD-064.06). `cargo xtask journey run <ID>` runs this target with the
//! journey's canonical bundle in `FCHEM_JOURNEY_BUNDLE` (see `fchem_vv::journey::entry`) and collects the JSON lines and
//! the `fchem-journey-receipt` line it prints. Run without a request (an ordinary `cargo test`), it runs the checked-in
//! fixture journey `xtask/tests/fixtures/journeys/j-z-01-fixture` in process and checks the receipt's shape.
//!
//! In request mode the test passes when the journey ran and printed a receipt, whatever its colour: judging the colour
//! is the runner's (`xtask journey run` exits non-zero on red). Green does NOT prove a maintained journey is green.
//! A requested run also loads the ledger inputs `xtask journey run` sends (registered invalidation events and the
//! baseline receipt) and applies the outcome ratchet before printing (BD-068.01; `fchem_vv::journey::ledger`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::entry::{self, Request};
use fchem_vv::journey::ledger;
use fchem_vv::journey::receipt::{JourneyReceipt, Json, StageRecord};
use fchem_vv::journey::runner::{HostClass, RunConfig};
use fchem_vv::journey::{Coverage, IntegrityStatus, JourneyVerdict, Phase, StageOutcome, stages};

fn fixture_request() -> Request {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../xtask/tests/fixtures/journeys/j-z-01-fixture");
    Request {
        bundle: Bundle::from_dir(&dir).expect("fixture journey dir"),
        id: Some("J-Z-01".into()),
        config: RunConfig {
            phase: Phase::M0,
            host: entry::local_host(),
            max_attempts: 2,
            claims_rows: Default::default(),
            invalidations: Vec::new(),
            events: fchem_vv::journey::invalidation::EventRegister::new(),
            git_rev: fchem_vv::harness::log::git_rev(),
            toolchain: "unrecorded".into(),
            crates_linked: [
                "fchem-admit",
                "fchem-claim",
                "fchem-formulation",
                "fchem-packs",
                "fchem-runtime",
                "fchem-specimen",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            profile: None,
            corpus: None,
            rights: None,
        },
        bead: None,
    }
}

#[test]
fn journey_target() {
    let (request, requested) = match entry::request_from_env() {
        Ok(Some(r)) => (r, true),
        Ok(None) => (fixture_request(), false),
        Err(e) => panic!("journey request refused: {e}"),
    };
    if requested {
        // BD-068.01: a requested run loads the ledger's registered events and baseline and applies the outcome
        // ratchet before its receipt is printed (`fchem_vv::journey::ledger`).
        let inputs = ledger::inputs_from_env()
            .unwrap_or_else(|e| panic!("journey ledger inputs refused: {e}"));
        let ratcheted = ledger::execute(&request, &stages::library(), &inputs)
            .unwrap_or_else(|e| panic!("journey did not run: {e}"));
        ledger::print(&ratcheted).expect("print the journey lines, receipt and ratchet summary");
        return;
    }
    let executed = entry::execute(&request, &stages::library())
        .unwrap_or_else(|e| panic!("journey did not run: {e}"));
    entry::print(&executed).expect("print the journey lines and receipt");
    let r = &executed.receipt;
    let kinds: Vec<&str> = r.stages.iter().map(|s| s.outcome.label()).collect();
    assert_eq!(kinds, ["Evaluated", "Refused", "Absent"], "{r:?}");
    assert_eq!(
        r.stages[1].outcome.refusal(),
        Some("FCHEM-DATA-ROLE-DESTINATION"),
        "pack-role-check: {:?}",
        r.stages[1].outcome
    );
    assert!(matches!(r.stages[2].outcome, StageOutcome::Absent { .. }));
    assert_eq!(
        r.properties.get("origin_class").map(String::as_str),
        Some("Computed")
    );
    assert_eq!(
        r.crates_exercised
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["fchem-claim", "fchem-packs"]
    );
    assert_eq!(r.coverage, Coverage::Gap(vec!["verdict".into()]));
    assert_eq!(r.verdict(), JourneyVerdict::Green, "{:?}", r.verdict());
    assert!(matches!(
        entry::local_host(),
        HostClass::MacosDev | HostClass::Unqualified(_)
    ));
}

// ---------------------------------------------------------------------------
// BD-096.04: M0 committed receipt replay check (ADR-106 split; §44.2 row 26)
// ---------------------------------------------------------------------------

/// §45.5 replay scope for the M0 journey replay check on the OPEN-SUB-102 single-ISA branch
/// (weakest owner among M0 stages).
const REPLAY_SCOPE: &str = "same-isa";
/// ADR-106 canonical domain tag for `ScientificResult` digests (excludes `ExecutionReceipt`).
const SCIENTIFIC_STAGE_DOMAIN: &str = "org.franken-chemistry.vv.scientific-stage.adr-106.v1";
const SCIENTIFIC_RECEIPT_DOMAIN: &str = "org.franken-chemistry.vv.scientific-receipt.adr-106.v1";

/// §44.2 row 26 exact normal `fchem-*` dependencies of `fchem-vv` (`check-layers`).
const VV_EXACT_SIX_DEPS: [&str; 6] = [
    "fchem-admit",
    "fchem-claim",
    "fchem-formulation",
    "fchem-packs",
    "fchem-runtime",
    "fchem-specimen",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReplayMismatch {
    stage: String,
    expected_digest: String,
    reproduced_digest: String,
    detail: String,
}

#[derive(Debug, Clone)]
struct ReplayReport {
    receipt_hash: String,
    scientific_digest: String,
    replay_scope: &'static str,
    stage_digests: Vec<(String, String)>,
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn workspace_claims_rows() -> BTreeSet<String> {
    let path = workspace_root().join("fchem-claims.json");
    let text = std::fs::read_to_string(&path).expect("fchem-claims.json");
    let Ok(Json::Obj(root)) = Json::parse(&text) else {
        panic!("fchem-claims.json does not parse as an object");
    };
    let Some(Json::Arr(rows)) = root.get("rows") else {
        panic!("fchem-claims.json has no rows array");
    };
    rows.iter()
        .map(|row| {
            let Json::Obj(r) = row else {
                panic!("a row is not an object");
            };
            let field = |k: &str| match r.get(k) {
                Some(Json::Str(s)) => s.clone(),
                _ => panic!("row lacks {k}"),
            };
            format!(
                "{}/{}/{}",
                field("subject_family"),
                field("numerical_image"),
                field("qoi")
            )
        })
        .collect()
}

/// Normalize build/attempt-bound `fchem:admission-receipt:<64hex>` handles per ADR-106 (§22.4, §29.6
/// G-GYM-14): `fchem-admit::receipt_id` embeds `CODE_admit` (build.rs source tree hash), `CHECK_TOOLCHAIN`
/// (`rustc -V` + `TARGET`) and `sequence`, making each handle an attempt/build handle rather than a
/// cross-revision scientific value. Strictly verifies every occurrence is followed by 64 lowercase hex digits
/// before normalizing the hex payload; every scientific quantity, rational, table hash, formulation ID,
/// refusal digest and policy fingerprint stays verbatim.
fn normalize_attempt_handles(s: &str) -> String {
    const PREFIX: &str = "fchem:admission-receipt:";
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(idx) = rest.find(PREFIX) {
        out.push_str(&rest[..idx]);
        let after = &rest[idx + PREFIX.len()..];
        let hex_len = after
            .bytes()
            .take(64)
            .take_while(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            .count();
        if hex_len == 64 {
            out.push_str("fchem:admission-receipt:<handle>");
            rest = &after[64..];
        } else {
            out.push_str(PREFIX);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Canonical `ScientificResult` digest for one stage (ADR-106).
/// Explicitly EXCLUDES execution-record fields (`attempts`, `charged_ms`, `spans`, `execution`),
/// reachability trace lists (`consumed`), and build/toolchain-bound `fchem:admission-receipt:<64hex>`
/// handles while strictly hashing every scientific outcome, colour, policy fingerprint, and observable.
fn scientific_stage_digest(stage: &StageRecord) -> String {
    let mut map = BTreeMap::new();
    map.insert("name".to_owned(), Json::Str(stage.name.clone()));
    map.insert(
        "owner_crate".to_owned(),
        Json::Str(stage.owner_crate.clone()),
    );
    let outcome_json = match &stage.outcome {
        StageOutcome::Evaluated => {
            let mut m = BTreeMap::new();
            m.insert("kind".to_owned(), Json::Str("Evaluated".into()));
            Json::Obj(m)
        }
        StageOutcome::Refused { code, decides } => {
            let mut m = BTreeMap::new();
            m.insert("kind".to_owned(), Json::Str("Refused".into()));
            m.insert("code".to_owned(), Json::Str(code.clone()));
            m.insert("decides".to_owned(), Json::Str(decides.clone()));
            Json::Obj(m)
        }
        StageOutcome::Indeterminate { flipping } => {
            let mut m = BTreeMap::new();
            m.insert("kind".to_owned(), Json::Str("Indeterminate".into()));
            m.insert(
                "flipping".to_owned(),
                Json::Arr(flipping.iter().cloned().map(Json::Str).collect()),
            );
            Json::Obj(m)
        }
        StageOutcome::Absent { crate_name } => {
            let mut m = BTreeMap::new();
            m.insert("kind".to_owned(), Json::Str("Absent".into()));
            m.insert("crate_name".to_owned(), Json::Str(crate_name.clone()));
            Json::Obj(m)
        }
        StageOutcome::Failed { error } => {
            let mut m = BTreeMap::new();
            m.insert("kind".to_owned(), Json::Str("Failed".into()));
            m.insert("error".to_owned(), Json::Str(error.clone()));
            Json::Obj(m)
        }
    };
    map.insert("outcome".to_owned(), outcome_json);
    map.insert(
        "verdict".to_owned(),
        Json::Str(stage.verdict.label().to_owned()),
    );
    map.insert(
        "produced".to_owned(),
        Json::Arr(
            stage
                .produced
                .iter()
                .map(|p| {
                    let mut m = BTreeMap::new();
                    m.insert("key".to_owned(), Json::Str(p.key.clone()));
                    m.insert("kind".to_owned(), Json::Str(p.kind.clone()));
                    m.insert(
                        "value".to_owned(),
                        p.value
                            .as_ref()
                            .map_or(Json::Null, |v| Json::Str(normalize_attempt_handles(v))),
                    );
                    m.insert(
                        "claims_row".to_owned(),
                        p.claims_row
                            .as_ref()
                            .map_or(Json::Null, |v| Json::Str(v.clone())),
                    );
                    Json::Obj(m)
                })
                .collect(),
        ),
    );
    map.insert(
        "claim_colour".to_owned(),
        stage
            .claim_colour
            .as_ref()
            .map_or(Json::Null, |s| Json::Str(s.clone())),
    );
    map.insert(
        "admission_policy".to_owned(),
        stage
            .admission_policy
            .as_ref()
            .map_or(Json::Null, |s| Json::Str(s.clone())),
    );
    let canonical = Json::Obj(map).render();
    let h = fs_blake3::hash_domain(SCIENTIFIC_STAGE_DOMAIN, canonical.as_bytes());
    format!("b3:{h}")
}

/// Canonical `ScientificResult` digest for a whole receipt (ADR-106).
/// Explicitly EXCLUDES `git_rev`, `toolchain`, `host`, `execution`, `budget_used`,
/// `crates_linked`, `crates_exercised`, `replay`, and per-stage execution fields (`attempts`, `charged_ms`, `spans`).
fn scientific_receipt_digest(receipt: &JourneyReceipt) -> String {
    let mut map = BTreeMap::new();
    map.insert("journey".to_owned(), Json::Str(receipt.journey.clone()));
    map.insert(
        "profile".to_owned(),
        receipt
            .profile
            .as_ref()
            .map_or(Json::Null, |p| Json::Str(p.clone())),
    );
    map.insert("phase".to_owned(), Json::Str(receipt.phase.clone()));
    map.insert(
        "spec_hash".to_owned(),
        Json::Str(receipt.spec_hash.clone()),
    );
    map.insert(
        "stage_digests".to_owned(),
        Json::Arr(
            receipt
                .stages
                .iter()
                .map(|s| {
                    let mut m = BTreeMap::new();
                    m.insert("stage".to_owned(), Json::Str(s.name.clone()));
                    m.insert(
                        "digest".to_owned(),
                        Json::Str(scientific_stage_digest(s)),
                    );
                    Json::Obj(m)
                })
                .collect(),
        ),
    );
    map.insert(
        "properties".to_owned(),
        Json::Obj(
            receipt
                .properties
                .iter()
                .map(|(k, v)| (k.clone(), Json::Str(normalize_attempt_handles(v))))
                .collect(),
        ),
    );
    let integrity_label = match &receipt.integrity {
        IntegrityStatus::Pass => "pass".to_owned(),
        IntegrityStatus::Fail(r) => format!("fail:{}", r.join(";")),
    };
    map.insert("integrity".to_owned(), Json::Str(integrity_label));
    map.insert(
        "verdict".to_owned(),
        Json::Str(receipt.verdict().label().to_owned()),
    );
    let canonical = Json::Obj(map).render();
    let h = fs_blake3::hash_domain(SCIENTIFIC_RECEIPT_DOMAIN, canonical.as_bytes());
    format!("b3:{h}")
}

/// Generic journey-id -> directory map read from `data/journeys/INDEX.toml` (INV-WEDGE-01).
fn index_journey_dirs(root: &Path) -> BTreeMap<String, PathBuf> {
    let text = std::fs::read_to_string(root.join("data/journeys/INDEX.toml"))
        .expect("data/journeys/INDEX.toml");
    let mut map = BTreeMap::new();
    let mut cur_id: Option<String> = None;
    let mut cur_dir: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line == "[[journey]]" {
            if let (Some(id), Some(dir)) = (cur_id.take(), cur_dir.take()) {
                map.insert(id, root.join("data/journeys").join(dir));
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("id = \"")
            && let Some(val) = rest.strip_suffix('"')
        {
            cur_id = Some(val.to_owned());
        } else if let Some(rest) = line.strip_prefix("dir = \"")
            && let Some(val) = rest.strip_suffix('"')
        {
            cur_dir = Some(val.to_owned());
        }
    }
    if let (Some(id), Some(dir)) = (cur_id, cur_dir) {
        map.insert(id, root.join("data/journeys").join(dir));
    }
    map
}

/// Load a journey directory matching `expected_spec_hash` (either as committed or with `transcript.jsonl`
/// emptied, since stages never read `transcript.jsonl`). Returns `None` for superseded historical spec_hashes.
fn matching_bundle_for_receipt(dir: &Path, expected_spec_hash: &str) -> Option<Bundle> {
    let full = Bundle::from_dir(dir).ok()?;
    if full.spec_hash().to_hex() == expected_spec_hash {
        return Some(full);
    }
    let mut files = full.files().clone();
    if files.contains_key("transcript.jsonl") {
        files.insert("transcript.jsonl".to_owned(), Vec::new());
        let empty_tr = Bundle::from_files(files).ok()?;
        if empty_tr.spec_hash().to_hex() == expected_spec_hash {
            return Some(empty_tr);
        }
    }
    None
}

/// Replay a committed M0 receipt by re-executing its M0 stages and comparing every `ScientificResult`
/// digest at `REPLAY_SCOPE` (ADR-106). Never compares `ExecutionReceipt` fields.
fn replay_m0_receipt(
    committed: &JourneyReceipt,
    bundle: Bundle,
) -> Result<ReplayReport, ReplayMismatch> {
    let req = Request {
        bundle,
        id: Some(committed.journey.clone()),
        config: RunConfig {
            phase: Phase::M0,
            host: entry::local_host(),
            max_attempts: 2,
            claims_rows: workspace_claims_rows(),
            invalidations: committed.invalidations.clone(),
            events: fchem_vv::journey::invalidation::EventRegister::new(),
            git_rev: fchem_vv::harness::log::git_rev(),
            toolchain: "replay-check".into(),
            crates_linked: VV_EXACT_SIX_DEPS.iter().map(|s| (*s).to_owned()).collect(),
            profile: committed.profile.clone(),
            corpus: Some(entry::workspace_corpus()),
            rights: Some(entry::workspace_rights()),
        },
        bead: Some("BD-096.04".into()),
    };
    let executed = entry::execute(&req, &stages::library()).map_err(|e| ReplayMismatch {
        stage: "<runner>".into(),
        expected_digest: scientific_receipt_digest(committed),
        reproduced_digest: "<runner-error>".into(),
        detail: e,
    })?;
    let reproduced = &executed.receipt;

    let mut stage_digests = Vec::new();
    for exp_stage in &committed.stages {
        let exp_d = scientific_stage_digest(exp_stage);
        let Some(got_stage) = reproduced.stages.iter().find(|s| s.name == exp_stage.name) else {
            return Err(ReplayMismatch {
                stage: exp_stage.name.clone(),
                expected_digest: exp_d,
                reproduced_digest: "<missing-stage>".into(),
                detail: format!("replayed receipt missing stage `{}`", exp_stage.name),
            });
        };
        let got_d = scientific_stage_digest(got_stage);
        if exp_d != got_d {
            return Err(ReplayMismatch {
                stage: exp_stage.name.clone(),
                expected_digest: exp_d,
                reproduced_digest: got_d,
                detail: format!(
                    "scientific digest mismatch at stage `{}` (expected outcome={:?} produced={:?}; reproduced outcome={:?} produced={:?})",
                    exp_stage.name,
                    exp_stage.outcome,
                    exp_stage.produced,
                    got_stage.outcome,
                    got_stage.produced
                ),
            });
        }
        stage_digests.push((exp_stage.name.clone(), got_d));
    }

    let exp_receipt_d = scientific_receipt_digest(committed);
    let got_receipt_d = scientific_receipt_digest(reproduced);
    if exp_receipt_d != got_receipt_d {
        return Err(ReplayMismatch {
            stage: "<receipt>".into(),
            expected_digest: exp_receipt_d,
            reproduced_digest: got_receipt_d,
            detail: "whole-receipt scientific digest mismatch".into(),
        });
    }

    Ok(ReplayReport {
        receipt_hash: b3(committed.render().as_bytes()),
        scientific_digest: got_receipt_d,
        replay_scope: REPLAY_SCOPE,
        stage_digests,
    })
}

/// Discover every committed M0 receipt in `ledger/journeys/` whose `spec_hash` matches the current
/// workspace journey bundle under `data/journeys/`.
fn current_committed_m0_receipts(root: &Path) -> Vec<(PathBuf, JourneyReceipt, Bundle)> {
    let dirs = index_journey_dirs(root);
    let mut paths = Vec::new();
    let base = root.join("ledger/journeys");
    for entry in std::fs::read_dir(&base).expect("read ledger/journeys") {
        let sub = entry.expect("dir entry").path();
        if !sub.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&sub).expect("read journey ledger subdir") {
            let p = file.expect("file entry").path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                paths.push(p);
            }
        }
    }
    paths.sort();

    let mut out = Vec::new();
    for p in paths {
        let raw = std::fs::read_to_string(&p).expect("read committed receipt");
        let receipt = JourneyReceipt::parse(&raw)
            .unwrap_or_else(|e| panic!("parse {}: {e}", p.display()));
        if receipt.phase != "M0" {
            continue;
        }
        if let Some(jdir) = dirs.get(&receipt.journey)
            && let Some(bundle) = matching_bundle_for_receipt(jdir, &receipt.spec_hash)
        {
            out.push((p, receipt, bundle));
        }
    }
    out
}

/// Extract normal `[dependencies]` `fchem-*` crate names from a `Cargo.toml` text and check §44.2 row 26.
fn check_vv_normal_fchem_deps(cargo_toml: &str) -> Result<Vec<String>, String> {
    let mut in_deps = false;
    let mut deps = BTreeSet::new();
    for raw in cargo_toml.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_deps = line == "[dependencies]";
            continue;
        }
        if !in_deps {
            continue;
        }
        if let Some((lhs, _)) = line.split_once('=') {
            let name = lhs.trim();
            if let Some(crate_name) = name.strip_suffix(".workspace") {
                if crate_name.starts_with("fchem-") {
                    deps.insert(crate_name.to_owned());
                }
            } else if name.starts_with("fchem-") {
                deps.insert(name.to_owned());
            }
        }
    }
    let expected: BTreeSet<String> = VV_EXACT_SIX_DEPS.iter().map(|s| (*s).to_owned()).collect();
    let extras: Vec<String> = deps.difference(&expected).cloned().collect();
    let missing: Vec<String> = expected.difference(&deps).cloned().collect();
    if !extras.is_empty() || !missing.is_empty() {
        return Err(format!(
            "check-layers violation on fchem-vv normal deps: extras={extras:?}, missing={missing:?}"
        ));
    }
    Ok(deps.into_iter().collect())
}

#[test]
fn bd_096_04_unit_replay_passes_unmodified_and_fails_on_altered_scientific_digest() {
    let root = workspace_root();
    let committed = current_committed_m0_receipts(&root);
    assert!(
        committed.len() >= 4,
        "expected committed M0 receipts for all maintained M0 journeys/profiles, found {}",
        committed.len()
    );

    // Honest arm: unmodified committed M0 receipt passes.
    let (path, receipt, bundle) = &committed[0];
    let report = replay_m0_receipt(receipt, bundle.clone()).unwrap_or_else(|m| {
        panic!(
            "honest replay failed for {} at stage `{}`: expected={} reproduced={} ({})",
            path.display(),
            m.stage,
            m.expected_digest,
            m.reproduced_digest,
            m.detail
        )
    });
    assert_eq!(report.replay_scope, REPLAY_SCOPE);
    assert!(report.scientific_digest.starts_with("b3:"));

    // Planted arm (CGR-06): altering one scientific digest (one produced value) MUST FAIL replay
    // and name the stage, expected digest, and reproduced digest.
    let mut planted = receipt.clone();
    let target_stage_name = planted
        .stages
        .iter_mut()
        .find_map(|s| {
            if let Some(first) = s.produced.first_mut() {
                first.value = Some("PLANTED-ALTERED-SCIENTIFIC-VALUE".into());
                Some(s.name.clone())
            } else {
                None
            }
        })
        .expect("committed receipt has at least one produced value");
    let err = replay_m0_receipt(&planted, bundle.clone())
        .expect_err("planted altered scientific digest MUST fail replay check");
    assert_eq!(err.stage, target_stage_name);
    assert_ne!(err.expected_digest, err.reproduced_digest);
    assert!(err.expected_digest.starts_with("b3:"));
    assert!(err.reproduced_digest.starts_with("b3:"));
}

#[test]
fn bd_096_04_unit_execution_record_excluded_budget_used_change_stays_green() {
    let root = workspace_root();
    let committed = current_committed_m0_receipts(&root);
    let (_, orig, bundle) = &committed[0];
    let orig_digest = scientific_receipt_digest(orig);

    // ADR-106 honest arm: changing `budget_used` (and other execution-record fields) alone leaves
    // the replay check green and every scientific digest identical.
    let mut mutated = orig.clone();
    mutated.budget_used.wall_ms = mutated.budget_used.wall_ms.saturating_add(99_999);
    mutated.budget_used.attempts = mutated.budget_used.attempts.saturating_add(7);
    mutated.budget_used.total_wall_s = 3600;
    mutated.git_rev = "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef".into();
    mutated.toolchain = "different-toolchain-attempt".into();
    mutated.host = "unqualified:different-host".into();
    for s in &mut mutated.stages {
        s.charged_ms = s.charged_ms.saturating_add(1_234);
        s.attempts = s.attempts.saturating_add(2);
    }

    let report = replay_m0_receipt(&mutated, bundle.clone())
        .expect("changing budget_used / execution-record fields alone MUST keep replay green (ADR-106)");
    assert_eq!(report.scientific_digest, orig_digest);
}

#[test]
fn bd_096_04_property_every_committed_m0_receipt_replays_identically_and_ignores_execution_perturbations() {
    let root = workspace_root();
    let committed = current_committed_m0_receipts(&root);

    // Ensure every maintained M0 journey (`J-A-01` both profiles, `J-B-01`, `J-B-02`) is replayed.
    let mut seen_runs: BTreeSet<(String, Option<String>)> = BTreeSet::new();
    let mut log_lines: Vec<String> = Vec::new();
    let mut rng_state: u64 = 0xBD09_6040_2026_1220;
    let mut next_u64 = || -> u64 {
        rng_state = rng_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };

    for (path, receipt, bundle) in &committed {
        let t0 = Instant::now();
        let report = replay_m0_receipt(receipt, bundle.clone()).unwrap_or_else(|m| {
            panic!(
                "committed M0 receipt {} failed replay at stage `{}`: expected={} reproduced={} ({})",
                path.display(),
                m.stage,
                m.expected_digest,
                m.reproduced_digest,
                m.detail
            )
        });
        seen_runs.insert((receipt.journey.clone(), receipt.profile.clone()));

        // Metamorphic property (ADR-106): perturbing execution-record fields across 16 seeded draws
        // per committed receipt never changes the replay verdict or any scientific digest.
        for _ in 0..16 {
            let mut perturbed = receipt.clone();
            perturbed.budget_used.wall_ms = next_u64() % 500_000;
            perturbed.budget_used.attempts = 1 + (next_u64() % 20);
            perturbed.git_rev = format!("{:016x}{:016x}00000000", next_u64(), next_u64());
            for s in &mut perturbed.stages {
                s.charged_ms = next_u64() % 100_000;
                s.attempts = 1 + (next_u64() % 5);
            }
            assert_eq!(
                scientific_receipt_digest(&perturbed),
                report.scientific_digest,
                "execution-record perturbation MUST NOT alter scientific digest for {}",
                path.display()
            );
        }

        // Emit §56.0 JSON line per replayed committed M0 receipt (`bead = BD-096.04`, `stage = vv-replay`).
        let mut stage_match_entries = Vec::new();
        for (sname, sdig) in &report.stage_digests {
            stage_match_entries.push(format!("{{\"stage\":{},\"digest\":{},\"match\":true}}", json_str(sname), json_str(sdig)));
        }
        let line = LogLine::check("BD-096.04", "vv-replay", t0)
            .journey(&receipt.journey, "fchem-vv")
            .outcome("Evaluated")
            .input("receipt", report.receipt_hash.clone())
            .input("spec_hash", format!("b3:{}", receipt.spec_hash))
            .extra("receipt_hash", json_str(&report.receipt_hash))
            .extra("replay_scope", json_str(report.replay_scope))
            .extra("scientific_digest", json_str(&report.scientific_digest))
            .extra("per_digest_match", format!("[{}]", stage_match_entries.join(",")))
            .render()
            .expect("render §56.0 replay log line");
        log_lines.push(line);
    }

    assert!(seen_runs.contains(&("J-A-01".into(), Some("known-answer".into()))));
    assert!(seen_runs.contains(&("J-A-01".into(), Some("real-anchor".into()))));
    assert!(seen_runs.contains(&("J-B-01".into(), None)));
    assert!(seen_runs.contains(&("J-B-02".into(), None)));

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fchem_vv::harness::log::emit(Some(dir), "bd_096_04_vv_replay.jsonl", &log_lines)
        .expect("emit BD-096.04 replay JSON-lines log");
}

#[test]
fn bd_096_04_arms_vv_dependencies_exact_six_and_planted_seventh_fails() {
    let cargo_toml =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("read crates/fchem-vv/Cargo.toml");

    // Honest arm (§44.2 row 26): exactly the six normal fchem-* dependencies, no gym dep.
    let deps = check_vv_normal_fchem_deps(&cargo_toml)
        .expect("real fchem-vv Cargo.toml must hold exact six normal fchem-* deps");
    assert_eq!(
        deps.iter().map(String::as_str).collect::<Vec<_>>(),
        VV_EXACT_SIX_DEPS
    );

    // Planted arm (CGR-06): adding `fchem-gym` as a seventh normal dependency MUST FAIL.
    let planted_gym = cargo_toml.replacen(
        "fchem-runtime.workspace = true",
        "fchem-runtime.workspace = true\nfchem-gym.workspace = true",
        1,
    );
    let err_gym = check_vv_normal_fchem_deps(&planted_gym)
        .expect_err("planted fchem-gym normal dependency MUST fail vv-dependencies check");
    assert!(err_gym.contains("fchem-gym"), "{err_gym}");

    // Planted arm (CGR-06): adding any arbitrary seventh normal fchem-* dep MUST FAIL.
    let planted_seventh = cargo_toml.replacen(
        "fchem-runtime.workspace = true",
        "fchem-runtime.workspace = true\nfchem-elements.workspace = true",
        1,
    );
    let err_7th = check_vv_normal_fchem_deps(&planted_seventh)
        .expect_err("planted seventh normal fchem-* dependency MUST fail vv-dependencies check");
    assert!(err_7th.contains("fchem-elements"), "{err_7th}");
}

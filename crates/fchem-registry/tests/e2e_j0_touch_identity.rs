//! E2E test for `BD-454.08`: `J0-touch` (`J-A-01`) / `identity` logs each Tg key's canonical
//! estimand digest in §56.0 JSON-lines (`journey = "J-A-01"`, `stage = "identity"`, `crate =
//! "fchem-registry"`, `bead = "BD-454.08"`), reproducing byte-identically across two runs apart
//! from `ts`, `run`, and `elapsed_ms`.

mod support;

use fchem_registry::{KeyRegistry, estimand_digest};
use std::path::Path;
use std::time::Instant;
use support::{Budget, LogLine, b3, json_str};

fn per_run_budget(spec: &str) -> Budget {
    let get = |key: &str| -> u32 {
        spec.lines()
            .find_map(|l| {
                l.trim()
                    .strip_prefix(key)
                    .and_then(|r| r.trim().strip_prefix('='))
            })
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or_else(|| panic!("journey.toml missing {key}"))
    };
    (
        get("per_run_wall_s"),
        get("per_run_rss_mib"),
        get("per_run_cores"),
    )
}

fn strip_volatile(line: &str) -> String {
    // Strip volatile ts/run/elapsed_ms fields to verify deterministic reproducibility across runs.
    let mut out = String::new();
    for part in line.split(',') {
        if part.contains("\"ts\":") || part.contains("\"run\":") || part.contains("\"elapsed_ms\":") {
            continue;
        }
        if !out.is_empty() {
            out.push(',');
        }
        out.push_str(part);
    }
    out
}

fn run_j0_touch_tg_estimands(
    journey_spec: &str,
    protocols_toml: &str,
    ingredients_toml: &str,
) -> Vec<String> {
    let started = Instant::now();
    let budget = per_run_budget(journey_spec);
    let keys = KeyRegistry::tg();
    let mut lines = Vec::new();
    for entry in keys.entries() {
        let est = entry
            .estimand()
            .unwrap_or_else(|| panic!("Tg key `{}` missing bound Estimand", entry.name()));
        let digest = estimand_digest(est);
        let key_id = entry.key_id();
        let line = LogLine {
            bead: "BD-454.08",
            journey: Some("J-A-01"),
            stage: "identity".to_owned(),
            inputs: vec![
                ("journey_toml".to_owned(), b3(journey_spec.as_bytes())),
                ("protocols_toml".to_owned(), b3(protocols_toml.as_bytes())),
                ("ingredients_toml".to_owned(), b3(ingredients_toml.as_bytes())),
                ("key_id".to_owned(), b3(key_id.as_bytes())),
            ],
            outcome: "Evaluated",
            refusal: None,
            budget,
            extra: vec![
                ("tg_key".to_owned(), json_str(entry.name())),
                ("method_family".to_owned(), json_str(entry.method().as_str())),
                ("estimand_digest".to_owned(), json_str(&est.digest_b3())),
                ("estimand_id".to_owned(), json_str(&digest.display())),
                ("protocol_card_handoff".to_owned(), json_str("BD-142")),
            ],
            started,
        };
        lines.push(line.render());
    }
    lines
}

#[test]
fn e2e_j0_touch_identity_logs_each_tg_key_estimand_digest_and_reproduces() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let j_dir = repo_root.join("data/journeys/j-a-01-touch");
    let journey_spec = std::fs::read_to_string(j_dir.join("journey.toml")).unwrap();
    let protocols_toml = std::fs::read_to_string(j_dir.join("protocols.toml")).unwrap();
    let ingredients_toml = std::fs::read_to_string(j_dir.join("ingredients.toml")).unwrap();
    assert!(
        protocols_toml.contains("PROT-DSC-02"),
        "J-A-01 protocols.toml must reference PROT-DSC-02"
    );

    let run1 = run_j0_touch_tg_estimands(&journey_spec, &protocols_toml, &ingredients_toml);
    let run2 = run_j0_touch_tg_estimands(&journey_spec, &protocols_toml, &ingredients_toml);
    assert_eq!(run1.len(), 7, "all 7 §8.2 Tg keys logged");
    assert_eq!(run1.len(), run2.len());

    let required_fields = [
        "\"ts\":",
        "\"run\":",
        "\"bead\":\"BD-454.08\"",
        "\"journey\":\"J-A-01\"",
        "\"stage\":\"identity\"",
        "\"crate\":\"fchem-registry\"",
        "\"git_rev\":",
        "\"inputs\":",
        "\"outcome\":\"Evaluated\"",
        "\"refusal\":null",
        "\"colour\":null",
        "\"grants\":[]",
        "\"policy\":null",
        "\"budget\":",
        "\"elapsed_ms\":",
        "\"estimand_digest\":\"b3:",
    ];
    for (idx, (l1, l2)) in run1.iter().zip(run2.iter()).enumerate() {
        for field in required_fields {
            assert!(
                l1.contains(field),
                "line {idx} missing required §56.0 field `{field}`: {l1}"
            );
        }
        assert_eq!(
            strip_volatile(l1),
            strip_volatile(l2),
            "non-deterministic e2e J0-touch/identity output at line {idx}"
        );
        if std::env::var("FCHEM_BD454_EMIT_LOGS").is_ok_and(|v| v == "1") {
            println!("BD454_LOG_LINE:{l1}");
        }
    }
}

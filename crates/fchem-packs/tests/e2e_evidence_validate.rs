#![forbid(unsafe_code)]
//! BD-550.10 E2e: CI validation over an internal-only `evidence/` fixture publishes ONLY the
//! verdict and residual summary, emits a reproducible §56.0 JSON-lines log carrying digests only,
//! and leaks zero payload bytes (`>= 8`-byte window scan over every output and log line).

mod support;

use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use fchem_packs::rights::eval::UseContext;
use fchem_packs::rights::evidence::EvidenceStore;
use fchem_packs::rights::types::{
    CuratorId, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord, RightsRecordDraft,
    RightsSubject,
};
use support::{Line, b3, emit, json_str, scratch};

fn run_once(tag: &str) -> (String, String, Vec<u8>) {
    let started = Instant::now();
    let dir = scratch(tag);
    let store = EvidenceStore::open(dir.join("evidence")).expect("open evidence/");
    let rec = RightsRecord::build(RightsRecordDraft {
        subject: RightsSubject::Source("jb-internal-lab-tack-series".to_owned()),
        grants: BTreeMap::from([(
            Purpose::Validate,
            Grant::new(true, PurposeScope::InternalOnly, Vec::new()).unwrap(),
        )]),
        provisional: Vec::new(),
        basis: RightsBasis::Contract {
            reference: "internal-lab-confidential-2026".to_owned(),
        },
        jurisdiction: vec!["US".to_owned()],
        expiry: None,
        attribution: None,
        inherits_from: Vec::new(),
        evidence: vec![b3(b"internal-lab-contract")],
        rationale: "BD-550.10 internal-only J-B tack validation fixture".to_owned(),
        signed_by: [
            CuratorId::new("curator-alpha").unwrap(),
            CuratorId::new("curator-beta").unwrap(),
        ],
    })
    .unwrap();

    // Synthetic confidential lab dataset (never committed, never logged).
    let payload = b"CONFIDENTIAL-JB-TACK-BATCH-042\t298.15\t0.842\tPASS-SPECIMEN-A\n\
                    CONFIDENTIAL-JB-TACK-BATCH-043\t313.15\t0.619\tPASS-SPECIMEN-B\n\
                    CONFIDENTIAL-JB-TACK-BATCH-044\t328.15\t0.411\tPASS-SPECIMEN-C\n"
        .to_vec();
    let entry = store
        .admit_payload("jb_tack_internal_01", &rec, &payload)
        .expect("admit payload");

    let verdict = store
        .validate_internal_only(
            "jb_tack_internal_01",
            &rec,
            &UseContext::internal_ci(Purpose::Validate, false, Date::new(2026, 12, 5).unwrap()),
            None,
            |bytes| {
                let text = std::str::from_utf8(bytes).expect("utf8");
                let rows: Vec<f64> = text
                    .lines()
                    .map(|l| l.split('\t').nth(2).unwrap().parse::<f64>().unwrap())
                    .collect();
                let target = 0.62_f64;
                let max_res = rows
                    .iter()
                    .map(|v| (v - target).abs())
                    .fold(0.0_f64, f64::max);
                let rms = (rows.iter().map(|v| (v - target).powi(2)).sum::<f64>()
                    / rows.len() as f64)
                    .sqrt();
                Ok((max_res < 0.30, rows.len(), rms, max_res))
            },
        )
        .expect("CI Validate succeeds");

    let published_verdict = verdict.to_json();
    let log_line = Line::check("BD-550.10", "evidence/ci-validate", started)
        .input("rights_record", rec.id.as_str().to_owned())
        .input("payload_digest", entry.digest)
        .input("published_verdict", b3(published_verdict.as_bytes()))
        .extra("verdict", verdict.verdict.to_string())
        .extra("sample_count", verdict.sample_count.to_string())
        .extra("residual_rms", format!("{:.12e}", verdict.residual_rms))
        .extra("residual_max", format!("{:.12e}", verdict.residual_max))
        .extra("published_fields", json_str("verdict,residual_rms,residual_max,sample_count,record_id,payload_digest"))
        .render();

    (published_verdict, log_line, payload)
}

fn assert_zero_payload_bytes(label: &str, haystack: &[u8], payload: &[u8]) {
    let mut windows: HashSet<[u8; 8]> = HashSet::new();
    for w in haystack.windows(8) {
        let mut arr = [0u8; 8];
        arr.copy_from_slice(w);
        windows.insert(arr);
    }
    for (off, w) in payload.windows(8).enumerate() {
        let mut arr = [0u8; 8];
        arr.copy_from_slice(w);
        assert!(
            !windows.contains(&arr),
            "KILL-DATA-90 BREACH: {label} contains >=8-byte payload window from offset {off}!"
        );
    }
}

fn strip_volatile_log_fields(line: &str) -> String {
    // Strip only `ts`, `run`, and `elapsed_ms` for reproducibility equality check (BD-550.10).
    let mut out = Vec::new();
    for part in line.split(',') {
        if part.starts_with("{\"ts\":") {
            out.push("{\"ts\":\"<TS>\"".to_owned());
        } else if part.starts_with("\"run\":") {
            out.push("\"run\":\"<RUN>\"".to_owned());
        } else if part.starts_with("\"elapsed_ms\":") {
            let suffix = if part.ends_with('}') { "}" } else { "" };
            out.push(format!("\"elapsed_ms\":0{suffix}"));
        } else {
            out.push(part.to_owned());
        }
    }
    out.join(",")
}

#[test]
fn e2e_ci_validate_over_internal_evidence_publishes_only_verdict_and_reproduces() {
    let (v1, l1, payload) = run_once("bd550_10_run1");
    let (v2, l2, _) = run_once("bd550_10_run2");

    // 1. Verdict & residual summary published; exact reproducibility across runs.
    assert_eq!(v1, v2, "published verdict must be byte-identical across reruns");
    assert_eq!(
        strip_volatile_log_fields(&l1),
        strip_volatile_log_fields(&l2),
        "§56.0 log line must be byte-identical apart from ts, run, elapsed_ms"
    );

    // 2. Zero >= 8-byte payload windows in published verdict or §56.0 JSONL log!
    assert_zero_payload_bytes("published_verdict", v1.as_bytes(), &payload);
    assert_zero_payload_bytes("jsonl_log", l1.as_bytes(), &payload);
    assert!(!v1.contains("CONFIDENTIAL") && !l1.contains("CONFIDENTIAL"));

    // 3. Required §56.0 non-journey fields present (`journey: null`, `bead: "BD-550.10"`, `stage: "evidence/ci-validate"`).
    assert!(l1.contains("\"bead\":\"BD-550.10\""));
    assert!(l1.contains("\"journey\":null"));
    assert!(l1.contains("\"stage\":\"evidence/ci-validate\""));
    assert!(l1.contains("\"crate\":\"fchem-packs\""));

    emit("bd550_10_e2e_evidence_validate.jsonl", &[l1]);
}

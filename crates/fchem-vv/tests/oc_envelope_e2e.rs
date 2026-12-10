//! BD-505.06 & BD-505.07:
//! - Self-contained seeded Bernoulli fixture over 500 sealed independent seeds judged by the
//!   OC-envelope driver:
//!   - Honest arm: rate 0.01 under `<= 11` cutoff (exact P[X <= 11] = 0.994792) -> ACCEPTED.
//!   - Planted arm: separated alternative 0.05 under `<= 11` cutoff (exact P[X <= 11] = 0.001144) -> REJECTED.
//!   - Near-null stream: rate 0.03 (exact P[X <= 11] = 0.180722 ~ 0.181) -> REFUSED as no planted arm (R5).
//!   - Deterministic count oracle: 11 failures pass, 12 fail.
//!   - Emits per-seed §56.0 JSON-lines (500 honest + 500 planted) + envelope event.
//! - Conformance-list check for G-VV-CGR-80 Envelope in `crates/fchem-vv/CONTRACT.md`.
//! - BD-505.07 candidate-bound `gate_evidence` schema check (current revision -> PASS; copy bound to
//!   another revision -> stale and `PENDING`).

#![forbid(unsafe_code)]

use std::time::Instant;

use fchem_vv::gauntlet::binomial::{CountOracle, ExactProb, exact_le_tail};
use fchem_vv::gauntlet::oc_envelope::{
    BindingVerdict, EnvelopeRunContext, GateEvidenceRecord, OcEnvelopeDriver, OcError, OcSpec,
    SealedSeeds, bernoulli_trial, check_gate_evidence_binding,
};
use fchem_vv::harness::log::{LogLine, b3, git_rev, json_f64, json_str};

const CGR80_OC_TOML: &str = include_str!("../../../registries/oc/g_vv_cgr_80.toml");
const CONTRACT_MD: &str = include_str!("../CONTRACT.md");

fn prob(s: &str) -> ExactProb {
    ExactProb::parse(s).expect("valid exact prob")
}

#[test]
fn cgr_80_e2e_bernoulli_500_seeds_honest_planted_and_near_null() {
    let started = Instant::now();
    let p01 = prob("0.01");
    let p03 = prob("0.03");
    let p05 = prob("0.05");

    // 1. Exact acceptance probabilities recomputed (BD-505.06 unit clause).
    let acc_01 = exact_le_tail(500, p01, 11).to_f64();
    let acc_05 = exact_le_tail(500, p05, 11).to_f64();
    let acc_03 = exact_le_tail(500, p03, 11).to_f64();
    assert!(
        (acc_01 - 0.994792).abs() < 1e-5,
        "expected P[Bin(500,0.01)<=11] = 0.994792, got {acc_01:.6}"
    );
    assert!(
        (acc_05 - 0.001144).abs() < 1e-5,
        "expected P[Bin(500,0.05)<=11] = 0.001144, got {acc_05:.6}"
    );
    assert!(
        (acc_03 - 0.180722).abs() < 1e-3,
        "expected P[Bin(500,0.03)<=11] ~ 0.181, got {acc_03:.6}"
    );

    // 2. Deterministic count oracle: 11 pass, 12 fail.
    assert!(CountOracle::accept_honest_failures(11, 11));
    assert!(!CountOracle::accept_honest_failures(12, 11));

    // 3. Near-null stream (0.03, accepted w.p. 0.181) and just-above-null (0.011) MUST be refused as planted arms.
    let spec = OcSpec::parse(CGR80_OC_TOML).expect("parse g_vv_cgr_80.toml");
    let mut near_null_03 = spec.clone();
    near_null_03.alternative_rate = Some(p03);
    near_null_03.min_detection = Some(prob("0.99"));
    assert!(
        matches!(
            near_null_03.validate(None),
            Err(OcError::NearNullPlantedAlternative { .. })
        ),
        "0.03 stream (pass prob 0.181) must be rejected as a planted arm (R5 review)"
    );

    let mut near_null_011 = spec.clone();
    near_null_011.alternative_rate = Some(prob("0.011"));
    near_null_011.min_detection = Some(prob("0.99"));
    assert!(
        matches!(
            near_null_011.validate(None),
            Err(OcError::NearNullPlantedAlternative { .. })
        ),
        "0.011 near-null stream must be rejected as a planted arm"
    );

    // 4. Run 500 sealed independent seeds on honest (0.01) and planted (0.05) streams.
    let seed_root = b"fchem-bd-505-06-cgr80-bernoulli-500-v1";
    let honest_seeds = SealedSeeds::derive(seed_root, "honest-0.01", 500);
    let planted_seeds = SealedSeeds::derive(seed_root, "planted-0.05", 500);
    let rev = git_rev();
    let rev_for_receipt = if rev.len() == 40 {
        rev.as_str()
    } else {
        "0000000000000000000000000000000000000000"
    };
    let ctx = EnvelopeRunContext {
        spec: &spec,
        revision: rev_for_receipt,
        oc_record_path: "registries/oc/g_vv_cgr_80.toml",
        oc_record_bytes: CGR80_OC_TOML.as_bytes(),
    };
    let (mut receipt, h_outcomes, p_outcomes) = OcEnvelopeDriver::run_cutoff_envelope(
        ctx,
        &honest_seeds,
        |s| !bernoulli_trial(s, p01), // passed iff trial did NOT fail (fail prob 0.01)
        &planted_seeds,
        |s| !bernoulli_trial(s, p05), // passed iff trial did NOT fail (fail prob 0.05)
    )
    .expect("500-seed Bernoulli envelope executes");

    assert!(
        receipt.honest_accepted,
        "honest 0.01 arm failed: failures={} > cutoff={}",
        receipt.honest_failures, receipt.accept_max_honest_failures
    );
    assert!(
        receipt.planted_detected,
        "planted 0.05 arm escaped detection (CGR-06): failures={} <= cutoff={}",
        receipt.planted_failures, receipt.planted_cutoff
    );
    assert!(receipt.overall_accepted);

    // 5. Render and schema-check all 1,000 per-seed §56.0 JSON-lines + envelope event.
    let mut per_seed_buf = String::new();
    for o in &h_outcomes {
        let line = LogLine::check("BD-505.06", "cgr-80/bernoulli-0.01/seed", started)
            .input("seed_root", honest_seeds.seed_root_digest.clone())
            .input("seed", format!("seed:{}", o.seed))
            .outcome(if o.passed { "PASS" } else { "FAIL" })
            .extra("arm", json_str("honest-0.01"))
            .extra("seed_index", o.index.to_string())
            .render()
            .expect("valid §56.0 honest per-seed line");
        per_seed_buf.push_str(&line);
        per_seed_buf.push('\n');
    }
    for o in &p_outcomes {
        let line = LogLine::check("BD-505.06", "cgr-80/bernoulli-0.05/seed", started)
            .input("seed_root", planted_seeds.seed_root_digest.clone())
            .input("seed", format!("seed:{}", o.seed))
            .outcome(if o.passed { "PASS" } else { "FAIL" })
            .extra("arm", json_str("planted-0.05"))
            .extra("seed_index", o.index.to_string())
            .render()
            .expect("valid §56.0 planted per-seed line");
        per_seed_buf.push_str(&line);
        per_seed_buf.push('\n');
    }
    let per_seed_digest = b3(per_seed_buf.as_bytes());
    receipt.per_seed_log_blake3 = Some(per_seed_digest.clone());
    let receipt_json = receipt.render_json();
    let receipt_digest = b3(receipt_json.as_bytes());

    let envelope_line = LogLine::check("BD-505.06", "cgr-80/bernoulli-500/envelope", started)
        .input("seed_root", receipt.seed_root_digest.clone())
        .input("per_seed_log", per_seed_digest.clone())
        .input("envelope_receipt", receipt_digest.clone())
        .outcome("PASS")
        .extra("honest_seeds", receipt.honest_seeds.to_string())
        .extra("honest_failures", receipt.honest_failures.to_string())
        .extra("cutoff", receipt.accept_max_honest_failures.to_string())
        .extra("honest_accepted", receipt.honest_accepted.to_string())
        .extra("planted_seeds", receipt.planted_seeds.to_string())
        .extra("planted_failures", receipt.planted_failures.to_string())
        .extra("planted_detected", receipt.planted_detected.to_string())
        .extra("exact_p_honest_accept", json_f64(acc_01))
        .extra("exact_p_planted_accept", json_f64(acc_05))
        .extra("exact_p_near_null_003_accept", json_f64(acc_03))
        .render()
        .expect("valid §56.0 envelope event line");

    if std::env::var_os("FCHEM_BD505_EMIT_LOGS").is_some() {
        println!("FCHEM_BD505_LOG:{envelope_line}");
        println!("FCHEM_BD505_RECEIPT:{}", receipt_json.trim());
    }
    if std::env::var_os("FCHEM_BD505_EMIT_PER_SEED").is_some() {
        for raw in per_seed_buf.lines() {
            println!("FCHEM_BD505_SEED:{raw}");
        }
        println!("FCHEM_BD505_SEED:{envelope_line}");
    }

    // 6. Verify CONTRACT.md Envelope conformance-list entry (§48.2).
    assert!(
        CONTRACT_MD.contains("G-VV-CGR-80 Envelope")
            && CONTRACT_MD.contains("cgr_80_e2e_bernoulli_500_seeds_honest_planted_and_near_null"),
        "crates/fchem-vv/CONTRACT.md missing G-VV-CGR-80 Envelope conformance entry"
    );

    // 7. BD-505.07 candidate-bound gate_evidence schema & stale-copy check (§50.0).
    let current_rec = GateEvidenceRecord {
        gate: "G-VV-CGR-80".to_owned(),
        bead: "BD-505".to_owned(),
        revision: rev_for_receipt.to_owned(),
        date: "2026-12-10".to_owned(),
        value: format!(
            "honest={}/500<=11 PASS; planted={}/500>11 DETECTED",
            receipt.honest_failures, receipt.planted_failures
        ),
        artefact: "docs/delivery/BD-505/envelope_receipt.json".to_owned(),
        artefact_blake3: receipt_digest,
        per_seed_log_blake3: per_seed_digest,
    };
    assert_eq!(
        check_gate_evidence_binding(&current_rec, rev_for_receipt),
        BindingVerdict::CurrentPass
    );
    let other_rev = "ffffffffffffffffffffffffffffffffffffffff";
    assert_eq!(
        check_gate_evidence_binding(&current_rec, other_rev),
        BindingVerdict::StalePending {
            record_rev: rev_for_receipt.to_owned(),
            candidate_rev: other_rev.to_owned(),
        },
        "a gate_evidence record bound to another revision must report stale and PENDING (§50.0)"
    );
}

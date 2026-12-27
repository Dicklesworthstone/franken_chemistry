//! BD-505.05: `check-chem-claims` rule 7 for `StochasticOperatingCharacteristic` battery gates.
//!
//! Live two-direction CGR-06 Rule 7 arm:
//! - Planted (must fail): a stochastic battery gate made `green` on a single seeded run (no CGR-80
//!   envelope receipt) is refused by `check-chem-claims` rule 7, and an envelope receipt bound to
//!   another candidate revision is also refused.
//! - Honest (must pass): the same stochastic battery gate with a current candidate-bound CGR-80
//!   envelope receipt (multi-seed counts + sealed root digest) is accepted, and deterministic gates
//!   remain unaffected.
//! - Verifies the G-VV-CGR-80 Rule 7 conformance-list entry in `crates/fchem-vv/CONTRACT.md`.

#![forbid(unsafe_code)]

mod chem_claims_support;

use std::time::Instant;

use chem_claims_support::{
    GATE, REV_A, REV_B, commit_receipt, context_with, d, green_row, line, receipt, registry,
    workspace,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::model::GateState;
use xtask::check_chem_claims::receipts::{self, OcEnvelopeSummary};

const CONTRACT_MD: &str = include_str!("../../crates/fchem-vv/CONTRACT.md");

#[test]
fn bd_505_05_rule_7_arm_planted_one_seed_refused_and_honest_envelope_accepted() {
    let started = Instant::now();
    let probe = green_row(None);
    let env = workspace("cgr80-r7", std::slice::from_ref(&probe), REV_A);

    // 1. Deterministic gate unaffected by the stochastic clause.
    let det_rc = receipt(&env, &probe, Some(REV_A));
    let mut det_row = green_row(Some(&commit_receipt(&env, "det-honest", &det_rc)));
    det_row.gate = GateState::Green;
    let det_verdict = check::check(&registry(vec![det_row.clone()]), "b3:det", &context_with(env.clone()));
    assert!(
        !det_verdict.has_rule("rule-7") && !det_verdict.has_rule("rule-2"),
        "deterministic gate unexpectedly affected by stochastic rule-7 clause: {det_verdict}"
    );

    // Mark GATE as StochasticOperatingCharacteristic in the test receipt environment.
    let mut soc_env = env.clone();
    soc_env.kinds.insert(
        GATE.into(),
        Some("StochasticOperatingCharacteristic".into()),
    );

    // 2. Planted arm (must fail): one seeded run (oc_envelope = None) offered as green -> REFUSED by rule 7.
    let one_seed_rc = receipt(&soc_env, &probe, Some(REV_A));
    assert!(one_seed_rc.oc_envelope.is_none());
    let mut planted_row = green_row(Some(&commit_receipt(&soc_env, "soc-one-seed", &one_seed_rc)));
    planted_row.gate = GateState::Green;
    let planted_verdict = check::check(
        &registry(vec![planted_row.clone()]),
        "b3:planted",
        &context_with(soc_env.clone()),
    );
    let planted_derived = receipts::derive(&planted_row, &soc_env);
    assert!(
        planted_verdict.has_rule("rule-7") && planted_derived.state == GateState::Ungated,
        "planted defect not detected (CGR-06): stochastic gate on one seeded run was not refused by rule 7: {planted_verdict}"
    );

    // 3. Honest arm (must pass): current candidate-bound CGR-80 envelope receipt -> ACCEPTED!
    let mut honest_rc = receipt(&soc_env, &probe, Some(REV_A));
    honest_rc.oc_envelope = Some(OcEnvelopeSummary {
        oc_record: "registries/oc/g_vv_cgr_80.toml".into(),
        seed_root_digest: format!("b3:{}", "a".repeat(64)),
        honest_seeds: 500,
        honest_failures: 5,
        accept_max_honest_failures: 11,
        honest_accepted: true,
        planted_seeds: 500,
        planted_failures: 26,
        planted_cutoff: 11,
        planted_detected: true,
    });
    let mut honest_row = green_row(Some(&commit_receipt(&soc_env, "soc-honest-env", &honest_rc)));
    honest_row.gate = GateState::Green;
    let honest_verdict = check::check(
        &registry(vec![honest_row.clone()]),
        "b3:honest",
        &context_with(soc_env.clone()),
    );
    let honest_derived = receipts::derive(&honest_row, &soc_env);
    assert!(
        !honest_verdict.has_rule("rule-7")
            && !honest_verdict.has_rule("rule-2")
            && honest_derived.state == GateState::Green,
        "honest stochastic gate with current CGR-80 envelope receipt failed: {honest_verdict}; reasons={:?}",
        honest_derived.reasons
    );

    // 4. Stale envelope receipt bound to another revision (with undeclared input set so no reuse) -> REFUSED!
    let mut stale_env = soc_env.clone();
    stale_env.declarations.clear();
    let mut stale_rc = honest_rc.clone();
    stale_rc.revision = Some(REV_B.to_owned());
    let mut stale_row = green_row(Some(&commit_receipt(&stale_env, "soc-stale-env", &stale_rc)));
    stale_row.gate = GateState::Green;
    let stale_verdict = check::check(
        &registry(vec![stale_row.clone()]),
        "b3:stale",
        &context_with(stale_env.clone()),
    );
    let stale_derived = receipts::derive(&stale_row, &stale_env);
    assert!(
        stale_verdict.has_rule("rule-7") && stale_derived.state == GateState::Ungated,
        "stale CGR-80 envelope receipt bound to another revision must be refused: {stale_verdict}"
    );

    // 5. Degenerate 1-seed oc_envelope object, path-traversal oc_record, and bogus failure counts refused.
    let mut one_seed_obj_rc = honest_rc.clone();
    if let Some(ref mut e) = one_seed_obj_rc.oc_envelope {
        e.honest_seeds = 1;
    }
    let mut one_seed_obj_row = green_row(Some(&commit_receipt(
        &soc_env,
        "soc-one-seed-obj",
        &one_seed_obj_rc,
    )));
    one_seed_obj_row.gate = GateState::Green;
    let one_seed_obj_verdict = check::check(
        &registry(vec![one_seed_obj_row]),
        "b3:oneseedobj",
        &context_with(soc_env.clone()),
    );
    assert!(
        one_seed_obj_verdict.has_rule("rule-7"),
        "envelope claiming honest_seeds=1 must be refused by rule 7"
    );

    let mut traversal_rc = honest_rc.clone();
    if let Some(ref mut e) = traversal_rc.oc_envelope {
        e.oc_record = "registries/oc/../../etc/passwd.toml".to_owned();
    }
    let mut traversal_row = green_row(Some(&commit_receipt(
        &soc_env,
        "soc-traversal-oc",
        &traversal_rc,
    )));
    traversal_row.gate = GateState::Green;
    let traversal_verdict = check::check(
        &registry(vec![traversal_row]),
        "b3:traversal",
        &context_with(soc_env.clone()),
    );
    assert!(
        traversal_verdict.has_rule("rule-7"),
        "oc_record containing `..` path traversal must be refused by rule 7"
    );

    let mut bogus_counts_rc = honest_rc;
    if let Some(ref mut e) = bogus_counts_rc.oc_envelope {
        e.accept_max_honest_failures = e.honest_seeds;
    }
    let mut bogus_counts_row = green_row(Some(&commit_receipt(
        &soc_env,
        "soc-bogus-counts",
        &bogus_counts_rc,
    )));
    bogus_counts_row.gate = GateState::Green;
    let bogus_counts_verdict = check::check(
        &registry(vec![bogus_counts_row]),
        "b3:boguscounts",
        &context_with(soc_env),
    );
    assert!(
        bogus_counts_verdict.has_rule("rule-7"),
        "vacuous accept_max_honest_failures >= honest_seeds must be refused by rule 7"
    );

    // 6. Verify CONTRACT.md Rule 7 conformance-list entry (§48.2).
    assert!(
        CONTRACT_MD.contains("G-VV-CGR-80 Rule 7")
            && CONTRACT_MD.contains("bd_505_05_rule_7_arm_planted_one_seed_refused_and_honest_envelope_accepted"),
        "crates/fchem-vv/CONTRACT.md missing G-VV-CGR-80 Rule 7 conformance entry"
    );

    if std::env::var_os("FCHEM_BD505_EMIT_LOGS").is_some() {
        let l_planted = line(
            "BD-505.05",
            "check-chem-claims/rule-7/planted",
            &[("fixture", d("soc-one-seed"))],
            false,
            started,
        );
        let l_honest = line(
            "BD-505.05",
            "check-chem-claims/rule-7/honest",
            &[("fixture", d("soc-honest-env"))],
            true,
            started,
        );
        println!("FCHEM_BD505_LOG:{l_planted}");
        println!("FCHEM_BD505_LOG:{l_honest}");
    }
}

#[test]
fn bd_505_05_rule_7_refuses_inconsistent_planted_detected_counts() {
    let probe = green_row(None);
    let mut soc_env = workspace(
        "cgr80-r7-planted-consistency",
        std::slice::from_ref(&probe),
        REV_A,
    );
    soc_env.kinds.insert(
        GATE.into(),
        Some("StochasticOperatingCharacteristic".into()),
    );
    for (name, planted_failures, planted_cutoff) in [
        ("zero-planted-failures", 0, 0),
        ("below-planted-cutoff", 5, 11),
    ] {
        let mut rc = receipt(&soc_env, &probe, Some(REV_A));
        rc.oc_envelope = Some(OcEnvelopeSummary {
            oc_record: "registries/oc/g_vv_cgr_80.toml".into(),
            seed_root_digest: format!("b3:{}", "b".repeat(64)),
            honest_seeds: 500,
            honest_failures: 3,
            accept_max_honest_failures: 11,
            honest_accepted: true,
            planted_seeds: 500,
            planted_failures,
            planted_cutoff,
            planted_detected: true,
        });
        let mut row = green_row(Some(&commit_receipt(&soc_env, name, &rc)));
        row.gate = GateState::Green;
        let verdict = check::check(
            &registry(vec![row.clone()]),
            "b3:planted-inconsistent",
            &context_with(soc_env.clone()),
        );
        let derived = receipts::derive(&row, &soc_env);
        assert!(
            verdict.has_rule("rule-7") && derived.state == GateState::Ungated,
            "{name}: planted_detected=true with planted_failures={planted_failures}, planted_cutoff={planted_cutoff} must be refused by rule 7: {verdict}"
        );
    }
}

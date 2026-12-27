#![forbid(unsafe_code)]
//! BD-059.04, rule 2: `gate` is derived only from candidate-bound receipts. Missing, stale, failed and inapplicable
//! evidence derive `ungated`; undeclared reads and environment mismatches block digest reuse; a receipt-only commit
//! keeps the execution-input digest while a one-byte change to any declared input changes it; the keyed tallies carry
//! each row's derived state; and over seeded registries the stored `gate` equals the derived one or the check fails.
//! One §56.0 line per case (`bead` BD-059.04).
//!
//! What green does NOT prove: that a receipt was produced honestly by the run it describes (BD-136's activation run),
//! that a declared input set is complete beyond the reads the run observed, or that any committed row is green.

mod chem_claims_support;

use std::time::Instant;

use chem_claims_support::{
    CASES, DECLARED_FILES, GATE, REV_A, REV_B, Rng, base_seed, commit_receipt, context_with, d,
    declared, green_row, line, log, publish_receipt, receipt, registry, rule2, scratch, tally,
    workspace, write,
};
use xtask::check_chem_claims::check;
use xtask::check_chem_claims::model::{GateState, ImplStatus};
use xtask::check_chem_claims::receipts::{self, Freshness};

const SEED: u64 = 0x5eed_0059_0004;

#[test]
fn rule_2_missing_stale_failed_and_inapplicable_evidence_derive_ungated() {
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let probe = green_row(None);
    let mut env = workspace("r2-units", std::slice::from_ref(&probe), REV_A);
    // Fresh at the exact revision: derives green, and a stored green passes.
    let t = Instant::now();
    let rc = receipt(&env, &probe, Some(REV_A));
    let mut fresh = green_row(Some(&commit_receipt(&env, "fresh", &rc)));
    fresh.gate = GateState::Green;
    let ctx = context_with(env.clone());
    let got = rule2(&ctx, fresh.clone());
    let derived = receipts::derive(&fresh, &env);
    let ok = got.is_empty() && derived.state == GateState::Green;
    if !ok {
        fail.push(format!(
            "fresh exact-revision receipt: rule-2 {got:?}, derived {:?}",
            derived.reasons
        ));
    }
    lines.push(line(
        "BD-059.04",
        "chem-claims/rule-2/fresh",
        &[("row", d("fresh"))],
        ok,
        t,
    ));
    // Each defect derives ungated, so a stored green fails rule 2.
    let mut failed = rc.clone();
    failed.planted = "passed".into();
    let mut wrong_row = rc.clone();
    wrong_row.row = "other/row/key".into();
    let mut wrong_env = rc.clone();
    wrong_env.env.insert("isa".into(), "x86_64".into());
    wrong_env.revision = Some(REV_B.to_owned());
    let cases: Vec<(&str, xtask::check_chem_claims::model::Row)> = vec![
        ("missing-receipt", green_row(None)),
        ("missing-entry", {
            let mut r = fresh.clone();
            r.gate_evidence.clear();
            r
        }),
        (
            "failed-planted-arm",
            green_row(Some(&commit_receipt(&env, "failed", &failed))),
        ),
        (
            "inapplicable-row",
            green_row(Some(&commit_receipt(&env, "wrong-row", &wrong_row))),
        ),
        (
            "inapplicable-env",
            green_row(Some(&commit_receipt(&env, "wrong-env", &wrong_env))),
        ),
        (
            "unresolvable-ref",
            green_row(Some("receipt:receipts/absent.json")),
        ),
        ("not-implemented", {
            let mut r = fresh.clone();
            r.implementation_status = ImplStatus::Unimplemented;
            r
        }),
    ];
    for (name, mut r) in cases {
        // Stored `green`: each defect derives `ungated`, so the stored value differs and rule 2 fails.
        r.gate = GateState::Green;
        let t = Instant::now();
        let derived = receipts::derive(&r, &env);
        let got = rule2(&ctx, r);
        let ok = derived.state == GateState::Ungated && !got.is_empty();
        if !ok {
            fail.push(format!(
                "{name}: derived {:?}, rule-2 {got:?}",
                derived.state
            ));
        }
        lines.push(line(
            "BD-059.04",
            &format!("chem-claims/rule-2/{name}"),
            &[("row", d(name))],
            ok,
            t,
        ));
    }
    // Stale: a changed implementation under the same test names, with the receipt at another revision.
    let t = Instant::now();
    let old = receipt(&env, &probe, Some(REV_B));
    let stale = green_row(Some(&commit_receipt(&env, "stale", &old)));
    write(
        &env.root,
        "src/lib.rs",
        "pub fn evaluate(x: f64) -> f64 { x * 3.0 }\n",
    );
    let derived = receipts::derive(&stale, &env);
    let ok = derived.state == GateState::Ungated
        && derived
            .reasons
            .iter()
            .any(|m| m.contains("dependency digest changed"));
    if !ok {
        fail.push(format!("stale: {:?}", derived.reasons));
    }
    lines.push(line(
        "BD-059.04",
        "chem-claims/rule-2/stale",
        &[("row", d("stale"))],
        ok,
        t,
    ));
    // An undeclared read, or a gate with no declared input set, is refused digest reuse.
    let t = Instant::now();
    let probe2 = green_row(None);
    env = workspace("r2-reads", std::slice::from_ref(&probe2), REV_A);
    let mut reads = receipt(&env, &probe2, Some(REV_B));
    reads.observed_reads.insert("undeclared/extra.toml".into());
    let r = green_row(Some(&commit_receipt(&env, "undeclared", &reads)));
    let undeclared = receipts::derive(&r, &env);
    let honest = receipt(&env, &probe2, Some(REV_B));
    let reuse = green_row(Some(&commit_receipt(&env, "reuse", &honest)));
    let reused = receipts::verify(&env, &reuse.key, GATE, &reuse.gate_evidence[GATE]);
    let mut no_decl = env.clone();
    no_decl.declarations.clear();
    let undeclared_gate = receipts::derive(&reuse, &no_decl);
    let ok = undeclared.state == GateState::Ungated
        && undeclared
            .reasons
            .iter()
            .any(|m| m.contains("outside its declared input set"))
        && matches!(reused, Ok((Freshness::DigestReuse, _)))
        && undeclared_gate
            .reasons
            .iter()
            .any(|m| m.contains("ineligible for digest reuse"));
    if !ok {
        fail.push(format!(
            "undeclared read: {:?}; honest reuse {:?}; no declaration {:?}",
            undeclared.reasons,
            reused.map(|x| x.0),
            undeclared_gate.reasons
        ));
    }
    lines.push(line(
        "BD-059.04",
        "chem-claims/rule-2/undeclared-read",
        &[("row", d("undeclared"))],
        ok,
        t,
    ));
    log("bd059_04_rule_2.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_2_keyed_tallies_carry_each_rows_derived_state() {
    let t = Instant::now();
    let a = green_row(None);
    let mut b = green_row(None);
    b.key.qoi = "contact-temperature-stale".into();
    let env = workspace("r2-tallies", &[a.clone(), b.clone()], REV_A);
    let ra = commit_receipt(&env, "a", &receipt(&env, &a, Some(REV_A)));
    let mut stale = receipt(&env, &b, Some(REV_B));
    stale.digests.insert("fixture".into(), "b3:00".into());
    let rb = commit_receipt(&env, "b", &stale);
    let mut a2 = green_row(Some(&ra));
    a2.gate = GateState::Green;
    let mut b2 = b.clone();
    b2.gate_evidence.get_mut(GATE).expect("entry").last_run = Some(rb);
    b2.gate = GateState::Ungated;
    let ctx = context_with(env);
    let v = check::check(&registry(vec![a2.clone(), b2.clone()]), "b3:x", &ctx);
    let ta = tally(&v, &a2.key.to_string());
    let tb = tally(&v, &b2.key.to_string());
    let json = v.to_json_line();
    let ok = ta == Some((GateState::Green, GateState::Green))
        && tb == Some((GateState::Ungated, GateState::Ungated))
        && !v.has_rule("rule-2")
        && json.contains("\"tallies\":[")
        && v.tallies.windows(2).all(|w| w[0].key <= w[1].key);
    log(
        "bd059_04_tallies.jsonl",
        &[line(
            "BD-059.04",
            "chem-claims/rule-2/keyed-tallies",
            &[("registry", d(&json))],
            ok,
            t,
        )],
    );
    assert!(ok, "tallies {ta:?} {tb:?}; {v}");
}

#[test]
fn rule_2_property_stored_gate_equals_derived_or_the_check_fails() {
    let seed = base_seed(SEED);
    let mut lines = Vec::new();
    let probe = green_row(None);
    let env = workspace("r2-property", std::slice::from_ref(&probe), REV_A);
    let ctx = context_with(env.clone());
    let fresh = commit_receipt(&env, "fresh", &receipt(&env, &probe, Some(REV_A)));
    let mut stale_rc = receipt(&env, &probe, Some(REV_B));
    stale_rc.digests.insert("policy".into(), "b3:00".into());
    let stale = commit_receipt(&env, "stale", &stale_rc);
    let mut failed_rc = receipt(&env, &probe, Some(REV_A));
    failed_rc.honest = "failed".into();
    let failed = commit_receipt(&env, "failed", &failed_rc);
    let mut fail = Vec::new();
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0x9e37_79b9));
        // The test's own ground truth: green only with a fresh receipt, an implemented row and a resolved provider.
        let evidence = rng.pick(&[Some(&fresh), Some(&stale), Some(&failed), None]);
        let mut r = green_row(evidence.map(String::as_str));
        let implemented = rng.coin() || rng.coin();
        if !implemented {
            r.implementation_status = ImplStatus::Unimplemented;
        }
        let provider = rng.coin() || rng.coin();
        if !provider {
            r.provider_scope = None;
        }
        let expect = if evidence == Some(&fresh) && implemented && provider {
            GateState::Green
        } else {
            GateState::Ungated
        };
        r.gate = rng.pick(&[GateState::Green, GateState::Ungated]);
        let v = check::check(&registry(vec![r.clone()]), "b3:x", &ctx);
        let derived = tally(&v, &r.key.to_string()).map(|x| x.0);
        let ok = derived == Some(expect) && v.has_rule("rule-2") == (r.gate != expect);
        if !ok {
            fail.push(format!(
                "seed {seed} case {case}: expected {expect}, derived {derived:?}, stored {}, rule-2 {}",
                r.gate,
                v.has_rule("rule-2")
            ));
        }
        lines.push(line(
            "BD-059.04",
            "chem-claims/rule-2/property-derived-equals-stored",
            &[
                ("seed", format!("seed:{seed}")),
                ("row", d(&format!("{case}"))),
            ],
            ok,
            t,
        ));
    }
    log("bd059_04_property.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

/// A run that judges one tree reads each declared input set once. The kept digests answer for that tree and that
/// input set only, and an environment without a memo sees every change.
#[test]
fn rule_2_kept_digests_answer_for_one_tree_and_one_input_set() {
    let probe = green_row(None);
    let mut env = workspace("r2-memo", std::slice::from_ref(&probe), REV_A);
    let rc = receipt(&env, &probe, Some(REV_B));
    let row = green_row(Some(&commit_receipt(&env, "memo", &rc)));
    let fresh = |env: &receipts::ReceiptEnv| {
        receipts::verify(env, &row.key, GATE, &row.gate_evidence[GATE]).map(|v| v.0)
    };
    env.digest_memo = Some(Default::default());
    assert_eq!(fresh(&env), Ok(Freshness::DigestReuse));

    let other = workspace("r2-memo-other", std::slice::from_ref(&probe), REV_A);
    commit_receipt(&other, "memo", &rc);
    for root in [&env.root, &other.root] {
        write(
            root,
            "src/lib.rs",
            "pub fn evaluate(x: f64) -> f64 { x * 3.0 }\n",
        );
    }
    // The same run keeps the digests it read.
    assert_eq!(fresh(&env), Ok(Freshness::DigestReuse));
    let stale = |env: &receipts::ReceiptEnv| {
        fresh(env).is_err_and(|e| e.contains("dependency digest changed"))
    };
    let mut moved = env.clone();
    moved.root = other.root.clone();
    assert!(stale(&moved), "a memo answered for another tree");
    // The same paths under another role: every read stays covered, and only the digests can tell the sets apart.
    let mut regrouped = env.clone();
    let decl = regrouped.declarations.get_mut(GATE).expect("declared");
    decl.inputs[1].0 = "scope".into();
    assert!(stale(&regrouped), "a memo answered for another input set");
    env.digest_memo = None;
    assert!(stale(&env), "a check without a memo missed a change");
}

#[test]
fn rule_2_property_receipt_only_commits_keep_the_digest_and_one_byte_changes_it() {
    let seed = base_seed(SEED ^ 0xd1);
    let mut lines = Vec::new();
    let mut fail = Vec::new();
    let probe = green_row(None);
    let env = workspace("r2-digest", std::slice::from_ref(&probe), REV_A);
    let decl = declared();
    for case in 0..CASES {
        let t = Instant::now();
        let mut rng = Rng(seed ^ case.wrapping_mul(0x51_7cc1));
        let before = receipts::compute_digests(&env.root, &decl).expect("digests");
        // A receipt-only commit: a new in-tree receipt and the row's generated status and receipt fields.
        let rc = receipt(&env, &probe, Some(REV_A));
        let reference = commit_receipt(&env, &format!("case-{case}"), &rc);
        let mut row = green_row(Some(&reference));
        row.gate = rng.pick(&[GateState::Green, GateState::Ungated, GateState::Refused]);
        if rng.coin() {
            row.evidence
                .push(xtask::check_chem_claims::model::Evidence {
                    kind: xtask::check_chem_claims::model::EvidenceKind::Receipt,
                    reference: reference.clone(),
                });
        }
        let claims_before =
            std::fs::read_to_string(env.root.join("fchem-claims.json")).expect("claims");
        write(
            &env.root,
            "fchem-claims.json",
            &registry(vec![row]).render(),
        );
        let after = receipts::compute_digests(&env.root, &decl).expect("digests");
        let kept = before == after;
        write(&env.root, "fchem-claims.json", &claims_before);
        // A one-byte change at a random offset of a random declared input changes its group's digest.
        let file = rng.pick(&DECLARED_FILES);
        let path = env.root.join(file);
        let original = std::fs::read(&path).expect("input");
        let mut mutated = original.clone();
        let at = rng.below(mutated.len());
        mutated[at] = if mutated[at] == b'#' { b'%' } else { b'#' };
        std::fs::write(&path, &mutated).expect("mutate");
        let changed = receipts::compute_digests(&env.root, &decl).expect("digests") != before;
        std::fs::write(&path, &original).expect("restore");
        let ok = kept && changed;
        if !ok {
            fail.push(format!(
                "seed {seed} case {case}: receipt-only commit kept {kept}; one byte at {file}:{at} changed {changed}"
            ));
        }
        lines.push(line(
            "BD-059.04",
            "chem-claims/rule-2/property-execution-input-digest",
            &[("seed", format!("seed:{seed}")), ("input", d(file))],
            ok,
            t,
        ));
    }
    log("bd059_04_digest_property.jsonl", &lines);
    assert!(fail.is_empty(), "{}", fail.join("\n"));
}

#[test]
fn rule_2_store_lookup_finds_an_exact_revision_receipt_published_out_of_tree() {
    let t = Instant::now();
    let probe = green_row(None);
    let mut env = workspace("r2-store", std::slice::from_ref(&probe), REV_A);
    let store = scratch("r2-store-ledger");
    let rc = receipt(&env, &probe, Some(REV_A));
    let address = publish_receipt(&store, &rc);
    env.store = Some(store.clone());
    // Cited by content address, and found without any citation (publication without self-reference).
    let cited = receipts::derive(&green_row(Some(&address)), &env).state;
    let found = receipts::derive(&green_row(None), &env).state;
    // A store entry whose bytes do not hash to its name refuses the store.
    let hex = address.trim_start_matches("ledger:b3:");
    write(&store, hex, "{}");
    let forged = receipts::derive(&green_row(Some(&address)), &env);
    let ok = cited == GateState::Green
        && found == GateState::Green
        && forged.state == GateState::Ungated
        && forged
            .reasons
            .iter()
            .any(|m| m.contains("does not hash to its address"));
    log(
        "bd059_04_store.jsonl",
        &[line(
            "BD-059.04",
            "chem-claims/rule-2/out-of-tree-store",
            &[("receipt", address.trim_start_matches("ledger:").to_owned())],
            ok,
            t,
        )],
    );
    assert!(
        ok,
        "cited {cited}, found {found}, forged {:?}",
        forged.reasons
    );
}

#[test]
fn rule_2_refuses_empty_observed_reads_digest_reuse_and_path_traversal_refs() {
    let probe = green_row(None);
    let mut env = workspace("r2-soundness", std::slice::from_ref(&probe), REV_A);
    let store = scratch("r2-soundness-ledger");
    env.store = Some(store);

    // 1. Empty observed_reads cannot reuse digests across revisions.
    let mut empty_reads = receipt(&env, &probe, Some(REV_B));
    empty_reads.observed_reads.clear();
    let empty_row = green_row(Some(&commit_receipt(&env, "empty-reads", &empty_reads)));
    let err = receipts::verify(&env, &empty_row.key, GATE, &empty_row.gate_evidence[GATE])
        .expect_err("empty observed_reads must refuse digest reuse");
    assert!(err.contains("empty observed_reads"), "{err}");

    // 2. ledger:b3:<non-hex64> path traversal is refused before reading from store.
    let err = receipts::resolve_ref(&env, "ledger:b3:../escape")
        .expect_err("non-hex64 ledger ref must be refused");
    assert!(err.contains("64-hex"), "{err}");

    // 3. Fixture evidence cannot point to a directory or traverse outside the workspace.
    for bad_fixture in [".", "fixtures", "../outside.tsv", "/etc/hosts"] {
        let mut r = green_row(Some(&commit_receipt(
            &env,
            "fresh-for-fixture",
            &receipt(&env, &probe, Some(REV_A)),
        )));
        r.evidence = vec![xtask::check_chem_claims::model::Evidence {
            kind: xtask::check_chem_claims::model::EvidenceKind::Fixture,
            reference: bad_fixture.to_owned(),
        }];
        let derived = receipts::derive(&r, &env);
        assert_eq!(
            derived.state,
            GateState::Ungated,
            "bad fixture ref `{bad_fixture}` must not derive green: {:?}",
            derived.reasons
        );
    }
}

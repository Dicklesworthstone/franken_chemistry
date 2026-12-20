#![forbid(unsafe_code)]
//! FW-72.02: Planted dead-gate discovery (reproducing qualify.rs:491 constant-false & ignored
//! JourneyTimestamp bypasses), minimal hitting-set parity, budget truncation, and HDD shrinking
//! tests for `xtask ldfi-audit` (FW-72.01).

#[path = "ci_support/mod.rs"]
mod ci_support;

use std::collections::BTreeSet;
use std::time::Instant;

use xtask::ci::ldfi::hdd::{HddNode, HddShrinker};
use xtask::ci::ldfi::inject::{LdfiBudget, run_ldfi_audit};
use xtask::ci::ldfi::provenance::{AtomKind, ProvAtom, ProvExpr, enumerate_minimal_cuts};
use xtask::ci::ldfi::report_to_json;
use xtask::ci::ldfi::targets::{audit_installed_receipt_verifier, audit_receipt_verifier};
use xtask::dsr::receipt::{ContainmentEvidence, verify_qualification_receipt};
use xtask::journey::b3::digest;
use xtask::journey::run_log::RunLine;

fn eval_bool(expr: &ProvExpr, cut: &BTreeSet<usize>) -> bool {
    match expr {
        ProvExpr::Atom(a) => !cut.contains(a),
        ProvExpr::And(cs) => cs.iter().all(|c| eval_bool(c, cut)),
        ProvExpr::Or(cs) => cs.iter().any(|c| eval_bool(c, cut)),
    }
}

fn brute_force_minimal_cuts(expr: &ProvExpr, n_atoms: usize, max_k: usize) -> Vec<BTreeSet<usize>> {
    let mut cuts = Vec::new();
    for mask in 1usize..(1usize << n_atoms) {
        let mut s = BTreeSet::new();
        for i in 0..n_atoms {
            if (mask & (1 << i)) != 0 {
                s.insert(i);
            }
        }
        if s.len() <= max_k && !eval_bool(expr, &s) {
            cuts.push(s);
        }
    }
    cuts.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    let mut minimal: Vec<BTreeSet<usize>> = Vec::new();
    for s in cuts {
        if !minimal.iter().any(|m| m.is_subset(&s)) {
            minimal.push(s);
        }
    }
    minimal
}

#[test]
fn minimal_cut_enumeration_matches_bruteforce_on_and_or_and_3layer_trees() {
    // 1. Single-point failure AND(0, 1, 2)
    let t1 = ProvExpr::And(vec![ProvExpr::Atom(0), ProvExpr::Atom(1), ProvExpr::Atom(2)]);
    assert_eq!(enumerate_minimal_cuts(&t1, 3, 64).cuts(), brute_force_minimal_cuts(&t1, 3, 3));

    // 2. Redundant 2-of-2 OR backup: OR(0, 1) -> only cut is {0, 1}
    let t2 = ProvExpr::Or(vec![ProvExpr::Atom(0), ProvExpr::Atom(1)]);
    assert_eq!(enumerate_minimal_cuts(&t2, 3, 64).cuts(), brute_force_minimal_cuts(&t2, 2, 3));
    assert_eq!(enumerate_minimal_cuts(&t2, 3, 64).cuts().len(), 1);

    // 3. 3-layer AND/OR tree: AND(0, OR(AND(1, 2), AND(3, 4)))
    let t3 = ProvExpr::And(vec![
        ProvExpr::Atom(0),
        ProvExpr::Or(vec![
            ProvExpr::And(vec![ProvExpr::Atom(1), ProvExpr::Atom(2)]),
            ProvExpr::And(vec![ProvExpr::Atom(3), ProvExpr::Atom(4)]),
        ]),
    ]);
    assert_eq!(enumerate_minimal_cuts(&t3, 3, 64).cuts(), brute_force_minimal_cuts(&t3, 5, 3));
}

#[test]
fn ldfi_discovers_qualify_491_constant_false_and_ignored_timestamp_loopholes_and_budget_cap() {
    let atoms = vec![
        ProvAtom::new("seal", AtomKind::SealDigest, "data/chemdb/SEAL"),
        ProvAtom::new("journey_ts", AtomKind::JourneyTimestamp, "ledger/journeys/j-a-01.json"),
        ProvAtom::new("registry_row", AtomKind::RegistryEntry, "registries/non_deletion.toml"),
        ProvAtom::new("grant_bit", AtomKind::GrantBit, "fchem-admit/grant"),
        ProvAtom::new("dsr_undeclared_read", AtomKind::UndeclaredReadProbe, "xtask/src/dsr/qualify.rs:491"),
        ProvAtom::new("close_reason", AtomKind::CloseReason, ".beads/issues.jsonl"),
    ];
    let formula = ProvExpr::And((0..atoms.len()).map(ProvExpr::Atom).collect());

    // Planted Loophole 1: broken freshness checker ignoring JourneyTimestamp >= 14d!
    let rep_ts = run_ldfi_audit(
        "broken-journey-freshness",
        &atoms,
        &formula,
        LdfiBudget::default(),
        |faults| !faults.iter().any(|f| f.kind() != AtomKind::JourneyTimestamp),
    );
    assert!(!rep_ts.is_clean());
    assert_eq!(rep_ts.loopholes().len(), 1);
    assert_eq!(rep_ts.loopholes()[0].rule(), "ldfi/uncaught-minimal-cut");
    assert_eq!(rep_ts.loopholes()[0].faults()[0].kind(), AtomKind::JourneyTimestamp);

    // Planted Loophole 2: reproducing qualify.rs:491 hardcoded `undeclared_reads_detected: false`!
    let rep_dsr = run_ldfi_audit(
        "broken-dsr-qualify-491",
        &atoms,
        &formula,
        LdfiBudget::default(),
        |faults| {
            let undeclared_reads_detected = false; // planted constant-false stub!
            let other_fault = faults.iter().any(|f| f.kind() != AtomKind::UndeclaredReadProbe);
            !undeclared_reads_detected && !other_fault
        },
    );
    assert!(!rep_dsr.is_clean());
    assert_eq!(rep_dsr.loopholes().len(), 1);
    assert_eq!(
        rep_dsr.loopholes()[0].faults()[0].kind(),
        AtomKind::UndeclaredReadProbe
    );

    // Honest Control: hardened checker rejects 100% of synthesized minimal cuts -> 0 loopholes!
    let rep_ok = run_ldfi_audit(
        "hardened-checker",
        &atoms,
        &formula,
        LdfiBudget::default(),
        |faults| faults.is_empty(),
    );
    assert!(rep_ok.is_clean());
    assert_eq!(rep_ok.loopholes().len(), 0);
    assert_eq!(rep_ok.checked_cuts(), 6);

    // Budget cap test (`--max-cuts 4` over 6 minimal cuts) -> truncated == true, never silent PASS!
    let started = Instant::now();
    let rep_cap = run_ldfi_audit(
        "budget-capped-checker",
        &atoms,
        &formula,
        LdfiBudget::new(3, 4, 120_000),
        |faults| faults.is_empty(),
    );
    assert!(rep_cap.truncated(), "exceeding max_cuts=4 must report truncated: true");
    assert!(rep_cap.fallback_static_pd_required());
    assert!(!rep_cap.is_clean(), "truncated audit must never claim silent PASS");
    let json = report_to_json(&rep_cap);
    assert!(json.contains("\"truncated\":true"));
    let line = RunLine::check("BD-001", "FW-72.02/ldfi-budget-cap", started)
        .input("ldfi_json", digest(json.as_bytes()))
        .outcome("PASS")
        .extra("fw_bead", "\"FW-72.02\"".to_owned())
        .extra("checked_cuts", rep_cap.checked_cuts().to_string())
        .extra("truncated", "true".to_owned())
        .render()
        .unwrap();
    ci_support::assert_lines_validate(&[line]);
}

#[test]
fn hdd_shrinker_reduces_50_entry_json_fixture_to_minimal_core() {
    // Build a 50-entry JSON fixture where ONLY key `"entry_37": "FCHEM-CLM-RAW-COLOR"` fails.
    let mut lines = vec!["{".to_owned()];
    for i in 0..50 {
        let val = if i == 37 {
            "FCHEM-CLM-RAW-COLOR"
        } else {
            "ok"
        };
        let comma = if i < 49 { "," } else { "" };
        lines.push(format!("  \"entry_{i:02}\": \"{val}\"{comma}"));
    }
    lines.push("}".to_owned());
    let fixture = lines.join("\n");
    let tree = HddNode::from_json_lines(&fixture);
    assert_eq!(tree.node_count(), 50);

    let shrinker = HddShrinker::default();
    let res = shrinker
        .shrink(&tree, |text| text.contains("FCHEM-CLM-RAW-COLOR"))
        .unwrap();
    assert!(
        res.final_leaves() <= 3,
        "expected HDD to shrink 50 entries to <= 3, got {}",
        res.final_leaves()
    );
    assert_eq!(res.final_leaves(), 1);
    assert!(res.shrunk_text().contains("FCHEM-CLM-RAW-COLOR"));
    assert!(res.steps_used() <= 256);
    assert!(!res.truncated());
}

/// The command audits the installed verifier, and the audit can fail: a verifier that overlooks a fact is reported for
/// exactly that fact, one that accepts everything for every fact, and one that refuses everything for that.
#[test]
fn the_receipt_audit_attacks_the_real_verifier_and_names_what_a_weaker_one_misses() {
    let budget = LdfiBudget::default();
    let installed = audit_installed_receipt_verifier(budget);
    assert!(installed.is_clean(), "{}", report_to_json(&installed));
    assert_eq!(installed.checked_cuts(), installed.total_enumerated_cuts());

    let missed = |report: &xtask::ci::ldfi::inject::LdfiAuditReport| -> Vec<String> {
        report.loopholes().iter().flat_map(|h| h.faults()).map(|f| f.atom_id().to_owned()).collect()
    };
    // The stub at qualify.rs:491 reported "no undeclared read" whatever was read.
    let stub = audit_receipt_verifier(budget, |receipt, policy| {
        let mut receipt = receipt.clone();
        receipt.undeclared_reads_detected = false;
        receipt.containment_evidence = ContainmentEvidence::CleanExportUnobserved {
            host_os: "linux".to_owned(),
            reason: "never looked".to_owned(),
        };
        verify_qualification_receipt(&receipt, policy, false, None).is_ok()
    });
    assert_eq!(missed(&stub), ["undeclared_read", "undeclared_read_flag"]);
    let ignores_exit_codes = audit_receipt_verifier(budget, |receipt, policy| {
        let mut receipt = receipt.clone();
        receipt.commands.iter_mut().for_each(|c| c.exit_code = 0);
        verify_qualification_receipt(&receipt, policy, false, None).is_ok()
    });
    assert_eq!(missed(&ignores_exit_codes), ["command_exit_code"]);

    let accepts_all = audit_receipt_verifier(budget, |_, _| true);
    assert_eq!(accepts_all.loopholes().len(), installed.checked_cuts());
    let refuses_all = audit_receipt_verifier(budget, |_, _| false);
    assert!(!refuses_all.is_clean());
    assert_eq!(refuses_all.loopholes()[0].rule(), "ldfi/honest-input-refused");
}

//! The gate `cargo xtask ldfi-audit` attacks (FW-72.01): the verifier that decides whether a qualification receipt may
//! promote a commit. The audit builds a receipt that verifier accepts, corrupts one supporting fact at a time, and
//! requires a refusal each time.
//!
//! `locks`, `deps_closure` and the command logs are outside this verifier's reach: the execution-input digest binds
//! the first two, and `xtask integrate` recomputes that digest from the candidate.

use std::collections::BTreeMap;

use crate::dsr::policy::{QualificationPolicy, SeparationMode};
use crate::dsr::receipt::{
    CommandRecord, ContainmentEvidence, QualificationReceipt, verify_qualification_receipt,
};
use crate::dsr::sha256::sha256_hex;
use crate::journey::b3::digest;

use super::inject::{LdfiAuditReport, LdfiBudget, run_ldfi_audit};
use super::provenance::{AtomKind, ProvAtom, ProvExpr};

pub const RECEIPT_VERIFIER: &str = "dsr::receipt::verify_qualification_receipt";

type Corruption = fn(&mut QualificationReceipt);

/// Every fact the verifier must insist on, and a way to break it.
const RECEIPT_FACTS: [(&str, AtomKind, Corruption); 22] = [
    ("schema", AtomKind::GateEvidence, |r| r.schema.push('0')),
    ("writer_authority_id", AtomKind::GrantBit, |r| r.writer_authority_id.push('0')),
    ("separation_mode", AtomKind::GrantBit, |r| r.separation_mode = SeparationMode::StrongPrincipal),
    ("candidate_commit", AtomKind::SealDigest, |r| r.candidate_commit.truncate(39)),
    ("candidate_tree", AtomKind::SealDigest, |r| r.candidate_tree.truncate(39)),
    ("base_commit", AtomKind::SealDigest, |r| r.base_commit.truncate(39)),
    ("execution_input_digest", AtomKind::SealDigest, |r| r.execution_input_digest.truncate(66)),
    ("policy_digest", AtomKind::SealDigest, |r| r.policy_digest = digest(b"another policy")),
    ("toolchain", AtomKind::RegistryEntry, |r| r.toolchain.push('0')),
    ("features", AtomKind::RegistryEntry, |r| r.features.clear()),
    ("controls_executed", AtomKind::RegistryEntry, |r| r.controls_executed.truncate(1)),
    ("commands", AtomKind::GateEvidence, |r| r.commands.clear()),
    ("command_text", AtomKind::GateEvidence, |r| r.commands[0].command.push_str(" --help")),
    ("command_exit_code", AtomKind::GateEvidence, |r| r.commands[0].exit_code = 1),
    ("dirty_before", AtomKind::GateEvidence, |r| r.dirty_before = true),
    ("dirty_after", AtomKind::GateEvidence, |r| r.dirty_after = true),
    ("github_actions_run_id", AtomKind::GateEvidence, |r| r.github_actions_run_id = Some("1".to_owned())),
    ("out_dir_fresh", AtomKind::GateEvidence, |r| r.out_dir_fresh = false),
    ("undeclared_read", AtomKind::UndeclaredReadProbe, |r| {
        r.containment_evidence = traced(&["/outside/secret"]);
        r.undeclared_reads_detected = true;
    }),
    // The stub this audit was written for: a read was seen, and the flag still says there was none.
    ("undeclared_read_flag", AtomKind::UndeclaredReadProbe, |r| {
        r.containment_evidence = traced(&["/outside/secret"]);
    }),
    ("source_mutated_during_build", AtomKind::GateEvidence, |r| r.source_mutated_during_build = true),
    ("qualified", AtomKind::GateEvidence, |r| r.qualified = false),
];

fn traced(undeclared: &[&str]) -> ContainmentEvidence {
    ContainmentEvidence::OsTracedLinux {
        tool: "strace".to_owned(),
        allowlist_b3: digest(b"allowlist"),
        observed_reads: Vec::new(),
        undeclared_paths: undeclared.iter().map(|p| (*p).to_owned()).collect(),
    }
}

/// A receipt the verifier accepts under `policy`.
fn honest_receipt(policy: &QualificationPolicy) -> QualificationReceipt {
    QualificationReceipt {
        schema: "fchem.dsr.qualification.v1".to_owned(),
        writer_authority_id: policy.authority_id.clone(),
        separation_mode: policy.separation_mode,
        candidate_commit: "1".repeat(40),
        candidate_tree: "2".repeat(40),
        base_commit: "3".repeat(40),
        execution_input_digest: digest(b"execution inputs"),
        policy_digest: policy.canonical_digest(),
        toolchain: policy.toolchain.clone(),
        features: policy.features.clone(),
        locks: BTreeMap::new(),
        deps_closure: BTreeMap::new(),
        controls_executed: policy.required_controls.clone(),
        commands: policy
            .commands
            .iter()
            .map(|command| CommandRecord {
                command: command.clone(),
                exit_code: 0,
                stdout_b3: digest(b""),
                stderr_b3: digest(b""),
                log_sha256: sha256_hex(b""),
            })
            .collect(),
        dirty_before: false,
        dirty_after: false,
        github_actions_run_id: None,
        out_dir_fresh: true,
        containment_evidence: traced(&[]),
        undeclared_reads_detected: false,
        source_mutated_during_build: false,
        qualified: true,
    }
}

/// Attack `accepts` with every fact in turn. It is handed the receipt and the policy it was written under.
pub fn audit_receipt_verifier(
    budget: LdfiBudget,
    mut accepts: impl FnMut(&QualificationReceipt, &QualificationPolicy) -> bool,
) -> LdfiAuditReport {
    let policy = QualificationPolicy::default_cooperative("ldfi-audit");
    let honest = honest_receipt(&policy);
    let atoms: Vec<ProvAtom> = RECEIPT_FACTS
        .iter()
        .map(|(id, kind, _)| ProvAtom::new(*id, *kind, format!("qualification.json:{id}")))
        .collect();
    let formula = ProvExpr::And((0..atoms.len()).map(ProvExpr::Atom).collect());
    run_ldfi_audit(RECEIPT_VERIFIER, &atoms, &formula, budget, |faults| {
        let mut receipt = honest.clone();
        for (id, _, corrupt) in &RECEIPT_FACTS {
            if faults.iter().any(|fault| fault.atom_id() == *id) {
                corrupt(&mut receipt);
            }
        }
        accepts(&receipt, &policy)
    })
}

/// The audit of the installed verifier, through the JSON form `xtask integrate` reads.
#[must_use]
pub fn audit_installed_receipt_verifier(budget: LdfiBudget) -> LdfiAuditReport {
    audit_receipt_verifier(budget, |receipt, policy| {
        QualificationReceipt::from_json(&receipt.to_json())
            .is_ok_and(|read| verify_qualification_receipt(&read, policy, false, None).is_ok())
    })
}

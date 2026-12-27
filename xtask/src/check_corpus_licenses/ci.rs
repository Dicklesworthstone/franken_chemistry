//! CI wiring pieces that exist at M0 (BD-054.09; plan §33.6, §47.5, §47.6 rules 1 and 3, §50.1, §51.1).
//!
//! - [`kill_for`]: the fixed four-row finding-to-kill table. Checks (2), (3) and (4), and check (6)'s
//!   unattributed-data findings (`blank-citation`, `attribution-missing`), fire KILL-WEDGE-04; the KILL-DATA-05
//!   detector fires KILL-DATA-05. Each is a hard failure: the command exits `1`, which blocks the merge once the CI
//!   command calls it. An arm that could not run (`git-unavailable`, `tracked-file-unreadable`,
//!   `tracked-not-hashed`) also exits `1` but fires no kill: it is no evidence of a breach.
//! - [`record_check`]: no tracked file under `.github/workflows/` (§47.6 rule 1: CI is one command run through DSR,
//!   never GitHub Actions), and, when `docs/delivery/CI.md` exists, it runs `check-corpus-licenses` on the three
//!   triggers (a change under `data/`, every merge, before every `fchem-pack seal`). CI.md is BD-003's and absent at
//!   M0: that is stated as `not wired`, never as a pass.
//! - The seal receipt ([`receipt_text`], [`verify_receipt`]): a green run writes a receipt binding the corpus digest
//!   (licence map, register and every pack file under `data/chemdb`, SEAL files excluded); a seal may proceed only
//!   with a green receipt bound to the identical digest. The `fchem-pack seal` entry point itself must enforce this
//!   (BD-052.04's module in `crates/fchem-packs`), which this bead does not edit: that guard is an OPEN need, and the
//!   `--seal` wrapper in [`super::cli`] is the xtask side.

use super::corpus::{CI_RECORD, Corpus, parse_b3};
use super::report::Report;
use super::{CheckId, CheckRun, Finding, Kill};
use crate::journey::b3;

/// The finding-to-kill table (BD-054.09; §51.1).
#[must_use]
pub fn kill_for(check: CheckId, rule: &str) -> Option<Kill> {
    // An arm that could not run fails the run (exit 1) but is not a breach, so it fires no kill (lead ruling J5).
    if matches!(
        rule,
        "git-unavailable" | "tracked-file-unreadable" | "tracked-not-hashed"
    ) {
        return None;
    }
    match check {
        CheckId::Quarantine | CheckId::ShareAlike | CheckId::FactsCap => Some(Kill::Wedge04),
        CheckId::Attribution if matches!(rule, "blank-citation" | "attribution-missing") => {
            Some(Kill::Wedge04)
        }
        CheckId::KillData05 => Some(Kill::Data05),
        CheckId::Rights | CheckId::Evidence => Some(Kill::Data90),
        _ => None,
    }
}

/// The three §33.6 / G-DATA-06 triggers, as phrases CI.md must carry on a line naming the command.
pub const TRIGGERS: [(&str, &str); 3] = [
    ("data/", "every change under data/"),
    ("merge", "every merge"),
    ("fchem-pack seal", "before every fchem-pack seal"),
];

/// The CI record arm.
#[must_use]
pub fn record_check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    for t in corpus.tracked.as_deref().unwrap_or(&[]) {
        if t.path.starts_with(".github/workflows/") {
            run.cases += 1;
            run.findings.push(
                Finding::new(
                    CheckId::CiRecord,
                    "github-workflow",
                    t.path.clone(),
                    "no GitHub Actions workflow: CI is one command run through DSR (§47.6 rule 1)",
                    "a tracked workflow file",
                )
                .with_input(b3::hash(t.path.as_bytes())),
            );
        }
    }
    match &corpus.ci_record {
        None => run.notes.push(format!(
            "ci-wiring: not wired ({CI_RECORD} is absent: BD-003 writes it, BD-027 adds `cargo xtask ci`); the three \
             triggers and the planted CI runs stay OPEN"
        )),
        Some(text) => {
            run.cases += 1;
            let lines: Vec<&str> = text.lines().filter(|l| l.contains("check-corpus-licenses")).collect();
            for (phrase, trigger) in TRIGGERS {
                if !lines.iter().any(|l| l.contains(phrase)) {
                    run.findings.push(
                        Finding::new(
                            CheckId::CiRecord,
                            "ci-trigger-missing",
                            CI_RECORD,
                            format!("check-corpus-licenses runs on {trigger} (§33.6; G-DATA-06)"),
                            format!("no line naming the command and `{phrase}`"),
                        )
                        .with_input(b3::hash(text.as_bytes())),
                    );
                }
            }
        }
    }
    run
}

/// The receipt's schema line.
pub const RECEIPT_SCHEMA: &str = "fchem.corpus-licences-receipt.v1";

/// The receipt a run writes: verdict, corpus digest, not-live slots.
#[must_use]
pub fn receipt_text(report: &Report) -> String {
    let not_live: Vec<&str> = report
        .slots
        .iter()
        .filter(|s| !s.status.is_live())
        .map(|s| s.check.label())
        .collect();
    format!(
        "{RECEIPT_SCHEMA}\nverdict\t{}\ncorpus\tb3:{}\nfindings\t{}\nnot_live\t{}\n",
        if report.is_ok() { "PASS" } else { "FAIL" },
        b3::hex(&report.corpus_digest),
        report.findings.len(),
        if not_live.is_empty() {
            "-".to_owned()
        } else {
            not_live.join(",")
        }
    )
}

/// Accept a receipt only when it is green and bound to `corpus_digest` (the inputs about to be sealed).
pub fn verify_receipt(text: &str, corpus_digest: &[u8; 32]) -> Result<(), String> {
    let mut lines = text.lines();
    if lines.next() != Some(RECEIPT_SCHEMA) {
        return Err(format!("not a `{RECEIPT_SCHEMA}` receipt"));
    }
    let mut fields = std::collections::BTreeMap::new();
    for line in lines {
        let (key, value) = line
            .split_once('\t')
            .ok_or_else(|| "malformed receipt line".to_owned())?;
        if !matches!(key, "verdict" | "corpus" | "findings" | "not_live") {
            return Err(format!("unknown receipt field {key:?}"));
        }
        if value.trim().is_empty() || value.contains('\t') {
            return Err(format!("malformed receipt field {key:?}"));
        }
        if fields.insert(key, value).is_some() {
            return Err(format!("receipt field {key:?} repeated"));
        }
    }
    let get = |key: &str| {
        fields
            .get(key)
            .copied()
            .ok_or_else(|| format!("the receipt names no {key}"))
    };
    let verdict = get("verdict")?;
    if verdict != "PASS" {
        return Err(format!("the receipt's verdict is {verdict}, not PASS"));
    }
    if get("findings")? != "0" {
        return Err("a PASS receipt must report zero findings".to_owned());
    }
    // The only optional v1 slots are the two hooks and the CI record,
    // in the order emitted by receipt_text.
    let not_live = get("not_live")?;
    if !matches!(
        not_live,
        "-" | "9" | "10" | "ci-record" | "9,10" | "9,ci-record" | "10,ci-record" | "9,10,ci-record"
    ) {
        return Err(format!("invalid not_live slots {not_live:?}"));
    }
    let bound =
        parse_b3(get("corpus")?).ok_or_else(|| "invalid receipt corpus digest".to_owned())?;
    if bound != *corpus_digest {
        return Err(format!(
            "the receipt is bound to b3:{}, the corpus is now b3:{}: re-run the check",
            b3::hex(&bound),
            b3::hex(corpus_digest)
        ));
    }
    Ok(())
}

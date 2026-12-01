//! Check (8): every corpus marked `evidence` passed its lineage audit and de-duplication (BD-054.06; plan §33.5,
//! §33.6, INV-DATA-10).
//!
//! A corpus is marked evidence by any TOML file under `data/` whose root table sets `role = "evidence"` ([U] default,
//! the reading check (7) uses for oracles). The lineage audit is BD-122's (M1, WP-34; G-DATA-03, 50 "Gold"
//! polymers) and no audit record format exists at M0, so this check reads none: a marked corpus without a
//! `lineage_audit` entry fails `evidence-without-lineage-audit`, and one with an entry fails
//! `lineage-audit-not-readable-at-m0` (fail-closed: at M0 no corpus can be evidence). An unmarked corpus passes.

use super::corpus::Corpus;
use super::{CheckId, CheckRun, Finding};

#[must_use]
pub fn check(corpus: &Corpus) -> CheckRun {
    let mut run = CheckRun::default();
    for m in corpus
        .data_manifests
        .iter()
        .filter(|m| m.role == "evidence")
    {
        run.cases += 1;
        let has_record = m
            .table
            .as_ref()
            .is_ok_and(|t| t.contains_key("lineage_audit"));
        let (rule, observed) = if has_record {
            (
                "lineage-audit-not-readable-at-m0",
                "a lineage_audit entry, but audit records are BD-122's (M1) and none is read at M0",
            )
        } else {
            ("evidence-without-lineage-audit", "no lineage_audit record")
        };
        run.findings.push(
            Finding::new(
                CheckId::Lineage,
                rule,
                m.path.clone(),
                "a passing lineage audit and de-duplication before a corpus is evidence (INV-DATA-10; G-DATA-03)",
                observed,
            )
            .with_input(m.digest),
        );
    }
    run
}

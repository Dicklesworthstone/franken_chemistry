//! The oracle-policy checks G-VV-CGO-02, -03 and -04 (BD-061.03–.05; plan §48.11, §47.4, §33.4, §47.3, §48.10 CGR-05;
//! RISK-20). Oracles are one verification lane among several: no row goes green on agreement alone (§48.11, H-B6-B
//! downgraded).
//!
//! - [`fixture`] (CGO-02): an external code's output enters only as a committed fixture whose header records tool,
//!   version, input-deck hash, the full convention vector and the licence class (§33.4); an agreement whose fixtures
//!   lack a matched convention vector is never honest evidence for a gate arm (RISK-20); the CI command and every
//!   script it invokes are scanned for external-tool invocations (never generated in CI; §47.6 rule 1).
//! - [`transcription`] (CGO-03): a transcription record is content-addressed, carries author, reviewer and a non-blank
//!   rationale, two independent sources and an independent numerical or analytic check, and its checker is not its
//!   transcriber (PD-62). Its sign-off is a recorded attribution, never an authenticated signature (§47.3).
//! - [`disagreement`] (CGO-04): an oracle disagreement writes a bead request (a later step files it; nothing here runs
//!   `br`), turns the row `ungated`, and never moves a tolerance (PD-63).
//!
//! G-VV-CGO-01 (no oracle on the runtime path it verifies, a note per external dev-dependency) reads Cargo's dependency
//! data and is `cargo xtask check-oracles` (BD-061.02).
//!
//! Findings carry rule slugs, never `FCHEM-…` refusal codes: §29.6 has no code for these workflow checks, so a §56.0
//! line reports them with `refusal` null and the missing fields in its diagnostic extras (BD-061.03, R7). Nothing here
//! mints a colour or a grant (CGR-03).

pub mod disagreement;
pub mod fixture;
pub mod transcription;

use std::fmt;

use super::tolerances::{TolKey, ToleranceFile};
use super::toml::{Document, TableBlock, Value};
use super::{AuditVerdict, GateId, exceeds};

/// One finding of an oracle-policy check.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The rule slug, e.g. `cgo-02/missing-convention`.
    pub rule: &'static str,
    /// What it is about (a fixture, record, field or file).
    pub subject: String,
    /// What is wrong.
    pub detail: String,
}

impl Finding {
    pub(crate) fn new(
        rule: &'static str,
        subject: impl Into<String>,
        detail: impl Into<String>,
    ) -> Finding {
        Finding {
            rule,
            subject: subject.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.rule, self.subject, self.detail)
    }
}

/// The gate's verdict on a set of findings: `Pass` when there are none, else `Fail` with the finding count as residual
/// against the gate's bound from `fchem-gate-tolerances.toml` (INV-VV-02). A gate with no tolerance entry is
/// `NotApplicable`, never a pass.
#[must_use]
pub fn verdict(gate: GateId, findings: &[Finding], tol: &ToleranceFile) -> AuditVerdict {
    let Some(entry) = tol.get(&TolKey::gate(gate)) else {
        return AuditVerdict::NotApplicable {
            reason: "the gate has no fchem-gate-tolerances.toml entry",
        };
    };
    let residual = findings.len() as f64;
    if exceeds(residual, entry.bound()) {
        AuditVerdict::Fail {
            gate,
            residual,
            bound: entry.bound(),
        }
    } else {
        AuditVerdict::Pass
    }
}

/// `b3:<hex>` of `bytes` (the harness's §56.0 digest).
pub use crate::harness::log::b3;

/// True for `b3:` followed by 64 lowercase hex digits.
#[must_use]
pub fn is_b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// A root string entry.
pub(crate) fn root_str<'a>(doc: &'a Document, key: &str) -> Option<&'a str> {
    doc.root
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| match v {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// A string entry of a table block.
pub(crate) fn block_str<'a>(block: &'a TableBlock, key: &str) -> Option<&'a str> {
    block
        .entries
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| match v {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
}

/// The non-array table `[name]`, if present.
pub(crate) fn table<'a>(doc: &'a Document, name: &str) -> Option<&'a TableBlock> {
    doc.tables
        .iter()
        .find(|t| !t.array && t.path.len() == 1 && t.path[0] == name)
}

/// Every `[[name]]` element.
pub(crate) fn array<'a>(doc: &'a Document, name: &str) -> Vec<&'a TableBlock> {
    doc.tables
        .iter()
        .filter(|t| t.array && t.path.len() == 1 && t.path[0] == name)
        .collect()
}

/// The first key of `entries` outside `allowed`.
pub(crate) fn unknown_key<'a>(entries: &'a [(String, Value)], allowed: &[&str]) -> Option<&'a str> {
    entries
        .iter()
        .map(|(k, _)| k.as_str())
        .find(|k| !allowed.contains(k))
}

/// A non-blank string, trimmed.
pub(crate) fn non_blank(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

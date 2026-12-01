//! The coding agents' reward-hacking meta-gates (BD-060; plan §48.10, §48.13): CGR-05, the tolerance ratchet
//! ([`gate_tolerances`], with the exact-binomial requalification in [`binomial`] over [`bignum`]); CGR-07, non-deletion
//! and contract shrink ([`non_deletion`]); CGR-08, closure evidence ([`closures`]). [`tol_file`] reads the §48.13
//! subset of `fchem-gate-tolerances.toml` and OC records with BD-017's TOML reader; [`cli`] wires the three checks to
//! `cargo xtask check-tolerances`, `check-non-deletion` and `check-closures`.
//!
//! Every check is a function over injected texts; only the CLI asks git for a base revision, so the checks and their
//! tests run on an rch worker (no `.git`) and the base-revision arms of the CLI run locally. xtask mints no colour,
//! grant or refusal code: a finding is a CI gate verdict, not a §29.6 refusal.

pub mod bignum;
pub mod binomial;
pub mod cli;
pub mod closures;
pub mod gate_tolerances;
pub mod non_deletion;
pub mod tol_file;

use std::fmt;

use crate::json::format_json_string as jstr;

/// One gate finding: the rule slug (`cgr-05/…`, `cgr-07/…`, `cgr-08/…`), what it is about, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub subject: String,
    pub detail: String,
}

impl Finding {
    /// The finding as a JSON object.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"rule\":{},\"subject\":{},\"detail\":{}}}",
            jstr(self.rule),
            jstr(&self.subject),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.rule, self.subject, self.detail)
    }
}

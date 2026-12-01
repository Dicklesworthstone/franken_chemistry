//! `FchemError`: typed refusals from the §29.6 SUB row, and runtime lifecycle failures.
//!
//! The refusal shape mirrors `fchem_elements::Refusal` (code, reason, next actions). This L0 leaf may not depend
//! on any `fchem-*` crate (§44.2 row 24), so it carries its own copy of that shape rather than the type.

use std::fmt;

/// Canonical refusal codes this crate raises (§29.6, SUB row).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// Ambient-default profile, inline-fallback pool or effective-config mismatch at admission (§42.2; beads R1).
    RuntimeProfile,
}

impl RefusalCode {
    /// The `FCHEM-<AREA>-<CODE>` string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RuntimeProfile => "FCHEM-SUB-RUNTIME-PROFILE",
        }
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: what was refused and the ranked repairs that would admit it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Canonical code.
    pub code: RefusalCode,
    /// What was refused and why.
    pub reason: String,
    /// Ranked repairs, first is preferred.
    pub next_actions: Vec<String>,
}

impl Refusal {
    /// A refusal with one repair.
    #[must_use]
    pub fn new(
        code: RefusalCode,
        reason: impl Into<String>,
        next_action: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            next_actions: vec![next_action.into()],
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

/// Structural runtime states that stop an operation. These are not epistemic refusals: they say a region was
/// closed, halted or fenced, or that asupersync could not mint or spawn, never anything about a scientific claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lifecycle {
    /// The session lease expired; the session is fenced and accepts no new study (§42.3).
    LeaseExpired,
    /// The study halted by policy after a poisoned run (§42.3).
    StudyHalted,
    /// asupersync refused to mint a region or spawn a task, or the runtime is gone.
    Runtime(String),
}

/// The error type of `enter`, `run_bounded` and the region tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FchemError {
    /// A §29.6 refusal.
    Refused(Refusal),
    /// A lifecycle stop.
    Lifecycle(Lifecycle),
}

impl FchemError {
    /// The canonical refusal code, when this is a refusal.
    #[must_use]
    pub fn refusal_code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(r) => Some(r.code),
            Self::Lifecycle(_) => None,
        }
    }

    pub(crate) fn runtime(detail: impl fmt::Display) -> Self {
        Self::Lifecycle(Lifecycle::Runtime(detail.to_string()))
    }
}

impl From<Refusal> for FchemError {
    fn from(r: Refusal) -> Self {
        Self::Refused(r)
    }
}

impl fmt::Display for FchemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(r) => r.fmt(f),
            Self::Lifecycle(Lifecycle::LeaseExpired) => {
                f.write_str("session lease expired; session fenced")
            }
            Self::Lifecycle(Lifecycle::StudyHalted) => {
                f.write_str("study halted by policy after a poisoned run")
            }
            Self::Lifecycle(Lifecycle::Runtime(d)) => write!(f, "runtime: {d}"),
        }
    }
}

impl std::error::Error for FchemError {}

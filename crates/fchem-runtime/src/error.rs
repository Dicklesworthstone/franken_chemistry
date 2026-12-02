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
    /// A chained campaign before OPEN-OWN-02 admits one (§46.8; BD-602.05).
    CampaignUnapproved,
    /// A `ResumableStudy` resume whose saved-state content hash does not match the recorded checkpoint identity
    /// (§46.8; beads D1; BD-602.05).
    CheckpointMismatch,
}

impl RefusalCode {
    /// The `FCHEM-<AREA>-<CODE>` string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RuntimeProfile => "FCHEM-SUB-RUNTIME-PROFILE",
            Self::CampaignUnapproved => "FCHEM-SUB-CAMPAIGN-UNAPPROVED",
            Self::CheckpointMismatch => "FCHEM-SUB-CHECKPOINT-MISMATCH",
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
    /// A typed resource or envelope refusal for which §29.6 registers no SUB code (BD-030.01, BD-602.02): it carries
    /// no `FCHEM-*` string.
    Resource(ResourceError),
}

impl FchemError {
    /// The canonical refusal code, when this is a refusal.
    #[must_use]
    pub fn refusal_code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(r) => Some(r.code),
            Self::Lifecycle(_) | Self::Resource(_) => None,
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
            Self::Resource(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for FchemError {}

impl From<ResourceError> for FchemError {
    fn from(e: ResourceError) -> Self {
        Self::Resource(e)
    }
}

/// A typed refusal from the allocator, the envelope layers or the thread rule. §29.6 registers no SUB code for these
/// conditions (a runtime-layer envelope breach, an over-grant, an unset or over-grant `RAYON_NUM_THREADS`), so none
/// renders an `FCHEM-*` string; `FCHEM-GYM-EXCEEDS-MACHINE-LAW` is the gym area's (BD-030.01 [U] default).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceError {
    /// `RAYON_NUM_THREADS` is unset (§46.3 row 3).
    ThreadEnvUnset {
        /// The core grant it must not exceed.
        grant: u16,
    },
    /// `RAYON_NUM_THREADS` is not an integer in `1..=grant`.
    ThreadEnvOverGrant {
        /// The value found.
        value: String,
        /// The core grant.
        grant: u16,
    },
    /// The re-executed image still sees a bad `RAYON_NUM_THREADS`; a second exec is never attempted.
    ThreadEnvAfterExec {
        /// Execs already performed.
        execs: u32,
    },
    /// The in-place exec failed (the process was not replaced).
    ExecFailed(String),
    /// A request above its cap: the RULE 1.1 cap, the lineage's free share or the parent grant's free share.
    OverGrant {
        /// The currency.
        currency: crate::currency::Currency,
        /// Requested amount.
        requested: u64,
        /// What was available.
        available: u64,
    },
    /// An estimate, reservation or resume above the lineage's remaining envelope (§46.3 row 1, §46.7, §46.8).
    LineageExhausted {
        /// The currency.
        currency: crate::currency::Currency,
        /// Requested amount.
        requested: u64,
        /// What remained.
        remaining: u64,
    },
    /// Two fragments of one scientific job/root presented as independent jobs (§46.7 E17).
    FalseIndependence {
        /// The shared root, hex.
        root: String,
    },
    /// Host capacity withheld greater concurrency: missing authority, an unqualified or busy slot, or the
    /// aggregate grant exhausted (§46.7 E17).
    HostCapacityWithheld(String),
    /// The scheduler ledger refused the slot after the allocator accepted; neither ledger changed (§46.7 E17).
    SchedulerJoinFailed(String),
    /// A lineage, grant or attempt the allocator does not hold.
    Unknown(String),
    /// A campaign-budget event that spends nothing (§46.8: every attempt, checkpoint and resume spends it).
    FreeEvent,
    /// A `ResumableStudy` attempt before its restart-equivalence reference kind was declared (§46.8; beads D1).
    ReferenceUndeclared,
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ThreadEnvUnset { grant } => {
                write!(f, "RAYON_NUM_THREADS is unset (core grant {grant})")
            }
            Self::ThreadEnvOverGrant { value, grant } => write!(
                f,
                "RAYON_NUM_THREADS={value:?} is not an integer in 1..={grant}"
            ),
            Self::ThreadEnvAfterExec { execs } => write!(
                f,
                "RAYON_NUM_THREADS still out of grant after {execs} exec(s); no second exec"
            ),
            Self::ExecFailed(e) => write!(f, "in-place exec failed: {e}"),
            Self::OverGrant {
                currency,
                requested,
                available,
            } => write!(
                f,
                "{} request {requested} above the available {available}",
                currency.name()
            ),
            Self::LineageExhausted {
                currency,
                requested,
                remaining,
            } => write!(
                f,
                "{} request {requested} above the lineage's remaining {remaining}",
                currency.name()
            ),
            Self::FalseIndependence { root } => write!(
                f,
                "two fragments of one scientific root {root} presented as independent jobs"
            ),
            Self::HostCapacityWithheld(d) => write!(f, "host capacity withheld: {d}"),
            Self::SchedulerJoinFailed(d) => {
                write!(f, "scheduler join failed (both ledgers unchanged): {d}")
            }
            Self::Unknown(d) => write!(f, "unknown: {d}"),
            Self::FreeEvent => f.write_str("a campaign event that spends nothing"),
            Self::ReferenceUndeclared => f.write_str(
                "ResumableStudy attempt before its restart-equivalence reference kind was declared",
            ),
        }
    }
}

impl std::error::Error for ResourceError {}

//! The Cx-free `Checkpoint` that rung kernels and L1 crates take instead of a `Cx` (§42.2; B1 I-2; DR-X5-12).

use asupersync::Cx;
use asupersync::types::{CancelKind, Time};

/// Why a checkpoint refused to continue. Mirrors the asupersync cancel kinds a kernel can act on, without
/// naming any asupersync type in a kernel's signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CancelCause {
    /// An explicit user or caller request.
    User,
    /// The budget deadline passed (session lease, study deadline or lineage wall).
    Deadline,
    /// The poll quota ran out.
    PollQuota,
    /// The cost quota (declared work units) ran out.
    CostBudget,
    /// An ancestor region was cancelled.
    ParentCancelled,
    /// A sibling failed and the region cancels the rest (a poisoned run region, §42.3).
    FailFast,
    /// The runtime is shutting down.
    Shutdown,
    /// The kernel's arena refused an allocation past `KernelBudget.bytes` (BD-030.02; asupersync
    /// `CancelKind::ResourceUnavailable`).
    MemoryBudget,
    /// Any other asupersync cancel kind.
    Other,
}

impl CancelCause {
    pub(crate) fn from_kind(kind: CancelKind) -> Self {
        match kind {
            CancelKind::User => Self::User,
            CancelKind::Timeout | CancelKind::Deadline => Self::Deadline,
            CancelKind::PollQuota => Self::PollQuota,
            CancelKind::CostBudget => Self::CostBudget,
            CancelKind::ParentCancelled => Self::ParentCancelled,
            CancelKind::FailFast => Self::FailFast,
            CancelKind::Shutdown => Self::Shutdown,
            CancelKind::ResourceUnavailable => Self::MemoryBudget,
            _ => Self::Other,
        }
    }
}

/// A checkpoint refused: the kernel must stop at its next safe point and return.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cancelled {
    /// Why.
    pub cause: CancelCause,
}

/// The kernel-side cancellation point. A kernel calls it between work items; `Err` means stop.
pub trait Checkpoint {
    /// Returns `Err` once cancellation or budget exhaustion is observed; the refusal is sticky.
    ///
    /// # Errors
    /// [`Cancelled`] when the owning region was cancelled or the run's budget deadline passed.
    fn checkpoint(&mut self) -> Result<(), Cancelled>;

    /// The kernel's byte arena, bounded by `KernelBudget.bytes` (BD-030.02). `run_bounded`'s checkpoint returns
    /// one; a checkpoint without a budget returns `None`.
    fn arena(&self) -> Option<&crate::budget::kernel::KernelArena> {
        None
    }
}

/// Adapts `Cx::checkpoint()` and the run budget's deadline to [`Checkpoint`]. Only `run_bounded` builds one.
pub(crate) struct CxCheckpoint<'a> {
    cx: &'a Cx,
    deadline: Option<Time>,
    calls: u64,
    observed: Option<Cancelled>,
}

impl<'a> CxCheckpoint<'a> {
    pub(crate) fn new(cx: &'a Cx, deadline: Option<Time>) -> Self {
        Self {
            cx,
            deadline,
            calls: 0,
            observed: None,
        }
    }

    pub(crate) fn calls(&self) -> u64 {
        self.calls
    }

    pub(crate) fn observed(&self) -> Option<Cancelled> {
        self.observed
    }

    /// The cancel cause now visible on the context, if any (used before a kernel starts and after it returns).
    pub(crate) fn poll_cancel(&mut self) -> Option<Cancelled> {
        if self.observed.is_none() {
            self.observed = self.probe().err();
        }
        self.observed
    }

    fn probe(&self) -> Result<(), Cancelled> {
        if self.cx.checkpoint().is_err() {
            let cause = self
                .cx
                .cancel_reason()
                .map_or(CancelCause::Other, |reason| {
                    CancelCause::from_kind(reason.kind)
                });
            return Err(Cancelled { cause });
        }
        match self.deadline {
            Some(deadline) if self.cx.now() >= deadline => Err(Cancelled {
                cause: CancelCause::Deadline,
            }),
            _ => Ok(()),
        }
    }
}

impl Checkpoint for CxCheckpoint<'_> {
    fn checkpoint(&mut self) -> Result<(), Cancelled> {
        self.calls += 1;
        if let Some(seen) = self.observed {
            return Err(seen);
        }
        let result = self.probe();
        if let Err(seen) = result {
            self.observed = Some(seen);
        }
        result
    }
}

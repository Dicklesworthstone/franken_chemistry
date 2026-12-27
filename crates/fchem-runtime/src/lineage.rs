//! Admission against the lineage's remaining envelope (§46.3 row 1; BD-030.01) and charging every attempt, retry and
//! resume to its `LineageId` in BD-602's currencies (§46.2, §46.3 row 6, §46.7; BD-030.03).
//!
//! - [`admit`] compares a caller-supplied estimate with what the lineage has left (wall: cap − charged − open
//!   reservations; memory and cores: the caps). It catches plainly oversized studies, not underestimates;
//!   `study.estimate` is a gym verb (M1), so the estimate is the caller's at M0 (BD-030.01 [U] default). A refusal
//!   is the typed [`ResourceError::LineageExhausted`]: §29.6 has no SUB code for a runtime-layer envelope breach
//!   (`FCHEM-GYM-EXCEEDS-MACHINE-LAW` is the gym area's), so no `FCHEM-*` string is emitted.
//! - [`run_attempt`] reserves the attempt atomically before it starts ([`Allocator::begin_attempt`]), runs the
//!   kernel under `run_bounded` with the reservation as its envelope, and charges the attempt whatever its outcome
//!   ([`Allocator::finish_attempt`]). The record it returns is the §46.3 row 6 accounting written to the lineage:
//!   elapsed wall, CPU seconds, entitlement, charged memory, diagnostic RSS peak, process count and the enforcing
//!   mechanism (cooperative; a host boundary is BD-606's). Under OPEN-OWN-02's default (binding, no chains) a retry
//!   storm or resumed chain stops when the next reservation no longer fits, and everything run so far stays charged.
//! - [`run_judged`] is the same path for a caller that judges the value the kernel returned: a value it will retry is
//!   charged as `failed`, so no retry in the record follows a completed attempt (BD-075.07; the journey runner).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use asupersync::types::PanicPayload;
use asupersync::{Budget, Cx, Outcome};

use crate::checkpoint::Checkpoint;
use crate::currency::Currency;
use crate::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptRecord, AttemptReport, Share,
};
use crate::currency::measure::{self_cpu_ticks, self_rss_peak_bytes};
use crate::enter::{panic_message, run_bounded};
use crate::envelope::{KernelBudget, LineageId};
use crate::error::{FchemError, ResourceError};

/// A run's estimate, supplied by the caller (fixtures in tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunEstimate {
    /// Elapsed wall.
    pub wall: Duration,
    /// Charged memory.
    pub mem_bytes: u64,
    /// CPU entitlement.
    pub cores: u16,
}

/// Admits a run whose estimate fits the lineage's remaining envelope and returns the share to reserve for it.
///
/// # Errors
/// `LineageExhausted` (elapsed wall, charged memory or CPU entitlement) when the estimate does not fit; `Unknown`
/// for an unopened lineage.
pub fn admit(
    allocator: &Allocator,
    lineage: LineageId,
    estimate: &RunEstimate,
) -> Result<Share, ResourceError> {
    let contract = allocator.contract(lineage)?;
    let precision = contract.precision();
    let caps = contract.caps();
    let wall_ticks = precision.ticks_ceil(estimate.wall);
    let remaining = allocator.remaining_wall_ticks(lineage)?;
    if wall_ticks == 0 || wall_ticks > remaining {
        return Err(ResourceError::LineageExhausted {
            currency: Currency::ElapsedWall,
            requested: wall_ticks,
            remaining,
        });
    }
    if estimate.mem_bytes > caps.mem_bytes {
        return Err(ResourceError::LineageExhausted {
            currency: Currency::ChargedMemory,
            requested: estimate.mem_bytes,
            remaining: caps.mem_bytes,
        });
    }
    if estimate.cores == 0 || estimate.cores > caps.cores {
        return Err(ResourceError::LineageExhausted {
            currency: Currency::CpuEntitlement,
            requested: u64::from(estimate.cores),
            remaining: u64::from(caps.cores),
        });
    }
    Ok(Share {
        cores: estimate.cores,
        runnable_threads: estimate.cores,
        io_threads: 0,
        mem_bytes: estimate.mem_bytes,
        wall_ticks,
    })
}

/// The outcome class an attempt is charged under.
#[must_use]
pub fn outcome_class<T>(outcome: &Outcome<T, FchemError>) -> AttemptOutcome {
    match outcome {
        Outcome::Ok(_) => AttemptOutcome::Completed,
        Outcome::Err(FchemError::Refused(_)) => AttemptOutcome::Refused,
        Outcome::Err(_) | Outcome::Panicked(_) => AttemptOutcome::Failed,
        Outcome::Cancelled(_) => AttemptOutcome::Cancelled,
    }
}

/// Reserves, runs and charges one attempt of `lineage`. The reservation is the kernel's envelope (met with RULE
/// 1.1 and the context's budget by `run_bounded`); CPU is this process's `/proc/self/stat` delta where Linux
/// provides it (a diagnostic, [`crate::currency::Source::LinuxProcSelf`]) and the conservative cores × interval
/// estimate elsewhere; memory is charged as the reservation, tagged estimated, with the diagnostic RSS peak
/// recorded beside it.
///
/// # Errors
/// The allocator's reservation refusals (`LineageExhausted`, `OverGrant`, `Unknown`): nothing ran and nothing was
/// charged.
pub fn run_attempt<T>(
    cx: &Cx,
    allocator: &Allocator,
    lineage: LineageId,
    kind: AttemptKind,
    share: Share,
    budget: Budget,
    f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> T,
) -> Result<(Outcome<T, FchemError>, AttemptRecord), ResourceError> {
    charge(
        cx,
        allocator,
        lineage,
        (kind, share, budget),
        outcome_class,
        f,
    )
}

/// Runs and charges one attempt as [`run_attempt`] does, under the context's own budget, with `judge` naming the class
/// a returned value is charged under. A panic in the judge, like a kernel panic, returns
/// `Outcome::Panicked` and records a failed attempt. A refused reservation is
/// `Outcome::Err` with the allocator's error: nothing ran and nothing was charged.
pub fn run_judged<T>(
    cx: &Cx,
    allocator: &Allocator,
    lineage: LineageId,
    kind: AttemptKind,
    share: Share,
    judge: impl FnOnce(&T) -> AttemptOutcome,
    f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> T,
) -> Outcome<T, FchemError> {
    let class = |outcome: &Outcome<T, FchemError>| match outcome {
        Outcome::Ok(value) => judge(value),
        other => outcome_class(other),
    };
    match charge(cx, allocator, lineage, (kind, share, cx.budget()), class, f) {
        Ok((outcome, _)) => outcome,
        Err(refused) => Outcome::Err(refused.into()),
    }
}

fn charge<T>(
    cx: &Cx,
    allocator: &Allocator,
    lineage: LineageId,
    (kind, share, budget): (AttemptKind, Share, Budget),
    class: impl FnOnce(&Outcome<T, FchemError>) -> AttemptOutcome,
    f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> T,
) -> Result<(Outcome<T, FchemError>, AttemptRecord), ResourceError> {
    let precision = allocator.contract(lineage)?.precision();
    let lease = allocator.begin_attempt(lineage, kind, share)?;
    let cpu_before = self_cpu_ticks(precision);
    // The kernel boundary does not cover the caller's judge. Include it in
    // the accounting interval and settle the lease even if it unwinds.
    let run = catch_unwind(AssertUnwindSafe(|| {
        let outcome = run_bounded(cx, &lineage, lease.reserved.envelope(precision), budget, f);
        let charged_as = class(&outcome);
        (outcome, charged_as)
    }));
    let (outcome, charged_as) = match run {
        Ok(pair) => pair,
        Err(payload) => (
            Outcome::Panicked(PanicPayload::new(panic_message(payload.as_ref()))),
            AttemptOutcome::Failed,
        ),
    };
    let cpu = match (cpu_before, self_cpu_ticks(precision)) {
        (Some((u0, s0, _)), Some((u1, s1, source))) => {
            Some((u1.saturating_sub(u0), s1.saturating_sub(s0), source))
        }
        _ => None,
    };
    let report = AttemptReport {
        outcome: charged_as,
        ended: true,
        cpu,
        group_memory: None,
        rss_peak_diag: self_rss_peak_bytes(),
        processes: 1,
    };
    let record = allocator.finish_attempt(lease, report)?;
    Ok((outcome, record))
}

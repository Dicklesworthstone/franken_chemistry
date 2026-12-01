//! The §42.3 region tree for the nodes M0 has owners for: session `[Lease]` → study `StudyId` → run
//! `RunId, LineageId` → kernel tasks behind `run_bounded`.
//!
//! Each node is a real asupersync child region (`Cx::open_child_region`), so cancellation propagates down the
//! tree and `close` waits for quiescence. The `fchemd` root and its ledger-writer task (BD-109, BD-084) and the
//! worker-call region (`fchem-fsim-client`, M1) arrive later; at M0 the caller's entry region is the root.
//!
//! Rules implemented here:
//! - a study's budget is `meet(session, study)` and a run's is `meet(study, run)`; envelopes meet the same way;
//! - session lease expiry fences the session and cancels its subtree (observed at [`SessionRegion::check_lease`]
//!   and, through the session budget's deadline, at every kernel checkpoint);
//! - a panicking kernel poisons its run region and cancels its siblings; the study then continues or halts by
//!   its [`StudyPolicy`];
//! - a run reports terminal closure only after its kernels finish, the region closes to quiescence, its batch
//!   lease resolves (none exists at M0) and its receipt commits (a caller hook until the ledger, BD-084).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use asupersync::cx::{ChildRegion, ChildRegionSpec};
use asupersync::runtime::{JoinError, TaskHandle};
use asupersync::{Budget, CancelKind, CancelReason, Cx, Outcome, Time};

use crate::checkpoint::{CancelCause, Checkpoint};
use crate::enter::run_bounded;
use crate::envelope::{Envelope, KernelBudget, LineageId, RULE_1_1, RunId, SessionId, StudyId};
use crate::error::{FchemError, Lifecycle};

/// A session lease: its expiry fences the session and cancels the subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lease {
    /// Expiry on the runtime's clock.
    pub expires_at: Time,
}

async fn open_child(parent: &Cx, budget: Budget, what: &str) -> Result<ChildRegion, FchemError> {
    parent
        .open_child_region(ChildRegionSpec::inherit().with_budget(budget))
        .await
        .map_err(|e| FchemError::runtime(format_args!("{what} region: {e}")))
}

async fn close_region(region: ChildRegion, what: &str) -> Result<(), FchemError> {
    region
        .close()
        .await
        .map_err(|e| FchemError::runtime(format_args!("{what} region close: {e}")))
}

/// A session region.
#[derive(Debug)]
pub struct SessionRegion {
    id: SessionId,
    lease: Lease,
    envelope: Envelope,
    budget: Budget,
    fenced: AtomicBool,
    region: ChildRegion,
}

impl SessionRegion {
    /// Opens a session under `parent`. Its budget is `parent ∧ requested ∧ deadline(lease)`; its envelope is
    /// `envelope ∧ RULE_1_1`.
    ///
    /// # Errors
    /// A lifecycle error when asupersync cannot mint the region.
    pub async fn open(
        parent: &Cx,
        id: SessionId,
        lease: Lease,
        envelope: Envelope,
        requested: Budget,
    ) -> Result<Self, FchemError> {
        let budget = parent
            .budget()
            .meet(requested)
            .meet(Budget::new().with_deadline(lease.expires_at));
        let region = open_child(parent, budget, "session").await?;
        Ok(Self {
            id,
            lease,
            envelope: envelope.meet(RULE_1_1),
            budget,
            fenced: AtomicBool::new(false),
            region,
        })
    }

    /// Session id.
    #[must_use]
    pub fn id(&self) -> SessionId {
        self.id
    }

    /// The session's `Cx`, for orchestration tasks owned by the session.
    ///
    /// A spawning capability: tasks spawned through it belong to this region and observe its cancellation;
    /// the handle's own `Cx` does not (asupersync `ChildRegion::cancel` reaches task records only).
    #[must_use]
    pub fn cx(&self) -> &Cx {
        self.region.cx()
    }

    /// The met budget.
    #[must_use]
    pub fn budget(&self) -> Budget {
        self.budget
    }

    /// The met envelope.
    #[must_use]
    pub fn envelope(&self) -> Envelope {
        self.envelope
    }

    /// The lease.
    #[must_use]
    pub fn lease(&self) -> Lease {
        self.lease
    }

    /// Whether the lease has expired and the session is fenced.
    #[must_use]
    pub fn is_fenced(&self) -> bool {
        self.fenced.load(Ordering::Acquire)
    }

    /// Checks the lease against the session's clock. On expiry it fences the session (no new study) and cancels
    /// the whole subtree once. Returns whether the session is fenced.
    pub fn check_lease(&self) -> bool {
        if self.region.cx().now() >= self.lease.expires_at
            && !self.fenced.swap(true, Ordering::AcqRel)
        {
            let _ = self.region.cancel(
                CancelReason::new(CancelKind::Deadline).with_message("session lease expired"),
            );
        }
        self.is_fenced()
    }

    /// Opens a study under this session: budget `session ∧ study`, envelope `session ∧ study`.
    ///
    /// # Errors
    /// `Lifecycle::LeaseExpired` once the lease has expired; a lifecycle error when the region cannot be minted.
    pub async fn open_study(
        &self,
        id: StudyId,
        requested: Budget,
        envelope: Envelope,
        policy: StudyPolicy,
    ) -> Result<StudyRegion, FchemError> {
        if self.check_lease() {
            return Err(FchemError::Lifecycle(Lifecycle::LeaseExpired));
        }
        let budget = self.budget.meet(requested);
        let region = open_child(self.region.cx(), budget, "study").await?;
        Ok(StudyRegion {
            id,
            policy,
            envelope: self.envelope.meet(envelope),
            budget,
            halted: AtomicBool::new(false),
            region,
        })
    }

    /// Closes the session to quiescence.
    ///
    /// # Errors
    /// A lifecycle error when the runtime is gone.
    pub async fn close(self) -> Result<(), FchemError> {
        close_region(self.region, "session").await
    }
}

/// What a study does when one of its runs is poisoned by a kernel panic (§42.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyPolicy {
    /// Record the poisoned run and keep admitting runs.
    Continue,
    /// Cancel the study's remaining work and refuse new runs.
    Halt,
}

/// The study's state after recording a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyState {
    /// Admitting runs.
    Running,
    /// Halted by policy.
    Halted,
}

/// A study region.
#[derive(Debug)]
pub struct StudyRegion {
    id: StudyId,
    policy: StudyPolicy,
    envelope: Envelope,
    budget: Budget,
    halted: AtomicBool,
    region: ChildRegion,
}

impl StudyRegion {
    /// Study id.
    #[must_use]
    pub fn id(&self) -> StudyId {
        self.id
    }

    /// The study's `Cx`.
    ///
    /// A spawning capability: tasks spawned through it belong to this region and observe its cancellation;
    /// the handle's own `Cx` does not (asupersync `ChildRegion::cancel` reaches task records only).
    #[must_use]
    pub fn cx(&self) -> &Cx {
        self.region.cx()
    }

    /// The met budget, `session ∧ study`.
    #[must_use]
    pub fn budget(&self) -> Budget {
        self.budget
    }

    /// The met envelope.
    #[must_use]
    pub fn envelope(&self) -> Envelope {
        self.envelope
    }

    /// Opens a run: budget `study ∧ run`, envelope `study ∧ run` (so the meet of every parent).
    ///
    /// # Errors
    /// `Lifecycle::StudyHalted` after a halt; a lifecycle error when the region cannot be minted.
    pub async fn open_run<T: Send + 'static>(
        &self,
        id: RunId,
        lineage: LineageId,
        envelope: Envelope,
        requested: Budget,
    ) -> Result<RunRegion<T>, FchemError> {
        if self.halted.load(Ordering::Acquire) {
            return Err(FchemError::Lifecycle(Lifecycle::StudyHalted));
        }
        let budget = self.budget.meet(requested);
        let region = open_child(self.region.cx(), budget, "run").await?;
        Ok(RunRegion {
            id,
            lineage,
            envelope: self.envelope.meet(envelope),
            budget,
            region: Arc::new(region),
            poisoned: Arc::new(AtomicBool::new(false)),
            kernels: Vec::new(),
        })
    }

    /// Applies the study policy to a finished run.
    pub fn record<T>(&self, closure: &RunClosure<T>) -> StudyState {
        if closure.poisoned
            && self.policy == StudyPolicy::Halt
            && !self.halted.swap(true, Ordering::AcqRel)
        {
            let _ = self.region.cancel(
                CancelReason::new(CancelKind::FailFast).with_message("study halted: poisoned run"),
            );
        }
        if self.halted.load(Ordering::Acquire) {
            StudyState::Halted
        } else {
            StudyState::Running
        }
    }

    /// Closes the study to quiescence.
    ///
    /// # Errors
    /// A lifecycle error when the runtime is gone.
    pub async fn close(self) -> Result<(), FchemError> {
        close_region(self.region, "study").await
    }
}

/// How one kernel ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelEnd<T> {
    /// It returned without observing cancellation.
    Completed(T),
    /// It observed cancellation, or was cancelled before it started.
    Cancelled(CancelCause),
    /// It panicked (the message); the run is poisoned.
    Panicked(String),
    /// `run_bounded` refused it.
    Refused(FchemError),
}

/// The batch lease a run waits on before closing. Worker batches (M1) carry one; M0 runs have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchLease {
    /// No worker batch: trivially resolved.
    NoneAtM0,
}

/// What a closing run hands its receipt hook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSummary<T> {
    /// Run id.
    pub run: RunId,
    /// Lineage.
    pub lineage: LineageId,
    /// The met envelope.
    pub envelope: Envelope,
    /// The met budget.
    pub budget: Budget,
    /// Kernel ends in spawn order; every kernel has ended when the summary exists.
    pub kernels: Vec<KernelEnd<T>>,
    /// A kernel panicked.
    pub poisoned: bool,
    /// The run region closed to quiescence.
    pub region_closed: bool,
    /// The batch lease.
    pub batch_lease: BatchLease,
}

/// A finished run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunClosure<T> {
    /// The summary the receipt hook saw.
    pub summary: RunSummary<T>,
    /// A kernel panicked.
    pub poisoned: bool,
    /// The receipt hook reported a commit.
    pub receipt_committed: bool,
}

impl<T> RunClosure<T> {
    /// Terminal closure: region closed, batch lease resolved and receipt committed (kernels have all ended by
    /// construction).
    #[must_use]
    pub fn terminal(&self) -> bool {
        self.summary.region_closed && self.receipt_committed
    }
}

/// A run region; its kernels run behind `run_bounded`.
#[derive(Debug)]
pub struct RunRegion<T> {
    id: RunId,
    lineage: LineageId,
    envelope: Envelope,
    budget: Budget,
    region: Arc<ChildRegion>,
    poisoned: Arc<AtomicBool>,
    kernels: Vec<TaskHandle<Outcome<T, FchemError>>>,
}

fn poison(flag: &AtomicBool, region: &Weak<ChildRegion>) {
    if !flag.swap(true, Ordering::AcqRel)
        && let Some(region) = region.upgrade()
    {
        let _ = region.cancel(
            CancelReason::new(CancelKind::FailFast)
                .with_message("kernel panicked: run region poisoned"),
        );
    }
}

impl<T: Send + 'static> RunRegion<T> {
    /// Run id.
    #[must_use]
    pub fn id(&self) -> RunId {
        self.id
    }

    /// The run's `Cx`.
    ///
    /// A spawning capability: tasks spawned through it belong to this region and observe its cancellation;
    /// the handle's own `Cx` does not (asupersync `ChildRegion::cancel` reaches task records only).
    #[must_use]
    pub fn cx(&self) -> &Cx {
        self.region.cx()
    }

    /// The met envelope (every parent's ∧ this run's).
    #[must_use]
    pub fn envelope(&self) -> Envelope {
        self.envelope
    }

    /// The met budget.
    #[must_use]
    pub fn budget(&self) -> Budget {
        self.budget
    }

    /// Spawns a Cx-free kernel as a task of this run region; a panic poisons the region and cancels siblings.
    /// Returns the kernel's index.
    ///
    /// # Errors
    /// A lifecycle error when asupersync refuses the spawn.
    pub fn spawn_kernel<F>(&mut self, f: F) -> Result<usize, FchemError>
    where
        F: FnOnce(&mut dyn Checkpoint, KernelBudget) -> T + Send + 'static,
    {
        let (lineage, envelope, budget) = (self.lineage, self.envelope, self.budget);
        let region = Arc::downgrade(&self.region);
        let poisoned = Arc::clone(&self.poisoned);
        let handle = self
            .region
            .cx()
            .spawn(move |cx| async move {
                let outcome = run_bounded(&cx, &lineage, envelope, budget, f);
                if matches!(outcome, Outcome::Panicked(_)) {
                    poison(&poisoned, &region);
                }
                outcome
            })
            .map_err(|e| FchemError::runtime(format_args!("kernel spawn: {e:?}")))?;
        self.kernels.push(handle);
        Ok(self.kernels.len() - 1)
    }

    /// Waits for every kernel, closes the region to quiescence, then hands the summary to `commit` (the receipt
    /// hook; it returns whether the receipt committed). `cx` is the caller's context, used to join.
    pub async fn finish(
        self,
        cx: &Cx,
        commit: impl FnOnce(&RunSummary<T>) -> bool,
    ) -> RunClosure<T> {
        let Self {
            id,
            lineage,
            envelope,
            budget,
            region,
            poisoned,
            kernels,
        } = self;
        let weak = Arc::downgrade(&region);
        let mut ends = Vec::with_capacity(kernels.len());
        for mut handle in kernels {
            let end = match handle.join(cx).await {
                Ok(Outcome::Ok(value)) => KernelEnd::Completed(value),
                Ok(Outcome::Err(e)) => KernelEnd::Refused(e),
                Ok(Outcome::Cancelled(reason)) => {
                    KernelEnd::Cancelled(CancelCause::from_kind(reason.kind))
                }
                Ok(Outcome::Panicked(p)) => KernelEnd::Panicked(format!("{p}")),
                Err(JoinError::Cancelled(reason)) => {
                    KernelEnd::Cancelled(CancelCause::from_kind(reason.kind))
                }
                Err(JoinError::Panicked(p)) => {
                    poison(&poisoned, &weak);
                    KernelEnd::Panicked(format!("{p}"))
                }
                Err(JoinError::PolledAfterCompletion) => KernelEnd::Cancelled(CancelCause::Other),
            };
            ends.push(end);
        }
        let region_closed = match Arc::try_unwrap(region) {
            Ok(region) => region.close().await.is_ok(),
            Err(shared) => {
                let _ = shared.cancel(
                    CancelReason::new(CancelKind::Shutdown)
                        .with_message("run region still shared at close"),
                );
                false
            }
        };
        let poisoned = poisoned.load(Ordering::Acquire);
        let summary = RunSummary {
            run: id,
            lineage,
            envelope,
            budget,
            kernels: ends,
            poisoned,
            region_closed,
            batch_lease: BatchLease::NoneAtM0,
        };
        let receipt_committed = region_closed && commit(&summary);
        RunClosure {
            summary,
            poisoned,
            receipt_committed,
        }
    }
}

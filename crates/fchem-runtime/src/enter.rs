//! `enter` and `run_bounded`: the sole `Cx` constructor and the Cx-free kernel boundary (§42.2; INV-SUB-04).
//!
//! `enter` is the only place in the main workspace that builds an asupersync runtime and calls `block_on`.
//! The `fchem` and `fchemd` mains call it; nothing else mints a `Cx` (the lab entry in [`crate::lab`] is the
//! test-side twin). Rung kernels and L1 crates never see a `Cx`: `run_bounded` hands them a
//! `&mut dyn Checkpoint` and a [`KernelBudget`].

use std::panic::{AssertUnwindSafe, catch_unwind};

use asupersync::cx::ChildRegionSpec;
use asupersync::types::{CancelKind, CancelReason, PanicPayload};
use asupersync::{Budget, Cx, Outcome};

use crate::budget::duration_nanos;
use crate::budget::kernel::BudgetedCheckpoint;
use crate::checkpoint::{CancelCause, Checkpoint, CxCheckpoint};
use crate::envelope::threads::{RAYON_NUM_THREADS, verify_thread_env};
use crate::envelope::{Envelope, KernelBudget, LineageId, RULE_1_1};
use crate::error::{FchemError, Refusal, RefusalCode};
use crate::profile::{ProfileAttestation, RuntimeProfile};

/// What `enter` needs. `profile: None` is an ambient default and is refused.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuntimeConfig {
    /// The explicit, versioned runtime profile.
    pub profile: Option<RuntimeProfile>,
}

impl RuntimeConfig {
    /// A configuration with this profile.
    #[must_use]
    pub fn with_profile(profile: RuntimeProfile) -> Self {
        Self {
            profile: Some(profile),
        }
    }
}

/// A value together with the attestation of the profile it ran under (`None` when entry was refused).
#[derive(Debug)]
pub struct Attested<T> {
    /// The outcome.
    pub value: T,
    /// The admitted profile bound to its effective settings.
    pub attestation: Option<ProfileAttestation>,
}

/// The sole entry: validates the profile, builds the runtime, opens one entry region bounded by the profile's
/// envelope (met with RULE 1.1), runs `f` with that region's `Cx`, and closes the region to quiescence before
/// returning, so no task spawned under `f` outlives `enter`.
pub fn enter<T>(
    cfg: RuntimeConfig,
    f: impl AsyncFnOnce(&Cx) -> Outcome<T, FchemError>,
) -> Outcome<T, FchemError> {
    enter_attested(cfg, f).value
}

/// [`enter`], also returning the profile attestation.
pub fn enter_attested<T>(
    cfg: RuntimeConfig,
    f: impl AsyncFnOnce(&Cx) -> Outcome<T, FchemError>,
) -> Attested<Outcome<T, FchemError>> {
    let Some(profile) = cfg.profile else {
        let refusal = Refusal::new(
            RefusalCode::RuntimeProfile,
            "ambient-default runtime: no RuntimeProfile was declared at application entry",
            "declare a named, versioned RuntimeProfile and pass it in RuntimeConfig",
        );
        return Attested {
            value: Outcome::Err(refusal.into()),
            attestation: None,
        };
    };
    // §46.3 row 3 (BD-030.04): entry only verifies the thread bound, before the runtime starts any thread, and
    // refuses an unset or over-grant value; it never re-executes, so a `cargo test` harness never replaces itself
    // (`ensure_thread_env` is the standalone binaries' path).
    if let Err(e) = verify_thread_env(
        std::env::var_os(RAYON_NUM_THREADS).as_deref(),
        profile.envelope.meet(RULE_1_1).cores,
    ) {
        return Attested {
            value: Outcome::Err(e.into()),
            attestation: None,
        };
    }
    let (runtime, attestation) = match profile.build() {
        Ok(built) => built,
        Err(refusal) => {
            return Attested {
                value: Outcome::Err(refusal.into()),
                attestation: None,
            };
        }
    };
    let envelope = profile.envelope.meet(RULE_1_1);
    let value = runtime.block_on(async move {
        let Some(root) = Cx::current() else {
            return Outcome::Err(FchemError::runtime("block_on installed no ambient Cx"));
        };
        // `INFINITE` (priority 0) is the meet identity; `Budget::new()` (priority 128) would lift every
        // background budget under the entry region to 128, since meet takes the higher priority.
        let entry_budget = Budget::INFINITE.with_deadline(
            root.now()
                .saturating_add_nanos(duration_nanos(envelope.wall)),
        );
        let region = match root
            .open_child_region(ChildRegionSpec::inherit().with_budget(entry_budget))
            .await
        {
            Ok(region) => region,
            Err(e) => return Outcome::Err(FchemError::runtime(format_args!("entry region: {e}"))),
        };
        let outcome = f(region.cx()).await;
        match region.close().await {
            Ok(()) => outcome,
            Err(e) => Outcome::Err(FchemError::runtime(format_args!("entry region close: {e}"))),
        }
    });
    let _ = runtime.shutdown_timeout(profile.shutdown_drain);
    Attested {
        value,
        attestation: Some(attestation),
    }
}

/// The kernel budget for a run: the envelope's wall capped by the budget deadline, the declared work units, and
/// the envelope's bytes.
#[must_use]
pub fn kernel_budget(cx: &Cx, env: &Envelope, budget: &Budget) -> KernelBudget {
    let mut wall = env.wall;
    if let Some(deadline) = budget.deadline {
        let left = deadline.as_nanos().saturating_sub(cx.now().as_nanos());
        wall = wall.min(std::time::Duration::from_nanos(left));
    }
    KernelBudget {
        wall,
        steps: budget.cost_quota.unwrap_or(u64::MAX),
        bytes: env.mem_bytes,
    }
}

/// Runs a Cx-free kernel under `cx`'s region. The envelope is met with RULE 1.1, and the budget is met with the
/// context's own (`outer.meet(inner)`) and with the run-start deadline `now + env.wall` (§42.4: run start plus
/// the remaining wall; the lineage charge that reduces it is BD-030's). The kernel gets a `Checkpoint` that
/// refuses once the region is cancelled or the met deadline passes. A kernel panic is caught and returned as `Outcome::Panicked`; a kernel that
/// observed cancellation returns `Outcome::Cancelled` and its partial value is discarded (no claim from
/// unfinished work). Charging the lineage and enforcing memory and cores are BD-030's; `lineage` is carried
/// for that and for attribution only. Region cancellation is observed only when `cx` is the calling task's own
/// context (as in `RunRegion::spawn_kernel`); a region handle's `cx()` carries the budget deadline but not the
/// region's cancel.
pub fn run_bounded<T>(
    cx: &Cx,
    lineage: &LineageId,
    env: Envelope,
    budget: Budget,
    f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> T,
) -> Outcome<T, FchemError> {
    let _ = lineage;
    let env = env.meet(RULE_1_1);
    let run_wall =
        Budget::INFINITE.with_deadline(cx.now().saturating_add_nanos(duration_nanos(env.wall)));
    let met = cx.budget().meet(budget).meet(run_wall);
    let kb = kernel_budget(cx, &env, &met);
    let mut cp = CxCheckpoint::new(cx, met.deadline);
    if let Some(cancelled) = cp.poll_cancel() {
        return Outcome::Cancelled(cancel_reason(cx, cancelled.cause));
    }
    // BD-030.02: the kernel sees a checkpoint that enforces `KernelBudget { wall, steps, bytes }` at every call, on
    // the runtime's clock (virtual under the lab), around the region-cancel and deadline checkpoint.
    let start = cx.now();
    let elapsed = move || {
        std::time::Duration::from_nanos(cx.now().as_nanos().saturating_sub(start.as_nanos()))
    };
    let mut budgeted = BudgetedCheckpoint::new(&mut cp, kb, Box::new(elapsed));
    let result = catch_unwind(AssertUnwindSafe(|| f(&mut budgeted, kb)));
    let budget_stop = budgeted.observed();
    drop(budgeted);
    match result {
        Err(payload) => Outcome::Panicked(PanicPayload::new(panic_message(payload.as_ref()))),
        Ok(value) => match budget_stop.or_else(|| cp.observed()) {
            Some(cancelled) => Outcome::Cancelled(cancel_reason(cx, cancelled.cause)),
            None => {
                let _ = cp.calls();
                Outcome::Ok(value)
            }
        },
    }
}

fn cancel_reason(cx: &Cx, cause: CancelCause) -> CancelReason {
    cx.cancel_reason().unwrap_or_else(|| {
        let kind = match cause {
            CancelCause::Deadline => CancelKind::Deadline,
            CancelCause::PollQuota => CancelKind::PollQuota,
            CancelCause::CostBudget => CancelKind::CostBudget,
            CancelCause::ParentCancelled => CancelKind::ParentCancelled,
            CancelCause::FailFast => CancelKind::FailFast,
            CancelCause::Shutdown => CancelKind::Shutdown,
            CancelCause::MemoryBudget => CancelKind::ResourceUnavailable,
            CancelCause::User | CancelCause::Other => CancelKind::User,
        };
        CancelReason::new(kind)
    })
}

pub(crate) fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "kernel panicked with a non-string payload".to_string()
    }
}

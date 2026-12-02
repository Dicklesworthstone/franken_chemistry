//! BD-030.02: `KernelBudget { wall, steps, bytes }` at every `Checkpoint`, and the arena past `bytes`.
//!
//! Green proves that a kernel past its steps, its bytes or its wall stops at its next checkpoint with a typed cause
//! (`CostBudget`, `MemoryBudget`, `Deadline`) and that `run_bounded` returns `Outcome::Cancelled` for it, and that an
//! arena allocation past `bytes` is refused without taking anything. It does not prove a kernel that never
//! checkpoints is stopped (that is the M1 watchdog, BD-183), nor that resident memory is bounded: the arena counts
//! what the kernel asks it for, not what the process maps.

mod common;

use std::cell::Cell;
use std::time::Duration;

use asupersync::types::CancelKind;
use asupersync::{Budget, Cx, Outcome};
use common::Case;
use fchem_runtime::budget::kernel::{BudgetedCheckpoint, KernelArena};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{
    CancelCause, Cancelled, Checkpoint, Envelope, KernelBudget, LineageId, RULE_1_1, RuntimeConfig,
    enter, run_bounded,
};

/// A checkpoint that always passes: the budget layer alone decides.
struct Open;

impl Checkpoint for Open {
    fn checkpoint(&mut self) -> Result<(), Cancelled> {
        Ok(())
    }
}

fn lineage() -> LineageId {
    LineageId(fs_blake3::hash_bytes(b"kernel-budget"))
}

fn budget(wall_ms: u64, steps: u64, bytes: u64) -> KernelBudget {
    KernelBudget {
        wall: Duration::from_millis(wall_ms),
        steps,
        bytes,
    }
}

#[test]
fn a_kernel_past_its_steps_stops_at_the_next_checkpoint() {
    let case = Case::new("BD-030.02", "envelope/kernel_budget/steps");
    let mut open = Open;
    let mut cp = BudgetedCheckpoint::new(
        &mut open,
        budget(60_000, 3, 1 << 20),
        Box::new(|| Duration::ZERO),
    );
    let results: Vec<_> = (0..5).map(|_| cp.checkpoint()).collect();
    let cost = Err(Cancelled {
        cause: CancelCause::CostBudget,
    });
    case.check(
        results[..3].iter().all(Result::is_ok) && results[3] == cost && results[4] == cost,
        "3 pass, then CostBudget, sticky",
        format!("{results:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_kernel_past_its_wall_stops_at_the_next_checkpoint() {
    let case = Case::new("BD-030.02", "envelope/kernel_budget/wall");
    let now = Cell::new(Duration::ZERO);
    let mut open = Open;
    let mut cp = BudgetedCheckpoint::new(
        &mut open,
        budget(100, u64::MAX, 1 << 20),
        Box::new(|| now.get()),
    );
    let first = cp.checkpoint();
    now.set(Duration::from_millis(99));
    let second = cp.checkpoint();
    now.set(Duration::from_millis(100));
    let third = cp.checkpoint();
    now.set(Duration::ZERO);
    let fourth = cp.checkpoint();
    let deadline = Err(Cancelled {
        cause: CancelCause::Deadline,
    });
    case.check(
        first.is_ok() && second.is_ok() && third == deadline && fourth == deadline,
        "passes below 100 ms, Deadline at 100 ms, sticky",
        format!("{first:?} {second:?} {third:?} {fourth:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn an_arena_allocation_past_bytes_is_refused_and_the_kernel_stops() {
    let case = Case::new("BD-030.02", "envelope/kernel_budget/bytes");
    let arena = KernelArena::new(1_000);
    let a = arena.try_alloc(600);
    let b = arena.try_alloc(500);
    case.check(
        a.is_ok() && b.is_err() && arena.held() == 600 && arena.refused(),
        "600 taken, 500 more refused, nothing taken by the refusal",
        format!("{a:?} {b:?} held {}", arena.held()),
        None,
    );
    drop(a);
    case.check(
        arena.held() == 0,
        "a dropped lease returns its bytes",
        arena.held(),
        None,
    );
    let mut open = Open;
    let mut cp = BudgetedCheckpoint::new(
        &mut open,
        budget(60_000, u64::MAX, 1_000),
        Box::new(|| Duration::ZERO),
    );
    let before = cp.checkpoint();
    let refused = cp.arena().map(|a| a.try_alloc(2_000).is_err());
    let after = cp.checkpoint();
    case.check(
        before.is_ok()
            && refused == Some(true)
            && after
                == Err(Cancelled {
                    cause: CancelCause::MemoryBudget,
                }),
        "the next checkpoint after a refused allocation stops with MemoryBudget",
        format!("{before:?} {refused:?} {after:?}"),
        None,
    );
    case.pass(None);
}

fn run(
    env: Envelope,
    b: Budget,
    f: impl FnOnce(&mut dyn Checkpoint, KernelBudget) -> u64 + Send + 'static,
) -> Outcome<u64, fchem_runtime::FchemError> {
    enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("kernel-budget-test", 1)),
        async move |cx: &Cx| run_bounded(cx, &lineage(), env, b, f),
    )
}

#[test]
fn run_bounded_stops_a_kernel_past_its_steps_or_bytes() {
    common::bounded(
        "run_bounded_stops_a_kernel_past_its_steps_or_bytes",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-030.02", "envelope/kernel_budget/run_bounded");
            let env = Envelope {
                mem_bytes: 1 << 20,
                cores: 1,
                wall: Duration::from_secs(60),
            };
            let steps = run(env, Budget::INFINITE.with_cost_quota(10), |cp, _| {
                let mut passed = 0;
                while cp.checkpoint().is_ok() {
                    passed += 1;
                    if passed > 1_000 {
                        break;
                    }
                }
                passed
            });
            case.check(
                matches!(&steps, Outcome::Cancelled(r) if r.kind == CancelKind::CostBudget),
                "Cancelled(CostBudget) after 10 steps",
                format!("{steps:?}"),
                None,
            );
            let bytes = run(env, Budget::INFINITE, |cp, kb| {
                let held = cp.arena().and_then(|a| a.try_alloc(kb.bytes / 2).ok());
                let refused = cp.arena().is_some_and(|a| a.try_alloc(kb.bytes).is_err());
                let stopped = cp.checkpoint().is_err();
                drop(held);
                u64::from(refused && stopped)
            });
            case.check(
                matches!(&bytes, Outcome::Cancelled(r) if r.kind == CancelKind::ResourceUnavailable),
                "Cancelled(ResourceUnavailable) after the arena refused",
                format!("{bytes:?}"),
                None,
            );
            let within = run(env, Budget::INFINITE.with_cost_quota(10), |cp, kb| {
                let lease = cp.arena().and_then(|a| a.try_alloc(kb.bytes).ok());
                let ok = (0..10).all(|_| cp.checkpoint().is_ok());
                u64::from(ok && lease.is_some())
            });
            case.check(
                matches!(within, Outcome::Ok(1)),
                "a kernel within steps and bytes completes",
                format!("{within:?}"),
                None,
            );
            case.check(
                RULE_1_1.mem_bytes >= env.mem_bytes,
                "fixture far below RULE 1.1",
                env.mem_bytes,
                None,
            );
            case.pass(None);
        },
    );
}

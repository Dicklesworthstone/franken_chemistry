//! BD-602.02: the one allocator.
//!
//! Green proves that nested reservations compose by `meet` and draw from their parent, that an attempt's wall is
//! reserved atomically before it starts (eight racing threads get exactly as many reservations as fit), that failed
//! attempts stay charged, that 32 logical partitions run on ≤ 8 execution threads while 9 runnable threads on an
//! 8-core grant are refused with a typed error carrying no `FCHEM-*` string, and that a pool larger than its grant
//! never starts. It does not prove the OS holds a process to its grant: the allocator is in-process and
//! cooperative (G-SUB-08's process half is BD-183/BD-606), and `fchemd` does not serve it yet (BD-109).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use common::Case;
use fchem_runtime::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptReport, Share,
};
use fchem_runtime::currency::measure::ManualClock;
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::{Envelope, LineageId, RULE_1_1, ResourceError};

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn share(cores: u16, wall_ticks: u64) -> Share {
    Share {
        cores,
        runnable_threads: cores,
        io_threads: 0,
        mem_bytes: 1 << 30,
        wall_ticks,
    }
}

fn manual(tag: &str, wall_s: u64) -> (Allocator, ManualClock, LineageId) {
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = lineage(tag);
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(wall_s),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    (alloc, clock, l)
}

fn finish(mut case: Case, alloc: &Allocator, l: LineageId) {
    if let Ok(c) = alloc.contract(l) {
        case.field("contract", c.to_json());
        case.field("charges", c.charges().to_json());
    }
    case.pass(None);
}

#[test]
fn nested_reservations_compose_by_meet_and_draw_from_their_parent() {
    let case = Case::new("BD-602.02", "allocator/meet");
    let (alloc, _clock, l) = manual("meet", 3600);
    let parent = alloc.request(
        l,
        None,
        Share {
            cores: 6,
            runnable_threads: 6,
            io_threads: 2,
            mem_bytes: 8 << 30,
            wall_ticks: 600,
        },
    );
    let Ok(parent) = parent else {
        case.check(false, "a parent grant", format!("{parent:?}"), None);
        unreachable!()
    };
    let child = alloc.request(
        l,
        Some(parent.id),
        Share {
            cores: 4,
            runnable_threads: 4,
            io_threads: 8,
            mem_bytes: 16 << 30,
            wall_ticks: 3600,
        },
    );
    let Ok(child) = child else {
        case.check(false, "a child grant", format!("{child:?}"), None);
        unreachable!()
    };
    let want = Share {
        cores: 4,
        runnable_threads: 4,
        io_threads: 2,
        mem_bytes: 8 << 30,
        wall_ticks: 600,
    };
    case.check(
        child.share == want,
        format!("{want:?}"),
        format!("{:?}", child.share),
        None,
    );
    let second = alloc.request(l, Some(parent.id), share(2, 10));
    case.check(
        second.is_ok(),
        "2 more of the parent's 6 cores",
        format!("{second:?}"),
        None,
    );
    let third = alloc.request(l, Some(parent.id), share(1, 10));
    case.check(
        matches!(
            third,
            Err(ResourceError::OverGrant {
                currency: Currency::CpuEntitlement,
                ..
            })
        ),
        "the parent's cores exhausted",
        format!("{third:?}"),
        None,
    );
    let top = alloc.request(l, None, share(2, 10));
    case.check(
        top.is_ok(),
        "nested grants draw from the parent, not the lineage (6 + 2 = 8)",
        format!("{top:?}"),
        None,
    );
    alloc.release(&parent);
    let left = alloc.grants(l).map(|g| g.len());
    case.check(
        left == Ok(1),
        "releasing the parent releases its children",
        format!("{left:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn an_attempt_is_reserved_atomically_before_it_starts() {
    let case = Case::new("BD-602.02", "allocator/atomic_retry");
    let (alloc, clock, l) = manual("atomic", 100);
    let first = alloc.begin_attempt(l, AttemptKind::First, share(1, 60));
    let Ok(first) = first else {
        case.check(false, "first reserved", format!("{first:?}"), None);
        unreachable!()
    };
    let early = alloc.begin_attempt(l, AttemptKind::Retry, share(1, 60));
    case.check(
        matches!(
            early,
            Err(ResourceError::LineageExhausted { remaining: 40, .. })
        ),
        "a retry while 60 s are reserved sees 40 s left",
        format!("{early:?}"),
        None,
    );
    clock.advance(Duration::from_secs(30));
    let rec = alloc.finish_attempt(first, AttemptReport::ended(AttemptOutcome::Failed));
    case.check(rec.is_ok(), "settled", format!("{rec:?}"), None);
    let retry = alloc.begin_attempt(l, AttemptKind::Retry, share(1, 60));
    case.check(
        retry.is_ok(),
        "after 30 s charged, a 60 s retry fits in 70 s",
        format!("{retry:?}"),
        None,
    );
    drop(retry);
    // Eight threads race for 20 s reservations on a fresh 100 s lineage: exactly five fit.
    let (race, _c, rl) = manual("atomic-race", 100);
    let won = Arc::new(AtomicU32::new(0));
    std::thread::scope(|s| {
        for _ in 0..8 {
            let race = race.clone();
            let won = Arc::clone(&won);
            s.spawn(move || {
                if race
                    .begin_attempt(rl, AttemptKind::Retry, share(1, 20))
                    .is_ok()
                {
                    won.fetch_add(1, Ordering::SeqCst);
                }
            });
        }
    });
    let won = won.load(Ordering::SeqCst);
    case.check(won == 5, "exactly 5 of 8 racing reservations", won, None);
    finish(case, &alloc, l);
}

#[test]
fn failed_attempts_stay_charged() {
    let case = Case::new("BD-602.02", "allocator/failed_charged");
    let (alloc, clock, l) = manual("failed", 3600);
    let mut totals = Vec::new();
    for (kind, secs, outcome) in [
        (AttemptKind::First, 10, AttemptOutcome::Failed),
        (AttemptKind::Retry, 5, AttemptOutcome::Cancelled),
        (AttemptKind::Retry, 7, AttemptOutcome::Completed),
    ] {
        let lease = alloc.begin_attempt(l, kind, share(2, 60));
        let Ok(lease) = lease else {
            case.check(false, "reserved", format!("{lease:?}"), None);
            unreachable!()
        };
        clock.advance(Duration::from_secs(secs));
        let _ = alloc.finish_attempt(lease, AttemptReport::ended(outcome));
        totals.push(
            alloc
                .contract(l)
                .map(|c| c.charge(Currency::ElapsedWall).value),
        );
    }
    case.check(
        totals == [Ok(10), Ok(15), Ok(22)],
        "10, 15, 22 s: failed and cancelled attempts stay charged",
        format!("{totals:?}"),
        None,
    );
    let cpu = alloc.contract(l).map(|c| c.charge(Currency::CpuSeconds));
    case.check(
        cpu.as_ref()
            .is_ok_and(|c| c.value == 44 && c.estimated == 44),
        "unobserved CPU charged conservatively: 2 cores × 22 s, all estimated",
        format!("{cpu:?}"),
        None,
    );
    let attempts = alloc.attempts(l).unwrap_or_default();
    case.check(
        attempts.len() == 3 && attempts.iter().all(|a| a.lineage == l),
        "three records on one lineage",
        format!("{attempts:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn thirty_two_partitions_run_on_8_threads_and_9_runnable_threads_are_refused() {
    let case = Case::new("BD-602.02", "allocator/threads");
    let (alloc, _clock, l) = manual("threads", 3600);
    let nine = alloc.request(
        l,
        None,
        Share {
            runnable_threads: 9,
            ..share(8, 10)
        },
    );
    let text = format!("{nine:?}");
    case.check(
        matches!(
            nine,
            Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: 9,
                ..
            })
        ),
        "9 runnable threads on 8 cores refused",
        &text,
        None,
    );
    case.check(!text.contains("FCHEM-"), "no FCHEM-* string", &text, None);
    case.check(
        alloc.grants(l).map(|g| g.is_empty()) == Ok(true),
        "nothing granted",
        format!("{:?}", alloc.grants(l)),
        None,
    );
    let grant = alloc.request(l, None, share(8, 10));
    let Ok(grant) = grant else {
        case.check(false, "an 8-core grant", format!("{grant:?}"), None);
        unreachable!()
    };
    let map = alloc.map_partitions(&grant, 32);
    let Ok(map) = map else {
        case.check(false, "a 32-partition map", format!("{map:?}"), None);
        unreachable!()
    };
    let done = AtomicU32::new(0);
    let ran = alloc.run_pool(&grant, 8, |t| {
        for _ in &map.assignment[usize::from(t)] {
            done.fetch_add(1, Ordering::SeqCst);
        }
    });
    case.check(
        ran.is_ok() && done.load(Ordering::SeqCst) == 32,
        "all 32 partitions run on 8 threads",
        format!("{ran:?} {}", done.load(Ordering::SeqCst)),
        None,
    );
    let started = AtomicU32::new(0);
    let big = alloc.run_pool(&grant, 9, |_| {
        started.fetch_add(1, Ordering::SeqCst);
    });
    case.check(
        big.is_err() && started.load(Ordering::SeqCst) == 0,
        "a 9-thread pool on the 8-core grant never starts",
        format!("{big:?}"),
        None,
    );
    let charges = alloc.contract(l).map(|c| c.charges());
    case.check(
        charges.as_ref().is_ok_and(|c| {
            c.get(Currency::LogicalPartitions).value == 32
                && c.get(Currency::Threads).value == 8
                && c.get(Currency::CpuEntitlement).value == 8
        }),
        "32 partitions, 8 threads, 8 cores charged",
        format!("{charges:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn requests_above_8_cores_are_refused_and_top_level_grants_share_the_entitlement() {
    let case = Case::new("BD-602.02", "allocator/entitlement");
    let (alloc, _clock, l) = manual("entitlement", 3600);
    let nine = alloc.request(l, None, share(9, 10));
    case.check(nine.is_err(), "9 cores refused", format!("{nine:?}"), None);
    let a = alloc.request(l, None, share(4, 10));
    let b = alloc.request(l, None, share(4, 10));
    let c = alloc.request(l, None, share(1, 10));
    case.check(
        a.is_ok() && b.is_ok() && c.is_err(),
        "4 + 4 admitted, a ninth core refused",
        format!("{a:?} {b:?} {c:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn run_pool_rejects_released_or_oversubscribed_grants_and_releases_threads_on_panic() {
    let (alloc, _clock, l) = manual("pool-guard", 3600);
    let grant = alloc.request(l, None, share(4, 10)).expect("4-core grant");

    // 1. A panicking worker inside `run_pool` must still release the acquired threads on unwind,
    //    so a subsequent sequential `run_pool(&grant, 4, ...)` keeps peak Threads at 4 (not 8).
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = alloc.run_pool(&grant, 4, |t| {
            if t == 0 {
                panic!("planted worker panic");
            }
        });
    }));
    assert!(panicked.is_err(), "worker panic must propagate");
    alloc
        .run_pool(&grant, 4, |_| {})
        .expect("sequential pool after panic succeeds");
    let peak_after_panic = alloc
        .contract(l)
        .expect("contract")
        .charge(Currency::Threads)
        .value;
    assert_eq!(
        peak_after_panic, 4,
        "threads acquired before worker panic leaked into peak {peak_after_panic}"
    );

    // 2. Concurrent `run_pool` calls on the same 4-core grant cannot exceed 4 runnable threads.
    let entered = std::sync::Barrier::new(2);
    let release_first = std::sync::Barrier::new(2);
    std::thread::scope(|s| {
        s.spawn(|| {
            alloc
                .run_pool(&grant, 3, |t| {
                    if t == 0 {
                        entered.wait();
                        release_first.wait();
                    }
                })
                .expect("first 3-thread pool runs");
        });
        entered.wait();
        let over = alloc.run_pool(&grant, 2, |_| {});
        assert!(
            matches!(
                over,
                Err(ResourceError::OverGrant {
                    currency: Currency::Threads,
                    requested: 2,
                    available: 1,
                })
            ),
            "concurrent 3 + 2 threads on a 4-core grant must refuse OverGrant, got {over:?}"
        );
        release_first.wait();
    });

    // 3. After `release(&grant)`, both `run_pool` and `map_partitions` must refuse `Unknown`.
    alloc.release(&grant);
    let started = AtomicU32::new(0);
    let stale_pool = alloc.run_pool(&grant, 1, |_| {
        started.fetch_add(1, Ordering::SeqCst);
    });
    assert!(
        matches!(stale_pool, Err(ResourceError::Unknown(_))) && started.load(Ordering::SeqCst) == 0,
        "released grant must be refused by run_pool without starting threads, got {stale_pool:?}"
    );
    let stale_map = alloc.map_partitions(&grant, 4);
    assert!(
        matches!(stale_map, Err(ResourceError::Unknown(_))),
        "released grant must be refused by map_partitions, got {stale_map:?}"
    );
}

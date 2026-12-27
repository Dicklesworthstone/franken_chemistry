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
use fchem_runtime::currency::accounting::{Interval, WallBasis};
use fchem_runtime::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptReport, Share,
};
use fchem_runtime::currency::measure::{ManualClock, TickClock};
use fchem_runtime::currency::{
    CampaignEvent, ClockPrecision, Currency, StorageSink, map_partitions,
};
use fchem_runtime::host::{
    AggregateGrant, HostCapacity, HostLedger, JobId, JobRequest, RecordSlots, Slot, SlotId,
};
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
fn lineage_charges_survive_concurrent_writers_and_detached_snapshots() {
    common::bounded(
        "lineage_charges_survive_concurrent_writers_and_detached_snapshots",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-602.02", "allocator/lineage_charges");
            let (alloc, _clock, l) = manual("charges", 60);
            let other = lineage("not-open");
            let map = map_partitions(4, 1).expect("one runnable thread");
            for result in [
                alloc.record_partitions(other, &map),
                alloc.record_storage(other, StorageSink::Ledger, 1),
                alloc.meter_bandwidth(other, 1, 2),
                alloc.spend_campaign(other, CampaignEvent::Attempt, 1),
            ] {
                assert!(matches!(result, Err(ResourceError::Unknown(_))));
            }
            let mut snapshot = alloc.contract(l).expect("opened");
            assert_eq!(
                alloc.spend_campaign(l, CampaignEvent::Attempt, 0),
                Err(ResourceError::FreeEvent)
            );
            assert_eq!(alloc.contract(l).expect("opened"), snapshot);
            snapshot.record_storage(StorageSink::Ledger, 100);
            std::thread::scope(|scope| {
                for units in 1_u32..=4 {
                    let writer = alloc.clone();
                    scope.spawn(move || {
                        let map = map_partitions(units, 1).expect("valid map");
                        writer.record_partitions(l, &map).expect("record");
                        let n = u64::from(units);
                        writer.meter_bandwidth(l, n, 8).expect("meter");
                        writer
                            .record_storage(l, StorageSink::Scratch, n)
                            .expect("store");
                        writer
                            .spend_campaign(l, CampaignEvent::Attempt, n)
                            .expect("spend");
                    });
                }
            });
            let live = alloc.contract(l).expect("opened");
            let bandwidth = live.charge(Currency::CpuBandwidth);
            assert_eq!((bandwidth.value, bandwidth.period_ticks), (4, Some(8)));
            assert_eq!(live.charge(Currency::LogicalPartitions).value, 4);
            assert_eq!(live.charge(Currency::StorageBytes).value, 10);
            assert_eq!(live.campaign_spend(), [10, 0, 0]);
            assert_eq!(snapshot.campaign_spend(), [0; 3]);
            finish(case, &alloc, l);
        },
    );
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

#[test]
fn public_release_cannot_free_a_live_attempts_grant_before_owner_settlement() {
    let case = Case::new("BD-602.02", "allocator/attempt_owned_grant");
    let (alloc, clock, l) = manual("attempt-owned-grant", 3600);
    let first = alloc
        .begin_attempt(l, AttemptKind::First, share(8, 60))
        .expect("8-core attempt");
    let live = alloc.grants(l).expect("live grants");
    case.check(
        live.len() == 1 && live[0].id == first.grant,
        "one live grant owned by the started attempt",
        format!("{live:?}"),
        None,
    );
    let live_grant = live[0];

    // Premature public release of the discovered attempt grant must keep it live and block reuse.
    alloc.release(&live_grant);
    let after_public_release = alloc.grants(l);
    let extra_grant = alloc.request(l, None, share(1, 10));
    let extra_attempt = alloc.begin_attempt(l, AttemptKind::Retry, share(1, 10));
    case.check(
        after_public_release == Ok(live)
            && matches!(
                extra_grant,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 1,
                    available: 0,
                })
            )
            && matches!(
                extra_attempt,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 1,
                    available: 0,
                })
            ),
        "premature public release keeps the attempt grant live and blocks double admission",
        format!("{after_public_release:?} {extra_grant:?} {extra_attempt:?}"),
        None,
    );

    // True owner settlement frees the attempt grant; subsequent admission and direct release pass.
    clock.advance(Duration::from_secs(10));
    let settled = alloc.finish_attempt(first, AttemptReport::ended(AttemptOutcome::Completed));
    let grants_after_settle = alloc.grants(l);
    let direct = alloc.request(l, None, share(8, 10));
    let direct_released = direct.as_ref().is_ok_and(|g| {
        alloc.release(g);
        alloc.grants(l) == Ok(Vec::new())
    });
    let retry_settled = alloc
        .begin_attempt(l, AttemptKind::Retry, share(8, 60))
        .and_then(|lease| {
            alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed))
        });
    case.check(
        settled.as_ref().is_ok_and(|rec| rec.cores == 8)
            && grants_after_settle == Ok(Vec::new())
            && direct_released
            && retry_settled.is_ok()
            && alloc.grants(l) == Ok(Vec::new()),
        "owner settlement frees the attempt grant for subsequent admission and direct release",
        format!("{settled:?} {grants_after_settle:?} {direct:?} {retry_settled:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn parent_pool_is_denied_when_all_cores_are_granted_to_a_child() {
    let case = Case::new("BD-602.02", "allocator/child_blocks_parent_pool");
    let (alloc, _clock, l) = manual("child-blocks-parent", 3600);
    let parent = alloc.request(l, None, share(2, 10)).expect("2-core parent");
    let child = alloc
        .request(l, Some(parent.id), share(2, 10))
        .expect("2-core child");

    let parent_started = AtomicU32::new(0);
    let denied = alloc.run_pool(&parent, 1, |_| {
        parent_started.fetch_add(1, Ordering::SeqCst);
    });
    case.check(
        matches!(
            denied,
            Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: 1,
                available: 0,
            })
        ) && parent_started.load(Ordering::SeqCst) == 0,
        "parent cannot start a thread while all 2 cores are granted to a child",
        format!(
            "{denied:?} started={}",
            parent_started.load(Ordering::SeqCst)
        ),
        None,
    );

    // The child owns the 2 cores; releasing it returns them so the parent pool can run.
    let child_ran = AtomicU32::new(0);
    let child_pool = alloc.run_pool(&child, 2, |_| {
        child_ran.fetch_add(1, Ordering::SeqCst);
    });
    alloc.release(&child);
    let parent_after = alloc.run_pool(&parent, 2, |_| {});
    case.check(
        child_pool.is_ok() && child_ran.load(Ordering::SeqCst) == 2 && parent_after.is_ok(),
        "child runs its 2 threads, and releasing child restores parent pool execution",
        format!(
            "{child_pool:?} child_ran={} {parent_after:?}",
            child_ran.load(Ordering::SeqCst)
        ),
        None,
    );
    alloc.release(&parent);
    finish(case, &alloc, l);
}

#[test]
fn active_parent_pool_blocks_granting_all_cores_to_a_child() {
    let case = Case::new("BD-602.02", "allocator/pool_blocks_child_grant");
    let (alloc, _clock, l) = manual("pool-blocks-child", 3600);
    let parent = alloc.request(l, None, share(2, 10)).expect("2-core parent");
    let observed = std::sync::Mutex::new(None);
    let ran = alloc.run_pool(&parent, 1, |_| {
        let all = alloc.request(l, Some(parent.id), share(2, 10));
        let remaining = alloc.request(l, Some(parent.id), share(1, 10));
        let child_ran = remaining
            .as_ref()
            .ok()
            .map(|child| alloc.run_pool(child, 1, |_| {}));
        if let Ok(child) = &remaining {
            alloc.release(child);
        }
        *observed.lock().expect("observed lock") = Some((all, remaining, child_ran));
    });
    let (all, remaining, child_ran) = observed
        .into_inner()
        .expect("observed inner")
        .expect("worker ran");
    case.check(
        ran.is_ok()
            && matches!(
                all,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 2,
                    available: 1,
                })
            )
            && remaining.is_ok()
            && matches!(child_ran, Some(Ok(()))),
        "1 active parent thread blocks a 2-core child (available 1) and allows a 1-core child",
        format!("{ran:?} {all:?} {remaining:?} {child_ran:?}"),
        None,
    );

    // After the parent pool drains, all 2 cores can be granted to a child.
    let full_child = alloc.request(l, Some(parent.id), share(2, 10));
    case.check(
        full_child.is_ok(),
        "after the parent pool drains, a 2-core child fits",
        format!("{full_child:?}"),
        None,
    );
    alloc.release(&parent);
    finish(case, &alloc, l);
}

#[test]
fn releasing_parent_inside_child_pool_defers_until_pool_drains() {
    let case = Case::new("BD-602.02", "allocator/deferred_parent_release");
    let alloc = Allocator::with_clock(Arc::new(ManualClock::new()));
    let l = lineage("deferred-parent-release");
    alloc.open_lineage(
        l,
        Envelope {
            cores: 1,
            wall: Duration::from_secs(3600),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    let parent = alloc.request(l, None, share(1, 10)).expect("1-core parent");
    let child = alloc
        .request(l, Some(parent.id), share(1, 10))
        .expect("1-core child");

    // Releasing parent from inside the active child callback must not expose any capacity
    // before the child pool finishes draining.
    let observed = std::sync::Mutex::new(None);
    let ran = alloc.run_pool(&child, 1, |_| {
        alloc.release(&parent);
        let top = alloc.request(l, None, share(1, 10));
        let under_parent = alloc.request(l, Some(parent.id), share(1, 10));
        let parent_pool = alloc.run_pool(&parent, 1, |_| {});
        let child_pool = alloc.run_pool(&child, 1, |_| {});
        *observed.lock().expect("observed lock") =
            Some((top, under_parent, parent_pool, child_pool));
    });
    let (top, under_parent, parent_pool, child_pool) = observed
        .into_inner()
        .expect("observed inner")
        .expect("child worker ran");
    case.check(
        ran.is_ok()
            && matches!(
                top,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 1,
                    available: 0,
                })
            )
            && under_parent.is_err()
            && parent_pool.is_err()
            && child_pool.is_err(),
        "releasing parent inside an active child pool exposes no capacity during execution",
        format!("{ran:?} {top:?} {under_parent:?} {parent_pool:?} {child_pool:?}"),
        None,
    );

    // Once the child pool drains, the deferred parent release completes and frees the lineage.
    let grants_after_drain = alloc.grants(l);
    let stale_parent = alloc.run_pool(&parent, 1, |_| {});
    let stale_child = alloc.run_pool(&child, 1, |_| {});
    let fresh = alloc.request(l, None, share(1, 10));
    let fresh_ok = fresh.as_ref().is_ok_and(|g| {
        let pool_ok = alloc.run_pool(g, 1, |_| {}).is_ok();
        alloc.release(g);
        pool_ok && alloc.grants(l) == Ok(Vec::new())
    });
    case.check(
        grants_after_drain == Ok(Vec::new())
            && matches!(stale_parent, Err(ResourceError::Unknown(_)))
            && matches!(stale_child, Err(ResourceError::Unknown(_)))
            && fresh_ok,
        "after the child pool drains, deferred release removes both grants and frees the core",
        format!("{grants_after_drain:?} {stale_parent:?} {stale_child:?} {fresh:?}"),
        None,
    );
    finish(case, &alloc, l);
}

#[test]
fn equal_ids_and_transplanted_grant_fields_cannot_release_another_direct_grant() {
    let (alloc, _, l) = manual("aliased-direct-grant", 100);
    let (other, _, _) = manual("aliased-direct-grant", 100);
    let first = alloc.request(l, None, share(4, 20)).unwrap();
    let foreign = other.request(l, None, share(4, 20)).unwrap();
    let second = alloc.request(l, None, share(4, 20)).unwrap();
    assert_eq!(first.id, foreign.id);
    assert_ne!(first.id, second.id);

    let before = alloc.grants(l);
    let contract_before = alloc.contract(l);
    alloc.release(&foreign);
    assert!(matches!(
        alloc.map_partitions(&foreign, 4),
        Err(ResourceError::Unknown(_))
    ));
    assert_eq!(alloc.grants(l), before);
    assert_eq!(alloc.contract(l), contract_before);

    let mut transplanted = second;
    transplanted.id = first.id;
    alloc.release(&transplanted);
    assert_eq!(alloc.grants(l), before);
    assert_eq!(alloc.contract(l), contract_before);
    assert!(matches!(
        alloc.request(l, None, share(1, 10)),
        Err(ResourceError::OverGrant {
            currency: Currency::CpuEntitlement,
            requested: 1,
            available: 0,
        })
    ));

    assert!(alloc.map_partitions(&first, 4).is_ok());
    alloc.clone().release(&first);
    assert_eq!(alloc.grants(l), Ok(vec![second]));
    assert_eq!(other.grants(l), Ok(vec![foreign]));
    let reused = alloc.request(l, None, share(4, 20)).unwrap();
    alloc.clone().release(&reused);
    alloc.clone().release(&second);
    assert!(alloc.grants(l).unwrap().is_empty());
    other.release(&foreign);
    assert!(other.grants(l).unwrap().is_empty());
}

#[test]
fn equal_ids_and_mutable_lease_fields_cannot_settle_another_reservation() {
    let (alloc, _, l) = manual("aliased-attempt", 100);
    let (other, _, _) = manual("aliased-attempt", 100);
    let first = alloc
        .begin_attempt(l, AttemptKind::First, share(4, 20))
        .unwrap();
    let foreign = other
        .begin_attempt(l, AttemptKind::First, share(4, 20))
        .unwrap();
    let mut second = alloc
        .begin_attempt(l, AttemptKind::Retry, share(4, 10))
        .unwrap();
    assert_eq!((first.id, first.grant), (foreign.id, foreign.grant));
    let end = AttemptReport::ended(AttemptOutcome::Completed);
    let before = alloc.grants(l);
    assert!(matches!(
        alloc.finish_attempt(foreign, end),
        Err(ResourceError::Unknown(_))
    ));
    second.id = first.id;
    second.grant = first.grant;
    second.reserved = first.reserved;
    second.kind = first.kind;
    assert!(matches!(
        alloc.finish_attempt(second, end),
        Err(ResourceError::Unknown(_))
    ));
    assert_eq!(alloc.grants(l), before);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(70));
    assert!(alloc.attempts(l).unwrap().is_empty());
    assert!(alloc.clone().finish_attempt(first, end).is_ok());
    // An invalid lease is consumed but never silently settles another reservation.
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(90));
    assert_eq!(alloc.grants(l).unwrap().len(), 1);
}

#[test]
fn retiring_a_live_attempt_keeps_its_budget_through_the_join() {
    for (elapsed, charged, overrun, tail) in
        [(0, 30, None, 0), (0, 30, None, 33), (37, 37, Some(7), 2)]
    {
        let (alloc, clock, l) = manual("attempt-still-busy", 100);
        let lease = alloc
            .begin_attempt(l, AttemptKind::First, share(8, 30))
            .unwrap();
        let child = alloc.request(l, Some(lease.grant), share(1, 10)).unwrap();
        clock.advance(Duration::from_secs(elapsed));
        let pending = std::sync::Mutex::new(Some(lease));
        alloc
            .run_pool(&child, 1, |_| {
                let lease = pending.lock().unwrap().take().unwrap();
                let record = alloc
                    .finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed))
                    .unwrap();
                assert_eq!(record.outcome, AttemptOutcome::Failed);
                assert_eq!(record.interval.len(), charged);
                assert_eq!(record.overrun_ticks, overrun);
                assert_eq!(record.cpu_ticks, 8 * charged);
                assert!(alloc.map_partitions(&child, 1).is_err());
                assert!(alloc.request(l, None, share(1, 1)).is_err());
                clock.advance(Duration::from_secs(tail));
            })
            .unwrap();
        assert!(alloc.grants(l).unwrap().is_empty());
        let total = charged.max(elapsed + tail);
        let final_record = alloc.attempts(l).unwrap()[0];
        assert_eq!(final_record.interval.len(), total);
        assert_eq!(final_record.cpu_ticks, 8 * total);
        assert_eq!(
            final_record.overrun_ticks,
            (total > 30).then_some(total - 30)
        );
        assert_eq!(alloc.remaining_wall_ticks(l), Ok(100 - total));
    }
}

#[test]
fn child_retirement_survives_unwind_without_releasing_a_sibling() {
    let (alloc, _, l) = manual("sibling-unwind", 100);
    let parent = alloc
        .request(
            l,
            None,
            Share {
                runnable_threads: 2,
                ..share(4, 60)
            },
        )
        .unwrap();
    let child = alloc.request(l, Some(parent.id), share(1, 10)).unwrap();
    let sibling = alloc.request(l, Some(parent.id), share(1, 10)).unwrap();
    assert!(matches!(
        alloc.request(l, Some(parent.id), share(1, 10)),
        Err(ResourceError::OverGrant {
            currency: Currency::Threads,
            available: 0,
            ..
        })
    ));
    let entered = AtomicU32::new(0);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = alloc.run_pool(&child, 1, |_| {
            alloc.release(&child);
            assert!(alloc.run_pool(&parent, 1, |_| {}).is_err());
            alloc.run_pool(&sibling, 1, |_| {}).unwrap();
            entered.fetch_add(1, Ordering::SeqCst);
            panic!("unwind after requesting release");
        });
    }));
    assert!(result.is_err());
    assert_eq!(entered.load(Ordering::SeqCst), 1);
    assert_eq!(alloc.grants(l), Ok(vec![parent, sibling]));
    alloc.run_pool(&parent, 1, |_| {}).unwrap();
    alloc.release(&parent);
    assert!(alloc.grants(l).unwrap().is_empty());
}

#[test]
fn a_delayed_begin_cannot_hide_a_retry_inside_an_already_finished_attempt() {
    // The outer request is preempted immediately after reading zero. A full
    // 8-core attempt starts and finishes before that request acquires the lock.
    #[derive(Debug, Default)]
    struct Reenter {
        calls: AtomicU32,
        nested: std::sync::Mutex<Option<Allocator>>,
    }

    impl TickClock for Reenter {
        fn elapsed(&self) -> Duration {
            match self.calls.fetch_add(1, Ordering::SeqCst) {
                0 => {
                    let alloc = self.nested.lock().unwrap().take().unwrap();
                    let first = alloc
                        .begin_attempt(lineage("delayed"), AttemptKind::First, share(8, 50))
                        .unwrap();
                    let record = alloc
                        .finish_attempt(first, AttemptReport::ended(AttemptOutcome::Completed))
                        .unwrap();
                    assert_eq!(record.interval, Interval::new(0, 40));
                    Duration::ZERO
                }
                1 => Duration::ZERO,
                _ => Duration::from_secs(40),
            }
        }
    }

    let clock = Arc::new(Reenter::default());
    let alloc = Allocator::with_clock(clock.clone());
    *clock.nested.lock().unwrap() = Some(alloc.clone());
    let l = lineage("delayed");
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(100),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    let retry = alloc
        .begin_attempt(l, AttemptKind::Retry, share(8, 30))
        .unwrap();
    assert_eq!(retry.start_tick, 40);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(30));
    let record = alloc
        .finish_attempt(retry, AttemptReport::unresolved())
        .unwrap();
    assert_eq!(record.interval, Interval::new(40, 70));
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(30));
    assert!(
        alloc
            .begin_attempt(l, AttemptKind::Retry, share(8, 31))
            .is_err()
    );
    // The latest *reading* is still 40. The unresolved estimate at 70
    // must not advance the lineage clock for an overlapping observation.
    let overlap = alloc
        .begin_attempt(l, AttemptKind::Resume, share(8, 10))
        .unwrap();
    assert_eq!(overlap.start_tick, 40);
    alloc
        .finish_attempt(overlap, AttemptReport::ended(AttemptOutcome::Completed))
        .unwrap();
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(30));
}

#[test]
fn admission_requires_a_representable_end_tick_before_reserving_cores() {
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = lineage("tick-limit");
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::new(1).unwrap());
    clock.advance(Duration::from_nanos(u64::MAX - 5));
    assert!(matches!(
        alloc.begin_attempt(l, AttemptKind::First, share(8, 6)),
        Err(ResourceError::LineageExhausted {
            currency: Currency::ElapsedWall,
            requested: 6,
            remaining: 5
        })
    ));
    assert!(alloc.grants(l).unwrap().is_empty());
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(8, 5))
        .unwrap();
    clock.advance(Duration::from_nanos(5));
    let record = alloc
        .finish_attempt(lease, AttemptReport::unresolved())
        .unwrap();
    assert_eq!(record.interval, Interval::new(u64::MAX - 5, u64::MAX));
    assert!(
        alloc
            .begin_attempt(l, AttemptKind::Retry, share(8, 1))
            .is_err()
    );
    assert!(alloc.grants(l).unwrap().is_empty());
}

#[test]
fn settlement_covers_a_last_join_during_the_clock_read() {
    for lose_reading in [false, true] {
        check_join_during_read(lose_reading);
    }
}

fn check_join_during_read(lose_reading: bool) {
    use std::sync::{Mutex, mpsc};

    const WAIT: Duration = Duration::from_secs(10);
    #[derive(Debug)]
    struct JoinDuringRead {
        calls: AtomicU32,
        lose_reading: bool,
        release: mpsc::Sender<()>,
        joined: Mutex<mpsc::Receiver<()>>,
    }
    impl TickClock for JoinDuringRead {
        fn elapsed(&self) -> Duration {
            match self.calls.fetch_add(1, Ordering::SeqCst) {
                0 => Duration::ZERO,
                1 => {
                    // Read at t=5, then yield before returning that reading.
                    // The worker runs until t=50 and joins before we resume.
                    let sampled = Duration::from_secs(5);
                    self.release.send(()).unwrap();
                    self.joined.lock().unwrap().recv_timeout(WAIT).unwrap();
                    assert!(!self.lose_reading, "lost first reading");
                    sampled
                }
                _ => Duration::from_secs(50),
            }
        }
    }

    let (release, wait) = mpsc::channel();
    let wait = Mutex::new(wait);
    let (joined, done) = mpsc::channel();
    let (started, ready) = mpsc::channel();
    let alloc = Allocator::with_clock(Arc::new(JoinDuringRead {
        calls: AtomicU32::new(0),
        lose_reading,
        release,
        joined: Mutex::new(done),
    }));
    let l = lineage("joined-during-read");
    let request_closed = std::sync::atomic::AtomicBool::new(false);
    let map_closed = std::sync::atomic::AtomicBool::new(false);
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(100),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(4, 30))
        .unwrap();
    let parent = lease.grant;
    let child = alloc.request(l, Some(parent), share(1, 10)).unwrap();
    let record = std::thread::scope(|scope| {
        let pool = scope.spawn(|| {
            alloc
                .run_pool(&child, 1, |_| {
                    started.send(()).unwrap();
                    wait.lock().unwrap().recv_timeout(WAIT).unwrap();
                    // Admission must already be closed, without holding the
                    // allocator lock across the clock call.
                    request_closed.store(
                        alloc.request(l, Some(parent), share(1, 1)).is_err(),
                        Ordering::SeqCst,
                    );
                    map_closed.store(alloc.map_partitions(&child, 1).is_err(), Ordering::SeqCst);
                })
                .unwrap();
            // PoolGuard has dropped, but settlement is still reading the clock.
            let pinned = alloc.grants(l).unwrap().iter().any(|g| g.id == parent);
            joined.send(()).unwrap();
            pinned
        });
        ready.recv_timeout(WAIT).unwrap();
        let settled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed))
        }));
        let record = if lose_reading {
            let payload = settled.expect_err("the first clock panic must propagate");
            assert_eq!(payload.downcast_ref::<&str>(), Some(&"lost first reading"));
            alloc.attempts(l).unwrap()[0]
        } else {
            settled.unwrap().unwrap()
        };
        assert!(pool.join().unwrap(), "grant released during sampling");
        assert!(request_closed.load(Ordering::SeqCst));
        assert!(map_closed.load(Ordering::SeqCst));
        record
    });
    assert_eq!(record.outcome, AttemptOutcome::Failed);
    assert_eq!(record.basis, WallBasis::Unresolved);
    assert_eq!(record.interval.len(), 50);
    assert_eq!(record.overrun_ticks, Some(20));
    assert_eq!(record.cpu_ticks, 200);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(50));
    assert_eq!(alloc.attempts(l).unwrap(), [record]);
    assert!(alloc.grants(l).unwrap().is_empty());
    let again = alloc.request(l, None, share(8, 1)).unwrap();
    alloc.release(&again);
}

#[test]
fn a_partial_tick_keeps_the_unsampled_fraction_across_all_cores() {
    use fchem_runtime::currency::Source;

    // Start away from the epoch. Four cores with twenty seconds left,
    // then observe a further fraction of one second. Round only once.
    for (ms, extra) in [
        (0, 80),
        (100, 80),
        (250, 79),
        (499, 79),
        (500, 78),
        (999, 77),
        (1000, 76),
    ] {
        let (alloc, clock, l) = manual("partial-tick", 100);
        clock.advance(Duration::from_secs(3));
        let lease = alloc
            .begin_attempt(l, AttemptKind::First, share(4, 30))
            .unwrap();
        clock.advance(Duration::from_millis(10_000 + ms));
        let report = AttemptReport {
            ended: false,
            cpu: Some((45, 5, Source::LinuxCgroup2)),
            ..AttemptReport::ended(AttemptOutcome::Failed)
        };
        let record = alloc.finish_attempt(lease, report).unwrap();
        assert_eq!(record.interval, Interval::new(3, 33));
        assert_eq!(record.cpu_ticks, 50 + extra, "{ms} ms");
        let cpu = alloc.contract(l).unwrap().charge(Currency::CpuSeconds);
        assert_eq!(cpu.estimated, extra);
        assert_eq!(cpu.value, record.cpu_ticks);
    }
}

#[test]
fn a_regression_inside_the_same_tick_is_not_a_confirmed_end() {
    #[derive(Debug, Default)]
    struct Backwards(AtomicU32);
    impl TickClock for Backwards {
        fn elapsed(&self) -> Duration {
            let first = self.0.fetch_add(1, Ordering::SeqCst) == 0;
            Duration::from_millis(if first { 1900 } else { 1100 })
        }
    }

    let alloc = Allocator::with_clock(Arc::new(Backwards::default()));
    let l = lineage("subtick-regression");
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(4, 30))
        .unwrap();
    let record = alloc
        .finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed))
        .unwrap();
    assert_eq!(record.interval, Interval::new(1, 31));
    assert_eq!(record.cpu_ticks, 120);
    assert_eq!(record.basis, WallBasis::Unresolved);
    assert_eq!(record.outcome, AttemptOutcome::Failed);
}

#[test]
fn a_partial_report_without_an_end_cannot_release_the_unobserved_budget() {
    use fchem_runtime::currency::Source;

    // At tick 10 the last 20 ticks still need four cores. Retain a
    // measured overrun of the first 40 ticks in addition to that suffix.
    for (cpu, memory, extra) in [(4, 128, 116), (160, 2 << 30, 80)] {
        let (alloc, clock, l) = manual("no-end", 100);
        let lease = alloc
            .begin_attempt(l, AttemptKind::First, share(4, 30))
            .unwrap();
        clock.advance(Duration::from_secs(10));
        let report = AttemptReport {
            ended: false,
            cpu: Some((cpu, 0, Source::LinuxCgroup2)),
            group_memory: Some((memory, Source::LinuxCgroup2)),
            ..AttemptReport::ended(AttemptOutcome::Completed)
        };
        let record = alloc.finish_attempt(lease, report).unwrap();
        assert_eq!(record.outcome, AttemptOutcome::Failed);
        assert_eq!(record.basis, WallBasis::Unresolved);
        assert_eq!(record.interval.len(), 30);
        assert_eq!(record.cpu_ticks, cpu + extra);
        assert!(record.cpu_estimated);
        assert_eq!(record.charged_memory, memory.max(1 << 30));
        assert_eq!(record.memory_estimated, memory < 1 << 30);
        let contract = alloc.contract(l).unwrap();
        assert_eq!(contract.cpu().observed_ticks(), cpu);
        assert_eq!(contract.charge(Currency::CpuSeconds).estimated, extra);
        assert_eq!(
            contract.charge(Currency::CpuSeconds).value,
            record.cpu_ticks
        );
        assert_eq!(
            contract.charge(Currency::ChargedMemory).value,
            record.charged_memory
        );
        assert!(alloc.grants(l).unwrap().is_empty());
    }
}

#[test]
fn a_lost_timestamp_distinguishes_complete_and_partial_cpu_reports() {
    use fchem_runtime::currency::Source;

    #[derive(Debug, Default)]
    struct LostEnd(AtomicU32);

    impl TickClock for LostEnd {
        fn elapsed(&self) -> Duration {
            if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                return Duration::ZERO;
            }
            panic!("missing timestamp");
        }
    }

    for ended in [true, false] {
        for cpu in [4, 160] {
            let alloc = Allocator::with_clock(Arc::new(LostEnd::default()));
            let l = lineage("no-timestamp");
            alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
            let lease = alloc
                .begin_attempt(l, AttemptKind::First, share(4, 30))
                .unwrap();
            let report = AttemptReport {
                ended,
                cpu: Some((cpu, 0, Source::LinuxCgroup2)),
                group_memory: Some((128, Source::LinuxCgroup2)),
                ..AttemptReport::ended(AttemptOutcome::Completed)
            };
            let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                alloc.finish_attempt(lease, report)
            }));
            assert!(caught.is_err());
            let record = alloc.attempts(l).unwrap()[0];
            assert_eq!(record.interval, Interval::new(0, 30));
            assert_eq!(record.basis, WallBasis::Unresolved);
            assert_eq!(record.outcome, AttemptOutcome::Failed);
            let extra = if ended { 0 } else { 120 };
            assert_eq!(record.cpu_ticks, cpu + extra);
            assert_eq!(record.cpu_estimated, !ended);
            assert_eq!(record.memory_estimated, !ended);
            let contract = alloc.contract(l).unwrap();
            assert_eq!(contract.cpu().observed_ticks(), cpu);
            assert_eq!(contract.charge(Currency::CpuSeconds).estimated, extra);
            assert!(alloc.grants(l).unwrap().is_empty());
        }
    }
}

#[test]
fn a_clock_panic_on_join_does_not_strand_the_pool_or_lease() {
    #[derive(Debug)]
    struct JoinClock(AtomicU32);
    impl TickClock for JoinClock {
        fn elapsed(&self) -> Duration {
            if self.0.fetch_add(1, Ordering::SeqCst) == 2 {
                panic!("clock failed at the last join");
            }
            Duration::ZERO
        }
    }
    let alloc = Allocator::with_clock(Arc::new(JoinClock(AtomicU32::new(0))));
    let l = lineage("panic-on-join");
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(8, 30))
        .unwrap();
    let child = alloc.request(l, Some(lease.grant), share(1, 10)).unwrap();
    let pending = std::sync::Mutex::new(Some(lease));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        alloc
            .run_pool(&child, 1, |_| {
                let lease = pending.lock().unwrap().take().unwrap();
                alloc
                    .finish_attempt(lease, AttemptReport::unresolved())
                    .unwrap();
            })
            .unwrap();
    }));
    let payload = result.expect_err("the clock failure must propagate after cleanup");
    assert_eq!(
        payload.downcast_ref::<&str>(),
        Some(&"clock failed at the last join")
    );
    assert_eq!(alloc.attempts(l).unwrap()[0].interval.len(), 30);
    assert!(alloc.grants(l).unwrap().is_empty());
    let all = alloc.request(l, None, share(8, 1)).unwrap();
    alloc.run_pool(&all, 8, |_| {}).unwrap();
    alloc.release(&all);
}

#[test]
fn a_partial_cpu_sample_keeps_its_source_and_reserves_the_unseen_remainder() {
    use fchem_runtime::currency::Source;
    // Four cores for 30 ticks. At t=10 a partial observation cannot account
    // for the last 20 ticks. Even an overrun of the first 40 stays visible.
    for (seen, extra) in [(14, 106), (50, 80)] {
        let (alloc, clock, l) = manual("partial-cpu", 100);
        let lease = alloc
            .begin_attempt(l, AttemptKind::First, share(4, 30))
            .unwrap();
        let child = alloc.request(l, Some(lease.grant), share(1, 10)).unwrap();
        let pending = std::sync::Mutex::new(Some(lease));
        clock.advance(Duration::from_secs(10));
        alloc
            .run_pool(&child, 1, |_| {
                let lease = pending.lock().unwrap().take().unwrap();
                let partial = AttemptReport {
                    cpu: Some((seen - 2, 2, Source::LinuxProcSelf)),
                    ..AttemptReport::ended(AttemptOutcome::Completed)
                };
                let record = alloc.finish_attempt(lease, partial).unwrap();
                assert_eq!(record.cpu_ticks, seen + extra);
                assert!(record.cpu_estimated);
                clock.advance(Duration::from_secs(15));
            })
            .unwrap();
        let contract = alloc.contract(l).unwrap();
        assert_eq!(contract.cpu().observed_ticks(), seen);
        let cpu = contract.charge(Currency::CpuSeconds);
        assert_eq!(cpu.source, Source::LinuxProcSelf);
        assert!(cpu.source.is_diagnostic());
        assert_eq!(cpu.estimated, extra);
        assert_eq!(cpu.value, seen + extra);
        assert_eq!(alloc.remaining_wall_ticks(l), Ok(70));
    }
}

#[test]
fn a_busy_attempt_preserves_larger_samples_and_charges_only_the_extra_tail() {
    use fchem_runtime::currency::Source;
    let (alloc, clock, l) = manual("busy-samples", 100);
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(4, 30))
        .unwrap();
    let child = alloc.request(l, Some(lease.grant), share(1, 10)).unwrap();
    let pending = std::sync::Mutex::new(Some(lease));
    alloc
        .run_pool(&child, 1, |_| {
            let lease = pending.lock().unwrap().take().unwrap();
            clock.advance(Duration::from_secs(30));
            let observed = AttemptReport {
                cpu: Some((145, 5, Source::LinuxCgroup2)),
                group_memory: Some((2 << 30, Source::LinuxCgroup2)),
                ..AttemptReport::ended(AttemptOutcome::Completed)
            };
            let first = alloc.finish_attempt(lease, observed).unwrap();
            assert_eq!(first.outcome, AttemptOutcome::Failed);
            assert_eq!(first.basis, WallBasis::Unresolved);
            assert_eq!(first.cpu_ticks, 150);
            assert!(!first.cpu_estimated);
            assert_eq!(first.charged_memory, 2 << 30);
            assert!(!first.memory_estimated);
            let other = alloc
                .begin_attempt(l, AttemptKind::Retry, share(4, 10))
                .unwrap();
            alloc
                .finish_attempt(other, AttemptReport::ended(AttemptOutcome::Completed))
                .unwrap();
            clock.advance(Duration::from_secs(1));
        })
        .unwrap();
    let after = alloc.attempts(l).unwrap()[0];
    assert_eq!(after.cpu_ticks, 154);
    assert!(after.cpu_estimated);
    let contract = alloc.contract(l).unwrap();
    assert_eq!(contract.charge(Currency::Processes).value, 2);
    assert_eq!(contract.charge(Currency::CpuSeconds).value, after.cpu_ticks);
    assert_eq!(contract.charge(Currency::CpuSeconds).estimated, 4);
    assert_eq!(contract.charge(Currency::ChargedMemory).value, 2 << 30);
    assert!(alloc.grants(l).unwrap().is_empty());
}

#[test]
fn clock_panic_during_finish_attempt_charges_unresolved_span_and_frees_host_job() {
    #[derive(Debug)]
    struct PanicOnFinishClock {
        calls: AtomicU32,
    }

    impl TickClock for PanicOnFinishClock {
        fn elapsed(&self) -> Duration {
            if self.calls.fetch_add(1, Ordering::SeqCst) == 1 {
                panic!("injected clock failure during settlement");
            }
            Duration::from_secs(5)
        }
    }

    let alloc = Allocator::with_clock(Arc::new(PanicOnFinishClock {
        calls: AtomicU32::new(0),
    }));
    let l = lineage("finish-attempt-clock-panic");
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(100),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    let lease = alloc
        .begin_attempt(l, AttemptKind::First, share(8, 30))
        .unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed));
    }));
    let payload = result.expect_err("clock panic during finish_attempt must propagate");
    let msg = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("");
    assert!(
        msg.contains("injected clock failure during settlement"),
        "unexpected panic payload: {msg:?}"
    );

    let attempts = alloc.attempts(l).unwrap();
    assert_eq!(attempts.len(), 1);
    let record = attempts[0];
    assert_eq!(record.outcome, AttemptOutcome::Failed);
    assert_eq!(record.basis, WallBasis::Unresolved);
    assert_eq!(record.interval, Interval::new(5, 35));
    assert_eq!(record.overrun_ticks, None);
    assert_eq!(record.cpu_ticks, 8 * 30);
    assert!(record.cpu_estimated);
    assert_eq!(record.charged_memory, 1 << 30);
    assert!(record.memory_estimated);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(70));
    assert!(alloc.grants(l).unwrap().is_empty());

    let contract = alloc.contract(l).unwrap();
    let wall = contract.charge(Currency::ElapsedWall);
    assert_eq!(wall.value, 30);
    assert_eq!(wall.estimated, 30);
    let cpu = contract.charge(Currency::CpuSeconds);
    assert_eq!(cpu.value, 8 * 30);
    assert_eq!(cpu.estimated, 8 * 30);

    let mut host = HostLedger::new(HostCapacity {
        host: "fixture-host".to_owned(),
        slots: vec![Slot {
            id: SlotId(1),
            qualified: true,
            cores: 8,
        }],
        aggregate: AggregateGrant {
            cores: 8,
            mem_bytes: 16 << 30,
            kernel_tasks: 4096,
            service_overhead_cores: 0,
        },
        authority: None,
    });
    let mut slots = RecordSlots::default();
    let job = JobRequest {
        job: JobId(1),
        root: l,
        slot: SlotId(1),
        share: share(8, 60),
    };
    let admitted = host
        .admit(&alloc, &mut slots, &job)
        .expect("freed lineage cores must allow a host job to admit");
    alloc
        .run_pool(&admitted.grant, 1, |_| {})
        .expect("admitted host job must run its worker cleanly");
    host.retire(&alloc, &mut slots, job.job);
    assert!(host.live().is_empty());
    assert_eq!(host.held_cores(), 0);
    assert!(alloc.grants(l).unwrap().is_empty());
}

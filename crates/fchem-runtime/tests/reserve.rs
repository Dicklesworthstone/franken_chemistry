//! BD-030.06: `RuntimeProfile` reservations through the one allocator (§42.2).
//!
//! Green proves the three §42.2 cases: a control capture is admitted while the general queue is full; opening the
//! reservations charges the profile's workers, blocking threads and control capacity to the lineage's contract (and
//! a profile whose workers exceed the lineage's cores is refused, charging nothing); and a capture's reservation is
//! released when its job retires. It does not prove asupersync's own queues honour these counts: the pools are this
//! crate's reservations, and the profile's effective settings are checked by BD-029's attestation.

mod common;

use std::time::Duration;

use common::Case;
use fchem_runtime::currency::allocator::{Allocator, Share};
use fchem_runtime::currency::{ClockPrecision, Currency, TaskClass};
use fchem_runtime::profile::reserve::ProfileReservations;
use fchem_runtime::profile::{
    BlockingAdmission, BlockingBounds, ReservationLimits, RuntimeProfile, Topology,
};
use fchem_runtime::{Envelope, LineageId, RULE_1_1, ResourceError};

fn opened(tag: &str, cores: u16) -> (Allocator, LineageId) {
    let alloc = Allocator::new();
    let l = LineageId(fs_blake3::hash_bytes(tag.as_bytes()));
    alloc.open_lineage(
        l,
        Envelope {
            cores,
            wall: Duration::from_secs(600),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    (alloc, l)
}

fn profile() -> RuntimeProfile {
    let mut p = RuntimeProfile::m0("reserve-test", 1);
    p.topology = Topology::MultiThread { workers: 4 };
    p.blocking = BlockingBounds {
        min_threads: 0,
        max_threads: 2,
        admission: BlockingAdmission::Bounded { max_queued: 2 },
        thread_stack_bytes: 0,
    };
    p.captures = ReservationLimits {
        captures: 2,
        bytes: 1 << 10,
    };
    p.control = ReservationLimits {
        captures: 1,
        bytes: 256,
    };
    p
}

#[test]
fn a_control_capture_is_admitted_when_the_general_queue_is_full() {
    let case = Case::new("BD-030.06", "envelope/reserve/control_when_full");
    let (alloc, l) = opened("control", 8);
    let r = ProfileReservations::open(&alloc, l, &profile());
    let Ok(r) = r else {
        case.check(false, "opened", format!("{r:?}"), None);
        unreachable!()
    };
    let a = r.capture(100);
    let b = r.capture(100);
    let full = r.capture(1);
    let control = r.control(64);
    case.check(
        a.is_ok() && b.is_ok() && full.is_err() && control.is_ok(),
        "the general pool full at 2, the control capture admitted",
        format!("{full:?} {control:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn the_profile_reservations_are_charged_in_the_contract() {
    let mut case = Case::new("BD-030.06", "envelope/reserve/charged");
    let (alloc, l) = opened("charged", 8);
    let r = ProfileReservations::open(&alloc, l, &profile());
    let c = alloc.contract(l);
    let ok = c.as_ref().is_ok_and(|c| {
        c.live_tasks(TaskClass::Execution) == 4
            && c.live_tasks(TaskClass::Blocking) == 2
            && c.live_tasks(TaskClass::Control) == 1
            && c.charge(Currency::Threads).value == 4
            && c.charge(Currency::KernelTasks).value == 7
            && c.charge(Currency::ChargedMemory).value == (1 << 10) + 256
    });
    case.check(
        r.is_ok() && ok,
        "4 execution workers, 2 blocking, 1 control task; 4 runnable threads; retained bytes reserved",
        format!("{:?}", c.map(|c| c.charges().to_json())),
        None,
    );
    if let Ok(r) = r {
        r.close();
    }
    let after = alloc.contract(l);
    case.check(
        after.as_ref().is_ok_and(|c| {
            c.live_tasks(TaskClass::Execution) == 0 && c.charge(Currency::KernelTasks).value == 7
        }),
        "closing returns the live counts; the peaks stay charged",
        format!("{:?}", after.as_ref().map(|c| c.charges().to_json())),
        None,
    );
    let (narrow, nl) = opened("narrow", 2);
    let refused = ProfileReservations::open(&narrow, nl, &profile());
    let untouched = narrow
        .contract(nl)
        .map(|c| c.charge(Currency::KernelTasks).value);
    case.check(
        matches!(
            refused,
            Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                ..
            })
        ) && untouched == Ok(0),
        "4 workers on a 2-core lineage refused, nothing charged",
        format!("{refused:?} {untouched:?}"),
        None,
    );
    if let Ok(c) = alloc.contract(l) {
        case.field("charges", c.charges().to_json());
    }
    case.pass(None);
}

#[test]
fn a_capture_reservation_is_released_when_its_job_retires() {
    let case = Case::new("BD-030.06", "envelope/reserve/release_on_retire");
    let (alloc, l) = opened("release", 8);
    let Ok(r) = ProfileReservations::open(&alloc, l, &profile()) else {
        unreachable!()
    };
    let job = r.capture(300);
    let held = r.general_held();
    drop(job);
    let after = r.general_held();
    case.check(
        held == (1, 300) && after == (0, 0),
        "(1, 300) held while the job lives, (0, 0) after it retires",
        format!("{held:?} -> {after:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn profiles_and_pools_share_the_live_runnable_limit_in_both_orders() {
    let (alloc, l) = opened("profiles-and-pools", 4);
    let full = profile();
    let pool = alloc
        .request(
            l,
            None,
            Share::of_envelope(RULE_1_1, ClockPrecision::SECOND),
        )
        .unwrap();
    let first = ProfileReservations::open(&alloc, l, &full).unwrap();
    let before = alloc.contract(l).unwrap();
    assert!(matches!(
        ProfileReservations::open(&alloc, l, &full),
        Err(ResourceError::OverGrant {
            currency: Currency::Threads,
            requested: 4,
            available: 0,
        })
    ));
    assert!(matches!(
        alloc.run_pool(&pool, 1, |_| panic!("overbooked worker ran")),
        Err(ResourceError::OverGrant {
            currency: Currency::Threads,
            requested: 1,
            available: 0,
        })
    ));
    assert_eq!(alloc.contract(l), Ok(before));
    let other = LineageId(fs_blake3::hash_bytes(b"independent-profile"));
    alloc.open_lineage(other, RULE_1_1, ClockPrecision::SECOND);
    ProfileReservations::open(&alloc, other, &full)
        .unwrap()
        .close();
    first.close();

    alloc
        .run_pool(&pool, 1, |_| {
            let before = alloc.contract(l).unwrap();
            assert!(matches!(
                ProfileReservations::open(&alloc, l, &full),
                Err(ResourceError::OverGrant {
                    currency: Currency::Threads,
                    requested: 4,
                    available: 3,
                })
            ));
            assert_eq!(alloc.contract(l), Ok(before));
            let mut smaller = profile();
            smaller.topology = Topology::MultiThread { workers: 3 };
            // The two blocking slots do not spend the three remaining runnable slots.
            ProfileReservations::open(&alloc, l, &smaller)
                .unwrap()
                .close();
        })
        .unwrap();
    let last = ProfileReservations::open(&alloc, l, &full).unwrap();
    drop(last);
    alloc.release(&pool);
    let contract = alloc.contract(l).unwrap();
    assert_eq!(contract.charge(Currency::Threads).value, 4);
    assert_eq!(contract.live_tasks(TaskClass::Execution), 0);
    assert_eq!(contract.live_tasks(TaskClass::Blocking), 0);
}

#[test]
fn profile_memory_is_bounded_across_live_pools_and_retiring_captures() {
    let alloc = Allocator::new();
    let l = LineageId(fs_blake3::hash_bytes(b"profile-memory"));
    let envelope = Envelope {
        mem_bytes: 128,
        cores: 4,
        wall: Duration::from_secs(600),
    };
    alloc.open_lineage(l, envelope, ClockPrecision::SECOND);
    let open = |general, control| {
        let mut p = profile();
        p.envelope = envelope;
        p.topology = Topology::MultiThread { workers: 1 };
        p.captures.bytes = general;
        p.control.bytes = control;
        assert!(p.validate_declared().is_ok());
        ProfileReservations::open(&alloc, l, &p)
    };
    let check_limit = |remaining: usize| {
        let before = alloc.contract(l).unwrap();
        assert_eq!(
            open(remaining - 9, 10).unwrap_err(),
            ResourceError::LineageExhausted {
                currency: Currency::ChargedMemory,
                requested: remaining as u64 + 1,
                remaining: remaining as u64,
            }
        );
        assert_eq!(alloc.contract(l), Ok(before));
        let exact = open(remaining - 10, 10).unwrap();
        assert_eq!(exact.capacity().retained_bytes, remaining as u64);
        assert_eq!(exact.general_held(), (0, 0));
        assert_eq!(exact.control_held(), (0, 0));
        let c = alloc.contract(l).unwrap();
        let mem = c.charge(Currency::ChargedMemory);
        assert_eq!(
            (mem.value, mem.estimated, mem.cap, mem.breach),
            (128, 128, Some(128), None)
        );
        exact.close();
    };

    check_limit(128);
    let first = open(60, 20).unwrap();
    check_limit(48);
    let larger = first.capture(25).unwrap();
    let smaller = first.capture(10).unwrap();
    let control = first.control(15).unwrap();
    first.close();

    // The closed profile returns all unused bytes. Each guard returns its
    // own bytes when it retires, even if another pool still has a guard.
    check_limit(78);
    drop(larger);
    check_limit(103);
    drop(smaller);
    check_limit(113);
    drop(control);
    check_limit(128);

    let after = alloc.contract(l).unwrap();
    assert_eq!(after.charge(Currency::ChargedMemory).value, 128);
    assert_eq!(after.charge(Currency::Threads).value, 2);
    assert_eq!(after.charge(Currency::KernelTasks).value, 8);
    assert_eq!(after.live_tasks(TaskClass::Execution), 0);
    assert_eq!(after.live_tasks(TaskClass::Blocking), 0);
    assert_eq!(after.live_tasks(TaskClass::Control), 0);

    let racing = open(60, 20).unwrap();
    let first_guard = racing.capture(25).unwrap();
    let second_guard = racing.capture(25).unwrap();
    let control_guard = racing.control(15).unwrap();
    std::thread::scope(|scope| {
        let drop_general = scope.spawn(move || drop(first_guard));
        let drop_control = scope.spawn(move || drop(control_guard));
        racing.close();
        drop(second_guard);
        drop_general.join().unwrap();
        drop_control.join().unwrap();
    });
    check_limit(128);
}

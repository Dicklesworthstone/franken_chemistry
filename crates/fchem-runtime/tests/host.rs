//! BD-602.04: `HostCapacity` and the atomic two-ledger admission (R6X review E17), on fixture records only.
//!
//! Green proves the four deterministic fixtures: two independent eight-core jobs fit a recorded sixteen-core host
//! with a capacity authority and two qualified disjoint slots; two fragments of one lineage posing as independent
//! jobs are refused; the same pair cannot coexist without the authority (ceiling ≤ 8 cores, zero unqualified
//! slots); and a scheduler that refuses after the allocator accepted leaves both ledgers unchanged. It does not prove
//! anything about a real host: the records are fixtures (the plan names no record file; BD-606/BD-601 own the
//! registries), and runner-slot matching is BD-075's.

mod common;

use std::time::Duration;

use common::Case;
use fchem_runtime::currency::ClockPrecision;
use fchem_runtime::currency::allocator::{Allocator, Share};
use fchem_runtime::host::{
    AggregateGrant, CapacityAuthority, HostCapacity, HostLedger, JobId, JobRequest, RecordSlots,
    Slot, SlotId, SlotLedger,
};
use fchem_runtime::{Currency, Envelope, LineageId, RULE_1_1, ResourceError};

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn eight() -> Share {
    Share {
        cores: 8,
        runnable_threads: 8,
        io_threads: 0,
        mem_bytes: 8 << 30,
        wall_ticks: 600,
    }
}

/// A sixteen-core host with two qualified eight-core slots and one unqualified one.
fn record(authority: bool) -> HostCapacity {
    HostCapacity {
        host: "fixture-host".to_owned(),
        slots: vec![
            Slot {
                id: SlotId(1),
                qualified: true,
                cores: 8,
            },
            Slot {
                id: SlotId(2),
                qualified: true,
                cores: 8,
            },
            Slot {
                id: SlotId(3),
                qualified: false,
                cores: 8,
            },
        ],
        aggregate: AggregateGrant {
            cores: 16,
            mem_bytes: 64 << 30,
            kernel_tasks: 4096,
            service_overhead_cores: 0,
        },
        authority: authority.then(|| CapacityAuthority {
            approved_by: "fixture operator".to_owned(),
            record: fs_blake3::hash_bytes(b"fixture capacity authority"),
        }),
    }
}

fn allocator(roots: &[LineageId]) -> Allocator {
    let alloc = Allocator::new();
    for r in roots {
        alloc.open_lineage(
            *r,
            Envelope {
                wall: Duration::from_secs(3600),
                ..RULE_1_1
            },
            ClockPrecision::SECOND,
        );
    }
    alloc
}

fn job(id: u64, root: LineageId, slot: u32) -> JobRequest {
    JobRequest {
        job: JobId(id),
        root,
        slot: SlotId(slot),
        share: eight(),
    }
}

/// A scheduler that refuses every claim.
struct Refusing;

impl SlotLedger for Refusing {
    fn claim(&mut self, slot: SlotId, _job: JobId) -> Result<(), String> {
        Err(format!("scheduler refuses slot {}", slot.0))
    }
    fn release(&mut self, _slot: SlotId, _job: JobId) {}
}

#[test]
fn live_job_ids_cannot_be_replaced_and_can_be_reused_after_retirement() {
    let case = Case::new("BD-602.04", "host/duplicate_job");
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    let alloc = allocator(&[a, b]);
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host
        .admit(&alloc, &mut slots, &job(1, a, 1))
        .expect("first");
    let before = alloc.contract(b);
    let duplicate = host.admit(&alloc, &mut slots, &job(1, b, 2));
    case.check(
        matches!(duplicate, Err(ResourceError::HostCapacityWithheld(_)))
            && host.live() == vec![first]
            && alloc.contract(b) == before
            && alloc.grants(b) == Ok(Vec::new()),
        "a second root cannot overwrite a live job or charge its own lineage",
        format!("{duplicate:?} {:?}", host.live()),
        None,
    );
    host.retire(&alloc, &mut slots, first.job);
    case.check(
        alloc.grants(a) == Ok(Vec::new())
            && host.admit(&alloc, &mut slots, &job(1, b, 2)).is_ok()
            && host.admit(&alloc, &mut slots, &job(2, a, 1)).is_ok(),
        "retirement releases the first grant, job id and both slots are usable",
        format!("{:?}", host.live()),
        None,
    );
    case.pass(None);
}

#[test]
fn aggregate_memory_and_kernel_tasks_include_all_live_grants() {
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    for (stage, bytes, tasks, second_bytes) in [
        ("host/memory", (16_u64 << 30) - 1, 18, 8_u64 << 30),
        ("host/tasks", 16 << 30, 17, 8 << 30),
        ("host/memory_overflow", u64::MAX, 18, u64::MAX),
    ] {
        let case = Case::new("BD-602.04", stage);
        let alloc = allocator(&[a, b]);
        let mut capacity = record(true);
        capacity.aggregate.mem_bytes = bytes;
        capacity.aggregate.kernel_tasks = tasks;
        let mut host = HostLedger::new(capacity);
        let mut slots = RecordSlots::default();
        let mut one = job(1, a, 1);
        one.share.io_threads = 1;
        let first = host.admit(&alloc, &mut slots, &one).expect("first");
        let mut two = job(2, b, 2);
        two.share.io_threads = 1;
        two.share.mem_bytes = second_bytes;
        let before = alloc.contract(b);
        let second = host.admit(&alloc, &mut slots, &two);
        case.check(
            matches!(second, Err(ResourceError::HostCapacityWithheld(_)))
                && host.live() == vec![first]
                && alloc.contract(b) == before
                && alloc.grants(b) == Ok(Vec::new()),
            "insufficient aggregate capacity leaves both ledgers unchanged",
            format!("{second:?} {:?}", host.live()),
            None,
        );
        // A request which now fits must find the second slot free.
        two.share.mem_bytes = (bytes - one.share.mem_bytes).min(8 << 30);
        if tasks == 17 {
            two.share.io_threads = 0;
        }
        let retry = host.admit(&alloc, &mut slots, &two);
        case.check(
            retry.is_ok() && host.held_cores() == 16,
            "the same job fits at the aggregate boundary",
            format!("{retry:?}"),
            None,
        );
        case.pass(None);
    }
}

#[test]
fn two_independent_eight_core_jobs_fit_a_recorded_sixteen_core_host() {
    let case = Case::new("BD-602.04", "host/two_independent");
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    let alloc = allocator(&[a, b]);
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host.admit(&alloc, &mut slots, &job(1, a, 1));
    let second = host.admit(&alloc, &mut slots, &job(2, b, 2));
    case.check(
        first.is_ok() && second.is_ok() && host.held_cores() == 16,
        "both admitted on disjoint qualified slots: 16 cores held",
        format!("{first:?} {second:?}"),
        None,
    );
    let third = host.admit(&alloc, &mut slots, &job(3, lineage("root-c"), 3));
    case.check(
        matches!(third, Err(ResourceError::HostCapacityWithheld(_))),
        "the unqualified slot is never used",
        format!("{third:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn two_fragments_of_one_lineage_as_independent_jobs_are_refused() {
    let case = Case::new("BD-602.04", "host/false_independence");
    let root = lineage("one-root");
    let alloc = allocator(&[root]);
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host.admit(&alloc, &mut slots, &job(1, root, 1));
    let second = host.admit(&alloc, &mut slots, &job(2, root, 2));
    case.check(
        first.is_ok() && matches!(second, Err(ResourceError::FalseIndependence { .. })),
        "the second fragment of the same root is refused, whatever its job id",
        format!("{first:?} {second:?}"),
        None,
    );
    case.check(
        host.live().len() == 1 && alloc.grants(root).map(|g| g.len()) == Ok(1),
        "one job, one grant",
        format!("{:?}", host.live()),
        None,
    );
    case.pass(None);
}

#[test]
fn the_same_pair_cannot_coexist_without_the_capacity_authority() {
    let case = Case::new("BD-602.04", "host/no_authority");
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    let alloc = allocator(&[a, b]);
    let mut host = HostLedger::new(record(false));
    let mut slots = RecordSlots::default();
    let first = host.admit(&alloc, &mut slots, &job(1, a, 1));
    let second = host.admit(&alloc, &mut slots, &job(2, b, 2));
    case.check(
        host.capacity().ceiling_cores() == 8
            && first.is_ok()
            && matches!(second, Err(ResourceError::HostCapacityWithheld(_))),
        "ceiling 8 cores without authority: the second job is withheld",
        format!("{first:?} {second:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_failed_allocator_scheduler_join_leaves_both_ledgers_unchanged() {
    let case = Case::new("BD-602.04", "host/failed_join");
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    let alloc = allocator(&[a, b]);
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host.admit(&alloc, &mut slots, &job(1, a, 1));
    let grants_before = (alloc.grants(a), alloc.grants(b));
    let live_before = host.live();
    let contract_before = alloc.contract(b);
    let mut refusing = Refusing;
    let second = host.admit(&alloc, &mut refusing, &job(2, b, 2));
    case.check(
        first.is_ok() && matches!(second, Err(ResourceError::SchedulerJoinFailed(_))),
        "the scheduler's refusal withholds the second job",
        format!("{second:?}"),
        None,
    );
    case.check(
        (alloc.grants(a), alloc.grants(b)) == grants_before
            && host.live() == live_before
            && alloc.contract(b) == contract_before,
        "allocator grants, the lineage contract and the host ledger unchanged",
        format!("{:?} {:?}", alloc.grants(b), host.live()),
        None,
    );
    let retry = host.admit(&alloc, &mut slots, &job(2, b, 2));
    case.check(
        retry.is_ok(),
        "the same job admits once the scheduler agrees",
        format!("{retry:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn host_grants_resist_public_release_and_wrong_allocator_retirement() {
    let case = Case::new("BD-602.04", "host/owned_grant");
    let root = lineage("root-a");
    let alloc = allocator(&[root]);
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host
        .admit(&alloc, &mut slots, &job(1, root, 1))
        .expect("first");
    let one_core = Share {
        cores: 1,
        runnable_threads: 1,
        ..eight()
    };

    // Premature public release of the visible host grant must keep capacity blocked.
    alloc.release(&first.grant);
    let extra = alloc.request(root, None, one_core);
    case.check(
        alloc.grants(root) == Ok(vec![first.grant])
            && host.live() == vec![first]
            && matches!(
                extra,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 1,
                    available: 0,
                })
            ),
        "public release of a host grant leaves both ledgers intact and blocks new cores",
        format!("{:?} {extra:?} {:?}", alloc.grants(root), host.live()),
        None,
    );

    // Retiring against a different allocator with an equal GrantId must release neither
    // ledger nor the scheduler slot.
    let other_alloc = allocator(&[root]);
    let mut other_host = HostLedger::new(record(true));
    let mut other_slots = RecordSlots::default();
    let other = other_host
        .admit(&other_alloc, &mut other_slots, &job(1, root, 1))
        .expect("other");
    host.retire(&other_alloc, &mut slots, first.job);
    let slot_busy = slots.claim(first.slot, JobId(99));
    let still_blocked = alloc.request(root, None, one_core);
    case.check(
        other.grant.id == first.grant.id
            && alloc.grants(root) == Ok(vec![first.grant])
            && other_alloc.grants(root) == Ok(vec![other.grant])
            && host.live() == vec![first]
            && other_host.live() == vec![other]
            && slot_busy.is_err()
            && matches!(
                still_blocked,
                Err(ResourceError::OverGrant {
                    currency: Currency::CpuEntitlement,
                    requested: 1,
                    available: 0,
                })
            ),
        "wrong-allocator retire with an equal grant id releases neither ledger nor scheduler",
        format!(
            "{:?} {:?} {:?} {slot_busy:?} {still_blocked:?}",
            alloc.grants(root),
            other_alloc.grants(root),
            host.live()
        ),
        None,
    );

    // Retiring with the owning allocator restores both allocation and scheduler slot reuse.
    host.retire(&alloc, &mut slots, first.job);
    let grants_after_retire = alloc.grants(root);
    let live_after_retire = host.live();
    let direct = alloc.request(root, None, eight());
    let direct_ok = direct.as_ref().is_ok_and(|g| {
        alloc.release(g);
        alloc.grants(root) == Ok(Vec::new())
    });
    let reused = host.admit(&alloc, &mut slots, &job(1, root, 1));
    other_host.retire(&other_alloc, &mut other_slots, other.job);
    case.check(
        grants_after_retire == Ok(Vec::new())
            && live_after_retire.is_empty()
            && direct_ok
            && reused.is_ok()
            && host.held_cores() == 8
            && other_alloc.grants(root) == Ok(Vec::new()),
        "correct retire frees the grant and slot for subsequent allocation and reuse",
        format!(
            "{grants_after_retire:?} {live_after_retire:?} {direct:?} {reused:?} {:?}",
            other_alloc.grants(root)
        ),
        None,
    );
    case.pass(None);
}

#[test]
fn host_retirement_waits_for_active_worker_and_child_pool_to_join() {
    let case = Case::new("BD-602.04", "host/busy_retire");
    let root = lineage("root-a");
    let alloc = allocator(&[root]);
    let one_core = Share {
        cores: 1,
        runnable_threads: 1,
        ..eight()
    };
    let mut host = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();
    let first = host
        .admit(&alloc, &mut slots, &job(1, root, 1))
        .expect("first");
    let child = alloc
        .request(root, Some(first.grant.id), one_core)
        .expect("1-core child");

    // Retiring while either a direct worker or a child pool is active must keep host.live,
    // the scheduler slot, and both allocator grants intact.
    let state = std::sync::Mutex::new((host, slots));
    for (label, active) in [("direct", first.grant), ("child", child)] {
        let observed = std::sync::Mutex::new(None);
        let ran = alloc.run_pool(&active, 1, |_| {
            let mut guard = state.lock().expect("state lock");
            let (host, slots) = &mut *guard;
            host.retire(&alloc, slots, first.job);
            let live = host.live();
            let slot_busy = slots.claim(first.slot, JobId(99));
            let grants = alloc.grants(root);
            let extra = alloc.request(root, None, one_core);
            *observed.lock().expect("observed lock") = Some((live, slot_busy, grants, extra));
        });
        let (live, slot_busy, grants, extra) = observed
            .into_inner()
            .expect("observed inner")
            .expect("worker ran");
        case.check(
            ran.is_ok()
                && live == vec![first]
                && slot_busy.is_err()
                && grants == Ok(vec![first.grant, child])
                && matches!(
                    extra,
                    Err(ResourceError::OverGrant {
                        currency: Currency::CpuEntitlement,
                        requested: 1,
                        available: 0,
                    })
                ),
            format!("retire during active {label} worker keeps host, slot, and grants live"),
            format!("{ran:?} {live:?} {slot_busy:?} {grants:?} {extra:?}"),
            None,
        );
    }

    // After the worker joins, an explicit retry retires the job, its child grant, and slot.
    let (mut host, mut slots) = state.into_inner().expect("state inner");
    host.retire(&alloc, &mut slots, first.job);
    let live_after_retire = host.live();
    let grants_after_retire = alloc.grants(root);
    let reused = host.admit(&alloc, &mut slots, &job(1, root, 1));
    case.check(
        live_after_retire.is_empty()
            && grants_after_retire == Ok(Vec::new())
            && reused.is_ok()
            && host.live().len() == 1
            && alloc.grants(root).map(|g| g.len()) == Ok(1),
        "explicit retry after join retires the job and allows slot and grant reuse",
        format!("{live_after_retire:?} {grants_after_retire:?} {reused:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn duplicate_slot_ids_refuse_admission_without_mutating_ledgers() {
    let qualified = record(true).slots[0];
    let conflicting = Slot {
        qualified: false,
        cores: 2,
        ..qualified
    };
    for pair in [
        [qualified, conflicting],
        [conflicting, qualified],
        [qualified; 2],
    ] {
        let root = lineage("duplicate-slot");
        let alloc = allocator(&[root]);
        let mut capacity = record(true);
        capacity.slots = vec![pair[0], pair[1], capacity.slots[1]];
        let mut host = HostLedger::new(capacity);
        let mut slots = RecordSlots::default();
        let before = alloc.contract(root);

        assert!(matches!(
            host.admit(&alloc, &mut slots, &job(1, root, 1)),
            Err(ResourceError::HostCapacityWithheld(_))
        ));
        assert!(host.live().is_empty());
        assert_eq!(alloc.grants(root), Ok(Vec::new()));
        assert_eq!(alloc.contract(root), before);
        slots.claim(SlotId(1), JobId(99)).unwrap();
        slots.release(SlotId(1), JobId(99));

        let adm = host.admit(&alloc, &mut slots, &job(2, root, 2)).unwrap();
        assert_eq!(host.live(), vec![adm]);
        assert_eq!(alloc.grants(root), Ok(vec![adm.grant]));
        host.retire(&alloc, &mut slots, adm.job);
        assert!(host.live().is_empty());
        assert_eq!(alloc.grants(root), Ok(Vec::new()));
    }
}

#[test]
fn record_slots_refuses_one_live_job_id_on_a_second_slot_without_releasing_the_first() {
    let (a, b) = (lineage("root-a"), lineage("root-b"));
    let alloc = allocator(&[a, b]);
    let mut host1 = HostLedger::new(record(true));
    let mut host2 = HostLedger::new(record(true));
    let mut slots = RecordSlots::default();

    let first = host1.admit(&alloc, &mut slots, &job(1, a, 1)).unwrap();
    let grants_a_before = alloc.grants(a);
    let contract_b_before = alloc.contract(b);
    let duplicate = host2.admit(&alloc, &mut slots, &job(1, b, 2));
    assert!(matches!(
        duplicate,
        Err(ResourceError::SchedulerJoinFailed(_))
    ));
    assert_eq!(host1.live(), vec![first]);
    assert_eq!(alloc.grants(a), grants_a_before);
    assert!(slots.claim(SlotId(1), JobId(99)).is_err());
    assert!(host2.live().is_empty());
    assert_eq!(alloc.grants(b), Ok(Vec::new()));
    assert_eq!(alloc.contract(b), contract_b_before);

    let second = host2.admit(&alloc, &mut slots, &job(2, b, 2)).unwrap();
    host1.retire(&alloc, &mut slots, first.job);
    host2.retire(&alloc, &mut slots, second.job);
    let reused = host2.admit(&alloc, &mut slots, &job(1, b, 2)).unwrap();
    host2.retire(&alloc, &mut slots, reused.job);
    assert!(host1.live().is_empty() && host2.live().is_empty());
    assert_eq!(alloc.grants(a), Ok(Vec::new()));
    assert_eq!(alloc.grants(b), Ok(Vec::new()));
}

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
use fchem_runtime::{Envelope, LineageId, RULE_1_1, ResourceError};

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

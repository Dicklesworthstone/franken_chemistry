//! BD-602.07: G-SUB-101's arms, both ways (one definition of each currency).
//!
//! - Accounting: five planted mutants of the wall charge (zero, sum-of-walls, double-count, dropped-last,
//!   restart-gap) must each be killed by the gate, which compares a charging function with the independent
//!   clock-tick oracle over the §46.7 worked fixture and 500 seeded interval sets; the honest control is the real
//!   `ResourceContract` (exact union, summed CPU), which must agree on every set.
//! - Threads: 9 runnable threads on an 8-core grant must be refused; 32 logical partitions on ≤ 8 threads and nested
//!   reservations must pass.
//! - Host capacity: two fragments of one lineage as "independent" jobs must be refused, and the same pair cannot
//!   coexist without the capacity authority; two independent eight-core jobs fit a recorded sixteen-core host.
//!
//! Green proves the gate kills these mutants and plants on these fixtures; it does not prove the absence of other
//! accounting defects, and nothing here is OS enforcement. The registry `gate_evidence` record waits on BD-063.

mod common;

use std::time::Duration;

use common::intervals::{Entry, charged, contract_for, generate, oracle, worked_entries};
use common::{Case, SplitMix64, master_seed};
use fchem_runtime::currency::accounting::{Interval, WallBasis, union_measure};
use fchem_runtime::currency::allocator::{Allocator, Share};
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::host::{
    AggregateGrant, CapacityAuthority, HostCapacity, HostLedger, JobId, JobRequest, RecordSlots,
    Slot, SlotId,
};
use fchem_runtime::{Envelope, LineageId, RULE_1_1, ResourceError};

const SETS: u64 = 500;

/// A wall-charging function: entries in, charged ticks out.
type Charger = fn(&[Entry]) -> u64;

fn honest(entries: &[Entry]) -> u64 {
    charged(&contract_for(entries, "g-sub-101")).wall
}

fn mutant_zero(_: &[Entry]) -> u64 {
    0
}

fn mutant_sum_of_walls(entries: &[Entry]) -> u64 {
    entries.iter().map(|e| e.interval.len()).sum()
}

fn mutant_double_count(entries: &[Entry]) -> u64 {
    // Observed and estimated unions added without deduplicating their overlap.
    let part = |observed: bool| {
        union_measure(
            entries
                .iter()
                .filter(|e| (e.basis == WallBasis::Observed) == observed)
                .map(|e| e.interval),
        )
    };
    part(true) + part(false)
}

fn mutant_dropped_last(entries: &[Entry]) -> u64 {
    let n = entries.len().saturating_sub(1);
    union_measure(entries[..n].iter().map(|e| e.interval))
}

fn mutant_restart_gap(entries: &[Entry]) -> u64 {
    union_measure(
        entries
            .iter()
            .filter(|e| e.basis != WallBasis::RestartGap)
            .map(|e| e.interval),
    )
}

/// The gate: `Ok` when `charge` agrees with the oracle on the worked fixture (with and without its unresolved
/// reservation) and on every seeded set; `Err` names the first disagreement.
fn accounting_gate(charge: Charger, master: u64) -> Result<(), String> {
    let mut worked = worked_entries();
    let mut cases: Vec<(u64, Vec<Entry>)> = vec![(0, worked.clone())];
    worked.push(Entry {
        interval: Interval::new(9, 12),
        basis: WallBasis::Unresolved,
        cpu: None,
        cores: 1,
    });
    cases.push((0, worked));
    // Two fixed shapes so no kill depends on the draw: an unresolved reservation overlapping an observed attempt,
    // and attempt / restart gap / attempt.
    let entry = |s, e, basis| Entry {
        interval: Interval::new(s, e),
        basis,
        cpu: None,
        cores: 1,
    };
    cases.push((
        0,
        vec![
            entry(0, 4, WallBasis::Observed),
            entry(2, 6, WallBasis::Unresolved),
        ],
    ));
    cases.push((
        0,
        vec![
            entry(0, 5, WallBasis::Observed),
            entry(5, 8, WallBasis::RestartGap),
            entry(8, 10, WallBasis::Observed),
        ],
    ));
    let mut seeds = SplitMix64::new(master);
    for _ in 0..SETS {
        let set = generate(seeds.next_u64());
        cases.push((set.seed, set.entries));
    }
    for (seed, entries) in &cases {
        let (got, want) = (charge(entries), oracle(entries).wall);
        if got != want {
            return Err(format!(
                "seed {seed}: charged {got}, oracle {want}, intervals {entries:?}"
            ));
        }
    }
    Ok(())
}

#[test]
fn g_sub_101_planted_accounting_mutants_are_killed() {
    let master = master_seed(0x6020_7101);
    let case = Case::new("BD-602.07", "G-SUB-101/accounting/planted").seed(master);
    let mutants: [(&str, Charger); 5] = [
        ("zero", mutant_zero),
        ("sum-of-walls", mutant_sum_of_walls),
        ("double-count", mutant_double_count),
        ("dropped-last", mutant_dropped_last),
        ("restart-gap", mutant_restart_gap),
    ];
    for (name, m) in mutants {
        let verdict = accounting_gate(m, master);
        case.check(
            verdict.is_err(),
            format!("mutant {name} killed"),
            format!("mutant {name} survived"),
            None,
        );
    }
    case.pass(None);
}

#[test]
fn null_variants_charge_is_independent_of_record_order() {
    // The worked example with the unresolved reservation from accounting_gate.
    let mut entries = worked_entries();
    entries.push(Entry {
        interval: Interval::new(9, 12),
        basis: WallBasis::Unresolved,
        cpu: None,
        cores: 1,
    });
    let want = oracle(&entries);
    common::null::check("G-SUB-101", 1024, |rank| {
        let mut order = entries.clone();
        common::null::permute(&mut order, rank);
        (
            charged(&contract_for(&order, "record-order")) == want,
            mutant_dropped_last(&order) != want.wall,
        )
    });
}

#[test]
fn g_sub_101_honest_union_and_sum_match_the_tick_oracle() {
    let master = master_seed(0x6020_7101);
    let case = Case::new("BD-602.07", "G-SUB-101/accounting/honest").seed(master);
    let verdict = accounting_gate(honest, master);
    case.check(
        verdict.is_ok(),
        "the exact union passes",
        format!("{verdict:?}"),
        None,
    );
    let mut seeds = SplitMix64::new(master);
    for _ in 0..SETS {
        let set = generate(seeds.next_u64());
        let (got, want) = (
            charged(&contract_for(&set.entries, "cpu")),
            oracle(&set.entries),
        );
        case.check(
            got.cpu == want.cpu && got.cpu_estimated == want.cpu_estimated,
            format!("CPU summed: {want:?}"),
            format!("seed {} {got:?}", set.seed),
            None,
        );
    }
    case.pass(None);
}

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn opened(roots: &[LineageId]) -> Allocator {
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

fn cores(n: u16, runnable: u16) -> Share {
    Share {
        cores: n,
        runnable_threads: runnable,
        io_threads: 0,
        mem_bytes: 1 << 30,
        wall_ticks: 60,
    }
}

#[test]
fn g_sub_101_planted_nine_runnable_threads_on_an_8_core_grant_are_refused() {
    let case = Case::new("BD-602.07", "G-SUB-101/threads/planted");
    let l = lineage("threads-planted");
    let alloc = opened(&[l]);
    let nine = alloc.request(l, None, cores(8, 9));
    case.check(
        matches!(
            nine,
            Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: 9,
                ..
            })
        ),
        "refused",
        format!("plant not stopped: {nine:?}"),
        None,
    );
    let Ok(grant) = alloc.request(l, None, cores(8, 8)) else {
        unreachable!()
    };
    let pool = alloc.run_pool(&grant, 9, |_| {});
    case.check(
        pool.is_err(),
        "a 9-thread pool on the grant refused",
        format!("plant not stopped: {pool:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_101_honest_32_partitions_on_8_threads_and_nested_reservations_pass() {
    let case = Case::new("BD-602.07", "G-SUB-101/threads/honest");
    let l = lineage("threads-honest");
    let alloc = opened(&[l]);
    let grant = alloc.request(l, None, cores(8, 8));
    let Ok(grant) = grant else {
        case.check(false, "an 8-core grant", format!("{grant:?}"), None);
        unreachable!()
    };
    let map = alloc.map_partitions(&grant, 32);
    let pool = alloc.run_pool(&grant, 8, |_| {});
    let nested = alloc.request(l, Some(grant.id), cores(4, 4));
    case.check(
        map.as_ref()
            .is_ok_and(|m| m.threads() == 8 && m.partitions() == 32)
            && pool.is_ok()
            && nested.as_ref().is_ok_and(|g| g.share.cores == 4),
        "32 partitions on 8 threads, an 8-thread pool and a nested 4-core grant pass",
        format!("{map:?} {pool:?} {nested:?}"),
        None,
    );
    case.pass(None);
}

fn host(authority: bool) -> HostLedger {
    HostLedger::new(HostCapacity {
        host: "fixture-host".to_owned(),
        slots: (1..=2)
            .map(|i| Slot {
                id: SlotId(i),
                qualified: true,
                cores: 8,
            })
            .collect(),
        aggregate: AggregateGrant {
            cores: 16,
            mem_bytes: 64 << 30,
            kernel_tasks: 4096,
            service_overhead_cores: 0,
        },
        authority: authority.then(|| CapacityAuthority {
            approved_by: "fixture operator".to_owned(),
            record: fs_blake3::hash_bytes(b"fixture authority"),
        }),
    })
}

fn job(id: u64, root: LineageId, slot: u32) -> JobRequest {
    JobRequest {
        job: JobId(id),
        root,
        slot: SlotId(slot),
        share: cores(8, 8),
    }
}

#[test]
fn g_sub_101_planted_fragments_of_one_lineage_and_the_unauthorized_pair_are_refused() {
    let case = Case::new("BD-602.07", "G-SUB-101/host-capacity/planted");
    let root = lineage("fragments");
    let alloc = opened(&[root]);
    let (mut h, mut s) = (host(true), RecordSlots::default());
    let _ = h.admit(&alloc, &mut s, &job(1, root, 1));
    let fragment = h.admit(&alloc, &mut s, &job(2, root, 2));
    case.check(
        matches!(fragment, Err(ResourceError::FalseIndependence { .. })),
        "the second fragment refused",
        format!("plant not stopped: {fragment:?}"),
        None,
    );
    let (a, b) = (lineage("pair-a"), lineage("pair-b"));
    let alloc = opened(&[a, b]);
    let (mut h, mut s) = (host(false), RecordSlots::default());
    let _ = h.admit(&alloc, &mut s, &job(1, a, 1));
    let second = h.admit(&alloc, &mut s, &job(2, b, 2));
    case.check(
        matches!(second, Err(ResourceError::HostCapacityWithheld(_))),
        "the pair cannot coexist without the authority",
        format!("plant not stopped: {second:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_101_honest_two_independent_eight_core_jobs_fit_a_sixteen_core_host() {
    let case = Case::new("BD-602.07", "G-SUB-101/host-capacity/honest");
    let (a, b) = (lineage("pair-a"), lineage("pair-b"));
    let alloc = opened(&[a, b]);
    let (mut h, mut s) = (host(true), RecordSlots::default());
    let first = h.admit(&alloc, &mut s, &job(1, a, 1));
    let second = h.admit(&alloc, &mut s, &job(2, b, 2));
    case.check(
        first.is_ok() && second.is_ok() && h.held_cores() == 16,
        "both admitted",
        format!("{first:?} {second:?}"),
        None,
    );
    case.pass(None);
}

//! BD-602.01: `ResourceContract` and the eleven §46.7 currencies, each charged separately.
//!
//! Green proves, per currency, that the contract's charge equals a figure recomputed here from the same inputs
//! (wall as the union, CPU as the sum, entitlement capped at 8, bandwidth metered apart, runnable threads under the
//! grant, 32 partitions on ≤ 8 threads, processes with their enforcement status, kernel tasks by class, charged
//! memory as the group peak, storage summed, campaign budget spent by every event), and that charging one currency
//! leaves the other ten unchanged. It does not prove enforcement by the OS: every figure is in-process accounting,
//! no cgroup `cpu.stat` or `ps` sample is read, and a `macos-dev` or `/proc/self` figure is a diagnostic only.

mod common;

use common::Case;
use fchem_runtime::currency::accounting::{CpuSample, Interval, WallBasis};
use fchem_runtime::currency::{
    CampaignEvent, ClockPrecision, Currency, Enforcement, ResourceContract, Source, StorageSink,
    TaskClass, map_partitions,
};
use fchem_runtime::{Envelope, LineageId, RULE_1_1, ResourceError};

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn contract() -> ResourceContract {
    ResourceContract::new(lineage("currency-unit"), RULE_1_1, ClockPrecision::SECOND)
}

fn case(stage: &str) -> Case {
    Case::new("BD-602.01", format!("currency/{stage}"))
}

fn finish(mut case: Case, c: &ResourceContract) {
    case.field("contract", c.to_json());
    case.field("charges", c.charges().to_json());
    case.pass(None);
}

/// Every currency other than `changed` has the same charge in `a` and `b`.
fn others_unchanged(a: &ResourceContract, b: &ResourceContract, changed: Currency) -> bool {
    Currency::ALL
        .iter()
        .filter(|c| **c != changed)
        .all(|c| a.charge(*c) == b.charge(*c))
}

#[test]
fn the_eleven_currencies_have_distinct_names_and_units() {
    let case = case("names");
    let names: std::collections::BTreeSet<&str> = Currency::ALL.iter().map(|c| c.name()).collect();
    case.check(
        names.len() == 11,
        "11 distinct names",
        format!("{names:?}"),
        None,
    );
    case.check(
        Currency::ALL.iter().all(|c| !c.unit().is_empty()),
        "every currency has a unit",
        format!("{:?}", Currency::ALL.map(Currency::unit)),
        None,
    );
    let c = contract();
    let charges = c.charges();
    case.check(
        Currency::ALL
            .iter()
            .all(|cur| charges.get(*cur).currency == *cur),
        "the charge record carries all eleven",
        charges.to_json(),
        None,
    );
    finish(case, &c);
}

#[test]
fn elapsed_wall_is_the_measure_of_the_union_of_intervals() {
    let case = case("wall_union");
    let before = contract();
    let mut c = before.clone();
    for (s, e) in [(0, 4), (2, 6), (3, 4)] {
        c.record_wall(Interval::new(s, e), WallBasis::Observed);
    }
    let wall = c.charge(Currency::ElapsedWall);
    // Recomputed: [0,4) ∪ [2,6) ∪ [3,4) = [0,6) = 6 ticks; the naive sum would be 4 + 4 + 1 = 9.
    case.check(
        wall.value == 6 && wall.estimated == 0,
        "6 s, none estimated",
        format!("{wall:?}"),
        None,
    );
    case.check(
        others_unchanged(&before, &c, Currency::ElapsedWall),
        "the other ten unchanged",
        c.charges().to_json(),
        None,
    );
    finish(case, &c);
}

#[test]
fn cpu_seconds_are_user_plus_system_summed_over_every_process() {
    let case = case("cpu_sum");
    let before = contract();
    let mut c = before.clone();
    let samples = [(0, 3, 1), (1, 5, 2), (2, 0, 4)];
    for (p, u, s) in samples {
        c.observe_cpu(CpuSample {
            process: p,
            user: u,
            system: s,
            source: Source::LinuxProcSelf,
        });
    }
    let cpu = c.charge(Currency::CpuSeconds);
    let expected: u64 = samples.iter().map(|(_, u, s)| u + s).sum();
    case.check(
        cpu.value == expected,
        format!("{expected} CPU-s"),
        format!("{cpu:?}"),
        None,
    );
    case.check(
        cpu.source == Source::LinuxProcSelf && cpu.source.is_diagnostic(),
        "a /proc/self figure is tagged diagnostic",
        format!("{cpu:?}"),
        None,
    );
    let mut dev = before.clone();
    dev.observe_cpu(CpuSample {
        process: 0,
        user: 1,
        system: 0,
        source: Source::MacosDevPs,
    });
    case.check(
        dev.charge(Currency::CpuSeconds).source.is_diagnostic(),
        "a macos-dev ps sample is diagnostic",
        format!("{:?}", dev.charge(Currency::CpuSeconds)),
        None,
    );
    case.check(
        others_unchanged(&before, &c, Currency::CpuSeconds),
        "the other ten unchanged",
        c.charges().to_json(),
        None,
    );
    finish(case, &c);
}

#[test]
fn cpu_entitlement_is_the_simultaneous_peak_capped_at_8() {
    let case = case("entitlement");
    let mut c = contract();
    let ok = c.acquire_cores(5).and_then(|()| c.acquire_cores(3));
    case.check(ok.is_ok(), "5 + 3 cores admitted", format!("{ok:?}"), None);
    let over = c.acquire_cores(1);
    case.check(
        matches!(
            over,
            Err(ResourceError::OverGrant {
                currency: Currency::CpuEntitlement,
                ..
            })
        ),
        "a ninth core refused",
        format!("{over:?}"),
        None,
    );
    c.release_cores(3);
    let _ = c.acquire_cores(2);
    let e = c.charge(Currency::CpuEntitlement);
    case.check(
        e.value == 8 && e.cap == Some(8) && e.breach.is_none(),
        "peak 8, cap 8",
        format!("{e:?}"),
        None,
    );
    let narrow = ResourceContract::new(
        lineage("narrow"),
        Envelope {
            cores: 4,
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    case.check(
        narrow.charge(Currency::CpuEntitlement).cap == Some(4),
        "a 4-core envelope caps at 4",
        format!("{:?}", narrow.charge(Currency::CpuEntitlement)),
        None,
    );
    let wide = ResourceContract::new(
        lineage("wide"),
        Envelope {
            cores: 64,
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
    case.check(
        wide.caps().cores == 8,
        "a 64-core envelope is met with RULE 1.1 to 8",
        format!("{:?}", wide.caps()),
        None,
    );
    finish(case, &c);
}

#[test]
fn cpu_bandwidth_is_metered_apart_from_entitlement() {
    let case = case("bandwidth");
    let before = contract();
    let mut c = before.clone();
    c.meter_bandwidth(200, 100);
    c.meter_bandwidth(500, 100);
    c.meter_bandwidth(300, 50);
    let b = c.charge(Currency::CpuBandwidth);
    // Recomputed: the largest quota per period is 300/50 = 6 cores-equivalent, above 500/100 = 5.
    case.check(
        b.value == 300 && b.period_ticks == Some(50),
        "300 per 50-tick period",
        format!("{b:?}"),
        None,
    );
    case.check(
        others_unchanged(&before, &c, Currency::CpuBandwidth),
        "entitlement and the rest unchanged by a quota",
        c.charges().to_json(),
        None,
    );
    let refused = c.acquire_cores(9);
    case.check(
        refused.is_err(),
        "a quota never substitutes for the instantaneous bound",
        format!("{refused:?}"),
        None,
    );
    finish(case, &c);
}

#[test]
fn runnable_threads_are_counted_and_bounded_by_the_grant() {
    let case = case("threads");
    let before = contract();
    let mut c = before.clone();
    let ok = c.acquire_threads(8, 4, 8);
    case.check(
        ok.is_ok(),
        "8 runnable + 4 I/O-blocked on 8 cores",
        format!("{ok:?}"),
        None,
    );
    let nine = c.acquire_threads(9, 0, 8);
    case.check(
        matches!(
            nine,
            Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: 9,
                ..
            })
        ),
        "9 runnable on 8 cores refused",
        format!("{nine:?}"),
        None,
    );
    let t = c.charge(Currency::Threads);
    case.check(
        t.value == 8 && t.cap == Some(8),
        "peak 8",
        format!("{t:?}"),
        None,
    );
    case.check(
        others_unchanged(&before, &c, Currency::Threads),
        "the other ten unchanged",
        c.charges().to_json(),
        None,
    );
    finish(case, &c);
}

#[test]
fn thirty_two_partitions_map_onto_at_most_8_threads() {
    let case = case("partitions");
    let before = contract();
    let mut c = before.clone();
    let map = map_partitions(32, 8);
    let Ok(map) = map else {
        case.check(false, "a map", format!("{map:?}"), None);
        unreachable!()
    };
    case.check(
        map.threads() == 8 && map.partitions() == 32 && map.assignment.iter().all(|t| t.len() == 4),
        "32 partitions, 4 per thread on 8 threads",
        format!("{map:?}"),
        None,
    );
    let mut seen: Vec<u32> = map.assignment.concat();
    seen.sort_unstable();
    case.check(
        seen == (0..32).collect::<Vec<_>>(),
        "each partition exactly once",
        format!("{seen:?}"),
        None,
    );
    c.record_partitions(&map);
    let p = c.charge(Currency::LogicalPartitions);
    case.check(
        p.value == 32,
        "32 partitions charged",
        format!("{p:?}"),
        None,
    );
    case.check(
        c.charge(Currency::CpuEntitlement).value == 0
            && others_unchanged(&before, &c, Currency::LogicalPartitions),
        "partitions are not cores",
        c.charges().to_json(),
        None,
    );
    let nine = map_partitions(32, 9);
    case.check(
        nine.is_err(),
        "9 threads refused",
        format!("{nine:?}"),
        None,
    );
    finish(case, &c);
}

#[test]
fn processes_are_counted_with_their_enforcement_status() {
    let case = case("processes");
    let mut c = contract();
    case.check(
        c.charge(Currency::Processes).enforcement == Enforcement::NotEnforced,
        "not-enforced until a mechanism is declared",
        format!("{:?}", c.charge(Currency::Processes)),
        None,
    );
    for _ in 0..3 {
        c.process_started();
    }
    c.process_exited();
    c.process_started();
    c.process_exited();
    c.set_process_enforcement(Enforcement::Cooperative);
    let p = c.charge(Currency::Processes);
    case.check(
        p.value == 3 && p.enforcement == Enforcement::Cooperative,
        "peak 3 live, cooperative",
        format!("{p:?}"),
        None,
    );
    finish(case, &c);
}

#[test]
fn kernel_tasks_are_counted_by_class() {
    let case = case("kernel_tasks");
    let mut c = contract();
    c.acquire_tasks(TaskClass::Execution, 4);
    c.acquire_tasks(TaskClass::Blocking, 2);
    c.acquire_tasks(TaskClass::Control, 1);
    c.release_tasks(TaskClass::Blocking, 2);
    c.acquire_tasks(TaskClass::Io, 1);
    let k = c.charge(Currency::KernelTasks);
    case.check(k.value == 7, "peak 4 + 2 + 1 = 7", format!("{k:?}"), None);
    case.check(
        c.live_tasks(TaskClass::Execution) == 4 && c.live_tasks(TaskClass::Blocking) == 0,
        "live by class",
        format!(
            "{} {}",
            c.live_tasks(TaskClass::Execution),
            c.live_tasks(TaskClass::Blocking)
        ),
        None,
    );
    finish(case, &c);
}

#[test]
fn a_memory_reservation_cannot_borrow_the_boundary_source_of_a_smaller_sample() {
    for source in [
        Source::LinuxCgroup2,
        Source::LinuxProcSelf,
        Source::MacosDevPs,
    ] {
        let mut c = contract();
        c.observe_group_memory(400, source);
        c.reserve_unobserved_memory(600);
        let mixed = c.charge(Currency::ChargedMemory);
        assert_eq!((mixed.value, mixed.estimated), (600, 200));
        assert_eq!(
            mixed.source,
            if source.is_diagnostic() {
                source
            } else {
                Source::Declared
            }
        );
        c.observe_group_memory(700, source);
        let covered = c.charge(Currency::ChargedMemory);
        assert_eq!((covered.value, covered.estimated), (700, 0));
        assert_eq!(covered.source, source);
    }
}

#[test]
fn equal_memory_peaks_keep_the_weakest_source_in_either_order() {
    for (stronger, weaker) in [
        (Source::LinuxCgroup2, Source::Declared),
        (Source::LinuxCgroup2, Source::LinuxProcSelf),
        (Source::LinuxCgroup2, Source::MacosDevPs),
        (Source::Declared, Source::LinuxProcSelf),
        (Source::Declared, Source::MacosDevPs),
    ] {
        for sources in [[stronger, weaker], [weaker, stronger]] {
            let mut c = contract();
            for source in sources {
                c.observe_group_memory(600, source);
            }
            let tied = c.charge(Currency::ChargedMemory);
            assert_eq!((tied.value, tied.estimated, tied.source), (600, 0, weaker));
            // Only the figures contributing to the new maximum count.
            c.observe_group_memory(700, stronger);
            c.observe_group_memory(500, weaker);
            assert_eq!(c.charge(Currency::ChargedMemory).source, stronger);
        }
    }
}

#[test]
fn charged_memory_is_the_group_peak_not_the_sum_of_lease_peaks() {
    let case = case("memory");
    let mut c = contract();
    let gib = 1u64 << 30;
    c.observe_lease(1, 3 * gib);
    c.observe_lease(2, 5 * gib);
    c.observe_group_memory(6 * gib, Source::LinuxProcSelf);
    c.observe_group_memory(4 * gib, Source::LinuxProcSelf);
    let m = c.charge(Currency::ChargedMemory);
    case.check(
        m.value == 6 * gib && m.estimated == 0,
        "6 GiB group peak, not 3 + 5 = 8 GiB",
        format!("{m:?}"),
        None,
    );
    c.reserve_unobserved_memory(7 * gib);
    let m = c.charge(Currency::ChargedMemory);
    case.check(
        m.value == 7 * gib && m.estimated == gib,
        "an unobserved reservation of 7 GiB charges 7 GiB with 1 GiB estimated",
        format!("{m:?}"),
        None,
    );
    case.check(
        c.leases().len() == 2,
        "leases kept for deltas",
        format!("{:?}", c.leases()),
        None,
    );
    finish(case, &c);
}

#[test]
fn storage_bytes_are_summed_per_lineage() {
    let case = case("storage");
    let before = contract();
    let mut c = before.clone();
    c.record_storage(StorageSink::Ledger, 100);
    c.record_storage(StorageSink::Scratch, 50);
    c.record_storage(StorageSink::Capsules, 25);
    c.record_storage(StorageSink::Ledger, 1);
    let s = c.charge(Currency::StorageBytes);
    case.check(s.value == 176, "100 + 50 + 25 + 1", format!("{s:?}"), None);
    case.check(
        others_unchanged(&before, &c, Currency::StorageBytes),
        "the other ten unchanged",
        c.charges().to_json(),
        None,
    );
    finish(case, &c);
}

#[test]
fn campaign_budget_is_spent_by_every_attempt_checkpoint_and_resume() {
    let case = case("campaign");
    let mut c = contract();
    c.bind_campaign_cap(10);
    let spent = [
        c.spend_campaign(CampaignEvent::Attempt, 2),
        c.spend_campaign(CampaignEvent::Checkpoint, 1),
        c.spend_campaign(CampaignEvent::Resume, 3),
    ];
    case.check(
        spent.iter().all(Result::is_ok),
        "each event spends",
        format!("{spent:?}"),
        None,
    );
    let free = c.spend_campaign(CampaignEvent::Resume, 0);
    case.check(
        free == Err(ResourceError::FreeEvent),
        "a free resume is refused (no free retries)",
        format!("{free:?}"),
        None,
    );
    let b = c.charge(Currency::CampaignBudget);
    case.check(
        b.value == 6 && b.cap == Some(10) && c.campaign_spend() == [2, 1, 3],
        "6 of 10 spent, by event",
        format!("{b:?} {:?}", c.campaign_spend()),
        None,
    );
    finish(case, &c);
}

#[test]
fn cpu_weakest_source_orders_cgroup_declared_and_diagnostics_with_estimates() {
    let mut cgroup_only = contract();
    cgroup_only.observe_cpu(CpuSample {
        process: 0,
        user: 4,
        system: 1,
        source: Source::LinuxCgroup2,
    });
    let only = cgroup_only.charge(Currency::CpuSeconds);
    assert_eq!(only.value, 5);
    assert_eq!(only.estimated, 0);
    assert_eq!(only.source, Source::LinuxCgroup2);
    assert!(!only.source.is_diagnostic());
    assert_eq!(cgroup_only.cpu().weakest_source(), Source::LinuxCgroup2);

    for pair in [
        [Source::LinuxCgroup2, Source::Declared],
        [Source::Declared, Source::LinuxCgroup2],
    ] {
        let mut c = contract();
        c.observe_cpu(CpuSample {
            process: 0,
            user: 4,
            system: 1,
            source: pair[0],
        });
        c.observe_cpu(CpuSample {
            process: 1,
            user: 2,
            system: 1,
            source: pair[1],
        });
        let cpu = c.charge(Currency::CpuSeconds);
        assert_eq!(cpu.value, 8);
        assert_eq!(cpu.estimated, 0);
        assert_eq!(cpu.source, Source::Declared);
        assert!(!cpu.source.is_diagnostic());
        assert_eq!(c.cpu().observed_ticks(), 8);
        assert_eq!(c.cpu().estimated_ticks(), 0);
        assert_eq!(c.cpu().weakest_source(), Source::Declared);

        c.estimate_cpu(2, Interval::new(0, 3));
        let with_est = c.charge(Currency::CpuSeconds);
        assert_eq!(with_est.value, 14);
        assert_eq!(with_est.estimated, 6);
        assert_eq!(with_est.source, Source::Declared);
        assert!(!with_est.source.is_diagnostic());
        assert_eq!(c.cpu().observed_ticks(), 8);
        assert_eq!(c.cpu().estimated_ticks(), 6);
        assert_eq!(c.cpu().charged_ticks(), 14);
        assert_eq!(c.cpu().weakest_source(), Source::Declared);
    }

    for diag in [Source::LinuxProcSelf, Source::MacosDevPs] {
        for order in [
            [Source::LinuxCgroup2, Source::Declared, diag],
            [diag, Source::LinuxCgroup2, Source::Declared],
        ] {
            let mut c = contract();
            c.observe_cpu(CpuSample {
                process: 0,
                user: 4,
                system: 1,
                source: order[0],
            });
            c.observe_cpu(CpuSample {
                process: 1,
                user: 2,
                system: 1,
                source: order[1],
            });
            c.observe_cpu(CpuSample {
                process: 2,
                user: 3,
                system: 1,
                source: order[2],
            });
            c.estimate_cpu(2, Interval::new(0, 3));
            let cpu = c.charge(Currency::CpuSeconds);
            assert_eq!(cpu.value, 18);
            assert_eq!(cpu.estimated, 6);
            assert_eq!(cpu.source, diag);
            assert!(cpu.source.is_diagnostic());
            assert_eq!(c.cpu().observed_ticks(), 12);
            assert_eq!(c.cpu().estimated_ticks(), 6);
            assert_eq!(c.cpu().charged_ticks(), 18);
            assert_eq!(c.cpu().weakest_source(), diag);
        }
    }
}

//! BD-602.03: the missing-accounting rules (R6X review E15) against an independent clock-tick oracle.
//!
//! Green proves the §46.7 worked fixture (11 s, then 14 s with 3 s estimated), that an observed overrun stays in the
//! charge as an explicit breach, that a retry never lowers any currency's charge, that a restart gap is charged and
//! tagged estimated, that over 500 seeded interval sets (touching, nested, concurrent-retry, zero-length, unresolved
//! and restart-gap intervals) the wall charge equals the oracle's union, CPU the oracle's sum, and the estimated
//! parts the oracle's unobserved remainder, and that splitting a job into two sequential attempts leaves the lineage
//! total unchanged with a measured overrun still visible. It does not prove the figures a boundary would report:
//! the intervals are declared fixtures on a test clock, not measurements.

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::intervals::{Entry, WORKED, charged, contract_for, generate, oracle, worked_entries};
use common::{Case, SplitMix64, master_seed};
use fchem_runtime::currency::accounting::{Interval, WallBasis};
use fchem_runtime::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptReport, Share,
};
use fchem_runtime::currency::measure::{ManualClock, TickClock};
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::{Envelope, LineageId, RULE_1_1};

const SETS: u64 = 500;

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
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

fn share(wall_ticks: u64) -> Share {
    Share {
        cores: 1,
        runnable_threads: 1,
        io_threads: 0,
        mem_bytes: 1 << 20,
        wall_ticks,
    }
}

#[test]
fn the_worked_fixture_charges_11_s_then_14_s_with_3_s_estimated() {
    let mut case = Case::new("BD-602.03", "accounting/worked_fixture");
    let mut entries = worked_entries();
    let c = contract_for(&entries, "worked");
    let wall = c.charge(Currency::ElapsedWall);
    case.check(
        wall.value == 11 && wall.estimated == 0,
        "11 s, none estimated",
        format!("{wall:?} over {WORKED:?}"),
        None,
    );
    entries.push(Entry {
        interval: Interval::new(9, 12),
        basis: WallBasis::Unresolved,
        cpu: None,
        cores: 1,
    });
    let c = contract_for(&entries, "worked");
    let wall = c.charge(Currency::ElapsedWall);
    case.check(
        wall.value == 14 && wall.estimated == 3,
        "14 s with 3 s estimated",
        format!("{wall:?}"),
        None,
    );
    case.field("charges", c.charges().to_json());
    case.pass(None);
}

#[test]
fn an_observed_overrun_is_an_explicit_breach_never_clipped() {
    let mut case = Case::new("BD-602.03", "accounting/overrun");
    let (alloc, clock, l) = manual("overrun", 10);
    let lease = alloc.begin_attempt(l, AttemptKind::First, share(5));
    let Ok(lease) = lease else {
        case.check(false, "reserved", format!("{lease:?}"), None);
        unreachable!()
    };
    clock.advance(Duration::from_secs(12));
    let rec = alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed));
    case.check(
        rec.as_ref()
            .is_ok_and(|r| r.interval == Interval::new(0, 12) && r.overrun_ticks == Some(7)),
        "the attempt ran [0,12): 7 s past its 5 s reservation, kept",
        format!("{rec:?}"),
        None,
    );
    let wall = alloc.contract(l).map(|c| c.charge(Currency::ElapsedWall));
    case.check(
        wall.as_ref()
            .is_ok_and(|w| w.value == 12 && w.cap == Some(10) && w.breach == Some(2)),
        "charged 12 s against a 10 s cap: a 2 s breach, not clipped to 10",
        format!("{wall:?}"),
        None,
    );
    if let Ok(c) = alloc.contract(l) {
        case.field("charges", c.charges().to_json());
    }
    case.pass(None);
}

#[test]
fn a_retry_never_clears_prior_charges() {
    let case = Case::new("BD-602.03", "accounting/retry_keeps_charges");
    let (alloc, clock, l) = manual("retry-keeps", 3600);
    let mut before: Option<fchem_runtime::Charges> = None;
    for (kind, secs) in [
        (AttemptKind::First, 9),
        (AttemptKind::Retry, 1),
        (AttemptKind::Retry, 0),
    ] {
        let Ok(lease) = alloc.begin_attempt(l, kind, share(30)) else {
            case.check(false, "reserved", "refused", None);
            unreachable!()
        };
        clock.advance(Duration::from_secs(secs));
        let _ = alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Failed));
        let Ok(now) = alloc.contract(l).map(|c| c.charges()) else {
            unreachable!()
        };
        if let Some(prev) = &before {
            for cur in Currency::ALL {
                case.check(
                    now.get(cur).value >= prev.get(cur).value,
                    format!("{} never decreases on retry", cur.name()),
                    format!("{} -> {}", prev.get(cur).value, now.get(cur).value),
                    None,
                );
            }
        }
        before = Some(now);
    }
    case.pass(None);
}

#[test]
fn a_restart_gap_is_charged_and_tagged_estimated() {
    let case = Case::new("BD-602.03", "accounting/restart_gap");
    let (alloc, clock, l) = manual("restart-gap", 3600);
    let Ok(first) = alloc.begin_attempt(l, AttemptKind::First, share(30)) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(5));
    let _ = alloc.finish_attempt(first, AttemptReport::ended(AttemptOutcome::Failed));
    clock.advance(Duration::from_secs(3));
    let gap = alloc.record_restart_gap(l, Interval::new(5, 8));
    let Ok(second) = alloc.begin_attempt(l, AttemptKind::Resume, share(30)) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(2));
    let _ = alloc.finish_attempt(second, AttemptReport::ended(AttemptOutcome::Completed));
    let wall = alloc.contract(l).map(|c| c.charge(Currency::ElapsedWall));
    case.check(
        gap.is_ok()
            && wall
                .as_ref()
                .is_ok_and(|w| w.value == 10 && w.estimated == 3),
        "[0,5) + gap [5,8) + [8,10) = 10 s with 3 s estimated",
        format!("{wall:?}"),
        None,
    );
    // The gap is a missing interval, so it also carries conservative CPU: the lineage's 8-core cap over 3 s; the
    // two unsampled 1-core attempts add 5 and 2. Every CPU tick here is estimated.
    let cpu = alloc.contract(l).map(|c| c.charge(Currency::CpuSeconds));
    let cap = u64::from(RULE_1_1.cores);
    case.check(
        cpu.as_ref()
            .is_ok_and(|c| c.value == 5 + cap * 3 + 2 && c.estimated == c.value),
        format!("cpu {} ticks, all estimated", 5 + cap * 3 + 2),
        format!("{cpu:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn wall_is_the_union_and_cpu_the_sum_against_the_tick_oracle_over_500_sets() {
    let master = master_seed(0x6020_3000);
    let case = Case::new("BD-602.03", "accounting/property_union_sum").seed(master);
    let mut seeds = SplitMix64::new(master);
    let mut with_estimate = 0;
    for _ in 0..SETS {
        let set = generate(seeds.next_u64());
        let want = oracle(&set.entries);
        let got = charged(&contract_for(&set.entries, "property"));
        case.check(
            got == want,
            format!("oracle {want:?}"),
            format!(
                "allocator {got:?} for seed {} intervals {:?}",
                set.seed, set.entries
            ),
            None,
        );
        if want.wall_estimated > 0 {
            with_estimate += 1;
            case.check(
                got.wall_estimated > 0 && got.cpu_estimated > 0,
                "missing intervals carry marked conservative charges",
                format!("seed {} {got:?}", set.seed),
                None,
            );
        }
    }
    case.check(
        with_estimate > 0,
        "the generator produced unresolved intervals",
        with_estimate,
        None,
    );
    case.pass(None);
}

#[test]
fn splitting_a_job_into_two_sequential_attempts_leaves_the_total_unchanged() {
    let master = master_seed(0x6020_3001);
    let case = Case::new("BD-602.03", "accounting/metamorphic_split").seed(master);
    let mut rng = SplitMix64::new(master);
    for _ in 0..SETS {
        let seed = rng.next_u64();
        let mut r = SplitMix64::new(seed);
        let len = 2 + r.below(40);
        let cut = 1 + r.below(len - 1);
        let reserved = 2 + r.below(len);
        // Unsplit: one attempt of `len` s on a `reserved` s reservation.
        let (one, c1, l1) = manual("split-one", 3600);
        let Ok(lease) = one.begin_attempt(l1, AttemptKind::First, share(reserved)) else {
            unreachable!()
        };
        c1.advance(Duration::from_secs(len));
        let whole = one.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed));
        // Split: `cut` s then `len - cut` s, back to back, each reserving half of `reserved` (≥ 2 s, so the halves sum to it).
        let (two, c2, l2) = manual("split-two", 3600);
        let mut overruns = 0;
        for (part, res) in [(cut, reserved / 2), (len - cut, reserved - reserved / 2)] {
            let Ok(lease) = two.begin_attempt(l2, AttemptKind::Retry, share(res)) else {
                unreachable!()
            };
            c2.advance(Duration::from_secs(part));
            if let Ok(rec) =
                two.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Completed))
            {
                overruns += rec.overrun_ticks.unwrap_or(0);
            }
        }
        let w1 = one.contract(l1).map(|c| {
            (
                c.charge(Currency::ElapsedWall).value,
                c.charge(Currency::CpuSeconds).value,
            )
        });
        let w2 = two.contract(l2).map(|c| {
            (
                c.charge(Currency::ElapsedWall).value,
                c.charge(Currency::CpuSeconds).value,
            )
        });
        case.check(
            w1.is_ok() && w1 == w2 && w1.as_ref().is_ok_and(|w| w.0 == len),
            "split and unsplit lineage totals (wall, CPU) equal",
            format!(
                "seed {seed}: len {len} cut {cut} reserved {reserved}: unsplit {w1:?} split {w2:?}"
            ),
            None,
        );
        let unsplit_overrun = whole.as_ref().map_or(0, |r| r.overrun_ticks.unwrap_or(0));
        case.check(
            (len > reserved) == (unsplit_overrun > 0) && (overruns > 0 || len <= reserved),
            "a measured overrun remains visible on both sides",
            format!("seed {seed}: unsplit overrun {unsplit_overrun}, split overruns {overruns}"),
            None,
        );
    }
    case.pass(None);
}

#[test]
fn overlapping_and_repeated_restart_gaps_deduplicate_wall_and_cpu_estimates() {
    use fchem_runtime::currency::Source;

    let (alloc, clock, l) = manual("overlapping-restart-gaps", 100);
    clock.advance(Duration::from_secs(12));
    for gap in [
        Interval::new(2, 7),
        Interval::new(4, 10),
        Interval::new(2, 7),
        Interval::new(11, 12),
        Interval::new(12, 12),
    ] {
        alloc.record_restart_gap(l, gap).unwrap();
    }

    let cap = u64::from(RULE_1_1.cores);
    assert_eq!(cap, 8);
    let before = alloc.contract(l).unwrap();
    let wall = before.charge(Currency::ElapsedWall);
    assert_eq!((wall.value, wall.estimated), (9, 9));
    let cpu = before.charge(Currency::CpuSeconds);
    assert_eq!((cpu.value, cpu.estimated), (9 * cap, 9 * cap));
    assert_eq!(before.cpu().observed_ticks(), 0);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(91));

    let lease = alloc
        .begin_attempt(l, AttemptKind::Resume, share(30))
        .unwrap();
    assert_eq!(lease.start_tick, 12);
    clock.advance(Duration::from_secs(2));
    let record = alloc
        .finish_attempt(
            lease,
            AttemptReport {
                cpu: Some((2, 0, Source::LinuxCgroup2)),
                group_memory: Some((1 << 20, Source::LinuxCgroup2)),
                ..AttemptReport::ended(AttemptOutcome::Completed)
            },
        )
        .unwrap();
    assert_eq!(record.interval, Interval::new(12, 14));
    assert_eq!(record.basis, WallBasis::Observed);
    assert_eq!(record.cpu_ticks, 2);
    assert!(!record.cpu_estimated);
    assert!(!record.memory_estimated);

    let after = alloc.contract(l).unwrap();
    let wall_after = after.charge(Currency::ElapsedWall);
    assert_eq!((wall_after.value, wall_after.estimated), (11, 9));
    let cpu_after = after.charge(Currency::CpuSeconds);
    assert_eq!(
        (cpu_after.value, cpu_after.estimated),
        (9 * cap + 2, 9 * cap)
    );
    assert_eq!(after.cpu().observed_ticks(), 2);
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(89));
}

#[test]
fn manual_clock_advance_saturates_instead_of_wrapping_backwards() {
    let max = Duration::from_nanos(u64::MAX);
    let half = Duration::from_secs(10_000_000_000);
    for (start, delta) in [
        (Duration::from_nanos(u64::MAX - 5), Duration::from_nanos(10)),
        (Duration::from_secs(10), Duration::MAX),
        (half, half),
    ] {
        let clock = ManualClock::new();
        clock.advance(start);
        assert_eq!(clock.elapsed(), start);
        clock.advance(delta);
        assert_eq!(clock.elapsed(), max);
        clock.advance(Duration::from_nanos(1));
        assert_eq!(clock.elapsed(), max);
    }
}

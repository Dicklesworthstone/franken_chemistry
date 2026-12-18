//! BD-030.08: G-VV-CG4-05 (budget exhaustion), both ways.
//!
//! The gate compares a lineage's charged wall and attempt records with the attempt timeline the test itself observed
//! on the scaled clock: every attempt that ran must be recorded on the lineage and the charge must equal the union
//! of their intervals. Planted PD-38: a retry that is not charged (the retry runs through `run_bounded` directly,
//! bypassing the reservation and settlement), which the gate must fail. Honest control: failed and retried attempts
//! charged cumulatively through `run_attempt`; envelopes refuse at admission and a kernel past its reservation stops
//! at its next checkpoint. Green proves the gate tells these two apart; the registry `gate_evidence` record waits on
//! the ledger (BD-063), and `fchem-gym`'s share of CG4-05 is not built.

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use asupersync::types::CancelKind;
use asupersync::{Budget, Cx, Outcome};
use common::Case;
use fchem_runtime::currency::accounting::{Interval, union_measure};
use fchem_runtime::currency::allocator::{Allocator, AttemptKind, Share};
use fchem_runtime::currency::measure::{ManualClock, TickClock};
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::lineage::{RunEstimate, admit, run_attempt};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{
    Envelope, LineageId, RULE_1_1, ResourceError, RuntimeConfig, enter, run_bounded,
};

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn share(wall_ticks: u64) -> Share {
    Share {
        cores: 1,
        runnable_threads: 1,
        io_threads: 0,
        mem_bytes: 64 << 20,
        wall_ticks,
    }
}

/// The CG4-05 check: every observed attempt is on the lineage and the charge is their union.
fn cg4_05_gate(alloc: &Allocator, l: LineageId, observed: &[Interval]) -> Result<(), String> {
    let records = alloc.attempts(l).map_err(|e| e.to_string())?;
    let charged = alloc
        .contract(l)
        .map(|c| c.charge(Currency::ElapsedWall).value)
        .map_err(|e| e.to_string())?;
    let want = union_measure(observed.iter().copied());
    if records.len() != observed.len() {
        return Err(format!(
            "{} attempts ran, {} recorded",
            observed.len(),
            records.len()
        ));
    }
    if charged != want {
        return Err(format!("charged {charged} s, attempts covered {want} s"));
    }
    Ok(())
}

/// A first attempt that fails after 40 s and a retry of 30 s; `charge_retry: false` is PD-38.
fn first_and_retry(tag: &str, charge_retry: bool) -> (Allocator, LineageId, Vec<Interval>) {
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = lineage(tag);
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
    let ticks = |c: &ManualClock| c.elapsed().as_secs();
    let observed = match enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("cg4-05", 1)),
        async |cx: &Cx| {
            let mut observed = Vec::new();
            let s = ticks(&clock);
            let _ = run_attempt(
                cx,
                &alloc,
                l,
                AttemptKind::First,
                share(60),
                Budget::INFINITE,
                |_cp, _kb| {
                    clock.advance(Duration::from_secs(40));
                    panic!("planted first-attempt failure");
                },
            );
            observed.push(Interval::new(s, ticks(&clock)));
            let s = ticks(&clock);
            if charge_retry {
                let _ = run_attempt(
                    cx,
                    &alloc,
                    l,
                    AttemptKind::Retry,
                    share(60),
                    Budget::INFINITE,
                    |_cp, _kb| {
                        clock.advance(Duration::from_secs(30));
                    },
                );
            } else {
                let env = share(60).envelope(ClockPrecision::SECOND);
                let _ = run_bounded(cx, &l, env, Budget::INFINITE, |_cp, _kb| {
                    clock.advance(Duration::from_secs(30));
                });
            }
            observed.push(Interval::new(s, ticks(&clock)));
            Outcome::Ok(observed)
        },
    ) {
        Outcome::Ok(v) => v,
        other => panic!("enter failed: {other:?}"),
    };
    (alloc, l, observed)
}

#[test]
fn null_variants_charged_wall_ignores_observer_order() {
    // Extend the two-attempt control to seven records (7! possible orders).
    // The lineage stays chronological. Only the observer's collection order changes.
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = lineage("retry-collection");
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
    let outcome = enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("cg4-05", 1)),
        async |cx: &Cx| {
            let mut observed = Vec::new();
            for i in 0..7 {
                let kind = if i == 0 {
                    AttemptKind::First
                } else {
                    AttemptKind::Retry
                };
                let start = clock.elapsed().as_secs();
                let (result, _) = run_attempt(
                    cx,
                    &alloc,
                    l,
                    kind,
                    share(60),
                    Budget::INFINITE,
                    |_cp, _kb| {
                        clock.advance(Duration::from_secs(if i == 0 { 40 } else { 5 }));
                        if i < 6 {
                            panic!("retryable fixture failure");
                        }
                    },
                )
                .expect("within the reservation");
                assert_eq!(matches!(result, Outcome::Ok(())), i == 6);
                observed.push(Interval::new(start, clock.elapsed().as_secs()));
            }
            Outcome::Ok(observed)
        },
    );
    let Outcome::Ok(observed) = outcome else {
        panic!("retry fixture failed");
    };
    assert_eq!(union_measure(observed.iter().copied()), 70);
    common::null::check("G-VV-CG4-05", 1024, |rank| {
        let mut order = observed.clone();
        common::null::permute(&mut order, rank);
        // A first-to-last span wrongly assumes observations arrive in time order.
        (
            cg4_05_gate(&alloc, l, &order).is_ok(),
            order[6].end.saturating_sub(order[0].start) != 70,
        )
    });
}

#[test]
fn cg4_05_planted_pd38_an_uncharged_retry_fails_the_gate() {
    let case = Case::new("BD-030.08", "G-VV-CG4-05/budget-exhaustion/planted");
    let (alloc, l, observed) = first_and_retry("pd38", false);
    let verdict = cg4_05_gate(&alloc, l, &observed);
    case.check(
        verdict.is_err(),
        "PD-38 fails the gate",
        format!("plant not stopped: {verdict:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn cg4_05_honest_failed_and_retried_attempts_are_charged_cumulatively() {
    let mut case = Case::new("BD-030.08", "G-VV-CG4-05/budget-exhaustion/honest");
    let (alloc, l, observed) = first_and_retry("honest", true);
    let verdict = cg4_05_gate(&alloc, l, &observed);
    case.check(
        verdict.is_ok(),
        "70 s charged over two attempts",
        format!("{verdict:?}"),
        None,
    );
    if let Ok(c) = alloc.contract(l) {
        case.field("charges", c.charges().to_json());
    }
    let over = admit(
        &alloc,
        l,
        &RunEstimate {
            wall: Duration::from_secs(3600),
            mem_bytes: 1 << 20,
            cores: 1,
        },
    );
    case.check(
        matches!(over, Err(ResourceError::LineageExhausted { .. })),
        "a full-envelope estimate is refused at admission after 70 s charged",
        format!("{over:?}"),
        None,
    );
    // A kernel past its 50 ms reservation stops at its next checkpoint (wall clock, millisecond precision).
    let alloc = Allocator::new();
    let l = lineage("stop-at-limit");
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(10),
            ..RULE_1_1
        },
        ClockPrecision::MILLISECOND,
    );
    let started = Instant::now();
    let out = enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("cg4-05", 1)),
        async |cx: &Cx| match run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            share(50),
            Budget::INFINITE,
            |cp, _kb| {
                while cp.checkpoint().is_ok() && started.elapsed() < Duration::from_secs(5) {
                    std::thread::sleep(Duration::from_millis(2));
                }
            },
        ) {
            Ok((o, rec)) => Outcome::Ok((
                matches!(&o, Outcome::Cancelled(r) if r.kind == CancelKind::Deadline),
                rec,
            )),
            Err(e) => Outcome::Err(e.into()),
        },
    );
    case.check(
        matches!(&out, Outcome::Ok((true, rec)) if rec.interval.len() >= 50 && rec.interval.len() < 5_000),
        "stopped by Deadline shortly after 50 ms and charged",
        format!("{out:?}"),
        None,
    );
    case.pass(None);
}

//! BD-030.01 and BD-030.03: admission against the lineage's remaining envelope, and every attempt, retry and resume
//! charged to its `LineageId` through `run_attempt` (the charging path: reserve, `run_bounded`, settle).
//!
//! Green proves that an estimate above what the lineage has left is refused with a typed error and no `FCHEM-*`
//! string while one within it is admitted; that a retry is reserved atomically before it starts; that a failed
//! (panicked) or cancelled attempt stays charged; that a retry and a resume charge the same `LineageId`; that each
//! attempt's accounting record carries wall, CPU, entitlement, charged memory, the diagnostic RSS peak, the process
//! count and the mechanism; and, over 1,000 seeded attempt sequences, that the lineage's wall is invariant under
//! splitting a run into sequential attempts and that no charge decreases on retry. It does not prove OS enforcement:
//! the mechanism recorded is `cooperative`, CPU is this process's `/proc/self/stat` delta (a diagnostic that includes
//! other test threads) and memory is the reservation, tagged estimated.

mod common;

use std::sync::Arc;
use std::time::Duration;

use asupersync::{Budget, Cx, Outcome};
use common::{Case, SplitMix64, master_seed};
use fchem_runtime::currency::accounting::{Interval, WallBasis};
use fchem_runtime::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptRecord, Share,
};
use fchem_runtime::currency::measure::ManualClock;
use fchem_runtime::currency::{ClockPrecision, Currency, Enforcement};
use fchem_runtime::lineage::{RunEstimate, admit, run_attempt, run_judged};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{
    Envelope, FchemError, LineageId, RULE_1_1, ResourceError, RuntimeConfig, enter,
};

const CASES: u64 = 1_000;

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn manual() -> (Allocator, ManualClock) {
    let clock = ManualClock::new();
    (Allocator::with_clock(Arc::new(clock.clone())), clock)
}

fn open(alloc: &Allocator, l: LineageId, wall_s: u64) {
    alloc.open_lineage(
        l,
        Envelope {
            wall: Duration::from_secs(wall_s),
            ..RULE_1_1
        },
        ClockPrecision::SECOND,
    );
}

fn share(wall_ticks: u64) -> Share {
    Share {
        cores: 2,
        runnable_threads: 2,
        io_threads: 0,
        mem_bytes: 256 << 20,
        wall_ticks,
    }
}

/// Runs `f` inside one `enter` on the M0 profile.
fn entered<T>(f: impl AsyncFnOnce(&Cx) -> T) -> Option<T> {
    match enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("lineage-test", 1)),
        async move |cx: &Cx| Outcome::Ok(f(cx).await),
    ) {
        Outcome::Ok(v) => Some(v),
        _ => None,
    }
}

#[test]
fn admission_refuses_an_estimate_above_the_remaining_envelope_and_admits_one_within_it() {
    let case = Case::new("BD-030.01", "envelope/admission/both");
    let (alloc, clock) = manual();
    let l = lineage("admission");
    open(&alloc, l, 3600);
    let Ok(lease) = alloc.begin_attempt(l, AttemptKind::First, share(3000)) else {
        unreachable!()
    };
    clock.advance(Duration::from_secs(3000));
    let _ = alloc.finish_attempt(
        lease,
        fchem_runtime::currency::allocator::AttemptReport::ended(AttemptOutcome::Failed),
    );
    let est = |wall_s, mem_bytes, cores| RunEstimate {
        wall: Duration::from_secs(wall_s),
        mem_bytes,
        cores,
    };
    let over = admit(&alloc, l, &est(700, 1 << 30, 4));
    let text = format!(
        "{over:?} / {}",
        over.as_ref()
            .err()
            .map(ToString::to_string)
            .unwrap_or_default()
    );
    case.check(
        matches!(
            over,
            Err(ResourceError::LineageExhausted {
                currency: Currency::ElapsedWall,
                requested: 700,
                remaining: 600
            })
        ) && !text.contains("FCHEM-"),
        "700 s refused with 600 s left, typed, no FCHEM-* string",
        &text,
        None,
    );
    let fits = admit(&alloc, l, &est(600, 1 << 30, 4));
    case.check(
        fits.as_ref()
            .is_ok_and(|s| s.wall_ticks == 600 && s.cores == 4),
        "600 s admitted",
        format!("{fits:?}"),
        None,
    );
    let memory = admit(&alloc, l, &est(10, 20 << 30, 4));
    let wide = admit(&alloc, l, &est(10, 1 << 30, 9));
    case.check(
        memory.is_err() && wide.is_err(),
        "20 GiB and 9 cores refused",
        format!("{memory:?} {wide:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_retry_is_reserved_atomically_before_it_starts() {
    let case = Case::new("BD-030.03", "envelope/lineage/atomic_retry");
    let (alloc, clock) = manual();
    let l = lineage("atomic-retry");
    open(&alloc, l, 100);
    let ran = entered(async |cx: &Cx| {
        run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            share(70),
            Budget::INFINITE,
            |_cp, _kb| {
                // While the first attempt runs, a 40 s retry does not fit beside its 70 s reservation.
                let concurrent = alloc.begin_attempt(l, AttemptKind::Retry, share(40));
                clock.advance(Duration::from_secs(20));
                concurrent.err()
            },
        )
    });
    let Some(Ok((Outcome::Ok(Some(refusal)), first))) = ran else {
        case.check(false, "the first attempt ran", format!("{ran:?}"), None);
        unreachable!()
    };
    case.check(
        matches!(
            refusal,
            ResourceError::LineageExhausted { remaining: 30, .. }
        ),
        "the concurrent retry saw 30 s left",
        format!("{refusal:?}"),
        None,
    );
    let retry = entered(async |cx: &Cx| {
        run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::Retry,
            share(40),
            Budget::INFINITE,
            |_cp, _kb| {
                clock.advance(Duration::from_secs(10));
            },
        )
    });
    case.check(
        matches!(retry, Some(Ok((Outcome::Ok(()), _)))) && first.interval.len() == 20,
        "after 20 s charged, the 40 s retry fits in 80 s",
        format!("{retry:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_failed_attempt_stays_charged_and_retry_and_resume_charge_the_same_lineage() {
    let mut case = Case::new("BD-030.03", "envelope/lineage/failed_retry_resume");
    let (alloc, clock) = manual();
    let l = lineage("failed-retry-resume");
    open(&alloc, l, 3600);
    let records = entered(async |cx: &Cx| {
        let mut out = Vec::new();
        let first = run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            share(60),
            Budget::INFINITE,
            |_cp, _kb| {
                clock.advance(Duration::from_secs(12));
                panic!("planted kernel failure");
            },
        );
        out.push(first.map(|(o, r)| (matches!(o, Outcome::Panicked(_)), r)));
        let retry = run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::Retry,
            share(60),
            Budget::INFINITE.with_cost_quota(0),
            |cp, _kb| {
                clock.advance(Duration::from_secs(5));
                cp.checkpoint().is_err()
            },
        );
        out.push(retry.map(|(o, r)| (matches!(o, Outcome::Cancelled(_)), r)));
        let resume = run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::Resume,
            share(60),
            Budget::INFINITE,
            |_cp, _kb| {
                clock.advance(Duration::from_secs(8));
            },
        );
        out.push(resume.map(|(o, r)| (matches!(o, Outcome::Ok(())), r)));
        out
    })
    .unwrap_or_default();
    let ok: Vec<(bool, AttemptRecord)> = records.into_iter().filter_map(Result::ok).collect();
    let kinds: Vec<_> = ok.iter().map(|(_, r)| (r.kind, r.outcome)).collect();
    case.check(
        ok.len() == 3
            && ok.iter().all(|(matched, r)| *matched && r.lineage == l)
            && kinds
                == [
                    (AttemptKind::First, AttemptOutcome::Failed),
                    (AttemptKind::Retry, AttemptOutcome::Cancelled),
                    (AttemptKind::Resume, AttemptOutcome::Completed),
                ],
        "failed, cancelled and completed attempts, all on one lineage",
        format!("{kinds:?}"),
        None,
    );
    let contract = alloc.contract(l);
    let wall = contract
        .as_ref()
        .map(|c| c.charge(Currency::ElapsedWall).value);
    case.check(
        wall == Ok(25),
        "12 + 5 + 8 = 25 s charged",
        format!("{wall:?}"),
        None,
    );
    if let Ok(c) = contract {
        case.field("contract", c.to_json());
        case.field("charges", c.charges().to_json());
    }
    case.pass(None);
}

#[test]
fn each_attempt_writes_its_accounting_with_the_enforcing_mechanism() {
    let mut case = Case::new("BD-030.03", "envelope/lineage/accounting");
    let (alloc, clock) = manual();
    let l = lineage("accounting");
    open(&alloc, l, 3600);
    let ran = entered(async |cx: &Cx| {
        run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            share(60),
            Budget::INFINITE,
            |cp, _kb| {
                let mut x = 0u64;
                for i in 0..10_000u64 {
                    if cp.checkpoint().is_err() {
                        break;
                    }
                    x = x.wrapping_mul(31).wrapping_add(i);
                }
                clock.advance(Duration::from_secs(3));
                x
            },
        )
    });
    let Some(Ok((Outcome::Ok(_), rec))) = ran else {
        case.check(false, "ran", format!("{ran:?}"), None);
        unreachable!()
    };
    let linux = cfg!(target_os = "linux");
    case.check(
        rec.interval.len() == 3
            && rec.cores == 2
            && rec.charged_memory == 256 << 20
            && rec.memory_estimated
            && rec.processes == 1
            && rec.mechanism == Enforcement::Cooperative
            && rec.cpu_estimated != linux
            && rec.rss_peak_diag.is_some() == linux,
        "wall 3 s, 2 cores, memory = reservation (estimated), 1 process, cooperative; CPU and RSS diagnostics on Linux",
        rec.to_json(),
        None,
    );
    case.field("attempt", rec.to_json());
    case.pass(None);
}

#[test]
fn the_lineage_total_is_split_invariant_and_never_decreases_on_retry() {
    common::bounded(
        "the_lineage_total_is_split_invariant_and_never_decreases_on_retry",
        common::TEST_LIMIT,
        || {
            let master = master_seed(0x0300_3000);
            let case = Case::new("BD-030.03", "envelope/lineage/property_split").seed(master);
            let (alloc, clock) = manual();
            let failures = entered(async |cx: &Cx| {
                let mut seeds = SplitMix64::new(master);
                let mut failures = Vec::new();
                for i in 0..CASES {
                    let seed = seeds.next_u64();
                    let mut r = SplitMix64::new(seed);
                    let segments: Vec<u64> = (0..1 + r.below(5)).map(|_| 1 + r.below(60)).collect();
                    let total: u64 = segments.iter().sum();
                    let (whole, parts) = (
                        lineage(&format!("whole-{i}")),
                        lineage(&format!("parts-{i}")),
                    );
                    open(&alloc, whole, 3600);
                    open(&alloc, parts, 3600);
                    let _ = run_attempt(
                        cx,
                        &alloc,
                        whole,
                        AttemptKind::First,
                        share(total),
                        Budget::INFINITE,
                        |_cp, _kb| {
                            clock.advance(Duration::from_secs(total));
                        },
                    );
                    let mut prev = alloc.contract(parts).map(|c| c.charges());
                    for (k, len) in segments.iter().enumerate() {
                        let kind = match (k, r.below(2)) {
                            (0, _) => AttemptKind::First,
                            (_, 0) => AttemptKind::Retry,
                            _ => AttemptKind::Resume,
                        };
                        // Roughly a third of the attempts are cancelled by a zero step budget: still charged.
                        let budget = if r.below(3) == 0 {
                            Budget::INFINITE.with_cost_quota(0)
                        } else {
                            Budget::INFINITE
                        };
                        let len = *len;
                        let _ =
                            run_attempt(cx, &alloc, parts, kind, share(len), budget, |cp, _kb| {
                                let _ = cp.checkpoint();
                                clock.advance(Duration::from_secs(len));
                            });
                        let now = alloc.contract(parts).map(|c| c.charges());
                        if let (Ok(p), Ok(n)) = (&prev, &now) {
                            for cur in Currency::ALL {
                                if n.get(cur).value < p.get(cur).value {
                                    failures.push(format!(
                                        "seed {seed}: {} decreased on attempt {k}: {} -> {}",
                                        cur.name(),
                                        p.get(cur).value,
                                        n.get(cur).value
                                    ));
                                }
                            }
                        }
                        prev = now;
                    }
                    let w = |l| {
                        alloc
                            .contract(l)
                            .map(|c| c.charge(Currency::ElapsedWall).value)
                    };
                    let (unsplit, split) = (w(whole), w(parts));
                    let attempts = alloc.attempts(parts).map(|a| a.len());
                    if unsplit != Ok(total) || split != unsplit || attempts != Ok(segments.len()) {
                        failures.push(format!(
                            "seed {seed}: attempts {segments:?}: unsplit {unsplit:?}, split {split:?}, records {attempts:?}"
                        ));
                    }
                }
                failures
            });
            case.check(
                failures.as_ref().is_some_and(Vec::is_empty),
                "split and unsplit totals equal and no charge decreases, over 1,000 cases",
                format!(
                    "{:?}",
                    failures.map(|f| f.into_iter().take(3).collect::<Vec<_>>())
                ),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_refused_reservation_runs_nothing_and_charges_nothing() {
    let case = Case::new("BD-030.03", "envelope/lineage/refused_runs_nothing");
    let (alloc, _clock) = manual();
    let l = lineage("refused");
    open(&alloc, l, 10);
    let ran = std::sync::atomic::AtomicBool::new(false);
    let out = entered(async |cx: &Cx| {
        run_attempt(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            share(11),
            Budget::INFINITE,
            |_cp, _kb| {
                ran.store(true, std::sync::atomic::Ordering::SeqCst);
            },
        )
        .map(|_| ())
    });
    case.check(
        matches!(out, Some(Err(ResourceError::LineageExhausted { .. })))
            && !ran.load(std::sync::atomic::Ordering::SeqCst)
            && alloc.attempts(l).map(|a| a.len()) == Ok(0),
        "an 11 s attempt on a 10 s lineage never runs",
        format!("{out:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn a_judged_attempt_is_charged_as_its_caller_judges_it() {
    let case = Case::new("BD-075.07", "envelope/lineage/judged");
    let (alloc, clock) = manual();
    let l = lineage("judged");
    open(&alloc, l, 10);
    let judge = |ok: &bool| {
        if *ok {
            AttemptOutcome::Completed
        } else {
            AttemptOutcome::Failed
        }
    };
    let out = entered(async |cx: &Cx| {
        let run = |kind, reserve, value| {
            run_judged(cx, &alloc, l, kind, share(reserve), judge, |_cp, _kb| {
                clock.advance(Duration::from_secs(4));
                value
            })
        };
        let lost = run(AttemptKind::First, 5, false);
        let good = run(AttemptKind::Retry, 5, true);
        // 2 s are left, so a 5 s reservation is refused: its kernel does not run and the clock does not move.
        let refused = run(AttemptKind::Retry, 5, true);
        (
            matches!(lost, Outcome::Ok(false)),
            matches!(good, Outcome::Ok(true)),
            matches!(
                refused,
                Outcome::Err(FchemError::Resource(ResourceError::LineageExhausted { .. }))
            ),
        )
    });
    let charged: Vec<_> = alloc
        .attempts(l)
        .unwrap_or_default()
        .iter()
        .map(|r| (r.kind, r.outcome))
        .collect();
    case.check(
        out == Some((true, true, true))
            && charged
                == [
                    (AttemptKind::First, AttemptOutcome::Failed),
                    (AttemptKind::Retry, AttemptOutcome::Completed),
                ]
            && alloc.remaining_wall_ticks(l) == Ok(2),
        "a returned value judged a failure is charged as failed; a refused reservation charges nothing",
        format!("{out:?} {charged:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn judge_panic_still_charges_observed_failure_and_allows_retry() {
    let (alloc, clock) = manual();
    let l = lineage("judged-panic");
    open(&alloc, l, 20);
    let full = |wall_ticks| Share {
        cores: 8,
        runnable_threads: 8,
        ..share(wall_ticks)
    };
    let out = entered(async |cx: &Cx| {
        let first = run_judged(
            cx,
            &alloc,
            l,
            AttemptKind::First,
            full(10),
            |value: &u32| {
                assert_eq!(*value, 42);
                clock.advance(Duration::from_secs(4));
                panic!("planted judge failure");
            },
            |_cp, _kb| {
                clock.advance(Duration::from_secs(3));
                42_u32
            },
        );
        let grants_after_first = alloc.grants(l).map(|g| g.is_empty());
        let remaining_after_first = alloc.remaining_wall_ticks(l);
        let retry = run_judged(
            cx,
            &alloc,
            l,
            AttemptKind::Retry,
            full(13),
            |ok: &bool| {
                if *ok {
                    AttemptOutcome::Completed
                } else {
                    AttemptOutcome::Failed
                }
            },
            |_cp, _kb| {
                clock.advance(Duration::from_secs(5));
                true
            },
        );
        (
            matches!(first, Outcome::Panicked(_)),
            grants_after_first,
            remaining_after_first,
            matches!(retry, Outcome::Ok(true)),
        )
    });
    assert_eq!(out, Some((true, Ok(true), Ok(13), true)));

    let attempts = alloc.attempts(l).unwrap();
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].lineage, l);
    assert_eq!(attempts[0].kind, AttemptKind::First);
    assert_eq!(attempts[0].outcome, AttemptOutcome::Failed);
    assert_eq!(attempts[0].basis, WallBasis::Observed);
    assert_eq!(attempts[0].interval, Interval::new(0, 7));
    assert_eq!(attempts[0].overrun_ticks, None);
    assert_eq!(attempts[1].lineage, l);
    assert_eq!(attempts[1].kind, AttemptKind::Retry);
    assert_eq!(attempts[1].outcome, AttemptOutcome::Completed);
    assert_eq!(attempts[1].basis, WallBasis::Observed);
    assert_eq!(attempts[1].interval, Interval::new(7, 12));
    assert_eq!(alloc.remaining_wall_ticks(l), Ok(8));
    assert!(alloc.grants(l).unwrap().is_empty());

    let contract = alloc.contract(l).unwrap();
    let wall = contract.charge(Currency::ElapsedWall);
    assert_eq!(wall.value, 12);
    assert_eq!(wall.estimated, 0);
    assert_eq!(contract.charge(Currency::Processes).value, 1);
}

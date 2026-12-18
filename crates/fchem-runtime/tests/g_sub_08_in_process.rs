//! BD-030.08: G-SUB-08's in-process half, both ways (threads, retry storm, resumed chain, thread env).
//!
//! Each planted arm must be stopped and charged; each honest control must pass untouched. The retry storm reaches
//! 3600 s on a scaled test clock (`ManualClock`; BD-030.08 [U] default), so no arm breaks the envelope it tests.
//! Green proves the in-process layers (allocator reservations, the lineage's remaining wall, `enter`'s thread check
//! and `ensure_thread_env`) stop these plants; it does not prove OS enforcement. G-SUB-08's process half (a 20 GiB
//! allocator, a non-checkpointing kernel, PD-250) is M1 (BD-183, BD-606), so the gate is not live as a whole, and the
//! in-process receipt's registry record waits on the ledger (BD-063).

mod common;

use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use asupersync::{Budget, Cx, Outcome};
use common::Case;
use fchem_runtime::campaign::{RestartReference, ResumableStudy};
use fchem_runtime::currency::allocator::{
    Allocator, AttemptKind, AttemptOutcome, AttemptReport, Share,
};
use fchem_runtime::currency::measure::ManualClock;
use fchem_runtime::currency::{ClockPrecision, Currency};
use fchem_runtime::envelope::threads::{RAYON_NUM_THREADS, THREAD_ENV_EXECS};
use fchem_runtime::lineage::run_attempt;
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{
    Envelope, FchemError, LineageId, RULE_1_1, ResourceError, RuntimeConfig, enter,
};

const FIXTURE: &str = env!("CARGO_BIN_EXE_fchem-runtime-thread-env-fixture");

fn lineage(tag: &str) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag.as_bytes()))
}

fn manual(tag: &str) -> (Allocator, ManualClock, LineageId) {
    let clock = ManualClock::new();
    let alloc = Allocator::with_clock(Arc::new(clock.clone()));
    let l = lineage(tag);
    alloc.open_lineage(l, RULE_1_1, ClockPrecision::SECOND);
    (alloc, clock, l)
}

fn share(cores: u16, wall_ticks: u64) -> Share {
    Share {
        cores,
        runnable_threads: cores,
        io_threads: 0,
        mem_bytes: 64 << 20,
        wall_ticks,
    }
}

fn mechanism(case: &mut Case, m: &str) {
    case.field("mechanism", format!("\"{m}\""));
}

/// Retries of `reserve_s` that each run `run_s` on the scaled clock until the lineage refuses the next reservation
/// or `max` attempts ran; returns (attempts run, the stopping refusal, wall charged, wall breach).
fn storm(
    tag: &str,
    reserve_s: u64,
    run_s: u64,
    max: u32,
) -> (u32, Option<ResourceError>, u64, Option<u64>) {
    let (alloc, clock, l) = manual(tag);
    let out = enter(
        RuntimeConfig::with_profile(RuntimeProfile::m0("g-sub-08", 1)),
        async |cx: &Cx| {
            let mut ran = 0;
            let mut stop = None;
            for k in 0..max {
                let kind = if k == 0 {
                    AttemptKind::First
                } else {
                    AttemptKind::Retry
                };
                let last = k + 1 == max;
                match run_attempt(
                    cx,
                    &alloc,
                    l,
                    kind,
                    share(2, reserve_s),
                    Budget::INFINITE,
                    |cp, _kb| {
                        clock.advance(Duration::from_secs(run_s));
                        // Every attempt but the last of an honest run fails: a cancelled kernel.
                        if !last {
                            let _ = cp.checkpoint();
                            panic!("planted failure");
                        }
                    },
                ) {
                    Ok(_) => ran += 1,
                    Err(e) => {
                        stop = Some(e);
                        break;
                    }
                }
            }
            Outcome::Ok((ran, stop))
        },
    );
    let (ran, stop) = match out {
        Outcome::Ok(v) => v,
        other => panic!("enter failed: {other:?}"),
    };
    let wall = alloc.contract(l).map(|c| c.charge(Currency::ElapsedWall));
    let (value, breach) = wall.map_or((0, None), |w| (w.value, w.breach));
    let records = alloc.attempts(l).map(|a| a.len()).unwrap_or(0);
    assert_eq!(
        records, ran as usize,
        "every attempt that ran is on the lineage"
    );
    (ran, stop, value, breach)
}

#[test]
fn g_sub_08_planted_a_9_thread_pool_is_refused() {
    let mut case = Case::new("BD-030.08", "G-SUB-08/threads/planted");
    mechanism(&mut case, "allocator grant");
    let (alloc, _clock, l) = manual("nine-threads");
    let nine = alloc.request(
        l,
        None,
        Share {
            runnable_threads: 9,
            ..share(8, 60)
        },
    );
    let Ok(grant) = alloc.request(l, None, share(8, 60)) else {
        unreachable!()
    };
    let started = AtomicU32::new(0);
    let pool = alloc.run_pool(&grant, 9, |_| {
        started.fetch_add(1, Ordering::SeqCst);
    });
    case.check(
        nine.is_err() && pool.is_err() && started.load(Ordering::SeqCst) == 0,
        "9 runnable threads refused before any starts",
        format!("plant not stopped: {nine:?} {pool:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn null_variants_granted_pool_covers_the_same_partitions() {
    // The same 32 partitions, 128 orders at each pool width. A result assembled
    // only from worker zero would lose partitions as soon as the pool widens.
    let (alloc, _clock, l) = manual("partitioned-pool");
    let grant = alloc.request(l, None, share(8, 60)).expect("eight cores");
    common::null::check("G-SUB-08", 1024, |rank| {
        let width = (rank % 8 + 1) as u16;
        let mut order = std::array::from_fn::<_, 32, _>(|i| i);
        common::null::permute(&mut order, rank / 8);
        let seen = AtomicU32::new(0);
        let duplicate = AtomicU32::new(0);
        let first = AtomicU32::new(0);
        let pool = alloc.run_pool(&grant, width, |worker| {
            let mut mask = 0;
            for i in (usize::from(worker)..32).step_by(usize::from(width)) {
                mask |= 1 << order[i];
            }
            if worker == 0 {
                first.store(mask, Ordering::SeqCst);
            }
            let previous = seen.fetch_or(mask, Ordering::SeqCst);
            duplicate.fetch_or(mask & previous, Ordering::SeqCst);
        });
        (
            pool.is_ok()
                && seen.load(Ordering::SeqCst) == u32::MAX
                && duplicate.load(Ordering::SeqCst) == 0,
            first.load(Ordering::SeqCst) != u32::MAX,
        )
    });
}

#[test]
fn g_sub_08_honest_an_8_thread_pool_runs() {
    let case = Case::new("BD-030.08", "G-SUB-08/threads/honest");
    let (alloc, _clock, l) = manual("eight-threads");
    let Ok(grant) = alloc.request(l, None, share(8, 60)) else {
        unreachable!()
    };
    let ran = AtomicU32::new(0);
    let pool = alloc.run_pool(&grant, 8, |_| {
        ran.fetch_add(1, Ordering::SeqCst);
    });
    case.check(
        pool.is_ok() && ran.load(Ordering::SeqCst) == 8,
        "8 threads ran",
        format!("{pool:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_08_planted_a_retry_storm_past_3600_s_is_stopped_and_charged() {
    let mut case = Case::new("BD-030.08", "G-SUB-08/retry-storm/planted").grant(RULE_1_1.wall, 2);
    mechanism(
        &mut case,
        "allocator reservation against the lineage's remaining wall",
    );
    // Within reservations: 1000 s each; the fourth no longer fits in the 600 s left.
    let (ran, stop, wall, breach) = storm("storm-fit", 1000, 1000, 10);
    case.check(
        ran == 3
            && matches!(
                stop,
                Some(ResourceError::LineageExhausted { remaining: 600, .. })
            )
            && wall == 3000
            && breach.is_none(),
        "3 retries charged (3000 s), the fourth stopped at admission",
        format!("plant not stopped: ran {ran}, stop {stop:?}, wall {wall}"),
        None,
    );
    // Overrunning each 1000 s reservation by 300 s: the third pushes the lineage to 3900 s, an explicit breach kept
    // in the charge, and the fourth is stopped.
    let (ran, stop, wall, breach) = storm("storm-overrun", 1000, 1300, 10);
    case.check(
        ran == 3
            && matches!(stop, Some(ResourceError::LineageExhausted { .. }))
            && wall == 3900
            && breach == Some(300),
        "the storm stops after 3900 s charged, with a 300 s breach visible",
        format!("plant not stopped: ran {ran}, stop {stop:?}, wall {wall}, breach {breach:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_08_honest_retries_inside_the_envelope_complete() {
    let case = Case::new("BD-030.08", "G-SUB-08/retry-storm/honest").grant(RULE_1_1.wall, 2);
    let (ran, stop, wall, breach) = storm("storm-honest", 600, 600, 3);
    case.check(
        ran == 3 && stop.is_none() && wall == 1800 && breach.is_none(),
        "two failures and a completing retry, 1800 s charged",
        format!("ran {ran}, stop {stop:?}, wall {wall}"),
        None,
    );
    case.pass(None);
}

fn chain(tag: &str, resume_s: u64) -> Result<u64, FchemError> {
    let (alloc, clock, l) = manual(tag);
    let mut study = ResumableStudy::new(l, "segment residual below tolerance");
    let _ = study.declare_reference(RestartReference::CheckpointFreeMultiSegment);
    let lease = study.begin_attempt(&alloc, share(2, 3000))?;
    clock.advance(Duration::from_secs(3000));
    let _ = alloc.finish_attempt(lease, AttemptReport::ended(AttemptOutcome::Cancelled));
    study.record_checkpoint(b"segment 1 state");
    let resumed = study.resume(&alloc, b"segment 1 state", share(2, resume_s))?;
    clock.advance(Duration::from_secs(resume_s));
    let _ = alloc.finish_attempt(resumed, AttemptReport::ended(AttemptOutcome::Completed));
    Ok(alloc
        .contract(l)
        .map(|c| c.charge(Currency::ElapsedWall).value)
        .unwrap_or(0))
}

#[test]
fn g_sub_08_planted_a_resumed_chain_past_the_remaining_envelope_is_refused() {
    let mut case = Case::new("BD-030.08", "G-SUB-08/resumed-chain/planted").grant(RULE_1_1.wall, 2);
    mechanism(
        &mut case,
        "ResumableStudy resume reserved against the lineage's remaining wall",
    );
    let out = chain("chain-planted", 1000);
    case.check(
        matches!(
            out,
            Err(FchemError::Resource(ResourceError::LineageExhausted {
                remaining: 600,
                ..
            }))
        ),
        "a 1000 s resume after 3000 s is refused (600 s left)",
        format!("plant not stopped: {out:?}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_08_honest_a_resume_within_the_envelope_runs() {
    let case = Case::new("BD-030.08", "G-SUB-08/resumed-chain/honest").grant(RULE_1_1.wall, 2);
    let out = chain("chain-honest", 600);
    case.check(
        out == Ok(3600),
        "3000 + 600 = 3600 s charged",
        format!("{out:?}"),
        None,
    );
    case.pass(None);
}

fn fixture(args: &[&str], rayon: Option<&str>) -> String {
    let mut cmd = Command::new(FIXTURE);
    cmd.args(args).env_remove(THREAD_ENV_EXECS);
    match rayon {
        Some(v) => cmd.env(RAYON_NUM_THREADS, v),
        None => cmd.env_remove(RAYON_NUM_THREADS),
    };
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("cannot run the fixture {FIXTURE}: {e}"));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn pids(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            l.split_whitespace()
                .find_map(|w| w.strip_prefix("pid=").map(str::to_owned))
        })
        .collect()
}

#[test]
fn g_sub_08_planted_a_bad_rayon_num_threads_execs_once_or_is_refused() {
    let mut case = Case::new("BD-030.08", "G-SUB-08/thread-env/planted");
    mechanism(&mut case, "ensure_thread_env in-place exec; enter refusal");
    for planted in [None, Some("64")] {
        let out = fixture(&["ensure", "8"], planted);
        let p = pids(&out);
        case.check(
            out.matches("start ").count() == 2
                && p.windows(2).all(|w| w[0] == w[1])
                && out.contains("ok ")
                && out.contains("execs=1 value=8"),
            format!("planted {planted:?}: one exec, same PID"),
            format!("plant not stopped: {out}"),
            None,
        );
    }
    let refused = fixture(&["enter"], None);
    case.check(
        refused.contains("refused ") && refused.matches("start ").count() == 1,
        "enter refuses an unset value without exec",
        format!("plant not stopped: {refused}"),
        None,
    );
    case.pass(None);
}

#[test]
fn g_sub_08_honest_a_correct_rayon_num_threads_runs_without_exec() {
    let case = Case::new("BD-030.08", "G-SUB-08/thread-env/honest");
    let ensured = fixture(&["ensure", "8"], Some("8"));
    let admitted = fixture(&["enter"], Some("8"));
    case.check(
        ensured.matches("start ").count() == 1
            && ensured.contains("execs=0 value=8")
            && admitted.contains("admitted ")
            && admitted.matches("start ").count() == 1,
        "no exec; entry admitted",
        format!("{ensured} / {admitted}"),
        None,
    );
    case.check(
        Envelope {
            cores: 8,
            ..RULE_1_1
        } == RULE_1_1,
        "the M0 profile's grant is RULE 1.1's 8 cores",
        "",
        None,
    );
    case.pass(None);
}

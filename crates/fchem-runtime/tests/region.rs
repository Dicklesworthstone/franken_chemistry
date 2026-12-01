//! BD-029.05: the §42.3 region tree for the M0 nodes (session, study, run, kernel).
//!
//! Green proves, on the production runtime with two workers: budgets and envelopes meet down the tree; lease
//! expiry cancels the running kernel and fences the session; a kernel panic poisons its run and cancels a
//! running sibling, and the study continues or halts by policy; a run reports terminal closure only after its
//! kernels finished, its region closed and its receipt hook committed. The receipt hook is a test hook until
//! the ledger (BD-084); the `fchemd` root and the worker-call region are not built here (M1).

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use asupersync::runtime::{JoinError, yield_now};
use asupersync::{Budget, Cx, Outcome, Time};
use common::{Case, two_worker_profile};
use fchem_runtime::envelope::{RunId, SessionId, StudyId};
use fchem_runtime::region::StudyState;
use fchem_runtime::{
    CancelCause, Envelope, FchemError, KernelEnd, Lease, Lifecycle, LineageId, RULE_1_1,
    RunClosure, RuntimeConfig, SessionRegion, StudyPolicy, enter,
};

fn lineage(tag: &[u8]) -> LineageId {
    LineageId(fs_blake3::hash_bytes(tag))
}

fn at(now: Time, d: Duration) -> Time {
    now.saturating_add_nanos(u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
}

fn lift<T>(r: Result<T, FchemError>) -> Outcome<T, FchemError> {
    match r {
        Ok(v) => Outcome::Ok(v),
        Err(e) => Outcome::Err(e),
    }
}

fn cfg() -> RuntimeConfig {
    RuntimeConfig::with_profile(two_worker_profile(1))
}

/// Spins on the checkpoint until refused; returns the spins. The cap (10 s) only stops a broken test.
fn spin_until_cancelled(cp: &mut dyn fchem_runtime::Checkpoint) -> u32 {
    let mut spins = 0;
    while spins < 10_000 && cp.checkpoint().is_ok() {
        std::thread::sleep(Duration::from_millis(1));
        spins += 1;
    }
    spins
}

/// An orchestration task's body: yields until its own `Cx` observes cancellation (true) or 10 s of runtime
/// clock pass (false). Region cancellation reaches the tasks in a region; a region handle's `cx()` is only a
/// spawning capability and does not observe it (asupersync `ChildRegion::cancel` at the pinned rev).
async fn wait_for_cancellation(cx: Cx) -> bool {
    let give_up = cx.now().saturating_add_nanos(10_000_000_000);
    while cx.now() < give_up {
        if cx.checkpoint().is_err() {
            return true;
        }
        yield_now().await;
    }
    false
}

#[test]
fn a_study_budget_is_the_meet_of_session_and_study() {
    common::bounded(
        "a_study_budget_is_the_meet_of_session_and_study",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/study_budget_meet");
            let outcome = enter(cfg(), async |cx: &Cx| {
                lift(
                    async {
                        let now = cx.now();
                        let lease = Lease {
                            expires_at: at(now, Duration::from_secs(3600)),
                        };
                        let session = SessionRegion::open(
                            cx,
                            SessionId(1),
                            lease,
                            RULE_1_1,
                            Budget::INFINITE,
                        )
                        .await?;
                        let requested =
                            Budget::new().with_deadline(at(now, Duration::from_secs(600)));
                        let study = session
                            .open_study(StudyId(1), requested, RULE_1_1, StudyPolicy::Continue)
                            .await?;
                        let observed = (
                            session.budget(),
                            study.budget(),
                            study.cx().budget(),
                            at(now, Duration::from_secs(600)),
                        );
                        study.close().await?;
                        session.close().await?;
                        Ok(observed)
                    }
                    .await,
                )
            });
            let Outcome::Ok((session, study, live, six_hundred)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            case.check(
                study == session.meet(Budget::new().with_deadline(six_hundred)),
                "meet(session, study)",
                format!("{study:?}"),
                None,
            );
            case.check(
                study.deadline == Some(six_hundred),
                "study deadline 600 s",
                format!("{study:?}"),
                None,
            );
            case.check(
                live.deadline.is_some_and(|d| d <= six_hundred),
                "the live study Cx sees <= 600 s",
                format!("{live:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_run_envelope_is_the_meet_of_its_parents() {
    common::bounded(
        "a_run_envelope_is_the_meet_of_its_parents",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/run_envelope_meet")
                .grant(Duration::from_secs(1200), 4);
            let gib = 1u64 << 30;
            let session_env = Envelope {
                mem_bytes: 8 * gib,
                cores: 8,
                wall: Duration::from_secs(3600),
            };
            let study_env = Envelope {
                mem_bytes: 16 * gib,
                cores: 4,
                wall: Duration::from_secs(1200),
            };
            let run_env = Envelope {
                mem_bytes: 2 * gib,
                cores: 8,
                wall: Duration::from_secs(3600),
            };
            let outcome = enter(cfg(), async |cx: &Cx| {
                lift(
                    async {
                        let lease = Lease {
                            expires_at: at(cx.now(), Duration::from_secs(3600)),
                        };
                        let session = SessionRegion::open(
                            cx,
                            SessionId(1),
                            lease,
                            session_env,
                            Budget::INFINITE,
                        )
                        .await?;
                        let study = session
                            .open_study(
                                StudyId(1),
                                Budget::INFINITE,
                                study_env,
                                StudyPolicy::Continue,
                            )
                            .await?;
                        let mut run = study
                            .open_run(RunId(1), lineage(b"run-env"), run_env, Budget::INFINITE)
                            .await?;
                        let envelope = run.envelope();
                        run.spawn_kernel(|_cp, kb| kb)?;
                        let closure = run.finish(cx, |_| true).await;
                        study.close().await?;
                        session.close().await?;
                        Ok((envelope, closure))
                    }
                    .await,
                )
            });
            let Outcome::Ok((envelope, closure)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            let expected = Envelope {
                mem_bytes: 2 * gib,
                cores: 4,
                wall: Duration::from_secs(1200),
            };
            case.check(
                envelope == expected,
                format!("{expected:?}"),
                format!("{envelope:?}"),
                None,
            );
            let kb = match closure.summary.kernels.as_slice() {
                [KernelEnd::Completed(kb)] => Some(*kb),
                _ => None,
            };
            let ok =
                kb.is_some_and(|kb| kb.bytes == 2 * gib && kb.wall <= Duration::from_secs(1200));
            case.check(
                ok,
                "kernel budget: 2 GiB, wall <= 1200 s",
                format!("{:?}", closure.summary.kernels),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn lease_expiry_cancels_the_subtree_and_fences_the_session() {
    common::bounded(
        "lease_expiry_cancels_the_subtree_and_fences_the_session",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/lease_expiry");
            let outcome = enter(cfg(), async |cx: &Cx| {
                lift(
                    async {
                        let lease = Lease {
                            expires_at: at(cx.now(), Duration::from_millis(300)),
                        };
                        let session = SessionRegion::open(
                            cx,
                            SessionId(1),
                            lease,
                            RULE_1_1,
                            Budget::INFINITE,
                        )
                        .await?;
                        let study = session
                            .open_study(
                                StudyId(1),
                                Budget::INFINITE,
                                RULE_1_1,
                                StudyPolicy::Continue,
                            )
                            .await?;
                        let mut run = study
                            .open_run(RunId(1), lineage(b"lease"), RULE_1_1, Budget::INFINITE)
                            .await?;
                        run.spawn_kernel(|cp, _kb| spin_until_cancelled(cp))?;
                        let mut watcher = study.cx().spawn(wait_for_cancellation).map_err(|e| {
                            FchemError::Lifecycle(Lifecycle::Runtime(format!("{e:?}")))
                        })?;
                        let closure = run.finish(cx, |_| true).await;
                        let fenced = session.check_lease();
                        let watcher_cancelled = match watcher.join(cx).await {
                            Ok(saw) => saw,
                            Err(JoinError::Cancelled(_)) => true,
                            Err(_) => false,
                        };
                        let refused = session
                            .open_study(
                                StudyId(2),
                                Budget::INFINITE,
                                RULE_1_1,
                                StudyPolicy::Continue,
                            )
                            .await
                            .err();
                        study.close().await?;
                        session.close().await?;
                        Ok((closure, fenced, watcher_cancelled, refused))
                    }
                    .await,
                )
            });
            let Outcome::Ok((closure, fenced, watcher_cancelled, refused)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            let kernel = closure.summary.kernels.first().cloned();
            case.check(
                matches!(kernel, Some(KernelEnd::Cancelled(CancelCause::Deadline))),
                "kernel Cancelled(Deadline) at the lease",
                format!("{kernel:?}"),
                None,
            );
            case.check(
                fenced && watcher_cancelled,
                "session fenced; a live task in the study region cancelled",
                format!("fenced {fenced}, watcher cancelled {watcher_cancelled}"),
                None,
            );
            case.check(
                refused == Some(FchemError::Lifecycle(Lifecycle::LeaseExpired)),
                "LeaseExpired",
                format!("{refused:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

fn poisoned_run(
    policy: StudyPolicy,
) -> Outcome<(RunClosure<u32>, StudyState, Option<FchemError>), FchemError> {
    enter(cfg(), async |cx: &Cx| {
        lift(
            async {
                let lease = Lease {
                    expires_at: at(cx.now(), Duration::from_secs(3600)),
                };
                let session =
                    SessionRegion::open(cx, SessionId(1), lease, RULE_1_1, Budget::INFINITE)
                        .await?;
                let study = session
                    .open_study(StudyId(1), Budget::INFINITE, RULE_1_1, policy)
                    .await?;
                let mut run = study
                    .open_run(RunId(1), lineage(b"poison"), RULE_1_1, Budget::INFINITE)
                    .await?;
                run.spawn_kernel(|cp, _kb| spin_until_cancelled(cp))?;
                run.spawn_kernel(|_cp, _kb| {
                    std::thread::sleep(Duration::from_millis(30));
                    panic!("planted kernel panic");
                })?;
                let closure = run.finish(cx, |_| true).await;
                let state = study.record(&closure);
                let next = study
                    .open_run::<u32>(RunId(2), lineage(b"next"), RULE_1_1, Budget::INFINITE)
                    .await;
                let next_err = match next {
                    Ok(run) => {
                        let _ = run.finish(cx, |_| true).await;
                        None
                    }
                    Err(e) => Some(e),
                };
                study.close().await?;
                session.close().await?;
                Ok((closure, state, next_err))
            }
            .await,
        )
    })
}

#[test]
fn a_kernel_panic_poisons_the_run_and_cancels_its_running_sibling() {
    common::bounded(
        "a_kernel_panic_poisons_the_run_and_cancels_its_running_sibling",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/panic_poisons_continue");
            let outcome = poisoned_run(StudyPolicy::Continue);
            let Outcome::Ok((closure, state, next_err)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            let kernels = &closure.summary.kernels;
            case.check(
                closure.poisoned,
                "run poisoned",
                format!("{kernels:?}"),
                None,
            );
            let sibling_cancelled = matches!(
                kernels.first(),
                Some(KernelEnd::Cancelled(
                    CancelCause::FailFast | CancelCause::ParentCancelled
                ))
            );
            case.check(
                sibling_cancelled,
                "running sibling Cancelled(FailFast)",
                format!("{kernels:?}"),
                None,
            );
            let panicked = matches!(kernels.get(1), Some(KernelEnd::Panicked(m)) if m.contains("planted kernel panic"));
            case.check(
                panicked,
                "second kernel Panicked",
                format!("{kernels:?}"),
                None,
            );
            case.check(
                state == StudyState::Running && next_err.is_none(),
                "study continues, next run admitted",
                format!("{state:?} {next_err:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_halt_policy_halts_the_study_after_a_poisoned_run() {
    common::bounded(
        "a_halt_policy_halts_the_study_after_a_poisoned_run",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/panic_poisons_halt");
            let outcome = poisoned_run(StudyPolicy::Halt);
            let Outcome::Ok((closure, state, next_err)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            case.check(
                closure.poisoned && state == StudyState::Halted,
                "poisoned, study Halted",
                format!("{state:?}"),
                None,
            );
            case.check(
                next_err == Some(FchemError::Lifecycle(Lifecycle::StudyHalted)),
                "StudyHalted",
                format!("{next_err:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_run_reports_closure_only_after_its_kernels_finish_and_its_receipt_commits() {
    common::bounded(
        "a_run_reports_closure_only_after_its_kernels_finish_and_its_receipt_commits",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.05", "runtime/region/closure_after_kernels");
            let done = Arc::new(AtomicBool::new(false));
            let done_in = Arc::clone(&done);
            let outcome = enter(cfg(), async move |cx: &Cx| {
                lift(
                    async {
                        let lease = Lease {
                            expires_at: at(cx.now(), Duration::from_secs(3600)),
                        };
                        let session = SessionRegion::open(
                            cx,
                            SessionId(1),
                            lease,
                            RULE_1_1,
                            Budget::INFINITE,
                        )
                        .await?;
                        let study = session
                            .open_study(
                                StudyId(1),
                                Budget::INFINITE,
                                RULE_1_1,
                                StudyPolicy::Continue,
                            )
                            .await?;
                        let mut committed = study
                            .open_run(RunId(1), lineage(b"commit"), RULE_1_1, Budget::INFINITE)
                            .await?;
                        let flag = Arc::clone(&done_in);
                        committed.spawn_kernel(move |cp, _kb| {
                            std::thread::sleep(Duration::from_millis(50));
                            let ok = cp.checkpoint().is_ok();
                            flag.store(true, Ordering::Release);
                            ok
                        })?;
                        let seen_done = Arc::clone(&done_in);
                        let mut hook_saw = None;
                        let closure = committed
                            .finish(cx, |summary| {
                                hook_saw = Some((
                                    seen_done.load(Ordering::Acquire),
                                    summary.region_closed,
                                    summary.kernels.clone(),
                                ));
                                true
                            })
                            .await;
                        // Planted: the receipt does not commit, so the run must not report terminal closure.
                        let mut uncommitted = study
                            .open_run(RunId(2), lineage(b"no-commit"), RULE_1_1, Budget::INFINITE)
                            .await?;
                        uncommitted.spawn_kernel(|_cp, _kb| true)?;
                        let not_committed = uncommitted.finish(cx, |_| false).await;
                        study.close().await?;
                        session.close().await?;
                        Ok((closure, hook_saw, not_committed))
                    }
                    .await,
                )
            });
            let Outcome::Ok((closure, hook_saw, not_committed)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            let saw = format!("{hook_saw:?}");
            let ok = matches!(&hook_saw, Some((true, true, k)) if k == &vec![KernelEnd::Completed(true)]);
            case.check(
                ok,
                "hook saw: kernel done, region closed, Completed(true)",
                &saw,
                None,
            );
            case.check(
                closure.terminal() && !closure.poisoned,
                "terminal closure",
                format!("{closure:?}"),
                None,
            );
            case.check(
                !not_committed.terminal(),
                "uncommitted receipt is not terminal",
                format!("{not_committed:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

//! BD-029.02: `enter` is the sole constructor and kernels stay Cx-free behind `run_bounded`.
//!
//! Green proves, on the production runtime: `enter` runs a closure under a declared profile and drains every
//! task spawned under it before returning; `run_bounded` hands the kernel a live `Checkpoint` and a
//! `KernelBudget` derived from `outer.meet(inner)`, stops it at a deadline or a cancelled region, and turns a
//! panic into `Outcome::Panicked`. The source scans are local stand-ins for `xtask check-substrate` (BD-019, not
//! built) and see only this checkout's text; they do not prove the rule for code added later.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use asupersync::cx::ChildRegionSpec;
use asupersync::runtime::yield_now;
use asupersync::types::CancelReason;
use asupersync::{Budget, CancelKind, Cx, Outcome};
use common::{
    Case, crate_dir, other_crate_violations, runtime_source_violations, rust_files,
    two_worker_profile, workspace_root,
};
use fchem_runtime::profile::RuntimeProfile;
use fchem_runtime::{
    Envelope, KernelBudget, LineageId, RULE_1_1, RuntimeConfig, enter, enter_attested, run_bounded,
};

fn lineage() -> LineageId {
    LineageId(fs_blake3::hash_bytes(b"tests/enter.rs"))
}

#[test]
fn enter_runs_a_closure_under_a_declared_profile() {
    common::bounded(
        "enter_runs_a_closure_under_a_declared_profile",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/declared_profile");
            let attested = enter_attested(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    cx.checkpoint().map_or_else(
                        |e| {
                            Outcome::Err(fchem_runtime::FchemError::Lifecycle(
                                fchem_runtime::Lifecycle::Runtime(e.to_string()),
                            ))
                        },
                        |()| Outcome::Ok(41 + 1),
                    )
                },
            );
            let observed = format!("{:?}", attested.value);
            case.check(
                matches!(attested.value, Outcome::Ok(42)),
                "Ok(42)",
                &observed,
                None,
            );
            let version = attested.attestation.as_ref().map(|a| a.version);
            case.check(
                version == Some(1),
                "attested version 1",
                format!("{version:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn enter_drains_every_task_spawned_under_it() {
    common::bounded(
        "enter_drains_every_task_spawned_under_it",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/drains_spawned_tasks");
            let witness = Arc::new(AtomicU64::new(0));
            let held = Arc::clone(&witness);
            let outcome = enter(
                RuntimeConfig::with_profile(two_worker_profile(1)),
                async move |cx: &Cx| {
                    for _ in 0..4 {
                        let held = Arc::clone(&held);
                        if cx
                            .spawn(move |_cx| async move {
                                for _ in 0..1_000 {
                                    held.fetch_add(1, Ordering::Relaxed);
                                    yield_now().await;
                                }
                            })
                            .is_err()
                        {
                            return Outcome::Err(fchem_runtime::FchemError::Lifecycle(
                                fchem_runtime::Lifecycle::Runtime("spawn refused".into()),
                            ));
                        }
                    }
                    drop(held);
                    Outcome::Ok(())
                },
            );
            case.check(
                matches!(outcome, Outcome::Ok(())),
                "Ok(())",
                format!("{outcome:?}"),
                None,
            );
            // Every task's future (each holding a clone) was completed or cancelled and dropped before `enter` returned.
            let strong = Arc::strong_count(&witness);
            case.check(
                strong == 1,
                "no task future alive after enter (strong count 1)",
                strong,
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_hands_the_kernel_a_checkpoint_and_kernel_budget() {
    common::bounded(
        "run_bounded_hands_the_kernel_a_checkpoint_and_kernel_budget",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/kernel_budget")
                .grant(Duration::from_secs(60), 2);
            let outcome = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    let env = Envelope {
                        mem_bytes: 1 << 30,
                        cores: 2,
                        wall: Duration::from_secs(60),
                    };
                    run_bounded(
                        cx,
                        &lineage(),
                        env,
                        Budget::new().with_cost_quota(500),
                        |cp, kb: KernelBudget| {
                            let mut passed = 0;
                            for _ in 0..3 {
                                if cp.checkpoint().is_ok() {
                                    passed += 1;
                                }
                            }
                            (passed, kb)
                        },
                    )
                },
            );
            let Outcome::Ok((passed, kb)) = outcome else {
                case.check(false, "Ok((3, kb))", format!("{outcome:?}"), None);
                unreachable!()
            };
            case.check(passed == 3, "3 checkpoints pass", passed, None);
            case.check(
                kb.bytes == 1 << 30 && kb.steps == 500,
                "bytes 1 GiB, steps 500",
                format!("{kb:?}"),
                None,
            );
            case.check(
                kb.wall <= Duration::from_secs(60) && kb.wall > Duration::ZERO,
                "0 < wall <= 60 s",
                format!("{kb:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_meets_the_callers_budget() {
    common::bounded(
        "run_bounded_meets_the_callers_budget",
        common::TEST_LIMIT,
        || {
            // The profile's envelope bounds the entry region to 120 s; a run asking for 3600 s gets at most 120 s.
            let case = Case::new("BD-029.02", "runtime/enter/outer_meet_inner")
                .grant(Duration::from_secs(120), 8);
            let mut profile = RuntimeProfile::m0("enter-test", 1);
            profile.envelope.wall = Duration::from_secs(120);
            let outcome = enter(RuntimeConfig::with_profile(profile), async |cx: &Cx| {
                let late =
                    Budget::new().with_deadline(cx.now().saturating_add_nanos(3_600_000_000_000));
                run_bounded(cx, &lineage(), RULE_1_1, late, |_cp, kb| kb.wall)
            });
            let ok = matches!(outcome, Outcome::Ok(wall) if wall <= Duration::from_secs(120));
            case.check(ok, "Ok(wall <= 120 s)", format!("{outcome:?}"), None);
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_stops_a_kernel_at_the_deadline() {
    common::bounded(
        "run_bounded_stops_a_kernel_at_the_deadline",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/deadline");
            let outcome = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    let soon =
                        Budget::new().with_deadline(cx.now().saturating_add_nanos(100_000_000));
                    run_bounded(cx, &lineage(), RULE_1_1, soon, |cp, _kb| {
                        let mut spins = 0u32;
                        // Safety cap: 10 s of spinning means the deadline was never observed.
                        while spins < 5_000 && cp.checkpoint().is_ok() {
                            std::thread::sleep(Duration::from_millis(2));
                            spins += 1;
                        }
                        spins
                    })
                },
            );
            let ok = matches!(&outcome, Outcome::Cancelled(reason) if reason.kind == CancelKind::Deadline);
            case.check(ok, "Cancelled(Deadline)", format!("{outcome:?}"), None);
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_stops_a_kernel_at_its_envelope_wall() {
    common::bounded(
        "run_bounded_stops_a_kernel_at_its_envelope_wall",
        common::TEST_LIMIT,
        || {
            // The profile and the caller's budget are unbounded within RULE 1.1; only the run envelope's 100 ms
            // wall can stop the kernel (§42.4: run start plus the remaining wall).
            let case = Case::new("BD-029.02", "runtime/enter/envelope_wall");
            let env = Envelope {
                wall: Duration::from_millis(100),
                ..RULE_1_1
            };
            let outcome = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    run_bounded(cx, &lineage(), env, Budget::INFINITE, |cp, kb| {
                        let mut spins = 0u32;
                        // Safety cap: 10 s of spinning means the envelope wall was never enforced.
                        while spins < 5_000 && cp.checkpoint().is_ok() {
                            std::thread::sleep(Duration::from_millis(2));
                            spins += 1;
                        }
                        (spins, kb)
                    })
                },
            );
            let ok = matches!(&outcome, Outcome::Cancelled(reason) if reason.kind == CancelKind::Deadline);
            case.check(
                ok,
                "Cancelled(Deadline) at the 100 ms envelope wall",
                format!("{outcome:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn a_background_run_keeps_its_priority_inside_enter() {
    common::bounded(
        "a_background_run_keeps_its_priority_inside_enter",
        common::TEST_LIMIT,
        || {
            // meet takes the higher priority, so an entry region carrying `Budget::new()`'s 128 would lift a
            // background run (64) to a study run's priority. The planted outer budget shows that lift.
            let case = Case::new("BD-029.02", "runtime/enter/entry_priority");
            let inputs = |start| fchem_runtime::RunBudgetInputs {
                run_start: start,
                envelope: RULE_1_1,
                lineage_charged: Duration::ZERO,
                study_deadline: None,
                session_deadline: None,
                cost_estimate: None,
                verb: fchem_runtime::VerbClass::Background,
            };
            let outcome = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    let run = fchem_runtime::map_run_budget(&inputs(cx.now()));
                    Outcome::Ok((
                        cx.budget().meet(run).priority,
                        Budget::new().meet(run).priority,
                    ))
                },
            );
            let Outcome::Ok((inside, planted)) = outcome else {
                case.check(false, "Ok", format!("{outcome:?}"), None);
                unreachable!()
            };
            case.check(
                inside == 64,
                "background priority 64 inside the entry region",
                inside,
                None,
            );
            case.check(
                planted == 128,
                "the planted Budget::new() outer lifts it to 128",
                planted,
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_refuses_to_start_a_kernel_in_a_cancelled_region() {
    common::bounded(
        "run_bounded_refuses_to_start_a_kernel_in_a_cancelled_region",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/cancelled_region");
            let ran = Arc::new(AtomicU64::new(0));
            let ran_in = Arc::clone(&ran);
            // Region cancellation reaches the tasks in the region, not the region handle's own `cx()` (a spawning
            // capability), so the kernel is called from a task in the region with that task's `Cx`, as `spawn_kernel`
            // does. The task blocks (no await) until it observes the cancel, then calls `run_bounded`.
            let started = Arc::new(AtomicBool::new(false));
            let started_in = Arc::clone(&started);
            let outcome = enter(
                RuntimeConfig::with_profile(two_worker_profile(1)),
                async move |cx: &Cx| {
                    let runtime_err = |e: String| {
                        Outcome::Err(fchem_runtime::FchemError::Lifecycle(
                            fchem_runtime::Lifecycle::Runtime(e),
                        ))
                    };
                    let child = match cx.open_child_region(ChildRegionSpec::inherit()).await {
                        Ok(child) => child,
                        Err(e) => return runtime_err(e.to_string()),
                    };
                    let spawned = child.cx().spawn(move |task_cx| async move {
                        started_in.store(true, Ordering::Release);
                        let mut waited = 0;
                        while task_cx.checkpoint().is_ok() && waited < 5_000 {
                            std::thread::sleep(Duration::from_millis(1));
                            waited += 1;
                        }
                        run_bounded(
                            &task_cx,
                            &lineage(),
                            RULE_1_1,
                            Budget::INFINITE,
                            |_cp, _kb| {
                                ran_in.fetch_add(1, Ordering::Relaxed);
                            },
                        )
                    });
                    let mut handle = match spawned {
                        Ok(handle) => handle,
                        Err(e) => return runtime_err(format!("{e:?}")),
                    };
                    let mut waited = 0;
                    while !started.load(Ordering::Acquire) && waited < 100_000 {
                        yield_now().await;
                        waited += 1;
                    }
                    let _ = child.cancel(CancelReason::user("test cancels the region"));
                    let joined = handle.join(cx).await;
                    let _ = child.close().await;
                    match joined {
                        Ok(outcome) => outcome,
                        Err(e) => runtime_err(format!("join: {e:?}")),
                    }
                },
            );
            let ok = matches!(&outcome, Outcome::Cancelled(_)) && ran.load(Ordering::Relaxed) == 0;
            case.check(
                ok,
                "Cancelled, kernel never ran",
                format!("{outcome:?}, ran {}", ran.load(Ordering::Relaxed)),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn run_bounded_returns_panicked_for_a_panicking_kernel() {
    common::bounded(
        "run_bounded_returns_panicked_for_a_panicking_kernel",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/kernel_panic");
            let outcome: Outcome<(), _> = enter(
                RuntimeConfig::with_profile(RuntimeProfile::m0("enter-test", 1)),
                async |cx: &Cx| {
                    run_bounded(cx, &lineage(), RULE_1_1, Budget::INFINITE, |_cp, _kb| {
                        panic!("planted kernel panic")
                    })
                },
            );
            let ok = matches!(&outcome, Outcome::Panicked(p) if p.to_string().contains("planted kernel panic"));
            case.check(
                ok,
                "Panicked(planted kernel panic)",
                format!("{outcome:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn enter_is_the_only_constructor_in_this_crate() {
    common::bounded(
        "enter_is_the_only_constructor_in_this_crate",
        common::TEST_LIMIT,
        || {
            let src = crate_dir().join("src");
            let files = rust_files(&src);
            let mut case = Case::new("BD-029.02", "runtime/enter/sole_constructor/honest");
            for (name, text) in &files {
                case = case.input_bytes(name, text.as_bytes());
            }
            let violations: Vec<String> = files
                .iter()
                .flat_map(|(n, t)| runtime_source_violations(n, t))
                .collect();
            case.check(
                violations.is_empty(),
                "no violation",
                format!("{violations:?}"),
                None,
            );
            let constructs = files
                .iter()
                .filter(|(n, t)| n == "enter.rs" && t.contains(".block_on("))
                .count();
            case.check(constructs == 1, "enter.rs calls block_on", constructs, None);
            case.pass(None);
        },
    );
}

#[test]
fn a_second_constructor_fails_the_scan() {
    common::bounded(
        "a_second_constructor_fails_the_scan",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.02", "runtime/enter/sole_constructor/planted");
            let planted_mint = "pub fn mint() -> Cx {\n    Cx::for_testing()\n}\n";
            let planted_builder =
                "fn sneak() { let rt = RuntimeBuilder::new().build(); rt.block_on(async {}); }\n";
            let planted_reexport = "pub use asupersync::Cx;\n";
            for (file, text) in [
                ("region.rs", planted_mint),
                ("budget.rs", planted_builder),
                ("lib.rs", planted_reexport),
            ] {
                let violations = runtime_source_violations(file, text);
                case.check(
                    !violations.is_empty(),
                    format!("{file}: flagged"),
                    "not flagged",
                    None,
                );
            }
            let kernel =
                other_crate_violations("fchem-molgraph", "lib.rs", "use franken_kernel::Cx;\n");
            case.check(
                !kernel.is_empty(),
                "franken_kernel flagged",
                "not flagged",
                None,
            );
            let naming = other_crate_violations(
                "fchem-elements",
                "lib.rs",
                "fn f(cx: &asupersync::Cx) {}\n",
            );
            case.check(
                !naming.is_empty(),
                "Cx named outside the five crates flagged",
                "not flagged",
                None,
            );
            case.pass(None);
        },
    );
}

/// The scans read code, not string literals (BD-029.02): a planted-defect description naming the runtime crate inside
/// a string is not a violation, and code beside, after or around a string literal on the same line still is.
/// Green does NOT prove the scan sees a token split across lines or assembled by a macro (`xtask check-substrate`'s
/// lexer, G-SUB-04, is the authority for the workspace rule).
#[test]
fn string_literals_are_blanked_and_code_beside_them_is_still_scanned() {
    common::bounded(
        "string_literals_are_blanked_and_code_beside_them_is_still_scanned",
        common::TEST_LIMIT,
        || {
            let case = Case::new(
                "BD-029.02",
                "runtime/enter/workspace_substrate/string_literals",
            );
            let quiet = [
                "    \"a `use asupersync::Cx` import in fchem-rung-network\",\n",
                "    \"a test helper minting `Cx::for_testing()` outside the runtime crate\",\n",
                "    let s = r#\"franken_kernel::Cx \"quoted\" asupersync\"#;\n",
                "    let s = b\"asupersync\";\n",
                "    let s = \"escaped \\\" quote then asupersync\";\n",
            ];
            for text in quiet {
                let v = other_crate_violations("fchem-vv", "planted/entries.rs", text);
                case.check(
                    v.is_empty(),
                    format!("string only: {text:?}"),
                    format!("{v:?}"),
                    None,
                );
            }
            let loud = [
                "let s = \"x\"; use asupersync::Cx;\n",
                "let c = '\"'; use franken_kernel::Cx;\n",
                "let c = '\\''; let cx = Cx::for_testing();\n",
                "fn f<'a>(cx: &'a asupersync::Cx) -> &'a str { \"\" }\n",
                "let s = r\"raw\"; let rt = RuntimeBuilder::new();\n",
            ];
            for text in loud {
                let v = other_crate_violations("fchem-elements", "lib.rs", text);
                case.check(
                    !v.is_empty(),
                    format!("code flagged: {text:?}"),
                    "not flagged",
                    None,
                );
            }
            case.pass(None);
        },
    );
}

#[test]
fn no_other_workspace_crate_constructs_or_names_a_cx() {
    common::bounded(
        "no_other_workspace_crate_constructs_or_names_a_cx",
        common::TEST_LIMIT,
        || {
            let crates = workspace_root().join("crates");
            let mut violations = Vec::new();
            let mut scanned = 0;
            let mut case = Case::new("BD-029.02", "runtime/enter/workspace_substrate/honest");
            let mut entries: Vec<_> = std::fs::read_dir(&crates)
                .map(|d| d.flatten().map(|e| e.path()).collect())
                .unwrap_or_default();
            entries.sort();
            for dir in entries {
                let krate = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if krate == "fchem-runtime" {
                    continue;
                }
                for (file, text) in rust_files(&dir.join("src")) {
                    scanned += 1;
                    case = case.input_bytes(&format!("{krate}/{file}"), text.as_bytes());
                    violations.extend(other_crate_violations(&krate, &file, &text));
                }
            }
            case.check(
                scanned > 0,
                "at least one other crate scanned",
                scanned,
                None,
            );
            case.check(
                violations.is_empty(),
                "no violation",
                format!("{violations:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

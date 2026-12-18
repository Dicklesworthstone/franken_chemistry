//! BD-029.08: G-VV-CG4-01, the runtime under the lab, with its planted defect PD-34 (a task that outlives its
//! region), and the §48.2 read-back of the `CONTRACT.md` conformance entry.
//!
//! Green proves, for the seeds below: the M0 region tree (session → study → run → kernels behind
//! `run_bounded`) passes the 12 oracles the lab feeds at the pinned rev, both under `lab::run` and under
//! `LabInjectionRunner` with cancellation injected at every await point; and a task left running past its
//! region's owner is caught. It does not prove "all interleavings" (§42.6), says nothing about the 12 built-in
//! oracles the lab does not feed (OPEN-VV-09, re-checked at M1), and is not the `gate_evidence` record in
//! `fchem-claims.json` (no registry exists yet; recorded as unmet).

mod common;

use asupersync::lab::{
    InjectionStrategy, InstrumentedFuture, LabInjectionConfig, LabInjectionRunner,
};
use asupersync::{Budget, Cx};
use common::{Case, crate_dir, read, read_back_entry};
use fchem_runtime::envelope::{RunId, SessionId, StudyId};
use fchem_runtime::lab::{self, fed_oracle_names};
use fchem_runtime::{KernelEnd, Lease, LineageId, RULE_1_1, SessionRegion, StudyPolicy};

const SEEDS: [u64; 4] = [0, 1, 0x00C6_4011, 0xFFFF_FFFF_FFFF_FFFF];

fn lease(cx: &Cx) -> Lease {
    Lease {
        expires_at: cx.now().saturating_add_nanos(3_600_000_000_000),
    }
}

/// The honest M0 tree: every region is closed and every kernel joined before the root returns.
async fn m0_tree(cx: Cx) -> Result<usize, String> {
    Ok(ordered_tree(cx, [0, 1, 2]).await?.len())
}

async fn ordered_tree(cx: Cx, partitions: [u64; 3]) -> Result<Vec<u64>, String> {
    let session = SessionRegion::open(&cx, SessionId(1), lease(&cx), RULE_1_1, Budget::INFINITE)
        .await
        .map_err(|e| e.to_string())?;
    let study = session
        .open_study(
            StudyId(1),
            Budget::INFINITE,
            RULE_1_1,
            StudyPolicy::Continue,
        )
        .await
        .map_err(|e| e.to_string())?;
    let mut run = study
        .open_run(
            RunId(1),
            LineageId(fs_blake3::hash_bytes(b"cg4-01")),
            RULE_1_1,
            Budget::INFINITE,
        )
        .await
        .map_err(|e| e.to_string())?;
    for k in partitions {
        run.spawn_kernel(move |cp, _kb| {
            let mut sum = 0u64;
            for i in 0..100 {
                if cp.checkpoint().is_err() {
                    break;
                }
                sum += i * k;
            }
            sum
        })
        .map_err(|e| e.to_string())?;
    }
    let closure = run.finish(&cx, |_| true).await;
    study.close().await.map_err(|e| e.to_string())?;
    session.close().await.map_err(|e| e.to_string())?;
    Ok(closure
        .summary
        .kernels
        .into_iter()
        .filter_map(|k| match k {
            KernelEnd::Completed(value) => Some(value),
            _ => None,
        })
        .collect())
}

#[test]
fn null_variants_lab_joins_the_same_three_kernels() {
    common::bounded("null_variants_lab", common::TEST_LIMIT, || {
        common::null::check("G-VV-CG4-01", 1024, |rank| {
            let mut order = [0, 1, 2];
            common::null::permute(&mut order, rank % 6);
            let settings = lab::LabRun {
                workers: 1 + rank / 6 % 8,
                ..lab::LabRun::seeded((rank / 48) as u64)
            };
            let report = lab::run_with(settings, move |cx| ordered_tree(cx, order));
            let Some(Ok(values)) = &report.value else {
                return (false, false);
            };
            // Spawn order is contractual. Treating the first result as the
            // zero partition regardless of submission order is the plant.
            (
                report.passed() && values.as_slice() == order.map(|k| k * 4950),
                values.first() != Some(&0),
            )
        });
    });
}

/// PD-34: the M0 tree, plus a task in the session region that never reaches a checkpoint; the root returns
/// without closing the session, so the task outlives every region its work belonged to.
async fn pd34_tree(cx: Cx) -> Result<usize, String> {
    let session = SessionRegion::open(&cx, SessionId(1), lease(&cx), RULE_1_1, Budget::INFINITE)
        .await
        .map_err(|e| e.to_string())?;
    session
        .cx()
        .spawn(|_cx| std::future::pending::<()>())
        .map_err(|e| format!("{e:?}"))?;
    let study = session
        .open_study(
            StudyId(1),
            Budget::INFINITE,
            RULE_1_1,
            StudyPolicy::Continue,
        )
        .await
        .map_err(|e| e.to_string())?;
    let mut run = study
        .open_run(
            RunId(1),
            LineageId(fs_blake3::hash_bytes(b"pd-34")),
            RULE_1_1,
            Budget::INFINITE,
        )
        .await
        .map_err(|e| e.to_string())?;
    run.spawn_kernel(|_cp, _kb| 1u64)
        .map_err(|e| e.to_string())?;
    let closure = run.finish(&cx, |_| true).await;
    study.close().await.map_err(|e| e.to_string())?;
    drop(session);
    Ok(closure.summary.kernels.len())
}

#[test]
fn the_fed_oracle_set_is_the_12_at_the_pinned_rev() {
    common::bounded(
        "the_fed_oracle_set_is_the_12_at_the_pinned_rev",
        common::TEST_LIMIT,
        || {
            let case = Case::new("BD-029.08", "G-VV-CG4-01/fed_oracles/honest");
            let names = fed_oracle_names();
            let expected = [
                "task_leak",
                "obligation_leak",
                "quiescence",
                "loser_drain",
                "finalizer",
                "region_tree",
                "deadline_monotone",
                "cancellation_protocol",
                "cancel_correctness",
                "down_order",
                "supervision",
                "reply_linearity",
            ];
            case.check(
                names == expected,
                format!("{expected:?}"),
                format!("{names:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

#[test]
fn cg4_01_honest_m0_tree_passes_the_12_fed_oracles() {
    common::bounded(
        "cg4_01_honest_m0_tree_passes_the_12_fed_oracles",
        common::TEST_LIMIT,
        || {
            for seed in SEEDS {
                let case = Case::new("BD-029.08", "G-VV-CG4-01/lab_run/honest").seed(seed);
                let report = lab::run(seed, m0_tree);
                let ctx = format!(
                    "seed {seed:#x}: failed {:?}, quiescent {}, end {:?}, value {:?}, violations {:?}",
                    report.failed_oracles(),
                    report.quiescent,
                    report.end,
                    report.value,
                    report.invariant_violations
                );
                case.check(
                    report.passed(),
                    "all 12 fed oracles pass, quiescent",
                    &ctx,
                    None,
                );
                case.check(
                    report.value == Some(Ok(3)),
                    "3 kernels completed",
                    &ctx,
                    None,
                );
                case.pass(None);
            }
        },
    );
}

#[test]
fn cg4_01_honest_m0_tree_passes_under_injection_at_every_await_point() {
    common::bounded(
        "cg4_01_honest_m0_tree_passes_under_injection_at_every_await_point",
        common::TEST_LIMIT,
        || {
            for seed in SEEDS {
                let case =
                    Case::new("BD-029.08", "G-VV-CG4-01/injection_all_points/honest").seed(seed);
                let config = LabInjectionConfig::new(seed)
                    .with_strategy(InjectionStrategy::AllPoints)
                    .with_all_oracles()
                    .max_steps_per_run(1_000_000);
                let report = LabInjectionRunner::new(config).run_owned(|injector| {
                    InstrumentedFuture::new(
                        async {
                            let cx = Cx::current()
                                .expect("the lab installs the task's Cx while polling it");
                            m0_tree(cx).await
                        },
                        injector,
                    )
                });
                let failures: Vec<String> =
                    report.failures().iter().map(|f| format!("{f:?}")).collect();
                let ctx = format!(
                    "seed {seed:#x}: {} await points, {} runs, failures {failures:?}",
                    report.total_await_points, report.tests_run
                );
                case.check(
                    report.all_passed(),
                    "every injection run passes, oracles clean",
                    &ctx,
                    None,
                );
                case.check(
                    report.total_await_points > 0 && report.tests_run > 0,
                    "injection points exercised",
                    &ctx,
                    None,
                );
                case.pass(None);
            }
        },
    );
}

#[test]
fn cg4_01_planted_pd34_task_outliving_its_region_fails() {
    common::bounded(
        "cg4_01_planted_pd34_task_outliving_its_region_fails",
        common::TEST_LIMIT,
        || {
            for seed in SEEDS {
                let case = Case::new("BD-029.08", "G-VV-CG4-01/lab_run/planted").seed(seed);
                let report = lab::run(seed, pd34_tree);
                let ctx = format!(
                    "seed {seed:#x}: failed {:?}, quiescent {}, end {:?}, violations {:?}",
                    report.failed_oracles(),
                    report.quiescent,
                    report.end,
                    report.invariant_violations
                );
                if report.passed() {
                    case.emit(case.failed_outcome(), None);
                    panic!("PD-34 not detected: {ctx}");
                }
                println!("PD-34 detected: {ctx}");
                case.pass(None);
            }
        },
    );
}

#[test]
fn cg4_01_planted_pd34_fails_under_the_injection_runner() {
    common::bounded(
        "cg4_01_planted_pd34_fails_under_the_injection_runner",
        common::TEST_LIMIT,
        || {
            let seed = SEEDS[2];
            let case =
                Case::new("BD-029.08", "G-VV-CG4-01/injection_all_points/planted").seed(seed);
            let config = LabInjectionConfig::new(seed)
                .with_strategy(InjectionStrategy::AllPoints)
                .with_all_oracles()
                .max_steps_per_run(200_000);
            let report = LabInjectionRunner::new(config).run_owned(|injector| {
                InstrumentedFuture::new(
                    async {
                        let cx =
                            Cx::current().expect("the lab installs the task's Cx while polling it");
                        pd34_tree(cx).await
                    },
                    injector,
                )
            });
            if report.all_passed() {
                case.emit(case.failed_outcome(), None);
                panic!(
                    "PD-34 not detected under injection: {} runs",
                    report.tests_run
                );
            }
            println!(
                "PD-34 detected under injection: {} of {} runs failed",
                report.failures, report.tests_run
            );
            case.pass(None);
        },
    );
}

#[test]
fn cg4_01_conformance_entry_reads_back() {
    common::bounded(
        "cg4_01_conformance_entry_reads_back",
        common::TEST_LIMIT,
        || {
            let contract_path = crate_dir().join("CONTRACT.md");
            let case = Case::new("BD-029.08", "G-VV-CG4-01/read_back/honest")
                .input_file("CONTRACT.md", &contract_path);
            let contract = read(&contract_path);
            let named = read_back_entry(&contract, "G-VV-CG4-01", "PD-34", &crate_dir());
            case.check(
                named.is_ok(),
                "entry with PD-34 and existing tests",
                format!("{named:?}"),
                None,
            );
            let named = named.unwrap_or_default();
            for required in [
                "tests/lab_cg4_01.rs::cg4_01_planted_pd34_task_outliving_its_region_fails",
                "tests/lab_cg4_01.rs::cg4_01_honest_m0_tree_passes_under_injection_at_every_await_point",
            ] {
                case.check(
                    named.iter().any(|n| n == required),
                    required,
                    format!("{named:?}"),
                    None,
                );
            }
            case.pass(None);
        },
    );
}

#[test]
fn cg4_01_read_back_fails_on_a_missing_entry_or_a_missing_test() {
    common::bounded(
        "cg4_01_read_back_fails_on_a_missing_entry_or_a_missing_test",
        common::TEST_LIMIT,
        || {
            let contract = read(&crate_dir().join("CONTRACT.md"));
            let case = Case::new("BD-029.08", "G-VV-CG4-01/read_back/planted");
            let removed = contract.replace(
                "Conformance entry G-VV-CG4-01",
                "Conformance entry G-VV-XXX",
            );
            let missing = read_back_entry(&removed, "G-VV-CG4-01", "PD-34", &crate_dir());
            case.check(
                missing.is_err(),
                "missing entry fails",
                format!("{missing:?}"),
                None,
            );
            let renamed = contract.replace(
                "cg4_01_planted_pd34_task_outliving_its_region_fails",
                "cg4_01_no_such_test",
            );
            let absent = read_back_entry(&renamed, "G-VV-CG4-01", "PD-34", &crate_dir());
            case.check(
                absent.is_err(),
                "a named test that does not exist fails",
                format!("{absent:?}"),
                None,
            );
            let no_defect = contract.replace("PD-34", "PD-00");
            let undefected = read_back_entry(&no_defect, "G-VV-CG4-01", "PD-34", &crate_dir());
            case.check(
                undefected.is_err(),
                "an entry without PD-34 fails",
                format!("{undefected:?}"),
                None,
            );
            case.pass(None);
        },
    );
}

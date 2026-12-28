//! BD-027.01: the aggregator of `cargo xtask ci` (plan §46.1, §47.5).
//!
//! Every check runs and is collected: a failure is named, a check that cannot start or panics is a failure (never a
//! skip), a MISSING check fails naming its owner, a check past its own timeout is stopped (its process group killed) and
//! named, an rch refusal is `Unavailable` (exit 3, blocked, never green). The outcome set (each check's outcome, the
//! failed names, the exit code) is independent of the order checks are registered in and of the number of jobs:
//! 1000 seeded cases (master seed `FCHEM_PROP_SEED`, logged on failure).
//!
//! Green does NOT prove anything about a real check's verdict.

mod ci_support;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ci_support::scratch;
use xtask::ci::aggregate::{
    CheckSpec, Invocation, Outcome, RunEnv, StepOutput, exit_code, failed, run_checks,
};

fn env(dir: &std::path::Path) -> RunEnv {
    RunEnv {
        xtask: PathBuf::from("/nonexistent/xtask"),
        cwd: dir.to_path_buf(),
        env: Vec::new(),
    }
}

fn in_process(name: &str, code: i32) -> CheckSpec {
    CheckSpec {
        name: name.to_owned(),
        invocation: Invocation::InProcess(Arc::new(move || StepOutput {
            code,
            stdout: String::new(),
            stderr: if code == 0 {
                String::new()
            } else {
                format!("planted finding {code}\n")
            },
        })),
        timeout: Duration::from_secs(30),
    }
}

fn sh(name: &str, body: &str, timeout_s: u64) -> CheckSpec {
    CheckSpec {
        name: name.to_owned(),
        invocation: Invocation::Program {
            program: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_owned(), body.to_owned()],
        },
        timeout: Duration::from_secs(timeout_s),
    }
}

#[test]
fn every_failure_is_named_and_results_keep_registration_order() {
    let dir = scratch("agg-named");
    let specs = vec![
        in_process("a-pass", 0),
        in_process("b-fail", 1),
        sh("c-child-fail", "echo planted >&2; exit 4", 30),
        sh("d-child-pass", "exit 0", 30),
        CheckSpec {
            name: "e-missing".into(),
            invocation: Invocation::Missing {
                owner: "BD-020".into(),
            },
            timeout: Duration::from_secs(1),
        },
    ];
    let results = run_checks(&specs, &env(&dir), 3, None);
    let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "a-pass",
            "b-fail",
            "c-child-fail",
            "d-child-pass",
            "e-missing"
        ]
    );
    assert_eq!(results[2].outcome, Outcome::Fail { code: 4 });
    assert!(results[2].stderr.contains("planted"));
    assert_eq!(
        results[4].outcome.cause(),
        "MISSING: the check does not exist yet (owner BD-020)"
    );
    assert_eq!(
        failed(&results).into_iter().collect::<Vec<_>>(),
        ["b-fail", "c-child-fail", "e-missing"]
    );
    assert_eq!(exit_code(&results), 1);
}

#[test]
fn a_check_that_cannot_start_or_panics_is_a_failure_not_a_skip() {
    let dir = scratch("agg-cannot");
    let specs = vec![
        CheckSpec {
            name: "no-binary".into(),
            invocation: Invocation::Program {
                program: dir.join("absent"),
                args: Vec::new(),
            },
            timeout: Duration::from_secs(10),
        },
        CheckSpec {
            name: "no-xtask".into(),
            invocation: Invocation::Xtask(vec!["check-schedule".into()]),
            timeout: Duration::from_secs(10),
        },
        CheckSpec {
            name: "panics".into(),
            invocation: Invocation::InProcess(Arc::new(|| panic!("planted panic"))),
            timeout: Duration::from_secs(10),
        },
        sh(
            "child-panics",
            "echo \"thread 'main' panicked at src/main.rs:1:1:\" >&2; echo planted >&2; exit 101",
            10,
        ),
    ];
    let r = run_checks(&specs, &env(&dir), 2, None);
    assert!(
        matches!(r[0].outcome, Outcome::CannotStart(_)),
        "{:?}",
        r[0].outcome
    );
    assert!(
        matches!(r[1].outcome, Outcome::CannotStart(_)),
        "{:?}",
        r[1].outcome
    );
    assert_eq!(r[2].outcome, Outcome::Panicked("planted panic".into()));
    assert!(
        matches!(r[3].outcome, Outcome::Panicked(_)),
        "{:?}",
        r[3].outcome
    );
    assert!(
        r.iter()
            .all(|x| x.outcome.is_failure() && x.outcome.log_outcome() == "FAIL")
    );
    assert_eq!(exit_code(&r), 1);
}

#[test]
fn a_check_past_its_timeout_is_stopped_with_its_children() {
    let dir = scratch("agg-timeout");
    let t = Instant::now();
    let r = run_checks(
        &[sh("sleeps", "sleep 60 & sleep 60; wait", 1)],
        &env(&dir),
        1,
        None,
    );
    assert!(t.elapsed() < Duration::from_secs(30), "{:?}", t.elapsed());
    assert_eq!(r[0].outcome, Outcome::TimedOut("check timeout 1 s".into()));
}

/// The leader's end alone would also give `TimedOut`. A child that lived on shows itself by the file it writes.
#[test]
fn no_child_of_a_timed_out_check_lives_on() {
    let dir = scratch("agg-timeout-children");
    let (started, late) = (dir.join("started"), dir.join("late"));
    let body = format!(
        "(touch '{}'; sleep 6; touch '{}') & sleep 60",
        started.display(),
        late.display()
    );
    let r = run_checks(&[sh("leaves a child", &body, 3)], &env(&dir), 1, None);
    assert_eq!(r[0].outcome, Outcome::TimedOut("check timeout 3 s".into()));
    assert!(
        started.exists(),
        "the child never ran, so this shows nothing"
    );
    std::thread::sleep(Duration::from_secs(6));
    assert!(!late.exists(), "a child of the check outlived its group");
}

#[test]
fn an_rch_refusal_is_unavailable_and_blocks_without_failing() {
    let dir = scratch("agg-rch");
    let refusal = "echo '[RCH] remote required; refusing local fallback (planted)' >&2; exit 103";
    let r = run_checks(
        &[sh("blocked", refusal, 10), in_process("ok", 0)],
        &env(&dir),
        2,
        None,
    );
    assert!(
        matches!(&r[0].outcome, Outcome::Unavailable(l) if l.contains("refusing local fallback"))
    );
    assert!(failed(&r).is_empty());
    assert_eq!(exit_code(&r), 3);
    let r = run_checks(
        &[sh("blocked", refusal, 10), in_process("bad", 1)],
        &env(&dir),
        2,
        None,
    );
    assert_eq!(
        exit_code(&r),
        1,
        "a real failure outranks a blocked build path"
    );
}

/// SplitMix64 (std only).
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

#[test]
fn the_outcome_set_is_independent_of_order_and_jobs_over_1000_seeded_cases() {
    let master: u64 = std::env::var("FCHEM_PROP_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x00C1_0027);
    let dir = scratch("agg-order");
    let env = env(&dir);
    let mut rng = SplitMix(master);
    for case in 0..1000u64 {
        let n = 1 + rng.below(7) as usize;
        let specs: Vec<CheckSpec> = (0..n)
            .map(|i| {
                let name = format!("c{i}");
                match rng.below(4) {
                    0 | 1 => in_process(&name, 0),
                    2 => in_process(&name, 1 + rng.below(3) as i32),
                    _ => CheckSpec {
                        name,
                        invocation: Invocation::Missing {
                            owner: "BD-999".into(),
                        },
                        timeout: Duration::from_secs(1),
                    },
                }
            })
            .collect();
        let mut shuffled = specs.clone();
        for i in (1..shuffled.len()).rev() {
            shuffled.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let jobs = 1 + rng.below(8) as usize;
        let a = run_checks(&specs, &env, 1, None);
        let b = run_checks(&shuffled, &env, jobs, None);
        let set = |r: &[xtask::ci::aggregate::CheckResult]| {
            r.iter()
                .map(|x| (x.name.clone(), x.outcome.clone()))
                .collect::<BTreeMap<_, _>>()
        };
        assert_eq!(
            (set(&a), failed(&a), exit_code(&a)),
            (set(&b), failed(&b), exit_code(&b)),
            "case {case} (FCHEM_PROP_SEED={master}, jobs {jobs})"
        );
        assert_eq!(
            b.iter().map(|x| &x.name).collect::<Vec<_>>(),
            shuffled.iter().map(|s| &s.name).collect::<Vec<_>>()
        );
    }
}

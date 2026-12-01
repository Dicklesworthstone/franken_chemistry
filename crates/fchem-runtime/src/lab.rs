//! The lab entry: `lab::run(seed, f) -> LabReport<T>` over asupersync's `LabRuntime` (§42.2, §42.6; CG4-01).
//!
//! The lab gives virtual time and seeded scheduling: the same seed reproduces the same schedule. It qualifies
//! orchestration only, and a passing report means "no failure for this seed", never "all interleavings" (§42.6).
//! Each report reads the 12 oracles the lab runtime feeds (`LAB_RUNTIME_FED_ORACLE_NAMES` at the pinned
//! revision); the other 12 built-in oracles are reported but not fed, so no claim rests on them (OPEN-VV-09).

use std::future::Future;

use asupersync::lab::oracle::LAB_RUNTIME_FED_ORACLE_NAMES;
use asupersync::lab::{LabConfig, LabRuntime};
use asupersync::runtime::JoinError;
use asupersync::{Budget, Cx};

/// Lab step bound when the caller gives none (asupersync's own default).
pub const DEFAULT_MAX_STEPS: u64 = 100_000;

/// How the lab's root task ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LabTaskEnd {
    /// It returned a value.
    Completed,
    /// It was cancelled (the cancel kind, debug-rendered).
    Cancelled(String),
    /// It panicked (the message).
    Panicked(String),
    /// It had not finished when the lab stopped (step bound or no runnable work).
    Unfinished,
}

/// One oracle's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleVerdict {
    /// Oracle name.
    pub name: String,
    /// No violation.
    pub passed: bool,
    /// The violation, if any.
    pub violation: Option<String>,
}

/// What one lab run produced. Two runs with the same seed and closure produce equal reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabReport<T> {
    /// The lab seed.
    pub seed: u64,
    /// The root task's value, when it completed.
    pub value: Option<T>,
    /// How the root task ended.
    pub end: LabTaskEnd,
    /// No live task, region or obligation remained.
    pub quiescent: bool,
    /// Scheduler steps taken.
    pub steps: u64,
    /// Virtual time at the end, in nanoseconds.
    pub now_nanos: u64,
    /// Trace events recorded.
    pub trace_len: usize,
    /// Canonical (Foata) trace fingerprint.
    pub trace_fingerprint: u64,
    /// Trace certificate: event hash.
    pub event_hash: u64,
    /// Trace certificate: event count.
    pub event_count: u64,
    /// Trace certificate: schedule hash.
    pub schedule_hash: u64,
    /// The 12 fed oracles, in `LAB_RUNTIME_FED_ORACLE_NAMES` order; a missing one is recorded as failed.
    pub fed_oracles: Vec<OracleVerdict>,
    /// Names of reported-but-unfed oracles that nevertheless failed.
    pub unfed_failed: Vec<String>,
    /// Runtime invariant violations reported by the lab.
    pub invariant_violations: Vec<String>,
}

impl<T> LabReport<T> {
    /// Quiescent, all 12 fed oracles present and passing, and no invariant violation.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.quiescent
            && self.fed_oracles.len() == LAB_RUNTIME_FED_ORACLE_NAMES.len()
            && self.fed_oracles.iter().all(|v| v.passed)
            && self.invariant_violations.is_empty()
    }

    /// The fed oracles that failed.
    #[must_use]
    pub fn failed_oracles(&self) -> Vec<&str> {
        self.fed_oracles
            .iter()
            .filter(|v| !v.passed)
            .map(|v| v.name.as_str())
            .collect()
    }
}

/// The 12 oracle names the lab runtime feeds at the pinned revision.
#[must_use]
pub fn fed_oracle_names() -> &'static [&'static str] {
    LAB_RUNTIME_FED_ORACLE_NAMES
}

/// Lab run settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabRun {
    /// Schedule seed.
    pub seed: u64,
    /// Step bound.
    pub max_steps: u64,
    /// Virtual workers.
    pub workers: usize,
}

impl LabRun {
    /// One worker, the default step bound.
    #[must_use]
    pub const fn seeded(seed: u64) -> Self {
        Self {
            seed,
            max_steps: DEFAULT_MAX_STEPS,
            workers: 1,
        }
    }
}

/// Runs `f` as the root task of a fresh lab runtime under `seed` and reports.
///
/// The plan's sketch takes `impl AsyncFnOnce(&Cx) -> T`; the lab's task API needs a `Send + 'static` future,
/// which an `AsyncFnOnce` bound cannot promise on this toolchain, so `f` receives the task's own `Cx` by value.
pub fn run<T, F, Fut>(seed: u64, f: F) -> LabReport<T>
where
    F: FnOnce(Cx) -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    run_with(LabRun::seeded(seed), f)
}

/// [`run`] with explicit settings. Leaks and futurelocks are reported in the report, not raised as panics.
pub fn run_with<T, F, Fut>(settings: LabRun, f: F) -> LabReport<T>
where
    F: FnOnce(Cx) -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let config = LabConfig::new(settings.seed)
        .max_steps(settings.max_steps)
        .worker_count(settings.workers)
        .panic_on_leak(false)
        .panic_on_futurelock(false);
    let mut lab = LabRuntime::new(config);
    let root = lab.state.create_root_region(Budget::INFINITE);
    let created = lab.state.create_task(root, Budget::INFINITE, async move {
        let cx = Cx::current().expect("the lab installs the task's Cx while polling it");
        f(cx).await
    });
    let (task, mut handle) = match created {
        Ok(pair) => pair,
        Err(e) => {
            let mut report = empty_report(settings.seed, lab.run_until_quiescent_with_report());
            report.end = LabTaskEnd::Panicked(format!("lab task creation failed: {e:?}"));
            return report;
        }
    };
    lab.scheduler.lock().schedule(task, 0);
    let run = lab.run_until_quiescent_with_report();
    let mut report = empty_report(settings.seed, run);
    match handle.try_join() {
        Ok(Some(value)) => {
            report.value = Some(value);
            report.end = LabTaskEnd::Completed;
        }
        Ok(None) | Err(JoinError::PolledAfterCompletion) => report.end = LabTaskEnd::Unfinished,
        Err(JoinError::Cancelled(reason)) => {
            report.end = LabTaskEnd::Cancelled(format!("{:?}", reason.kind))
        }
        Err(JoinError::Panicked(payload)) => {
            report.end = LabTaskEnd::Panicked(format!("{payload}"))
        }
    }
    report
}

/// Converts an asupersync run report into the fed-oracle view, without a value.
pub(crate) fn empty_report<T>(
    seed: u64,
    run: asupersync::lab::runtime::LabRunReport,
) -> LabReport<T> {
    let fed_oracles = LAB_RUNTIME_FED_ORACLE_NAMES
        .iter()
        .map(|name| {
            match run
                .oracle_report
                .entries
                .iter()
                .find(|e| e.invariant == *name)
            {
                Some(entry) => OracleVerdict {
                    name: (*name).to_string(),
                    passed: entry.passed,
                    violation: entry.violation.clone(),
                },
                None => OracleVerdict {
                    name: (*name).to_string(),
                    passed: false,
                    violation: Some("oracle missing from the lab report".to_string()),
                },
            }
        })
        .collect();
    let unfed_failed = run
        .oracle_report
        .entries
        .iter()
        .filter(|e| !e.passed && !LAB_RUNTIME_FED_ORACLE_NAMES.contains(&e.invariant.as_str()))
        .map(|e| e.invariant.clone())
        .collect();
    LabReport {
        seed,
        value: None,
        end: LabTaskEnd::Unfinished,
        quiescent: run.quiescent,
        steps: run.steps_total,
        now_nanos: run.now_nanos,
        trace_len: run.trace_len,
        trace_fingerprint: run.trace_fingerprint,
        event_hash: run.trace_certificate.event_hash,
        event_count: run.trace_certificate.event_count,
        schedule_hash: run.trace_certificate.schedule_hash,
        fed_oracles,
        unfed_failed,
        invariant_violations: run.invariant_violations,
    }
}

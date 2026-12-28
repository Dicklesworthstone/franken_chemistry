//! The `cargo xtask ci` aggregator (BD-027.01; plan §46.5, §47.5; R3X review, AR04).
//!
//! A registered check is a [`CheckSpec`]: a name, an [`Invocation`] and a timeout. [`run_checks`] runs every spec in
//! sequence or in bounded parallel on at most [`MAX_JOBS`] threads and returns one [`CheckResult`] per spec, in
//! registry order. A check runs as a child process (a subcommand of this xtask binary, or another program) or, for
//! the no-GitHub-Actions check and test fixtures, as an in-process function on its own thread.
//!
//! Fail closed. A non-zero exit, a panic, a timeout, a check that cannot start and a check the plan lists that does
//! not exist yet ([`Invocation::Missing`]) are each a failure with its cause, never a pass and never a skip. One
//! outcome is neither: `Unavailable`, when the rch build path refused the run (§46.1). The bead is then blocked, never
//! failed, and the run is still not green ([`exit_code`] 3).
//!
//! A child runs in its own process group. At its deadline the whole group is killed with `kill -KILL -- -<pgid>`
//! (the std route §46.6 names) and the check is recorded as timed out, naming the limit that fired (the check's own or
//! its lane's). An in-process check that outlives its deadline is recorded the same way; its thread is left to finish on
//! its own, because std cannot stop a thread.
//!
//! What green does NOT prove: that a check saw what it cannot see (each check prints its own NOT-checked list), that a
//! child stayed inside RULE 1.1's memory or core caps (cooperative here, §46.6), or anything about another host or ISA.

use std::collections::BTreeSet;
use std::fmt;
use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// RULE 1.1's core ceiling: at most this many checks run at once.
pub const MAX_JOBS: usize = 8;
/// Output lines kept for a failure's report.
pub const TAIL_LINES: usize = 20;
/// How long the output readers may run on after a child exits (a grandchild holding the pipe open).
const DRAIN_GRACE: Duration = Duration::from_secs(5);
/// Poll interval while a child runs.
const POLL: Duration = Duration::from_millis(20);

/// What an in-process check returns: its exit code (0 pass, non-zero finding) and its output.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepOutput {
    /// 0 on a pass, non-zero on a finding.
    pub code: i32,
    /// What it printed for a pass.
    pub stdout: String,
    /// What it printed for a finding.
    pub stderr: String,
}

/// An in-process check.
pub type InProcessFn = Arc<dyn Fn() -> StepOutput + Send + Sync>;

/// How a check runs.
#[derive(Clone)]
pub enum Invocation {
    /// `<xtask binary> <args…>`: a subcommand of this binary as a child process.
    Xtask(Vec<String>),
    /// Another program as a child process (`cargo test` of a battery, a fixture script).
    Program {
        /// The program.
        program: PathBuf,
        /// Its arguments.
        args: Vec<String>,
    },
    /// An in-process function on its own thread; a panic is caught and recorded.
    InProcess(InProcessFn),
    /// A check the plan lists that does not exist yet: a named failure carrying its owning bead, never a skip.
    Missing {
        /// The bead that builds it.
        owner: String,
    },
}

impl fmt::Debug for Invocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Invocation::Xtask(args) => write!(f, "Xtask({args:?})"),
            Invocation::Program { program, args } => {
                write!(f, "Program({} {args:?})", program.display())
            }
            Invocation::InProcess(_) => f.write_str("InProcess"),
            Invocation::Missing { owner } => write!(f, "Missing({owner})"),
        }
    }
}

impl Invocation {
    /// The command line as the log records it (`xtask check-schedule`, `cargo test …`, `in-process`).
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Invocation::Xtask(args) => format!("xtask {}", args.join(" ")),
            Invocation::Program { program, args } => {
                let name = program.file_name().map_or_else(
                    || program.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                format!("{name} {}", args.join(" "))
            }
            Invocation::InProcess(_) => "in-process".to_owned(),
            Invocation::Missing { owner } => format!("missing (owner {owner})"),
        }
    }
}

/// One registered check.
#[derive(Debug, Clone)]
pub struct CheckSpec {
    /// Its name in the log (`check-schedule`).
    pub name: String,
    /// How it runs.
    pub invocation: Invocation,
    /// Its own wall limit.
    pub timeout: Duration,
}

/// How a check ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Exit 0.
    Pass,
    /// A non-zero exit (a finding, or a usage or I/O error: both fail).
    Fail {
        /// The exit code (`-1` when a signal ended it).
        code: i32,
    },
    /// It panicked; the panic message.
    Panicked(String),
    /// It outlived a limit, which is named (the check's own or its lane's).
    TimedOut(String),
    /// It could not start; why.
    CannotStart(String),
    /// The plan lists it and it does not exist yet.
    Missing {
        /// The bead that builds it.
        owner: String,
    },
    /// The rch build path refused it (§46.1): blocked, never failed, never green.
    Unavailable(String),
}

impl Outcome {
    /// A completed suite can report individual successes alongside another test's failure.
    /// A signal has no exit status and leaves only partial output.
    pub(super) fn completed_suite(&self) -> bool {
        matches!(self, Outcome::Pass | Outcome::Fail { code: 0.. })
    }

    /// Whether this outcome fails the run (everything except a pass and an `Unavailable` build path).
    #[must_use]
    pub fn is_failure(&self) -> bool {
        !matches!(self, Outcome::Pass | Outcome::Unavailable(_))
    }

    /// The §56.0 non-journey outcome word: `PASS`, `Unavailable` or `FAIL`.
    #[must_use]
    pub fn log_outcome(&self) -> &'static str {
        match self {
            Outcome::Pass => "PASS",
            Outcome::Unavailable(_) => "Unavailable",
            _ => "FAIL",
        }
    }

    /// A one-line cause.
    #[must_use]
    pub fn cause(&self) -> String {
        match self {
            Outcome::Pass => "pass".to_owned(),
            Outcome::Fail { code } => format!("exit {code}"),
            Outcome::Panicked(msg) => format!("panicked: {msg}"),
            Outcome::TimedOut(limit) => format!("timed out: {limit}"),
            Outcome::CannotStart(why) => format!("cannot start: {why}"),
            Outcome::Missing { owner } => {
                format!("MISSING: the check does not exist yet (owner {owner})")
            }
            Outcome::Unavailable(why) => format!("build path Unavailable (§46.1): {why}"),
        }
    }
}

/// One check's result.
#[derive(Debug, Clone)]
pub struct CheckResult {
    /// The check's name.
    pub name: String,
    /// How it ended.
    pub outcome: Outcome,
    /// Wall time.
    pub elapsed: Duration,
    /// Its standard output.
    pub stdout: String,
    /// Its standard error.
    pub stderr: String,
}

impl CheckResult {
    /// The last `n` lines of its output (stdout, then stderr).
    #[must_use]
    pub fn tail(&self, n: usize) -> String {
        let text = format!("{}{}", self.stdout, self.stderr);
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(n)..].join("\n")
    }

    /// `b3:` digest of everything it printed (stdout, a NUL, stderr).
    #[must_use]
    pub fn output_digest(&self) -> String {
        let mut bytes = self.stdout.as_bytes().to_vec();
        bytes.push(0);
        bytes.extend_from_slice(self.stderr.as_bytes());
        crate::journey::b3::digest(&bytes)
    }
}

/// Where and how child checks run.
#[derive(Debug, Clone)]
pub struct RunEnv {
    /// The xtask binary [`Invocation::Xtask`] runs.
    pub xtask: PathBuf,
    /// The working directory of every child.
    pub cwd: PathBuf,
    /// Environment set on every child (thread caps, `FCHEM_GIT_REV`, …).
    pub env: Vec<(String, String)>,
}

/// A deadline shared by every check of a run, named for the failure it causes (`lane `nightly` timeout 3600 s`).
#[derive(Debug, Clone)]
pub struct Deadline {
    /// When it fires.
    pub at: Instant,
    /// What it is.
    pub label: String,
}

/// A child process's result.
#[derive(Debug, Clone, Default)]
pub struct ProcessRun {
    /// Its exit code; `None` when a signal ended it.
    pub code: Option<i32>,
    /// Whether it was killed at its deadline.
    pub timed_out: bool,
    /// Its standard output.
    pub stdout: String,
    /// Its standard error.
    pub stderr: String,
}

fn reader(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        loop {
            match pipe.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    rx
}

fn drain(rx: &mpsc::Receiver<Vec<u8>>, until: Instant, out: &mut Vec<u8>) {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(chunk) => out.extend_from_slice(&chunk),
            Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout) => break,
        }
    }
}

/// The arguments that kill group `pgid`. The `--` is needed: without it procps 4.0.1 to 4.0.4 take the negative number for
/// an option and signal `-<first digit>`, which for a number that starts with 1 is every process of the user, and procps
/// 3.3.17 signals the caller's own group (fc-bd-001-cdpla).
fn group_kill_args(pgid: u32) -> [String; 3] {
    ["-KILL".to_owned(), "--".to_owned(), format!("-{pgid}")]
}

fn kill_group(child: &mut Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(group_kill_args(child.id()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
}

/// Run `program args` under `env` for at most `timeout`; at the deadline its process group is killed.
///
/// # Errors
/// The program cannot be started.
pub fn run_process(
    program: &Path,
    args: &[String],
    env: &RunEnv,
    timeout: Duration,
) -> Result<ProcessRun, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(&env.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in &env.env {
        cmd.env(k, v);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        cmd.process_group(0);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("`{}`: {e}", program.display()))?;
    let out_rx = child.stdout.take().map(reader);
    let err_rx = child.stderr.take().map(reader);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let start = Instant::now();
    let (status, timed_out) = loop {
        if let Some(rx) = &out_rx {
            while let Ok(chunk) = rx.try_recv() {
                stdout.extend_from_slice(&chunk);
            }
        }
        if let Some(rx) = &err_rx {
            while let Ok(chunk) = rx.try_recv() {
                stderr.extend_from_slice(&chunk);
            }
        }
        match child.try_wait() {
            Ok(Some(status)) => break (Some(status), false),
            Ok(None) if start.elapsed() >= timeout => {
                kill_group(&mut child);
                break (child.wait().ok(), true);
            }
            Ok(None) => std::thread::sleep(POLL.min(timeout.saturating_sub(start.elapsed()))),
            Err(_) => {
                kill_group(&mut child);
                break (child.wait().ok(), false);
            }
        }
    };
    let until = Instant::now() + DRAIN_GRACE;
    if let Some(rx) = &out_rx {
        drain(rx, until, &mut stdout);
    }
    if let Some(rx) = &err_rx {
        drain(rx, until, &mut stderr);
    }
    Ok(ProcessRun {
        code: status.and_then(|s| s.code()),
        timed_out,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// The rch refusal line in a failed child's output, if any: the build path was `Unavailable` (§46.1), not the check.
/// rch prints its refusals as `[RCH…] … refus…` lines (e.g. `[RCH] remote required; refusing local fallback (…)`).
#[must_use]
pub fn build_path_refusal(stdout: &str, stderr: &str) -> Option<String> {
    stderr.lines().chain(stdout.lines()).find_map(|line| {
        let t = line.trim();
        let disk_refusal = t.starts_with("[RCH] remote ")
            && t.contains(" stopped [RCH-E330]: remote_build_disk_budget_exceeded: admission");
        (disk_refusal || (t.starts_with("[RCH") && t.to_ascii_lowercase().contains("refus")))
            .then(|| t.to_owned())
    })
}

/// The panic message in a child's standard error (`thread '…' panicked at <loc>:` and the line after it).
#[must_use]
pub fn panic_message(stderr: &str) -> Option<String> {
    let lines: Vec<&str> = stderr.lines().collect();
    lines
        .iter()
        .position(|l| l.contains("panicked at"))
        .map(|i| {
            let at = lines[i].trim();
            match lines.get(i + 1) {
                Some(next) if !next.trim().is_empty() => format!("{at} {}", next.trim()),
                _ => at.to_owned(),
            }
        })
}

/// Classify a finished child: a pass, an `Unavailable` build path, a panic, a timeout or a failure.
#[must_use]
pub fn classify_process(run: &ProcessRun, limit: &str) -> Outcome {
    if run.timed_out {
        return Outcome::TimedOut(limit.to_owned());
    }
    match run.code {
        Some(0) => Outcome::Pass,
        code => {
            if let Some(line) = build_path_refusal(&run.stdout, &run.stderr) {
                Outcome::Unavailable(line)
            } else if let Some(msg) = panic_message(&run.stderr) {
                Outcome::Panicked(msg)
            } else {
                Outcome::Fail {
                    code: code.unwrap_or(-1),
                }
            }
        }
    }
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "a non-string panic payload".to_owned()
    }
}

fn run_in_process(f: &InProcessFn, timeout: Duration, limit: &str) -> (Outcome, String, String) {
    let (tx, rx) = mpsc::channel();
    let f = Arc::clone(f);
    let spawned = std::thread::Builder::new()
        .name("ci-in-process".to_owned())
        .spawn(move || {
            let r = catch_unwind(AssertUnwindSafe(|| f()));
            let _ = tx.send(r.map_err(|p| panic_text(p.as_ref())));
        });
    if let Err(e) = spawned {
        return (
            Outcome::CannotStart(e.to_string()),
            String::new(),
            String::new(),
        );
    }
    match rx.recv_timeout(timeout) {
        Ok(Ok(out)) => {
            let outcome = if out.code == 0 {
                Outcome::Pass
            } else {
                Outcome::Fail { code: out.code }
            };
            (outcome, out.stdout, out.stderr)
        }
        Ok(Err(msg)) => (Outcome::Panicked(msg), String::new(), String::new()),
        Err(RecvTimeoutError::Timeout) => (
            Outcome::TimedOut(limit.to_owned()),
            String::new(),
            String::new(),
        ),
        Err(RecvTimeoutError::Disconnected) => (
            Outcome::Panicked("the check's thread ended without a result".to_owned()),
            String::new(),
            String::new(),
        ),
    }
}

/// Run one check, honouring its own timeout and the run's `deadline`.
#[must_use]
pub fn run_check(spec: &CheckSpec, env: &RunEnv, deadline: Option<&Deadline>) -> CheckResult {
    let start = Instant::now();
    let own = format!("check timeout {} s", spec.timeout.as_secs());
    let (timeout, limit) = match deadline {
        Some(d) => {
            let left = d.at.saturating_duration_since(start);
            if left < spec.timeout {
                (left, d.label.clone())
            } else {
                (spec.timeout, own)
            }
        }
        None => (spec.timeout, own),
    };
    let done = |outcome, stdout, stderr| CheckResult {
        name: spec.name.clone(),
        outcome,
        elapsed: start.elapsed(),
        stdout,
        stderr,
    };
    if let Invocation::Missing { owner } = &spec.invocation {
        return done(
            Outcome::Missing {
                owner: owner.clone(),
            },
            String::new(),
            String::new(),
        );
    }
    if timeout.is_zero() {
        return done(
            Outcome::TimedOut(format!(
                "{limit}: reached before the check started (split the lane, §46.5)"
            )),
            String::new(),
            String::new(),
        );
    }
    let child = |program: &Path, args: &[String]| match run_process(program, args, env, timeout) {
        Ok(run) => {
            let outcome = classify_process(&run, &limit);
            done(outcome, run.stdout, run.stderr)
        }
        Err(why) => done(Outcome::CannotStart(why), String::new(), String::new()),
    };
    match &spec.invocation {
        Invocation::Xtask(args) => child(&env.xtask, args),
        Invocation::Program { program, args } => child(program, args),
        Invocation::InProcess(f) => {
            let (outcome, stdout, stderr) = run_in_process(f, timeout, &limit);
            done(outcome, stdout, stderr)
        }
        Invocation::Missing { .. } => unreachable!("handled above"),
    }
}

/// Run every spec on at most `jobs` threads (clamped to `1..=MAX_JOBS`); results come back in `specs` order.
#[must_use]
pub fn run_checks(
    specs: &[CheckSpec],
    env: &RunEnv,
    jobs: usize,
    deadline: Option<&Deadline>,
) -> Vec<CheckResult> {
    let jobs = jobs.clamp(1, MAX_JOBS).min(specs.len().max(1));
    let next = Mutex::new(0usize);
    let slots: Mutex<Vec<Option<CheckResult>>> = Mutex::new(vec![None; specs.len()]);
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                loop {
                    let i = {
                        let mut n = next
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let i = *n;
                        *n += 1;
                        i
                    };
                    let Some(spec) = specs.get(i) else { break };
                    let r = run_check(spec, env, deadline);
                    slots
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)[i] = Some(r);
                }
            });
        }
    });
    slots
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .zip(specs)
        .map(|(r, spec)| {
            r.unwrap_or_else(|| CheckResult {
                name: spec.name.clone(),
                outcome: Outcome::Panicked("the aggregator lost this check's result".to_owned()),
                elapsed: Duration::ZERO,
                stdout: String::new(),
                stderr: String::new(),
            })
        })
        .collect()
}

/// The run's exit code: 1 when any check failed, else 3 when any was `Unavailable` (blocked, not green), else 0.
#[must_use]
pub fn exit_code(results: &[CheckResult]) -> i32 {
    if results.iter().any(|r| r.outcome.is_failure()) {
        1
    } else if results
        .iter()
        .any(|r| matches!(r.outcome, Outcome::Unavailable(_)))
    {
        3
    } else {
        0
    }
}

/// The names of the failed checks.
#[must_use]
pub fn failed(results: &[CheckResult]) -> BTreeSet<String> {
    results
        .iter()
        .filter(|r| r.outcome.is_failure())
        .map(|r| r.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_group_kill_ends_option_parsing_before_the_group_number() {
        assert_eq!(group_kill_args(12_345), ["-KILL", "--", "-12345"]);
    }

    #[test]
    fn rch_refusals_and_panics_are_read_from_child_output() {
        assert_eq!(
            build_path_refusal(
                "",
                "x\n[RCH] remote required; refusing local fallback (no worker)\n"
            )
            .as_deref(),
            Some("[RCH] remote required; refusing local fallback (no worker)")
        );
        assert!(build_path_refusal("[RCH] remote build ok", "").is_none());
        assert!(build_path_refusal("test prints [RCH-E330]: admission", "").is_none());
        assert!(build_path_refusal("[RCH] remote w stopped [RCH-E330]: other error", "").is_none());
        assert_eq!(
            panic_message("thread 'main' panicked at src/x.rs:1:2:\nboom\nnote: …").as_deref(),
            Some("thread 'main' panicked at src/x.rs:1:2: boom")
        );
        let run = ProcessRun {
            code: Some(101),
            timed_out: false,
            stdout: String::new(),
            stderr: "thread 'main' panicked at a.rs:1:1:\nboom\n".into(),
        };
        assert!(matches!(classify_process(&run, "l"), Outcome::Panicked(_)));
        let killed = ProcessRun {
            timed_out: true,
            ..ProcessRun::default()
        };
        assert_eq!(
            classify_process(&killed, "lane x"),
            Outcome::TimedOut("lane x".into())
        );
        assert!(!Outcome::Unavailable(String::new()).is_failure());
        assert!(
            Outcome::Missing {
                owner: "BD-1".into()
            }
            .is_failure()
        );
    }
}

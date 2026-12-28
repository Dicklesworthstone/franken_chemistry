//! One lane of `cargo xtask ci` end to end (BD-027.01–.03, .05; BD-068.01): the registry self-check, the RULE 1.1 config
//! check, the heavy-lane disk preflight, every registered check of the lane, the journeys step, the arm runs, the
//! per-check judgement and the §56.0 log.
//!
//! A check passes only when its own run passed and its registered arms all passed in this run (a planted arm caught
//! its plant, an honest arm passed its control). The run's exit code is 1 when anything failed, 3 when nothing failed
//! but something was `Unavailable` (the rch build path refused it, §46.1: blocked, never failed, never green) and 0
//! only when everything passed. A run restricted with `only` is partial and says so in its lane line; it is never a CI
//! verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::aggregate::{
    CheckResult, CheckSpec, Deadline, Invocation, Outcome, RunEnv, StepOutput, run_check,
    run_checks,
};
use super::journeys::{self, JourneyOutcome, JourneysConfig};
use super::lanes::{self, Lane};
use super::log::{ArmsJudgement, TestStatus, arm_lines, json_strs, judge_arms, libtest_results};
use super::registry::{self, Entry, Kind};
use super::tiers::{
    self, CachedMetadataSet, MergeTier, MetadataArgKind, StageDuration, TropicalLatencyCertificate,
};
use crate::check_color::cache::{self as rustdoc_cache, CacheConfig};
use crate::check_schedule::WorkspaceMetadata;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::schedule::Schedule;

/// A lane run's configuration.
#[derive(Debug, Clone)]
pub struct LaneConfig {
    /// The lane.
    pub lane: Lane,
    /// The registry (the real one is [`registry::REGISTRY`]).
    pub registry: Vec<Entry>,
    /// The checks the plan lists (the real list is [`registry::EXPECTED`]).
    pub expected: Vec<(Lane, &'static str)>,
    /// The candidate's workspace root.
    pub root: PathBuf,
    /// Where `ledger/` is read and written.
    pub out_root: PathBuf,
    /// The xtask binary checks run as.
    pub xtask: PathBuf,
    /// The cargo that runs batteries and arm suites (the rch shim on `PATH`).
    pub cargo: PathBuf,
    /// The `sbh` binary of the heavy-lane preflight.
    pub sbh: PathBuf,
    /// Checks run at once, `1..=8`.
    pub jobs: usize,
    /// The lane wall limit (≤ 3600 s).
    pub lane_timeout: Duration,
    /// The candidate revision (`FCHEM_GIT_REV`), when known.
    pub git_rev: Option<String>,
    /// Only these checks (a partial run).
    pub only: Option<BTreeSet<String>>,
    /// The phase journeys run at.
    pub phase: String,
}

/// One check's judgement.
#[derive(Debug, Clone)]
pub struct Judged {
    /// The registry entry.
    pub entry: Entry,
    /// Its run.
    pub result: CheckResult,
    /// Its arms in this run.
    pub arms: ArmsJudgement,
    /// The final outcome (its run and its arms).
    pub outcome: Outcome,
    /// Why, in one line.
    pub cause: String,
}

/// Optional cache settings for stratified merge-lane execution (BD-027.28).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneCachePolicy {
    /// Disable the rustdoc cache (cold qualification run).
    pub no_cache: bool,
    /// Maximum S3-FIFO rustdoc cache size in MiB.
    pub cache_max_mib: u64,
    /// Optional explicit cache root directory.
    pub cache_dir: Option<PathBuf>,
}

impl Default for LaneCachePolicy {
    fn default() -> Self {
        Self {
            no_cache: false,
            cache_max_mib: rustdoc_cache::DEFAULT_CACHE_MAX_MIB,
            cache_dir: None,
        }
    }
}

impl LaneCachePolicy {
    /// Read defaults, honoring `FCHEM_CI_NO_CACHE=1` and `FCHEM_CI_CACHE_MAX_MIB` if set.
    #[must_use]
    pub fn from_env() -> Self {
        let no_cache = std::env::var("FCHEM_CI_NO_CACHE")
            .ok()
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let cache_max_mib = std::env::var("FCHEM_CI_CACHE_MAX_MIB")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(rustdoc_cache::DEFAULT_CACHE_MAX_MIB);
        Self {
            no_cache,
            cache_max_mib,
            cache_dir: None,
        }
    }
}

/// A finished lane.
#[derive(Debug, Clone)]
pub struct LaneReport {
    /// The lane.
    pub lane: Lane,
    /// Registry, configuration, optional preflight and shared package arm suites.
    pub steps: Vec<CheckResult>,
    /// Each check of the lane.
    pub judged: Vec<Judged>,
    /// The journey runs (BD-068.01).
    pub journeys: Vec<JourneyOutcome>,
    /// The §56.0 log lines.
    pub lines: Vec<String>,
    /// Lines that could not be rendered (each is also a failure).
    pub log_errors: Vec<String>,
    /// The exit code.
    pub exit: i32,
    /// Whether `only` restricted the run.
    pub partial: bool,
    /// Wall time.
    pub elapsed: Duration,
    /// Actual check execution order across Tier A -> Tier B -> Tier C (BD-027.28).
    pub execution_order: Vec<String>,
    /// Compositional Tropical / Max-Plus DAG latency certificate against RULE 1.1 (BD-027.28).
    pub tropical_latency: Option<TropicalLatencyCertificate>,
}

impl LaneReport {
    /// The names of everything that failed (lane steps and checks).
    #[must_use]
    pub fn failed(&self) -> BTreeSet<String> {
        let steps = self
            .steps
            .iter()
            .filter(|s| s.outcome.is_failure())
            .map(|s| s.name.clone());
        let checks = self
            .judged
            .iter()
            .filter(|j| j.outcome.is_failure())
            .map(|j| j.entry.name.to_owned());
        steps.chain(checks).collect()
    }
}

fn step_result(name: &str, findings: &[String], started: Instant) -> CheckResult {
    CheckResult {
        name: name.to_owned(),
        outcome: if findings.is_empty() {
            Outcome::Pass
        } else {
            Outcome::Fail { code: 1 }
        },
        elapsed: started.elapsed(),
        stdout: if findings.is_empty() {
            format!("PASS {name}\n")
        } else {
            String::new()
        },
        stderr: findings.iter().map(|f| format!("{f}\n")).collect(),
    }
}

/// The battery and arm-suite command: `test -j 1 --locked --no-fail-fast -p <package> --test <t>…`.
/// `--no-fail-fast` ensures one failing arm target never aborts unrelated arm targets in the same package.
#[must_use]
pub fn cargo_test_args(package: &str, targets: &BTreeSet<&str>) -> Vec<String> {
    let mut args: Vec<String> = [
        "test",
        "-j",
        "1",
        "--locked",
        "--no-fail-fast",
        "-p",
        package,
    ]
    .map(str::to_owned)
    .to_vec();
    for t in targets {
        args.push("--test".to_owned());
        args.push((*t).to_owned());
    }
    args
}

/// The arguments of a [`Kind::Bridge`] run.
#[must_use]
pub fn bridge_test_args(manifest: &str, module: &str) -> Vec<String> {
    [
        "test",
        "-j",
        "1",
        "--locked",
        "--no-fail-fast",
        "--manifest-path",
        manifest,
        "--lib",
        &format!("{module}::"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The option by which a check takes the commit it compares the candidate with. Each of these checks falls back to `HEAD`,
/// which in a lane is the candidate itself, so the lane always names the merge base. An empty one is refused.
#[must_use]
pub fn base_option(check: &str) -> Option<&'static str> {
    match check {
        "check-contracts" => Some("--contract-base"),
        "check-chem-claims"
        | "check-journey-coverage"
        | "check-non-deletion"
        | "check-ratchet"
        | "check-stack-lock"
        | "check-tolerances" => Some("--base"),
        _ => None,
    }
}

fn spec_of(
    entry: &Entry,
    cfg: &LaneConfig,
    meta: Option<&CachedMetadataSet>,
    rustdoc_dir: Option<&std::path::Path>,
    policy: &LaneCachePolicy,
) -> CheckSpec {
    let invocation = match entry.kind {
        Kind::Xtask(args) => {
            let mut argv: Vec<_> = args.iter().map(|s| (*s).to_owned()).collect();
            if args.last() == Some(&"--merge-base") {
                argv.push(std::env::var("FCHEM_MERGE_BASE").unwrap_or_default());
                argv.extend(["--git-rev".into(), cfg.git_rev.clone().unwrap_or_default()]);
                if let Ok(path) = std::env::var("FCHEM_MERGE_DELTAS") {
                    argv.extend(["--merge-deltas".into(), path]);
                }
            }
            if let Some(option) = base_option(entry.name) {
                argv.push(option.into());
                argv.push(std::env::var("FCHEM_MERGE_BASE").unwrap_or_default());
            }
            if entry.name == "check-stack-lock" {
                argv.extend(["--git-rev".into(), cfg.git_rev.clone().unwrap_or_default()]);
            }
            if matches!(args.first(), Some(&"check-gates" | &"check-closures" | &"check-beads-hygiene")) {
                // The child runs in cfg.root. Never use its compiled-in workspace or let
                // a missing candidate silently select the unbound historical report.
                argv.extend(["--workspace-root".into(), ".".into(), "--target-rev".into()]);
                argv.push(
                    cfg.git_rev
                        .clone()
                        .unwrap_or_else(|| crate::journey::run_log::UNRECORDED_REV.to_owned()),
                );
            }
            if let Some(m) = meta {
                match tiers::metadata_arg_kind(entry.name) {
                    MetadataArgKind::MainPath => {
                        if let Some(p) = m.main_path() {
                            argv.extend(["--metadata".into(), p.display().to_string()]);
                        }
                    }
                    MetadataArgKind::WorkspaceMap => {
                        for (ws, p) in m.workspace_paths() {
                            argv.extend(["--metadata".into(), format!("{ws}={}", p.display())]);
                        }
                    }
                    MetadataArgKind::None => {}
                }
            }
            if tiers::accepts_rustdoc_dir(entry.name) {
                if let Some(dir) = rustdoc_dir {
                    argv.extend(["--rustdoc-dir".into(), dir.display().to_string()]);
                } else if entry.name == "check-color" {
                    if policy.no_cache {
                        argv.push("--no-cache".into());
                    }
                    argv.extend([
                        "--cache-max-mib".into(),
                        policy.cache_max_mib.to_string(),
                    ]);
                }
            }
            Invocation::Xtask(argv)
        }
        Kind::Battery { package, tests } => Invocation::Program {
            program: cfg.cargo.clone(),
            args: cargo_test_args(package, &tests.iter().copied().collect()),
        },
        Kind::Bridge {
            manifest, module, ..
        } => Invocation::Program {
            program: cfg.cargo.clone(),
            args: bridge_test_args(manifest, module),
        },
        Kind::Missing { owner } => Invocation::Missing {
            owner: owner.to_owned(),
        },
        Kind::NoGithubActions => {
            let root = cfg.root.clone();
            Invocation::InProcess(Arc::new(move || super::workflows::check(&root)))
        }
        Kind::WebGates => Invocation::Program {
            program: "python3".into(),
            args: vec![
                "-IB".into(),
                "planning/tools/check_web_gates.py".into(),
                "--emit-log".into(),
                "--site".into(),
                cfg.out_root.join("web/out").display().to_string(),
            ],
        },
        Kind::Journeys => unreachable!("the journeys step runs on its own"),
    };
    CheckSpec {
        name: entry.name.to_owned(),
        invocation,
        timeout: Duration::from_secs(entry.timeout_s),
    }
}

pub(super) fn invocation_label(kind: Kind, out_root: &std::path::Path) -> String {
    match kind {
        Kind::Xtask(args) => format!("xtask {}", args.join(" ")),
        Kind::Battery { package, tests } => {
            format!("cargo test -p {package} --test {}", tests.join(" --test "))
        }
        Kind::Bridge {
            manifest, module, ..
        } => format!("cargo test --manifest-path {manifest} --lib {module}::"),
        Kind::Missing { owner } => format!("missing (owner {owner})"),
        Kind::NoGithubActions => "in-process".to_owned(),
        Kind::WebGates => format!(
            "python3 -IB planning/tools/check_web_gates.py --emit-log --site {}",
            out_root.join("web/out").display()
        ),
        Kind::Journeys => "xtask journey run (every EveryMerge journey)".to_owned(),
    }
}

pub(super) fn kind_label(kind: &Kind) -> &'static str {
    match kind {
        Kind::Xtask(_) => "xtask",
        Kind::Battery { .. } => "battery",
        Kind::Bridge { .. } => "bridge",
        Kind::Missing { .. } => "missing",
        Kind::NoGithubActions => "in-process",
        Kind::WebGates => "web-gates",
        Kind::Journeys => "journeys",
    }
}

fn journeys_result(
    entry: &Entry,
    cfg: &LaneConfig,
    env: &RunEnv,
    deadline: &Deadline,
) -> (CheckResult, Vec<JourneyOutcome>, Vec<String>) {
    let started = Instant::now();
    let done = |outcome, stdout: String, stderr: String| CheckResult {
        name: entry.name.to_owned(),
        outcome,
        elapsed: started.elapsed(),
        stdout,
        stderr,
    };
    let schedule = match std::fs::read_to_string(cfg.root.join("registries/schedule.toml"))
        .map_err(|e| format!("registries/schedule.toml: {e}"))
        .and_then(|t| Schedule::parse(&t).map_err(|e| format!("registries/schedule.toml: {e}")))
    {
        Ok(s) => s,
        Err(why) => {
            return (
                done(Outcome::CannotStart(why), String::new(), String::new()),
                Vec::new(),
                Vec::new(),
            );
        }
    };
    let scheduled = match journeys::every_merge(&cfg.root.join("data/journeys"), &schedule) {
        Ok(s) if s.is_empty() => {
            return (
                done(
                    Outcome::Fail { code: 1 },
                    String::new(),
                    "no EveryMerge journey is registered\n".to_owned(),
                ),
                Vec::new(),
                Vec::new(),
            );
        }
        Ok(s) => s,
        Err(why) => {
            return (
                done(Outcome::CannotStart(why), String::new(), String::new()),
                Vec::new(),
                Vec::new(),
            );
        }
    };
    let jcfg = JourneysConfig {
        root: cfg.root.clone(),
        out_root: cfg.out_root.clone(),
        phase: cfg.phase.clone(),
    };
    let until = deadline
        .at
        .min(started + Duration::from_secs(entry.timeout_s));
    let (
        StepOutput {
            code,
            stdout,
            stderr,
        },
        outcomes,
        lines,
    ) = journeys::step(&scheduled, &jcfg, env, until);
    let outcome = match code {
        0 => Outcome::Pass,
        3 => Outcome::Unavailable(
            outcomes
                .iter()
                .find_map(|o| match &o.outcome {
                    Outcome::Unavailable(w) => Some(w.clone()),
                    _ => None,
                })
                .unwrap_or_default(),
        ),
        c => Outcome::Fail { code: c },
    };
    (done(outcome, stdout, stderr), outcomes, lines)
}

/// Run `cfg`'s lane with default/env cache settings.
#[must_use]
pub fn run_lane(cfg: &LaneConfig) -> LaneReport {
    run_lane_with_cache(cfg, &LaneCachePolicy::from_env())
}

/// Run `cfg`'s lane using explicit [`LaneCachePolicy`] (BD-027.28 stratified Tier A/B/C).
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn run_lane_with_cache(cfg: &LaneConfig, policy: &LaneCachePolicy) -> LaneReport {
    let t0 = Instant::now();
    let deadline = Deadline {
        at: t0 + cfg.lane_timeout,
        label: format!(
            "lane `{}` timeout {} s",
            cfg.lane,
            cfg.lane_timeout.as_secs()
        ),
    };
    let env = RunEnv {
        xtask: cfg.xtask.clone(),
        cwd: cfg.root.clone(),
        env: lanes::child_env(cfg.git_rev.as_deref()),
    };
    let entries: Vec<Entry> = registry::lane_entries(&cfg.registry, cfg.lane)
        .into_iter()
        .filter(|e| cfg.only.as_ref().is_none_or(|o| o.contains(e.name)))
        .collect();

    let mut steps = Vec::new();
    let s = Instant::now();
    let mut findings = registry::self_check(&cfg.registry, &cfg.expected);
    findings.extend(registry::check_arm_sources(&cfg.root, &entries));
    steps.push(step_result("registry", &findings, s));
    let s = Instant::now();
    let config = match std::fs::read_to_string(cfg.root.join(".cargo/config.toml")) {
        Ok(text) => lanes::check_config_text(&text),
        Err(e) => vec![format!(".cargo/config.toml unreadable: {e}")],
    };
    steps.push(step_result("config", &config, s));

    let mut started_lane = true;
    if cfg.lane.heavy() {
        let s = Instant::now();
        let (outcome, out) = lanes::preflight(&cfg.sbh, &cfg.root, &env);
        started_lane = outcome == Outcome::Pass;
        steps.push(CheckResult {
            name: "sbh-preflight".to_owned(),
            outcome,
            elapsed: s.elapsed(),
            stdout: out,
            stderr: String::new(),
        });
    }

    let mut results: BTreeMap<&str, CheckResult> = BTreeMap::new();
    let mut journey_runs = Vec::new();
    let mut child_lines = Vec::new();
    let mut execution_order: Vec<String> = Vec::new();
    let mut metadata_prep_ms = 0_u64;
    let mut rustdoc_prep_ms = 0_u64;

    if started_lane {
        let mut record_batch = |batch: Vec<CheckResult>| {
            for mut r in batch {
                let Some(entry) = entries.iter().find(|e| e.name == r.name) else {
                    continue;
                };
                if entry.kind == Kind::WebGates {
                    if let Some(line) =
                        super::log::web_gate_record(&r.stdout, cfg.git_rev.as_deref(), &r.outcome)
                    {
                        child_lines.push(line.to_owned());
                    } else if r.outcome == Outcome::Pass {
                        r.outcome = Outcome::Fail { code: 1 };
                        r.stderr
                            .push_str("\nMissing or invalid web gate evidence for this revision.\n");
                    }
                }
                execution_order.push(entry.name.to_owned());
                results.insert(entry.name, r);
            }
        };

        if cfg.lane == Lane::Merge {
            let tier_a: Vec<&Entry> = entries
                .iter()
                .filter(|e| e.kind != Kind::Journeys && tiers::classify(e) == MergeTier::TierA)
                .collect();
            let tier_b: Vec<&Entry> = entries
                .iter()
                .filter(|e| e.kind != Kind::Journeys && tiers::classify(e) == MergeTier::TierB)
                .collect();
            let tier_c: Vec<&Entry> = entries
                .iter()
                .filter(|e| e.kind != Kind::Journeys && tiers::classify(e) == MergeTier::TierC)
                .collect();

            // Tier A: strictly zero-cargo checks first; every Tier-A check runs even if one fails.
            let specs_a: Vec<CheckSpec> = tier_a
                .iter()
                .map(|e| spec_of(e, cfg, None, None, policy))
                .collect();
            record_batch(run_checks(&specs_a, &env, cfg.jobs, Some(&deadline)));

            // Tier B: single-pass workspace metadata shared across all metadata consumers.
            let need_meta = tier_b
                .iter()
                .chain(tier_c.iter())
                .any(|e| tiers::metadata_arg_kind(e.name) != MetadataArgKind::None);
            let cache_root = policy
                .cache_dir
                .clone()
                .unwrap_or_else(|| rustdoc_cache::CacheConfig::default_dir(&cfg.out_root));
            let mut cached_meta: Option<CachedMetadataSet> = None;
            let mut parsed_main_meta: Option<WorkspaceMetadata> = None;
            if need_meta && cfg.root.join("Cargo.toml").is_file() {
                let mt0 = Instant::now();
                if let Ok(set) = tiers::prepare_metadata(&cfg.root, &cfg.cargo, &cache_root.join("metadata"))
                    && let Some(main_p) = set.main_path()
                    && let Ok(raw) = std::fs::read_to_string(main_p)
                    && let Ok(parsed) = WorkspaceMetadata::parse_json(&raw)
                {
                    parsed_main_meta = Some(parsed);
                    cached_meta = Some(set);
                }
                metadata_prep_ms = mt0.elapsed().as_millis() as u64;
            }

            let specs_b: Vec<CheckSpec> = tier_b
                .iter()
                .map(|e| spec_of(e, cfg, cached_meta.as_ref(), None, policy))
                .collect();
            record_batch(run_checks(&specs_b, &env, cfg.jobs, Some(&deadline)));

            // Tier C: share closure-keyed rustdoc JSON cache across BOTH `check-color` & `check-ratchet`.
            let need_shared_rustdoc = tier_c
                .iter()
                .filter(|e| tiers::accepts_rustdoc_dir(e.name))
                .count()
                >= 2;
            let mut shared_rustdoc_dir: Option<PathBuf> = None;
            if need_shared_rustdoc
                && !policy.no_cache
                && let Some(ws_meta) = &parsed_main_meta
            {
                let rt0 = Instant::now();
                let pkgs = crate::check_color::workspace_packages(ws_meta);
                if !pkgs.is_empty() {
                    let rd_cfg = CacheConfig::new(
                        cache_root.join("rustdoc"),
                        policy.cache_max_mib,
                        false,
                    );
                    let rd_target = cache_root.join("rustdoc-target");
                    let resolved = rustdoc_cache::resolve_docs_and_texts_with(
                        &cfg.root,
                        ws_meta,
                        &pkgs,
                        &rd_cfg,
                        |p| {
                            crate::check_color::rustdoc::generate(
                                &cfg.root,
                                &p.name,
                                &p.manifest,
                                &rd_target,
                            )
                        },
                    );
                    if let Ok((docs, _stats)) = resolved {
                        let texts: BTreeMap<String, String> = docs
                            .into_iter()
                            .map(|(doc, _, txt)| (doc.package, txt))
                            .collect();
                        if texts.len() == pkgs.len() {
                            let stage = cache_root
                                .join("rustdoc-stage")
                                .join(format!("pid-{}", std::process::id()));
                            if rustdoc_cache::materialize_rustdoc_dir(&pkgs, &texts, &stage).is_ok()
                            {
                                shared_rustdoc_dir = Some(stage);
                            }
                        }
                    }
                }
                rustdoc_prep_ms = rt0.elapsed().as_millis() as u64;
            }

            let specs_c: Vec<CheckSpec> = tier_c
                .iter()
                .map(|e| {
                    spec_of(
                        e,
                        cfg,
                        cached_meta.as_ref(),
                        shared_rustdoc_dir.as_deref(),
                        policy,
                    )
                })
                .collect();
            record_batch(run_checks(&specs_c, &env, cfg.jobs, Some(&deadline)));
            if let Some(stage) = &shared_rustdoc_dir {
                rustdoc_cache::remove_rustdoc_dir(stage);
            }
        } else {
            let specs: Vec<CheckSpec> = entries
                .iter()
                .filter(|e| e.kind != Kind::Journeys)
                .map(|e| spec_of(e, cfg, None, None, policy))
                .collect();
            record_batch(run_checks(&specs, &env, cfg.jobs, Some(&deadline)));
        }
        if let Some(entry) = entries.iter().find(|e| e.kind == Kind::Journeys) {
            let (r, runs, lines) = journeys_result(entry, cfg, &env, &deadline);
            execution_order.push(entry.name.to_owned());
            results.insert(entry.name, r);
            journey_runs = runs;
            child_lines.extend(lines);
        }
    } else {
        for e in &entries {
            results.insert(
                e.name,
                CheckResult {
                    name: e.name.to_owned(),
                    outcome: Outcome::CannotStart(format!(
                        "the {} lane did not start: `sbh check --need {}` did not pass (§46.5)",
                        cfg.lane,
                        lanes::SBH_NEED
                    )),
                    elapsed: Duration::ZERO,
                    stdout: String::new(),
                    stderr: String::new(),
                },
            );
        }
    }

    // Arm runs: one `cargo test` per package over the suites of the checks that are not batteries (a battery's own run
    // carries its arms).
    let mut suites: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for e in entries.iter().filter(|e| {
        !matches!(
            e.kind,
            Kind::Battery { .. } | Kind::Bridge { .. } | Kind::Missing { .. }
        )
    }) {
        for a in e.arms {
            suites.entry(a.package).or_default().insert(a.target);
        }
    }
    let mut arm_runs: BTreeMap<&str, CheckResult> = BTreeMap::new();
    for (package, targets) in &suites {
        let spec = CheckSpec {
            name: format!("arms:{package}"),
            invocation: Invocation::Program {
                program: cfg.cargo.clone(),
                args: cargo_test_args(package, targets),
            },
            timeout: Duration::from_secs(lanes::LANE_TIMEOUT_S),
        };
        let r = if started_lane {
            run_check(&spec, &env, Some(&deadline))
        } else {
            CheckResult {
                name: spec.name.clone(),
                outcome: Outcome::CannotStart("the lane did not start".to_owned()),
                elapsed: Duration::ZERO,
                stdout: String::new(),
                stderr: String::new(),
            }
        };
        arm_runs.insert(package, r);
    }

    let mut judged = Vec::new();
    for e in &entries {
        let result = results.remove(e.name).unwrap_or_else(|| CheckResult {
            name: e.name.to_owned(),
            outcome: Outcome::Panicked("no result recorded".to_owned()),
            elapsed: Duration::ZERO,
            stdout: String::new(),
            stderr: String::new(),
        });
        if let Kind::Missing { owner } = e.kind {
            let outcome = Outcome::Missing {
                owner: owner.to_owned(),
            };
            judged.push(Judged {
                entry: *e,
                cause: outcome.cause(),
                result,
                arms: ArmsJudgement::default(),
                outcome,
            });
            continue;
        }
        let (source, source_outcome) = match e.kind {
            Kind::Battery { .. } | Kind::Bridge { .. } => (
                format!("{}{}", result.stdout, result.stderr),
                result.outcome.clone(),
            ),
            _ => {
                let mut text = String::new();
                let mut outcome = Outcome::Pass;
                for p in e.arms.iter().map(|a| a.package).collect::<BTreeSet<_>>() {
                    let Some(r) = arm_runs.get(p) else { continue };
                    text.push_str(&r.stdout);
                    text.push_str(&r.stderr);
                    // A run whose tests failed (`Fail`) still reports each test; only a run that could not report
                    // (cannot start, timeout, panic) or was refused by the build path overrides the libtest lines.
                    let broken = !r.outcome.completed_suite();
                    let worse = matches!(outcome, Outcome::Pass) || r.outcome.is_failure();
                    if broken && worse {
                        outcome = r.outcome.clone();
                    }
                }
                (text, outcome)
            }
        };
        let arms = judge_arms(e.arms, &libtest_results(&source), &source_outcome);
        let (outcome, cause) = if result.outcome.is_failure() {
            (result.outcome.clone(), result.outcome.cause())
        } else if !arms.findings.is_empty() {
            (
                Outcome::Fail { code: 1 },
                format!("arms: {}", arms.findings.join("; ")),
            )
        } else if let Outcome::Unavailable(w) = &result.outcome {
            (
                result.outcome.clone(),
                format!("build path Unavailable (§46.1): {w}"),
            )
        } else if let Some(w) = &arms.unavailable {
            (
                Outcome::Unavailable(w.clone()),
                format!("arms Unavailable (§46.1): {w}"),
            )
        } else {
            (Outcome::Pass, "pass".to_owned())
        };
        judged.push(Judged {
            entry: *e,
            result,
            arms,
            outcome,
            cause,
        });
    }

    // Build Tropical / Max-Plus DAG latency certificate against RULE 1.1 (BD-027.28).
    let mut dag_stages: Vec<StageDuration> = Vec::new();
    let mut a_nodes = Vec::new();
    let mut b_nodes = Vec::new();
    let mut c_nodes = Vec::new();
    for j in &judged {
        let dur = j.result.elapsed.as_millis() as u64;
        if j.entry.kind == Kind::Journeys {
            continue;
        }
        match tiers::classify(&j.entry) {
            MergeTier::TierA => {
                let id = format!("tier-a:{}", j.entry.name);
                dag_stages.push(StageDuration::new(id.clone(), Vec::new(), dur));
                a_nodes.push(id);
            }
            MergeTier::TierB => b_nodes.push((j.entry.name, dur)),
            MergeTier::TierC => c_nodes.push((j.entry.name, dur)),
        }
    }
    let meta_deps = if !a_nodes.is_empty() {
        a_nodes.clone()
    } else {
        Vec::new()
    };
    let mut tier_b_parents = meta_deps.clone();
    if metadata_prep_ms > 0 || !b_nodes.is_empty() {
        dag_stages.push(StageDuration::new(
            "tier-b:metadata",
            meta_deps,
            metadata_prep_ms,
        ));
        tier_b_parents = vec!["tier-b:metadata".to_owned()];
    }
    let mut b_ids = Vec::new();
    for (name, dur) in b_nodes {
        let id = format!("tier-b:{name}");
        dag_stages.push(StageDuration::new(id.clone(), tier_b_parents.clone(), dur));
        b_ids.push(id);
    }
    let mut tier_c_parents = if !b_ids.is_empty() {
        b_ids
    } else {
        tier_b_parents
    };
    if rustdoc_prep_ms > 0 || !c_nodes.is_empty() {
        dag_stages.push(StageDuration::new(
            "tier-c:rustdoc-cache",
            tier_c_parents,
            rustdoc_prep_ms,
        ));
        tier_c_parents = vec!["tier-c:rustdoc-cache".to_owned()];
    }
    let mut c_ids = Vec::new();
    for (name, dur) in c_nodes {
        let id = format!("tier-c:{name}");
        dag_stages.push(StageDuration::new(id.clone(), tier_c_parents.clone(), dur));
        c_ids.push(id);
    }
    let mut post_c = if !c_ids.is_empty() {
        c_ids
    } else {
        tier_c_parents
    };
    if let Some(j) = judged.iter().find(|j| j.entry.kind == Kind::Journeys) {
        dag_stages.push(StageDuration::new(
            "tier-c:journeys",
            post_c,
            j.result.elapsed.as_millis() as u64,
        ));
        post_c = vec!["tier-c:journeys".to_owned()];
    }
    for (pkg, r) in &arm_runs {
        dag_stages.push(StageDuration::new(
            format!("arms:{pkg}"),
            post_c.clone(),
            r.elapsed.as_millis() as u64,
        ));
    }
    let tropical_latency = tiers::compute_tropical_certificate(
        &dag_stages,
        cfg.lane_timeout.as_millis() as u64,
    )
    .ok();

    // A failure outside the named arms must still fail the lane. Preserve the
    // verdicts of completed sibling tests without dropping their suite's exit.
    steps.extend(arm_runs.into_values());
    let partial = cfg.only.is_some();
    let mut report = LaneReport {
        lane: cfg.lane,
        steps,
        judged,
        journeys: journey_runs,
        lines: Vec::new(),
        log_errors: Vec::new(),
        exit: 0,
        partial,
        elapsed: t0.elapsed(),
        execution_order,
        tropical_latency,
    };
    render_lines(&mut report, cfg, child_lines, t0);
    let failed = !report.failed().is_empty() || !report.log_errors.is_empty();
    let blocked = report
        .judged
        .iter()
        .map(|j| &j.outcome)
        .chain(report.steps.iter().map(|s| &s.outcome))
        .any(|o| matches!(o, Outcome::Unavailable(_)));
    report.exit = if failed {
        1
    } else if blocked {
        3
    } else {
        0
    };
    report
}

fn render_lines(report: &mut LaneReport, cfg: &LaneConfig, child_lines: Vec<String>, t0: Instant) {
    let mut lines: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let push =
        |lines: &mut Vec<String>, errors: &mut Vec<String>, r: Result<String, String>| match r {
            Ok(l) => lines.push(l),
            Err(e) => errors.push(e),
        };
    let mut arm_runs = BTreeMap::new();
    for s in &report.steps {
        if let Some(package) = s.name.strip_prefix("arms:") {
            arm_runs.insert(package, s);
            continue;
        }
        let bead = if s.name == "registry" {
            "BD-027.02"
        } else {
            "BD-027.03"
        };
        push(
            &mut lines,
            &mut errors,
            RunLine::check(bead, format!("ci/{}/{}", cfg.lane, s.name), t0)
                .input("output", s.output_digest())
                .outcome(s.outcome.log_outcome())
                .extra("cause", jstr(&s.outcome.cause()))
                .render(),
        );
    }
    for j in &report.judged {
        let e = &j.entry;
        let invocation = invocation_label(e.kind, &cfg.out_root);
        push(
            &mut lines,
            &mut errors,
            RunLine::check("BD-027.02", format!("ci/registry/{}", e.name), t0)
                .input(
                    "entry",
                    digest(format!("{}|{}|{invocation}|{}", e.name, e.lane, e.bead).as_bytes()),
                )
                .outcome(if matches!(e.kind, Kind::Missing { .. }) {
                    "FAIL"
                } else {
                    "PASS"
                })
                .extra("lane", jstr(e.lane.as_str()))
                .extra("kind", jstr(kind_label(&e.kind)))
                .extra("owner", jstr(e.bead))
                .extra("ids", jstr(e.ids))
                .extra("invocation", jstr(&invocation))
                .render(),
        );
        let (p_ok, p_n, h_ok, h_n) = j.arms.counts();
        push(
            &mut lines,
            &mut errors,
            RunLine::check("BD-027.01", format!("ci/{}", e.name), t0)
                .input("invocation", digest(invocation.as_bytes()))
                .input("output", j.result.output_digest())
                .outcome(j.outcome.log_outcome())
                .budget(e.timeout_s.min(lanes::LANE_TIMEOUT_S), 16_384, 8)
                .extra("cause", jstr(&j.cause))
                .extra("check_run", jstr(&j.result.outcome.cause()))
                .extra("wall_ms", j.result.elapsed.as_millis().to_string())
                .extra(
                    "arms",
                    format!("{{\"planted\":[{p_ok},{p_n}],\"honest\":[{h_ok},{h_n}]}}"),
                )
                .render(),
        );
        let source = match e.kind {
            Kind::Battery { .. } | Kind::Bridge { .. } => {
                format!("{}{}", j.result.stdout, j.result.stderr)
            }
            _ => e
                .arms
                .iter()
                .map(|a| a.package)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .filter_map(|p| arm_runs.get(p))
                .map(|r| format!("{}{}", r.stdout, r.stderr))
                .collect(),
        };
        match arm_lines(e.name, &j.arms, &source, t0) {
            Ok(ls) => lines.extend(ls),
            Err(err) => errors.push(err),
        }
    }
    for (package, r) in arm_runs {
        // The console shows only the end of the output, so the names of the failed tests stand here.
        let results = libtest_results(&format!("{}{}", r.stdout, r.stderr));
        let failed_tests: Vec<&str> = results
            .iter()
            .filter(|(_, reports)| reports.contains(&TestStatus::Failed))
            .map(|(name, _)| name.as_str())
            .collect();
        push(
            &mut lines,
            &mut errors,
            RunLine::check("BD-027.05", format!("ci/{}/arms/{package}", cfg.lane), t0)
                .input("output", r.output_digest())
                .outcome(r.outcome.log_outcome())
                .extra("cause", jstr(&r.outcome.cause()))
                .extra("failed_tests", json_strs(&failed_tests))
                .extra("wall_ms", r.elapsed.as_millis().to_string())
                .render(),
        );
    }
    lines.extend(child_lines);
    let failed: Vec<String> = report.failed().into_iter().collect();
    let unavailable: Vec<&str> = report
        .judged
        .iter()
        .filter(|j| matches!(j.outcome, Outcome::Unavailable(_)))
        .map(|j| j.entry.name)
        .collect();
    let lane_outcome = if !failed.is_empty() || !errors.is_empty() {
        "FAIL"
    } else if unavailable.is_empty() {
        "PASS"
    } else {
        "Unavailable"
    };
    let names: Vec<&str> = report.judged.iter().map(|j| j.entry.name).collect();
    let mut lane_line = RunLine::check("BD-027.03", format!("ci/lane/{}", cfg.lane), t0)
        .input("checks", digest(names.join(",").as_bytes()))
        .outcome(lane_outcome)
        .budget(cfg.lane_timeout.as_secs(), 16_384, 8)
        .extra("checks", json_strs(&names))
        .extra("failed", json_strs(&failed))
        .extra("unavailable", json_strs(&unavailable))
        .extra("partial", report.partial.to_string())
        .extra("jobs", cfg.jobs.to_string())
        .extra("wall_ms", t0.elapsed().as_millis().to_string());
    if let Some(cert) = &report.tropical_latency {
        lane_line = lane_line.extra("tropical_latency", cert.to_json());
    }
    push(&mut lines, &mut errors, lane_line.render());
    report.lines = lines;
    report.log_errors = errors;
}

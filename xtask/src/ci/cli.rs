//! `cargo xtask ci` (BD-027.01–.06; BD-068.01): the one CI command (`docs/delivery/CI.md`).
//!
//! Prints one line per check (and per lane step and journey), the last output lines of each failure, and a summary
//! naming every failed check; writes the §56.0 JSON lines to `--log` (default
//! `<out-root>/ledger/ci/<lane>.<rev12>.jsonl`). Exit 0 when everything passed, 1 when anything failed, 3 when nothing
//! failed but the rch build path was `Unavailable` (§46.1: blocked, not failed, not green), 2 on a usage or I/O error.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::aggregate::{MAX_JOBS, Outcome, TAIL_LINES};
use super::lanes::{self, Lane};
use super::registry::{self, Kind};
use super::run::{LaneCachePolicy, LaneConfig, LaneReport, run_lane_with_cache};
use crate::journey::b3;
use crate::{next_arg, next_path};

const USE: &str = "\
Usage: cargo xtask ci [--lane merge|nightly|weekly] [OPTIONS]

Runs every check registered in the lane on the candidate tree, their planted and honest arms, and (merge lane) every
EveryMerge journey; logs §56.0 JSON lines; exits 0 green, 1 on any failure (each named), 3 when the rch build path was
Unavailable and nothing failed, 2 on a usage or I/O error.

Options:
  --lane LANE            merge (default: every check, every candidate), nightly or weekly
  --jobs N               checks run at once, 1..=8 (default 1)
  --lane-timeout SECS    the lane's wall limit, 1..=3600 (default 3600; RULE 1.1: split a lane, never raise it)
  --workspace-root PATH  the candidate tree (default: the current directory)
  --out-root PATH        where ledger/ is read and written (default: $FCHEM_CI_OUT_ROOT, else the workspace root)
  --log PATH             the JSON-lines log (default: <out-root>/ledger/ci/<lane>.<rev12>.jsonl)
  --emit-log             also return the saved JSON lines on stdout for remote replay
  --phase M0..M6         the phase journeys run at (default M0)
  --only NAME[,NAME]     run only these checks: a partial run, never a CI verdict
  --list                 print the lane's registered checks and exit (a dry run)
  --json                 with --list, include every test direction, package, digest and registry identity
  --xtask PATH           the xtask binary checks run as (default: this binary)
  --cargo PATH           the cargo that runs batteries and arm suites (default: cargo, the rch shim)
  --sbh PATH             the sbh of the heavy-lane disk preflight (default: sbh)
  --strict-infra         fail the lane immediately if check-infra-preflight reports warn or fail
  --no-cache             bypass the closure-keyed rustdoc cache (cold qualification run)
  --cache-max-mib N      S3-FIFO byte cap for rustdoc-cache in MiB (default 2048)
  --cache-dir PATH       explicit cache directory for stratified metadata and rustdoc caches
  -h, --help             show this message
";

/// A dry run for independent coverage checks. Use the same identifiers as
/// the log writer. Registry identity is separate from candidate identity.
fn listing_json(lane: Lane) -> String {
    use super::log::{arm_digest, arm_stages};
    use super::run::{invocation_label, kind_label};
    use crate::json::format_json_string as jstr;

    let mut checks = Vec::new();
    for entry in registry::lane_entries(registry::REGISTRY, lane) {
        let mut arms = Vec::new();
        for &arm in entry.arms {
            let id = arm_digest(arm);
            for stage in arm_stages(entry.name, arm) {
                arms.push(format!(
                    r#"{{"stage":{},"package":{},"arm":{}}}"#,
                    jstr(&stage),
                    jstr(arm.package),
                    jstr(&id)
                ));
            }
        }
        checks.push(format!(
            r#"{{"name":{},"owner":{},"ids":{},"kind":{},"invocation":{},"arms":[{}]}}"#,
            jstr(entry.name),
            jstr(entry.bead),
            jstr(entry.ids),
            jstr(kind_label(&entry.kind)),
            jstr(&invocation_label(entry.kind, Path::new("<out-root>"))),
            arms.join(",")
        ));
    }
    format!(
        r#"{{"schema":"fchem.ci-inventory.v1","lane":{},"registry_b3":{},"checks":[{}]}}"#,
        jstr(lane.as_str()),
        jstr(&b3::digest(include_bytes!("registry.rs"))),
        checks.join(",")
    )
}

fn listing(lane: Lane) -> String {
    let mut out = format!("lane {lane}: registered checks (a dry run; nothing is executed)\n");
    for e in registry::lane_entries(registry::REGISTRY, lane) {
        let how = match e.kind {
            Kind::Xtask(args) => format!("xtask {}", args.join(" ")),
            Kind::Battery { package, tests } => {
                format!("cargo test -p {package} --test {}", tests.join(" --test "))
            }
            Kind::Bridge {
                manifest, module, ..
            } => format!("cargo test --manifest-path {manifest} --lib {module}::"),
            Kind::Missing { owner } => {
                format!("MISSING (owner {owner}): fails every run until it exists")
            }
            Kind::NoGithubActions => "in-process: nothing under .github/workflows/".to_owned(),
            Kind::WebGates => {
                "check_web_gates.py on <out-root>/web/out and four altered copies".to_owned()
            }
            Kind::Journeys => "xtask journey run, every EveryMerge journey and profile".to_owned(),
        };
        let planted = e.arms.iter().filter(|a| a.dirs.planted()).count();
        let honest = e.arms.iter().filter(|a| a.dirs.honest()).count();
        let _ = writeln!(
            out,
            "  {:<34} {:<9} timeout {:>4} s  arms {planted} planted / {honest} honest  [{}]  {how}",
            e.name, e.bead, e.timeout_s, e.ids
        );
    }
    let _ = writeln!(
        out,
        "  under RULE 1.1: lane timeout <= {} s, RUST_TEST_THREADS and RAYON_NUM_THREADS = {}, [build] jobs in 1..=8{}",
        lanes::LANE_TIMEOUT_S,
        lanes::THREAD_CAP,
        if lane.heavy() {
            format!("; `sbh check --need {}` first", lanes::SBH_NEED)
        } else {
            String::new()
        }
    );
    out
}

fn report_text(r: &LaneReport) -> (String, String) {
    let (mut out, mut err) = (String::new(), String::new());
    let mut line = |failed: bool, text: String| {
        if failed {
            err.push_str(&text);
        } else {
            out.push_str(&text);
        }
    };
    for s in &r.steps {
        let mut t = format!(
            "{:<11} {:<34} {:>8.1} s  {}\n",
            s.outcome.log_outcome(),
            format!("[lane] {}", s.name),
            s.elapsed.as_secs_f64(),
            s.outcome.cause()
        );
        if s.outcome != Outcome::Pass {
            for l in s.tail(TAIL_LINES).lines() {
                let _ = writeln!(t, "      | {l}");
            }
        }
        line(s.outcome.is_failure(), t);
    }
    for j in &r.judged {
        let (p_ok, p_n, h_ok, h_n) = j.arms.counts();
        let arms = if matches!(j.entry.kind, Kind::Missing { .. }) {
            String::new()
        } else {
            format!("  arms {p_ok}/{p_n} planted, {h_ok}/{h_n} honest")
        };
        let mut t = format!(
            "{:<11} {:<34} {:>8.1} s  {}{arms}\n",
            j.outcome.log_outcome(),
            j.entry.name,
            j.result.elapsed.as_secs_f64(),
            j.cause
        );
        if j.entry.name == "check-gates"
            || (j.outcome != Outcome::Pass && !matches!(j.entry.kind, Kind::Missing { .. }))
        {
            for f in &j.arms.findings {
                let _ = writeln!(t, "      - {f}");
            }
            for l in j.result.tail(TAIL_LINES).lines() {
                let _ = writeln!(t, "      | {l}");
            }
        }
        line(j.outcome.is_failure(), t);
    }
    for e in &r.log_errors {
        err.push_str(&format!("FAIL        log line refused: {e}\n"));
    }
    let failed: Vec<String> = r.failed().into_iter().collect();
    let partial = if r.partial {
        " (PARTIAL: --only; not a CI verdict)"
    } else {
        ""
    };
    let summary = match r.exit {
        0 => format!(
            "PASS ci --lane {}{partial}: {} check(s) passed in {:.1} s\n",
            r.lane,
            r.judged.len(),
            r.elapsed.as_secs_f64()
        ),
        3 => format!(
            "BLOCKED ci --lane {}{partial}: nothing failed, but the build path was Unavailable (§46.1); not green\n",
            r.lane
        ),
        _ => format!(
            "FAIL ci --lane {}{partial}: {} failed: {}\n",
            r.lane,
            failed.len(),
            failed.join(", ")
        ),
    };
    if r.exit == 0 {
        out.push_str(&summary);
    } else {
        err.push_str(&summary);
    }
    (out, err)
}

/// Names the output root when the workspace cannot hold it. `dsr-qualify` runs the lane in a read-only export (BD-603.04).
pub(crate) const OUT_ROOT_ENV: &str = "FCHEM_CI_OUT_ROOT";

/// The CLI.
///
/// # Errors
/// A usage error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut lane, mut jobs, mut lane_timeout) = (
        Lane::Merge,
        1usize,
        Duration::from_secs(lanes::LANE_TIMEOUT_S),
    );
    let (mut root, mut out_root, mut log, mut xtask) = (None, None, None, None);
    let (mut cargo, mut sbh, mut only, mut list) =
        (PathBuf::from("cargo"), PathBuf::from("sbh"), None, false);
    let mut phase = "M0".to_owned();
    let mut emit_log = false;
    let mut json = false;
    let mut strict_infra = false;
    let mut cache_policy = LaneCachePolicy::from_env();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--list" => {
                list = true;
                i += 1;
            }
            "--emit-log" => {
                emit_log = true;
                i += 1;
            }
            "--strict-infra" => {
                strict_infra = true;
                i += 1;
            }
            "--no-cache" => {
                cache_policy.no_cache = true;
                i += 1;
            }
            "--cache-max-mib" => {
                let v = next_arg(args, &mut i, "--cache-max-mib")?;
                cache_policy.cache_max_mib = v
                    .parse()
                    .map_err(|_| format!("`--cache-max-mib {v}` is not a number\n\n{USE}"))?;
            }
            "--cache-dir" => {
                cache_policy.cache_dir = next_path(args, &mut i, "--cache-dir")?;
            }
            "--lane" => {
                let v = next_arg(args, &mut i, "--lane")?;
                lane = Lane::parse(v).ok_or_else(|| {
                    format!("`--lane {v}` is not merge, nightly or weekly\n\n{USE}")
                })?;
            }
            "--jobs" => {
                let v = next_arg(args, &mut i, "--jobs")?;
                jobs = v
                    .parse()
                    .ok()
                    .filter(|n| (1..=MAX_JOBS).contains(n))
                    .ok_or_else(|| {
                        format!("`--jobs {v}` is not 1..={MAX_JOBS} (RULE 1.1)\n\n{USE}")
                    })?;
            }
            "--lane-timeout" => {
                let v = next_arg(args, &mut i, "--lane-timeout")?;
                let secs: u64 = v
                    .parse()
                    .map_err(|_| format!("`--lane-timeout {v}` is not a number\n\n{USE}"))?;
                lane_timeout = lanes::lane_timeout(secs)?;
            }
            "--phase" => {
                let v = next_arg(args, &mut i, "--phase")?;
                if crate::journey::schema::Phase::parse(v).is_none() {
                    return Err(format!("`--phase {v}` is not M0..M6\n\n{USE}"));
                }
                v.clone_into(&mut phase);
            }
            "--only" => {
                let v = next_arg(args, &mut i, "--only")?;
                let names: BTreeSet<String> = v
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                only = Some(names);
            }
            "--workspace-root" => root = next_path(args, &mut i, "--workspace-root")?,
            "--out-root" => out_root = next_path(args, &mut i, "--out-root")?,
            "--log" => log = next_path(args, &mut i, "--log")?,
            "--xtask" => xtask = next_path(args, &mut i, "--xtask")?,
            "--cargo" => cargo = PathBuf::from(next_arg(args, &mut i, "--cargo")?),
            "--sbh" => sbh = PathBuf::from(next_arg(args, &mut i, "--sbh")?),
            f => return Err(format!("unknown option `{f}` for `ci`\n\n{USE}")),
        }
    }
    if json {
        if !list || only.is_some() || emit_log {
            return Err(
                "ci --json requires --list and cannot select --only or --emit-log".to_owned(),
            );
        }
        writeln!(out, "{}", listing_json(lane)).map_err(|e| e.to_string())?;
        return Ok(0);
    }
    if list {
        let _ = write!(out, "{}", listing(lane));
        return Ok(0);
    }
    if let Some(names) = &only {
        let known: BTreeSet<&str> = registry::lane_entries(registry::REGISTRY, lane)
            .iter()
            .map(|e| e.name)
            .collect();
        let unknown: Vec<&String> = names
            .iter()
            .filter(|n| !known.contains(n.as_str()))
            .collect();
        if names.is_empty() || !unknown.is_empty() {
            return Err(format!(
                "`--only`: {unknown:?} not registered in the {lane} lane\n\n{USE}"
            ));
        }
    }
    let root = match root {
        Some(r) => std::path::absolute(r).map_err(|e| format!("workspace root: {e}"))?,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let xtask = match xtask {
        Some(x) => x,
        None => std::env::current_exe().map_err(|e| format!("this binary's path: {e}"))?,
    };
    let out_root = out_root.or_else(|| {
        std::env::var_os(OUT_ROOT_ENV)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    });
    let out_root = std::path::absolute(out_root.unwrap_or_else(|| root.clone()))
        .map_err(|e| format!("output root: {e}"))?;
    if lane == Lane::Merge {
        let ssd = std::env::var_os("BUILD_SSD")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let pre = super::infra_preflight::run_live_preflight(
            &root,
            ssd.as_deref(),
            Some(sbh.as_path()),
            Some(Path::new("rch")),
            super::infra_preflight::PreflightThresholds::default(),
        );
        let _ = write!(out, "{}", pre.to_text());
        if strict_infra && pre.exit_code(true) != 0 {
            let _ = write!(err, "{}", pre.to_text());
            return Ok(1);
        }
    }
    let git_rev = Some(crate::journey::run_log::git_rev())
        .filter(|r| r != crate::journey::run_log::UNRECORDED_REV);
    let cfg = LaneConfig {
        lane,
        registry: registry::REGISTRY.to_vec(),
        expected: registry::EXPECTED.to_vec(),
        root,
        out_root: out_root.clone(),
        xtask,
        cargo,
        sbh,
        jobs,
        lane_timeout,
        git_rev: git_rev.clone(),
        only,
        phase,
    };
    let report = run_lane_with_cache(&cfg, &cache_policy);
    let (text_out, text_err) = report_text(&report);
    let _ = write!(out, "{text_out}");
    let _ = write!(err, "{text_err}");
    let rev12: String = git_rev
        .as_deref()
        .unwrap_or("unrecorded")
        .chars()
        .take(12)
        .collect();
    let log = log.unwrap_or_else(|| {
        out_root
            .join("ledger/ci")
            .join(format!("{lane}.{rev12}.jsonl"))
    });
    let mut body = String::new();
    for l in &report.lines {
        body.push_str(l);
        body.push('\n');
    }
    if let Some(dir) = log.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
    }
    std::fs::write(&log, body.as_bytes()).map_err(|e| format!("write {}: {e}", log.display()))?;
    if emit_log {
        out.write_all(body.as_bytes())
            .map_err(|e| format!("emit CI log: {e}"))?;
    }
    let _ = writeln!(
        out,
        "log {} lines {} blake3 {}",
        log.display(),
        report.lines.len(),
        b3::hex(&b3::hash(body.as_bytes()))
    );
    Ok(report.exit)
}

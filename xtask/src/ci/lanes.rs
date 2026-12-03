//! The CI lanes (BD-027.03; plan §46.5, §47.5; §56.0 rule 5): `merge` (every check, on every candidate), `nightly`
//! (the envelope, lab and accounting batteries, and those not built yet) and `weekly` (the upstream audit).
//!
//! Every lane runs under RULE 1.1: a lane wall limit of at most [`LANE_TIMEOUT_S`] (3600 s; a larger value is refused,
//! never granted: a lane that does not fit is split, §46.5), at most 8 threads per test runner and Rayon pool (set on
//! every child), and Cargo's `[build] jobs = 8` from `.cargo/config.toml` ([`check_config_text`]). The heavy lanes
//! (`nightly`, `weekly`) run `sbh check --need 20G` first; when it fails, or cannot run, the lane does not start and
//! that is recorded as a failure ([`preflight`]).
//!
//! What green does NOT prove: that a child honoured the thread caps (they are environment settings, cooperative), that
//! the disk stays free after the preflight, or anything about a lane not run.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use super::aggregate::{Outcome, RunEnv, run_process};
use crate::registry_toml::{TomlValue, parse_toml};

/// The lane wall limit and its ceiling (RULE 1.1: ≤ 3600 s per run).
pub const LANE_TIMEOUT_S: u64 = 3600;
/// The thread cap every child gets (RULE 1.1: ≤ 8 cores).
pub const THREAD_CAP: u32 = 8;
/// What the heavy-lane disk preflight asks for (§46.5).
pub const SBH_NEED: &str = "20G";

/// A CI lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lane {
    /// Every check, on every candidate (a commit proposed for advancing `main`, §47.6).
    Merge,
    /// The nightly batteries.
    Nightly,
    /// The weekly upstream audit.
    Weekly,
}

impl Lane {
    /// Every lane.
    pub const ALL: [Lane; 3] = [Lane::Merge, Lane::Nightly, Lane::Weekly];

    /// The `--lane` spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Lane::Merge => "merge",
            Lane::Nightly => "nightly",
            Lane::Weekly => "weekly",
        }
    }

    /// Parse a `--lane` value.
    #[must_use]
    pub fn parse(text: &str) -> Option<Lane> {
        Lane::ALL.into_iter().find(|l| l.as_str() == text)
    }

    /// Whether the lane is heavy and runs the `sbh` disk preflight first (§46.5).
    #[must_use]
    pub const fn heavy(self) -> bool {
        matches!(self, Lane::Nightly | Lane::Weekly)
    }
}

impl fmt::Display for Lane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Validate a requested lane wall limit: `1..=3600` seconds.
///
/// # Errors
/// A limit of 0 or above 3600 s (RULE 1.1: a lane that does not fit is split, never given a longer limit).
pub fn lane_timeout(secs: u64) -> Result<Duration, String> {
    if (1..=LANE_TIMEOUT_S).contains(&secs) {
        Ok(Duration::from_secs(secs))
    } else {
        Err(format!(
            "lane timeout {secs} s is outside 1..={LANE_TIMEOUT_S} (RULE 1.1: split the lane, never raise the limit, \
             §46.5)"
        ))
    }
}

/// The environment every child of a lane gets: RULE 1.1's thread caps, no rch self-healing (a daemon started by the
/// shim would join the check's process group and die with it at a timeout), and the candidate revision when known.
#[must_use]
pub fn child_env(git_rev: Option<&str>) -> Vec<(String, String)> {
    let mut env = vec![
        ("RUST_TEST_THREADS".to_owned(), THREAD_CAP.to_string()),
        ("RAYON_NUM_THREADS".to_owned(), THREAD_CAP.to_string()),
        ("RCH_NO_SELF_HEALING".to_owned(), "1".to_owned()),
    ];
    if let Some(rev) = git_rev {
        env.push(("FCHEM_GIT_REV".to_owned(), rev.to_owned()));
        let allow = std::env::var("RCH_ENV_ALLOWLIST").unwrap_or_default();
        let mut names: Vec<&str> = allow
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if !names.contains(&"FCHEM_GIT_REV") {
            names.push("FCHEM_GIT_REV");
        }
        env.push(("RCH_ENV_ALLOWLIST".to_owned(), names.join(",")));
    }
    env
}

fn integer(value: Option<&TomlValue>) -> Option<i64> {
    match value? {
        TomlValue::String(_) => value?.as_str()?.trim().parse().ok(),
        v => v.as_i64(),
    }
}

/// The RULE 1.1 config check over `.cargo/config.toml`: `[build] jobs = 8`, and `[env] RAYON_NUM_THREADS` and
/// `RUST_TEST_THREADS` each in `1..=8`. Returns the findings (empty when it passes).
#[must_use]
pub fn check_config_text(text: &str) -> Vec<String> {
    let doc = match parse_toml(text) {
        Ok(d) => d,
        Err(e) => return vec![format!(".cargo/config.toml does not parse: {e:?}")],
    };
    let mut findings = Vec::new();
    let jobs = doc
        .get("build")
        .and_then(TomlValue::as_table)
        .and_then(|b| integer(b.get("jobs")));
    if jobs != Some(8) {
        findings.push(format!("[build] jobs is {jobs:?}, expected 8 (§46.5)"));
    }
    let env = doc.get("env").and_then(TomlValue::as_table);
    for var in ["RAYON_NUM_THREADS", "RUST_TEST_THREADS"] {
        let value = env.and_then(|e| {
            let v = e.get(var)?;
            match v {
                TomlValue::String(_) => integer(Some(v)),
                _ => integer(v.as_table().and_then(|t| t.get("value"))),
            }
        });
        match value {
            Some(n) if (1..=i64::from(THREAD_CAP)).contains(&n) => {}
            other => findings.push(format!(
                "[env] {var} is {other:?}, expected an integer in 1..={THREAD_CAP} (RULE 1.1)"
            )),
        }
    }
    findings
}

/// The heavy-lane disk preflight: `<sbh> check --need 20G <root>`. `Pass` lets the lane start; anything else (a
/// non-zero exit, a timeout, an `sbh` that cannot start) keeps it from starting and is recorded as a failure.
#[must_use]
pub fn preflight(sbh: &Path, root: &Path, env: &RunEnv) -> (Outcome, String) {
    let args = vec![
        "check".to_owned(),
        "--need".to_owned(),
        SBH_NEED.to_owned(),
        root.display().to_string(),
    ];
    match run_process(sbh, &args, env, Duration::from_secs(120)) {
        Ok(run) if run.timed_out => (
            Outcome::TimedOut("sbh preflight timeout 120 s".to_owned()),
            run.stderr,
        ),
        Ok(run) if run.code == Some(0) => (Outcome::Pass, run.stdout),
        Ok(run) => (
            Outcome::Fail {
                code: run.code.unwrap_or(-1),
            },
            format!("{}{}", run.stdout, run.stderr),
        ),
        Err(why) => (Outcome::CannotStart(why), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanes_parse_and_only_heavy_lanes_need_the_preflight() {
        for lane in Lane::ALL {
            assert_eq!(Lane::parse(lane.as_str()), Some(lane));
        }
        assert_eq!(Lane::parse("hourly"), None);
        assert!(!Lane::Merge.heavy() && Lane::Nightly.heavy() && Lane::Weekly.heavy());
        assert!(
            lane_timeout(3600).is_ok() && lane_timeout(3601).is_err() && lane_timeout(0).is_err()
        );
    }

    #[test]
    fn config_check_requires_jobs_8_and_both_thread_caps() {
        let ok = "[build]\njobs = 8\n[env]\nRAYON_NUM_THREADS = \"8\"\nRUST_TEST_THREADS = \"8\"\n";
        assert!(check_config_text(ok).is_empty());
        assert_eq!(
            check_config_text(&ok.replace("jobs = 8", "jobs = 16")).len(),
            1
        );
        assert_eq!(
            check_config_text(&ok.replace("RUST_TEST_THREADS = \"8\"\n", "")).len(),
            1
        );
        assert_eq!(
            check_config_text(&ok.replace("\"8\"\nRUST", "\"9\"\nRUST")).len(),
            1
        );
        assert_eq!(
            check_config_text(include_str!("../../../.cargo/config.toml")),
            Vec::<String>::new(),
            "the committed config"
        );
    }
}

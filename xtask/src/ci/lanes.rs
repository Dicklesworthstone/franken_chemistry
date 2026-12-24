//! The CI lanes (BD-027.03; plan §46.5, §47.5; §56.0 rule 5): `merge` (every check, on every candidate), `nightly`
//! (the envelope, lab and accounting batteries, and those not built yet) and `weekly` (the upstream audit).
//!
//! Every lane runs under RULE 1.1: a lane wall limit of at most [`LANE_TIMEOUT_S`] (3600 s; a larger value is refused,
//! never granted: a lane that does not fit is split, §46.5), at most 8 threads per test runner and Rayon pool (set on
//! every child), and Cargo's `[build] jobs` in `1..=8` from `.cargo/config.toml` ([`check_config_text`]). The heavy lanes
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

/// The environment every child of a lane gets: RULE 1.1's thread caps, zero dev/test debuginfo defaults (FW-79.14),
/// no rch self-healing, the candidate revision when known, and `RCH_ENV_ALLOWLIST` forwarding those vars.
#[must_use]
pub fn child_env(git_rev: Option<&str>) -> Vec<(String, String)> {
    let allow = std::env::var("RCH_ENV_ALLOWLIST").unwrap_or_default();
    child_env_with_allowlist(git_rev, &allow)
}

fn child_env_with_allowlist(git_rev: Option<&str>, allow: &str) -> Vec<(String, String)> {
    let mut env = vec![
        ("RUST_TEST_THREADS".to_owned(), THREAD_CAP.to_string()),
        ("RAYON_NUM_THREADS".to_owned(), THREAD_CAP.to_string()),
        ("RCH_NO_SELF_HEALING".to_owned(), "1".to_owned()),
    ];
    let mut names: Vec<&str> = allow
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut forward = |var: &'static str, value: &str| {
        env.push((var.to_owned(), value.to_owned()));
        if !names.contains(&var) {
            names.push(var);
        }
    };
    forward("CARGO_PROFILE_DEV_DEBUG", "0");
    forward("CARGO_PROFILE_TEST_DEBUG", "0");
    if let Some(rev) = git_rev {
        forward("FCHEM_GIT_REV", rev);
    }
    env.push(("RCH_ENV_ALLOWLIST".to_owned(), names.join(",")));
    env
}

fn thread_count(value: &TomlValue) -> Option<i64> {
    // Cargo accepts a string or a table with a string value. A relative
    // value expands to a path, which cannot set a thread count.
    let limit = match value {
        TomlValue::Table(t) => match t.get("relative") {
            None | Some(TomlValue::Bool(false)) => t.get("value")?,
            _ => return None,
        },
        other => other,
    };
    limit.as_str()?.parse().ok()
}

/// The RULE 1.1 config check over `.cargo/config.toml`: `[build] jobs`, `[env] RAYON_NUM_THREADS`, and
/// `RUST_TEST_THREADS` each in `1..=8`. Returns the findings (empty when it passes).
#[must_use]
pub fn check_config_text(text: &str) -> Vec<String> {
    let doc = match parse_toml(text) {
        Ok(d) => d,
        Err(e) => return vec![format!(".cargo/config.toml does not parse: {e:?}")],
    };
    let mut findings = Vec::new();
    let get = |section: &str, key: &str| doc.get(section)?.as_table()?.get(key);
    let mut check = |section: &str, key: &str, value: Option<i64>| {
        if !value.is_some_and(|n| (1..=i64::from(THREAD_CAP)).contains(&n)) {
            findings.push(format!(
                "[{section}] {key} is {value:?}, expected 1..={THREAD_CAP} (RULE 1.1, §46.5)"
            ));
        }
    };
    let jobs = get("build", "jobs").and_then(TomlValue::as_i64);
    check("build", "jobs", jobs);
    for var in ["RAYON_NUM_THREADS", "RUST_TEST_THREADS"] {
        check("env", var, get("env", var).and_then(thread_count));
    }
    findings
}

/// The heavy-lane disk preflight: `<sbh> check --need 20G <root>`. `Pass` lets the lane start; anything else
/// keeps it from starting and is recorded as a failure.
#[must_use]
pub fn preflight(sbh: &Path, root: &Path, env: &RunEnv) -> (Outcome, String) {
    let args = ["check", "--need", SBH_NEED, &root.display().to_string()].map(str::to_owned);
    match run_process(sbh, &args, env, Duration::from_secs(120)) {
        Ok(r) if r.timed_out => (
            Outcome::TimedOut("sbh preflight timeout 120 s".into()),
            r.stderr,
        ),
        Ok(r) if r.code == Some(0) => (Outcome::Pass, r.stdout),
        Ok(r) => (
            Outcome::Fail {
                code: r.code.unwrap_or(-1),
            },
            format!("{}{}", r.stdout, r.stderr),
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
    fn config_check_accepts_jobs_1_to_8_and_requires_both_thread_caps() {
        let ok = "[build]\njobs = 8\n[env]\nRAYON_NUM_THREADS = \"8\"\nRUST_TEST_THREADS = \"8\"\n";
        assert!(check_config_text(ok).is_empty());
        for j in 1..=THREAD_CAP {
            assert!(
                check_config_text(&ok.replace("jobs = 8", &format!("jobs = {j}"))).is_empty(),
                "jobs = {j} must pass"
            );
        }
        for bad in ["jobs = 0", "jobs = 9", "jobs = 16", "jobs = \"1\""] {
            assert_eq!(
                check_config_text(&ok.replace("jobs = 8", bad)).len(),
                1,
                "{bad} must fail"
            );
        }
        for invalid in [
            "8",
            "\" 8\"",
            "{ value = 8 }",
            "{ value = \"8\", relative = true }",
        ] {
            assert_eq!(
                check_config_text(&ok.replacen("\"8\"", invalid, 1)).len(),
                1
            );
        }
        let table = ok.replacen("\"8\"", "{ value = \"1\", force = true }", 1);
        assert!(check_config_text(&table).is_empty());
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

    #[test]
    fn child_env_sets_and_forwards_zero_debuginfo_defaults() {
        for rev in [None, Some("abcdef")] {
            let env = child_env_with_allowlist(rev, "EXISTING, CARGO_PROFILE_DEV_DEBUG, ");
            let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
            assert_eq!(get("CARGO_PROFILE_DEV_DEBUG"), Some("0"));
            assert_eq!(get("CARGO_PROFILE_TEST_DEBUG"), Some("0"));
            let allow: Vec<&str> = get("RCH_ENV_ALLOWLIST")
                .expect("allowlist set")
                .split(',')
                .collect();
            assert!(allow.contains(&"EXISTING"));
            assert_eq!(
                allow
                    .iter()
                    .filter(|&&s| s == "CARGO_PROFILE_DEV_DEBUG")
                    .count(),
                1
            );
            assert!(allow.contains(&"CARGO_PROFILE_TEST_DEBUG"));
            assert_eq!(allow.contains(&"FCHEM_GIT_REV"), rev.is_some());
        }
        let env = child_env_with_allowlist(None, "FCHEM_GIT_REV");
        assert!(!env.iter().any(|(key, _)| key == "FCHEM_GIT_REV"));
        assert!(env.iter().any(|(key, list)| {
            key == "RCH_ENV_ALLOWLIST" && list.split(',').any(|s| s == "FCHEM_GIT_REV")
        }));
    }
}

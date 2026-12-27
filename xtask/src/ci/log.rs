//! The CI log (BD-027.05; plan §48.10 CGR-06, §56.0): one §56.0 line per registered check, per check run, per arm and
//! direction, and per lane, so a reviewer sees from the log alone that each check ran on the candidate, that each
//! planted defect failed and that each honest control passed in that run.
//!
//! Arm results are read from libtest's own result lines (`test <name> ... ok|FAILED|ignored`) in the output of the
//! run that executed the arm suites. An arm passes only in a completed suite when every report of it is `ok`: a planted
//! test is `ok` when it caught its plant, an honest one when its control passed. A registered arm that did not run,
//! failed or was ignored fails its check, and so does a check with no planted or no honest arm ([`judge_arms`]).
//! Every line is rendered through [`RunLine`], which validates it with `check-log`'s reader before it is written.
//!
//! What green does NOT prove: that the registered arms are all the arms a check needs, or that libtest's report is
//! more than what the test asserted.

use std::collections::BTreeMap;
use std::time::Instant;

use super::aggregate::Outcome;
use super::registry::Arm;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// Only import one §56.0 record from the site checker. Exit zero by itself
/// cannot establish that the clean site and each altered copy were checked.
pub(super) fn web_gate_record<'a>(
    output: &'a str,
    revision: Option<&str>,
    outcome: &Outcome,
) -> Option<&'a str> {
    use crate::json::{JsonValue, parse_json_strict};

    let mut lines = output.lines();
    let line = lines.next()?;
    if lines.next().is_some() || !crate::journey::log::validate_log_line(1, line).is_empty() {
        return None;
    }
    let parsed = parse_json_strict(line).ok()?;
    let row = parsed.as_object()?;
    if row.get("stage")?.as_str()? != "FW-68.01/web-gates"
        || row.get("git_rev")?.as_str()? != revision?
        || row.get("outcome")?.as_str()? != outcome.log_outcome()
        || row.get("colour")? != &JsonValue::Null
        || !row.get("grants")?.as_array()?.is_empty()
        || row.get("policy")? != &JsonValue::Null
    {
        return None;
    }
    let detail = row.get("detail")?.as_object()?;
    if *outcome != Outcome::Pass {
        return (detail.get("exit_code")?.as_u64()? == 1).then_some(line);
    }
    let digest = detail.get("site_digest")?.as_str()?.strip_prefix("b3:")?;
    let codes = detail.get("exit_codes")?.as_object()?;
    let gates = ["claims", "language", "priority", "module"];
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        || detail.get("exit_code")?.as_u64()? != 0
        || detail.get("caught")?.as_u64()? != 4
        || detail.get("expected")?.as_u64()? != 4
        || codes.len() != gates.len() + 1
        || codes.get("baseline")?.as_u64()? != 0
        || gates
            .iter()
            .any(|g| codes.get(*g).and_then(JsonValue::as_u64) != Some(1))
    {
        return None;
    }
    Some(line)
}

/// One libtest report of a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TestStatus {
    /// `ok`.
    Ok,
    /// `FAILED`.
    Failed,
    /// `ignored`.
    Ignored,
}

/// Every `test <name> ... <status>` line in `text`, by test name (a name reported twice keeps both reports).
#[must_use]
pub fn libtest_results(text: &str) -> BTreeMap<String, Vec<TestStatus>> {
    let mut out: BTreeMap<String, Vec<TestStatus>> = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim_end().strip_prefix("test ") else {
            continue;
        };
        let Some((name, status)) = rest.split_once(" ... ") else {
            continue;
        };
        let status = match status.trim() {
            "ok" => TestStatus::Ok,
            "FAILED" => TestStatus::Failed,
            s if s == "ignored" || s.starts_with("ignored,") => TestStatus::Ignored,
            _ => continue,
        };
        out.entry(name.trim().to_owned()).or_default().push(status);
    }
    out
}

/// One arm's verdict in a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmVerdict {
    /// The arm.
    pub arm: Arm,
    /// What libtest reported (`ok`, `FAILED`, `ignored`, `did not run`, or the arm run's own failure).
    pub observed: String,
    /// Whether it passed.
    pub ok: bool,
}

/// A check's arms in one run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArmsJudgement {
    /// Each registered arm's verdict.
    pub verdicts: Vec<ArmVerdict>,
    /// Why the arms fail the check (empty when they pass).
    pub findings: Vec<String>,
    /// The arm run was `Unavailable` (the rch build path refused it): blocked, not failed.
    pub unavailable: Option<String>,
}

impl ArmsJudgement {
    /// Passed planted and honest arms.
    #[must_use]
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        let count = |f: fn(&ArmVerdict) -> bool| self.verdicts.iter().filter(|v| f(v)).count();
        (
            count(|v| v.ok && v.arm.dirs.planted()),
            count(|v| v.arm.dirs.planted()),
            count(|v| v.ok && v.arm.dirs.honest()),
            count(|v| v.arm.dirs.honest()),
        )
    }
}

/// Judge `arms` against the libtest `results` of the run that executed them. `run` is that run's outcome: when it
/// could not run (cannot start, timeout, panic) every arm fails with that cause; when the build path refused it, the
/// arms are `Unavailable`.
#[must_use]
pub fn judge_arms(
    arms: &[Arm],
    results: &BTreeMap<String, Vec<TestStatus>>,
    run: &Outcome,
) -> ArmsJudgement {
    let mut j = ArmsJudgement::default();
    if !arms.iter().any(|a| a.dirs.planted()) {
        j.findings.push(
            "no planted arm registered: the log cannot show the check failing (CGR-06)".to_owned(),
        );
    }
    if !arms.iter().any(|a| a.dirs.honest()) {
        j.findings.push(
            "no honest arm registered: the log cannot show the check passing (CGR-06)".to_owned(),
        );
    }
    let broken = match run {
        outcome if outcome.completed_suite() => None,
        Outcome::Unavailable(why) => {
            j.unavailable = Some(why.clone());
            Some(format!("arm run Unavailable: {why}"))
        }
        other => Some(format!("arm run {}", other.cause())),
    };
    for arm in arms {
        let reports = results.get(arm.test).map(Vec::as_slice).unwrap_or(&[]);
        let (observed, ok) = match (&broken, reports) {
            (Some(why), _) => (why.clone(), false),
            (_, r) if !r.is_empty() && r.iter().all(|s| *s == TestStatus::Ok) => {
                ("ok".to_owned(), true)
            }
            (_, r) if r.contains(&TestStatus::Failed) => ("FAILED".to_owned(), false),
            (_, r) if r.contains(&TestStatus::Ignored) => ("ignored".to_owned(), false),
            (None, _) => ("did not run".to_owned(), false),
        };
        if !ok && j.unavailable.is_none() {
            let dir = match (arm.dirs.planted(), arm.dirs.honest()) {
                (true, true) => "planted and honest",
                (true, false) => "planted",
                _ => "honest",
            };
            let what = match observed.as_str() {
                "FAILED" if arm.dirs.planted() && !arm.dirs.honest() => "plant not detected",
                "FAILED" if !arm.dirs.planted() => "honest control failed",
                _ => observed.as_str(),
            };
            j.findings
                .push(format!("{dir} arm {}::{}: {what}", arm.target, arm.test));
        }
        j.verdicts.push(ArmVerdict {
            arm: *arm,
            observed,
            ok,
        });
    }
    j
}

pub(super) fn arm_stages(check: &str, arm: Arm) -> impl Iterator<Item = String> + '_ {
    [
        ("planted", arm.dirs.planted()),
        ("honest", arm.dirs.honest()),
    ]
    .into_iter()
    .filter(|(_, applies)| *applies)
    .map(move |(dir, _)| format!("ci/{check}/{}::{}/{dir}", arm.target, arm.test))
}

pub(super) fn arm_digest(arm: Arm) -> String {
    digest(format!("{}/{}/{}", arm.package, arm.target, arm.test).as_bytes())
}

/// The §56.0 lines for a check's arms: one per arm and direction, stage `ci/<check>/<target>::<test>/<dir>`.
///
/// # Errors
/// A line the `check-log` reader refuses.
pub fn arm_lines(
    check: &str,
    judgement: &ArmsJudgement,
    run_output: &str,
    started: Instant,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for v in &judgement.verdicts {
        for stage in arm_stages(check, v.arm) {
            let outcome = if v.ok {
                "PASS"
            } else if judgement.unavailable.is_some() {
                "Unavailable"
            } else {
                "FAIL"
            };
            lines.push(
                RunLine::check("BD-027.05", stage, started)
                    .input("arm_run_output", digest(run_output.as_bytes()))
                    .input("arm", arm_digest(v.arm))
                    .outcome(outcome)
                    .extra("package", jstr(v.arm.package))
                    .extra("libtest", jstr(&v.observed))
                    .render()?,
            );
        }
    }
    Ok(lines)
}

/// The JSON array of `items` as strings.
#[must_use]
pub fn json_strs<S: AsRef<str>>(items: &[S]) -> String {
    format!(
        "[{}]",
        items
            .iter()
            .map(|s| jstr(s.as_ref()))
            .collect::<Vec<_>>()
            .join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ci::registry::{Arm, Dirs};

    const P: Arm = Arm {
        package: "xtask",
        target: "t",
        test: "planted_x_fails",
        dirs: Dirs::Planted,
    };
    const H: Arm = Arm {
        package: "xtask",
        target: "t",
        test: "honest_x_passes",
        dirs: Dirs::Honest,
    };

    #[test]
    fn libtest_lines_are_read_by_name() {
        let r = libtest_results(
            "running 3 tests\ntest a ... ok\ntest b ... FAILED\ntest c ... ignored, slow\ntest d ... bench\n",
        );
        assert_eq!(r.get("a").map(Vec::as_slice), Some(&[TestStatus::Ok][..]));
        assert_eq!(
            r.get("b").map(Vec::as_slice),
            Some(&[TestStatus::Failed][..])
        );
        assert_eq!(
            r.get("c").map(Vec::as_slice),
            Some(&[TestStatus::Ignored][..])
        );
        assert!(!r.contains_key("d"));
    }

    #[test]
    fn both_arms_ok_pass_and_a_missing_failed_or_ignored_arm_fails() {
        let ok = libtest_results("test planted_x_fails ... ok\ntest honest_x_passes ... ok\n");
        let j = judge_arms(&[P, H], &ok, &Outcome::Pass);
        assert!(j.findings.is_empty(), "{j:?}");
        assert_eq!(j.counts(), (1, 1, 1, 1));
        let failed =
            libtest_results("test planted_x_fails ... FAILED\ntest honest_x_passes ... ok\n");
        let j = judge_arms(&[P, H], &failed, &Outcome::Fail { code: 101 });
        assert_eq!(
            j.findings,
            ["planted arm t::planted_x_fails: plant not detected"]
        );
        let j = judge_arms(
            &[P, H],
            &libtest_results("test honest_x_passes ... ok\n"),
            &Outcome::Pass,
        );
        assert_eq!(j.findings, ["planted arm t::planted_x_fails: did not run"]);
        let j = judge_arms(&[P], &ok, &Outcome::Pass);
        assert_eq!(j.findings.len(), 1, "no honest arm: {j:?}");
        let j = judge_arms(&[P, H], &ok, &Outcome::Unavailable("[RCH] refusing".into()));
        assert!(
            j.findings.is_empty() && j.unavailable.is_some(),
            "a build refusal blocks the arms: {j:?}"
        );
        assert_eq!(j.counts(), (0, 1, 0, 1));
        for interrupted in [
            Outcome::TimedOut("lane".into()),
            Outcome::CannotStart("missing".into()),
            Outcome::Panicked("boom".into()),
            Outcome::Fail { code: -1 },
        ] {
            let j = judge_arms(&[P, H], &ok, &interrupted);
            assert_eq!(j.counts(), (0, 1, 0, 1), "{interrupted:?}");
            assert_eq!(j.findings.len(), 2);
        }
        let j = judge_arms(&[P, H], &BTreeMap::new(), &Outcome::TimedOut("lane".into()));
        assert_eq!(j.findings.len(), 2, "{j:?}");
    }
}

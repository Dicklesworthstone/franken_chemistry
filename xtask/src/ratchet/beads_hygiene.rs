//! Read-only beads queue & Two-Track hygiene verifier (`cargo xtask check-beads-hygiene`; BD-074.07, BD-074.08).
//!
//! Scans `.beads/issues.jsonl` strictly read-only for:
//! 1. Dangling dependency targets (always fail).
//! 2. Closed issues still citing an open/in_progress/blocked blocker (`closed-with-open-blocker`, always fail).
//! 3. Stale `in_progress` issues untouched beyond `--stale-hours` (default 48 h; advisory unless `--strict-hygiene`).
//! 4. Un-deferred external wet-lab tasks (`kind:external-lab` or matching external physical measurement phrases)
//!    currently polluting `br ready` (advisory unless `--strict-hygiene`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::{next_arg, next_path};

pub const SCHEMA: &str = "fchem.beads-hygiene.v1";
pub const BEADS_JSONL: &str = ".beads/issues.jsonl";
pub const BEAD: &str = "BD-074.07";
pub const DEFAULT_STALE_HOURS: u64 = 48;

const CLI_USE: &str = "\
Usage: cargo xtask check-beads-hygiene [OPTIONS]

Read-only queue hygiene check over `.beads/issues.jsonl` (dangling deps, closed-with-open-blocker,
stale in_progress >48h, and un-deferred external wet-lab tasks polluting ready work).

Options:
  --workspace-root PATH  workspace root containing .beads/issues.jsonl (default: current directory)
  --jsonl PATH           override path to issues.jsonl
  --target-rev REV       read the tracker committed at REV, which must be HEAD (rch never sends .beads/ to a worker)
  --stale-hours N        hours after which an untouched in_progress bead is flagged stale (default: 48)
  --now-epoch SECS       override current UTC Unix timestamp for deterministic testing
  --strict-hygiene       exit 1 on advisory queue-hygiene warnings (stale in_progress / ready external-lab) as well as structural errors
  --log PATH             append one §56.0 JSON-lines record to PATH
  --json                 emit canonical JSON (`fchem.beads-hygiene.v1`)
  -h, --help             show this message
";

const WET_LAB_PHRASES: &[&str] = &[
    "wet-lab",
    "wet lab",
    "physical measurement",
    "lab acquisition",
    "laboratory measurement",
    "external lab",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HygieneSeverity {
    Error,
    Advisory,
}

impl HygieneSeverity {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Advisory => "advisory",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HygieneFinding {
    severity: HygieneSeverity,
    rule: String,
    issue_id: String,
    detail: String,
}

impl HygieneFinding {
    fn new(severity: HygieneSeverity, rule: &str, issue_id: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            severity,
            rule: rule.to_owned(),
            issue_id: issue_id.into(),
            detail: detail.into(),
        }
    }

    #[must_use] pub const fn severity(&self) -> HygieneSeverity { self.severity }
    #[must_use] pub fn rule(&self) -> &str { &self.rule }
    #[must_use] pub fn issue_id(&self) -> &str { &self.issue_id }
    #[must_use] pub fn detail(&self) -> &str { &self.detail }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeadsHygieneReport {
    issues_scanned: usize,
    stale_in_progress: usize,
    ready_external_lab: usize,
    dangling_deps: usize,
    closed_with_open_blocker: usize,
    findings: Vec<HygieneFinding>,
}

impl BeadsHygieneReport {
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.findings.iter().any(|f| f.severity == HygieneSeverity::Error)
    }

    #[must_use]
    pub fn is_ok(&self, strict_hygiene: bool) -> bool {
        if strict_hygiene {
            self.findings.is_empty()
        } else {
            !self.has_errors()
        }
    }

    #[must_use] pub const fn issues_scanned(&self) -> usize { self.issues_scanned }
    #[must_use] pub const fn stale_in_progress(&self) -> usize { self.stale_in_progress }
    #[must_use] pub const fn ready_external_lab(&self) -> usize { self.ready_external_lab }
    #[must_use] pub const fn dangling_deps(&self) -> usize { self.dangling_deps }
    #[must_use] pub const fn closed_with_open_blocker(&self) -> usize { self.closed_with_open_blocker }
    #[must_use] pub fn findings(&self) -> &[HygieneFinding] { &self.findings }

    #[must_use]
    pub fn to_json(&self, strict_hygiene: bool) -> String {
        let items: Vec<String> = self.findings.iter().map(|f| format!(
            "{{\"severity\":{},\"rule\":{},\"issue_id\":{},\"detail\":{}}}",
            jstr(f.severity.as_str()), jstr(&f.rule), jstr(&f.issue_id), jstr(&f.detail),
        )).collect();
        format!(
            "{{\"schema\":{},\"ok\":{},\"strict_hygiene\":{},\"issues_scanned\":{},\"stale_in_progress\":{},\"ready_external_lab\":{},\"dangling_deps\":{},\"closed_with_open_blocker\":{},\"findings\":[{}]}}",
            jstr(SCHEMA),
            self.is_ok(strict_hygiene),
            strict_hygiene,
            self.issues_scanned,
            self.stale_in_progress,
            self.ready_external_lab,
            self.dangling_deps,
            self.closed_with_open_blocker,
            items.join(","),
        )
    }

    #[must_use]
    pub fn to_text(&self, strict_hygiene: bool) -> String {
        let mut s = String::new();
        let tag = if self.is_ok(strict_hygiene) { "PASS" } else { "FAIL" };
        let _ = writeln!(
            s,
            "{tag} check-beads-hygiene: scanned={}, dangling={}, closed_open_blocker={}, stale_in_progress={}, ready_external_lab={}",
            self.issues_scanned,
            self.dangling_deps,
            self.closed_with_open_blocker,
            self.stale_in_progress,
            self.ready_external_lab,
        );
        for f in &self.findings {
            let _ = writeln!(s, "  - [{}][{}] {}: {}", f.severity.as_str(), f.rule, f.issue_id, f.detail);
        }
        s
    }
}

/// Parse RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SS[.frac]Z`) into Unix seconds (std-only).
#[must_use]
pub fn parse_rfc3339_utc_secs(s: &str) -> Option<i64> {
    let base = s.strip_suffix('Z')?;
    let (date, time_raw) = base.split_once('T')?;
    let time = time_raw.split('.').next()?;
    let mut d = date.split('-');
    let year: i64 = d.next()?.parse().ok()?;
    let month: i64 = d.next()?.parse().ok()?;
    let day: i64 = d.next()?.parse().ok()?;
    if d.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut t = time.split(':');
    let hour: i64 = t.next()?.parse().ok()?;
    let min: i64 = t.next()?.parse().ok()?;
    let sec: i64 = t.next()?.parse().ok()?;
    if t.next().is_some() || hour > 23 || min > 59 || sec > 60 {
        return None;
    }
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3_600 + min * 60 + sec)
}

struct ParsedIssue {
    id: String,
    external_ref: String,
    title: String,
    status: String,
    issue_type: String,
    updated_at: String,
    labels: Vec<String>,
    deps: Vec<(String, String)>, // (dep_type, target_id)
}

fn parse_jsonl(text: &str) -> Result<Vec<ParsedIssue>, String> {
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val = parse_json(trimmed).map_err(|e| format!("issues.jsonl:{}: invalid JSON: {e}", idx + 1))?;
        let obj = val.as_object().ok_or_else(|| format!("issues.jsonl:{}: expected JSON object", idx + 1))?;
        let str_opt = |k: &str| obj.get(k).and_then(JsonValue::as_str).unwrap_or("").to_owned();
        let id = str_opt("id");
        if id.is_empty() {
            return Err(format!("issues.jsonl:{}: missing `id`", idx + 1));
        }
        let labels = obj
            .get("labels")
            .and_then(JsonValue::as_array)
            .map(|a| a.iter().filter_map(JsonValue::as_str).map(str::to_owned).collect())
            .unwrap_or_default();
        let mut deps = Vec::new();
        if let Some(arr) = obj.get("dependencies").and_then(JsonValue::as_array) {
            for d in arr {
                if let Some(do_) = d.as_object() {
                    let dtype = do_.get("type").and_then(JsonValue::as_str).unwrap_or("").to_owned();
                    let target = do_.get("depends_on_id").and_then(JsonValue::as_str).unwrap_or("").to_owned();
                    if !target.is_empty() {
                        deps.push((dtype, target));
                    }
                }
            }
        }
        out.push(ParsedIssue {
            id,
            external_ref: str_opt("external_ref"),
            title: str_opt("title"),
            status: str_opt("status"),
            issue_type: str_opt("issue_type"),
            updated_at: str_opt("updated_at"),
            labels,
            deps,
        });
    }
    Ok(out)
}

fn is_external_lab_issue(issue: &ParsedIssue) -> bool {
    if issue.labels.iter().any(|l| l == "kind:external-lab") {
        return true;
    }
    let lower = issue.title.to_ascii_lowercase();
    WET_LAB_PHRASES.iter().any(|p| lower.contains(p))
}

/// Evaluate beads queue hygiene over JSONL text at reference Unix time `now_epoch_s`.
pub fn evaluate_jsonl(
    text: &str,
    now_epoch_s: i64,
    stale_hours: u64,
) -> Result<BeadsHygieneReport, String> {
    let issues = parse_jsonl(text)?;
    let by_id: BTreeMap<&str, &ParsedIssue> = issues.iter().map(|i| (i.id.as_str(), i)).collect();
    let mut children_open: BTreeSet<&str> = BTreeSet::new();
    for issue in &issues {
        if issue.status != "closed" {
            for (dt, target) in &issue.deps {
                if dt == "parent-child" {
                    children_open.insert(target.as_str());
                }
            }
        }
    }

    let stale_secs = i64::try_from(stale_hours.saturating_mul(3_600)).unwrap_or(i64::MAX);
    let mut findings = Vec::new();
    let mut stale_in_progress = 0usize;
    let mut ready_external_lab = 0usize;
    let mut dangling_deps = 0usize;
    let mut closed_with_open_blocker = 0usize;

    for issue in &issues {
        let label_id = if issue.external_ref.is_empty() {
            issue.id.as_str()
        } else {
            issue.external_ref.as_str()
        };
        let mut has_open_blocker = false;

        for (dt, target) in &issue.deps {
            let Some(dep) = by_id.get(target.as_str()) else {
                dangling_deps += 1;
                findings.push(HygieneFinding::new(
                    HygieneSeverity::Error,
                    "beads-hygiene/dangling-dependency",
                    label_id,
                    format!("{dt} dependency target `{target}` does not exist in issues.jsonl"),
                ));
                continue;
            };
            if dt == "blocks" && dep.status != "closed" {
                has_open_blocker = true;
                if issue.status == "closed" {
                    closed_with_open_blocker += 1;
                    findings.push(HygieneFinding::new(
                        HygieneSeverity::Error,
                        "beads-hygiene/closed-with-open-blocker",
                        label_id,
                        format!(
                            "closed issue depends on non-closed blocker `{}` (status `{}`)",
                            if dep.external_ref.is_empty() { &dep.id } else { &dep.external_ref },
                            dep.status
                        ),
                    ));
                }
            }
        }

        if issue.status == "in_progress"
            && let Some(upd) = parse_rfc3339_utc_secs(&issue.updated_at)
            && now_epoch_s.saturating_sub(upd) > stale_secs
        {
            stale_in_progress += 1;
            let age_h = now_epoch_s.saturating_sub(upd) / 3_600;
            findings.push(HygieneFinding::new(
                HygieneSeverity::Advisory,
                "beads-hygiene/stale-in-progress",
                label_id,
                format!("in_progress bead untouched for {age_h}h (> {stale_hours}h threshold; updated_at={})", issue.updated_at),
            ));
        }

        let is_ready = issue.status == "open"
            && !has_open_blocker
            && !(issue.issue_type == "epic" && children_open.contains(issue.id.as_str()));
        if is_ready && is_external_lab_issue(issue) {
            ready_external_lab += 1;
            findings.push(HygieneFinding::new(
                HygieneSeverity::Advisory,
                "beads-hygiene/ready-external-lab",
                label_id,
                format!("external wet-lab task `{}` is open and ready (mark `deferred` so it does not pollute `br ready`)", issue.title),
            ));
        }
    }

    Ok(BeadsHygieneReport {
        issues_scanned: issues.len(),
        stale_in_progress,
        ready_external_lab,
        dangling_deps,
        closed_with_open_blocker,
        findings,
    })
}

/// CLI entrypoint for `cargo xtask check-beads-hygiene`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut jsonl: Option<PathBuf> = None;
    let mut target_rev: Option<&str> = None;
    let mut stale_hours = DEFAULT_STALE_HOURS;
    let mut now_override: Option<i64> = None;
    let mut strict_hygiene = false;
    let mut log_path: Option<PathBuf> = None;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => { let _ = write!(out, "{CLI_USE}"); return Ok(0); }
            "--json" => { json_mode = true; i += 1; }
            "--strict-hygiene" => { strict_hygiene = true; i += 1; }
            "--workspace-root" => root = next_path(args, &mut i, "--workspace-root")?,
            "--jsonl" => jsonl = next_path(args, &mut i, "--jsonl")?,
            "--target-rev" => target_rev = Some(next_arg(args, &mut i, "--target-rev")?),
            "--log" => log_path = next_path(args, &mut i, "--log")?,
            "--stale-hours" => {
                let v = next_arg(args, &mut i, "--stale-hours")?;
                stale_hours = v.parse().map_err(|_| format!("invalid --stale-hours `{v}`"))?;
            }
            "--now-epoch" => {
                let v = next_arg(args, &mut i, "--now-epoch")?;
                now_override = Some(v.parse().map_err(|_| format!("invalid --now-epoch `{v}`"))?);
            }
            other => return Err(format!("unknown option `{other}` for `check-beads-hygiene`\n\n{CLI_USE}")),
        }
    }

    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    if jsonl.is_some() && target_rev.is_some() {
        return Err("--jsonl conflicts with --target-rev".into());
    }
    let jsonl_path = jsonl.unwrap_or_else(|| root.join(BEADS_JSONL));
    let raw = match target_rev {
        Some(rev) => super::cli::committed_issues(&root, rev)?,
        None => std::fs::read_to_string(&jsonl_path)
            .map_err(|e| format!("read {}: {e}", jsonl_path.display()))?,
    };
    let now_s = now_override.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_secs()).ok())
            .unwrap_or(0)
    });
    let report = evaluate_jsonl(&raw, now_s, stale_hours)?;
    let ok = report.is_ok(strict_hygiene);
    if let Some(lp) = &log_path {
        let j = report.to_json(strict_hygiene);
        let line = RunLine::check(BEAD, "check-beads-hygiene", started)
            .input(BEADS_JSONL, digest(raw.as_bytes()))
            .input("beads_hygiene_report", digest(j.as_bytes()))
            .outcome(if ok { "PASS" } else { "FAIL" })
            .render()?;
        crate::check_substrate::write_lines(lp, &[line])?;
    }
    Ok(crate::emit(ok, &report.to_text(strict_hygiene), &report.to_json(strict_hygiene), json_mode, out, err))
}

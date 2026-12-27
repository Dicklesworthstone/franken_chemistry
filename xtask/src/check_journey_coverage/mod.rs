//! `xtask check-journey-coverage` (BD-068.02; §37.3, §44.4, §54.0 rule 7; G-SUB-06, KILL-WEDGE-10).
//!
//! Enforces the 14-day `crates_exercised` freeze on non-exempt product crates:
//! - Being present in `crates_linked` NEVER counts as being exercised.
//! - Calling only a no-op public operation (emitting a span that feeds no journey quantity or
//!   recorded typed refusal) NEVER counts as being exercised (ADR-118; AR23).
//! - Any crate absent from genuine `crates_exercised` for 14 consecutive days is frozen and rejects
//!   new public items (`pub` items, `pub use` re-exports, or widened visibility), emitting the three
//!   distinct §54.0 rule 7 fields (`test_disposition`, `scientific_conclusion`, `portfolio_action`).
//! - A frozen crate nobody touched is reported and passes (§44.4: the freeze blocks new public items, not every merge).
//!   `--fail-on-frozen` fails on it (`kill-wedge-10/crate-frozen`), for a milestone exit, where G-SUB-06 asks for every
//!   product crate in a receipt within 14 days.
//! - A crate is as old as the commit that added its manifest. A receipt is as old as its run: its `recorded_on`, else
//!   the last `ts` in the run log beside it, else the commit that added it, else (not yet committed) its modification
//!   time. A tree without full history cannot be dated and is refused.

pub mod eval;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, UNIX_EPOCH};

use crate::check_licenses::eval::strip_comments;
use crate::check_runtime_identity::KNOWN_WORKSPACES;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::loc::LocBudget;
use crate::loc::count::count_non_test_rust_loc;
use crate::loc::records::{DebtStatus, UtcDate};

pub const BUDGET_TOML: &str = "registries/loc_budget.toml";
pub const RECEIPTS_DIR: &str = "ledger/journeys";
pub const BEAD: &str = "BD-068.02";
/// Early-warning age band (days without genuine journey exercise before day-14 freeze; BD-068.12).
pub const WARN_DAYS: i64 = 10;
pub const FREEZE_DAYS: i64 = 14;

/// Parsed receipt record from `ledger/journeys/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiptCoverage {
    pub path: String,
    pub recorded_on: UtcDate,
    pub crates_linked: BTreeSet<String>,
    pub crates_exercised: BTreeSet<String>,
    /// Stage consumption records: `(crate_name, has_genuine_journey_use)`.
    pub genuinely_exercised: BTreeSet<String>,
}

/// Public API surface summary of one crate (`pub` declarations + `pub use` re-exports).
pub type PubApiSurface = BTreeSet<String>;

/// Per-crate timeline and surface inputs for `evaluate`.
#[derive(Debug, Clone)]
pub struct CrateCoverageInput {
    pub name: String,
    pub exempt_14d_freeze: bool,
    pub created_on: UtcDate,
    pub base_pub_items: PubApiSurface,
    pub candidate_pub_items: PubApiSurface,
    pub positive_loc_non_test_change: bool,
    pub has_recorded_debt_fix: bool,
}

/// Full input to `eval::evaluate`.
#[derive(Debug, Clone)]
pub struct JourneyCoverageInput {
    pub eval_date: UtcDate,
    pub crates: Vec<CrateCoverageInput>,
    pub receipts: Vec<ReceiptCoverage>,
}

fn str_set(obj: &BTreeMap<String, JsonValue>, key: &str) -> BTreeSet<String> {
    obj.get(key)
        .and_then(JsonValue::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(JsonValue::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The date of the last line of the run log beside a receipt; `None` when there is no log.
fn run_log_date(receipt: &Path) -> Result<Option<UtcDate>, String> {
    let log = receipt.with_extension("jsonl");
    if !log.is_file() {
        return Ok(None);
    }
    let at = |e: String| format!("run log `{}`: {e}", log.display());
    let text = std::fs::read_to_string(&log).map_err(|e| at(e.to_string()))?;
    let mut last = None;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v = parse_json(line).map_err(|e| at(e.to_string()))?;
        let day = v
            .as_object()
            .and_then(|o| o.get("ts"))
            .and_then(JsonValue::as_str)
            .and_then(|ts| ts.get(..10))
            .ok_or_else(|| at("a line without a `ts` date".to_owned()))?;
        last = last.max(Some(UtcDate::parse(day).map_err(at)?));
    }
    last.map(Some).ok_or_else(|| at("no lines".to_owned()))
}

/// The modification date, for a receipt not yet committed.
fn receipt_file_date(path: &Path) -> UtcDate {
    if let Ok(md) = std::fs::metadata(path)
        && let Ok(mtime) = md.modified()
        && let Ok(dur) = mtime.duration_since(UNIX_EPOCH)
    {
        return UtcDate::from_days_since_epoch((dur.as_secs() / 86_400) as i64);
    }
    UtcDate::today_utc()
}

/// Parse one journey receipt JSON (`fchem.journey-receipt.v1`) cleanly.
///
/// # Errors
/// Malformed JSON or invalid optional `recorded_on` date.
pub fn parse_receipt(
    path_label: &str,
    raw: &str,
    fallback_date: UtcDate,
) -> Result<ReceiptCoverage, String> {
    let v = parse_json(raw).map_err(|e| format!("receipt `{path_label}` malformed: {e}"))?;
    let obj = v
        .as_object()
        .ok_or_else(|| format!("receipt `{path_label}` root must be object"))?;
    let recorded_on = match obj.get("recorded_on").and_then(JsonValue::as_str) {
        Some(d) => UtcDate::parse(d)?,
        None => fallback_date,
    };
    let crates_linked = str_set(obj, "crates_linked");
    let crates_exercised = str_set(obj, "crates_exercised");

    // Mirror fchem-vv's StageTrace::counts on the recorded outputs. The
    // aggregate list alone cannot show that an operation contributed anything.
    // A refusing stage may also have produced useful quantities.
    let mut genuine = BTreeSet::new();
    let stages = obj.get("stages").and_then(JsonValue::as_array);
    for stage in stages
        .into_iter()
        .flatten()
        .filter_map(JsonValue::as_object)
    {
        let Some(consumed) = stage.get("consumed").and_then(JsonValue::as_array) else {
            continue;
        };
        let produced: BTreeSet<&str> = stage
            .get("produced")
            .and_then(JsonValue::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_object()?.get("key")?.as_str())
            .collect();
        let refusal = stage
            .get("outcome")
            .and_then(JsonValue::as_object)
            .filter(|o| o.get("kind").and_then(JsonValue::as_str) == Some("Refused"))
            .and_then(|o| o.get("code"))
            .and_then(JsonValue::as_str);

        for use_record in consumed.iter().filter_map(JsonValue::as_object) {
            let field = |key: &str| use_record.get(key).and_then(JsonValue::as_str);
            let (Some(name), Some(operation), Some(target)) =
                (field("crate"), field("operation"), field("target"))
            else {
                continue;
            };
            if operation.trim().is_empty()
                || target.trim().is_empty()
                || !crates_exercised.contains(name)
            {
                continue;
            }
            let reached = match field("into") {
                Some("quantity") => produced.contains(target),
                Some("refusal") => refusal == Some(target),
                _ => false,
            };
            if reached {
                genuine.insert(name.to_owned());
            }
        }
    }

    Ok(ReceiptCoverage {
        path: path_label.to_owned(),
        recorded_on,
        crates_linked,
        crates_exercised,
        genuinely_exercised: genuine,
    })
}

/// Extract deterministic public item signatures (`pub` items, `pub use` re-exports, & `#[macro_export]`).
#[must_use]
pub fn extract_pub_items_from_sources(files: &[(String, String)]) -> PubApiSurface {
    let mut items = BTreeSet::new();
    for (rel, raw_text) in files {
        let mod_stem = rel
            .strip_suffix(".rs")
            .unwrap_or(rel.as_str())
            .replace('/', "::");
        let cleaned = strip_comments(raw_text);
        let mut macro_export_pending = false;
        for line in cleaned.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.contains("#[macro_export]") {
                macro_export_pending = true;
                continue;
            }
            if macro_export_pending {
                if let Some(rest) = trimmed.strip_prefix("macro_rules!") {
                    let name = rest
                        .trim_start()
                        .split(['{', '(', ' ', '\t'])
                        .next()
                        .unwrap_or("")
                        .trim();
                    if !name.is_empty() {
                        items.insert(format!("macro_export::{name}"));
                    }
                    macro_export_pending = false;
                    continue;
                }
                if !trimmed.starts_with('#') {
                    macro_export_pending = false;
                }
            }
            let is_plain_pub =
                trimmed == "pub" || (trimmed.starts_with("pub ") && !trimmed.starts_with("pub("));
            if !is_plain_pub {
                continue;
            }
            for kw in [
                "pub use ",
                "pub async fn ",
                "pub const fn ",
                "pub unsafe fn ",
                "pub fn ",
                "pub struct ",
                "pub enum ",
                "pub trait ",
                "pub type ",
                "pub const ",
                "pub static ",
                "pub mod ",
            ] {
                if let Some(rest) = trimmed.strip_prefix(kw) {
                    let sig = rest.split(['{', ';', '(', '<']).next().unwrap_or("").trim();
                    if !sig.is_empty() {
                        items.insert(format!("{mod_stem}::{}{sig}", kw.trim_start()));
                    }
                    break;
                }
            }
        }
    }
    items
}

fn non_test_loc_sum(files: &[(String, String)]) -> u64 {
    files
        .iter()
        .map(|(_, t)| count_non_test_rust_loc(t).non_test_lines)
        .sum()
}

fn collect_crate_rs(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let p = entry.path();
        if p.is_dir() {
            collect_crate_rs(&p, base, out);
        } else if p.extension().is_some_and(|e| e == "rs")
            && let Ok(text) = std::fs::read_to_string(&p)
        {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, text));
        }
    }
}

/// Refuse a tree whose history cannot date its files: no repository, or a shallow clone, where every older file
/// seems to have been added by the boundary commit.
fn require_full_history(root: &Path) -> Result<(), String> {
    let out = Command::new("git")
        .args(["rev-parse", "--is-shallow-repository"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("run git: {e}"))?;
    match String::from_utf8_lossy(&out.stdout).trim() {
        "false" if out.status.success() => Ok(()),
        "true" => Err(
            "a shallow clone cannot date crates and receipts; fetch the full history".to_owned(),
        ),
        _ => Err(format!(
            "crates and receipts are dated from Git history, which `{}` does not have",
            root.display()
        )),
    }
}

/// The date of the commit that first touched `rel`; `None` when no commit has.
fn git_first_date(root: &Path, rel: &str) -> Result<Option<UtcDate>, String> {
    // `-n 1` would be applied before `--reverse` and name the latest commit.
    let out = Command::new("git")
        .args(["log", "--reverse", "--format=%cs", "--", rel])
        .current_dir(root)
        .output()
        .map_err(|e| format!("run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git log -- {rel}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .map(|s| UtcDate::parse(s.trim()))
        .transpose()
}

fn git_crate_pub_items(
    root: &Path,
    base_rev: &str,
    crate_dir_rel: &str,
) -> Option<(PubApiSurface, u64)> {
    let ls = Command::new("git")
        .args([
            "ls-tree",
            "-r",
            "--name-only",
            base_rev,
            &format!("{crate_dir_rel}/src"),
        ])
        .current_dir(root)
        .output()
        .ok()?;
    if !ls.status.success() {
        return None;
    }
    let mut files = Vec::new();
    for path in String::from_utf8_lossy(&ls.stdout).lines() {
        if !path.ends_with(".rs") {
            continue;
        }
        let show = Command::new("git")
            .args(["show", &format!("{base_rev}:{path}")])
            .current_dir(root)
            .output()
            .ok()?;
        if show.status.success()
            && let Ok(text) = String::from_utf8(show.stdout)
        {
            let rel = path
                .strip_prefix(&format!("{crate_dir_rel}/src/"))
                .unwrap_or(path)
                .to_owned();
            files.push((rel, text));
        }
    }
    let pub_items = extract_pub_items_from_sources(&files);
    let loc = non_test_loc_sum(&files);
    Some((pub_items, loc))
}

/// Every receipt under `dir`, dated by its run log, then its first commit, then its file date.
pub(crate) fn find_receipts(dir: &Path, root: &Path, out: &mut Vec<ReceiptCoverage>) -> Result<(), String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let p = entry.path();
        if p.is_dir() {
            find_receipts(&p, root, out)?;
        } else if p.extension().is_some_and(|e| e == "json") {
            let text =
                std::fs::read_to_string(&p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            let date = match run_log_date(&p)? {
                Some(d) => d,
                None if p.starts_with(root) => {
                    git_first_date(root, &rel)?.unwrap_or_else(|| receipt_file_date(&p))
                }
                None => receipt_file_date(&p),
            };
            out.push(parse_receipt(&rel, &text, date)?);
        }
    }
    Ok(())
}

/// CLI options for `cargo xtask check-journey-coverage`.
#[derive(Debug, Clone)]
pub struct Opts {
    pub repo_root: PathBuf,
    pub budget: Option<PathBuf>,
    pub receipts_dir: Option<PathBuf>,
    pub base_rev: Option<String>,
    pub eval_date: Option<UtcDate>,
    pub log: Option<PathBuf>,
    pub json: bool,
    /// Fail while any non-exempt crate is frozen, changed or not.
    pub fail_on_frozen: bool,
}

const CLI_USE: &str = "Usage: cargo xtask check-journey-coverage [--repo-root PATH] [--budget PATH] \
[--receipts-dir PATH] [--base REV] [--eval-date YYYY-MM-DD] [--log PATH] [--json] [--fail-on-frozen] [-h|--help]\n\n\
Exit 1 when a frozen crate (14 days without a genuine journey exercise) gained a public item or undocumented lines \
(§44.4); with --fail-on-frozen, also while any non-exempt crate is frozen.\n";

fn parse_opts(args: &[String], out: &mut dyn std::io::Write) -> Result<Option<Opts>, String> {
    let mut opts = Opts {
        repo_root: PathBuf::from("."),
        budget: None,
        receipts_dir: None,
        base_rev: Some("HEAD".to_owned()),
        eval_date: None,
        log: None,
        json: false,
        fail_on_frozen: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(None);
            }
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--fail-on-frozen" => {
                opts.fail_on_frozen = true;
                i += 1;
            }
            "--no-base" => {
                opts.base_rev = None;
                i += 1;
            }
            "--repo-root" => {
                opts.repo_root = PathBuf::from(crate::next_arg(args, &mut i, "--repo-root")?);
            }
            "--budget" => opts.budget = crate::next_path(args, &mut i, "--budget")?,
            "--receipts-dir" => {
                opts.receipts_dir = crate::next_path(args, &mut i, "--receipts-dir")?
            }
            "--base" => {
                opts.base_rev = Some(crate::next_arg(args, &mut i, "--base")?.to_owned());
            }
            "--eval-date" => {
                opts.eval_date = Some(UtcDate::parse(crate::next_arg(
                    args,
                    &mut i,
                    "--eval-date",
                )?)?);
            }
            "--log" => opts.log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-journey-coverage`\n\n{CLI_USE}"
                ));
            }
        }
    }
    Ok(Some(opts))
}

/// Load live coverage inputs.
///
/// # Errors
/// Missing/malformed budget or receipts.
pub fn load_live(opts: &Opts) -> Result<JourneyCoverageInput, String> {
    let root = &opts.repo_root;
    let budget_path = opts
        .budget
        .clone()
        .unwrap_or_else(|| root.join(BUDGET_TOML));
    let budget_raw = std::fs::read_to_string(&budget_path)
        .map_err(|e| format!("read `{}`: {e}", budget_path.display()))?;
    let budget = LocBudget::parse(&budget_raw).map_err(|e| e.to_string())?;
    let eval_date = opts.eval_date.unwrap_or_else(UtcDate::today_utc);
    require_full_history(root)?;

    let r_dir = opts
        .receipts_dir
        .clone()
        .unwrap_or_else(|| root.join(RECEIPTS_DIR));
    let mut receipts = Vec::new();
    find_receipts(&r_dir, root, &mut receipts)?;

    let mut present_dirs: BTreeMap<String, PathBuf> = BTreeMap::new();
    for (_, ws_rel) in KNOWN_WORKSPACES {
        let ws = if ws_rel == "." {
            root.clone()
        } else {
            root.join(ws_rel)
        };
        let crates_dir = ws.join("crates");
        if let Ok(rd) = std::fs::read_dir(&crates_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.join("Cargo.toml").is_file() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    present_dirs.insert(name, p);
                }
            }
        }
    }

    let mut crates = Vec::new();
    for row in &budget.crates {
        let Some(cdir) = present_dirs.get(&row.name) else {
            continue;
        };
        let rel = cdir
            .strip_prefix(root)
            .unwrap_or(cdir)
            .to_string_lossy()
            .replace('\\', "/");
        // A crate no commit has yet was created today.
        let created_on = git_first_date(root, &format!("{rel}/Cargo.toml"))?.unwrap_or(eval_date);
        let mut src_files = Vec::new();
        collect_crate_rs(&cdir.join("src"), &cdir.join("src"), &mut src_files);
        let cand_api = extract_pub_items_from_sources(&src_files);
        let cand_loc = non_test_loc_sum(&src_files);
        let (base_api, base_loc) = opts
            .base_rev
            .as_deref()
            .and_then(|rev| git_crate_pub_items(root, rev, &rel))
            .unwrap_or_else(|| (cand_api.clone(), cand_loc));
        let has_recorded_debt_fix = budget.debts.iter().any(|d| {
            d.crate_name == row.name && d.status == DebtStatus::Open && !d.is_overdue(eval_date)
        });
        crates.push(CrateCoverageInput {
            name: row.name.clone(),
            exempt_14d_freeze: row.exempt_14d_freeze,
            created_on,
            base_pub_items: base_api,
            candidate_pub_items: cand_api,
            positive_loc_non_test_change: cand_loc > base_loc,
            has_recorded_debt_fix,
        });
    }

    Ok(JourneyCoverageInput {
        eval_date,
        crates,
        receipts,
    })
}

/// Render human-readable verdict text; a frozen crate is a finding only under `fail_on_frozen`.
#[must_use]
pub fn render(v: &eval::Verdict, fail_on_frozen: bool) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} check-journey-coverage: {} crate(s), {} exercised, {} frozen, {} finding(s)",
        if passes(v, fail_on_frozen) {
            "PASS"
        } else {
            "FAIL"
        },
        v.crates_checked,
        v.exercised_crates.len(),
        v.frozen_crates.len(),
        v.findings.len()
    );
    for w in &v.approaching_freeze {
        let _ = writeln!(s, "  warning: {w}");
    }
    for r in v.records.iter().filter(|r| r.frozen) {
        let _ = writeln!(
            s,
            "  {} {}: {} days without a genuine journey exercise (limit {FREEZE_DAYS}); run a journey that \
             exercises it and commit the receipt",
            if fail_on_frozen {
                "- [kill-wedge-10/crate-frozen]"
            } else {
                "frozen (KILL-WEDGE-10)"
            },
            r.crate_name,
            r.absent_days
        );
    }
    for f in &v.findings {
        let _ = writeln!(s, "  {f}");
    }
    s
}

/// Whether the verdict passes: no §44.4 finding and, under `fail_on_frozen`, no frozen crate.
fn passes(v: &eval::Verdict, fail_on_frozen: bool) -> bool {
    v.is_ok() && !(fail_on_frozen && !v.frozen_crates.is_empty())
}

/// `cargo xtask check-journey-coverage`.
///
/// # Errors
/// Usage or I/O error.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let Some(opts) = parse_opts(args, out)? else {
        return Ok(0);
    };
    let started = Instant::now();
    let input = load_live(&opts)?;
    let v = eval::evaluate(&input);
    let ok = passes(&v, opts.fail_on_frozen);
    if let Some(p) = &opts.log {
        let mut lines = Vec::new();
        let h = digest(
            opts.eval_date
                .unwrap_or_else(UtcDate::today_utc)
                .to_string()
                .as_bytes(),
        );
        lines.push(
            RunLine::check(BEAD, "check-journey-coverage", started)
                .input("eval_date", h)
                .outcome(if ok { "PASS" } else { "FAIL" })
                .extra(
                    "frozen",
                    format!(
                        "[{}]",
                        v.frozen_crates
                            .iter()
                            .map(|c| jstr(c))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .render()?,
        );
        crate::check_substrate::write_lines(p, &lines)?;
    }
    let rec_json = v
        .records
        .iter()
        .map(|r| {
            format!(
                "{{\"crate\":{},\"frozen\":{},\"absent_days\":{},\"test_disposition\":{},\"scientific_conclusion\":{},\"portfolio_action\":{}}}",
                jstr(&r.crate_name),
                r.frozen,
                r.absent_days,
                jstr(&r.test_disposition),
                jstr(&r.scientific_conclusion),
                jstr(&r.portfolio_action)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let warn_json = v
        .approaching_freeze
        .iter()
        .map(|w| {
            format!(
                "{{\"code\":\"approaching-freeze\",\"crate\":{},\"absent_days\":{},\"days_remaining\":{}}}",
                jstr(&w.crate_name),
                w.absent_days,
                w.days_remaining
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let json = format!(
        "{{\"check\":\"check-journey-coverage\",\"ok\":{ok},\"fail_on_frozen\":{},\"crates\":{},\"exercised\":[{}],\"frozen\":[{}],\"warnings\":[{warn_json}],\"records\":[{rec_json}],\"findings\":[{}]}}",
        opts.fail_on_frozen,
        v.crates_checked,
        v.exercised_crates
            .iter()
            .map(|c| jstr(c))
            .collect::<Vec<_>>()
            .join(","),
        v.frozen_crates
            .iter()
            .map(|c| jstr(c))
            .collect::<Vec<_>>()
            .join(","),
        v.findings
            .iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(
        ok,
        &render(&v, opts.fail_on_frozen),
        &json,
        opts.json,
        out,
        err,
    ))
}

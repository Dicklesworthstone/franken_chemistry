//! `xtask loc`: std-only non-test Rust LOC budgets, costs beside LOC, record validation,
//! thresholds, and dated receipts (BD-021.01–BD-021.04; plan §44.2, §44.4; G-SUB-07; KILL-SUB-04).

pub mod count;
pub mod merge;
pub mod records;
pub mod thresholds;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;
use std::process::Command;

use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::loc::count::count_crate_non_test_loc;
use crate::loc::records::{
    AmendmentRecord, DebtRecord, OwnerRulingRecord, RecordValidationError, UtcDate,
    parse_amendments, parse_debts, parse_owner_rulings, validate_records,
};
use crate::loc::thresholds::{
    CrateEvalTarget, CrateMergeDelta, DeclaredMergeKind, EffectiveMergeClass, KillSub04Report,
    LocFinding, LocRuleKind, ThresholdBand, evaluate_crate_threshold,
};
use crate::registry_toml::{TomlError, TomlValue, parse_toml};
use crate::schedule::{RowId, Schedule, normalize_rel_path};

pub const LOC_BUDGET_SCHEMA_VERSION: &str = "fchem.loc_budget.v1";
pub const LOC_RECEIPT_SCHEMA_VERSION: &str = "fchem.loc_receipt.v1";
pub const DEFAULT_CHURN_WINDOW_DAYS: u32 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocBudgetMeta {
    pub schema_version: String,
    pub source_section: String,
    pub warn_percent: u64,
    pub amend_percent: u64,
    pub ceiling_factor_num: u64,
    pub ceiling_factor_den: u64,
    pub open_sub_40_admitted: bool,
    pub open_own_09_policy: String,
    pub open_own_09_authority: String,
    pub calibration_status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureBytesBudget {
    pub status: String,
    pub measured_m0_bytes: u64,
    pub target_high_bytes: u64,
    pub ceiling_bytes: u64,
    pub paths: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowSliceRange {
    pub low: u64,
    pub high: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateBudgetRow {
    pub name: String,
    pub row: RowId,
    pub workspace: String,
    pub target_low: u64,
    pub target_high: u64,
    pub ceiling: u64,
    pub exempt_14d_freeze: bool,
    pub reserved: bool,
    pub slice_by_row: BTreeMap<RowId, RowSliceRange>,
    pub charter: String,
    pub families: Vec<String>,
    pub extracted_from: Option<String>,
    pub extraction_adr: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocBudget {
    pub meta: LocBudgetMeta,
    pub fixtures: FixtureBytesBudget,
    pub crates: Vec<CrateBudgetRow>,
    pub owner_rulings: Vec<OwnerRulingRecord>,
    pub debts: Vec<DebtRecord>,
    pub amendments: Vec<AmendmentRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocBudgetError {
    Toml(TomlError),
    Schema(String),
    Records(Vec<RecordValidationError>),
}

impl fmt::Display for LocBudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(e) => write!(f, "TOML parse error: {e}"),
            Self::Schema(m) => write!(f, "loc_budget schema error: {m}"),
            Self::Records(es) => {
                writeln!(
                    f,
                    "loc_budget record validation failed ({} error(s)):",
                    es.len()
                )?;
                for e in es {
                    writeln!(f, "  - {e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LocBudgetError {}

fn sch(m: impl Into<String>) -> LocBudgetError {
    LocBudgetError::Schema(m.into())
}

type Tbl = BTreeMap<String, TomlValue>;

struct TR<'a>(&'a Tbl, &'a str);
impl<'a> TR<'a> {
    fn tbl(&self, k: &str) -> Result<&'a Tbl, LocBudgetError> {
        self.0
            .get(k)
            .and_then(TomlValue::as_table)
            .ok_or_else(|| sch(format!("{}: missing `{k}`", self.1)))
    }
    fn s(&self, k: &str) -> Result<String, LocBudgetError> {
        self.0
            .get(k)
            .and_then(TomlValue::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(Into::into)
            .ok_or_else(|| sch(format!("{}: missing string `{k}`", self.1)))
    }
    fn opt_s(&self, k: &str) -> Result<Option<String>, LocBudgetError> {
        self.0
            .get(k)
            .map(|v| {
                v.as_str()
                    .map(Into::into)
                    .ok_or_else(|| sch(format!("{}: `{k}` not str", self.1)))
            })
            .transpose()
    }
    fn u64(&self, k: &str) -> Result<u64, LocBudgetError> {
        let n = self
            .0
            .get(k)
            .and_then(TomlValue::as_i64)
            .ok_or_else(|| sch(format!("{}: missing int `{k}`", self.1)))?;
        u64::try_from(n).map_err(|_| sch(format!("{}: `{k}` negative ({n})", self.1)))
    }
    fn b(&self, k: &str) -> Result<bool, LocBudgetError> {
        self.0
            .get(k)
            .and_then(TomlValue::as_bool)
            .ok_or_else(|| sch(format!("{}: missing bool `{k}`", self.1)))
    }
    fn arr(&self, k: &str) -> Result<Vec<String>, LocBudgetError> {
        let a = self
            .0
            .get(k)
            .and_then(TomlValue::as_array)
            .ok_or_else(|| sch(format!("{}: missing array `{k}`", self.1)))?;
        a.iter()
            .map(|v| {
                v.as_str()
                    .map(Into::into)
                    .ok_or_else(|| sch(format!("{}: `{k}` elem", self.1)))
            })
            .collect()
    }
}

impl LocBudget {
    pub fn parse(input: &str) -> Result<Self, LocBudgetError> {
        let root = parse_toml(input).map_err(LocBudgetError::Toml)?;
        let rr = TR(&root, "root");
        let m = TR(rr.tbl("meta")?, "[meta]");
        let sv = m.s("schema_version")?;
        if sv != LOC_BUDGET_SCHEMA_VERSION {
            return Err(sch(format!(
                "[meta].schema_version `{sv}` != `{LOC_BUDGET_SCHEMA_VERSION}`"
            )));
        }
        let (cn, cd) = (m.u64("ceiling_factor_num")?, m.u64("ceiling_factor_den")?);
        if (cn, cd) != (115, 100) {
            return Err(sch(format!(
                "[meta] ceiling factor must be 115/100, got {cn}/{cd}"
            )));
        }
        let meta = LocBudgetMeta {
            schema_version: sv,
            source_section: m.s("source_section")?,
            warn_percent: m.u64("warn_percent")?,
            amend_percent: m.u64("amend_percent")?,
            ceiling_factor_num: cn,
            ceiling_factor_den: cd,
            open_sub_40_admitted: m.b("open_sub_40_admitted")?,
            open_own_09_policy: m.s("open_own_09_policy")?,
            open_own_09_authority: m.s("open_own_09_authority")?,
            calibration_status: m.s("calibration_status")?,
        };

        let f = TR(rr.tbl("fixtures")?, "[fixtures]");
        let (fh, fc) = (f.u64("target_high_bytes")?, f.u64("ceiling_bytes")?);
        if fc != expected_ceiling(fh) {
            return Err(sch(format!(
                "[fixtures].ceiling_bytes={fc} != {}",
                expected_ceiling(fh)
            )));
        }
        let fixtures = FixtureBytesBudget {
            status: f.s("status")?,
            measured_m0_bytes: f.u64("measured_m0_bytes")?,
            target_high_bytes: fh,
            ceiling_bytes: fc,
            paths: f.arr("paths")?,
            note: f.opt_s("note")?.unwrap_or_default(),
        };

        let arr = root
            .get("crate")
            .and_then(TomlValue::as_array)
            .filter(|a| !a.is_empty())
            .ok_or_else(|| sch("missing non-empty `[[crate]]` entries"))?;
        let (mut crates, mut seen) = (Vec::with_capacity(arr.len()), BTreeSet::new());

        for (i, item) in arr.iter().enumerate() {
            let ctx = format!("[[crate]][{i}]");
            let t = item
                .as_table()
                .ok_or_else(|| sch(format!("{ctx}: expected table")))?;
            let r = TR(t, &ctx);
            let name = r.s("name")?;
            if !seen.insert(name.clone()) {
                return Err(sch(format!("{ctx}: duplicate crate `{name}`")));
            }
            if name == "fchem-viz" && !meta.open_sub_40_admitted {
                return Err(sch(
                    "`fchem-viz` row forbidden before OPEN-SUB-40 (ADR-042)",
                ));
            }
            let row = RowId::parse(&r.s("row")?).map_err(|e| sch(format!("{ctx}: {e}")))?;
            let (low, high, ceil) = (
                r.u64("target_low")?,
                r.u64("target_high")?,
                r.u64("ceiling")?,
            );
            if low > high || ceil != expected_ceiling(high) {
                return Err(sch(format!(
                    "{ctx} ({name}): bad {low}..{high} ceil {ceil}"
                )));
            }
            let reserved = r.b("reserved")?;
            if reserved && (low != 0 || high != 0 || ceil != 0) {
                return Err(sch(format!("{ctx} ({name}): reserved [M] lane must be 0")));
            }
            let stbl = r.tbl("slice_by_row")?;
            if stbl.is_empty() {
                return Err(sch(format!("{ctx} ({name}): empty `slice_by_row`")));
            }
            let mut slice_by_row = BTreeMap::new();
            for (rk, sv) in stbl {
                let srow = RowId::parse(rk).map_err(|e| sch(format!("{ctx}.slice_by_row: {e}")))?;
                let sr = TR(
                    sv.as_table()
                        .ok_or_else(|| sch(format!("{ctx}.{rk}: not table")))?,
                    &ctx,
                );
                let (sl, sh) = (sr.u64("low")?, sr.u64("high")?);
                if sl > sh {
                    return Err(sch(format!("{ctx}.{rk}: low {sl} > high {sh}")));
                }
                slice_by_row.insert(srow, RowSliceRange { low: sl, high: sh });
            }
            crates.push(CrateBudgetRow {
                name,
                row,
                workspace: r.s("workspace")?,
                target_low: low,
                target_high: high,
                ceiling: ceil,
                exempt_14d_freeze: r.b("exempt_14d_freeze")?,
                reserved,
                slice_by_row,
                charter: r.opt_s("charter")?.unwrap_or_default(),
                families: r.arr("families")?,
                extracted_from: r.opt_s("extracted_from")?,
                extraction_adr: r.opt_s("extraction_adr")?,
            });
        }

        let owner_rulings =
            parse_owner_rulings(&root).map_err(|e| LocBudgetError::Records(vec![e]))?;
        let amendments = parse_amendments(&root).map_err(|e| LocBudgetError::Records(vec![e]))?;
        let debts = parse_debts(&root).map_err(|e| LocBudgetError::Records(vec![e]))?;
        validate_records(&seen, &owner_rulings, &amendments, &debts)
            .map_err(LocBudgetError::Records)?;
        Ok(Self {
            meta,
            fixtures,
            crates,
            owner_rulings,
            debts,
            amendments,
        })
    }

    pub fn validate_against_schedule(&self, schedule: &Schedule) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        for c in &self.crates {
            if schedule.row(c.row).is_none() {
                errs.push(format!(
                    "crate `{}` row `{}` absent from schedule.toml",
                    c.name, c.row
                ));
            }
            for &sr in c.slice_by_row.keys() {
                if schedule.row(sr).is_none() {
                    errs.push(format!(
                        "crate `{}` slice_by_row `{sr}` absent from schedule.toml",
                        c.name
                    ));
                }
            }
        }
        if errs.is_empty() { Ok(()) } else { Err(errs) }
    }

    #[must_use]
    pub fn find_crate(&self, name: &str) -> Option<&CrateBudgetRow> {
        self.crates.iter().find(|c| c.name == name)
    }

    #[must_use]
    pub fn summed_ceilings(&self) -> u64 {
        self.crates.iter().map(|c| c.ceiling).sum()
    }
}

#[must_use]
pub const fn expected_ceiling(target_high: u64) -> u64 {
    (target_high * 115) / 100
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateObservedMetrics {
    pub non_test_loc: u64,
    pub build_time_ms: Option<u64>,
    pub test_time_ms: Option<u64>,
    pub churn_lines: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrateTimingEntry {
    pub build_time_ms: Option<u64>,
    pub test_time_ms: Option<u64>,
}

pub fn parse_timings_json(raw: &str) -> Result<BTreeMap<String, CrateTimingEntry>, String> {
    let val = parse_json(raw).map_err(|e| format!("invalid timings JSON: {e}"))?;
    let root = val.as_object().ok_or("timings JSON root must be object")?;
    let map = root
        .get("crates")
        .and_then(JsonValue::as_object)
        .unwrap_or(root);
    let mut out = BTreeMap::new();
    for (name, ev) in map {
        let o = ev
            .as_object()
            .ok_or_else(|| format!("timings.{name} not object"))?;
        let (bt, tt) = (
            opt_json_u64(o, "build_time_ms", name)?,
            opt_json_u64(o, "test_time_ms", name)?,
        );
        out.insert(
            name.clone(),
            CrateTimingEntry {
                build_time_ms: bt,
                test_time_ms: tt,
            },
        );
    }
    Ok(out)
}

pub fn parse_merge_deltas_json(raw: &str) -> Result<BTreeMap<String, CrateMergeDelta>, String> {
    let val = parse_json(raw).map_err(|e| format!("invalid merge-deltas JSON: {e}"))?;
    let arr = val
        .as_object()
        .and_then(|o| o.get("deltas"))
        .and_then(JsonValue::as_array)
        .ok_or("merge-deltas JSON missing `deltas` array")?;
    let mut out = BTreeMap::new();
    for (i, item) in arr.iter().enumerate() {
        let ctx = format!("deltas[{i}]");
        let o = item
            .as_object()
            .ok_or_else(|| format!("{ctx} not object"))?;
        let name: String = o
            .get("crate")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("{ctx} missing `crate`"))?
            .into();
        let delta = match o.get("non_test_loc_delta") {
            Some(JsonValue::Number(n)) => {
                n.parse::<i64>().map_err(|_| format!("bad delta `{n}`"))?
            }
            _ => return Err(format!("{ctx} missing `non_test_loc_delta`")),
        };
        let paths = o
            .get("touched_paths")
            .and_then(JsonValue::as_array)
            .map(|a| {
                a.iter()
                    .map(|p| {
                        p.as_str()
                            .map(Into::into)
                            .ok_or_else(|| format!("{ctx}.touched_paths"))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        let kind = opt_json_str(o, "declared_kind", &ctx)?
            .map(|s| DeclaredMergeKind::parse(&s))
            .transpose()?;
        let (debt_id, amendment_id) = (
            opt_json_str(o, "debt_id", &ctx)?,
            opt_json_str(o, "amendment_id", &ctx)?,
        );
        if out.contains_key(&name) {
            return Err(format!("duplicate merge delta for `{name}`"));
        }
        out.insert(
            name.clone(),
            CrateMergeDelta {
                crate_name: name,
                non_test_loc_delta: delta,
                touched_paths: paths,
                declared_kind: kind,
                debt_id,
                amendment_id,
            },
        );
    }
    Ok(out)
}

#[must_use]
pub fn measure_git_churn(root: &Path, rel: &str, eval: UtcDate, days: u32) -> Option<u64> {
    let since = format!("--since={}T00:00:00Z", eval.add_days(-i64::from(days)));
    let until = format!("--until={}T00:00:00Z", eval.add_days(1));
    let out = Command::new("git")
        .args(["log", &since, &until, "--numstat", "--format=", "--", rel])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sum = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let mut p = l.split('\t');
            Some(
                p.next()?
                    .trim()
                    .parse::<u64>()
                    .ok()?
                    .saturating_add(p.next()?.trim().parse::<u64>().ok()?),
            )
        })
        .fold(0u64, u64::saturating_add);
    Some(sum)
}

#[must_use]
pub fn current_git_rev(root: &Path) -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::env::var("FCHEM_GIT_REV")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| {
                    s.len() == 40
                        && s.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                })
        })
        .unwrap_or_else(|| "unavailable".into())
}

pub fn measure_fixture_bytes(root: &Path, paths: &[String]) -> Result<u64, String> {
    let mut total = 0u64;
    for rel in paths {
        walk_bytes(&root.join(rel), &mut total)?;
    }
    Ok(total)
}

fn walk_bytes(p: &Path, total: &mut u64) -> Result<(), String> {
    if p.is_file() {
        *total = total.saturating_add(
            std::fs::metadata(p)
                .map_err(|e| format!("stat `{}`: {e}", p.display()))?
                .len(),
        );
    } else if p.is_dir() {
        for ent in std::fs::read_dir(p).map_err(|e| format!("read `{}`: {e}", p.display()))? {
            walk_bytes(
                &ent.map_err(|e| format!("iter `{}`: {e}", p.display()))?
                    .path(),
                total,
            )?;
        }
    }
    Ok(())
}

pub fn measure_workspace_crates(
    root: &Path,
    budget: &LocBudget,
    timings: &BTreeMap<String, CrateTimingEntry>,
    eval_date: UtcDate,
    churn_days: u32,
    measure_churn: bool,
) -> Result<BTreeMap<String, CrateObservedMetrics>, String> {
    let mut out = BTreeMap::new();
    for row in &budget.crates {
        let rel = crate_rel_dir(&row.name, &row.workspace);
        let dir = root.join(&rel);
        let loc = if dir.is_dir() {
            count_crate_non_test_loc(&dir)?.total_non_test_lines
        } else {
            0
        };
        let t = timings.get(&row.name);
        let churn = (measure_churn && dir.is_dir())
            .then(|| measure_git_churn(root, &rel, eval_date, churn_days))
            .flatten();
        out.insert(
            row.name.clone(),
            CrateObservedMetrics {
                non_test_loc: loc,
                build_time_ms: t.and_then(|e| e.build_time_ms),
                test_time_ms: t.and_then(|e| e.test_time_ms),
                churn_lines: churn,
            },
        );
    }
    Ok(out)
}

#[must_use]
pub fn crate_rel_dir(name: &str, workspace: &str) -> String {
    match workspace {
        _ if name == "xtask" => "xtask".into(),
        "fsim-worker" => format!("workers/fsim-worker/crates/{name}"),
        "mcp" => format!("adapters/mcp/{name}"),
        _ => normalize_rel_path(&format!("crates/{name}")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateLocReport {
    pub name: String,
    pub row: RowId,
    pub workspace: String,
    pub non_test_loc: u64,
    pub target_low: u64,
    pub target_high: u64,
    pub ceiling: u64,
    pub band: ThresholdBand,
    pub merge_class: EffectiveMergeClass,
    pub build_time_ms: Option<u64>,
    pub test_time_ms: Option<u64>,
    pub churn_lines: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocReceipt {
    pub schema_version: String,
    pub eval_date_utc: UtcDate,
    pub git_rev: String,
    pub churn_window_days: u32,
    pub crates: Vec<CrateLocReport>,
    pub fixture_bytes_measured: u64,
    pub fixture_bytes_target_high: u64,
    pub fixture_bytes_ceiling: u64,
    pub kill_sub_04: KillSub04Report,
    pub warnings: Vec<LocFinding>,
    pub findings: Vec<LocFinding>,
}

impl LocReceipt {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: LocRuleKind) -> bool {
        self.findings
            .iter()
            .chain(&self.warnings)
            .any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let (sv, dt, rev) = (
            jstr(&self.schema_version),
            jstr(&self.eval_date_utc.to_string()),
            jstr(&self.git_rev),
        );
        let k = self.kill_sub_04.to_json_object();
        let (ok, cd) = (self.is_ok(), self.churn_window_days);
        let (fm, fh, fc) = (
            self.fixture_bytes_measured,
            self.fixture_bytes_target_high,
            self.fixture_bytes_ceiling,
        );
        let mut out = format!(
            "{{\"schema_version\":{sv},\"ok\":{ok},\"eval_date_utc\":{dt},\"git_rev\":{rev},\"churn_window_days\":{cd},\"fixtures\":{{\"measured_bytes\":{fm},\"target_high_bytes\":{fh},\"ceiling_bytes\":{fc}}},\"kill_sub_04\":{k},\"crates\":["
        );
        for (i, c) in self.crates.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let (nm, rw, ws) = (jstr(&c.name), jstr(c.row.as_str()), jstr(&c.workspace));
            let (bd, mc) = (jstr(c.band.as_str()), jstr(c.merge_class.as_str()));
            let (bt, tt, ch) = (
                opt_u64_s(c.build_time_ms, "null"),
                opt_u64_s(c.test_time_ms, "null"),
                opt_u64_s(c.churn_lines, "null"),
            );
            let (lo, tl, th, ce) = (c.non_test_loc, c.target_low, c.target_high, c.ceiling);
            let _ = write!(
                out,
                "{{\"name\":{nm},\"row\":{rw},\"workspace\":{ws},\"loc\":{lo},\"target_low\":{tl},\"target_high\":{th},\"ceiling\":{ce},\"band\":{bd},\"merge_class\":{mc},\"build_time_ms\":{bt},\"test_time_ms\":{tt},\"churn_lines\":{ch}}}"
            );
        }
        out.push_str("],\"warnings\":[");
        write_findings_json(&mut out, &self.warnings);
        out.push_str("],\"findings\":[");
        write_findings_json(&mut out, &self.findings);
        out.push_str("]}");
        out
    }
}

impl fmt::Display for LocReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (st, k) = (
            if self.is_ok() { "PASS" } else { "FAIL" },
            &self.kill_sub_04,
        );
        let (ed, rev) = (self.eval_date_utc, &self.git_rev);
        let (pt, sc, fm, fc) = (
            k.program_total_loc,
            k.summed_ceilings,
            self.fixture_bytes_measured,
            self.fixture_bytes_ceiling,
        );
        writeln!(
            f,
            "{st} xtask loc (G-SUB-07): eval_date_utc={ed}, git_rev={rev}, program_total_loc={pt}/{sc}, fixtures={fm}B/{fc}B"
        )?;
        let re = k
            .re_entry_criterion
            .as_deref()
            .map_or(String::new(), |c| format!(", re_entry_criterion={c:?}"));
        let (td, scc, pa) = (
            k.test_disposition.as_str(),
            k.scientific_conclusion.as_str(),
            k.portfolio_action.as_str(),
        );
        writeln!(
            f,
            "KILL-SUB-04: fired={}, test_disposition={td}, scientific_conclusion={scc}, portfolio_action={pa}{re}",
            k.fired
        )?;
        writeln!(
            f,
            "{:<24} {:<6} {:>7} {:>12} {:>8} {:<16} {:>12} {:>12} {:>12}",
            "CRATE", "ROW", "LOC", "TARGET", "CEILING", "BAND", "BUILD_MS", "TEST_MS", "CHURN"
        )?;
        for c in &self.crates {
            let idle = c.non_test_loc == 0
                && c.build_time_ms.is_none()
                && c.test_time_ms.is_none()
                && c.churn_lines.is_none()
                && c.merge_class == EffectiveMergeClass::Untouched;
            if idle {
                continue;
            }
            let (bt, tt, ch) = (
                opt_u64_s(c.build_time_ms, "unavailable"),
                opt_u64_s(c.test_time_ms, "unavailable"),
                opt_u64_s(c.churn_lines, "unavailable"),
            );
            let (nm, rw, bd) = (&c.name, c.row.as_str(), c.band.as_str());
            writeln!(
                f,
                "{nm:<24} {rw:<6} {:>7} {:>5}-{:<6} {:>8} {bd:<16} {bt:>12} {tt:>12} {ch:>12}",
                c.non_test_loc, c.target_low, c.target_high, c.ceiling
            )?;
        }
        for item in self.warnings.iter().chain(&self.findings) {
            writeln!(f, "  {item}")?;
        }
        Ok(())
    }
}

#[must_use]
pub fn evaluate_loc_budget(
    budget: &LocBudget,
    metrics: &BTreeMap<String, CrateObservedMetrics>,
    merge_deltas: &BTreeMap<String, CrateMergeDelta>,
    fixture_bytes_measured: u64,
    eval_date_utc: UtcDate,
    git_rev: impl Into<String>,
    churn_window_days: u32,
) -> LocReceipt {
    let mut crate_reports = Vec::with_capacity(budget.crates.len());
    let (mut warnings, mut findings, mut total_loc) = (Vec::new(), Vec::new(), 0u64);

    for row in &budget.crates {
        let obs = metrics
            .get(&row.name)
            .cloned()
            .unwrap_or(CrateObservedMetrics {
                non_test_loc: 0,
                build_time_ms: None,
                test_time_ms: None,
                churn_lines: None,
            });
        total_loc = total_loc.saturating_add(obs.non_test_loc);
        let tgt = CrateEvalTarget {
            crate_name: &row.name,
            measured_loc: obs.non_test_loc,
            target_high: row.target_high,
            ceiling: row.ceiling,
        };
        let (band, merge_class, cfs) = evaluate_crate_threshold(
            tgt,
            eval_date_utc,
            &budget.debts,
            &budget.amendments,
            merge_deltas.get(&row.name),
        );
        for f in cfs {
            if f.blocking {
                findings.push(f);
            } else {
                warnings.push(f);
            }
        }
        crate_reports.push(CrateLocReport {
            name: row.name.clone(),
            row: row.row,
            workspace: row.workspace.clone(),
            non_test_loc: obs.non_test_loc,
            target_low: row.target_low,
            target_high: row.target_high,
            ceiling: row.ceiling,
            band,
            merge_class,
            build_time_ms: obs.build_time_ms,
            test_time_ms: obs.test_time_ms,
            churn_lines: obs.churn_lines,
        });
    }

    if fixture_bytes_measured > budget.fixtures.ceiling_bytes {
        let detail = format!(
            "fixture bytes {fixture_bytes_measured} exceed ceiling {}",
            budget.fixtures.ceiling_bytes
        );
        findings.push(LocFinding {
            rule: LocRuleKind::FixtureBytesOverrun,
            crate_name: "workspace/fixtures".into(),
            blocking: true,
            detail,
        });
    }

    let k = KillSub04Report::evaluate(total_loc, budget.summed_ceilings());
    if k.fired {
        let exempt = !merge_deltas.is_empty()
            && crate_reports
                .iter()
                .all(|c| !matches!(c.merge_class, EffectiveMergeClass::FeatureGrowth));
        let detail = format!(
            "program LOC {}/{} (disp={}, concl={}, action={})",
            k.program_total_loc,
            k.summed_ceilings,
            k.test_disposition.as_str(),
            k.scientific_conclusion.as_str(),
            k.portfolio_action.as_str()
        );
        let kf = LocFinding {
            rule: LocRuleKind::KillSub04,
            crate_name: "workspace".into(),
            blocking: !exempt,
            detail,
        };
        if kf.blocking {
            findings.push(kf);
        } else {
            warnings.push(kf);
        }
    }

    LocReceipt {
        schema_version: LOC_RECEIPT_SCHEMA_VERSION.into(),
        eval_date_utc,
        git_rev: git_rev.into(),
        churn_window_days,
        crates: crate_reports,
        fixture_bytes_measured,
        fixture_bytes_target_high: budget.fixtures.target_high_bytes,
        fixture_bytes_ceiling: budget.fixtures.ceiling_bytes,
        kill_sub_04: k,
        warnings,
        findings,
    }
}

fn opt_u64_s(v: Option<u64>, fallback: &str) -> String {
    v.map_or_else(|| fallback.into(), |n| n.to_string())
}

fn write_findings_json(out: &mut String, items: &[LocFinding]) {
    for (i, it) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let (r, c, d) = (jstr(it.rule.code()), jstr(&it.crate_name), jstr(&it.detail));
        let _ = write!(
            out,
            "{{\"rule\":{r},\"crate\":{c},\"blocking\":{},\"detail\":{d}}}",
            it.blocking
        );
    }
}

pub(crate) fn opt_json_u64(
    o: &BTreeMap<String, JsonValue>,
    k: &str,
    ctx: &str,
) -> Result<Option<u64>, String> {
    match o.get(k) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("{ctx}.{k} must be u64 or null")),
    }
}

fn opt_json_str(
    o: &BTreeMap<String, JsonValue>,
    k: &str,
    ctx: &str,
) -> Result<Option<String>, String> {
    match o.get(k) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.into()))
            .ok_or_else(|| format!("{ctx}.{k} must be string or null")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_loc_budget_matches_section_44_2_and_schedule_rows() {
        let budget = LocBudget::parse(include_str!("../../../registries/loc_budget.toml"))
            .expect("loc_budget.toml parses");
        let schedule = Schedule::parse(include_str!("../../../registries/schedule.toml"))
            .expect("schedule.toml parses");
        budget
            .validate_against_schedule(&schedule)
            .expect("all slice_by_row match schedule.toml");

        let expected: &[(&str, RowId, u64, u64, bool, bool)] = &[
            ("fchem-elements", RowId::M0, 1000, 3000, false, false),
            ("fchem-formula", RowId::M0, 2000, 4000, false, false),
            ("fchem-molgraph", RowId::M0, 8000, 15000, false, false),
            ("fchem-polymer", RowId::M0, 5000, 10000, false, false),
            ("fchem-formulation", RowId::M0, 4000, 8000, false, false),
            ("fchem-registry", RowId::M0, 2000, 4000, false, false),
            ("fchem-specimen", RowId::M0, 4000, 8000, false, false),
            ("fchem-claim", RowId::M0, 4000, 8000, false, false),
            ("fchem-admit", RowId::M0, 1000, 2500, false, false),
            ("fchem-packs", RowId::M0, 5000, 10000, false, false),
            ("fchem-runtime", RowId::M0, 2000, 5000, false, false),
            ("fchem-vv", RowId::M0, 4000, 8000, true, false),
            // Admitted by owner ruling 2026-12-15 (FW-58.02); not in the §44.2 table.
            ("fchem-xcheck", RowId::M0, 800, 1600, false, false),
            ("xtask", RowId::M0, 3000, 6000, true, false),
            ("fchem-rung-gc", RowId::M1, 4000, 8000, false, false),
            ("fchem-rung-network", RowId::M1, 6000, 12000, false, false),
            ("fchem-protocol", RowId::M1, 8000, 15000, false, false),
            ("fchem-arena", RowId::M1, 5000, 10000, false, false),
            ("fchem-ir", RowId::M1, 6000, 12000, false, false),
            ("fchem-wire", RowId::M1, 1500, 3000, false, false),
            ("fchem-fsim-client", RowId::M1, 2000, 4000, false, false),
            ("fchem-ledger", RowId::M1, 5000, 10000, false, false),
            ("fchem-gym", RowId::M1, 10000, 20000, false, false),
            ("fchem-cli", RowId::M1, 4000, 8000, false, false),
            ("fchem-fsim-worker", RowId::M1, 4000, 8000, false, false),
            ("fchem-io", RowId::M2, 6000, 12000, false, false),
            ("fchem-thermo-bridge", RowId::M2, 2000, 5000, false, false),
            ("fchem-rung-meso", RowId::M2, 6000, 12000, false, false),
            ("fchem-durability", RowId::M2, 5000, 10000, false, false),
            ("fchem-process", RowId::M2, 6000, 12000, false, false),
            ("fchem-laws", RowId::M2, 4000, 10000, false, false),
            ("fchem-mcp", RowId::M2, 1500, 3000, false, false),
            ("fchem-rung-md", RowId::M3, 15000, 30000, false, false),
            ("fchem-rung-cg", RowId::M3ToM6, 0, 0, false, true),
            ("fchem-rung-qm", RowId::M3ToM6, 0, 0, false, true),
            ("fchem-rung-mlip", RowId::M3ToM6, 0, 0, false, true),
            ("fchem-rung-phasefield", RowId::M3ToM6, 0, 0, false, true),
        ];

        assert_eq!(budget.crates.len(), expected.len());
        assert!(budget.find_crate("fchem-viz").is_none());
        for &(name, row, low, high, exempt, reserved) in expected {
            let e = budget
                .find_crate(name)
                .unwrap_or_else(|| panic!("missing `{name}`"));
            assert_eq!(
                (
                    e.row,
                    e.target_low,
                    e.target_high,
                    e.ceiling,
                    e.exempt_14d_freeze,
                    e.reserved
                ),
                (row, low, high, expected_ceiling(high), exempt, reserved),
                "mismatch for {name}"
            );
            assert!(!e.charter.trim().is_empty(), "empty charter for {name}");
        }
        let main_low: u64 = budget
            .crates
            .iter()
            .filter(|c| c.workspace == "main")
            .map(|c| c.target_low)
            .sum();
        let main_high: u64 = budget
            .crates
            .iter()
            .filter(|c| c.workspace == "main")
            .map(|c| c.target_high)
            .sum();
        // §44.2 totals plus the fchem-xcheck row (800-1,600) admitted by owner ruling 2026-12-15.
        assert_eq!((main_low, main_high), (133_500 + 800, 268_500 + 1_600));
        let all_low: u64 = budget.crates.iter().map(|c| c.target_low).sum();
        let all_high: u64 = budget.crates.iter().map(|c| c.target_high).sum();
        assert_eq!((all_low, all_high), (146_000 + 800, 295_500 + 1_600));
    }

    #[test]
    fn rejects_fchem_viz_before_open_sub_40_and_unknown_slice_row() {
        let base = include_str!("../../../registries/loc_budget.toml");
        let with_viz = format!(
            "{base}\n[[crate]]\nname = \"fchem-viz\"\nrow = \"M3-M6\"\nworkspace = \"viz\"\ntarget_low = 0\ntarget_high = 0\nceiling = 0\nexempt_14d_freeze = false\nreserved = true\nslice_by_row = {{ \"M3-M6\" = {{ low = 0, high = 0 }} }}\ncharter = \"viz\"\nfamilies = []\n"
        );
        assert!(
            LocBudget::parse(&with_viz)
                .unwrap_err()
                .to_string()
                .contains("fchem-viz")
        );
        let bad_slice = base.replace(
            "slice_by_row = { M0 = { low = 1000, high = 3000 } }",
            "slice_by_row = { M9 = { low = 1000, high = 3000 } }",
        );
        assert!(LocBudget::parse(&bad_slice).is_err());
    }

    #[test]
    fn missing_timing_is_reported_unavailable_never_zero() {
        let budget = LocBudget::parse(include_str!("../../../registries/loc_budget.toml")).unwrap();
        let metrics = BTreeMap::from([(
            "fchem-elements".to_string(),
            CrateObservedMetrics {
                non_test_loc: 400,
                build_time_ms: None,
                test_time_ms: None,
                churn_lines: Some(12),
            },
        )]);
        let receipt = evaluate_loc_budget(
            &budget,
            &metrics,
            &BTreeMap::new(),
            77_088,
            UtcDate::parse("2026-11-30").unwrap(),
            "deadbeef",
            30,
        );
        let elem = receipt
            .crates
            .iter()
            .find(|c| c.name == "fchem-elements")
            .unwrap();
        assert_eq!((elem.build_time_ms, elem.test_time_ms), (None, None));
        assert!(receipt.to_string().contains("unavailable"));
        let jv = parse_json(&receipt.to_json_line()).unwrap();
        let elem_obj = jv.as_object().unwrap()["crates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c.as_object().unwrap()["name"].as_str() == Some("fchem-elements"))
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(elem_obj["build_time_ms"], JsonValue::Null);
        assert_eq!(elem_obj["test_time_ms"], JsonValue::Null);
    }
}

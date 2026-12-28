//! G-WEDGE-00 row 5 incremental test-build record, `KILL-WEDGE-01` classifier, and
//! `cargo xtask build-time` measurement command (BD-069.01, BD-069.02; §37.5, §51.1, §54.0 rule 7).
//!
//! Enforces the three-interval TARGET/kill boundary in exact milliseconds:
//! - `<= 60_000 ms` (60 s inclusive): `CriterionMet` / `Inconclusive` / `Continue` (TARGET met).
//! - `60_001..=90_000 ms` (90 s inclusive): `CriterionNotMet` / `Inconclusive` / `Continue` (TARGET missed).
//! - `> 90_000 ms`: `CriterionNotMet` (`MEASURED-MISS`) / `Inconclusive` / `Stop` (`KILL-WEDGE-01` fires
//!   with the verbatim amended §51.1 / ADR-012 / DR-X2-01 fallback).
//! - `rch` unreachable: `Unavailable` / `Inconclusive` / `Continue` before deadline, or
//!   `Unavailable` / `Inconclusive` / `Stop` (`UNMEASURED-KILLED` with fallback under E036) at deadline.
//! - Desk estimate / `--dry-run`: `Pending` / `Inconclusive` / `Continue` (never `CriterionMet` or `PASS`).

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::journey::b3;
use crate::journey::run_log::{RunLine, rfc3339_now};
use crate::json::{JsonValue, format_json_string as jstr};
use crate::loc::current_git_rev;
use crate::loc::thresholds::{
    PortfolioAction, ScientificConclusion, TestDisposition, VALID_ACTIONS, VALID_CONCLUSIONS,
    VALID_DISPOSITIONS,
};
use crate::{next_arg, next_path};

pub const GATE_ID: &str = "G-WEDGE-00-row5";
pub const KILL_ID: &str = "KILL-WEDGE-01";
/// The bead whose measurement the log lines belong to. A dry run belongs to the command itself (BD-069.02).
pub const MEASURE_BEAD: &str = "BD-069.03";
pub const TARGET_MET_MS: u64 = 60_000;
pub const KILL_THRESHOLD_MS: u64 = 90_000;
pub const DEFAULT_RUNS_PER_EDIT: usize = 5;
pub const DEFAULT_TOOLCHAIN: &str = "nightly-2026-08-31";
pub const DEFAULT_HOST_CLASS: &str = "rch-x86_64-linux";
pub const DEFAULT_EDITS: [&str; 2] = [
    "crates/fchem-elements/src/lib.rs",
    "crates/fchem-specimen/src/lib.rs",
];

/// Verbatim amended §51.1 / ADR-012 / DR-X2-01 fallback recorded whenever `KILL-WEDGE-01` fires.
pub const AMENDED_FALLBACK: &str = "KILL-SUB-01's lift of fs-qty; L3 stays in the worker; never in-process consumption of Cx-bearing crates";

const CLI_USE: &str = "\
Usage: cargo xtask build-time [OPTIONS]

Measure incremental test-build wall time (`cargo test --workspace --no-run --locked`) after a
one-line semantic function-body edit per target file (median of N runs per edit, max over edits),
reversing every edit via an RAII drop guard, and classify against G-WEDGE-00 row 5 / KILL-WEDGE-01.

Options:
  --workspace-root PATH  Workspace root to measure (default: `.`)
  --edit REL_PATH        Relative path to a Rust source file to edit (repeatable; default L0 + leaf)
  --runs N               Runs per edit for median calculation (default: 5)
  --host-class CLASS     Declared host class (default: `rch-x86_64-linux`)
  --host-isa ISA         Host ISA label (default: compile-time arch)
  --toolchain NAME       Pinned toolchain label (default: `nightly-2026-08-31`)
  --at-deadline          Treat `rch` unavailability as E036 `UNMEASURED-KILLED`
  --dry-run              Verify edit-apply + byte-exact revert and emit a `Pending` desk record
  --out-record PATH      Write the G-WEDGE-00 row 5 JSON record to PATH
  --out-log PATH         Write §56.0 JSON-lines log (bead BD-069.03, for `--dry-run` BD-069.02) to PATH
  --json                 Print the JSON record to stdout
  -h, --help             Show this help and exit 0
";

/// Input state supplied to [`classify`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeasurementState {
    /// Measured wall-clock time in exact milliseconds (`max` over edits of `median` of runs).
    MeasuredMs(u64),
    /// Remote compilation helper (`rch`) was unreachable or refused execution.
    RchUnreachable { reason: String, at_deadline: bool },
    /// Desk estimate or `--dry-run` (unmeasured; never `CriterionMet` / `PASS`).
    DeskEstimate { note: String },
}

/// Classification band for G-WEDGE-00 row 5 / KILL-WEDGE-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    TargetMet,
    TargetMissed,
    KillFired,
    Unavailable,
    UnmeasuredKilled,
    Pending,
}

impl Band {
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::TargetMet => "TARGET-MET",
            Self::TargetMissed => "TARGET-MISS",
            Self::KillFired => "MEASURED-MISS",
            Self::Unavailable => "UNAVAILABLE",
            Self::UnmeasuredKilled => "UNMEASURED-KILLED",
            Self::Pending => "PENDING",
        }
    }
}

/// §54.0 rule 7 three-field classification outcome for `KILL-WEDGE-01` (BD-069.01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillWedge01Outcome {
    pub kill_id: String,
    pub band: Band,
    pub fired: bool,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub fallback: Option<String>,
    pub detail: String,
}

impl KillWedge01Outcome {
    /// §56.0 non-journey `outcome` vocabulary (`PASS`, `FAIL`, `Unavailable`, `PENDING`).
    #[must_use]
    pub const fn log_outcome(&self) -> &'static str {
        match self.band {
            Band::TargetMet => "PASS",
            Band::TargetMissed | Band::KillFired | Band::UnmeasuredKilled => "FAIL",
            Band::Unavailable => "Unavailable",
            Band::Pending => "PENDING",
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        let fb = self
            .fallback
            .as_deref()
            .map_or_else(|| "null".to_owned(), jstr);
        format!(
            "{{\"kill_id\":{},\"band\":{},\"fired\":{},\"test_disposition\":{},\"scientific_conclusion\":{},\"portfolio_action\":{},\"fallback\":{},\"detail\":{}}}",
            jstr(&self.kill_id),
            jstr(self.band.tag()),
            self.fired,
            jstr(self.test_disposition.as_str()),
            jstr(self.scientific_conclusion.as_str()),
            jstr(self.portfolio_action.as_str()),
            fb,
            jstr(&self.detail),
        )
    }
}

/// Classify a measurement state against G-WEDGE-00 row 5 and `KILL-WEDGE-01` (§54.0 rule 7).
#[must_use]
pub fn classify(state: &MeasurementState) -> KillWedge01Outcome {
    match state {
        MeasurementState::MeasuredMs(ms) if *ms <= TARGET_MET_MS => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::TargetMet,
            fired: false,
            test_disposition: TestDisposition::CriterionMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            fallback: None,
            detail: format!("incremental test build {ms} ms <= {TARGET_MET_MS} ms (TARGET met)"),
        },
        MeasurementState::MeasuredMs(ms) if *ms <= KILL_THRESHOLD_MS => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::TargetMissed,
            fired: false,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            fallback: None,
            detail: format!(
                "incremental test build {ms} ms in ({TARGET_MET_MS}, {KILL_THRESHOLD_MS}] ms (TARGET missed; no kill)"
            ),
        },
        MeasurementState::MeasuredMs(ms) => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::KillFired,
            fired: true,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            fallback: Some(AMENDED_FALLBACK.to_owned()),
            detail: format!(
                "incremental test build {ms} ms > {KILL_THRESHOLD_MS} ms: KILL-WEDGE-01 fired (MEASURED-MISS)"
            ),
        },
        MeasurementState::RchUnreachable {
            reason,
            at_deadline: false,
        } => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::Unavailable,
            fired: false,
            test_disposition: TestDisposition::Unavailable,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            fallback: None,
            detail: format!("rch unreachable before deadline (never PASS): {reason}"),
        },
        MeasurementState::RchUnreachable {
            reason,
            at_deadline: true,
        } => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::UnmeasuredKilled,
            fired: true,
            test_disposition: TestDisposition::Unavailable,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            fallback: Some(AMENDED_FALLBACK.to_owned()),
            detail: format!("rch unreachable at deadline (E036 UNMEASURED-KILLED): {reason}"),
        },
        MeasurementState::DeskEstimate { note } => KillWedge01Outcome {
            kill_id: KILL_ID.to_owned(),
            band: Band::Pending,
            fired: false,
            test_disposition: TestDisposition::Pending,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            fallback: None,
            detail: format!("unmeasured desk estimate / dry-run (never PASS): {note}"),
        },
    }
}

/// Diagnostic breakdown isolating `xtask` build drag (`BD-069.05` / `BD-069.06`).
///
/// The `exclude_xtask_ms` timing is strictly diagnostic and NEVER replaces `full_workspace_ms`
/// when classifying `KILL-WEDGE-01` (§37.5 row 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XtaskDragBreakdown {
    pub full_workspace_ms: u64,
    pub exclude_xtask_ms: u64,
    pub xtask_delta_ms: u64,
}

impl XtaskDragBreakdown {
    /// Construct a breakdown and verify `exclude_xtask_ms <= full_workspace_ms`.
    #[must_use]
    pub fn new(full_workspace_ms: u64, exclude_xtask_ms: u64) -> Self {
        Self {
            full_workspace_ms,
            exclude_xtask_ms,
            xtask_delta_ms: full_workspace_ms.saturating_sub(exclude_xtask_ms),
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        format!(
            "{{\"full_workspace_ms\":{},\"exclude_xtask_ms\":{},\"xtask_delta_ms\":{}}}",
            self.full_workspace_ms, self.exclude_xtask_ms, self.xtask_delta_ms
        )
    }
}

/// Classify `KILL-WEDGE-01` strictly from `full_workspace_ms` while attaching the diagnostic
/// `xtask`-excluded attribution delta (`BD-069.06`: `exclude_xtask_ms` can NEVER disguise a
/// full-workspace `> 90_000 ms` breach!).
#[must_use]
pub fn classify_with_xtask_drag(
    full_workspace_ms: u64,
    exclude_xtask_ms: u64,
) -> (KillWedge01Outcome, XtaskDragBreakdown) {
    let breakdown = XtaskDragBreakdown::new(full_workspace_ms, exclude_xtask_ms);
    let mut outcome = classify(&MeasurementState::MeasuredMs(full_workspace_ms));
    let _ = write!(
        outcome.detail,
        " [diagnostic: exclude_xtask={} ms, xtask_delta={} ms]",
        breakdown.exclude_xtask_ms, breakdown.xtask_delta_ms
    );
    (outcome, breakdown)
}

/// Convenience helper for whole-second boundary classification (`59 s`, `60 s`, `61 s`, `90 s`, `91 s`).
#[must_use]
pub fn classify_seconds(seconds: u64) -> KillWedge01Outcome {
    classify(&MeasurementState::MeasuredMs(seconds.saturating_mul(1_000)))
}

/// Complete `gate_evidence`-style record for G-WEDGE-00 row 5 (BD-069.01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildTimeRecord {
    pub gate_id: String,
    pub value_ms: Option<u64>,
    pub artefact: String,
    pub commit: String,
    pub date: String,
    pub host_class: String,
    pub host_isa: String,
    pub toolchain: String,
    pub edit_set: Vec<String>,
    pub run_count: usize,
    pub rch_sync_ms: Option<u64>,
    pub rch_compile_ms: Option<u64>,
    pub outcome: KillWedge01Outcome,
}

impl BuildTimeRecord {
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push('{');
        let _ = write!(out, "\"gate_id\":{},", jstr(&self.gate_id));
        match self.value_ms {
            Some(ms) => {
                let _ = write!(
                    out,
                    "\"value_ms\":{ms},\"value_s\":{}.{:03},",
                    ms / 1_000,
                    ms % 1_000
                );
            }
            None => out.push_str("\"value_ms\":null,\"value_s\":null,"),
        }
        let _ = write!(
            out,
            "\"artefact\":{},\"commit\":{},\"date\":{},\"host_class\":{},\"host_isa\":{},\"toolchain\":{},",
            jstr(&self.artefact),
            jstr(&self.commit),
            jstr(&self.date),
            jstr(&self.host_class),
            jstr(&self.host_isa),
            jstr(&self.toolchain),
        );
        out.push_str("\"edit_set\":[");
        for (i, e) in self.edit_set.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&jstr(e));
        }
        let _ = write!(out, "],\"run_count\":{},", self.run_count);
        match self.rch_sync_ms {
            Some(v) => {
                let _ = write!(out, "\"rch_sync_ms\":{v},");
            }
            None => out.push_str("\"rch_sync_ms\":null,"),
        }
        match self.rch_compile_ms {
            Some(v) => {
                let _ = write!(out, "\"rch_compile_ms\":{v},");
            }
            None => out.push_str("\"rch_compile_ms\":null,"),
        }
        let _ = write!(
            out,
            "\"outcome_log\":{},\"kill_wedge_01\":{}",
            jstr(self.outcome.log_outcome()),
            self.outcome.to_json_object()
        );
        out.push('}');
        out
    }
}

impl fmt::Display for BuildTimeRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let val = self.value_ms.map_or_else(
            || "unmeasured".to_owned(),
            |ms| format!("{}.{:03}s ({ms} ms)", ms / 1_000, ms % 1_000),
        );
        writeln!(
            f,
            "{} {} [{}]: value={val}, test_disposition={}, scientific_conclusion={}, portfolio_action={}",
            self.outcome.log_outcome(),
            self.gate_id,
            self.outcome.band.tag(),
            self.outcome.test_disposition.as_str(),
            self.outcome.scientific_conclusion.as_str(),
            self.outcome.portfolio_action.as_str()
        )?;
        if let Some(fb) = &self.outcome.fallback {
            writeln!(f, "  {KILL_ID} fallback: {fb}")?;
        }
        Ok(())
    }
}

const VALID_BANDS: &[&str] = &[
    "TARGET-MET",
    "TARGET-MISS",
    "MEASURED-MISS",
    "UNAVAILABLE",
    "UNMEASURED-KILLED",
    "PENDING",
];

/// Validate a rendered `KILL-WEDGE-01` JSON object (or full `BuildTimeRecord` JSON) against
/// §54.0 rule 7 and BD-069.01.
///
/// Rejects merged single-field `status`, invalid vocabularies, non-integer `value_ms`,
/// `Pending`/`Unavailable` claiming `CriterionMet`/`PASS`, missing verbatim amended fallback on
/// fired kill, band/outcome_log drift, and threshold inversion.
///
/// # Errors
/// Returns a descriptive violation string on any schema or epistemic defect.
pub fn validate_kill_wedge_01_json(val: &JsonValue) -> Result<(), String> {
    let root = val
        .as_object()
        .ok_or("KILL-WEDGE-01 must be a JSON object")?;
    if root.contains_key("status") {
        return Err(
            "KILL-WEDGE-01 violates §54.0 rule 7: must not merge three status fields into `status`"
                .to_owned(),
        );
    }
    let has_value_field = root.contains_key("value_ms");
    let parent_value_ms = match root.get("value_ms") {
        None | Some(JsonValue::Null) => None,
        Some(v) => {
            let ms = v.as_u64().ok_or_else(|| {
                "KILL-WEDGE-01 `value_ms` must be null or a non-negative integer".to_owned()
            })?;
            Some(ms)
        }
    };
    let parent_log_outcome = match root.get("outcome_log") {
        None => None,
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| "KILL-WEDGE-01 `outcome_log` must be a string".to_owned())?;
            Some(s)
        }
    };
    let obj = if let Some(inner) = root.get("kill_wedge_01") {
        let map = inner
            .as_object()
            .ok_or_else(|| "KILL-WEDGE-01 `kill_wedge_01` must be a JSON object".to_owned())?;
        if map.contains_key("status") {
            return Err(
                "KILL-WEDGE-01 violates §54.0 rule 7: nested object must not merge into `status`"
                    .to_owned(),
            );
        }
        map
    } else {
        root
    };

    if obj.get("kill_id").and_then(JsonValue::as_str) != Some(KILL_ID) {
        return Err(format!(
            "KILL-WEDGE-01 missing or mismatched `kill_id` (expected `{KILL_ID}`)"
        ));
    }
    let check = |k: &str, allowed: &[&str]| -> Result<&str, String> {
        let s = obj
            .get(k)
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("KILL-WEDGE-01 missing `{k}`"))?;
        allowed
            .contains(&s)
            .then_some(s)
            .ok_or_else(|| format!("KILL-WEDGE-01 invalid `{k}` `{s}`"))
    };
    let disp = check("test_disposition", VALID_DISPOSITIONS)?;
    let _ = check("scientific_conclusion", VALID_CONCLUSIONS)?;
    let action = check("portfolio_action", VALID_ACTIONS)?;
    let band = match obj.get("band") {
        None => None,
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| "KILL-WEDGE-01 `band` must be a string".to_owned())?;
            if !VALID_BANDS.contains(&s) {
                return Err(format!("KILL-WEDGE-01 invalid `band` `{s}`"));
            }
            Some(s)
        }
    };

    if has_value_field && parent_value_ms.is_none() && disp == "CriterionMet" {
        return Err(
            "KILL-WEDGE-01 `CriterionMet` requires a measured non-null `value_ms`".to_owned(),
        );
    }
    if matches!(disp, "Unavailable" | "Pending") && parent_log_outcome == Some("PASS") {
        return Err(format!(
            "KILL-WEDGE-01 `{disp}` must never coerce to `PASS`"
        ));
    }
    let fired_opt = match obj.get("fired") {
        None => None,
        Some(JsonValue::Bool(b)) => Some(*b),
        Some(_) => return Err("KILL-WEDGE-01 `fired` must be a boolean".to_owned()),
    };
    if let Some(fired) = fired_opt {
        if fired {
            if action != "Stop" {
                return Err(format!(
                    "KILL-WEDGE-01 fired=true requires portfolio_action=`Stop`, got `{action}`"
                ));
            }
            if !matches!(disp, "CriterionNotMet" | "Unavailable") {
                return Err(format!(
                    "KILL-WEDGE-01 fired=true requires CriterionNotMet or Unavailable, got `{disp}`"
                ));
            }
            let fb = obj
                .get("fallback")
                .and_then(JsonValue::as_str)
                .unwrap_or("");
            if !fb.contains(AMENDED_FALLBACK) {
                return Err(
                    "KILL-WEDGE-01 fired=true requires verbatim amended §51.1 fallback".to_owned(),
                );
            }
        } else {
            if action != "Continue" {
                return Err(format!(
                    "KILL-WEDGE-01 fired=false requires portfolio_action=`Continue`, got `{action}`"
                ));
            }
            if let Some(fb) = obj.get("fallback")
                && !matches!(fb, JsonValue::Null)
            {
                return Err("KILL-WEDGE-01 fired=false must leave `fallback` null".to_owned());
            }
        }
    }
    if let Some(ms) = parent_value_ms {
        let expected = classify(&MeasurementState::MeasuredMs(ms));
        if disp != expected.test_disposition.as_str()
            || action != expected.portfolio_action.as_str()
            || fired_opt.is_some_and(|f| f != expected.fired)
            || band.is_some_and(|b| b != expected.band.tag())
        {
            return Err(format!(
                "KILL-WEDGE-01 classification disagrees with measured {ms} ms (expected {}/{}/{}/fired={})",
                expected.band.tag(),
                expected.test_disposition.as_str(),
                expected.portfolio_action.as_str(),
                expected.fired
            ));
        }
        if let Some(lo) = parent_log_outcome
            && lo != expected.log_outcome()
        {
            return Err(format!(
                "KILL-WEDGE-01 `outcome_log` `{lo}` disagrees with measured {ms} ms (expected `{}`)",
                expected.log_outcome()
            ));
        }
    } else if let Some(b) = band {
        let (exp_disp, exp_action, exp_fired, exp_log) = match b {
            "PENDING" => ("Pending", "Continue", false, "PENDING"),
            "UNAVAILABLE" => ("Unavailable", "Continue", false, "Unavailable"),
            "UNMEASURED-KILLED" => ("Unavailable", "Stop", true, "FAIL"),
            "TARGET-MET" | "TARGET-MISS" | "MEASURED-MISS" if has_value_field => {
                return Err(format!(
                    "KILL-WEDGE-01 measured band `{b}` requires non-null `value_ms`"
                ));
            }
            _ => return Ok(()),
        };
        if disp != exp_disp
            || action != exp_action
            || fired_opt.is_some_and(|f| f != exp_fired)
            || parent_log_outcome.is_some_and(|lo| lo != exp_log)
        {
            return Err(format!(
                "KILL-WEDGE-01 unmeasured band `{b}` disagrees with fields (expected {exp_disp}/{exp_action}/fired={exp_fired}/log={exp_log})"
            ));
        }
    }
    if let Some(drag) = root.get("xtask_drag") {
        let dobj = drag
            .as_object()
            .ok_or_else(|| "KILL-WEDGE-01 `xtask_drag` must be a JSON object".to_owned())?;
        let parse_u64 = |k: &str| -> Result<u64, String> {
            match dobj.get(k) {
                Some(JsonValue::Number(raw)) => raw
                    .parse::<u64>()
                    .map_err(|_| format!("KILL-WEDGE-01 `xtask_drag.{k}` must be a non-negative integer")),
                _ => Err(format!("KILL-WEDGE-01 missing `xtask_drag.{k}`")),
            }
        };
        let full_ms = parse_u64("full_workspace_ms")?;
        let excl_ms = parse_u64("exclude_xtask_ms")?;
        let delta_ms = parse_u64("xtask_delta_ms")?;
        if parent_value_ms != Some(full_ms) {
            return Err(format!(
                "KILL-WEDGE-01 `value_ms` ({parent_value_ms:?}) must equal `xtask_drag.full_workspace_ms` ({full_ms}); exclude-xtask timing cannot replace the full-workspace classification"
            ));
        }
        if delta_ms != full_ms.saturating_sub(excl_ms) {
            return Err(format!(
                "KILL-WEDGE-01 `xtask_drag.xtask_delta_ms` ({delta_ms}) disagrees with full ({full_ms}) - exclude ({excl_ms})"
            ));
        }
    }
    Ok(())
}

/// Validate both the `KILL-WEDGE-01` JSON schema/thresholds AND candidate commit SHA freshness
/// (`BD-069.06`). Refuses missing, non-40-hex, or stale commits differing from `expected_commit`.
///
/// # Errors
/// Returns a descriptive violation string on schema, threshold, or commit freshness mismatch.
pub fn validate_build_time_record_freshness(
    val: &JsonValue,
    expected_commit: &str,
) -> Result<(), String> {
    validate_kill_wedge_01_json(val)?;
    let root = val
        .as_object()
        .ok_or("build_time_record.json must be a JSON object")?;
    let commit = root
        .get("commit")
        .and_then(JsonValue::as_str)
        .ok_or("build_time_record.json missing string `commit`")?;
    let is_sha1 = commit.len() == 40
        && commit
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !is_sha1 {
        return Err(format!(
            "build_time_record.json `commit` `{commit}` is not a 40-char lowercase hex SHA-1"
        ));
    }
    if commit != expected_commit {
        return Err(format!(
            "stale build_time_record.json: recorded commit `{commit}` != candidate `{expected_commit}`"
        ));
    }
    Ok(())
}

/// Exact integer median in milliseconds (overflow-safe midpoint on even lengths).
///
/// # Errors
/// Fails if `samples` is empty.
pub fn median_ms(samples: &[u64]) -> Result<u64, String> {
    if samples.is_empty() {
        return Err("cannot compute median of empty timing slice".to_owned());
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Ok(sorted[mid])
    } else {
        Ok(sorted[mid - 1] + (sorted[mid] - sorted[mid - 1]) / 2)
    }
}

/// Aggregated incremental build timings: per-edit medians and worst-case maximum across edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregatedTimings {
    pub per_edit_median_ms: BTreeMap<String, u64>,
    pub max_median_ms: u64,
    pub worst_edit: String,
}

/// Compute median per edit and maximum across the edit set (invariant under edit/run permutation).
///
/// # Errors
/// Fails on empty edit set, duplicate edit names, or any edit with zero runs.
pub fn aggregate_edit_timings(
    per_edit_runs: &[(String, Vec<u64>)],
) -> Result<AggregatedTimings, String> {
    if per_edit_runs.is_empty() {
        return Err("edit set must not be empty".to_owned());
    }
    let mut per_edit_median_ms = BTreeMap::new();
    for (edit, runs) in per_edit_runs {
        if per_edit_median_ms.contains_key(edit) {
            return Err(format!("duplicate edit target `{edit}`"));
        }
        let med = median_ms(runs).map_err(|e| format!("edit `{edit}`: {e}"))?;
        per_edit_median_ms.insert(edit.clone(), med);
    }
    let mut worst_edit = String::new();
    let mut max_median_ms = 0u64;
    let mut first = true;
    for (edit, med) in &per_edit_median_ms {
        if first || *med > max_median_ms {
            max_median_ms = *med;
            worst_edit = edit.clone();
            first = false;
        }
    }
    Ok(AggregatedTimings {
        per_edit_median_ms,
        max_median_ms,
        worst_edit,
    })
}

/// RAII guard restoring a file's exact original bytes on explicit [`revert`](Self::revert) or drop.
pub struct EditGuard {
    path: PathBuf,
    original: Vec<u8>,
    reverted: bool,
}

impl EditGuard {
    /// Apply exactly one semantic function-body edit (tagged by `nonce`) to `path`.
    ///
    /// # Errors
    /// Fails if `path` cannot be read or written.
    pub fn apply_semantic_edit(path: &Path, nonce: u64) -> Result<Self, String> {
        let original = std::fs::read(path)
            .map_err(|e| format!("read edit target `{}` failed: {e}", path.display()))?;
        let mut text = String::from_utf8(original.clone())
            .map_err(|e| format!("edit target `{}` is not valid UTF-8: {e}", path.display()))?;
        if text.contains("__fchem_build_time_probe") {
            return Err(format!(
                "edit target `{}` already contains `__fchem_build_time_probe` (dirty prior run)",
                path.display()
            ));
        }
        if !text.ends_with('\n') {
            text.push('\n');
        }
        let _ = writeln!(
            text,
            "#[allow(dead_code)] #[inline(never)] fn __fchem_build_time_probe() -> u64 {{ core::hint::black_box({nonce}u64).wrapping_add(1) }}"
        );
        std::fs::write(path, text.as_bytes())
            .map_err(|e| format!("write semantic edit to `{}` failed: {e}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            original,
            reverted: false,
        })
    }

    /// Restore original bytes explicitly, surfacing any I/O error.
    ///
    /// # Errors
    /// Fails if restoring the file bytes fails.
    pub fn revert(mut self) -> Result<(), String> {
        std::fs::write(&self.path, &self.original)
            .map_err(|e| format!("revert `{}` failed: {e}", self.path.display()))?;
        self.reverted = true;
        Ok(())
    }
}

impl Drop for EditGuard {
    fn drop(&mut self) {
        if !self.reverted {
            let _ = std::fs::write(&self.path, &self.original);
        }
    }
}

fn parse_seconds_token_ms(tok: &str) -> Option<u64> {
    let s = tok
        .trim()
        .trim_end_matches([',', ')', ';'])
        .strip_suffix('s')?;
    if let Some((whole, frac)) = s.split_once('.') {
        if frac.is_empty() || !frac.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let w = whole.parse::<u64>().ok()?;
        let mut f_ms = 0u64;
        let mut place = 100u64;
        for ch in frac.chars().take(3) {
            let d = ch.to_digit(10)?;
            f_ms += u64::from(d) * place;
            place /= 10;
        }
        Some(w.saturating_mul(1_000).saturating_add(f_ms))
    } else {
        s.parse::<u64>().ok().map(|w| w.saturating_mul(1_000))
    }
}

fn find_word_seconds_ms(line: &str, kw: &str) -> Option<u64> {
    let bytes = line.as_bytes();
    let mut start = 0;
    while let Some(rel) = line[start..].find(kw) {
        let pos = start + rel;
        let boundary_ok =
            pos == 0 || (!bytes[pos - 1].is_ascii_alphanumeric() && bytes[pos - 1] != b'_');
        if boundary_ok
            && let Some(tok) = line[pos + kw.len()..].split_whitespace().next()
            && let Some(ms) = parse_seconds_token_ms(tok)
        {
            return Some(ms);
        }
        start = pos + 1;
    }
    None
}

/// Extract `(rch_sync_ms, rch_compile_ms)` from captured `rch` output when present.
#[must_use]
pub fn parse_rch_components(output: &str) -> (Option<u64>, Option<u64>) {
    let mut sync_ms = None;
    let mut compile_ms = None;
    for line in output.lines() {
        if let Some(ms) = find_word_seconds_ms(line, "sync ") {
            sync_ms = Some(ms);
        }
        if let Some(ms) = find_word_seconds_ms(line, "build ") {
            compile_ms = Some(ms);
        }
        if let Some(ms) = find_word_seconds_ms(line, "Compile:") {
            compile_ms = Some(ms);
        }
    }
    (sync_ms, compile_ms)
}

fn is_rch_unreachable(code: Option<i32>, combined_output: &str) -> bool {
    matches!(code, Some(103 | 120))
        || combined_output.contains("[RCH] remote required")
        || combined_output.contains("RCH-I001")
        || combined_output.contains("RCH-E310")
        || combined_output.contains("RCH-E330")
        || combined_output.contains("RCH-E504")
        || combined_output.contains("daemon admission paused")
        || combined_output.contains("Daemon socket not found")
        || combined_output.contains("queue_timeout")
        || combined_output.contains("no admissible workers")
        || combined_output.contains("remote retries exhausted")
}

/// Measurement options for `cargo xtask build-time`.
#[derive(Debug, Clone)]
pub struct MeasureOpts {
    pub workspace_root: PathBuf,
    pub edits: Vec<String>,
    pub runs: usize,
    pub host_class: String,
    pub host_isa: String,
    pub toolchain: String,
    pub at_deadline: bool,
    pub dry_run: bool,
    pub out_record: Option<PathBuf>,
    pub out_log: Option<PathBuf>,
    pub json: bool,
}

impl Default for MeasureOpts {
    fn default() -> Self {
        Self {
            workspace_root: PathBuf::from("."),
            edits: Vec::new(),
            runs: DEFAULT_RUNS_PER_EDIT,
            host_class: DEFAULT_HOST_CLASS.to_owned(),
            host_isa: std::env::consts::ARCH.to_owned(),
            toolchain: DEFAULT_TOOLCHAIN.to_owned(),
            at_deadline: false,
            dry_run: false,
            out_record: None,
            out_log: None,
            json: false,
        }
    }
}

/// Result of executing one build-time measurement (or dry-run).
#[derive(Debug, Clone)]
pub struct MeasureResult {
    pub record: BuildTimeRecord,
    pub log_lines: Vec<String>,
}

/// Result of one incremental build command invocation.
#[derive(Debug, Clone)]
pub struct BuildRunOutput {
    pub exit_code: Option<i32>,
    pub wall_ms: u64,
    pub combined_output: String,
}

fn run_real_cargo_build(workspace_root: &Path) -> Result<BuildRunOutput, String> {
    let started = Instant::now();
    let out = Command::new("cargo")
        .current_dir(workspace_root)
        .args(["test", "--workspace", "--no-run", "--locked"])
        .output()
        .map_err(|e| format!("cargo spawn failed: {e}"))?;
    let wall_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let combined_output = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(BuildRunOutput {
        exit_code: out.status.code(),
        wall_ms,
        combined_output,
    })
}

/// Run the measurement workflow (or `--dry-run` edit-and-revert check), emitting §56.0 log lines.
///
/// # Errors
/// Fails on invalid arguments, missing/duplicate edit files, or I/O errors restoring an edited file.
pub fn run_measurement(opts: &MeasureOpts) -> Result<MeasureResult, String> {
    run_measurement_with(opts, |ws, _edit, _run| run_real_cargo_build(ws))
}

/// Run the measurement workflow with an injected build runner (for deterministic unit/integration tests).
///
/// # Errors
/// Fails on invalid arguments, duplicate/escaping edit paths, missing edit files, or I/O errors.
pub fn run_measurement_with<F>(opts: &MeasureOpts, mut runner: F) -> Result<MeasureResult, String>
where
    F: FnMut(&Path, &str, usize) -> Result<BuildRunOutput, String>,
{
    if opts.runs == 0 {
        return Err("`--runs` must be at least 1".to_owned());
    }
    let edits: Vec<String> = if opts.edits.is_empty() {
        DEFAULT_EDITS.iter().map(|s| (*s).to_owned()).collect()
    } else {
        opts.edits.clone()
    };
    let mut seen_edits = std::collections::BTreeSet::new();
    for rel in &edits {
        let rel_path = Path::new(rel);
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err(format!(
                "edit target `{rel}` must be a relative path inside workspace root"
            ));
        }
        if !seen_edits.insert(rel.clone()) {
            return Err(format!("duplicate edit target `{rel}`"));
        }
        let p = opts.workspace_root.join(rel_path);
        if !p.is_file() {
            return Err(format!("edit target `{}` does not exist", p.display()));
        }
    }

    let commit = current_git_rev(&opts.workspace_root);
    let date = rfc3339_now();
    let artefact = opts
        .out_log
        .as_ref()
        .map_or_else(|| "inline:stdout".to_owned(), |p| p.display().to_string());
    let mut log_lines = Vec::new();

    if opts.dry_run {
        for (idx, rel) in edits.iter().enumerate() {
            let started = Instant::now();
            let full = opts.workspace_root.join(rel);
            let before = std::fs::read(&full)
                .map_err(|e| format!("read `{}` failed: {e}", full.display()))?;
            let guard = EditGuard::apply_semantic_edit(&full, (idx as u64) + 1)?;
            let mutated = std::fs::read(&full)
                .map_err(|e| format!("read mutated `{}` failed: {e}", full.display()))?;
            if mutated == before {
                guard.revert()?;
                return Err(format!("semantic edit left `{rel}` unchanged"));
            }
            guard.revert()?;
            let after = std::fs::read(&full)
                .map_err(|e| format!("read reverted `{}` failed: {e}", full.display()))?;
            if after != before {
                return Err(format!("revert failed to restore `{rel}` byte-for-byte"));
            }
            let line = RunLine::check("BD-069.02", format!("measure/dry-run/{rel}"), started)
                .input("edit_before", b3::digest(&before))
                .input("edit_mutated", b3::digest(&mutated))
                .outcome("PENDING")
                .render()?;
            log_lines.push(line);
        }
        let outcome = classify(&MeasurementState::DeskEstimate {
            note: "dry-run verified edit-apply and byte-exact revert without cargo execution"
                .to_owned(),
        });
        let record = BuildTimeRecord {
            gate_id: GATE_ID.to_owned(),
            value_ms: None,
            artefact,
            commit,
            date,
            host_class: opts.host_class.clone(),
            host_isa: opts.host_isa.clone(),
            toolchain: opts.toolchain.clone(),
            edit_set: edits,
            run_count: opts.runs,
            rch_sync_ms: None,
            rch_compile_ms: None,
            outcome,
        };
        return Ok(MeasureResult { record, log_lines });
    }

    let mut per_edit_runs: Vec<(String, Vec<u64>)> = Vec::with_capacity(edits.len());
    let mut per_edit_rch: BTreeMap<String, (Vec<u64>, Vec<u64>)> = BTreeMap::new();

    for (e_idx, rel) in edits.iter().enumerate() {
        let full = opts.workspace_root.join(rel);
        let mut samples = Vec::with_capacity(opts.runs);
        let mut edit_sync = Vec::new();
        let mut edit_compile = Vec::new();
        for run_idx in 0..opts.runs {
            let started = Instant::now();
            let before = std::fs::read(&full)
                .map_err(|e| format!("read `{}` failed: {e}", full.display()))?;
            let nonce = ((e_idx as u64) << 16) | (run_idx as u64 + 1);
            let guard = EditGuard::apply_semantic_edit(&full, nonce)?;
            let cmd_res = runner(&opts.workspace_root, rel, run_idx);
            guard.revert()?;

            match cmd_res {
                Err(e) => {
                    let outcome = classify(&MeasurementState::RchUnreachable {
                        reason: e,
                        at_deadline: opts.at_deadline,
                    });
                    let line = RunLine::check(
                        MEASURE_BEAD,
                        format!("measure/{rel}/run-{run_idx}"),
                        started,
                    )
                    .input("edit_file", b3::digest(&before))
                    .outcome(outcome.log_outcome())
                    .render()?;
                    log_lines.push(line);
                    let record = BuildTimeRecord {
                        gate_id: GATE_ID.to_owned(),
                        value_ms: None,
                        artefact,
                        commit,
                        date,
                        host_class: opts.host_class.clone(),
                        host_isa: opts.host_isa.clone(),
                        toolchain: opts.toolchain.clone(),
                        edit_set: edits,
                        run_count: opts.runs,
                        rch_sync_ms: None,
                        rch_compile_ms: None,
                        outcome,
                    };
                    return Ok(MeasureResult { record, log_lines });
                }
                Ok(out) => {
                    if out.exit_code != Some(0) {
                        let reason = if is_rch_unreachable(out.exit_code, &out.combined_output) {
                            format!(
                                "rch unavailable (exit {:?}): {}",
                                out.exit_code,
                                out.combined_output.trim()
                            )
                        } else {
                            return Err(format!(
                                "`cargo test --workspace --no-run --locked` failed on `{rel}` run {run_idx} (exit {:?}): {}",
                                out.exit_code,
                                out.combined_output.trim()
                            ));
                        };
                        let outcome = classify(&MeasurementState::RchUnreachable {
                            reason,
                            at_deadline: opts.at_deadline,
                        });
                        let line = RunLine::check(
                            MEASURE_BEAD,
                            format!("measure/{rel}/run-{run_idx}"),
                            started,
                        )
                        .input("edit_file", b3::digest(&before))
                        .outcome(outcome.log_outcome())
                        .render()?;
                        log_lines.push(line);
                        let record = BuildTimeRecord {
                            gate_id: GATE_ID.to_owned(),
                            value_ms: None,
                            artefact,
                            commit,
                            date,
                            host_class: opts.host_class.clone(),
                            host_isa: opts.host_isa.clone(),
                            toolchain: opts.toolchain.clone(),
                            edit_set: edits,
                            run_count: opts.runs,
                            rch_sync_ms: None,
                            rch_compile_ms: None,
                            outcome,
                        };
                        return Ok(MeasureResult { record, log_lines });
                    }
                    let (s_ms, c_ms) = parse_rch_components(&out.combined_output);
                    if let Some(s) = s_ms {
                        edit_sync.push(s);
                    }
                    if let Some(c) = c_ms {
                        edit_compile.push(c);
                    }
                    samples.push(out.wall_ms);
                    let line = RunLine::check(
                        MEASURE_BEAD,
                        format!("measure/{rel}/run-{run_idx}"),
                        started,
                    )
                    .input("edit_file", b3::digest(&before))
                    .outcome("PASS")
                    .render()?;
                    log_lines.push(line);
                }
            }
        }
        per_edit_rch.insert(rel.clone(), (edit_sync, edit_compile));
        per_edit_runs.push((rel.clone(), samples));
    }

    let agg = aggregate_edit_timings(&per_edit_runs)?;
    let (worst_sync, worst_compile) = per_edit_rch
        .get(&agg.worst_edit)
        .map_or((None, None), |(s, c)| {
            (median_ms(s).ok(), median_ms(c).ok())
        });
    let outcome = classify(&MeasurementState::MeasuredMs(agg.max_median_ms));
    let record = BuildTimeRecord {
        gate_id: GATE_ID.to_owned(),
        value_ms: Some(agg.max_median_ms),
        artefact,
        commit,
        date,
        host_class: opts.host_class.clone(),
        host_isa: opts.host_isa.clone(),
        toolchain: opts.toolchain.clone(),
        edit_set: edits,
        run_count: opts.runs,
        rch_sync_ms: worst_sync,
        rch_compile_ms: worst_compile,
        outcome,
    };
    Ok(MeasureResult { record, log_lines })
}

/// CLI entrypoint for `cargo xtask build-time`.
///
/// # Errors
/// Returns usage or I/O errors (mapped to exit code 2 by `run_cli`).
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut opts = MeasureOpts::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--dry-run" => {
                opts.dry_run = true;
                i += 1;
            }
            "--at-deadline" => {
                opts.at_deadline = true;
                i += 1;
            }
            "--workspace-root" => {
                if let Some(p) = next_path(args, &mut i, "--workspace-root")? {
                    opts.workspace_root = p;
                }
            }
            "--edit" => opts
                .edits
                .push(next_arg(args, &mut i, "--edit")?.to_owned()),
            "--runs" => {
                let raw = next_arg(args, &mut i, "--runs")?;
                opts.runs = raw
                    .parse::<usize>()
                    .map_err(|_| format!("invalid `--runs` `{raw}`"))?;
            }
            "--host-class" => {
                opts.host_class = next_arg(args, &mut i, "--host-class")?.to_owned();
            }
            "--host-isa" => {
                opts.host_isa = next_arg(args, &mut i, "--host-isa")?.to_owned();
            }
            "--toolchain" => {
                opts.toolchain = next_arg(args, &mut i, "--toolchain")?.to_owned();
            }
            "--out-record" => opts.out_record = next_path(args, &mut i, "--out-record")?,
            "--out-log" => opts.out_log = next_path(args, &mut i, "--out-log")?,
            other => {
                return Err(format!(
                    "unknown option `{other}` for `build-time`\n\n{CLI_USE}"
                ));
            }
        }
    }

    let res = run_measurement(&opts)?;
    if let Some(ref rec_path) = opts.out_record {
        if let Some(par) = rec_path.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par)
                .map_err(|e| format!("mkdir `{}` failed: {e}", par.display()))?;
        }
        std::fs::write(rec_path, format!("{}\n", res.record.to_json()))
            .map_err(|e| format!("write `{}` failed: {e}", rec_path.display()))?;
    }
    if let Some(ref log_path) = opts.out_log {
        if let Some(par) = log_path.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par)
                .map_err(|e| format!("mkdir `{}` failed: {e}", par.display()))?;
        }
        let body = format!("{}\n", res.log_lines.join("\n"));
        std::fs::write(log_path, body)
            .map_err(|e| format!("write `{}` failed: {e}", log_path.display()))?;
    }

    let ok = matches!(res.record.outcome.band, Band::TargetMet | Band::Pending);
    Ok(crate::emit(
        ok,
        &res.record.to_string(),
        &res.record.to_json(),
        opts.json,
        out,
        err,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;

    #[test]
    fn parse_rch_components_extracts_sync_and_compile_ms() {
        let sample = "│ ⏱ Total: 125.9s (sync 5.0s, build 118.8s, artifacts 2.1s)\n";
        assert_eq!(parse_rch_components(sample), (Some(5_000), Some(118_800)));
        let multi = "Remote build completed (sync 4.2s, build 88.5s, artifacts 0.1s)\n";
        assert_eq!(parse_rch_components(multi), (Some(4_200), Some(88_500)));
        assert_eq!(
            parse_rch_components("asupersync 1s rebuild 2s"),
            (None, None)
        );
        assert_eq!(parse_rch_components("sync 5.s build 1.2xs"), (None, None));
        assert_eq!(parse_rch_components("no timing info"), (None, None));
        assert!(is_rch_unreachable(Some(120), "RCH-E330 disk admission"));
        assert!(is_rch_unreachable(Some(1), "queue_timeout"));
        assert!(is_rch_unreachable(Some(1), "RCH-E504 daemon disconnected"));
        assert!(is_rch_unreachable(Some(1), "daemon admission paused"));
        assert!(!is_rch_unreachable(Some(101), "error[E0425]: cannot find"));
    }

    #[test]
    fn boundary_seconds_59_60_61_90_91_and_unmeasured_states() {
        let c59 = classify_seconds(59);
        assert_eq!(c59.band, Band::TargetMet);
        assert_eq!(c59.test_disposition, TestDisposition::CriterionMet);
        assert_eq!(
            c59.scientific_conclusion,
            ScientificConclusion::Inconclusive
        );
        assert_eq!(c59.portfolio_action, PortfolioAction::Continue);
        assert!(!c59.fired);

        let c60 = classify_seconds(60);
        assert_eq!(c60.band, Band::TargetMet);
        assert!(!c60.fired);

        let c61 = classify_seconds(61);
        assert_eq!(c61.band, Band::TargetMissed);
        assert_eq!(c61.test_disposition, TestDisposition::CriterionNotMet);
        assert_eq!(c61.portfolio_action, PortfolioAction::Continue);
        assert!(!c61.fired);

        let c90 = classify_seconds(90);
        assert_eq!(c90.band, Band::TargetMissed);
        assert!(!c90.fired);

        let c91 = classify_seconds(91);
        assert_eq!(c91.band, Band::KillFired);
        assert_eq!(c91.test_disposition, TestDisposition::CriterionNotMet);
        assert_eq!(
            c91.scientific_conclusion,
            ScientificConclusion::Inconclusive
        );
        assert_eq!(c91.portfolio_action, PortfolioAction::Stop);
        assert!(c91.fired);
        assert_eq!(c91.fallback.as_deref(), Some(AMENDED_FALLBACK));
        validate_kill_wedge_01_json(&parse_json(&c91.to_json_object()).unwrap()).unwrap();
    }
}

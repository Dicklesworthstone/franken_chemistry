//! `cargo xtask check-leads`: `BD-561` / `G-DATA-95` Part VII acquisition-lead eligibility verifier
//! (plan §30.9, §34.7, §34.8, §50.1).
//!
//! Enforces:
//! - Every Part VII lead (`palle-2023`, `serrano-2021`, `vevere-2025`) has an immutable, dated,
//!   BLAKE3-sealed eligibility report (`data/chemreg/leads/<lead>.v<N>.toml`) with all 12 mandatory
//!   §34.8 fields non-empty and two distinct recorded curator attributions (§47.3 / `OPEN-OWN-100`).
//! - Each report cites an existing `BD-550` `RightsRecord` under `data/chemreg/rights/` whose
//!   BLAKE3 `id` and granted purposes match, and its exact `seal_digest` is recorded in
//!   `data/chemreg/source-register.toml`.
//! - Domain invariants: Palle `nu_e` (`V_e`) is `IndirectUnderModel` while `E_prime` and
//!   `sol_fraction` are `IndependentEndpoint`; Serrano's `root_source_work_id` names the doctoral
//!   thesis (distinct from the article DOI); Vevere never holds a `PASS` verdict for J-A cooling
//!   duty validation (`ja_cooling_duty_validation`).
//! - `G-DATA-95` counting arm: no lead has `counted_for_gate > 0`, `counted_for_mvc > 0`, or
//!   `counted_clusters > 0` without a sealed `PASS` verdict for that exact named `use_id`.
//! - `G-DATA-95` dependence arm: formulations in one article / sharing a `root_source_work_id`
//!   count as at most 1 dependence cluster (e.g., Palle's 4 NCO/OH films = 1 group, never 4).
//! - `BD-561.06` gap routing: every `FAIL` verdict's `missing_gaps` IDs appear in
//!   `open_own_06_gaps.toml` citing that report's exact `seal_digest`.
//! - `BD-561.05` author data-availability requests: every lead has a `corresponding_author` entry
//!   in `requests.toml` (`QUEUED` with empty `sent_on`, or `SENT`/`RECEIVED`/`DECLINED` with a
//!   valid ISO date `sent_on`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::check_corpus_licenses::check09_10_hooks::ParsedRightsRecord;
use crate::check_corpus_licenses::corpus::parse_b3;
use crate::journey::b3;
use crate::journey::run_log::RunLine;
use crate::registry_toml::{TomlValue, parse_toml};

pub const REPORT_SCHEMA: &str = "fchem.lead-eligibility.v1";
pub const CENSUS_SCHEMA: &str = "fchem.lead-census.v1";
pub const GAPS_SCHEMA: &str = "fchem.open-own-06-gaps.v1";
pub const REQUESTS_SCHEMA: &str = "fchem.lead-data-requests.v1";

pub const REQUIRED_LEADS: [&str; 3] = ["palle-2023", "serrano-2021", "vevere-2025"];
/// Exact owner disposition recorded for the held BD-561 data-availability requests (`f014b189`).
pub const BD561_HOLD_DISPOSITION_ADR: &str = "ADR-129";

const USAGE: &str = "Usage: cargo xtask check-leads [--workspace-root PATH] [--verify-sent] [--log PATH] [--json] [-h|--help]\n\
  --workspace-root PATH  workspace root containing data/chemreg/leads (default: repo root)\n\
  --verify-sent          refuse exit 0 while any required lead remains QUEUED without owner disposition ADR-129 (BD-561.09, fc-bd-001-f7i4b)\n\
  --log PATH             write §56.0 non-journey JSON lines for G-DATA-95 arms\n\
  --json                 emit a single JSON verdict document on stdout\n";

/// One check finding emitted by `check-leads`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadFinding {
    pub arm: String,
    pub rule: String,
    pub lead_id: String,
    pub subject: String,
    pub detail: String,
}

impl LeadFinding {
    fn new(
        arm: impl Into<String>,
        rule: impl Into<String>,
        lead_id: impl Into<String>,
        subject: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            arm: arm.into(),
            rule: rule.into(),
            lead_id: lead_id.into(),
            subject: subject.into(),
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservableRow {
    pub name: String,
    pub symbol: String,
    pub target_class: String,
    pub operator: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerdictRow {
    pub use_id: String,
    pub description: String,
    pub verdict: String,
    pub rationale: String,
    pub missing_gaps: Vec<String>,
}

/// Parsed sealed §34.8 eligibility report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadReport {
    pub file: String,
    pub seal_digest: String,
    pub lead_id: String,
    pub revision: i64,
    pub supersedes: String,
    pub sealed_on: String,
    pub doi: String,
    pub rights_source_id: String,
    pub rights_record_id: String,
    pub rights_purposes: Vec<String>,
    pub root_source_work_id: String,
    pub dependence_group_id: String,
    pub reported_formulations: Vec<String>,
    pub independent_cluster_count: i64,
    pub observables: Vec<ObservableRow>,
    pub verdicts: Vec<VerdictRow>,
}

/// Summary report returned by [`evaluate_workspace`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadsCheckReport {
    pub reports_checked: usize,
    pub census_rows: usize,
    pub gaps_checked: usize,
    pub requests_checked: usize,
    pub input_digests: BTreeMap<String, String>,
    pub findings: Vec<LeadFinding>,
}

impl LeadsCheckReport {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn arm_ok(&self, arm: &str) -> bool {
        self.findings.iter().all(|f| f.arm != arm)
    }

    /// Render §56.0 non-journey JSON lines (`bead = "BD-561.07"`, `journey = null`).
    pub fn log_lines(&self, started: Instant, direction: &str) -> Result<Vec<String>, String> {
        if !matches!(direction, "honest" | "planted") {
            return Err(format!("invalid G-DATA-95 direction `{direction}` (expected `honest` or `planted`)"));
        }
        let mut lines = Vec::new();
        for arm in ["counting", "dependence", "completeness"] {
            let ok = self.arm_ok(arm);
            let outcome = if direction == "planted" {
                if ok { "FAIL" } else { "PASS" }
            } else if ok {
                "PASS"
            } else {
                "FAIL"
            };
            let mut rl = RunLine::check("BD-561.07", format!("g-data-95/{arm}/{direction}"), started)
                .outcome(outcome);
            for (k, v) in &self.input_digests {
                rl = rl.input(k, v.clone());
            }
            lines.push(rl.render()?);
        }
        Ok(lines)
    }

    #[must_use]
    pub fn render_text(&self) -> String {
        let status = if self.is_ok() { "PASS" } else { "FAIL" };
        let mut out = format!(
            "{status} check-leads (G-DATA-95): reports={}, census_rows={}, gaps={}, requests={}, findings={}\n",
            self.reports_checked,
            self.census_rows,
            self.gaps_checked,
            self.requests_checked,
            self.findings.len()
        );
        for f in &self.findings {
            out.push_str(&format!(
                "  FAIL [g-data-95/{}/{}] lead={} subject={}: {}\n",
                f.arm, f.rule, f.lead_id, f.subject, f.detail
            ));
        }
        out
    }

    #[must_use]
    pub fn render_json(&self) -> String {
        let items: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"arm\":{},\"rule\":{},\"lead_id\":{},\"subject\":{},\"detail\":{}}}",
                    jq(&f.arm),
                    jq(&f.rule),
                    jq(&f.lead_id),
                    jq(&f.subject),
                    jq(&f.detail)
                )
            })
            .collect();
        format!(
            "{{\"gate\":\"G-DATA-95\",\"verdict\":{},\"reports_checked\":{},\"census_rows\":{},\"gaps_checked\":{},\"requests_checked\":{},\"findings\":[{}]}}",
            jq(if self.is_ok() { "PASS" } else { "FAIL" }),
            self.reports_checked,
            self.census_rows,
            self.gaps_checked,
            self.requests_checked,
            items.join(",")
        )
    }
}

fn jq(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn is_valid_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<u16>(),
        parts[1].parse::<u8>(),
        parts[2].parse::<u8>(),
    ) else {
        return false;
    };
    let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1900..=9999).contains(&y) && d >= 1 && d <= max_d
}

/// Recompute the seal digest of a report whose first line is `seal_digest = "b3:<64hex>"`.
pub fn recompute_report_seal(raw: &str) -> Result<(String, String), String> {
    let (first_line, body) = raw
        .split_once('\n')
        .ok_or_else(|| "report must have seal_digest on line 1 followed by newline".to_owned())?;
    let declared = first_line
        .trim_end_matches('\r')
        .strip_prefix("seal_digest = \"")
        .and_then(|s| s.strip_suffix('"'))
        .ok_or_else(|| "line 1 must be `seal_digest = \"b3:<64hex>\"`".to_owned())?;
    if parse_b3(declared).is_none() {
        return Err(format!("invalid seal_digest `{declared}`"));
    }
    let actual = format!("b3:{}", b3::hex(&b3::hash(body.as_bytes())));
    Ok((declared.to_owned(), actual))
}

/// Pure function computing the maximum allowed independent clusters for one `use_id` given
/// `(lead_id, root_source_work_id, passed_for_use)` tuples (de-duplicated by `root_source_work_id`).
#[must_use]
pub fn max_allowed_clusters<'a, I>(rows: I) -> usize
where
    I: IntoIterator<Item = (&'a str, &'a str, bool)>,
{
    let mut roots: BTreeSet<&'a str> = BTreeSet::new();
    for (_lead, root_work, passed) in rows {
        if passed && !root_work.trim().is_empty() {
            roots.insert(root_work);
        }
    }
    roots.len()
}

fn str_val<'a>(t: &'a BTreeMap<String, TomlValue>, k: &str) -> Option<&'a str> {
    t.get(k).and_then(TomlValue::as_str)
}

fn int_val(t: &BTreeMap<String, TomlValue>, k: &str) -> Option<i64> {
    match t.get(k) {
        Some(TomlValue::Integer(n)) => Some(*n),
        _ => None,
    }
}

fn str_arr(t: &BTreeMap<String, TomlValue>, k: &str) -> Option<Vec<String>> {
    let arr = t.get(k)?.as_array()?;
    let mut out = Vec::with_capacity(arr.len());
    for v in arr {
        out.push(v.as_str()?.to_owned());
    }
    Some(out)
}

fn parse_report(file: &str, raw: &str, findings: &mut Vec<LeadFinding>) -> Option<LeadReport> {
    let (declared, actual) = match recompute_report_seal(raw) {
        Ok(pair) => pair,
        Err(e) => {
            findings.push(LeadFinding::new("completeness", "bad-seal-header", file, file, e));
            return None;
        }
    };
    let doc = match parse_toml(raw) {
        Ok(d) => d,
        Err(e) => {
            findings.push(LeadFinding::new("completeness", "toml-parse", file, file, e.to_string()));
            return None;
        }
    };
    let lead_id = str_val(&doc, "lead_id").unwrap_or(file).to_owned();
    if declared != actual {
        findings.push(LeadFinding::new(
            "completeness",
            "seal-mismatch",
            &lead_id,
            file,
            format!("declared seal_digest {declared} != recomputed {actual} (in-place edit forbidden; create .v<N+1>.toml)"),
        ));
    }
    if str_val(&doc, "schema") != Some(REPORT_SCHEMA) {
        findings.push(LeadFinding::new(
            "completeness",
            "wrong-schema",
            &lead_id,
            file,
            format!("expected schema `{REPORT_SCHEMA}`"),
        ));
    }
    let revision = int_val(&doc, "revision").unwrap_or(0);
    if revision < 1 {
        findings.push(LeadFinding::new("completeness", "bad-revision", &lead_id, file, "revision must be >= 1"));
    } else if file != format!("{lead_id}.v{revision}.toml") {
        findings.push(LeadFinding::new(
            "completeness",
            "filename-mismatch",
            &lead_id,
            file,
            format!("report file `{file}` must match `<lead_id>.v<revision>.toml` (`{lead_id}.v{revision}.toml`)"),
        ));
    }
    let supersedes = str_val(&doc, "supersedes").unwrap_or("").to_owned();
    if revision == 1 && !supersedes.is_empty() {
        findings.push(LeadFinding::new("completeness", "bad-supersedes", &lead_id, file, "revision 1 must have empty supersedes"));
    } else if revision > 1 && parse_b3(&supersedes).is_none() {
        findings.push(LeadFinding::new("completeness", "bad-supersedes", &lead_id, file, format!("revision {revision} must cite prior seal_digest in supersedes (R7)")));
    }
    let sealed_on = str_val(&doc, "sealed_on").unwrap_or("").to_owned();
    if !is_valid_iso_date(&sealed_on) {
        findings.push(LeadFinding::new("completeness", "bad-date", &lead_id, file, format!("invalid sealed_on `{sealed_on}`")));
    }
    // Check two distinct recorded curators (§47.3 / OPEN-OWN-100).
    let signers = str_arr(&doc, "signed_by").unwrap_or_default();
    let distinct_signers: BTreeSet<&str> = signers.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if signers.len() != 2 || distinct_signers.len() != 2 {
        findings.push(LeadFinding::new(
            "completeness",
            "curator-attribution",
            &lead_id,
            file,
            "signed_by must list two distinct non-blank curators (§47.3)",
        ));
    }
    // All mandatory §34.8 non-empty scalar string fields.
    for key in [
        "lead_id",
        "title",
        "doi",
        "url",
        "source_citation",
        "source_citation_blake3",
        "flagship",
        "material_family",
        "recipe_completeness",
        "process_and_history",
        "specimen_and_units",
        "measurement_operator",
        "uncertainty_components",
        "raw_data_availability",
        "rights_source_id",
        "rights_record_id",
        "root_source_work_id",
        "dependence_group_id",
        "shared_lineage",
        "missing_assays_or_metadata",
    ] {
        if str_val(&doc, key).is_none_or(|s| s.trim().is_empty()) {
            findings.push(LeadFinding::new(
                "completeness",
                "empty-required-field",
                &lead_id,
                format!("{file}:{key}"),
                format!("mandatory §34.8 field `{key}` is missing or blank"),
            ));
        }
    }
    if let Some(cb3) = str_val(&doc, "source_citation_blake3")
        && parse_b3(cb3).is_none()
    {
        findings.push(LeadFinding::new(
            "completeness",
            "bad-citation-digest",
            &lead_id,
            file,
            format!("source_citation_blake3 `{cb3}` is not b3:<64hex>"),
        ));
    }
    let rights_purposes = str_arr(&doc, "rights_purposes").unwrap_or_default();
    let distinct_rp: BTreeSet<&str> = rights_purposes.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if rights_purposes.is_empty() || distinct_rp.len() != rights_purposes.len() {
        findings.push(LeadFinding::new(
            "completeness",
            "empty-required-field",
            &lead_id,
            format!("{file}:rights_purposes"),
            "rights_purposes must list distinct non-blank granted purposes from BD-550 RightsRecord",
        ));
    }
    let reported_formulations = str_arr(&doc, "reported_formulations").unwrap_or_default();
    let distinct_rf: BTreeSet<&str> = reported_formulations.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if reported_formulations.is_empty() || distinct_rf.len() != reported_formulations.len() {
        findings.push(LeadFinding::new(
            "completeness",
            "empty-required-field",
            &lead_id,
            format!("{file}:reported_formulations"),
            "reported_formulations must list distinct non-blank formulation units",
        ));
    }
    let independent_cluster_count = int_val(&doc, "independent_cluster_count").unwrap_or(0);
    if independent_cluster_count != 1 {
        findings.push(LeadFinding::new(
            "dependence",
            "single-work-cluster-count",
            &lead_id,
            file,
            format!("one article/work forms 1 dependence group (§30.9), found independent_cluster_count={independent_cluster_count}"),
        ));
    }
    let mut observables = Vec::new();
    let mut seen_obs = BTreeSet::new();
    if let Some(arr) = doc.get("observable").and_then(TomlValue::as_array) {
        for item in arr {
            let Some(t) = item.as_table() else {
                findings.push(LeadFinding::new("completeness", "bad-observable", &lead_id, file, "[[observable]] must be a table"));
                continue;
            };
            let name = str_val(t, "name").unwrap_or("").to_owned();
            let symbol = str_val(t, "symbol").unwrap_or("").to_owned();
            let tc = str_val(t, "target_class").unwrap_or("").to_owned();
            let op = str_val(t, "operator").unwrap_or("").to_owned();
            if name.trim().is_empty() || op.trim().is_empty() || !matches!(tc.as_str(), "IndependentEndpoint" | "IndirectUnderModel") {
                findings.push(LeadFinding::new(
                    "completeness",
                    "bad-observable",
                    &lead_id,
                    format!("{file}:observable:{name}"),
                    format!("observable must have non-blank name/operator and target_class IndependentEndpoint|IndirectUnderModel (got `{tc}`)"),
                ));
            } else if !seen_obs.insert(name.clone()) {
                findings.push(LeadFinding::new(
                    "completeness",
                    "duplicate-observable",
                    &lead_id,
                    format!("{file}:observable:{name}"),
                    format!("duplicate [[observable]] name `{name}`"),
                ));
            }
            observables.push(ObservableRow { name, symbol, target_class: tc, operator: op });
        }
    }
    if observables.is_empty() {
        findings.push(LeadFinding::new("completeness", "missing-observables", &lead_id, file, "at least one [[observable]] row is required"));
    }
    let mut verdicts = Vec::new();
    let mut seen_uses = BTreeSet::new();
    if let Some(arr) = doc.get("verdict").and_then(TomlValue::as_array) {
        for item in arr {
            let Some(t) = item.as_table() else {
                findings.push(LeadFinding::new("completeness", "bad-verdict", &lead_id, file, "[[verdict]] must be a table"));
                continue;
            };
            let use_id = str_val(t, "use_id").unwrap_or("").to_owned();
            let description = str_val(t, "description").unwrap_or("").to_owned();
            let verdict = str_val(t, "verdict").unwrap_or("").to_owned();
            let rationale = str_val(t, "rationale").unwrap_or("").to_owned();
            let missing_gaps = match str_arr(t, "missing_gaps") {
                Some(v) => v,
                None => {
                    findings.push(LeadFinding::new("completeness", "bad-missing-gaps", &lead_id, format!("{file}:verdict:{use_id}"), "missing_gaps must be an array of strings"));
                    Vec::new()
                }
            };
            if missing_gaps.iter().any(|g| g.trim().is_empty()) {
                findings.push(LeadFinding::new("completeness", "bad-missing-gaps", &lead_id, format!("{file}:verdict:{use_id}"), "missing_gaps must not contain blank IDs"));
            }
            if verdict == "PASS" && !missing_gaps.is_empty() {
                findings.push(LeadFinding::new("completeness", "pass-with-gaps", &lead_id, format!("{file}:verdict:{use_id}"), "PASS verdict cannot carry unresolved missing_gaps"));
            }
            if use_id.trim().is_empty() || !seen_uses.insert(use_id.clone()) {
                findings.push(LeadFinding::new("completeness", "bad-verdict-use", &lead_id, file, format!("blank or duplicate use_id `{use_id}`")));
            }
            if description.trim().is_empty() || rationale.trim().is_empty() || !matches!(verdict.as_str(), "PASS" | "FAIL") {
                findings.push(LeadFinding::new(
                    "completeness",
                    "bad-verdict",
                    &lead_id,
                    format!("{file}:verdict:{use_id}"),
                    format!("verdict must be PASS|FAIL with non-blank description/rationale (got `{verdict}`)"),
                ));
            }
            if verdict == "FAIL" && missing_gaps.is_empty() {
                findings.push(LeadFinding::new(
                    "completeness",
                    "fail-missing-gaps",
                    &lead_id,
                    format!("{file}:verdict:{use_id}"),
                    "every FAIL verdict must list at least one missing_gaps ID for OPEN-OWN-06",
                ));
            }
            verdicts.push(VerdictRow { use_id, description, verdict, rationale, missing_gaps });
        }
    }
    if verdicts.is_empty() {
        findings.push(LeadFinding::new("completeness", "missing-verdicts", &lead_id, file, "at least one [[verdict]] per intended use is required"));
    }
    Some(LeadReport {
        file: file.to_owned(),
        seal_digest: declared,
        lead_id,
        revision,
        supersedes,
        sealed_on,
        doi: str_val(&doc, "doi").unwrap_or("").to_owned(),
        rights_source_id: str_val(&doc, "rights_source_id").unwrap_or("").to_owned(),
        rights_record_id: str_val(&doc, "rights_record_id").unwrap_or("").to_owned(),
        rights_purposes,
        root_source_work_id: str_val(&doc, "root_source_work_id").unwrap_or("").to_owned(),
        dependence_group_id: str_val(&doc, "dependence_group_id").unwrap_or("").to_owned(),
        reported_formulations,
        independent_cluster_count,
        observables,
        verdicts,
    })
}

/// Evaluate `data/chemreg/leads/`, `data/chemreg/rights/`, and `data/chemreg/source-register.toml`
/// under `root` against `BD-561` / `G-DATA-95`.
pub fn evaluate_workspace(root: &Path) -> Result<LeadsCheckReport, String> {
    evaluate_workspace_with_options(root, false)
}

/// Evaluate `data/chemreg/leads/`, optionally refusing `QUEUED` author requests lacking an owner `ADR-*` disposition (`BD-561.09`).
pub fn evaluate_workspace_with_options(root: &Path, verify_sent: bool) -> Result<LeadsCheckReport, String> {
    let leads_dir = root.join("data/chemreg/leads");
    if !std::fs::symlink_metadata(&leads_dir).is_ok_and(|m| m.is_dir()) {
        return Err(format!("missing leads directory `{}`", leads_dir.display()));
    }
    let mut findings = Vec::new();
    let mut input_digests = BTreeMap::new();

    // Load SCHEMA.md presence check (reject symlinks / non-regular files).
    let schema_path = leads_dir.join("SCHEMA.md");
    match std::fs::symlink_metadata(&schema_path) {
        Ok(md) if md.file_type().is_symlink() || !md.is_file() => {
            findings.push(LeadFinding::new(
                "completeness",
                "symlink-report",
                "*",
                "SCHEMA.md",
                "SCHEMA.md must be a regular file, not a symlink",
            ));
        }
        Ok(_) => match std::fs::read(&schema_path) {
            Ok(bytes) if !bytes.is_empty() => {
                input_digests.insert("leads_schema".to_owned(), format!("b3:{}", b3::hex(&b3::hash(&bytes))));
            }
            _ => findings.push(LeadFinding::new("completeness", "missing-schema-doc", "*", "SCHEMA.md", "data/chemreg/leads/SCHEMA.md missing or empty")),
        },
        Err(_) => findings.push(LeadFinding::new("completeness", "missing-schema-doc", "*", "SCHEMA.md", "data/chemreg/leads/SCHEMA.md missing or empty")),
    }

    // Load source-register.toml for digest citation cross-check (reject symlinks).
    let reg_path = root.join("data/chemreg/source-register.toml");
    let reg_md = std::fs::symlink_metadata(&reg_path)
        .map_err(|e| format!("stat `{}`: {e}", reg_path.display()))?;
    if !reg_md.is_file() {
        return Err(format!("`{}` must be a regular file (symlinks rejected)", reg_path.display()));
    }
    let reg_raw = std::fs::read_to_string(&reg_path)
        .map_err(|e| format!("read `{}`: {e}", reg_path.display()))?;
    input_digests.insert("source_register".to_owned(), format!("b3:{}", b3::hex(&b3::hash(reg_raw.as_bytes()))));
    let reg_doc = parse_toml(&reg_raw).map_err(|e| format!("parse source-register.toml: {e}"))?;
    let mut register_notes: BTreeMap<String, String> = BTreeMap::new();
    if let Some(arr) = reg_doc.get("source").and_then(TomlValue::as_array) {
        for item in arr {
            if let Some(t) = item.as_table()
                && let Some(id) = str_val(t, "id")
                && register_notes
                    .insert(id.to_owned(), str_val(t, "notes").unwrap_or("").to_owned())
                    .is_some()
            {
                findings.push(LeadFinding::new(
                    "completeness",
                    "duplicate-register-id",
                    id,
                    "source-register.toml",
                    format!("duplicate [[source]] id `{id}`"),
                ));
            }
        }
    }
    // Load optional KILL-DATA-90 freeze-latch so frozen lead RightsRecords are flagged.
    let mut frozen_sources = BTreeSet::new();
    let latch_path = root.join("data/chemreg/rights/freeze-latch.toml");
    if let Ok(md) = std::fs::symlink_metadata(&latch_path) {
        if md.file_type().is_symlink() {
            findings.push(LeadFinding::new(
                "completeness",
                "symlink-report",
                "*",
                "freeze-latch.toml",
                "freeze-latch.toml must be a regular file, not a symlink",
            ));
        } else if md.is_file() {
            let lraw = std::fs::read_to_string(&latch_path)
                .map_err(|e| format!("read `{}`: {e}", latch_path.display()))?;
            let ldoc = parse_toml(&lraw).map_err(|e| format!("parse freeze-latch.toml: {e}"))?;
            if let Some(arr) = ldoc.get("freeze").and_then(TomlValue::as_array) {
                for item in arr {
                    if let Some(sid) = item.as_table().and_then(|t| str_val(t, "source_id")) {
                        frozen_sources.insert(sid.to_owned());
                    }
                }
            }
        }
    }

    // Discover latest revision of every `<lead>.v<N>.toml` report.
    let mut entries = Vec::new();
    for e in std::fs::read_dir(&leads_dir).map_err(|e| format!("read_dir `{}`: {e}", leads_dir.display()))? {
        entries.push(e.map_err(|e| format!("entry: {e}"))?.path());
    }
    entries.sort();

    let mut all_reports_list: Vec<LeadReport> = Vec::new();
    let mut latest_reports: BTreeMap<String, LeadReport> = BTreeMap::new();
    let mut reports_checked = 0usize;
    for p in entries {
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else { continue };
        if !name.ends_with(".toml") || matches!(name, "census.toml" | "open_own_06_gaps.toml" | "requests.toml") {
            continue;
        }
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
            findings.push(LeadFinding::new("completeness", "symlink-report", name, name, "symlinks are forbidden under data/chemreg/leads/"));
            continue;
        }
        let raw = std::fs::read_to_string(&p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
        input_digests.insert(format!("report_{name}"), format!("b3:{}", b3::hex(&b3::hash(raw.as_bytes()))));
        reports_checked += 1;
        if let Some(rep) = parse_report(name, &raw, &mut findings) {
            all_reports_list.push(rep.clone());
            match latest_reports.get(&rep.lead_id) {
                Some(prev) if prev.revision == rep.revision => {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "duplicate-revision",
                        &rep.lead_id,
                        name,
                        format!("duplicate revision {} for lead `{}`", rep.revision, rep.lead_id),
                    ));
                }
                Some(prev) if prev.revision > rep.revision => {}
                _ => {
                    latest_reports.insert(rep.lead_id.clone(), rep);
                }
            }
        }
    }
    for rep in &all_reports_list {
        if rep.revision > 1
            && !rep.supersedes.is_empty()
            && !all_reports_list.iter().any(|p| {
                p.lead_id == rep.lead_id
                    && p.revision < rep.revision
                    && p.seal_digest == rep.supersedes
            })
        {
            findings.push(LeadFinding::new(
                "completeness",
                "missing-superseded-revision",
                &rep.lead_id,
                &rep.file,
                format!("revision {} supersedes {} which is not retained as an earlier revision on disk (R7)", rep.revision, rep.supersedes),
            ));
        }
    }

    // Verify all 3 Part VII leads exist, match BD-550 RightsRecords, register digests, and domain rules.
    for req_id in REQUIRED_LEADS {
        if !latest_reports.contains_key(req_id) {
            findings.push(LeadFinding::new(
                "completeness",
                "missing-lead-report",
                req_id,
                format!("data/chemreg/leads/{req_id}.v1.toml"),
                format!("required Part VII lead `{req_id}` has no sealed eligibility report (§34.8)"),
            ));
        }
    }
    for rep in latest_reports.values() {
        // Cross-check BD-550 RightsRecord on disk (reject path traversal in rights_source_id).
        let safe_rr = !rep.rights_source_id.is_empty()
            && !rep.rights_source_id.starts_with('.')
            && !rep.rights_source_id.contains('/')
            && !rep.rights_source_id.contains('\\')
            && !rep.rights_source_id.contains("..");
        let rr_path = root.join(format!("data/chemreg/rights/{}.toml", rep.rights_source_id));
        if !safe_rr {
            findings.push(LeadFinding::new(
                "completeness",
                "unsafe-rights-source-id",
                &rep.lead_id,
                &rep.file,
                format!("rights_source_id `{}` contains forbidden path characters", rep.rights_source_id),
            ));
        } else if std::fs::symlink_metadata(&rr_path).is_ok_and(|m| m.file_type().is_symlink() || !m.is_file()) {
            findings.push(LeadFinding::new(
                "completeness",
                "symlink-report",
                &rep.lead_id,
                &rep.rights_source_id,
                format!("RightsRecord `{}` must be a regular file, not a symlink", rr_path.display()),
            ));
        } else {
        match std::fs::read_to_string(&rr_path)
            .map_err(|e| e.to_string())
            .and_then(|raw| ParsedRightsRecord::parse_toml(&raw))
        {
            Ok(rr) => {
                if rr.subject_id != rep.rights_source_id || rr.id != rep.rights_record_id {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "rights-id-mismatch",
                        &rep.lead_id,
                        &rep.file,
                        format!("cited ({}, {}) != disk ({}, {})", rep.rights_source_id, rep.rights_record_id, rr.subject_id, rr.id),
                    ));
                }
                if frozen_sources.contains(&rr.subject_id) || frozen_sources.contains(&rr.id) {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "frozen-rights-record",
                        &rep.lead_id,
                        &rep.rights_source_id,
                        "lead RightsRecord is frozen under KILL-DATA-90",
                    ));
                }
                if rr.basis_kind == "unknown" {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "unknown-rights-basis",
                        &rep.lead_id,
                        &rep.rights_source_id,
                        "lead cannot cite RightsBasis::Unknown with claimed rights_purposes (PD-446)",
                    ));
                }
                let granted: BTreeSet<&str> = rr.grants.iter().filter(|g| g.allowed).map(|g| g.purpose.as_str()).collect();
                for p in &rep.rights_purposes {
                    if !granted.contains(p.as_str()) {
                        findings.push(LeadFinding::new(
                            "completeness",
                            "rights-purpose-ungranted",
                            &rep.lead_id,
                            &rep.file,
                            format!("report claims purpose `{p}` not granted in {}", rep.rights_source_id),
                        ));
                    }
                }
            }
            Err(e) => findings.push(LeadFinding::new(
                "completeness",
                "missing-rights-record",
                &rep.lead_id,
                &rep.rights_source_id,
                format!("cannot load BD-550 RightsRecord `{}`: {e}", rr_path.display()),
            )),
        }
        }
        // Cross-check seal_digest recorded in source-register.toml.
        match register_notes.get(&rep.rights_source_id) {
            Some(notes) if notes.contains(&rep.seal_digest) => {}
            Some(_) => findings.push(LeadFinding::new(
                "completeness",
                "register-seal-missing",
                &rep.lead_id,
                &rep.rights_source_id,
                format!("source-register.toml entry `{}` does not record seal_digest {}", rep.rights_source_id, rep.seal_digest),
            )),
            None => findings.push(LeadFinding::new(
                "completeness",
                "register-entry-missing",
                &rep.lead_id,
                &rep.rights_source_id,
                format!("source-register.toml missing [[source]] id `{}`", rep.rights_source_id),
            )),
        }
        // Lead-specific §34.8 domain invariants.
        if rep.lead_id == "palle-2023" {
            let check_obs = |name: &str, want: &str, f: &mut Vec<LeadFinding>| {
                match rep.observables.iter().find(|o| o.name == name) {
                    Some(o) if o.target_class == want => {}
                    Some(o) => f.push(LeadFinding::new(
                        "completeness",
                        "palle-target-class",
                        "palle-2023",
                        format!("observable:{name}"),
                        format!("Palle `{name}` MUST be `{want}` (§34.7, BD-561.02), got `{}`", o.target_class),
                    )),
                    None => f.push(LeadFinding::new(
                        "completeness",
                        "palle-target-class",
                        "palle-2023",
                        format!("observable:{name}"),
                        format!("Palle report missing observable `{name}` ({want})"),
                    )),
                }
            };
            check_obs("nu_e", "IndirectUnderModel", &mut findings);
            check_obs("E_prime", "IndependentEndpoint", &mut findings);
            check_obs("sol_fraction", "IndependentEndpoint", &mut findings);
            if rep.reported_formulations.len() != 4 {
                findings.push(LeadFinding::new(
                    "dependence",
                    "palle-four-films",
                    "palle-2023",
                    &rep.file,
                    format!("Palle 2023 reports 4 NCO/OH formulations, found {}", rep.reported_formulations.len()),
                ));
            }
        }
        if rep.lead_id == "serrano-2021" {
            let r = rep.root_source_work_id.to_ascii_lowercase();
            if !r.contains("thesis") || r.contains(&rep.doi.to_ascii_lowercase()) {
                findings.push(LeadFinding::new(
                    "dependence",
                    "serrano-thesis-root",
                    "serrano-2021",
                    &rep.file,
                    format!("Serrano 2021 root_source_work_id MUST name the doctoral thesis, not the article DOI (got `{}`)", rep.root_source_work_id),
                ));
            }
        }
        if rep.lead_id == "vevere-2025"
            && rep.verdicts.iter().any(|v| v.use_id == "ja_cooling_duty_validation" && v.verdict == "PASS")
        {
            findings.push(LeadFinding::new(
                "completeness",
                "vevere-cooling-duty-scope",
                "vevere-2025",
                &rep.file,
                "Vevere 2025 (cryogenic rigid foam) cannot PASS as validation of J-A cooling duty (§34.8)",
            ));
        }
    }

    // Check census.toml (G-DATA-95 counting & dependence arms); do not read through a symlink.
    let census_path = leads_dir.join("census.toml");
    let mut census_rows = 0usize;
    let census_is_bad = match std::fs::symlink_metadata(&census_path) {
        Ok(md) if md.file_type().is_symlink() || !md.is_file() => {
            findings.push(LeadFinding::new("completeness", "symlink-report", "*", "census.toml", "symlinks are forbidden under data/chemreg/leads/"));
            true
        }
        Ok(_) => false,
        Err(e) => return Err(format!("stat `{}`: {e}", census_path.display())),
    };
    if !census_is_bad {
    let census_raw = std::fs::read_to_string(&census_path)
        .map_err(|e| format!("read `{}`: {e}", census_path.display()))?;
    input_digests.insert("census".to_owned(), format!("b3:{}", b3::hex(&b3::hash(census_raw.as_bytes()))));
    let census_doc = parse_toml(&census_raw).map_err(|e| format!("parse census.toml: {e}"))?;
    if str_val(&census_doc, "schema") != Some(CENSUS_SCHEMA) {
        findings.push(LeadFinding::new("counting", "wrong-schema", "*", "census.toml", format!("expected schema `{CENSUS_SCHEMA}`")));
    }
    if !str_val(&census_doc, "recorded_on").is_some_and(is_valid_iso_date) {
        findings.push(LeadFinding::new("completeness", "bad-date", "*", "census.toml", "census.toml requires valid YYYY-MM-DD recorded_on"));
    }
    let mut seen_census_pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut root_gate_sums: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut root_mvc_sums: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut root_cluster_sums: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut root_max_sums: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut dg_max_sums: BTreeMap<(String, String), i64> = BTreeMap::new();
    if let Some(arr) = census_doc.get("entry").and_then(TomlValue::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            census_rows += 1;
            let row_label = format!("census.toml:entry[{idx}]");
            let Some(t) = item.as_table() else {
                findings.push(LeadFinding::new("counting", "bad-census-row", "*", &row_label, "[[entry]] must be a table"));
                continue;
            };
            let lead_id = str_val(t, "lead_id").unwrap_or("").to_owned();
            let report_file = str_val(t, "report_file").unwrap_or("");
            let use_id = str_val(t, "use_id").unwrap_or("").to_owned();
            let report_seal = str_val(t, "report_seal").unwrap_or("");
            let root_work = str_val(t, "root_source_work_id").unwrap_or("").to_owned();
            let dep_group = str_val(t, "dependence_group_id").unwrap_or("").to_owned();
            let forms_rep = int_val(t, "formulations_reported").unwrap_or(-1);
            let max_indep = int_val(t, "max_independent_sources").unwrap_or(-1);
            let c_gate = int_val(t, "counted_for_gate").unwrap_or(-1);
            let c_mvc = int_val(t, "counted_for_mvc").unwrap_or(-1);
            let c_clust = int_val(t, "counted_clusters").unwrap_or(-1);
            if !seen_census_pairs.insert((lead_id.clone(), use_id.clone())) {
                findings.push(LeadFinding::new("counting", "duplicate-census-row", &lead_id, &row_label, format!("duplicate census entry for ({lead_id}, {use_id})")));
            }
            if c_gate < 0 || c_mvc < 0 || c_clust < 0 || max_indep < 1 || forms_rep < 1 {
                findings.push(LeadFinding::new("counting", "negative-count", &lead_id, &row_label, "counts must be >= 0 and max_independent_sources/formulations_reported >= 1"));
                continue;
            }
            if max_indep > 1 {
                findings.push(LeadFinding::new(
                    "dependence",
                    "formulations-counted-independent",
                    &lead_id,
                    &row_label,
                    format!("formulations from one work share 1 dependence group (§30.9), found max_independent_sources={max_indep}"),
                ));
            }
            if c_gate > 1 || c_mvc > 1 || c_clust > 1 {
                findings.push(LeadFinding::new(
                    "dependence",
                    "cluster-exceeds-one",
                    &lead_id,
                    &row_label,
                    format!("one article cannot contribute >1 source/cluster (gate={c_gate}, mvc={c_mvc}, clusters={c_clust})"),
                ));
            }
            let add_sat = |m: &mut BTreeMap<(String, String), i64>, k: (String, String), v: i64| {
                let e = m.entry(k).or_insert(0);
                *e = e.saturating_add(v);
            };
            add_sat(&mut root_gate_sums, (use_id.clone(), root_work.clone()), c_gate);
            add_sat(&mut root_mvc_sums, (use_id.clone(), root_work.clone()), c_mvc);
            add_sat(&mut root_cluster_sums, (use_id.clone(), root_work.clone()), c_clust);
            add_sat(&mut root_max_sums, (use_id.clone(), root_work.clone()), max_indep);
            add_sat(&mut dg_max_sums, (use_id.clone(), dep_group.clone()), max_indep);

            let Some(rep) = latest_reports.get(&lead_id) else {
                if c_gate > 0 || c_mvc > 0 || c_clust > 0 {
                    findings.push(LeadFinding::new(
                        "counting",
                        "counted-without-report",
                        &lead_id,
                        &row_label,
                        format!("lead `{lead_id}` counted without a sealed eligibility report (gate={c_gate}, mvc={c_mvc}, clusters={c_clust})"),
                    ));
                } else {
                    findings.push(LeadFinding::new("completeness", "unknown-lead-in-census", &lead_id, &row_label, "no sealed report for census row"));
                }
                continue;
            };
            if report_file != rep.file {
                findings.push(LeadFinding::new("completeness", "census-report-file-mismatch", &lead_id, &row_label, format!("census report_file `{report_file}` != `{}`", rep.file)));
            }
            if report_seal != rep.seal_digest {
                findings.push(LeadFinding::new(
                    "counting",
                    "stale-report-seal",
                    &lead_id,
                    &row_label,
                    format!("census report_seal `{report_seal}` != sealed report `{}`", rep.seal_digest),
                ));
            }
            if root_work != rep.root_source_work_id || dep_group != rep.dependence_group_id {
                findings.push(LeadFinding::new(
                    "dependence",
                    "root-work-mismatch",
                    &lead_id,
                    &row_label,
                    format!("census lineage ({root_work}, {dep_group}) != report ({}, {})", rep.root_source_work_id, rep.dependence_group_id),
                ));
            }
            if forms_rep != rep.reported_formulations.len() as i64 {
                findings.push(LeadFinding::new(
                    "dependence",
                    "formulations-count-mismatch",
                    &lead_id,
                    &row_label,
                    format!("census formulations_reported={forms_rep} != report {}", rep.reported_formulations.len()),
                ));
            }
            let verdict = rep.verdicts.iter().find(|v| v.use_id == use_id).map(|v| v.verdict.as_str());
            if verdict.is_none() {
                findings.push(LeadFinding::new(
                    "completeness",
                    "unknown-census-use",
                    &lead_id,
                    &row_label,
                    format!("census use_id `{use_id}` is absent from sealed report `{}`", rep.file),
                ));
            }
            if (c_gate > 0 || c_mvc > 0 || c_clust > 0) && verdict != Some("PASS") {
                findings.push(LeadFinding::new(
                    "counting",
                    "lead-counted-before-pass",
                    &lead_id,
                    &row_label,
                    format!("lead `{lead_id}` counted for `{use_id}` (gate={c_gate}, mvc={c_mvc}, clusters={c_clust}) while verdict is `{}` (must be 0 until PASS)", verdict.unwrap_or("ABSENT")),
                ));
            }
        }
    }
    for (kind, sums) in [("clusters", root_cluster_sums), ("gate", root_gate_sums), ("mvc", root_mvc_sums)] {
        for ((use_id, root_work), sum) in sums {
            if sum > 1 {
                findings.push(LeadFinding::new(
                    "dependence",
                    "shared-root-double-counted",
                    &root_work,
                    format!("census:{use_id}:{root_work}"),
                    format!("entries sharing root SourceWorkId `{root_work}` summed {kind}={sum} for `{use_id}` (max 1)"),
                ));
            }
        }
    }
    for ((use_id, dg), sum) in dg_max_sums {
        if sum > 1 {
            findings.push(LeadFinding::new(
                "dependence",
                "shared-dependence-group-exceeds-one",
                &dg,
                format!("census:{use_id}:{dg}"),
                format!("multiple census entries share dependence_group_id `{dg}` for `{use_id}` with max_independent_sources={sum}"),
            ));
        }
    }
    for rep in latest_reports.values() {
        for v in &rep.verdicts {
            if !seen_census_pairs.contains(&(rep.lead_id.clone(), v.use_id.clone())) {
                findings.push(LeadFinding::new(
                    "completeness",
                    "missing-census-row",
                    &rep.lead_id,
                    format!("census.toml:{}:{}", rep.lead_id, v.use_id),
                    format!("sealed verdict ({}, {}) has no row in census.toml", rep.lead_id, v.use_id),
                ));
            }
        }
    }
    for ((use_id, root_work), sum) in root_max_sums {
        if sum > 1 {
            findings.push(LeadFinding::new(
                "dependence",
                "shared-root-max-exceeds-one",
                &root_work,
                format!("census:{use_id}:{root_work}"),
                format!("multiple census entries share root SourceWorkId `{root_work}` for `{use_id}` with combined max_independent_sources={sum} (must de-duplicate to 1)"),
            ));
        }
    }
    }

    // Check open_own_06_gaps.toml (BD-561.06: every FAIL verdict gap routed citing seal_digest).
    let gaps_path = leads_dir.join("open_own_06_gaps.toml");
    let mut gaps_map: BTreeMap<String, (String, String)> = BTreeMap::new();
    let gaps_is_bad = match std::fs::symlink_metadata(&gaps_path) {
        Ok(md) if md.file_type().is_symlink() || !md.is_file() => {
            findings.push(LeadFinding::new("completeness", "symlink-report", "*", "open_own_06_gaps.toml", "symlinks are forbidden under data/chemreg/leads/"));
            true
        }
        Ok(_) => false,
        Err(e) => return Err(format!("stat `{}`: {e}", gaps_path.display())),
    };
    if !gaps_is_bad {
    let gaps_raw = std::fs::read_to_string(&gaps_path)
        .map_err(|e| format!("read `{}`: {e}", gaps_path.display()))?;
    input_digests.insert("open_own_06_gaps".to_owned(), format!("b3:{}", b3::hex(&b3::hash(gaps_raw.as_bytes()))));
    let gaps_doc = parse_toml(&gaps_raw).map_err(|e| format!("parse open_own_06_gaps.toml: {e}"))?;
    if str_val(&gaps_doc, "schema") != Some(GAPS_SCHEMA) {
        findings.push(LeadFinding::new("completeness", "wrong-schema", "*", "open_own_06_gaps.toml", format!("expected schema `{GAPS_SCHEMA}`")));
    }
    if !str_val(&gaps_doc, "recorded_on").is_some_and(is_valid_iso_date) {
        findings.push(LeadFinding::new("completeness", "bad-date", "*", "open_own_06_gaps.toml", "open_own_06_gaps.toml requires valid YYYY-MM-DD recorded_on"));
    }
    if let Some(arr) = gaps_doc.get("gap").and_then(TomlValue::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(t) = item.as_table() else {
                findings.push(LeadFinding::new("completeness", "malformed-gap", "*", format!("gap[{idx}]"), "[[gap]] must be a table"));
                continue;
            };
            let gid = str_val(t, "id").unwrap_or("").to_owned();
            let lid = str_val(t, "lead_id").unwrap_or("").to_owned();
            let seal = str_val(t, "report_seal").unwrap_or("").to_owned();
            let summary = str_val(t, "summary").unwrap_or("");
            if gid.trim().is_empty() || lid.trim().is_empty() || summary.trim().is_empty() || parse_b3(&seal).is_none() {
                findings.push(LeadFinding::new("completeness", "malformed-gap", &lid, &gid, "gap requires non-blank id, lead_id, summary, and b3 seal_digest"));
                continue;
            }
            if gaps_map.insert(gid.clone(), (lid.clone(), seal)).is_some() {
                findings.push(LeadFinding::new("completeness", "duplicate-gap", &lid, &gid, format!("duplicate gap id `{gid}`")));
            }
        }
    }
    for rep in latest_reports.values() {
        for v in &rep.verdicts {
            if v.verdict == "FAIL" {
                for gid in &v.missing_gaps {
                    match gaps_map.get(gid) {
                        Some((gl, gs)) if gl == &rep.lead_id && gs == &rep.seal_digest => {}
                        Some((gl, gs)) => findings.push(LeadFinding::new(
                            "completeness",
                            "gap-seal-mismatch",
                            &rep.lead_id,
                            gid,
                            format!("OPEN-OWN-06 gap `{gid}` cites ({gl}, {gs}), expected ({}, {})", rep.lead_id, rep.seal_digest),
                        )),
                        None => findings.push(LeadFinding::new(
                            "completeness",
                            "missing-open-own-06-gap",
                            &rep.lead_id,
                            gid,
                            format!("FAIL verdict `{}` gap `{gid}` missing from open_own_06_gaps.toml (BD-561.06)", v.use_id),
                        )),
                    }
                }
            }
        }
    }
    }

    // Check requests.toml (BD-561.05: corresponding-author data-availability request log).
    let req_path = leads_dir.join("requests.toml");
    let mut requests_checked = 0usize;
    let req_is_bad = match std::fs::symlink_metadata(&req_path) {
        Ok(md) if md.file_type().is_symlink() || !md.is_file() => {
            findings.push(LeadFinding::new("completeness", "symlink-report", "*", "requests.toml", "symlinks are forbidden under data/chemreg/leads/"));
            true
        }
        Ok(_) => false,
        Err(e) => return Err(format!("stat `{}`: {e}", req_path.display())),
    };
    if !req_is_bad {
    let req_raw = std::fs::read_to_string(&req_path)
        .map_err(|e| format!("read `{}`: {e}", req_path.display()))?;
    input_digests.insert("requests".to_owned(), format!("b3:{}", b3::hex(&b3::hash(req_raw.as_bytes()))));
    let req_doc = parse_toml(&req_raw).map_err(|e| format!("parse requests.toml: {e}"))?;
    if str_val(&req_doc, "schema") != Some(REQUESTS_SCHEMA) {
        findings.push(LeadFinding::new("completeness", "wrong-schema", "*", "requests.toml", format!("expected schema `{REQUESTS_SCHEMA}`")));
    }
    if !str_val(&req_doc, "recorded_on").is_some_and(is_valid_iso_date) {
        findings.push(LeadFinding::new("completeness", "bad-date", "*", "requests.toml", "requests.toml requires valid YYYY-MM-DD recorded_on"));
    }
    let mut seen_reqs: BTreeSet<String> = BTreeSet::new();
    if let Some(arr) = req_doc.get("request").and_then(TomlValue::as_array) {
        for (idx, item) in arr.iter().enumerate() {
            requests_checked += 1;
            let Some(t) = item.as_table() else {
                findings.push(LeadFinding::new("completeness", "bad-request-row", "*", format!("request[{idx}]"), "[[request]] must be a table"));
                continue;
            };
            let lid = str_val(t, "lead_id").unwrap_or("").to_owned();
            let doi = str_val(t, "doi").unwrap_or("");
            let role = str_val(t, "recipient_role").unwrap_or("");
            let status = str_val(t, "status").unwrap_or("");
            let drafted_on = str_val(t, "drafted_on").unwrap_or("");
            let sent_on = str_val(t, "sent_on").unwrap_or("");
            let rseal = str_val(t, "report_seal").unwrap_or("");
            let req_items = str_val(t, "requested_items").unwrap_or("");
            let raw_owner_disp = t.get("owner_disposition");
            let has_owner_disp = raw_owner_disp.is_some();
            let valid_owner_adr = match raw_owner_disp {
                None => false,
                Some(TomlValue::String(s)) if s == BD561_HOLD_DISPOSITION_ADR => true,
                Some(TomlValue::String(s)) => {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "bad-owner-disposition",
                        &lid,
                        "requests.toml",
                        format!(
                            "owner_disposition `{s}` is invalid; BD-561 held requests require exact `{BD561_HOLD_DISPOSITION_ADR}`"
                        ),
                    ));
                    false
                }
                Some(_) => {
                    findings.push(LeadFinding::new(
                        "completeness",
                        "bad-owner-disposition",
                        &lid,
                        "requests.toml",
                        format!(
                            "owner_disposition must be the exact string `{BD561_HOLD_DISPOSITION_ADR}`, not a non-string value"
                        ),
                    ));
                    false
                }
            };
            if !seen_reqs.insert(lid.clone()) {
                findings.push(LeadFinding::new("completeness", "duplicate-author-request", &lid, "requests.toml", format!("duplicate request row for `{lid}`")));
            }
            if req_items.trim().is_empty() {
                findings.push(LeadFinding::new("completeness", "empty-requested-items", &lid, "requests.toml", "requested_items must be non-blank"));
            }
            if let Some(rep) = latest_reports.get(&lid)
                && doi != rep.doi
            {
                findings.push(LeadFinding::new("completeness", "request-doi-mismatch", &lid, "requests.toml", format!("request doi `{doi}` != report `{}`", rep.doi)));
            }
            if role != "corresponding_author" {
                findings.push(LeadFinding::new("completeness", "bad-request-role", &lid, "requests.toml", format!("expected recipient_role `corresponding_author`, got `{role}`")));
            }
            if !is_valid_iso_date(drafted_on) {
                findings.push(LeadFinding::new("completeness", "bad-request-date", &lid, "requests.toml", format!("invalid drafted_on `{drafted_on}`")));
            }
            match status {
                "QUEUED" if sent_on.is_empty() => {
                    if verify_sent && !valid_owner_adr {
                        findings.push(LeadFinding::new(
                            "completeness",
                            "lead-request-unsent",
                            &lid,
                            "requests.toml",
                            format!("`--verify-sent` refuses QUEUED request for `{lid}` without owner disposition `{BD561_HOLD_DISPOSITION_ADR}`"),
                        ));
                    }
                }
                "QUEUED" => findings.push(LeadFinding::new("completeness", "queued-with-sent-date", &lid, "requests.toml", "QUEUED request must have empty sent_on")),
                "SENT" | "RECEIVED" | "DECLINED" if is_valid_iso_date(sent_on) => {
                    if is_valid_iso_date(drafted_on) && sent_on < drafted_on {
                        findings.push(LeadFinding::new("completeness", "sent-before-drafted", &lid, "requests.toml", format!("sent_on `{sent_on}` precedes drafted_on `{drafted_on}`")));
                    }
                    if has_owner_disp {
                        findings.push(LeadFinding::new(
                            "completeness",
                            "sent-with-hold-disposition",
                            &lid,
                            "requests.toml",
                            format!("status `{status}` must not retain hold `owner_disposition`"),
                        ));
                    }
                }
                "SENT" | "RECEIVED" | "DECLINED" => {
                    findings.push(LeadFinding::new("completeness", "sent-without-date", &lid, "requests.toml", format!("status `{status}` requires valid YYYY-MM-DD sent_on")));
                    if has_owner_disp {
                        findings.push(LeadFinding::new(
                            "completeness",
                            "sent-with-hold-disposition",
                            &lid,
                            "requests.toml",
                            format!("status `{status}` must not retain hold `owner_disposition`"),
                        ));
                    }
                }
                other => findings.push(LeadFinding::new("completeness", "bad-request-status", &lid, "requests.toml", format!("unknown status `{other}`"))),
            }
            match latest_reports.get(&lid) {
                Some(rep) if rseal == rep.seal_digest => {}
                Some(rep) => findings.push(LeadFinding::new("completeness", "request-seal-mismatch", &lid, "requests.toml", format!("request report_seal `{rseal}` != sealed `{}`", rep.seal_digest))),
                None => findings.push(LeadFinding::new("completeness", "unknown-request-lead", &lid, "requests.toml", format!("request cites unknown lead `{lid}`"))),
            }
        }
    }
    for req_id in REQUIRED_LEADS {
        if !seen_reqs.contains(req_id) {
            findings.push(LeadFinding::new("completeness", "missing-author-request", req_id, "requests.toml", format!("missing data-availability request entry for `{req_id}`")));
        }
    }
    }

    Ok(LeadsCheckReport {
        reports_checked,
        census_rows,
        gaps_checked: gaps_map.len(),
        requests_checked,
        input_digests,
        findings,
    })
}

/// CLI entrypoint for `cargo xtask check-leads`.
pub fn run_cli(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let started = Instant::now();
    let mut root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let mut log_path: Option<PathBuf> = None;
    let mut json = false;
    let mut verify_sent = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(stdout, "{USAGE}");
                return 0;
            }
            "--json" => json = true,
            "--verify-sent" => verify_sent = true,
            "--workspace-root" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--workspace-root` requires a value\n{USAGE}");
                    return 2;
                };
                root = PathBuf::from(v);
            }
            "--log" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    let _ = writeln!(stderr, "`--log` requires a value\n{USAGE}");
                    return 2;
                };
                log_path = Some(PathBuf::from(v));
            }
            other => {
                let _ = writeln!(stderr, "unknown check-leads option `{other}`\n{USAGE}");
                return 2;
            }
        }
        i += 1;
    }
    let report = match evaluate_workspace_with_options(&root, verify_sent) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(stderr, "error: check-leads: {e}");
            return 2;
        }
    };
    if let Some(lp) = log_path {
        let lines = match report.log_lines(started, "honest") {
            Ok(l) => l,
            Err(e) => {
                let _ = writeln!(stderr, "error rendering log: {e}");
                return 2;
            }
        };
        if let Some(parent) = lp.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            let _ = writeln!(stderr, "error creating log dir: {e}");
            return 2;
        }
        if let Err(e) = std::fs::write(&lp, lines.join("\n") + "\n") {
            let _ = writeln!(stderr, "error writing log: {e}");
            return 2;
        }
    }
    if json {
        let _ = writeln!(stdout, "{}", report.render_json());
    } else if report.is_ok() {
        let _ = write!(stdout, "{}", report.render_text());
    } else {
        let _ = write!(stderr, "{}", report.render_text());
    }
    i32::from(!report.is_ok())
}

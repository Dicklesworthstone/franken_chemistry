//! `xtask check-schedule` implementation (G-SUB-05; INV-SUB-15; KILL-PORT-01; KILL-PORT-02;
//! ADR-016; ADR-118; BD-017.05, BD-017.06).
//!
//! Reads `registries/schedule.toml` and `cargo metadata --format-version 1 --locked` JSON (or
//! fixture JSON), evaluates all schedule rules deterministically and order-independently, and
//! reports every defect with its rule name and KILL-PORT-02 trigger where applicable.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;
use std::process::Command;

use crate::json::{JsonError, JsonValue, format_json_string, parse_json};
use crate::loc::thresholds::{
    PortfolioAction, ScientificConclusion, TestDisposition, VALID_ACTIONS, VALID_CONCLUSIONS,
    VALID_DISPOSITIONS,
};
use crate::schedule::{
    ClosedKind, ExtractionRecord, Layer, ProbeStatus, RowId, RowStatus, Schedule,
    normalize_rel_path,
};

/// Maximum live off-graph probes allowed by ADR-016.8 (amended 2 -> 5 by Rule-0 ADR-125).
pub const ADR_016_8_MAX_LIVE_PROBES: usize = 5;

/// Subset of `cargo metadata --format-version 1` required by `check-schedule`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceMetadata {
    pub workspace_root: String,
    pub workspace_members: Vec<String>,
    pub packages: Vec<MetadataPackage>,
    pub resolve_nodes: Vec<ResolveNode>,
}

/// Package entry from `cargo metadata --format-version 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataPackage {
    pub id: String,
    pub name: String,
    pub manifest_path: String,
    pub dependencies: Vec<MetadataDep>,
}

/// Direct dependency entry from `cargo metadata --format-version 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataDep {
    pub name: String,
    pub rename: Option<String>,
    pub kind: Option<String>,
    pub path: Option<String>,
}

/// Resolved dependency graph node from `cargo metadata --format-version 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveNode {
    pub id: String,
    pub deps: Vec<ResolveDep>,
}

/// Resolved dependency edge from `cargo metadata --format-version 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveDep {
    pub name: String,
    pub pkg: String,
}

/// Error reading or parsing workspace metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataError {
    CommandFailed(String),
    Json(JsonError),
    Schema(String),
}

impl fmt::Display for MetadataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CommandFailed(msg) => write!(f, "cargo metadata failed: {msg}"),
            Self::Json(err) => write!(f, "unreadable workspace metadata ({err})"),
            Self::Schema(msg) => write!(f, "invalid workspace metadata schema: {msg}"),
        }
    }
}

impl std::error::Error for MetadataError {}

impl WorkspaceMetadata {
    /// Parse `cargo metadata --format-version 1` JSON text.
    ///
    /// Fails closed on truncated JSON, invalid types, or missing required fields.
    pub fn parse_json(raw: &str) -> Result<Self, MetadataError> {
        let root_val = parse_json(raw).map_err(MetadataError::Json)?;
        let root = root_val
            .as_object()
            .ok_or_else(|| MetadataError::Schema("root must be a JSON object".to_string()))?;

        let workspace_root = root
            .get("workspace_root")
            .and_then(JsonValue::as_str)
            .map(normalize_rel_path)
            .unwrap_or_default();

        let members_arr = root
            .get("workspace_members")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| {
                MetadataError::Schema("missing required array `workspace_members`".to_string())
            })?;
        let mut workspace_members = Vec::with_capacity(members_arr.len());
        for (i, item) in members_arr.iter().enumerate() {
            let id = item.as_str().ok_or_else(|| {
                MetadataError::Schema(format!("`workspace_members[{i}]` must be a string"))
            })?;
            workspace_members.push(id.to_string());
        }

        let pkgs_arr = root
            .get("packages")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| {
                MetadataError::Schema("missing required array `packages`".to_string())
            })?;
        let mut packages = Vec::with_capacity(pkgs_arr.len());
        let mut known_ids = BTreeSet::new();
        for (i, item) in pkgs_arr.iter().enumerate() {
            let ctx = format!("packages[{i}]");
            let obj = item
                .as_object()
                .ok_or_else(|| MetadataError::Schema(format!("{ctx} must be an object")))?;
            let id = json_req_str(obj, "id", &ctx)?;
            let name = json_req_str(obj, "name", &ctx)?;
            let manifest_path = json_req_str(obj, "manifest_path", &ctx)?;
            let deps_arr = obj
                .get("dependencies")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| {
                    MetadataError::Schema(format!("{ctx}: missing array `dependencies`"))
                })?;
            let mut dependencies = Vec::with_capacity(deps_arr.len());
            for (j, dval) in deps_arr.iter().enumerate() {
                let dctx = format!("{ctx}.dependencies[{j}]");
                let dobj = dval
                    .as_object()
                    .ok_or_else(|| MetadataError::Schema(format!("{dctx} must be an object")))?;
                let dep_name = json_req_str(dobj, "name", &dctx)?;
                let rename = json_opt_str(dobj, "rename", &dctx)?;
                let kind = json_opt_str(dobj, "kind", &dctx)?;
                let path = json_opt_str(dobj, "path", &dctx)?;
                dependencies.push(MetadataDep {
                    name: dep_name,
                    rename,
                    kind,
                    path,
                });
            }
            known_ids.insert(id.clone());
            packages.push(MetadataPackage {
                id,
                name,
                manifest_path,
                dependencies,
            });
        }

        for member_id in &workspace_members {
            if !known_ids.contains(member_id) {
                return Err(MetadataError::Schema(format!(
                    "workspace member `{member_id}` is absent from `packages`"
                )));
            }
        }

        let mut resolve_nodes = Vec::new();
        if let Some(resolve_val) = root.get("resolve")
            && !matches!(resolve_val, JsonValue::Null)
        {
            let resolve_obj = resolve_val.as_object().ok_or_else(|| {
                MetadataError::Schema("`resolve` must be an object or null".to_string())
            })?;
            if let Some(nodes_val) = resolve_obj.get("nodes") {
                let nodes_arr = nodes_val.as_array().ok_or_else(|| {
                    MetadataError::Schema("`resolve.nodes` must be an array".to_string())
                })?;
                for (i, nval) in nodes_arr.iter().enumerate() {
                    let nctx = format!("resolve.nodes[{i}]");
                    let nobj = nval.as_object().ok_or_else(|| {
                        MetadataError::Schema(format!("{nctx} must be an object"))
                    })?;
                    let id = json_req_str(nobj, "id", &nctx)?;
                    let mut deps = Vec::new();
                    if let Some(dval) = nobj.get("deps") {
                        let darr = dval.as_array().ok_or_else(|| {
                            MetadataError::Schema(format!("{nctx}.deps must be an array"))
                        })?;
                        for (j, dv) in darr.iter().enumerate() {
                            let dctx = format!("{nctx}.deps[{j}]");
                            let dobj = dv.as_object().ok_or_else(|| {
                                MetadataError::Schema(format!("{dctx} must be an object"))
                            })?;
                            deps.push(ResolveDep {
                                name: json_req_str(dobj, "name", &dctx)?,
                                pkg: json_req_str(dobj, "pkg", &dctx)?,
                            });
                        }
                    }
                    resolve_nodes.push(ResolveNode { id, deps });
                }
            }
        }

        Ok(Self {
            workspace_root,
            workspace_members,
            packages,
            resolve_nodes,
        })
    }

    /// Run `cargo metadata --format-version 1 --locked` via plain `cargo` on `PATH` (rch shim).
    pub fn load_live(current_dir: Option<&Path>) -> Result<Self, MetadataError> {
        let mut cmd = Command::new("cargo");
        cmd.args(["metadata", "--format-version", "1", "--locked"]);
        if let Some(dir) = current_dir {
            cmd.current_dir(dir);
        }
        let output = cmd.output().map_err(|err| {
            MetadataError::CommandFailed(format!("failed to invoke `cargo metadata`: {err}"))
        })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(MetadataError::CommandFailed(format!(
                "exit {}: {}",
                output.status,
                stderr.trim()
            )));
        }
        let stdout = String::from_utf8(output.stdout).map_err(|err| {
            MetadataError::CommandFailed(format!("non-UTF-8 output from `cargo metadata`: {err}"))
        })?;
        Self::parse_json(&stdout)
    }
}

/// Rule identifier for a `check-schedule` (G-SUB-05) finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleKind {
    OffRowCrate,
    UnopenedOrLaterRowEdge,
    ProbeOrHarnessDependency,
    ThirdLiveProbe,
    KillPort02,
}

impl RuleKind {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::OffRowCrate => "G-SUB-05/off-row-crate",
            Self::UnopenedOrLaterRowEdge => "G-SUB-05/unopened-or-later-row-edge",
            Self::ProbeOrHarnessDependency => "G-SUB-05/probe-or-harness-dependency",
            Self::ThirdLiveProbe => "G-SUB-05/third-live-probe",
            Self::KillPort02 => "KILL-PORT-02",
        }
    }
}

impl fmt::Display for RuleKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// One deterministic G-SUB-05 / KILL-PORT-02 finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScheduleFinding {
    pub rule: RuleKind,
    pub crate_name: String,
    pub target: Option<String>,
    pub row: Option<RowId>,
    pub detail: String,
}

impl fmt::Display for ScheduleFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] crate `{}`", self.rule, self.crate_name)?;
        if let Some(target) = &self.target {
            write!(f, " -> `{target}`")?;
        }
        if let Some(row) = self.row {
            write!(f, " (row {row})")?;
        }
        write!(f, ": {}", self.detail)
    }
}

/// §54.0 rule 7 three-field `KILL-PORT-02` census kill result (BD-068.05).
///
/// Always carries three separate status fields (`test_disposition`, `scientific_conclusion`,
/// `portfolio_action`); a merged single `status` field is rejected by [`validate_kill_port_02_json`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillPort02Report {
    pub kill_id: String,
    pub fired: bool,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub re_entry_criterion: Option<String>,
    pub new_crates_frozen: bool,
}

impl KillPort02Report {
    #[must_use]
    pub fn evaluate(fired: bool) -> Self {
        Self {
            kill_id: "KILL-PORT-02".to_owned(),
            fired,
            test_disposition: if fired {
                TestDisposition::CriterionNotMet
            } else {
                TestDisposition::CriterionMet
            },
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: if fired {
                PortfolioAction::Shelve
            } else {
                PortfolioAction::Continue
            },
            re_entry_criterion: fired.then(|| {
                "until the operator rules (merge the crate into its planned owner or delete the plan row)"
                    .to_owned()
            }),
            new_crates_frozen: fired,
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        let re = self
            .re_entry_criterion
            .as_deref()
            .map_or_else(|| "null".to_owned(), format_json_string);
        let id = format_json_string(&self.kill_id);
        let td = format_json_string(self.test_disposition.as_str());
        let sc = format_json_string(self.scientific_conclusion.as_str());
        let pa = format_json_string(self.portfolio_action.as_str());
        format!(
            "{{\"kill_id\":{id},\"fired\":{},\"test_disposition\":{td},\"scientific_conclusion\":{sc},\"portfolio_action\":{pa},\"re_entry_criterion\":{re},\"new_crates_frozen\":{}}}",
            self.fired, self.new_crates_frozen
        )
    }
}

/// Validate a rendered `KILL-PORT-02` JSON object against §54.0 rule 7 (BD-068.05).
///
/// Rejects merged single-field `status`, missing or invalid vocabulary values, or `Shelve`
/// without a non-empty `re_entry_criterion`.
///
/// # Errors
/// Returns a human-readable rule violation description on invalid input.
pub fn validate_kill_port_02_json(val: &JsonValue) -> Result<(), String> {
    let obj = val
        .as_object()
        .ok_or("KILL-PORT-02 must be a JSON object")?;
    if obj.contains_key("status") {
        return Err(
            "KILL-PORT-02 violates §54.0 rule 7: must not merge three status fields into `status`"
                .to_owned(),
        );
    }
    if obj.get("kill_id").and_then(JsonValue::as_str) != Some("KILL-PORT-02") {
        return Err("KILL-PORT-02 missing or mismatched `kill_id`".to_owned());
    }
    let check = |k: &str, allowed: &[&str]| -> Result<&str, String> {
        let s = obj
            .get(k)
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("KILL-PORT-02 missing `{k}`"))?;
        allowed
            .contains(&s)
            .then_some(s)
            .ok_or_else(|| format!("KILL-PORT-02 invalid `{k}` `{s}`"))
    };
    let disp = check("test_disposition", VALID_DISPOSITIONS)?;
    let _ = check("scientific_conclusion", VALID_CONCLUSIONS)?;
    let action = check("portfolio_action", VALID_ACTIONS)?;
    if let Some(fired_val) = obj.get("fired") {
        let JsonValue::Bool(fired) = fired_val else {
            return Err("KILL-PORT-02 `fired` must be a boolean".to_owned());
        };
        if *fired && (disp != "CriterionNotMet" || action != "Shelve") {
            return Err(format!(
                "KILL-PORT-02 fired=true requires CriterionNotMet/Shelve, got {disp}/{action}"
            ));
        }
        if !*fired && (disp != "CriterionMet" || action != "Continue") {
            return Err(format!(
                "KILL-PORT-02 fired=false requires CriterionMet/Continue, got {disp}/{action}"
            ));
        }
        if let Some(frozen_val) = obj.get("new_crates_frozen") {
            let JsonValue::Bool(frozen) = frozen_val else {
                return Err("KILL-PORT-02 `new_crates_frozen` must be a boolean".to_owned());
            };
            if *frozen != *fired {
                return Err(format!(
                    "KILL-PORT-02 `new_crates_frozen` ({frozen}) must equal `fired` ({fired})"
                ));
            }
        }
    }
    if action == "Shelve"
        && obj
            .get("re_entry_criterion")
            .and_then(JsonValue::as_str)
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        return Err(
            "KILL-PORT-02 `Shelve` requires non-empty `re_entry_criterion` naming the operator ruling"
                .to_owned(),
        );
    }
    if action == "Continue"
        && let Some(re) = obj.get("re_entry_criterion")
        && !matches!(re, JsonValue::Null)
    {
        return Err("KILL-PORT-02 `Continue` must leave `re_entry_criterion` null".to_owned());
    }
    Ok(())
}

/// Complete deterministic result of `check-schedule`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleVerdict {
    pub findings: Vec<ScheduleFinding>,
    pub highest_open_row: Option<RowId>,
    pub breadth_count: usize,
    pub closed_limit: usize,
    pub live_probes: Vec<String>,
    pub kill_port_02: KillPort02Report,
}

impl ScheduleVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_rule(&self, rule: RuleKind) -> bool {
        self.findings.iter().any(|f| f.rule == rule)
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = String::new();
        out.push('{');
        let _ = write!(out, "\"ok\":{},", self.is_ok());
        match self.highest_open_row {
            Some(r) => {
                let _ = write!(
                    out,
                    "\"highest_open_row\":{},",
                    format_json_string(r.as_str())
                );
            }
            None => out.push_str("\"highest_open_row\":null,"),
        }
        let _ = write!(
            out,
            "\"breadth_count\":{},\"closed_limit\":{},",
            self.breadth_count, self.closed_limit
        );
        out.push_str("\"live_probes\":[");
        for (i, p) in self.live_probes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format_json_string(p));
        }
        out.push_str("],\"kill_port_02\":");
        out.push_str(&self.kill_port_02.to_json_object());
        out.push_str(",\"findings\":[");
        for (i, fnd) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('{');
            let _ = write!(
                out,
                "\"rule\":{},\"crate\":{},",
                format_json_string(fnd.rule.code()),
                format_json_string(&fnd.crate_name)
            );
            match &fnd.target {
                Some(t) => {
                    let _ = write!(out, "\"target\":{},", format_json_string(t));
                }
                None => out.push_str("\"target\":null,"),
            }
            match fnd.row {
                Some(r) => {
                    let _ = write!(out, "\"row\":{},", format_json_string(r.as_str()));
                }
                None => out.push_str("\"row\":null,"),
            }
            let _ = write!(out, "\"detail\":{}", format_json_string(&fnd.detail));
            out.push('}');
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for ScheduleVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_ok() {
            let row_label = self.highest_open_row.map_or("none", RowId::as_str);
            writeln!(
                f,
                "PASS check-schedule (G-SUB-05): highest_open_row={row_label}, breadth_crates={}/{}, live_probes={}/{}",
                self.breadth_count,
                self.closed_limit,
                self.live_probes.len(),
                ADR_016_8_MAX_LIVE_PROBES
            )
        } else {
            writeln!(
                f,
                "FAIL check-schedule (G-SUB-05): {} finding(s) (breadth_crates={}/{}, live_probes={}/{})",
                self.findings.len(),
                self.breadth_count,
                self.closed_limit,
                self.live_probes.len(),
                ADR_016_8_MAX_LIVE_PROBES
            )?;
            for finding in &self.findings {
                writeln!(f, "  - {finding}")?;
            }
            if self.kill_port_02.fired {
                writeln!(
                    f,
                    "  KILL-PORT-02 (§54.0 rule 7): test_disposition={} scientific_conclusion={} portfolio_action={}",
                    self.kill_port_02.test_disposition.as_str(),
                    self.kill_port_02.scientific_conclusion.as_str(),
                    self.kill_port_02.portfolio_action.as_str()
                )?;
            }
            Ok(())
        }
    }
}

/// Discover probe workspaces (`<probes_root>/<name>/Cargo.toml`) present on disk.
pub fn discover_probes_on_disk(
    probes_dir: &Path,
    probes_root_label: &str,
) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    if !probes_dir.exists() {
        return Ok(found);
    }
    let root_label = normalize_rel_path(probes_root_label);
    if probes_dir.join("Cargo.toml").is_file() {
        found.insert(root_label.clone());
    }
    let entries = std::fs::read_dir(probes_dir).map_err(|e| {
        format!(
            "failed to read probes directory `{}`: {e}",
            probes_dir.display()
        )
    })?;
    for entry in entries {
        let entry = entry
            .map_err(|e| format!("failed to read entry in `{}`: {e}", probes_dir.display()))?;
        let path = entry.path();
        if path.is_dir() && path.join("Cargo.toml").is_file() {
            let name = entry.file_name().to_string_lossy().into_owned();
            found.insert(format!("{root_label}/{name}"));
        }
    }
    Ok(found)
}

/// Evaluate every G-SUB-05 and KILL-PORT-02 rule over `schedule`, `metadata`, and `observed_probes`.
///
/// The verdict is strictly deterministic and invariant under any permutation of workspace members,
/// packages, dependencies, resolve nodes, or observed probes.
#[must_use]
pub fn evaluate_schedule(
    schedule: &Schedule,
    metadata: &WorkspaceMetadata,
    observed_probes: &BTreeSet<String>,
) -> ScheduleVerdict {
    let mut findings: BTreeSet<ScheduleFinding> = BTreeSet::new();

    let pkg_by_id: BTreeMap<&str, &MetadataPackage> = metadata
        .packages
        .iter()
        .map(|p| (p.id.as_str(), p))
        .collect();

    let mut member_pkgs: Vec<&MetadataPackage> = metadata
        .workspace_members
        .iter()
        .filter_map(|id| pkg_by_id.get(id.as_str()).copied())
        .collect();
    member_pkgs.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));

    let open_rows: BTreeSet<RowId> = schedule
        .rows
        .iter()
        .filter(|r| r.status == RowStatus::Open)
        .map(|r| r.id)
        .collect();

    let highest_open_row = open_rows.iter().copied().max();
    let highest_open_closed_row = schedule
        .rows
        .iter()
        .filter(|r| r.status == RowStatus::Open && r.closed == ClosedKind::Yes)
        .max_by_key(|r| r.id);

    let composition_roots: BTreeSet<&str> = schedule
        .meta
        .composition_roots
        .iter()
        .map(String::as_str)
        .collect();

    let mut admitted_extractions: BTreeMap<&str, &ExtractionRecord> = BTreeMap::new();
    for ex in &schedule.extractions {
        let source_open = schedule
            .find_scheduled_crate(&ex.source_crate)
            .is_some_and(|(r, _)| r.status == RowStatus::Open);
        if open_rows.contains(&ex.row) && source_open {
            admitted_extractions.insert(ex.extracted_crate.as_str(), ex);
        }
    }

    let probes_root = normalize_rel_path(&schedule.probes.probes_root);
    let harness_path = normalize_rel_path(&schedule.harness.path);

    let mut probe_names: BTreeSet<String> = BTreeSet::new();
    let mut registered_probe_paths: BTreeMap<String, ProbeStatus> = BTreeMap::new();
    for p in &schedule.probes.entries {
        probe_names.insert(p.id.clone());
        let norm_path = normalize_rel_path(&p.path);
        if let Some(seg) = norm_path.rsplit('/').next() {
            probe_names.insert(seg.to_string());
        }
        registered_probe_paths.insert(norm_path, p.status);
    }
    for obs in observed_probes {
        let norm = normalize_rel_path(obs);
        if let Some(seg) = norm.rsplit('/').next() {
            probe_names.insert(seg.to_string());
        }
    }

    let mut harness_names: BTreeSet<String> = schedule.harness.packages.iter().cloned().collect();
    if let Some(seg) = harness_path.rsplit('/').next() {
        harness_names.insert(seg.to_string());
    }

    let mut breadth_crates: BTreeSet<String> = BTreeSet::new();

    // Rule 1: Member placement (off-row / early crate / alias / probe or harness inside workspace).
    for pkg in &member_pkgs {
        if path_under_prefix(&pkg.manifest_path, &metadata.workspace_root, &probes_root) {
            findings.insert(ScheduleFinding {
                rule: RuleKind::ProbeOrHarnessDependency,
                crate_name: pkg.name.clone(),
                target: Some(rel_display(&pkg.manifest_path, &metadata.workspace_root)),
                row: None,
                detail: "off-graph probe under `probes/` must never be a main-workspace member (ADR-016.8)".to_string(),
            });
            continue;
        }
        if path_under_prefix(&pkg.manifest_path, &metadata.workspace_root, &harness_path) {
            findings.insert(ScheduleFinding {
                rule: RuleKind::ProbeOrHarnessDependency,
                crate_name: pkg.name.clone(),
                target: Some(rel_display(&pkg.manifest_path, &metadata.workspace_root)),
                row: None,
                detail: "excluded admission harness (`tests/admission-smoke/`) must never be a main-workspace member (§44.1)".to_string(),
            });
            continue;
        }

        if pkg.name == schedule.meta.xtask_crate {
            continue;
        }

        if let Some(ex) = admitted_extractions.get(pkg.name.as_str()) {
            if ex.counts_as_breadth {
                breadth_crates.insert(pkg.name.clone());
            }
            continue;
        }

        if let Some((canonical, adr)) = schedule.find_alias(&pkg.name) {
            breadth_crates.insert(pkg.name.clone());
            findings.insert(ScheduleFinding {
                rule: RuleKind::OffRowCrate,
                crate_name: pkg.name.clone(),
                target: Some(canonical.clone()),
                row: None,
                detail: format!(
                    "crate `{}` is an alias name for `{canonical}` ({adr}), never a scheduled row crate",
                    pkg.name
                ),
            });
            findings.insert(ScheduleFinding {
                rule: RuleKind::KillPort02,
                crate_name: pkg.name.clone(),
                target: Some(canonical),
                row: highest_open_row,
                detail: format!(
                    "KILL-PORT-02: off-row alias crate `{}` ({adr}) added to main workspace",
                    pkg.name
                ),
            });
            continue;
        }

        if let Some((row, _spec)) = schedule.find_scheduled_crate(&pkg.name) {
            breadth_crates.insert(pkg.name.clone());
            if row.status != RowStatus::Open {
                let extra = if row.id == RowId::M3ToM6 {
                    " (also trips KILL-PORT-01 moonshot lane gate)"
                } else {
                    ""
                };
                findings.insert(ScheduleFinding {
                    rule: RuleKind::OffRowCrate,
                    crate_name: pkg.name.clone(),
                    target: None,
                    row: Some(row.id),
                    detail: format!(
                        "crate `{}` belongs to gated/unopened row `{}` (opens at `{}`){extra}",
                        pkg.name, row.id, row.opens_at
                    ),
                });
                findings.insert(ScheduleFinding {
                    rule: RuleKind::KillPort02,
                    crate_name: pkg.name.clone(),
                    target: None,
                    row: Some(row.id),
                    detail: format!(
                        "KILL-PORT-02: crate `{}` created ahead of its row `{}` (highest open row: {})",
                        pkg.name,
                        row.id,
                        highest_open_row.map_or("none", RowId::as_str)
                    ),
                });
            }
        } else {
            breadth_crates.insert(pkg.name.clone());
            findings.insert(ScheduleFinding {
                rule: RuleKind::OffRowCrate,
                crate_name: pkg.name.clone(),
                target: None,
                row: highest_open_row,
                detail: format!(
                    "crate `{}` is not assigned to any open row in registries/schedule.toml (INV-SUB-15)",
                    pkg.name
                ),
            });
            findings.insert(ScheduleFinding {
                rule: RuleKind::KillPort02,
                crate_name: pkg.name.clone(),
                target: None,
                row: highest_open_row,
                detail: format!(
                    "KILL-PORT-02: unscheduled crate `{}` added ahead of any open row without an ADR-118 extraction record",
                    pkg.name
                ),
            });
        }
    }

    // Rule 2: KILL-PORT-02 closed-count breadth trigger (ADR-016.9).
    let closed_limit = highest_open_closed_row.map_or(0, |r| r.cumulative_main_crates);
    if breadth_crates.len() > closed_limit {
        let row_id = highest_open_closed_row.map(|r| r.id);
        let row_label = row_id.map_or("none", RowId::as_str);
        let crate_list: Vec<&str> = breadth_crates.iter().map(String::as_str).collect();
        findings.insert(ScheduleFinding {
            rule: RuleKind::KillPort02,
            crate_name: "<workspace>".to_string(),
            target: None,
            row: row_id,
            detail: format!(
                "KILL-PORT-02: {} breadth crate(s) present at row `{row_label}`, exceeding closed count {closed_limit} (ADR-016.9): [{}]",
                breadth_crates.len(),
                crate_list.join(", ")
            ),
        });
    }

    // Build resolve-node map for edge verification.
    let resolve_by_id: BTreeMap<&str, &ResolveNode> = metadata
        .resolve_nodes
        .iter()
        .map(|n| (n.id.as_str(), n))
        .collect();

    let lookup_crate = |name: &str| -> Option<(RowId, Layer, bool)> {
        if let Some((row, spec)) = schedule.find_scheduled_crate(name) {
            return Some((row.id, spec.layer, row.status == RowStatus::Open));
        }
        if let Some(ex) = admitted_extractions.get(name) {
            return Some((ex.row, ex.layer, true));
        }
        if let Some(ex) = schedule.find_extraction(name) {
            return Some((ex.row, ex.layer, false));
        }
        None
    };

    // Rule 3 & Rule 4: Dependency edges (probe/harness deps + unopened/later-row edges).
    for pkg in &member_pkgs {
        let mut edges: BTreeSet<(String, Option<String>)> = BTreeSet::new();
        for dep in &pkg.dependencies {
            edges.insert((dep.name.clone(), dep.path.clone()));
        }
        if let Some(rnode) = resolve_by_id.get(pkg.id.as_str()) {
            for rdep in &rnode.deps {
                if let Some(tpkg) = pkg_by_id.get(rdep.pkg.as_str()) {
                    edges.insert((tpkg.name.clone(), Some(tpkg.manifest_path.clone())));
                } else {
                    edges.insert((rdep.name.clone(), None));
                }
            }
        }

        for (dep_name, dep_path_opt) in edges {
            let is_probe_dep = dep_path_opt
                .as_deref()
                .is_some_and(|p| path_under_prefix(p, &metadata.workspace_root, &probes_root))
                || probe_names.contains(&dep_name);
            if is_probe_dep {
                findings.insert(ScheduleFinding {
                    rule: RuleKind::ProbeOrHarnessDependency,
                    crate_name: pkg.name.clone(),
                    target: Some(dep_name.clone()),
                    row: None,
                    detail: format!(
                        "crate `{}` depends on off-graph probe `{dep_name}` (`{probes_root}/*`); no crate may depend on a probe (ADR-016.8)",
                        pkg.name
                    ),
                });
                continue;
            }

            let is_harness_dep = dep_path_opt
                .as_deref()
                .is_some_and(|p| path_under_prefix(p, &metadata.workspace_root, &harness_path))
                || harness_names.contains(&dep_name);
            if is_harness_dep {
                findings.insert(ScheduleFinding {
                    rule: RuleKind::ProbeOrHarnessDependency,
                    crate_name: pkg.name.clone(),
                    target: Some(dep_name.clone()),
                    row: None,
                    detail: format!(
                        "crate `{}` depends on excluded admission harness `{dep_name}` (`{harness_path}/`); harness is never a dependency (§44.1)",
                        pkg.name
                    ),
                });
                continue;
            }

            if dep_name == pkg.name {
                continue;
            }

            let target_info = lookup_crate(&dep_name);
            let is_fchem_target = dep_name.starts_with("fchem-")
                || target_info.is_some()
                || schedule.find_alias(&dep_name).is_some();
            if !is_fchem_target {
                continue;
            }

            match target_info {
                None => {
                    let alias_hint = schedule
                        .find_alias(&dep_name)
                        .map(|(canon, adr)| format!(" (alias of `{canon}` per {adr})"))
                        .unwrap_or_default();
                    findings.insert(ScheduleFinding {
                        rule: RuleKind::UnopenedOrLaterRowEdge,
                        crate_name: pkg.name.clone(),
                        target: Some(dep_name.clone()),
                        row: None,
                        detail: format!(
                            "edge `{}` -> `{dep_name}` targets off-row crate{alias_hint} (INV-SUB-15)",
                            pkg.name
                        ),
                    });
                }
                Some((target_row, target_layer, target_open)) => {
                    if !target_open {
                        findings.insert(ScheduleFinding {
                            rule: RuleKind::UnopenedOrLaterRowEdge,
                            crate_name: pkg.name.clone(),
                            target: Some(dep_name.clone()),
                            row: Some(target_row),
                            detail: format!(
                                "edge `{}` -> `{dep_name}` targets unopened/gated row `{target_row}` (INV-SUB-15)",
                                pkg.name
                            ),
                        });
                    } else if pkg.name == schedule.meta.xtask_crate {
                        findings.insert(ScheduleFinding {
                            rule: RuleKind::UnopenedOrLaterRowEdge,
                            crate_name: pkg.name.clone(),
                            target: Some(dep_name.clone()),
                            row: Some(target_row),
                            detail: format!(
                                "std-only `xtask` must not depend on workspace crate `{dep_name}` (§44.1, §47.5)"
                            ),
                        });
                    } else if let Some((src_row, src_layer, _)) = lookup_crate(&pkg.name)
                        && target_row > src_row
                    {
                        let allowed = composition_roots.contains(pkg.name.as_str())
                            && target_layer.is_strictly_below(src_layer);
                        if !allowed {
                            findings.insert(ScheduleFinding {
                                rule: RuleKind::UnopenedOrLaterRowEdge,
                                crate_name: pkg.name.clone(),
                                target: Some(dep_name.clone()),
                                row: Some(target_row),
                                detail: format!(
                                    "edge `{}` ({src_row}, {}) -> `{dep_name}` ({target_row}, {}) points to a later row outside the §44.3 composition-root downward-edge rule",
                                    pkg.name,
                                    src_layer.as_str(),
                                    target_layer.as_str()
                                ),
                            });
                        }
                    }
                }
            }
        }
    }

    // Rule 5: Off-graph live probe cap (at most two live probes; ADR-016.8).
    let effective_probe_cap = schedule.probes.max_live.min(ADR_016_8_MAX_LIVE_PROBES);
    if schedule.probes.max_live > ADR_016_8_MAX_LIVE_PROBES {
        findings.insert(ScheduleFinding {
            rule: RuleKind::ThirdLiveProbe,
            crate_name: "<probes>".to_string(),
            target: None,
            row: None,
            detail: format!(
                "`[probes].max_live = {}` exceeds ADR-016.8 cap of {ADR_016_8_MAX_LIVE_PROBES} live probes",
                schedule.probes.max_live
            ),
        });
    }

    let mut live_probes: BTreeSet<String> = BTreeSet::new();
    for (path, status) in &registered_probe_paths {
        if *status == ProbeStatus::Live {
            live_probes.insert(path.clone());
        }
    }
    for obs in observed_probes {
        let norm = normalize_rel_path(obs);
        live_probes.insert(norm.clone());
        match registered_probe_paths.get(&norm) {
            None => {
                findings.insert(ScheduleFinding {
                    rule: RuleKind::ThirdLiveProbe,
                    crate_name: "<probes>".to_string(),
                    target: Some(norm.clone()),
                    row: None,
                    detail: format!(
                        "unregistered probe workspace `{norm}` found on disk under `{probes_root}/` (ADR-016.8)"
                    ),
                });
            }
            Some(ProbeStatus::Retired) => {
                findings.insert(ScheduleFinding {
                    rule: RuleKind::ThirdLiveProbe,
                    crate_name: "<probes>".to_string(),
                    target: Some(norm.clone()),
                    row: None,
                    detail: format!(
                        "retired probe `{norm}` still has a live workspace on disk (ADR-016.8)"
                    ),
                });
            }
            Some(ProbeStatus::Live) => {}
        }
    }

    if live_probes.len() > effective_probe_cap {
        let list: Vec<&str> = live_probes.iter().map(String::as_str).collect();
        findings.insert(ScheduleFinding {
            rule: RuleKind::ThirdLiveProbe,
            crate_name: "<probes>".to_string(),
            target: None,
            row: None,
            detail: format!(
                "{} live probe(s) exceed ADR-016.8 cap of {effective_probe_cap}: [{}]",
                live_probes.len(),
                list.join(", ")
            ),
        });
    }

    let findings_vec: Vec<ScheduleFinding> = findings.into_iter().collect();
    let kill_port_02 =
        KillPort02Report::evaluate(findings_vec.iter().any(|f| f.rule == RuleKind::KillPort02));
    ScheduleVerdict {
        findings: findings_vec,
        highest_open_row,
        breadth_count: breadth_crates.len(),
        closed_limit,
        live_probes: live_probes.into_iter().collect(),
        kill_port_02,
    }
}

fn path_under_prefix(path: &str, workspace_root: &str, rel_prefix: &str) -> bool {
    let norm_prefix = normalize_rel_path(rel_prefix);
    if norm_prefix.is_empty() {
        return false;
    }
    let rel = rel_display(path, workspace_root);
    if rel == norm_prefix || rel.starts_with(&format!("{norm_prefix}/")) {
        return true;
    }
    let norm_path = normalize_rel_path(path);
    let needle = format!("/{norm_prefix}/");
    norm_path.contains(&needle) || norm_path.ends_with(&format!("/{norm_prefix}"))
}

fn rel_display(path: &str, workspace_root: &str) -> String {
    let norm_path = normalize_rel_path(path);
    let norm_root = normalize_rel_path(workspace_root);
    if !norm_root.is_empty() {
        if let Some(stripped) = norm_path.strip_prefix(&format!("{norm_root}/")) {
            return stripped.to_string();
        }
        if norm_path == norm_root {
            return String::new();
        }
    }
    norm_path
}

fn json_req_str(
    obj: &BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<String, MetadataError> {
    obj.get(key)
        .and_then(JsonValue::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| MetadataError::Schema(format!("{ctx}: missing string `{key}`")))
}

fn json_opt_str(
    obj: &BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<String>, MetadataError> {
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| MetadataError::Schema(format!("{ctx}: `{key}` must be string or null"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMITTED_SCHEDULE: &str = include_str!("../../registries/schedule.toml");

    /// Deterministic SplitMix64 PRNG for the order-independence property test (std-only; BD-017.05).
    struct SplitMix64(u64);

    impl SplitMix64 {
        const fn new(seed: u64) -> Self {
            Self(seed)
        }

        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        }

        fn shuffle<T>(&mut self, slice: &mut [T]) {
            if slice.len() <= 1 {
                return;
            }
            for i in (1..slice.len()).rev() {
                let j = usize::try_from(self.next_u64() % ((i + 1) as u64)).unwrap_or(0);
                slice.swap(i, j);
            }
        }
    }

    fn pkg(name: &str, manifest: &str, deps: &[(&str, Option<&str>)]) -> MetadataPackage {
        MetadataPackage {
            id: format!("path+file:///workspace/{manifest}#{name}@0.1.0"),
            name: name.to_string(),
            manifest_path: format!("/workspace/{manifest}"),
            dependencies: deps
                .iter()
                .map(|&(dname, dpath)| MetadataDep {
                    name: dname.to_string(),
                    rename: None,
                    kind: None,
                    path: dpath.map(|p| format!("/workspace/{p}")),
                })
                .collect(),
        }
    }

    fn metadata_from_pkgs(pkgs: Vec<MetadataPackage>) -> WorkspaceMetadata {
        let members = pkgs.iter().map(|p| p.id.clone()).collect();
        let id_by_name: BTreeMap<String, String> = pkgs
            .iter()
            .map(|p| (p.name.clone(), p.id.clone()))
            .collect();
        let resolve_nodes = pkgs
            .iter()
            .map(|p| ResolveNode {
                id: p.id.clone(),
                deps: p
                    .dependencies
                    .iter()
                    .filter_map(|d| {
                        id_by_name.get(&d.name).map(|tid| ResolveDep {
                            name: d.name.clone(),
                            pkg: tid.clone(),
                        })
                    })
                    .collect(),
            })
            .collect();
        WorkspaceMetadata {
            workspace_root: "/workspace".to_string(),
            workspace_members: members,
            packages: pkgs,
            resolve_nodes,
        }
    }

    fn committed_schedule() -> Schedule {
        Schedule::parse(COMMITTED_SCHEDULE).expect("committed schedule parses")
    }

    fn open_rows_up_to(mut schedule: Schedule, max_open: RowId) -> Schedule {
        for row in &mut schedule.rows {
            if row.id <= max_open {
                row.status = RowStatus::Open;
            }
        }
        schedule
    }

    #[test]
    fn rule_honest_skeleton_passes() {
        let schedule = committed_schedule();
        let meta = metadata_from_pkgs(vec![pkg("xtask", "xtask/Cargo.toml", &[])]);
        let verdict = evaluate_schedule(&schedule, &meta, &BTreeSet::new());
        assert!(verdict.is_ok(), "unexpected findings: {verdict}");
        assert_eq!(verdict.breadth_count, 0);
        // M0 closes at 13: the 12 of ADR-016.9 plus fchem-xcheck (owner ruling 2026-12-15, FW-58.02).
        assert_eq!(verdict.closed_limit, 13);
        assert!(!verdict.has_rule(RuleKind::KillPort02));
    }

    #[test]
    fn rule_off_row_crate_fails_and_emits_distinct_kill_port_02() {
        let schedule = committed_schedule();
        let meta = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg("fchem-rung-gc", "crates/fchem-rung-gc/Cargo.toml", &[]),
        ]);
        let verdict = evaluate_schedule(&schedule, &meta, &BTreeSet::new());
        assert!(!verdict.is_ok());
        assert!(verdict.has_rule(RuleKind::OffRowCrate));
        assert!(verdict.has_rule(RuleKind::KillPort02));
        let kp = verdict
            .findings
            .iter()
            .find(|f| f.rule == RuleKind::KillPort02)
            .expect("KILL-PORT-02 finding present");
        assert_eq!(kp.crate_name, "fchem-rung-gc");
        assert_eq!(kp.row, Some(RowId::M1));
    }

    #[test]
    fn rule_kill_port_02_fires_when_more_crates_than_closed_count() {
        let mut schedule = committed_schedule();
        // Add a 14th crate onto open M0 without raising M0's closed count (13).
        schedule.rows[0]
            .crates
            .push(crate::schedule::ScheduledCrate {
                name: "fchem-extra-breadth".to_string(),
                layer: Layer::L1,
                adr: "ADR-016".to_string(),
                condition: String::new(),
            });
        let mut pkgs = vec![pkg("xtask", "xtask/Cargo.toml", &[])];
        for c in &schedule.rows[0].crates {
            pkgs.push(pkg(&c.name, &format!("crates/{}/Cargo.toml", c.name), &[]));
        }
        let meta = metadata_from_pkgs(pkgs);
        let verdict = evaluate_schedule(&schedule, &meta, &BTreeSet::new());
        assert!(!verdict.is_ok());
        assert!(verdict.has_rule(RuleKind::KillPort02));
        assert_eq!(verdict.breadth_count, 14);
        assert_eq!(verdict.closed_limit, 13);
    }

    #[test]
    fn rule_edge_to_unopened_and_later_row_fails_while_downward_open_edge_passes() {
        // M0 + M1 open, M2 gated: fchem-gym -> fchem-rung-meso must fail.
        let schedule_m1 = open_rows_up_to(committed_schedule(), RowId::M1);
        let meta_unopened = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg(
                "fchem-gym",
                "crates/fchem-gym/Cargo.toml",
                &[("fchem-rung-meso", Some("crates/fchem-rung-meso"))],
            ),
        ]);
        let v_fail = evaluate_schedule(&schedule_m1, &meta_unopened, &BTreeSet::new());
        assert!(!v_fail.is_ok());
        assert!(v_fail.has_rule(RuleKind::UnopenedOrLaterRowEdge));

        // Once M2 opens: fchem-gym (L5, M1) -> fchem-rung-meso (L3, M2) passes (downward composition root).
        let schedule_m2 = open_rows_up_to(committed_schedule(), RowId::M2);
        let meta_open = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg("fchem-rung-meso", "crates/fchem-rung-meso/Cargo.toml", &[]),
            pkg(
                "fchem-gym",
                "crates/fchem-gym/Cargo.toml",
                &[("fchem-rung-meso", Some("crates/fchem-rung-meso"))],
            ),
        ]);
        let v_pass = evaluate_schedule(&schedule_m2, &meta_open, &BTreeSet::new());
        assert!(v_pass.is_ok(), "downward open edge should pass: {v_pass}");

        // Non-composition-root earlier crate pointing to later open row must still fail.
        let meta_non_root = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg("fchem-rung-meso", "crates/fchem-rung-meso/Cargo.toml", &[]),
            pkg(
                "fchem-elements",
                "crates/fchem-elements/Cargo.toml",
                &[("fchem-rung-meso", Some("crates/fchem-rung-meso"))],
            ),
        ]);
        let v_non_root = evaluate_schedule(&schedule_m2, &meta_non_root, &BTreeSet::new());
        assert!(!v_non_root.is_ok());
        assert!(v_non_root.has_rule(RuleKind::UnopenedOrLaterRowEdge));

        // M3 open: fchem-gym (L5, M1) -> fchem-rung-md (L3, M3) passes once M3 opens.
        let schedule_m3 = open_rows_up_to(committed_schedule(), RowId::M3);
        let meta_m3 = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg("fchem-rung-md", "crates/fchem-rung-md/Cargo.toml", &[]),
            pkg(
                "fchem-gym",
                "crates/fchem-gym/Cargo.toml",
                &[("fchem-rung-md", Some("crates/fchem-rung-md"))],
            ),
        ]);
        assert!(evaluate_schedule(&schedule_m3, &meta_m3, &BTreeSet::new()).is_ok());
    }

    #[test]
    fn rule_probe_and_harness_dependencies_fail_and_clean_passes() {
        let schedule = committed_schedule();
        let meta_probe = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg(
                "fchem-elements",
                "crates/fchem-elements/Cargo.toml",
                &[("r002-tierb", Some("probes/r002-tierb"))],
            ),
        ]);
        let vp = evaluate_schedule(&schedule, &meta_probe, &BTreeSet::new());
        assert!(!vp.is_ok());
        assert!(vp.has_rule(RuleKind::ProbeOrHarnessDependency));

        let meta_harness = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg(
                "fchem-elements",
                "crates/fchem-elements/Cargo.toml",
                &[("tier-a-smoke", Some("tests/admission-smoke/tier-a-smoke"))],
            ),
        ]);
        let vh = evaluate_schedule(&schedule, &meta_harness, &BTreeSet::new());
        assert!(!vh.is_ok());
        assert!(vh.has_rule(RuleKind::ProbeOrHarnessDependency));

        let meta_clean = metadata_from_pkgs(vec![
            pkg("xtask", "xtask/Cargo.toml", &[]),
            pkg("fchem-elements", "crates/fchem-elements/Cargo.toml", &[]),
        ]);
        assert!(evaluate_schedule(&schedule, &meta_clean, &BTreeSet::new()).is_ok());
    }

    #[test]
    fn rule_third_live_probe_fails_and_two_live_probes_pass() {
        let schedule = committed_schedule();
        let meta = metadata_from_pkgs(vec![pkg("xtask", "xtask/Cargo.toml", &[])]);

        // Two committed live probes (matching on disk) pass.
        let two_disk: BTreeSet<String> = [
            "probes/r002-tierb".to_string(),
            "probes/w7-md-pilot".to_string(),
        ]
        .into_iter()
        .collect();
        let v_ok = evaluate_schedule(&schedule, &meta, &two_disk);
        assert!(v_ok.is_ok(), "two live probes must pass: {v_ok}");

        // An unregistered live probe on disk fails immediately.
        let mut three_disk = two_disk;
        three_disk.insert("probes/p3-extra".to_string());
        let v_third_disk = evaluate_schedule(&schedule, &meta, &three_disk);
        assert!(!v_third_disk.is_ok());
        assert!(v_third_disk.has_rule(RuleKind::ThirdLiveProbe));

        // Up to ADR_016_8_MAX_LIVE_PROBES (5 under ADR-125) registered live probes pass.
        let mut sched_cap = schedule.clone();
        let next_idx = sched_cap.probes.entries.len() + 1;
        for idx in next_idx..=ADR_016_8_MAX_LIVE_PROBES {
            sched_cap.probes.entries.push(crate::schedule::ProbeRecord {
                id: format!("p{idx}-extra"),
                path: format!("probes/p{idx}-extra"),
                status: ProbeStatus::Live,
                bet_or_gate: "BET-99".to_string(),
                expires_at: "M2".to_string(),
                adr: "ADR-125".to_string(),
                note: "registered slot within cap".to_string(),
            });
        }
        let v_at_cap = evaluate_schedule(&sched_cap, &meta, &BTreeSet::new());
        assert!(v_at_cap.is_ok(), "live probes at cap must pass: {v_at_cap}");

        // Exceeding the live-probe cap (6th registered live probe) fails.
        let mut sched_over = sched_cap;
        sched_over.probes.entries.push(crate::schedule::ProbeRecord {
            id: "p-over-cap".to_string(),
            path: "probes/p-over-cap".to_string(),
            status: ProbeStatus::Live,
            bet_or_gate: "BET-99".to_string(),
            expires_at: "M2".to_string(),
            adr: "ADR-016.8".to_string(),
            note: "planted over-cap probe".to_string(),
        });
        let v_third_sched = evaluate_schedule(&sched_over, &meta, &BTreeSet::new());
        assert!(!v_third_sched.is_ok());
        assert!(v_third_sched.has_rule(RuleKind::ThirdLiveProbe));

        // Declaring max_live > ADR_016_8_MAX_LIVE_PROBES also fails.
        let mut sched_bad_max = schedule;
        sched_bad_max.probes.max_live = ADR_016_8_MAX_LIVE_PROBES + 1;
        let v_bad_max = evaluate_schedule(&sched_bad_max, &meta, &BTreeSet::new());
        assert!(!v_bad_max.is_ok());
        assert!(v_bad_max.has_rule(RuleKind::ThirdLiveProbe));

        // Retiring r002-tierb frees its slot so at-cap live probes pass again (ADR-016.8).
        sched_over.probes.entries[0].status = ProbeStatus::Retired;
        let v_reused_slot = evaluate_schedule(&sched_over, &meta, &BTreeSet::new());
        assert!(
            v_reused_slot.is_ok(),
            "reusing a retired probe slot with <= cap live probes must pass: {v_reused_slot}"
        );
    }

    #[test]
    fn rule_adr_118_extraction_record_admits_fchem_core_without_breadth_count() {
        // All 13 M0 crates + extracted fchem-core (14 crates total + xtask).
        let base = committed_schedule();
        let mut pkgs = vec![pkg("xtask", "xtask/Cargo.toml", &[])];
        for c in &base.rows[0].crates {
            if c.name == "fchem-elements" {
                pkgs.push(pkg(
                    "fchem-elements",
                    "crates/fchem-elements/Cargo.toml",
                    &[("fchem-core", Some("crates/fchem-core"))],
                ));
            } else {
                pkgs.push(pkg(&c.name, &format!("crates/{}/Cargo.toml", c.name), &[]));
            }
        }
        pkgs.push(pkg("fchem-core", "crates/fchem-core/Cargo.toml", &[]));
        let meta = metadata_from_pkgs(pkgs);

        // Without the extraction record: fails as off-row + KILL-PORT-02 (and exceeds 13).
        let v_without = evaluate_schedule(&base, &meta, &BTreeSet::new());
        assert!(!v_without.is_ok());
        assert!(v_without.has_rule(RuleKind::OffRowCrate));
        assert!(v_without.has_rule(RuleKind::KillPort02));
        assert_eq!(v_without.breadth_count, 14);

        // With the pre-approved ADR-118 extraction record: accepted and NOT counted as breadth.
        let mut with_extraction = base;
        with_extraction.extractions.push(ExtractionRecord {
            source_crate: "fchem-elements".to_string(),
            extracted_crate: "fchem-core".to_string(),
            adr: "ADR-121".to_string(),
            minted_rows: vec![
                "§44.1".to_string(),
                "§44.2".to_string(),
                "§44.3".to_string(),
                "§54.11".to_string(),
                "§55.1".to_string(),
            ],
            row: RowId::M0,
            layer: Layer::L0,
            counts_as_breadth: false,
        });
        // Verify round-trip with extraction record included.
        let roundtripped =
            Schedule::parse(&with_extraction.to_toml_string()).expect("extraction round-trips");
        let v_with = evaluate_schedule(&roundtripped, &meta, &BTreeSet::new());
        assert!(v_with.is_ok(), "ADR-118 extraction should pass: {v_with}");
        assert_eq!(v_with.breadth_count, 13);
        assert_eq!(v_with.closed_limit, 13);
    }

    #[test]
    fn refuses_truncated_workspace_metadata_json() {
        let truncated = r#"{"workspace_root":"/workspace","workspace_members":["xtask"],"packages":[{"id":"xtask""#;
        let err = WorkspaceMetadata::parse_json(truncated).expect_err("truncated JSON must fail");
        assert!(err.to_string().contains("unreadable workspace metadata"));
    }

    #[test]
    fn property_order_independence_64_seeded_permutations_per_fixture() {
        // Seeded PRNG (SplitMix64); 64 permutations per fixture (BD-017.05).
        // Note: Passing proves permutation invariance over crate/edge/resolve orderings for these
        // fixtures; it does NOT prove completeness over arbitrary cargo metadata schemas.
        const SEED: u64 = 0x4643_4845_4D5F_0017;
        const CASES_PER_FIXTURE: usize = 64;

        let schedule_m0 = committed_schedule();
        let schedule_m2 = open_rows_up_to(committed_schedule(), RowId::M2);

        let fixtures: Vec<(&str, &Schedule, WorkspaceMetadata, BTreeSet<String>)> = vec![
            (
                "honest_m0_partial",
                &schedule_m0,
                metadata_from_pkgs(vec![
                    pkg("xtask", "xtask/Cargo.toml", &[]),
                    pkg("fchem-elements", "crates/fchem-elements/Cargo.toml", &[]),
                    pkg(
                        "fchem-formula",
                        "crates/fchem-formula/Cargo.toml",
                        &[("fchem-elements", Some("crates/fchem-elements"))],
                    ),
                    pkg(
                        "fchem-formulation",
                        "crates/fchem-formulation/Cargo.toml",
                        &[("fchem-elements", Some("crates/fchem-elements"))],
                    ),
                    pkg("fchem-molgraph", "crates/fchem-molgraph/Cargo.toml", &[]),
                    pkg("fchem-runtime", "crates/fchem-runtime/Cargo.toml", &[]),
                ]),
                BTreeSet::new(),
            ),
            (
                "multi_defect_planted",
                &schedule_m0,
                metadata_from_pkgs(vec![
                    pkg("xtask", "xtask/Cargo.toml", &[]),
                    pkg("fchem-gc", "crates/fchem-gc/Cargo.toml", &[]),
                    pkg(
                        "fchem-elements",
                        "crates/fchem-elements/Cargo.toml",
                        &[
                            ("r002-tierb", Some("probes/r002-tierb")),
                            ("tier-a-smoke", Some("tests/admission-smoke/tier-a-smoke")),
                            ("fchem-rung-meso", Some("crates/fchem-rung-meso")),
                        ],
                    ),
                    pkg("fchem-rung-gc", "crates/fchem-rung-gc/Cargo.toml", &[]),
                ]),
                [
                    "probes/r002-tierb".to_string(),
                    "probes/w7-md-pilot".to_string(),
                    "probes/p3-extra".to_string(),
                ]
                .into_iter()
                .collect(),
            ),
            (
                "downward_composition_root_m2",
                &schedule_m2,
                metadata_from_pkgs(vec![
                    pkg("xtask", "xtask/Cargo.toml", &[]),
                    pkg("fchem-io", "crates/fchem-io/Cargo.toml", &[]),
                    pkg("fchem-rung-meso", "crates/fchem-rung-meso/Cargo.toml", &[]),
                    pkg(
                        "fchem-durability",
                        "crates/fchem-durability/Cargo.toml",
                        &[],
                    ),
                    pkg("fchem-process", "crates/fchem-process/Cargo.toml", &[]),
                    pkg(
                        "fchem-gym",
                        "crates/fchem-gym/Cargo.toml",
                        &[
                            ("fchem-io", Some("crates/fchem-io")),
                            ("fchem-rung-meso", Some("crates/fchem-rung-meso")),
                            ("fchem-durability", Some("crates/fchem-durability")),
                            ("fchem-process", Some("crates/fchem-process")),
                        ],
                    ),
                ]),
                BTreeSet::new(),
            ),
        ];

        let mut rng = SplitMix64::new(SEED);
        for (name, sched, base_meta, probes) in &fixtures {
            let baseline = evaluate_schedule(sched, base_meta, probes);
            for case_idx in 0..CASES_PER_FIXTURE {
                let mut permuted = base_meta.clone();
                rng.shuffle(&mut permuted.workspace_members);
                rng.shuffle(&mut permuted.packages);
                for p in &mut permuted.packages {
                    rng.shuffle(&mut p.dependencies);
                }
                rng.shuffle(&mut permuted.resolve_nodes);
                for n in &mut permuted.resolve_nodes {
                    rng.shuffle(&mut n.deps);
                }
                let got = evaluate_schedule(sched, &permuted, probes);
                assert_eq!(
                    baseline, got,
                    "order-independence mismatch on fixture `{name}` (seed={SEED:#018x}, case={case_idx}, member_order={:?})\nbaseline: {baseline}\ngot: {got}",
                    permuted.workspace_members
                );
            }
        }
    }
}

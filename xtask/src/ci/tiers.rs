//! Stratified Tier A / B / C merge-lane orchestration, single-pass shared workspace metadata,
//! and Tropical / Max-Plus compositional latency envelopes (BD-027.28; plan §46.5, §47.5, RULE 1.1;
//! Alien-Artifact Family 11).
//!
//! Merge-lane stratification preserves EVERY registered check while eliminating redundant work:
//! - **Tier A** (fast static & registry firewall, 0 `cargo` spawns): runs EVERY Tier-A check to
//!   completion before Tier B so all static failures surface together without masking.
//! - **Tier B** (single-pass `cargo metadata --format-version 1 --locked --offline`): runs metadata once per present
//!   workspace and lane, and shares `--metadata` across all 10 metadata-consuming checks.
//! - **Tier C** (shared closure-keyed rustdoc JSON cache across `check-color` & `check-ratchet`,
//!   plus compiled/external suites and `journeys`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_runtime_identity::KNOWN_WORKSPACES;
use crate::journey::b3::digest;
use crate::json::format_json_string as jstr;

use super::lanes::LANE_TIMEOUT_S;
use super::registry::{Entry, Kind};

/// Merge-lane execution tier (BD-027.28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MergeTier {
    /// Zero-cargo static/registry/plan/closure/liveness firewall.
    TierA,
    /// Shared single-pass `cargo metadata` checks.
    TierB,
    /// Shared closure-keyed rustdoc (`check-color` + `check-ratchet`) and compiled/external suites.
    TierC,
}

impl MergeTier {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TierA => "tier-a",
            Self::TierB => "tier-b",
            Self::TierC => "tier-c",
        }
    }
}

/// How a Tier-B/Tier-C xtask subcommand receives pre-computed metadata JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataArgKind {
    /// Does not take `--metadata`.
    None,
    /// Takes `--metadata <main_metadata.json>`.
    MainPath,
    /// Takes `--metadata <ws>=<ws_metadata.json>` for each present workspace.
    WorkspaceMap,
}

/// The exact 10 Tier-B metadata-consuming merge checks (BD-027.28).
pub const TIER_B_CHECKS: &[&str] = &[
    "check-schedule",
    "check-scope",
    "check-contracts",
    "check-layers",
    "journey-schema-lint",
    "check-oracles",
    "check-licenses",
    "check-stack-lock",
    "check-substrate",
    "check-runtime-identity",
];

/// The exact 9 Tier-C rustdoc/compiled/external merge checks (BD-027.28).
pub const TIER_C_CHECKS: &[&str] = &[
    "check-color",
    "check-ratchet",
    "web-gates",
    "formula-balance",
    "weighed-recipe",
    "exposure-history",
    "alkane-census",
    "bridge-edges",
    "journeys",
];

/// Classify a registered check into `TierA`, `TierB`, or `TierC`.
#[must_use]
pub fn classify(entry: &Entry) -> MergeTier {
    if TIER_B_CHECKS.contains(&entry.name) {
        return MergeTier::TierB;
    }
    if TIER_C_CHECKS.contains(&entry.name)
        || matches!(
            entry.kind,
            Kind::Battery { .. } | Kind::Bridge { .. } | Kind::WebGates | Kind::Journeys
        )
    {
        return MergeTier::TierC;
    }
    MergeTier::TierA
}

/// How `entry` accepts shared `--metadata`, if at all. `check-stack-lock` compares two revisions in this lane, and
/// that comparison resolves every workspace, probes included, itself.
#[must_use]
pub fn metadata_arg_kind(entry_name: &str) -> MetadataArgKind {
    match entry_name {
        "check-schedule"
        | "check-scope"
        | "check-contracts"
        | "check-layers"
        | "journey-schema-lint"
        | "check-oracles"
        | "check-licenses"
        | "check-color"
        | "check-ratchet" => MetadataArgKind::MainPath,
        "check-substrate" | "check-runtime-identity" => MetadataArgKind::WorkspaceMap,
        _ => MetadataArgKind::None,
    }
}

/// Whether `entry` accepts a shared `--rustdoc-dir DIR` populated by the Tier-C rustdoc cache.
#[must_use]
pub fn accepts_rustdoc_dir(entry_name: &str) -> bool {
    matches!(entry_name, "check-color" | "check-ratchet")
}

/// This lane's `cargo metadata --format-version 1 --locked --offline` output, one file per workspace.
#[derive(Debug, Clone, Default)]
pub struct CachedMetadataSet {
    paths: BTreeMap<String, PathBuf>,
}

impl CachedMetadataSet {
    #[must_use]
    pub fn main_path(&self) -> Option<&Path> {
        self.paths.get("main").map(PathBuf::as_path)
    }

    #[must_use]
    pub fn workspace_paths(&self) -> &BTreeMap<String, PathBuf> {
        &self.paths
    }
}

/// Run `cargo metadata` once for every present known workspace (`main`, `harness`, `worker`, `mcp`) and write each
/// answer to `out_dir` under its own digest.
///
/// An answer is never reused by a later lane. It depends on every member manifest and on the target files cargo
/// discovers, none of which `Cargo.lock` records (a dev-dependency that becomes a normal one leaves it unchanged), and
/// asking again takes about a second.
///
/// # Errors
/// `cargo metadata` fails or `out_dir` is unwritable.
pub fn prepare_metadata(root: &Path, cargo: &Path, out_dir: &Path) -> Result<CachedMetadataSet, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("mkdir `{}`: {e}", out_dir.display()))?;
    let mut out = CachedMetadataSet::default();
    for (name, rel) in KNOWN_WORKSPACES {
        let dir = if rel == "." {
            root.to_path_buf()
        } else {
            root.join(rel)
        };
        if !dir.join("Cargo.toml").is_file() {
            continue;
        }
        let run = Command::new(cargo)
            .args(["metadata", "--format-version", "1", "--locked", "--offline"])
            .current_dir(&dir)
            .output()
            .map_err(|e| format!("spawn `cargo metadata` in `{}`: {e}", dir.display()))?;
        if !run.status.success() {
            return Err(format!(
                "`cargo metadata --format-version 1 --locked --offline` in `{}` exited {}: {}",
                dir.display(),
                run.status,
                String::from_utf8_lossy(&run.stderr).trim()
            ));
        }
        let d = digest(&run.stdout);
        let hex = d.strip_prefix("b3:").unwrap_or(&d);
        let file = out_dir.join(format!("meta-{name}-{hex}.json"));
        let tmp = out_dir.join(format!("meta-{name}-{hex}.json.tmp.{}", std::process::id()));
        std::fs::write(&tmp, &run.stdout).map_err(|e| format!("write `{}`: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &file).map_err(|e| format!("rename `{}`: {e}", file.display()))?;
        out.paths.insert((*name).to_owned(), file);
    }
    Ok(out)
}

/// One node in the CI stage DAG for Tropical / Max-Plus latency composition (`Family 11`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageDuration {
    name: String,
    deps: Vec<String>,
    duration_ms: u64,
}

impl StageDuration {
    #[must_use]
    pub fn new(name: impl Into<String>, deps: Vec<String>, duration_ms: u64) -> Self {
        Self {
            name: name.into(),
            deps,
            duration_ms,
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn deps(&self) -> &[String] {
        &self.deps
    }

    #[must_use]
    pub const fn duration_ms(&self) -> u64 {
        self.duration_ms
    }
}

/// Compositional Tropical / Max-Plus DAG critical-path latency certificate against `RULE 1.1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TropicalLatencyCertificate {
    critical_path_ms: u64,
    budget_ms: u64,
    headroom_ms: i64,
    within_budget: bool,
    bottleneck_stage: String,
    bottleneck_ms: u64,
    critical_path: Vec<String>,
}

impl TropicalLatencyCertificate {
    #[must_use]
    pub const fn critical_path_ms(&self) -> u64 {
        self.critical_path_ms
    }

    #[must_use]
    pub const fn budget_ms(&self) -> u64 {
        self.budget_ms
    }

    #[must_use]
    pub const fn headroom_ms(&self) -> i64 {
        self.headroom_ms
    }

    #[must_use]
    pub const fn within_budget(&self) -> bool {
        self.within_budget
    }

    #[must_use]
    pub fn bottleneck_stage(&self) -> &str {
        &self.bottleneck_stage
    }

    #[must_use]
    pub const fn bottleneck_ms(&self) -> u64 {
        self.bottleneck_ms
    }

    #[must_use]
    pub fn critical_path(&self) -> &[String] {
        &self.critical_path
    }

    /// Canonical compact JSON encoding for §56.0 CI lane logs.
    #[must_use]
    pub fn to_json(&self) -> String {
        let path_json: Vec<String> = self.critical_path.iter().map(|s| jstr(s)).collect();
        format!(
            "{{\"schema\":\"fchem.tropical-latency.v1\",\"critical_path_ms\":{},\"budget_ms\":{},\"headroom_ms\":{},\"within_budget\":{},\"bottleneck_stage\":{},\"bottleneck_ms\":{},\"critical_path\":[{}]}}",
            self.critical_path_ms,
            self.budget_ms,
            self.headroom_ms,
            self.within_budget,
            jstr(&self.bottleneck_stage),
            self.bottleneck_ms,
            path_json.join(",")
        )
    }
}

/// Evaluate exact Max-Plus (`⊕ = max`, `⊗ = +`) critical-path duration over `stages`
/// against `budget_ms` (capped at `RULE 1.1`'s `LANE_TIMEOUT_S * 1000` ms).
///
/// # Errors
/// Unknown dependency, duplicate stage name, or cycle in `stages`.
pub fn compute_tropical_certificate(
    stages: &[StageDuration],
    budget_ms: u64,
) -> Result<TropicalLatencyCertificate, String> {
    let cap_ms = LANE_TIMEOUT_S.saturating_mul(1000);
    let effective_budget = budget_ms.min(cap_ms);
    let mut by_name: BTreeMap<&str, &StageDuration> = BTreeMap::new();
    for s in stages {
        if by_name.insert(s.name(), s).is_some() {
            return Err(format!("duplicate tropical stage `{}`", s.name()));
        }
    }
    let mut indeg: BTreeMap<&str, usize> = BTreeMap::new();
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for s in stages {
        indeg.insert(s.name(), s.deps().len());
        for d in s.deps() {
            if !by_name.contains_key(d.as_str()) {
                return Err(format!("stage `{}` depends on unknown `{d}`", s.name()));
            }
            children.entry(d.as_str()).or_default().push(s.name());
        }
    }
    let mut ready: BTreeSet<&str> = indeg
        .iter()
        .filter(|(_, deg)| **deg == 0)
        .map(|(n, _)| *n)
        .collect();
    let mut finish: BTreeMap<&str, u64> = BTreeMap::new();
    let mut pred: BTreeMap<&str, Option<&str>> = BTreeMap::new();
    let mut visited = 0_usize;

    while let Some(name) = ready.pop_first() {
        visited += 1;
        let stage = by_name[name];
        let mut best_dep: Option<(&str, u64)> = None;
        for d in stage.deps() {
            let df = finish[d.as_str()];
            if best_dep.is_none_or(|(_, prev)| df > prev) {
                best_dep = Some((d.as_str(), df));
            }
        }
        let start = best_dep.map_or(0, |(_, f)| f);
        finish.insert(name, start.saturating_add(stage.duration_ms()));
        pred.insert(name, best_dep.map(|(d, _)| d));
        if let Some(nexts) = children.get(name) {
            for &ch in nexts {
                let deg = indeg.get_mut(ch).expect("present");
                *deg -= 1;
                if *deg == 0 {
                    ready.insert(ch);
                }
            }
        }
    }
    if visited != stages.len() {
        return Err("cycle detected in tropical stage DAG".to_owned());
    }

    let Some((&end_name, &critical_path_ms)) = finish
        .iter()
        .max_by(|(na, fa), (nb, fb)| fa.cmp(fb).then_with(|| nb.cmp(na)))
    else {
        return Ok(TropicalLatencyCertificate {
            critical_path_ms: 0,
            budget_ms: effective_budget,
            headroom_ms: effective_budget.min(i64::MAX as u64) as i64,
            within_budget: true,
            bottleneck_stage: "none".to_owned(),
            bottleneck_ms: 0,
            critical_path: Vec::new(),
        });
    };

    let mut path = Vec::new();
    let mut cur = Some(end_name);
    while let Some(n) = cur {
        path.push(n.to_owned());
        cur = pred.get(n).copied().flatten();
    }
    path.reverse();

    let (bottleneck_stage, bottleneck_ms) = path
        .iter()
        .map(|n| (n.clone(), by_name[n.as_str()].duration_ms()))
        .max_by(|(na, da), (nb, db)| da.cmp(db).then_with(|| nb.cmp(na)))
        .unwrap_or_else(|| ("none".to_owned(), 0));

    let headroom_ms = (effective_budget.min(i64::MAX as u64) as i64)
        .saturating_sub(critical_path_ms.min(i64::MAX as u64) as i64);
    Ok(TropicalLatencyCertificate {
        critical_path_ms,
        budget_ms: effective_budget,
        headroom_ms,
        within_budget: critical_path_ms <= effective_budget,
        bottleneck_stage,
        bottleneck_ms,
        critical_path: path,
    })
}

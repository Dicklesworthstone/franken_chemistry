//! Shared-rev rule and probe-retirement discovery (§41.6 rules 5–6; BD-605.02; G-SUB-105(c)).
//!
//! Enforces one rev per upstream project across all workspaces in the same `[[foundation]]`
//! workspace scope (main, worker, `tests/admission-smoke/`, `tests/admission-smoke/a-star-check/`,
//! and active probes), while keeping `adapters/mcp/` (FD-28 `asupersync =0.6.2`) scoped apart
//! from FD-16 (`workspaces = ["main", "worker"]`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::registry_toml::{TomlValue, parse_toml};

use super::FdRow;

pub(super) fn retirement_paths(repo_root: &Path, probe_name: &str) -> [PathBuf; 2] {
    [
        repo_root
            .join("docs/delivery/probe-retirement")
            .join(format!("{probe_name}.toml")),
        repo_root
            .join("probes")
            .join(probe_name)
            .join("RETIRED.toml"),
    ]
}

/// Return true ONLY when an explicit probe retirement/archival record marks `retired = true`
/// and does not record an `Unavailable` G-WK-01 alone (fail-closed: §41.6 rule 6, R6 review).
#[must_use]
pub fn is_probe_retired(repo_root: &Path, probe_name: &str) -> bool {
    for path in retirement_paths(repo_root, probe_name) {
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(root) = parse_toml(&raw) else {
            continue;
        };
        let retired = matches!(root.get("retired"), Some(TomlValue::Bool(true)));
        let status = root.get("status").and_then(TomlValue::as_str).unwrap_or("");
        if retired && !status.eq_ignore_ascii_case("unavailable") {
            return true;
        }
    }
    false
}

/// Discover active admission-smoke harnesses and non-retired probes on disk.
#[must_use]
pub fn discover_admission_and_active_probes(repo_root: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let smoke_root = repo_root.join("tests/admission-smoke");
    if smoke_root.join("Cargo.toml").is_file() || smoke_root.join("Cargo.lock").is_file() {
        out.push(("smoke:admission".to_owned(), smoke_root.clone()));
    }
    let a_star = smoke_root.join("a-star-check");
    if a_star.join("Cargo.toml").is_file() || a_star.join("Cargo.lock").is_file() {
        out.push(("smoke:a-star-check".to_owned(), a_star));
    }
    let probes = repo_root.join("probes");
    if let Ok(rd) = std::fs::read_dir(&probes) {
        for entry in rd.flatten() {
            if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                continue;
            }
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_probe_retired(repo_root, &name) {
                continue;
            }
            if p.join("Cargo.toml").is_file() || p.join("Cargo.lock").is_file() {
                out.push((format!("probe:{name}"), p));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Whether `ws` belongs to `row`'s declared workspace scope (including admission harnesses and
/// active probes for rows covering `main` or `worker`).
#[must_use]
pub fn workspace_in_row_scope(ws: &str, row: &FdRow) -> bool {
    if row.workspaces.is_empty() {
        return true;
    }
    if row.workspaces.iter().any(|w| w == ws) {
        return true;
    }
    // Normalized alias: `adapters/mcp` <-> `mcp`.
    if ws == "mcp" && row.workspaces.iter().any(|w| w == "adapters/mcp") {
        return true;
    }
    if ws == "adapters/mcp" && row.workspaces.iter().any(|w| w == "mcp") {
        return true;
    }
    (ws == "annex" && row.workspaces.iter().any(|w| w == "main"))
        || (ws == "harness" || ws.starts_with("smoke:") || ws.starts_with("probe:"))
            && row.workspaces.iter().any(|w| w == "main" || w == "worker")
}

/// Scope key under which `(repo, rev)` observations must agree across workspaces.
///
/// Foundation rows for the same upstream repo with disjoint `workspaces` (such as FD-16
/// `asupersync` in `["main", "worker"]` vs FD-28 `asupersync` in `["mcp"]`) receive distinct
/// scope keys so ADR-008's dual asupersync pins do not conflict.
#[must_use]
pub fn shared_rev_scope_key(ws: &str, repo: &str, pkg_name: &str, rows: &[FdRow]) -> String {
    for row in rows {
        if row.owns_crate(pkg_name) && workspace_in_row_scope(ws, row) {
            let mut scope: Vec<&str> = row
                .workspaces
                .iter()
                .map(|w| {
                    if w == "adapters/mcp" {
                        "mcp"
                    } else {
                        w.as_str()
                    }
                })
                .collect();
            scope.sort_unstable();
            scope.dedup();
            if scope.is_empty() {
                return repo.to_owned();
            }
            return format!("{repo}[{}]", scope.join(","));
        }
    }
    // Fallback for workspace-isolated MCP adapter when no explicit FD-28 row is listed yet.
    if ws == "mcp" || ws == "adapters/mcp" {
        return format!("{repo}[mcp]");
    }
    repo.to_owned()
}

/// Report any scope key with more than one distinct observed git revision.
#[must_use]
pub fn evaluate_shared_revs(
    shared_revs: &BTreeMap<String, BTreeSet<(String, String)>>,
) -> Vec<(String, Vec<String>)> {
    let mut drifts = Vec::new();
    for (scope, revs_and_owners) in shared_revs {
        let distinct: BTreeSet<&str> = revs_and_owners.iter().map(|(r, _)| r.as_str()).collect();
        if distinct.len() > 1 {
            let owners: Vec<String> = revs_and_owners
                .iter()
                .map(|(r, o)| format!("{o}@{r}"))
                .collect();
            drifts.push((scope.clone(), owners));
        }
    }
    drifts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, name: &str, crates: &[&str], workspaces: &[&str]) -> FdRow {
        FdRow {
            id: id.into(),
            name: name.into(),
            crates: crates.iter().map(|s| (*s).into()).collect(),
            posture: "consume".into(),
            tier: None,
            workspaces: workspaces.iter().map(|s| (*s).into()).collect(),
            source: None,
            worker_source: None,
            rev: Some("aaaa".into()),
            deps_clone_blake3: None,
            normal_build_inputs_blake3: None,
            confined_to: Vec::new(),
            worker_confined_to: Vec::new(),
            crate_confinement: BTreeMap::new(),
            dev_confined_to: BTreeMap::new(),
            dev_only: false,
        }
    }

    #[test]
    fn mcp_fd28_stays_isolated_from_fd16_main_worker_scope() {
        let rows = vec![
            row("FD-16", "asupersync", &["asupersync"], &["main", "worker"]),
            row("FD-28", "asupersync", &["asupersync"], &["mcp"]),
        ];
        let k_main = shared_rev_scope_key("main", "asupersync", "asupersync", &rows);
        let k_worker = shared_rev_scope_key("worker", "asupersync", "asupersync", &rows);
        let k_mcp = shared_rev_scope_key("mcp", "asupersync", "asupersync", &rows);
        assert_eq!(k_main, k_worker);
        assert_ne!(k_main, k_mcp);
    }

    #[test]
    fn unavailable_status_never_retires_a_probe() {
        let root =
            std::env::temp_dir().join(format!("fchem_probe_retire_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("docs/delivery/probe-retirement");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("r002-tierb.toml"),
            "retired = true\nstatus = \"Unavailable\"\n",
        )
        .unwrap();
        assert!(!is_probe_retired(&root, "r002-tierb"));

        std::fs::write(
            dir.join("r002-tierb.toml"),
            "retired = true\nstatus = \"retired\"\n",
        )
        .unwrap();
        assert!(is_probe_retired(&root, "r002-tierb"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

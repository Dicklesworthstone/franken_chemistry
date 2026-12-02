//! The singleton rule (BD-006.01, folded into `check-substrate` by BD-019.01; plan §42.7, §50.1 G-SUB-02,
//! INV-SUB-03, `[production_gate]` of §41.5).
//!
//! Per present workspace, over its resolved graph:
//! - **count**: the packages named `asupersync` satisfy the workspace's mode from `registries/runtime-identity.toml`
//!   (`exactly-one`, or `at-most-one` for `main` before BD-029). A workspace with no row is a finding and is counted
//!   under `exactly-one` (fail-closed). Two ids fail in both modes; zero fails only `exactly-one`.
//! - **closure**: each member the row names `asupersync_free` (the harness's `tier-a-smoke`, FD-20) has no asupersync
//!   in its resolved closure, walked over every edge of every kind and platform (the strictest reading). A named member
//!   the graph lacks is a finding: the query cannot run, so it cannot pass. A hit takes FD-20's §41.3 fallback
//!   (in-house ring perception), which the finding names.
//! - **fs-\***: no package name starting `fs-` appears twice (a git-vs-path split, two versions, two sources).
//!
//! The approved-id comparison is `check-runtime-identity`'s; the lock-unchanged check is the live loader's
//! ([`super::Rule::LockChanged`]).

use std::collections::BTreeMap;

use super::meta::any_edge;
use super::{Finding, Rule, SubstrateInput, WorkspaceInput, WorkspaceReport};
use crate::check_runtime_identity::Mode;

/// The singleton findings and the workspace summary.
#[must_use]
pub fn check(input: &SubstrateInput, ws: &WorkspaceInput) -> (Vec<Finding>, WorkspaceReport) {
    let mut out = Vec::new();
    let row = input
        .identity
        .as_ref()
        .ok()
        .and_then(|r| r.rows.get(&ws.name));
    let mode = match row {
        Some(r) => r.mode,
        None => {
            out.push(Finding::new(
                Rule::NoIdentityRow,
                &ws.name,
                None,
                None,
                format!(
                    "no `{}` row in registries/runtime-identity.toml{}: the mode is unknown, counted under \
                     `exactly-one`",
                    ws.name,
                    input
                        .identity
                        .as_ref()
                        .err()
                        .map_or_else(String::new, |e| format!(" ({e})"))
                ),
            ));
            Mode::ExactlyOne
        }
    };
    out.extend(count(&ws.name, &ws.meta, mode));
    if let Some(r) = row {
        out.extend(closure(&ws.name, &ws.meta, &r.asupersync_free));
    }
    out.extend(fs_duplicates(&ws.name, &ws.meta));
    let report = WorkspaceReport {
        workspace: ws.name.clone(),
        asupersync: ws
            .meta
            .named("asupersync")
            .iter()
            .map(|p| p.label())
            .collect(),
        mode: mode.name().to_owned(),
        crates: ws.crates.len(),
        packages: ws.meta.packages.len(),
    };
    (out, report)
}

/// The count predicate under `mode`.
#[must_use]
pub fn count(ws: &str, meta: &super::meta::SubMeta, mode: Mode) -> Vec<Finding> {
    let found = meta.named("asupersync");
    if mode.admits(found.len()) {
        return Vec::new();
    }
    let ids: Vec<String> = found.iter().map(|p| format!("`{}`", p.id)).collect();
    vec![Finding::new(
        Rule::SingletonCount,
        ws,
        None,
        None,
        format!(
            "{} asupersync package id(s) under `{}`{}{}",
            found.len(),
            mode.name(),
            if ids.is_empty() {
                String::new()
            } else {
                format!(": {}", ids.join(", "))
            },
            if found.len() > 1 {
                "; two ids split `Cx` (C051): hold the pin, KILL-SUB-02 if the skew is structural (§41.6)"
            } else {
                ""
            }
        ),
    )]
}

/// The closure query for each `asupersync_free` member.
#[must_use]
pub fn closure(ws: &str, meta: &super::meta::SubMeta, free: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    for m in free {
        let Some(member) = meta.member(m) else {
            out.push(Finding::new(
                Rule::SingletonClosure,
                ws,
                Some(m),
                None,
                format!("`{m}` is named asupersync-free but is not a member: the closure query cannot run"),
            ));
            continue;
        };
        if let Some(path) = meta.path_to(&member.id, "asupersync", &any_edge) {
            out.push(Finding::new(
                Rule::SingletonClosure,
                ws,
                Some(m),
                None,
                format!(
                    "asupersync in `{m}`'s resolved closure via {}: FD-20's zero-asupersync closure fails and FD-20 \
                     takes its §41.3 fallback (in-house ring perception)",
                    path.join(" -> ")
                ),
            ));
        }
    }
    out
}

/// No fs-\* package name twice.
#[must_use]
pub fn fs_duplicates(ws: &str, meta: &super::meta::SubMeta) -> Vec<Finding> {
    let mut by_name: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for p in meta.packages.values() {
        if p.name.starts_with("fs-") {
            by_name.entry(&p.name).or_default().push(p.label());
        }
    }
    by_name
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(name, ids)| {
            Finding::new(
                Rule::FsDuplicate,
                ws,
                Some(name),
                None,
                format!(
                    "`{name}` resolves to {} packages ({}): `[production_gate] at_most_one_per_name` (§41.5)",
                    ids.len(),
                    ids.join("; ")
                ),
            )
        })
        .collect()
}

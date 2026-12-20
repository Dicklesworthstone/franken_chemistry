//! Evaluator for `xtask check-stack-lock` (BD-020).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use crate::check_substrate::meta::SubMeta;
use crate::check_substrate::packages::{FRANKEN_ORG, FRANKEN_REPOS};
use crate::journey::b3::digest;

use super::{
    CargoLockPkg, FdRow, StackLockInput, integrity, parse_cargo_lock, parse_stack_manifest,
    parse_upstream_frankensim_rev, shared_rev,
};

/// Canonical finding rule identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Format,
    LockChanged,
    RevLessSource,
    LockRevMismatch,
    SharedRevDrift,
    Confinement,
    LockDrift,
    UpstreamLock,
    DepsHead,
    Integrity,
}

impl Rule {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Rule::Format => "stack-lock/format",
            Rule::LockChanged => "stack-lock/lock-rewritten",
            Rule::RevLessSource => "stack-lock/rev-less-source",
            Rule::LockRevMismatch => "stack-lock/lock-rev-mismatch",
            Rule::SharedRevDrift => "stack-lock/shared-rev-drift",
            Rule::Confinement => "stack-lock/confinement",
            Rule::LockDrift => "stack-lock/lock-drift",
            Rule::UpstreamLock => "stack-lock/upstream-lock",
            Rule::DepsHead => "stack-lock/deps-head",
            Rule::Integrity => "stack-lock/integrity",
        }
    }
}

/// One blocking finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub workspace: String,
    pub subject: String,
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}] `{}`: {}",
            self.rule.as_str(),
            self.workspace,
            self.subject,
            self.detail
        )
    }
}

/// Complete check verdict.
#[derive(Debug, Clone, Default)]
pub struct Verdict {
    pub workspaces_checked: usize,
    pub rows_checked: usize,
    pub findings: Vec<Finding>,
}

impl Verdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

fn push(
    out: &mut Vec<Finding>,
    rule: Rule,
    workspace: &str,
    subject: impl Into<String>,
    detail: impl Into<String>,
) {
    out.push(Finding {
        rule,
        workspace: workspace.to_owned(),
        subject: subject.into(),
        detail: detail.into(),
    });
}

fn git_repo_and_rev(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix(FRANKEN_ORG)?;
    let (repo_part, q) = rest.split_once('?')?;
    let repo = repo_part.strip_suffix(".git").unwrap_or(repo_part);
    let rev = q
        .split('&')
        .find_map(|p| p.strip_prefix("rev="))
        .map(|v| v.split('#').next().unwrap_or(v))?;
    Some((repo, rev))
}

fn git_base_and_rev(source: &str) -> Option<(&str, &str)> {
    let (before_frag, _) = source.split_once('#').unwrap_or((source, ""));
    let (base, q) = before_frag.split_once('?')?;
    let rev = q.split('&').find_map(|p| p.strip_prefix("rev="))?;
    Some((base.strip_suffix(".git").unwrap_or(base), rev))
}

fn check_lock_bytes(
    ws: &str,
    before: Option<&[u8]>,
    after: Option<&[u8]>,
    out: &mut Vec<Finding>,
) -> Option<String> {
    match (before, after) {
        (Some(b), Some(a)) if b == a => String::from_utf8(a.to_vec()).ok().or_else(|| {
            push(out, Rule::Format, ws, "Cargo.lock", "non-UTF-8 Cargo.lock");
            None
        }),
        (Some(b), Some(a)) => {
            push(
                out,
                Rule::LockChanged,
                ws,
                "Cargo.lock",
                format!(
                    "`--locked` run changed committed Cargo.lock ({} -> {})",
                    digest(b),
                    digest(a)
                ),
            );
            None
        }
        (Some(b), None) => {
            push(
                out,
                Rule::LockChanged,
                ws,
                "Cargo.lock",
                format!("committed Cargo.lock disappeared ({})", digest(b)),
            );
            None
        }
        (None, _) => {
            push(
                out,
                Rule::LockChanged,
                ws,
                "Cargo.lock",
                "missing committed Cargo.lock",
            );
            None
        }
    }
}

fn path_pkg_verified_in_deps(
    ws: &str,
    pkg: &CargoLockPkg,
    repo_name: &str,
    expected_rev: &str,
    deps_heads: &BTreeMap<String, String>,
    meta: Option<&SubMeta>,
) -> bool {
    if deps_heads.get(repo_name).map(String::as_str) != Some(expected_rev) {
        return false;
    }
    let Some(meta) = meta else {
        return false;
    };
    let suffix = if ws == "worker" {
        "/workers/fsim-worker".to_owned()
    } else if let Some(name) = ws.strip_prefix("probe:") {
        format!("/probes/{name}")
    } else {
        return false;
    };
    let ws_root = meta.workspace_root.replace('\\', "/");
    let Some(repo_root) = ws_root.trim_end_matches('/').strip_suffix(&suffix) else {
        return false;
    };
    let prefix = format!("{repo_root}/.deps/{repo_name}/");
    let mut paths = meta
        .packages
        .values()
        .filter(|p| p.name == pkg.name && p.source.is_none());
    let Some(p) = paths.next() else { return false };
    let mp = p.manifest_path.replace('\\', "/");
    paths.next().is_none()
        && p.version == pkg.version
        && mp.starts_with(&prefix)
        && mp.ends_with("/Cargo.toml")
        && !mp.split('/').any(|seg| matches!(seg, "." | ".."))
}

/// Detect Cargo `--locked` stale lockfile refusal messages so root-cause reporting stays distinct
/// from downstream path-pin verification failures (`BD-027.19`).
#[must_use]
pub fn is_stale_lock_metadata_error(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("needs to be updated")
        || (lower.contains("--locked") && lower.contains("lock"))
        || lower.contains("cargo.lock")
}

fn check_lock_packages(
    ws: &str,
    pkgs: &[CargoLockPkg],
    rows: &[FdRow],
    deps_heads: &BTreeMap<String, String>,
    meta: Result<&SubMeta, &str>,
    shared_revs: &mut BTreeMap<String, BTreeSet<(String, String)>>,
    out: &mut Vec<Finding>,
) {
    for pkg in pkgs {
        if let Some(src) = &pkg.source
            && let Some((repo, rev)) = git_repo_and_rev(src)
            && FRANKEN_REPOS.contains(&repo)
        {
            let scope = shared_rev::shared_rev_scope_key(ws, repo, &pkg.name, rows);
            shared_revs
                .entry(scope)
                .or_default()
                .insert((rev.to_owned(), format!("{ws}:{}", pkg.name)));
        }
        for row in rows.iter().filter(|r| r.owns_crate(&pkg.name)) {
            let Some(expected_rev) = row.rev.as_deref() else {
                if pkg.source.is_some() {
                    push(
                        out,
                        Rule::RevLessSource,
                        ws,
                        &pkg.name,
                        format!(
                            "Cargo.lock resolves `{}` to `{}` on rev-less row `{}`",
                            pkg.name,
                            pkg.source.as_deref().unwrap_or(""),
                            row.id
                        ),
                    );
                }
                continue;
            };
            if ws == "worker"
                && row.worker_source.as_deref() == Some("path:.deps/asupersync")
                && let Some(src) = &pkg.source
            {
                push(
                    out,
                    Rule::LockRevMismatch,
                    ws,
                    &pkg.name,
                    format!(
                        "worker `{}` uses `{src}` instead of `path:.deps/asupersync` (§41.5)",
                        pkg.name
                    ),
                );
                continue;
            }
            if !shared_rev::workspace_in_row_scope(ws, row) {
                continue;
            }
            let Some(expected_src) = row.source.as_deref() else {
                continue;
            };
            let actual = pkg.source.as_deref().unwrap_or("path");
            let expected_base = expected_src.strip_suffix(".git").unwrap_or(expected_src);
            if pkg.source.is_none() && (ws == "worker" || ws.starts_with("probe:")) {
                if path_pkg_verified_in_deps(ws, pkg, &row.name, expected_rev, deps_heads, meta.ok()) {
                    if FRANKEN_REPOS.contains(&row.name.as_str()) {
                        let scope =
                            shared_rev::shared_rev_scope_key(ws, &row.name, &pkg.name, rows);
                        shared_revs
                            .entry(scope)
                            .or_default()
                            .insert((expected_rev.to_owned(), format!("{ws}:{}", pkg.name)));
                    }
                    continue;
                }
                let detail = match meta {
                    Err(meta_err)
                        if deps_heads.get(&row.name).map(String::as_str) == Some(expected_rev) =>
                    {
                        format!(
                            "row `{}` pins `{expected_src}?rev={expected_rev}` and `.deps/{}` HEAD matches, \
                             but path verification could not run because metadata load failed ({meta_err})",
                            row.id, row.name
                        )
                    }
                    _ => format!(
                        "row `{}` pins `{expected_src}?rev={expected_rev}` and Cargo.lock has `path`, \
                         but `.deps/{}` HEAD, workspace, version or manifest_path did not match the pin",
                        row.id, row.name
                    ),
                };
                push(out, Rule::LockRevMismatch, ws, &pkg.name, detail);
                continue;
            }
            let rev_ok = git_base_and_rev(actual)
                .is_some_and(|(base, rev)| base == expected_base && rev == expected_rev);
            if !rev_ok {
                push(
                    out,
                    Rule::LockRevMismatch,
                    ws,
                    &pkg.name,
                    format!(
                        "row `{}` pins `{expected_src}?rev={expected_rev}` but Cargo.lock has `{actual}`",
                        row.id
                    ),
                );
            }
        }
    }
}

fn check_confinement(ws: &str, meta: &SubMeta, rows: &[FdRow], out: &mut Vec<Finding>) {
    // Off-graph probe and admission-smoke workspaces are excluded from the root Cargo workspace
    // and are not governed by `main`'s `confined_to` or `worker`'s `worker_confined_to` lists
    // (ADR-125, §41.6). Rev pinning, shared-rev agreement (G-SUB-105(c)), `.deps/` integrity
    // (G-SUB-105(a)), and lock immutability still run on them.
    if ws.starts_with("probe:") || ws.starts_with("smoke:") {
        return;
    }
    // A path dependency can name a foundation crate just as a member can
    // (§41.5, e.g. fchem-wire in the worker).
    for member in meta.packages.values() {
        if !member.name.starts_with("fchem-") {
            continue;
        }
        let Some(edges) = meta.edges.get(&member.id) else {
            continue;
        };
        for edge in edges {
            let Some(target) = meta.packages.get(&edge.pkg) else {
                continue;
            };
            for row in rows.iter().filter(|r| r.owns_crate(&target.name)) {
                if ws == "worker" {
                    if row.worker_confined_to.is_empty()
                        || !row.worker_confined_to.iter().any(|c| c == &member.name)
                    {
                        push(
                            out,
                            Rule::Confinement,
                            ws,
                            format!("{} -> {}", member.name, target.name),
                            format!(
                                "worker crate `{}` is not in `{}.worker_confined_to`",
                                member.name, row.id
                            ),
                        );
                    }
                    continue;
                }
                let is_dev_only_here = row
                    .dev_confined_to
                    .get(&target.name)
                    .is_some_and(|ms| ms.iter().any(|m| m == &member.name));
                if is_dev_only_here || row.dev_only {
                    let allowed =
                        is_dev_only_here || row.confined_to.iter().any(|c| c == &member.name);
                    if !allowed {
                        push(
                            out,
                            Rule::Confinement,
                            ws,
                            format!("{} -> {}", member.name, target.name),
                            format!(
                                "`{}` directly names `{}` outside `{}.confined_to`",
                                member.name, target.name, row.id
                            ),
                        );
                        continue;
                    }
                    if edge.kinds.iter().any(|k| k.kind.as_deref() != Some("dev")) {
                        push(
                            out,
                            Rule::Confinement,
                            ws,
                            format!("{} -> {}", member.name, target.name),
                            format!(
                                "`{}` depends on dev-only `{}` ({}) outside `[dev-dependencies]` (PD-143)",
                                member.name, target.name, row.id
                            ),
                        );
                    }
                    continue;
                }
                let allowed_list = row
                    .crate_confinement
                    .get(&target.name)
                    .unwrap_or(&row.confined_to);
                if !allowed_list.iter().any(|c| c == &member.name) {
                    push(
                        out,
                        Rule::Confinement,
                        ws,
                        format!("{} -> {}", member.name, target.name),
                        format!(
                            "`{}` directly depends on `{}` which is not permitted by `{}` confinement",
                            member.name, target.name, row.id
                        ),
                    );
                }
            }
        }
    }
}

fn check_lock_drift(
    ws: &str,
    base_bytes: &[u8],
    after_pkgs: &[CargoLockPkg],
    rows: &[FdRow],
    bump_revs: &BTreeSet<(String, String)>,
    bump_pr: bool,
    out: &mut Vec<Finding>,
) {
    let Ok(base_text) = std::str::from_utf8(base_bytes) else {
        push(
            out,
            Rule::Format,
            ws,
            "base Cargo.lock",
            "non-UTF-8 base lock",
        );
        return;
    };
    let Ok(base_pkgs) = parse_cargo_lock(base_text) else {
        push(
            out,
            Rule::Format,
            ws,
            "base Cargo.lock",
            "malformed base lock",
        );
        return;
    };
    let mut base_by_name: BTreeMap<&str, Vec<&CargoLockPkg>> = BTreeMap::new();
    for p in &base_pkgs {
        base_by_name.entry(p.name.as_str()).or_default().push(p);
    }
    for pkg in after_pkgs {
        if pkg.source.is_none() {
            continue;
        }
        match base_by_name.get(pkg.name.as_str()) {
            Some(prevs) => {
                let unchanged = prevs.iter().any(|b| {
                    b.version == pkg.version && b.source == pkg.source && b.checksum == pkg.checksum
                });
                if !unchanged {
                    let row_bumped = bump_pr
                        || rows.iter().any(|r| {
                            r.owns_crate(&pkg.name)
                                && bump_revs.contains(&(r.id.clone(), r.name.clone()))
                        });
                    if !row_bumped {
                        push(
                            out,
                            Rule::LockDrift,
                            ws,
                            &pkg.name,
                            format!(
                                "locked external package `{}` changed (`{}`) outside a §41.6 bump PR",
                                pkg.name, pkg.version
                            ),
                        );
                    }
                }
            }
            None => {
                let pinned_match = pkg.source.as_deref().is_some_and(|src| {
                    rows.iter().any(|r| {
                        r.rev.as_deref().is_some_and(|rev| {
                            r.source
                                .as_deref()
                                .is_some_and(|base| src.starts_with(&format!("{base}?rev={rev}")))
                        })
                    })
                });
                let is_crates_io = pkg
                    .source
                    .as_deref()
                    .is_some_and(|s| s.starts_with("registry+"));
                if !pinned_match && !is_crates_io {
                    push(
                        out,
                        Rule::LockDrift,
                        ws,
                        &pkg.name,
                        format!(
                            "new package `{}` has unpinned source `{}` outside franken-stack.lock",
                            pkg.name,
                            pkg.source.as_deref().unwrap_or("")
                        ),
                    );
                }
            }
        }
    }
}

/// Evaluate all `BD-020` `check-stack-lock` rules.
#[must_use]
pub fn evaluate(input: &StackLockInput) -> Verdict {
    let mut v = Verdict::default();
    let manifest = match &input.stack_text {
        Ok(raw) => match parse_stack_manifest(raw) {
            Ok(m) => m,
            Err(e) => {
                push(&mut v.findings, Rule::Format, "*", "franken-stack.lock", e);
                return v;
            }
        },
        Err(e) => {
            push(
                &mut v.findings,
                Rule::Format,
                "*",
                "franken-stack.lock",
                e.clone(),
            );
            return v;
        }
    };
    v.rows_checked = manifest.rows.len();

    let mut bumped_rows = BTreeSet::new();
    if let Some(base_raw) = &input.base_stack_text
        && let Ok(base_m) = parse_stack_manifest(base_raw)
    {
        let base_revs: BTreeMap<&str, Option<&str>> = base_m
            .rows
            .iter()
            .map(|r| (r.id.as_str(), r.rev.as_deref()))
            .collect();
        for r in &manifest.rows {
            if base_revs.get(r.id.as_str()).copied().flatten() != r.rev.as_deref() {
                bumped_rows.insert((r.id.clone(), r.name.clone()));
            }
        }
    }

    if let Some(up_raw) = &input.upstream_lock
        && let Some(up_rev) = parse_upstream_frankensim_rev(up_raw)
    {
        for r in manifest.rows.iter().filter(|r| r.name == "frankensim") {
            if let Some(pin) = &r.rev
                && pin != &up_rev
            {
                push(
                    &mut v.findings,
                    Rule::UpstreamLock,
                    "*",
                    &r.id,
                    format!("upstream.lock frankensim_rev `{up_rev}` != `{pin}`"),
                );
            }
        }
    }

    let mut shared_revs: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    for ws in &input.workspaces {
        v.workspaces_checked += 1;
        for (repo, head) in &ws.deps_heads {
            for r in manifest.rows.iter().filter(|r| &r.name == repo) {
                if let Some(pin) = &r.rev
                    && pin != head
                {
                    push(
                        &mut v.findings,
                        Rule::DepsHead,
                        &ws.name,
                        repo,
                        format!(".deps/{repo} HEAD `{head}` != `{}` `{pin}`", r.id),
                    );
                }
            }
        }
        // Report metadata / stale-lock failure BEFORE cascading path-package checks so the root
        // cause is immediately visible while keeping every fail-closed path finding intact (BD-027.19).
        if let Err(e) = &ws.meta {
            let detail = if is_stale_lock_metadata_error(e) {
                format!("stale Cargo.lock prevents locked metadata load: {e}")
            } else {
                format!("metadata unavailable (cannot verify path pins or confinement): {e}")
            };
            push(&mut v.findings, Rule::Format, &ws.name, "metadata", detail);
        }
        if let Some(lock_text) = check_lock_bytes(
            &ws.name,
            ws.lock_before.as_deref(),
            ws.lock_after.as_deref(),
            &mut v.findings,
        ) {
            match parse_cargo_lock(&lock_text) {
                Ok(pkgs) => {
                    check_lock_packages(
                        &ws.name,
                        &pkgs,
                        &manifest.rows,
                        &ws.deps_heads,
                        ws.meta.as_ref().map_err(String::as_str),
                        &mut shared_revs,
                        &mut v.findings,
                    );
                    if let Some(base) = &ws.base_lock {
                        check_lock_drift(
                            &ws.name,
                            base,
                            &pkgs,
                            &manifest.rows,
                            &bumped_rows,
                            input.bump_pr,
                            &mut v.findings,
                        );
                    }
                }
                Err(e) => push(&mut v.findings, Rule::Format, &ws.name, "Cargo.lock", e),
            }
        }
        if let Ok(meta) = &ws.meta {
            check_confinement(&ws.name, meta, &manifest.rows, &mut v.findings);
        }
    }

    for (repo, owners) in shared_rev::evaluate_shared_revs(&shared_revs) {
        push(
            &mut v.findings,
            Rule::SharedRevDrift,
            "*",
            repo,
            format!(
                "multiple revisions across workspaces/packages: {}",
                owners.join(", ")
            ),
        );
    }

    v
}

/// Evaluate all `BD-020` rules plus `BD-605.01` pin-input and `.deps/` integrity rules.
#[must_use]
pub fn evaluate_with_integrity(input: &StackLockInput, repo_root: Option<&Path>) -> Verdict {
    let mut v = evaluate(input);
    let Some(root) = repo_root else {
        return v;
    };
    if let Ok(raw) = &input.stack_text
        && let Ok(manifest) = parse_stack_manifest(raw)
    {
        for f in integrity::evaluate_with_paths(
            root,
            &manifest,
            input.upstream_lock.as_deref(),
            &input.workspaces,
        ) {
            push(&mut v.findings, Rule::Integrity, "*", f.subject, f.detail);
        }
    }
    v
}

//! Constructive Verifying-Trace `fchem-exec-input-v1` reuse helper for `check-gates` (`BD-063.10`; plan §49.3 rule 2).
//!
//! Directly reuses [`crate::check_chem_claims::receipts`] (`parse_gate_inputs`, `compute_digests`,
//! `parse_receipt`, `resolve_ref`) so `check-chem-claims`, `check-gates`, and `docs/delivery/records/verify_index.py`
//! share one exact five-digest protocol with zero duplicate digest logic.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_chem_claims::receipts::{
    DIGEST_VERSION, GATE_INPUTS_PATH, GROUPS, GateInputs, ReceiptEnv, compute_digests,
    files_under, parse_gate_inputs, parse_receipt, resolve_ref,
};
use crate::check_oracles::DepGraph;
use crate::journey::b3;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};

/// Reuse policy for `check-gates --target-rev <REV>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecInputReusePolicy {
    /// When true (`--require-exact-commit`), digest reuse is disabled (exact commit required, e.g. milestone snapshot).
    pub require_exact_commit: bool,
    /// Optional out-of-tree content-addressed store for `ledger:b3:<hex>` receipt references.
    pub receipt_store: Option<PathBuf>,
    /// When true, also verify `git merge-base --is-ancestor <old> <target_rev>` where Git holds the history.
    pub verify_git_ancestor: bool,
}

/// Load `registries/gate_inputs.toml` under `root` (`Ok(None)` if absent).
pub fn load_gate_inputs(root: &Path) -> Result<Option<BTreeMap<String, GateInputs>>, String> {
    let p = root.join(GATE_INPUTS_PATH);
    if !p.is_file() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
    parse_gate_inputs(&text).map(Some)
}

/// Check whether `old_rev` is a Git ancestor of `target_rev` where Git holds the history of `root`.
fn is_git_ancestor(root: &Path, old_rev: &str, target_rev: &str) -> Result<bool, String> {
    if !crate::dsr::has_history(root) {
        return Ok(true);
    }
    let out = Command::new("git")
        .args(["-C"])
        .arg(root)
        .args(["merge-base", "--is-ancestor", old_rev, target_rev])
        .output()
        .map_err(|e| format!("git merge-base: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        other => Err(format!("git merge-base exited {other:?}")),
    }
}

/// Each root workspace package's directory (with a trailing `/`), by package name.
fn package_dirs(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let read = |rel: &str| {
        let text = crate::read_text(&root.join(rel))?;
        parse_toml(&text).map_err(|e| format!("{rel}: {e}"))
    };
    let doc = read("Cargo.toml")?;
    let members = doc
        .get("workspace")
        .and_then(TomlValue::as_table)
        .and_then(|w| w.get("members"))
        .and_then(TomlValue::as_array)
        .ok_or("Cargo.toml: no [workspace] members")?;
    let mut out = BTreeMap::new();
    for m in members.iter().filter_map(TomlValue::as_str) {
        let manifest = format!("{m}/Cargo.toml");
        let name = read(&manifest)?
            .get("package")
            .and_then(TomlValue::as_table)
            .and_then(|p| p.get("name"))
            .and_then(TomlValue::as_str)
            .ok_or_else(|| format!("{manifest}: no [package] name"))?
            .to_owned();
        out.insert(name, format!("{m}/"));
    }
    Ok(out)
}

/// `rel` resolved against the directory `base`, or `None` when it climbs out of the workspace.
fn resolve(base: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.split('/').filter(|s| !s.is_empty()).collect();
    for part in rel.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

/// Workspace paths a Rust source pulls in with `include!`, `include_str!`, `include_bytes!` or `#[path]`. A path built
/// from anything but a literal (only `OUT_DIR` here) is not listed.
fn embedded_paths(package: &str, file: &str, text: &str) -> Vec<String> {
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    let mut out = Vec::new();
    for marker in ["include!", "include_str!", "include_bytes!", "#[path"] {
        for (at, _) in text.match_indices(marker) {
            let mut literals = text[at..].split('"').skip(1).step_by(2);
            let found = match literals.next() {
                Some("CARGO_MANIFEST_DIR") => literals.next().and_then(|l| resolve(package, l)),
                Some(l) => resolve(dir, l),
                None => None,
            };
            out.extend(found);
        }
    }
    out
}

/// What a gate compiles but does not declare: the directory of every workspace package that owns one of its `source:`
/// inputs, of each package those depend on (dev-dependencies included, since the gate builds their tests), and every
/// file those packages embed from outside their own directory.
///
/// Digests over an incomplete set stay equal after an undeclared change, so reuse requires this set to be empty.
///
/// # Errors
/// A workspace manifest or a declared package does not read.
pub fn undeclared_build_inputs(root: &Path, decl: &GateInputs) -> Result<BTreeSet<String>, String> {
    let graph = DepGraph::from_manifests(root)?;
    let dirs = package_dirs(root)?;
    let within = |path: &str, dir: &str| path.starts_with(dir) || (path.ends_with('/') && dir.starts_with(path));
    let mut queue: Vec<String> = dirs
        .iter()
        .filter(|(_, dir)| decl.inputs.iter().any(|(role, path)| role == "source" && within(path, dir)))
        .map(|(name, _)| name.clone())
        .collect();
    let mut compiled = BTreeSet::new();
    while let Some(name) = queue.pop() {
        if dirs.contains_key(&name) && compiled.insert(name.clone()) {
            queue.extend(graph.members.get(&name).into_iter().flat_map(|deps| deps.keys().cloned()));
        }
    }
    let mut missing = BTreeSet::new();
    for dir in compiled.iter().map(|name| &dirs[name]) {
        if !decl.inputs.iter().any(|(_, p)| p.ends_with('/') && dir.starts_with(p.as_str())) {
            missing.insert(dir.clone());
        }
        for file in files_under(root, dir)?.iter().filter(|f| f.ends_with(".rs")) {
            let text = crate::read_text(&root.join(file))?;
            missing.extend(
                embedded_paths(dir, file, &text)
                    .into_iter()
                    .filter(|p| !p.starts_with(dir.as_str()) && !decl.covers(p) && root.join(p).is_file()),
            );
        }
    }
    Ok(missing)
}

/// Return `Ok(true)` iff `receipt_ref` is a valid `fchem-exec-input-v1` receipt for `gate_id`
/// whose honest arm passed, planted arm failed, env matches, every `observed_reads` entry lies
/// inside `decl`, all 5 recomputed digests match `root`, and (when requested) its commit is a
/// Git ancestor of `target_rev`.
///
/// # Errors
/// The receipt does not resolve or parse, or the gate's declaration omits something it compiles
/// ([`undeclared_build_inputs`]).
pub fn verify_reusable_receipt(
    root: &Path,
    gate_id: &str,
    receipt_ref: &str,
    target_rev: &str,
    decls: &BTreeMap<String, GateInputs>,
    policy: &ExecInputReusePolicy,
) -> Result<bool, String> {
    if policy.require_exact_commit {
        return Ok(false);
    }
    let Some(decl) = decls.get(gate_id) else {
        return Ok(false);
    };
    let env = ReceiptEnv {
        root: root.to_path_buf(),
        store: policy.receipt_store.clone(),
        candidate_rev: Some(target_rev.to_owned()),
        declarations: decls.clone(),
        ..ReceiptEnv::default()
    };
    let raw = resolve_ref(&env, receipt_ref)?;
    let rc = parse_receipt(&raw)?;
    if rc.gate != gate_id {
        return Err(format!(
            "{gate_id}: receipt `{receipt_ref}` is for gate `{}`",
            rc.gate
        ));
    }
    if rc.honest != "PASS" || !matches!(rc.planted.as_str(), "FAIL" | "CAUGHT") {
        return Ok(false);
    }
    for (k, want) in &decl.env {
        if rc.env.get(k).map(String::as_str) != Some(want.as_str()) {
            return Ok(false);
        }
    }
    if rc.observed_reads.is_empty() {
        return Ok(false);
    }
    for read_path in &rc.observed_reads {
        if !decl.covers(read_path) {
            return Ok(false);
        }
    }
    if policy.verify_git_ancestor
        && let Some(old_rev) = &rc.revision
        && old_rev != target_rev
        && !is_git_ancestor(root, old_rev, target_rev)?
    {
        return Ok(false);
    }
    let missing = undeclared_build_inputs(root, decl)?;
    if !missing.is_empty() {
        return Err(format!(
            "{gate_id}: {GATE_INPUTS_PATH} omits what the gate compiles, so its digests cannot show freshness: {}",
            missing.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    let live_digests = compute_digests(root, decl)?;
    Ok(GROUPS
        .iter()
        .all(|&g| rc.digests.get(g) == live_digests.get(g)))
}

/// Outcome of verifying a standalone gate receipt (`gate_evidence[gate_id].last_run`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateReceiptVerdict {
    /// Receipt is valid and bound to `target_rev` (exact commit or valid digest reuse).
    Fresh,
    /// Receipt is structurally valid for this gate, but stale or ineligible for reuse.
    Stale,
}

/// Verify a standalone `gate_evidence` receipt (`last_run`) for `gate_id` against `root`,
/// `target_rev`, and the record's `record_commit` and `artefact_digest` (`FW-75.11`).
///
/// Always validates receipt resolution, body BLAKE3 against `artefact_digest`, strict JSON,
/// `rc.gate == gate_id`, `rc.row == gate_id` (blocking swapped quantity-row receipts), and
/// `rc.revision == Some(record_commit)`. When `record_commit == target_rev` (exact commit),
/// any arm, environment, observed-read, build-closure, or 5-digest mismatch returns `Err` even
/// when `--require-exact-commit` is set.
#[allow(clippy::too_many_arguments)]
pub fn verify_gate_receipt(
    root: &Path,
    gate_id: &str,
    receipt_ref: &str,
    record_commit: &str,
    artefact_digest: &str,
    target_rev: &str,
    decls: Option<&BTreeMap<String, GateInputs>>,
    policy: &ExecInputReusePolicy,
) -> Result<GateReceiptVerdict, String> {
    let env = ReceiptEnv {
        root: root.to_path_buf(),
        store: policy.receipt_store.clone(),
        candidate_rev: Some(target_rev.to_owned()),
        declarations: decls.cloned().unwrap_or_default(),
        ..ReceiptEnv::default()
    };
    let raw = resolve_ref(&env, receipt_ref)?;
    let actual_b3 = b3::digest(raw.as_bytes());
    if actual_b3 != artefact_digest {
        return Err(format!(
            "{gate_id}: receipt `{receipt_ref}` body digest `{actual_b3}` differs from recorded artefact_digest `{artefact_digest}`"
        ));
    }
    let rc = parse_receipt(&raw)?;
    if rc.gate != gate_id {
        return Err(format!(
            "{gate_id}: receipt `{receipt_ref}` is for gate `{}`",
            rc.gate
        ));
    }
    if rc.row != gate_id {
        return Err(format!(
            "{gate_id}: receipt `{receipt_ref}` is scoped to row `{}` rather than standalone gate `{gate_id}` (swapped gate/quantity receipt)",
            rc.row
        ));
    }
    if rc.revision.as_deref() != Some(record_commit) {
        return Err(format!(
            "{gate_id}: receipt `{receipt_ref}` revision `{:?}` differs from gate_evidence commit `{record_commit}`",
            rc.revision
        ));
    }
    let exact = record_commit == target_rev;
    if !exact && policy.require_exact_commit {
        return Ok(GateReceiptVerdict::Stale);
    }
    if rc.honest != "PASS" || !matches!(rc.planted.as_str(), "FAIL" | "CAUGHT") {
        if exact {
            return Err(format!(
                "{gate_id}: exact-commit receipt `{receipt_ref}` has planted=`{}` honest=`{}` (expected FAIL/CAUGHT and PASS)",
                rc.planted, rc.honest
            ));
        }
        return Ok(GateReceiptVerdict::Stale);
    }
    let Some(decl) = decls.and_then(|d| d.get(gate_id)) else {
        return Ok(if exact {
            GateReceiptVerdict::Fresh
        } else {
            GateReceiptVerdict::Stale
        });
    };
    for (k, want) in &decl.env {
        if rc.env.get(k).map(String::as_str) != Some(want.as_str()) {
            if exact {
                return Err(format!(
                    "{gate_id}: exact-commit receipt `{receipt_ref}` env.{k}=`{}` differs from declared `{want}`",
                    rc.env.get(k).map_or("unset", String::as_str)
                ));
            }
            return Ok(GateReceiptVerdict::Stale);
        }
    }
    if rc.observed_reads.is_empty() {
        if exact {
            return Err(format!(
                "{gate_id}: exact-commit receipt `{receipt_ref}` has empty observed_reads"
            ));
        }
        return Ok(GateReceiptVerdict::Stale);
    }
    if let Some(bad_read) = rc.observed_reads.iter().find(|p| !decl.covers(p)) {
        if exact {
            return Err(format!(
                "{gate_id}: exact-commit receipt `{receipt_ref}` read `{bad_read}` outside {GATE_INPUTS_PATH}"
            ));
        }
        return Ok(GateReceiptVerdict::Stale);
    }
    if !exact && policy.verify_git_ancestor && !is_git_ancestor(root, record_commit, target_rev)? {
        return Ok(GateReceiptVerdict::Stale);
    }
    let missing = undeclared_build_inputs(root, decl)?;
    if !missing.is_empty() {
        return Err(format!(
            "{gate_id}: {GATE_INPUTS_PATH} omits what the gate compiles, so its digests cannot show freshness: {}",
            missing.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    let live_digests = compute_digests(root, decl)?;
    for g in GROUPS {
        if rc.digests.get(g) != live_digests.get(g) {
            if exact {
                return Err(format!(
                    "{gate_id}: exact-commit receipt `{receipt_ref}` has mismatched `{g}` digest (body `{}` vs live `{}`)",
                    rc.digests.get(g).map_or("unset", String::as_str),
                    live_digests.get(g).map_or("unset", String::as_str),
                ));
            }
            return Ok(GateReceiptVerdict::Stale);
        }
    }
    Ok(GateReceiptVerdict::Fresh)
}

/// Compute and render canonical `fchem-exec-input-v1` five-digest JSON for every gate declared in
/// `registries/gate_inputs.toml` (`--dump-exec-inputs`).
pub fn dump_exec_inputs_json(root: &Path) -> Result<String, String> {
    let decls = load_gate_inputs(root)?
        .ok_or_else(|| format!("missing `{GATE_INPUTS_PATH}` under `{}`", root.display()))?;
    let mut gate_entries = Vec::with_capacity(decls.len());
    for (gid, decl) in &decls {
        let digests = compute_digests(root, decl)?;
        let d_json: Vec<String> = GROUPS
            .iter()
            .map(|&g| {
                let v = digests.get(g).map(String::as_str).unwrap_or("");
                format!("{}:{}", jstr(g), jstr(v))
            })
            .collect();
        let env_json: Vec<String> = decl
            .env
            .iter()
            .map(|(k, v)| format!("{}:{}", jstr(k), jstr(v)))
            .collect();
        gate_entries.push(format!(
            "{}:{{\"digests\":{{{}}},\"env\":{{{}}}}}",
            jstr(gid),
            d_json.join(","),
            env_json.join(","),
        ));
    }
    Ok(format!(
        "{{\"digest_version\":{},\"registry\":{},\"gates\":{{{}}}}}",
        jstr(DIGEST_VERSION),
        jstr(GATE_INPUTS_PATH),
        gate_entries.join(","),
    ))
}

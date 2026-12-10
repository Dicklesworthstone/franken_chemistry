//! Read-only scratch-clone fetching, 40-hex validation, and lock immutability guard (BD-605.03).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_runtime_identity::KNOWN_WORKSPACES;
use crate::check_stack_lock::integrity::hash_deps_clone_dir;
use crate::check_stack_lock::shared_rev::discover_admission_and_active_probes;
use crate::check_stack_lock::{STACK_LOCK, UPSTREAM_LOCK};
use crate::journey::b3;
use crate::json::{JsonValue, parse_json};

/// Validated upstream observation from a scratch clone (never `.deps/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedCommit {
    pub project: String,
    pub remote: String,
    pub commit_rev: String,
    pub clone_blake3: String,
    pub blob_hashes: BTreeMap<String, String>,
}

/// Recorded fetch failure when an upstream remote is unreachable (§41.6 failure table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchFailure {
    pub project: String,
    pub remote: String,
    pub reason: String,
}

/// Validate a full 40-character lowercase hexadecimal Git commit revision.
///
/// # Errors
/// Rejects short revisions, uppercase hex, or non-hex characters.
pub fn validate_full_rev(rev: &str) -> Result<(), String> {
    if rev.len() != 40 || !rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!(
            "commit revision `{rev}` must be a full 40-character lowercase hex SHA"
        ));
    }
    Ok(())
}

/// Resolve the scratch clone root per §46.5: `${BIG_SCRATCH:-${TMPDIR:-/tmp}}/fchem-<name>`.
#[must_use]
pub fn default_scratch_dir(project: &str) -> PathBuf {
    let base = std::env::var_os("BIG_SCRATCH")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join(format!("fchem-{project}"))
}

/// Snapshot BLAKE3 digests of every lock file under `repo_root` (`franken-stack.lock`,
/// `upstream.lock`, and every workspace/admission/probe `Cargo.lock`).
#[must_use]
pub fn snapshot_locks(repo_root: &Path) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut paths = vec![repo_root.join(STACK_LOCK), repo_root.join(UPSTREAM_LOCK)];
    for (_, rel) in KNOWN_WORKSPACES {
        let dir = if rel == "." {
            repo_root.to_path_buf()
        } else {
            repo_root.join(rel)
        };
        paths.push(dir.join("Cargo.lock"));
    }
    for (_, dir) in discover_admission_and_active_probes(repo_root) {
        paths.push(dir.join("Cargo.lock"));
    }
    for p in paths {
        if let Ok(bytes) = std::fs::read(&p) {
            out.insert(p, b3::digest(&bytes));
        }
    }
    out
}

/// Verify every snapshotted lock stayed byte-identical across an audit run.
///
/// # Errors
/// Returns human-readable descriptions of every changed, removed, or newly created lock path.
pub fn verify_locks_unchanged(
    before: &BTreeMap<PathBuf, String>,
    after: &BTreeMap<PathBuf, String>,
) -> Result<(), Vec<String>> {
    let mut diffs = Vec::new();
    for (path, old_hash) in before {
        match after.get(path) {
            Some(new_hash) if new_hash == old_hash => {}
            Some(new_hash) => diffs.push(format!(
                "lock `{}` mutated during audit ({old_hash} -> {new_hash})",
                path.display()
            )),
            None => diffs.push(format!(
                "lock `{}` disappeared during audit (was {old_hash})",
                path.display()
            )),
        }
    }
    for (path, new_hash) in after {
        if !before.contains_key(path) {
            diffs.push(format!(
                "unexpected lock `{}` created during audit ({new_hash})",
                path.display()
            ));
        }
    }
    if diffs.is_empty() { Ok(()) } else { Err(diffs) }
}

fn collect_blob_hashes(clone_dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let out = Command::new("git")
        .args(["-C"])
        .arg(clone_dir)
        .args(["ls-files", "-s", "-z"])
        .output()
        .map_err(|e| format!("git ls-files failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut hashes = BTreeMap::new();
    for raw in out.stdout.split(|&b| b == 0) {
        if raw.is_empty() {
            continue;
        }
        let Some(tab_pos) = raw.iter().position(|&b| b == b'\t') else {
            return Err("malformed `git ls-files -s -z` entry".to_owned());
        };
        let meta = std::str::from_utf8(&raw[..tab_pos])
            .map_err(|_| "non-UTF-8 metadata in `git ls-files -s -z`".to_owned())?;
        let mut parts = meta.split_whitespace();
        let mode = parts.next().unwrap_or("");
        let git_sha = parts.next().unwrap_or("");
        let rel = std::str::from_utf8(&raw[tab_pos + 1..])
            .map_err(|_| "non-UTF-8 path in scratch clone".to_owned())?
            .replace('\\', "/");
        let full = clone_dir.join(&rel);
        let bytes = match mode {
            "120000" => std::fs::read_link(&full)
                .map_err(|e| format!("read_link `{rel}` failed: {e}"))?
                .to_string_lossy()
                .into_owned()
                .into_bytes(),
            "160000" => git_sha.as_bytes().to_vec(),
            _ => std::fs::read(&full)
                .map_err(|e| format!("read scratch file `{rel}` failed: {e}"))?,
        };
        hashes.insert(rel, b3::digest(&bytes));
    }
    Ok(hashes)
}

/// Fetch `remote` into `scratch_dir` (never `.deps/`) and record full 40-hex commit + blob hashes.
///
/// # Errors
/// Returns [`FetchFailure`] if the remote is unreachable or invalid; `.deps/` remains authoritative.
pub fn fetch_into_scratch(
    project: &str,
    remote: &str,
    scratch_dir: &Path,
) -> Result<ObservedCommit, FetchFailure> {
    let fail = |reason: String| FetchFailure {
        project: project.to_owned(),
        remote: remote.to_owned(),
        reason,
    };
    if scratch_dir.join(".git").exists() {
        let out = Command::new("git")
            .args(["-C"])
            .arg(scratch_dir)
            .args(["fetch", "--quiet", remote])
            .output()
            .map_err(|e| fail(format!("git fetch spawn failed: {e}")))?;
        if !out.status.success() {
            return Err(fail(String::from_utf8_lossy(&out.stderr).trim().to_owned()));
        }
        let co = Command::new("git")
            .args(["-C"])
            .arg(scratch_dir)
            .args(["checkout", "--quiet", "--force", "--detach", "FETCH_HEAD"])
            .output()
            .map_err(|e| fail(format!("git checkout spawn failed: {e}")))?;
        if !co.status.success() {
            return Err(fail(String::from_utf8_lossy(&co.stderr).trim().to_owned()));
        }
    } else {
        if let Some(parent) = scratch_dir.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return Err(fail(format!("create scratch parent failed: {e}")));
        }
        let out = Command::new("git")
            .args(["clone", "--quiet", "--no-hardlinks", remote])
            .arg(scratch_dir)
            .output()
            .map_err(|e| fail(format!("git clone spawn failed: {e}")))?;
        if !out.status.success() {
            return Err(fail(String::from_utf8_lossy(&out.stderr).trim().to_owned()));
        }
    }

    let rev_out = Command::new("git")
        .args(["-C"])
        .arg(scratch_dir)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| fail(format!("git rev-parse failed: {e}")))?;
    if !rev_out.status.success() {
        return Err(fail(
            String::from_utf8_lossy(&rev_out.stderr).trim().to_owned(),
        ));
    }
    let commit_rev = String::from_utf8_lossy(&rev_out.stdout).trim().to_owned();
    validate_full_rev(&commit_rev).map_err(fail)?;
    let clone_blake3 = hash_deps_clone_dir(scratch_dir).map_err(fail)?;
    let blob_hashes = collect_blob_hashes(scratch_dir).map_err(fail)?;
    Ok(ObservedCommit {
        project: project.to_owned(),
        remote: remote.to_owned(),
        commit_rev,
        clone_blake3,
        blob_hashes,
    })
}

/// Changed file path and unified patch body between two revisions in a scratch clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitFileDiff {
    pub path: String,
    pub patch: String,
}

/// Collect per-file git diffs between `pinned_rev` and `observed_rev` inside `scratch_dir`.
///
/// # Errors
/// Fails if git cannot inspect the revision range.
pub fn git_diff_between(
    scratch_dir: &Path,
    pinned_rev: &str,
    observed_rev: &str,
) -> Result<Vec<GitFileDiff>, String> {
    validate_full_rev(pinned_rev)?;
    validate_full_rev(observed_rev)?;
    if pinned_rev == observed_rev {
        return Ok(Vec::new());
    }
    let names = Command::new("git")
        .args(["-C"])
        .arg(scratch_dir)
        .args(["diff", "--name-only", "-z", pinned_rev, observed_rev])
        .output()
        .map_err(|e| format!("git diff --name-only failed: {e}"))?;
    if !names.status.success() {
        return Err(format!(
            "git diff --name-only `{pinned_rev}..{observed_rev}` failed: {}",
            String::from_utf8_lossy(&names.stderr).trim()
        ));
    }
    let mut out = Vec::new();
    for raw in names.stdout.split(|&b| b == 0) {
        if raw.is_empty() {
            continue;
        }
        let path = std::str::from_utf8(raw)
            .map_err(|_| "non-UTF-8 path in `git diff --name-only -z`".to_owned())?;
        let patch_out = Command::new("git")
            .args(["-C"])
            .arg(scratch_dir)
            .args(["diff", "--unified=0", pinned_rev, observed_rev, "--", path])
            .output()
            .map_err(|e| format!("git diff `{path}` failed: {e}"))?;
        if !patch_out.status.success() {
            return Err(format!(
                "git diff `{pinned_rev}..{observed_rev}` on `{path}` failed: {}",
                String::from_utf8_lossy(&patch_out.stderr).trim()
            ));
        }
        let patch = String::from_utf8_lossy(&patch_out.stdout).into_owned();
        out.push(GitFileDiff {
            path: path.to_owned(),
            patch,
        });
    }
    Ok(out)
}

/// One sibling repository entry declared in an upstream `constellation.lock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstellationSibling {
    pub lib: String,
    pub git_head: String,
    pub remote: String,
}

fn validate_sibling_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name == ".deps"
        || name.contains('/')
        || name.contains('\\')
    {
        return Err(format!(
            "refusing unsafe constellation sibling name `{name}`"
        ));
    }
    Ok(())
}

/// Parse sibling `(lib, git_head, remote)` entries from an upstream `constellation.lock` JSON.
///
/// # Errors
/// Fails on malformed JSON, missing fields, unsafe sibling names, or non-40-hex commits.
pub fn parse_constellation_lock(raw: &str) -> Result<Vec<ConstellationSibling>, String> {
    let parsed = parse_json(raw).map_err(|e| format!("constellation.lock JSON invalid: {e}"))?;
    let libs = parsed
        .as_object()
        .and_then(|m| m.get("libraries"))
        .and_then(JsonValue::as_array)
        .ok_or_else(|| "constellation.lock missing `libraries` array".to_owned())?;
    let mut out = Vec::with_capacity(libs.len());
    for (idx, item) in libs.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or_else(|| format!("constellation.lock libraries[{idx}] must be an object"))?;
        let lib = obj
            .get("lib")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("constellation.lock libraries[{idx}] missing `lib`"))?;
        validate_sibling_name(lib)?;
        let git_head = obj
            .get("git_head")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("constellation.lock libraries[{idx}] missing `git_head`"))?;
        validate_full_rev(git_head)?;
        let remote = obj
            .get("remote")
            .and_then(JsonValue::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("constellation.lock libraries[{idx}] missing `remote`"))?;
        out.push(ConstellationSibling {
            lib: lib.to_owned(),
            git_head: git_head.to_owned(),
            remote: remote.to_owned(),
        });
    }
    Ok(out)
}

fn git_head_rev(repo_dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["-C"])
        .arg(repo_dir)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Stage sibling repositories declared by `<scratch_dir>/constellation.lock` into
/// `<scratch_parent>/<lib>` at their exact `git_head` commits so `cargo rustdoc --locked`
/// can resolve workspace path dependencies like `../frankenscipy` strictly inside scratch
/// (never touching `.deps/`).
///
/// Returns the staged sibling names (empty when `constellation.lock` is absent).
///
/// # Errors
/// Fails if `scratch_dir` is under `.deps/`, `constellation.lock` is malformed, or a sibling
/// repository cannot be fetched and checked out at its exact `git_head`.
pub fn stage_constellation_siblings(scratch_dir: &Path) -> Result<Vec<String>, String> {
    if scratch_dir.components().any(|c| c.as_os_str() == ".deps") {
        return Err(format!(
            "refusing to stage constellation siblings under `.deps/`: `{}`",
            scratch_dir.display()
        ));
    }
    let lock_path = scratch_dir.join("constellation.lock");
    if !lock_path.is_file() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(&lock_path)
        .map_err(|e| format!("`{}` unreadable: {e}", lock_path.display()))?;
    let siblings = parse_constellation_lock(&raw)?;
    let scratch_parent = scratch_dir.parent().ok_or_else(|| {
        format!(
            "scratch directory `{}` has no parent for constellation siblings",
            scratch_dir.display()
        )
    })?;
    if scratch_parent
        .components()
        .any(|c| c.as_os_str() == ".deps")
    {
        return Err(format!(
            "refusing to stage constellation siblings inside `.deps/`: `{}`",
            scratch_parent.display()
        ));
    }

    let mut staged = Vec::with_capacity(siblings.len());
    for sib in &siblings {
        let sib_dir = scratch_parent.join(&sib.lib);
        if sib_dir.components().any(|c| c.as_os_str() == ".deps") {
            return Err(format!(
                "refusing sibling clone inside `.deps/`: `{}`",
                sib_dir.display()
            ));
        }
        if sib_dir.join(".git").exists()
            && git_head_rev(&sib_dir).as_deref() == Some(sib.git_head.as_str())
        {
            staged.push(sib.lib.clone());
            continue;
        }
        if !sib_dir.join(".git").exists() {
            std::fs::create_dir_all(&sib_dir).map_err(|e| {
                format!(
                    "create sibling scratch dir `{}` failed: {e}",
                    sib_dir.display()
                )
            })?;
            let init = Command::new("git")
                .args(["init", "--quiet"])
                .arg(&sib_dir)
                .output()
                .map_err(|e| format!("git init sibling `{}` failed: {e}", sib.lib))?;
            if !init.status.success() {
                return Err(format!(
                    "git init sibling `{}` failed: {}",
                    sib.lib,
                    String::from_utf8_lossy(&init.stderr).trim()
                ));
            }
        }
        // Prefer fast single-commit shallow fetch; fall back to full-branch fetch for remotes
        // (including local `file://` fixtures) that disallow shallow SHA fetches.
        let shallow = Command::new("git")
            .args(["-C"])
            .arg(&sib_dir)
            .args(["fetch", "--quiet", "--depth=1", &sib.remote, &sib.git_head])
            .output()
            .map_err(|e| format!("git fetch sibling `{}` spawn failed: {e}", sib.lib))?;
        if !shallow.status.success() {
            let full = Command::new("git")
                .args(["-C"])
                .arg(&sib_dir)
                .args([
                    "fetch",
                    "--quiet",
                    &sib.remote,
                    "+refs/heads/*:refs/remotes/origin/*",
                ])
                .output()
                .map_err(|e| format!("git fetch sibling `{}` spawn failed: {e}", sib.lib))?;
            if !full.status.success() {
                let plain = Command::new("git")
                    .args(["-C"])
                    .arg(&sib_dir)
                    .args(["fetch", "--quiet", &sib.remote])
                    .output()
                    .map_err(|e| format!("git fetch sibling `{}` spawn failed: {e}", sib.lib))?;
                if !plain.status.success() {
                    return Err(format!(
                        "git fetch sibling `{}` from `{}` failed: {}",
                        sib.lib,
                        sib.remote,
                        String::from_utf8_lossy(&plain.stderr).trim()
                    ));
                }
            }
        }
        let co = Command::new("git")
            .args(["-C"])
            .arg(&sib_dir)
            .args(["checkout", "--quiet", "--force", "--detach", &sib.git_head])
            .output()
            .map_err(|e| format!("git checkout sibling `{}` spawn failed: {e}", sib.lib))?;
        if !co.status.success() {
            return Err(format!(
                "git checkout sibling `{}` at `{}` failed: {}",
                sib.lib,
                sib.git_head,
                String::from_utf8_lossy(&co.stderr).trim()
            ));
        }
        let actual = git_head_rev(&sib_dir).unwrap_or_default();
        if actual != sib.git_head {
            return Err(format!(
                "staged sibling `{}` HEAD `{actual}` != constellation.lock `{}`",
                sib.lib, sib.git_head
            ));
        }
        staged.push(sib.lib.clone());
    }
    staged.sort();
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_rev_validator_rejects_short_uppercase_and_non_hex() {
        assert!(validate_full_rev("dca8bbb841e4f1303660983800cd6b8f6343fa16").is_ok());
        assert!(validate_full_rev("dca8bbb").is_err());
        assert!(validate_full_rev("DCA8BBB841E4F1303660983800CD6B8F6343FA16").is_err());
        assert!(validate_full_rev("dca8bbb841e4f1303660983800cd6b8f6343fa1g").is_err());
    }

    #[test]
    fn unreachable_remote_returns_fetch_failure_without_touching_locks() {
        let base =
            std::env::temp_dir().join(format!("fchem_audit_unreachable_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join(STACK_LOCK), "schema_version = 1\n").unwrap();
        let before = snapshot_locks(&base);
        let res = fetch_into_scratch(
            "missing",
            "file:///nonexistent/fchem_audit_missing_remote.git",
            &base.join("scratch/fchem-missing"),
        );
        assert!(res.is_err(), "unreachable remote must return FetchFailure");
        let after = snapshot_locks(&base);
        assert!(verify_locks_unchanged(&before, &after).is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }
}

//! Pin-input integrity hashing and clean-tree verification (§41.5, §41.6 rule 3(a); BD-605.01; G-SUB-105).
//!
//! Implements the exact §41.5 typed length-delimited record stream for `deps_clone_blake3`
//! (`fchem-deps-clone-v1`) and `normal_build_inputs_blake3` (`fchem-normal-build-inputs-v1`),
//! the §41.5 canonical TOML serializer for `[dependencies]` and `[features]`, and the clean-tree
//! check on `.deps/` clones.

use std::collections::{BTreeMap, VecDeque};
use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::journey::b3;
use crate::registry_toml::{TomlValue, parse_toml};

use super::StackManifest;

pub const DOMAIN_DEPS_CLONE: &str = "fchem-deps-clone-v1";
pub const DOMAIN_NORMAL_BUILD_INPUTS: &str = "fchem-normal-build-inputs-v1";

pub const TAG_DOMAIN: u8 = 0x00;
pub const TAG_PATH: u8 = 0x01;
pub const TAG_BYTES: u8 = 0x02;
pub const TAG_CRATE: u8 = 0x10;
pub const TAG_TOML: u8 = 0x11;

/// Integrity finding for G-SUB-105(a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrityFinding {
    pub subject: String,
    pub detail: String,
}

impl fmt::Display for IntegrityFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "stack-lock/integrity `{}`: {}",
            self.subject, self.detail
        )
    }
}

/// Append one §41.5 typed length-delimited record (`tag || u64_le(len) || payload`).
pub fn push_record(buf: &mut Vec<u8>, tag: u8, payload: &[u8]) {
    buf.push(tag);
    buf.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    buf.extend_from_slice(payload);
}

/// Format a string per §41.5 canonical TOML rules:
/// double-quoted; `\"` and `\\`; U+0000..=U+001F and U+007F as `\uXXXX` (uppercase hex);
/// all other Unicode scalars emitted directly in UTF-8.
#[must_use]
pub fn format_canonical_toml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) <= 0x1F || (c as u32) == 0x7F => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn format_inline_table(
    tbl: &BTreeMap<String, TomlValue>,
    crate_name: &str,
    path: &str,
) -> Result<String, String> {
    let mut out = String::from("{");
    for (idx, (k, v)) in tbl.iter().enumerate() {
        if idx > 0 {
            out.push_str(", ");
        }
        let child_path = format!("{path}.{k}");
        out.push_str(&format_canonical_toml_string(k));
        out.push_str(" = ");
        out.push_str(&format_canonical_value(v, crate_name, &child_path)?);
    }
    out.push('}');
    Ok(out)
}

fn format_canonical_value(
    v: &TomlValue,
    crate_name: &str,
    key_path: &str,
) -> Result<String, String> {
    match v {
        TomlValue::String(s) => Ok(format_canonical_toml_string(s)),
        TomlValue::Bool(b) => Ok(if *b { "true" } else { "false" }.to_owned()),
        TomlValue::Array(items) => {
            let mut out = String::from("[");
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push_str(", ");
                }
                let item_path = format!("{key_path}[{idx}]");
                out.push_str(&format_canonical_value(item, crate_name, &item_path)?);
            }
            out.push(']');
            Ok(out)
        }
        TomlValue::Table(tbl) => format_inline_table(tbl, crate_name, key_path),
        TomlValue::Integer(_) => Err(format!(
            "crate `{crate_name}` key `{key_path}`: unsupported canonical TOML value type (integer)"
        )),
    }
}

fn emit_canonical_table(
    out: &mut String,
    path: &[&str],
    tbl: &BTreeMap<String, TomlValue>,
    crate_name: &str,
) -> Result<(), String> {
    out.push('[');
    for (idx, seg) in path.iter().enumerate() {
        if idx > 0 {
            out.push('.');
        }
        out.push_str(&format_canonical_toml_string(seg));
    }
    out.push_str("]\n");

    let prefix = path.join(".");
    for (k, v) in tbl {
        if matches!(v, TomlValue::Table(_)) {
            continue;
        }
        let key_path = format!("{prefix}.{k}");
        out.push_str(&format_canonical_toml_string(k));
        out.push_str(" = ");
        out.push_str(&format_canonical_value(v, crate_name, &key_path)?);
        out.push('\n');
    }
    for (k, v) in tbl {
        if let TomlValue::Table(child) = v {
            let mut child_path = path.to_vec();
            child_path.push(k.as_str());
            emit_canonical_table(out, &child_path, child, crate_name)?;
        }
    }
    Ok(())
}

/// Produce the exact §41.5 canonical TOML tag-`0x11` payload for `[dependencies]` and `[features]`.
///
/// # Errors
/// Fails on any TOML parse error (including datetimes/floats) or unsupported value inside
/// `[dependencies]` or `[features]`, naming the crate and key/line.
pub fn canonical_toml_payload(toml_text: &str, crate_name: &str) -> Result<Vec<u8>, String> {
    let root = parse_toml(toml_text)
        .map_err(|e| format!("crate `{crate_name}` Cargo.toml parse failure: {e}"))?;
    let mut out = String::new();
    for section in ["dependencies", "features"] {
        if let Some(val) = root.get(section) {
            let tbl = val.as_table().ok_or_else(|| {
                format!("crate `{crate_name}` key `{section}`: expected TOML table")
            })?;
            emit_canonical_table(&mut out, &[section], tbl, crate_name)?;
        }
    }
    Ok(out.into_bytes())
}

/// Normalize hash string by stripping an optional `b3:` prefix for comparison.
#[must_use]
pub fn strip_b3_prefix(h: &str) -> &str {
    h.strip_prefix("b3:").unwrap_or(h)
}

/// Compute `deps_clone_blake3` (`fchem-deps-clone-v1`) over `(relative_utf8_path, raw_bytes)`.
/// Sorts strictly byte-wise ascending on the UTF-8 path encoding.
#[must_use]
pub fn hash_deps_clone_files(files: &[(String, Vec<u8>)]) -> String {
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut stream = Vec::new();
    push_record(&mut stream, TAG_DOMAIN, DOMAIN_DEPS_CLONE.as_bytes());
    for (path, bytes) in sorted {
        push_record(&mut stream, TAG_PATH, path.as_bytes());
        push_record(&mut stream, TAG_BYTES, bytes);
    }
    b3::hex(&b3::hash(&stream))
}

/// Compute `deps_clone_blake3` over a git clone's `git ls-files` tracked paths.
///
/// # Errors
/// Fails if `git ls-files -z` fails, contains non-UTF-8 paths, or a tracked file is unreadable.
pub fn hash_deps_clone_dir(clone_dir: &Path) -> Result<String, String> {
    hash_and_index(clone_dir, &mut BTreeMap::new())
}

// Reuse the regular files read for the clone digest. An ignored manifest,
// symlink or neighbouring crate cannot attest the requested package.
fn hash_and_index(
    clone_dir: &Path,
    packages: &mut BTreeMap<PathBuf, String>,
) -> Result<String, String> {
    let out = super::clone_git(clone_dir)
        .args(["ls-files", "-s", "-z"])
        .output()
        .map_err(|e| format!("git ls-files failed in `{}`: {e}", clone_dir.display()))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files failed in `{}`: {}",
            clone_dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut files = Vec::new();
    for raw in out.stdout.split(|&b| b == 0) {
        if raw.is_empty() {
            continue;
        }
        let Some(tab_pos) = raw.iter().position(|&b| b == b'\t') else {
            return Err(format!(
                "malformed `git ls-files -s -z` entry in `{}`",
                clone_dir.display()
            ));
        };
        let meta = std::str::from_utf8(&raw[..tab_pos])
            .map_err(|_| format!("non-UTF-8 index metadata in `{}`", clone_dir.display()))?;
        let mut parts = meta.split_whitespace();
        let mode = parts.next().unwrap_or("");
        let git_sha = parts.next().unwrap_or("");
        let rel = std::str::from_utf8(&raw[tab_pos + 1..])
            .map_err(|_| format!("non-UTF-8 tracked path in `{}`", clone_dir.display()))?
            .replace('\\', "/");
        let full = clone_dir.join(&rel);
        let bytes = match mode {
            "120000" => std::fs::read_link(&full)
                .map_err(|e| {
                    format!(
                        "unreadable tracked symlink `{}/{rel}`: {e}",
                        clone_dir.display()
                    )
                })?
                .to_string_lossy()
                .into_owned()
                .into_bytes(),
            "160000" => git_sha.as_bytes().to_vec(),
            _ => std::fs::read(&full).map_err(|e| {
                format!(
                    "unreadable tracked file `{}/{rel}`: {e}",
                    clone_dir.display()
                )
            })?,
        };
        if matches!(mode, "100644" | "100755")
            && full.ends_with("Cargo.toml")
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Some(name) = crate::check_slots::package_name(text)
        {
            packages.insert(full, name);
        }
        files.push((rel, bytes));
    }
    Ok(hash_deps_clone_files(&files))
}

/// Check that a `.deps/` git clone has a clean working tree (no edits and no untracked files).
///
/// # Errors
/// Returns the porcelain status lines when dirty or an execution error message.
pub fn check_deps_clean(clone_dir: &Path) -> Result<(), Vec<String>> {
    let out = super::clone_git(clone_dir)
        .args(["status", "--porcelain=v1", "--untracked-files=all"])
        .output()
        .map_err(|e| {
            vec![format!(
                "git status failed in `{}`: {e}",
                clone_dir.display()
            )]
        })?;
    if !out.status.success() {
        return Err(vec![format!(
            "git status failed in `{}`: {}",
            clone_dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )]);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let dirty: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect();
    if dirty.is_empty() { Ok(()) } else { Err(dirty) }
}

/// One crate's normal-build inputs for §41.5 `normal_build_inputs_blake3`.
#[derive(Debug, Clone)]
pub struct CrateBuildInputs {
    pub package_name: String,
    /// `(relative_utf8_path, raw_bytes)` for `src/**` and `build.rs`.
    pub files: Vec<(String, Vec<u8>)>,
    /// Canonical TOML bytes (tag `0x11` payload).
    pub canonical_toml: Vec<u8>,
}

/// Compute `normal_build_inputs_blake3` (`fchem-normal-build-inputs-v1`) over one or more crates.
/// Crates are ordered byte-wise ascending by package name; files byte-wise ascending by UTF-8 path.
#[must_use]
pub fn hash_normal_build_inputs(crates: &[CrateBuildInputs]) -> String {
    let mut sorted_crates: Vec<&CrateBuildInputs> = crates.iter().collect();
    sorted_crates.sort_by(|a, b| a.package_name.as_bytes().cmp(b.package_name.as_bytes()));
    let mut stream = Vec::new();
    push_record(
        &mut stream,
        TAG_DOMAIN,
        DOMAIN_NORMAL_BUILD_INPUTS.as_bytes(),
    );
    for c in sorted_crates {
        push_record(&mut stream, TAG_CRATE, c.package_name.as_bytes());
        let mut sorted_files: Vec<&(String, Vec<u8>)> = c.files.iter().collect();
        sorted_files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        for (path, bytes) in sorted_files {
            push_record(&mut stream, TAG_PATH, path.as_bytes());
            push_record(&mut stream, TAG_BYTES, bytes);
        }
        push_record(&mut stream, TAG_TOML, &c.canonical_toml);
    }
    b3::hex(&b3::hash(&stream))
}

fn collect_src_files(
    base: &Path,
    dir: &Path,
    out: &mut Vec<(String, Vec<u8>)>,
) -> Result<(), String> {
    let rd =
        std::fs::read_dir(dir).map_err(|e| format!("read_dir `{}` failed: {e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("dir entry in `{}` failed: {e}", dir.display()))?;
        let ft = entry
            .file_type()
            .map_err(|e| format!("file_type `{}` failed: {e}", entry.path().display()))?;
        let p = entry.path();
        if ft.is_dir() {
            collect_src_files(base, &p, out)?;
        } else if ft.is_file() {
            let rel = p
                .strip_prefix(base)
                .map_err(|e| format!("strip_prefix `{}` failed: {e}", p.display()))?
                .to_str()
                .ok_or_else(|| format!("non-UTF-8 path `{}`", p.display()))?
                .replace('\\', "/");
            let bytes =
                std::fs::read(&p).map_err(|e| format!("read `{}` failed: {e}", p.display()))?;
            out.push((rel, bytes));
        }
    }
    Ok(())
}

/// Read one crate directory (`Cargo.toml`, `src/**`, `build.rs`) into [`CrateBuildInputs`].
///
/// # Errors
/// Fails if `Cargo.toml` is missing/malformed or holds an unsupported value in `[dependencies]`/`[features]`.
pub fn load_crate_build_inputs(
    package_name: &str,
    crate_dir: &Path,
) -> Result<CrateBuildInputs, String> {
    let manifest_path = crate_dir.join("Cargo.toml");
    let toml_text = std::fs::read_to_string(&manifest_path).map_err(|e| {
        format!(
            "crate `{package_name}` missing `{}`: {e}",
            manifest_path.display()
        )
    })?;
    let canonical_toml = canonical_toml_payload(&toml_text, package_name)?;
    let mut files = Vec::new();
    let build_rs = crate_dir.join("build.rs");
    if build_rs.is_file() {
        let bytes = std::fs::read(&build_rs)
            .map_err(|e| format!("crate `{package_name}` unreadable build.rs: {e}"))?;
        files.push(("build.rs".to_owned(), bytes));
    }
    let src_dir = crate_dir.join("src");
    if src_dir.is_dir() {
        collect_src_files(crate_dir, &src_dir, &mut files)?;
    }
    Ok(CrateBuildInputs {
        package_name: package_name.to_owned(),
        files,
        canonical_toml,
    })
}

/// Find crate directories inside a `.deps/<repo>` clone by matching `[package].name` in `Cargo.toml`.
///
/// Uses deterministic sorted BFS and skips test/fixture/example/bench/build directories so the
/// shallowest real crate always wins reproducibly.
pub(crate) fn find_clone_crates(clone_dir: &Path) -> BTreeMap<String, std::path::PathBuf> {
    let mut map = BTreeMap::new();
    let mut queue = VecDeque::new();
    queue.push_back(clone_dir.to_path_buf());
    while let Some(dir) = queue.pop_front() {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file()
            && let Ok(raw) = std::fs::read_to_string(&manifest)
            && let Ok(root) = parse_toml(&raw)
            && let Some(name) = root
                .get("package")
                .and_then(TomlValue::as_table)
                .and_then(|p| p.get("name"))
                .and_then(TomlValue::as_str)
        {
            map.entry(name.to_owned()).or_insert_with(|| dir.clone());
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            let mut entries: Vec<_> = rd.flatten().collect();
            entries.sort_by_key(std::fs::DirEntry::file_name);
            for entry in entries {
                let fname = entry.file_name();
                let skipped = matches!(
                    fname.to_str(),
                    Some(".git" | "target" | "tests" | "fixtures" | "examples" | "benches")
                );
                if !skipped && entry.file_type().is_ok_and(|ft| ft.is_dir()) {
                    queue.push_back(entry.path());
                }
            }
        }
    }
    map
}

/// Parse optional `clone\t<name>\t<hash>` sibling-clone entries from `upstream.lock` (§32.5).
#[must_use]
pub fn parse_upstream_sibling_hashes(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        if parts.next() == Some("clone")
            && let (Some(name), Some(hash)) = (parts.next(), parts.next())
            && !name.is_empty()
            && !hash.is_empty()
        {
            out.insert(name.to_owned(), hash.to_owned());
        }
    }
    out
}

fn check_path_packages(
    repo_root: &Path,
    ws: &super::WorkspaceLockInput,
    pins: &BTreeMap<&str, &str>,
    packages: &BTreeMap<PathBuf, String>,
    clone_hashes: &BTreeMap<String, Result<String, String>>,
    findings: &mut Vec<IntegrityFinding>,
) {
    let deps_dir = repo_root.join(".deps");
    let Ok(meta) = &ws.meta else { return };
    let expected = if let Some(probe) = ws.name.strip_prefix("probe:") {
        repo_root.join("probes").join(probe)
    } else if ws.name == "worker" {
        repo_root.join("workers/fsim-worker")
    } else {
        return;
    };
    if Path::new(&meta.workspace_root) != expected {
        findings.push(IntegrityFinding {
            subject: ws.name.clone(),
            detail: format!(
                "metadata workspace_root does not match {}",
                expected.display()
            ),
        });
    }
    let mut locked = ws
        .lock_after
        .as_deref()
        .and_then(|raw| std::str::from_utf8(raw).ok())
        .and_then(|s| super::parse_cargo_lock(s).ok())
        .unwrap_or_default();
    locked.retain(|p| p.source.is_none());
    for pkg in meta.packages.values().filter(|p| p.source.is_none()) {
        let path = Path::new(&pkg.manifest_path);
        let slot = locked
            .iter()
            .position(|p| p.name == pkg.name && p.version == pkg.version);
        if let Some(index) = slot {
            locked.swap_remove(index);
        }
        if slot.is_none()
            || path.canonicalize().ok().as_deref() != Some(path)
            || !path.starts_with(repo_root)
        {
            findings.push(IntegrityFinding {
                subject: format!("{}:{}", ws.name, pkg.name),
                detail: format!(
                    "{} is not a unique locked path in this checkout",
                    path.display()
                ),
            });
            continue;
        }
        let Ok(rel) = path.strip_prefix(&deps_dir) else {
            if !path.ends_with("Cargo.toml")
                || std::fs::read_to_string(path)
                    .ok()
                    .and_then(|s| crate::check_slots::package_name(&s))
                    .as_ref()
                    != Some(&pkg.name)
            {
                findings.push(IntegrityFinding {
                    subject: format!("{}:{}", ws.name, pkg.name),
                    detail: format!("{} is not the local package manifest", path.display()),
                });
            }
            continue;
        };
        let repo = rel
            .iter()
            .next()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if packages.get(path) != Some(&pkg.name)
            || !matches!(clone_hashes.get(repo), Some(Ok(_)))
            || !pins
                .get(repo)
                .is_some_and(|pin| ws.deps_heads.get(repo).map(String::as_str) == Some(*pin))
        {
            findings.push(IntegrityFinding {
                    subject: format!("{}:{}", ws.name, pkg.name),
                    detail: format!("{} does not match a tracked manifest, locked package and pinned .deps/{repo} HEAD", path.display()),
                });
        }
    }
    for missing in locked {
        findings.push(IntegrityFinding {
            subject: format!("{}:{}", ws.name, missing.name),
            detail: format!(
                "path package {} missing from locked metadata",
                missing.version
            ),
        });
    }
}

/// Verify integrity of present `.deps/` clones, normal-build inputs, and `upstream.lock` sibling hashes.
#[must_use]
pub fn evaluate_integrity(
    repo_root: &Path,
    manifest: &StackManifest,
    upstream_lock: Option<&str>,
) -> Vec<IntegrityFinding> {
    evaluate_with_paths(repo_root, manifest, upstream_lock, &[])
}

pub(super) fn evaluate_with_paths(
    repo_root: &Path,
    manifest: &StackManifest,
    upstream_lock: Option<&str>,
    workspaces: &[super::WorkspaceLockInput],
) -> Vec<IntegrityFinding> {
    let mut findings = Vec::new();
    let repo_root = repo_root
        .canonicalize()
        .unwrap_or_else(|_| repo_root.to_owned());
    let deps_dir = repo_root.join(".deps");
    let mut packages = BTreeMap::new();

    // 1. Clean working tree check on every present `.deps/<name>` git clone.
    let mut clone_hashes: BTreeMap<String, Result<String, String>> = BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(&deps_dir) {
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let p = entry.path();
            if !p.is_dir() || (!p.join(".git").exists()) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Err(dirty) = check_deps_clean(&p) {
                findings.push(IntegrityFinding {
                    subject: format!(".deps/{name}"),
                    detail: format!(
                        "dirty working tree in pinned clone (NONGOAL-05): {}",
                        dirty.join("; ")
                    ),
                });
            }
            clone_hashes.insert(name, hash_and_index(&p, &mut packages));
        }
    }

    // Check transitive siblings too. Some, such as frankenscipy, have their
    // commit in upstream.lock rather than a rev on the foundation row.
    let mut pins: BTreeMap<_, _> = manifest
        .rows
        .iter()
        .filter(|r| {
            super::shared_rev::workspace_in_row_scope("worker", r)
                || super::shared_rev::workspace_in_row_scope("main", r)
        })
        .filter_map(|r| Some((r.name.as_str(), r.rev.as_deref()?)))
        .collect();
    for line in upstream_lock.unwrap_or_default().lines() {
        let mut fields = line.split('\t');
        if fields.next() == Some("clone")
            && let (Some(name), Some(rev)) = (fields.next(), fields.nth(1))
        {
            pins.entry(name).or_insert(rev);
        }
    }
    for ws in workspaces {
        check_path_packages(
            &repo_root,
            ws,
            &pins,
            &packages,
            &clone_hashes,
            &mut findings,
        );
    }

    // 2. Compare `deps_clone_blake3` and `normal_build_inputs_blake3` on every `[[foundation]]` row
    // whose `.deps/<name>` clone is present on disk.
    let mut crate_maps: BTreeMap<String, BTreeMap<String, std::path::PathBuf>> = BTreeMap::new();
    for row in &manifest.rows {
        let clone_dir = deps_dir.join(&row.name);
        if !clone_dir.is_dir() {
            continue;
        }
        if let Some(expected) = &row.deps_clone_blake3 {
            match clone_hashes.get(&row.name) {
                Some(Ok(actual)) => {
                    if strip_b3_prefix(expected) != actual {
                        findings.push(IntegrityFinding {
                            subject: format!("{}:.deps/{}", row.id, row.name),
                            detail: format!(
                                "deps_clone_blake3 mismatch: lock `{expected}` != actual `{actual}`"
                            ),
                        });
                    }
                }
                Some(Err(e)) => findings.push(IntegrityFinding {
                    subject: format!("{}:.deps/{}", row.id, row.name),
                    detail: e.clone(),
                }),
                None => findings.push(IntegrityFinding {
                    subject: format!("{}:.deps/{}", row.id, row.name),
                    detail: "`.deps/` clone is not a git repository".to_owned(),
                }),
            }
        }
        if let Some(expected) = &row.normal_build_inputs_blake3 {
            let cmap = crate_maps
                .entry(row.name.clone())
                .or_insert_with(|| find_clone_crates(&clone_dir));
            let target_crates: Vec<String> = if row.crates.is_empty() {
                vec![row.name.clone()]
            } else {
                row.crates.clone()
            };
            let mut inputs = Vec::new();
            let mut ok = true;
            for pkg in &target_crates {
                let Some(cdir) = cmap.get(pkg) else {
                    findings.push(IntegrityFinding {
                        subject: format!("{}:{pkg}", row.id),
                        detail: format!("consumed crate `{pkg}` not found in `.deps/{}`", row.name),
                    });
                    ok = false;
                    continue;
                };
                match load_crate_build_inputs(pkg, cdir) {
                    Ok(ci) => inputs.push(ci),
                    Err(e) => {
                        findings.push(IntegrityFinding {
                            subject: format!("{}:{pkg}", row.id),
                            detail: e,
                        });
                        ok = false;
                    }
                }
            }
            if ok {
                let actual = hash_normal_build_inputs(&inputs);
                if strip_b3_prefix(expected) != actual {
                    findings.push(IntegrityFinding {
                        subject: format!("{}:{}", row.id, row.name),
                        detail: format!(
                            "normal_build_inputs_blake3 mismatch: lock `{expected}` != actual `{actual}`"
                        ),
                    });
                }
            }
        }
    }

    // 3. Recompute §32.5 sibling-clone hashes listed in `upstream.lock` when clones exist.
    if let Some(up_text) = upstream_lock {
        for (name, expected) in parse_upstream_sibling_hashes(up_text) {
            let clone_dir = deps_dir.join(&name);
            if !clone_dir.is_dir() {
                continue;
            }
            match clone_hashes.get(&name) {
                Some(Ok(actual)) => {
                    if strip_b3_prefix(&expected) != actual {
                        findings.push(IntegrityFinding {
                            subject: format!("upstream.lock:{name}"),
                            detail: format!(
                                "sibling clone hash mismatch: lock `{expected}` != actual `{actual}`"
                            ),
                        });
                    }
                }
                Some(Err(e)) => findings.push(IntegrityFinding {
                    subject: format!("upstream.lock:{name}"),
                    detail: e.clone(),
                }),
                None => findings.push(IntegrityFinding {
                    subject: format!("upstream.lock:{name}"),
                    detail: format!("`.deps/{name}` sibling clone is not a git repository"),
                }),
            }
        }
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN_INPUT: &str = r#"
[package]
name = "demo"
version = "0.1.0"

[dependencies]
serde = { version = "1", default-features = false }

[features]
default = ["z", "a"]
"#;

    const GOLDEN_EXPECTED: &str = concat!(
        "[\"dependencies\"]\n",
        "[\"dependencies\".\"serde\"]\n",
        "\"default-features\" = false\n",
        "\"version\" = \"1\"\n",
        "[\"features\"]\n",
        "\"default\" = [\"z\", \"a\"]\n",
    );

    #[test]
    fn golden_canonical_toml_matches_section_41_5_verbatim() {
        let got = canonical_toml_payload(GOLDEN_INPUT, "demo").unwrap();
        assert_eq!(std::str::from_utf8(&got).unwrap(), GOLDEN_EXPECTED);

        // Equivalent spellings (reordered keys, dotted keys, standard table, comments, escapes).
        let equiv = r#"
# comments ignored
[features]
"default" = ["\u007A", "a"] # unicode escape for 'z'

[dependencies.serde]
default-features = false
version = '1'
"#;
        assert_eq!(canonical_toml_payload(equiv, "demo").unwrap(), got);

        // Reversing array order MUST change bytes.
        let reversed = GOLDEN_INPUT.replace("[\"z\", \"a\"]", "[\"a\", \"z\"]");
        assert_ne!(canonical_toml_payload(&reversed, "demo").unwrap(), got);
    }

    #[test]
    fn canonical_toml_edge_cases_and_parse_failures() {
        // Neither table -> empty payload.
        assert!(
            canonical_toml_payload("[package]\nname = \"x\"\n", "x")
                .unwrap()
                .is_empty()
        );

        // Present empty `[features]` table -> header + LF.
        let empty_feat = canonical_toml_payload("[features]\n", "x").unwrap();
        assert_eq!(
            std::str::from_utf8(&empty_feat).unwrap(),
            "[\"features\"]\n"
        );

        // Control char U+0007, DEL U+007F, quote and backslash escapes.
        let esc = canonical_toml_payload(
            "[dependencies]\na = \"x\\u0007\\\"\\\\\\u007F\"\n",
            "esc-crate",
        )
        .unwrap();
        assert_eq!(
            std::str::from_utf8(&esc).unwrap(),
            "[\"dependencies\"]\n\"a\" = \"x\\u0007\\\"\\\\\\u007F\"\n"
        );

        // Parse failure & datetime value must fail naming crate.
        let dt_err =
            canonical_toml_payload("[dependencies]\nfoo = 2026-01-01\n", "bad-dt").unwrap_err();
        assert!(dt_err.contains("bad-dt"), "{dt_err}");

        // Unsupported integer value in `[dependencies]` must fail naming crate and key.
        let int_err = canonical_toml_payload("[dependencies]\nfoo = 42\n", "bad-int").unwrap_err();
        assert!(
            int_err.contains("bad-int") && int_err.contains("dependencies.foo"),
            "{int_err}"
        );
    }

    #[test]
    fn length_delimited_framing_and_bytewise_order_invariants() {
        // Path `a` + bytes `bc` != path `ab` + bytes `c` for both digests.
        let d1 = hash_deps_clone_files(&[("a".into(), b"bc".to_vec())]);
        let d2 = hash_deps_clone_files(&[("ab".into(), b"c".to_vec())]);
        assert_ne!(d1, d2);

        let n1 = hash_normal_build_inputs(&[CrateBuildInputs {
            package_name: "p".into(),
            files: vec![("a".into(), b"bc".to_vec())],
            canonical_toml: Vec::new(),
        }]);
        let n2 = hash_normal_build_inputs(&[CrateBuildInputs {
            package_name: "p".into(),
            files: vec![("ab".into(), b"c".to_vec())],
            canonical_toml: Vec::new(),
        }]);
        assert_ne!(n1, n2);

        // Byte-wise UTF-8 ordering: `B.rs` (0x42) before `a.rs` (0x61), non-ASCII after ASCII.
        let ordered = vec![
            ("B.rs".into(), b"1".to_vec()),
            ("a.rs".into(), b"2".to_vec()),
            ("é.rs".into(), b"3".to_vec()),
        ];
        let shuffled = vec![
            ("é.rs".into(), b"3".to_vec()),
            ("a.rs".into(), b"2".to_vec()),
            ("B.rs".into(), b"1".to_vec()),
        ];
        assert_eq!(
            hash_deps_clone_files(&ordered),
            hash_deps_clone_files(&shuffled)
        );
    }

    #[test]
    fn property_canonical_toml_equivalence_200_cases() {
        let mut seed: u64 = 0xBD60_5001;
        let mut next = || -> u64 {
            seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        for case in 0..200u64 {
            let case_seed = next();
            let v1 = format!("{}.{}", (case_seed % 5) + 1, (case_seed >> 4) % 9);
            let opt = (case_seed & 1) == 0;
            let f_a = format!("feat_{}", (case_seed >> 8) % 7);
            let f_b = format!("feat_{}", ((case_seed >> 8) % 7) + 10);

            let form_a = format!(
                "[dependencies]\nalpha = {{ version = \"{v1}\", optional = {opt} }}\nbeta = \"0.2\"\n\n[features]\ndefault = [\"{f_a}\", \"{f_b}\"]\n"
            );
            let form_b = format!(
                "# shuffled\n[features]\n\"default\" = [\"{f_a}\", \"{f_b}\"]\n\n[dependencies]\nbeta = '0.2'\n\n[dependencies.alpha]\noptional = {opt}\nversion = \"{v1}\"\n"
            );
            let ca = canonical_toml_payload(&form_a, "prop").unwrap();
            let cb = canonical_toml_payload(&form_b, "prop").unwrap();
            assert_eq!(
                ca, cb,
                "case {case} seed {case_seed}: canonical TOML diverged"
            );
            let ha = hash_normal_build_inputs(&[CrateBuildInputs {
                package_name: "prop".into(),
                files: vec![("src/lib.rs".into(), b"pub fn f() {}".to_vec())],
                canonical_toml: ca,
            }]);
            let hb = hash_normal_build_inputs(&[CrateBuildInputs {
                package_name: "prop".into(),
                files: vec![("src/lib.rs".into(), b"pub fn f() {}".to_vec())],
                canonical_toml: cb,
            }]);
            assert_eq!(ha, hb, "case {case} seed {case_seed}: digest diverged");

            let reversed = form_a.replace(
                &format!("[\"{f_a}\", \"{f_b}\"]"),
                &format!("[\"{f_b}\", \"{f_a}\"]"),
            );
            assert_ne!(
                canonical_toml_payload(&reversed, "prop").unwrap(),
                canonical_toml_payload(&form_a, "prop").unwrap(),
                "case {case} seed {case_seed}: reversed array did not change bytes"
            );
        }
    }

    #[test]
    fn property_one_byte_sensitivity_200_cases() {
        let mut seed: u64 = 0xBD60_5002;
        let mut next = || -> u64 {
            seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        for case in 0..200u64 {
            let s = next();
            let files = vec![
                (
                    "Cargo.toml".into(),
                    format!("[package]\nname = \"c{case}\"\n").into_bytes(),
                ),
                (
                    "src/lib.rs".into(),
                    format!("pub const X: u64 = {s};\n").into_bytes(),
                ),
                (
                    "build.rs".into(),
                    format!("fn main() {{ let _ = {case}; }}\n").into_bytes(),
                ),
            ];
            let base_clone = hash_deps_clone_files(&files);
            let idx = (s as usize) % files.len();
            let mut mutated = files.clone();
            let b_idx = ((s >> 8) as usize) % mutated[idx].1.len();
            mutated[idx].1[b_idx] ^= 0x01;
            assert_ne!(
                base_clone,
                hash_deps_clone_files(&mutated),
                "case {case} seed {s} path {}: 1-byte flip did not change deps_clone_blake3",
                files[idx].0
            );

            let nb_files = vec![files[1].clone(), files[2].clone()];
            let base_nb = hash_normal_build_inputs(&[CrateBuildInputs {
                package_name: format!("c{case}"),
                files: nb_files.clone(),
                canonical_toml: Vec::new(),
            }]);
            let n_idx = (s as usize) % nb_files.len();
            let mut mut_nb = nb_files.clone();
            let nb_b = ((s >> 12) as usize) % mut_nb[n_idx].1.len();
            mut_nb[n_idx].1[nb_b] ^= 0x01;
            assert_ne!(
                base_nb,
                hash_normal_build_inputs(&[CrateBuildInputs {
                    package_name: format!("c{case}"),
                    files: mut_nb,
                    canonical_toml: Vec::new(),
                }]),
                "case {case} seed {s} path {}: 1-byte flip did not change normal_build_inputs_blake3",
                nb_files[n_idx].0
            );
        }
    }
}

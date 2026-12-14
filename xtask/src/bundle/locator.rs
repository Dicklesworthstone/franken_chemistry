//! Std-only git object locator resolver for Portable Evidence Bundle v1 (BD-553.03; §0.6, §41.7).
//!
//! Resolves `(commit, tree, blob, path, line_start..=line_end, dirty_patch)` strictly via
//! `git cat-file` and `git ls-tree` (or an isolated scratch bare repo unbundled from a
//! BLAKE3-verified authorized `git bundle`), with `GIT_CONFIG_NOSYSTEM=1` and
//! `GIT_CONFIG_GLOBAL=/dev/null` so the author's `$HOME` is never read.

use std::fmt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::dsr::{git_cmd, isolated_git_cmd};
use crate::journey::b3;

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

/// Recorded immutable git source locator for a single bundle entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocator {
    pub commit: String,
    pub tree: String,
    pub blob: String,
    pub path: String,
    /// 1-indexed inclusive start line; `0` (with `line_end == 0`) means the entire blob.
    pub line_start: usize,
    /// 1-indexed inclusive end line; `0` (with `line_start == 0`) means the entire blob.
    pub line_end: usize,
    /// Optional repo-relative or bundle-relative path to an authorized `git bundle` (BD-004.01).
    pub git_bundle: Option<String>,
    /// Required `b3:<hex64>` digest of `git_bundle` when `git_bundle` is `Some`.
    pub git_bundle_blake3: Option<String>,
    /// Optional repo-relative or bundle-relative path to a dirty-worktree unified patch.
    pub dirty_patch: Option<String>,
    /// Required `b3:<hex64>` digest of `dirty_patch` when `dirty_patch` is `Some`.
    pub dirty_patch_blake3: Option<String>,
}

/// Verified bytes and BLAKE3 digest resolved strictly by recorded object IDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSource {
    pub bytes: Vec<u8>,
    pub blake3: String,
    pub commit: String,
    pub tree: String,
    pub blob: String,
    pub path: String,
}

/// Typed refusal errors emitted by [`resolve_locator`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocatorError {
    ForbiddenHeadRef {
        field: &'static str,
        value: String,
    },
    InvalidObjectId {
        field: &'static str,
        value: String,
    },
    UnsafePath {
        field: &'static str,
        value: String,
        detail: String,
    },
    MissingDigest {
        field: &'static str,
    },
    BundleDigestMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    PatchDigestMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    UnknownObject {
        kind: &'static str,
        id: String,
    },
    CommitTreeMismatch {
        commit: String,
        expected_tree: String,
        actual_tree: String,
    },
    PathNotInTree {
        tree: String,
        path: String,
    },
    TreeBlobMismatch {
        tree: String,
        path: String,
        expected_blob: String,
        actual_blob: String,
    },
    SpanOutOfBounds {
        line_start: usize,
        line_end: usize,
        total_lines: usize,
    },
    PatchApplyFailed {
        detail: String,
    },
    GitFailed {
        detail: String,
    },
    Io {
        detail: String,
    },
}

impl LocatorError {
    /// Machine-readable rule tag for diagnostics and tests.
    #[must_use]
    pub const fn rule_tag(&self) -> &'static str {
        match self {
            Self::ForbiddenHeadRef { .. } => "bundle/head-ref-forbidden",
            Self::InvalidObjectId { .. } => "bundle/invalid-object-id",
            Self::UnsafePath { .. } => "bundle/unsafe-path",
            Self::MissingDigest { .. } => "bundle/missing-digest",
            Self::BundleDigestMismatch { .. } => "bundle/git-bundle-digest-mismatch",
            Self::PatchDigestMismatch { .. } => "bundle/patch-digest-mismatch",
            Self::UnknownObject { .. } => "bundle/unknown-object-id",
            Self::CommitTreeMismatch { .. } => "bundle/commit-tree-mismatch",
            Self::PathNotInTree { .. } => "bundle/path-not-in-tree",
            Self::TreeBlobMismatch { .. } => "bundle/tree-blob-mismatch",
            Self::SpanOutOfBounds { .. } => "bundle/span-out-of-bounds",
            Self::PatchApplyFailed { .. } => "bundle/patch-apply-failed",
            Self::GitFailed { .. } => "bundle/git-failed",
            Self::Io { .. } => "bundle/io-error",
        }
    }
}

impl fmt::Display for LocatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForbiddenHeadRef { field, value } => write!(
                f,
                "locator `{field}` names symbolic/HEAD ref `{value}` (HEAD resolution is forbidden; §0.6, G-DATA-94)"
            ),
            Self::InvalidObjectId { field, value } => write!(
                f,
                "locator `{field}` must be a 40-char lowercase hex SHA-1 object id, got `{value}`"
            ),
            Self::UnsafePath {
                field,
                value,
                detail,
            } => write!(f, "locator `{field}` path `{value}` rejected: {detail}"),
            Self::MissingDigest { field } => {
                write!(f, "locator missing required BLAKE3 digest `{field}`")
            }
            Self::BundleDigestMismatch {
                path,
                expected,
                actual,
            } => write!(
                f,
                "authorized git bundle `{path}` BLAKE3 mismatch: expected {expected}, actual {actual}"
            ),
            Self::PatchDigestMismatch {
                path,
                expected,
                actual,
            } => write!(
                f,
                "dirty-worktree patch `{path}` BLAKE3 mismatch: expected {expected}, actual {actual}"
            ),
            Self::UnknownObject { kind, id } => {
                write!(f, "unknown git {kind} object `{id}` (never falls back to HEAD)")
            }
            Self::CommitTreeMismatch {
                commit,
                expected_tree,
                actual_tree,
            } => write!(
                f,
                "commit `{commit}` tree mismatch: recorded `{expected_tree}`, actual `{actual_tree}`"
            ),
            Self::PathNotInTree { tree, path } => {
                write!(f, "path `{path}` not present in recorded tree `{tree}`")
            }
            Self::TreeBlobMismatch {
                tree,
                path,
                expected_blob,
                actual_blob,
            } => write!(
                f,
                "tree `{tree}` path `{path}` blob mismatch: recorded `{expected_blob}`, actual `{actual_blob}`"
            ),
            Self::SpanOutOfBounds {
                line_start,
                line_end,
                total_lines,
            } => write!(
                f,
                "line span {line_start}..={line_end} out of bounds for {total_lines}-line object"
            ),
            Self::PatchApplyFailed { detail } => {
                write!(f, "dirty-worktree patch failed to apply: {detail}")
            }
            Self::GitFailed { detail } => write!(f, "git plumbing command failed: {detail}"),
            Self::Io { detail } => write!(f, "I/O error: {detail}"),
        }
    }
}

impl std::error::Error for LocatorError {}

/// Validate that `value` is a 40-char lowercase hex SHA-1 and explicitly reject HEAD/symbolic refs.
pub fn validate_sha1(field: &'static str, value: &str) -> Result<(), LocatorError> {
    let trimmed = value.trim();
    let upper = trimmed.to_ascii_uppercase();
    if upper == "HEAD"
        || upper.starts_with("HEAD~")
        || upper.starts_with("HEAD^")
        || upper.starts_with("HEAD:")
        || trimmed.starts_with("refs/")
        || trimmed == "@"
    {
        return Err(LocatorError::ForbiddenHeadRef {
            field,
            value: value.to_owned(),
        });
    }
    if value.len() != 40
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(LocatorError::InvalidObjectId {
            field,
            value: value.to_owned(),
        });
    }
    Ok(())
}

/// Validate a safe repository-relative POSIX path (rejects absolute paths, `..`, `~`, `$HOME`, backslashes).
pub fn validate_rel_path(field: &'static str, value: &str) -> Result<(), LocatorError> {
    if value.is_empty() {
        return Err(LocatorError::UnsafePath {
            field,
            value: value.to_owned(),
            detail: "path is empty".to_owned(),
        });
    }
    if value.contains('\0') || value.contains('\\') {
        return Err(LocatorError::UnsafePath {
            field,
            value: value.to_owned(),
            detail: "NUL or backslash forbidden".to_owned(),
        });
    }
    if value.starts_with('/')
        || value.starts_with('~')
        || value.contains("$HOME")
        || value.contains("${HOME}")
    {
        return Err(LocatorError::UnsafePath {
            field,
            value: value.to_owned(),
            detail: "absolute or $HOME path forbidden".to_owned(),
        });
    }
    for comp in Path::new(value).components() {
        match comp {
            Component::Normal(_) => {}
            _ => {
                return Err(LocatorError::UnsafePath {
                    field,
                    value: value.to_owned(),
                    detail: "path traversal or non-normal component forbidden".to_owned(),
                });
            }
        }
    }
    Ok(())
}

/// Validate `b3:<64 lowercase hex>` digest format.
pub fn is_valid_b3_digest(s: &str) -> bool {
    let Some(hex) = s.strip_prefix("b3:") else {
        return false;
    };
    hex.len() == 64
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

struct ScratchDirGuard(PathBuf);

impl ScratchDirGuard {
    fn create(prefix: &str) -> Result<Self, LocatorError> {
        let seq = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fchem_{prefix}_{}_{}",
            std::process::id(),
            seq
        ));
        std::fs::create_dir_all(&dir).map_err(|e| LocatorError::Io {
            detail: format!("create scratch dir `{}`: {e}", dir.display()),
        })?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_git_bytes(mut git: Command, args: &[&str]) -> Result<Vec<u8>, LocatorError> {
    let out = git
        .arg("--no-replace-objects")
        .args(args)
        .output()
        .map_err(|e| LocatorError::GitFailed {
            detail: format!("spawn git {:?}: {e}", args),
        })?;
    if !out.status.success() {
        return Err(LocatorError::GitFailed {
            detail: format!(
                "git {:?} exited {:?}: {}",
                args,
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        });
    }
    Ok(out.stdout)
}

fn verify_object_kind(mut git: Command, kind: &'static str, id: &str) -> Result<(), LocatorError> {
    let out = git
        .arg("--no-replace-objects")
        .args(["cat-file", "-t", id])
        .output()
        .map_err(|e| LocatorError::GitFailed {
            detail: format!("spawn git cat-file -t {id}: {e}"),
        })?;
    if !out.status.success() {
        return Err(LocatorError::UnknownObject {
            kind,
            id: id.to_owned(),
        });
    }
    let got = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if got != kind {
        return Err(LocatorError::UnknownObject {
            kind,
            id: format!("{id} (actual type `{got}`)"),
        });
    }
    Ok(())
}

fn resolve_aux_file(bundle_root: &Path, repo_root: &Path, rel: &str) -> PathBuf {
    let in_bundle = bundle_root.join(rel);
    if in_bundle.is_file() {
        in_bundle
    } else {
        repo_root.join(rel)
    }
}

/// Extract a 1-indexed inclusive line span using LF (`0x0A`) line boundaries (matching `split_inclusive`).
pub fn extract_line_span(
    data: &[u8],
    line_start: usize,
    line_end: usize,
) -> Result<Vec<u8>, LocatorError> {
    if line_start == 0 && line_end == 0 {
        return Ok(data.to_vec());
    }
    let lines: Vec<&[u8]> = data.split_inclusive(|&b| b == b'\n').collect();
    if line_start == 0 || line_end < line_start || line_end > lines.len() {
        return Err(LocatorError::SpanOutOfBounds {
            line_start,
            line_end,
            total_lines: lines.len(),
        });
    }
    let mut out = Vec::new();
    for line in &lines[line_start - 1..line_end] {
        out.extend_from_slice(line);
    }
    Ok(out)
}

/// Parse a hunk range like `-10,3` or `+5` into `(start_line, count)`.
fn parse_hunk_range(token: &str, expected_prefix: char) -> Result<(usize, usize), LocatorError> {
    let rest = token
        .strip_prefix(expected_prefix)
        .ok_or_else(|| LocatorError::PatchApplyFailed {
            detail: format!("expected `{expected_prefix}` range token, got `{token}`"),
        })?;
    if let Some((s, c)) = rest.split_once(',') {
        let start = s
            .parse::<usize>()
            .map_err(|_| LocatorError::PatchApplyFailed {
                detail: format!("invalid hunk start `{s}`"),
            })?;
        let count = c
            .parse::<usize>()
            .map_err(|_| LocatorError::PatchApplyFailed {
                detail: format!("invalid hunk count `{c}`"),
            })?;
        Ok((start, count))
    } else {
        let start = rest
            .parse::<usize>()
            .map_err(|_| LocatorError::PatchApplyFailed {
                detail: format!("invalid hunk start `{rest}`"),
            })?;
        Ok((start, 1))
    }
}

/// Apply a standard unified diff (`@@ -old_s,old_c +new_s,new_c @@`) strictly in pure std Rust.
/// Every context (` `) and removed (`-`) line must match the base bytes verbatim.
pub fn apply_unified_patch(base: &[u8], patch_text: &str) -> Result<Vec<u8>, LocatorError> {
    let orig_lines: Vec<Vec<u8>> = base
        .split_inclusive(|&b| b == b'\n')
        .map(|s| s.to_vec())
        .collect();
    let patch_lines: Vec<&str> = patch_text.lines().collect();

    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut orig_idx: usize = 0; // 0-based index into orig_lines
    let mut p_idx: usize = 0;
    let mut saw_hunk = false;

    while p_idx < patch_lines.len() {
        let line = patch_lines[p_idx];
        if line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("diff ") || line.starts_with("index ") {
            p_idx += 1;
            continue;
        }
        if !line.starts_with("@@ ") {
            if !saw_hunk && line.trim().is_empty() {
                p_idx += 1;
                continue;
            }
            return Err(LocatorError::PatchApplyFailed {
                detail: format!("unexpected line outside hunk at patch line {}: `{line}`", p_idx + 1),
            });
        }
        let Some(rest) = line.strip_prefix("@@ ") else {
            unreachable!();
        };
        let Some((header_body, _)) = rest.split_once(" @@") else {
            return Err(LocatorError::PatchApplyFailed {
                detail: format!("malformed hunk header `{line}`"),
            });
        };
        let mut parts = header_body.split_whitespace();
        let old_tok = parts.next().ok_or_else(|| LocatorError::PatchApplyFailed {
            detail: format!("missing old range in `{line}`"),
        })?;
        let new_tok = parts.next().ok_or_else(|| LocatorError::PatchApplyFailed {
            detail: format!("missing new range in `{line}`"),
        })?;
        let (old_start, old_count) = parse_hunk_range(old_tok, '-')?;
        let (_new_start, new_count) = parse_hunk_range(new_tok, '+')?;
        saw_hunk = true;
        p_idx += 1;

        let target_orig_idx = if old_count == 0 {
            old_start
        } else {
            old_start.saturating_sub(1)
        };
        if target_orig_idx < orig_idx || target_orig_idx > orig_lines.len() {
            return Err(LocatorError::PatchApplyFailed {
                detail: format!(
                    "hunk old_start={old_start} out of order/bounds (cursor={orig_idx}, len={})",
                    orig_lines.len()
                ),
            });
        }
        while orig_idx < target_orig_idx {
            out.push(orig_lines[orig_idx].clone());
            orig_idx += 1;
        }

        let mut consumed_old = 0usize;
        let mut emitted_new = 0usize;
        let mut last_tag: u8 = 0;
        while consumed_old < old_count || emitted_new < new_count {
            let hline = *patch_lines
                .get(p_idx)
                .ok_or_else(|| LocatorError::PatchApplyFailed {
                    detail: "unexpected EOF inside unified diff hunk".to_owned(),
                })?;
            p_idx += 1;
            if hline == "\\ No newline at end of file" {
                if last_tag == b'+'
                    && let Some(last) = out.last_mut()
                    && last.ends_with(b"\n")
                {
                    last.pop();
                }
                continue;
            }
            let (tag, body) = hline
                .as_bytes()
                .split_first()
                .ok_or_else(|| LocatorError::PatchApplyFailed {
                    detail: "empty line inside unified diff hunk".to_owned(),
                })?;
            last_tag = *tag;
            let expected_no_nl = body;
            match *tag {
                b' ' => {
                    let actual = orig_lines.get(orig_idx).ok_or_else(|| {
                        LocatorError::PatchApplyFailed {
                            detail: format!("context line past EOF at orig line {}", orig_idx + 1),
                        }
                    })?;
                    let actual_no_nl = actual.strip_suffix(b"\n").unwrap_or(actual.as_slice());
                    if actual_no_nl != expected_no_nl {
                        return Err(LocatorError::PatchApplyFailed {
                            detail: format!(
                                "context mismatch at orig line {}: expected `{}` got `{}`",
                                orig_idx + 1,
                                String::from_utf8_lossy(expected_no_nl),
                                String::from_utf8_lossy(actual_no_nl)
                            ),
                        });
                    }
                    out.push(actual.clone());
                    orig_idx += 1;
                    consumed_old += 1;
                    emitted_new += 1;
                }
                b'-' => {
                    let actual = orig_lines.get(orig_idx).ok_or_else(|| {
                        LocatorError::PatchApplyFailed {
                            detail: format!("deleted line past EOF at orig line {}", orig_idx + 1),
                        }
                    })?;
                    let actual_no_nl = actual.strip_suffix(b"\n").unwrap_or(actual.as_slice());
                    if actual_no_nl != expected_no_nl {
                        return Err(LocatorError::PatchApplyFailed {
                            detail: format!(
                                "deletion mismatch at orig line {}: expected `{}` got `{}`",
                                orig_idx + 1,
                                String::from_utf8_lossy(expected_no_nl),
                                String::from_utf8_lossy(actual_no_nl)
                            ),
                        });
                    }
                    orig_idx += 1;
                    consumed_old += 1;
                }
                b'+' => {
                    let mut added = body.to_vec();
                    added.push(b'\n');
                    out.push(added);
                    emitted_new += 1;
                }
                other => {
                    return Err(LocatorError::PatchApplyFailed {
                        detail: format!("invalid hunk prefix `{}`", other as char),
                    });
                }
            }
        }
        if p_idx < patch_lines.len() && patch_lines[p_idx] == "\\ No newline at end of file" {
            if last_tag == b'+'
                && let Some(last) = out.last_mut()
                && last.ends_with(b"\n")
            {
                last.pop();
            }
            p_idx += 1;
        }
    }

    if !saw_hunk {
        return Err(LocatorError::PatchApplyFailed {
            detail: "patch contained zero unified diff hunks".to_owned(),
        });
    }
    while orig_idx < orig_lines.len() {
        out.push(orig_lines[orig_idx].clone());
        orig_idx += 1;
    }
    let mut flat = Vec::new();
    for line in out {
        flat.extend_from_slice(&line);
    }
    Ok(flat)
}

/// Resolve `locator` strictly against recorded `(commit, tree, blob, path)` IDs in `repo_root`
/// (or in a scratch bare repo loaded from a BLAKE3-verified `git_bundle`), never reading `HEAD`
/// or the working tree.
pub fn resolve_locator(
    repo_root: &Path,
    bundle_root: &Path,
    locator: &SourceLocator,
) -> Result<ResolvedSource, LocatorError> {
    validate_sha1("commit", &locator.commit)?;
    validate_sha1("tree", &locator.tree)?;
    validate_sha1("blob", &locator.blob)?;
    validate_rel_path("path", &locator.path)?;

    if locator.git_bundle.is_none()
        && locator
            .git_bundle_blake3
            .as_deref()
            .is_some_and(|s| !s.is_empty())
    {
        return Err(LocatorError::UnsafePath {
            field: "git_bundle",
            value: String::new(),
            detail: "git_bundle_blake3 specified without git_bundle path".to_owned(),
        });
    }
    if locator.dirty_patch.is_none()
        && locator
            .dirty_patch_blake3
            .as_deref()
            .is_some_and(|s| !s.is_empty())
    {
        return Err(LocatorError::UnsafePath {
            field: "dirty_patch",
            value: String::new(),
            detail: "dirty_patch_blake3 specified without dirty_patch path".to_owned(),
        });
    }

    let bare = if let Some(ref bundle_rel) = locator.git_bundle {
        validate_rel_path("git_bundle", bundle_rel)?;
        let expected_b3 = locator
            .git_bundle_blake3
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or(LocatorError::MissingDigest {
                field: "git_bundle_blake3",
            })?;
        let bundle_path = resolve_aux_file(bundle_root, repo_root, bundle_rel);
        let bundle_bytes = std::fs::read(&bundle_path).map_err(|e| LocatorError::Io {
            detail: format!("read authorized git bundle `{}`: {e}", bundle_path.display()),
        })?;
        let actual_b3 = b3::digest(&bundle_bytes);
        if actual_b3 != expected_b3 {
            return Err(LocatorError::BundleDigestMismatch {
                path: bundle_rel.clone(),
                expected: expected_b3.to_owned(),
                actual: actual_b3,
            });
        }
        let guard = ScratchDirGuard::create("bd553_bare")?;
        run_git_bytes(isolated_git_cmd(guard.path()), &["init", "--bare", "-q"])?;
        let canon_bundle = std::fs::canonicalize(&bundle_path).map_err(|e| LocatorError::Io {
            detail: format!("canonicalize git bundle `{}`: {e}", bundle_path.display()),
        })?;
        let bundle_arg = canon_bundle.to_string_lossy().into_owned();
        run_git_bytes(
            isolated_git_cmd(guard.path()),
            &["bundle", "unbundle", &bundle_arg],
        )?;
        Some(guard)
    } else {
        None
    };
    // Only an exported source without its own checkout needs the caller's
    // Git inventory. An authorized bundle must supply every object itself.
    let git = || match &bare {
        Some(guard) => isolated_git_cmd(guard.path()),
        None if repo_root.join(".git").exists() => isolated_git_cmd(repo_root),
        None => git_cmd(repo_root),
    };

    // 1. Verify commit exists and its header names the exact recorded tree.
    verify_object_kind(git(), "commit", &locator.commit)?;
    let commit_raw = run_git_bytes(git(), &["cat-file", "-p", &locator.commit])?;
    let commit_txt = String::from_utf8_lossy(&commit_raw);
    let actual_tree = commit_txt
        .lines()
        .find_map(|l| l.strip_prefix("tree ").map(str::trim))
        .ok_or_else(|| LocatorError::GitFailed {
            detail: format!("commit `{}` missing tree header", locator.commit),
        })?;
    if actual_tree != locator.tree {
        return Err(LocatorError::CommitTreeMismatch {
            commit: locator.commit.clone(),
            expected_tree: locator.tree.clone(),
            actual_tree: actual_tree.to_owned(),
        });
    }

    // 2. Verify tree exists and ls-tree maps `path` to the exact recorded blob.
    verify_object_kind(git(), "tree", &locator.tree)?;
    let ls_raw = run_git_bytes(
        git(),
        &["ls-tree", "-z", &locator.tree, "--", &locator.path],
    )?;
    if ls_raw.is_empty() {
        return Err(LocatorError::PathNotInTree {
            tree: locator.tree.clone(),
            path: locator.path.clone(),
        });
    }
    let first_rec = ls_raw
        .split(|&b| b == 0)
        .next()
        .unwrap_or(&[]);
    let rec_str = std::str::from_utf8(first_rec).map_err(|_| LocatorError::GitFailed {
        detail: "non-UTF-8 ls-tree record".to_owned(),
    })?;
    let Some((meta_part, name_part)) = rec_str.split_once('\t') else {
        return Err(LocatorError::GitFailed {
            detail: format!("malformed ls-tree record `{rec_str}`"),
        });
    };
    let meta_cols: Vec<&str> = meta_part.split_whitespace().collect();
    if meta_cols.len() != 3 || meta_cols[1] != "blob" || name_part != locator.path {
        return Err(LocatorError::PathNotInTree {
            tree: locator.tree.clone(),
            path: locator.path.clone(),
        });
    }
    let actual_blob = meta_cols[2];
    if actual_blob != locator.blob {
        return Err(LocatorError::TreeBlobMismatch {
            tree: locator.tree.clone(),
            path: locator.path.clone(),
            expected_blob: locator.blob.clone(),
            actual_blob: actual_blob.to_owned(),
        });
    }

    // 3. Read blob bytes strictly by blob ID.
    verify_object_kind(git(), "blob", &locator.blob)?;
    let mut content = run_git_bytes(git(), &["cat-file", "blob", &locator.blob])?;

    // 4. Optional recorded dirty-worktree patch (digest-verified first).
    if let Some(ref patch_rel) = locator.dirty_patch {
        validate_rel_path("dirty_patch", patch_rel)?;
        let expected_b3 = locator
            .dirty_patch_blake3
            .as_deref()
            .filter(|s| !s.is_empty())
            .ok_or(LocatorError::MissingDigest {
                field: "dirty_patch_blake3",
            })?;
        let patch_path = resolve_aux_file(bundle_root, repo_root, patch_rel);
        let patch_bytes = std::fs::read(&patch_path).map_err(|e| LocatorError::Io {
            detail: format!("read dirty-worktree patch `{}`: {e}", patch_path.display()),
        })?;
        let actual_b3 = b3::digest(&patch_bytes);
        if actual_b3 != expected_b3 {
            return Err(LocatorError::PatchDigestMismatch {
                path: patch_rel.clone(),
                expected: expected_b3.to_owned(),
                actual: actual_b3,
            });
        }
        let patch_str = std::str::from_utf8(&patch_bytes).map_err(|_| {
            LocatorError::PatchApplyFailed {
                detail: format!("dirty-worktree patch `{patch_rel}` is not valid UTF-8"),
            }
        })?;
        content = apply_unified_patch(&content, patch_str)?;
    }

    // 5. Optional 1-indexed inclusive line span.
    let resolved = extract_line_span(&content, locator.line_start, locator.line_end)?;
    let digest = b3::digest(&resolved);
    Ok(ResolvedSource {
        bytes: resolved,
        blake3: digest,
        commit: locator.commit.clone(),
        tree: locator.tree.clone(),
        blob: locator.blob.clone(),
        path: locator.path.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journey::run_log::RunLine;
    use std::time::Instant;

    fn git_in(dir: &Path, args: &[&str]) -> String {
        let out = isolated_git_cmd(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "fchem-test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "fchem-test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .env("GIT_AUTHOR_DATE", "2026-12-05T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-12-05T00:00:00Z")
            .output()
            .expect("spawn git");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    struct FixtureRepo {
        _guard: ScratchDirGuard,
        root: PathBuf,
        c1: String,
        t1: String,
        b1: String,
        c2: String,
        t2: String,
        b2: String,
    }

    fn make_two_commit_repo() -> FixtureRepo {
        let guard = ScratchDirGuard::create("locator_repo").expect("scratch repo");
        let root = guard.path().to_path_buf();
        git_in(&root, &["init", "-q", "-b", "main"]);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("sub/data.txt"), "alpha\nbeta\ngamma\ndelta\n").unwrap();
        git_in(&root, &["add", "sub/data.txt"]);
        git_in(&root, &["commit", "-q", "-m", "c1"]);
        let c1 = git_in(&root, &["rev-parse", "HEAD"]);
        let t1 = git_in(&root, &["rev-parse", "HEAD^{tree}"]);
        let b1 = git_in(&root, &["rev-parse", "HEAD:sub/data.txt"]);

        // Advance HEAD with different content so reading HEAD would produce the wrong bytes.
        std::fs::write(root.join("sub/data.txt"), "ALPHA_HEAD\nBETA_HEAD\nGAMMA_HEAD\n").unwrap();
        git_in(&root, &["add", "sub/data.txt"]);
        git_in(&root, &["commit", "-q", "-m", "c2"]);
        let c2 = git_in(&root, &["rev-parse", "HEAD"]);
        let t2 = git_in(&root, &["rev-parse", "HEAD^{tree}"]);
        let b2 = git_in(&root, &["rev-parse", "HEAD:sub/data.txt"]);

        // Also dirty the working tree to prove working tree is never consulted.
        std::fs::write(root.join("sub/data.txt"), "DIRTY_WORKING_TREE\n").unwrap();

        FixtureRepo {
            _guard: guard,
            root,
            c1,
            t1,
            b1,
            c2,
            t2,
            b2,
        }
    }

    fn base_loc(commit: &str, tree: &str, blob: &str) -> SourceLocator {
        SourceLocator {
            commit: commit.to_owned(),
            tree: tree.to_owned(),
            blob: blob.to_owned(),
            path: "sub/data.txt".to_owned(),
            line_start: 0,
            line_end: 0,
            git_bundle: None,
            git_bundle_blake3: None,
            dirty_patch: None,
            dirty_patch_blake3: None,
        }
    }

    #[test]
    fn bd_553_03_locator_resolves_pinned_ids_spans_patches_bundles_and_refuses_defects() {
        let started = Instant::now();
        let fx = make_two_commit_repo();

        // 1. Known commit/tree/blob triple resolves commit 1 (ignoring both HEAD c2 and dirty worktree).
        let loc1 = base_loc(&fx.c1, &fx.t1, &fx.b1);
        let res1 = resolve_locator(&fx.root, &fx.root, &loc1).expect("resolve c1");
        assert_eq!(res1.bytes, b"alpha\nbeta\ngamma\ndelta\n");
        let l1 = RunLine::check("BD-553.03", "bundle/locator/known-triple", started)
            .input("resolved", res1.blake3.clone())
            .render()
            .expect("valid §56.0 log");
        assert!(l1.contains("\"bead\":\"BD-553.03\""));

        // 2. Line span extraction (lines 2..=3).
        let mut loc_span = loc1.clone();
        loc_span.line_start = 2;
        loc_span.line_end = 3;
        let res_span = resolve_locator(&fx.root, &fx.root, &loc_span).expect("resolve span");
        assert_eq!(res_span.bytes, b"beta\ngamma\n");

        // Out-of-bounds span refused.
        let mut loc_oob = loc1.clone();
        loc_oob.line_start = 3;
        loc_oob.line_end = 9;
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_oob),
            Err(LocatorError::SpanOutOfBounds { .. })
        ));

        // 3. Literal HEAD and symbolic refs refused.
        let mut loc_head = loc1.clone();
        loc_head.commit = "HEAD".to_owned();
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_head),
            Err(LocatorError::ForbiddenHeadRef { field: "commit", .. })
        ));
        let mut loc_head_tilde = loc1.clone();
        loc_head_tilde.commit = "HEAD~1".to_owned();
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_head_tilde),
            Err(LocatorError::ForbiddenHeadRef { .. })
        ));

        // 4. Unknown object id refused (never falls back to HEAD).
        let mut loc_unk = loc1.clone();
        loc_unk.commit = "0".repeat(40);
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_unk),
            Err(LocatorError::UnknownObject { kind: "commit", .. })
        ));

        // 5. Commit/tree mismatch refused.
        let loc_ct = base_loc(&fx.c1, &fx.t2, &fx.b1);
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_ct),
            Err(LocatorError::CommitTreeMismatch { .. })
        ));

        // 6. Tree+path/blob mismatch refused.
        let loc_tb = base_loc(&fx.c1, &fx.t1, &fx.b2);
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_tb),
            Err(LocatorError::TreeBlobMismatch { .. })
        ));

        // 7. Path not in recorded tree refused; unsafe paths refused.
        let mut loc_missing = loc1.clone();
        loc_missing.path = "sub/missing.txt".to_owned();
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_missing),
            Err(LocatorError::PathNotInTree { .. })
        ));
        let mut loc_trav = loc1.clone();
        loc_trav.path = "../escape.txt".to_owned();
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_trav),
            Err(LocatorError::UnsafePath { .. })
        ));

        // 8. Recorded dirty-worktree patch applied after digest verification; bad digest refused.
        let patch_text = "--- a/sub/data.txt\n+++ b/sub/data.txt\n@@ -1,4 +1,4 @@\n alpha\n-beta\n+BETA_PATCHED\n gamma\n delta\n";
        let patch_path = fx.root.join("dirty.patch");
        std::fs::write(&patch_path, patch_text).unwrap();
        let patch_b3 = b3::digest(patch_text.as_bytes());
        let mut loc_patch = loc1.clone();
        loc_patch.dirty_patch = Some("dirty.patch".to_owned());
        loc_patch.dirty_patch_blake3 = Some(patch_b3);
        loc_patch.line_start = 2;
        loc_patch.line_end = 2;
        let res_patch = resolve_locator(&fx.root, &fx.root, &loc_patch).expect("apply patch");
        assert_eq!(res_patch.bytes, b"BETA_PATCHED\n");

        let mut loc_bad_patch = loc_patch.clone();
        loc_bad_patch.dirty_patch_blake3 = Some(format!("b3:{}", "f".repeat(64)));
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_bad_patch),
            Err(LocatorError::PatchDigestMismatch { .. })
        ));

        // 9. Digest-verified authorized git bundle resolved in an unrelated empty directory (no repo, no HEAD).
        let bundle_host = ScratchDirGuard::create("locator_bundle_host").expect("bundle host");
        let bundle_file = bundle_host.path().join("authorized.bundle");
        git_in(
            &fx.root,
            &["bundle", "create", bundle_file.to_str().unwrap(), "main"],
        );
        let bundle_b3 = b3::digest(&std::fs::read(&bundle_file).unwrap());
        let mut loc_bundle = base_loc(&fx.c1, &fx.t1, &fx.b1);
        loc_bundle.git_bundle = Some("authorized.bundle".to_owned());
        loc_bundle.git_bundle_blake3 = Some(bundle_b3);
        let res_bundle =
            resolve_locator(bundle_host.path(), bundle_host.path(), &loc_bundle).expect("resolve from bundle");
        assert_eq!(res_bundle.bytes, b"alpha\nbeta\ngamma\ndelta\n");
        assert_eq!(res_bundle.blake3, res1.blake3);

        // Corrupted bundle digest MUST fail before unbundling.
        let mut loc_bad_bundle = loc_bundle.clone();
        loc_bad_bundle.git_bundle_blake3 = Some(format!("b3:{}", "0".repeat(64)));
        assert!(matches!(
            resolve_locator(bundle_host.path(), bundle_host.path(), &loc_bad_bundle),
            Err(LocatorError::BundleDigestMismatch { .. })
        ));

        // Verify c2 also resolves cleanly via its own IDs.
        let res2 = resolve_locator(&fx.root, &fx.root, &base_loc(&fx.c2, &fx.t2, &fx.b2))
            .expect("resolve c2");
        assert_eq!(res2.bytes, b"ALPHA_HEAD\nBETA_HEAD\nGAMMA_HEAD\n");

        // 10. Whitespace-padded SHA-1 and orphan digest without path are refused.
        let mut loc_ws = loc1.clone();
        loc_ws.commit = format!(" {} ", fx.c1);
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_ws),
            Err(LocatorError::InvalidObjectId { field: "commit", .. })
        ));
        let mut loc_orphan = loc1.clone();
        loc_orphan.git_bundle_blake3 = Some(format!("b3:{}", "a".repeat(64)));
        assert!(matches!(
            resolve_locator(&fx.root, &fx.root, &loc_orphan),
            Err(LocatorError::UnsafePath { field: "git_bundle", .. })
        ));
    }
}

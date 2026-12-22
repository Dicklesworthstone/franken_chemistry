//! DSR qualification adapter (`cargo xtask dsr-qualify`) and atomic compare-and-swap bare-repo
//! integrator (`cargo xtask integrate`) (BD-603; plan §47.6, §50.1 G-SUB-103, ADR-103, AR04).
//!
//! Authority boundary:
//! - Never creates, dispatches, or relies on GitHub Actions workflows (§47.6 rule 1, AR04).
//! - Installed verifier and policy live outside the candidate tree; only the protected writer
//!   issues accepted `qualification.json` receipts (§47.6 rule 6).
//! - `xtask integrate` invokes only the installed verifier and git plumbing, building and running
//!   zero candidate code at integration privilege, and advances `refs/heads/<branch>` plus
//!   `refs/fchem/qualified/<branch>` in a single `git update-ref --stdin` CAS transaction.

pub mod digest;
pub mod integrate;
pub mod policy;
pub mod qualify;
pub mod receipt;
pub mod sha256;

use std::fmt;
use std::path::Path;
use std::process::Command;

/// Typed fail-closed refusal for DSR qualification and CAS integration (G-SUB-103).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsrError {
    pub rule: &'static str,
    pub detail: String,
}

impl DsrError {
    #[must_use]
    pub fn new(rule: &'static str, detail: impl Into<String>) -> Self {
        Self {
            rule,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for DsrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.rule, self.detail)
    }
}

impl std::error::Error for DsrError {}

/// Validate a 40-char lowercase hex SHA-1 object ID, explicitly forbidding `HEAD` and symbolic refs.
pub fn validate_sha1(field: &str, value: &str) -> Result<(), DsrError> {
    let trimmed = value.trim();
    let upper = trimmed.to_ascii_uppercase();
    if upper == "HEAD"
        || upper.starts_with("HEAD~")
        || upper.starts_with("HEAD^")
        || trimmed.starts_with("refs/")
        || trimmed == "@"
    {
        return Err(DsrError::new(
            "dsr/symbolic-ref-forbidden",
            format!("`{field}` must be a full 40-hex commit/tree id, not `{value}`"),
        ));
    }
    if value.len() != 40
        || !value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(DsrError::new(
            "dsr/invalid-object-id",
            format!("`{field}` must be a 40-char lowercase hex SHA-1, got `{value}`"),
        ));
    }
    Ok(())
}

/// Build an isolated `git` command that never reads system or author `$HOME` git config and runs no hook. A checkout
/// may set `core.hooksPath` to a tracked directory, and the hook run after a promotion is then the candidate's code.
pub(crate) fn git_cmd(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .args(["-c", "core.hooksPath=/dev/null"])
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

/// Sibling clones and scratch repos must never read or write the candidate's
/// Git inventory, even when CI exports an absolute object or index path.
pub(crate) fn isolated_git_cmd(dir: &Path) -> Command {
    let mut cmd = git_cmd(dir);
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ] {
        cmd.env_remove(key);
    }
    cmd.env("GIT_OPTIONAL_LOCKS", "0");
    cmd
}

/// Whether Git holds the history of `root`: it is a checkout, or the export whose history `GIT_DIR` names. A fixture
/// directory inside a lane is neither, because the lane's work tree is another directory.
pub(crate) fn has_history(root: &Path) -> bool {
    if root.join(".git").exists() {
        return true;
    }
    if std::env::var_os("GIT_DIR").is_none() {
        return false;
    }
    let Ok(top) = git_stdout(root, &["rev-parse", "--show-toplevel"]) else {
        return false;
    };
    match (std::fs::canonicalize(top), std::fs::canonicalize(root)) {
        (Ok(top), Ok(root)) => top == root,
        _ => false,
    }
}

/// Execute `git -C <dir> <args...>` and return raw stdout on exit 0.
pub(crate) fn git_bytes(dir: &Path, args: &[&str]) -> Result<Vec<u8>, DsrError> {
    let out = git_cmd(dir)
        .args(args)
        .output()
        .map_err(|e| DsrError::new("dsr/git-failed", format!("spawn git {args:?}: {e}")))?;
    if !out.status.success() {
        return Err(DsrError::new(
            "dsr/git-failed",
            format!(
                "git {:?} exited {:?}: {}",
                args,
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(out.stdout)
}

/// Execute `git -C <dir> <args...>` and return trimmed UTF-8 stdout on exit 0.
pub(crate) fn git_stdout(dir: &Path, args: &[&str]) -> Result<String, DsrError> {
    let raw = git_bytes(dir, args)?;
    Ok(String::from_utf8_lossy(&raw).trim().to_owned())
}

/// Check whether `commit` in `git_dir` contains any tracked path under `.github/workflows/` (AR04).
pub fn check_no_github_workflows(git_dir: &Path, commit: &str) -> Result<(), DsrError> {
    validate_sha1("commit", commit)?;
    let ls = git_bytes(git_dir, &["ls-tree", "-r", "--name-only", "-z", commit])?;
    for entry in ls.split(|&b| b == 0).filter(|s| !s.is_empty()) {
        let path = String::from_utf8_lossy(entry);
        if path.starts_with(".github/workflows/") || path == ".github/workflows" {
            return Err(DsrError::new(
                "dsr/github-workflow-forbidden",
                format!(
                    "candidate `{commit}` tracks forbidden GitHub Actions workflow path `{path}` (§47.6 rule 1, AR04)"
                ),
            ));
        }
    }
    Ok(())
}

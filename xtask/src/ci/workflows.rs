//! The no-GitHub-Actions check (BD-027.04, BD-027.06; plan §47.6 rule 1; G-SUB-103): CI is one command,
//! `cargo xtask ci`, run through DSR and rch, and no GitHub Actions workflow exists or is relied on. Any entry under
//! `.github/workflows/` in the candidate's working tree, tracked or not, hidden or not, fails it.
//!
//! What green does NOT prove: that no other hosted CI service is configured (only `.github/workflows/` is read), or
//! that a workflow does not exist on a remote mirror's other branches.

use std::path::Path;

use super::aggregate::StepOutput;

/// The directory that must hold nothing.
pub const WORKFLOWS: &str = ".github/workflows";

/// The entries under `<root>/.github/workflows/`, sorted (empty when the directory is absent).
///
/// # Errors
/// The directory exists but cannot be listed (fail closed: the check then fails).
pub fn workflow_files(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join(WORKFLOWS);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| format!("cannot list {}: {e}", dir.display()))?
        .map(|e| {
            e.map(|e| format!("{WORKFLOWS}/{}", e.file_name().to_string_lossy()))
                .map_err(|e| format!("cannot list {}: {e}", dir.display()))
        })
        .collect::<Result<_, _>>()?;
    names.sort();
    Ok(names)
}

/// Run the check over `root`: exit 0 with no workflow entry, 1 naming each one (or an unreadable directory).
#[must_use]
pub fn check(root: &Path) -> StepOutput {
    match workflow_files(root) {
        Ok(files) if files.is_empty() => StepOutput {
            code: 0,
            stdout: format!("PASS no-github-actions: nothing under {WORKFLOWS}/ (§47.6 rule 1)\n"),
            stderr: String::new(),
        },
        Ok(files) => StepOutput {
            code: 1,
            stdout: String::new(),
            stderr: format!(
                "FAIL no-github-actions: {} entr{} under {WORKFLOWS}/; CI is `cargo xtask ci` through DSR, never \
                 GitHub Actions (§47.6 rule 1)\n{}",
                files.len(),
                if files.len() == 1 { "y" } else { "ies" },
                files
                    .iter()
                    .map(|f| format!("  - {f}\n"))
                    .collect::<String>()
            ),
        },
        Err(why) => StepOutput {
            code: 1,
            stdout: String::new(),
            stderr: format!("FAIL no-github-actions: {why}\n"),
        },
    }
}

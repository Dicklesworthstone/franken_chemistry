//! Qualification-candidate bead creation on V0 public-item changes (BD-605.05; G-SUB-105(b), G-B1-2).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::classify::DiffClass;
use super::diff::V0Diff;
use super::fetch::validate_full_rev;
use crate::json::{JsonValue, parse_json};

/// One V0 public-item change requiring a qualification-candidate bead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateChange {
    pub crate_name: String,
    pub item_path: String,
    pub change_kind: String,
    pub classes: BTreeSet<DiffClass>,
    pub pinned_rev: String,
    pub observed_rev: String,
}

/// Record returned when `br create` succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedBead {
    pub bead_id: String,
    pub crate_name: String,
    pub item_path: String,
}

/// Flatten a [`V0Diff`] + assigned [`DiffClass`]es into per-item [`CandidateChange`]s.
#[must_use]
pub fn changes_from_diff(
    diff: &V0Diff,
    classes: &BTreeSet<DiffClass>,
    pinned_rev: &str,
    observed_rev: &str,
) -> Vec<CandidateChange> {
    let mut out = Vec::new();
    for item in &diff.added {
        out.push(CandidateChange {
            crate_name: item.crate_name.clone(),
            item_path: item.item_path.clone(),
            change_kind: format!("added {}", item.kind),
            classes: classes.clone(),
            pinned_rev: pinned_rev.to_owned(),
            observed_rev: observed_rev.to_owned(),
        });
    }
    for item in &diff.removed {
        out.push(CandidateChange {
            crate_name: item.crate_name.clone(),
            item_path: item.item_path.clone(),
            change_kind: format!("removed {}", item.kind),
            classes: classes.clone(),
            pinned_rev: pinned_rev.to_owned(),
            observed_rev: observed_rev.to_owned(),
        });
    }
    for item in &diff.changed {
        out.push(CandidateChange {
            crate_name: item.crate_name.clone(),
            item_path: item.item_path.clone(),
            change_kind: format!("changed {} -> {}", item.before_kind, item.after_kind),
            classes: classes.clone(),
            pinned_rev: pinned_rev.to_owned(),
            observed_rev: observed_rev.to_owned(),
        });
    }
    out
}

fn format_classes(classes: &BTreeSet<DiffClass>) -> String {
    classes
        .iter()
        .map(|c| c.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn extract_bead_id(stdout: &str) -> String {
    if let Ok(val) = parse_json(stdout.trim()) {
        let obj = match &val {
            JsonValue::Object(map) => Some(map),
            JsonValue::Array(items) => items.first().and_then(JsonValue::as_object),
            _ => None,
        };
        if let Some(id) = obj
            .and_then(|m| m.get("id"))
            .and_then(JsonValue::as_str)
            .filter(|s| !s.is_empty())
        {
            return id.to_owned();
        }
    }
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        "created".to_owned()
    } else {
        trimmed.lines().next().unwrap_or("created").to_owned()
    }
}

/// Run `br create` (with `RUST_LOG=error` and `--lock-timeout 60000`) inside `tracker_dir`
/// for one qualification-candidate bead.
///
/// # Errors
/// Fails if either revision is not a full 40-hex SHA or if `br create` exits non-zero (the
/// change is named and never dropped silently).
pub fn create_qualification_bead_with(
    br_program: Option<&Path>,
    tracker_dir: &Path,
    change: &CandidateChange,
) -> Result<CreatedBead, String> {
    validate_full_rev(&change.pinned_rev)?;
    validate_full_rev(&change.observed_rev)?;
    let classes = format_classes(&change.classes);
    let title = format!(
        "Qualify upstream V0 change: {}::{} ({})",
        change.crate_name, change.item_path, change.change_kind
    );
    let description = format!(
        "Qualification-candidate bead opened by `xtask upstream-audit` (G-SUB-105(b), B1 G-B1-2).\n\
         Crate: {}\n\
         Item: {} ({})\n\
         Classes: {}\n\
         Pinned rev: {}\n\
         Observed rev: {}\n\
         Production pin stays unchanged until a §41.6 bump PR qualifies this candidate.",
        change.crate_name,
        change.item_path,
        change.change_kind,
        classes,
        change.pinned_rev,
        change.observed_rev
    );

    let mut cmd = match br_program {
        Some(p) => Command::new(p),
        None => Command::new("br"),
    };
    let out = cmd
        .current_dir(tracker_dir)
        .env("RUST_LOG", "error")
        .args([
            "create",
            "--title",
            &title,
            "--description",
            &description,
            "--type",
            "task",
            "--priority",
            "1",
            "--lock-timeout",
            "60000",
            "--json",
        ])
        .output()
        .map_err(|e| {
            format!(
                "br create failed to spawn for `{}::{}` ({} -> {}): {e}",
                change.crate_name, change.item_path, change.pinned_rev, change.observed_rev
            )
        })?;
    if !out.status.success() {
        return Err(format!(
            "br create failed for `{}::{}` ({} -> {}): {}",
            change.crate_name,
            change.item_path,
            change.pinned_rev,
            change.observed_rev,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let bead_id = extract_bead_id(&String::from_utf8_lossy(&out.stdout));
    Ok(CreatedBead {
        bead_id,
        crate_name: change.crate_name.clone(),
        item_path: change.item_path.clone(),
    })
}

/// Emit one bead per [`CandidateChange`]; produces none when `changes` is empty.
///
/// # Errors
/// Fails immediately on the first `br create` error naming the affected change.
pub fn emit_beads(
    br_program: Option<&Path>,
    tracker_dir: &Path,
    changes: &[CandidateChange],
) -> Result<Vec<CreatedBead>, String> {
    let mut created = Vec::with_capacity(changes.len());
    for change in changes {
        created.push(create_qualification_bead_with(
            br_program,
            tracker_dir,
            change,
        )?);
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_bead_id_parses_json_ignoring_embedded_id_text() {
        let raw = r#"{"title":"fix \"id\" parsing","id":"fc-real-42"}"#;
        assert_eq!(extract_bead_id(raw), "fc-real-42");
        assert_eq!(extract_bead_id(r#"[{"id":"fc-arr-7"}]"#), "fc-arr-7");
        assert_eq!(extract_bead_id("plain-id\nextra"), "plain-id");
    }
}

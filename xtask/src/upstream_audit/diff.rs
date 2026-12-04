//! V0 rustdoc-JSON public-item digest extraction and diffing (BD-605.03; §41.6 rule 3(b)).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use crate::journey::b3;
use crate::json::{JsonValue, format_json_string, parse_json};

/// Canonical digest of one public item in a V0 crate.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PublicItemDigest {
    pub crate_name: String,
    pub item_path: String,
    pub kind: String,
    pub signature_digest: String,
}

/// Baseline or candidate V0 public-item table keyed by `(crate_name, item_path)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct V0Digests {
    pub items: BTreeMap<(String, String), PublicItemDigest>,
}

impl V0Digests {
    /// Insert one public-item record.
    pub fn insert(&mut self, item: PublicItemDigest) {
        self.items
            .insert((item.crate_name.clone(), item.item_path.clone()), item);
    }

    /// Parse a TSV baseline (`crate\titem_path\tkind\tsignature_digest`, `#` comments skipped).
    ///
    /// # Errors
    /// Rejects malformed non-comment rows.
    pub fn parse_tsv(text: &str) -> Result<Self, String> {
        let mut out = Self::default();
        for (idx, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() != 4 {
                return Err(format!(
                    "V0 baseline line {}: expected 4 tab-separated columns, found {}",
                    idx + 1,
                    parts.len()
                ));
            }
            out.insert(PublicItemDigest {
                crate_name: parts[0].to_owned(),
                item_path: parts[1].to_owned(),
                kind: parts[2].to_owned(),
                signature_digest: parts[3].to_owned(),
            });
        }
        Ok(out)
    }

    /// Render deterministically as TSV.
    #[must_use]
    pub fn render_tsv(&self) -> String {
        let mut out = String::new();
        for item in self.items.values() {
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                item.crate_name, item.item_path, item.kind, item.signature_digest
            ));
        }
        out
    }
}

/// One changed public item between baseline and candidate V0 digests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedItem {
    pub crate_name: String,
    pub item_path: String,
    pub before_kind: String,
    pub after_kind: String,
    pub before_digest: String,
    pub after_digest: String,
}

/// Complete diff between a pinned V0 baseline and an upstream candidate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct V0Diff {
    pub added: Vec<PublicItemDigest>,
    pub removed: Vec<PublicItemDigest>,
    pub changed: Vec<ChangedItem>,
}

impl V0Diff {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// Diff candidate V0 public-item digests against the pinned BD-010 baseline.
#[must_use]
pub fn diff_digests(baseline: &V0Digests, candidate: &V0Digests) -> V0Diff {
    let mut diff = V0Diff::default();
    for (key, base_item) in &baseline.items {
        match candidate.items.get(key) {
            None => diff.removed.push(base_item.clone()),
            Some(cand_item) => {
                if base_item.kind != cand_item.kind
                    || base_item.signature_digest != cand_item.signature_digest
                {
                    diff.changed.push(ChangedItem {
                        crate_name: key.0.clone(),
                        item_path: key.1.clone(),
                        before_kind: base_item.kind.clone(),
                        after_kind: cand_item.kind.clone(),
                        before_digest: base_item.signature_digest.clone(),
                        after_digest: cand_item.signature_digest.clone(),
                    });
                }
            }
        }
    }
    for (key, cand_item) in &candidate.items {
        if !baseline.items.contains_key(key) {
            diff.added.push(cand_item.clone());
        }
    }
    diff
}

fn canonical_json_bytes(val: &JsonValue, out: &mut Vec<u8>) {
    match val {
        JsonValue::Null => out.extend_from_slice(b"null"),
        JsonValue::Bool(b) => out.extend_from_slice(if *b { b"true" } else { b"false" }),
        JsonValue::Number(n) => out.extend_from_slice(n.as_bytes()),
        JsonValue::String(s) => {
            out.extend_from_slice(format_json_string(s).as_bytes());
        }
        JsonValue::Array(items) => {
            out.push(b'[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                canonical_json_bytes(item, out);
            }
            out.push(b']');
        }
        JsonValue::Object(map) => {
            out.push(b'{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                out.extend_from_slice(format_json_string(k).as_bytes());
                out.push(b':');
                canonical_json_bytes(v, out);
            }
            out.push(b'}');
        }
    }
}

/// Extract canonical V0 public-item digests from a `cargo rustdoc --output-format json` payload.
///
/// # Errors
/// Fails if JSON is malformed or lacks the rustdoc `index` object.
pub fn extract_from_rustdoc_json(crate_name: &str, json_text: &str) -> Result<V0Digests, String> {
    let root = parse_json(json_text)
        .map_err(|e| format!("rustdoc JSON parse error for `{crate_name}`: {e}"))?;
    let obj = root
        .as_object()
        .ok_or_else(|| format!("rustdoc JSON for `{crate_name}` is not an object"))?;
    let index = obj
        .get("index")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| format!("rustdoc JSON for `{crate_name}` missing `index`"))?;
    let paths = obj.get("paths").and_then(JsonValue::as_object);

    let mut out = V0Digests::default();
    for (id, item_val) in index {
        let Some(item) = item_val.as_object() else {
            continue;
        };
        let is_public = item
            .get("visibility")
            .and_then(JsonValue::as_str)
            .is_some_and(|v| v == "public");
        if !is_public {
            continue;
        }
        let item_path = paths
            .and_then(|pm| pm.get(id))
            .and_then(JsonValue::as_object)
            .and_then(|p| p.get("path"))
            .and_then(JsonValue::as_array)
            .map(|segs| {
                segs.iter()
                    .filter_map(JsonValue::as_str)
                    .collect::<Vec<_>>()
                    .join("::")
            })
            .filter(|s| !s.is_empty())
            .or_else(|| {
                item.get("name")
                    .and_then(JsonValue::as_str)
                    .map(str::to_owned)
            });
        let Some(item_path) = item_path else {
            continue;
        };
        let Some(inner) = item.get("inner") else {
            continue;
        };
        let kind = inner
            .as_object()
            .and_then(|m| m.keys().next())
            .cloned()
            .unwrap_or_else(|| "unknown".to_owned());
        let mut payload = Vec::new();
        canonical_json_bytes(inner, &mut payload);
        out.insert(PublicItemDigest {
            crate_name: crate_name.to_owned(),
            item_path,
            kind,
            signature_digest: b3::digest(&payload),
        });
    }
    Ok(out)
}

/// Regenerate V0 rustdoc-JSON public-item digests in `scratch_dir` via plain `cargo rustdoc`
/// (`--locked -- -Z unstable-options --output-format json`, never bare `rustdoc`; BD-605.03).
///
/// # Errors
/// Fails if `cargo rustdoc` exits non-zero or the emitted JSON cannot be read/parsed.
pub fn regenerate_in_scratch(scratch_dir: &Path, crates: &[String]) -> Result<V0Digests, String> {
    let mut combined = V0Digests::default();
    for pkg in crates {
        let out = Command::new("cargo")
            .current_dir(scratch_dir)
            .args([
                "rustdoc",
                "-j",
                "1",
                "-p",
                pkg,
                "--locked",
                "--",
                "-Z",
                "unstable-options",
                "--output-format",
                "json",
            ])
            .output()
            .map_err(|e| format!("cargo rustdoc spawn failed for `{pkg}`: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo rustdoc failed for `{pkg}`: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let doc_file = scratch_dir
            .join("target/doc")
            .join(format!("{}.json", pkg.replace('-', "_")));
        let json_text = std::fs::read_to_string(&doc_file).map_err(|e| {
            format!(
                "rustdoc JSON `{}` unreadable for `{pkg}`: {e}",
                doc_file.display()
            )
        })?;
        let extracted = extract_from_rustdoc_json(pkg, &json_text)?;
        for item in extracted.items.into_values() {
            combined.insert(item);
        }
    }
    Ok(combined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_reports_added_removed_and_changed_public_items() {
        let base_json = r#"{
            "index": {
                "1": {"name": "keep", "visibility": "public", "inner": {"function": {"sig": "a"}}},
                "2": {"name": "drop_me", "visibility": "public", "inner": {"struct": {"fields": [1]}}},
                "3": {"name": "edit_me", "visibility": "public", "inner": {"function": {"sig": "v1"}}},
                "4": {"name": "priv_fn", "visibility": "default", "inner": {"function": {"sig": "p"}}}
            },
            "paths": {
                "1": {"path": ["fs_qty", "keep"]},
                "2": {"path": ["fs_qty", "drop_me"]},
                "3": {"path": ["fs_qty", "edit_me"]}
            }
        }"#;
        let cand_json = r#"{
            "index": {
                "1": {"name": "keep", "visibility": "public", "inner": {"function": {"sig": "a"}}},
                "3": {"name": "edit_me", "visibility": "public", "inner": {"function": {"sig": "v2"}}},
                "5": {"name": "add_me", "visibility": "public", "inner": {"enum": {"variants": [1]}}}
            },
            "paths": {
                "1": {"path": ["fs_qty", "keep"]},
                "3": {"path": ["fs_qty", "edit_me"]},
                "5": {"path": ["fs_qty", "add_me"]}
            }
        }"#;
        let base = extract_from_rustdoc_json("fs-qty", base_json).unwrap();
        let cand = extract_from_rustdoc_json("fs-qty", cand_json).unwrap();
        assert_eq!(base.items.len(), 3, "private items must be excluded");
        let diff = diff_digests(&base, &cand);
        assert_eq!(diff.added.len(), 1);
        assert_eq!(diff.added[0].item_path, "fs_qty::add_me");
        assert_eq!(diff.removed.len(), 1);
        assert_eq!(diff.removed[0].item_path, "fs_qty::drop_me");
        assert_eq!(diff.changed.len(), 1);
        assert_eq!(diff.changed[0].item_path, "fs_qty::edit_me");
    }
}

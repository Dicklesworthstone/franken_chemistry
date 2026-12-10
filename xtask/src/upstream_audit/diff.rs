//! V0 rustdoc-JSON public-item digest extraction and diffing (BD-605.03; §41.6 rule 3(b)).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use crate::check_stack_lock::integrity::find_clone_crates;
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

    /// Return a subset containing only items belonging to `crates`.
    #[must_use]
    pub fn filter_crates(&self, crates: &[String]) -> Self {
        let allow: BTreeSet<&str> = crates.iter().map(String::as_str).collect();
        let mut out = Self::default();
        for item in self.items.values() {
            if allow.contains(item.crate_name.as_str()) {
                out.insert(item.clone());
            }
        }
        out
    }

    /// Return the sorted distinct crate names represented in this digest table.
    #[must_use]
    pub fn crate_names(&self) -> Vec<String> {
        self.items
            .keys()
            .map(|(krate, _)| krate.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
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

fn json_id_string(val: &JsonValue) -> Option<String> {
    match val {
        JsonValue::String(s) if !s.is_empty() => Some(s.clone()),
        JsonValue::Number(n) if !n.is_empty() => Some(n.clone()),
        _ => None,
    }
}

fn path_for_id(paths: Option<&BTreeMap<String, JsonValue>>, id: &str) -> Option<String> {
    paths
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
}

fn canonical_args_tag(args: Option<&JsonValue>) -> Option<String> {
    let v = args?;
    if matches!(v, JsonValue::Null) {
        return None;
    }
    let mut buf = Vec::new();
    canonical_json_bytes(v, &mut buf);
    let hex = b3::hex(&b3::hash(&buf));
    Some(hex[..8].to_owned())
}

fn resolve_type_prefix(
    ty: &JsonValue,
    paths: Option<&BTreeMap<String, JsonValue>>,
) -> Option<String> {
    let obj = ty.as_object()?;
    if let Some(rp) = obj.get("resolved_path").and_then(JsonValue::as_object) {
        let base = rp
            .get("id")
            .and_then(json_id_string)
            .and_then(|tid| path_for_id(paths, &tid))
            .or_else(|| {
                rp.get("path")
                    .or_else(|| rp.get("name"))
                    .and_then(JsonValue::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })?;
        return Some(match canonical_args_tag(rp.get("args")) {
            Some(tag) => format!("{base}[{tag}]"),
            None => base,
        });
    }
    if let Some(prim) = obj.get("primitive").and_then(JsonValue::as_str) {
        return Some(prim.to_owned());
    }
    if let Some(generic_name) = obj.get("generic").and_then(JsonValue::as_str) {
        return Some(generic_name.to_owned());
    }
    None
}

fn build_parent_prefixes(
    index: &BTreeMap<String, JsonValue>,
    paths: Option<&BTreeMap<String, JsonValue>>,
) -> BTreeMap<String, String> {
    let mut parents = BTreeMap::new();
    for (id, item_val) in index {
        let Some(item) = item_val.as_object() else {
            continue;
        };
        let Some(inner) = item.get("inner").and_then(JsonValue::as_object) else {
            continue;
        };
        let self_path = path_for_id(paths, id).or_else(|| {
            item.get("name")
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
        });

        // Inherent and trait `impl` blocks qualify their child methods/consts/types.
        if let Some(imp) = inner.get("impl").and_then(JsonValue::as_object) {
            let for_prefix = imp
                .get("for")
                .and_then(|t| resolve_type_prefix(t, paths))
                .unwrap_or_else(|| format!("impl#{id}"));
            let trait_prefix = imp
                .get("trait")
                .and_then(JsonValue::as_object)
                .and_then(|tr| {
                    let base = tr
                        .get("id")
                        .and_then(json_id_string)
                        .and_then(|tid| path_for_id(paths, &tid))
                        .or_else(|| {
                            tr.get("path")
                                .or_else(|| tr.get("name"))
                                .and_then(JsonValue::as_str)
                                .map(str::to_owned)
                        })?;
                    Some(match canonical_args_tag(tr.get("args")) {
                        Some(tag) => format!("{base}[{tag}]"),
                        None => base,
                    })
                });
            let prefix = match trait_prefix {
                Some(tr) => format!("<{for_prefix} as {tr}>"),
                None => for_prefix,
            };
            if let Some(children) = imp.get("items").and_then(JsonValue::as_array) {
                for cid in children.iter().filter_map(json_id_string) {
                    parents.entry(cid).or_insert_with(|| prefix.clone());
                }
            }
        }

        // Struct fields (plain, tuple, and older `fields` format).
        if let Some(st) = inner.get("struct").and_then(JsonValue::as_object)
            && let Some(prefix) = &self_path
        {
            let kind_obj = st.get("kind").and_then(JsonValue::as_object);
            let fields = kind_obj
                .and_then(|k| k.get("plain"))
                .and_then(JsonValue::as_object)
                .and_then(|p| p.get("fields"))
                .and_then(JsonValue::as_array)
                .or_else(|| {
                    kind_obj
                        .and_then(|k| k.get("tuple"))
                        .and_then(JsonValue::as_array)
                })
                .or_else(|| st.get("fields").and_then(JsonValue::as_array));
            if let Some(fields) = fields {
                for fid in fields.iter().filter_map(json_id_string) {
                    parents.entry(fid).or_insert_with(|| prefix.clone());
                }
            }
        }

        // Union fields.
        if let Some(un) = inner.get("union").and_then(JsonValue::as_object)
            && let Some(prefix) = &self_path
            && let Some(fields) = un.get("fields").and_then(JsonValue::as_array)
        {
            for fid in fields.iter().filter_map(json_id_string) {
                parents.entry(fid).or_insert_with(|| prefix.clone());
            }
        }

        // Enum variants.
        if let Some(en) = inner.get("enum").and_then(JsonValue::as_object)
            && let Some(prefix) = &self_path
            && let Some(variants) = en.get("variants").and_then(JsonValue::as_array)
        {
            for vid in variants.iter().filter_map(json_id_string) {
                parents.entry(vid).or_insert_with(|| prefix.clone());
            }
        }

        // Trait associated items.
        if let Some(tr) = inner.get("trait").and_then(JsonValue::as_object)
            && let Some(prefix) = &self_path
            && let Some(items) = tr.get("items").and_then(JsonValue::as_array)
        {
            for iid in items.iter().filter_map(json_id_string) {
                parents.entry(iid).or_insert_with(|| prefix.clone());
            }
        }
    }

    // Second pass: qualify struct/tuple fields owned by enum variants (`Enum::Variant::field`).
    let mut variant_children = Vec::new();
    for (id, item_val) in index {
        let Some(item) = item_val.as_object() else {
            continue;
        };
        let Some(var) = item
            .get("inner")
            .and_then(JsonValue::as_object)
            .and_then(|m| m.get("variant"))
            .and_then(JsonValue::as_object)
        else {
            continue;
        };
        let Some(var_name) = item.get("name").and_then(JsonValue::as_str) else {
            continue;
        };
        let var_prefix = match parents.get(id) {
            Some(ep) => format!("{ep}::{var_name}"),
            None => path_for_id(paths, id).unwrap_or_else(|| var_name.to_owned()),
        };
        let kind_obj = var.get("kind").and_then(JsonValue::as_object);
        let fields = kind_obj
            .and_then(|k| k.get("struct"))
            .and_then(JsonValue::as_object)
            .and_then(|s| s.get("fields"))
            .and_then(JsonValue::as_array)
            .or_else(|| {
                kind_obj
                    .and_then(|k| k.get("tuple"))
                    .and_then(JsonValue::as_array)
            });
        if let Some(fields) = fields {
            for fid in fields.iter().filter_map(json_id_string) {
                variant_children.push((fid, var_prefix.clone()));
            }
        }
    }
    for (fid, prefix) in variant_children {
        parents.entry(fid).or_insert(prefix);
    }

    parents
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
    let parents = build_parent_prefixes(index, paths);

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
        let Some(inner) = item.get("inner") else {
            continue;
        };
        let kind = inner
            .as_object()
            .and_then(|m| m.keys().next())
            .cloned()
            .unwrap_or_else(|| "unknown".to_owned());
        let item_path = path_for_id(paths, id).or_else(|| {
            let name = item.get("name").and_then(JsonValue::as_str)?;
            match parents.get(id) {
                Some(parent) => Some(format!("{parent}::{name}")),
                None => Some(format!("{kind}:{name}#{id}")),
            }
        });
        let Some(item_path) = item_path else {
            continue;
        };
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

fn is_upstream_lock_skew(stderr: &str) -> bool {
    (stderr.contains("cannot update the lock file") || stderr.contains("needs to be updated"))
        && stderr.contains("--locked")
}

fn run_locked_rustdoc_for_crate(
    work_dir: &Path,
    manifest_path: Option<&Path>,
    target_dir: &Path,
    pkg: &str,
) -> Result<V0Digests, (String, bool)> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(work_dir)
        .args(["rustdoc", "-j", "1", "-p", pkg, "--lib", "--locked"]);
    if let Some(mp) = manifest_path {
        cmd.arg("--manifest-path").arg(mp);
    }
    let out = cmd
        .arg("--target-dir")
        .arg(target_dir)
        .args(["--", "-Z", "unstable-options", "--output-format", "json"])
        .output()
        .map_err(|e| (format!("cargo rustdoc spawn failed for `{pkg}`: {e}"), false))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        let lock_skew = is_upstream_lock_skew(&stderr);
        return Err((format!("cargo rustdoc failed for `{pkg}`: {stderr}"), lock_skew));
    }
    let doc_file = target_dir
        .join("doc")
        .join(format!("{}.json", pkg.replace('-', "_")));
    let json_text = std::fs::read_to_string(&doc_file).map_err(|e| {
        (
            format!(
                "rustdoc JSON `{}` unreadable for `{pkg}`: {e}",
                doc_file.display()
            ),
            false,
        )
    })?;
    extract_from_rustdoc_json(pkg, &json_text).map_err(|e| (e, false))
}

/// Regenerate V0 rustdoc-JSON digests via an isolated ephemeral V0-only harness strictly inside
/// scratch (never `.deps/` and never mutating `scratch_dir/Cargo.lock` or any repo lock) when an
/// upstream workspace's committed `Cargo.lock` has documented workspace-wide sibling skew (§32.5).
fn regenerate_via_v0_scratch_harness(
    scratch_dir: &Path,
    crates: &[String],
) -> Result<V0Digests, String> {
    if scratch_dir.components().any(|c| c.as_os_str() == ".deps") {
        return Err(format!(
            "refusing V0 audit harness under `.deps/`: `{}`",
            scratch_dir.display()
        ));
    }
    let scratch_parent = scratch_dir.parent().ok_or_else(|| {
        format!(
            "scratch directory `{}` has no parent for V0 audit harness",
            scratch_dir.display()
        )
    })?;
    if scratch_parent
        .components()
        .any(|c| c.as_os_str() == ".deps")
    {
        return Err(format!(
            "refusing V0 audit harness inside `.deps/`: `{}`",
            scratch_parent.display()
        ));
    }
    let crate_map = find_clone_crates(scratch_dir);
    let mut manifest = String::from(
        "[workspace]\nresolver = \"3\"\nmembers = [\".\"]\n\n\
         [package]\nname = \"fchem-v0-audit-harness\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n\
         [dependencies]\n",
    );
    for pkg in crates {
        let crate_dir = crate_map.get(pkg).ok_or_else(|| {
            format!(
                "V0 crate `{pkg}` not found in scratch clone `{}`",
                scratch_dir.display()
            )
        })?;
        let escaped = crate_dir
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        let _ = writeln!(manifest, "{pkg} = {{ path = \"{escaped}\" }}");
    }

    let leaf = scratch_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("upstream");
    let tag = &b3::hex(&b3::hash(manifest.as_bytes()))[..12];
    let harness_dir = scratch_parent.join(format!(".audit-v0-harness-{leaf}-{tag}"));
    if harness_dir.components().any(|c| c.as_os_str() == ".deps") {
        return Err(format!(
            "refusing V0 audit harness inside `.deps/`: `{}`",
            harness_dir.display()
        ));
    }
    std::fs::create_dir_all(harness_dir.join("src")).map_err(|e| {
        format!(
            "create V0 audit harness `{}` failed: {e}",
            harness_dir.display()
        )
    })?;
    let manifest_path = harness_dir.join("Cargo.toml");
    std::fs::write(&manifest_path, &manifest).map_err(|e| {
        format!(
            "write V0 audit harness manifest `{}` failed: {e}",
            manifest_path.display()
        )
    })?;
    std::fs::write(harness_dir.join("src/lib.rs"), "")
        .map_err(|e| format!("write V0 audit harness lib.rs failed: {e}"))?;

    if !harness_dir.join("Cargo.lock").is_file() {
        let offline = Command::new("cargo")
            .current_dir(&harness_dir)
            .args(["generate-lockfile", "--offline", "--manifest-path"])
            .arg(&manifest_path)
            .output()
            .map_err(|e| format!("cargo generate-lockfile spawn failed: {e}"))?;
        if !offline.status.success() {
            let online = Command::new("cargo")
                .current_dir(&harness_dir)
                .args(["generate-lockfile", "--manifest-path"])
                .arg(&manifest_path)
                .output()
                .map_err(|e| format!("cargo generate-lockfile spawn failed: {e}"))?;
            if !online.status.success() {
                return Err(format!(
                    "cargo generate-lockfile failed for V0 audit harness: {}",
                    String::from_utf8_lossy(&online.stderr).trim()
                ));
            }
        }
    }

    let target_dir = harness_dir.join("target");
    let mut combined = V0Digests::default();
    for pkg in crates {
        let extracted =
            run_locked_rustdoc_for_crate(&harness_dir, Some(&manifest_path), &target_dir, pkg)
                .map_err(|(e, _)| e)?;
        for item in extracted.items.into_values() {
            combined.insert(item);
        }
    }
    Ok(combined)
}

/// Regenerate V0 rustdoc-JSON public-item digests in `scratch_dir` via plain `cargo rustdoc`
/// (`--locked -- -Z unstable-options --output-format json`, never bare `rustdoc`; BD-605.03).
///
/// Uses an explicit `--target-dir` inside `scratch_dir` so custom `CARGO_TARGET_DIR` settings
/// (e.g. `$BUILD_SSD`) never break locating the emitted JSON. If the upstream workspace's own
/// committed `Cargo.lock` refuses `--locked` due to unrelated sibling/workspace skew (§32.5),
/// isolates only the requested V0 crates in an ephemeral scratch harness without mutating
/// `scratch_dir/Cargo.lock` or any repository lock.
///
/// # Errors
/// Fails if `cargo rustdoc` exits non-zero or the emitted JSON cannot be read/parsed.
pub fn regenerate_in_scratch(scratch_dir: &Path, crates: &[String]) -> Result<V0Digests, String> {
    let target_dir = scratch_dir.join(".audit-target");
    let mut combined = V0Digests::default();
    for (idx, pkg) in crates.iter().enumerate() {
        match run_locked_rustdoc_for_crate(scratch_dir, None, &target_dir, pkg) {
            Ok(extracted) => {
                for item in extracted.items.into_values() {
                    combined.insert(item);
                }
            }
            Err((_, true)) if idx == 0 => {
                return regenerate_via_v0_scratch_harness(scratch_dir, crates);
            }
            Err((e, _)) => return Err(e),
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

    #[test]
    fn inherent_methods_and_struct_fields_with_same_name_do_not_collide() {
        let json = r#"{
            "index": {
                "10": {"name": "Alpha", "visibility": "public", "inner": {"struct": {"kind": {"plain": {"fields": [11]}}}}},
                "11": {"name": "value", "visibility": "public", "inner": {"struct_field": {"primitive": "u64"}}},
                "12": {"name": null, "visibility": "default", "inner": {"impl": {"for": {"resolved_path": {"id": 10, "name": "Alpha"}}, "items": [13]}}},
                "13": {"name": "new", "visibility": "public", "inner": {"function": {"sig": "alpha_new"}}},
                "20": {"name": "Beta", "visibility": "public", "inner": {"struct": {"kind": {"plain": {"fields": [21]}}}}},
                "21": {"name": "value", "visibility": "public", "inner": {"struct_field": {"primitive": "i64"}}},
                "22": {"name": null, "visibility": "default", "inner": {"impl": {"for": {"resolved_path": {"id": 20, "name": "Beta"}}, "items": [23]}}},
                "23": {"name": "new", "visibility": "public", "inner": {"function": {"sig": "beta_new"}}}
            },
            "paths": {
                "10": {"path": ["fs_qty", "Alpha"]},
                "20": {"path": ["fs_qty", "Beta"]}
            }
        }"#;
        let digests = extract_from_rustdoc_json("fs-qty", json).unwrap();
        assert_eq!(
            digests.items.len(),
            6,
            "all structs, fields, and methods kept"
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Alpha::new".into()))
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Beta::new".into()))
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Alpha::value".into()))
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Beta::value".into()))
        );
    }

    #[test]
    fn filter_crates_isolates_project_items_from_shared_baseline() {
        let mut all = V0Digests::default();
        all.insert(PublicItemDigest {
            crate_name: "fs-qty".into(),
            item_path: "fs_qty::qty".into(),
            kind: "function".into(),
            signature_digest: "b3:11".into(),
        });
        all.insert(PublicItemDigest {
            crate_name: "asupersync".into(),
            item_path: "asupersync::Cx".into(),
            kind: "struct".into(),
            signature_digest: "b3:22".into(),
        });
        let filtered = all.filter_crates(&["fs-qty".to_owned()]);
        assert_eq!(filtered.items.len(), 1);
        assert!(
            filtered
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::qty".into()))
        );
    }

    #[test]
    fn generic_trait_impls_tuple_structs_and_variant_fields_do_not_collide() {
        let json = r#"{
            "index": {
                "1": {"name": "Qty", "visibility": "public", "inner": {"struct": {"kind": {"tuple": [2]}}}},
                "2": {"name": "0", "visibility": "public", "inner": {"struct_field": {"primitive": "u64"}}},
                "3": {"name": null, "visibility": "default", "inner": {"impl": {
                    "for": {"resolved_path": {"id": 1, "name": "Qty"}},
                    "trait": {"path": "core::convert::From", "args": {"angle_bracketed": {"args": [{"type": {"primitive": "u32"}}]}}},
                    "items": [4]
                }}},
                "4": {"name": "from", "visibility": "public", "inner": {"function": {"sig": "from_u32"}}},
                "5": {"name": null, "visibility": "default", "inner": {"impl": {
                    "for": {"resolved_path": {"id": 1, "name": "Qty"}},
                    "trait": {"path": "core::convert::From", "args": {"angle_bracketed": {"args": [{"type": {"primitive": "u64"}}]}}},
                    "items": [6]
                }}},
                "6": {"name": "from", "visibility": "public", "inner": {"function": {"sig": "from_u64"}}},
                "7": {"name": "Unit", "visibility": "public", "inner": {"enum": {"variants": [8]}}},
                "8": {"name": "Scaled", "visibility": "public", "inner": {"variant": {"kind": {"struct": {"fields": [9]}}}}},
                "9": {"name": "factor", "visibility": "public", "inner": {"struct_field": {"primitive": "f64"}}}
            },
            "paths": {
                "1": {"path": ["fs_qty", "Qty"]},
                "7": {"path": ["fs_qty", "Unit"]}
            }
        }"#;
        let digests = extract_from_rustdoc_json("fs-qty", json).unwrap();
        assert_eq!(
            digests.items.len(),
            7,
            "Qty, tuple field 0, two distinct From impls, Unit, Scaled, and factor must all survive: {:?}",
            digests.items.keys().collect::<Vec<_>>()
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Qty::0".into()))
        );
        assert!(
            digests
                .items
                .contains_key(&("fs-qty".into(), "fs_qty::Unit::Scaled::factor".into()))
        );
        let from_methods: Vec<_> = digests
            .items
            .keys()
            .filter(|(_, p)| p.ends_with("::from"))
            .collect();
        assert_eq!(
            from_methods.len(),
            2,
            "From<u32> and From<u64> must not collide"
        );
    }

    #[test]
    fn upstream_lock_skew_detector_and_deps_guard_behave_honestly() {
        assert!(is_upstream_lock_skew(
            "error: cannot update the lock file /tmp/fchem-frankensim/Cargo.lock because --locked was passed"
        ));
        assert!(is_upstream_lock_skew(
            "error: the lock file Cargo.lock needs to be updated but --locked was passed"
        ));
        assert!(!is_upstream_lock_skew(
            "error[E0425]: cannot find value `foo` in this scope"
        ));
        assert!(
            regenerate_via_v0_scratch_harness(
                Path::new("/tmp/repo/.deps/frankensim"),
                &["fs-qty".to_owned()],
            )
            .is_err(),
            "V0 scratch harness must refuse `.deps/` paths"
        );
    }
}

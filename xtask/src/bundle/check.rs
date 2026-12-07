//! `cargo xtask bundle-check` — Portable Evidence Bundle v1 verifier (BD-553.04; §0.6, G-DATA-94).
//!
//! Resolves every `Resolved` entry in `planning/evidence-bundle/v1/` strictly against its recorded
//! 40-hex `(commit, tree, blob)` git object IDs (never `HEAD` or working tree), verifies both
//! `resolved_blake3` and `raw_output_blake3`, enforces valid `FACT`/`DESIGN`/`HYPOTHESIS`
//! dispositions and non-quarantine rights declarations, and explicitly reports `Unavailable` entries.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::bundle::locator::{
    SourceLocator, is_valid_b3_digest, resolve_locator, validate_rel_path, validate_sha1,
};
use crate::journey::b3;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::{emit, next_path};

const BUNDLE_CHECK_USE: &str = "Usage: cargo xtask bundle-check [--bundle PATH] [--repo-root PATH] [--log PATH] [--json] [-h|--help]\n";
const ALLOWED_DISPOSITIONS: [&str; 3] = ["FACT", "DESIGN", "HYPOTHESIS"];

/// Outcome of verifying one bundle entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryVerdict {
    Resolved {
        resolved_blake3: String,
        raw_output_blake3: String,
    },
    Unavailable {
        reason: String,
        raw_output_blake3: String,
    },
    Failed {
        rule: String,
        detail: String,
    },
}

/// Per-entry verification record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryReport {
    pub id: String,
    pub kind: String,
    pub disposition: String,
    pub entry_path: String,
    pub verdict: EntryVerdict,
}

/// Complete verification report for a Portable Evidence Bundle v1 directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleCheckReport {
    pub bundle_dir: String,
    pub index_errors: Vec<String>,
    pub entries: Vec<EntryReport>,
    pub resolved_count: usize,
    pub unavailable_count: usize,
    pub failed_count: usize,
}

impl BundleCheckReport {
    /// True iff the index parsed cleanly, at least one entry was checked, and zero entries failed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.index_errors.is_empty() && !self.entries.is_empty() && self.failed_count == 0
    }

    /// Map each `Resolved` entry id to `(resolved_blake3, raw_output_blake3)` for digest-stability checks.
    #[must_use]
    pub fn resolved_digests(&self) -> BTreeMap<String, (String, String)> {
        let mut out = BTreeMap::new();
        for e in &self.entries {
            if let EntryVerdict::Resolved {
                resolved_blake3,
                raw_output_blake3,
            } = &e.verdict
            {
                out.insert(
                    e.id.clone(),
                    (resolved_blake3.clone(), raw_output_blake3.clone()),
                );
            }
        }
        out
    }

    /// Render a single-line JSON report.
    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"bundle_dir\":{},\"checked\":{},\"resolved\":{},\"unavailable\":{},\"failed\":{},\"index_errors\":[",
            self.is_ok(),
            jstr(&self.bundle_dir),
            self.entries.len(),
            self.resolved_count,
            self.unavailable_count,
            self.failed_count
        );
        for (i, err) in self.index_errors.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&jstr(err));
        }
        out.push_str("],\"entries\":[");
        for (i, e) in self.entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"id\":{},\"kind\":{},\"disposition\":{},",
                jstr(&e.id),
                jstr(&e.kind),
                jstr(&e.disposition)
            );
            match &e.verdict {
                EntryVerdict::Resolved {
                    resolved_blake3,
                    raw_output_blake3,
                } => {
                    let _ = write!(
                        out,
                        "\"status\":\"Resolved\",\"resolved_blake3\":{},\"raw_output_blake3\":{}}}",
                        jstr(resolved_blake3),
                        jstr(raw_output_blake3)
                    );
                }
                EntryVerdict::Unavailable {
                    reason,
                    raw_output_blake3,
                } => {
                    let _ = write!(
                        out,
                        "\"status\":\"Unavailable\",\"reason\":{},\"raw_output_blake3\":{}}}",
                        jstr(reason),
                        jstr(raw_output_blake3)
                    );
                }
                EntryVerdict::Failed { rule, detail } => {
                    let _ = write!(
                        out,
                        "\"status\":\"Failed\",\"rule\":{},\"detail\":{}}}",
                        jstr(rule),
                        jstr(detail)
                    );
                }
            }
        }
        out.push_str("]}");
        out
    }

    /// Render one §56.0 JSON line per checked entry (`bead = "BD-553.04"`, `journey = null`).
    pub fn to_56_0_log_lines(&self, started: Instant) -> Result<Vec<String>, String> {
        let mut lines = Vec::with_capacity(self.entries.len());
        let bundle_b3 = b3::digest(self.bundle_dir.as_bytes());
        for e in &self.entries {
            let mut rl = RunLine::check("BD-553.04", format!("bundle-check/{}", e.id), started);
            match &e.verdict {
                EntryVerdict::Resolved {
                    resolved_blake3,
                    raw_output_blake3,
                } => {
                    rl = rl
                        .input("resolved", resolved_blake3.clone())
                        .input("raw_output", raw_output_blake3.clone())
                        .outcome("PASS")
                        .extra("resolved_blake3", jstr(resolved_blake3))
                        .extra("raw_output_blake3", jstr(raw_output_blake3));
                }
                EntryVerdict::Unavailable {
                    reason,
                    raw_output_blake3,
                } => {
                    rl = rl
                        .input("raw_output", raw_output_blake3.clone())
                        .outcome("Unavailable")
                        .extra("unavailable_reason", jstr(reason));
                }
                EntryVerdict::Failed { rule, detail } => {
                    rl = rl
                        .input("bundle_dir", bundle_b3.clone())
                        .outcome("FAIL")
                        .extra("rule", jstr(rule))
                        .extra("detail", jstr(detail));
                }
            }
            lines.push(rl.render()?);
        }
        Ok(lines)
    }
}

impl fmt::Display for BundleCheckReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} xtask bundle-check (G-DATA-94): bundle={}, entries={}, resolved={}, unavailable={}, failed={}, index_errors={}",
            self.bundle_dir,
            self.entries.len(),
            self.resolved_count,
            self.unavailable_count,
            self.failed_count,
            self.index_errors.len()
        )?;
        for err in &self.index_errors {
            writeln!(f, "  FAIL [bundle/index] {err}")?;
        }
        for e in &self.entries {
            match &e.verdict {
                EntryVerdict::Resolved { .. } => {}
                EntryVerdict::Unavailable { reason, .. } => {
                    writeln!(f, "  UNAVAILABLE [{}] {}: {reason}", e.disposition, e.id)?;
                }
                EntryVerdict::Failed { rule, detail } => {
                    writeln!(f, "  FAIL [{rule}] {}: {detail}", e.id)?;
                }
            }
        }
        Ok(())
    }
}

fn req_str<'a>(
    tbl: &'a BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<&'a str, String> {
    tbl.get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("{ctx}: missing or non-string field `{key}`"))
}

fn opt_nonempty_str(tbl: &BTreeMap<String, TomlValue>, key: &str) -> Option<String> {
    tbl.get(key)
        .and_then(TomlValue::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn req_nonneg_usize(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<usize, String> {
    let n = tbl
        .get(key)
        .and_then(TomlValue::as_i64)
        .ok_or_else(|| format!("{ctx}: missing or non-integer field `{key}`"))?;
    usize::try_from(n).map_err(|_| format!("{ctx}: negative integer `{key}` = {n}"))
}

fn verify_one_entry(
    repo_root: &Path,
    bundle_dir: &Path,
    expected_id: &str,
    expected_kind: &str,
    entry_rel: &str,
) -> EntryReport {
    let fail = |rule: &str, detail: String, disp: String| EntryReport {
        id: expected_id.to_owned(),
        kind: expected_kind.to_owned(),
        disposition: disp,
        entry_path: entry_rel.to_owned(),
        verdict: EntryVerdict::Failed {
            rule: rule.to_owned(),
            detail,
        },
    };

    if let Err(e) = validate_rel_path("entry", entry_rel) {
        return fail(e.rule_tag(), e.to_string(), String::new());
    }
    let full_entry = bundle_dir.join(entry_rel);
    let raw_toml = match std::fs::read_to_string(&full_entry) {
        Ok(s) => s,
        Err(e) => {
            return fail(
                "bundle/missing-entry",
                format!("read `{}`: {e}", full_entry.display()),
                String::new(),
            );
        }
    };
    let doc = match parse_toml(&raw_toml) {
        Ok(d) => d,
        Err(e) => {
            return fail(
                "bundle/entry-parse",
                format!("parse `{entry_rel}`: {e}"),
                String::new(),
            );
        }
    };

    let ctx = format!("entry `{entry_rel}`");
    let schema = match req_str(&doc, "schema", &ctx) {
        Ok(s) => s,
        Err(e) => return fail("bundle/schema", e, String::new()),
    };
    if schema != "fchem.evidence-bundle.entry.v1" {
        return fail(
            "bundle/schema",
            format!("{ctx}: unexpected schema `{schema}`"),
            String::new(),
        );
    }
    let id = match req_str(&doc, "id", &ctx) {
        Ok(s) => s,
        Err(e) => return fail("bundle/id-mismatch", e, String::new()),
    };
    if id != expected_id {
        return fail(
            "bundle/id-mismatch",
            format!("{ctx}: entry id `{id}` does not match index id `{expected_id}`"),
            String::new(),
        );
    }
    let disposition = match req_str(&doc, "disposition", &ctx) {
        Ok(s) => s.to_owned(),
        Err(e) => return fail("bundle/missing-disposition", e, String::new()),
    };
    if !ALLOWED_DISPOSITIONS.contains(&disposition.as_str()) {
        return fail(
            "bundle/invalid-disposition",
            format!("{ctx}: invalid disposition `{disposition}` (expected FACT|DESIGN|HYPOTHESIS)"),
            disposition,
        );
    }

    // Rights & quarantine firewall check (§33.2, §33.7).
    let Some(rights) = doc.get("rights").and_then(TomlValue::as_table) else {
        return fail(
            "bundle/missing-rights",
            format!("{ctx}: missing [rights] table"),
            disposition,
        );
    };
    let rights_rec = match req_str(rights, "rights_record", &ctx) {
        Ok(s) if !s.trim().is_empty() => s,
        _ => {
            return fail(
                "bundle/missing-rights",
                format!("{ctx}: empty or missing rights.rights_record"),
                disposition,
            );
        }
    };
    let _ = rights_rec;
    if rights.get("excerpt_permitted").and_then(TomlValue::as_bool).is_none() {
        return fail(
            "bundle/missing-rights",
            format!("{ctx}: missing or non-bool rights.excerpt_permitted"),
            disposition,
        );
    }
    if rights.get("quarantine_bytes_included").and_then(TomlValue::as_bool) != Some(false) {
        return fail(
            "bundle/quarantine-forbidden",
            format!("{ctx}: rights.quarantine_bytes_included must be false"),
            disposition,
        );
    }

    // Verify raw output file and BLAKE3 digest.
    let Some(output_tbl) = doc.get("output").and_then(TomlValue::as_table) else {
        return fail(
            "bundle/missing-output",
            format!("{ctx}: missing [output] table"),
            disposition,
        );
    };
    let raw_rel = match req_str(output_tbl, "raw_output_path", &ctx) {
        Ok(s) => s,
        Err(e) => return fail("bundle/missing-output", e, disposition),
    };
    if let Err(e) = validate_rel_path("raw_output_path", raw_rel) {
        return fail(e.rule_tag(), e.to_string(), disposition);
    }
    let expected_raw_b3 = match req_str(output_tbl, "raw_output_blake3", &ctx) {
        Ok(s) if is_valid_b3_digest(s) => s.to_owned(),
        _ => {
            return fail(
                "bundle/invalid-digest",
                format!("{ctx}: invalid or missing output.raw_output_blake3"),
                disposition,
            );
        }
    };
    let raw_path = bundle_dir.join(raw_rel);
    let raw_bytes = match std::fs::read(&raw_path) {
        Ok(b) => b,
        Err(e) => {
            return fail(
                "bundle/missing-raw-output",
                format!("read raw output `{}`: {e}", raw_path.display()),
                disposition,
            );
        }
    };
    let actual_raw_b3 = b3::digest(&raw_bytes);
    if actual_raw_b3 != expected_raw_b3 {
        return fail(
            "bundle/raw-digest-mismatch",
            format!(
                "raw output `{raw_rel}` BLAKE3 mismatch: expected {expected_raw_b3}, actual {actual_raw_b3}"
            ),
            disposition,
        );
    }

    // Inspect [locator] and status.
    let Some(loc_tbl) = doc.get("locator").and_then(TomlValue::as_table) else {
        return fail(
            "bundle/missing-locator",
            format!("{ctx}: missing [locator] table"),
            disposition,
        );
    };

    // Even in non-Resolved entries, forbid literal HEAD in commit/tree/blob.
    for field in ["commit", "tree", "blob"] {
        if let Some(val) = opt_nonempty_str(loc_tbl, field)
            && let Err(e) = validate_sha1(field, &val)
        {
            return fail(e.rule_tag(), e.to_string(), disposition);
        }
    }

    let status = match req_str(&doc, "status", &ctx) {
        Ok(s) => s,
        Err(e) => return fail("bundle/invalid-status", e, disposition),
    };

    match status {
        "Unavailable" => {
            let reason = opt_nonempty_str(&doc, "unavailable_reason").unwrap_or_default();
            if reason.is_empty() {
                return fail(
                    "bundle/missing-unavailable-reason",
                    format!("{ctx}: status is Unavailable but unavailable_reason is empty"),
                    disposition,
                );
            }
            EntryReport {
                id: expected_id.to_owned(),
                kind: expected_kind.to_owned(),
                disposition,
                entry_path: entry_rel.to_owned(),
                verdict: EntryVerdict::Unavailable {
                    reason,
                    raw_output_blake3: actual_raw_b3,
                },
            }
        }
        "Resolved" => {
            if opt_nonempty_str(&doc, "unavailable_reason").is_some() {
                return fail(
                    "bundle/inconsistent-status",
                    format!("{ctx}: status is Resolved but unavailable_reason is non-empty"),
                    disposition,
                );
            }
            let commit = match req_str(loc_tbl, "commit", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => return fail("bundle/missing-locator", e, disposition),
            };
            let tree = match req_str(loc_tbl, "tree", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => return fail("bundle/missing-locator", e, disposition),
            };
            let blob = match req_str(loc_tbl, "blob", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => return fail("bundle/missing-locator", e, disposition),
            };
            let path = match req_str(loc_tbl, "path", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => return fail("bundle/missing-locator", e, disposition),
            };
            let line_start = match req_nonneg_usize(loc_tbl, "line_start", &ctx) {
                Ok(n) => n,
                Err(e) => return fail("bundle/invalid-span", e, disposition),
            };
            let line_end = match req_nonneg_usize(loc_tbl, "line_end", &ctx) {
                Ok(n) => n,
                Err(e) => return fail("bundle/invalid-span", e, disposition),
            };
            let expected_res_b3 = match req_str(loc_tbl, "resolved_blake3", &ctx) {
                Ok(s) if is_valid_b3_digest(s) => s.to_owned(),
                _ => {
                    return fail(
                        "bundle/invalid-digest",
                        format!("{ctx}: invalid or missing locator.resolved_blake3"),
                        disposition,
                    );
                }
            };
            let locator = SourceLocator {
                commit,
                tree,
                blob,
                path,
                line_start,
                line_end,
                git_bundle: opt_nonempty_str(loc_tbl, "git_bundle"),
                git_bundle_blake3: opt_nonempty_str(loc_tbl, "git_bundle_blake3"),
                dirty_patch: opt_nonempty_str(loc_tbl, "dirty_patch"),
                dirty_patch_blake3: opt_nonempty_str(loc_tbl, "dirty_patch_blake3"),
            };
            match resolve_locator(repo_root, bundle_dir, &locator) {
                Err(err) => fail(err.rule_tag(), err.to_string(), disposition),
                Ok(resolved) => {
                    if resolved.blake3 != expected_res_b3 {
                        return fail(
                            "bundle/digest-mismatch",
                            format!(
                                "resolved locator digest mismatch for `{expected_id}`: expected {expected_res_b3}, actual {} (never silently resolved from HEAD)",
                                resolved.blake3
                            ),
                            disposition,
                        );
                    }
                    EntryReport {
                        id: expected_id.to_owned(),
                        kind: expected_kind.to_owned(),
                        disposition,
                        entry_path: entry_rel.to_owned(),
                        verdict: EntryVerdict::Resolved {
                            resolved_blake3: resolved.blake3,
                            raw_output_blake3: actual_raw_b3,
                        },
                    }
                }
            }
        }
        other => fail(
            "bundle/invalid-status",
            format!("{ctx}: unsupported status `{other}` (expected Resolved|Unavailable)"),
            disposition,
        ),
    }
}

/// Evaluate an entire Portable Evidence Bundle v1 directory against `repo_root`.
#[must_use]
pub fn evaluate_bundle(repo_root: &Path, bundle_dir: &Path) -> BundleCheckReport {
    let mut index_errors = Vec::new();
    let mut entries = Vec::new();
    let index_path = bundle_dir.join("INDEX.toml");

    let raw_index = match std::fs::read_to_string(&index_path) {
        Ok(s) => s,
        Err(e) => {
            index_errors.push(format!("read `{}`: {e}", index_path.display()));
            return BundleCheckReport {
                bundle_dir: bundle_dir.display().to_string(),
                index_errors,
                entries,
                resolved_count: 0,
                unavailable_count: 0,
                failed_count: 0,
            };
        }
    };
    let doc = match parse_toml(&raw_index) {
        Ok(d) => d,
        Err(e) => {
            index_errors.push(format!("parse `{}`: {e}", index_path.display()));
            return BundleCheckReport {
                bundle_dir: bundle_dir.display().to_string(),
                index_errors,
                entries,
                resolved_count: 0,
                unavailable_count: 0,
                failed_count: 0,
            };
        }
    };

    match req_str(&doc, "schema", "INDEX.toml") {
        Ok("fchem.evidence-bundle.index.v1") => {}
        Ok(other) => index_errors.push(format!("unexpected INDEX.toml schema `{other}`")),
        Err(e) => index_errors.push(e),
    }
    for (field, label) in [
        ("plan_commit", "plan_commit"),
        ("plan_tree", "plan_tree"),
        ("plan_blob", "plan_blob"),
    ] {
        match req_str(&doc, field, "INDEX.toml") {
            Ok(v) => {
                if let Err(e) = validate_sha1(label, v) {
                    index_errors.push(format!("INDEX.toml {e}"));
                }
            }
            Err(e) => index_errors.push(e),
        }
    }
    match req_str(&doc, "plan_blake3", "INDEX.toml") {
        Ok(v) if is_valid_b3_digest(v) => {}
        _ => index_errors.push("INDEX.toml: invalid or missing plan_blake3".to_owned()),
    }

    let mut indexed_specs: Vec<(String, String, String)> = Vec::new();
    let mut seen_ids = BTreeSet::new();
    let mut indexed_entry_paths = BTreeSet::new();

    let item_arr = doc
        .get("item")
        .and_then(TomlValue::as_array)
        .unwrap_or(&[]);
    let case_arr = doc
        .get("g_data_94_case")
        .and_then(TomlValue::as_array)
        .unwrap_or(&[]);

    match doc.get("items_count").and_then(TomlValue::as_i64) {
        Some(declared) if usize::try_from(declared).ok() == Some(item_arr.len()) => {}
        Some(declared) => index_errors.push(format!(
            "INDEX.toml items_count={declared} does not match [[item]] len={}",
            item_arr.len()
        )),
        None => index_errors.push("INDEX.toml: missing or non-integer `items_count`".to_owned()),
    }
    match doc.get("cases_count").and_then(TomlValue::as_i64) {
        Some(declared) if usize::try_from(declared).ok() == Some(case_arr.len()) => {}
        Some(declared) => index_errors.push(format!(
            "INDEX.toml cases_count={declared} does not match [[g_data_94_case]] len={}",
            case_arr.len()
        )),
        None => index_errors.push("INDEX.toml: missing or non-integer `cases_count`".to_owned()),
    }

    for (section, arr, default_kind) in [
        ("item", item_arr, "item"),
        ("g_data_94_case", case_arr, "g-data-94-case"),
    ] {
        for (idx, val) in arr.iter().enumerate() {
            let Some(tbl) = val.as_table() else {
                index_errors.push(format!("INDEX.toml [[{section}]][{idx}] is not a table"));
                continue;
            };
            let ctx = format!("INDEX.toml [[{section}]][{idx}]");
            let id = match req_str(tbl, "id", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => {
                    index_errors.push(e);
                    continue;
                }
            };
            let entry = match req_str(tbl, "entry", &ctx) {
                Ok(s) => s.to_owned(),
                Err(e) => {
                    index_errors.push(e);
                    continue;
                }
            };
            let kind = tbl
                .get("kind")
                .and_then(TomlValue::as_str)
                .unwrap_or(default_kind)
                .to_owned();
            if !seen_ids.insert(id.clone()) {
                index_errors.push(format!("INDEX.toml duplicate id `{id}`"));
                continue;
            }
            if !indexed_entry_paths.insert(entry.clone()) {
                index_errors.push(format!(
                    "INDEX.toml duplicate entry path `{entry}` (for id `{id}`)"
                ));
                continue;
            }
            indexed_specs.push((id, kind, entry));
        }
    }

    // Fail closed on unindexed / orphan entry TOML files in `entries/`.
    let entries_dir = bundle_dir.join("entries");
    if let Ok(rd) = std::fs::read_dir(&entries_dir) {
        let mut on_disk = BTreeSet::new();
        for dent in rd.flatten() {
            let p = dent.path();
            if p.is_file()
                && p.extension().and_then(|e| e.to_str()) == Some("toml")
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
            {
                on_disk.insert(format!("entries/{name}"));
            }
        }
        for orphan in on_disk.difference(&indexed_entry_paths) {
            index_errors.push(format!(
                "unindexed orphan entry file `{orphan}` not listed in INDEX.toml"
            ));
        }
    }

    let mut resolved_count = 0usize;
    let mut unavailable_count = 0usize;
    let mut failed_count = 0usize;

    for (id, kind, entry_rel) in indexed_specs {
        let rep = verify_one_entry(repo_root, bundle_dir, &id, &kind, &entry_rel);
        match rep.verdict {
            EntryVerdict::Resolved { .. } => resolved_count += 1,
            EntryVerdict::Unavailable { .. } => unavailable_count += 1,
            EntryVerdict::Failed { .. } => failed_count += 1,
        }
        entries.push(rep);
    }

    BundleCheckReport {
        bundle_dir: bundle_dir.display().to_string(),
        index_errors,
        entries,
        resolved_count,
        unavailable_count,
        failed_count,
    }
}

/// CLI entrypoint for `cargo xtask bundle-check`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let mut bundle_arg: Option<PathBuf> = None;
    let mut repo_arg: Option<PathBuf> = None;
    let mut log_arg: Option<PathBuf> = None;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{BUNDLE_CHECK_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--bundle" => bundle_arg = next_path(args, &mut i, "--bundle")?,
            "--repo-root" => repo_arg = next_path(args, &mut i, "--repo-root")?,
            "--log" => log_arg = next_path(args, &mut i, "--log")?,
            other => {
                return Err(format!(
                    "unknown option `{other}` for `bundle-check`\n\n{BUNDLE_CHECK_USE}"
                ));
            }
        }
    }

    let started = Instant::now();
    let repo_root =
        repo_arg.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let bundle_dir = bundle_arg.unwrap_or_else(|| repo_root.join("planning/evidence-bundle/v1"));

    let report = evaluate_bundle(&repo_root, &bundle_dir);

    if let Some(ref lp) = log_arg {
        let lines = report.to_56_0_log_lines(started)?;
        if let Some(par) = lp.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par)
                .map_err(|e| format!("create log parent `{}`: {e}", par.display()))?;
        }
        let mut body = String::new();
        for l in &lines {
            body.push_str(l);
            body.push('\n');
        }
        std::fs::write(lp, body.as_bytes())
            .map_err(|e| format!("write log `{}`: {e}", lp.display()))?;
    }

    Ok(emit(
        report.is_ok(),
        &report.to_string(),
        &report.to_json_line(),
        json_mode,
        out,
        err,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git_run(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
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

    #[test]
    fn unit_verdicts_resolved_unavailable_and_digest_mismatch() {
        let base = std::env::temp_dir().join(format!(
            "fchem_bundle_check_unit_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("bundle/entries")).unwrap();
        std::fs::create_dir_all(base.join("bundle/raw")).unwrap();

        git_run(&base, &["init", "-q", "-b", "main"]);
        std::fs::write(base.join("sample.txt"), "line1\nline2\n").unwrap();
        git_run(&base, &["add", "sample.txt"]);
        git_run(&base, &["commit", "-q", "-m", "init"]);
        let c1 = git_run(&base, &["rev-parse", "HEAD"]);
        let t1 = git_run(&base, &["rev-parse", "HEAD^{tree}"]);
        let b1 = git_run(&base, &["rev-parse", "HEAD:sample.txt"]);
        let line2_b3 = b3::digest(b"line2\n");

        let raw1 = b"resolved output\n";
        let raw2 = b"unavailable note\n";
        std::fs::write(base.join("bundle/raw/OK1.txt"), raw1).unwrap();
        std::fs::write(base.join("bundle/raw/UN1.txt"), raw2).unwrap();
        let raw1_b3 = b3::digest(raw1);
        let raw2_b3 = b3::digest(raw2);

        let index = format!(
            "schema = \"fchem.evidence-bundle.index.v1\"\n\
             plan_commit = \"{c1}\"\n\
             plan_tree = \"{t1}\"\n\
             plan_blob = \"{b1}\"\n\
             plan_blake3 = \"{line2_b3}\"\n\
             items_count = 2\n\
             cases_count = 0\n\n\
             [[item]]\nid = \"OK1\"\nkind = \"claim\"\nentry = \"entries/OK1.toml\"\n\n\
             [[item]]\nid = \"UN1\"\nkind = \"evidence\"\nentry = \"entries/UN1.toml\"\n"
        );
        std::fs::write(base.join("bundle/INDEX.toml"), index).unwrap();

        let ok_entry = format!(
            "schema = \"fchem.evidence-bundle.entry.v1\"\n\
             id = \"OK1\"\nkind = \"claim\"\nstatus = \"Resolved\"\n\
             disposition = \"FACT\"\nunavailable_reason = \"\"\n\
             [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
             [locator]\ncommit = \"{c1}\"\ntree = \"{t1}\"\nblob = \"{b1}\"\n\
             path = \"sample.txt\"\nline_start = 2\nline_end = 2\nresolved_blake3 = \"{line2_b3}\"\n\
             [output]\nraw_output_path = \"raw/OK1.txt\"\nraw_output_blake3 = \"{raw1_b3}\"\n"
        );
        std::fs::write(base.join("bundle/entries/OK1.toml"), &ok_entry).unwrap();

        let un_entry = format!(
            "schema = \"fchem.evidence-bundle.entry.v1\"\n\
             id = \"UN1\"\nkind = \"evidence\"\nstatus = \"Unavailable\"\n\
             disposition = \"FACT\"\nunavailable_reason = \"upstream bundle absent\"\n\
             [rights]\nrights_record = \"project-owned\"\nexcerpt_permitted = true\nquarantine_bytes_included = false\n\
             [locator]\ncommit = \"\"\ntree = \"\"\nblob = \"\"\npath = \"\"\nline_start = 0\nline_end = 0\nresolved_blake3 = \"\"\n\
             [output]\nraw_output_path = \"raw/UN1.txt\"\nraw_output_blake3 = \"{raw2_b3}\"\n"
        );
        std::fs::write(base.join("bundle/entries/UN1.toml"), &un_entry).unwrap();

        let rep = evaluate_bundle(&base, &base.join("bundle"));
        assert!(rep.is_ok(), "expected pass: {rep}");
        assert_eq!(rep.resolved_count, 1);
        assert_eq!(rep.unavailable_count, 1);
        assert_eq!(rep.failed_count, 0);

        // Corrupt raw output -> must fail with bundle/raw-digest-mismatch.
        std::fs::write(base.join("bundle/raw/OK1.txt"), b"tampered\n").unwrap();
        let bad = evaluate_bundle(&base, &base.join("bundle"));
        assert!(!bad.is_ok());
        assert_eq!(bad.failed_count, 1);
        assert!(matches!(
            &bad.entries[0].verdict,
            EntryVerdict::Failed { rule, .. } if rule == "bundle/raw-digest-mismatch"
        ));

        // Restore raw output and test inconsistent Resolved + non-empty unavailable_reason.
        std::fs::write(base.join("bundle/raw/OK1.txt"), raw1).unwrap();
        let bad_inconsistent = ok_entry.replace(
            "unavailable_reason = \"\"",
            "unavailable_reason = \"should not be set on Resolved\"",
        );
        std::fs::write(base.join("bundle/entries/OK1.toml"), &bad_inconsistent).unwrap();
        let inc = evaluate_bundle(&base, &base.join("bundle"));
        assert!(!inc.is_ok());
        assert!(matches!(
            &inc.entries[0].verdict,
            EntryVerdict::Failed { rule, .. } if rule == "bundle/inconsistent-status"
        ));

        // Missing items_count in INDEX.toml fails closed.
        std::fs::write(base.join("bundle/entries/OK1.toml"), &ok_entry).unwrap();
        let bad_idx = std::fs::read_to_string(base.join("bundle/INDEX.toml"))
            .unwrap()
            .replace("items_count = 2\n", "");
        std::fs::write(base.join("bundle/INDEX.toml"), bad_idx).unwrap();
        let miss_cnt = evaluate_bundle(&base, &base.join("bundle"));
        assert!(!miss_cnt.is_ok());
        assert!(
            miss_cnt
                .index_errors
                .iter()
                .any(|e| e.contains("items_count"))
        );

        let _ = std::fs::remove_dir_all(&base);
    }
}

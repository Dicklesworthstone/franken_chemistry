//! `xtask check-licenses` (BD-026; §44.5, §47.2 item 3; G-SUB-10, G-SUB-11).
//!
//! Verifies every package reachable across normal, build, and workspace-member dev dependencies
//! against `registries/licences.toml`, and enforces `registries/trusted-boundary.toml` + clean-room
//! FFI/external-tool bounds outside `tests/oracles/`.

pub mod eval;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::check_corpus_licenses::b3s;
use crate::check_runtime_identity::KNOWN_WORKSPACES;
use crate::check_substrate::meta::SubMeta;
use crate::journey::b3::{digest, hash};
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::registry_toml::{TomlValue, parse_toml};

pub const LICENCES_TOML: &str = "registries/licences.toml";
pub const BOUNDARY_TOML: &str = "registries/trusted-boundary.toml";
pub const BEAD: &str = "BD-026";

/// Source-prefix license override (e.g., frankenscipy whose Cargo.toml says MIT while root LICENSE has the rider).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceOverride {
    pub source_prefix: String,
    pub manifest_license: String,
    pub license_file: String,
    pub text_id: String,
}

/// Registered full license text in `registries/licences.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredText {
    pub id: String,
    pub title: String,
    pub blake3: String,
}

/// Parsed `registries/licences.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenceRegistry {
    pub allowed_spdx: Vec<String>,
    pub license_refs: BTreeMap<String, String>,
    pub source_overrides: Vec<SourceOverride>,
    pub texts: BTreeMap<String, RegisteredText>,
}

/// Parsed `registries/trusted-boundary.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedBoundary {
    pub allow_ffi: bool,
    pub allowed_tools: Vec<String>,
    pub forbidden_outside_oracles: Vec<String>,
}

/// Package license view extracted from `cargo metadata --format-version 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkgLicenseMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    pub license: Option<String>,
    pub license_file: Option<String>,
    pub manifest_path: String,
}

/// A scanned Rust source file outside/inside `tests/oracles/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub rel_path: String,
    pub text: String,
}

/// Full inputs for `eval::evaluate`.
#[derive(Debug, Clone)]
pub struct LicensesInput {
    pub licences_toml: Result<String, String>,
    pub boundary_toml: Result<String, String>,
    pub workspace_members: Vec<String>,
    pub packages: BTreeMap<String, PkgLicenseMeta>,
    pub edges: BTreeMap<String, Vec<String>>,
    /// Map of normalized file path -> raw bytes/BLAKE3 `b3:<hex>` for license files referenced by `license_file` / overrides.
    pub file_hashes: BTreeMap<String, String>,
    pub sources: Vec<SourceFile>,
}

fn str_list(t: &BTreeMap<String, TomlValue>, key: &str, ctx: &str) -> Result<Vec<String>, String> {
    let arr = t
        .get(key)
        .and_then(TomlValue::as_array)
        .ok_or_else(|| format!("{ctx}: missing array `{key}`"))?;
    arr.iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{ctx}: `{key}` must contain strings"))
        })
        .collect()
}

fn req_str(t: &BTreeMap<String, TomlValue>, key: &str, ctx: &str) -> Result<String, String> {
    t.get(key)
        .and_then(TomlValue::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("{ctx}: missing/empty `{key}`"))
}

/// Parse `registries/licences.toml`.
///
/// # Errors
/// Malformed TOML or missing schema fields.
pub fn parse_licence_registry(text: &str) -> Result<LicenceRegistry, String> {
    let root = parse_toml(text).map_err(|e| format!("licences.toml malformed: {e}"))?;
    if root.get("schema_version").and_then(TomlValue::as_i64) != Some(1) {
        return Err("licences.toml: `schema_version` must be 1".to_owned());
    }
    let allowed_spdx = str_list(&root, "allowed_spdx", "licences.toml")?;
    let mut license_refs = BTreeMap::new();
    if let Some(tbl) = root.get("license_refs").and_then(TomlValue::as_table) {
        for (k, v) in tbl {
            let s = v
                .as_str()
                .ok_or_else(|| format!("licences.toml: license_refs.{k} must be string"))?;
            license_refs.insert(k.clone(), s.to_owned());
        }
    }
    let mut texts = BTreeMap::new();
    if let Some(arr) = root.get("text").and_then(TomlValue::as_array) {
        for (i, item) in arr.iter().enumerate() {
            let ctx = format!("licences.toml text[{i}]");
            let t = item
                .as_table()
                .ok_or_else(|| format!("{ctx}: table expected"))?;
            let id = req_str(t, "id", &ctx)?;
            let blake3 = req_str(t, "blake3", &ctx)?;
            let title = req_str(t, "title", &ctx)?;
            texts.insert(id.clone(), RegisteredText { id, title, blake3 });
        }
    }
    let mut source_overrides = Vec::new();
    if let Some(arr) = root.get("source_override").and_then(TomlValue::as_array) {
        for (i, item) in arr.iter().enumerate() {
            let ctx = format!("licences.toml source_override[{i}]");
            let t = item
                .as_table()
                .ok_or_else(|| format!("{ctx}: table expected"))?;
            source_overrides.push(SourceOverride {
                source_prefix: req_str(t, "source_prefix", &ctx)?,
                manifest_license: req_str(t, "manifest_license", &ctx)?,
                license_file: req_str(t, "license_file", &ctx)?,
                text_id: req_str(t, "text_id", &ctx)?,
            });
        }
    }
    Ok(LicenceRegistry {
        allowed_spdx,
        license_refs,
        source_overrides,
        texts,
    })
}

/// Parse `registries/trusted-boundary.toml`.
///
/// # Errors
/// Malformed TOML or missing schema fields.
pub fn parse_trusted_boundary(text: &str) -> Result<TrustedBoundary, String> {
    let root = parse_toml(text).map_err(|e| format!("trusted-boundary.toml malformed: {e}"))?;
    if root.get("schema_version").and_then(TomlValue::as_i64) != Some(1) {
        return Err("trusted-boundary.toml: `schema_version` must be 1".to_owned());
    }
    let rust = root
        .get("rust")
        .and_then(TomlValue::as_table)
        .ok_or("trusted-boundary.toml: missing `[rust]`")?;
    let allow_ffi = matches!(rust.get("allow_ffi"), Some(TomlValue::Bool(true)));
    let tools = root
        .get("external_tools")
        .and_then(TomlValue::as_table)
        .ok_or("trusted-boundary.toml: missing `[external_tools]`")?;
    let allowed_tools = str_list(tools, "allowed", "trusted-boundary.toml [external_tools]")?;
    let forbidden_outside_oracles = str_list(
        tools,
        "forbidden_outside_oracles",
        "trusted-boundary.toml [external_tools]",
    )?;
    Ok(TrustedBoundary {
        allow_ffi,
        allowed_tools,
        forbidden_outside_oracles,
    })
}

/// Normalize a path string (`a/b/../c` -> `a/c`).
#[must_use]
pub fn normalize_slash_path(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let leading = p.starts_with('/');
    for seg in p.split(['/', '\\']) {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    if leading {
        format!("/{}", parts.join("/"))
    } else {
        parts.join("/")
    }
}

/// Resolve `rel` against the directory of `manifest_path`.
#[must_use]
pub fn resolve_manifest_rel(manifest_path: &str, rel: &str) -> String {
    let dir = manifest_path
        .rsplit_once(['/', '\\'])
        .map_or("", |(d, _)| d);
    if dir.is_empty() {
        normalize_slash_path(rel)
    } else {
        normalize_slash_path(&format!("{dir}/{rel}"))
    }
}

/// Parsed reachability and license metadata from `cargo metadata --format-version 1` JSON:
/// `(workspace_member_ids, package_license_meta_by_id, resolved_dep_ids_by_id)`.
pub type ParsedMetadataLicenses = (
    Vec<String>,
    BTreeMap<String, PkgLicenseMeta>,
    BTreeMap<String, Vec<String>>,
);

/// Parse package license & resolve reachability fields directly from `cargo metadata --format-version 1` JSON.
///
/// # Errors
/// Malformed metadata JSON.
pub fn parse_metadata_licenses(raw: &str) -> Result<ParsedMetadataLicenses, String> {
    let sub = SubMeta::parse(raw)?;
    let root = parse_json(raw).map_err(|e| format!("metadata JSON: {e}"))?;
    let obj = root.as_object().ok_or("metadata root not object")?;
    let pkg_arr = obj
        .get("packages")
        .and_then(JsonValue::as_array)
        .ok_or("metadata missing packages")?;
    let mut pkgs = BTreeMap::new();
    for pv in pkg_arr {
        let po = pv.as_object().ok_or("package not object")?;
        let id = po
            .get("id")
            .and_then(JsonValue::as_str)
            .ok_or("package missing id")?
            .to_owned();
        let name = po
            .get("name")
            .and_then(JsonValue::as_str)
            .ok_or("package missing name")?
            .to_owned();
        let version = po
            .get("version")
            .and_then(JsonValue::as_str)
            .ok_or("package missing version")?
            .to_owned();
        let source = po
            .get("source")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let license = po
            .get("license")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let license_file = po
            .get("license_file")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let manifest_path = po
            .get("manifest_path")
            .and_then(JsonValue::as_str)
            .ok_or("package missing manifest_path")?
            .replace('\\', "/");
        pkgs.insert(
            id.clone(),
            PkgLicenseMeta {
                id,
                name,
                version,
                source,
                license,
                license_file,
                manifest_path,
            },
        );
    }
    let edges: BTreeMap<String, Vec<String>> = sub
        .edges
        .into_iter()
        .map(|(k, es)| (k, es.into_iter().map(|e| e.pkg).collect()))
        .collect();
    Ok((sub.base.workspace_members, pkgs, edges))
}

fn collect_rs_sources(dir: &Path, root: &Path, out: &mut Vec<SourceFile>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if matches!(s.as_ref(), "target" | ".git" | ".deps" | "annex")
                || s.starts_with(".rch-target")
            {
                continue;
            }
            collect_rs_sources(&p, root, out);
        } else if p.extension().is_some_and(|e| e == "rs")
            && let Ok(text) = std::fs::read_to_string(&p)
        {
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .components()
                .filter_map(|c| match c {
                    Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("/");
            out.push(SourceFile {
                rel_path: rel,
                text,
            });
        }
    }
}

fn hash_file_on_disk(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|bytes| b3s(&hash(&bytes)))
}

/// CLI options for `cargo xtask check-licenses`.
#[derive(Debug, Clone)]
pub struct Opts {
    pub repo_root: PathBuf,
    pub licences: Option<PathBuf>,
    pub boundary: Option<PathBuf>,
    pub metadata: Option<PathBuf>,
    pub no_source_scan: bool,
    pub log: Option<PathBuf>,
    pub json: bool,
}

const CLI_USE: &str = "Usage: cargo xtask check-licenses [--repo-root PATH] [--licences PATH] \
[--boundary PATH] [--metadata PATH] [--no-source-scan] [--log PATH] [--json] [-h|--help]\n";

fn parse_opts(args: &[String], out: &mut dyn std::io::Write) -> Result<Option<Opts>, String> {
    let mut opts = Opts {
        repo_root: PathBuf::from("."),
        licences: None,
        boundary: None,
        metadata: None,
        no_source_scan: false,
        log: None,
        json: false,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(None);
            }
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--no-source-scan" => {
                opts.no_source_scan = true;
                i += 1;
            }
            "--repo-root" => {
                opts.repo_root = PathBuf::from(crate::next_arg(args, &mut i, "--repo-root")?);
            }
            "--licences" => opts.licences = crate::next_path(args, &mut i, "--licences")?,
            "--boundary" => opts.boundary = crate::next_path(args, &mut i, "--boundary")?,
            "--metadata" => opts.metadata = crate::next_path(args, &mut i, "--metadata")?,
            "--log" => opts.log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-licenses`\n\n{CLI_USE}"
                ));
            }
        }
    }
    Ok(Some(opts))
}

fn run_meta(dir: &Path) -> Result<String, String> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("failed to run `cargo metadata`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`cargo metadata` exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("non-UTF-8 metadata output: {e}"))
}

/// Load live metadata, registries, and workspace sources.
///
/// # Errors
/// Invalid metadata or I/O error.
pub fn load_live(opts: &Opts) -> Result<LicensesInput, String> {
    let root = &opts.repo_root;
    let licences_path = opts
        .licences
        .clone()
        .unwrap_or_else(|| root.join(LICENCES_TOML));
    let boundary_path = opts
        .boundary
        .clone()
        .unwrap_or_else(|| root.join(BOUNDARY_TOML));
    let licences_toml = std::fs::read_to_string(&licences_path)
        .map_err(|e| format!("`{}` unreadable: {e}", licences_path.display()));
    let boundary_toml = std::fs::read_to_string(&boundary_path)
        .map_err(|e| format!("`{}` unreadable: {e}", boundary_path.display()));

    let mut members = Vec::new();
    let mut packages = BTreeMap::new();
    let mut edges = BTreeMap::new();

    if let Some(mp) = &opts.metadata {
        let raw = std::fs::read_to_string(mp).map_err(|e| format!("`{}`: {e}", mp.display()))?;
        let (m, p, e) = parse_metadata_licenses(&raw)?;
        members.extend(m);
        packages.extend(p);
        edges.extend(e);
    } else {
        for (_, rel) in KNOWN_WORKSPACES {
            let dir = if rel == "." {
                root.clone()
            } else {
                root.join(rel)
            };
            if !dir.join("Cargo.toml").is_file() {
                continue;
            }
            let raw = run_meta(&dir)?;
            let (m, p, e) = parse_metadata_licenses(&raw)?;
            members.extend(m);
            packages.extend(p);
            edges.extend(e);
        }
    }

    let reg_ok = licences_toml
        .as_deref()
        .ok()
        .and_then(|t| parse_licence_registry(t).ok());
    let mut file_hashes = BTreeMap::new();
    for pkg in packages.values() {
        if let Some(lf) = &pkg.license_file {
            let resolved = resolve_manifest_rel(&pkg.manifest_path, lf);
            if !file_hashes.contains_key(&resolved)
                && let Some(h) = hash_file_on_disk(Path::new(&resolved))
            {
                file_hashes.insert(resolved, h);
            }
        }
        if let Some(reg) = &reg_ok
            && let Some(src) = &pkg.source
        {
            for ov in &reg.source_overrides {
                if src.starts_with(&ov.source_prefix) {
                    let mut dir = Path::new(&pkg.manifest_path).parent();
                    for _ in 0..4 {
                        if let Some(d) = dir {
                            let cand = d.join(&ov.license_file);
                            let key = normalize_slash_path(&cand.to_string_lossy());
                            if cand.is_file()
                                && let Some(h) = hash_file_on_disk(&cand)
                            {
                                file_hashes.insert(key, h);
                                break;
                            }
                            dir = d.parent();
                        }
                    }
                }
            }
        }
    }

    let mut sources = Vec::new();
    if !opts.no_source_scan {
        collect_rs_sources(&root.join("crates"), root, &mut sources);
        collect_rs_sources(&root.join("xtask/src"), root, &mut sources);
        collect_rs_sources(&root.join("workers"), root, &mut sources);
        collect_rs_sources(&root.join("adapters"), root, &mut sources);
        collect_rs_sources(&root.join("probes"), root, &mut sources);
    }

    Ok(LicensesInput {
        licences_toml,
        boundary_toml,
        workspace_members: members,
        packages,
        edges,
        file_hashes,
        sources,
    })
}

/// Render human-readable verdict text.
#[must_use]
pub fn render(v: &eval::Verdict) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} check-licenses: {} reachable package(s), {} source(s), {} finding(s)",
        if v.is_ok() { "PASS" } else { "FAIL" },
        v.packages_checked,
        v.sources_checked,
        v.findings.len()
    );
    for f in &v.findings {
        let _ = writeln!(s, "  {f}");
    }
    s
}

/// `cargo xtask check-licenses`.
///
/// # Errors
/// Usage or I/O error.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let Some(opts) = parse_opts(args, out)? else {
        return Ok(0);
    };
    let started = Instant::now();
    let input = load_live(&opts)?;
    let v = eval::evaluate(&input);
    if let Some(p) = &opts.log {
        let mut lines = Vec::new();
        let h = input
            .licences_toml
            .as_ref()
            .map_or_else(|_| digest(b"missing"), |t| digest(t.as_bytes()));
        lines.push(
            RunLine::check(BEAD, "check-licenses", started)
                .input("licences.toml", h)
                .outcome(if v.is_ok() { "PASS" } else { "FAIL" })
                .extra(
                    "findings",
                    format!(
                        "[{}]",
                        v.findings
                            .iter()
                            .map(|f| jstr(&f.to_string()))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .render()?,
        );
        crate::check_substrate::write_lines(p, &lines)?;
    }
    let ok = v.is_ok();
    let json = format!(
        "{{\"check\":\"check-licenses\",\"ok\":{ok},\"packages\":{},\"sources\":{},\"findings\":[{}]}}",
        v.packages_checked,
        v.sources_checked,
        v.findings
            .iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(ok, &render(&v), &json, opts.json, out, err))
}

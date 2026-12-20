//! Hermetic probe dependency transfer verifier (`cargo xtask check-probe-sync`; BD-027.30).
//!
//! Guards the exact `.deps/frankensim/` files omitted by remote `rch` worker sync (virtual-workspace closure sync and
//! default `--exclude=target`), verifies `.rchignore` never excludes `.deps/` or `constellation.lock`, enumerates all
//! 5 live probes plus `annex/` and `tests/admission-smoke/`, cross-checks `registries/probe_sync_overlay.toml`
//! against `franken-stack.lock`, and supports deterministic verified overlay mirroring (`--mirror-to`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use super::{STACK_LOCK, parse_stack_manifest};
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::next_path;

pub const SCHEMA: &str = "fchem.probe-sync.v1";
pub const OVERLAY_SCHEMA: &str = "fchem.probe-sync-overlay.v1";
pub const OVERLAY_REGISTRY: &str = "registries/probe_sync_overlay.toml";
pub const BEAD: &str = "BD-027.30";

pub const EXPECTED_PROBES: &[&str] = &[
    "probes/r002-tierb",
    "probes/r003-thermochem",
    "probes/r004-abinitio",
    "probes/r005-mlip-scout",
    "probes/w7-md-pilot",
];

pub const EXTRA_WORKSPACES: &[&str] = &["annex", "tests/admission-smoke"];

pub const REQUIRED_OVERLAY_PATHS: &[&str] = &[
    ".deps/frankensim/constellation.lock",
    ".deps/frankensim/data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/manifest.tsv",
    ".deps/frankensim/data/matdb/seed-v1/breath-woodwind-exhaled-coltman1966-nederveen1969/properties.tsv",
    ".deps/frankensim/crates/fs-material/src/comminution/kinetics/target/tests.rs",
];

const CLI_USE: &str = "\
Usage: cargo xtask check-probe-sync [OPTIONS]

Verifies probe, annex, and admission-smoke path dependencies, `.rchignore`, and the pinned `.deps/frankensim/`
sync-overlay manifest (`registries/probe_sync_overlay.toml`).

Options:
  --workspace-root PATH  candidate workspace root (default: current directory)
  --overlay PATH         overlay manifest path (default: <root>/registries/probe_sync_overlay.toml)
  --require-deps         fail closed if `.deps/frankensim` is absent on disk
  --mirror-to PATH       mirror BLAKE3-verified overlay files into PATH/<overlay.path>
  --log PATH             append one §56.0 JSON-lines record to PATH
  --json                 emit canonical JSON (`fchem.probe-sync.v1`)
  -h, --help             show this message
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayEntry {
    path: String,
    bytes: u64,
    sha256: String,
    blake3: String,
    reason: String,
    reader: String,
}

impl OverlayEntry {
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    #[must_use]
    pub fn blake3(&self) -> &str {
        &self.blake3
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayManifest {
    schema: String,
    foundation: String,
    frankensim_rev: String,
    entries: Vec<OverlayEntry>,
}

impl OverlayManifest {
    #[must_use]
    pub fn frankensim_rev(&self) -> &str {
        &self.frankensim_rev
    }

    #[must_use]
    pub fn entries(&self) -> &[OverlayEntry] {
        &self.entries
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeSyncFinding {
    rule: String,
    subject: String,
    detail: String,
}

impl ProbeSyncFinding {
    fn new(rule: &str, subject: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            rule: rule.to_owned(),
            subject: subject.into(),
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn rule(&self) -> &str {
        &self.rule
    }

    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }

    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeSyncReport {
    workspaces_checked: usize,
    path_deps_checked: usize,
    overlay_entries_checked: usize,
    deps_present: bool,
    mirrored_files: usize,
    findings: Vec<ProbeSyncFinding>,
}

impl ProbeSyncReport {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn findings(&self) -> &[ProbeSyncFinding] {
        &self.findings
    }

    #[must_use]
    pub const fn workspaces_checked(&self) -> usize {
        self.workspaces_checked
    }

    #[must_use]
    pub const fn overlay_entries_checked(&self) -> usize {
        self.overlay_entries_checked
    }

    #[must_use]
    pub const fn mirrored_files(&self) -> usize {
        self.mirrored_files
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"rule\":{},\"subject\":{},\"detail\":{}}}",
                    jstr(&f.rule),
                    jstr(&f.subject),
                    jstr(&f.detail),
                )
            })
            .collect();
        format!(
            "{{\"schema\":{},\"ok\":{},\"workspaces_checked\":{},\"path_deps_checked\":{},\"overlay_entries_checked\":{},\"deps_present\":{},\"mirrored_files\":{},\"findings\":[{}]}}",
            jstr(SCHEMA),
            self.is_ok(),
            self.workspaces_checked,
            self.path_deps_checked,
            self.overlay_entries_checked,
            self.deps_present,
            self.mirrored_files,
            items.join(","),
        )
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        let _ = writeln!(
            s,
            "{tag} check-probe-sync: workspaces={}, path_deps={}, overlays={}, deps_present={}, mirrored={}, findings={}",
            self.workspaces_checked,
            self.path_deps_checked,
            self.overlay_entries_checked,
            self.deps_present,
            self.mirrored_files,
            self.findings.len(),
        );
        for f in &self.findings {
            let _ = writeln!(s, "  - [{}] {}: {}", f.rule, f.subject, f.detail);
        }
        s
    }
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_safe_rel_path(rel: &str) -> bool {
    if rel.is_empty() || rel.starts_with('/') || rel.contains('\\') {
        return false;
    }
    Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))
}

/// Parse and validate `registries/probe_sync_overlay.toml`.
pub fn parse_overlay_manifest(text: &str) -> Result<OverlayManifest, String> {
    let root = parse_toml(text).map_err(|e| format!("{OVERLAY_REGISTRY}: malformed TOML: {e}"))?;
    let str_req = |tbl: &std::collections::BTreeMap<String, TomlValue>, key: &str| {
        tbl.get(key)
            .and_then(TomlValue::as_str)
            .filter(|v| !v.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("{OVERLAY_REGISTRY}: missing string `{key}`"))
    };
    let schema = str_req(&root, "schema")?;
    if schema != OVERLAY_SCHEMA {
        return Err(format!(
            "{OVERLAY_REGISTRY}: expected schema `{OVERLAY_SCHEMA}`, got `{schema}`"
        ));
    }
    let foundation = str_req(&root, "foundation")?;
    let frankensim_rev = str_req(&root, "frankensim_rev")?;
    if !is_hex(&frankensim_rev, 40) {
        return Err(format!(
            "{OVERLAY_REGISTRY}: `frankensim_rev` must be 40 lowercase hex chars, got `{frankensim_rev}`"
        ));
    }
    let arr = root
        .get("overlay")
        .and_then(TomlValue::as_array)
        .ok_or_else(|| format!("{OVERLAY_REGISTRY}: missing `[[overlay]]` array"))?;
    let mut entries = Vec::with_capacity(arr.len());
    let mut seen = BTreeSet::new();
    for (idx, v) in arr.iter().enumerate() {
        let tbl = v
            .as_table()
            .ok_or_else(|| format!("{OVERLAY_REGISTRY}: overlay[{idx}] must be a table"))?;
        let path = str_req(tbl, "path")?;
        if !is_safe_rel_path(&path) {
            return Err(format!(
                "{OVERLAY_REGISTRY}: overlay[{idx}] invalid relative path `{path}`"
            ));
        }
        if !seen.insert(path.clone()) {
            return Err(format!("{OVERLAY_REGISTRY}: duplicate overlay path `{path}`"));
        }
        let bytes = tbl
            .get("bytes")
            .and_then(TomlValue::as_i64)
            .and_then(|n| u64::try_from(n).ok())
            .filter(|&n| n > 0)
            .ok_or_else(|| format!("{OVERLAY_REGISTRY}: overlay[{idx}] positive integer `bytes` required"))?;
        let sha256 = str_req(tbl, "sha256")?;
        if !is_hex(&sha256, 64) {
            return Err(format!(
                "{OVERLAY_REGISTRY}: overlay[{idx}] invalid sha256 `{sha256}`"
            ));
        }
        let blake3 = str_req(tbl, "blake3")?;
        if !blake3.strip_prefix("b3:").is_some_and(|h| is_hex(h, 64)) {
            return Err(format!(
                "{OVERLAY_REGISTRY}: overlay[{idx}] invalid blake3 `{blake3}` (expected `b3:<64-hex>`)"
            ));
        }
        let reason = str_req(tbl, "reason")?;
        let reader = str_req(tbl, "reader")?;
        entries.push(OverlayEntry {
            path,
            bytes,
            sha256,
            blake3,
            reason,
            reader,
        });
    }
    Ok(OverlayManifest {
        schema,
        foundation,
        frankensim_rev,
        entries,
    })
}

/// Check `.rchignore` lines for accidental exclusions of `.deps/`, `constellation.lock`, `probes/`, `annex/`, or
/// `tests/admission-smoke/`.
#[must_use]
pub fn check_rchignore(text: &str) -> Vec<ProbeSyncFinding> {
    let mut findings = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let norm = line.trim_start_matches('/').trim_end_matches('/');
        let forbidden = norm == ".deps"
            || norm.starts_with(".deps/")
            || norm == "probes"
            || norm.starts_with("probes/")
            || norm == "annex"
            || norm.starts_with("annex/")
            || norm == "tests"
            || norm == "tests/admission-smoke"
            || norm.starts_with("tests/admission-smoke/")
            || norm.contains("constellation.lock")
            || norm == "*.lock"
            || norm == "target"
            || norm == "**/target"
            || norm == "**/target/*.rs";
        if forbidden {
            findings.push(ProbeSyncFinding::new(
                "probe-sync/rchignore-excludes-required",
                format!(".rchignore:{}", idx + 1),
                format!("pattern `{line}` excludes probe dependency or overlay inputs from rch sync"),
            ));
        }
    }
    findings
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

fn collect_path_deps_from_table(
    dir: &Path,
    tbl: &std::collections::BTreeMap<String, TomlValue>,
    out: &mut Vec<(String, PathBuf)>,
) {
    for (dep_name, val) in tbl {
        if let Some(dt) = val.as_table()
            && let Some(p) = dt.get("path").and_then(TomlValue::as_str)
        {
            out.push((dep_name.clone(), normalize_path(&dir.join(p))));
        }
    }
}

/// A manifest's workspace members and its `(name, path)` dependencies.
type ManifestPaths = (Vec<String>, Vec<(String, PathBuf)>);

fn collect_manifest_path_deps(manifest_dir: &Path, text: &str) -> Result<ManifestPaths, String> {
    let root = parse_toml(text).map_err(|e| format!("TOML parse error: {e}"))?;
    let mut members = Vec::new();
    let mut deps = Vec::new();
    if let Some(ws) = root.get("workspace").and_then(TomlValue::as_table) {
        if let Some(arr) = ws.get("members").and_then(TomlValue::as_array) {
            for m in arr {
                if let Some(s) = m.as_str() {
                    members.push(s.to_owned());
                }
            }
        }
        if let Some(wd) = ws.get("dependencies").and_then(TomlValue::as_table) {
            collect_path_deps_from_table(manifest_dir, wd, &mut deps);
        }
    }
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(dt) = root.get(section).and_then(TomlValue::as_table) {
            collect_path_deps_from_table(manifest_dir, dt, &mut deps);
        }
    }
    Ok((members, deps))
}

fn scan_target_rs_files(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            scan_target_rs_files(root, &p, out);
        } else if p.extension().is_some_and(|e| e == "rs")
            && p.parent()
                .and_then(Path::file_name)
                .is_some_and(|n| n == "target")
            && let Ok(rel) = p.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Evaluate probe/annex/admission-smoke sync invariants over `root`.
pub fn check_workspace(
    root: &Path,
    overlay_path: &Path,
    require_deps: bool,
    mirror_to: Option<&Path>,
) -> Result<ProbeSyncReport, String> {
    let mut findings = Vec::new();

    // 1. `.rchignore` audit
    let rchignore_path = root.join(".rchignore");
    match std::fs::read_to_string(&rchignore_path) {
        Ok(text) => findings.extend(check_rchignore(&text)),
        Err(e) => findings.push(ProbeSyncFinding::new(
            "probe-sync/missing-rchignore",
            ".rchignore",
            format!("could not read `.rchignore`: {e}"),
        )),
    }

    // 2. Parse overlay manifest and cross-check required paths + franken-stack.lock FD-01 rev
    let overlay_text = std::fs::read_to_string(overlay_path)
        .map_err(|e| format!("read {}: {e}", overlay_path.display()))?;
    let overlay = parse_overlay_manifest(&overlay_text)?;
    let overlay_paths: BTreeSet<&str> = overlay.entries.iter().map(|e| e.path.as_str()).collect();
    for &req in REQUIRED_OVERLAY_PATHS {
        if !overlay_paths.contains(req) {
            findings.push(ProbeSyncFinding::new(
                "probe-sync/overlay-manifest-incomplete",
                req,
                format!("required rch-omitted `.deps/frankensim/` path missing from `{OVERLAY_REGISTRY}`"),
            ));
        }
    }

    let stack_lock_path = root.join(STACK_LOCK);
    match std::fs::read_to_string(&stack_lock_path).and_then(|t| {
        parse_stack_manifest(&t).map_err(std::io::Error::other)
    }) {
        Ok(sm) => {
            if let Some(fd01) = sm.rows.iter().find(|r| r.id == overlay.foundation) {
                if fd01.rev.as_deref() != Some(overlay.frankensim_rev.as_str()) {
                    findings.push(ProbeSyncFinding::new(
                        "probe-sync/frankensim-rev-drift",
                        OVERLAY_REGISTRY,
                        format!(
                            "overlay frankensim_rev `{}` disagrees with `{STACK_LOCK}` {} rev `{:?}`",
                            overlay.frankensim_rev, overlay.foundation, fd01.rev
                        ),
                    ));
                }
            } else {
                findings.push(ProbeSyncFinding::new(
                    "probe-sync/unknown-foundation",
                    OVERLAY_REGISTRY,
                    format!("foundation `{}` not found in `{STACK_LOCK}`", overlay.foundation),
                ));
            }
        }
        Err(e) => findings.push(ProbeSyncFinding::new(
            "probe-sync/stack-lock-unreadable",
            STACK_LOCK,
            format!("could not read/parse `{STACK_LOCK}`: {e}"),
        )),
    }

    // 3. Enumerate all 5 live probes + annex + tests/admission-smoke
    let deps_fsim = root.join(".deps/frankensim");
    let deps_present = deps_fsim.is_dir();
    if require_deps && !deps_present {
        findings.push(ProbeSyncFinding::new(
            "probe-sync/deps-absent",
            ".deps/frankensim",
            "`--require-deps` set, but `.deps/frankensim` directory is absent",
        ));
    }

    let mut workspaces_checked = 0usize;
    let mut path_deps_checked = 0usize;
    let norm_root = normalize_path(root);
    let norm_deps = norm_root.join(".deps");
    let norm_fsim = norm_deps.join("frankensim");

    for &ws_rel in EXPECTED_PROBES.iter().chain(EXTRA_WORKSPACES.iter()) {
        let ws_dir = norm_root.join(ws_rel);
        workspaces_checked += 1;
        let cargo_toml = ws_dir.join("Cargo.toml");
        let cargo_lock = ws_dir.join("Cargo.lock");
        if !cargo_lock.is_file() {
            findings.push(ProbeSyncFinding::new(
                "probe-sync/missing-cargo-lock",
                format!("{ws_rel}/Cargo.lock"),
                "workspace is missing pinned `Cargo.lock`",
            ));
        }
        let Ok(manifest_text) = std::fs::read_to_string(&cargo_toml) else {
            findings.push(ProbeSyncFinding::new(
                "probe-sync/missing-cargo-toml",
                format!("{ws_rel}/Cargo.toml"),
                "workspace is missing `Cargo.toml`",
            ));
            continue;
        };
        let (members, mut all_deps) = match collect_manifest_path_deps(&ws_dir, &manifest_text) {
            Ok(v) => v,
            Err(e) => {
                findings.push(ProbeSyncFinding::new(
                    "probe-sync/malformed-cargo-toml",
                    format!("{ws_rel}/Cargo.toml"),
                    e,
                ));
                continue;
            }
        };
        for m in members {
            if m == "." {
                continue;
            }
            let mdir = normalize_path(&ws_dir.join(&m));
            let mtoml = mdir.join("Cargo.toml");
            if let Ok(mtext) = std::fs::read_to_string(&mtoml)
                && let Ok((_, mdeps)) = collect_manifest_path_deps(&mdir, &mtext)
            {
                all_deps.extend(mdeps);
            }
        }
        let mut uses_frankensim = false;
        for (dep_name, dep_dir) in all_deps {
            path_deps_checked += 1;
            let under_deps = dep_dir.starts_with(&norm_deps);
            if dep_dir.starts_with(&norm_fsim) {
                uses_frankensim = true;
            }
            if (!under_deps || deps_present || require_deps) && !dep_dir.join("Cargo.toml").is_file() {
                findings.push(ProbeSyncFinding::new(
                    "probe-sync/missing-path-dep",
                    format!("{ws_rel}::{dep_name}"),
                    format!(
                        "path dependency `{dep_name}` resolves to `{}`, which has no `Cargo.toml`",
                        dep_dir.display()
                    ),
                ));
            }
        }
        if ws_rel.starts_with("probes/") && uses_frankensim {
            let cfg = ws_dir.join(".cargo/config.toml");
            match std::fs::read_to_string(&cfg) {
                Ok(t) if t.contains("FRANKENSIM_DEPGRAPH_SALT") => {}
                Ok(_) => findings.push(ProbeSyncFinding::new(
                    "probe-sync/missing-depgraph-salt",
                    format!("{ws_rel}/.cargo/config.toml"),
                    "FrankenSim probe config must define `FRANKENSIM_DEPGRAPH_SALT`",
                )),
                Err(_) => findings.push(ProbeSyncFinding::new(
                    "probe-sync/missing-probe-cargo-config",
                    format!("{ws_rel}/.cargo/config.toml"),
                    "FrankenSim probe must include `.cargo/config.toml` defining `FRANKENSIM_DEPGRAPH_SALT`",
                )),
            }
        }
    }

    // 4. Verify live overlay files & scan `.deps/frankensim/crates/**/target/*.rs`
    let mut mirrored_files = 0usize;
    let mut overlay_entries_checked = 0usize;
    if deps_present || require_deps {
        for entry in &overlay.entries {
            overlay_entries_checked += 1;
            let full = root.join(&entry.path);
            let Ok(bytes) = std::fs::read(&full) else {
                findings.push(ProbeSyncFinding::new(
                    "probe-sync/overlay-missing",
                    &entry.path,
                    format!(
                        "pinned overlay file missing on disk (reason: {}; reader: {})",
                        entry.reason, entry.reader
                    ),
                ));
                continue;
            };
            let actual_len = bytes.len() as u64;
            let actual_b3 = digest(&bytes);
            if actual_len != entry.bytes || actual_b3 != entry.blake3 {
                findings.push(ProbeSyncFinding::new(
                    "probe-sync/overlay-digest-mismatch",
                    &entry.path,
                    format!(
                        "expected {} bytes / {}, found {} bytes / {}",
                        entry.bytes, entry.blake3, actual_len, actual_b3
                    ),
                ));
                continue;
            }
            if let Some(dest_root) = mirror_to {
                let target = dest_root.join(&entry.path);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("create {}: {e}", parent.display()))?;
                }
                std::fs::write(&target, &bytes)
                    .map_err(|e| format!("write {}: {e}", target.display()))?;
                mirrored_files += 1;
            }
        }

        if deps_present {
            let mut found_target_rs = Vec::new();
            scan_target_rs_files(root, &deps_fsim.join("crates"), &mut found_target_rs);
            for rel in found_target_rs {
                if !overlay_paths.contains(rel.as_str()) {
                    findings.push(ProbeSyncFinding::new(
                        "probe-sync/uncovered-target-rs",
                        rel,
                        "Rust source inside a `target/` directory under `.deps/frankensim/crates` is not pinned in `registries/probe_sync_overlay.toml`",
                    ));
                }
            }
        }
    }

    Ok(ProbeSyncReport {
        workspaces_checked,
        path_deps_checked,
        overlay_entries_checked,
        deps_present,
        mirrored_files,
        findings,
    })
}

fn append_log(
    path: &Path,
    overlay_path: &Path,
    report: &ProbeSyncReport,
    started: Instant,
) -> Result<(), String> {
    let overlay_bytes = std::fs::read(overlay_path).unwrap_or_default();
    let json = report.to_json();
    let rendered = RunLine::check(BEAD, "check-probe-sync", started)
        .input(OVERLAY_REGISTRY, digest(&overlay_bytes))
        .input("probe_sync_report", digest(json.as_bytes()))
        .outcome(if report.is_ok() { "PASS" } else { "FAIL" })
        .render()?;
    crate::check_substrate::write_lines(path, &[rendered])
}

/// CLI entrypoint for `cargo xtask check-probe-sync`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let mut root: Option<PathBuf> = None;
    let mut overlay: Option<PathBuf> = None;
    let mut mirror_to: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut require_deps = false;
    let mut json_mode = false;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--require-deps" => {
                require_deps = true;
                i += 1;
            }
            "--workspace-root" => root = next_path(args, &mut i, "--workspace-root")?,
            "--overlay" => overlay = next_path(args, &mut i, "--overlay")?,
            "--mirror-to" => mirror_to = next_path(args, &mut i, "--mirror-to")?,
            "--log" => log_path = next_path(args, &mut i, "--log")?,
            other => {
                return Err(format!(
                    "unknown option `{other}` for `check-probe-sync`\n\n{CLI_USE}"
                ));
            }
        }
    }

    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let overlay = overlay.unwrap_or_else(|| root.join(OVERLAY_REGISTRY));
    let report = check_workspace(&root, &overlay, require_deps, mirror_to.as_deref())?;
    if let Some(lp) = &log_path {
        append_log(lp, &overlay, &report, started)?;
    }
    Ok(crate::emit(
        report.is_ok(),
        &report.to_text(),
        &report.to_json(),
        json_mode,
        out,
        err,
    ))
}

//! Closure-keyed rustdoc JSON cache with two-level Salsa early cutoff (`pub_api_color_sig_b3`)
//! and S3-FIFO byte-capped eviction (BD-027.28; plan §47.5, RULE 1.1; Alien Graveyard §6.1 & §15.1).
//!
//! Soundness invariants:
//! - Level-1 key `closure_b3(c)` hashes `rust-toolchain.toml`, the root `Cargo.toml` and `.cargo/config.toml` (dependency
//!   features, lints and cfg flags live there, not in `Cargo.lock`), `Cargo.lock`, `c/Cargo.toml`,
//!   `c/build.rs` (if present), every file under `c/src/`, `manifest_info` lib/feature/rustdoc flags,
//!   and the same inputs for every transitive workspace dependency crate `d`. Never trusts mtimes.
//! - Every cached `<crate>-<closure_b3>.json` has a sibling `.b3` sidecar digest. On every lookup
//!   the JSON bytes are re-hashed with BLAKE3 and checked against both the index and the sidecar;
//!   any 1-byte mismatch is rejected (`CacheError::Tampered`) and NEVER silently reused.
//! - Level-2 Salsa early cutoff hashes each crate's canonical public-API colour signature
//!   (`pub_api_color_sig_b3`, independent of rustdoc numeric item-id numbering), covering public
//!   types (including private fields of public structs for `cgr-03/handle`), public functions,
//!   type aliases, and trait impls. Private-only edits in a leaf crate keep `pub_api_color_sig_b3`
//!   identical so downstream crates hit early cutoff without rerunning `cargo rustdoc`. The signature cannot see the
//!   body of an exported macro, which expands into downstream items, so a crate that exports one has no cutoff: its
//!   dependents use their Level-1 key, as does a crate with a dependency that has no signature yet.
//! - Bounded disk footprint: `S3-FIFO` (small 10% + main 90% + ghost queue) caps on-disk cache
//!   bytes at `--cache-max-mib` (default 2048 MiB). `--no-cache` or corrupt index falls back to
//!   deterministic cold generation.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::check_schedule::WorkspaceMetadata;
use crate::journey::b3::digest;
use crate::json::JsonValue;

use super::Package;
use super::rustdoc::{self, Doc, Universe, inner, tagged, visibility};

/// Default S3-FIFO disk cap in MiB (2 GiB; BD-027.28).
pub const DEFAULT_CACHE_MAX_MIB: u64 = 2048;
/// Maximum number of evicted keys retained in the S3-FIFO ghost queue.
pub const MAX_GHOST_KEYS: usize = 256;

const INDEX_FILE: &str = "s3fifo_index.tsv";
const INDEX_SCHEMA: &str = "fchem.rustdoc-s3fifo.v1";

/// Cache configuration for `check-color` and stratified Tier-C CI runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheConfig {
    cache_dir: PathBuf,
    max_bytes: u64,
    no_cache: bool,
}

impl CacheConfig {
    /// Build a cache configuration under `cache_dir` with `max_mib` MiB cap.
    #[must_use]
    pub fn new(cache_dir: PathBuf, max_mib: u64, no_cache: bool) -> Self {
        Self {
            cache_dir,
            max_bytes: max_mib.saturating_mul(1024 * 1024),
            no_cache,
        }
    }

    /// Build a cache configuration with an explicit byte cap (primarily for bounded-eviction tests).
    #[must_use]
    pub fn with_max_bytes(cache_dir: PathBuf, max_bytes: u64, no_cache: bool) -> Self {
        Self {
            cache_dir,
            max_bytes,
            no_cache,
        }
    }

    /// Default cache directory (`${RCH_TARGET_BASE:-<target_dir>}/rustdoc-cache`).
    #[must_use]
    pub fn default_dir(target_dir: &Path) -> PathBuf {
        std::env::var_os("RCH_TARGET_BASE")
            .filter(|v| !v.is_empty())
            .map_or_else(|| target_dir.to_path_buf(), PathBuf::from)
            .join("rustdoc-cache")
    }

    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    #[must_use]
    pub const fn max_bytes(&self) -> u64 {
        self.max_bytes
    }

    #[must_use]
    pub const fn no_cache(&self) -> bool {
        self.no_cache
    }
}

/// Deterministic Level-1 closure key and direct crate key for one workspace package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureKey {
    package: String,
    closure_b3: String,
    self_b3: String,
    transitive_ws_deps: Vec<String>,
    exports_macro: bool,
}

impl ClosureKey {
    #[must_use]
    pub fn package(&self) -> &str {
        &self.package
    }

    #[must_use]
    pub fn closure_b3(&self) -> &str {
        &self.closure_b3
    }

    #[must_use]
    pub fn self_b3(&self) -> &str {
        &self.self_b3
    }

    #[must_use]
    pub fn transitive_ws_deps(&self) -> &[String] {
        &self.transitive_ws_deps
    }
}

/// How one crate's rustdoc JSON was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheHitKind {
    ClosureHit,
    EarlyCutoffHit,
    ColdGenerated,
    TamperRegenerated,
}

impl CacheHitKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClosureHit => "closure-hit",
            Self::EarlyCutoffHit => "early-cutoff-hit",
            Self::ColdGenerated => "cold-generated",
            Self::TamperRegenerated => "tamper-regenerated",
        }
    }
}

/// Cache integrity error (fail-closed on any 1-byte tamper or missing sidecar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheError {
    MissingSidecar(String),
    Tampered {
        file: String,
        expected: String,
        observed: String,
    },
    Io(String),
}

impl std::fmt::Display for CacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingSidecar(p) => write!(f, "rustdoc cache missing sidecar digest for `{p}`"),
            Self::Tampered {
                file,
                expected,
                observed,
            } => write!(
                f,
                "rustdoc cache tamper detected on `{file}`: expected {expected}, observed {observed}"
            ),
            Self::Io(e) => write!(f, "rustdoc cache io error: {e}"),
        }
    }
}

/// One live entry tracked inside the S3-FIFO index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    closure_b3: String,
    crate_name: String,
    file_name: String,
    sidecar_b3: String,
    early_key: String,
    pub_api_sig: String,
    bytes: u64,
    freq: u8,
}

impl CacheEntry {
    #[must_use]
    pub fn closure_b3(&self) -> &str {
        &self.closure_b3
    }

    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    #[must_use]
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    #[must_use]
    pub fn sidecar_b3(&self) -> &str {
        &self.sidecar_b3
    }

    #[must_use]
    pub fn early_key(&self) -> &str {
        &self.early_key
    }

    #[must_use]
    pub fn pub_api_sig(&self) -> &str {
        &self.pub_api_sig
    }

    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    #[must_use]
    pub const fn freq(&self) -> u8 {
        self.freq
    }
}

/// Summary statistics from a cached rustdoc resolution pass.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CacheStats {
    closure_hits: usize,
    early_cutoff_hits: usize,
    cold_generations: usize,
    tamper_rejections: usize,
    corrupt_index_resets: usize,
    evictions: usize,
    retained_bytes: u64,
    per_crate: BTreeMap<String, CacheHitKind>,
}

impl CacheStats {
    #[must_use]
    pub const fn closure_hits(&self) -> usize {
        self.closure_hits
    }

    #[must_use]
    pub const fn early_cutoff_hits(&self) -> usize {
        self.early_cutoff_hits
    }

    #[must_use]
    pub const fn cold_generations(&self) -> usize {
        self.cold_generations
    }

    #[must_use]
    pub const fn tamper_rejections(&self) -> usize {
        self.tamper_rejections
    }

    #[must_use]
    pub const fn corrupt_index_resets(&self) -> usize {
        self.corrupt_index_resets
    }

    #[must_use]
    pub const fn evictions(&self) -> usize {
        self.evictions
    }

    #[must_use]
    pub const fn retained_bytes(&self) -> u64 {
        self.retained_bytes
    }

    #[must_use]
    pub fn per_crate(&self) -> &BTreeMap<String, CacheHitKind> {
        &self.per_crate
    }
}

fn id_key(v: &JsonValue) -> Option<String> {
    match v {
        JsonValue::Number(n) => Some(n.clone()),
        JsonValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn digest_file_or_absent(path: &Path) -> Result<String, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(digest(&bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok("ABSENT".to_owned()),
        Err(e) => Err(format!("read `{}`: {e}", path.display())),
    }
}

/// Every file under `dir` as `(path below base, digest, whether it exports a macro)`.
fn walk_sorted_files(base: &Path, dir: &Path, out: &mut Vec<(String, String, bool)>) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("read_dir `{}`: {e}", dir.display())),
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("read_dir `{}`: {e}", dir.display()))?;
        paths.push(entry.path());
    }
    paths.sort();
    for p in paths {
        let meta = std::fs::metadata(&p).map_err(|e| format!("metadata `{}`: {e}", p.display()))?;
        if meta.is_dir() {
            walk_sorted_files(base, &p, out)?;
        } else if meta.is_file() {
            let rel = p
                .strip_prefix(base)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = std::fs::read(&p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
            let text = String::from_utf8_lossy(&bytes);
            let exports_macro = ["macro_export", "proc_macro"].iter().any(|m| text.contains(m));
            out.push((rel, digest(&bytes), exports_macro));
        }
    }
    Ok(())
}

/// The digest of a crate's own inputs, and whether it exports a macro.
fn crate_direct_hash(pkg: &Package) -> Result<(String, bool), String> {
    let manifest_bytes =
        std::fs::read(&pkg.manifest).map_err(|e| format!("read `{}`: {e}", pkg.manifest.display()))?;
    let (lib, features) = rustdoc::manifest_info(&pkg.manifest, &pkg.name)?;
    let build_rs = digest_file_or_absent(&pkg.dir.join("build.rs"))?;
    let mut src_files = Vec::new();
    walk_sorted_files(&pkg.dir, &pkg.dir.join("src"), &mut src_files)?;
    src_files.sort();
    let mut buf = format!(
        "crate={}\nlib={lib}\nfeatures={}\nflags=json,private,hidden\nCargo.toml={}\nbuild.rs={build_rs}\n",
        pkg.name,
        features.join(","),
        digest(&manifest_bytes),
    );
    let exports_macro = src_files.iter().any(|(_, _, exports)| *exports);
    for (rel, d, _) in src_files {
        let _ = writeln!(buf, "src:{rel}={d}");
    }
    Ok((digest(buf.as_bytes()), exports_macro))
}

/// Build direct workspace dependency adjacency `pkg_name -> BTreeSet<dep_pkg_name>` from metadata.
#[must_use]
pub fn workspace_dep_graph(meta: &WorkspaceMetadata) -> BTreeMap<String, BTreeSet<String>> {
    let member_ids: BTreeSet<&str> = meta.workspace_members.iter().map(String::as_str).collect();
    let id_to_name: BTreeMap<&str, &str> = meta
        .packages
        .iter()
        .filter(|p| member_ids.contains(p.id.as_str()))
        .map(|p| (p.id.as_str(), p.name.as_str()))
        .collect();
    let member_names: BTreeSet<&str> = id_to_name.values().copied().collect();
    let mut adj: BTreeMap<String, BTreeSet<String>> = member_names
        .iter()
        .map(|n| ((*n).to_owned(), BTreeSet::new()))
        .collect();

    for pkg in &meta.packages {
        if !member_ids.contains(pkg.id.as_str()) {
            continue;
        }
        let deps = adj.entry(pkg.name.clone()).or_default();
        for d in &pkg.dependencies {
            if matches!(d.kind.as_deref(), Some("dev")) {
                continue;
            }
            if d.name != pkg.name && member_names.contains(d.name.as_str()) {
                deps.insert(d.name.clone());
            }
        }
    }
    for node in &meta.resolve_nodes {
        let Some(&from) = id_to_name.get(node.id.as_str()) else {
            continue;
        };
        let deps = adj.entry(from.to_owned()).or_default();
        for d in &node.deps {
            if let Some(&to) = id_to_name.get(d.pkg.as_str())
                && to != from
            {
                deps.insert(to.to_owned());
            }
        }
    }
    adj
}

fn transitive_deps(adj: &BTreeMap<String, BTreeSet<String>>, start: &str) -> Vec<String> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    if let Some(direct) = adj.get(start) {
        for d in direct {
            if visited.insert(d.clone()) {
                queue.push_back(d.clone());
            }
        }
    }
    while let Some(cur) = queue.pop_front() {
        if let Some(nexts) = adj.get(&cur) {
            for n in nexts {
                if n != start && visited.insert(n.clone()) {
                    queue.push_back(n.clone());
                }
            }
        }
    }
    visited.into_iter().collect()
}

/// Deterministic topological order (dependencies before dependents) over `packages`.
#[must_use]
pub fn topo_order(meta: &WorkspaceMetadata, packages: &[Package]) -> Vec<usize> {
    let adj = workspace_dep_graph(meta);
    let idx_by_name: BTreeMap<&str, usize> = packages
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.as_str(), i))
        .collect();
    let mut indeg: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rev: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for p in packages {
        indeg.insert(p.name.as_str(), 0);
        rev.insert(p.name.as_str(), BTreeSet::new());
    }
    for p in packages {
        if let Some(deps) = adj.get(&p.name) {
            for d in deps {
                if idx_by_name.contains_key(d.as_str()) {
                    *indeg.entry(p.name.as_str()).or_default() += 1;
                    rev.entry(d.as_str()).or_default().insert(p.name.as_str());
                }
            }
        }
    }
    let mut ready: BTreeSet<&str> = indeg
        .iter()
        .filter(|(_, deg)| **deg == 0)
        .map(|(n, _)| *n)
        .collect();
    let mut order = Vec::with_capacity(packages.len());
    while let Some(name) = ready.pop_first() {
        order.push(idx_by_name[name]);
        if let Some(dependents) = rev.get(name) {
            for dep in dependents {
                let d = indeg.get_mut(dep).expect("present");
                *d = d.saturating_sub(1);
                if *d == 0 {
                    ready.insert(dep);
                }
            }
        }
    }
    // Defensive fallback if synthetic graph has a cycle: append remaining deterministically.
    if order.len() < packages.len() {
        let seen: BTreeSet<usize> = order.iter().copied().collect();
        for i in 0..packages.len() {
            if !seen.contains(&i) {
                order.push(i);
            }
        }
    }
    order
}

/// Compute exact Level-1 `closure_b3(c)` and direct `self_b3(c)` for every package in `packages`.
///
/// # Errors
/// Any manifest or source file cannot be read.
pub fn compute_closure_keys(
    root: &Path,
    meta: &WorkspaceMetadata,
    packages: &[Package],
) -> Result<BTreeMap<String, ClosureKey>, String> {
    let toolchain_b3 = digest_file_or_absent(&root.join("rust-toolchain.toml"))?;
    let lock_b3 = digest_file_or_absent(&root.join("Cargo.lock"))?;
    let workspace_b3 = digest_file_or_absent(&root.join("Cargo.toml"))?;
    let config_b3 = digest_file_or_absent(&root.join(".cargo/config.toml"))?;
    let shared = format!("toolchain={toolchain_b3}\nlock={lock_b3}\nworkspace={workspace_b3}\nconfig={config_b3}\n");
    let adj = workspace_dep_graph(meta);

    // Hash every workspace member (including non-fchem workspace deps if any).
    let mut all_pkgs: BTreeMap<String, Package> = BTreeMap::new();
    let member_ids: BTreeSet<&str> = meta.workspace_members.iter().map(String::as_str).collect();
    for p in &meta.packages {
        if member_ids.contains(p.id.as_str()) {
            let manifest = PathBuf::from(&p.manifest_path);
            let dir = manifest
                .parent()
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            all_pkgs.insert(
                p.name.clone(),
                Package {
                    name: p.name.clone(),
                    dir,
                    manifest,
                },
            );
        }
    }
    for p in packages {
        all_pkgs.insert(p.name.clone(), p.clone());
    }

    let mut direct_hashes: BTreeMap<String, (String, bool)> = BTreeMap::new();
    for (name, pkg) in &all_pkgs {
        direct_hashes.insert(name.clone(), crate_direct_hash(pkg)?);
    }

    let mut out = BTreeMap::new();
    for pkg in packages {
        let deps = transitive_deps(&adj, &pkg.name);
        let self_material = format!(
            "fchem.rustdoc-self.v2\n{shared}crate={}\ndirect={}\n",
            pkg.name, direct_hashes[&pkg.name].0
        );
        let self_b3 = digest(self_material.as_bytes());

        let mut closure_material = format!(
            "fchem.rustdoc-closure.v2\n{shared}target={}\n",
            pkg.name
        );
        let mut closure_members: BTreeSet<&str> = BTreeSet::new();
        closure_members.insert(pkg.name.as_str());
        for d in &deps {
            closure_members.insert(d.as_str());
        }
        for m in closure_members {
            if let Some((h, _)) = direct_hashes.get(m) {
                let _ = writeln!(closure_material, "member:{m}={h}");
            }
        }
        let closure_b3 = digest(closure_material.as_bytes());
        out.insert(
            pkg.name.clone(),
            ClosureKey {
                package: pkg.name.clone(),
                closure_b3,
                self_b3,
                transitive_ws_deps: deps,
                exports_macro: direct_hashes[&pkg.name].1,
            },
        );
    }
    Ok(out)
}

/// Extract a canonical, item-ID-independent public-API colour signature (`pub_api_color_sig_b3`)
/// from a parsed rustdoc [`Doc`].
///
/// Covers every colour-relevant surface inspected by `cgr-03/handle`, `cgr-04/no-promotion`, and
/// `inv-clm-02/one-verifier`:
/// - Public structs/unions/enums with ALL of their fields (including private fields of public
///   types, since `cgr-03/handle` forbids bare `AdmittedColor` even in private fields of public types)
/// - Public functions and inherent/trait methods (input & output types)
/// - Public type aliases (resolved target type)
/// - Trait impls (trait canonical path, implementing type, visibility)
/// - Public re-exports (`use` items)
#[must_use]
pub fn pub_api_color_sig_b3(doc: &Doc) -> String {
    let u = Universe::new(vec![doc.clone()]);
    let mut records: Vec<String> = Vec::new();
    for (id, item) in doc.local_items() {
        let vis = visibility(item);
        let Some((kind, payload)) = inner(item) else {
            continue;
        };
        let path = doc.display_path(&id);
        let Some(pobj) = payload.as_object() else {
            continue;
        };
        match kind {
            "struct" if vis == "public" => {
                let mut fields = Vec::new();
                if let Some((sk, sv)) = pobj.get("kind").and_then(tagged) {
                    let field_ids: Vec<String> = match sk {
                        "plain" => sv
                            .as_object()
                            .and_then(|o| o.get("fields"))
                            .and_then(JsonValue::as_array)
                            .map(|a| a.iter().filter_map(id_key).collect())
                            .unwrap_or_default(),
                        "tuple" => sv
                            .as_array()
                            .map(|a| a.iter().filter_map(id_key).collect())
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    for (idx, fid) in field_ids.iter().enumerate() {
                        if let Some(fi) = doc.item(fid) {
                            let fname = fi
                                .get("name")
                                .and_then(JsonValue::as_str)
                                .map_or_else(|| idx.to_string(), str::to_owned);
                            let fvis = visibility(fi);
                            let fty = inner(fi)
                                .map(|(_, t)| u.render(0, t))
                                .unwrap_or_default();
                            fields.push(format!("{fvis}:{fname}:{fty}"));
                        }
                    }
                }
                records.push(format!("struct|{path}|{}", fields.join(",")));
            }
            "union" if vis == "public" => {
                let mut fields = Vec::new();
                for fid in pobj
                    .get("fields")
                    .and_then(JsonValue::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(id_key)
                {
                    if let Some(fi) = doc.item(&fid) {
                        let fname = fi.get("name").and_then(JsonValue::as_str).unwrap_or("");
                        let fvis = visibility(fi);
                        let fty = inner(fi)
                            .map(|(_, t)| u.render(0, t))
                            .unwrap_or_default();
                        fields.push(format!("{fvis}:{fname}:{fty}"));
                    }
                }
                records.push(format!("union|{path}|{}", fields.join(",")));
            }
            "enum" if vis == "public" => {
                let mut variants = Vec::new();
                for vid in pobj
                    .get("variants")
                    .and_then(JsonValue::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(id_key)
                {
                    if let Some(vi) = doc.item(&vid) {
                        let vname = vi.get("name").and_then(JsonValue::as_str).unwrap_or("");
                        let mut vfields = Vec::new();
                        if let Some((_, vpayload)) = inner(vi)
                            && let Some((vk, vv)) =
                                vpayload.as_object().and_then(|o| o.get("kind")).and_then(tagged)
                        {
                            let fids: Vec<String> = match vk {
                                "plain" => vv
                                    .as_object()
                                    .and_then(|o| o.get("fields"))
                                    .and_then(JsonValue::as_array)
                                    .map(|a| a.iter().filter_map(id_key).collect())
                                    .unwrap_or_default(),
                                "tuple" => vv
                                    .as_array()
                                    .map(|a| a.iter().filter_map(id_key).collect())
                                    .unwrap_or_default(),
                                _ => Vec::new(),
                            };
                            for fid in fids {
                                if let Some(fi) = doc.item(&fid) {
                                    let fty = inner(fi)
                                        .map(|(_, t)| u.render(0, t))
                                        .unwrap_or_default();
                                    vfields.push(fty);
                                }
                            }
                        }
                        variants.push(format!("{vname}({})", vfields.join(",")));
                    }
                }
                records.push(format!("enum|{path}|{}", variants.join(";")));
            }
            "function" if matches!(vis, "public" | "default") => {
                let sig = pobj.get("sig").and_then(JsonValue::as_object);
                let inputs: Vec<String> = sig
                    .and_then(|s| s.get("inputs"))
                    .and_then(JsonValue::as_array)
                    .unwrap_or(&[])
                    .iter()
                    .filter_map(|p| p.as_array()?.get(1).map(|t| u.render(0, t)))
                    .collect();
                let output = sig
                    .and_then(|s| s.get("output"))
                    .filter(|v| !matches!(v, JsonValue::Null))
                    .map(|t| u.render(0, t))
                    .unwrap_or_else(|| "()".to_owned());
                records.push(format!("fn|{path}|({})->{output}", inputs.join(",")));
            }
            "type_alias" if vis == "public" => {
                let target = pobj
                    .get("type")
                    .map(|t| u.render(0, t))
                    .unwrap_or_default();
                records.push(format!("alias|{path}|{target}"));
            }
            "impl" => {
                let for_ty = pobj
                    .get("for")
                    .map(|t| u.render(0, t))
                    .unwrap_or_default();
                let tr = pobj
                    .get("trait")
                    .filter(|v| !matches!(v, JsonValue::Null))
                    .and_then(JsonValue::as_object)
                    .and_then(|o| o.get("id"))
                    .and_then(id_key)
                    .and_then(|tid| doc.type_ref(&tid))
                    .map(|r| r.display())
                    .unwrap_or_else(|| "-".to_owned());
                let mut methods = Vec::new();
                for mid in pobj
                    .get("items")
                    .and_then(JsonValue::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(id_key)
                {
                    if let Some(mi) = doc.item(&mid)
                        && matches!(visibility(mi), "public" | "default")
                        && let Some(("function", mp)) = inner(mi)
                    {
                        let mname = mi.get("name").and_then(JsonValue::as_str).unwrap_or("");
                        let sig = mp.as_object().and_then(|o| o.get("sig")).and_then(JsonValue::as_object);
                        let ins: Vec<String> = sig
                            .and_then(|s| s.get("inputs"))
                            .and_then(JsonValue::as_array)
                            .unwrap_or(&[])
                            .iter()
                            .filter_map(|p| p.as_array()?.get(1).map(|t| u.render(0, t)))
                            .collect();
                        let out = sig
                            .and_then(|s| s.get("output"))
                            .filter(|v| !matches!(v, JsonValue::Null))
                            .map(|t| u.render(0, t))
                            .unwrap_or_else(|| "()".to_owned());
                        methods.push(format!("{mname}({})->{out}", ins.join(",")));
                    }
                }
                methods.sort();
                if tr != "-" || !methods.is_empty() {
                    records.push(format!("impl|{tr}|{for_ty}|{}", methods.join(";")));
                }
            }
            "use" if vis == "public" => {
                let source = pobj
                    .get("source")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("");
                let name = pobj.get("name").and_then(JsonValue::as_str).unwrap_or("");
                let glob = pobj
                    .get("is_glob")
                    .and_then(|v| match v {
                        JsonValue::Bool(b) => Some(*b),
                        _ => None,
                    })
                    .unwrap_or(false);
                records.push(format!("use|{source}|{name}|{glob}"));
            }
            _ => {}
        }
    }
    records.sort();
    let mut payload = format!(
        "fchem.pub-api-color-sig.v1\ncrate={}\nfmt={}\n",
        doc.crate_name, doc.format_version
    );
    for rec in records {
        let _ = writeln!(payload, "{rec}");
    }
    digest(payload.as_bytes())
}

/// Level-2 Salsa early-cutoff key combining crate's own inputs with transitive deps'
/// `pub_api_color_sig_b3` values.
#[must_use]
pub fn early_cutoff_key(self_b3: &str, dep_sigs: &BTreeMap<String, String>) -> String {
    let mut buf = format!("fchem.rustdoc-early-cutoff.v1\nself={self_b3}\n");
    for (dep, sig) in dep_sigs {
        let _ = writeln!(buf, "dep:{dep}={sig}");
    }
    digest(buf.as_bytes())
}

/// Deterministic 3-queue `S3-FIFO` cache index (small 10% + main 90% + ghost FIFO).
#[derive(Debug, Clone)]
pub struct S3FifoIndex {
    small: VecDeque<CacheEntry>,
    main: VecDeque<CacheEntry>,
    ghost: VecDeque<String>,
    max_bytes: u64,
    corrupt_reset: bool,
}

impl S3FifoIndex {
    /// Empty index capped at `max_bytes`.
    #[must_use]
    pub fn empty(max_bytes: u64) -> Self {
        Self {
            small: VecDeque::new(),
            main: VecDeque::new(),
            ghost: VecDeque::new(),
            max_bytes,
            corrupt_reset: false,
        }
    }

    /// Load `s3fifo_index.tsv` from `cache_dir`; corrupt/malformed indexes reset safely to empty
    /// (`corrupt_reset() == true`) rather than trusting bad state.
    #[must_use]
    pub fn load(cache_dir: &Path, max_bytes: u64) -> Self {
        let path = cache_dir.join(INDEX_FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => return Self::empty(max_bytes),
        };
        match Self::parse(&text, max_bytes) {
            Ok(idx) => idx,
            Err(_) => {
                let mut empty = Self::empty(max_bytes);
                empty.corrupt_reset = true;
                empty
            }
        }
    }

    fn parse(text: &str, max_bytes: u64) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(INDEX_SCHEMA) {
            return Err("invalid s3fifo schema header".to_owned());
        }
        let mut idx = Self::empty(max_bytes);
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["small" | "main", closure_b3, crate_name, file_name, sidecar_b3, early_key, pub_api_sig, bytes, freq] => {
                    let entry = CacheEntry {
                        closure_b3: (*closure_b3).to_owned(),
                        crate_name: (*crate_name).to_owned(),
                        file_name: (*file_name).to_owned(),
                        sidecar_b3: (*sidecar_b3).to_owned(),
                        early_key: (*early_key).to_owned(),
                        pub_api_sig: (*pub_api_sig).to_owned(),
                        bytes: bytes.parse().map_err(|_| "bad bytes".to_owned())?,
                        freq: freq.parse::<u8>().map_err(|_| "bad freq".to_owned())?.min(3),
                    };
                    if parts[0] == "small" {
                        idx.small.push_back(entry);
                    } else {
                        idx.main.push_back(entry);
                    }
                }
                ["ghost", key] => idx.ghost.push_back((*key).to_owned()),
                _ => return Err("malformed s3fifo row".to_owned()),
            }
        }
        Ok(idx)
    }

    #[must_use]
    pub fn render(&self) -> String {
        let mut out = format!("{INDEX_SCHEMA}\n");
        for (q, list) in [("small", &self.small), ("main", &self.main)] {
            for e in list {
                let _ = writeln!(
                    out,
                    "{q}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    e.closure_b3,
                    e.crate_name,
                    e.file_name,
                    e.sidecar_b3,
                    e.early_key,
                    e.pub_api_sig,
                    e.bytes,
                    e.freq
                );
            }
        }
        for k in &self.ghost {
            let _ = writeln!(out, "ghost\t{k}");
        }
        out
    }

    /// Persist `s3fifo_index.tsv` atomically inside `cache_dir`.
    ///
    /// # Errors
    /// Directory creation, write, or rename fails.
    pub fn save(&self, cache_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(cache_dir)
            .map_err(|e| format!("mkdir `{}`: {e}", cache_dir.display()))?;
        let tmp = cache_dir.join(format!("{INDEX_FILE}.tmp.{}", std::process::id()));
        let dst = cache_dir.join(INDEX_FILE);
        std::fs::write(&tmp, self.render())
            .map_err(|e| format!("write `{}`: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &dst)
            .map_err(|e| format!("rename `{}` -> `{}`: {e}", tmp.display(), dst.display()))
    }

    #[must_use]
    pub const fn corrupt_reset(&self) -> bool {
        self.corrupt_reset
    }

    #[must_use]
    pub fn small_entries(&self) -> &VecDeque<CacheEntry> {
        &self.small
    }

    #[must_use]
    pub fn main_entries(&self) -> &VecDeque<CacheEntry> {
        &self.main
    }

    #[must_use]
    pub fn ghost_keys(&self) -> &VecDeque<String> {
        &self.ghost
    }

    #[must_use]
    pub fn small_bytes(&self) -> u64 {
        self.small.iter().map(|e| e.bytes).sum()
    }

    #[must_use]
    pub fn main_bytes(&self) -> u64 {
        self.main.iter().map(|e| e.bytes).sum()
    }

    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.small_bytes().saturating_add(self.main_bytes())
    }

    fn small_budget(&self) -> u64 {
        (self.max_bytes / 10).max(1)
    }

    fn push_ghost(&mut self, key: String) {
        if !self.ghost.iter().any(|g| g == &key) {
            self.ghost.push_back(key);
            while self.ghost.len() > MAX_GHOST_KEYS {
                self.ghost.pop_front();
            }
        }
    }

    fn remove_by_key(&mut self, key: &str) {
        self.small.retain(|e| e.closure_b3 != key);
        self.main.retain(|e| e.closure_b3 != key);
    }

    /// Touch a live key to record a cache hit (`freq = min(freq + 1, 3)`).
    pub fn touch(&mut self, closure_b3: &str) -> bool {
        for e in self.small.iter_mut().chain(self.main.iter_mut()) {
            if e.closure_b3 == closure_b3 {
                e.freq = e.freq.saturating_add(1).min(3);
                return true;
            }
        }
        false
    }

    /// Find an entry by Level-1 `closure_b3`.
    #[must_use]
    pub fn find_closure(&self, crate_name: &str, closure_b3: &str) -> Option<&CacheEntry> {
        self.small
            .iter()
            .chain(self.main.iter())
            .find(|e| e.crate_name == crate_name && e.closure_b3 == closure_b3)
    }

    /// Find an entry by Level-2 Salsa `early_key`.
    #[must_use]
    pub fn find_early_cutoff(&self, crate_name: &str, early_key: &str) -> Option<&CacheEntry> {
        self.main
            .iter()
            .chain(self.small.iter())
            .find(|e| e.crate_name == crate_name && e.early_key == early_key)
    }

    /// Insert `entry` and run S3-FIFO eviction so `total_bytes() <= max_bytes`.
    /// Returns the list of evicted entries so callers can remove their cache artifacts.
    pub fn insert_and_evict(&mut self, mut entry: CacheEntry) -> Vec<CacheEntry> {
        self.remove_by_key(&entry.closure_b3);
        entry.freq = 0;
        let in_ghost = self
            .ghost
            .iter()
            .position(|g| g == &entry.closure_b3);
        if let Some(pos) = in_ghost {
            self.ghost.remove(pos);
            self.main.push_back(entry);
        } else {
            self.small.push_back(entry);
        }

        let mut evicted = Vec::new();
        while self.total_bytes() > self.max_bytes {
            if (self.small_bytes() > self.small_budget() || self.main.is_empty())
                && let Some(mut head) = self.small.pop_front()
            {
                if head.freq > 0 {
                    head.freq = 0;
                    self.main.push_back(head);
                } else {
                    self.push_ghost(head.closure_b3.clone());
                    evicted.push(head);
                }
                continue;
            }
            if let Some(mut head) = self.main.pop_front() {
                if head.freq > 0 {
                    head.freq -= 1;
                    self.main.push_back(head);
                } else {
                    evicted.push(head);
                }
                continue;
            }
            break;
        }
        evicted
    }
}

/// Canonical cache filename `<crate>-<closure_hex>.json`.
#[must_use]
pub fn cache_file_name(crate_name: &str, closure_b3: &str) -> String {
    let hex = closure_b3.strip_prefix("b3:").unwrap_or(closure_b3);
    format!("{crate_name}-{hex}.json")
}

/// Verify a cached JSON artifact and its sibling `.b3` sidecar digest.
///
/// # Errors
/// Missing sidecar, unreadable artifact, or 1-byte BLAKE3 mismatch (`CacheError::Tampered`).
pub fn verify_cached_file(
    cache_dir: &Path,
    file_name: &str,
    expected_b3: Option<&str>,
) -> Result<(String, String), CacheError> {
    let json_path = cache_dir.join(file_name);
    let sidecar_path = cache_dir.join(format!("{file_name}.b3"));
    let sidecar_raw = std::fs::read_to_string(&sidecar_path)
        .map_err(|_| CacheError::MissingSidecar(sidecar_path.display().to_string()))?;
    let sidecar_b3 = sidecar_raw.trim().to_owned();
    if let Some(exp) = expected_b3
        && exp != sidecar_b3
    {
        return Err(CacheError::Tampered {
            file: file_name.to_owned(),
            expected: exp.to_owned(),
            observed: sidecar_b3,
        });
    }
    let json = std::fs::read_to_string(&json_path)
        .map_err(|e| CacheError::Io(format!("read `{}`: {e}", json_path.display())))?;
    let observed = digest(json.as_bytes());
    if observed != sidecar_b3 {
        return Err(CacheError::Tampered {
            file: file_name.to_owned(),
            expected: sidecar_b3,
            observed,
        });
    }
    Ok((json, observed))
}

fn unlink_cache_artifact(cache_dir: &Path, file_name: &str) {
    // Only ever unlinks cache-owned `<crate>-<hex>.json` + `.b3` inside `cache_dir` (never outside).
    if file_name.contains('/') || file_name.contains('\\') || !file_name.ends_with(".json") {
        return;
    }
    let _ = std::fs::remove_file(cache_dir.join(file_name));
    let _ = std::fs::remove_file(cache_dir.join(format!("{file_name}.b3")));
}

/// Write a cache entry (`<file>.json` + `<file>.json.b3`) atomically and update S3-FIFO index.
///
/// # Errors
/// I/O error creating or writing inside `cache_dir`.
pub fn store_cached_artifact(
    cache_dir: &Path,
    index: &mut S3FifoIndex,
    crate_name: &str,
    closure_b3: &str,
    early_key: &str,
    pub_api_sig: &str,
    json_text: &str,
) -> Result<(CacheEntry, usize), String> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("mkdir `{}`: {e}", cache_dir.display()))?;
    let file_name = cache_file_name(crate_name, closure_b3);
    let sidecar_b3 = digest(json_text.as_bytes());
    let json_dst = cache_dir.join(&file_name);
    let sidecar_dst = cache_dir.join(format!("{file_name}.b3"));
    let pid = std::process::id();
    let json_tmp = cache_dir.join(format!("{file_name}.tmp.{pid}"));
    let sidecar_tmp = cache_dir.join(format!("{file_name}.b3.tmp.{pid}"));

    std::fs::write(&json_tmp, json_text.as_bytes())
        .map_err(|e| format!("write `{}`: {e}", json_tmp.display()))?;
    std::fs::write(&sidecar_tmp, format!("{sidecar_b3}\n"))
        .map_err(|e| format!("write `{}`: {e}", sidecar_tmp.display()))?;
    std::fs::rename(&json_tmp, &json_dst)
        .map_err(|e| format!("rename `{}`: {e}", json_dst.display()))?;
    std::fs::rename(&sidecar_tmp, &sidecar_dst)
        .map_err(|e| format!("rename `{}`: {e}", sidecar_dst.display()))?;

    let bytes = (json_text.len() as u64).saturating_add(sidecar_b3.len() as u64 + 1);
    let entry = CacheEntry {
        closure_b3: closure_b3.to_owned(),
        crate_name: crate_name.to_owned(),
        file_name,
        sidecar_b3,
        early_key: early_key.to_owned(),
        pub_api_sig: pub_api_sig.to_owned(),
        bytes,
        freq: 0,
    };
    let evicted = index.insert_and_evict(entry.clone());
    let evict_count = evicted.len();
    for ev in evicted {
        unlink_cache_artifact(cache_dir, &ev.file_name);
    }
    index.save(cache_dir)?;
    Ok((entry, evict_count))
}

/// Resolve rustdoc JSON for every package in topological dependency order using Level-1 closure
/// lookup, Level-2 Salsa early cutoff (`pub_api_color_sig_b3`), and `generator` on cold miss or
/// tamper rejection. Returns `(Vec<(Doc, json_digest)>, CacheStats)`.
///
/// # Errors
/// Closure hashing fails or `generator` fails for a package.
pub fn resolve_docs_with<F>(
    root: &Path,
    meta: &WorkspaceMetadata,
    packages: &[Package],
    cfg: &CacheConfig,
    generator: F,
) -> Result<(Vec<(Doc, String)>, CacheStats), String>
where
    F: FnMut(&Package) -> Result<String, String>,
{
    let (items, stats) = resolve_docs_and_texts_with(root, meta, packages, cfg, generator)?;
    let docs = items.into_iter().map(|(doc, d, _)| (doc, d)).collect();
    Ok((docs, stats))
}

/// A crate's parsed rustdoc, its digest and its raw JSON text.
pub type DocText = (Doc, String, String);

/// Like [`resolve_docs_with`], also returning the verified raw JSON text for each crate so
/// callers (e.g. Tier-C `check-color` + `check-ratchet`) can materialize a shared `--rustdoc-dir`
/// without re-reading disk (including on Level-2 early-cutoff hits).
///
/// # Errors
/// Closure hashing fails or `generator` fails for a package.
pub fn resolve_docs_and_texts_with<F>(
    root: &Path,
    meta: &WorkspaceMetadata,
    packages: &[Package],
    cfg: &CacheConfig,
    mut generator: F,
) -> Result<(Vec<DocText>, CacheStats), String>
where
    F: FnMut(&Package) -> Result<String, String>,
{
    let keys = compute_closure_keys(root, meta, packages)?;
    let order = topo_order(meta, packages);
    let mut index = if cfg.no_cache {
        S3FifoIndex::empty(cfg.max_bytes)
    } else {
        S3FifoIndex::load(cfg.cache_dir(), cfg.max_bytes)
    };
    let mut stats = CacheStats::default();
    if index.corrupt_reset() {
        stats.corrupt_index_resets = 1;
    }

    let mut dep_sigs: BTreeMap<String, String> = BTreeMap::new();
    let mut by_idx: BTreeMap<usize, (Doc, String, String)> = BTreeMap::new();

    for idx in order {
        let pkg = &packages[idx];
        let key = &keys[&pkg.name];
        let my_dep_sigs: Option<BTreeMap<String, String>> = key
            .transitive_ws_deps()
            .iter()
            .map(|d| Some((d.clone(), dep_sigs.get(d)?.clone())))
            .collect();
        let early = my_dep_sigs.map_or_else(
            || key.closure_b3().to_owned(),
            |sigs| early_cutoff_key(key.self_b3(), &sigs),
        );

        let mut tampered = false;
        let mut resolved: Option<(String, String, Doc, String, CacheHitKind)> = None;

        if !cfg.no_cache {
            // Level 1: exact transitive closure hit.
            if let Some(ent) = index.find_closure(&pkg.name, key.closure_b3()).cloned() {
                match verify_cached_file(cfg.cache_dir(), ent.file_name(), Some(ent.sidecar_b3())) {
                    Ok((text, d)) => match Doc::parse(&pkg.name, &text) {
                        Ok(doc) => {
                            let sig = pub_api_color_sig_b3(&doc);
                            index.touch(ent.closure_b3());
                            resolved = Some((text, d, doc, sig, CacheHitKind::ClosureHit));
                        }
                        Err(_) => {
                            tampered = true;
                            stats.tamper_rejections += 1;
                        }
                    },
                    Err(_) => {
                        tampered = true;
                        stats.tamper_rejections += 1;
                        unlink_cache_artifact(cfg.cache_dir(), ent.file_name());
                        index.remove_by_key(ent.closure_b3());
                    }
                }
            }
            // Level 2: Salsa early cutoff on unchanged own inputs + deps' pub_api_color_sig_b3.
            if resolved.is_none()
                && let Some(ent) = index.find_early_cutoff(&pkg.name, &early).cloned()
            {
                match verify_cached_file(cfg.cache_dir(), ent.file_name(), Some(ent.sidecar_b3())) {
                    Ok((text, d)) => match Doc::parse(&pkg.name, &text) {
                        Ok(doc) => {
                            let sig = pub_api_color_sig_b3(&doc);
                            index.touch(ent.closure_b3());
                            resolved = Some((text, d, doc, sig, CacheHitKind::EarlyCutoffHit));
                        }
                        Err(_) => {
                            tampered = true;
                            stats.tamper_rejections += 1;
                        }
                    },
                    Err(_) => {
                        tampered = true;
                        stats.tamper_rejections += 1;
                        unlink_cache_artifact(cfg.cache_dir(), ent.file_name());
                        index.remove_by_key(ent.closure_b3());
                    }
                }
            }
        }

        let (text, json_digest, doc, sig, hit_kind) = match resolved {
            Some(hit) => hit,
            None => {
                let text = generator(pkg)?;
                let doc = Doc::parse(&pkg.name, &text)?;
                let json_digest = digest(text.as_bytes());
                let sig = pub_api_color_sig_b3(&doc);
                if !cfg.no_cache && cfg.max_bytes > 0 {
                    let (_, ev) = store_cached_artifact(
                        cfg.cache_dir(),
                        &mut index,
                        &pkg.name,
                        key.closure_b3(),
                        &early,
                        &sig,
                        &text,
                    )?;
                    stats.evictions += ev;
                }
                let kind = if tampered {
                    CacheHitKind::TamperRegenerated
                } else {
                    CacheHitKind::ColdGenerated
                };
                (text, json_digest, doc, sig, kind)
            }
        };

        match hit_kind {
            CacheHitKind::ClosureHit => stats.closure_hits += 1,
            CacheHitKind::EarlyCutoffHit => stats.early_cutoff_hits += 1,
            CacheHitKind::ColdGenerated | CacheHitKind::TamperRegenerated => {
                stats.cold_generations += 1;
            }
        }
        stats.per_crate.insert(pkg.name.clone(), hit_kind);
        if !key.exports_macro {
            dep_sigs.insert(pkg.name.clone(), sig);
        }
        by_idx.insert(idx, (doc, json_digest, text));
    }

    if !cfg.no_cache && cfg.max_bytes > 0 && cfg.cache_dir().is_dir() {
        let _ = index.save(cfg.cache_dir());
    }
    stats.retained_bytes = index.total_bytes();
    let docs = (0..packages.len())
        .filter_map(|i| by_idx.remove(&i))
        .collect();
    Ok((docs, stats))
}

/// Remove the copies [`materialize_rustdoc_dir`] made for one lane run; they sit outside the cache's byte cap, so a set
/// per run would pile up. Only `.json` files directly inside go, and the directory only once it is empty. A failure
/// costs disk space and nothing else.
pub fn remove_rustdoc_dir(stage_dir: &Path) {
    for entry in std::fs::read_dir(stage_dir).into_iter().flatten().flatten() {
        if entry.path().extension().is_some_and(|e| e == "json") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let _ = std::fs::remove_dir(stage_dir);
}

/// Materialize verified rustdoc JSON texts into `stage_dir/<lib>.json` so both `check-color`
/// and `check-ratchet` can read `--rustdoc-dir <stage_dir>` without regenerating rustdoc.
///
/// # Errors
/// Any manifest cannot be parsed or any JSON file cannot be written.
pub fn materialize_rustdoc_dir(
    packages: &[Package],
    texts_by_package: &BTreeMap<String, String>,
    stage_dir: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(stage_dir)
        .map_err(|e| format!("mkdir `{}`: {e}", stage_dir.display()))?;
    for pkg in packages {
        if let Some(text) = texts_by_package.get(&pkg.name) {
            let (lib, _) = rustdoc::manifest_info(&pkg.manifest, &pkg.name)?;
            let dst = stage_dir.join(format!("{lib}.json"));
            std::fs::write(&dst, text.as_bytes())
                .map_err(|e| format!("write `{}`: {e}", dst.display()))?;
        }
    }
    Ok(())
}

/// Sum actual bytes of cached `.json` and `.b3` files present on disk under `cache_dir`.
///
/// # Errors
/// `cache_dir` cannot be read.
pub fn disk_cache_bytes(cache_dir: &Path) -> Result<u64, String> {
    let entries = match std::fs::read_dir(cache_dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(format!("read_dir `{}`: {e}", cache_dir.display())),
    };
    let mut total = 0_u64;
    for entry in entries {
        let entry = entry.map_err(|e| format!("read_dir `{}`: {e}", cache_dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") || name.ends_with(".json.b3") {
            let meta = entry
                .metadata()
                .map_err(|e| format!("metadata `{name}`: {e}"))?;
            total = total.saturating_add(meta.len());
        }
    }
    Ok(total)
}

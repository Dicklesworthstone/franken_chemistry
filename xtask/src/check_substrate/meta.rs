//! `cargo metadata --format-version 1 --locked` for the substrate checks (BD-006.01, BD-019.01): the fields
//! [`WorkspaceMetadata`] does not keep (package version, source and targets; each resolve edge's `dep_kinds`), the
//! closure walks, and the production platforms whose `cfg` sets decide which target-gated edges are in a production
//! closure.
//!
//! [`SubMeta::parse`] runs [`WorkspaceMetadata::parse_json`] first, so the schema checks `check-schedule` relies on
//! apply here too, then reads the extra fields from the same document and fails closed when one is missing (a
//! metadata run without a resolve graph, an edge without `dep_kinds`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::process::Command;

use crate::check_schedule::WorkspaceMetadata;
use crate::json::{JsonValue, parse_json};

/// One build target of a package (`lib`, `bin`, `proc-macro`, `custom-build`, `test`, …).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<String>,
    pub src_path: String,
}

/// One package of the resolved graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    /// `None` for a path package.
    pub source: Option<String>,
    pub manifest_path: String,
    pub targets: Vec<Target>,
}

impl Package {
    /// The package directory (the manifest's parent), `/`-separated.
    #[must_use]
    pub fn dir(&self) -> &str {
        self.manifest_path
            .rsplit_once('/')
            .map_or("", |(dir, _)| dir)
    }

    /// The `name version (source)` form used in findings.
    #[must_use]
    pub fn label(&self) -> String {
        format!(
            "{} {} ({})",
            self.name,
            self.version,
            self.source.as_deref().unwrap_or("path")
        )
    }
}

/// One `dep_kinds` entry of a resolve edge: `kind` `None` is a normal edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepKind {
    pub kind: Option<String>,
    pub target: Option<String>,
}

/// One resolve edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub name: String,
    pub pkg: String,
    pub kinds: Vec<DepKind>,
}

/// The substrate view of one workspace's `cargo metadata`.
#[derive(Debug, Clone)]
pub struct SubMeta {
    /// The shared parse (members, packages, resolve nodes) every xtask check reads.
    pub base: WorkspaceMetadata,
    /// `workspace_root` as cargo printed it (absolute for a live run).
    pub workspace_root: String,
    /// `target_directory` (where `cargo rustdoc` writes its JSON).
    pub target_directory: String,
    /// Every package by id.
    pub packages: BTreeMap<String, Package>,
    /// Every resolve node's edges by package id.
    pub edges: BTreeMap<String, Vec<Edge>>,
}

fn req_str(o: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<String, String> {
    o.get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{ctx}: missing string `{key}`"))
}

fn opt_str(
    o: &BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<String>, String> {
    match o.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(JsonValue::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("{ctx}: `{key}` must be a string or null")),
    }
}

fn arr<'a>(
    o: &'a BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<&'a [JsonValue], String> {
    o.get(key)
        .and_then(JsonValue::as_array)
        .ok_or_else(|| format!("{ctx}: missing array `{key}`"))
}

fn obj<'a>(v: &'a JsonValue, ctx: &str) -> Result<&'a BTreeMap<String, JsonValue>, String> {
    v.as_object()
        .ok_or_else(|| format!("{ctx} must be an object"))
}

impl SubMeta {
    /// Parse `cargo metadata --format-version 1` JSON.
    ///
    /// # Errors
    /// Any schema defect, including a missing `resolve` graph or an edge without `dep_kinds`.
    pub fn parse(raw: &str) -> Result<SubMeta, String> {
        let base = WorkspaceMetadata::parse_json(raw).map_err(|e| e.to_string())?;
        let root_v = parse_json(raw).map_err(|e| format!("unreadable workspace metadata ({e})"))?;
        let root = obj(&root_v, "metadata root")?;
        let workspace_root = req_str(root, "workspace_root", "metadata")?;
        let target_directory = req_str(root, "target_directory", "metadata")?;
        let mut packages = BTreeMap::new();
        for (i, pv) in arr(root, "packages", "metadata")?.iter().enumerate() {
            let ctx = format!("packages[{i}]");
            let p = obj(pv, &ctx)?;
            let mut targets = Vec::new();
            for (j, tv) in arr(p, "targets", &ctx)?.iter().enumerate() {
                let tctx = format!("{ctx}.targets[{j}]");
                let t = obj(tv, &tctx)?;
                let kinds = arr(t, "kind", &tctx)?
                    .iter()
                    .map(|k| {
                        k.as_str()
                            .map(str::to_owned)
                            .ok_or_else(|| format!("{tctx}.kind must hold strings"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                targets.push(Target {
                    name: req_str(t, "name", &tctx)?,
                    kinds,
                    src_path: req_str(t, "src_path", &tctx)?.replace('\\', "/"),
                });
            }
            if !p.contains_key("source") {
                return Err(format!("{ctx}: missing `source` (string or null)"));
            }
            let pkg = Package {
                id: req_str(p, "id", &ctx)?,
                name: req_str(p, "name", &ctx)?,
                version: req_str(p, "version", &ctx)?,
                source: opt_str(p, "source", &ctx)?,
                manifest_path: req_str(p, "manifest_path", &ctx)?.replace('\\', "/"),
                targets,
            };
            if packages.insert(pkg.id.clone(), pkg).is_some() {
                return Err(format!("{ctx}: duplicate package id"));
            }
        }
        let resolve = match root.get("resolve") {
            Some(JsonValue::Object(r)) => r,
            _ => {
                return Err(
                    "metadata has no `resolve` graph (run without `--no-deps`): the singleton cannot be counted"
                        .to_owned(),
                );
            }
        };
        let mut edges = BTreeMap::new();
        for (i, nv) in arr(resolve, "nodes", "resolve")?.iter().enumerate() {
            let ctx = format!("resolve.nodes[{i}]");
            let n = obj(nv, &ctx)?;
            let id = req_str(n, "id", &ctx)?;
            if !packages.contains_key(&id) {
                return Err(format!("{ctx}: node `{id}` is not a package"));
            }
            let mut out = Vec::new();
            for (j, dv) in arr(n, "deps", &ctx)?.iter().enumerate() {
                let dctx = format!("{ctx}.deps[{j}]");
                let d = obj(dv, &dctx)?;
                let pkg = req_str(d, "pkg", &dctx)?;
                if !packages.contains_key(&pkg) {
                    return Err(format!("{dctx}: edge to unknown package `{pkg}`"));
                }
                let mut kinds = Vec::new();
                for (k, kv) in arr(d, "dep_kinds", &dctx)?.iter().enumerate() {
                    let kctx = format!("{dctx}.dep_kinds[{k}]");
                    let ko = obj(kv, &kctx)?;
                    kinds.push(DepKind {
                        kind: opt_str(ko, "kind", &kctx)?,
                        target: opt_str(ko, "target", &kctx)?,
                    });
                }
                if kinds.is_empty() {
                    return Err(format!("{dctx}: empty `dep_kinds`"));
                }
                out.push(Edge {
                    name: req_str(d, "name", &dctx)?,
                    pkg,
                    kinds,
                });
            }
            edges.insert(id, out);
        }
        Ok(SubMeta {
            base,
            workspace_root: workspace_root.replace('\\', "/"),
            target_directory: target_directory.replace('\\', "/"),
            packages,
            edges,
        })
    }

    /// The workspace members, in metadata order.
    #[must_use]
    pub fn members(&self) -> Vec<&Package> {
        self.base
            .workspace_members
            .iter()
            .filter_map(|id| self.packages.get(id))
            .collect()
    }

    /// Every package named `name`.
    #[must_use]
    pub fn named(&self, name: &str) -> Vec<&Package> {
        self.packages.values().filter(|p| p.name == name).collect()
    }

    /// The member named `name`, if any.
    #[must_use]
    pub fn member(&self, name: &str) -> Option<&Package> {
        self.members().into_iter().find(|p| p.name == name)
    }

    /// Shortest path (package names, `from` first) from `from` to a package named `to` over the edges `keep` admits.
    #[must_use]
    pub fn path_to(
        &self,
        from: &str,
        to: &str,
        keep: &dyn Fn(&Edge) -> bool,
    ) -> Option<Vec<String>> {
        let mut prev: BTreeMap<&str, &str> = BTreeMap::new();
        let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
        let mut queue: VecDeque<&str> = VecDeque::from([from]);
        while let Some(id) = queue.pop_front() {
            if self.packages.get(id).is_some_and(|p| p.name == to) {
                let mut path = vec![id];
                let mut cur = id;
                while let Some(&p) = prev.get(cur) {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(
                    path.iter()
                        .map(|i| {
                            self.packages
                                .get(*i)
                                .map_or_else(|| (*i).to_owned(), Package::label)
                        })
                        .collect(),
                );
            }
            for e in self.edges.get(id).map_or(&[][..], Vec::as_slice) {
                if keep(e) && seen.insert(e.pkg.as_str()) {
                    prev.insert(e.pkg.as_str(), id);
                    queue.push_back(e.pkg.as_str());
                }
            }
        }
        None
    }
}

/// Run `cargo metadata --format-version 1 --locked` in `dir` (plain `cargo`, so the rch shim admits it; metadata-only,
/// permitted before build admission, §46.1) and return its stdout.
///
/// # Errors
/// cargo failing or printing non-UTF-8.
pub fn run_cargo_metadata(dir: &Path) -> Result<String, String> {
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(dir)
        .output()
        .map_err(|e| {
            format!(
                "failed to invoke `cargo metadata` in `{}`: {e}",
                dir.display()
            )
        })?;
    if !out.status.success() {
        return Err(format!(
            "`cargo metadata --format-version 1 --locked` in `{}` exited {}: {}",
            dir.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("non-UTF-8 `cargo metadata` output: {e}"))
}

// ---------------------------------------------------------------------------------------------------------------
// Production platforms and `cfg` evaluation.
// ---------------------------------------------------------------------------------------------------------------

/// A platform a production closure is built for, with its `rustc --print cfg` set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platform {
    pub triple: &'static str,
    /// Space-separated `rustc --print cfg --target <triple>` output (nightly-2026-08-31), `name` or `name="value"`.
    pub cfg: &'static str,
}

const ATOMICS_64: &str = "target_has_atomic target_has_atomic=\"16\" target_has_atomic=\"32\" \
target_has_atomic=\"64\" target_has_atomic=\"8\" target_has_atomic=\"ptr\" target_has_atomic_load_store \
target_has_threads target_thread_local unix target_family=\"unix\" target_endian=\"little\" \
target_pointer_width=\"64\" panic=\"unwind\" target_abi=\"\"";

/// The production platforms [U]: the plan names host classes, not triples (§46.6). Fail-closed default: the owner's
/// `macos-dev` host (arm64 macOS, §46.6 FACT) and both ISAs of the Linux runners (§45.4, x86-64 and aarch64). An edge
/// active on any of them is in the production closure.
pub const PRODUCTION_PLATFORMS: [Platform; 3] = [
    Platform {
        triple: "aarch64-apple-darwin",
        cfg: "target_arch=\"aarch64\" target_os=\"macos\" target_vendor=\"apple\" target_env=\"\" \
target_object_format=\"mach-o\" target_has_atomic=\"128\" target_feature=\"aes\" target_feature=\"crc\" \
target_feature=\"dit\" target_feature=\"dotprod\" target_feature=\"dpb\" target_feature=\"dpb2\" \
target_feature=\"fcma\" target_feature=\"fhm\" target_feature=\"flagm\" target_feature=\"flagm2\" \
target_feature=\"fp16\" target_feature=\"frintts\" target_feature=\"jsconv\" target_feature=\"lor\" \
target_feature=\"lse\" target_feature=\"lse2\" target_feature=\"neon\" target_feature=\"paca\" \
target_feature=\"pacg\" target_feature=\"pan\" target_feature=\"pmuv3\" target_feature=\"ras\" \
target_feature=\"rcpc\" target_feature=\"rcpc2\" target_feature=\"rdm\" target_feature=\"sb\" \
target_feature=\"sha2\" target_feature=\"sha3\" target_feature=\"ssbs\" target_feature=\"v8.1a\" \
target_feature=\"v8.2a\" target_feature=\"v8.3a\" target_feature=\"v8.4a\" target_feature=\"vh\"",
    },
    Platform {
        triple: "x86_64-unknown-linux-gnu",
        cfg: "target_arch=\"x86_64\" target_os=\"linux\" target_vendor=\"unknown\" target_env=\"gnu\" \
target_object_format=\"elf\" target_feature=\"fxsr\" target_feature=\"sse\" target_feature=\"sse2\" \
target_feature=\"x87\"",
    },
    Platform {
        triple: "aarch64-unknown-linux-gnu",
        cfg: "target_arch=\"aarch64\" target_os=\"linux\" target_vendor=\"unknown\" target_env=\"gnu\" \
target_object_format=\"elf\" target_has_atomic=\"128\" target_feature=\"neon\" target_feature=\"outline-atomics\"",
    },
];

impl Platform {
    fn has(&self, key: &str, value: Option<&str>) -> bool {
        let want = match value {
            Some(v) => format!("{key}=\"{v}\""),
            None => key.to_owned(),
        };
        self.cfg
            .split_whitespace()
            .chain(ATOMICS_64.split_whitespace())
            .any(|c| c == want)
    }
}

/// Whether an edge's `target` (`None`, a triple, or `cfg(…)`) is active on `p`. An expression this parser cannot
/// read is active (fail-closed: it counts toward the production closure).
#[must_use]
pub fn target_active(target: Option<&str>, p: &Platform) -> bool {
    let Some(t) = target else { return true };
    let t = t.trim();
    match t.strip_prefix("cfg(").and_then(|r| r.strip_suffix(')')) {
        Some(expr) => {
            let toks = cfg_tokens(expr);
            let mut pos = 0;
            match cfg_expr(&toks, &mut pos, p) {
                Some(v) if pos == toks.len() => v,
                _ => true,
            }
        }
        None => t == p.triple,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CfgTok {
    Ident(String),
    Str(String),
    Eq,
    Open,
    Close,
    Comma,
}

fn cfg_tokens(s: &str) -> Vec<CfgTok> {
    let ch: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        match c {
            ' ' | '\t' | '\n' => i += 1,
            '=' => {
                out.push(CfgTok::Eq);
                i += 1;
            }
            '(' => {
                out.push(CfgTok::Open);
                i += 1;
            }
            ')' => {
                out.push(CfgTok::Close);
                i += 1;
            }
            ',' => {
                out.push(CfgTok::Comma);
                i += 1;
            }
            '"' => {
                let mut j = i + 1;
                let mut v = String::new();
                while j < ch.len() && ch[j] != '"' {
                    v.push(ch[j]);
                    j += 1;
                }
                out.push(CfgTok::Str(v));
                i = j + 1;
            }
            _ => {
                let mut v = String::new();
                while i < ch.len()
                    && (ch[i].is_alphanumeric() || ch[i] == '_' || ch[i] == '-' || ch[i] == '.')
                {
                    v.push(ch[i]);
                    i += 1;
                }
                if v.is_empty() {
                    // An unknown character: emit an unparseable token so the caller fails closed.
                    out.push(CfgTok::Close);
                    out.push(CfgTok::Close);
                    i += 1;
                } else {
                    out.push(CfgTok::Ident(v));
                }
            }
        }
    }
    out
}

fn cfg_expr(t: &[CfgTok], pos: &mut usize, p: &Platform) -> Option<bool> {
    let CfgTok::Ident(name) = t.get(*pos)?.clone() else {
        return None;
    };
    *pos += 1;
    match t.get(*pos) {
        Some(CfgTok::Open) if matches!(name.as_str(), "all" | "any" | "not") => {
            *pos += 1;
            let mut vals = Vec::new();
            while !matches!(t.get(*pos), Some(CfgTok::Close)) {
                vals.push(cfg_expr(t, pos, p)?);
                match t.get(*pos) {
                    Some(CfgTok::Comma) => *pos += 1,
                    Some(CfgTok::Close) => {}
                    _ => return None,
                }
            }
            *pos += 1;
            match name.as_str() {
                "all" => Some(vals.iter().all(|v| *v)),
                "any" => Some(vals.iter().any(|v| *v)),
                _ if vals.len() == 1 => Some(!vals[0]),
                _ => None,
            }
        }
        Some(CfgTok::Eq) => {
            *pos += 1;
            let Some(CfgTok::Str(v)) = t.get(*pos).cloned() else {
                return None;
            };
            *pos += 1;
            Some(p.has(&name, Some(&v)))
        }
        _ => Some(p.has(&name, None)),
    }
}

/// Whether `e` is a production edge (normal or build) active on at least one production platform.
#[must_use]
pub fn production_edge(e: &Edge) -> bool {
    e.kinds.iter().any(|k| {
        matches!(k.kind.as_deref(), None | Some("build"))
            && PRODUCTION_PLATFORMS
                .iter()
                .any(|p| target_active(k.target.as_deref(), p))
    })
}

/// Whether `e` is a production-kind edge (normal or build) on any platform at all.
#[must_use]
pub fn any_platform_production_edge(e: &Edge) -> bool {
    e.kinds
        .iter()
        .any(|k| matches!(k.kind.as_deref(), None | Some("build")))
}

/// Every edge, every kind, every platform (the resolved closure).
#[must_use]
pub fn any_edge(_: &Edge) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfg_expressions_evaluate_per_platform_and_unreadable_ones_fail_closed() {
        let [mac, linux, arm_linux] = PRODUCTION_PLATFORMS;
        let wasm = Some("cfg(target_arch = \"wasm32\")");
        assert!(!target_active(wasm, &mac) && !target_active(wasm, &linux));
        let emscripten = Some("cfg(all(target_os = \"emscripten\", wasm_bindgen_unstable_tokio))");
        assert!(
            PRODUCTION_PLATFORMS
                .iter()
                .all(|p| !target_active(emscripten, p))
        );
        let unix = Some("cfg(unix)");
        assert!(PRODUCTION_PLATFORMS.iter().all(|p| target_active(unix, p)));
        let not_windows = Some("cfg(not(windows))");
        assert!(target_active(not_windows, &linux));
        let mac_only = Some("cfg(any(target_os = \"macos\", target_os = \"ios\"))");
        assert!(target_active(mac_only, &mac) && !target_active(mac_only, &linux));
        let neon = Some("cfg(all(target_arch = \"aarch64\", target_feature = \"neon\"))");
        assert!(target_active(neon, &arm_linux) && !target_active(neon, &linux));
        assert!(target_active(Some("x86_64-unknown-linux-gnu"), &linux));
        assert!(!target_active(Some("x86_64-pc-windows-msvc"), &linux));
        for unreadable in [
            "cfg(target_os = \"emscripten\" junk)",
            "cfg(target_os = )",
            "cfg(not(unix, windows))",
            "cfg(@)",
        ] {
            assert!(
                target_active(Some(unreadable), &linux),
                "{unreadable} must fail closed"
            );
        }
        assert!(target_active(None, &mac));
    }
}

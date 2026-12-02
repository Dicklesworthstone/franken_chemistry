//! `xtask check-runtime-identity` (BD-019.05; plan §42.7 ADR-110, §50.1 G-SUB-02 and G-SUB-106's static arm; R3X
//! review AR14): one approved asupersync package id per workspace, read from `registries/runtime-identity.toml`,
//! checked on exactly the workspaces present, and no `Cx`-typed item in a cross-workspace interface.
//!
//! **Registry** (`registries/runtime-identity.toml`; the plan fixes no key names [U], so the fail-closed default is):
//! `schema = "franken-chemistry-runtime-identity-v1"`, then one `[[workspace]]` row per workspace with `name` (one of
//! [`KNOWN_WORKSPACES`]), `path` (that workspace's fixed path), `mode` (`exactly-one`; `at-most-one` only for `main`
//! before BD-029), `version` (a Cargo version requirement), `source` (`git+<url>?rev=<40-hex>`, `path:<repo-relative
//! dir>` or `registry+<index url>`), and optionally `asupersync_free` (members whose resolved closure must hold no
//! asupersync, the harness's `tier-a-smoke`), `basis` and `open` (prose). Two rows for one workspace, an unknown key, an
//! unknown workspace, a path that is not the workspace's, and a malformed source are all rejected.
//!
//! **Presence** is read from the tree, never from the registry: a workspace is present when `<repo>/<path>/Cargo.toml`
//! exists. A present workspace without a row fails; an absent one is not checked and never fails (presence-only). The
//! worker is created by BD-078 only on G-WK-00's PASS branch, so on the failure branch (KILL-WK-03) its directory does
//! not exist and it is not checked. BD-016's branch manifest is not read: it does not exist yet [U] (OPEN, BD-016).
//!
//! **Rules per present workspace**: the resolved graph holds exactly one package named `asupersync` (`main`: at most
//! one until a member declares asupersync directly, which is BD-029's edge, exactly one from then on; the row's `mode`
//! must agree), and that package's version satisfies the row's `version` and its source equals the row's `source`.
//!
//! **Static cross-workspace arm** (G-SUB-106): an interface crate is a path package of one workspace whose manifest
//! lies outside that workspace's root (a crate another workspace owns, such as the worker's `fchem-wire`), or any crate
//! named in [`WIRE_CRATES`]. Each one's rustdoc JSON (public items) must name no `Cx` of asupersync, `franken_kernel`
//! or `fs_exec`; JSON that cannot be produced refuses the crate. The interface-crate set is the bead's [U] default.
//!
//! What green does NOT prove: what a binary links at run time, or that two processes agree on the wire (G-SUB-106's
//! pipe arm is BD-081's, its socket arm BD-168's). A private `Cx` behind a public alias of another name is the
//! source scan's (`check-substrate`), not this arm's.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Write;
use std::path::Path;

use crate::check_substrate::cx::rustdoc_cx_items;
use crate::check_substrate::meta::{Package, SubMeta};
use crate::check_substrate::{Finding, Rule, Rustdoc, SubstrateInput, WorkspaceInput};
use crate::registry_toml::{TomlValue, parse_toml};

/// The bead whose subcommand this is.
pub const BEAD: &str = "BD-019.05";

/// The registry's path under the repository root.
pub const REGISTRY_PATH: &str = "registries/runtime-identity.toml";

/// The registry schema string.
pub const SCHEMA: &str = "franken-chemistry-runtime-identity-v1";

/// The four workspaces the plan names and their fixed paths (§44.1, §42.7).
pub const KNOWN_WORKSPACES: [(&str, &str); 4] = [
    ("harness", "tests/admission-smoke"),
    ("main", "."),
    ("worker", "workers/fsim-worker"),
    ("mcp", "adapters/mcp"),
];

/// Crates that form a cross-workspace interface by name, once they exist (§43, the FCHEMWK wire).
pub const WIRE_CRATES: &[&str] = &["fchem-wire"];

/// The asupersync singleton mode (§50.1 G-SUB-02; BD-006.01 step 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// Exactly one package named `asupersync`.
    ExactlyOne,
    /// Zero or one (the main workspace before BD-029's dependency).
    AtMostOne,
}

impl Mode {
    /// The registry spelling.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Mode::ExactlyOne => "exactly-one",
            Mode::AtMostOne => "at-most-one",
        }
    }

    /// Whether `count` asupersync packages satisfy the mode.
    #[must_use]
    pub fn admits(self, count: usize) -> bool {
        match self {
            Mode::ExactlyOne => count == 1,
            Mode::AtMostOne => count <= 1,
        }
    }
}

/// An approved source (ADR-110: git rev, path or registry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovedSource {
    /// `git+<url>?rev=<40-hex>`.
    Git { url: String, rev: String },
    /// `path:<repo-relative dir>`.
    Path(String),
    /// `registry+<index url>`.
    Registry(String),
}

impl fmt::Display for ApprovedSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApprovedSource::Git { url, rev } => write!(f, "git+{url}?rev={rev}"),
            ApprovedSource::Path(p) => write!(f, "path:{p}"),
            ApprovedSource::Registry(r) => write!(f, "{r}"),
        }
    }
}

fn is_hex40(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl ApprovedSource {
    /// Parse a registry `source` string.
    ///
    /// # Errors
    /// A malformed source.
    pub fn parse(s: &str) -> Result<ApprovedSource, String> {
        if let Some(rest) = s.strip_prefix("git+") {
            let (url, query) = rest
                .split_once('?')
                .ok_or_else(|| format!("git source `{s}` has no `?rev=`"))?;
            let rev = query
                .strip_prefix("rev=")
                .filter(|r| is_hex40(r))
                .ok_or_else(|| {
                    format!("git source `{s}` must pin `rev=<40 lowercase hex>` and nothing else")
                })?;
            if !url.starts_with("https://") || url.contains('#') {
                return Err(format!(
                    "git source `{s}` must be an https URL without a fragment"
                ));
            }
            return Ok(ApprovedSource::Git {
                url: url.to_owned(),
                rev: rev.to_owned(),
            });
        }
        if let Some(p) = s.strip_prefix("path:") {
            if p.is_empty() || p.starts_with('/') || p.split('/').any(|c| c == ".." || c.is_empty())
            {
                return Err(format!(
                    "path source `{s}` must be a repo-relative directory without `..`"
                ));
            }
            return Ok(ApprovedSource::Path(p.to_owned()));
        }
        if s.starts_with("registry+https://") && !s.contains('#') {
            return Ok(ApprovedSource::Registry(s.to_owned()));
        }
        Err(format!(
            "source `{s}` is not `git+<url>?rev=<40-hex>`, `path:<dir>` or `registry+<url>`"
        ))
    }

    /// Whether a resolved package carries this source.
    #[must_use]
    pub fn matches(&self, pkg: &Package, repo_root: &str) -> bool {
        match (self, pkg.source.as_deref()) {
            (ApprovedSource::Git { url, rev }, Some(found)) => {
                found == format!("git+{url}?rev={rev}#{rev}")
            }
            (ApprovedSource::Path(p), None) => {
                pkg.dir() == format!("{}/{p}", repo_root.trim_end_matches('/'))
            }
            (ApprovedSource::Registry(r), Some(found)) => found == r,
            _ => false,
        }
    }
}

/// One approved row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub path: String,
    pub mode: Mode,
    pub version: String,
    pub source: ApprovedSource,
    pub asupersync_free: Vec<String>,
    pub open: Option<String>,
}

/// The parsed registry, by workspace name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Registry {
    pub rows: BTreeMap<String, Row>,
}

/// The fixed path of a known workspace.
#[must_use]
pub fn known_path(name: &str) -> Option<&'static str> {
    KNOWN_WORKSPACES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, p)| *p)
}

const ROW_KEYS: &[&str] = &[
    "name",
    "path",
    "mode",
    "version",
    "source",
    "asupersync_free",
    "basis",
    "open",
];

impl Registry {
    /// Parse `registries/runtime-identity.toml`.
    ///
    /// # Errors
    /// Every defect, joined: a wrong schema, two rows for one workspace, an unknown key or workspace, a path that is
    /// not the workspace's, a malformed mode, version or source.
    pub fn parse(text: &str) -> Result<Registry, String> {
        let root = parse_toml(text).map_err(|e| format!("{REGISTRY_PATH}: {e}"))?;
        let mut errs = Vec::new();
        if root.get("schema").and_then(TomlValue::as_str) != Some(SCHEMA) {
            errs.push(format!("`schema` must be \"{SCHEMA}\""));
        }
        for k in root.keys() {
            if k != "schema" && k != "workspace" {
                errs.push(format!("unknown top-level key `{k}`"));
            }
        }
        let rows = match root.get("workspace") {
            Some(TomlValue::Array(a)) => a.as_slice(),
            Some(_) => {
                errs.push("`workspace` must be an array of tables".to_owned());
                &[][..]
            }
            None => &[][..],
        };
        let mut reg = Registry::default();
        for (i, rv) in rows.iter().enumerate() {
            let Some(t) = rv.as_table() else {
                errs.push(format!("workspace[{i}] is not a table"));
                continue;
            };
            match Self::row(t) {
                Ok(row) => {
                    if reg.rows.contains_key(&row.name) {
                        errs.push(format!(
                            "two approved ids for workspace `{}` (ADR-110: one per workspace)",
                            row.name
                        ));
                    } else {
                        reg.rows.insert(row.name.clone(), row);
                    }
                }
                Err(e) => errs.push(format!("workspace[{i}]: {e}")),
            }
        }
        if errs.is_empty() {
            Ok(reg)
        } else {
            Err(format!("{REGISTRY_PATH}: {}", errs.join("; ")))
        }
    }

    fn row(t: &BTreeMap<String, TomlValue>) -> Result<Row, String> {
        let mut errs = Vec::new();
        for k in t.keys() {
            if !ROW_KEYS.contains(&k.as_str()) {
                errs.push(format!("unknown key `{k}`"));
            }
        }
        let s = |k: &str| t.get(k).and_then(TomlValue::as_str).map(str::to_owned);
        let name = s("name").unwrap_or_default();
        let path = s("path").unwrap_or_default();
        match known_path(&name) {
            None => errs.push(format!("unknown workspace `{name}`")),
            Some(p) if p != path => {
                errs.push(format!("workspace `{name}` lives at `{p}`, not `{path}`"))
            }
            Some(_) => {}
        }
        let mode = match s("mode").as_deref() {
            Some("exactly-one") => Some(Mode::ExactlyOne),
            Some("at-most-one") if name == "main" => Some(Mode::AtMostOne),
            Some("at-most-one") => {
                errs.push(format!(
                    "`at-most-one` is the main workspace's pre-BD-029 mode, not `{name}`'s"
                ));
                None
            }
            other => {
                errs.push(format!(
                    "`mode` must be `exactly-one` or `at-most-one`, not {other:?}"
                ));
                None
            }
        };
        let version = s("version").unwrap_or_default();
        if let Err(e) = version_matches(&version, "0.0.0") {
            errs.push(format!("`version`: {e}"));
        }
        let source = match s("source") {
            Some(src) => ApprovedSource::parse(&src).map_err(|e| errs.push(e)).ok(),
            None => {
                errs.push("missing `source`".to_owned());
                None
            }
        };
        let mut free = Vec::new();
        match t.get("asupersync_free") {
            None => {}
            Some(TomlValue::Array(a)) => {
                for v in a {
                    match v.as_str() {
                        Some(m) => free.push(m.to_owned()),
                        None => errs.push("`asupersync_free` must hold strings".to_owned()),
                    }
                }
            }
            Some(_) => errs.push("`asupersync_free` must be an array".to_owned()),
        }
        for k in ["basis", "open"] {
            if t.get(k).is_some_and(|v| v.as_str().is_none()) {
                errs.push(format!("`{k}` must be a string"));
            }
        }
        match (errs.is_empty(), mode, source) {
            (true, Some(mode), Some(source)) => Ok(Row {
                name,
                path,
                mode,
                version,
                source,
                asupersync_free: free,
                open: s("open"),
            }),
            _ => Err(errs.join("; ")),
        }
    }
}

fn parse_ver(s: &str) -> Result<(Vec<u64>, bool), String> {
    let (core, pre) = match s.split_once(['-', '+']) {
        Some((c, _)) => (c, true),
        None => (s, false),
    };
    let parts = core
        .split('.')
        .map(|p| {
            p.parse::<u64>()
                .map_err(|_| format!("`{s}` is not a version"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if parts.is_empty() || parts.len() > 3 {
        return Err(format!("`{s}` is not a version"));
    }
    Ok((parts, pre))
}

/// Whether `version` (`X.Y.Z`) satisfies the Cargo requirement `req` (comma-separated `=`, `^` (the default), `~`,
/// `>=`, `>`, `<=`, `<` comparators). A pre-release version satisfies only an `=` comparator naming it exactly.
///
/// # Errors
/// An unreadable requirement or version.
pub fn version_matches(req: &str, version: &str) -> Result<bool, String> {
    let (v, v_pre) = parse_ver(version)?;
    if v.len() != 3 {
        return Err(format!("`{version}` is not a full version"));
    }
    let v3 = (v[0], v[1], v[2]);
    if req.trim().is_empty() {
        return Err("empty version requirement".to_owned());
    }
    let mut ok = true;
    for comp in req.split(',') {
        let c = comp.trim();
        let (op, rest) = ["=", ">=", "<=", ">", "<", "^", "~"]
            .iter()
            .filter(|op| c.starts_with(**op))
            .max_by_key(|op| op.len())
            .map_or(("^", c), |op| (*op, c[op.len()..].trim()));
        let (parts, pre) = parse_ver(rest)?;
        if op == "=" && parts.len() == 3 && (pre || v_pre) {
            ok &= rest == version;
            continue;
        }
        if v_pre {
            ok = false;
            continue;
        }
        let get = |i: usize| parts.get(i).copied().unwrap_or(0);
        let lo = (get(0), get(1), get(2));
        let hit = match op {
            "=" => match parts.len() {
                1 => v3.0 == lo.0,
                2 => (v3.0, v3.1) == (lo.0, lo.1),
                _ => v3 == lo,
            },
            ">=" => v3 >= lo,
            ">" => v3 > lo,
            "<=" => v3 <= lo,
            "<" => v3 < lo,
            "~" => {
                let hi = if parts.len() == 1 {
                    (lo.0 + 1, 0, 0)
                } else {
                    (lo.0, lo.1 + 1, 0)
                };
                v3 >= lo && v3 < hi
            }
            _ => {
                let hi = if lo.0 > 0 || parts.len() == 1 {
                    (lo.0 + 1, 0, 0)
                } else if lo.1 > 0 || parts.len() == 2 {
                    (0, lo.1 + 1, 0)
                } else {
                    (0, 0, lo.2 + 1)
                };
                v3 >= lo && v3 < hi
            }
        };
        ok &= hit;
    }
    Ok(ok)
}

/// The mode a workspace's graph calls for: `main` is `at-most-one` until a member declares asupersync directly (BD-029),
/// every other workspace `exactly-one`.
#[must_use]
pub fn derived_mode(ws: &str, meta: &SubMeta) -> Mode {
    if ws != "main" {
        return Mode::ExactlyOne;
    }
    let direct = meta.members().iter().any(|m| {
        meta.edges.get(&m.id).is_some_and(|es| {
            es.iter().any(|e| {
                meta.packages
                    .get(&e.pkg)
                    .is_some_and(|p| p.name == "asupersync")
            })
        })
    });
    if direct {
        Mode::ExactlyOne
    } else {
        Mode::AtMostOne
    }
}

/// The interface crates of `ws`: path packages whose manifest lies outside `ws`'s root, plus [`WIRE_CRATES`].
#[must_use]
pub fn interface_crates(ws: &WorkspaceInput) -> Vec<&Package> {
    let root = format!("{}/", ws.meta.workspace_root.trim_end_matches('/'));
    ws.meta
        .packages
        .values()
        .filter(|p| {
            (p.source.is_none() && !p.manifest_path.starts_with(&root))
                || WIRE_CRATES.contains(&p.name.as_str())
        })
        .collect()
}

/// Evaluate one present workspace against its row.
#[must_use]
pub fn check_workspace(row: Option<&Row>, ws: &WorkspaceInput, repo_root: &str) -> Vec<Finding> {
    let f = |rule, detail: String| Finding::new(rule, &ws.name, None, None, detail);
    let mut out = Vec::new();
    let found = ws.meta.named("asupersync");
    let ids: Vec<String> = found.iter().map(|p| p.label()).collect();
    let derived = derived_mode(&ws.name, &ws.meta);
    let Some(row) = row else {
        out.push(f(
            Rule::IdentityMissingRow,
            format!(
                "present workspace `{}` has no row in {REGISTRY_PATH}, so it has no approved id (found: {})",
                ws.name,
                if ids.is_empty() { "none".to_owned() } else { ids.join(", ") }
            ),
        ));
        return out;
    };
    if row.mode != derived {
        out.push(f(
            Rule::IdentityMode,
            format!(
                "row mode `{}` but the graph calls for `{}` (main: exactly-one once a member declares asupersync, \
                 BD-029)",
                row.mode.name(),
                derived.name()
            ),
        ));
    }
    if !derived.admits(found.len()) {
        out.push(f(
            Rule::IdentityCount,
            format!(
                "{} asupersync package(s) under `{}`: {}",
                found.len(),
                derived.name(),
                if ids.is_empty() {
                    "none".to_owned()
                } else {
                    ids.join("; ")
                }
            ),
        ));
    }
    for p in &found {
        let version_ok = version_matches(&row.version, &p.version).unwrap_or(false);
        let source_ok = row.source.matches(p, repo_root);
        if !(version_ok && source_ok) {
            out.push(f(
                Rule::IdentityId,
                format!(
                    "found {} but the approved id is version `{}` from `{}`{}{}",
                    p.label(),
                    row.version,
                    row.source,
                    if version_ok { "" } else { " (version differs)" },
                    if source_ok { "" } else { " (source differs)" }
                ),
            ));
        }
    }
    out
}

/// The static cross-workspace arm over every present workspace.
#[must_use]
pub fn check_interfaces(input: &SubstrateInput) -> (Vec<Finding>, Vec<String>) {
    let mut out = Vec::new();
    let mut notes = Vec::new();
    let mut seen = BTreeSet::new();
    for ws in &input.workspaces {
        for p in interface_crates(ws) {
            if !seen.insert(p.name.clone()) {
                continue;
            }
            let rd = input
                .workspaces
                .iter()
                .find_map(|w| w.rustdoc.get(&p.name))
                .cloned()
                .unwrap_or_else(|| {
                    Rustdoc::Unavailable("no rustdoc JSON was produced for it".to_owned())
                });
            match rd {
                Rustdoc::Unavailable(why) => out.push(Finding::new(
                    Rule::IdentityRustdocUnavailable,
                    &ws.name,
                    Some(&p.name),
                    None,
                    format!("interface crate `{}`: rustdoc JSON unavailable ({why}); refused, never passed", p.name),
                )),
                Rustdoc::Json(text) => match rustdoc_cx_items(&text) {
                    Ok(items) => {
                        for (item, at) in items {
                            out.push(Finding::new(
                                Rule::IdentityCxInterface,
                                &ws.name,
                                Some(&p.name),
                                Some(at),
                                format!("a `Cx`-typed item in a cross-workspace interface: {item}"),
                            ));
                        }
                    }
                    Err(e) => out.push(Finding::new(
                        Rule::IdentityRustdocUnavailable,
                        &ws.name,
                        Some(&p.name),
                        None,
                        format!("interface crate `{}`: unreadable rustdoc JSON ({e})", p.name),
                    )),
                },
            }
        }
    }
    if seen.is_empty() {
        let names: Vec<&str> = input.workspaces.iter().map(|w| w.name.as_str()).collect();
        notes.push(format!(
            "static arm: no cross-workspace interface crate among the present workspaces ({}); nothing to scan",
            names.join(", ")
        ));
    }
    (out, notes)
}

/// One workspace's identity summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityReport {
    pub workspace: String,
    pub approved: Option<String>,
    pub found: Vec<String>,
    pub mode: Mode,
}

/// The `check-runtime-identity` verdict.
#[derive(Debug, Clone, Default)]
pub struct IdentityVerdict {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    pub reports: Vec<IdentityReport>,
    pub absent: Vec<String>,
}

impl IdentityVerdict {
    /// No finding.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// Evaluate exactly the present workspaces.
#[must_use]
pub fn evaluate(input: &SubstrateInput) -> IdentityVerdict {
    let mut v = IdentityVerdict {
        absent: input.absent.clone(),
        ..IdentityVerdict::default()
    };
    let reg = match &input.identity {
        Ok(r) => r.clone(),
        Err(e) => {
            v.findings.push(Finding::new(
                Rule::IdentityRegistry,
                "*",
                None,
                Some(REGISTRY_PATH.to_owned()),
                e.clone(),
            ));
            Registry::default()
        }
    };
    for ws in &input.workspaces {
        let row = reg.rows.get(&ws.name);
        v.findings.extend(
            ws.live_findings
                .iter()
                .filter(|f| f.rule.family() == "input")
                .cloned(),
        );
        v.findings
            .extend(check_workspace(row, ws, &input.repo_root));
        v.reports.push(IdentityReport {
            workspace: ws.name.clone(),
            approved: row.map(|r| format!("{} from {}", r.version, r.source)),
            found: ws
                .meta
                .named("asupersync")
                .iter()
                .map(|p| p.label())
                .collect(),
            mode: derived_mode(&ws.name, &ws.meta),
        });
    }
    for name in &input.absent {
        v.notes.push(format!(
            "`{name}` ({}) is absent: not checked, never a failure{}",
            known_path(name).unwrap_or("?"),
            reg.rows
                .get(name)
                .and_then(|r| r.open.as_deref())
                .map_or_else(String::new, |o| format!("; open: {o}"))
        ));
    }
    if input.absent.iter().any(|n| n == "worker") {
        v.notes.push(
            "worker: BD-016's branch manifest does not exist, so the G-WK-00 branch is read from the tree alone (no \
             `workers/fsim-worker/`, no worker arm; KILL-WK-03 keeps it gated) [U, OPEN BD-016]"
                .to_owned(),
        );
    }
    let (f, n) = check_interfaces(input);
    v.findings.extend(f);
    v.notes.extend(n);
    v
}

const CLI_USE: &str = "Usage: cargo xtask check-runtime-identity [--repo-root PATH] [--metadata WS=PATH]... \
[--rustdoc-dir DIR | --no-rustdoc] [--log PATH] [--json] [-h|--help]\n";

/// `cargo xtask check-runtime-identity`.
///
/// # Errors
/// A usage or I/O error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let Some(opts) =
        crate::check_substrate::parse_load_opts(args, CLI_USE, "check-runtime-identity", out)?
    else {
        return Ok(0);
    };
    let started = std::time::Instant::now();
    let input =
        crate::check_substrate::load_live(&opts, crate::check_substrate::Purpose::Identity)?;
    let v = evaluate(&input);
    let mut text = String::new();
    use std::fmt::Write as _;
    for r in &v.reports {
        let _ = writeln!(
            text,
            "{} {}: mode {}, approved {}, found [{}]",
            if v.findings
                .iter()
                .any(|f| f.workspace == r.workspace || f.workspace == "*")
            {
                "FAIL"
            } else {
                "PASS"
            },
            r.workspace,
            r.mode.name(),
            r.approved.as_deref().unwrap_or("none"),
            r.found.join("; ")
        );
    }
    for f in &v.findings {
        let _ = writeln!(text, "  {f}");
    }
    for n in &v.notes {
        let _ = writeln!(text, "note: {n}");
    }
    let _ = writeln!(
        text,
        "NOT checked: what a binary links at run time; the FCHEMWK pipe arm (BD-081) and the fchemd socket arm (BD-168)."
    );
    let lines = crate::check_substrate::identity_log_lines(&input, &v, started)?;
    if let Some(p) = &opts.log {
        crate::check_substrate::write_lines(p, &lines)?;
    }
    let ok = v.is_ok();
    let json = format!(
        "{{\"check\":\"check-runtime-identity\",\"ok\":{ok},\"findings\":[{}]}}",
        v.findings
            .iter()
            .map(|f| crate::json::format_json_string(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(ok, &text, &json, opts.json, out, err))
}

/// Read the registry at `<repo>/registries/runtime-identity.toml`.
///
/// # Errors
/// A missing or unreadable file, or a parse error.
pub fn load_registry(repo_root: &Path) -> Result<Registry, String> {
    let p = repo_root.join(REGISTRY_PATH);
    let text =
        std::fs::read_to_string(&p).map_err(|e| format!("{REGISTRY_PATH}: unreadable ({e})"))?;
    Registry::parse(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIT: &str = "git+https://github.com/Dicklesworthstone/asupersync?rev=9c64d5d890577de8d5ae414adf8250c14bc196bd";

    fn row(name: &str, path: &str, extra: &str) -> String {
        format!(
            "[[workspace]]\nname = \"{name}\"\npath = \"{path}\"\nmode = \"exactly-one\"\nversion = \"0.7.0\"\n\
             source = \"{GIT}\"\n{extra}"
        )
    }

    fn reg(rows: &[String]) -> String {
        format!("schema = \"{SCHEMA}\"\n\n{}", rows.join("\n"))
    }

    #[test]
    fn parser_accepts_one_row_per_workspace_and_rejects_duplicates_unknowns_and_malformed_sources()
    {
        let ok = Registry::parse(&reg(&[
            row("main", ".", ""),
            row("harness", "tests/admission-smoke", ""),
        ]))
        .expect("two distinct rows parse");
        assert_eq!(ok.rows.len(), 2);
        assert_eq!(
            ok.rows["main"].source,
            ApprovedSource::Git {
                url: "https://github.com/Dicklesworthstone/asupersync".to_owned(),
                rev: "9c64d5d890577de8d5ae414adf8250c14bc196bd".to_owned()
            }
        );
        let dup = Registry::parse(&reg(&[row("main", ".", ""), row("main", ".", "")])).unwrap_err();
        assert!(
            dup.contains("two approved ids for workspace `main`"),
            "{dup}"
        );
        for (bad, why) in [
            ("git+https://github.com/x/asupersync?branch=main", "rev=<40"),
            (
                "git+https://github.com/x/asupersync?rev=9c64d5d89",
                "rev=<40",
            ),
            ("git+https://github.com/x/asupersync", "no `?rev=`"),
            ("path:../asupersync", "without `..`"),
            ("crates.io 0.7.0", "is not `git+"),
        ] {
            let text = reg(&[row("main", ".", "").replace(GIT, bad)]);
            let e = Registry::parse(&text).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
        let unknown_ws = Registry::parse(&reg(&[row("probe", "probes/x", "")])).unwrap_err();
        assert!(
            unknown_ws.contains("unknown workspace `probe`"),
            "{unknown_ws}"
        );
        let wrong_path = Registry::parse(&reg(&[row("worker", "workers/other", "")])).unwrap_err();
        assert!(
            wrong_path.contains("lives at `workers/fsim-worker`"),
            "{wrong_path}"
        );
        let typo = Registry::parse(&reg(&[row("main", ".", "sorce = \"x\"\n")])).unwrap_err();
        assert!(typo.contains("unknown key `sorce`"), "{typo}");
        let mode = Registry::parse(&reg(&[
            row("mcp", "adapters/mcp", "").replace("exactly-one", "at-most-one")
        ]))
        .unwrap_err();
        assert!(mode.contains("main workspace's pre-BD-029 mode"), "{mode}");
        let schema = Registry::parse(&row("main", ".", "")).unwrap_err();
        assert!(schema.contains("`schema`"), "{schema}");
        let missing_source = Registry::parse(&reg(&[
            row("main", ".", "").replace(&format!("source = \"{GIT}\"\n"), "")
        ]))
        .unwrap_err();
        assert!(
            missing_source.contains("missing `source`"),
            "{missing_source}"
        );
    }

    #[test]
    fn version_requirements_follow_cargo_semantics() {
        for (req, v, want) in [
            ("0.7.0", "0.7.0", true),
            ("0.7.0", "0.7.9", true),
            ("0.7.0", "0.8.0", false),
            ("0.7.0", "0.6.2", false),
            ("=0.6.2", "0.6.2", true),
            ("=0.6.2", "0.6.3", false),
            ("^0.6", "0.6.3", true),
            (">=0.3.4, <0.8", "0.7.0", true),
            (">=0.3.4, <0.8", "0.8.0", false),
            ("~1.2.3", "1.2.9", true),
            ("~1.2.3", "1.3.0", false),
            ("1", "1.9.9", true),
            ("0.0.3", "0.0.4", false),
            ("=0.7.0", "0.7.0-rc.1", false),
        ] {
            assert_eq!(version_matches(req, v), Ok(want), "{req} vs {v}");
        }
        assert!(version_matches("", "0.7.0").is_err());
        assert!(version_matches("^x.y", "0.7.0").is_err());
    }
}

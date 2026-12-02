//! `xtask check-oracles`: G-VV-CGO-01, dev-only Franken oracles (BD-061.01, BD-061.02; plan §48.11, §48.2 INV-VV-03,
//! §41.4 FD-15, §53.1 OPEN-VV-02 and OPEN-VV-11).
//!
//! The check reads real dependency data: `cargo metadata --format-version 1 --no-deps --locked` by default,
//! `--metadata FILE` for a captured run, or the member manifests themselves with `--manifests`. It never trusts a hand
//! list of dependencies. Against it, it reads the oracle inventory `registries/oracles.toml` and
//!
//! 1. prints one visible note per external dev-dependency: every dependency of a workspace member, declared under
//!    `[dev-dependencies]`, whose package is not itself a member. The note text lives in the inventory's
//!    `[[dev_dependency]]` rows. FrankenSim's xtask (`xtask/src/main.rs:471-474` at `dca8bbb8`) notes only crates
//!    outside its constellation; here every non-member is noted, because §48.11 asks for a note on frankenscipy and
//!    franken_networkx, which that rule would exempt. A dev-dependency without a note fails, and so does a note whose
//!    dev-dependency is gone. Such a note is retired, not deleted (`retired = "<why>"`): CGR-07 never deletes a keyed
//!    row (`registries/non_deletion.toml` covers this file), and a retired note is neither a note nor stale;
//! 2. fails a `[[dev_only]]` package (FD-15: `fs-mms`, `fs-casebook`, `fs-detaudit`) declared as a normal or build
//!    dependency of any member (§41.4: FD-15's row allows the dev kind only);
//! 3. fails an `[[oracle]]` row whose oracle package is on the runtime path it verifies: in the normal or build
//!    dependencies of the crate that owns the verified operation, directly or through other members (PD-60;
//!    INV-VV-03), or in its consumer's normal or build dependencies (an oracle is dev-only);
//! 4. fails an oracle row naming a package the inventory lists under `[[not_oracle]]` (frankensympy, OPEN-VV-02), a
//!    linked (non-`planned`) row whose consumer is not a member or does not declare the package as a dev-dependency,
//!    and a row whose `evidence` file is missing.
//!
//! What green does NOT prove: that the oracle tests run or agree (that is each gate's own arm); reach through a
//! package outside the workspace (with `--no-deps` metadata only direct edges of members are known, so transitive
//! closure across external packages is G-SUB-03's); or anything about licences (`check-licenses` is BD-026's).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_schedule::WorkspaceMetadata;
use crate::json::format_json_string as jstr;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::{next_path, read_text};

/// The committed inventory, relative to the workspace root.
pub const INVENTORY: &str = "registries/oracles.toml";
/// The schema line the inventory carries.
pub const SCHEMA: &str = "franken-chemistry-oracles-v1";
/// The gate this check is.
pub const GATE: &str = "G-VV-CGO-01";

const USE: &str = "Usage: cargo xtask check-oracles [--metadata PATH | --manifests] [--workspace-root PATH] \
[--inventory PATH] [--json] [-h|--help]\n";

/// Finding rules, each a stable slug.
pub mod rule {
    /// An external dev-dependency with no `[[dev_dependency]]` note.
    pub const NO_NOTE: &str = "cgo-01/dev-dependency-without-note";
    /// A note whose crate is not a member or whose package is not its dev-dependency.
    pub const STALE_NOTE: &str = "cgo-01/note-without-dev-dependency";
    /// A `[[dev_only]]` package declared as a normal or build dependency (FD-15).
    pub const DEV_ONLY_LINKED: &str = "cgo-01/dev-only-package-linked";
    /// An oracle on the runtime path it verifies (PD-60; INV-VV-03).
    pub const ON_RUNTIME_PATH: &str = "cgo-01/oracle-on-its-runtime-path";
    /// A library oracle in its consumer's normal or build dependencies.
    pub const NOT_DEV_ONLY: &str = "cgo-01/oracle-not-dev-only";
    /// A linked oracle row whose consumer does not declare the package as a dev-dependency.
    pub const NOT_A_DEV_DEP: &str = "cgo-01/oracle-not-a-dev-dependency";
    /// An oracle row naming a package that is not an oracle here (OPEN-VV-02).
    pub const NOT_AN_ORACLE: &str = "cgo-01/not-an-oracle";
    /// A linked oracle row whose crate is not a workspace member.
    pub const UNKNOWN_CRATE: &str = "cgo-01/unknown-crate";
    /// An oracle row whose evidence file is missing.
    pub const MISSING_EVIDENCE: &str = "cgo-01/missing-evidence";
}

/// A dependency kind as Cargo declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DepKind {
    /// `[dependencies]`.
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`.
    Dev,
}

impl DepKind {
    fn from_metadata(kind: Option<&str>) -> Result<DepKind, String> {
        match kind {
            None | Some("normal") => Ok(DepKind::Normal),
            Some("build") => Ok(DepKind::Build),
            Some("dev") => Ok(DepKind::Dev),
            Some(other) => Err(format!("unknown dependency kind `{other}`")),
        }
    }

    const fn runtime(self) -> bool {
        matches!(self, DepKind::Normal | DepKind::Build)
    }
}

/// Every workspace member's declared dependencies: member name → package name → kinds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DepGraph {
    /// Members keyed by package name.
    pub members: BTreeMap<String, BTreeMap<String, BTreeSet<DepKind>>>,
}

impl DepGraph {
    /// From `cargo metadata --format-version 1` (with or without `--no-deps`): the workspace members' declared
    /// dependencies by package name (a renamed dependency counts under its package).
    pub fn from_metadata(meta: &WorkspaceMetadata) -> Result<DepGraph, String> {
        let ids: BTreeSet<&str> = meta.workspace_members.iter().map(String::as_str).collect();
        let mut members = BTreeMap::new();
        for p in meta.packages.iter().filter(|p| ids.contains(p.id.as_str())) {
            let mut deps: BTreeMap<String, BTreeSet<DepKind>> = BTreeMap::new();
            for d in &p.dependencies {
                let kind = DepKind::from_metadata(d.kind.as_deref())
                    .map_err(|e| format!("{}: {e}", p.name))?;
                deps.entry(d.name.clone()).or_default().insert(kind);
            }
            members.insert(p.name.clone(), deps);
        }
        Ok(DepGraph { members })
    }

    /// From the manifests: the root `Cargo.toml`'s `[workspace] members` (literal paths; a glob is refused) and each
    /// member's `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and their `[target.<cfg>.…]` forms.
    pub fn from_manifests(root: &Path) -> Result<DepGraph, String> {
        let root_doc = manifest(&root.join("Cargo.toml"))?;
        let ws = table(&root_doc, "workspace").ok_or("the root Cargo.toml has no [workspace]")?;
        let ws_deps = ws.get("dependencies").and_then(TomlValue::as_table);
        let paths = ws
            .get("members")
            .and_then(TomlValue::as_array)
            .ok_or("[workspace] has no members array")?;
        let mut members = BTreeMap::new();
        for p in paths {
            let rel = p.as_str().ok_or("a workspace member is not a string")?;
            if rel.contains(['*', '?', '[']) {
                return Err(format!(
                    "workspace member `{rel}` is a glob; list members literally"
                ));
            }
            let path = root.join(rel).join("Cargo.toml");
            let doc = manifest(&path)?;
            let name = table(&doc, "package")
                .and_then(|t| t.get("name"))
                .and_then(TomlValue::as_str)
                .ok_or_else(|| format!("{}: no [package] name", path.display()))?
                .to_owned();
            let mut deps: BTreeMap<String, BTreeSet<DepKind>> = BTreeMap::new();
            let mut tables: Vec<&BTreeMap<String, TomlValue>> = vec![&doc];
            if let Some(targets) = table(&doc, "target") {
                tables.extend(targets.values().filter_map(TomlValue::as_table));
            }
            for t in tables {
                for (section, kind) in [
                    ("dependencies", DepKind::Normal),
                    ("build-dependencies", DepKind::Build),
                    ("dev-dependencies", DepKind::Dev),
                ] {
                    for (key, value) in t
                        .get(section)
                        .and_then(TomlValue::as_table)
                        .into_iter()
                        .flatten()
                    {
                        let pkg = package_name(key, value, ws_deps)
                            .map_err(|e| format!("{}: {section}.{key}: {e}", path.display()))?;
                        deps.entry(pkg).or_default().insert(kind);
                    }
                }
            }
            if members.insert(name.clone(), deps).is_some() {
                return Err(format!("workspace member `{name}` listed twice"));
            }
        }
        Ok(DepGraph { members })
    }

    /// The kinds under which `krate` declares `package` (empty when it does not, or is not a member).
    #[must_use]
    pub fn kinds(&self, krate: &str, package: &str) -> BTreeSet<DepKind> {
        self.members
            .get(krate)
            .and_then(|d| d.get(package))
            .cloned()
            .unwrap_or_default()
    }

    /// Every package on `krate`'s runtime path: its normal and build dependencies, and those of every member they
    /// reach. Empty for a non-member.
    #[must_use]
    pub fn runtime_closure(&self, krate: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![krate.to_owned()];
        let mut expanded = BTreeSet::new();
        while let Some(m) = stack.pop() {
            if !expanded.insert(m.clone()) {
                continue;
            }
            let Some(deps) = self.members.get(&m) else {
                continue;
            };
            for (pkg, kinds) in deps {
                if kinds.iter().any(|k| k.runtime()) && seen.insert(pkg.clone()) {
                    stack.push(pkg.clone());
                }
            }
        }
        seen
    }

    /// Every `(member, package)` declared as a dev-dependency whose package is not a member.
    #[must_use]
    pub fn external_dev_deps(&self) -> BTreeSet<(String, String)> {
        let mut out = BTreeSet::new();
        for (m, deps) in &self.members {
            for (pkg, kinds) in deps {
                if kinds.contains(&DepKind::Dev) && !self.members.contains_key(pkg) {
                    out.insert((m.clone(), pkg.clone()));
                }
            }
        }
        out
    }
}

fn manifest(path: &Path) -> Result<BTreeMap<String, TomlValue>, String> {
    parse_toml(&read_text(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

fn table<'a>(
    doc: &'a BTreeMap<String, TomlValue>,
    key: &str,
) -> Option<&'a BTreeMap<String, TomlValue>> {
    doc.get(key).and_then(TomlValue::as_table)
}

/// The package a dependency entry names: its `package` key, else (for `workspace = true`) the workspace entry's
/// `package` key, else the entry's own key.
fn package_name(
    key: &str,
    value: &TomlValue,
    ws_deps: Option<&BTreeMap<String, TomlValue>>,
) -> Result<String, String> {
    let Some(t) = value.as_table() else {
        return match value {
            TomlValue::String(_) => Ok(key.to_owned()),
            _ => Err("a dependency is a version string or a table".into()),
        };
    };
    if let Some(p) = t.get("package") {
        return p
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "`package` is not a string".into());
    }
    if t.get("workspace").and_then(TomlValue::as_bool) == Some(true) {
        let entry = ws_deps.and_then(|w| w.get(key)).ok_or_else(|| {
            format!("`{key}.workspace = true` with no [workspace.dependencies] entry")
        })?;
        if let Some(p) = entry.as_table().and_then(|t| t.get("package")) {
            return p
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "workspace `package` is not a string".into());
        }
    }
    Ok(key.to_owned())
}

/// How an oracle is provided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OracleKind {
    /// A library crate consumed as a dev-dependency.
    Library,
    /// An independent slow path inside the consuming crate's tests.
    InCrate,
}

/// One `[[dev_dependency]]` note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevDepNote {
    /// The member that declares the dev-dependency.
    pub krate: String,
    /// The package.
    pub package: String,
    /// The FD ledger row, when the package has one.
    pub fd: Option<String>,
    /// The visible note.
    pub note: String,
    /// Why the note was retired (its dev-dependency removed); the row stays, since CGR-07 never deletes a row.
    pub retired: Option<String>,
}

/// One `[[oracle]]` row of the §48.11 inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleRow {
    /// A stable id.
    pub id: String,
    /// The oracle: a package for [`OracleKind::Library`], a slow-path name for [`OracleKind::InCrate`].
    pub oracle: String,
    /// How it is provided.
    pub kind: OracleKind,
    /// The crate whose tests use the oracle.
    pub consumer: String,
    /// The verified operation, `<crate>::<operation>`, or `None` while the plan leaves the path unassigned.
    pub verifies: Option<(String, String)>,
    /// True while the crates it names are not yet in the workspace (the runtime-path rule still applies to any that
    /// are).
    pub planned: bool,
    /// A workspace-relative file that holds the oracle test or slow path, checked to exist.
    pub evidence: Option<String>,
    /// Plan basis and remarks.
    pub note: String,
}

/// One `[[not_oracle]]` row: package names (by prefix) that are never oracles here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotOracle {
    /// A package-name prefix, or a full name.
    pub prefix: String,
    /// Why.
    pub reason: String,
}

/// The parsed inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    /// The visible notes.
    pub notes: Vec<DevDepNote>,
    /// `(package, fd)`: packages allowed as dev-dependencies only, workspace-wide.
    pub dev_only: Vec<(String, String)>,
    /// The oracle rows.
    pub oracles: Vec<OracleRow>,
    /// Packages that are never oracles here.
    pub not_oracles: Vec<NotOracle>,
}

fn req_str(t: &BTreeMap<String, TomlValue>, k: &str, ctx: &str) -> Result<String, String> {
    match t.get(k).and_then(TomlValue::as_str) {
        Some(s) if !s.trim().is_empty() => Ok(s.to_owned()),
        Some(_) => Err(format!("{ctx}: `{k}` is blank")),
        None => Err(format!("{ctx}: missing string `{k}`")),
    }
}

fn opt_str(t: &BTreeMap<String, TomlValue>, k: &str, ctx: &str) -> Result<Option<String>, String> {
    match t.get(k) {
        None => Ok(None),
        Some(v) => v
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(|s| Some(s.to_owned()))
            .ok_or_else(|| format!("{ctx}: `{k}` is not a non-blank string")),
    }
}

fn rows<'a>(
    doc: &'a BTreeMap<String, TomlValue>,
    name: &str,
) -> Result<Vec<&'a BTreeMap<String, TomlValue>>, String> {
    match doc.get(name) {
        None => Ok(Vec::new()),
        Some(v) => v
            .as_array()
            .ok_or_else(|| format!("`{name}` is not an array of tables"))?
            .iter()
            .enumerate()
            .map(|(i, r)| {
                r.as_table()
                    .ok_or_else(|| format!("{name}[{i}] is not a table"))
            })
            .collect(),
    }
}

fn check_keys(t: &BTreeMap<String, TomlValue>, allowed: &[&str], ctx: &str) -> Result<(), String> {
    match t.keys().find(|k| !allowed.contains(&k.as_str())) {
        Some(k) => Err(format!("{ctx}: unknown key `{k}`")),
        None => Ok(()),
    }
}

impl Inventory {
    /// Parse the inventory, refusing a wrong schema, an unknown key, a blank required field, a malformed `verifies`
    /// and a duplicate note or oracle id.
    pub fn parse(text: &str) -> Result<Inventory, String> {
        let doc = parse_toml(text).map_err(|e| e.to_string())?;
        if doc.get("schema").and_then(TomlValue::as_str) != Some(SCHEMA) {
            return Err(format!("the inventory must declare schema = \"{SCHEMA}\""));
        }
        if let Some(k) = doc.keys().find(|k| {
            !matches!(
                k.as_str(),
                "schema" | "dev_dependency" | "dev_only" | "oracle" | "not_oracle"
            )
        }) {
            return Err(format!("unknown top-level key `{k}`"));
        }
        let mut notes = Vec::new();
        let mut seen_notes = BTreeSet::new();
        for (i, r) in rows(&doc, "dev_dependency")?.into_iter().enumerate() {
            let ctx = format!("dev_dependency[{i}]");
            check_keys(r, &["crate", "package", "fd", "note", "retired"], &ctx)?;
            let n = DevDepNote {
                krate: req_str(r, "crate", &ctx)?,
                package: req_str(r, "package", &ctx)?,
                fd: opt_str(r, "fd", &ctx)?,
                note: req_str(r, "note", &ctx)?,
                retired: opt_str(r, "retired", &ctx)?,
            };
            // At most one active note per pair; retired rows of the same pair stay beside it.
            if n.retired.is_none() && !seen_notes.insert((n.krate.clone(), n.package.clone())) {
                return Err(format!(
                    "{ctx}: a second note for {} / {}",
                    n.krate, n.package
                ));
            }
            notes.push(n);
        }
        let mut dev_only = Vec::new();
        for (i, r) in rows(&doc, "dev_only")?.into_iter().enumerate() {
            let ctx = format!("dev_only[{i}]");
            check_keys(r, &["package", "fd"], &ctx)?;
            dev_only.push((req_str(r, "package", &ctx)?, req_str(r, "fd", &ctx)?));
        }
        let mut oracles = Vec::new();
        let mut ids = BTreeSet::new();
        for (i, r) in rows(&doc, "oracle")?.into_iter().enumerate() {
            let ctx = format!("oracle[{i}]");
            check_keys(
                r,
                &[
                    "id", "oracle", "kind", "consumer", "verifies", "planned", "evidence", "note",
                ],
                &ctx,
            )?;
            let kind = match req_str(r, "kind", &ctx)?.as_str() {
                "library" => OracleKind::Library,
                "in-crate" => OracleKind::InCrate,
                k => {
                    return Err(format!(
                        "{ctx}: kind `{k}` is neither `library` nor `in-crate`"
                    ));
                }
            };
            let verifies_text = req_str(r, "verifies", &ctx)?;
            let verifies = if verifies_text == "unassigned" {
                None
            } else {
                let (c, op) = verifies_text
                    .split_once("::")
                    .filter(|(c, op)| !c.is_empty() && !op.is_empty())
                    .ok_or_else(|| {
                        format!("{ctx}: verifies `{verifies_text}` is not `<crate>::<operation>` or `unassigned`")
                    })?;
                Some((c.to_owned(), op.to_owned()))
            };
            let planned = match r.get("planned") {
                None => false,
                Some(v) => v
                    .as_bool()
                    .ok_or_else(|| format!("{ctx}: `planned` is not a boolean"))?,
            };
            let row = OracleRow {
                id: req_str(r, "id", &ctx)?,
                oracle: req_str(r, "oracle", &ctx)?,
                kind,
                consumer: req_str(r, "consumer", &ctx)?,
                verifies,
                planned,
                evidence: opt_str(r, "evidence", &ctx)?,
                note: req_str(r, "note", &ctx)?,
            };
            if !ids.insert(row.id.clone()) {
                return Err(format!("{ctx}: duplicate oracle id `{}`", row.id));
            }
            oracles.push(row);
        }
        let mut not_oracles = Vec::new();
        for (i, r) in rows(&doc, "not_oracle")?.into_iter().enumerate() {
            let ctx = format!("not_oracle[{i}]");
            check_keys(r, &["prefix", "reason"], &ctx)?;
            not_oracles.push(NotOracle {
                prefix: req_str(r, "prefix", &ctx)?,
                reason: req_str(r, "reason", &ctx)?,
            });
        }
        Ok(Inventory {
            notes,
            dev_only,
            oracles,
            not_oracles,
        })
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The rule slug ([`rule`]).
    pub rule: &'static str,
    /// The crate, package or oracle id it is about.
    pub subject: String,
    /// What is wrong.
    pub detail: String,
}

/// An oracle row's observed state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleState {
    /// The row id.
    pub id: String,
    /// `dev-linked`, `in-crate`, `planned` or `unassigned-path` (a state, never a pass on its own).
    pub state: &'static str,
}

/// The CGO-01 result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cgo01Verdict {
    /// Every finding, sorted.
    pub findings: Vec<Finding>,
    /// One visible note per external dev-dependency that has one, in `(crate, package)` order.
    pub notes: Vec<DevDepNote>,
    /// Each oracle row's state, in inventory order.
    pub oracles: Vec<OracleState>,
    /// Workspace members read.
    pub members: usize,
}

impl Cgo01Verdict {
    /// True when there is no finding.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    /// The rules that fired.
    #[must_use]
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.findings.iter().map(|f| f.rule).collect()
    }

    /// One JSON object for `--json`.
    #[must_use]
    pub fn to_json_line(&self) -> String {
        let notes: Vec<String> = self
            .notes
            .iter()
            .map(|n| {
                format!(
                    "{{\"crate\":{},\"package\":{},\"fd\":{},\"note\":{}}}",
                    jstr(&n.krate),
                    jstr(&n.package),
                    n.fd.as_deref().map_or_else(|| "null".to_owned(), jstr),
                    jstr(&n.note)
                )
            })
            .collect();
        let oracles: Vec<String> = self
            .oracles
            .iter()
            .map(|o| format!("{{\"id\":{},\"state\":{}}}", jstr(&o.id), jstr(o.state)))
            .collect();
        let findings: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                format!(
                    "{{\"rule\":{},\"subject\":{},\"detail\":{}}}",
                    jstr(f.rule),
                    jstr(&f.subject),
                    jstr(&f.detail)
                )
            })
            .collect();
        format!(
            "{{\"check\":\"check-oracles\",\"gate\":{},\"ok\":{},\"members\":{},\"notes\":[{}],\"oracles\":[{}],\
             \"findings\":[{}]}}",
            jstr(GATE),
            self.is_ok(),
            self.members,
            notes.join(","),
            oracles.join(","),
            findings.join(",")
        )
    }
}

impl fmt::Display for Cgo01Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "check-oracles ({GATE}): {} ({} members, {} external dev-dependencies noted, {} oracle rows, {} findings)",
            if self.is_ok() { "PASS" } else { "FAIL" },
            self.members,
            self.notes.len(),
            self.oracles.len(),
            self.findings.len()
        )?;
        for n in &self.notes {
            writeln!(
                f,
                "note: {} dev-dependency {}{}: {}",
                n.krate,
                n.package,
                n.fd.as_deref()
                    .map_or_else(String::new, |fd| format!(" ({fd})")),
                n.note
            )?;
        }
        for o in &self.oracles {
            writeln!(f, "oracle {}: {}", o.id, o.state)?;
        }
        for x in &self.findings {
            writeln!(f, "[{}] {}: {}", x.rule, x.subject, x.detail)?;
        }
        Ok(())
    }
}

/// Run CGO-01 over `graph` and `inv`. `exists` answers whether a workspace-relative evidence path is a file.
#[must_use]
pub fn check(graph: &DepGraph, inv: &Inventory, exists: &dyn Fn(&str) -> bool) -> Cgo01Verdict {
    let mut findings = Vec::new();
    let mut push = |rule: &'static str, subject: String, detail: String| {
        findings.push(Finding {
            rule,
            subject,
            detail,
        });
    };
    let is_member = |c: &str| graph.members.contains_key(c);

    // 1. Notes: every external dev-dependency has one; every note has its dev-dependency.
    let external = graph.external_dev_deps();
    let noted: BTreeMap<(String, String), &DevDepNote> = inv
        .notes
        .iter()
        .filter(|n| n.retired.is_none())
        .map(|n| ((n.krate.clone(), n.package.clone()), n))
        .collect();
    let mut notes = Vec::new();
    for key in &external {
        match noted.get(key) {
            Some(n) => notes.push((*n).clone()),
            None => push(
                rule::NO_NOTE,
                format!("{} / {}", key.0, key.1),
                format!(
                    "`{}` declares `{}` under [dev-dependencies] with no [[dev_dependency]] note in {INVENTORY}",
                    key.0, key.1
                ),
            ),
        }
    }
    for key in noted.keys() {
        if !external.contains(key) {
            push(
                rule::STALE_NOTE,
                format!("{} / {}", key.0, key.1),
                format!(
                    "the note names a dev-dependency `{}` of `{}` that the dependency data does not show",
                    key.1, key.0
                ),
            );
        }
    }

    // 2. FD-15 and other dev-only packages are never normal or build dependencies.
    for (pkg, fd) in &inv.dev_only {
        for (m, deps) in &graph.members {
            if let Some(kinds) = deps.get(pkg)
                && kinds.iter().any(|k| k.runtime())
            {
                push(
                    rule::DEV_ONLY_LINKED,
                    format!("{m} / {pkg}"),
                    format!(
                        "`{pkg}` ({fd}) is allowed as a dev-dependency only, and `{m}` declares it as {kinds:?}"
                    ),
                );
            }
        }
    }

    // 3–4. Oracle rows.
    let mut oracles = Vec::new();
    for row in &inv.oracles {
        if let Some(no) = inv
            .not_oracles
            .iter()
            .find(|n| row.oracle == n.prefix || row.oracle.starts_with(&n.prefix))
        {
            push(
                rule::NOT_AN_ORACLE,
                row.id.clone(),
                format!("`{}` is not an oracle here: {}", row.oracle, no.reason),
            );
        }
        if let Some(e) = &row.evidence
            && !exists(e)
        {
            push(
                rule::MISSING_EVIDENCE,
                row.id.clone(),
                format!("evidence `{e}` is not a file in the workspace"),
            );
        }
        let path_crate = row.verifies.as_ref().map(|(c, _)| c.as_str());
        if !row.planned {
            for c in [Some(row.consumer.as_str()), path_crate]
                .into_iter()
                .flatten()
            {
                if !is_member(c) {
                    push(
                        rule::UNKNOWN_CRATE,
                        row.id.clone(),
                        format!("`{c}` is not a workspace member and the row is not `planned`"),
                    );
                }
            }
        }
        // A library row is `planned` until its consumer declares it; an in-crate row is `planned` while it says so.
        let mut state = match (row.kind, row.planned) {
            (OracleKind::InCrate, false) => "in-crate",
            _ => "planned",
        };
        if row.kind == OracleKind::Library {
            let consumer_kinds = graph.kinds(&row.consumer, &row.oracle);
            if consumer_kinds.iter().any(|k| k.runtime()) {
                push(
                    rule::NOT_DEV_ONLY,
                    row.id.clone(),
                    format!(
                        "`{}` declares its oracle `{}` as {consumer_kinds:?}; an oracle is a dev-dependency only",
                        row.consumer, row.oracle
                    ),
                );
            }
            if consumer_kinds.contains(&DepKind::Dev) {
                state = "dev-linked";
            } else if !row.planned && is_member(&row.consumer) {
                push(
                    rule::NOT_A_DEV_DEP,
                    row.id.clone(),
                    format!(
                        "`{}` does not declare `{}` under [dev-dependencies]; mark the row `planned` until it does",
                        row.consumer, row.oracle
                    ),
                );
            }
            if let Some((c, op)) = &row.verifies
                && graph.runtime_closure(c).contains(&row.oracle)
            {
                push(
                    rule::ON_RUNTIME_PATH,
                    row.id.clone(),
                    format!(
                        "`{}` verifies `{c}::{op}`, but `{c}` links `{}` on its runtime path (PD-60; INV-VV-03: an \
                         oracle is never linked into the path it verifies)",
                        row.oracle, row.oracle
                    ),
                );
            }
        }
        if row.verifies.is_none() {
            state = "unassigned-path";
        }
        oracles.push(OracleState {
            id: row.id.clone(),
            state,
        });
    }
    findings.sort();
    findings.dedup();
    Cgo01Verdict {
        findings,
        notes,
        oracles,
        members: graph.members.len(),
    }
}

/// `cargo metadata --format-version 1 --no-deps --locked` through plain `cargo` (the rch shim).
pub fn load_no_deps_metadata(dir: Option<&Path>) -> Result<WorkspaceMetadata, String> {
    let mut cmd = Command::new("cargo");
    cmd.args(["metadata", "--format-version", "1", "--no-deps", "--locked"]);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed to invoke `cargo metadata`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`cargo metadata` exit {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text =
        String::from_utf8(out.stdout).map_err(|e| format!("non-UTF-8 `cargo metadata`: {e}"))?;
    WorkspaceMetadata::parse_json(&text).map_err(|e| e.to_string())
}

/// `cargo xtask check-oracles`. Exit 0 pass, 1 findings, 2 usage or input error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut meta_p, mut ws_p, mut inv_p) = (None, None, None);
    let (mut manifests, mut jm, mut i) = (false, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--manifests" => {
                manifests = true;
                i += 1;
            }
            "--metadata" => meta_p = next_path(args, &mut i, "--metadata")?,
            "--workspace-root" => ws_p = next_path(args, &mut i, "--workspace-root")?,
            "--inventory" => inv_p = next_path(args, &mut i, "--inventory")?,
            f => return Err(format!("unknown option `{f}` for `check-oracles`\n\n{USE}")),
        }
    }
    if manifests && meta_p.is_some() {
        return Err(format!(
            "`--manifests` and `--metadata` exclude each other\n\n{USE}"
        ));
    }
    let cwd = || std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let (graph, root) = if manifests {
        let root = ws_p.unwrap_or_else(cwd);
        (DepGraph::from_manifests(&root)?, root)
    } else {
        let meta = match &meta_p {
            Some(p) => WorkspaceMetadata::parse_json(&read_text(p)?).map_err(|e| e.to_string())?,
            None => load_no_deps_metadata(ws_p.as_deref())?,
        };
        let root = ws_p.unwrap_or_else(|| {
            if meta.workspace_root.is_empty() {
                cwd()
            } else {
                PathBuf::from(&meta.workspace_root)
            }
        });
        (DepGraph::from_metadata(&meta)?, root)
    };
    let inv_path = inv_p.unwrap_or_else(|| root.join(INVENTORY));
    let inv = Inventory::parse(&read_text(&inv_path)?)
        .map_err(|e| format!("{}: {e}", inv_path.display()))?;
    let exists = |rel: &str| root.join(rel).is_file();
    let v = check(&graph, &inv, &exists);
    let mut text = String::new();
    let _ = write!(text, "{v}");
    Ok(crate::emit(
        v.is_ok(),
        &text,
        &v.to_json_line(),
        jm,
        out,
        err,
    ))
}

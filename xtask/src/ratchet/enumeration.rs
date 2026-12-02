//! `cargo xtask check-ratchet`: the INV-SUB-06 enumeration ratchet (BD-025.02; plan §47.5 ratchet row, §23.2, §26.2,
//! §43.2). Three closed enumerations bound the program's surface: protocol kernels, `fchem-ir` opcodes and worker
//! request kinds. `registries/fchem-enumeration-ratchet.json` (BD-025.01) holds, per enum, its owning crate and type,
//! a `ceiling` that changes only by ADR and a `current` count that changes only in the bead adding the variant.
//!
//! Rules, each a finding that blocks merge:
//! - **count** (`inv-sub-06/count`): the enum's variant count differs from `current`. The count is read from the
//!   owning crate's rustdoc JSON (BD-025.02 [U] default), private items included, through [`crate::check_color`]'s
//!   reader. A crate that exists nowhere in the repository counts as 0 variants (the [U] default), so `current` 0
//!   passes and any other value fails.
//! - **unreadable** (`inv-sub-06/unreadable`): the crate exists but its count cannot be read: no rustdoc JSON, the
//!   named type missing, ambiguous, not an enum, or with stripped variants, or the crate lives outside the main
//!   workspace. Never counted as 0.
//! - **ceiling** (`inv-sub-06/ceiling`): `current` exceeds `ceiling`.
//! - **ceiling-change** (`inv-sub-06/ceiling-change`): a `ceiling` differing from the base revision's must cite, in
//!   `ceiling_adr`, an ADR id registered in the ADR register (the plan's Appendix J; no `registries/` mirror exists)
//!   and different from the base row's citation; an unreadable register refuses every change.
//! - **row-removed** (`inv-sub-06/row-removed`): an enum row present at the base revision is gone.
//! - **schema** (`inv-sub-06/schema`): the ratchet file is malformed (with the parse position) or breaks its layout.
//!
//! The check is a function over injected texts and observed counts ([`evaluate`]); only the CLI reads git (the base,
//! default `HEAD`), runs `cargo metadata` and `cargo rustdoc`, and walks the tree for manifests, so the rules and
//! their tests run on an rch worker. xtask mints no colour, grant or refusal code: a finding is a CI verdict.
//!
//! What green does NOT prove: which bead changed `current` (review and the planted arms carry that rule), whether a
//! new variant is a good design (a count ratchet judges size only), variants behind a disabled `cfg`, or G-PROT-02's
//! registry and dispatch-table sizes (BD-087).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::check_color::rustdoc::{self, Doc};
use crate::check_schedule::WorkspaceMetadata;
use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};

/// The ratchet file, relative to the workspace root (§44.1 tree).
pub const RATCHET_PATH: &str = "registries/fchem-enumeration-ratchet.json";
/// The file's schema id.
pub const SCHEMA: &str = "fchem.enumeration-ratchet/1";
/// The ADR register: the plan's Appendix J (relative to the workspace root).
pub const ADR_REGISTER_PATH: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md";
/// The heading that opens the register section.
pub const ADR_REGISTER_HEADING: &str = "## Appendix J";
/// The check's bead (its log lines).
pub const BEAD: &str = "BD-025.02";

/// What green does not prove, printed with every run.
pub const NOT_CHECKED: &str = "NOT checked: which bead changed `current` (review and the planted arms carry that \
rule); whether a new variant is a good design (a count ratchet judges size only); variants behind a disabled cfg; \
G-PROT-02's kernel registry and dispatch-table sizes (BD-087).";

const CLI_USE: &str = "Usage: cargo xtask check-ratchet [--workspace-root PATH] [--metadata PATH] [--ratchet PATH] \
[--base REV | --base-file PATH | --no-base] [--adr-register PATH] [--rustdoc-dir DIR] [--target-dir DIR] [--log PATH] \
[--json] [-h|--help]\n";

/// A finding's rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// The ratchet file is malformed or breaks its layout.
    Schema,
    /// The variant count differs from `current`.
    Count,
    /// The count cannot be read for an existing crate.
    Unreadable,
    /// `current` exceeds `ceiling`.
    Ceiling,
    /// A ceiling changed without a registered, new ADR citation.
    CeilingChange,
    /// A base row is gone.
    RowRemoved,
}

impl Rule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Rule::Schema => "inv-sub-06/schema",
            Rule::Count => "inv-sub-06/count",
            Rule::Unreadable => "inv-sub-06/unreadable",
            Rule::Ceiling => "inv-sub-06/ceiling",
            Rule::CeilingChange => "inv-sub-06/ceiling-change",
            Rule::RowRemoved => "inv-sub-06/row-removed",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The rule.
    pub rule: Rule,
    /// The enum row (or the file for a schema finding).
    pub subject: String,
    /// Why, with the values involved.
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}: {}",
            self.rule.code(),
            self.subject,
            self.detail
        )
    }
}

/// One ratcheted enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumEntry {
    /// The row id (`protocol_kernels`).
    pub id: String,
    /// The owning package (`fchem-protocol`).
    pub krate: String,
    /// The enum's type: a name or a `module::Name` path suffix inside the crate.
    pub type_path: String,
    /// The ceiling, changed only by ADR.
    pub ceiling: u64,
    /// The variant count, changed only in the bead that adds the variant.
    pub current: u64,
    /// The ADR that set or last changed the ceiling, `None` when the plan's text set it.
    pub ceiling_adr: Option<String>,
    /// Where the ceiling comes from (plan section and invariant).
    pub ceiling_source: String,
    /// The planned path for `current` (a comment field, never written into `current` ahead of its bead).
    pub planned: String,
}

/// The parsed ratchet file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RatchetFile {
    /// Rows by id.
    pub enums: BTreeMap<String, EnumEntry>,
}

fn is_adr_id(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("ADR-") else {
        return false;
    };
    let (num, sub) = rest
        .split_once('.')
        .map_or((rest, None), |(a, b)| (a, Some(b)));
    num.len() == 3
        && num.bytes().all(|b| b.is_ascii_digit())
        && sub.is_none_or(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

impl RatchetFile {
    /// Parse strict JSON (a repeated key refuses) and validate the layout.
    ///
    /// # Errors
    /// The parse position of malformed JSON, or the first layout violation.
    pub fn parse(text: &str) -> Result<RatchetFile, String> {
        let root = parse_json_strict(text).map_err(|e| format!("malformed JSON: {e}"))?;
        let o = root.as_object().ok_or("the root is not an object")?;
        if let Some(k) = o
            .keys()
            .find(|k| !matches!(k.as_str(), "schema" | "note" | "enums"))
        {
            return Err(format!("unknown top-level key `{k}`"));
        }
        match o.get("schema").and_then(JsonValue::as_str) {
            Some(SCHEMA) => {}
            other => return Err(format!("`schema` is {other:?}, not `{SCHEMA}`")),
        }
        if o.get("note").is_some_and(|n| n.as_str().is_none()) {
            return Err("`note` is not a string".to_owned());
        }
        let enums = o
            .get("enums")
            .and_then(JsonValue::as_object)
            .ok_or("`enums` is missing or not an object")?;
        let mut out = RatchetFile::default();
        for (id, v) in enums {
            let e = v
                .as_object()
                .ok_or_else(|| format!("enums.{id} is not an object"))?;
            const KEYS: [&str; 8] = [
                "crate",
                "type",
                "ceiling",
                "current",
                "ceiling_adr",
                "ceiling_source",
                "planned",
                "note",
            ];
            if let Some(k) = e.keys().find(|k| !KEYS.contains(&k.as_str())) {
                return Err(format!("enums.{id}: unknown key `{k}`"));
            }
            let text = |k: &str| -> Result<String, String> {
                e.get(k)
                    .and_then(JsonValue::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("enums.{id}.{k} is missing or not a non-empty string"))
            };
            let count = |k: &str| -> Result<u64, String> {
                e.get(k).and_then(JsonValue::as_u64).ok_or_else(|| {
                    format!("enums.{id}.{k} is missing or not a non-negative integer")
                })
            };
            if e.get("note").is_some_and(|n| n.as_str().is_none()) {
                return Err(format!("enums.{id}.note is not a string"));
            }
            let ceiling_adr = match e.get("ceiling_adr") {
                Some(JsonValue::Null) => None,
                Some(JsonValue::String(s)) if is_adr_id(s) => Some(s.clone()),
                Some(other) => {
                    return Err(format!(
                        "enums.{id}.ceiling_adr is {other:?}: write null or an id like `ADR-115`"
                    ));
                }
                None => {
                    return Err(format!(
                        "enums.{id}.ceiling_adr is missing (null or an ADR id)"
                    ));
                }
            };
            out.enums.insert(
                id.clone(),
                EnumEntry {
                    id: id.clone(),
                    krate: text("crate")?,
                    type_path: text("type")?,
                    ceiling: count("ceiling")?,
                    current: count("current")?,
                    ceiling_adr,
                    ceiling_source: text("ceiling_source")?,
                    planned: text("planned")?,
                },
            );
        }
        if out.enums.is_empty() {
            return Err("`enums` is empty".to_owned());
        }
        Ok(out)
    }
}

/// The ADR register: the ids of the plan's Appendix J rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AdrRegister {
    /// Registered ids (`ADR-115`).
    pub ids: BTreeSet<String>,
}

impl AdrRegister {
    /// Read the rows of the `## Appendix J` section: a table row whose first cell starts with an ADR id
    /// (`| ADR-004 (amended) | …` registers `ADR-004`).
    ///
    /// # Errors
    /// No `## Appendix J` heading, or no ADR row under it.
    pub fn parse(text: &str) -> Result<AdrRegister, String> {
        let mut inside = false;
        let mut seen = false;
        let mut ids = BTreeSet::new();
        for line in text.lines() {
            if line.starts_with("## ") {
                if inside {
                    break;
                }
                inside = line.starts_with(ADR_REGISTER_HEADING);
                seen |= inside;
                continue;
            }
            if !inside {
                continue;
            }
            let Some(cell) = line.trim_start().strip_prefix('|') else {
                continue;
            };
            let first = cell.split('|').next().unwrap_or("").trim();
            let id = first.split_whitespace().next().unwrap_or("");
            if is_adr_id(id) {
                ids.insert(id.to_owned());
            }
        }
        if !seen {
            return Err(format!("no `{ADR_REGISTER_HEADING}` heading"));
        }
        if ids.is_empty() {
            return Err(format!("no ADR row under `{ADR_REGISTER_HEADING}`"));
        }
        Ok(AdrRegister { ids })
    }

    /// True when `id` is a registered row id.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.ids.contains(id)
    }
}

/// What the tree shows for one enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observed {
    /// No package of that name anywhere in the repository: counts as 0 variants.
    CrateAbsent,
    /// The variant count from the owning crate's rustdoc JSON.
    Count(u64),
    /// The crate exists but the count could not be read; never counted as 0.
    Unreadable(String),
}

/// The base revision's ratchet file, as far as the ceiling rule needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base<'a> {
    /// The file did not exist at the base: every row is introduced.
    Absent,
    /// The base file.
    File(&'a RatchetFile),
    /// The base was not read (`--no-base`): the ceiling-change and row-removal rules do not run.
    NotRun,
}

/// How the ceiling rule judged a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CeilingRule {
    /// Same ceiling as the base.
    Unchanged,
    /// No base row: introduced in this change.
    Introduced,
    /// Changed, citing this registered ADR.
    ChangedWithAdr(String),
    /// Changed without an acceptable citation (a finding).
    Refused,
    /// The base was not read.
    NotRun,
}

impl CeilingRule {
    fn word(&self) -> String {
        match self {
            CeilingRule::Unchanged => "unchanged".to_owned(),
            CeilingRule::Introduced => "introduced (no base row)".to_owned(),
            CeilingRule::ChangedWithAdr(a) => format!("changed under {a}"),
            CeilingRule::Refused => "changed without a registered ADR (refused)".to_owned(),
            CeilingRule::NotRun => "not run (no base read)".to_owned(),
        }
    }
}

/// One row's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumVerdict {
    /// The row.
    pub entry: EnumEntry,
    /// What the tree showed.
    pub observed: Observed,
    /// The count the rules used (`None` when unreadable).
    pub count: Option<u64>,
    /// The ceiling rule's judgement.
    pub ceiling_rule: CeilingRule,
    /// The row's findings.
    pub findings: Vec<Finding>,
}

impl EnumVerdict {
    /// True when the row has no finding.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }
}

/// The whole verdict.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Verdict {
    /// One per candidate row, by id.
    pub rows: Vec<EnumVerdict>,
    /// Findings not tied to a candidate row (removed base rows).
    pub file_findings: Vec<Finding>,
}

impl Verdict {
    /// Every finding, sorted.
    #[must_use]
    pub fn findings(&self) -> Vec<Finding> {
        let mut out: Vec<Finding> = self
            .rows
            .iter()
            .flat_map(|r| r.findings.iter().cloned())
            .chain(self.file_findings.iter().cloned())
            .collect();
        out.sort();
        out
    }

    /// True when nothing was found.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.file_findings.is_empty() && self.rows.iter().all(EnumVerdict::is_ok)
    }
}

/// Apply the rules. `observed` is keyed by row id; a row with no observation is unreadable (fail closed).
#[must_use]
pub fn evaluate(
    file: &RatchetFile,
    base: Base<'_>,
    register: Result<&AdrRegister, &str>,
    observed: &BTreeMap<String, Observed>,
) -> Verdict {
    let mut v = Verdict::default();
    for e in file.enums.values() {
        let obs = observed
            .get(&e.id)
            .cloned()
            .unwrap_or_else(|| Observed::Unreadable("no observation was made".to_owned()));
        let mut findings = Vec::new();
        let count = match &obs {
            Observed::CrateAbsent => Some(0),
            Observed::Count(n) => Some(*n),
            Observed::Unreadable(why) => {
                findings.push(Finding {
                    rule: Rule::Unreadable,
                    subject: e.id.clone(),
                    detail: format!(
                        "crate `{}` exists but `{}`'s variants cannot be counted: {why}; the ratchet never \
                         counts an existing crate as 0 (BD-025.02)",
                        e.krate, e.type_path
                    ),
                });
                None
            }
        };
        if let Some(n) = count
            && n != e.current
        {
            let how = if obs == Observed::CrateAbsent {
                format!(
                    "crate `{}` does not exist, so `{}` counts 0",
                    e.krate, e.type_path
                )
            } else {
                format!("`{}::{}` has {n} variant(s)", e.krate, e.type_path)
            };
            findings.push(Finding {
                rule: Rule::Count,
                subject: e.id.clone(),
                detail: format!(
                    "{how}, but `current` is {} (ceiling {}): count {n}, current {}, ceiling {}; an enum grows only \
                     with its `current` edit in the same change, by the bead that adds the variant (INV-SUB-06)",
                    e.current, e.ceiling, e.current, e.ceiling
                ),
            });
        }
        if e.current > e.ceiling {
            findings.push(Finding {
                rule: Rule::Ceiling,
                subject: e.id.clone(),
                detail: format!(
                    "`current` {} exceeds `ceiling` {} (count {}): raising a ceiling is an ADR's, never a \
                     merge's (INV-SUB-06)",
                    e.current,
                    e.ceiling,
                    count.map_or_else(|| "unread".to_owned(), |n| n.to_string())
                ),
            });
        }
        let ceiling_rule = match base {
            Base::NotRun => CeilingRule::NotRun,
            Base::Absent => CeilingRule::Introduced,
            Base::File(b) => match b.enums.get(&e.id) {
                None => CeilingRule::Introduced,
                Some(be) if be.ceiling == e.ceiling => CeilingRule::Unchanged,
                Some(be) => {
                    let why = match (&e.ceiling_adr, register) {
                        (None, _) => Some("cites no ADR (`ceiling_adr` is null)".to_owned()),
                        (Some(a), _) if be.ceiling_adr.as_deref() == Some(a.as_str()) => {
                            Some(format!(
                                "cites {a}, the ADR the base row already cited: each ceiling change needs its own ADR"
                            ))
                        }
                        (Some(a), Err(reg)) => Some(format!(
                            "cites {a}, but the ADR register cannot be read ({reg}), so the change is refused"
                        )),
                        (Some(a), Ok(r)) if !r.contains(a) => Some(format!(
                            "cites {a}, which is not in the ADR register (Appendix J)"
                        )),
                        (Some(_), Ok(_)) => None,
                    };
                    match why {
                        None => {
                            CeilingRule::ChangedWithAdr(e.ceiling_adr.clone().unwrap_or_default())
                        }
                        Some(why) => {
                            findings.push(Finding {
                                rule: Rule::CeilingChange,
                                subject: e.id.clone(),
                                detail: format!(
                                    "ceiling {} → {} {why}; a ceiling changes only by ADR (INV-SUB-06)",
                                    be.ceiling, e.ceiling
                                ),
                            });
                            CeilingRule::Refused
                        }
                    }
                }
            },
        };
        v.rows.push(EnumVerdict {
            entry: e.clone(),
            observed: obs,
            count,
            ceiling_rule,
            findings,
        });
    }
    if let Base::File(b) = base {
        for id in b.enums.keys().filter(|id| !file.enums.contains_key(*id)) {
            v.file_findings.push(Finding {
                rule: Rule::RowRemoved,
                subject: id.clone(),
                detail: "the row exists at the base revision and is gone: removing a ratchet row unbounds the enum \
                         (INV-SUB-06; CGR-07)"
                    .to_owned(),
            });
        }
    }
    v
}

/// Count the variants of `type_path` (a name, or a `module::Name` suffix) among the crate's own items.
///
/// # Errors
/// The type is missing, ambiguous, not an enum, or has stripped variants.
pub fn count_variants(doc: &Doc, type_path: &str) -> Result<u64, String> {
    let segs: Vec<&str> = type_path.split("::").filter(|s| !s.is_empty()).collect();
    let Some(name) = segs.last() else {
        return Err("the type path is empty".to_owned());
    };
    let mut enums = Vec::new();
    let mut others = Vec::new();
    for (id, item) in doc.local_items() {
        if item.get("name").and_then(JsonValue::as_str) != Some(*name) {
            continue;
        }
        let Some((kind, payload)) = rustdoc::inner(item) else {
            continue;
        };
        if kind == "use" {
            continue;
        }
        let path = doc
            .type_ref(&id)
            .map(|r| r.path)
            .unwrap_or_else(|| vec![(*name).to_owned()]);
        if segs.len() > 1
            && !path.ends_with(&segs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
        {
            continue;
        }
        if kind == "enum" {
            enums.push((path.join("::"), payload.clone()));
        } else {
            others.push(format!("{} ({kind})", path.join("::")));
        }
    }
    match enums.len() {
        0 if others.is_empty() => Err(format!(
            "no enum `{type_path}` in crate `{}`",
            doc.crate_name
        )),
        0 => Err(format!(
            "`{type_path}` is not an enum: {}",
            others.join(", ")
        )),
        1 => {
            let (path, payload) = &enums[0];
            let o = payload
                .as_object()
                .ok_or_else(|| format!("`{path}`: rustdoc enum payload is not an object"))?;
            if matches!(o.get("has_stripped_variants"), Some(JsonValue::Bool(true))) {
                return Err(format!(
                    "`{path}` has stripped variants, so its count would be partial"
                ));
            }
            let variants = o
                .get("variants")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| format!("`{path}`: rustdoc enum payload has no `variants`"))?;
            u64::try_from(variants.len()).map_err(|e| e.to_string())
        }
        _ => Err(format!(
            "`{type_path}` is ambiguous: {}; name a `module::Name` suffix",
            enums
                .iter()
                .map(|(p, _)| p.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Where a package lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    /// A main-workspace member, with its manifest.
    Member(PathBuf),
    /// Manifests naming the package outside the main workspace.
    Outside(Vec<PathBuf>),
    /// Nowhere in the repository.
    Absent,
}

const SKIP_DIRS: [&str; 6] = [
    "target",
    "node_modules",
    "cache",
    "quarantine",
    "evidence",
    "annex",
];

fn package_name_of(manifest_text: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest_text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if in_package
            && let Some(rest) = t.strip_prefix("name")
            && let Some(v) = rest.trim_start().strip_prefix('=')
        {
            return Some(v.trim().trim_matches('"').to_owned());
        }
    }
    None
}

fn find_manifests(dir: &Path, name: &str, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        let file = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if file.starts_with('.') || SKIP_DIRS.contains(&file) {
                continue;
            }
            find_manifests(&p, name, depth + 1, out);
        } else if file == "Cargo.toml"
            && std::fs::read_to_string(&p)
                .ok()
                .and_then(|t| package_name_of(&t))
                .as_deref()
                == Some(name)
        {
            out.push(p);
        }
    }
}

/// Locate `package`: a main-workspace member, else any manifest under `root` naming it (hidden directories,
/// `target/` and the out-of-git stores skipped), else absent.
#[must_use]
pub fn locate(meta: &WorkspaceMetadata, root: &Path, package: &str) -> Location {
    if let Some(p) = meta
        .packages
        .iter()
        .find(|p| p.name == package && meta.workspace_members.contains(&p.id))
    {
        return Location::Member(PathBuf::from(&p.manifest_path));
    }
    let mut found = Vec::new();
    find_manifests(root, package, 0, &mut found);
    if found.is_empty() {
        Location::Absent
    } else {
        Location::Outside(found)
    }
}

/// Where the rustdoc documents come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocSource {
    /// Run `cargo rustdoc` into this target directory.
    Generate(PathBuf),
    /// Read `<dir>/<lib>.json`.
    Pregenerated(PathBuf),
}

/// Observe every row of `file` in the workspace at `root`: `(observations, rustdoc digests by row)`.
#[must_use]
pub fn observe(
    file: &RatchetFile,
    meta: &WorkspaceMetadata,
    root: &Path,
    docs: &DocSource,
) -> (BTreeMap<String, Observed>, BTreeMap<String, String>) {
    let mut obs = BTreeMap::new();
    let mut digests = BTreeMap::new();
    for e in file.enums.values() {
        let o = match locate(meta, root, &e.krate) {
            Location::Absent => Observed::CrateAbsent,
            Location::Outside(ps) => Observed::Unreadable(format!(
                "it is declared outside the main workspace ({}), where the ratchet cannot document it",
                ps.iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Location::Member(manifest) => {
                let text = match docs {
                    DocSource::Generate(t) => rustdoc::generate(root, &e.krate, &manifest, t),
                    DocSource::Pregenerated(d) => {
                        rustdoc::read_pregenerated(d, &e.krate, &manifest).map(|(t, _)| t)
                    }
                };
                match text.and_then(|t| {
                    digests.insert(e.id.clone(), digest(t.as_bytes()));
                    Doc::parse(&e.krate, &t)
                }) {
                    Ok(doc) => match count_variants(&doc, &e.type_path) {
                        Ok(n) => Observed::Count(n),
                        Err(why) => Observed::Unreadable(why),
                    },
                    Err(why) => Observed::Unreadable(format!("no usable rustdoc JSON: {why}")),
                }
            }
        };
        obs.insert(e.id.clone(), o);
    }
    (obs, digests)
}

fn outcome(ok: bool) -> &'static str {
    if ok { "PASS" } else { "FAIL" }
}

/// Inputs of a run, by name, as `b3:` digests.
#[derive(Debug, Clone, Default)]
pub struct RunInputs {
    /// The ratchet file.
    pub ratchet: String,
    /// The base file (empty-input digest when absent or not read).
    pub base: String,
    /// The ADR register.
    pub register: String,
    /// rustdoc JSON by row id.
    pub rustdoc: BTreeMap<String, String>,
}

/// One §56.0 line per row (`bead` BD-025.02, stage `ratchet/<row>/workspace`).
///
/// # Errors
/// A line the `check-log` reader refuses.
pub fn log_lines(v: &Verdict, inputs: &RunInputs, started: Instant) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for r in &v.rows {
        let mut line = RunLine::check(BEAD, format!("ratchet/{}/workspace", r.entry.id), started)
            .input(RATCHET_PATH, inputs.ratchet.clone())
            .input("base", inputs.base.clone())
            .input("adr_register", inputs.register.clone());
        if let Some(d) = inputs.rustdoc.get(&r.entry.id) {
            line = line.input("rustdoc_json", d.clone());
        }
        lines.push(
            line.outcome(outcome(r.is_ok()))
                .extra("enum_crate", jstr(&r.entry.krate))
                .extra("enum_type", jstr(&r.entry.type_path))
                .extra(
                    "count",
                    r.count.map_or_else(|| "null".to_owned(), |n| n.to_string()),
                )
                .extra("current", r.entry.current.to_string())
                .extra("ceiling", r.entry.ceiling.to_string())
                .extra(
                    "observed",
                    jstr(match &r.observed {
                        Observed::CrateAbsent => "crate absent (counts 0)",
                        Observed::Count(_) => "rustdoc JSON",
                        Observed::Unreadable(_) => "unreadable",
                    }),
                )
                .extra("ceiling_rule", jstr(&r.ceiling_rule.word()))
                .extra(
                    "findings",
                    format!(
                        "[{}]",
                        r.findings
                            .iter()
                            .map(|f| jstr(&f.to_string()))
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                )
                .render()?,
        );
    }
    Ok(lines)
}

/// The human summary.
#[must_use]
pub fn summary(v: &Verdict) -> String {
    let mut t = String::new();
    for r in &v.rows {
        let how = match &r.observed {
            Observed::CrateAbsent => format!("crate {} absent, counts 0", r.entry.krate),
            Observed::Count(n) => format!(
                "{}::{} has {n} variant(s)",
                r.entry.krate, r.entry.type_path
            ),
            Observed::Unreadable(_) => {
                format!("{}::{} unreadable", r.entry.krate, r.entry.type_path)
            }
        };
        let _ = writeln!(
            t,
            "{} {}: {how}; current {} ceiling {}; ceiling {}",
            outcome(r.is_ok()),
            r.entry.id,
            r.entry.current,
            r.entry.ceiling,
            r.ceiling_rule.word()
        );
    }
    for f in v.findings() {
        let _ = writeln!(t, "  {f}");
    }
    let _ = writeln!(t, "{NOT_CHECKED}");
    t
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The text of `path` at `rev`, `None` when that tree has no such path. A listed path git cannot read is an error,
/// never an absent base (fail closed).
///
/// # Errors
/// `rev` does not resolve, or git fails.
pub fn git_show(root: &Path, rev: &str, path: &str) -> Result<Option<String>, String> {
    let spec = format!("{rev}^{{commit}}");
    let commit = String::from_utf8_lossy(&git(root, &["rev-parse", "--verify", "--quiet", &spec])?)
        .trim()
        .to_owned();
    if commit.is_empty() {
        return Err(format!("`{rev}` does not resolve to a commit"));
    }
    let listing = git(root, &["ls-tree", "-z", "--name-only", &commit, "--", path])?;
    if !listing.split(|b| *b == 0).any(|r| r == path.as_bytes()) {
        return Ok(None);
    }
    let bytes = git(root, &["cat-file", "blob", &format!("{commit}:{path}")])?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| format!("{commit}:{path} is not UTF-8"))
}

enum BaseArg {
    Rev(String),
    File(PathBuf),
    None,
}

/// `cargo xtask check-ratchet`. Exit 0 pass, 1 findings, 2 usage or input error.
///
/// # Errors
/// A usage error, an unreadable input, or `cargo metadata` failing.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let (mut root, mut meta_p, mut ratchet_p, mut reg_p) = (None, None, None, None);
    let (mut rustdoc_dir, mut target_dir, mut log) = (None, None, None);
    let (mut base, mut json, mut i) = (BaseArg::Rev("HEAD".to_owned()), false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--no-base" => {
                base = BaseArg::None;
                i += 1;
            }
            "--base" => base = BaseArg::Rev(crate::next_arg(args, &mut i, "--base")?.to_owned()),
            "--base-file" => {
                base = BaseArg::File(PathBuf::from(crate::next_arg(args, &mut i, "--base-file")?));
            }
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            "--metadata" => meta_p = crate::next_path(args, &mut i, "--metadata")?,
            "--ratchet" => ratchet_p = crate::next_path(args, &mut i, "--ratchet")?,
            "--adr-register" => reg_p = crate::next_path(args, &mut i, "--adr-register")?,
            "--rustdoc-dir" => rustdoc_dir = crate::next_path(args, &mut i, "--rustdoc-dir")?,
            "--target-dir" => target_dir = crate::next_path(args, &mut i, "--target-dir")?,
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-ratchet`\n\n{CLI_USE}"
                ));
            }
        }
    }
    let meta = match &meta_p {
        Some(p) => {
            WorkspaceMetadata::parse_json(&crate::read_text(p)?).map_err(|e| e.to_string())?
        }
        None => crate::check_oracles::load_no_deps_metadata(root.as_deref())?,
    };
    let root = root.unwrap_or_else(|| PathBuf::from(&meta.workspace_root));
    let ratchet_p = ratchet_p.unwrap_or_else(|| root.join(RATCHET_PATH));
    let ratchet_text = crate::read_text(&ratchet_p)?;
    let mut inputs = RunInputs {
        ratchet: digest(ratchet_text.as_bytes()),
        base: digest(b""),
        register: digest(b""),
        rustdoc: BTreeMap::new(),
    };
    let file = match RatchetFile::parse(&ratchet_text) {
        Ok(f) => f,
        Err(e) => {
            let f = Finding {
                rule: Rule::Schema,
                subject: ratchet_p.display().to_string(),
                detail: e,
            };
            let text = format!("FAIL {}\n  {f}\n{NOT_CHECKED}\n", ratchet_p.display());
            if let Some(p) = &log {
                let line = RunLine::check(BEAD, "ratchet/file/schema", started)
                    .input(RATCHET_PATH, inputs.ratchet.clone())
                    .outcome("FAIL")
                    .extra("findings", format!("[{}]", jstr(&f.to_string())))
                    .render()?;
                write_log(p, &[line])?;
            }
            let json_line = format!("{{\"ok\":false,\"findings\":[{}]}}", jstr(&f.to_string()));
            return Ok(crate::emit(false, &text, &json_line, json, out, err));
        }
    };
    let base_text = match &base {
        BaseArg::None => None,
        BaseArg::File(p) => Some(Some(crate::read_text(p)?)),
        BaseArg::Rev(rev) => {
            crate::check_contracts::require_git_root(&root)?;
            Some(git_show(&root, rev, RATCHET_PATH)?)
        }
    };
    let base_file = match &base_text {
        Some(Some(t)) => {
            inputs.base = digest(t.as_bytes());
            Some(RatchetFile::parse(t).map_err(|e| format!("the base ratchet file: {e}"))?)
        }
        _ => None,
    };
    let base = match (&base_text, &base_file) {
        (None, _) => Base::NotRun,
        (Some(None), _) => Base::Absent,
        (Some(Some(_)), Some(f)) => Base::File(f),
        (Some(Some(_)), None) => unreachable!("a read base text is parsed above"),
    };
    let reg_p = reg_p.unwrap_or_else(|| root.join(ADR_REGISTER_PATH));
    let register = match crate::read_text(&reg_p) {
        Ok(t) => {
            inputs.register = digest(t.as_bytes());
            AdrRegister::parse(&t).map_err(|e| format!("{}: {e}", reg_p.display()))
        }
        Err(e) => Err(e),
    };
    let docs = match (rustdoc_dir, target_dir) {
        (Some(d), _) => DocSource::Pregenerated(d),
        (None, Some(t)) => DocSource::Generate(t),
        (None, None) => DocSource::Generate(
            std::env::var_os("CARGO_TARGET_DIR")
                .map_or_else(|| root.join("target"), PathBuf::from)
                .join("check-ratchet"),
        ),
    };
    let (observed, digests) = observe(&file, &meta, &root, &docs);
    inputs.rustdoc = digests;
    let v = evaluate(
        &file,
        base,
        register.as_ref().map_err(String::as_str),
        &observed,
    );
    if let Some(p) = &log {
        write_log(p, &log_lines(&v, &inputs, started)?)?;
    }
    let ok = v.is_ok();
    let json_line = format!(
        "{{\"ok\":{ok},\"rows\":{},\"findings\":[{}]}}",
        v.rows.len(),
        v.findings()
            .iter()
            .map(|f| jstr(&f.to_string()))
            .collect::<Vec<_>>()
            .join(",")
    );
    Ok(crate::emit(ok, &summary(&v), &json_line, json, out, err))
}

fn write_log(p: &Path, lines: &[String]) -> Result<(), String> {
    if let Some(par) = p.parent()
        && !par.as_os_str().is_empty()
    {
        std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
    }
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(p, body).map_err(|e| format!("write `{}`: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adr_ids_and_register_rows() {
        assert!(is_adr_id("ADR-115") && is_adr_id("ADR-016.9"));
        assert!(!is_adr_id("ADR-15") && !is_adr_id("ADR-016.") && !is_adr_id("adr-115"));
        let text = "# x\n| ADR-999 | outside |\n## Appendix J · Decision records\n\n| ADR | Decision |\n|---|---|\n\
                    | ADR-004 (amended) | a |\n| ADR-115 | b |\n## Appendix K\n| ADR-777 | after |\n";
        let r = AdrRegister::parse(text).expect("register");
        assert_eq!(
            r.ids.iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["ADR-004", "ADR-115"]
        );
        assert!(AdrRegister::parse("## Appendix K\n| ADR-001 | x |\n").is_err());
        assert!(AdrRegister::parse("## Appendix J\nno rows\n").is_err());
    }

    #[test]
    fn manifest_package_names() {
        assert_eq!(
            package_name_of("[lib]\nname = \"x\"\n[package]\nname = \"fchem-ir\"\n").as_deref(),
            Some("fchem-ir")
        );
        assert_eq!(package_name_of("[workspace]\nmembers = []\n"), None);
    }
}

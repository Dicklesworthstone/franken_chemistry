//! CGR-07, non-deletion and contract shrink (BD-060.03; plan §48.10 G-VV-CGR-07; D21; RISK-19's other half).
//!
//! Rows and gate ids are never deleted relative to the base (default `HEAD`), in every registry the tree carries, and no
//! `CONTRACT.md` is cut below 80 % unless the text moved. A mis-declared gate is corrected, never deleted; a replaced
//! claims row stays with `superseded_by` and passes.
//!
//! Coverage is explicit: the inventory `registries/non_deletion.toml` names each protected registry and the identity
//! extractor that reads it (a row's `path` may end in `/<prefix>*<suffix>` to cover every file of a directory, e.g. the
//! rekey tables). The protected set is the union, at the base and in the candidate, of every file under `registries/`,
//! `data/chemreg/`, `crates/<crate>/registers/` and `crates/<crate>/data/`, the four seeds ([`SEEDS`]: `fchem-claims.json`,
//! `fchem-gate-tolerances.toml`, `chem-v1.tsv` (at §48.5's `data/vv-corpus/chem/` and the earlier `data/corpus/`), and
//! `gates.txt`, which `build.rs` turns into `GateId`) and every path the inventory names.
//! A protected file without coverage, a coverage row removed while its registry existed at the base,
//! an unknown extractor, an extractor that cannot read the file, a declared producer that no longer reads it, and a
//! top-level table array the extractor does not key all fail closed. Keyed rows are counted (a repeated key is one
//! identity per row; `json-keys` reads strict JSON, where a repeated object key is unresolvable), and when a coverage
//! row's extractor changes, deletions are judged under the base's extractor as well as the candidate's, so a weaker
//! extractor cannot hide one.
//!
//! The lint allowlists ([`EXCEPTIONS`]) are the one kind of row that may leave: their lints refuse an entry that
//! excuses nothing, so an entry must go when its code is fixed. A removed entry passes only when its own lint, run on
//! the candidate, no longer finds what it excused ([`StillFound`]); otherwise it is a deletion like any other.
//!
//! Contract shrink reuses `check-contracts`' CGR-07 rules ([`crate::check_contracts::check_file_shrink`],
//! [`crate::check_contracts::check_section_shrinks`]) with a wider move set ([U] default of BD-060.03): a removed line
//! counts as moved when it appears verbatim in any other `CONTRACT.md`, contract part or `docs/**.md` of the candidate.
//!
//! The check runs over injected trees (path → text), so tests never call git; the CLI builds the base tree with
//! `git ls-tree`/`git show` locally (an rch worker has no `.git`).

use std::collections::{BTreeMap, BTreeSet};

use super::Finding;
use super::tol_file::{OcRecord, TolFile, parse_with_decimals};
use crate::check_chem_claims::model::Registry;
use crate::check_contracts::{check_file_shrink, check_section_shrinks};
use crate::json::parse_json_strict;
use crate::registry_toml::TomlValue;

/// Path → text at one revision.
pub type Tree = BTreeMap<String, String>;

/// The lint allowlists, whose entries retire with the code they excuse.
pub const EXCEPTIONS: [&str; 2] = [
    crate::check_status_fields::ALLOWLIST,
    crate::check_test_liveness::ALLOWLIST,
];

/// The row spec an allowlist must be keyed by for its entries to retire.
pub const EXCEPTION_KEY: &str = "allow:package+file+name";

/// The identity [`EXCEPTION_KEY`] gives an allowlist entry, and the finding it excuses.
#[must_use]
pub fn exception_id(package: &str, file: &str, name: &str) -> String {
    format!("allow:{package}::{file}::{name}")
}

/// For a path of [`EXCEPTIONS`], the [`exception_id`] of everything its lint finds in the candidate with no
/// allowlist applied. `None` or an error retires nothing.
pub type StillFound<'a> = &'a dyn Fn(&str) -> Option<Result<BTreeSet<String>, String>>;

/// The coverage inventory.
pub const INVENTORY: &str = "registries/non_deletion.toml";
/// The inventory's schema line.
pub const INVENTORY_SCHEMA: &str = "franken-chemistry-non-deletion-v1";
/// The four seed registries (BD-060.03 step 1); `gates.txt` is the source of the closed `GateId` enum. `chem-v1.tsv`
/// is listed at §48.5's `data/vv-corpus/chem/` and at the earlier `data/corpus/` (an absent seed is harmless).
pub const SEEDS: [&str; 5] = [
    "fchem-claims.json",
    "crates/fchem-vv/fchem-gate-tolerances.toml",
    "data/vv-corpus/chem/chem-v1.tsv",
    "data/corpus/chem-v1.tsv",
    "crates/fchem-vv/registers/gates.txt",
];

/// How a registry's row and gate identities are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Extractor {
    /// `fchem-claims.json`: row keys, and each row's battery gate ids.
    ClaimsRows,
    /// `fchem-gate-tolerances.toml`: entry keys and their history rows.
    ToleranceEntries,
    /// One statistical operating-characteristic registration, keyed as in the tolerance check.
    OcRecord,
    /// One id per non-comment line (first token): `gates.txt`, `planted_defects.txt`.
    IdLines,
    /// `vvreg:` ids in the first column of a TSV.
    TsvFirstColumn,
    /// Kind-tagged TSV records (`kind:col`): a line whose first column is `kind` is identified by column `col`.
    TsvKeys(Vec<String>),
    /// A TSV with a header line: every column name, and every row under its values in the listed columns.
    TsvHeader(Vec<String>),
    /// TOML table arrays keyed by one or more fields (`table:key`, `table:k1+k2`), string arrays at a dotted path
    /// (`a.b[]`) and the keys of the table at a dotted path (`a.b.*`).
    TomlRows(Vec<String>),
    /// A Markdown file's headings, and the first cell of every table row under its heading.
    MdOutline,
    /// The keys of JSON objects at dotted paths.
    JsonKeys(Vec<String>),
}

/// One inventory row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub path: String,
    pub extractor: Extractor,
    /// A file that consumes the registry (e.g. `build.rs` generating `GateId`); it must exist and keep naming the
    /// registry's file name.
    pub producer: Option<String>,
}

/// True for a path in the protected set's pattern part.
#[must_use]
pub fn is_protected(path: &str) -> bool {
    if SEEDS.contains(&path) || path.starts_with("registries/") || path.starts_with("data/chemreg/")
    {
        return true;
    }
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() >= 4 && parts[0] == "crates" && matches!(parts[2], "registers" | "data")
}

/// True when inventory path `pattern` covers `path`: equal, or a `dir/<prefix>*<suffix>` pattern over files directly in
/// `dir`.
#[must_use]
pub fn covers(pattern: &str, path: &str) -> bool {
    if pattern == path {
        return true;
    }
    let (Some((pd, pf)), Some((d, f))) = (pattern.rsplit_once('/'), path.rsplit_once('/')) else {
        return false;
    };
    let Some((pre, suf)) = pf.split_once('*') else {
        return false;
    };
    pd == d
        && !suf.contains('*')
        && f.len() >= pre.len() + suf.len()
        && f.starts_with(pre)
        && f.ends_with(suf)
}

fn coverage_for<'a>(inv: &'a BTreeMap<String, Coverage>, path: &str) -> Option<&'a Coverage> {
    inv.get(path).or_else(|| {
        inv.values()
            .find(|c| c.path.contains('*') && covers(&c.path, path))
    })
}

/// True for a `CONTRACT.md` or a `contracts/part-NN.md`.
#[must_use]
pub fn is_contract(path: &str) -> bool {
    if path == "CONTRACT.md" || path.ends_with("/CONTRACT.md") {
        return true;
    }
    path.rsplit_once("/contracts/").is_some_and(|(_, f)| {
        f.strip_prefix("part-")
            .and_then(|r| r.strip_suffix(".md"))
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// True for a file a removed contract line may have moved to.
#[must_use]
pub fn is_move_target(path: &str) -> bool {
    is_contract(path) || (path.starts_with("docs/") && path.ends_with(".md"))
}

fn str_field(t: &BTreeMap<String, TomlValue>, k: &str, at: &str) -> Result<String, String> {
    t.get(k)
        .and_then(TomlValue::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("{at}: `{k}` must be a non-empty string"))
}

/// Parse the coverage inventory.
pub fn parse_inventory(text: &str) -> Result<BTreeMap<String, Coverage>, String> {
    let root = parse_with_decimals(text)?;
    if root.get("schema").and_then(TomlValue::as_str) != Some(INVENTORY_SCHEMA) {
        return Err(format!("schema is not `{INVENTORY_SCHEMA}`"));
    }
    if let Some(k) = root
        .keys()
        .find(|k| !matches!(k.as_str(), "schema" | "registry"))
    {
        return Err(format!("unknown top-level key `{k}`"));
    }
    let rows = root
        .get("registry")
        .and_then(TomlValue::as_array)
        .ok_or("`[[registry]]` rows are missing")?;
    let mut out = BTreeMap::new();
    for (i, r) in rows.iter().enumerate() {
        let at = format!("registry[{i}]");
        let t = r
            .as_table()
            .ok_or_else(|| format!("{at} must be a table"))?;
        if let Some(k) = t
            .keys()
            .find(|k| !matches!(k.as_str(), "path" | "extractor" | "rows" | "producer"))
        {
            return Err(format!("{at}: unknown field `{k}`"));
        }
        let path = str_field(t, "path", &at)?;
        let specs = || -> Result<Vec<String>, String> {
            let a = t
                .get("rows")
                .and_then(TomlValue::as_array)
                .ok_or_else(|| format!("{at}: `rows` must list the keyed tables"))?;
            a.iter()
                .map(|v| {
                    v.as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .ok_or_else(|| format!("{at}: `rows` holds non-strings"))
                })
                .collect()
        };
        let extractor = match str_field(t, "extractor", &at)?.as_str() {
            "claims-rows" => Extractor::ClaimsRows,
            "tolerance-entries" => Extractor::ToleranceEntries,
            "oc-record" => Extractor::OcRecord,
            "id-lines" => Extractor::IdLines,
            "tsv-first-column" => Extractor::TsvFirstColumn,
            "tsv-keys" => Extractor::TsvKeys(specs()?),
            "tsv-header" => Extractor::TsvHeader(specs()?),
            "md-outline" => Extractor::MdOutline,
            "toml-rows" => Extractor::TomlRows(specs()?),
            "json-keys" => Extractor::JsonKeys(specs()?),
            other => return Err(format!("{at}: unknown extractor `{other}`")),
        };
        if !matches!(
            extractor,
            Extractor::TomlRows(_)
                | Extractor::JsonKeys(_)
                | Extractor::TsvKeys(_)
                | Extractor::TsvHeader(_)
        ) && t.contains_key("rows")
        {
            return Err(format!(
                "{at}: `rows` applies to toml-rows, tsv-keys, tsv-header and json-keys only"
            ));
        }
        let producer = t
            .get("producer")
            .map(|_| str_field(t, "producer", &at))
            .transpose()?;
        let cov = Coverage {
            path: path.clone(),
            extractor,
            producer,
        };
        if out.insert(path.clone(), cov).is_some() {
            return Err(format!("{at}: `{path}` is declared twice"));
        }
    }
    Ok(out)
}

/// The identities a registry holds, and the table arrays its extractor does not key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Extracted {
    pub ids: BTreeSet<String>,
    pub uncovered_tables: Vec<String>,
}

fn toml_path<'a>(root: &'a BTreeMap<String, TomlValue>, dotted: &str) -> Option<&'a TomlValue> {
    let mut parts = dotted.split('.');
    let mut cur = root.get(parts.next()?)?;
    for p in parts {
        cur = cur.as_table()?.get(p)?;
    }
    Some(cur)
}

/// Identities with their multiplicity: the first `id` is itself, its `n`-th repeat is `id #n`, so deleting one of
/// several rows that share a key (a rekey table's `added_axis` lines) still removes an identity.
#[derive(Default)]
struct Counted {
    seen: BTreeMap<String, usize>,
}

impl Counted {
    fn insert(&mut self, ids: &mut BTreeSet<String>, id: String) {
        let n = self.seen.entry(id.clone()).or_insert(0);
        *n += 1;
        if *n == 1 {
            ids.insert(id);
        } else {
            ids.insert(format!("{id} #{n}"));
        }
    }
}

/// Read a registry's identities. Keyed rows (`id-lines`, `tsv-first-column`, `tsv-keys`, `toml-rows`) are counted, so a
/// repeated key is one identity per row.
pub fn extract(ex: &Extractor, text: &str) -> Result<Extracted, String> {
    let mut out = Extracted::default();
    let mut counted = Counted::default();
    match ex {
        Extractor::ClaimsRows => {
            let reg = Registry::parse(text).map_err(|e| e.to_string())?;
            for r in &reg.rows {
                let k = r.key.to_string();
                for g in &r.gate_battery {
                    out.ids.insert(format!("row {k} battery {g}"));
                }
                out.ids.insert(format!("row {k}"));
            }
        }
        Extractor::OcRecord => {
            let record = OcRecord::parse(text)?;
            let gate = record.gate;
            if !gate.starts_with("G-")
                || gate.split('-').any(|part| {
                    part.is_empty()
                        || !part
                            .bytes()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                })
            {
                return Err(format!("invalid OC gate identifier `{gate}`"));
            }
            out.ids.insert(match record.arm {
                Some(arm) if arm.trim().is_empty() => return Err("empty OC arm".into()),
                Some(arm) => format!("{gate} arm {arm}"),
                None => gate,
            });
        }
        Extractor::ToleranceEntries => {
            let f = TolFile::parse(text)?;
            for (k, e) in &f.entries {
                out.ids.insert(format!("entry {k}"));
                for i in 0..e.history.len() {
                    out.ids.insert(format!("entry {k} history[{i}]"));
                }
            }
        }
        Extractor::IdLines => {
            for id in text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .filter_map(|l| l.split_whitespace().next())
            {
                counted.insert(&mut out.ids, id.to_owned());
            }
        }
        Extractor::TsvFirstColumn => {
            // `check-chem-claims`' corpus reader (`read_corpus`), row by row: a first-column `vvreg:` id, or a
            // kitchen-format row's `vvreg:<case_id>` (BD-059.07).
            for id in text
                .lines()
                .filter_map(crate::check_chem_claims::check::corpus_row_id)
            {
                counted.insert(&mut out.ids, id);
            }
        }
        Extractor::TsvKeys(specs) => {
            let mut cols = BTreeMap::new();
            for spec in specs {
                let (kind, col) = spec
                    .split_once(':')
                    .and_then(|(k, c)| Some((k, c.parse::<usize>().ok()?)))
                    .ok_or_else(|| format!("row spec `{spec}` is not kind:column"))?;
                cols.insert(kind, col);
            }
            let mut unkeyed = BTreeSet::new();
            for (n, line) in text.lines().enumerate() {
                if line.trim().is_empty() || line.starts_with('#') {
                    continue;
                }
                let f: Vec<&str> = line.split('\t').collect();
                match cols.get(f[0]) {
                    Some(&c) => {
                        let id = f.get(c).filter(|x| !x.is_empty()).ok_or_else(|| {
                            format!("line {}: `{}` has no column {c}", n + 1, f[0])
                        })?;
                        counted.insert(&mut out.ids, format!("{}:{id}", f[0]));
                    }
                    None => {
                        unkeyed.insert(f[0].to_owned());
                    }
                }
            }
            out.uncovered_tables.extend(unkeyed);
        }
        Extractor::TsvHeader(keys) => {
            let mut lines = text
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
            let (_, header) = lines.next().ok_or("no header line")?;
            let names: Vec<&str> = header.split('\t').collect();
            for (i, name) in names.iter().enumerate() {
                if name.trim().is_empty() || names[..i].contains(name) {
                    return Err(format!(
                        "column {i} of the header is empty or repeated: `{name}`"
                    ));
                }
                out.ids.insert(format!("column:{name}"));
            }
            let cols = keys
                .iter()
                .map(|k| {
                    names
                        .iter()
                        .position(|n| n == k)
                        .ok_or_else(|| format!("the header has no key column `{k}`"))
                })
                .collect::<Result<Vec<usize>, String>>()?;
            for (n, line) in lines {
                let cells: Vec<&str> = line.split('\t').collect();
                if cells.len() != names.len() {
                    return Err(format!(
                        "line {}: {} cells under {} columns",
                        n + 1,
                        cells.len(),
                        names.len()
                    ));
                }
                let id: Vec<&str> = cols.iter().map(|&c| cells[c].trim()).collect();
                if id.iter().any(|v| v.is_empty()) {
                    return Err(format!("line {}: an empty key cell", n + 1));
                }
                counted.insert(&mut out.ids, format!("row:{}", id.join("::")));
            }
        }
        Extractor::MdOutline => {
            let (mut fence, mut section, mut table_line) = (None, String::new(), 0);
            for line in text.lines() {
                let t = line.trim();
                let marker = ["```", "~~~"].into_iter().find(|m| t.starts_with(m));
                if fence.is_some() || marker.is_some() {
                    match fence {
                        None => fence = marker,
                        Some(open) if marker == Some(open) => fence = None,
                        Some(_) => {}
                    }
                    table_line = 0;
                    continue;
                }
                let title = t.trim_start_matches('#');
                if title.len() < t.len() && title.starts_with(' ') {
                    title.trim().clone_into(&mut section);
                    counted.insert(&mut out.ids, format!("heading:{section}"));
                }
                let Some(row) = t.strip_prefix('|') else {
                    table_line = 0;
                    continue;
                };
                table_line += 1;
                // The header and the delimiter line come first.
                if table_line > 2 {
                    let cell = row.split('|').next().unwrap_or("").trim();
                    counted.insert(&mut out.ids, format!("row:{section}:{cell}"));
                }
            }
            if fence.is_some() {
                return Err("an unclosed code fence".into());
            }
            if out.ids.is_empty() {
                return Err("no heading or table row".into());
            }
        }
        Extractor::TomlRows(specs) => {
            let root = parse_with_decimals(text)?;
            let mut keyed = BTreeSet::new();
            for spec in specs {
                if let Some(path) = spec.strip_suffix("[]") {
                    keyed.insert(path.split('.').next().unwrap_or(path).to_owned());
                    let Some(v) = toml_path(&root, path) else {
                        continue;
                    };
                    let a = v
                        .as_array()
                        .ok_or_else(|| format!("`{path}` is not an array"))?;
                    for s in a {
                        let s = s
                            .as_str()
                            .ok_or_else(|| format!("`{path}` holds a non-string"))?;
                        counted.insert(&mut out.ids, format!("{path}[]:{s}"));
                    }
                } else if let Some(path) = spec.strip_suffix(".*") {
                    let t = toml_path(&root, path)
                        .and_then(TomlValue::as_table)
                        .ok_or_else(|| format!("`{path}` is not a table"))?;
                    out.ids.extend(t.keys().map(|k| format!("{path}:{k}")));
                } else {
                    let (table, key) = spec.split_once(':').ok_or_else(|| {
                        format!("row spec `{spec}` is none of table:key, a.b[] and a.b.*")
                    })?;
                    keyed.insert(table.to_owned());
                    let Some(v) = root.get(table) else {
                        continue;
                    };
                    let a = v
                        .as_array()
                        .ok_or_else(|| format!("`{table}` is not a table array"))?;
                    for (i, row) in a.iter().enumerate() {
                        let id = key
                            .split('+')
                            .map(|k| {
                                row.as_table()
                                    .and_then(|t| t.get(k))
                                    .and_then(TomlValue::as_str)
                                    .ok_or_else(|| format!("{table}[{i}] has no string `{k}`"))
                            })
                            .collect::<Result<Vec<_>, String>>()?
                            .join("::");
                        counted.insert(&mut out.ids, format!("{table}:{id}"));
                    }
                }
            }
            for (k, v) in &root {
                let is_table_array = v
                    .as_array()
                    .is_some_and(|a| !a.is_empty() && a.iter().all(|x| x.as_table().is_some()));
                if is_table_array && !keyed.contains(k) {
                    out.uncovered_tables.push(k.clone());
                }
            }
        }
        Extractor::JsonKeys(paths) => {
            // Strict: a repeated object key is unresolvable, never collapsed to one identity (last-wins reading let a
            // candidate drop one occurrence unseen).
            let root = parse_json_strict(text).map_err(|e| e.to_string())?;
            for path in paths {
                let mut cur = &root;
                for p in path.split('.') {
                    cur = cur
                        .as_object()
                        .and_then(|o| o.get(p))
                        .ok_or_else(|| format!("`{path}` does not resolve"))?;
                }
                let o = cur
                    .as_object()
                    .ok_or_else(|| format!("`{path}` is not an object"))?;
                out.ids.extend(o.keys().map(|k| format!("{path}:{k}")));
            }
        }
    }
    Ok(out)
}

/// One registry's report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegistryReport {
    pub path: String,
    pub base_ids: Option<usize>,
    pub now_ids: Option<usize>,
    pub removed: Vec<String>,
    /// Allowlist entries that left with the code they excused (not deletions).
    pub retired: Vec<String>,
    pub findings: Vec<Finding>,
}

/// One contract's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractReport {
    pub path: String,
    pub base_bytes: usize,
    pub now_bytes: usize,
    pub findings: Vec<Finding>,
}

/// The verdict.
#[derive(Debug, Clone, Default)]
pub struct NdVerdict {
    pub registries: Vec<RegistryReport>,
    pub contracts: Vec<ContractReport>,
    pub inventory_findings: Vec<Finding>,
}

impl NdVerdict {
    /// Every finding.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.inventory_findings
            .iter()
            .chain(self.registries.iter().flat_map(|r| r.findings.iter()))
            .chain(self.contracts.iter().flat_map(|c| c.findings.iter()))
    }

    /// True when nothing failed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings().next().is_none()
    }

    /// True when some finding carries `rule`.
    #[must_use]
    pub fn has_rule(&self, rule: &str) -> bool {
        self.findings().any(|f| f.rule == rule)
    }

    /// The distinct rules that fired.
    #[must_use]
    pub fn rules(&self) -> BTreeSet<&'static str> {
        self.findings().map(|f| f.rule).collect()
    }
}

fn finding(rule: &'static str, subject: &str, detail: String) -> Finding {
    Finding {
        rule,
        subject: subject.to_owned(),
        detail,
    }
}

fn load_inventory(
    tree: &Tree,
    side: &str,
    out: &mut Vec<Finding>,
) -> Option<BTreeMap<String, Coverage>> {
    let text = tree.get(INVENTORY)?;
    match parse_inventory(text) {
        Ok(inv) => Some(inv),
        Err(e) => {
            out.push(finding(
                "cgr-07/inventory-malformed",
                INVENTORY,
                format!("{side}: {e}; every protected registry counts as uncovered"),
            ));
            None
        }
    }
}

/// One registry's declared coverage on each side, and whether the candidate removed the declaration.
struct DeclaredCoverage<'a> {
    now: Option<&'a Coverage>,
    base: Option<&'a Coverage>,
    removed: bool,
}

fn check_registry(
    p: &str,
    base: &Tree,
    now: &Tree,
    declared: &DeclaredCoverage<'_>,
    oc_paths: &mut BTreeMap<String, String>,
    still_found: StillFound<'_>,
) -> RegistryReport {
    let (now_cov, base_cov) = (declared.now, declared.base);
    let mut rep = RegistryReport {
        path: p.to_owned(),
        ..RegistryReport::default()
    };
    let out = &mut rep.findings;
    if base.contains_key(p) && !now.contains_key(p) {
        out.push(finding(
            "cgr-07/registry-removed",
            p,
            "the whole registry was removed; rows and gate ids are never deleted (D21)".to_owned(),
        ));
    }
    if now_cov.is_none() && !declared.removed {
        out.push(finding(
            "cgr-07/uncovered-registry",
            p,
            format!("a protected registry without declared coverage in {INVENTORY} (fail-closed)"),
        ));
    }
    let Some(cov) = now_cov.or(base_cov) else {
        return rep;
    };
    if let (Some(prod), Some(_), true) = (&cov.producer, now_cov, now.contains_key(p)) {
        let rel = p.rsplit_once('/').map_or(p, |(_, f)| f);
        if !now.get(prod).is_some_and(|t| t.contains(rel)) {
            out.push(finding(
                "cgr-07/producer-unresolved",
                p,
                format!("declared producer `{prod}` does not exist or no longer reads `{rel}`"),
            ));
        }
    }
    let mut read =
        |ex: &Extractor, side: &str, text: &str, out: &mut Vec<Finding>| match extract(ex, text) {
            Ok(x) => {
                if side == "candidate" && *ex == Extractor::OcRecord {
                    for id in &x.ids {
                        if let Some(first) = oc_paths.insert(id.clone(), p.to_owned()) {
                            out.push(finding(
                                "cgr-07/duplicate-oc",
                                p,
                                format!("`{id}` also registered at `{first}`"),
                            ));
                        }
                    }
                }
                Some(x)
            }
            Err(e) => {
                out.push(finding(
                    "cgr-07/unresolvable",
                    p,
                    format!("{side}: the declared extractor cannot read the registry: {e}"),
                ));
                None
            }
        };
    let before = base.get(p);
    let after = now.get(p);
    // A missing file still has a base identity, even if candidate coverage changed.
    let old = if after.is_none() {
        base_cov.unwrap_or(cov)
    } else {
        cov
    };
    let bx = before.and_then(|b| read(&old.extractor, "base", b, out));
    let nx = after.and_then(|n| read(&cov.extractor, "candidate", n, out));
    rep.base_ids = bx.as_ref().map(|x| x.ids.len());
    rep.now_ids = nx.as_ref().map(|x| x.ids.len());
    if let Some(x) = &nx {
        for t in &x.uncovered_tables {
            out.push(finding(
                "cgr-07/uncovered-table",
                p,
                format!("table array `{t}` has no keyed row spec in the inventory"),
            ));
        }
    }
    let mut removed = BTreeSet::new();
    match (bx, nx) {
        (Some(b), Some(n)) => removed.extend(b.ids.difference(&n.ids).cloned()),
        (Some(b), None) if after.is_none() => removed = b.ids,
        _ => {}
    }
    // Judge an extractor change under the original identity definition as well.
    if let (Some(b), Some(n), Some(bc)) = (before, after, base_cov)
        && bc.extractor != cov.extractor
    {
        let bx = read(&bc.extractor, "base (base coverage)", b, out);
        let nx = read(&bc.extractor, "candidate (base coverage)", n, out);
        if let (Some(bx), Some(nx)) = (bx, nx) {
            removed.extend(bx.ids.difference(&nx.ids).cloned());
        }
    }
    if after.is_some() && !removed.is_empty() && EXCEPTIONS.contains(&p) {
        let keyed =
            |c: &Coverage| c.extractor == Extractor::TomlRows(vec![EXCEPTION_KEY.to_owned()]);
        match still_found(p) {
            Some(Ok(found)) if keyed(cov) && base_cov.is_none_or(keyed) => {
                let (kept, gone): (BTreeSet<_>, BTreeSet<_>) =
                    removed.into_iter().partition(|id| found.contains(id));
                removed = kept;
                rep.retired = gone.into_iter().collect();
            }
            Some(Err(e)) => out.push(finding(
                "cgr-07/unresolvable",
                p,
                format!(
                    "entries were removed and the lint they excuse cannot judge the candidate: {e}"
                ),
            )),
            _ => {}
        }
    }
    rep.removed = removed.into_iter().collect();
    if after.is_some() || old.extractor == Extractor::OcRecord {
        for id in &rep.removed {
            out.push(finding(
                "cgr-07/id-deleted",
                p,
                format!("`{id}` was deleted; a mis-declared row or gate is corrected or superseded, never deleted (D21)"),
            ));
        }
    }
    rep
}

fn contract_owner(p: &str) -> &str {
    let dir = p
        .rsplit_once("/contracts/")
        .map_or_else(|| p.rsplit_once('/').map_or("", |(d, _)| d), |(d, _)| d);
    dir.rsplit('/').next().unwrap_or(dir)
}

/// Run CGR-07 over a base and a candidate tree, retiring no allowlist entry.
#[must_use]
pub fn check_non_deletion(base: &Tree, now: &Tree, base_label: &str) -> NdVerdict {
    check_non_deletion_with(base, now, base_label, &|_| None)
}

/// [`check_non_deletion`], with the lints' findings on the candidate for the allowlists.
#[must_use]
pub fn check_non_deletion_with(
    base: &Tree,
    now: &Tree,
    base_label: &str,
    still_found: StillFound<'_>,
) -> NdVerdict {
    let mut v = NdVerdict::default();
    let now_inv = load_inventory(now, "candidate", &mut v.inventory_findings).unwrap_or_default();
    let base_inv = load_inventory(base, "base", &mut v.inventory_findings).unwrap_or_default();
    let mut removed_cov = BTreeSet::new();
    for (k, c) in &base_inv {
        if now_inv.contains_key(k) {
            continue;
        }
        for p in base.keys().filter(|p| covers(&c.path, p)) {
            if coverage_for(&now_inv, p).is_none() {
                removed_cov.insert(p.clone());
                v.inventory_findings.push(finding(
                    "cgr-07/coverage-removed",
                    p,
                    format!("coverage `{k}` removed from the inventory while the registry exists at the base (fail-closed)"),
                ));
            }
        }
    }
    let globbed = |p: &str| {
        now_inv
            .values()
            .chain(base_inv.values())
            .any(|c| c.path.contains('*') && covers(&c.path, p))
    };
    let protected: BTreeSet<&String> = base
        .keys()
        .chain(now.keys())
        .filter(|p| is_protected(p) || globbed(p))
        .chain(
            now_inv
                .keys()
                .chain(base_inv.keys())
                .filter(|k| !k.contains('*')),
        )
        .collect();
    let mut oc_paths = BTreeMap::new();
    for p in protected {
        v.registries.push(check_registry(
            p,
            base,
            now,
            &DeclaredCoverage {
                now: coverage_for(&now_inv, p),
                base: coverage_for(&base_inv, p),
                removed: removed_cov.contains(p),
            },
            &mut oc_paths,
            still_found,
        ));
    }
    let targets: Vec<(&String, &String)> = now.iter().filter(|(k, _)| is_move_target(k)).collect();
    for (p, b) in base.iter().filter(|(k, _)| is_contract(k)) {
        let n = now.get(p).map(String::as_str);
        let others: Vec<&str> = targets
            .iter()
            .filter(|(k, _)| *k != p)
            .map(|(_, t)| t.as_str())
            .collect();
        let owner = contract_owner(p);
        let mut fs: Vec<Finding> = check_file_shrink(owner, p, b, n, &others, base_label)
            .into_iter()
            .map(|f| finding("cgr-07/contract-shrink", p, f.detail))
            .collect();
        if !p.contains("/contracts/") {
            fs.extend(
                check_section_shrinks(owner, p, b, n, &others, base_label)
                    .into_iter()
                    .map(|f| finding("cgr-07/contract-shrink", p, f.detail)),
            );
        }
        v.contracts.push(ContractReport {
            path: p.clone(),
            base_bytes: b.len(),
            now_bytes: n.map_or(0, str::len),
            findings: fs,
        });
    }
    v
}

//! `xtask check-slots`: the G-RUNG-09 slot-registry lint (BD-048.05; plan §12.4 INV-RUNG-01, §12.7, §50.2).
//!
//! "Every rung output type maps to a `SlotSpec`; every consumer id resolves." The lint reads the slot registry
//! (`crates/fchem-claim/data/slots.toml`, the file `fchem_claim::slot::SlotRegistry` loads at start) and the source of
//! every workspace member named `fchem-rung-*`, and reports:
//!
//! - `G-RUNG-09/orphan-output`: a rung output type (marked or returned at the boundary) that no `[[admission]]` maps
//!   to a registered `SlotSpec`: a rung built for a quantity no law reads (§12.7 failure mode 4);
//! - `G-RUNG-09/unmarked-output`: a type returned from a rung's output boundary that does not carry the rung-output
//!   marker (it would escape a marker-only scan);
//! - `G-RUNG-09/unresolved-consumer`: a slot whose consumer is not an entry of the registry's `[[law]]` catalogue, or
//!   whose catalogue law names a crate that does not resolve (an `fchem-*` crate that is not a workspace member, an
//!   `fs-*` crate whose version is not the root manifest's single pinned FrankenSim rev, or any other crate);
//! - `G-RUNG-09/dangling-admission`: an `[[admission]]` whose slot is not registered or whose provider is not a
//!   marked output type of a workspace rung crate;
//! - `G-RUNG-09/registry`: a registry file the lint cannot read.
//!
//! Discovery ([U] defaults, BD-048.05 cod_v2b #2): the marker is the line comment [`OUTPUT_MARKER`] before a
//! `pub struct` or `pub enum` (attributes and doc comments may sit between). The output boundary is every module-level
//! `pub fn` (written at column 0, with or without `const`, `async`, `unsafe` or `extern "<abi>"`) in a rung crate's
//! `src/` and every `pub fn register_slot*` at any depth; the return type is read after the generic parameters (whose
//! bounds may hold `Fn(..) -> ..`), peeled of `&`, `Result`, `Option`, `Vec`, `Box`, `Arc`, `Rc`, tuples and
//! `impl`/`dyn Iterator<Item = ..>` (trailing bounds dropped), and enumerated whether or not it is marked. `SlotClaim`
//! (the handoff type itself, §12.2) and `()` are not output types; any other returned type, a bare `f64` included,
//! must be a marked output type.
//!
//! Green does NOT prove: that a catalogue law exists in the FrankenSim source (the catalogue is declared data with its
//! source file named; for an `fs-*` law the lint checks the crate prefix and the pin, not that the crate or the item
//! exists; for an `fchem-*` law, that the crate is a workspace member); that a rung's value is right or admitted;
//! anything about rung crates outside the workspace. With no rung crate in the workspace (M0) only the registry's
//! consumer arm has cases.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::registry_toml::{TomlValue, parse_toml};

/// The slot registry, relative to the workspace root.
pub const REGISTRY_PATH: &str = "crates/fchem-claim/data/slots.toml";
/// The §12.3 conversion table, relative to the workspace root.
pub const CONVERSIONS_PATH: &str = "crates/fchem-claim/data/slot_conversions.toml";
/// Workspace members with this name prefix are rung crates.
pub const RUNG_CRATE_PREFIX: &str = "fchem-rung-";
/// The rung-output marker: a line comment before the type's `pub struct` or `pub enum`.
pub const OUTPUT_MARKER: &str = "// fchem:rung-output";
/// Types a rung boundary may return that are not output types: the handoff record itself.
pub const HANDOFF_TYPES: &[&str] = &["SlotClaim"];
const USAGE: &str = "Usage: cargo xtask check-slots [--workspace-root PATH] [--registry PATH] [--json] [-h|--help]\n";

/// The lint's finding kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SlotRule {
    OrphanOutput,
    UnmarkedOutput,
    UnresolvedConsumer,
    DanglingAdmission,
    /// `G-RUNG-09/missing-semantics` (BD-350.01): a `SlotSpec` lacks valid `SlotSemantics`.
    MissingSemantics,
    /// `G-RUNG-09/incompatible-admission` (BD-350.03): a provider's offered semantics differs from its
    /// slot's semantics without a registered §12.3 conversion.
    IncompatibleAdmission,
    Registry,
}

impl SlotRule {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::OrphanOutput => "G-RUNG-09/orphan-output",
            Self::UnmarkedOutput => "G-RUNG-09/unmarked-output",
            Self::UnresolvedConsumer => "G-RUNG-09/unresolved-consumer",
            Self::DanglingAdmission => "G-RUNG-09/dangling-admission",
            Self::MissingSemantics => "G-RUNG-09/missing-semantics",
            Self::IncompatibleAdmission => "G-RUNG-09/incompatible-admission",
            Self::Registry => "G-RUNG-09/registry",
        }
    }
}

/// One finding: the rule, what it is about (`<crate>::<Type>` or a slot id) and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SlotFinding {
    pub rule: SlotRule,
    pub subject: String,
    pub detail: String,
}

/// One rung crate's output boundary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RungCrate {
    pub name: String,
    /// Types carrying the rung-output marker, with where they are declared.
    pub marked: BTreeMap<String, String>,
    /// Types returned from the output boundary, with the first function that returns each.
    pub boundary: BTreeMap<String, String>,
}

/// A consumer-law catalogue entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Law {
    pub id: String,
    pub version: String,
    pub unit_semantics: String,
}

/// The slot fields the lint reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub slot: String,
    pub consumer: Law,
    /// Mandatory `SlotSemantics` text (BD-350.01; INV-RUNG-50). `None` fails `G-RUNG-09/missing-semantics`.
    pub semantics: Option<String>,
}

/// A provider's admission record: which rung output fills which slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admission {
    pub slot: String,
    pub rung: String,
    pub output: String,
    /// Optional provider-side `SlotSemantics` checked against the target slot's semantics (BD-350.03).
    pub offered_semantics: Option<String>,
    /// Optional registered §12.3 conversion id bridging `offered_semantics` → `slot.semantics`.
    pub conversion: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    pub laws: Vec<Law>,
    pub slots: Vec<Slot>,
    pub admissions: Vec<Admission>,
    /// Registered §12.3 conversion ids loaded from `slot_conversions.toml` (when present).
    pub conversion_ids: BTreeSet<String>,
}

/// What the lint knows about the workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Workspace {
    /// Member package names.
    pub members: BTreeSet<String>,
    /// Distinct FrankenSim git revs pinned in the root manifest.
    pub frankensim_revs: BTreeSet<String>,
    pub rungs: Vec<RungCrate>,
}

fn table_str(table: &BTreeMap<String, TomlValue>, key: &str, what: &str) -> Result<String, String> {
    table
        .get(key)
        .and_then(TomlValue::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("a [[{what}]] entry has no string `{key}`"))
}

fn tables<'a>(
    doc: &'a BTreeMap<String, TomlValue>,
    name: &str,
) -> Result<Vec<&'a BTreeMap<String, TomlValue>>, String> {
    match doc.get(name) {
        None => Ok(Vec::new()),
        Some(value) => value
            .as_array()
            .ok_or_else(|| format!("`{name}` is not an array of tables"))?
            .iter()
            .map(|t| {
                t.as_table()
                    .ok_or_else(|| format!("a `{name}` entry is not a table"))
            })
            .collect(),
    }
}

/// Read the registry fields the lint needs.
pub fn parse_registry(text: &str) -> Result<Registry, String> {
    let doc = parse_toml(text).map_err(|e| format!("line {}: {}", e.line, e.message))?;
    let mut registry = Registry::default();
    for t in tables(&doc, "law")? {
        registry.laws.push(Law {
            id: table_str(t, "id", "law")?,
            version: table_str(t, "version", "law")?,
            unit_semantics: table_str(t, "unit_semantics", "law")?,
        });
    }
    for t in tables(&doc, "slot")? {
        let semantics = t
            .get("semantics")
            .map(|v| v.as_str().unwrap_or_default().to_owned());
        registry.slots.push(Slot {
            slot: table_str(t, "slot", "slot")?,
            consumer: Law {
                id: table_str(t, "consumer", "slot")?,
                version: table_str(t, "consumer_version", "slot")?,
                unit_semantics: table_str(t, "consumer_unit_semantics", "slot")?,
            },
            semantics,
        });
    }
    for t in tables(&doc, "admission")? {
        let offered_semantics = t
            .get("offered_semantics")
            .and_then(TomlValue::as_str)
            .map(str::to_owned);
        let conversion = t
            .get("conversion")
            .and_then(TomlValue::as_str)
            .map(str::to_owned);
        registry.admissions.push(Admission {
            slot: table_str(t, "slot", "admission")?,
            rung: table_str(t, "rung", "admission")?,
            output: table_str(t, "output", "admission")?,
            offered_semantics,
            conversion,
        });
    }
    Ok(registry)
}

/// Parse conversion row ids from `slot_conversions.toml`.
pub fn parse_conversion_ids(text: &str) -> Result<BTreeSet<String>, String> {
    let doc = parse_toml(text).map_err(|e| format!("line {}: {}", e.line, e.message))?;
    let mut ids = BTreeSet::new();
    for t in tables(&doc, "conversion")? {
        ids.insert(table_str(t, "id", "conversion")?);
    }
    Ok(ids)
}

fn balanced_parens(text: &str) -> bool {
    let mut depth = 0i32;
    for ch in text.chars() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

/// Split a top-level comma-separated key=value field list (respecting nested parentheses).
fn split_top_level_fields(inner: &str) -> Result<Vec<(&str, &str)>, String> {
    let mut fields = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (idx, ch) in inner.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("unbalanced closing parenthesis".to_owned());
                }
            }
            ',' if depth == 0 => {
                let seg = &inner[start..idx];
                let Some((k, v)) = seg.split_once('=') else {
                    return Err(format!("malformed field `{seg}` (expected key=value)"));
                };
                fields.push((k, v));
                start = idx + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err("unbalanced opening parenthesis".to_owned());
    }
    let seg = &inner[start..];
    let Some((k, v)) = seg.split_once('=') else {
        return Err(format!("malformed field `{seg}` (expected key=value)"));
    };
    fields.push((k, v));
    Ok(fields)
}

fn is_valid_label(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
}

fn is_valid_finite_f64(s: &str) -> bool {
    s.parse::<f64>().is_ok_and(f64::is_finite)
}

fn is_valid_pos_f64(s: &str) -> bool {
    s.parse::<f64>().is_ok_and(|v| v.is_finite() && v > 0.0)
}

fn is_valid_prestate(v: &str) -> bool {
    if v == "none" {
        return true;
    }
    let Some(inner) = v.strip_prefix("prestate(").and_then(|r| r.strip_suffix(')')) else {
        return false;
    };
    let Ok(fields) = split_top_level_fields(inner) else {
        return false;
    };
    fields.len() == 3
        && fields[0].0 == "predeformation"
        && is_valid_label(fields[0].1)
        && fields[1].0 == "prestress"
        && is_valid_label(fields[1].1)
        && fields[2].0 == "constraint"
        && is_valid_label(fields[2].1)
}

fn is_valid_response_limit(v: &str) -> bool {
    if matches!(v, "equilibrium" | "instantaneous") {
        return true;
    }
    if let Some(inner) = v.strip_prefix("plateau(").and_then(|r| r.strip_suffix(')')) {
        let Ok(fields) = split_top_level_fields(inner) else {
            return false;
        };
        if fields.len() != 2 || fields[0].0 != "omega" || fields[1].0 != "temperature_k" {
            return false;
        }
        let Some((lo, hi)) = fields[0].1.split_once("..") else {
            return false;
        };
        let (Ok(lo_v), Ok(hi_v)) = (lo.parse::<f64>(), hi.parse::<f64>()) else {
            return false;
        };
        return lo_v.is_finite()
            && hi_v.is_finite()
            && lo_v > 0.0
            && lo_v <= hi_v
            && is_valid_pos_f64(fields[1].1);
    }
    if let Some(inner) = v
        .strip_prefix("at-frequency(")
        .and_then(|r| r.strip_suffix(')'))
    {
        return inner
            .strip_prefix("omega=")
            .is_some_and(is_valid_pos_f64);
    }
    if let Some(inner) = v.strip_prefix("at-time(").and_then(|r| r.strip_suffix(')')) {
        return inner.strip_prefix("t_s=").is_some_and(is_valid_pos_f64);
    }
    false
}

#[derive(Clone, Copy)]
struct ParsedMechanical<'a> {
    measure: &'a str,
    mode: &'a str,
    volume_basis: &'a str,
    prestate: &'a str,
    limit: &'a str,
    contribution: &'a str,
}

fn parse_mechanical_fields(s: &str) -> Result<ParsedMechanical<'_>, String> {
    let Some(inner) = s.strip_prefix("mechanical(").and_then(|r| r.strip_suffix(')')) else {
        return Err("not a mechanical(...) record".to_owned());
    };
    let fields = split_top_level_fields(inner)?;
    if fields.len() != 6
        || fields[0].0 != "measure"
        || fields[1].0 != "mode"
        || fields[2].0 != "volume_basis"
        || fields[3].0 != "prestate"
        || fields[4].0 != "limit"
        || fields[5].0 != "contribution"
    {
        return Err(format!(
            "mechanical SlotSemantics {s:?} must declare fields (measure, mode, volume_basis, prestate, limit, contribution) in canonical order"
        ));
    }
    let parsed = ParsedMechanical {
        measure: fields[0].1,
        mode: fields[1].1,
        volume_basis: fields[2].1,
        prestate: fields[3].1,
        limit: fields[4].1,
        contribution: fields[5].1,
    };
    if !matches!(
        parsed.measure,
        "shear" | "young" | "bulk" | "uniaxial" | "biaxial"
    ) {
        return Err(format!("unknown mechanical measure {:?}", parsed.measure));
    }
    if !matches!(
        parsed.mode,
        "shear" | "tension" | "compression" | "torsion" | "flexure"
    ) {
        return Err(format!("unknown mechanical mode {:?}", parsed.mode));
    }
    if !matches!(parsed.volume_basis, "reference" | "current") {
        return Err(format!("unknown volume_basis {:?}", parsed.volume_basis));
    }
    if !is_valid_prestate(parsed.prestate) {
        return Err(format!("invalid mechanical prestate {:?}", parsed.prestate));
    }
    if !is_valid_response_limit(parsed.limit) {
        return Err(format!("invalid mechanical limit {:?}", parsed.limit));
    }
    if !matches!(parsed.contribution, "permanent" | "temporary" | "total") {
        return Err(format!("unknown contribution {:?}", parsed.contribution));
    }
    Ok(parsed)
}

#[derive(Clone, Copy)]
struct ParsedDiffusion<'a> {
    kind: &'a str,
    frame: &'a str,
    basis: &'a str,
    dependence: &'a str,
}

fn parse_diffusion_fields(s: &str) -> Result<ParsedDiffusion<'_>, String> {
    let Some(inner) = s.strip_prefix("diffusion(").and_then(|r| r.strip_suffix(')')) else {
        return Err("not a diffusion(...) record".to_owned());
    };
    let fields = split_top_level_fields(inner)?;
    if fields.len() != 4
        || fields[0].0 != "kind"
        || fields[1].0 != "frame"
        || fields[2].0 != "basis"
        || fields[3].0 != "dependence"
    {
        return Err(format!(
            "diffusion SlotSemantics {s:?} must declare fields (kind, frame, basis, dependence) in canonical order"
        ));
    }
    let parsed = ParsedDiffusion {
        kind: fields[0].1,
        frame: fields[1].1,
        basis: fields[2].1,
        dependence: fields[3].1,
    };
    if !matches!(
        parsed.kind,
        "self-tracer" | "maxwell-stefan" | "onsager" | "fick-mutual"
    ) {
        return Err(format!("unknown diffusion kind {:?}", parsed.kind));
    }
    if !matches!(parsed.frame, "volume" | "mass" | "molar" | "polymer") {
        return Err(format!("unknown diffusion frame {:?}", parsed.frame));
    }
    if !matches!(
        parsed.basis,
        "mass-per-current-volume"
            | "mass-fraction"
            | "volume-fraction"
            | "moles-per-current-volume"
    ) {
        return Err(format!("unknown diffusion basis {:?}", parsed.basis));
    }
    let axes: Vec<&str> = parsed.dependence.split('|').collect();
    if axes.iter().any(|a| !is_valid_label(a)) {
        return Err(format!("invalid diffusion dependence axis in {:?}", parsed.dependence));
    }
    let axis_set: BTreeSet<&str> = axes.iter().copied().collect();
    for axis in ["T", "c", "state"] {
        if !axis_set.contains(axis) {
            return Err(format!(
                "diffusion SlotSemantics {s:?} must depend on T, c and state (missing `{axis}`)"
            ));
        }
    }
    Ok(parsed)
}

#[derive(Clone, Copy)]
struct ParsedSource<'a> {
    inventory: &'a str,
}

fn parse_source_fields(s: &str) -> Result<ParsedSource<'_>, String> {
    let Some(inner) = s.strip_prefix("source(").and_then(|r| r.strip_suffix(')')) else {
        return Err("not a source(...) record".to_owned());
    };
    let fields = split_top_level_fields(inner)?;
    if fields.len() != 2 || fields[0].0 != "inventory" || fields[1].0 != "sol_total" {
        return Err(format!(
            "source SlotSemantics {s:?} must declare (inventory, sol_total) in canonical order"
        ));
    }
    let inv = fields[0].1;
    let Some(hex) = inv.strip_prefix("fchem:mobile-species-inventory:") else {
        return Err(format!(
            "source SlotSemantics {s:?} must declare a mobile-species inventory (§12.2, S04)"
        ));
    };
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err(format!(
            "source SlotSemantics inventory id {inv:?} must carry a 64-hex BLAKE3 digest"
        ));
    }
    let sol = fields[1].1;
    if sol != "none" {
        let Some((lo, hi)) = sol.split_once("..") else {
            return Err(format!("source sol_total {sol:?} must be `none` or `lo..hi`"));
        };
        if !is_valid_finite_f64(lo) || !is_valid_finite_f64(hi) {
            return Err(format!("source sol_total {sol:?} bounds must be finite numbers"));
        }
        let (lo_v, hi_v) = (lo.parse::<f64>().unwrap(), hi.parse::<f64>().unwrap());
        if lo_v < 0.0 || hi_v > 1.0 || lo_v > hi_v {
            return Err(format!(
                "source sol_total {sol:?} must satisfy 0 <= lo <= hi <= 1"
            ));
        }
    }
    Ok(ParsedSource { inventory: inv })
}

/// Validate that `text` is a non-empty, well-formed §12.2 `SlotSemantics` string matching `SlotSemantics::parse_text`.
#[must_use]
pub fn validate_semantics_text(text: Option<&str>) -> Option<String> {
    let Some(raw) = text else {
        return Some(
            "SlotSpec carries no `semantics` field (every SlotSpec must carry SlotSemantics: \
             mechanical, diffusion, source, tensor or scalar; INV-RUNG-50)"
                .to_owned(),
        );
    };
    let s = raw.trim();
    if s.is_empty() || s != raw {
        return Some(format!(
            "SlotSpec `semantics` is blank or uncanonical: {raw:?} (INV-RUNG-50)"
        ));
    }
    if s == "scalar" {
        return None;
    }
    if !balanced_parens(s) || !s.ends_with(')') {
        return Some(format!(
            "SlotSpec `semantics` {s:?} is malformed (unbalanced or missing delimiters)"
        ));
    }
    if s.starts_with("mechanical(") {
        return parse_mechanical_fields(s).err();
    }
    if s.starts_with("diffusion(") {
        return parse_diffusion_fields(s).err();
    }
    if s.starts_with("source(") {
        return parse_source_fields(s).err();
    }
    if let Some(inner) = s.strip_prefix("tensor(").and_then(|r| r.strip_suffix(')')) {
        let fields = match split_top_level_fields(inner) {
            Ok(f) => f,
            Err(e) => return Some(format!("tensor SlotSemantics {s:?}: {e}")),
        };
        if fields.len() != 4
            || fields[0].0 != "order"
            || fields[1].0 != "frame"
            || fields[2].0 != "symmetry"
            || fields[3].0 != "component"
        {
            return Some(format!(
                "tensor SlotSemantics {s:?} must declare (order, frame, symmetry, component) in canonical order"
            ));
        }
        if !matches!(fields[0].1, "second" | "fourth") {
            return Some(format!("unknown tensor order {:?}", fields[0].1));
        }
        if !is_valid_label(fields[1].1) {
            return Some(format!("tensor frame {:?} must be a non-empty valid label", fields[1].1));
        }
        let sym_ok = matches!(fields[2].1, "isotropic" | "orthotropic")
            || matches!(
                fields[2].1,
                "transversely-isotropic(axis=e1)"
                    | "transversely-isotropic(axis=e2)"
                    | "transversely-isotropic(axis=e3)"
            );
        if !sym_ok {
            return Some(format!("unknown tensor symmetry {:?}", fields[2].1));
        }
        let comp = fields[3].1;
        if comp.starts_with("tensor(") {
            return Some(
                "tensor SlotSemantics component cannot itself be a tensor (§12.2, S13)".to_owned(),
            );
        }
        return validate_semantics_text(Some(comp));
    }
    Some(format!(
        "unknown SlotSemantics variant in {s:?} (expected scalar, mechanical, diffusion, source or tensor)"
    ))
}

fn registered_conversion_applies(
    offered: &str,
    target: &str,
    conversion: Option<&str>,
    registered_ids: &BTreeSet<String>,
) -> bool {
    let Some(id) = conversion else {
        return false;
    };
    // Fail-closed: if `slot_conversions.toml` is missing/empty or does not register `id`, refuse.
    if !registered_ids.contains(id) {
        return false;
    }
    match id {
        "shear-to-young-elastic" => {
            let (Ok(f), Ok(t)) = (parse_mechanical_fields(offered), parse_mechanical_fields(target))
            else {
                return false;
            };
            f.measure == "shear"
                && t.measure == "young"
                && f.limit == "equilibrium"
                && t.limit == "equilibrium"
                && f.prestate == "none"
                && t.prestate == "none"
                && f.volume_basis == t.volume_basis
                && f.contribution == t.contribution
        }
        "viscoelastic-shear-bulk-to-young" => {
            let (Ok(f), Ok(t)) = (parse_mechanical_fields(offered), parse_mechanical_fields(target))
            else {
                return false;
            };
            f.measure == "shear"
                && t.measure == "young"
                && f.limit.starts_with("at-frequency(")
                && f.limit == t.limit
                && f.prestate == "none"
                && t.prestate == "none"
                && f.volume_basis == t.volume_basis
                && f.contribution == t.contribution
        }
        "plateau-to-equilibrium" => {
            let (Ok(f), Ok(t)) = (parse_mechanical_fields(offered), parse_mechanical_fields(target))
            else {
                return false;
            };
            f.measure == "shear"
                && t.measure == "shear"
                && f.limit.starts_with("plateau(")
                && t.limit == "equilibrium"
                && t.contribution == "permanent"
                && f.prestate == "none"
                && t.prestate == "none"
                && f.mode == t.mode
                && f.volume_basis == t.volume_basis
        }
        "volume-basis-stress" => {
            let (Ok(f), Ok(t)) = (parse_mechanical_fields(offered), parse_mechanical_fields(target))
            else {
                return false;
            };
            f.volume_basis != t.volume_basis
                && f.prestate == "none"
                && t.prestate == "none"
                && f.measure == t.measure
                && f.mode == t.mode
                && f.limit == t.limit
                && f.contribution == t.contribution
        }
        "volume-basis-tangent-modulus" => {
            let (Ok(f), Ok(t)) = (parse_mechanical_fields(offered), parse_mechanical_fields(target))
            else {
                return false;
            };
            f.volume_basis == "reference"
                && t.volume_basis == "current"
                && (f.prestate != "none" || t.prestate != "none")
                && f.measure == t.measure
                && f.mode == t.mode
                && f.limit == t.limit
                && f.contribution == t.contribution
        }
        "self-to-fick-dilute" | "self-to-fick-finite-loading" => {
            let (Ok(f), Ok(t)) = (parse_diffusion_fields(offered), parse_diffusion_fields(target))
            else {
                return false;
            };
            f.kind == "self-tracer"
                && t.kind == "fick-mutual"
                && f.frame == t.frame
                && f.basis == t.basis
                && f.dependence == t.dependence
        }
        "flux-frame-change" => {
            let (Ok(f), Ok(t)) = (parse_diffusion_fields(offered), parse_diffusion_fields(target))
            else {
                return false;
            };
            f.frame != t.frame
                && f.kind == t.kind
                && f.basis == t.basis
                && f.dependence == t.dependence
        }
        "inventory-to-source-flux" => {
            let (Ok(f), Ok(t)) = (parse_source_fields(offered), parse_source_fields(target)) else {
                return false;
            };
            f.inventory == t.inventory
        }
        _ => false,
    }
}

/// The quoted strings of `text`, in order.
fn quoted(text: &str) -> Vec<String> {
    text.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The root manifest's `[workspace] members` and its FrankenSim git revs (line-based: the lint reads only these).
pub fn parse_root_manifest(text: &str) -> (Vec<String>, BTreeSet<String>) {
    let mut members = Vec::new();
    let mut in_members = false;
    let mut revs = BTreeSet::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.starts_with("members") && line.contains('[') {
            in_members = !line.contains(']');
            members.extend(quoted(line.split_once('[').map_or("", |(_, r)| r)));
            continue;
        }
        if in_members {
            if line.contains(']') {
                in_members = false;
            }
            members.extend(quoted(line));
            continue;
        }
        let after_url = line
            .split_once("/frankensim\"")
            .or_else(|| line.split_once("/frankensim.git\""))
            .map(|(_, rest)| rest);
        if let Some(rest) = after_url
            && let Some((_, rev)) = rest.split_once("rev")
            && let Some(rev) = quoted(rev).into_iter().next()
        {
            revs.insert(rev);
        }
    }
    (members, revs)
}

/// The `[package] name` of a member manifest.
pub fn package_name(text: &str) -> Option<String> {
    let mut in_package = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if in_package
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "name"
        {
            return quoted(value).into_iter().next();
        }
    }
    None
}

/// Split `text` at top-level commas (outside `<>`, `()` and `[]`).
fn split_top(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut parts) = (0i32, 0usize, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}

/// The leading generic argument of `text`: up to the first `,` or `>` outside nested `<>`, `()` and `[]`.
fn leading_generic_arg(text: &str) -> &str {
    let mut depth = 0i32;
    for (i, c) in text.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            ',' | '>' if depth == 0 => return text[..i].trim(),
            '>' | ')' | ']' => depth -= 1,
            _ => {}
        }
    }
    text.trim()
}

/// The type bound to an `Item` associated type in `text` (`Item = X`, with `Item` a whole word), trimmed; `None` when
/// there is no such binding. A type name holding `Item` (`LineItem`, `ItemSource`) is not the binding.
fn item_binding(text: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(at) = text[from..].find("Item") {
        let end = from + at + "Item".len();
        let whole = !text[..from + at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        if whole && let Some(ty) = text[end..].trim_start().strip_prefix('=') {
            return Some(ty.trim());
        }
        from = end;
    }
    None
}

const WRAPPERS: &[&str] = &["Result", "Option", "Vec", "Box", "Arc", "Rc"];

/// The leaf type names a return type text names, peeled of references and wrappers.
#[must_use]
pub fn peel_return_type(text: &str) -> Vec<String> {
    let mut t = text.trim();
    loop {
        if let Some(rest) = t.strip_prefix('&') {
            t = rest.trim_start();
            if let Some(rest) = t.strip_prefix('\'') {
                t = rest.split_once(' ').map_or("", |(_, r)| r).trim_start();
            }
            t = t.strip_prefix("mut ").unwrap_or(t).trim_start();
            continue;
        }
        if let Some(rest) = t.strip_prefix("impl ").or_else(|| t.strip_prefix("dyn ")) {
            let Some(item) = item_binding(rest) else {
                return vec![rest.split('+').next().unwrap_or(rest).trim().to_owned()];
            };
            // `Item = X` ends at the `>` closing the trait's generics; bounds after it (`+ '_`, `+ Send`) are not
            // part of the item type.
            t = leading_generic_arg(item);
            continue;
        }
        break;
    }
    if let Some(inner) = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        return split_top(inner)
            .into_iter()
            .flat_map(peel_return_type)
            .collect();
    }
    let (path, generics) = match t.find('<') {
        Some(at) => (
            &t[..at],
            t[at + 1..].strip_suffix('>').unwrap_or(&t[at + 1..]),
        ),
        None => (t, ""),
    };
    let name = path.rsplit("::").next().unwrap_or(path).trim();
    if WRAPPERS.contains(&name) {
        return split_top(generics)
            .into_iter()
            .take(1)
            .flat_map(peel_return_type)
            .collect();
    }
    if name.is_empty() {
        Vec::new()
    } else {
        vec![name.to_owned()]
    }
}

/// Where the parameter list of `signature` (`... fn <name><generics>(...)`) opens: the first `(` after the name and
/// its generic parameters. A bound may hold `Fn(..) -> ..`, so the `(` of the bound is not the parameter list and the
/// `>` of `->` does not close the generics.
fn params_open(signature: &str) -> Option<usize> {
    let bytes = signature.as_bytes();
    let mut i = signature.find("fn ")? + "fn ".len();
    let skip = |i: &mut usize, keep: fn(u8) -> bool| {
        while bytes.get(*i).is_some_and(|b| keep(*b)) {
            *i += 1;
        }
    };
    skip(&mut i, |b| b == b' ');
    skip(&mut i, |b| b.is_ascii_alphanumeric() || b == b'_');
    skip(&mut i, |b| b == b' ');
    if bytes.get(i) == Some(&b'<') {
        let mut depth = 0i32;
        while let Some(&b) = bytes.get(i) {
            i += 1;
            match b {
                b'<' => depth += 1,
                b'>' if i >= 2 && bytes[i - 2] == b'-' => {}
                b'>' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    signature.get(i..)?.find('(').map(|at| i + at)
}

/// The return type text of the function whose signature starts at `lines[at]`, if it returns one.
fn return_type(lines: &[&str], at: usize) -> Option<String> {
    let mut signature = String::new();
    for line in &lines[at..lines.len().min(at + 40)] {
        signature.push_str(line.split("//").next().unwrap_or_default());
        signature.push(' ');
        if line.contains('{') || line.trim_end().ends_with(';') {
            break;
        }
    }
    let open = params_open(&signature)?;
    let mut depth = 0i32;
    let mut close = None;
    for (i, c) in signature[open..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(open + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let after = &signature[close? + 1..];
    let ret = after.trim_start().strip_prefix("->")?;
    let end = [ret.find(" where "), ret.find('{'), ret.find(';')]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(ret.len());
    Some(ret[..end].trim().to_owned())
}

/// The name of the public function a trimmed source line declares: `pub`, then any of the qualifiers `const`,
/// `async`, `unsafe` and `extern "<abi>"`, then `fn <name>`. `pub(crate)` and the other restricted visibilities are
/// not public.
fn pub_fn_name(line: &str) -> Option<String> {
    let mut rest = line.strip_prefix("pub ")?.trim_start();
    loop {
        if let Some(after) = ["const ", "async ", "unsafe "]
            .iter()
            .find_map(|q| rest.strip_prefix(q))
        {
            rest = after.trim_start();
        } else if let Some(after) = rest.strip_prefix("extern ") {
            let after = after.trim_start();
            rest = match after.strip_prefix('"') {
                Some(abi) => abi.split_once('"').map_or("", |(_, r)| r).trim_start(),
                None => after,
            };
        } else {
            break;
        }
    }
    let name: String = rest
        .strip_prefix("fn ")?
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

fn type_decl_name(line: &str) -> Option<String> {
    let rest = line
        .strip_prefix("pub struct ")
        .or_else(|| line.strip_prefix("pub enum "))?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// Discover one rung crate's marked output types and boundary return types from its `(path, text)` sources.
#[must_use]
pub fn scan_rung_sources(name: &str, files: &[(String, String)]) -> RungCrate {
    let mut rung = RungCrate {
        name: name.to_owned(),
        ..RungCrate::default()
    };
    for (path, text) in files {
        let lines: Vec<&str> = text.lines().collect();
        let mut pending: Option<usize> = None;
        for (n, raw) in lines.iter().enumerate() {
            let line = raw.trim();
            if line == OUTPUT_MARKER {
                pending = Some(n);
                continue;
            }
            if pending.is_some() {
                if let Some(ty) = type_decl_name(line) {
                    rung.marked
                        .entry(ty)
                        .or_insert_with(|| format!("{path}:{}", n + 1));
                    pending = None;
                } else if !(line.is_empty() || line.starts_with("#[") || line.starts_with("///")) {
                    pending = None;
                }
            }
            let Some(function) = pub_fn_name(line) else {
                continue;
            };
            // `line` is `raw` trimmed, so a `raw` that starts with `pub ` is written at column 0.
            let module_level = raw.starts_with("pub ");
            if (module_level || function.starts_with("register_slot"))
                && let Some(ret) = return_type(&lines, n)
            {
                for ty in peel_return_type(&ret) {
                    rung.boundary
                        .entry(ty)
                        .or_insert_with(|| format!("{function} at {path}:{}", n + 1));
                }
            }
        }
    }
    rung
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("read {}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// Read the workspace at `root`: member names, FrankenSim pins and every rung crate's boundary.
pub fn scan_workspace(root: &Path) -> Result<Workspace, String> {
    let manifest = std::fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("read {}: {e}", root.join("Cargo.toml").display()))?;
    let (members, frankensim_revs) = parse_root_manifest(&manifest);
    let mut ws = Workspace {
        frankensim_revs,
        ..Workspace::default()
    };
    for member in members {
        let dir = root.join(&member);
        let text = std::fs::read_to_string(dir.join("Cargo.toml"))
            .map_err(|e| format!("read {}: {e}", dir.join("Cargo.toml").display()))?;
        let name = package_name(&text)
            .ok_or_else(|| format!("{member}/Cargo.toml has no [package] name"))?;
        if name.starts_with(RUNG_CRATE_PREFIX) {
            let mut paths = Vec::new();
            if dir.join("src").is_dir() {
                rust_files(&dir.join("src"), &mut paths)?;
            }
            let mut files = Vec::new();
            for path in paths {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| format!("read {}: {e}", path.display()))?;
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                files.push((rel, text));
            }
            ws.rungs.push(scan_rung_sources(&name, &files));
        }
        ws.members.insert(name);
    }
    Ok(ws)
}

/// Why `law` does not resolve in `ws`, or `None` when it does.
fn unresolved_law(law: &Law, ws: &Workspace) -> Option<String> {
    let krate = law.id.split("::").next().unwrap_or_default();
    if law.id.split("::").count() < 2 {
        return Some(format!("law id `{}` names no law under its crate", law.id));
    }
    if krate.starts_with("fchem-") {
        return (!ws.members.contains(krate))
            .then(|| format!("`{krate}` is not a workspace member"));
    }
    if krate.starts_with("fs-") {
        let pinned: Vec<&String> = ws.frankensim_revs.iter().collect();
        let [rev] = pinned.as_slice() else {
            return Some(format!(
                "the root manifest pins {} FrankenSim revs, not one",
                pinned.len()
            ));
        };
        let expected = format!("frankensim@{rev}");
        return (law.version != expected).then(|| {
            format!(
                "version `{}` is not the pinned FrankenSim rev `{expected}`",
                law.version
            )
        });
    }
    Some(format!(
        "`{krate}` is neither an fchem-* workspace member nor a pinned FrankenSim crate"
    ))
}

/// Evaluate G-RUNG-09 over a workspace and a registry. Findings are sorted.
#[must_use]
pub fn evaluate(ws: &Workspace, registry: &Registry) -> Vec<SlotFinding> {
    let mut findings = BTreeSet::new();
    let mut push = |rule, subject: String, detail: String| {
        findings.insert(SlotFinding {
            rule,
            subject,
            detail,
        });
    };
    let slots: BTreeMap<&str, &Slot> = registry
        .slots
        .iter()
        .map(|s| (s.slot.as_str(), s))
        .collect();
    for slot in &registry.slots {
        if let Some(detail) = validate_semantics_text(slot.semantics.as_deref()) {
            push(SlotRule::MissingSemantics, slot.slot.clone(), detail);
        }
        let resolution = match registry.laws.iter().find(|l| **l == slot.consumer) {
            None => Some(format!(
                "consumer `{}` ({}, {:?}) is not a [[law]] catalogue entry",
                slot.consumer.id, slot.consumer.version, slot.consumer.unit_semantics
            )),
            Some(law) => unresolved_law(law, ws),
        };
        let named = slot
            .slot
            .strip_prefix(&format!("{}::", slot.consumer.id))
            .is_some_and(|p| !p.is_empty() && !p.contains(':'));
        let resolution = resolution.or_else(|| {
            (!named).then(|| format!("slot does not name its consumer `{}`", slot.consumer.id))
        });
        if let Some(detail) = resolution {
            push(SlotRule::UnresolvedConsumer, slot.slot.clone(), detail);
        }
    }
    let admitted: BTreeSet<(&str, &str)> = registry
        .admissions
        .iter()
        .filter(|a| slots.contains_key(a.slot.as_str()))
        .map(|a| (a.rung.as_str(), a.output.as_str()))
        .collect();
    for rung in &ws.rungs {
        for (ty, at) in &rung.marked {
            if !admitted.contains(&(rung.name.as_str(), ty.as_str())) {
                push(
                    SlotRule::OrphanOutput,
                    format!("{}::{ty}", rung.name),
                    format!("rung output type declared at {at} maps to no registered SlotSpec"),
                );
            }
        }
        for (ty, at) in &rung.boundary {
            if HANDOFF_TYPES.contains(&ty.as_str()) || rung.marked.contains_key(ty) {
                continue;
            }
            push(
                SlotRule::UnmarkedOutput,
                format!("{}::{ty}", rung.name),
                format!("returned by {at} without the `{OUTPUT_MARKER}` marker"),
            );
            if !admitted.contains(&(rung.name.as_str(), ty.as_str())) {
                push(
                    SlotRule::OrphanOutput,
                    format!("{}::{ty}", rung.name),
                    format!("rung output type returned by {at} maps to no registered SlotSpec"),
                );
            }
        }
    }
    for a in &registry.admissions {
        let provider = ws
            .rungs
            .iter()
            .find(|r| r.name == a.rung)
            .is_some_and(|r| r.marked.contains_key(&a.output));
        let Some(target_slot) = slots.get(a.slot.as_str()) else {
            push(
                SlotRule::DanglingAdmission,
                format!("{}::{}", a.rung, a.output),
                format!("admission names unregistered slot `{}`", a.slot),
            );
            continue;
        };
        if !provider {
            push(
                SlotRule::DanglingAdmission,
                format!("{}::{}", a.rung, a.output),
                format!(
                    "admission for `{}` names no marked output type of a workspace rung crate",
                    a.slot
                ),
            );
        }
        if let Some(offered) = a.offered_semantics.as_deref() {
            if let Some(bad) = validate_semantics_text(Some(offered)) {
                push(
                    SlotRule::IncompatibleAdmission,
                    format!("{}::{}", a.rung, a.output),
                    format!("offered_semantics invalid for `{}`: {bad}", a.slot),
                );
            } else if let Some(target_sem) = target_slot.semantics.as_deref() {
                if offered == target_sem {
                    if a.conversion.is_some() {
                        push(
                            SlotRule::IncompatibleAdmission,
                            format!("{}::{}", a.rung, a.output),
                            format!(
                                "admission for `{}` declares a conversion when offered_semantics already matches slot semantics",
                                a.slot
                            ),
                        );
                    }
                } else if !registered_conversion_applies(
                    offered,
                    target_sem,
                    a.conversion.as_deref(),
                    &registry.conversion_ids,
                ) {
                    push(
                        SlotRule::IncompatibleAdmission,
                        format!("{}::{}", a.rung, a.output),
                        format!(
                            "offered semantics `{offered}` differs from slot `{}` semantics `{target_sem}` \
                             with no registered §12.3 conversion (FCHEM-RUNG-SLOT-SEMANTICS)",
                            a.slot
                        ),
                    );
                }
            }
        } else if a.conversion.is_some() {
            push(
                SlotRule::IncompatibleAdmission,
                format!("{}::{}", a.rung, a.output),
                format!(
                    "admission for `{}` declares `conversion` without `offered_semantics`",
                    a.slot
                ),
            );
        }
    }
    findings.into_iter().collect()
}

fn jstr(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The run summary: `(text, json)`.
#[must_use]
pub fn render(ws: &Workspace, registry: &Registry, findings: &[SlotFinding]) -> (String, String) {
    let ok = findings.is_empty();
    let marked: usize = ws.rungs.iter().map(|r| r.marked.len()).sum();
    let boundary: usize = ws.rungs.iter().map(|r| r.boundary.len()).sum();
    let mut text = format!(
        "{} check-slots (G-RUNG-09): rung_crates={}, marked_outputs={marked}, boundary_types={boundary}, slots={}, \
         laws={}, admissions={}, findings={}\n",
        if ok { "PASS" } else { "FAIL" },
        ws.rungs.len(),
        registry.slots.len(),
        registry.laws.len(),
        registry.admissions.len(),
        findings.len()
    );
    let mut items = Vec::new();
    for f in findings {
        let _ = writeln!(text, "  {} {}: {}", f.rule.code(), f.subject, f.detail);
        items.push(format!(
            "{{\"rule\":{},\"subject\":{},\"detail\":{}}}",
            jstr(f.rule.code()),
            jstr(&f.subject),
            jstr(&f.detail)
        ));
    }
    let json = format!(
        "{{\"gate\":\"G-RUNG-09\",\"ok\":{ok},\"rung_crates\":{},\"marked_outputs\":{marked},\"boundary_types\":{boundary},\
         \"slots\":{},\"laws\":{},\"admissions\":{},\"findings\":[{}]}}",
        ws.rungs.len(),
        registry.slots.len(),
        registry.laws.len(),
        registry.admissions.len(),
        items.join(",")
    );
    (text, json)
}

/// The workspace root this binary was built in.
#[must_use]
pub fn default_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Run the lint over `root` with the registry at `registry` (default `<root>/REGISTRY_PATH`).
pub fn check(
    root: &Path,
    registry: Option<&Path>,
) -> Result<(Workspace, Registry, Vec<SlotFinding>), String> {
    let path = registry.map_or_else(|| root.join(REGISTRY_PATH), Path::to_path_buf);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let ws = scan_workspace(root)?;
    let (registry, mut findings) = match parse_registry(&text) {
        Ok(mut registry) => {
            let conv_path = root.join(CONVERSIONS_PATH);
            if conv_path.is_file() {
                match std::fs::read_to_string(&conv_path)
                    .map_err(|e| format!("read {}: {e}", conv_path.display()))
                    .and_then(|ct| parse_conversion_ids(&ct))
                {
                    Ok(ids) => registry.conversion_ids = ids,
                    Err(e) => {
                        return Ok((
                            ws,
                            registry,
                            vec![SlotFinding {
                                rule: SlotRule::Registry,
                                subject: conv_path.display().to_string(),
                                detail: e,
                            }],
                        ));
                    }
                }
            }
            let findings = evaluate(&ws, &registry);
            (registry, findings)
        }
        Err(e) => (
            Registry::default(),
            vec![SlotFinding {
                rule: SlotRule::Registry,
                subject: path.display().to_string(),
                detail: e,
            }],
        ),
    };
    findings.sort();
    Ok((ws, registry, findings))
}

/// `cargo xtask check-slots`. Exit `0` pass or help, `1` findings; `Err` is a usage or I/O error (exit `2`).
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let (mut root, mut registry, mut json, mut i) = (None::<PathBuf>, None::<PathBuf>, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{USAGE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            flag @ ("--workspace-root" | "--registry") => {
                let value = args
                    .get(i + 1)
                    .ok_or_else(|| format!("`{flag}` requires an argument\n{USAGE}"))?;
                if flag == "--registry" {
                    registry = Some(PathBuf::from(value));
                } else {
                    root = Some(PathBuf::from(value));
                }
                i += 2;
            }
            other => return Err(format!("unknown check-slots option `{other}`\n{USAGE}")),
        }
    }
    let root = root.unwrap_or_else(default_root);
    let (ws, reg, findings) = check(&root, registry.as_deref())?;
    let (text, json_text) = render(&ws, &reg, &findings);
    let ok = findings.is_empty();
    if json {
        let _ = writeln!(out, "{json_text}");
    } else if ok {
        let _ = write!(out, "{text}");
    } else {
        let _ = write!(err, "{text}");
    }
    Ok(i32::from(!ok))
}

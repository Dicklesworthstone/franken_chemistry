//! Structural rules of `check-chem-claims` that read more than one row (BD-059.03): rule 4's weakest-owner replay
//! scope over the owners' `## Determinism class` tables, the §49.5 notes check (a number in `notes` that no field of
//! the row carries), the §49.5 proxy-row classification computed from the gate records' provenance, and the month-6
//! freeze (§40.3, §54.10).
//!
//! Rule 4: an owner crate's ceiling is the weakest replay scope over every row of its `CONTRACT.md` determinism table
//! (the row cites no operations, so any of the owner's operations may serve it), with `cross-isa` failing closed to
//! `same-isa` when the section records the single-ISA branch (ADR-113, OPEN-SUB-102). A crate without a parseable
//! table has ceiling `none`. A row's declared scope above the weakest existing owner's ceiling fails; a row naming an
//! owner that does not exist yet has no complete composition, so it is reported undecided (never a pass) unless its
//! scope is `none`, and fails outright if it is `implemented` or `green`.
//!
//! What green does NOT prove: that an owner's table is true of its code (CG5-01, BD-062), that a notes sentence
//! without digits makes no claim, or that a gate record's stated subject is the subject it ran on (the receipt
//! producer's honesty, BD-059.04).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::model::{Determinism, Registry, Row};

/// One owner crate's composed properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerDet {
    /// The weakest replay scope over the owner's operations (after the single-ISA cap).
    pub ceiling: Determinism,
    /// True when some operation declares a stochastic estimand other than `none`.
    pub stochastic: bool,
}

/// Parse a `## Determinism class` section of a `CONTRACT.md`. `None` scope cells or a missing table give `none`.
#[must_use]
pub fn owner_det(contract: &str) -> OwnerDet {
    let mut in_section = false;
    let mut section = String::new();
    for line in contract.lines() {
        if line.starts_with("## ") {
            in_section = line.trim() == "## Determinism class";
            continue;
        }
        if in_section {
            section.push_str(line);
            section.push('\n');
        }
    }
    let single_isa = section.contains("Single-ISA branch")
        || section.contains("declared replay scope is `same-isa` until a second-ISA run exists");
    let mut scopes = Vec::new();
    let mut stochastic = false;
    let mut cols: Option<(usize, Option<usize>)> = None;
    for line in section.lines().map(str::trim) {
        if !line.starts_with('|') {
            cols = None;
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().replace('`', ""))
            .collect();
        if cells
            .iter()
            .all(|c| c.chars().all(|x| x == '-' || x == ':'))
        {
            continue;
        }
        match cols {
            None => {
                cols = cells
                    .iter()
                    .position(|c| c.eq_ignore_ascii_case("Replay scope"))
                    .map(|i| {
                        (
                            i,
                            cells
                                .iter()
                                .position(|c| c.eq_ignore_ascii_case("Stochastic estimand")),
                        )
                    });
            }
            Some((rs, se)) => {
                let scope = cells
                    .get(rs)
                    .and_then(|c| {
                        let tok: String = c
                            .chars()
                            .take_while(|x| x.is_ascii_lowercase() || *x == '-')
                            .collect();
                        match tok.as_str() {
                            "fast-mode" => Some(Determinism::None),
                            t => Determinism::parse(t),
                        }
                    })
                    .unwrap_or(Determinism::None);
                scopes.push(if single_isa && scope == Determinism::CrossIsa {
                    Determinism::SameIsa
                } else {
                    scope
                });
                if let Some(c) = se.and_then(|i| cells.get(i)) {
                    let t = c.to_ascii_lowercase();
                    if !(t.is_empty() || t.starts_with("none") || t == "n/a") {
                        stochastic = true;
                    }
                }
            }
        }
    }
    OwnerDet {
        ceiling: scopes.into_iter().min().unwrap_or(Determinism::None),
        stochastic,
    }
}

/// Rule 4's composition: the weakest of `scopes` (`none` < `one-host` < `same-isa` < `cross-isa`); the empty set
/// composes to `cross-isa`, the identity of `min`.
#[must_use]
pub fn compose(scopes: &[Determinism]) -> Determinism {
    scopes
        .iter()
        .copied()
        .min()
        .unwrap_or(Determinism::CrossIsa)
}

/// Rule 4's outcome for one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule4 {
    Pass,
    Fail(String),
    /// Owners that do not exist yet: the composition is incomplete and the row's scope is unchecked.
    Undecided(Vec<String>),
}

/// Rule 4 on one row, given the existing owners' properties.
#[must_use]
pub fn rule4(r: &Row, owners: &BTreeMap<String, OwnerDet>) -> Rule4 {
    let known: Vec<(&String, &OwnerDet)> = r
        .owner_crates
        .iter()
        .filter_map(|o| owners.get(o).map(|d| (o, d)))
        .collect();
    let absent: Vec<String> = r
        .owner_crates
        .iter()
        .filter(|o| !owners.contains_key(*o))
        .cloned()
        .collect();
    let partial = compose(&known.iter().map(|(_, d)| d.ceiling).collect::<Vec<_>>());
    if r.determinism > partial {
        let weakest = known
            .iter()
            .filter(|(_, d)| d.ceiling == partial)
            .map(|(o, _)| o.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Rule4::Fail(format!(
            "determinism {} exceeds the weakest owner's ceiling {partial} ({weakest}); replay scope composes by the \
             weakest owner (CG5-01)",
            r.determinism
        ));
    }
    if r.stochastic_estimand.is_some()
        && absent.is_empty()
        && !known.iter().any(|(_, d)| d.stochastic)
    {
        return Rule4::Fail(
            "stochastic_estimand is declared but no owner operation declares one; §45.5 properties are checked \
             against the cited operations, never inferred"
                .into(),
        );
    }
    if absent.is_empty() || r.determinism == Determinism::None {
        Rule4::Pass
    } else {
        Rule4::Undecided(absent)
    }
}

/// The owners' properties for every crate directory under `root/crates` with a `CONTRACT.md`.
pub fn owner_dets(root: &Path) -> BTreeMap<String, OwnerDet> {
    let mut out = BTreeMap::new();
    if let Ok(entries) = std::fs::read_dir(root.join("crates")) {
        for e in entries.flatten() {
            let p = e.path();
            if p.join("Cargo.toml").is_file()
                && let Ok(name) = e.file_name().into_string()
            {
                let text = std::fs::read_to_string(p.join("CONTRACT.md")).unwrap_or_default();
                out.insert(name, owner_det(&text));
            }
        }
    }
    out
}

/// Decimal literals of `text` that stand alone: a digit run (with an optional fraction and exponent) not glued to a
/// letter, digit, `-`, `_`, `.` or `§` on either side, so `GF-05`, `ER-E1`, `§49.3` and `1hz` are identifiers, while
/// `26.5`, `1e-9` and the `1` of `1/√2` are numbers.
#[must_use]
pub fn number_literals(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let glue = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '§');
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() && (i == 0 || !glue(chars[i - 1])) {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < chars.len() && matches!(chars[i], 'e' | 'E') {
                let mut j = i + 1;
                if j < chars.len() && matches!(chars[j], '+' | '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let end_ok = i >= chars.len()
                || !glue(chars[i])
                || (chars[i] == '.' && (i + 1 >= chars.len() || !chars[i + 1].is_ascii_digit()));
            if end_ok {
                out.insert(chars[start..i].iter().collect());
            }
            continue;
        }
        i += 1;
    }
    out
}

/// §49.5: the numbers in `notes` that no other field of the row carries (each must appear as a stand-alone literal in
/// some field's text).
#[must_use]
pub fn notes_numbers_not_in_fields(r: &Row) -> Vec<String> {
    let notes = number_literals(&r.notes);
    if notes.is_empty() {
        return Vec::new();
    }
    let mut other = r.clone();
    other.notes = String::new();
    let fields = number_literals(
        &super::model::Registry {
            restrictions: BTreeMap::new(),
            rows: vec![other],
            gate_evidence: None,
        }
        .render(),
    );
    notes.into_iter().filter(|n| !fields.contains(n)).collect()
}

/// True when `notes` carries the `proxy` tag (the word `proxy`, case-insensitive).
#[must_use]
pub fn tagged_proxy(notes: &str) -> bool {
    notes
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|w| w.eq_ignore_ascii_case("proxy"))
}

/// What one gate record says it tested: the subject family it ran on and the product subject it is evidence for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    pub tested: Option<String>,
    pub target: Option<String>,
}

/// §49.5 proxy classification, computed from the row's gate records and never from its own tag (PM-6, RISK-06).
/// `records` is `None` for a cited record that does not resolve. A row with no records has no executed evidence to
/// classify. Returns the failures.
#[must_use]
pub fn proxy_failures(r: &Row, records: &[Option<Provenance>]) -> Vec<String> {
    let mut out = Vec::new();
    if records.is_empty() {
        return out;
    }
    let mut tested = BTreeSet::new();
    let mut proxy = false;
    for p in records {
        match p {
            Some(Provenance {
                tested: Some(t),
                target: Some(g),
            }) => {
                tested.insert(t.clone());
                proxy |= t != g;
            }
            _ => {
                out.push(
                    "a cited gate record's provenance (tested and target subject) does not resolve; a row whose \
                     evidence provenance cannot be resolved fails (§49.5)"
                        .into(),
                );
                return out;
            }
        }
    }
    let names_tested = tested.len() == 1 && tested.contains(&r.key.subject_family);
    let tag = tagged_proxy(&r.notes);
    if proxy && !tag {
        out.push(format!(
            "its evidence tested {{{}}}, another subject than the product it is cited for, so it is a proxy and must \
             be tagged `proxy` in notes (PM-6)",
            tested.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    if tag && !proxy {
        out.push("tagged `proxy`, but every gate record tested the subject it targets; the classification is the \
                  check's, never the row's tag"
            .into());
    }
    if !names_tested {
        out.push(format!(
            "subject_family {} is not the subject its evidence tested ({{{}}}); journeys and subject_family name what \
             was tested (RISK-06)",
            r.key.subject_family,
            tested.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    if proxy && r.journeys.is_empty() {
        out.push("a proxy row carries the journeys its evidence served (PM-6)".into());
    }
    out
}

/// The month-6 freeze record file (§40.3, §54.10), relative to the workspace root: one `[[record]]` per firing of
/// KILL-VV-01 (written by BD-138) or KILL-WEDGE-06 (BD-135), appended and never edited; a record is cleared only by
/// its own `cleared_by` ref to a later record showing the ratio holds. Absent file: no freeze.
pub const FREEZE_PATH: &str = "registries/row_freeze.toml";

/// One freeze record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreezeRecord {
    /// `KILL-VV-01` or `KILL-WEDGE-06`.
    pub kill: String,
    /// The firing kill's record.
    pub fired: String,
    /// The later record showing the ratio holds, once one exists.
    pub cleared_by: Option<String>,
}

/// Parse the freeze record file (schema `fchem-row-freeze-v1`).
pub fn parse_freeze(text: &str) -> Result<Vec<FreezeRecord>, String> {
    use crate::registry_toml::{TomlValue, parse_toml};
    let root = parse_toml(text).map_err(|e| format!("{FREEZE_PATH}: {e}"))?;
    if root.get("schema").and_then(TomlValue::as_str) != Some("fchem-row-freeze-v1") {
        return Err(format!(
            "{FREEZE_PATH}: schema must be \"fchem-row-freeze-v1\""
        ));
    }
    let Some(v) = root.get("record") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (i, t) in v
        .as_array()
        .ok_or("`[[record]]` must be an array of tables")?
        .iter()
        .enumerate()
    {
        let t = t.as_table().ok_or("`[[record]]` entries must be tables")?;
        let get = |k: &str| t.get(k).and_then(TomlValue::as_str).map(str::to_owned);
        let kill = get("kill").ok_or_else(|| format!("record[{i}]: `kill` is required"))?;
        if !matches!(kill.as_str(), "KILL-VV-01" | "KILL-WEDGE-06") {
            return Err(format!(
                "record[{i}]: kill {kill:?} does not freeze rows (KILL-VV-01 or KILL-WEDGE-06)"
            ));
        }
        let fired = get("fired")
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("record[{i}]: `fired` names the firing record"))?;
        let cleared_by = get("cleared_by");
        if cleared_by.as_deref().is_some_and(|c| c.trim().is_empty()) {
            return Err(format!("record[{i}]: an empty `cleared_by` clears nothing"));
        }
        out.push(FreezeRecord {
            kill,
            fired,
            cleared_by,
        });
    }
    Ok(out)
}

/// Month-6 freeze (§40.3, §54.10): while any record is in force (no `cleared_by`), every row key absent from `base` is
/// refused; without a base an in-force freeze cannot tell additions apart and fails closed. Records removed or edited
/// are CGR-07's (the file is a protected registry).
#[must_use]
pub fn freeze_failures(
    reg: &Registry,
    base: Option<&Registry>,
    records: &[FreezeRecord],
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(f) = records.iter().find(|f| f.cleared_by.is_none()) else {
        return out;
    };
    match base {
        None => out.push((
            "registry".into(),
            format!(
                "the {} freeze is in force ({}) and no base registry is available to tell added rows apart; \
                 fail-closed",
                f.kill, f.fired
            ),
        )),
        Some(b) => {
            let old: BTreeSet<_> = b.rows.iter().map(|r| r.key.clone()).collect();
            for r in reg.rows.iter().filter(|r| !old.contains(&r.key)) {
                out.push((
                    r.key.to_string(),
                    format!(
                        "row added while the {} freeze is in force ({}); new rows wait until a record shows the \
                         ratio holds (§40.3, §54.10)",
                        f.kill, f.fired
                    ),
                ));
            }
        }
    }
    out
}

/// A durability row (rule 14): an upstream `duty-cycle-reliability` class, or a key part with the token `durability`.
#[must_use]
pub fn is_durability_row(r: &Row) -> bool {
    r.claim_class == super::model::ClaimClass::DutyCycleReliability
        || [&r.key.subject_family, &r.key.numerical_image, &r.key.qoi]
            .iter()
            .any(|p| p.split('-').any(|t| t == "durability"))
}

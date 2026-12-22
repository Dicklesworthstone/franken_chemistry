//! Std-only `INDEX.toml` and `journey.toml` schema parser and validator
//! (BD-018.01, BD-018.02, BD-018.03; plan §37.2, §44.3, §46).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use crate::json::format_json_string as jstr;
use crate::read_text;
use crate::registry_toml::{TomlValue, parse_toml};
use crate::schedule::{RowId, Schedule};

pub const JOURNEY_INDEX_SCHEMA_VERSION: &str = "fchem.journey-index.v1";
pub const JOURNEY_SCHEMA_VERSION: &str = "fchem.journey.v1";

/// RULE 1.1 hard per-run resource envelope caps (§46).
pub const RULE_1_1_MAX_WALL_S: u64 = 3600;
pub const RULE_1_1_MAX_RSS_MIB: u64 = 16_384;
pub const RULE_1_1_MAX_CORES: u64 = 8;

/// Canonical §29.6 refusal areas (`FCHEM-<AREA>-<CODE>`).
pub const CANONICAL_REFUSAL_AREAS: &[&str] = &[
    "CLM", "ID", "DUR", "RUNG", "GYM", "PROT", "IO", "WK", "NUM", "SUB", "DATA",
];

/// Retired named aliases that must never be emitted (§29.6).
pub const RETIRED_REFUSAL_ALIASES: &[&str] = &["FCHEM-WK-UNAVAILABLE"];

/// Required files/directories inside every `data/journeys/<dir>/` entry (§37.2).
pub const REQUIRED_JOURNEY_FILES: &[&str] = &[
    "journey.toml",
    "ingredients.toml",
    "recipe.toml",
    "protocols.toml",
    "nulls.toml",
    "foils.toml",
    "transcript.jsonl",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    M0,
    M1,
    M2,
    M3,
    M4,
    M5,
    M6,
}

impl Phase {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "M0" => Some(Self::M0),
            "M1" => Some(Self::M1),
            "M2" => Some(Self::M2),
            "M3" => Some(Self::M3),
            "M4" => Some(Self::M4),
            "M5" => Some(Self::M5),
            "M6" => Some(Self::M6),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
            Self::M5 => "M5",
            Self::M6 => "M6",
        }
    }

    #[must_use]
    pub const fn min_for_row(row: RowId) -> Self {
        match row {
            RowId::M0 => Self::M0,
            RowId::M1 => Self::M1,
            RowId::M2 => Self::M2,
            RowId::M3 | RowId::M3ToM6 => Self::M3,
        }
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cadence {
    EveryMerge,
    Nightly,
    AtGate(String),
}

impl Cadence {
    pub fn parse(raw: &str) -> Option<Self> {
        if raw == "EveryMerge" {
            Some(Self::EveryMerge)
        } else if raw == "Nightly" {
            Some(Self::Nightly)
        } else if let Some(inner) = raw
            .strip_prefix("AtGate(")
            .and_then(|s| s.strip_suffix(')'))
        {
            is_valid_gate_id(inner).then(|| Self::AtGate(inner.to_string()))
        } else {
            None
        }
    }
}

impl fmt::Display for Cadence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EveryMerge => f.write_str("EveryMerge"),
            Self::Nightly => f.write_str("Nightly"),
            Self::AtGate(g) => write!(f, "AtGate({g})"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AllowedOutcome {
    Evaluated,
    Refused(String),
    Indeterminate,
}

impl AllowedOutcome {
    pub fn parse(raw: &str) -> Option<Self> {
        if raw == "Evaluated" {
            Some(Self::Evaluated)
        } else if raw == "Indeterminate" {
            Some(Self::Indeterminate)
        } else if let Some(code) = raw
            .strip_prefix("Refused(")
            .and_then(|s| s.strip_suffix(')'))
        {
            is_canonical_refusal_code(code).then(|| Self::Refused(code.to_string()))
        } else {
            None
        }
    }
}

impl fmt::Display for AllowedOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluated => f.write_str("Evaluated"),
            Self::Refused(c) => write!(f, "Refused({c})"),
            Self::Indeterminate => f.write_str("Indeterminate"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyBudget {
    pub per_run_wall_s: u64,
    pub per_run_rss_mib: u64,
    pub per_run_cores: u64,
    pub journey_total_wall_s: u64,
    pub journey_total_rss_mib: u64,
    pub journey_total_cores: u64,
    pub retries_charged: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyStage {
    pub name: String,
    pub owner_crate: String,
    pub first_phase: Phase,
    pub inputs: Vec<String>,
    pub produces: Vec<String>,
    pub allowed: BTreeMap<Phase, Vec<AllowedOutcome>>,
    /// Refusals one named profile may also end in, per phase (§38.8; BD-027.12). No other profile gains them.
    pub profile_refusals: BTreeMap<String, BTreeMap<Phase, Vec<AllowedOutcome>>>,
    pub known_answer: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneySpec {
    pub schema_version: String,
    pub id: String,
    pub aliases: Vec<String>,
    pub flagship: String,
    pub first_phase: Option<Phase>,
    pub owning_gate: Option<String>,
    pub cadence: Cadence,
    pub tasks: Vec<String>,
    pub nulls: Vec<String>,
    pub foils: Option<String>,
    pub budget: JourneyBudget,
    pub stages: Vec<JourneyStage>,
    /// Declared profiles (§38.8, e.g. `known-answer`, `real-anchor`); empty when the journey has one implicit profile.
    pub profiles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyIndexEntry {
    pub id: String,
    pub aliases: Vec<String>,
    pub flagship: String,
    pub title: String,
    pub dir: String,
    pub cadence: Cadence,
    pub first_phase: Phase,
    pub owning_gate: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyIndex {
    pub schema_version: String,
    pub source_section: String,
    pub recipes_dir: String,
    pub journeys: Vec<JourneyIndexEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaFinding {
    pub file: String,
    pub field: String,
    pub rule: String,
    pub detail: String,
}

impl SchemaFinding {
    #[must_use]
    pub fn new(
        file: impl Into<String>,
        field: impl Into<String>,
        rule: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            field: field.into(),
            rule: rule.into(),
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        format!(
            "{{\"file\":{},\"field\":{},\"rule\":{},\"detail\":{}}}",
            jstr(&self.file),
            jstr(&self.field),
            jstr(&self.rule),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for SchemaFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {} ({}): {}",
            self.rule, self.file, self.field, self.detail
        )
    }
}

/// True iff `code` matches canonical §29.6 `FCHEM-<AREA>-<CODE>` (never numeric/retired aliases).
#[must_use]
pub fn is_canonical_refusal_code(code: &str) -> bool {
    if RETIRED_REFUSAL_ALIASES.contains(&code) {
        return false;
    }
    let Some(rest) = code.strip_prefix("FCHEM-") else {
        return false;
    };
    let Some((area, suffix)) = rest.split_once('-') else {
        return false;
    };
    if !CANONICAL_REFUSAL_AREAS.contains(&area) || suffix.is_empty() {
        return false;
    }
    let bytes = suffix.as_bytes();
    if !bytes[0].is_ascii_alphanumeric() || !bytes[bytes.len() - 1].is_ascii_alphanumeric() {
        return false;
    }
    let mut prev_dash = false;
    for &b in bytes {
        if b == b'-' {
            if prev_dash {
                return false;
            }
            prev_dash = true;
        } else if b.is_ascii_uppercase() || b.is_ascii_digit() {
            prev_dash = false;
        } else {
            return false;
        }
    }
    true
}

#[must_use]
pub fn is_valid_gate_id(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("G-") else {
        return false;
    };
    !rest.is_empty()
        && rest
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
        && !rest.ends_with('-')
}

#[must_use]
pub fn is_valid_known_answer_id(raw: &str) -> bool {
    let Some(rest) = raw.strip_prefix("GF-") else {
        return false;
    };
    let b = rest.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < 2 {
        return false;
    }
    i == b.len() || (i + 1 == b.len() && b[i].is_ascii_lowercase())
}

/// Map every crate with a creation-schedule row in `schedule.toml` to its row id.
#[must_use]
pub fn scheduled_crate_rows(schedule: &Schedule) -> BTreeMap<String, RowId> {
    let mut map = BTreeMap::new();
    for row in &schedule.rows {
        for c in &row.crates {
            map.insert(c.name.clone(), row.id);
        }
    }
    for sw in &schedule.separate_workspaces {
        for name in &sw.crates {
            map.insert(name.clone(), sw.row);
        }
    }
    for ext in &schedule.extractions {
        map.insert(ext.extracted_crate.clone(), ext.row);
    }
    map
}

/// Parse and validate `data/journeys/INDEX.toml`.
pub fn parse_and_validate_index(file: &str, raw: &str) -> Result<JourneyIndex, Vec<SchemaFinding>> {
    let root = match parse_toml(raw) {
        Ok(r) => r,
        Err(err) => {
            return Err(vec![SchemaFinding::new(
                file,
                format!("line {}", err.line),
                "journey-index/malformed-toml",
                err.message,
            )]);
        }
    };
    let mut findings = Vec::new();
    let meta = match root.get("meta").and_then(TomlValue::as_table) {
        Some(t) => t,
        None => {
            findings.push(SchemaFinding::new(
                file,
                "meta",
                "journey-index/missing-field",
                "missing `[meta]` table",
            ));
            return Err(findings);
        }
    };
    let schema_version = req_str(
        meta,
        "schema_version",
        file,
        "meta.schema_version",
        "journey-index/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    if !schema_version.is_empty() && schema_version != JOURNEY_INDEX_SCHEMA_VERSION {
        findings.push(SchemaFinding::new(
            file,
            "meta.schema_version",
            "journey-index/invalid-field",
            format!("expected `{JOURNEY_INDEX_SCHEMA_VERSION}`, got `{schema_version}`"),
        ));
    }
    let source_section = req_str(
        meta,
        "source_section",
        file,
        "meta.source_section",
        "journey-index/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    let recipes_dir = req_str(
        meta,
        "recipes_dir",
        file,
        "meta.recipes_dir",
        "journey-index/missing-field",
        &mut findings,
    )
    .unwrap_or_default();

    let mut journeys = Vec::new();
    let (mut seen_ids, mut seen_aliases, mut seen_dirs) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    match root.get("journey").and_then(TomlValue::as_array) {
        Some(arr) if !arr.is_empty() => {
            for (idx, item) in arr.iter().enumerate() {
                let pfx = format!("journey[{idx}]");
                let Some(tbl) = item.as_table() else {
                    findings.push(SchemaFinding::new(
                        file,
                        pfx,
                        "journey-index/invalid-field",
                        "expected table in `[[journey]]`",
                    ));
                    continue;
                };
                let id = req_str(
                    tbl,
                    "id",
                    file,
                    &format!("{pfx}.id"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                if !id.is_empty() && !seen_ids.insert(id.clone()) {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.id"),
                        "journey-index/duplicate",
                        format!("duplicate journey id `{id}`"),
                    ));
                }
                let aliases = req_str_array(
                    tbl,
                    "aliases",
                    file,
                    &format!("{pfx}.aliases"),
                    true,
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                for a in &aliases {
                    if !seen_aliases.insert(a.clone()) {
                        findings.push(SchemaFinding::new(
                            file,
                            format!("{pfx}.aliases"),
                            "journey-index/duplicate",
                            format!("duplicate alias `{a}`"),
                        ));
                    }
                }
                let flagship = req_str(
                    tbl,
                    "flagship",
                    file,
                    &format!("{pfx}.flagship"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                let title = tbl
                    .get("title")
                    .and_then(TomlValue::as_str)
                    .unwrap_or_default()
                    .to_string();
                let dir = req_str(
                    tbl,
                    "dir",
                    file,
                    &format!("{pfx}.dir"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                if !dir.is_empty() && !seen_dirs.insert(dir.clone()) {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.dir"),
                        "journey-index/duplicate",
                        format!("duplicate directory `{dir}`"),
                    ));
                }
                let cadence_raw = req_str(
                    tbl,
                    "cadence",
                    file,
                    &format!("{pfx}.cadence"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                let cadence = match Cadence::parse(&cadence_raw) {
                    Some(c) => c,
                    None => {
                        if !cadence_raw.is_empty() {
                            findings.push(SchemaFinding::new(
                                file,
                                format!("{pfx}.cadence"),
                                "journey-index/invalid-field",
                                format!("invalid cadence `{cadence_raw}`"),
                            ));
                        }
                        Cadence::EveryMerge
                    }
                };
                let fp_raw = req_str(
                    tbl,
                    "first_phase",
                    file,
                    &format!("{pfx}.first_phase"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                let first_phase = match Phase::parse(&fp_raw) {
                    Some(p) => p,
                    None => {
                        if !fp_raw.is_empty() {
                            findings.push(SchemaFinding::new(
                                file,
                                format!("{pfx}.first_phase"),
                                "journey-index/invalid-field",
                                format!("invalid phase `{fp_raw}`"),
                            ));
                        }
                        Phase::M0
                    }
                };
                let owning_gate = req_str(
                    tbl,
                    "owning_gate",
                    file,
                    &format!("{pfx}.owning_gate"),
                    "journey-index/missing-field",
                    &mut findings,
                )
                .unwrap_or_default();
                if !owning_gate.is_empty() && !is_valid_gate_id(&owning_gate) {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.owning_gate"),
                        "journey-index/invalid-field",
                        format!("invalid gate id `{owning_gate}`"),
                    ));
                }
                journeys.push(JourneyIndexEntry {
                    id,
                    aliases,
                    flagship,
                    title,
                    dir,
                    cadence,
                    first_phase,
                    owning_gate,
                });
            }
        }
        _ => findings.push(SchemaFinding::new(
            file,
            "journey",
            "journey-index/missing-field",
            "expected non-empty `[[journey]]` array",
        )),
    }
    if findings.is_empty() {
        Ok(JourneyIndex {
            schema_version,
            source_section,
            recipes_dir,
            journeys,
        })
    } else {
        Err(findings)
    }
}

/// Parse and validate one `journey.toml` against BD-018.02's schema and `schedule.toml`.
pub fn parse_and_validate_journey(
    file: &str,
    raw: &str,
    schedule: &Schedule,
) -> Result<JourneySpec, Vec<SchemaFinding>> {
    let root = match parse_toml(raw) {
        Ok(r) => r,
        Err(err) => {
            return Err(vec![SchemaFinding::new(
                file,
                format!("line {}", err.line),
                "journey-schema/malformed-toml",
                err.message,
            )]);
        }
    };
    let mut findings = Vec::new();
    let crate_rows = scheduled_crate_rows(schedule);

    const ALLOWED_JOURNEY_KEYS: &[&str] = &[
        "schema_version",
        "id",
        "aliases",
        "flagship",
        "first_phase",
        "owning_gate",
        "cadence",
        "tasks",
        "nulls",
        "foils",
        "profiles",
        "budget",
        "stages",
    ];
    for key in root.keys() {
        if !ALLOWED_JOURNEY_KEYS.contains(&key.as_str()) {
            findings.push(SchemaFinding::new(
                file,
                key.clone(),
                "journey-schema/unknown-field",
                format!("unknown top-level journey.toml key `{key}` (one shared schema; BD-131.01)"),
            ));
        }
    }

    let schema_version = req_str(
        &root,
        "schema_version",
        file,
        "schema_version",
        "journey-schema/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    if !schema_version.is_empty() && schema_version != JOURNEY_SCHEMA_VERSION {
        findings.push(SchemaFinding::new(
            file,
            "schema_version",
            "journey-schema/invalid-field",
            format!("expected `{JOURNEY_SCHEMA_VERSION}`, got `{schema_version}`"),
        ));
    }
    let id = req_str(
        &root,
        "id",
        file,
        "id",
        "journey-schema/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    let flagship = req_str(
        &root,
        "flagship",
        file,
        "flagship",
        "journey-schema/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    let aliases = opt_str_array(&root, "aliases", file, "aliases", &mut findings);
    let profiles = opt_str_array(&root, "profiles", file, "profiles", &mut findings);
    let mut seen_profiles = BTreeSet::new();
    for p in &profiles {
        let kebab = !p.is_empty()
            && p.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !p.starts_with('-')
            && !p.ends_with('-');
        if !kebab || !seen_profiles.insert(p.clone()) {
            findings.push(SchemaFinding::new(
                file,
                "profiles",
                "journey-schema/invalid-field",
                format!("profile `{p}` is not a unique kebab-case name"),
            ));
        }
    }
    let first_phase = match root.get("first_phase") {
        None => None,
        Some(v) => match v.as_str().and_then(Phase::parse) {
            Some(p) => Some(p),
            None => {
                findings.push(SchemaFinding::new(
                    file,
                    "first_phase",
                    "journey-schema/invalid-field",
                    "invalid `first_phase` (expected M0..M6)",
                ));
                None
            }
        },
    };
    let owning_gate = match root.get("owning_gate") {
        None => None,
        Some(v) => match v.as_str() {
            Some(g) if is_valid_gate_id(g) => Some(g.to_string()),
            _ => {
                findings.push(SchemaFinding::new(
                    file,
                    "owning_gate",
                    "journey-schema/invalid-field",
                    "invalid `owning_gate` (expected `G-...`)",
                ));
                None
            }
        },
    };
    let cadence_raw = req_str(
        &root,
        "cadence",
        file,
        "cadence",
        "journey-schema/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    let cadence = match Cadence::parse(&cadence_raw) {
        Some(c) => c,
        None => {
            if !cadence_raw.is_empty() {
                findings.push(SchemaFinding::new(
                    file,
                    "cadence",
                    "journey-schema/invalid-field",
                    format!(
                        "invalid cadence `{cadence_raw}` (expected EveryMerge, Nightly, or AtGate(G-...))"
                    ),
                ));
            }
            Cadence::EveryMerge
        }
    };
    let tasks = req_str_array(
        &root,
        "tasks",
        file,
        "tasks",
        false,
        "journey-schema/missing-field",
        &mut findings,
    )
    .unwrap_or_default();
    let mut seen_tasks = BTreeSet::new();
    for t in &tasks {
        if !seen_tasks.insert(t.clone()) {
            findings.push(SchemaFinding::new(
                file,
                "tasks",
                "journey-schema/invalid-field",
                format!("duplicate task ref `{t}`"),
            ));
        }
    }

    let nulls = match root.get("nulls") {
        None => Vec::new(),
        Some(v) => parse_str_array_val(v, file, "nulls", true, &mut findings),
    };
    let foils = match root.get("foils") {
        None => None,
        Some(v) => match v.as_str() {
            Some(s) if s.trim().is_empty() => None,
            Some(s) => Some(s.to_string()),
            None => {
                findings.push(SchemaFinding::new(
                    file,
                    "foils",
                    "journey-schema/invalid-field",
                    "`foils` must be a string reference",
                ));
                None
            }
        },
    };
    let has_nulls_and_foils = !nulls.is_empty() && foils.is_some();

    let budget = parse_budget(&root, file, &mut findings);
    let stages = parse_stages(
        &root,
        file,
        &crate_rows,
        has_nulls_and_foils,
        &profiles,
        &mut findings,
    );

    if findings.is_empty() {
        Ok(JourneySpec {
            schema_version,
            id,
            aliases,
            flagship,
            first_phase,
            owning_gate,
            cadence,
            tasks,
            nulls,
            foils,
            budget,
            stages,
            profiles,
        })
    } else {
        Err(findings)
    }
}

fn parse_budget(
    root: &BTreeMap<String, TomlValue>,
    file: &str,
    findings: &mut Vec<SchemaFinding>,
) -> JourneyBudget {
    let dummy = JourneyBudget {
        per_run_wall_s: 0,
        per_run_rss_mib: 0,
        per_run_cores: 0,
        journey_total_wall_s: 0,
        journey_total_rss_mib: 0,
        journey_total_cores: 0,
        retries_charged: false,
    };
    let Some(tbl) = root.get("budget").and_then(TomlValue::as_table) else {
        findings.push(SchemaFinding::new(
            file,
            "budget",
            "journey-schema/missing-field",
            "missing required `[budget]` table",
        ));
        return dummy;
    };
    let pr_wall = req_pos_u64(
        tbl,
        "per_run_wall_s",
        file,
        "budget.per_run_wall_s",
        findings,
    );
    let pr_rss = req_pos_u64(
        tbl,
        "per_run_rss_mib",
        file,
        "budget.per_run_rss_mib",
        findings,
    );
    let pr_cores = req_pos_u64(tbl, "per_run_cores", file, "budget.per_run_cores", findings);
    let jt_wall = req_pos_u64(
        tbl,
        "journey_total_wall_s",
        file,
        "budget.journey_total_wall_s",
        findings,
    );
    let jt_rss = req_pos_u64(
        tbl,
        "journey_total_rss_mib",
        file,
        "budget.journey_total_rss_mib",
        findings,
    );
    let jt_cores = req_pos_u64(
        tbl,
        "journey_total_cores",
        file,
        "budget.journey_total_cores",
        findings,
    );
    let retries_charged = match tbl.get("retries_charged").and_then(TomlValue::as_bool) {
        Some(true) => true,
        Some(false) => {
            findings.push(SchemaFinding::new(
                file,
                "budget.retries_charged",
                "journey-schema/budget-envelope",
                "`retries_charged` must be `true` (RULE 1.1 / §37.2)",
            ));
            false
        }
        None => {
            findings.push(SchemaFinding::new(
                file,
                "budget.retries_charged",
                "journey-schema/missing-field",
                "missing boolean `budget.retries_charged`",
            ));
            false
        }
    };
    if pr_wall > RULE_1_1_MAX_WALL_S {
        findings.push(SchemaFinding::new(
            file,
            "budget.per_run_wall_s",
            "journey-schema/budget-envelope",
            format!("per_run_wall_s {pr_wall} exceeds RULE 1.1 cap {RULE_1_1_MAX_WALL_S}"),
        ));
    }
    if pr_rss > RULE_1_1_MAX_RSS_MIB {
        findings.push(SchemaFinding::new(
            file,
            "budget.per_run_rss_mib",
            "journey-schema/budget-envelope",
            format!("per_run_rss_mib {pr_rss} exceeds RULE 1.1 cap {RULE_1_1_MAX_RSS_MIB}"),
        ));
    }
    if pr_cores > RULE_1_1_MAX_CORES {
        findings.push(SchemaFinding::new(
            file,
            "budget.per_run_cores",
            "journey-schema/budget-envelope",
            format!("per_run_cores {pr_cores} exceeds RULE 1.1 cap {RULE_1_1_MAX_CORES}"),
        ));
    }
    if jt_wall > 0 && pr_wall > 0 && jt_wall < pr_wall {
        findings.push(SchemaFinding::new(
            file,
            "budget.journey_total_wall_s",
            "journey-schema/budget-envelope",
            "journey_total_wall_s must be >= per_run_wall_s",
        ));
    }
    if jt_rss > 0 && pr_rss > 0 && jt_rss < pr_rss {
        findings.push(SchemaFinding::new(
            file,
            "budget.journey_total_rss_mib",
            "journey-schema/budget-envelope",
            "journey_total_rss_mib must be >= per_run_rss_mib",
        ));
    }
    if jt_cores > 0 && (jt_cores < pr_cores || jt_cores > RULE_1_1_MAX_CORES) {
        findings.push(SchemaFinding::new(
            file,
            "budget.journey_total_cores",
            "journey-schema/budget-envelope",
            format!("journey_total_cores must be in {pr_cores}..={RULE_1_1_MAX_CORES}"),
        ));
    }
    JourneyBudget {
        per_run_wall_s: pr_wall,
        per_run_rss_mib: pr_rss,
        per_run_cores: pr_cores,
        journey_total_wall_s: jt_wall,
        journey_total_rss_mib: jt_rss,
        journey_total_cores: jt_cores,
        retries_charged,
    }
}

fn parse_stages(
    root: &BTreeMap<String, TomlValue>,
    file: &str,
    crate_rows: &BTreeMap<String, RowId>,
    has_nulls_and_foils: bool,
    profiles: &[String],
    findings: &mut Vec<SchemaFinding>,
) -> Vec<JourneyStage> {
    let Some(arr) = root.get("stages").and_then(TomlValue::as_array) else {
        findings.push(SchemaFinding::new(
            file,
            "stages",
            "journey-schema/missing-field",
            "missing required `[[stages]]` array",
        ));
        return Vec::new();
    };
    if arr.is_empty() {
        findings.push(SchemaFinding::new(
            file,
            "stages",
            "journey-schema/invalid-field",
            "`[[stages]]` must declare at least one stage",
        ));
        return Vec::new();
    }
    let mut stages = Vec::with_capacity(arr.len());
    let mut seen_names = BTreeSet::new();
    for (idx, item) in arr.iter().enumerate() {
        let pfx = format!("stages[{idx}]");
        let Some(tbl) = item.as_table() else {
            findings.push(SchemaFinding::new(
                file,
                pfx,
                "journey-schema/invalid-field",
                "each `[[stages]]` entry must be a table",
            ));
            continue;
        };
        let name = req_str(
            tbl,
            "name",
            file,
            &format!("{pfx}.name"),
            "journey-schema/missing-field",
            findings,
        )
        .unwrap_or_default();
        if !name.is_empty() && !seen_names.insert(name.clone()) {
            findings.push(SchemaFinding::new(
                file,
                format!("{pfx}.name"),
                "journey-schema/duplicate-stage",
                format!("duplicate stage name `{name}`"),
            ));
        }
        let owner_crate = req_str(
            tbl,
            "owner_crate",
            file,
            &format!("{pfx}.owner_crate"),
            "journey-schema/missing-field",
            findings,
        )
        .unwrap_or_default();
        let owner_row = if !owner_crate.is_empty() {
            match crate_rows.get(&owner_crate).copied() {
                Some(r) => Some(r),
                None => {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.owner_crate"),
                        "journey-schema/unscheduled-owner-crate",
                        format!("owner_crate `{owner_crate}` has no row in schedule.toml"),
                    ));
                    None
                }
            }
        } else {
            None
        };
        let fp_raw = req_str(
            tbl,
            "first_phase",
            file,
            &format!("{pfx}.first_phase"),
            "journey-schema/missing-field",
            findings,
        )
        .unwrap_or_default();
        let first_phase = match Phase::parse(&fp_raw) {
            Some(p) => {
                if let Some(row) = owner_row {
                    let min_p = Phase::min_for_row(row);
                    if p < min_p {
                        findings.push(SchemaFinding::new(
                            file,
                            format!("{pfx}.first_phase"),
                            "journey-schema/phase-before-schedule-row",
                            format!(
                                "stage `{name}` first_phase `{p}` precedes `{owner_crate}` schedule row `{row}`"
                            ),
                        ));
                    }
                }
                p
            }
            None => {
                if !fp_raw.is_empty() {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.first_phase"),
                        "journey-schema/invalid-field",
                        format!("invalid stage first_phase `{fp_raw}` (expected M0..M6)"),
                    ));
                }
                Phase::M0
            }
        };
        let inputs = opt_str_array(tbl, "inputs", file, &format!("{pfx}.inputs"), findings);
        let input_set: BTreeSet<&str> = inputs.iter().map(String::as_str).collect();
        let produces = match tbl.get("produces") {
            None => {
                findings.push(SchemaFinding::new(
                    file,
                    format!("{pfx}.produces"),
                    "INV-WEDGE-02",
                    "stage missing required `produces` observables (no stubs)",
                ));
                Vec::new()
            }
            Some(v) => {
                let list = parse_str_array_val(v, file, &format!("{pfx}.produces"), true, findings);
                if list.is_empty() {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.produces"),
                        "INV-WEDGE-02",
                        format!("stage `{name}` has empty `produces` (INV-WEDGE-02: no stubs)"),
                    ));
                } else if list.iter().all(|obs| input_set.contains(obs.as_str())) {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.produces"),
                        "INV-WEDGE-02",
                        format!(
                            "stage `{name}` produces no observable absent from `inputs` (INV-WEDGE-02)"
                        ),
                    ));
                }
                list
            }
        };
        let allowed = parse_allowed_map(
            tbl,
            file,
            &pfx,
            &name,
            first_phase,
            has_nulls_and_foils,
            findings,
        );
        let profile_refusals =
            parse_profile_refusals(tbl, file, &pfx, &name, first_phase, profiles, findings);
        if !has_nulls_and_foils && !profile_refusals.is_empty() {
            findings.push(SchemaFinding::new(
                file,
                format!("{pfx}.profile_refusals"),
                "INV-WEDGE-06",
                format!("stage `{name}` allows a refusal without declared nulls and foils"),
            ));
        }
        let known_answer = match tbl.get("known_answer") {
            None => None,
            Some(v) => match v.as_str() {
                Some(ka) if is_valid_known_answer_id(ka) => Some(ka.to_string()),
                _ => {
                    findings.push(SchemaFinding::new(
                        file,
                        format!("{pfx}.known_answer"),
                        "journey-schema/invalid-field",
                        "invalid `known_answer` (expected `GF-<digits>[a-z]?`)",
                    ));
                    None
                }
            },
        };
        stages.push(JourneyStage {
            name,
            owner_crate,
            first_phase,
            inputs,
            produces,
            allowed,
            profile_refusals,
            known_answer,
        });
    }
    stages
}

/// `{ <profile> = { <phase> = ["Refused(<code>)", …] } }`: declared profiles only, no phase before the stage's first,
/// and only refusals, so no profile gains `Evaluated` or `Indeterminate` this way (BD-027.12).
fn parse_profile_refusals(
    tbl: &BTreeMap<String, TomlValue>,
    file: &str,
    pfx: &str,
    stage_name: &str,
    first_phase: Phase,
    profiles: &[String],
    findings: &mut Vec<SchemaFinding>,
) -> BTreeMap<String, BTreeMap<Phase, Vec<AllowedOutcome>>> {
    let mut out = BTreeMap::new();
    let Some(value) = tbl.get("profile_refusals") else {
        return out;
    };
    let mut bad = |at: &str, why: &str| {
        findings.push(SchemaFinding::new(
            file,
            format!("{pfx}.profile_refusals{at}"),
            "INV-WEDGE-03",
            format!("stage `{stage_name}`: {why}"),
        ));
    };
    let Some(by_profile) = value.as_table().filter(|t| !t.is_empty()) else {
        bad("", "`profile_refusals` must be a table of profiles");
        return out;
    };
    for (profile, phases) in by_profile {
        if !profiles.contains(profile) {
            bad(&format!(".{profile}"), "not a declared profile");
        }
        let Some(phases) = phases.as_table().filter(|t| !t.is_empty()) else {
            bad(&format!(".{profile}"), "expected a table of phases");
            continue;
        };
        let mut own = BTreeMap::new();
        for (key, list) in phases {
            let at = format!(".{profile}.{key}");
            let Some(phase) = Phase::parse(key).filter(|p| *p >= first_phase) else {
                bad(&at, "not a phase at or after the stage's first_phase");
                continue;
            };
            let refusals: Option<Vec<AllowedOutcome>> =
                list.as_array().filter(|l| !l.is_empty()).and_then(|l| {
                    l.iter()
                        .map(|v| {
                            v.as_str()
                                .and_then(AllowedOutcome::parse)
                                .filter(|o| matches!(o, AllowedOutcome::Refused(_)))
                        })
                        .collect()
                });
            match refusals {
                Some(refusals) => {
                    own.insert(phase, refusals);
                }
                None => bad(&at, "may list only Refused(FCHEM-<AREA>-<CODE>)"),
            }
        }
        out.insert(profile.clone(), own);
    }
    out
}

fn parse_allowed_map(
    tbl: &BTreeMap<String, TomlValue>,
    file: &str,
    pfx: &str,
    stage_name: &str,
    first_phase: Phase,
    has_nulls_and_foils: bool,
    findings: &mut Vec<SchemaFinding>,
) -> BTreeMap<Phase, Vec<AllowedOutcome>> {
    let mut allowed = BTreeMap::new();
    let Some(map) = tbl.get("allowed").and_then(TomlValue::as_table) else {
        findings.push(SchemaFinding::new(
            file,
            format!("{pfx}.allowed"),
            "INV-WEDGE-03",
            format!("stage `{stage_name}` missing explicit `allowed` outcomes map"),
        ));
        return allowed;
    };
    if map.is_empty() {
        findings.push(SchemaFinding::new(
            file,
            format!("{pfx}.allowed"),
            "INV-WEDGE-03",
            format!("stage `{stage_name}` has empty `allowed` outcomes map"),
        ));
        return allowed;
    }
    for (pk, val) in map {
        let Some(phase) = Phase::parse(pk) else {
            findings.push(SchemaFinding::new(
                file,
                format!("{pfx}.allowed.{pk}"),
                "INV-WEDGE-03",
                format!("unknown phase `{pk}` in `allowed`"),
            ));
            continue;
        };
        if phase < first_phase {
            findings.push(SchemaFinding::new(
                file,
                format!("{pfx}.allowed.{pk}"),
                "INV-WEDGE-03",
                format!(
                    "phase `{phase}` precedes stage `{stage_name}` first_phase `{first_phase}`"
                ),
            ));
        }
        let raw_list =
            parse_str_array_val(val, file, &format!("{pfx}.allowed.{pk}"), true, findings);
        if raw_list.is_empty() {
            findings.push(SchemaFinding::new(
                file,
                format!("{pfx}.allowed.{pk}"),
                "INV-WEDGE-03",
                format!("stage `{stage_name}` allowed list for `{phase}` cannot be empty"),
            ));
            continue;
        }
        let mut parsed = Vec::with_capacity(raw_list.len());
        for s in &raw_list {
            match AllowedOutcome::parse(s) {
                Some(out) => {
                    if !has_nulls_and_foils && out != AllowedOutcome::Indeterminate {
                        findings.push(SchemaFinding::new(
                            file,
                            format!("{pfx}.allowed.{pk}"),
                            "INV-WEDGE-06",
                            format!(
                                "stage `{stage_name}` allows `{out}` without declared nulls and foils (only `Indeterminate` allowed)"
                            ),
                        ));
                    }
                    parsed.push(out);
                }
                None => findings.push(SchemaFinding::new(
                    file,
                    format!("{pfx}.allowed.{pk}"),
                    "INV-WEDGE-03",
                    format!(
                        "invalid allowed outcome `{s}` (expected Evaluated, Indeterminate, or Refused(FCHEM-<AREA>-<CODE>))"
                    ),
                )),
            }
        }
        allowed.insert(phase, parsed);
    }
    if !allowed.contains_key(&first_phase) {
        findings.push(SchemaFinding::new(
            file,
            format!("{pfx}.allowed"),
            "INV-WEDGE-03",
            format!("stage `{stage_name}` `allowed` must declare its first_phase `{first_phase}`"),
        ));
    }
    allowed
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyTreeCheck {
    pub index: Option<JourneyIndex>,
    pub specs: Vec<JourneySpec>,
    pub findings: Vec<SchemaFinding>,
}

/// Validate `data/journeys/INDEX.toml`, directory layout, and every `*/journey.toml`.
pub fn check_journeys_tree(
    journeys_dir: &Path,
    schedule: &Schedule,
) -> Result<JourneyTreeCheck, String> {
    if !journeys_dir.is_dir() {
        return Err(format!(
            "journeys directory `{}` does not exist",
            journeys_dir.display()
        ));
    }
    let mut findings = Vec::new();
    let index_path = journeys_dir.join("INDEX.toml");
    let index_label = rel_display(journeys_dir, &index_path);
    let index = if index_path.is_file() {
        let raw = read_text(&index_path)?;
        match parse_and_validate_index(&index_label, &raw) {
            Ok(idx) => Some(idx),
            Err(fs) => {
                findings.extend(fs);
                None
            }
        }
    } else {
        findings.push(SchemaFinding::new(
            index_label,
            "INDEX.toml",
            "journey-layout/missing-file",
            "missing required `INDEX.toml`",
        ));
        None
    };

    let mut indexed_by_dir: BTreeMap<String, &JourneyIndexEntry> = BTreeMap::new();
    if let Some(ref idx) = index {
        let recipes = journeys_dir.join(&idx.recipes_dir);
        if !recipes.is_dir() {
            findings.push(SchemaFinding::new(
                "INDEX.toml",
                "meta.recipes_dir",
                "journey-layout/missing-dir",
                format!("missing recipes directory `{}`", idx.recipes_dir),
            ));
        }
        for entry in &idx.journeys {
            indexed_by_dir.insert(entry.dir.clone(), entry);
            let jdir = journeys_dir.join(&entry.dir);
            if !jdir.is_dir() {
                findings.push(SchemaFinding::new(
                    "INDEX.toml",
                    format!("journey.dir({})", entry.id),
                    "journey-layout/missing-dir",
                    format!("missing journey directory `{}`", entry.dir),
                ));
                continue;
            }
            for req in REQUIRED_JOURNEY_FILES {
                if !jdir.join(req).is_file() {
                    findings.push(SchemaFinding::new(
                        format!("{}/{req}", entry.dir),
                        *req,
                        "journey-layout/missing-file",
                        format!("missing required §37.2 file `{req}`"),
                    ));
                }
            }
            for req_dir in ["tasks", "expected"] {
                if !jdir.join(req_dir).is_dir() {
                    findings.push(SchemaFinding::new(
                        format!("{}/{req_dir}", entry.dir),
                        req_dir,
                        "journey-layout/missing-dir",
                        format!("missing required §37.2 directory `{req_dir}/`"),
                    ));
                }
            }
        }
    }

    let mut subdirs = Vec::new();
    for ent in std::fs::read_dir(journeys_dir)
        .map_err(|e| format!("read `{}`: {e}", journeys_dir.display()))?
    {
        let p = ent
            .map_err(|e| format!("iter `{}`: {e}", journeys_dir.display()))?
            .path();
        if p.is_dir() && p.join("journey.toml").is_file() {
            subdirs.push(p);
        }
    }
    subdirs.sort();

    let mut specs = Vec::new();
    for dir in subdirs {
        let dir_name = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let jpath = dir.join("journey.toml");
        let label = format!("{dir_name}/journey.toml");
        let raw = read_text(&jpath)?;
        match parse_and_validate_journey(&label, &raw, schedule) {
            Ok(spec) => {
                if let Some(entry) = indexed_by_dir.get(&dir_name) {
                    if spec.id != entry.id {
                        findings.push(SchemaFinding::new(
                            &label,
                            "id",
                            "journey-index/mismatch",
                            format!("journey id `{}` != INDEX.toml `{}`", spec.id, entry.id),
                        ));
                    }
                    if spec.flagship != entry.flagship {
                        findings.push(SchemaFinding::new(
                            &label,
                            "flagship",
                            "journey-index/mismatch",
                            format!(
                                "flagship `{}` != INDEX.toml `{}`",
                                spec.flagship, entry.flagship
                            ),
                        ));
                    }
                    if spec.cadence != entry.cadence {
                        findings.push(SchemaFinding::new(
                            &label,
                            "cadence",
                            "journey-index/mismatch",
                            format!(
                                "cadence `{}` != INDEX.toml `{}`",
                                spec.cadence, entry.cadence
                            ),
                        ));
                    }
                } else if index.is_some() {
                    findings.push(SchemaFinding::new(
                        "INDEX.toml",
                        format!("journey.dir({dir_name})"),
                        "journey-index/unlisted",
                        format!(
                            "`{dir_name}` holds a journey that INDEX.toml does not list, so no lane would run it"
                        ),
                    ));
                }
                for task_id in &spec.tasks {
                    let req_path = dir.join("tasks").join(format!("{task_id}.req"));
                    if !req_path.is_file() {
                        findings.push(SchemaFinding::new(
                            format!("{dir_name}/tasks/{task_id}.req"),
                            "tasks",
                            "journey-layout/missing-task-file",
                            format!("task `{task_id}` declared in journey.toml has no `.req` file"),
                        ));
                    }
                }
                specs.push(spec);
            }
            Err(fs) => findings.extend(fs),
        }
    }

    Ok(JourneyTreeCheck {
        index,
        specs,
        findings,
    })
}

fn rel_display(base: &Path, p: &Path) -> String {
    p.strip_prefix(base)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn req_str(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    file: &str,
    field: &str,
    missing_rule: &str,
    findings: &mut Vec<SchemaFinding>,
) -> Option<String> {
    match tbl.get(key) {
        None => {
            findings.push(SchemaFinding::new(
                file,
                field,
                missing_rule,
                format!("missing required string field `{key}`"),
            ));
            None
        }
        Some(v) => match v.as_str() {
            Some(s) if !s.trim().is_empty() => Some(s.to_string()),
            Some(_) => {
                findings.push(SchemaFinding::new(
                    file,
                    field,
                    "journey-schema/invalid-field",
                    format!("field `{key}` cannot be empty"),
                ));
                None
            }
            None => {
                findings.push(SchemaFinding::new(
                    file,
                    field,
                    "journey-schema/invalid-field",
                    format!("field `{key}` must be a string"),
                ));
                None
            }
        },
    }
}

fn req_pos_u64(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    file: &str,
    field: &str,
    findings: &mut Vec<SchemaFinding>,
) -> u64 {
    match tbl.get(key) {
        None => {
            findings.push(SchemaFinding::new(
                file,
                field,
                "journey-schema/missing-field",
                format!("missing required positive integer `{key}`"),
            ));
            0
        }
        Some(v) => match v.as_i64() {
            Some(n) if n > 0 => n as u64,
            _ => {
                findings.push(SchemaFinding::new(
                    file,
                    field,
                    "journey-schema/budget-envelope",
                    format!("`{key}` must be a positive integer"),
                ));
                0
            }
        },
    }
}

fn opt_str_array(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    file: &str,
    field: &str,
    findings: &mut Vec<SchemaFinding>,
) -> Vec<String> {
    match tbl.get(key) {
        None => Vec::new(),
        Some(v) => parse_str_array_val(v, file, field, true, findings),
    }
}

fn req_str_array(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    file: &str,
    field: &str,
    allow_empty: bool,
    missing_rule: &str,
    findings: &mut Vec<SchemaFinding>,
) -> Option<Vec<String>> {
    match tbl.get(key) {
        None => {
            findings.push(SchemaFinding::new(
                file,
                field,
                missing_rule,
                format!("missing required array field `{key}`"),
            ));
            None
        }
        Some(v) => Some(parse_str_array_val(v, file, field, allow_empty, findings)),
    }
}

fn parse_str_array_val(
    val: &TomlValue,
    file: &str,
    field: &str,
    allow_empty: bool,
    findings: &mut Vec<SchemaFinding>,
) -> Vec<String> {
    let Some(arr) = val.as_array() else {
        findings.push(SchemaFinding::new(
            file,
            field,
            "journey-schema/invalid-field",
            "expected array of strings",
        ));
        return Vec::new();
    };
    if !allow_empty && arr.is_empty() {
        findings.push(SchemaFinding::new(
            file,
            field,
            "journey-schema/invalid-field",
            "array must not be empty",
        ));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        match item.as_str() {
            Some(s) if !s.trim().is_empty() => out.push(s.to_string()),
            _ => findings.push(SchemaFinding::new(
                file,
                format!("{field}[{i}]"),
                "journey-schema/invalid-field",
                "expected non-empty string element",
            )),
        }
    }
    out
}

/// Format schema findings as a compact JSON array.
#[must_use]
pub fn schema_findings_json(findings: &[SchemaFinding]) -> String {
    let mut out = String::from("[");
    for (i, f) in findings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}", f.to_json_object());
    }
    out.push(']');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schedule() -> Schedule {
        Schedule::parse(include_str!("../../../registries/schedule.toml")).unwrap()
    }

    fn base_journey(nulls: &str, foils: &str, produces: &str, allowed: &str) -> String {
        format!(
            r#"
schema_version = "fchem.journey.v1"
id = "J-A-01"
flagship = "J-A"
cadence = "EveryMerge"
tasks = ["TASK-J-A-01-01"]
{nulls}
{foils}

[budget]
per_run_wall_s = 60
per_run_rss_mib = 1024
per_run_cores = 2
journey_total_wall_s = 180
journey_total_rss_mib = 2048
journey_total_cores = 2
retries_charged = true

[[stages]]
name = "recipe"
owner_crate = "fchem-formulation"
first_phase = "M0"
inputs = ["recipe.toml"]
produces = {produces}
{allowed}
"#
        )
    }

    #[test]
    fn valid_journey_passes_and_invariants_reject_defects() {
        let sched = schedule();
        let valid = base_journey(
            r#"nulls = ["NULL-0"]"#,
            r#"foils = "foils.toml""#,
            r#"["exact_simplex"]"#,
            r#"allowed = { M0 = ["Evaluated", "Refused(FCHEM-DUR-SERVICE-LIFE)"] }"#,
        );
        assert!(parse_and_validate_journey("ok.toml", &valid, &sched).is_ok());

        // INV-WEDGE-02: empty produces fails; producing only an input also fails.
        let empty_prod = base_journey(
            r#"nulls = ["NULL-0"]"#,
            r#"foils = "foils.toml""#,
            "[]",
            r#"allowed = { M0 = ["Evaluated"] }"#,
        );
        let errs = parse_and_validate_journey("stub.toml", &empty_prod, &sched).unwrap_err();
        assert!(errs.iter().any(|e| e.rule == "INV-WEDGE-02"));

        let identity_prod = base_journey(
            r#"nulls = ["NULL-0"]"#,
            r#"foils = "foils.toml""#,
            r#"["recipe.toml"]"#,
            r#"allowed = { M0 = ["Evaluated"] }"#,
        );
        let errs = parse_and_validate_journey("id.toml", &identity_prod, &sched).unwrap_err();
        assert!(errs.iter().any(|e| e.rule == "INV-WEDGE-02"));

        // INV-WEDGE-03: missing explicit allowed outcomes fails.
        let no_allowed = base_journey(
            r#"nulls = ["NULL-0"]"#,
            r#"foils = "foils.toml""#,
            r#"["exact_simplex"]"#,
            "",
        );
        let errs = parse_and_validate_journey("no_allow.toml", &no_allowed, &sched).unwrap_err();
        assert!(errs.iter().any(|e| e.rule == "INV-WEDGE-03"));

        // INV-WEDGE-06: missing nulls or foils fails non-Indeterminate, passes Indeterminate only.
        let no_nulls_eval = base_journey(
            "nulls = []",
            r#"foils = "foils.toml""#,
            r#"["exact_simplex"]"#,
            r#"allowed = { M0 = ["Evaluated"] }"#,
        );
        let errs = parse_and_validate_journey("nonull.toml", &no_nulls_eval, &sched).unwrap_err();
        assert!(errs.iter().any(|e| e.rule == "INV-WEDGE-06"));

        let no_foils_eval = base_journey(
            r#"nulls = ["NULL-0"]"#,
            "",
            r#"["exact_simplex"]"#,
            r#"allowed = { M0 = ["Refused(FCHEM-DUR-SERVICE-LIFE)"] }"#,
        );
        let errs = parse_and_validate_journey("nofoil.toml", &no_foils_eval, &sched).unwrap_err();
        assert!(errs.iter().any(|e| e.rule == "INV-WEDGE-06"));

        let no_nulls_indet = base_journey(
            "nulls = []",
            "",
            r#"["exact_simplex"]"#,
            r#"allowed = { M0 = ["Indeterminate"] }"#,
        );
        assert!(parse_and_validate_journey("indet.toml", &no_nulls_indet, &sched).is_ok());
    }

    #[test]
    fn profile_refusals_name_a_declared_profile_a_live_phase_and_only_refusals() {
        let sched = schedule();
        let parse = |own: &str, foils: &str| {
            let text = base_journey(
                "nulls = [\"NULL-0\"]\nprofiles = [\"synthetic\", \"real\"]",
                foils,
                r#"["exact_simplex"]"#,
                &format!("allowed = {{ M0 = [\"Evaluated\"] }}\nprofile_refusals = {own}"),
            );
            parse_and_validate_journey("refusals.toml", &text, &sched)
        };
        let good = r#"{ real = { M0 = ["Refused(FCHEM-DATA-RIGHTS-PURPOSE)"] } }"#;
        let foils = r#"foils = "foils.toml""#;
        let spec = parse(good, foils).expect("a declared profile's refusal");
        assert_eq!(
            spec.stages[0].profile_refusals["real"][&Phase::M0],
            [AllowedOutcome::Refused("FCHEM-DATA-RIGHTS-PURPOSE".into())]
        );
        assert_eq!(
            spec.stages[0].allowed[&Phase::M0],
            [AllowedOutcome::Evaluated]
        );
        for own in [
            r#"{ reel = { M0 = ["Refused(FCHEM-DATA-RIGHTS-PURPOSE)"] } }"#,
            r#"{ real = { M9 = ["Refused(FCHEM-DATA-RIGHTS-PURPOSE)"] } }"#,
            r#"{ real = { M0 = ["Evaluated"] } }"#,
            r#"{ real = { M0 = ["Indeterminate"] } }"#,
            r#"{ real = { M0 = ["Refused(nonsense)"] } }"#,
            r#"{ real = { M0 = [] } }"#,
            r#"{ real = {} }"#,
            r#"{}"#,
            r#""real""#,
        ] {
            let errs = parse(own, foils).expect_err(own);
            assert!(
                errs.iter().any(|e| e.field.contains("profile_refusals")),
                "{own}: {errs:?}"
            );
        }
    }

    #[test]
    fn profiles_are_unique_kebab_case_names() {
        let sched = schedule();
        let with = |profiles: &str| {
            base_journey(
                &format!("nulls = [\"NULL-0\"]\n{profiles}"),
                r#"foils = "foils.toml""#,
                r#"["exact_simplex"]"#,
                r#"allowed = { M0 = ["Evaluated"] }"#,
            )
        };
        let ok = parse_and_validate_journey(
            "ok.toml",
            &with(r#"profiles = ["known-answer", "real-anchor", "r2"]"#),
            &sched,
        )
        .expect("declared profiles");
        assert_eq!(ok.profiles, ["known-answer", "real-anchor", "r2"]);
        let none = parse_and_validate_journey("none.toml", &with(""), &sched).expect("no profiles");
        assert!(none.profiles.is_empty());
        for bad in [
            r#"profiles = ["known-answer", "known-answer"]"#,
            r#"profiles = ["Known-Answer"]"#,
            r#"profiles = ["known_answer"]"#,
            r#"profiles = ["-lead"]"#,
            r#"profiles = ["trail-"]"#,
            r#"profiles = ["a/b"]"#,
            r#"profiles = [""]"#,
            r#"profiles = "known-answer""#,
        ] {
            let errs = parse_and_validate_journey("bad.toml", &with(bad), &sched).expect_err(bad);
            assert!(
                errs.iter()
                    .any(|e| e.field.starts_with("profiles")
                        && e.rule == "journey-schema/invalid-field"),
                "{bad}: {errs:?}"
            );
        }
    }

    #[test]
    fn canonical_refusal_code_rejects_aliases_and_bad_areas() {
        assert!(is_canonical_refusal_code("FCHEM-DUR-SERVICE-LIFE"));
        assert!(is_canonical_refusal_code("FCHEM-WK-NOT-ADMITTED"));
        assert!(!is_canonical_refusal_code("FCHEM-REF-402"));
        assert!(!is_canonical_refusal_code("FCHEM-WK-UNAVAILABLE"));
        assert!(!is_canonical_refusal_code("FCHEM-FAKE-CODE"));
        assert!(!is_canonical_refusal_code("FCHEM-DUR-lower"));
    }
}

//! Tiers, `data/chemreg/licence-map.toml`, `data/chemreg/source-register.toml` and the licence-text detectors the
//! checks share (BD-054.01, BD-054.02; plan §33.2, §33.3, INV-DATA-08, INV-DATA-09).
//!
//! xtask is std-only (BD-017) and cannot link `fchem-packs`, so this module re-reads the committed files with the
//! workspace's own TOML reader ([`crate::registry_toml`]): tables, arrays of tables, inline tables, strings, integers,
//! booleans and arrays. Anything outside that subset (a float, a date, a multi-line string) is a typed parse error
//! naming the line, and the check that needed the file fails closed.
//!
//! Resolution follows the map's header and `fchem-packs`'s `licence::map` (BD-052.02): a row's tier is its
//! `proposed_tier` only when at least two distinct curators attribute it, each with a non-blank rationale; any other
//! row, and any string not byte-equal to a key, is T-QUARANTINE. The `redistribution permitted <terms>` record of a
//! manifest is never an input here (INV-DATA-08; §33.1): nothing in this module accepts it.
//!
//! An attribution is a recorded attribution, never an authenticated signature (§47.3, §47.7 rule 4): the map's BLAKE3
//! digest gives integrity, not identity, and nothing here holds a key.

use std::collections::{BTreeMap, BTreeSet};

use crate::registry_toml::{TomlValue, parse_toml};

/// The four §33.2 tiers, by their display codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Open,
    ShareAlike,
    Facts,
    Quarantine,
}

impl Tier {
    pub const ALL: [Self; 4] = [Self::Open, Self::ShareAlike, Self::Facts, Self::Quarantine];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Open => "T-OPEN",
            Self::ShareAlike => "T-SHAREALIKE",
            Self::Facts => "T-FACTS",
            Self::Quarantine => "T-QUARANTINE",
        }
    }

    /// Exact display code only: no case or whitespace folding.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.code() == code)
    }

    /// Redistributable in some form (everything but T-QUARANTINE).
    #[must_use]
    pub const fn redistributable(self) -> bool {
        !matches!(self, Self::Quarantine)
    }
}

/// One curator attribution on a map row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution {
    pub curator: String,
    pub rationale: String,
}

/// One `[[row]]` of the licence map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapRow {
    pub licence: String,
    pub proposed_tier: Tier,
    pub conditions: String,
    pub attributions: Vec<Attribution>,
}

impl MapRow {
    /// Distinct curators carrying a non-blank rationale. Names are trimmed before the dedup, so one curator with a
    /// stray space is one signature; case is kept ("Two curators sign each row", §33.3, names no case rule; lead
    /// ruling J6).
    #[must_use]
    pub fn signatures(&self) -> usize {
        self.attributions
            .iter()
            .filter(|a| !a.rationale.trim().is_empty() && !a.curator.trim().is_empty())
            .map(|a| a.curator.trim())
            .collect::<BTreeSet<_>>()
            .len()
    }
}

/// How a verbatim licence string resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// Two or more distinct attributed curators: the proposed tier applies.
    Applied,
    /// A row exists without two distinct attributed curators: T-QUARANTINE (INV-DATA-09).
    Unsigned,
    /// No row is byte-equal to the string: T-QUARANTINE (INV-DATA-09).
    Unmapped,
}

impl Resolution {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Unsigned => "unsigned",
            Self::Unmapped => "unmapped",
        }
    }
}

/// The parsed licence map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenceMap {
    rows: BTreeMap<String, MapRow>,
}

/// The map's schema line value.
pub const MAP_SCHEMA: &str = "fchem.licence-map.v1";
/// The register's schema line value.
pub const REGISTER_SCHEMA: &str = "fchem.source-register.v1";

fn str_field<'a>(
    t: &'a BTreeMap<String, TomlValue>,
    key: &str,
    what: &str,
) -> Result<&'a str, String> {
    t.get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| format!("{what}: no string `{key}`"))
}

fn opt_str<'a>(t: &'a BTreeMap<String, TomlValue>, key: &str) -> &'a str {
    t.get(key).and_then(TomlValue::as_str).unwrap_or("")
}

fn tables<'a>(
    doc: &'a BTreeMap<String, TomlValue>,
    name: &str,
) -> Result<Vec<&'a BTreeMap<String, TomlValue>>, String> {
    match doc.get(name) {
        None => Ok(Vec::new()),
        Some(v) => v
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

fn parse_doc(text: &str) -> Result<BTreeMap<String, TomlValue>, String> {
    parse_toml(text).map_err(|e| format!("TOML outside the reader's subset or malformed: {e}"))
}

impl LicenceMap {
    /// Parse the committed map. Refuses a wrong schema, a default tier other than T-QUARANTINE, an unknown tier code,
    /// a row without a string `conditions`, a duplicate licence key, a malformed attribution, or TOML outside the
    /// reader's subset.
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = parse_doc(text)?;
        if doc.get("schema").and_then(TomlValue::as_str) != Some(MAP_SCHEMA) {
            return Err(format!("schema is not `{MAP_SCHEMA}`"));
        }
        if doc.get("default_tier").and_then(TomlValue::as_str) != Some(Tier::Quarantine.code()) {
            return Err("default_tier must be T-QUARANTINE (INV-DATA-09)".to_owned());
        }
        let mut rows = BTreeMap::new();
        for t in tables(&doc, "row")? {
            let licence = str_field(t, "licence", "[[row]]")?.to_owned();
            let tier_code = str_field(t, "proposed_tier", "[[row]]")?;
            let proposed_tier = Tier::parse(tier_code)
                .ok_or_else(|| format!("[[row]] {licence:?}: unknown tier `{tier_code}`"))?;
            let mut attributions = Vec::new();
            if let Some(v) = t.get("attributions") {
                let items = v.as_array().ok_or_else(|| {
                    format!("[[row]] {licence:?}: `attributions` is not an array")
                })?;
                for item in items {
                    let a = item.as_table().ok_or_else(|| {
                        format!("[[row]] {licence:?}: an attribution is not a table")
                    })?;
                    attributions.push(Attribution {
                        curator: str_field(a, "curator", "attribution")?.to_owned(),
                        rationale: str_field(a, "rationale", "attribution")?.to_owned(),
                    });
                }
            }
            // Required, as `fchem-packs`' map reader requires it: an absent or non-string `conditions` read as "" would
            // drop a row's jurisdiction condition, so a §33.3 jurisdiction row would expect T-OPEN (fail-open).
            let row = MapRow {
                licence: licence.clone(),
                proposed_tier,
                conditions: str_field(t, "conditions", "[[row]]")?.to_owned(),
                attributions,
            };
            if rows.insert(licence.clone(), row).is_some() {
                return Err(format!("duplicate licence key {licence:?}"));
            }
        }
        Ok(Self { rows })
    }

    /// Build a map from rows (tests and generators). Duplicate keys keep the last row.
    #[must_use]
    pub fn from_rows(rows: impl IntoIterator<Item = MapRow>) -> Self {
        Self {
            rows: rows.into_iter().map(|r| (r.licence.clone(), r)).collect(),
        }
    }

    /// Resolve a verbatim licence string (no whitespace, case or Unicode normalisation).
    #[must_use]
    pub fn resolve(&self, licence: &str) -> (Tier, Resolution, Option<&MapRow>) {
        match self.rows.get(licence) {
            None => (Tier::Quarantine, Resolution::Unmapped, None),
            Some(row) if row.signatures() >= 2 => {
                (row.proposed_tier, Resolution::Applied, Some(row))
            }
            Some(row) => (Tier::Quarantine, Resolution::Unsigned, Some(row)),
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &MapRow> {
        self.rows.values()
    }
}

/// One `[[source]]` of the candidate-source register (BD-013.02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub locator: String,
    pub doi: String,
    pub licence: String,
    pub proposed_tier: Tier,
    pub evidence_blake3: String,
    pub quarantine_reason: String,
    /// Every string value of the row, for the hard-reject scan.
    pub text: Vec<String>,
}

impl Source {
    /// The register's own rule: the proposed tier applies only when licence evidence is hashed and no quarantine
    /// reason is recorded; otherwise T-QUARANTINE (fail-closed; INV-DATA-09).
    #[must_use]
    pub fn effective_tier(&self) -> Tier {
        if self.evidence_blake3.trim().is_empty() || !self.quarantine_reason.trim().is_empty() {
            Tier::Quarantine
        } else {
            self.proposed_tier
        }
    }

    /// Identifying strings a citation or provenance record may carry: the DOI and the locator (lower-cased).
    #[must_use]
    pub fn identifiers(&self) -> Vec<String> {
        let mut out = Vec::new();
        for s in [&self.doi, &self.locator] {
            let s = s.trim().to_lowercase();
            let bare = s
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_start_matches("doi.org/")
                .trim_end_matches('/')
                .to_owned();
            if bare.len() >= 8 {
                out.push(bare);
            }
        }
        out
    }
}

/// A `[[rejected]]` row: a hard-rejected source recorded as never registered for use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub name: String,
}

/// The parsed register.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceRegister {
    pub sources: Vec<Source>,
    pub rejected: Vec<Rejected>,
}

fn all_strings(v: &TomlValue, out: &mut Vec<String>) {
    match v {
        TomlValue::String(s) => out.push(s.clone()),
        TomlValue::Array(items) => items.iter().for_each(|i| all_strings(i, out)),
        TomlValue::Table(t) => t.values().for_each(|i| all_strings(i, out)),
        TomlValue::Integer(_) | TomlValue::Bool(_) => {}
    }
}

impl SourceRegister {
    /// Parse the register; refuses a wrong schema, a row without id or tier, an unknown tier, a duplicate id, or TOML
    /// outside the subset. Hard rejects are not refused here: the harness refuses them as findings (BD-054.01).
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = parse_doc(text)?;
        if doc.get("schema").and_then(TomlValue::as_str) != Some(REGISTER_SCHEMA) {
            return Err(format!("schema is not `{REGISTER_SCHEMA}`"));
        }
        let mut reg = Self::default();
        let mut ids = BTreeSet::new();
        for t in tables(&doc, "source")? {
            let id = str_field(t, "id", "[[source]]")?.to_owned();
            let code = str_field(t, "proposed_tier", "[[source]]")?;
            let proposed_tier = Tier::parse(code)
                .ok_or_else(|| format!("[[source]] {id}: unknown tier `{code}`"))?;
            if !ids.insert(id.clone()) {
                return Err(format!("duplicate source id `{id}`"));
            }
            let mut text = Vec::new();
            t.values().for_each(|v| all_strings(v, &mut text));
            reg.sources.push(Source {
                name: opt_str(t, "name").to_owned(),
                locator: opt_str(t, "locator").to_owned(),
                doi: opt_str(t, "doi").to_owned(),
                licence: opt_str(t, "licence").to_owned(),
                evidence_blake3: opt_str(t, "evidence_blake3").to_owned(),
                quarantine_reason: opt_str(t, "quarantine_reason").to_owned(),
                proposed_tier,
                text,
                id,
            });
        }
        for t in tables(&doc, "rejected")? {
            reg.rejected.push(Rejected {
                name: str_field(t, "name", "[[rejected]]")?.to_owned(),
            });
        }
        Ok(reg)
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|s| s.id == id)
    }
}

/// Lower-cased alphanumeric words of `text`.
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// `true` when `seq` occurs as consecutive words of `ws`.
#[must_use]
pub fn has_seq(ws: &[String], seq: &[&str]) -> bool {
    !seq.is_empty()
        && ws
            .windows(seq.len())
            .any(|w| w.iter().zip(seq).all(|(a, b)| a == b))
}

/// The §33.2 hard rejects, by display name.
pub const HARD_REJECTS: [&str; 4] = ["PoLyInfo", "MatWeb", "CAMPUS", "UL Prospector"];

/// A hard-rejected source named in `text` (§33.2). Matches lower-cased alphanumeric words like `fchem-packs`'s
/// `HardReject::detect`, and fails closed the same way: an unrelated word `campus` also matches.
#[must_use]
pub fn hard_reject(text: &str) -> Option<&'static str> {
    let ws = words(text);
    let has = |w: &str| ws.iter().any(|x| x == w);
    if has("polyinfo") {
        Some("PoLyInfo")
    } else if has("matweb") {
        Some("MatWeb")
    } else if has("campus") || has("campusplastics") {
        Some("CAMPUS")
    } else if has("ulprospector") || has_seq(&ws, &["ul", "prospector"]) {
        Some("UL Prospector")
    } else {
        None
    }
}

/// Restricted terms a licence string can carry (§33.2: T-QUARANTINE admits "NIST SRD, NC or ND terms").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Restricted {
    NonCommercial,
    NoDerivatives,
    NistSrd,
}

impl Restricted {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::NonCommercial => "NC (non-commercial)",
            Self::NoDerivatives => "ND (no derivatives)",
            Self::NistSrd => "NIST SRD",
        }
    }

    /// Tiers §33.2 allows for a licence carrying the term: NC and ND only T-QUARANTINE; NIST SRD T-FACTS or
    /// T-QUARANTINE (never T-OPEN, DR-X2-12; OPEN-DATA-01).
    #[must_use]
    pub const fn admits(self, tier: Tier) -> bool {
        match self {
            Self::NonCommercial | Self::NoDerivatives => matches!(tier, Tier::Quarantine),
            Self::NistSrd => matches!(tier, Tier::Facts | Tier::Quarantine),
        }
    }
}

/// Every restricted term named in `text` (word-level, fail-closed, as `fchem-packs`'s NL-04 lint reads licences).
#[must_use]
pub fn restricted(text: &str) -> Vec<Restricted> {
    let ws = words(text);
    let has = |w: &str| ws.iter().any(|x| x == w);
    let mut out = Vec::new();
    if has("nc") || has("noncommercial") || has_seq(&ws, &["non", "commercial"]) {
        out.push(Restricted::NonCommercial);
    }
    if has("nd")
        || has("noderivatives")
        || has("noderivs")
        || has("noderivative")
        || has_seq(&ws, &["no", "derivatives"])
        || has_seq(&ws, &["no", "derivs"])
        || has_seq(&ws, &["no", "derivative"])
    {
        out.push(Restricted::NoDerivatives);
    }
    if has("srd")
        || has("nistsrd")
        || has_seq(&ws, &["standard", "reference", "data"])
        || has_seq(&ws, &["standard", "reference", "database"])
    {
        out.push(Restricted::NistSrd);
    }
    out
}

/// A citation naming NIST SRD or SRM-certificate terms (§33.3 row 3: such packs resolve per pack to T-FACTS): the
/// word `SRD`, `SRM` or `NISTSRD`, or "standard reference data", "standard reference database" or "standard
/// reference material" (word-level, as `fchem-packs` NL-04 reads it).
#[must_use]
pub fn names_srd_or_srm(text: &str) -> bool {
    let ws = words(text);
    ws.iter()
        .any(|w| w == "srd" || w == "srm" || w == "nistsrd")
        || ["data", "database", "material"]
            .iter()
            .any(|last| has_seq(&ws, &["standard", "reference", last]))
}

/// TRC ThermoML named (OPEN-DATA-01).
#[must_use]
pub fn names_thermoml(text: &str) -> bool {
    words(text).iter().any(|w| w == "thermoml")
}

/// NeurIPS Open Polymer Prediction 2025 or a QM9 mirror named (OPEN-DATA-02).
#[must_use]
pub fn names_open_data_02(text: &str) -> bool {
    let ws = words(text);
    ws.iter().any(|w| w == "qm9")
        || (ws.iter().any(|w| w == "neurips") && ws.iter().any(|w| w == "polymer"))
}

/// Share-alike terms (`CC-BY-SA-*`, "ShareAlike").
#[must_use]
pub fn share_alike(text: &str) -> bool {
    let ws = words(text);
    ws.iter()
        .any(|w| w == "sa" || w == "sharealike" || w == "ccbysa")
        || has_seq(&ws, &["share", "alike"])
}

/// A Creative Commons Attribution licence of any flavour.
#[must_use]
pub fn cc_by(text: &str) -> bool {
    let ws = words(text);
    has_seq(&ws, &["cc", "by"])
        || ws.iter().any(|w| w == "ccby")
        || has_seq(&ws, &["creative", "commons", "attribution"])
}

/// The PolyMetriX pin (OPEN-DATA-05 default: record 15210035 by md5).
pub const POLYMETRIX_MD5: &str = "833ca70192089b0613b3292394b91c57";

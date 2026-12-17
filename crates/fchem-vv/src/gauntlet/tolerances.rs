//! `fchem-gate-tolerances.toml` (BD-058.03; plan §48.13; INV-VV-02): every gate bound is read from this file, never
//! a literal in a test. Entries are keyed `[gate."<id>"]` or per arm `[gate."<id>".arm."<arm>"]` and declare
//! `semantics`:
//! - `exact`: `quantity`, `bound = 0` (immutable) and `history`;
//! - `numerical`: `quantity`, `bound`, `error_enclosure`, `honest_residual`, `planted_residual`, `margin_class`,
//!   `history`, and optionally `detection_floor` with `floor_evidence` (FW-60.01; both or neither);
//! - `statistical`: `accept_max_honest_failures`, `oc_record`, `history`.
//!
//! The reader refuses a missing or unknown field, an unknown gate, an `exact` bound other than 0, a `numerical` bound
//! that does not separate its honest and planted residuals, that sits less than a decade above its error enclosure,
//! or whose declared `margin_class` disagrees with §48.13's rule, and a detection floor that [`super::floor::check_floor`]
//! refuses. History beads are `BD-<n>[.<m>]` or `FW-<n>[.<m>]`. Thresholds are TARGETs calibrated at M0 between honest
//! and planted residuals (OPEN-VV-08); policing later changes (CGR-05, the ratchet) is BD-060's.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::GateId;
use super::toml::{self, Value};

/// The schema line every tolerance file carries.
pub const SCHEMA: &str = "franken-chemistry-gate-tolerances-v1";

/// The committed file, embedded so every gate reads the same bytes on every host.
pub const COMMITTED_TOML: &str = include_str!("../../fchem-gate-tolerances.toml");

/// The key of one tolerance entry: a gate, and an arm when the gate's arms carry separate bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TolKey {
    /// The gate.
    pub gate: GateId,
    /// The arm, for a per-arm entry.
    pub arm: Option<&'static str>,
}

impl TolKey {
    /// A gate-level key.
    #[must_use]
    pub const fn gate(gate: GateId) -> TolKey {
        TolKey { gate, arm: None }
    }

    /// A per-arm key.
    #[must_use]
    pub const fn arm(gate: GateId, arm: &'static str) -> TolKey {
        TolKey {
            gate,
            arm: Some(arm),
        }
    }
}

impl std::fmt::Display for TolKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.arm {
            Some(a) => write!(f, "gate.{:?}.arm.{a:?}", self.gate.as_str()),
            None => write!(f, "gate.{:?}", self.gate.as_str()),
        }
    }
}

/// `wide` or `thin-margin` (§48.13: under two decades between the honest and planted sides is thin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarginClass {
    /// At least a decade on each side of the bound.
    Wide,
    /// Less than that; the gate's row cannot be `live_default`.
    ThinMargin,
}

impl MarginClass {
    /// The file spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            MarginClass::Wide => "wide",
            MarginClass::ThinMargin => "thin-margin",
        }
    }

    /// §48.13's rule: `wide` when the bound sits at least a decade above the honest residual and the error enclosure
    /// and at least a decade below the planted residual; otherwise `thin-margin`.
    #[must_use]
    pub fn classify(bound: f64, error_enclosure: f64, honest: f64, planted: f64) -> MarginClass {
        let ten = 10.0;
        if bound >= ten * honest.max(error_enclosure) && planted >= ten * bound {
            MarginClass::Wide
        } else {
            MarginClass::ThinMargin
        }
    }
}

/// One `history` row `{ change, phase, bead, evidence }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    /// What changed (`initial` for the first row).
    pub change: String,
    /// The phase, e.g. `M0`.
    pub phase: String,
    /// The bead that made the change, `BD-<n>[.<m>]` or `FW-<n>[.<m>]`.
    pub bead: String,
    /// The evidence: a test path or record.
    pub evidence: String,
}

/// An entry's semantics with its §48.13 fields.
#[derive(Debug, Clone, PartialEq)]
pub enum Semantics {
    /// An identity that holds exactly or bitwise; the bound is 0 and never changes.
    Exact {
        /// What is compared.
        quantity: String,
    },
    /// A bound justified by a declared error enclosure.
    Numerical {
        /// What is compared.
        quantity: String,
        /// The acceptance bound.
        bound: f64,
        /// The declared error enclosure of `quantity` on honest code.
        error_enclosure: f64,
        /// The honest residual the bound was calibrated against.
        honest_residual: f64,
        /// The planted residual the bound was calibrated against.
        planted_residual: f64,
        /// Declared margin class; must agree with [`MarginClass::classify`].
        margin_class: MarginClass,
        /// The measured detection floor and the test that measures it (FW-60.01).
        detection_floor: Option<DetectionFloor>,
    },
    /// The acceptance region of a stochastic or empirical gate.
    Statistical {
        /// Accept at most this many honest failures over the registered seeds.
        accept_max_honest_failures: u64,
        /// The OC record (null and alternative operating characteristics; CGR-80).
        oc_record: String,
    },
}

impl Semantics {
    /// `exact`, `numerical` or `statistical`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Semantics::Exact { .. } => "exact",
            Semantics::Numerical { .. } => "numerical",
            Semantics::Statistical { .. } => "statistical",
        }
    }
}

/// The smallest planted-defect magnitude a numerical gate was seen to detect ([`super::floor`]).
#[derive(Debug, Clone, PartialEq)]
pub struct DetectionFloor {
    /// The floor, in the units of the entry's `quantity`.
    pub magnitude: f64,
    /// The test that sweeps the planted defect and measures the floor.
    pub evidence: String,
}

/// One tolerance entry.
#[derive(Debug, Clone, PartialEq)]
pub struct TolEntry {
    /// Semantics and fields.
    pub semantics: Semantics,
    /// The change history, oldest first; never edited (CGR-05).
    pub history: Vec<HistoryRow>,
}

impl TolEntry {
    /// The acceptance bound a residual is compared with: 0 for `exact`; `bound` for `numerical`;
    /// `accept_max_honest_failures` for `statistical`.
    #[must_use]
    pub fn bound(&self) -> f64 {
        match &self.semantics {
            Semantics::Exact { .. } => 0.0,
            Semantics::Numerical { bound, .. } => *bound,
            Semantics::Statistical {
                accept_max_honest_failures,
                ..
            } => *accept_max_honest_failures as f64,
        }
    }

    /// The error enclosure of a `numerical` entry.
    #[must_use]
    pub fn error_enclosure(&self) -> Option<f64> {
        match &self.semantics {
            Semantics::Numerical {
                error_enclosure, ..
            } => Some(*error_enclosure),
            _ => None,
        }
    }
}

/// A tolerance-file refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TolError {
    /// 1-based line of the offending table or entry (0 for the whole file).
    pub line: usize,
    /// The entry key, when known.
    pub key: Option<String>,
    /// What is wrong.
    pub detail: String,
}

impl std::fmt::Display for TolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.key {
            Some(k) => write!(f, "line {} [{k}]: {}", self.line, self.detail),
            None => write!(f, "line {}: {}", self.line, self.detail),
        }
    }
}

impl std::error::Error for TolError {}

/// The parsed file: entries keyed by gate and optional arm.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ToleranceFile {
    entries: BTreeMap<(GateId, Option<String>), TolEntry>,
}

fn field<'a>(entries: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    entries.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn is_bead(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("BD-").or_else(|| s.strip_prefix("FW-")) else {
        return false;
    };
    let mut parts = rest.split('.');
    let digits =
        |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let first = digits(parts.next());
    match parts.next() {
        None => first,
        Some(sub) => first && digits(Some(sub)) && parts.next().is_none(),
    }
}

fn is_arm_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl ToleranceFile {
    /// The committed file.
    pub fn committed() -> Result<ToleranceFile, TolError> {
        ToleranceFile::parse(COMMITTED_TOML)
    }

    /// Parse and validate a tolerance file.
    pub fn parse(text: &str) -> Result<ToleranceFile, TolError> {
        let doc = toml::parse(text).map_err(|e| TolError {
            line: e.line,
            key: None,
            detail: e.detail,
        })?;
        match doc.root.as_slice() {
            [(k, Value::Str(s))] if k == "schema" && s == SCHEMA => {}
            _ => {
                return Err(TolError {
                    line: 0,
                    key: None,
                    detail: format!("the root must hold exactly `schema = \"{SCHEMA}\"`"),
                });
            }
        }
        let mut entries = BTreeMap::new();
        for t in &doc.tables {
            let key_text = t.path.join(".");
            let fail = |detail: String| TolError {
                line: t.line,
                key: Some(key_text.clone()),
                detail,
            };
            if t.array {
                return Err(fail("the tolerance file has no arrays of tables".into()));
            }
            let (gate_text, arm) = match t.path.as_slice() {
                [g, id] if g == "gate" => (id.as_str(), None),
                [g, id, a, arm] if g == "gate" && a == "arm" => (id.as_str(), Some(arm.clone())),
                _ => {
                    return Err(fail(
                        "a table is `[gate.\"<id>\"]` or `[gate.\"<id>\".arm.\"<arm>\"]`".into(),
                    ));
                }
            };
            let gate = GateId::parse(gate_text).map_err(|e| fail(e.to_string()))?;
            if let Some(a) = &arm
                && !is_arm_name(a)
            {
                return Err(fail(format!("arm name `{a}` is not [a-z0-9-]+")));
            }
            let entry = parse_entry(&t.entries).map_err(fail)?;
            entries.insert((gate, arm), entry);
        }
        Ok(ToleranceFile { entries })
    }

    /// The entry for `key`, if any.
    #[must_use]
    pub fn get(&self, key: &TolKey) -> Option<&TolEntry> {
        self.entries.get(&(key.gate, key.arm.map(str::to_owned)))
    }

    /// Every entry, in key order.
    pub fn entries(&self) -> impl Iterator<Item = (GateId, Option<&str>, &TolEntry)> {
        self.entries.iter().map(|((g, a), e)| (*g, a.as_deref(), e))
    }

    /// Insert (or replace) an entry; used to build files to render.
    pub fn insert(&mut self, gate: GateId, arm: Option<String>, entry: TolEntry) {
        self.entries.insert((gate, arm), entry);
    }

    /// Render the file so that [`ToleranceFile::parse`] reads back an equal file.
    #[must_use]
    pub fn render(&self) -> String {
        let mut s = format!("schema = {}\n", toml::quote(SCHEMA));
        for ((gate, arm), e) in &self.entries {
            s.push('\n');
            match arm {
                Some(a) => {
                    let _ = writeln!(
                        s,
                        "[gate.{}.arm.{}]",
                        toml::quote(gate.as_str()),
                        toml::quote(a)
                    );
                }
                None => {
                    let _ = writeln!(s, "[gate.{}]", toml::quote(gate.as_str()));
                }
            }
            s.push_str(&render_entry(e));
        }
        s
    }
}

fn render_entry(e: &TolEntry) -> String {
    let mut s = format!("semantics = {}\n", toml::quote(e.semantics.name()));
    match &e.semantics {
        Semantics::Exact { quantity } => {
            let _ = writeln!(s, "quantity = {}\nbound = 0", toml::quote(quantity));
        }
        Semantics::Numerical {
            quantity,
            bound,
            error_enclosure,
            honest_residual,
            planted_residual,
            margin_class,
            detection_floor,
        } => {
            let _ = writeln!(
                s,
                "quantity = {}\nbound = {}\nerror_enclosure = {}\nhonest_residual = {}\nplanted_residual = {}\n\
                 margin_class = {}",
                toml::quote(quantity),
                toml::float(*bound),
                toml::float(*error_enclosure),
                toml::float(*honest_residual),
                toml::float(*planted_residual),
                toml::quote(margin_class.as_str())
            );
            if let Some(floor) = detection_floor {
                let _ = writeln!(
                    s,
                    "detection_floor = {}\nfloor_evidence = {}",
                    toml::float(floor.magnitude),
                    toml::quote(&floor.evidence)
                );
            }
        }
        Semantics::Statistical {
            accept_max_honest_failures,
            oc_record,
        } => {
            let _ = writeln!(
                s,
                "accept_max_honest_failures = {accept_max_honest_failures}\noc_record = {}",
                toml::quote(oc_record)
            );
        }
    }
    let rows: Vec<String> = e
        .history
        .iter()
        .map(|h| {
            format!(
                "{{ change = {}, phase = {}, bead = {}, evidence = {} }}",
                toml::quote(&h.change),
                toml::quote(&h.phase),
                toml::quote(&h.bead),
                toml::quote(&h.evidence)
            )
        })
        .collect();
    let _ = writeln!(s, "history = [\n  {},\n]", rows.join(",\n  "));
    s
}

fn string_field(entries: &[(String, Value)], name: &str) -> Result<String, String> {
    match field(entries, name) {
        Some(Value::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
        Some(_) => Err(format!("`{name}` must be a non-empty string")),
        None => Err(format!("missing required field `{name}`")),
    }
}

fn number_field(entries: &[(String, Value)], name: &str) -> Result<f64, String> {
    let v = match field(entries, name) {
        Some(Value::Float(f)) => *f,
        Some(Value::Int(i)) => *i as f64,
        Some(_) => return Err(format!("`{name}` must be a number")),
        None => return Err(format!("missing required field `{name}`")),
    };
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("`{name}` must be finite and non-negative"))
    }
}

fn history_field(entries: &[(String, Value)]) -> Result<Vec<HistoryRow>, String> {
    let Some(v) = field(entries, "history") else {
        return Err("missing required field `history`".into());
    };
    let Value::Array(rows) = v else {
        return Err("`history` must be an array of inline tables".into());
    };
    if rows.is_empty() {
        return Err("`history` needs at least its initial row".into());
    }
    rows.iter()
        .map(|r| {
            let Value::Table(t) = r else {
                return Err("each `history` row is an inline table".to_owned());
            };
            for (k, _) in t {
                if !["change", "phase", "bead", "evidence"].contains(&k.as_str()) {
                    return Err(format!("unknown `history` field `{k}`"));
                }
            }
            let row = HistoryRow {
                change: string_field(t, "change")?,
                phase: string_field(t, "phase")?,
                bead: string_field(t, "bead")?,
                evidence: string_field(t, "evidence")?,
            };
            if !is_bead(&row.bead) {
                return Err(format!(
                    "history bead `{}` is not BD-<n>[.<m>] or FW-<n>[.<m>]",
                    row.bead
                ));
            }
            Ok(row)
        })
        .collect()
}

fn parse_entry(entries: &[(String, Value)]) -> Result<TolEntry, String> {
    let semantics = string_field(entries, "semantics")?;
    let allowed: &[&str] = match semantics.as_str() {
        "exact" => &["semantics", "quantity", "bound", "history"],
        "numerical" => &[
            "semantics",
            "quantity",
            "bound",
            "error_enclosure",
            "honest_residual",
            "planted_residual",
            "margin_class",
            "detection_floor",
            "floor_evidence",
            "history",
        ],
        "statistical" => &[
            "semantics",
            "accept_max_honest_failures",
            "oc_record",
            "history",
        ],
        other => {
            return Err(format!(
                "unknown semantics `{other}` (exact | numerical | statistical)"
            ));
        }
    };
    for (k, _) in entries {
        if !allowed.contains(&k.as_str()) {
            return Err(format!("field `{k}` is not a {semantics} field"));
        }
    }
    let history = history_field(entries)?;
    let semantics = match semantics.as_str() {
        "exact" => {
            let quantity = string_field(entries, "quantity")?;
            let bound = number_field(entries, "bound")?;
            if bound != 0.0 {
                return Err(format!("an exact bound is 0 and immutable, not {bound}"));
            }
            Semantics::Exact { quantity }
        }
        "numerical" => {
            let quantity = string_field(entries, "quantity")?;
            let bound = number_field(entries, "bound")?;
            let error_enclosure = number_field(entries, "error_enclosure")?;
            let honest_residual = number_field(entries, "honest_residual")?;
            let planted_residual = number_field(entries, "planted_residual")?;
            let margin_class = match string_field(entries, "margin_class")?.as_str() {
                "wide" => MarginClass::Wide,
                "thin-margin" => MarginClass::ThinMargin,
                other => {
                    return Err(format!(
                        "unknown margin_class `{other}` (wide | thin-margin)"
                    ));
                }
            };
            if bound <= 0.0 {
                return Err("a numerical bound must be positive".into());
            }
            if !(honest_residual <= bound && planted_residual > bound) {
                return Err(format!(
                    "bound {bound} does not separate honest residual {honest_residual} from planted residual \
                     {planted_residual}"
                ));
            }
            if bound < 10.0 * error_enclosure {
                return Err(format!(
                    "bound {bound} is less than a decade above its error enclosure {error_enclosure} (CGR-05)"
                ));
            }
            let computed =
                MarginClass::classify(bound, error_enclosure, honest_residual, planted_residual);
            if computed != margin_class {
                return Err(format!(
                    "margin_class `{}` but §48.13's rule gives `{}`",
                    margin_class.as_str(),
                    computed.as_str()
                ));
            }
            let detection_floor = match (
                field(entries, "detection_floor"),
                field(entries, "floor_evidence"),
            ) {
                (None, None) => None,
                (Some(_), Some(_)) => {
                    let floor = DetectionFloor {
                        magnitude: number_field(entries, "detection_floor")?,
                        evidence: string_field(entries, "floor_evidence")?,
                    };
                    if floor.evidence.is_empty() {
                        return Err("`floor_evidence` names no test".into());
                    }
                    super::floor::check_floor(bound, floor.magnitude)?;
                    Some(floor)
                }
                _ => {
                    return Err(
                        "`detection_floor` and `floor_evidence` come together or not at all".into(),
                    );
                }
            };
            Semantics::Numerical {
                quantity,
                bound,
                error_enclosure,
                honest_residual,
                planted_residual,
                margin_class,
                detection_floor,
            }
        }
        _ => {
            let accept = match field(entries, "accept_max_honest_failures") {
                Some(Value::Int(i)) if *i >= 0 => *i as u64,
                Some(_) => {
                    return Err(
                        "`accept_max_honest_failures` must be a non-negative integer".into(),
                    );
                }
                None => return Err("missing required field `accept_max_honest_failures`".into()),
            };
            Semantics::Statistical {
                accept_max_honest_failures: accept,
                oc_record: string_field(entries, "oc_record")?,
            }
        }
    };
    Ok(TolEntry { semantics, history })
}

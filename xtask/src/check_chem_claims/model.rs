//! The §49.1 row model of `fchem-claims.json` and its std-only reader and writer (BD-059.01).
//!
//! The reader refuses, never coerces: a repeated object key (strict JSON), an unknown or missing field, a value outside
//! a field's closed set, a key part that is not kebab-case (prose), a repeated row key, and a JSON boolean in a flag
//! field (§49.3 rule 5, PD-253: flags are the string enums `"yes"`/`"no"`, recorded as the `string-enum-flags`
//! restriction beside the schema version). Numbers in `budget_row` are kept as their decimal text, never re-rounded.
//! Two aliases are normalised on read and written in canonical form: `numerical_kind` `Unstated` → `NoClaim`
//! (§49.1 "weakest wins") and `determinism` `fast-mode` → `none`.
//!
//! The writer renders one canonical form (fields in §49.1 order, set-valued fields sorted), so read → write → read is
//! the identity on the model.
//!
//! What green does NOT prove: any §49.3 rule beyond rule 5 and the closed value sets (the rules live in
//! `check_chem_claims::check`), or that a row's values are true of the code it names.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};

/// The registry schema.
pub const SCHEMA: &str = "franken-chemistry-claims-v1";
/// The owning crate.
pub const OWNER: &str = "fchem-vv";
/// The interop restriction rule 5 records.
pub const STRING_ENUM_FLAGS: &str = "string-enum-flags";

macro_rules! closed {
    ($(#[$m:meta])* $name:ident { $($var:ident = $text:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($var),+ }
        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            /// The registry text.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self { $($name::$var => $text),+ }
            }
            /// Parse the registry text.
            #[must_use]
            pub fn parse(s: &str) -> Option<$name> {
                match s { $($text => Some($name::$var),)+ _ => None }
            }
        }
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
        }
    };
}

closed!(
    /// `proposition_kind` (§48.12).
    PropositionKind {
        IntervalSourceFact = "interval-source-fact",
        AlgebraicIdentity = "algebraic-identity",
        GraphEquivalence = "graph-equivalence",
        ConstitutiveEvaluation = "constitutive-evaluation",
        ConservationLaw = "conservation-law",
        RootEnclosure = "root-enclosure",
        LocalStability = "local-stability",
        DynamicalObservable = "dynamical-observable",
        PredictivePopulationStatement = "predictive-population-statement",
        DomainEnclosure = "domain-enclosure",
        Refusal = "refusal",
    }
);

closed!(
    /// `claim_class`: the eight fs-evidence classes (`fs_evidence::ClaimClass`, kebab) or `none`.
    ClaimClass {
        RootOrEventTime = "root-or-event-time",
        ShortHorizonReachability = "short-horizon-reachability",
        ConservedQuantity = "conserved-quantity",
        LocalStability = "local-stability",
        LongHorizonMeanLoad = "long-horizon-mean-load",
        BroadbandSpectrum = "broadband-spectrum",
        DutyCycleReliability = "duty-cycle-reliability",
        ExactLongChaoticTrajectory = "exact-long-chaotic-trajectory",
        None = "none",
    }
);

closed!(
    /// `claim_form` (R1 §4.3).
    ClaimForm {
        Prior = "Prior",
        Ordinal = "Ordinal",
        AnchoredContrast = "AnchoredContrast",
        Absolute = "Absolute",
        MechanismDiscrimination = "MechanismDiscrimination",
        NoUsefulBound = "NoUsefulBound",
    }
);

closed!(
    /// `exactness` (a non-empty set).
    Exactness { Exact = "X-Exact", Consist = "X-Consist", Struct = "X-Struct", Est = "X-Est" }
);

closed!(
    /// `numerical_kind`; `Unstated` reads as `NoClaim`.
    NumericalKind { Exact = "Exact", Enclosure = "Enclosure", Estimate = "Estimate", NoClaim = "NoClaim" }
);

closed!(
    /// `declared_color`.
    DeclaredColor { VerifiedEnclosure = "verified-enclosure", Estimated = "estimated" }
);

closed!(
    /// `er_rung`.
    ErRung { N = "ER-N", E0 = "ER-E0", E1 = "ER-E1", V = "ER-V" }
);

closed!(
    /// `dur_rung` (or `null`).
    DurRung { Dur0 = "DUR0", Dur1 = "DUR1", Dur2 = "DUR2", Dur3 = "DUR3", Dur4 = "DUR4" }
);

closed!(
    /// `permitted_uses` operation kinds (unordered; no kind implies another).
    UseKind {
        SeedPrior = "SeedPrior",
        Rank = "Rank",
        AnchoredDelta = "AnchoredDelta",
        AbsoluteThreshold = "AbsoluteThreshold",
    }
);

closed!(
    /// `null_arms` (`R-NULL` is ASCII for R∅).
    NullArm { RNull = "R-NULL", Null0 = "NULL-0", Null1 = "NULL-1", Null2 = "NULL-2", NullR = "NULL-R" }
);

closed!(
    /// `implementation_status`.
    ImplStatus { Unimplemented = "unimplemented", Implemented = "implemented" }
);

closed!(
    /// `gate`.
    GateState { Ungated = "ungated", Green = "green", Refused = "refused" }
);

closed!(
    /// A string-enum flag (rule 5).
    Flag { Yes = "yes", No = "no" }
);

closed!(
    /// `determinism` (the replay scope); `fast-mode` reads as `none`. Ordered weakest first.
    Determinism { None = "none", OneHost = "one-host", SameIsa = "same-isa", CrossIsa = "cross-isa" }
);

closed!(
    /// `evidence[].kind`.
    EvidenceKind { Test = "test", Fixture = "fixture", Receipt = "receipt", Vvreg = "vvreg" }
);

/// `rung`: `SR0`, `SR1a`, `SR1b`, `SR2`, `SR3`, `SRM-<name>`, `WK`, `GYM`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rung {
    Sr0,
    Sr1a,
    Sr1b,
    Sr2,
    Sr3,
    Srm(String),
    Wk,
    Gym,
}

impl Rung {
    /// Parse the registry text.
    #[must_use]
    pub fn parse(s: &str) -> Option<Rung> {
        Some(match s {
            "SR0" => Rung::Sr0,
            "SR1a" => Rung::Sr1a,
            "SR1b" => Rung::Sr1b,
            "SR2" => Rung::Sr2,
            "SR3" => Rung::Sr3,
            "WK" => Rung::Wk,
            "GYM" => Rung::Gym,
            _ => {
                let tail = s.strip_prefix("SRM-")?;
                if tail.is_empty() || !tail.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                {
                    return None;
                }
                Rung::Srm(tail.to_owned())
            }
        })
    }
}

impl fmt::Display for Rung {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rung::Sr0 => f.write_str("SR0"),
            Rung::Sr1a => f.write_str("SR1a"),
            Rung::Sr1b => f.write_str("SR1b"),
            Rung::Sr2 => f.write_str("SR2"),
            Rung::Sr3 => f.write_str("SR3"),
            Rung::Srm(t) => write!(f, "SRM-{t}"),
            Rung::Wk => f.write_str("WK"),
            Rung::Gym => f.write_str("GYM"),
        }
    }
}

/// True for a kebab-case key part: `[a-z0-9]+(-[a-z0-9]+)*`.
#[must_use]
pub fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// The row key `(subject_family, numerical_image, qoi)`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey {
    pub subject_family: String,
    pub numerical_image: String,
    pub qoi: String,
}

impl fmt::Display for RowKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}/{}/{}",
            self.subject_family, self.numerical_image, self.qoi
        )
    }
}

/// `provider_scope` refs (read from the provider's method card and run receipt).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderScope {
    pub equations: String,
    pub solver_family: String,
    pub ensemble: String,
    pub boundary: String,
    pub algorithms: String,
}

/// One permitted use with its optional scope ref.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PermittedUse {
    pub kind: UseKind,
    pub scope: Option<String>,
}

/// One `gate_evidence` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateEvidence {
    pub planted: String,
    pub honest: String,
    pub last_run: Option<String>,
}

/// One `evidence` entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub kind: EvidenceKind,
    pub reference: String,
}

/// `budget_row`; numbers kept as their decimal text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetRow {
    pub ram_gib: String,
    pub cores: String,
    pub wall_s: String,
    pub receipt: String,
}

/// One §49.1 row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: RowKey,
    pub owner_crates: Vec<String>,
    pub rung: Rung,
    pub proposition_kind: PropositionKind,
    pub provider_scope: Option<ProviderScope>,
    pub claim_class: ClaimClass,
    pub claim_form: ClaimForm,
    pub exactness: BTreeSet<Exactness>,
    pub numerical_kind: NumericalKind,
    pub declared_color: DeclaredColor,
    pub er_rung: ErRung,
    pub dur_rung: Option<DurRung>,
    pub permitted_uses: BTreeSet<PermittedUse>,
    pub null_arms: BTreeSet<NullArm>,
    pub implementation_status: ImplStatus,
    pub gate: GateState,
    pub live_default: Flag,
    pub determinism: Determinism,
    pub stochastic_estimand: Option<String>,
    pub gate_battery: BTreeSet<String>,
    pub gate_evidence: BTreeMap<String, GateEvidence>,
    pub evidence: Vec<Evidence>,
    pub budget_row: Option<BudgetRow>,
    pub corpus_refs: BTreeSet<String>,
    pub journeys: BTreeSet<String>,
    pub superseded_by: Option<RowKey>,
    pub notes: String,
    /// Rule 15's `EvidenceActionPlan` (or `NoKnownIdentifyingAction`) for a `NoUsefulBound` row; optional field.
    pub evidence_action_plan: Option<String>,
}

/// The registry file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    /// Restriction id → its recorded history (must hold `string-enum-flags`).
    pub restrictions: BTreeMap<String, String>,
    pub rows: Vec<Row>,
    /// Optional top-level `GateId -> record` map for BD-063 M0/bundle gate evidence (§49.1, §50.0, §50.3).
    pub gate_evidence: Option<BTreeMap<String, JsonValue>>,
}

/// Why the reader refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// Not JSON, or a repeated object key.
    Json(String),
    /// A field absent, unknown, or of the wrong JSON type.
    Shape(String),
    /// A value outside a field's closed set.
    Value {
        row: String,
        field: String,
        value: String,
    },
    /// A JSON boolean in a flag field (rule 5; PD-253).
    BooleanFlag { row: String, field: String },
    /// A key part that is not kebab-case.
    ProseKey { field: String, value: String },
    /// Two rows with one key.
    DuplicateRow(String),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Json(m) => write!(f, "not strict JSON: {m}"),
            ReadError::Shape(m) => write!(f, "shape: {m}"),
            ReadError::Value { row, field, value } => {
                write!(
                    f,
                    "row {row}: `{field}` value {value} is outside its closed set"
                )
            }
            ReadError::BooleanFlag { row, field } => write!(
                f,
                "row {row}: `{field}` is a JSON boolean; flags are the string enums \"yes\"/\"no\" (§49.3 rule 5, \
                 {STRING_ENUM_FLAGS}); refused, never coerced (PD-253)"
            ),
            ReadError::ProseKey { field, value } => {
                write!(
                    f,
                    "key `{field}` = {value:?} is not kebab-case (never prose, D19)"
                )
            }
            ReadError::DuplicateRow(k) => write!(f, "row key {k} appears twice"),
        }
    }
}

impl std::error::Error for ReadError {}

const ROW_FIELDS: [&str; 30] = [
    "subject_family",
    "numerical_image",
    "qoi",
    "owner_crates",
    "rung",
    "proposition_kind",
    "provider_scope",
    "claim_class",
    "claim_form",
    "exactness",
    "numerical_kind",
    "declared_color",
    "er_rung",
    "dur_rung",
    "permitted_uses",
    "null_arms",
    "implementation_status",
    "gate",
    "live_default",
    "determinism",
    "stochastic_estimand",
    "gate_battery",
    "gate_evidence",
    "evidence",
    "budget_row",
    "corpus_refs",
    "journeys",
    "superseded_by",
    "notes",
    "evidence_action_plan",
];
const OPTIONAL_FIELDS: [&str; 1] = ["evidence_action_plan"];
const FLAG_FIELDS: [&str; 1] = ["live_default"];

struct Obj<'a> {
    at: String,
    map: &'a BTreeMap<String, JsonValue>,
}

fn shape(msg: impl Into<String>) -> ReadError {
    ReadError::Shape(msg.into())
}

impl<'a> Obj<'a> {
    fn new(
        at: impl Into<String>,
        v: &'a JsonValue,
        allowed: &[&str],
        optional: &[&str],
    ) -> Result<Obj<'a>, ReadError> {
        let at = at.into();
        let map = v
            .as_object()
            .ok_or_else(|| shape(format!("{at} is not an object")))?;
        if let Some(k) = map.keys().find(|k| !allowed.contains(&k.as_str())) {
            return Err(shape(format!("{at}: unknown field `{k}`")));
        }
        if let Some(k) = allowed
            .iter()
            .find(|k| !optional.contains(k) && !map.contains_key(**k))
        {
            return Err(shape(format!("{at}: missing field `{k}`")));
        }
        Ok(Obj { at, map })
    }

    fn get(&self, k: &str) -> &'a JsonValue {
        self.map.get(k).unwrap_or(&JsonValue::Null)
    }

    fn str(&self, k: &str) -> Result<&'a str, ReadError> {
        match self.get(k) {
            JsonValue::String(s) => Ok(s),
            JsonValue::Bool(_) if FLAG_FIELDS.contains(&k) => Err(ReadError::BooleanFlag {
                row: self.at.clone(),
                field: k.to_owned(),
            }),
            other => Err(shape(format!(
                "{}: `{k}` must be a string, found {}",
                self.at,
                kind_of(other)
            ))),
        }
    }

    fn opt_str(&self, k: &str) -> Result<Option<&'a str>, ReadError> {
        match self.get(k) {
            JsonValue::Null => Ok(None),
            _ => self.str(k).map(Some),
        }
    }

    fn arr(&self, k: &str) -> Result<&'a [JsonValue], ReadError> {
        self.get(k)
            .as_array()
            .ok_or_else(|| shape(format!("{}: `{k}` must be an array", self.at)))
    }

    fn strs(&self, k: &str) -> Result<Vec<&'a str>, ReadError> {
        self.arr(k)?
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| shape(format!("{}: `{k}` must hold strings", self.at)))
            })
            .collect()
    }

    fn closed<T>(&self, k: &str, parse: impl Fn(&str) -> Option<T>) -> Result<T, ReadError> {
        let s = self.str(k)?;
        parse(s).ok_or_else(|| self.bad(k, s))
    }

    fn bad(&self, k: &str, v: &str) -> ReadError {
        ReadError::Value {
            row: self.at.clone(),
            field: k.to_owned(),
            value: jstr(v),
        }
    }

    fn set<T: Ord>(
        &self,
        k: &str,
        parse: impl Fn(&str) -> Option<T>,
    ) -> Result<BTreeSet<T>, ReadError> {
        let mut out = BTreeSet::new();
        for s in self.strs(k)? {
            let v = parse(s).ok_or_else(|| self.bad(k, s))?;
            if !out.insert(v) {
                return Err(shape(format!("{}: `{k}` repeats {s:?}", self.at)));
            }
        }
        Ok(out)
    }
}

fn kind_of(v: &JsonValue) -> &'static str {
    match v {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "a boolean",
        JsonValue::Number(_) => "a number",
        JsonValue::String(_) => "a string",
        JsonValue::Array(_) => "an array",
        JsonValue::Object(_) => "an object",
    }
}

fn is_gate_id(s: &str) -> bool {
    s.strip_prefix("G-").is_some_and(|t| {
        !t.is_empty()
            && t.bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
    })
}

fn is_crate_name(s: &str) -> bool {
    s.starts_with("fchem-") && is_kebab(s)
}

fn is_decimal(s: &str) -> bool {
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    !int.is_empty()
        && int.bytes().all(|b| b.is_ascii_digit())
        && (int == "0" || !int.starts_with('0'))
        && (!s.contains('.') || (!frac.is_empty() && frac.bytes().all(|b| b.is_ascii_digit())))
}

fn read_key(o: &Obj<'_>, prefix: &str) -> Result<RowKey, ReadError> {
    let part = |f: &str| -> Result<String, ReadError> {
        let s = o.str(f)?;
        if is_kebab(s) {
            Ok(s.to_owned())
        } else {
            Err(ReadError::ProseKey {
                field: format!("{prefix}{f}"),
                value: s.to_owned(),
            })
        }
    };
    Ok(RowKey {
        subject_family: part("subject_family")?,
        numerical_image: part("numerical_image")?,
        qoi: part("qoi")?,
    })
}

fn read_row(i: usize, v: &JsonValue) -> Result<Row, ReadError> {
    let o = Obj::new(format!("rows[{i}]"), v, &ROW_FIELDS, &OPTIONAL_FIELDS)?;
    let key = read_key(&o, "")?;
    let o = Obj {
        at: key.to_string(),
        map: o.map,
    };
    let owner_crates = o
        .strs("owner_crates")?
        .into_iter()
        .map(|s| {
            if is_crate_name(s) {
                Ok(s.to_owned())
            } else {
                Err(o.bad("owner_crates", s))
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let provider_scope = match o.get("provider_scope") {
        JsonValue::Null => None,
        v => {
            let p = Obj::new(
                format!("{}.provider_scope", o.at),
                v,
                &[
                    "equations",
                    "solver_family",
                    "ensemble",
                    "boundary",
                    "algorithms",
                ],
                &[],
            )?;
            Some(ProviderScope {
                equations: p.str("equations")?.to_owned(),
                solver_family: p.str("solver_family")?.to_owned(),
                ensemble: p.str("ensemble")?.to_owned(),
                boundary: p.str("boundary")?.to_owned(),
                algorithms: p.str("algorithms")?.to_owned(),
            })
        }
    };
    let exactness = o.set("exactness", Exactness::parse)?;
    if exactness.is_empty() {
        return Err(shape(format!("{}: `exactness` is empty", o.at)));
    }
    let mut permitted_uses = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for item in o.arr("permitted_uses")? {
        let pu = match item {
            JsonValue::String(s) => PermittedUse {
                kind: UseKind::parse(s).ok_or_else(|| o.bad("permitted_uses", s))?,
                scope: None,
            },
            v => {
                let p = Obj::new(
                    format!("{}.permitted_uses[]", o.at),
                    v,
                    &["kind", "scope"],
                    &["scope"],
                )?;
                PermittedUse {
                    kind: p.closed("kind", UseKind::parse)?,
                    scope: p.opt_str("scope")?.map(str::to_owned),
                }
            }
        };
        if !kinds.insert(pu.kind) {
            return Err(shape(format!(
                "{}: `permitted_uses` repeats {}",
                o.at, pu.kind
            )));
        }
        permitted_uses.insert(pu);
    }
    let gate_battery = o.set("gate_battery", |s| is_gate_id(s).then(|| s.to_owned()))?;
    let mut gate_evidence = BTreeMap::new();
    let ge = o
        .get("gate_evidence")
        .as_object()
        .ok_or_else(|| shape(format!("{}: `gate_evidence` must be an object", o.at)))?;
    for (gate, v) in ge {
        if !is_gate_id(gate) {
            return Err(o.bad("gate_evidence", gate));
        }
        let e = Obj::new(
            format!("{}.gate_evidence.{gate}", o.at),
            v,
            &["planted", "honest", "last_run"],
            &[],
        )?;
        gate_evidence.insert(
            gate.clone(),
            GateEvidence {
                planted: e.str("planted")?.to_owned(),
                honest: e.str("honest")?.to_owned(),
                last_run: e.opt_str("last_run")?.map(str::to_owned),
            },
        );
    }
    let evidence = o
        .arr("evidence")?
        .iter()
        .map(|v| {
            let e = Obj::new(format!("{}.evidence[]", o.at), v, &["kind", "ref"], &[])?;
            Ok(Evidence {
                kind: e.closed("kind", EvidenceKind::parse)?,
                reference: e.str("ref")?.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, ReadError>>()?;
    let budget_row = match o.get("budget_row") {
        JsonValue::Null => None,
        v => {
            let b = Obj::new(
                format!("{}.budget_row", o.at),
                v,
                &["ram_gib", "cores", "wall_s", "receipt"],
                &[],
            )?;
            let num = |k: &str| match b.get(k) {
                JsonValue::Number(n) if is_decimal(n) => Ok(n.clone()),
                other => Err(shape(format!(
                    "{}: `{k}` must be a non-negative decimal, found {}",
                    b.at,
                    kind_of(other)
                ))),
            };
            Some(BudgetRow {
                ram_gib: num("ram_gib")?,
                cores: num("cores")?,
                wall_s: num("wall_s")?,
                receipt: b.str("receipt")?.to_owned(),
            })
        }
    };
    let superseded_by = match o.get("superseded_by") {
        JsonValue::Null => None,
        v => {
            let s = Obj::new(
                format!("{}.superseded_by", o.at),
                v,
                &["subject_family", "numerical_image", "qoi"],
                &[],
            )?;
            Some(read_key(&s, "superseded_by.")?)
        }
    };
    Ok(Row {
        owner_crates,
        rung: o.closed("rung", Rung::parse)?,
        proposition_kind: o.closed("proposition_kind", PropositionKind::parse)?,
        provider_scope,
        claim_class: o.closed("claim_class", ClaimClass::parse)?,
        claim_form: o.closed("claim_form", ClaimForm::parse)?,
        exactness,
        numerical_kind: o.closed("numerical_kind", |s| match s {
            "Unstated" => Some(NumericalKind::NoClaim),
            s => NumericalKind::parse(s),
        })?,
        declared_color: o.closed("declared_color", DeclaredColor::parse)?,
        er_rung: o.closed("er_rung", ErRung::parse)?,
        dur_rung: match o.opt_str("dur_rung")? {
            None => None,
            Some(s) => Some(DurRung::parse(s).ok_or_else(|| o.bad("dur_rung", s))?),
        },
        permitted_uses,
        null_arms: o.set("null_arms", NullArm::parse)?,
        implementation_status: o.closed("implementation_status", ImplStatus::parse)?,
        gate: o.closed("gate", GateState::parse)?,
        live_default: o.closed("live_default", Flag::parse)?,
        determinism: o.closed("determinism", |s| match s {
            "fast-mode" => Some(Determinism::None),
            s => Determinism::parse(s),
        })?,
        stochastic_estimand: o.opt_str("stochastic_estimand")?.map(str::to_owned),
        gate_battery,
        gate_evidence,
        evidence,
        budget_row,
        corpus_refs: o.set("corpus_refs", |s| Some(s.to_owned()))?,
        journeys: o.set("journeys", |s| Some(s.to_owned()))?,
        superseded_by,
        notes: o.str("notes")?.to_owned(),
        evidence_action_plan: o.opt_str("evidence_action_plan")?.map(str::to_owned),
        key,
    })
}

impl Registry {
    /// Read a registry file.
    pub fn parse(text: &str) -> Result<Registry, ReadError> {
        let root = parse_json_strict(text).map_err(|e| ReadError::Json(e.to_string()))?;
        let top = Obj::new(
            "registry",
            &root,
            &["schema", "owner", "restrictions", "rows", "gate_evidence"],
            &["gate_evidence"],
        )?;
        if top.str("schema")? != SCHEMA {
            return Err(top.bad("schema", top.str("schema")?));
        }
        if top.str("owner")? != OWNER {
            return Err(top.bad("owner", top.str("owner")?));
        }
        let restrictions: BTreeMap<String, String> = top
            .get("restrictions")
            .as_object()
            .ok_or_else(|| shape("registry: `restrictions` must be an object"))?
            .iter()
            .map(|(k, v)| {
                v.as_str()
                    .map(|h| (k.clone(), h.to_owned()))
                    .ok_or_else(|| {
                        shape(format!(
                            "registry: restriction `{k}` needs its history string"
                        ))
                    })
            })
            .collect::<Result<_, _>>()?;
        if !restrictions.contains_key(STRING_ENUM_FLAGS) {
            return Err(shape(format!(
                "registry: the `{STRING_ENUM_FLAGS}` restriction is not recorded (rule 5)"
            )));
        }
        let mut rows = Vec::new();
        let mut keys = BTreeSet::new();
        for (i, v) in top.arr("rows")?.iter().enumerate() {
            let row = read_row(i, v)?;
            if !keys.insert(row.key.clone()) {
                return Err(ReadError::DuplicateRow(row.key.to_string()));
            }
            rows.push(row);
        }
        let gate_evidence = match top.map.get("gate_evidence") {
            None => None,
            Some(v) => {
                let obj = v
                    .as_object()
                    .ok_or_else(|| shape("registry: `gate_evidence` must be an object"))?;
                for (gate, entry) in obj {
                    if !is_gate_id(gate) {
                        return Err(top.bad("gate_evidence", gate));
                    }
                    if entry.as_object().is_none() {
                        return Err(shape(format!(
                            "registry.gate_evidence.{gate}: must be an object"
                        )));
                    }
                }
                Some(obj.clone())
            }
        };
        Ok(Registry {
            restrictions,
            rows,
            gate_evidence,
        })
    }

    /// The canonical text (two-space indent, one row per block, trailing newline).
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{{\n  \"schema\": {},\n  \"owner\": {},",
            jstr(SCHEMA),
            jstr(OWNER)
        );
        let r: Vec<String> = self
            .restrictions
            .iter()
            .map(|(k, v)| format!("    {}: {}", jstr(k), jstr(v)))
            .collect();
        let _ = writeln!(out, "  \"restrictions\": {{\n{}\n  }},", r.join(",\n"));
        out.push_str("  \"rows\": [");
        for (i, row) in self.rows.iter().enumerate() {
            out.push_str(if i == 0 { "\n" } else { ",\n" });
            out.push_str(&render_row(row));
        }
        out.push_str(if self.rows.is_empty() { "]" } else { "\n  ]" });
        if let Some(ge) = &self.gate_evidence {
            out.push_str(",\n  \"gate_evidence\": ");
            render_json_pretty(ge, 2, &mut out);
        }
        out.push_str("\n}\n");
        out
    }

    /// Row keys in file order.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        self.rows.iter().map(|r| r.key.to_string()).collect()
    }
}

fn render_json_pretty(map: &BTreeMap<String, JsonValue>, indent: usize, out: &mut String) {
    if map.is_empty() {
        out.push_str("{}");
        return;
    }
    out.push_str("{\n");
    for (i, (k, v)) in map.iter().enumerate() {
        if i > 0 {
            out.push_str(",\n");
        }
        for _ in 0..indent + 2 {
            out.push(' ');
        }
        out.push_str(&jstr(k));
        out.push_str(": ");
        render_json_value(v, indent + 2, out);
    }
    out.push('\n');
    for _ in 0..indent {
        out.push(' ');
    }
    out.push('}');
}

fn render_json_value(v: &JsonValue, indent: usize, out: &mut String) {
    match v {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(n) => out.push_str(n),
        JsonValue::String(s) => out.push_str(&jstr(s)),
        JsonValue::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                render_json_value(item, indent, out);
            }
            out.push(']');
        }
        JsonValue::Object(map) => render_json_pretty(map, indent, out),
    }
}

fn list<I: IntoIterator<Item = String>>(items: I) -> String {
    let v: Vec<String> = items.into_iter().collect();
    format!("[{}]", v.join(", "))
}

fn opt(v: Option<&str>) -> String {
    v.map_or_else(|| "null".to_owned(), jstr)
}

fn key_obj(k: &RowKey) -> String {
    format!(
        "{{\"subject_family\": {}, \"numerical_image\": {}, \"qoi\": {}}}",
        jstr(&k.subject_family),
        jstr(&k.numerical_image),
        jstr(&k.qoi)
    )
}

fn render_row(r: &Row) -> String {
    let mut f: Vec<(&str, String)> = vec![
        ("subject_family", jstr(&r.key.subject_family)),
        ("numerical_image", jstr(&r.key.numerical_image)),
        ("qoi", jstr(&r.key.qoi)),
        ("owner_crates", list(r.owner_crates.iter().map(|s| jstr(s)))),
        ("rung", jstr(&r.rung.to_string())),
        ("proposition_kind", jstr(r.proposition_kind.as_str())),
        (
            "provider_scope",
            r.provider_scope.as_ref().map_or_else(
                || "null".to_owned(),
                |p| {
                    format!(
                        "{{\"equations\": {}, \"solver_family\": {}, \"ensemble\": {}, \"boundary\": {}, \"algorithms\": {}}}",
                        jstr(&p.equations),
                        jstr(&p.solver_family),
                        jstr(&p.ensemble),
                        jstr(&p.boundary),
                        jstr(&p.algorithms)
                    )
                },
            ),
        ),
        ("claim_class", jstr(r.claim_class.as_str())),
        ("claim_form", jstr(r.claim_form.as_str())),
        ("exactness", list(r.exactness.iter().map(|e| jstr(e.as_str())))),
        ("numerical_kind", jstr(r.numerical_kind.as_str())),
        ("declared_color", jstr(r.declared_color.as_str())),
        ("er_rung", jstr(r.er_rung.as_str())),
        ("dur_rung", opt(r.dur_rung.map(DurRung::as_str))),
        (
            "permitted_uses",
            list(r.permitted_uses.iter().map(|u| match &u.scope {
                None => jstr(u.kind.as_str()),
                Some(s) => format!("{{\"kind\": {}, \"scope\": {}}}", jstr(u.kind.as_str()), jstr(s)),
            })),
        ),
        ("null_arms", list(r.null_arms.iter().map(|a| jstr(a.as_str())))),
        ("implementation_status", jstr(r.implementation_status.as_str())),
        ("gate", jstr(r.gate.as_str())),
        ("live_default", jstr(r.live_default.as_str())),
        ("determinism", jstr(r.determinism.as_str())),
        ("stochastic_estimand", opt(r.stochastic_estimand.as_deref())),
        ("gate_battery", list(r.gate_battery.iter().map(|g| jstr(g)))),
        (
            "gate_evidence",
            format!(
                "{{{}}}",
                r.gate_evidence
                    .iter()
                    .map(|(g, e)| format!(
                        "{}: {{\"planted\": {}, \"honest\": {}, \"last_run\": {}}}",
                        jstr(g),
                        jstr(&e.planted),
                        jstr(&e.honest),
                        opt(e.last_run.as_deref())
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ),
        (
            "evidence",
            list(r.evidence.iter().map(|e| {
                format!("{{\"kind\": {}, \"ref\": {}}}", jstr(e.kind.as_str()), jstr(&e.reference))
            })),
        ),
        (
            "budget_row",
            r.budget_row.as_ref().map_or_else(
                || "null".to_owned(),
                |b| {
                    format!(
                        "{{\"ram_gib\": {}, \"cores\": {}, \"wall_s\": {}, \"receipt\": {}}}",
                        b.ram_gib,
                        b.cores,
                        b.wall_s,
                        jstr(&b.receipt)
                    )
                },
            ),
        ),
        ("corpus_refs", list(r.corpus_refs.iter().map(|s| jstr(s)))),
        ("journeys", list(r.journeys.iter().map(|s| jstr(s)))),
        ("superseded_by", r.superseded_by.as_ref().map_or_else(|| "null".to_owned(), key_obj)),
        ("notes", jstr(&r.notes)),
    ];
    if let Some(plan) = &r.evidence_action_plan {
        f.push(("evidence_action_plan", jstr(plan)));
    }
    let body: Vec<String> = f
        .into_iter()
        .map(|(k, v)| format!("      {}: {v}", jstr(k)))
        .collect();
    format!("    {{\n{}\n    }}", body.join(",\n"))
}

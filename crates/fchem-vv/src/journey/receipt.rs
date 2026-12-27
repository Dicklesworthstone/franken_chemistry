//! The journey receipt and its canonical JSON (BD-064.02; §37.2, §49.3 rule 2).
//!
//! Canonical JSON here: object keys in byte order, no insignificant whitespace, strings escaped minimally (`"`, `\`
//! and control characters only; `\u00XX` for controls without a short escape), and only unsigned integers (a decimal
//! value is carried as a string, so no float formatting enters the bytes). The reader refuses duplicate keys, floats,
//! negatives, leading zeros and trailing bytes, so `render(parse(render(r))) == render(r)` byte for byte.
//!
//! Receipts live at `ledger/journeys/<id>/<spec_hash>.<rev>.json` (`<spec_hash>.<profile>.<rev>.json` for a profile run) ([`JourneyReceipt::relative_path`]). An exit cites
//! a fresh receipt whose `spec_hash` matches the candidate (INV-WEDGE-04); that check is the exit-record beads' and
//! `fchem doctor`'s, not this module's. `verdicts`, `null_margins`, `passport` and `replay` need M1 crates and stay
//! empty here, with `replay.reason` naming them; green does NOT mean a scientific verdict was reached.
//!
//! `resources` (BD-075.07) is what the run charged: its lineage's `ResourceContract`, the charge in each of the eleven
//! §46.7 currencies and one record per stage attempt. The reader refuses one that disagrees with the rest of the
//! receipt ([`JourneyReceipt::check_resources`]). A receipt written before 2026-12-22 has none and still reads back.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use fchem_runtime::currency::accounting::{Interval, union_measure};
use fchem_runtime::{Allocator, Currency, LineageId};

use super::reach::{Consumed, Destination};
use super::{
    AllowedOutcome, Coverage, IntegrityStatus, Invalidation, JourneyVerdict, RunOutcome,
    StageOutcome, StageVerdict,
};

/// The receipt schema version.
pub const RECEIPT_SCHEMA: &str = "fchem.journey-receipt.v1";

/// Why `replay` is empty at M0.
pub const REPLAY_REASON: &str =
    "replay records need the M1 ledger (fchem-ledger, fchem replay); the M0 runner writes none";

/// A canonical JSON value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` / `false`.
    Bool(bool),
    /// An unsigned integer.
    Int(u64),
    /// A string.
    Str(String),
    /// An array.
    Arr(Vec<Json>),
    /// An object, keys in byte order.
    Obj(BTreeMap<String, Json>),
}

fn escape(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl Json {
    /// The canonical bytes.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        self.render_into(&mut out);
        out
    }

    fn render_into(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Json::Str(s) => escape(out, s),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.render_into(out);
                }
                out.push(']');
            }
            Json::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    escape(out, k);
                    out.push(':');
                    v.render_into(out);
                }
                out.push('}');
            }
        }
    }

    /// Parse JSON (whitespace allowed between tokens), refusing what canonical JSON cannot hold.
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut p = Parser {
            s: text.as_bytes(),
            i: 0,
            depth: 0,
        };
        let v = p.value()?;
        p.ws();
        if p.i != p.s.len() {
            return Err(format!("trailing bytes at {}", p.i));
        }
        Ok(v)
    }

    fn get<'a>(&'a self, key: &str) -> Result<&'a Json, String> {
        match self {
            Json::Obj(m) => m.get(key).ok_or_else(|| format!("missing `{key}`")),
            _ => Err(format!("`{key}`: not an object")),
        }
    }

    fn str_at(&self, key: &str) -> Result<String, String> {
        match self.get(key)? {
            Json::Str(s) => Ok(s.clone()),
            _ => Err(format!("`{key}` must be a string")),
        }
    }

    fn opt_str_at(&self, key: &str) -> Result<Option<String>, String> {
        match self.get(key)? {
            Json::Null => Ok(None),
            Json::Str(s) => Ok(Some(s.clone())),
            _ => Err(format!("`{key}` must be a string or null")),
        }
    }

    fn int_at(&self, key: &str) -> Result<u64, String> {
        match self.get(key)? {
            Json::Int(n) => Ok(*n),
            _ => Err(format!("`{key}` must be an integer")),
        }
    }

    fn arr_at<'a>(&'a self, key: &str) -> Result<&'a [Json], String> {
        match self.get(key)? {
            Json::Arr(a) => Ok(a),
            _ => Err(format!("`{key}` must be an array")),
        }
    }

    fn strs_at(&self, key: &str) -> Result<Vec<String>, String> {
        self.arr_at(key)?
            .iter()
            .map(|v| match v {
                Json::Str(s) => Ok(s.clone()),
                _ => Err(format!("`{key}` must hold strings")),
            })
            .collect()
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    depth: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }

    fn eat(&mut self, lit: &[u8]) -> bool {
        if self.s[self.i..].starts_with(lit) {
            self.i += lit.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        self.depth += 1;
        if self.depth > 64 {
            return Err("nesting too deep".into());
        }
        let v = match self.s.get(self.i) {
            Some(b'n') if self.eat(b"null") => Json::Null,
            Some(b't') if self.eat(b"true") => Json::Bool(true),
            Some(b'f') if self.eat(b"false") => Json::Bool(false),
            Some(b'"') => Json::Str(self.string()?),
            Some(b'0'..=b'9') => {
                let start = self.i;
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                let digits =
                    std::str::from_utf8(&self.s[start..self.i]).map_err(|e| e.to_string())?;
                if digits.len() > 1 && digits.starts_with('0') {
                    return Err(format!("leading zero at {start}"));
                }
                if matches!(self.s.get(self.i), Some(b'.' | b'e' | b'E')) {
                    return Err(format!("non-integer number at {start}"));
                }
                Json::Int(
                    digits
                        .parse()
                        .map_err(|_| format!("integer overflow at {start}"))?,
                )
            }
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if !self.eat(b"]") {
                    loop {
                        items.push(self.value()?);
                        self.ws();
                        if self.eat(b"]") {
                            break;
                        }
                        if !self.eat(b",") {
                            return Err(format!("expected `,` or `]` at {}", self.i));
                        }
                    }
                }
                Json::Arr(items)
            }
            Some(b'{') => {
                self.i += 1;
                let mut map = BTreeMap::new();
                self.ws();
                if !self.eat(b"}") {
                    loop {
                        self.ws();
                        if self.s.get(self.i) != Some(&b'"') {
                            return Err(format!("expected a key at {}", self.i));
                        }
                        let key = self.string()?;
                        self.ws();
                        if !self.eat(b":") {
                            return Err(format!("expected `:` at {}", self.i));
                        }
                        let v = self.value()?;
                        if map.insert(key.clone(), v).is_some() {
                            return Err(format!("duplicate key `{key}`"));
                        }
                        self.ws();
                        if self.eat(b"}") {
                            break;
                        }
                        if !self.eat(b",") {
                            return Err(format!("expected `,` or `}}` at {}", self.i));
                        }
                    }
                }
                Json::Obj(map)
            }
            _ => return Err(format!("unexpected byte at {}", self.i)),
        };
        self.depth -= 1;
        Ok(v)
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let chunk = self
            .s
            .get(self.i..self.i + 4)
            .ok_or("truncated \\u escape")?;
        let text = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;
        let n = u32::from_str_radix(text, 16).map_err(|_| "bad \\u escape".to_owned())?;
        self.i += 4;
        Ok(n)
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let Some(&b) = self.s.get(self.i) else {
                return Err("unterminated string".into());
            };
            match b {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.i += 1;
                    let esc = *self.s.get(self.i).ok_or("truncated escape")?;
                    self.i += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&hi) {
                                if !self.eat(b"\\u") {
                                    return Err("lone high surrogate".into());
                                }
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err("bad low surrogate".into());
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            out.push(char::from_u32(code).ok_or("invalid code point")?);
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                b if b < 0x20 => return Err("raw control character in a string".into()),
                _ => {
                    let rest = std::str::from_utf8(&self.s[self.i..]).map_err(|e| e.to_string())?;
                    let ch = rest.chars().next().ok_or("unterminated string")?;
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }
}

fn obj(fields: Vec<(&str, Json)>) -> Json {
    Json::Obj(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn strs(items: impl IntoIterator<Item = impl Into<String>>) -> Json {
    Json::Arr(items.into_iter().map(|s| Json::Str(s.into())).collect())
}

fn opt(s: Option<&str>) -> Json {
    s.map_or(Json::Null, |s| Json::Str(s.to_owned()))
}

/// A produced observable as the receipt records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Produced {
    /// The key.
    pub key: String,
    /// `number`, `id` or `text`.
    pub kind: String,
    /// The value as text; `None` when withheld (a number with no `fchem-claims.json` row, §37.3).
    pub value: Option<String>,
    /// The `fchem-claims.json` row a number cites.
    pub claims_row: Option<String>,
}

/// One stage's record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRecord {
    /// Stage name.
    pub name: String,
    /// Owner crate.
    pub owner_crate: String,
    /// `in-process`, `child-process` or `worker`.
    pub execution: String,
    /// The typed outcome.
    pub outcome: StageOutcome,
    /// Its colour.
    pub verdict: StageVerdict,
    /// Produced observables.
    pub produced: Vec<Produced>,
    /// Consumed public-operation outputs (reachability provenance).
    pub consumed: Vec<Consumed>,
    /// Crates seen in trace spans only (provenance; never counted).
    pub spans: Vec<String>,
    /// Attempts made (retries included).
    pub attempts: u64,
    /// Wall time charged over every attempt.
    pub charged_ms: u64,
    /// The epistemic colour the stage's output carries (`Verified`, `Estimated`, `Validated(…)`), `None` when it
    /// claims none (a refusal, an identifier, a `NoClaim`). Distinct from the verdict colour (green/red/neither).
    pub claim_colour: Option<String>,
    /// The admission-policy fingerprint behind `claim_colour` when an admission minted it (`b3:<hex64>`).
    pub admission_policy: Option<String>,
}

/// One stage's evaluation context (BD-068.07; INV-WEDGE-03): `b3:<hex64>` over the stage's input identities, scope,
/// evidence lineage, admission state and the provider contracts it reads ([`super::ratchet::contexts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextEntry {
    /// The stage.
    pub stage: String,
    /// Its context digest, `b3:<hex64>`.
    pub context: String,
}

/// Stage names, not their owners, are lookup keys for the outcome ratchet.
/// A receipt without ratchet data can omit the contexts. A recorded context
/// must refer to exactly one stage and must not shadow another entry.
pub(super) fn check_stage_keys(
    records: &[StageRecord],
    contexts: &[ContextEntry],
) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for record in records {
        if record.name.is_empty() || !names.insert(record.name.as_str()) {
            return Err(format!(
                "empty or duplicate journey stage {:?}",
                record.name
            ));
        }
    }
    for entry in contexts {
        if !names.remove(entry.stage.as_str()) {
            return Err(format!(
                "unknown or duplicate stage context {:?}",
                entry.stage
            ));
        }
    }
    Ok(())
}

/// Evaluation coverage (INV-WEDGE-03; never a statistical interval coverage): of the stages scheduled at the run's
/// phase (every stage not `Absent`), how many evaluated. Derived from the stage records; reported, never red.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvaluationCoverage {
    /// Scheduled evaluations: stages not `Absent`.
    pub scheduled: u64,
    /// Of those, the stages whose outcome is `Evaluated`.
    pub evaluated: u64,
}

/// Budget charged over the run, cumulative over retries and resumes (§37.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetUsed {
    /// Wall time charged, all attempts.
    pub wall_ms: u64,
    /// Stage attempts, retries included.
    pub attempts: u64,
    /// Whether retries were charged (the journey file's flag).
    pub retries_charged: bool,
    /// The journey total's wall cap, seconds.
    pub total_wall_s: u64,
}

/// The journey receipt (§37.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyReceipt {
    /// Journey id.
    pub journey: String,
    /// The profile run, when the journey declares profiles (§38.8: `known-answer`, `real-anchor`).
    pub profile: Option<String>,
    /// `spec_hash`, hex.
    pub spec_hash: String,
    /// The candidate revision (or `unrecorded`).
    pub git_rev: String,
    /// The toolchain id (or `unrecorded`).
    pub toolchain: String,
    /// The phase the run judged against.
    pub phase: String,
    /// The host class.
    pub host: String,
    /// How stages executed on this host (`in-process stages only, cooperative envelope` on an unqualified host).
    pub execution: String,
    /// Stage records in run order.
    pub stages: Vec<StageRecord>,
    /// The target's normal `fchem-*` dependencies (provenance only).
    pub crates_linked: BTreeSet<String>,
    /// Crates whose public-operation output a stage consumed (ADR-118).
    pub crates_exercised: BTreeSet<String>,
    /// Printed quantities, `key → value` (numbers only with a claims row).
    pub properties: BTreeMap<String, String>,
    /// Budget charged.
    pub budget_used: BudgetUsed,
    /// What the run charged to its lineage ([`resources`]); `None` in a receipt written before BD-075.07.
    pub resources: Option<Json>,
    /// Arena verdicts (M1; empty).
    pub verdicts: Vec<String>,
    /// Null margins (M1; empty).
    pub null_margins: Vec<String>,
    /// Passport (M1; none).
    pub passport: Option<String>,
    /// Each stage's evaluation context (filled by the outcome ratchet, [`super::ratchet::apply`]; empty when the
    /// ratchet was not applied).
    pub contexts: Vec<ContextEntry>,
    /// Invalidation events applied.
    pub invalidations: Vec<Invalidation>,
    /// Integrity.
    pub integrity: IntegrityStatus,
    /// Coverage.
    pub coverage: Coverage,
    /// Replay entries (M1; empty).
    pub replay: Vec<String>,
    /// How the run ended.
    pub run_outcome: RunOutcome,
}

/// Currencies the journey runner has no meter for. Their charge is zero because nothing reports them, so the receipt
/// names them: a zero there is not a measurement.
pub const UNMETERED: [Currency; 3] = [
    Currency::CpuBandwidth,
    Currency::LogicalPartitions,
    Currency::StorageBytes,
];

/// The receipt's `resources`: `lineage`'s contract, charges and attempts in `allocator`. `stages` names the stage of
/// each attempt, in the order they were settled.
///
/// # Errors
/// An unopened lineage, or a stage list that does not name every attempt.
pub fn resources(
    allocator: &Allocator,
    lineage: LineageId,
    stages: &[String],
) -> Result<Json, String> {
    let contract = allocator.contract(lineage).map_err(|e| e.to_string())?;
    let records = allocator.attempts(lineage).map_err(|e| e.to_string())?;
    if records.len() != stages.len() {
        return Err(format!(
            "{} attempts charged but {} named",
            records.len(),
            stages.len()
        ));
    }
    let attempts = records
        .iter()
        .zip(stages)
        .map(|(record, stage)| match Json::parse(&record.to_json())? {
            Json::Obj(mut fields) => {
                fields.insert("stage".into(), Json::Str(stage.clone()));
                Ok(Json::Obj(fields))
            }
            _ => Err("an attempt record is not an object".to_owned()),
        })
        .collect::<Result<_, String>>()?;
    Ok(obj(vec![
        ("contract", Json::parse(&contract.to_json())?),
        ("charges", Json::parse(&contract.charges().to_json())?),
        ("attempts", Json::Arr(attempts)),
        ("unmetered", strs(UNMETERED.map(Currency::name))),
    ]))
}

fn outcome_json(o: &StageOutcome) -> Json {
    match o {
        StageOutcome::Evaluated => obj(vec![("kind", Json::Str("Evaluated".into()))]),
        StageOutcome::Refused { code, decides } => obj(vec![
            ("kind", Json::Str("Refused".into())),
            ("code", Json::Str(code.clone())),
            ("decides", Json::Str(decides.clone())),
        ]),
        StageOutcome::Indeterminate { flipping } => obj(vec![
            ("kind", Json::Str("Indeterminate".into())),
            ("flipping", strs(flipping.iter().cloned())),
        ]),
        StageOutcome::Absent { crate_name } => obj(vec![
            ("kind", Json::Str("Absent".into())),
            ("crate_name", Json::Str(crate_name.clone())),
        ]),
        StageOutcome::Failed { error } => obj(vec![
            ("kind", Json::Str("Failed".into())),
            ("error", Json::Str(error.clone())),
        ]),
    }
}

fn outcome_from(j: &Json) -> Result<StageOutcome, String> {
    Ok(match j.str_at("kind")?.as_str() {
        "Evaluated" => StageOutcome::Evaluated,
        "Refused" => StageOutcome::Refused {
            code: j.str_at("code")?,
            decides: j.str_at("decides")?,
        },
        "Indeterminate" => StageOutcome::Indeterminate {
            flipping: j.strs_at("flipping")?,
        },
        "Absent" => StageOutcome::Absent {
            crate_name: j.str_at("crate_name")?,
        },
        "Failed" => StageOutcome::Failed {
            error: j.str_at("error")?,
        },
        other => return Err(format!("unknown outcome kind `{other}`")),
    })
}

fn verdict_json(v: &StageVerdict) -> Json {
    obj(vec![
        ("colour", Json::Str(v.label().into())),
        (
            "reason",
            match v {
                StageVerdict::Red(why) => Json::Str(why.clone()),
                _ => Json::Null,
            },
        ),
    ])
}

fn verdict_from(j: &Json) -> Result<StageVerdict, String> {
    Ok(
        match (j.str_at("colour")?.as_str(), j.opt_str_at("reason")?) {
            ("green", None) => StageVerdict::Green,
            ("neither", None) => StageVerdict::Neither,
            ("red", Some(why)) => StageVerdict::Red(why),
            (c, r) => return Err(format!("bad stage verdict {c} / {r:?}")),
        },
    )
}

fn consumed_json(c: &Consumed) -> Json {
    let (kind, target) = match &c.into {
        Destination::Quantity(k) => ("quantity", k),
        Destination::Refusal(code) => ("refusal", code),
    };
    obj(vec![
        ("crate", Json::Str(c.krate.clone())),
        ("operation", Json::Str(c.operation.clone())),
        ("into", Json::Str(kind.into())),
        ("target", Json::Str(target.clone())),
    ])
}

fn consumed_from(j: &Json) -> Result<Consumed, String> {
    let target = j.str_at("target")?;
    Ok(Consumed {
        krate: j.str_at("crate")?,
        operation: j.str_at("operation")?,
        into: match j.str_at("into")?.as_str() {
            "quantity" => Destination::Quantity(target),
            "refusal" => Destination::Refusal(target),
            other => return Err(format!("unknown consumption target `{other}`")),
        },
    })
}

impl JourneyReceipt {
    /// The journey colour from stages, integrity and the run outcome (coverage is reported, never red).
    #[must_use]
    pub fn verdict(&self) -> JourneyVerdict {
        let stages: Vec<(String, StageVerdict)> = self
            .stages
            .iter()
            .map(|s| (s.name.clone(), s.verdict.clone()))
            .collect();
        super::journey_verdict(&stages, &self.integrity, &self.run_outcome)
    }

    /// Evaluation coverage over the stage records (INV-WEDGE-03).
    #[must_use]
    pub fn evaluation_coverage(&self) -> EvaluationCoverage {
        let scheduled = self
            .stages
            .iter()
            .filter(|s| !matches!(s.outcome, StageOutcome::Absent { .. }))
            .count();
        let evaluated = self
            .stages
            .iter()
            .filter(|s| s.outcome == StageOutcome::Evaluated)
            .count();
        EvaluationCoverage {
            scheduled: u64::try_from(scheduled).unwrap_or(u64::MAX),
            evaluated: u64::try_from(evaluated).unwrap_or(u64::MAX),
        }
    }

    /// Checks that `resources` holds the run's `ResourceContract`, a charge in every currency and the lineage's charge
    /// for every attempt, and that they agree with the stages and with `budget_used` (BD-075.07; §46.7).
    ///
    /// # Errors
    /// The field that is missing, or the two figures that disagree.
    pub fn check_resources(&self) -> Result<(), String> {
        let r = self
            .resources
            .as_ref()
            .ok_or("the receipt has no `resources`, so no ResourceContract")?;
        let contract = r.get("contract")?;
        let lineage = contract.str_at("lineage")?;
        if lineage != format!("b3:{}", self.spec_hash) {
            return Err(format!(
                "charged to lineage `{lineage}`, not the run's spec_hash `{}`",
                self.spec_hash
            ));
        }
        let charges = r.get("charges")?;
        for currency in Currency::ALL {
            charges
                .get(currency.name())
                .and_then(|c| c.int_at("value"))
                .map_err(|e| format!("charge `{}`: {e}", currency.name()))?;
        }
        let mut spans = Vec::new();
        let mut seen: BTreeMap<String, u64> = BTreeMap::new();
        let mut last = String::new();
        for a in r.arr_at("attempts")? {
            let (stage, kind) = (a.str_at("stage")?, a.str_at("kind")?);
            let count = seen.entry(stage.clone()).or_default();
            *count += 1;
            let want = if *count == 1 { "first" } else { "retry" };
            if kind != want {
                return Err(format!(
                    "attempt {count} of stage `{stage}` is charged as `{kind}`, not `{want}`"
                ));
            }
            if kind == "retry" && last != "failed" {
                return Err(format!(
                    "stage `{stage}` was retried after a {last} attempt"
                ));
            }
            last = a.str_at("outcome")?;
            match a.arr_at("interval")? {
                [Json::Int(start), Json::Int(end)] => spans.push(Interval::new(*start, *end)),
                other => return Err(format!("bad attempt interval {other:?}")),
            }
        }
        for s in &self.stages {
            let charged = seen.remove(&s.name).unwrap_or(0);
            if charged != s.attempts {
                return Err(format!(
                    "stage `{}` made {} attempts and {charged} are charged",
                    s.name, s.attempts
                ));
            }
        }
        if let Some(stage) = seen.keys().next() {
            return Err(format!(
                "an attempt is charged to an unknown stage `{stage}`"
            ));
        }
        let wall = charges.get(Currency::ElapsedWall.name())?.int_at("value")?;
        let union = union_measure(spans);
        if wall != union {
            return Err(format!(
                "elapsed wall charged {wall} ticks, the attempts cover {union}"
            ));
        }
        let ms = u128::from(wall) * u128::from(contract.int_at("tick_nanos")?) / 1_000_000;
        if ms != u128::from(self.budget_used.wall_ms) {
            return Err(format!(
                "elapsed wall charged {ms} ms, `budget_used` says {} ms",
                self.budget_used.wall_ms
            ));
        }
        Ok(())
    }

    /// `ledger/journeys/<id>/<spec_hash>.<rev12>.json`, or `<spec_hash>.<profile>.<rev12>.json` for a profile run.
    #[must_use]
    pub fn relative_path(&self) -> String {
        let rev: String = self.git_rev.chars().take(12).collect();
        match &self.profile {
            Some(profile) => format!(
                "ledger/journeys/{}/{}.{profile}.{rev}.json",
                self.journey, self.spec_hash
            ),
            None => format!(
                "ledger/journeys/{}/{}.{rev}.json",
                self.journey, self.spec_hash
            ),
        }
    }

    /// The receipt as a canonical JSON value.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let stages = self
            .stages
            .iter()
            .map(|s| {
                obj(vec![
                    ("name", Json::Str(s.name.clone())),
                    ("owner_crate", Json::Str(s.owner_crate.clone())),
                    ("execution", Json::Str(s.execution.clone())),
                    ("outcome", outcome_json(&s.outcome)),
                    ("verdict", verdict_json(&s.verdict)),
                    (
                        "produced",
                        Json::Arr(
                            s.produced
                                .iter()
                                .map(|p| {
                                    obj(vec![
                                        ("key", Json::Str(p.key.clone())),
                                        ("kind", Json::Str(p.kind.clone())),
                                        ("value", opt(p.value.as_deref())),
                                        ("claims_row", opt(p.claims_row.as_deref())),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                    (
                        "consumed",
                        Json::Arr(s.consumed.iter().map(consumed_json).collect()),
                    ),
                    ("spans", strs(s.spans.iter().cloned())),
                    ("attempts", Json::Int(s.attempts)),
                    ("charged_ms", Json::Int(s.charged_ms)),
                    ("claim_colour", opt(s.claim_colour.as_deref())),
                    ("admission_policy", opt(s.admission_policy.as_deref())),
                ])
            })
            .collect();
        let (integrity, integrity_reasons) = match &self.integrity {
            IntegrityStatus::Pass => ("pass", Vec::new()),
            IntegrityStatus::Fail(r) => ("fail", r.clone()),
        };
        let (coverage, absent) = match &self.coverage {
            Coverage::Complete => ("complete", Vec::new()),
            Coverage::Gap(a) => ("gap", a.clone()),
        };
        let (run, cancel) = match &self.run_outcome {
            RunOutcome::Completed => ("completed", None),
            RunOutcome::Cancelled(why) => ("cancelled", Some(why.as_str())),
        };
        let verdict = self.verdict();
        let evaluation = self.evaluation_coverage();
        let mut receipt = obj(vec![
            ("schema", Json::Str(RECEIPT_SCHEMA.into())),
            ("journey", Json::Str(self.journey.clone())),
            ("profile", opt(self.profile.as_deref())),
            ("spec_hash", Json::Str(self.spec_hash.clone())),
            ("git_rev", Json::Str(self.git_rev.clone())),
            ("toolchain", Json::Str(self.toolchain.clone())),
            ("phase", Json::Str(self.phase.clone())),
            ("host", Json::Str(self.host.clone())),
            ("execution", Json::Str(self.execution.clone())),
            ("stages", Json::Arr(stages)),
            ("crates_linked", strs(self.crates_linked.iter().cloned())),
            (
                "crates_exercised",
                strs(self.crates_exercised.iter().cloned()),
            ),
            (
                "properties",
                Json::Obj(
                    self.properties
                        .iter()
                        .map(|(k, v)| (k.clone(), Json::Str(v.clone())))
                        .collect(),
                ),
            ),
            (
                "budget_used",
                obj(vec![
                    ("wall_ms", Json::Int(self.budget_used.wall_ms)),
                    ("attempts", Json::Int(self.budget_used.attempts)),
                    (
                        "retries_charged",
                        Json::Bool(self.budget_used.retries_charged),
                    ),
                    ("total_wall_s", Json::Int(self.budget_used.total_wall_s)),
                ]),
            ),
            ("verdicts", strs(self.verdicts.iter().cloned())),
            ("null_margins", strs(self.null_margins.iter().cloned())),
            ("passport", opt(self.passport.as_deref())),
            (
                "contexts",
                Json::Arr(
                    self.contexts
                        .iter()
                        .map(|c| {
                            obj(vec![
                                ("stage", Json::Str(c.stage.clone())),
                                ("context", Json::Str(c.context.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "invalidations",
                Json::Arr(
                    self.invalidations
                        .iter()
                        .map(|i| {
                            obj(vec![
                                ("stage", Json::Str(i.stage.clone())),
                                ("event", Json::Str(i.event.clone())),
                                ("derives", Json::Str(i.derives.to_string())),
                                ("downgrade", opt(i.downgrade.as_deref())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "integrity",
                obj(vec![
                    ("status", Json::Str(integrity.into())),
                    ("reasons", strs(integrity_reasons)),
                ]),
            ),
            (
                "coverage",
                obj(vec![
                    ("status", Json::Str(coverage.into())),
                    ("absent", strs(absent)),
                    ("scheduled", Json::Int(evaluation.scheduled)),
                    ("evaluated", Json::Int(evaluation.evaluated)),
                ]),
            ),
            (
                "replay",
                obj(vec![
                    ("entries", strs(self.replay.iter().cloned())),
                    ("reason", Json::Str(REPLAY_REASON.into())),
                ]),
            ),
            (
                "run_outcome",
                obj(vec![
                    ("status", Json::Str(run.into())),
                    ("reason", opt(cancel)),
                ]),
            ),
            (
                "verdict",
                obj(vec![
                    ("colour", Json::Str(verdict.label().into())),
                    (
                        "reasons",
                        match verdict {
                            JourneyVerdict::Red(r) => strs(r),
                            _ => Json::Arr(Vec::new()),
                        },
                    ),
                ]),
            ),
        ]);
        if let (Json::Obj(fields), Some(resources)) = (&mut receipt, &self.resources) {
            fields.insert("resources".into(), resources.clone());
        }
        receipt
    }

    /// The canonical JSON text.
    #[must_use]
    pub fn render(&self) -> String {
        self.to_json().render()
    }

    /// Read a receipt back, refusing a schema mismatch or a stored verdict that disagrees with the recomputed one.
    pub fn parse(text: &str) -> Result<JourneyReceipt, String> {
        let j = Json::parse(text)?;
        if j.str_at("schema")? != RECEIPT_SCHEMA {
            return Err("receipt schema mismatch".into());
        }
        let mut stages = Vec::new();
        for s in j.arr_at("stages")? {
            let mut produced = Vec::new();
            for p in s.arr_at("produced")? {
                produced.push(Produced {
                    key: p.str_at("key")?,
                    kind: p.str_at("kind")?,
                    value: p.opt_str_at("value")?,
                    claims_row: p.opt_str_at("claims_row")?,
                });
            }
            let stage = StageRecord {
                name: s.str_at("name")?,
                owner_crate: s.str_at("owner_crate")?,
                execution: s.str_at("execution")?,
                outcome: outcome_from(s.get("outcome")?)?,
                verdict: verdict_from(s.get("verdict")?)?,
                produced,
                consumed: s
                    .arr_at("consumed")?
                    .iter()
                    .map(consumed_from)
                    .collect::<Result<_, _>>()?,
                spans: s.strs_at("spans")?,
                attempts: s.int_at("attempts")?,
                charged_ms: s.int_at("charged_ms")?,
                claim_colour: s.opt_str_at("claim_colour")?,
                admission_policy: s.opt_str_at("admission_policy")?,
            };
            // The runner records a pre-phase stage without executing a provider.
            // A neutral verdict cannot erase work, products or an admission.
            if matches!(stage.outcome, StageOutcome::Absent { .. })
                && (stage.verdict != StageVerdict::Neither
                    || stage.attempts != 0
                    || stage.charged_ms != 0
                    || !stage.produced.is_empty()
                    || !stage.consumed.is_empty()
                    || !stage.spans.is_empty()
                    || stage.claim_colour.is_some()
                    || stage.admission_policy.is_some())
            {
                return Err(format!(
                    "absent stage {} records activity or a verdict",
                    stage.name
                ));
            }
            if let StageOutcome::Absent { crate_name } = &stage.outcome
                && crate_name != &stage.owner_crate
            {
                return Err(format!("absent stage {} names the wrong owner", stage.name));
            }
            if stage.verdict == StageVerdict::Green
                && matches!(
                    stage.outcome,
                    StageOutcome::Refused { .. } | StageOutcome::Indeterminate { .. }
                )
                && (stage.claim_colour.is_some() || stage.admission_policy.is_some())
            {
                return Err(format!(
                    "stage {} claims a result without evaluation",
                    stage.name
                ));
            }
            stages.push(stage);
        }
        let properties = match j.get("properties")? {
            Json::Obj(m) => m
                .iter()
                .map(|(k, v)| match v {
                    Json::Str(s) => Ok((k.clone(), s.clone())),
                    _ => Err(format!("property `{k}` must be a string")),
                })
                .collect::<Result<_, String>>()?,
            _ => return Err("`properties` must be an object".into()),
        };
        let b = j.get("budget_used")?;
        let budget_used = BudgetUsed {
            wall_ms: b.int_at("wall_ms")?,
            attempts: b.int_at("attempts")?,
            retries_charged: match b.get("retries_charged")? {
                Json::Bool(x) => *x,
                _ => return Err("`retries_charged` must be a boolean".into()),
            },
            total_wall_s: b.int_at("total_wall_s")?,
        };
        let mut invalidations = Vec::new();
        for i in j.arr_at("invalidations")? {
            let derives = i.str_at("derives")?;
            invalidations.push(Invalidation {
                stage: i.str_at("stage")?,
                event: i.str_at("event")?,
                derives: AllowedOutcome::parse(&derives)
                    .ok_or_else(|| format!("bad derived outcome `{derives}`"))?,
                downgrade: i.opt_str_at("downgrade")?,
            });
        }
        let ig = j.get("integrity")?;
        let integrity = match ig.str_at("status")?.as_str() {
            "pass" => IntegrityStatus::Pass,
            "fail" => IntegrityStatus::Fail(ig.strs_at("reasons")?),
            other => return Err(format!("bad integrity `{other}`")),
        };
        let cv = j.get("coverage")?;
        let coverage = match cv.str_at("status")?.as_str() {
            "complete" => Coverage::Complete,
            "gap" => Coverage::Gap(cv.strs_at("absent")?),
            other => return Err(format!("bad coverage `{other}`")),
        };
        let ro = j.get("run_outcome")?;
        let run_outcome = match (ro.str_at("status")?.as_str(), ro.opt_str_at("reason")?) {
            ("completed", None) => RunOutcome::Completed,
            ("cancelled", Some(why)) => RunOutcome::Cancelled(why),
            (s, r) => return Err(format!("bad run outcome {s} / {r:?}")),
        };
        let receipt = JourneyReceipt {
            journey: j.str_at("journey")?,
            profile: j.opt_str_at("profile")?,
            spec_hash: j.str_at("spec_hash")?,
            git_rev: j.str_at("git_rev")?,
            toolchain: j.str_at("toolchain")?,
            phase: j.str_at("phase")?,
            host: j.str_at("host")?,
            execution: j.str_at("execution")?,
            stages,
            crates_linked: j.strs_at("crates_linked")?.into_iter().collect(),
            crates_exercised: j.strs_at("crates_exercised")?.into_iter().collect(),
            properties,
            budget_used,
            resources: j.get("resources").ok().cloned(),
            verdicts: j.strs_at("verdicts")?,
            null_margins: j.strs_at("null_margins")?,
            passport: j.opt_str_at("passport")?,
            contexts: j
                .arr_at("contexts")?
                .iter()
                .map(|c| {
                    Ok(ContextEntry {
                        stage: c.str_at("stage")?,
                        context: c.str_at("context")?,
                    })
                })
                .collect::<Result<_, String>>()?,
            invalidations,
            integrity,
            coverage,
            replay: j.get("replay")?.strs_at("entries")?,
            run_outcome,
        };
        check_stage_keys(&receipt.stages, &receipt.contexts)?;
        let stored_evaluation = EvaluationCoverage {
            scheduled: cv.int_at("scheduled")?,
            evaluated: cv.int_at("evaluated")?,
        };
        if stored_evaluation != receipt.evaluation_coverage() {
            return Err(format!(
                "stored evaluation coverage {stored_evaluation:?} disagrees with the recomputed {:?}",
                receipt.evaluation_coverage()
            ));
        }
        if receipt.resources.is_some() {
            receipt.check_resources()?;
        }
        let stored = j.get("verdict")?.str_at("colour")?;
        if stored != receipt.verdict().label() {
            return Err(format!(
                "stored verdict `{stored}` disagrees with the recomputed `{}`",
                receipt.verdict().label()
            ));
        }
        Ok(receipt)
    }

    /// Write the canonical JSON under `root` at [`Self::relative_path`]; returns the path written.
    pub fn write(&self, root: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
        let path = root.join(self.relative_path());
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, self.render().as_bytes())?;
        Ok(path)
    }
}

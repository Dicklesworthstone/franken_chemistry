//! The one `fchem.cli-envelope.v1` serializer, and its table form
//! (`docs/delivery/FW-51/FCHEM_CLI_V1_CONTRACT.md`).

use std::fmt::Write as _;

use crate::explain;
use crate::json::{self, Value};
use crate::passport::Stamp;
use crate::robot;

/// This binary's provenance. `workspace:fchem` is reserved for the M1 crate.
pub const PROVENANCE: &str = "annex:fchem";
const SCHEMA: &str = "fchem.cli-envelope.v1";
const WORKSPACE: &str = include_str!("../../Cargo.toml");
const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");

/// What a successful result is. The staged binary has no admission path, so `Verified` and `Validated` do not exist
/// here and cannot be written by mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimClass {
    /// Exact arithmetic or stored metadata. The payload says what is exact.
    NoClaim,
    /// The output of a model.
    Estimated,
}

impl ClaimClass {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoClaim => "NoClaim",
            Self::Estimated => "Estimated",
        }
    }
}

/// The five statements every result carries (plan §29).
#[derive(Clone, Copy, Debug)]
pub struct Explicits {
    pub population: &'static str,
    pub protocol: &'static str,
    pub regime: &'static str,
    pub uncertainty: &'static str,
    pub stopping_policy: &'static str,
}

/// A computed conservation residual.
#[derive(Clone, Debug, PartialEq)]
pub struct Residual {
    pub name: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub tolerance: f64,
}

/// What helps against `FCHEM-NUM-OVERFLOW`. The library's own advice is about expressions, and nobody can split one in a
/// recipe file.
pub(crate) const FEWER_DIGITS: &str = "Give the numbers fewer digits. In a recipe file the longest one is a dose with `from_index`: write a number there, such as amount = \"46.70\". `fchem formulate recipe` shows the dose.";

/// Why nothing was returned, and what would help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// 1 usage or I/O, 2 a typed refusal, 3 the resource envelope.
    pub exit: u8,
    pub code: String,
    pub what: String,
    pub fix: String,
    /// The measurement that would decide the question, when one is known.
    pub deciding: Option<String>,
    pub protocols: Vec<String>,
    /// A JSON object with details, when the command gave any beyond the fields above.
    pub payload: Option<String>,
}

impl Refused {
    fn new(exit: u8, code: &str, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            exit,
            code: code.to_owned(),
            what: what.into(),
            fix: fix.into(),
            deciding: explain::specific_measurement(code),
            protocols: Vec::new(),
            payload: None,
        }
    }

    /// Exit 1: a usage or I/O error.
    pub fn usage(what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(1, "FCHEM-IO-SCHEMA-INVALID", what, fix)
    }

    /// Exit 1: a fault in this program.
    pub fn internal(what: impl Into<String>) -> Self {
        Self::new(
            1,
            "FCHEM-SUB-INTERNAL",
            what,
            "This is a bug in fchem. Report the command line that caused it.",
        )
    }

    /// Exit 2: a typed refusal.
    pub fn typed(code: &str, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(2, code, what, fix)
    }

    /// Exit 3: the run would pass, or passed, its resource limits.
    pub fn resource(code: &str, what: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(3, code, what, fix)
    }
}

/// A verb's result: a JSON object, or a refusal.
pub type Outcome = Result<String, Refused>;

/// One result, ready to print.
pub struct Envelope<'a> {
    pub argv: &'a [String],
    pub command: &'a [&'a str],
    pub seed: Option<u64>,
    /// `b3:` and 64 hexadecimal digits.
    pub inputs: &'a str,
    pub class: ClaimClass,
    pub explicits: Explicits,
    /// What the passport says. `None` for help and for a command line that names no verb.
    pub stamp: Option<&'a Stamp>,
    /// `inputs`, but the same for every order of options that the verb treats as a set.
    pub canonical_inputs: &'a str,
    pub residuals: &'a [Residual],
    pub outcome: &'a Outcome,
    pub wall_ms: u128,
    pub limit_wall_s: u64,
    /// The payload fields a table leads with. Empty means all of them.
    pub shows: &'a [&'a str],
}

/// The text between the first `prefix` and the next quote.
fn quoted_after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.split_once(prefix)?.1.split('"').next()
}

/// The FrankenSim revision this workspace pins.
#[must_use]
pub fn frankensim_rev() -> Option<&'static str> {
    quoted_after(WORKSPACE, "Dicklesworthstone/frankensim\", rev = \"")
}

/// The toolchain the repository pins.
#[must_use]
pub fn toolchain() -> &'static str {
    quoted_after(TOOLCHAIN, "channel = \"").unwrap_or("unrecorded")
}

/// The `FCHEM_GIT_REV` of the build when it is a full commit id, with or without `-dirty`; otherwise `unrecorded`.
/// It is fixed at compile time, so whoever runs the program cannot relabel its results.
pub(crate) fn git_rev() -> &'static str {
    option_env!("FCHEM_GIT_REV")
        .filter(|rev| {
            let id = rev.strip_suffix("-dirty").unwrap_or(rev);
            id.len() == 40
                && id
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .unwrap_or("unrecorded")
}

/// Peak resident memory where the host reports it without an unsafe call (Linux). `None` means not measured.
fn peak_rss_mib() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    let kib: f64 = line.split_whitespace().next()?.parse().ok()?;
    Some(kib / 1024.0)
}

impl Envelope<'_> {
    /// The class printed for this result.
    fn class(&self) -> &'static str {
        if self.outcome.is_err() {
            "Refused"
        } else {
            self.class.as_str()
        }
    }

    /// The passport and its table form. A refusal returns no value, so it has none.
    fn passport(&self) -> Option<(String, String)> {
        let (payload, stamp) = (self.outcome.as_ref().ok()?, self.stamp?);
        // A malformed payload has no fields to quote. The table reports it.
        let payload = Value::parse(payload).unwrap_or(Value::Null);
        Some((
            stamp.json(self.class, &payload, self.canonical_inputs),
            stamp.table(self.class, &payload),
        ))
    }

    /// The envelope as one line of JSON with sorted keys.
    #[must_use]
    pub fn json(&self) -> String {
        let (payload, refusal) = match self.outcome {
            Ok(payload) => (payload.clone(), "null".to_owned()),
            Err(r) => (
                r.payload.clone().unwrap_or_else(|| "null".to_owned()),
                refusal_json(r),
            ),
        };
        let residuals = if self.residuals.is_empty() {
            "null".to_owned()
        } else {
            let items: Vec<String> = self
                .residuals
                .iter()
                .map(|r| {
                    format!(
                        "{}:{{\"tolerance\":{},\"unit\":{},\"value\":{}}}",
                        json::string(r.name),
                        r.tolerance,
                        json::string(r.unit),
                        r.value
                    )
                })
                .collect();
            format!("{{{}}}", items.join(","))
        };
        let e = &self.explicits;
        let short = self.inputs.get(3..15).unwrap_or("000000000000");
        let mut out = String::with_capacity(payload.len() + 2048);
        out.push_str("{\"admitted\":false");
        let _ = write!(
            out,
            ",\"budget_used\":{{\"cores\":1,\"limit_cores\":8,\"limit_rss_mib\":16384,\"limit_wall_s\":{},\"peak_rss_mib\":{},\"wall_ms\":{}}}",
            self.limit_wall_s,
            peak_rss_mib().map_or_else(|| "null".to_owned(), |v| format!("{v:.1}")),
            self.wall_ms
        );
        let _ = write!(out, ",\"claim_class\":{}", json::string(self.class()));
        let _ = write!(out, ",\"command\":{}", json::strings(self.command));
        let _ = write!(out, ",\"conservation_residuals\":{residuals}");
        let _ = write!(
            out,
            ",\"fchem_version\":{}",
            json::string(env!("CARGO_PKG_VERSION"))
        );
        let _ = write!(
            out,
            ",\"five_explicits\":{{\"population\":{},\"protocol\":{},\"regime\":{},\"stopping_policy\":{},\"uncertainty\":{}}}",
            json::string(e.population),
            json::string(e.protocol),
            json::string(e.regime),
            json::string(e.stopping_policy),
            json::string(e.uncertainty)
        );
        let _ = write!(out, ",\"git_rev\":{}", json::string(git_rev()));
        out.push_str(",\"grants\":[]");
        let _ = write!(out, ",\"inputs_blake3\":{}", json::string(self.inputs));
        let passport = self.passport().map(|(json, _)| json);
        let _ = write!(
            out,
            ",\"passport\":{}",
            passport.as_deref().unwrap_or("null")
        );
        let _ = write!(out, ",\"payload\":{payload}");
        let _ = write!(out, ",\"provenance\":{}", json::string(PROVENANCE));
        let _ = write!(out, ",\"refusal\":{refusal}");
        let _ = write!(
            out,
            ",\"replay_handle\":{{\"argv\":{},\"frankensim_rev\":{},\"inputs_blake3\":{},\"seed\":{},\"toolchain\":{}}}",
            json::strings(self.argv),
            json::optional(frankensim_rev()),
            json::string(self.inputs),
            self.seed
                .map_or_else(|| "null".to_owned(), |seed| seed.to_string()),
            json::string(toolchain())
        );
        let _ = write!(
            out,
            ",\"run_id\":{}",
            json::string(&format!("fchem-{}-{short}", self.command.join("-")))
        );
        let _ = write!(out, ",\"schema\":{}", json::string(SCHEMA));
        out.push_str(",\"writes_to_chemdb\":false}");
        out
    }

    /// The result for a person: what kind of claim it is, the values, then the limits.
    #[must_use]
    pub fn table(&self) -> String {
        let mut out = format!(
            "fchem {}\n{} | not admitted | {PROVENANCE}\n",
            self.command.join(" "),
            self.class()
        );
        let payload = match self.outcome {
            Ok(payload) => Some(payload.as_str()),
            Err(r) => {
                let _ = write!(
                    out,
                    "\nRefused: {} (exit {})\nWhy: {}\nWhat would help: {}\n",
                    r.code, r.exit, r.what, r.fix
                );
                if let Some(deciding) = &r.deciding {
                    let _ = writeln!(out, "Deciding measurement: {deciding}");
                }
                if !r.protocols.is_empty() {
                    let _ = writeln!(out, "Protocols: {}", r.protocols.join(", "));
                }
                r.payload.as_deref()
            }
        };
        if let Some((_, table)) = self.passport() {
            let _ = write!(out, "\n{table}");
        }
        let _ = writeln!(out, "\nRegime: {}", self.explicits.regime);
        let _ = writeln!(out, "Uncertainty: {}", self.explicits.uncertainty);
        let Some(payload) = payload else {
            return out;
        };
        match Value::parse(payload) {
            Ok(value) => {
                Rows::choose(&value, self.shows).print(&mut out);
            }
            Err(error) => {
                let _ = writeln!(out, "\nThe payload is not valid JSON ({error}):\n{payload}");
            }
        }
        out
    }
}

fn refusal_json(r: &Refused) -> String {
    let mut out = format!(
        "{{\"code\":{},\"deciding_experiment\":{},\"fix\":{},\"proposed\":{}",
        json::string(&r.code),
        json::optional(r.deciding.as_deref()),
        json::string(&r.fix),
        !explain::is_catalogued(&r.code)
    );
    if !r.protocols.is_empty() {
        let _ = write!(out, ",\"protocol_ids\":{}", json::strings(&r.protocols));
    }
    let _ = write!(out, ",\"what\":{}}}", json::string(&r.what));
    out
}

/// Fields the header already shows, or that only identify a format.
const SHOWN_ABOVE: [&str; 6] = ["schema", "ok", "colour", "color", "grants", "authority"];
/// Records of how a number was derived. They stay in the JSON.
fn is_derivation(key: &str) -> bool {
    [
        "receipt",
        "receipts",
        "certificate",
        "convention",
        "conventions",
        "basis_steps",
    ]
    .contains(&key)
        || key.ends_with("_receipts")
}
/// A longer list of plain values, such as a film profile, stays in the JSON.
const LONG_LIST: usize = 8;
/// Lists of sentences, printed last.
const SENTENCES: [&str; 5] = ["limitations", "limits", "assumptions", "notes", "scope"];
/// Lists in a verb's help: its options, and the ways to call it. Each entry gets a line of its own, however many there are.
const CALLS: [&str; 4] = ["flags", "binding_flags", "options", "usage"];

#[derive(Default)]
struct Rows {
    rows: Vec<(String, String)>,
    /// Lists of records with the same fields. The first line holds the field names.
    tables: Vec<(String, Vec<Vec<String>>)>,
    /// How many of the tables come before the rows.
    lead: usize,
    sentences: Vec<(String, Vec<String>)>,
    /// Whether something was left out of the table.
    hidden: bool,
    /// The fields of the payload that were left out, or shown only in part.
    absent: Vec<String>,
}

/// Whether `shows` names all of the field at `path`. The named columns of a list are a part.
fn shown_whole(value: &Value, path: &str, shows: &[&str]) -> bool {
    *value == Value::Null
        || shows.contains(&path)
        || match value {
            Value::Object(fields) => {
                !fields.is_empty()
                    && fields
                        .iter()
                        .all(|(key, value)| shown_whole(value, &format!("{path}.{key}"), shows))
            }
            _ => false,
        }
}

impl Rows {
    /// The fields at `shows`, then the payload's own caveats. Everything, when none of `shows` is there.
    fn choose(payload: &Value, shows: &[&str]) -> Self {
        let mut rows = Self::default();
        for shown in shows {
            // `list[a, b.c]` names the columns to show of a list of records.
            let (path, columns) = shown.split_once('[').unwrap_or((*shown, ""));
            let Some(value) = payload.at(path).filter(|v| **v != Value::Null) else {
                continue;
            };
            match named_columns(value, columns.trim_end_matches(']')) {
                Some(lines) => rows.tables.push((path.to_owned(), lines)),
                None => rows.add(path, value),
            }
            if rows.rows.is_empty() {
                rows.lead = rows.tables.len();
            }
        }
        if rows.rows.is_empty() && rows.tables.is_empty() {
            rows = Self::default();
            rows.add("", payload);
        } else if let Value::Object(fields) = payload {
            for (key, value) in fields {
                if let (true, Some(lines)) = (SENTENCES.contains(&key.as_str()), sentences(value)) {
                    rows.sentences.push((key.clone(), lines));
                } else if !SHOWN_ABOVE.contains(&key.as_str()) && !shown_whole(value, key, shows) {
                    let deeper = |path: &&str| path.split(['.', '[']).next() == Some(key.as_str());
                    let part = shows.iter().any(deeper);
                    rows.absent
                        .push(format!("{key}{}", if part { " (part)" } else { "" }));
                }
            }
            rows.hidden = true;
        }
        rows
    }

    fn add(&mut self, path: &str, value: &Value) {
        match value {
            Value::Object(fields) => {
                if let Some(text) = range(fields).or_else(|| quantity(fields)) {
                    self.rows.push((path.to_owned(), text));
                    return;
                }
                for (key, value) in fields {
                    if path.is_empty() && SHOWN_ABOVE.contains(&key.as_str()) {
                        continue;
                    }
                    let derivation = is_derivation(key) && !matches!(value, Value::Text(_));
                    let document = value.as_str().is_some_and(|text| text.contains('\n'));
                    if derivation || document || *value == Value::Null || is_digest(value) {
                        self.hidden = true;
                        if path.is_empty() && *value != Value::Null {
                            self.absent.push(key.clone());
                        }
                        continue;
                    }
                    let child = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    let list = value.as_array().is_some_and(|items| !items.is_empty());
                    match sentences(value) {
                        Some(words) if list && key == "example" => {
                            self.rows.push((child, robot::command_line(&words)));
                        }
                        Some(lines)
                            if SENTENCES.contains(&key.as_str())
                                || (list && CALLS.contains(&key.as_str())) =>
                        {
                            self.sentences.push((child, lines));
                        }
                        _ => self.add(&child, value),
                    }
                }
            }
            Value::Array(items) if items.is_empty() => {
                self.rows.push((path.to_owned(), "none".to_owned()));
            }
            Value::Array(items) => {
                let scalars: Option<Vec<String>> = items.iter().map(scalar).collect();
                if scalars.as_ref().is_some_and(|s| s.len() > LONG_LIST) {
                    self.hidden = true;
                    if !path.contains(['.', '[']) {
                        self.absent.push(path.to_owned());
                    }
                } else if let Some(scalars) = scalars {
                    self.rows.push((path.to_owned(), scalars.join(", ")));
                } else if let Some(lines) = same_fields(items) {
                    self.tables.push((path.to_owned(), lines));
                } else {
                    for (index, item) in items.iter().enumerate() {
                        self.add(&format!("{path}[{index}]"), item);
                    }
                }
            }
            other => {
                if let Some(text) = scalar(other) {
                    self.rows.push((path.to_owned(), text));
                }
            }
        }
    }

    fn print(&self, out: &mut String) {
        let width = self
            .rows
            .iter()
            .map(|(name, _)| name.chars().count())
            .max()
            .unwrap_or(0)
            .min(56);
        let (first, others) = self.tables.split_at(self.lead);
        print_tables(first, out);
        if !self.rows.is_empty() {
            out.push('\n');
        }
        for (name, value) in &self.rows {
            let _ = writeln!(out, "{name:<width$}  {value}");
        }
        print_tables(others, out);
        for (name, lines) in &self.sentences {
            let _ = writeln!(out, "\n{name}");
            for line in lines {
                let _ = writeln!(out, "  - {line}");
            }
        }
        if !self.absent.is_empty() {
            // No full stop: it would look like a part of the last name.
            let names = self.absent.join(", ");
            let _ = writeln!(
                out,
                "\nThe JSON output (--format json) has more detail, also on: {names}"
            );
        } else if self.hidden {
            out.push_str("\nThe JSON output (--format json) has more detail.\n");
        }
    }
}

fn print_tables(tables: &[(String, Vec<Vec<String>>)], out: &mut String) {
    for (name, lines) in tables {
        let _ = writeln!(out, "\n{name}");
        let wide = |column: usize| lines.iter().map(|l| l[column].chars().count()).max();
        let widths: Vec<usize> = (0..lines[0].len()).filter_map(wide).collect();
        for line in lines {
            let cells: Vec<String> = line
                .iter()
                .zip(&widths)
                .map(|(cell, width)| format!("{cell:<width$}"))
                .collect();
            let _ = writeln!(out, "  {}", cells.join("  ").trim_end());
        }
    }
}

/// A BLAKE3 digest, or an identifier that ends in one.
fn is_digest(value: &Value) -> bool {
    value
        .as_str()
        .and_then(|text| text.rsplit(':').next())
        .is_some_and(|last| last.len() == 64 && last.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// One table cell: a scalar, a range, a quantity, or a list of scalars.
fn cell(value: &Value) -> Option<String> {
    match value {
        Value::Object(fields) => range(fields).or_else(|| quantity(fields)),
        Value::Array(items) if items.is_empty() => Some("none".to_owned()),
        Value::Array(items) if items.len() <= LONG_LIST => {
            let items: Option<Vec<String>> = items.iter().map(scalar).collect();
            items.map(|items| items.join(", "))
        }
        Value::Array(_) => None,
        other => scalar(other),
    }
}

/// The columns `a, b.c` of a list of records, with their names in the first line. One verb can answer with different kinds
/// of records, so a column is left out when no record has its field. A field that is there and empty stays.
fn named_columns(value: &Value, columns: &str) -> Option<Vec<Vec<String>>> {
    let items = value.as_array()?;
    let names: Vec<&str> = columns
        .split(", ")
        .filter(|name| {
            let field = name.split('.').next().unwrap_or(name);
            items.iter().any(|item| item.get(field).is_some())
        })
        .collect();
    if names.is_empty() {
        return None;
    }
    let mut lines = vec![names.iter().map(|&name| name.to_owned()).collect()];
    for item in items {
        let line = names
            .iter()
            .map(|name| cell(item.at(name).unwrap_or(&Value::Null)));
        lines.push(line.collect::<Option<_>>()?);
    }
    Some(lines)
}

/// Records with the same fields, each of which fits a cell: the field names, then one line per record.
fn same_fields(items: &[Value]) -> Option<Vec<Vec<String>>> {
    let Value::Object(first) = items.first()? else {
        return None;
    };
    let names: Vec<String> = first.iter().map(|(name, _)| name.clone()).collect();
    let mut lines = vec![names];
    for item in items {
        let Value::Object(fields) = item else {
            return None;
        };
        if !fields.iter().map(|(name, _)| name).eq(&lines[0]) {
            return None;
        }
        let cells: Option<Vec<String>> = fields.iter().map(|(_, value)| cell(value)).collect();
        lines.push(cells?);
    }
    Some(lines)
}

fn sentences(value: &Value) -> Option<Vec<String>> {
    match value {
        Value::Text(text) => Some(vec![text.clone()]),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect(),
        _ => None,
    }
}

/// `{lo, hi}` with an optional unit, on one line.
fn range(fields: &[(String, Value)]) -> Option<String> {
    let find = |key: &str| fields.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let lo = scalar(find("lo")?)?;
    let hi = scalar(find("hi")?)?;
    if fields
        .iter()
        .any(|(k, _)| !matches!(k.as_str(), "lo" | "hi" | "unit"))
    {
        return None;
    }
    let mut out = if lo == hi {
        lo
    } else {
        format!("{lo} to {hi}")
    };
    if let Some(unit) = find("unit").and_then(Value::as_str).filter(|u| *u != "1") {
        let _ = write!(out, " {unit}");
    }
    Some(out)
}

/// A quantity with its origin, or a value with its unit, on one line. Its source stays in the JSON.
fn quantity(fields: &[(String, Value)]) -> Option<String> {
    if let [(value, amount), (unit, Value::Text(name))] = fields
        && (value.as_str(), unit.as_str()) == ("value", "unit")
    {
        return Some(format!("{} {name}", scalar(amount)?));
    }
    let find = |keys: &[&str]| {
        fields
            .iter()
            .find(|(k, _)| keys.contains(&k.as_str()))
            .map(|(_, v)| v)
    };
    let known = ["quantity", "nominal", "origin", "input_kind", "source"];
    if !fields.iter().all(|(k, _)| known.contains(&k.as_str())) {
        return None;
    }
    let amount = match find(&["quantity"])? {
        Value::Object(fields) => range(fields)?,
        other => scalar(other)?,
    };
    Some(
        match find(&["origin", "input_kind"]).and_then(Value::as_str) {
            Some(origin) => format!("{amount} ({origin})"),
            None => amount,
        },
    )
}

/// A scalar as text. An exact fraction or a long decimal is rounded, marked `≈`. The JSON has every digit.
fn scalar(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => "not given".to_owned(),
        Value::Bool(true) => "yes".to_owned(),
        Value::Bool(false) => "no".to_owned(),
        Value::Number(text) => long(text).unwrap_or_else(|| text.clone()),
        Value::Text(text) => decimal(text)
            .or_else(|| long(text))
            .unwrap_or_else(|| text.clone()),
        Value::Array(_) | Value::Object(_) => return None,
    })
}

/// A decimal with more than nine significant digits, rounded.
fn long(text: &str) -> Option<String> {
    let mantissa = text.split(['e', 'E']).next()?;
    let digits = mantissa.strip_prefix('-').unwrap_or(mantissa);
    if !digits.contains('.') || !digits.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let digits = digits.replace('.', "");
    let significant = digits.trim_start_matches('0').len();
    (significant > 9)
        .then(|| rounded(text.parse().ok()?))
        .flatten()
}

fn decimal(text: &str) -> Option<String> {
    let (top, bottom) = text.split_once('/')?;
    let whole = |s: &str| {
        let digits = s.strip_prefix('-').unwrap_or(s);
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<f64>().ok())
            .flatten()
    };
    rounded(whole(top)? / whole(bottom)?)
}

/// Six significant digits. A number below 0.0001 is written as a power of ten.
fn rounded(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let short = |text: &str| {
        let part = text.contains('.').then(|| text.trim_end_matches('0'));
        part.map_or(text, |part| part.trim_end_matches('.'))
            .to_owned()
    };
    // Rounding first gives the exponent of the number that is shown.
    let scientific = format!("{value:.5e}");
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    if value != 0.0 && exponent < -4 {
        return Some(format!("≈{}e{exponent}", short(mantissa)));
    }
    let places = usize::try_from((5 - exponent).max(0)).ok()?;
    Some(format!("≈{}", short(&format!("{value:.places$}"))))
}

#[cfg(test)]
mod tests {
    use super::{Rows, Value, range, scalar};

    fn shown(json: &str) -> String {
        scalar(&Value::parse(json).unwrap()).unwrap()
    }

    #[test]
    fn a_table_rounds_long_numbers_and_leaves_the_others() {
        for (json, text) in [
            ("0.30589973512104696", "≈0.3059"),
            ("186.66666666666666", "≈186.667"),
            ("-1.8168796405886513e-3", "≈-0.00181688"),
            ("0.00000000000007228014483236697", "≈7.22801e-14"),
            ("0.00000999999999999", "≈1e-5"),
            ("1234567.8901234", "≈1234568"),
            ("\"9/10\"", "≈0.9"),
            ("\"1/9000000\"", "≈1.11111e-7"),
            // A diffusion coefficient in m^2/s. It used to read "≈0".
            ("\"1/10000000000000\"", "≈1e-13"),
            // Nine digits or fewer, and whole numbers, stay as they are.
            ("0.00019999", "0.00019999"),
            ("123456.789", "123456.789"),
            ("12345678901", "12345678901"),
            ("-0", "-0"),
            // Text that only looks like a number.
            ("\"10.3390/ma11101896\"", "10.3390/ma11101896"),
            ("\"2026.12.2212345\"", "2026.12.2212345"),
        ] {
            assert_eq!(shown(json), text, "{json}");
        }
    }

    #[test]
    fn a_verb_can_name_the_columns_of_a_list_and_put_it_first() {
        let payload = Value::parse(
            r#"{"target":105,"slots":[
                {"name":"diol","supplier":null,"amount":{"value":"70","unit":"g","mode":"exact"},"hazards":[]},
                {"name":"iso","amount":{"value":"124593/3000","unit":"g","mode":"index"},"hazards":["a","b"]}
            ]}"#,
        )
        .unwrap();
        let print = |shows: &[&str]| {
            let mut out = String::new();
            Rows::choose(&payload, shows).print(&mut out);
            out
        };
        let named = "slots[name, amount.value, amount.unit, hazards]";
        let table = "\nslots\n  name  amount.value  amount.unit  hazards\n  diol  70            g            none\n  iso   ≈41.531       g            a, b\n";
        let row = "\ntarget  105\n";
        assert!(print(&[named, "target"]).starts_with(&format!("{table}{row}")));
        assert!(print(&["target", named]).starts_with(&format!("{row}{table}")));
        // An empty column says so, and one that no record has is left out. The records of an unnamed list with a nested
        // object stay apart.
        let supplier = "\nslots\n  name  supplier\n  diol  not given\n  iso   not given\n";
        assert!(print(&["slots[name, supplier]"]).starts_with(supplier));
        assert!(print(&["slots[name, wiped.top]"]).starts_with("\nslots\n  name\n  diol\n  iso\n"));
        assert!(print(&["slots"]).contains("slots[1].amount.value"));
        assert!(print(&[named]).ends_with(", also on: target, slots (part)\n"));
        assert!(print(&["slots", "target"]).ends_with(" has more detail.\n"));
    }

    #[test]
    fn a_table_names_what_it_leaves_out() {
        let payload = Value::parse(
            r#"{"kept":1,"dropped":2,"none":null,"both":{"a":1,"b":2},"one":{"a":1,"b":"no equilibrium"}}"#,
        )
        .unwrap();
        let rows = Rows::choose(&payload, &["kept", "both.a", "both.b", "one.a"]);
        assert_eq!(rows.absent, ["dropped", "one (part)"]);
    }

    #[test]
    fn a_range_with_equal_ends_after_rounding_is_one_number() {
        let line = |json: &str| match Value::parse(json).unwrap() {
            Value::Object(fields) => range(&fields).unwrap(),
            _ => unreachable!(),
        };
        assert_eq!(
            line(r#"{"lo":0.0015563711330217247,"hi":0.001556371133022054,"unit":"mol"}"#),
            "≈0.00155637 mol"
        );
        assert_eq!(
            line(r#"{"lo":20.352242994619946,"hi":24.84229598532484}"#),
            "≈20.3522 to ≈24.8423"
        );
        assert_eq!(line(r#"{"lo":3.387,"hi":4.397}"#), "3.387 to 4.397");
    }
}

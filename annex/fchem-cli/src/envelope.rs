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
                refusal_json(r, self.argv),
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
        // Without a verb the command is `fchem` itself.
        let mut out = match self.command {
            ["fchem"] => "fchem".to_owned(),
            verb => format!("fchem {}", verb.join(" ")),
        };
        let _ = write!(out, "\n{} | not admitted | {PROVENANCE}\n", self.class());
        let payload = match self.outcome {
            Ok(payload) => Some(payload.as_str()),
            Err(r) => {
                let _ = write!(
                    out,
                    "\nRefused: {} (exit {})\nWhy: {}\nWhat would help: {}\n",
                    r.code,
                    r.exit,
                    readable(&r.what, self.argv),
                    r.fix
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

fn refusal_json(r: &Refused, typed: &[String]) -> String {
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
    let _ = write!(
        out,
        ",\"what\":{}}}",
        json::string(&readable(&r.what, typed))
    );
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
/// Lists in a verb's help: its arguments, and the ways to call it. Each entry gets a line of its own, however many there are.
const CALLS: [&str; 3] = ["arguments", "options", "usage"];
/// The layout of an input file, in a verb's help. It has many lines, and the table prints them as they are.
const LAYOUTS: [&str; 3] = ["format", "input_format", "layout"];

#[derive(Default)]
struct Rows {
    /// One block per selected record, so repeated answers and their sub-tables stay together.
    sections: Vec<(String, Self)>,
    rows: Vec<(String, String)>,
    /// Lists of records with the same fields. The first line holds the field names.
    tables: Vec<(String, Vec<Vec<String>>)>,
    /// How many of the tables come before the rows.
    lead: usize,
    sentences: Vec<(String, Vec<String>)>,
    layouts: Vec<(String, String)>,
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
            if let Some((list, nested)) = path.split_once(".*.") {
                if let Some(items) = payload.at(list).and_then(Value::as_array) {
                    rows.sections(list, items, nested, columns.trim_end_matches(']'));
                }
                continue;
            }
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
        if rows.rows.is_empty() && rows.tables.is_empty() && rows.sections.is_empty() {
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

    /// `list.*.payload[query, ...]` shows one block for each payload with the first field.
    /// Fields after the first can differ by stage. Keep both order and original record numbers.
    fn sections(&mut self, list: &str, items: &[Value], nested: &str, fields: &str) {
        let first = fields.split(", ").next().unwrap_or_default();
        for (index, item) in items.iter().enumerate() {
            let Some(value) = item.at(nested).filter(|v| v.at(first).is_some()) else {
                continue;
            };
            let mut section = Self::default();
            for field in fields.split(", ") {
                if let Some(part) = value.at(field) {
                    section.add(field, part);
                }
            }
            let mut title = format!("{list}[{index}].{nested}");
            if let Some(stage) = item.get("stage").and_then(Value::as_str) {
                let _ = write!(title, " ({stage})");
            }
            self.sections.push((title, section));
        }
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
                    let child = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    let derivation = is_derivation(key) && !matches!(value, Value::Text(_));
                    let text = value.as_str().filter(|text| text.contains('\n'));
                    if let (Some(text), true) = (text, LAYOUTS.contains(&key.as_str())) {
                        self.layouts.push((child, text.to_owned()));
                        continue;
                    }
                    let document = text.is_some();
                    if derivation || document || *value == Value::Null || is_digest(value) {
                        self.hidden = true;
                        if path.is_empty() && *value != Value::Null {
                            self.absent.push(key.clone());
                        }
                        continue;
                    }
                    let list = value.as_array().is_some_and(|items| !items.is_empty());
                    match sentences(value) {
                        Some(words) if list && key == "example" => {
                            self.rows.push((child, robot::command_line(&words)));
                        }
                        // A list of options is known by its first word. Its name differs from command to command.
                        Some(lines)
                            if SENTENCES.contains(&key.as_str())
                                || (list
                                    && (CALLS.contains(&key.as_str())
                                        || lines[0].starts_with("--"))) =>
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
        for (title, section) in &self.sections {
            let _ = writeln!(out, "\n{title}");
            section.print(out);
        }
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
        for (name, text) in &self.layouts {
            let _ = writeln!(out, "\n{name}\n{}", text.trim_end());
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

/// A scalar as text. Keep short exact decimals, marking only rounded displays with `≈`.
fn scalar(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => "not given".to_owned(),
        Value::Bool(true) => "yes".to_owned(),
        Value::Bool(false) => "no".to_owned(),
        Value::Number(text) => long(text).unwrap_or_else(|| text.clone()),
        Value::Text(text) => text
            .split_once('/')
            .and_then(|(top, bottom)| exact(top, bottom))
            .map(|s| long(&s).unwrap_or(s))
            .or_else(|| decimal(text, DIGITS))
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
        .then(|| rounded(text.parse().ok()?, DIGITS))
        .flatten()
}

fn decimal(text: &str, digits: usize) -> Option<String> {
    let (top, bottom) = text.split_once('/')?;
    let whole = |s: &str| {
        let digits = s.strip_prefix('-').unwrap_or(s);
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<f64>().ok())
            .flatten()
    };
    rounded(whole(top)? / whole(bottom)?, digits)
}

/// The units that follow a number in a refusal.
const UNITS: [&str; 13] = [
    "g", "kg", "mg", "g/cm³", "kg/m³", "m", "m³", "eq", "g/eq", "J/g", "kJ/kg", "%", "K",
];

/// The words after a value without a unit: an index of 21/20 is below 10, 903/4000 mass percent.
const AFTER_A_VALUE: [&str; 3] = ["is", "exceeds", "mass"];

/// What a refusal says, with its exact fractions as decimals: `801/5 g` becomes `160.2 g`. A rounded one gets `≈`.
///
/// This is for a fraction with a unit or one of the words above after it, for one with more than six digits above or
/// below the line, and for one in a range `[5523/50,2836/25]` that equals a decimal. Others are examples such as 1/3.
/// What stands in quotation marks or was `typed` stays as it is. A rounded value gets more digits if it would read
/// like another number of the sentence or like a round number, because the difference may be the reason for the
/// refusal. If 15 digits do not show it, the sentence keeps its fractions.
pub(crate) fn readable(sentence: &str, typed: &[String]) -> String {
    // An `f64` does not hold more than 15 for certain. With 17, 0.3 would read 0.29999999999999999.
    (DIGITS..=15)
        .find_map(|digits| with_digits(sentence, typed, digits))
        .unwrap_or_else(|| sentence.to_owned())
}

/// `None` if a rounded value reads like another number of the sentence or is `too_round`.
fn with_digits(sentence: &str, typed: &[String], digits: usize) -> Option<String> {
    let mut out = String::with_capacity(sentence.len());
    let mut others = String::new();
    let mut shown: Vec<(&str, String)> = Vec::new();
    let mut quote = None;
    let mut rest = sentence;
    let mut before = ' ';
    let mut in_brackets = false;
    while let Some(first) = rest.chars().next() {
        match quote {
            Some(end) if first == end => quote = None,
            None if matches!(first, '"' | '`') => quote = Some(first),
            None if matches!(first, '[' | ']') => in_brackets = first == '[',
            _ => {}
        }
        let free = quote.is_none() && matches!(before, ' ' | '(' | '[' | ',');
        let found = if free {
            let end_of_range = sentence[..sentence.len() - rest.len()].ends_with(" to ");
            fraction(rest, typed, digits, end_of_range, in_brackets)
        } else {
            None
        };
        if let Some((token, text)) = found {
            out.push_str(&text);
            others.push(' ');
            shown.push((token, text));
            rest = &rest[token.len()..];
            before = '0';
        } else {
            out.push(first);
            others.push(first);
            rest = &rest[first.len_utf8()..];
            before = first;
        }
    }
    // The other numbers are rounded in the same way. So whoever compares the numbers that are shown sees the right one
    // as the larger.
    let value = |text: &str| -> Option<f64> {
        let text = text.trim_start_matches('≈');
        let short = decimal(text, digits).or_else(|| rounded(text.parse().ok()?, digits))?;
        let short = short.trim_start_matches('≈').parse::<f64>();
        short.ok().map(f64::abs)
    };
    let written: Vec<f64> = others
        .split(|c: char| !matches!(c, '0'..='9' | '.' | '/'))
        .filter_map(|word| value(word.trim_matches(['.', '/'])))
        .collect();
    let mut rounded_ones = shown.iter().filter(|(_, text)| text.starts_with('≈'));
    let clashes = rounded_ones.any(|(token, text)| {
        too_round(token, text, digits)
            || value(text).is_some_and(|own| {
                let same = |other: f64| other.total_cmp(&own).is_eq();
                written.iter().any(|&other| same(other))
                    || shown
                        .iter()
                        .any(|(other, said)| other != token && value(said).is_some_and(same))
            })
    });
    (!clashes).then_some(out)
}

/// Whether a rounded value has fewer than `digits` digits although its fraction is another number: `≈0.5` for
/// 0.50000000000000001. Limits are round numbers, so a value just beyond one would read as allowed.
fn too_round(token: &str, text: &str, digits: usize) -> bool {
    let text = text.trim_start_matches('≈');
    let (mantissa, power) = text.split_once('e').unwrap_or((text, "0"));
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{whole}{part}");
    let significant = all.trim_start_matches(['-', '0']).trim_end_matches('0');
    let equal = || {
        let (top, bottom) = token.split_once('/')?;
        let (top, bottom): (i128, i128) = (top.parse().ok()?, bottom.parse().ok()?);
        let shown = all.parse::<i128>().ok()?.checked_mul(bottom)?;
        let power = power.parse::<i32>().ok()? - i32::try_from(part.len()).ok()?;
        let scale = 10_i128.checked_pow(power.unsigned_abs())?;
        Some(if power < 0 {
            top.checked_mul(scale)? == shown
        } else {
            top == shown.checked_mul(scale)?
        })
    };
    significant.len() < digits && equal() != Some(true)
}

/// The fraction at the start of `text` and its decimal, if `readable` is to replace it. The end of a range such as
/// `1/3 to 3/7` without a unit stays, because its start does.
fn fraction<'a>(
    text: &'a str,
    typed: &[String],
    digits: usize,
    end_of_range: bool,
    in_brackets: bool,
) -> Option<(&'a str, String)> {
    let end = text
        .find(|c: char| !matches!(c, '0'..='9' | '/' | '-'))
        .unwrap_or(text.len());
    let (token, after) = text.split_at(end);
    let (top, bottom) = token.split_once('/')?;
    let long = top.len().max(bottom.len()) > 6;
    let same = exact(top, bottom);
    let unit = after.strip_prefix(' ').is_some_and(|after| {
        let word = after.split(' ').next().unwrap_or_default();
        AFTER_A_VALUE.contains(&word) && !end_of_range
            || UNITS.contains(&word.trim_end_matches(['.', ',', ';', ':', ')', ']']))
    });
    // A letter, a point with a digit or another sign right after it: part of a name, not a number.
    let whole = after
        .chars()
        .next()
        .is_none_or(|c| matches!(c, ' ' | ',' | ';' | ':' | ')' | ']'))
        || after == "."
        || after.starts_with(". ");
    let in_range = in_brackets && same.is_some();
    if !whole || !(long || unit || in_range) || typed.iter().any(|word| word == token) {
        return None;
    }
    same.or_else(|| decimal(token, digits))
        .map(|shown| (token, shown))
}

/// The decimal that equals a fraction, if it has at most nine digits after the point.
fn exact(top: &str, bottom: &str) -> Option<String> {
    let (top, bottom): (i128, i128) = (top.parse().ok()?, bottom.parse().ok()?);
    if bottom <= 0 {
        return None;
    }
    let sign = if top < 0 { "-" } else { "" };
    (0..=9_u32).find_map(|places| {
        let scale = 10_i128.pow(places);
        let scaled = top.checked_mul(scale)?;
        (scaled % bottom == 0).then(|| {
            let value = (scaled / bottom).unsigned_abs();
            let scale = scale.unsigned_abs();
            let (whole, part) = (value / scale, value % scale);
            if places == 0 {
                format!("{sign}{whole}")
            } else {
                let width = usize::try_from(places).unwrap_or_default();
                format!("{sign}{whole}.{part:0width$}")
            }
        })
    })
}

/// The significant digits of a rounded number.
const DIGITS: usize = 6;

/// A number with that many significant digits. One below 0.0001 is written as a power of ten.
fn rounded(value: f64, digits: usize) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let short = |text: &str| {
        let part = text.contains('.').then(|| text.trim_end_matches('0'));
        part.map_or(text, |part| part.trim_end_matches('.'))
            .to_owned()
    };
    // Rounding first gives the exponent of the number that is shown.
    let scientific = format!("{value:.*e}", digits - 1);
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    if value != 0.0 && exponent < -4 {
        return Some(format!("≈{}e{exponent}", short(mantissa)));
    }
    let places = usize::try_from((i32::try_from(digits).ok()? - 1 - exponent).max(0)).ok()?;
    Some(format!("≈{}", short(&format!("{value:.places$}"))))
}

#[cfg(test)]
mod tests {
    use super::{Refused, Rows, Value, range, readable, refusal_json, scalar};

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
            ("\"9/10\"", "0.9"),
            ("\"-1/400\"", "-0.0025"),
            ("\"11/2000\"", "0.0055"),
            ("\"3/3\"", "1"),
            ("\"1/1000000000\"", "0.000000001"),
            ("\"1/3\"", "≈0.333333"),
            ("\"1234567891/10\"", "≈123456789"),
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
    fn a_refusal_shows_its_fractions_as_decimals() {
        for (sentence, shown) in [
            (
                "the mass_g recipe commands 139578614699519/931068600063 g, but the binding requests 801/5 g",
                "the mass_g recipe commands ≈149.912 g, but the binding requests 160.2 g",
            ),
            ("the gap is -1/8 g.", "the gap is -0.125 g."),
            ("1/16 g is left", "0.0625 g is left"),
            (
                "the use temperature 5963/20 K is below the lowest tested temperature 6663/20 K",
                "the use temperature 298.15 K is below the lowest tested temperature 333.15 K",
            ),
            (
                "water (7/2 g) and NCO groups (100/3 g)",
                "water (3.5 g) and NCO groups (≈33.3333 g)",
            ),
            (
                "inside [1234567/1000,7654321/7] kg/m³",
                "inside [1234.567,≈1093474] kg/m³",
            ),
            ("a mass of 1/30000000 g", "a mass of ≈3.33333e-8 g"),
            ("from 6000000/2 on", "from 3000000 on"),
            // A rounded value that would read like another number gets more digits.
            (
                "the recipe commands 139578614699519/931068600063 g, but the binding requests 149.912 g",
                "the recipe commands ≈149.9123 g, but the binding requests 149.912 g",
            ),
            (
                "the recipe commands 139578614699519/931068600063 g, but the binding requests 149.9123 g",
                "the recipe commands ≈149.91228 g, but the binding requests 149.9123 g",
            ),
            (
                "a dilution error of 3000001/300000000 exceeds the declared bound 1/100",
                "a dilution error of ≈0.010000003 exceeds the declared bound 1/100",
            ),
            (
                "the parts add up to 299999999/3000000, not 100",
                "the parts add up to ≈99.9999997, not 100",
            ),
            (
                "3333333/10000001 g is not 3333334/10000001 g",
                "≈0.3333333 g is not ≈0.3333334 g",
            ),
            // So does one that would read like a round number, even if the sentence does not name the limit.
            (
                "the probe moves at 5000000001/10000000000 m/s",
                "the probe moves at ≈0.5000000001 m/s",
            ),
            (
                "2000000300/1000 g of 20000003/10 g",
                "2000000.3 g of 2000000.3 g",
            ),
            ("a batch of 6000001/3 g", "a batch of ≈2000000.3 g"),
            // Values without a unit. The limits beside them stay as they are.
            (
                "a target isocyanate index of 21/20 is below 10",
                "a target isocyanate index of 1.05 is below 10",
            ),
            (
                "an NCO content from 903/4000 mass percent is below 1 %",
                "an NCO content from 0.22575 mass percent is below 1 %",
            ),
            (
                "dilution error 1979/21 exceeds the declared bound 0",
                "dilution error ≈94.2381 exceeds the declared bound 0",
            ),
            (
                "a group ratio of 101/2 is outside 1/50 to 50",
                "a group ratio of 50.5 is outside 1/50 to 50",
            ),
            // Ranges of a recipe file, which were typed as decimals.
            (
                "nominal 128 lies outside the declared range [5523/50,2836/25]",
                "nominal 128 lies outside the declared range [110.46,113.44]",
            ),
            (
                "slot \"triol\": range [-7/2, 1/3] is reversed",
                "slot \"triol\": range [-3.5, 1/3] is reversed",
            ),
            (
                "outside [1/2, 3/4], as 1/2 is",
                "outside [0.5, 0.75], as 0.5 is",
            ),
            ("not in [1/2] but 1/2", "not in [0.5] but 1/2"),
            // This one is a round number.
            ("a mass of 1/10000000000 g", "a mass of ≈1e-10 g"),
        ] {
            assert_eq!(readable(sentence, &[]), shown);
        }
        // Left alone: examples, names, units, quoted values that are there to be copied, and what is no fraction.
        for same in [
            "Write a number like 54.5, -3 or 1/3, without a unit.",
            "a group ratio of 60 is outside 1/50 to 50",
            "a scale of 1/3 to 3/7 is outside 1/2 to 2",
            "programmed_total_g = \"139578614699519/931068600063\", above its first [table]",
            "Write `--batch-g 801/5 g or less` instead",
            "an effusivity in W s^(1/2)/(m^2 K)",
            "cannot read runs/20261224/1234567/weighed.toml",
            "cannot read 20261224/1234567.toml",
            "1234567/0 g is no number",
            "the record of 20261224/12/24 is missing",
            "105.14/3 g per group",
            // Typed on the command line.
            "cannot read 20261224/12: No such file",
            // Closer to 100 than an `f64` can tell.
            "the parts add up to 299999999999999999999999/3000000000000000000000, not 100",
            // Just above 0.5 and just above 0.3, which 17 digits would show as 0.29999999999999999.
            "the probe moves at 50000000000000001/100000000000000000 m/s. That is outside",
            "a share of 30000000000000000001/100000000000000000000 is too much",
        ] {
            assert_eq!(readable(same, &["20261224/12".to_owned()]), same);
        }
        let refused = Refused::usage("the batch has 801/5 g", "Weigh 1/3 g more.");
        let line = refusal_json(&refused, &[]);
        assert!(line.contains("the batch has 160.2 g"), "{line}");
        // Advice is there to be followed, and `fchem` does not read ≈0.333333.
        assert!(line.contains("Weigh 1/3 g more."), "{line}");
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
        let table = "\nslots\n  name  amount.value  amount.unit  hazards\n  diol  70            g            none\n  iso   41.531        g            a, b\n";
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

//! A strict, std-only reader for the TOML subset the `fchem.recipe.v1` files use (§31.5, §31.6): `key = value` pairs,
//! `[dotted.table]` headers, basic strings, numbers, booleans, arrays and inline tables, with `#` comments. An inline
//! table may span lines (TOML 1.1), as the plan's §31.5 file does.
//!
//! Numbers are kept as their source text, never converted through `f64`: a datasheet value written `21.5` is read as
//! the exact decimal 43/2, and whether a number was written as a float is kept so a commanded amount can refuse it.
//! Duplicate keys, unterminated values, `[[array]]` tables, literal strings, dates and exponents are refused.

use crate::refusal::{FormulationRefusal, FormulationResult};
use fchem_elements::RefusalCode;
use std::collections::{BTreeMap, BTreeSet};

/// Inputs above this many bytes refuse before parsing.
pub const MAX_DOCUMENT_BYTES: usize = 256 * 1024;
const MAX_DEPTH: usize = 16;

/// A parsed value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Str(String),
    /// A number's source text; `float` is true when it has a fractional part.
    Num {
        text: String,
        float: bool,
    },
    Bool(bool),
    Array(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Str(_) => "string",
            Value::Num { float: true, .. } => "float",
            Value::Num { float: false, .. } => "integer",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }
}

pub(crate) fn syntax(line: usize, reason: impl Into<String>) -> FormulationRefusal {
    FormulationRefusal::core(
        RefusalCode::CompositionUnclosed,
        format!("recipe file line {line}: {}", reason.into()),
        "Write the recipe in the fchem.recipe.v1 TOML subset: quoted exact amounts, numeric datasheet values, \
         arrays, inline tables and [table] headers.",
    )
}

struct Parser<'a> {
    rest: &'a str,
    line: usize,
}

type Table = BTreeMap<String, Value>;

/// Parse one section at a time. Only headers create extensible tables.
/// Inline table values stay sealed, even when empty.
pub fn parse(text: &str) -> FormulationResult<Table> {
    if text.len() > MAX_DOCUMENT_BYTES {
        return Err(syntax(
            0,
            format!("document exceeds {MAX_DOCUMENT_BYTES} bytes"),
        ));
    }
    let mut p = Parser {
        rest: text,
        line: 1,
    };
    let mut root = Table::new();
    let mut headers = BTreeSet::new();
    let mut table = &mut root;
    let mut depth = 0;
    p.whitespace();
    while !p.rest.is_empty() {
        if p.take("[") {
            table = &mut root;
            let mut path = Vec::new();
            loop {
                if path.len() == MAX_DEPTH {
                    return Err(syntax(p.line, "tables nest too deeply"));
                }
                p.spaces();
                let key = p.key()?;
                p.spaces();
                let last = p.take("]");
                if !last && !p.take(".") {
                    return Err(syntax(p.line, "unterminated table header"));
                }
                path.push(key.clone());
                let new = headers.insert(path.clone());
                if (!new && last) || (new && table.contains_key(&key)) {
                    return Err(syntax(p.line, format!("table {path:?} is defined twice")));
                }
                let Value::Table(inner) = table
                    .entry(key)
                    .or_insert_with(|| Value::Table(Table::new()))
                else {
                    return Err(syntax(p.line, "expected a table"));
                };
                table = inner;
                if last {
                    break;
                }
            }
            depth = path.len();
        } else {
            p.field(table, depth, false)?;
        }
        p.spaces();
        if !p.newline() && !p.rest.is_empty() {
            return Err(syntax(p.line, "expected the end of the line"));
        }
        p.whitespace();
    }
    Ok(root)
}

impl Parser<'_> {
    fn take(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.rest.strip_prefix(prefix) {
            self.rest = rest;
            return true;
        }
        false
    }

    fn spaces(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
    }

    fn newline(&mut self) -> bool {
        if self.rest.starts_with('#') {
            self.rest = self.rest.trim_start_matches(|c| c != '\n');
        }
        let newline = self.take("\n") || self.take("\r\n");
        self.line += usize::from(newline);
        newline
    }

    fn whitespace(&mut self) {
        self.spaces();
        while self.newline() {
            self.spaces();
        }
    }

    fn key(&mut self) -> FormulationResult<String> {
        if self.take("\"") {
            return self.string();
        }
        let key = self
            .rest
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
            .next()
            .unwrap_or_default();
        if key.is_empty() {
            return Err(syntax(self.line, "expected a key"));
        }
        self.rest = &self.rest[key.len()..];
        Ok(key.to_owned())
    }

    fn string(&mut self) -> FormulationResult<String> {
        let mut out = String::new();
        while let Some(c) = self.rest.chars().next() {
            self.rest = &self.rest[c.len_utf8()..];
            match c {
                '"' => return Ok(out),
                '\\' if self.take("\"") => out.push('"'),
                '\\' if self.take("\\") => out.push('\\'),
                '\\' if self.take("n") => out.push('\n'),
                '\\' if self.take("t") => out.push('\t'),
                '\\' => return Err(syntax(self.line, "unsupported string escape")),
                '\0'..='\x08' | '\x0a'..='\x1f' | '\x7f' => {
                    return Err(syntax(self.line, "control character in string"));
                }
                _ => out.push(c),
            }
        }
        Err(syntax(self.line, "unterminated string"))
    }

    fn field(&mut self, table: &mut Table, depth: usize, inline: bool) -> FormulationResult<()> {
        let line = self.line;
        let key = self.key()?;
        let skip = if inline {
            Self::whitespace
        } else {
            Self::spaces
        };
        skip(self);
        if !self.take("=") {
            return Err(syntax(line, format!("expected '=' after key {key:?}")));
        }
        skip(self);
        if table.insert(key.clone(), self.value(depth)?).is_some() {
            return Err(syntax(line, format!("key {key:?} is defined twice")));
        }
        Ok(())
    }

    fn value(&mut self, depth: usize) -> FormulationResult<Value> {
        if self.take("\"") {
            return self.string().map(Value::Str);
        }
        if self.take("true") {
            return Ok(Value::Bool(true));
        }
        if self.take("false") {
            return Ok(Value::Bool(false));
        }
        let array = self.take("[");
        if !array && !self.take("{") {
            return self.number();
        }
        if depth == MAX_DEPTH {
            return Err(syntax(self.line, "values nest too deeply"));
        }
        let end = if array { "]" } else { "}" };
        let mut items = Vec::new();
        let mut fields = Table::new();
        self.whitespace();
        if !self.take(end) {
            loop {
                if array {
                    items.push(self.value(depth + 1)?);
                } else {
                    self.field(&mut fields, depth + 1, true)?;
                }
                self.whitespace();
                if self.take(end) {
                    break;
                }
                if !self.take(",") {
                    return Err(syntax(self.line, format!("expected ',' or '{end}'")));
                }
                self.whitespace();
                if array && self.take(end) {
                    break;
                }
            }
        }
        Ok(if array {
            Value::Array(items)
        } else {
            Value::Table(fields)
        })
    }

    fn number(&mut self) -> FormulationResult<Value> {
        let start = self.rest;
        let digits = |c: char| c.is_ascii_digit();
        let whole = start.strip_prefix(['+', '-']).unwrap_or(start);
        self.rest = whole.trim_start_matches(digits);
        let n = whole.len() - self.rest.len();
        if n == 0 || (n > 1 && whole.starts_with('0')) {
            return Err(syntax(
                self.line,
                "expected a decimal number without leading zeros",
            ));
        }
        let float = self.take(".");
        if float {
            let fraction = self.rest;
            self.rest = fraction.trim_start_matches(digits);
            if fraction.len() == self.rest.len() {
                return Err(syntax(self.line, "missing fractional digits"));
            }
        }
        let text = start[..start.len() - self.rest.len()].to_owned();
        Ok(Value::Num { text, float })
    }
}

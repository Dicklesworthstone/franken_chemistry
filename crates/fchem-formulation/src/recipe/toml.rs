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
    bytes: &'a [u8],
    text: &'a str,
    pos: usize,
    line: usize,
}

/// Parse a document into its root table.
pub fn parse(text: &str) -> FormulationResult<BTreeMap<String, Value>> {
    if text.len() > MAX_DOCUMENT_BYTES {
        return Err(syntax(
            0,
            format!("document exceeds {MAX_DOCUMENT_BYTES} bytes"),
        ));
    }
    let mut parser = Parser {
        bytes: text.as_bytes(),
        text,
        pos: 0,
        line: 1,
    };
    let mut root = BTreeMap::new();
    let mut current: Vec<String> = Vec::new();
    let mut headers: BTreeSet<Vec<String>> = BTreeSet::new();
    loop {
        parser.skip_blank_lines()?;
        let Some(byte) = parser.peek() else { break };
        if byte == b'[' {
            parser.pos += 1;
            if parser.peek() == Some(b'[') {
                return Err(syntax(
                    parser.line,
                    "[[array]] tables are outside the recipe subset",
                ));
            }
            parser.skip_spaces();
            let mut path = vec![parser.key()?];
            loop {
                parser.skip_spaces();
                match parser.peek() {
                    Some(b'.') => {
                        parser.pos += 1;
                        parser.skip_spaces();
                        path.push(parser.key()?);
                    }
                    Some(b']') => {
                        parser.pos += 1;
                        break;
                    }
                    _ => return Err(syntax(parser.line, "unterminated table header")),
                }
            }
            parser.end_of_line()?;
            let table = table_at(&mut root, &path, parser.line)?;
            if !table.is_empty() || !headers.insert(path.clone()) {
                return Err(syntax(
                    parser.line,
                    format!("table [{}] is defined twice", path.join(".")),
                ));
            }
            current = path;
            continue;
        }
        let key = parser.key()?;
        parser.skip_spaces();
        if parser.peek() != Some(b'=') {
            return Err(syntax(
                parser.line,
                format!("expected `=` after key {key:?}"),
            ));
        }
        parser.pos += 1;
        parser.skip_spaces();
        let value = parser.value(0)?;
        parser.end_of_line()?;
        let table = table_at(&mut root, &current, parser.line)?;
        if table.insert(key.clone(), value).is_some() {
            return Err(syntax(parser.line, format!("key {key:?} is defined twice")));
        }
    }
    Ok(root)
}

fn table_at<'t>(
    root: &'t mut BTreeMap<String, Value>,
    path: &[String],
    line: usize,
) -> FormulationResult<&'t mut BTreeMap<String, Value>> {
    let mut table = root;
    for part in path {
        let entry = table
            .entry(part.clone())
            .or_insert_with(|| Value::Table(BTreeMap::new()));
        table = match entry {
            Value::Table(inner) => inner,
            _ => {
                return Err(syntax(
                    line,
                    format!("{part:?} is both a value and a table"),
                ));
            }
        };
    }
    Ok(table)
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some(b'#') {
            while !matches!(self.peek(), None | Some(b'\n')) {
                self.pos += 1;
            }
        }
    }

    /// Skip spaces, comments and newlines (between statements, or inside arrays).
    fn skip_blank_lines(&mut self) -> FormulationResult<()> {
        loop {
            self.skip_spaces();
            self.skip_comment();
            match self.peek() {
                Some(b'\n') => {
                    self.pos += 1;
                    self.line += 1;
                }
                Some(b'\r') if self.bytes.get(self.pos + 1) == Some(&b'\n') => {
                    self.pos += 2;
                    self.line += 1;
                }
                _ => return Ok(()),
            }
        }
    }

    fn end_of_line(&mut self) -> FormulationResult<()> {
        self.skip_spaces();
        self.skip_comment();
        match self.peek() {
            None => Ok(()),
            Some(b'\n') => {
                self.pos += 1;
                self.line += 1;
                Ok(())
            }
            Some(b'\r') if self.bytes.get(self.pos + 1) == Some(&b'\n') => {
                self.pos += 2;
                self.line += 1;
                Ok(())
            }
            Some(other) => Err(syntax(
                self.line,
                format!("unexpected {:?} after a value", other as char),
            )),
        }
    }

    fn key(&mut self) -> FormulationResult<String> {
        if self.peek() == Some(b'"') {
            return self.string();
        }
        let start = self.pos;
        while matches!(
            self.peek(),
            Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-')
        ) {
            self.pos += 1;
        }
        if start == self.pos {
            return Err(syntax(self.line, "expected a key"));
        }
        Ok(self.text[start..self.pos].to_owned())
    }

    fn string(&mut self) -> FormulationResult<String> {
        // Opening quote already peeked.
        self.pos += 1;
        let mut out = String::new();
        loop {
            let Some(byte) = self.peek() else {
                return Err(syntax(self.line, "unterminated string"));
            };
            match byte {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\n' => return Err(syntax(self.line, "a basic string cannot span lines")),
                b'\\' => {
                    let escape = self.bytes.get(self.pos + 1).copied();
                    self.pos += 2;
                    match escape {
                        Some(b'"') => out.push('"'),
                        Some(b'\\') => out.push('\\'),
                        Some(b'n') => out.push('\n'),
                        Some(b't') => out.push('\t'),
                        _ => return Err(syntax(self.line, "unsupported string escape")),
                    }
                }
                _ => {
                    // Copy one UTF-8 scalar.
                    let rest = &self.text[self.pos..];
                    let ch = rest.chars().next().unwrap_or('\u{fffd}');
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
    }

    fn value(&mut self, depth: usize) -> FormulationResult<Value> {
        if depth > MAX_DEPTH {
            return Err(syntax(self.line, "values nest too deeply"));
        }
        match self.peek() {
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b'[') => {
                self.pos += 1;
                let mut items = Vec::new();
                loop {
                    self.skip_blank_lines()?;
                    if self.peek() == Some(b']') {
                        self.pos += 1;
                        return Ok(Value::Array(items));
                    }
                    items.push(self.value(depth + 1)?);
                    self.skip_blank_lines()?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {}
                        _ => return Err(syntax(self.line, "expected `,` or `]` in an array")),
                    }
                }
            }
            Some(b'{') => {
                self.pos += 1;
                let mut table = BTreeMap::new();
                self.skip_blank_lines()?;
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Ok(Value::Table(table));
                }
                loop {
                    self.skip_blank_lines()?;
                    let key = self.key()?;
                    self.skip_blank_lines()?;
                    if self.peek() != Some(b'=') {
                        return Err(syntax(self.line, format!("expected `=` after key {key:?}")));
                    }
                    self.pos += 1;
                    self.skip_blank_lines()?;
                    let value = self.value(depth + 1)?;
                    if table.insert(key.clone(), value).is_some() {
                        return Err(syntax(self.line, format!("key {key:?} is defined twice")));
                    }
                    self.skip_blank_lines()?;
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Value::Table(table));
                        }
                        _ => {
                            return Err(syntax(
                                self.line,
                                "expected `,` or `}` in an inline table",
                            ));
                        }
                    }
                }
            }
            Some(b't') if self.text[self.pos..].starts_with("true") => {
                self.pos += 4;
                Ok(Value::Bool(true))
            }
            Some(b'f') if self.text[self.pos..].starts_with("false") => {
                self.pos += 5;
                Ok(Value::Bool(false))
            }
            Some(b'+' | b'-' | b'0'..=b'9') => {
                let start = self.pos;
                if matches!(self.peek(), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                let mut float = false;
                while let Some(byte) = self.peek() {
                    match byte {
                        b'0'..=b'9' => self.pos += 1,
                        b'.' if !float => {
                            float = true;
                            self.pos += 1;
                        }
                        b'e' | b'E' | b'_' | b':' => {
                            return Err(syntax(
                                self.line,
                                "exponents, digit separators and dates are outside the recipe subset",
                            ));
                        }
                        _ => break,
                    }
                }
                let text = self.text[start..self.pos].to_owned();
                if text.ends_with('.') || text.ends_with(['+', '-']) {
                    return Err(syntax(self.line, format!("malformed number {text:?}")));
                }
                Ok(Value::Num { text, float })
            }
            _ => Err(syntax(self.line, "expected a value")),
        }
    }
}

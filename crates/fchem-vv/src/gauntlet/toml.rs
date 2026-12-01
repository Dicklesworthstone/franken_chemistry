//! A strict reader for the TOML subset `fchem-gate-tolerances.toml` uses (BD-058.03). std-only, because no crates.io
//! TOML dependency is admitted. Supported: comments, root `key = value` lines, `[a."b".c]` table headers, bare or
//! basic-string keys, basic strings, integers, finite floats, booleans, arrays (possibly spanning lines) of those
//! values and of inline tables, and `[[name]]` arrays of tables (for `journey.toml`'s `[[stages]]`, BD-064.01). Anything
//! else (dotted keys, literal strings, dates, inf, nan) is refused with its line number, as are duplicate keys,
//! duplicate `[tables]` and a path used both as a `[table]` and as a `[[table array]]`. A reader whose file has no
//! arrays of tables refuses blocks with `array` set (the tolerance file does).

use std::collections::BTreeSet;

/// A value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A basic string.
    Str(String),
    /// An integer.
    Int(i64),
    /// A finite float.
    Float(f64),
    /// A boolean.
    Bool(bool),
    /// An array.
    Array(Vec<Value>),
    /// An inline table, keys in source order (no duplicates).
    Table(Vec<(String, Value)>),
}

/// One `[header]` block.
#[derive(Debug, Clone, PartialEq)]
pub struct TableBlock {
    /// The header path segments.
    pub path: Vec<String>,
    /// True for a `[[path]]` array-of-tables element.
    pub array: bool,
    /// 1-based line of the header.
    pub line: usize,
    /// Its `key = value` entries in source order.
    pub entries: Vec<(String, Value)>,
}

/// A parsed document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    /// Entries before the first header.
    pub root: Vec<(String, Value)>,
    /// Header blocks in source order.
    pub tables: Vec<TableBlock>,
}

/// A parse refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TomlError {
    /// 1-based line.
    pub line: usize,
    /// What is wrong.
    pub detail: String,
}

impl std::fmt::Display for TomlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.detail)
    }
}

fn terr(line: usize, detail: impl Into<String>) -> TomlError {
    TomlError {
        line,
        detail: detail.into(),
    }
}

/// Removes a `#` comment that is outside a basic string. Returns the code part and whether a string is left open.
fn strip_comment(line: &str) -> (&str, bool) {
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '#' {
            return (&line[..i], false);
        }
    }
    (line, in_str)
}

/// Net `[`/`{` minus `]`/`}` depth outside strings.
fn bracket_depth(code: &str) -> i64 {
    let (mut depth, mut in_str, mut escaped) = (0i64, false, false);
    for c in code.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    depth
}

struct Cursor<'a> {
    s: &'a [u8],
    i: usize,
    line: usize,
}

impl Cursor<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn string(&mut self) -> Result<String, TomlError> {
        if !self.eat(b'"') {
            return Err(terr(self.line, "expected a basic string"));
        }
        let mut out = Vec::new();
        loop {
            let Some(b) = self.peek() else {
                return Err(terr(self.line, "unterminated string"));
            };
            self.i += 1;
            match b {
                b'"' => break,
                b'\\' => {
                    let Some(e) = self.peek() else {
                        return Err(terr(self.line, "unterminated escape"));
                    };
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'u' => {
                            let hex = self
                                .s
                                .get(self.i..self.i + 4)
                                .ok_or_else(|| terr(self.line, "short \\u escape"))?;
                            let code = std::str::from_utf8(hex)
                                .ok()
                                .and_then(|h| u32::from_str_radix(h, 16).ok())
                                .and_then(char::from_u32)
                                .ok_or_else(|| terr(self.line, "bad \\u escape"))?;
                            self.i += 4;
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(code.encode_utf8(&mut buf).as_bytes());
                        }
                        other => {
                            return Err(terr(
                                self.line,
                                format!("unsupported escape \\{}", other as char),
                            ));
                        }
                    }
                }
                b'\n' => return Err(terr(self.line, "newline in a basic string")),
                _ => out.push(b),
            }
        }
        String::from_utf8(out).map_err(|_| terr(self.line, "string is not UTF-8"))
    }

    fn key(&mut self) -> Result<String, TomlError> {
        if self.peek() == Some(b'"') {
            return self.string();
        }
        let start = self.i;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            self.i += 1;
        }
        if start == self.i {
            return Err(terr(self.line, "expected a key"));
        }
        Ok(String::from_utf8_lossy(&self.s[start..self.i]).into_owned())
    }

    fn value(&mut self) -> Result<Value, TomlError> {
        self.ws();
        match self.peek() {
            Some(b'"') => Ok(Value::Str(self.string()?)),
            Some(b'[') => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws();
                    if self.eat(b']') {
                        break;
                    }
                    items.push(self.value()?);
                    self.ws();
                    if self.eat(b',') {
                        continue;
                    }
                    self.ws();
                    if self.eat(b']') {
                        break;
                    }
                    return Err(terr(self.line, "expected `,` or `]` in an array"));
                }
                Ok(Value::Array(items))
            }
            Some(b'{') => {
                self.i += 1;
                let mut entries: Vec<(String, Value)> = Vec::new();
                self.ws();
                if self.eat(b'}') {
                    return Ok(Value::Table(entries));
                }
                loop {
                    self.ws();
                    let k = self.key()?;
                    self.ws();
                    if !self.eat(b'=') {
                        return Err(terr(self.line, format!("expected `=` after `{k}`")));
                    }
                    let v = self.value()?;
                    if entries.iter().any(|(e, _)| *e == k) {
                        return Err(terr(
                            self.line,
                            format!("duplicate key `{k}` in an inline table"),
                        ));
                    }
                    entries.push((k, v));
                    self.ws();
                    if self.eat(b',') {
                        continue;
                    }
                    if self.eat(b'}') {
                        break;
                    }
                    return Err(terr(self.line, "expected `,` or `}` in an inline table"));
                }
                Ok(Value::Table(entries))
            }
            Some(b't') if self.s[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Value::Bool(true))
            }
            Some(b'f') if self.s[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Value::Bool(false))
            }
            Some(b) if b.is_ascii_digit() || b == b'-' || b == b'+' => self.number(),
            _ => Err(terr(self.line, "unsupported or missing value")),
        }
    }

    fn number(&mut self) -> Result<Value, TomlError> {
        let start = self.i;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-' | b'_'))
        {
            self.i += 1;
        }
        let raw = std::str::from_utf8(&self.s[start..self.i]).unwrap_or_default();
        parse_number(raw).ok_or_else(|| {
            terr(
                self.line,
                format!("`{raw}` is not a TOML integer or finite float"),
            )
        })
    }
}

fn digits_ok(d: &str) -> bool {
    !d.is_empty()
        && !d.starts_with('_')
        && !d.ends_with('_')
        && !d.contains("__")
        && d.bytes().all(|b| b.is_ascii_digit() || b == b'_')
}

/// TOML decimal integer or float (`[+-]int(.frac)?([eE][+-]?exp)?`, underscores between digits, no leading zeros).
fn parse_number(raw: &str) -> Option<Value> {
    let unsigned = raw.strip_prefix(['+', '-']).unwrap_or(raw);
    let (mantissa, exp) = match unsigned.find(['e', 'E']) {
        Some(p) => (&unsigned[..p], Some(&unsigned[p + 1..])),
        None => (unsigned, None),
    };
    let (int, frac) = match mantissa.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (mantissa, None),
    };
    if !digits_ok(int) || (int.len() > 1 && int.starts_with('0')) {
        return None;
    }
    if frac.is_some_and(|f| !digits_ok(f)) {
        return None;
    }
    if let Some(e) = exp
        && !digits_ok(e.strip_prefix(['+', '-']).unwrap_or(e))
    {
        return None;
    }
    let clean = raw.replace('_', "");
    if frac.is_none() && exp.is_none() {
        return clean.parse::<i64>().ok().map(Value::Int);
    }
    clean
        .parse::<f64>()
        .ok()
        .filter(|f| f.is_finite())
        .map(Value::Float)
}

fn header_path(code: &str, line: usize) -> Result<(Vec<String>, bool), TomlError> {
    let outer = code
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| terr(line, "malformed table header"))?;
    let (inner, array) = match outer.strip_prefix('[') {
        Some(rest) => (
            rest.strip_suffix(']')
                .ok_or_else(|| terr(line, "malformed array-of-tables header"))?,
            true,
        ),
        None => (outer, false),
    };
    let mut cur = Cursor {
        s: inner.as_bytes(),
        i: 0,
        line,
    };
    let mut path = Vec::new();
    loop {
        cur.ws();
        path.push(cur.key()?);
        cur.ws();
        if cur.eat(b'.') {
            continue;
        }
        if cur.i == inner.len() {
            break;
        }
        return Err(terr(line, "malformed table header"));
    }
    Ok((path, array))
}

/// Parse `text` into a [`Document`].
pub fn parse(text: &str) -> Result<Document, TomlError> {
    let mut doc = Document::default();
    let mut headers: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut arrays: BTreeSet<Vec<String>> = BTreeSet::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut idx = 0;
    while idx < lines.len() {
        let line_no = idx + 1;
        let (code, open) = strip_comment(lines[idx]);
        if open {
            return Err(terr(line_no, "unterminated string"));
        }
        let mut code = code.trim().to_owned();
        idx += 1;
        if code.is_empty() {
            continue;
        }
        if code.starts_with('[') {
            let (path, array) = header_path(&code, line_no)?;
            let clash = if array {
                arrays.insert(path.clone());
                headers.contains(&path)
            } else {
                !headers.insert(path.clone()) || arrays.contains(&path)
            };
            if clash {
                return Err(terr(
                    line_no,
                    format!("duplicate or conflicting table [{}]", path.join(".")),
                ));
            }
            doc.tables.push(TableBlock {
                path,
                array,
                line: line_no,
                entries: Vec::new(),
            });
            continue;
        }
        while bracket_depth(&code) > 0 {
            let Some(next) = lines.get(idx) else {
                return Err(terr(line_no, "unterminated array or inline table"));
            };
            let (more, open) = strip_comment(next);
            if open {
                return Err(terr(idx + 1, "unterminated string"));
            }
            code.push('\n');
            code.push_str(more.trim());
            idx += 1;
        }
        let mut cur = Cursor {
            s: code.as_bytes(),
            i: 0,
            line: line_no,
        };
        let key = cur.key()?;
        cur.ws();
        if cur.eat(b'.') {
            return Err(terr(line_no, "dotted keys are not supported"));
        }
        if !cur.eat(b'=') {
            return Err(terr(line_no, format!("expected `=` after `{key}`")));
        }
        let value = cur.value()?;
        cur.ws();
        if cur.i != code.len() {
            return Err(terr(line_no, "trailing characters after the value"));
        }
        let target = match doc.tables.last_mut() {
            Some(t) => &mut t.entries,
            None => &mut doc.root,
        };
        if target.iter().any(|(k, _)| *k == key) {
            return Err(terr(line_no, format!("duplicate key `{key}`")));
        }
        target.push((key, value));
    }
    Ok(doc)
}

/// Render a basic string with the escapes [`parse`] reads.
#[must_use]
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Render a finite float so that [`parse`] reads back the same bits (Rust's shortest round-trip form, which is
/// always a TOML float because it carries a `.` or an exponent).
#[must_use]
pub fn float(f: f64) -> String {
    format!("{f:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_toml_grammar() {
        assert_eq!(parse_number("0"), Some(Value::Int(0)));
        assert_eq!(parse_number("1_000"), Some(Value::Int(1000)));
        assert_eq!(parse_number("1e-10"), Some(Value::Float(1e-10)));
        assert_eq!(parse_number("-0.5"), Some(Value::Float(-0.5)));
        for bad in [
            "01", "1.", ".5", "1e", "inf", "nan", "1__0", "_1", "0x10", "1.0.0",
        ] {
            assert_eq!(parse_number(bad), None, "{bad}");
        }
    }

    #[test]
    fn documents_parse_and_refuse() {
        let doc = parse(
            "schema = \"s\" # c\n[gate.\"G-1\".arm.\"a\"]\nx = [ { a = \"#\", b = 2 },\n  { a = \"y\", b = 3 } ]\n",
        )
        .expect("parses");
        assert_eq!(doc.root, vec![("schema".into(), Value::Str("s".into()))]);
        assert_eq!(doc.tables[0].path, ["gate", "G-1", "arm", "a"]);
        let Value::Array(items) = &doc.tables[0].entries[0].1 else {
            panic!("array")
        };
        assert_eq!(items.len(), 2);
        for bad in [
            "a = 1\na = 2\n",
            "[t]\n[t]\n",
            "[t]\n[[t]]\n",
            "[[t]]\n[t]\n",
            "[[t]\n",
            "a.b = 1\n",
            "a = 'lit'\n",
            "a = [1, 2\n",
            "a = \"open\n",
            "a = 1 2\n",
            "a = { k = 1, k = 2 }\n",
        ] {
            assert!(parse(bad).is_err(), "accepted {bad:?}");
        }
        let stages =
            parse("[[s]]\nn = \"a\"\n[[s]]\nn = \"b\"\nallowed = { M0 = [\"Evaluated\"] }\n")
                .expect("arrays of tables parse");
        assert_eq!(stages.tables.len(), 2);
        assert!(stages.tables.iter().all(|t| t.array && t.path == ["s"]));
    }

    #[test]
    fn floats_render_to_the_same_bits() {
        for f in [
            0.2,
            1e-12,
            1.34,
            0.0,
            1e16,
            2.0,
            0.405465,
            f64::MIN_POSITIVE,
        ] {
            let Some(Value::Float(back)) = parse_number(&float(f)) else {
                panic!("{f} rendered as {}", float(f))
            };
            assert_eq!(back.to_bits(), f.to_bits());
        }
    }
}

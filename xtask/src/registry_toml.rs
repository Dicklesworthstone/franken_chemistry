//! Minimal std-only TOML parser and serializer for `registries/*.toml` (BD-017.04; plan §47.5).
//!
//! Supports tables (`[a]`, `[a.b]`), arrays of tables (`[[a]]`, `[[a.b]]`), inline tables
//! (`{ k = v }`), multi-line arrays, basic/literal strings, booleans, signed integers, and `#`
//! comments. Rejects malformed syntax, duplicate keys, and conflicting table declarations with
//! 1-based line numbers.

use std::collections::BTreeMap;
use std::fmt;

const MAX_NESTING_DEPTH: usize = 64;

/// A parsed TOML value using deterministic `BTreeMap` ordering for tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TomlValue {
    String(String),
    Integer(i64),
    Bool(bool),
    Array(Vec<TomlValue>),
    Table(BTreeMap<String, TomlValue>),
}

impl TomlValue {
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(n) => Some(*n),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_array(&self) -> Option<&[TomlValue]> {
        match self {
            Self::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_table(&self) -> Option<&BTreeMap<String, TomlValue>> {
        match self {
            Self::Table(map) => Some(map),
            _ => None,
        }
    }
}

/// Error returned when TOML syntax or table structure is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TomlError {
    pub line: usize,
    pub message: String,
}

impl TomlError {
    #[must_use]
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for TomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for TomlError {}

/// Parse a TOML document into its root table.
pub fn parse_toml(input: &str) -> Result<BTreeMap<String, TomlValue>, TomlError> {
    let mut parser = Parser::new(input);
    parser.parse_document()
}

/// Escape and quote a Rust string as a TOML basic string.
#[must_use]
pub fn format_toml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c == '\u{007F}' => {
                use fmt::Write as _;
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Debug, Clone)]
enum SectionTarget {
    Root,
    Table(Vec<String>),
    ArrayTable(Vec<String>),
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    explicit_tables: std::collections::BTreeSet<Vec<String>>,
    array_tables: std::collections::BTreeSet<Vec<String>>,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
            explicit_tables: std::collections::BTreeSet::new(),
            array_tables: std::collections::BTreeSet::new(),
        }
    }

    fn parse_document(&mut self) -> Result<BTreeMap<String, TomlValue>, TomlError> {
        let mut root: BTreeMap<String, TomlValue> = BTreeMap::new();
        let mut current = SectionTarget::Root;

        loop {
            self.skip_ws_and_comments_and_newlines();
            if self.is_eof() {
                break;
            }
            match self.peek_byte() {
                Some(b'[') => {
                    let header_line = self.line;
                    if self.peek_byte_at(1) == Some(b'[') {
                        self.pos += 2;
                        let path = self.parse_key_path(header_line)?;
                        self.skip_inline_ws();
                        if self.peek_byte() != Some(b']') || self.peek_byte_at(1) != Some(b']') {
                            return Err(TomlError::new(
                                header_line,
                                "unclosed array-of-tables header `[[...]]`",
                            ));
                        }
                        self.pos += 2;
                        self.expect_line_end(header_line)?;
                        if self.explicit_tables.contains(&path) {
                            return Err(TomlError::new(
                                header_line,
                                format!(
                                    "cannot define array of tables `[[{}]]`: already defined as a table",
                                    path.join(".")
                                ),
                            ));
                        }
                        self.array_tables.insert(path.clone());
                        append_array_table(&mut root, &path, header_line)?;
                        current = SectionTarget::ArrayTable(path);
                    } else {
                        self.pos += 1;
                        let path = self.parse_key_path(header_line)?;
                        self.skip_inline_ws();
                        if self.peek_byte() != Some(b']') {
                            return Err(TomlError::new(
                                header_line,
                                "unclosed table header `[...]`",
                            ));
                        }
                        self.pos += 1;
                        self.expect_line_end(header_line)?;
                        if !self.explicit_tables.insert(path.clone()) {
                            return Err(TomlError::new(
                                header_line,
                                format!("duplicate table header `[{}]`", path.join(".")),
                            ));
                        }
                        if self.array_tables.contains(&path) {
                            return Err(TomlError::new(
                                header_line,
                                format!(
                                    "cannot define table `[{}]`: already defined as an array of tables",
                                    path.join(".")
                                ),
                            ));
                        }
                        ensure_table(&mut root, &path, header_line)?;
                        current = SectionTarget::Table(path);
                    }
                }
                _ => {
                    let key_line = self.line;
                    let key_path = self.parse_key_path(key_line)?;
                    self.skip_inline_ws();
                    if self.peek_byte() != Some(b'=') {
                        return Err(TomlError::new(
                            key_line,
                            format!("expected `=` after key `{}`", key_path.join(".")),
                        ));
                    }
                    self.pos += 1;
                    self.skip_inline_ws();
                    let val = self.parse_value(0)?;
                    self.expect_line_end(self.line)?;
                    let target = current_table_mut(&mut root, &current, key_line)?;
                    insert_key_path(target, &key_path, val, key_line)?;
                }
            }
        }

        Ok(root)
    }

    fn parse_key_path(&mut self, line: usize) -> Result<Vec<String>, TomlError> {
        let mut parts = Vec::new();
        loop {
            self.skip_inline_ws();
            let part = self.parse_single_key(line)?;
            parts.push(part);
            self.skip_inline_ws();
            if self.peek_byte() == Some(b'.') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if parts.is_empty() {
            return Err(TomlError::new(line, "empty key"));
        }
        Ok(parts)
    }

    fn parse_single_key(&mut self, line: usize) -> Result<String, TomlError> {
        match self.peek_byte() {
            Some(b'"') => self.parse_basic_string(),
            Some(b'\'') => self.parse_literal_string(),
            Some(b) if is_bare_key_byte(b) => {
                let start = self.pos;
                while let Some(ch) = self.peek_byte() {
                    if is_bare_key_byte(ch) {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                Ok(self.src[start..self.pos].to_string())
            }
            Some(b) => Err(TomlError::new(
                line,
                format!("unexpected character `{}` in key", b as char),
            )),
            None => Err(TomlError::new(line, "unexpected end of input in key")),
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<TomlValue, TomlError> {
        if depth > MAX_NESTING_DEPTH {
            return Err(TomlError::new(self.line, "nesting depth limit exceeded"));
        }
        match self.peek_byte() {
            Some(b'"') => self.parse_basic_string().map(TomlValue::String),
            Some(b'\'') => self.parse_literal_string().map(TomlValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_inline_table(depth + 1),
            Some(b't') if self.starts_with_keyword("true") => {
                self.pos += 4;
                Ok(TomlValue::Bool(true))
            }
            Some(b'f') if self.starts_with_keyword("false") => {
                self.pos += 5;
                Ok(TomlValue::Bool(false))
            }
            Some(b'+' | b'-' | b'0'..=b'9') => self.parse_integer().map(TomlValue::Integer),
            Some(b) => Err(TomlError::new(
                self.line,
                format!("unexpected character `{}` starting value", b as char),
            )),
            None => Err(TomlError::new(
                self.line,
                "expected value, found end of file",
            )),
        }
    }

    fn parse_basic_string(&mut self) -> Result<String, TomlError> {
        let start_line = self.line;
        debug_assert_eq!(self.peek_byte(), Some(b'"'));
        self.pos += 1;
        let mut out = String::new();
        while !self.is_eof() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\n' | b'\r' => {
                    return Err(TomlError::new(
                        start_line,
                        "unterminated basic string before end of line",
                    ));
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = self.peek_byte().ok_or_else(|| {
                        TomlError::new(start_line, "unterminated escape sequence in string")
                    })?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex_u32(4, start_line)?;
                            let ch = char::from_u32(code).ok_or_else(|| {
                                TomlError::new(
                                    start_line,
                                    format!("invalid unicode scalar `\\u{code:04X}`"),
                                )
                            })?;
                            out.push(ch);
                        }
                        b'U' => {
                            let code = self.parse_hex_u32(8, start_line)?;
                            let ch = char::from_u32(code).ok_or_else(|| {
                                TomlError::new(
                                    start_line,
                                    format!("invalid unicode scalar `\\U{code:08X}`"),
                                )
                            })?;
                            out.push(ch);
                        }
                        other => {
                            return Err(TomlError::new(
                                start_line,
                                format!("unsupported escape sequence `\\{}`", other as char),
                            ));
                        }
                    }
                }
                _ => {
                    let ch = self
                        .next_char()
                        .ok_or_else(|| TomlError::new(start_line, "unterminated basic string"))?;
                    if ((ch as u32) < 0x20 && ch != '\t') || ch == '\u{007F}' {
                        return Err(TomlError::new(
                            start_line,
                            "unescaped control character in string",
                        ));
                    }
                    out.push(ch);
                }
            }
        }
        Err(TomlError::new(start_line, "unterminated basic string"))
    }

    fn parse_literal_string(&mut self) -> Result<String, TomlError> {
        let start_line = self.line;
        debug_assert_eq!(self.peek_byte(), Some(b'\''));
        self.pos += 1;
        let start = self.pos;
        while !self.is_eof() {
            match self.bytes[self.pos] {
                b'\'' => {
                    let s = self.src[start..self.pos].to_string();
                    self.pos += 1;
                    return Ok(s);
                }
                b'\n' | b'\r' => {
                    return Err(TomlError::new(
                        start_line,
                        "unterminated literal string before end of line",
                    ));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        Err(TomlError::new(start_line, "unterminated literal string"))
    }

    fn parse_hex_u32(&mut self, digits: usize, line: usize) -> Result<u32, TomlError> {
        if self.pos + digits > self.bytes.len() {
            return Err(TomlError::new(line, "truncated unicode escape"));
        }
        let slice = &self.src[self.pos..self.pos + digits];
        let val = u32::from_str_radix(slice, 16)
            .map_err(|_| TomlError::new(line, format!("invalid hex escape `{slice}`")))?;
        self.pos += digits;
        Ok(val)
    }

    fn parse_integer(&mut self) -> Result<i64, TomlError> {
        let line = self.line;
        let start = self.pos;
        if matches!(self.peek_byte(), Some(b'+' | b'-')) {
            self.pos += 1;
        }
        let digits_start = self.pos;
        let mut prev_underscore = false;
        while let Some(b) = self.peek_byte() {
            if b.is_ascii_digit() {
                prev_underscore = false;
                self.pos += 1;
            } else if b == b'_' {
                if self.pos == digits_start || prev_underscore {
                    return Err(TomlError::new(
                        line,
                        "invalid underscore placement in integer",
                    ));
                }
                prev_underscore = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == digits_start || prev_underscore {
            return Err(TomlError::new(line, "invalid integer literal"));
        }
        let raw = &self.src[start..self.pos];
        let clean: String = raw.chars().filter(|&c| c != '_').collect();
        clean
            .parse::<i64>()
            .map_err(|_| TomlError::new(line, format!("integer out of range: `{raw}`")))
    }

    fn parse_array(&mut self, depth: usize) -> Result<TomlValue, TomlError> {
        let open_line = self.line;
        debug_assert_eq!(self.peek_byte(), Some(b'['));
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_comments_and_newlines();
            if self.peek_byte() == Some(b']') {
                self.pos += 1;
                return Ok(TomlValue::Array(items));
            }
            if self.is_eof() {
                return Err(TomlError::new(open_line, "unclosed array `[`"));
            }
            let item = self.parse_value(depth)?;
            items.push(item);
            self.skip_ws_and_comments_and_newlines();
            match self.peek_byte() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(TomlValue::Array(items));
                }
                Some(b) => {
                    return Err(TomlError::new(
                        self.line,
                        format!("expected `,` or `]` in array, found `{}`", b as char),
                    ));
                }
                None => {
                    return Err(TomlError::new(open_line, "unclosed array `[`"));
                }
            }
        }
    }

    fn parse_inline_table(&mut self, depth: usize) -> Result<TomlValue, TomlError> {
        let open_line = self.line;
        debug_assert_eq!(self.peek_byte(), Some(b'{'));
        self.pos += 1;
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws_and_comments_and_newlines();
            if self.peek_byte() == Some(b'}') {
                self.pos += 1;
                return Ok(TomlValue::Table(map));
            }
            if self.is_eof() {
                return Err(TomlError::new(open_line, "unclosed inline table `{`"));
            }
            let key_line = self.line;
            let key_path = self.parse_key_path(key_line)?;
            self.skip_inline_ws();
            if self.peek_byte() != Some(b'=') {
                return Err(TomlError::new(
                    key_line,
                    format!(
                        "expected `=` after inline-table key `{}`",
                        key_path.join(".")
                    ),
                ));
            }
            self.pos += 1;
            self.skip_inline_ws();
            let val = self.parse_value(depth)?;
            insert_key_path(&mut map, &key_path, val, key_line)?;
            self.skip_ws_and_comments_and_newlines();
            match self.peek_byte() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(TomlValue::Table(map));
                }
                Some(b) => {
                    return Err(TomlError::new(
                        self.line,
                        format!(
                            "expected `,` or `}}` in inline table, found `{}`",
                            b as char
                        ),
                    ));
                }
                None => {
                    return Err(TomlError::new(open_line, "unclosed inline table `{`"));
                }
            }
        }
    }

    fn expect_line_end(&mut self, line: usize) -> Result<(), TomlError> {
        self.skip_inline_ws();
        match self.peek_byte() {
            None => Ok(()),
            Some(b'#') => {
                self.skip_to_newline();
                Ok(())
            }
            Some(b'\n') => {
                self.pos += 1;
                self.line += 1;
                Ok(())
            }
            Some(b'\r') => {
                self.pos += 1;
                if self.peek_byte() == Some(b'\n') {
                    self.pos += 1;
                }
                self.line += 1;
                Ok(())
            }
            Some(b) => Err(TomlError::new(
                line,
                format!("unexpected trailing character `{}` on line", b as char),
            )),
        }
    }

    fn skip_inline_ws(&mut self) {
        while matches!(self.peek_byte(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    fn skip_to_newline(&mut self) {
        while let Some(b) = self.peek_byte() {
            if b == b'\n' {
                self.pos += 1;
                self.line += 1;
                break;
            }
            if b == b'\r' {
                self.pos += 1;
                if self.peek_byte() == Some(b'\n') {
                    self.pos += 1;
                }
                self.line += 1;
                break;
            }
            self.pos += 1;
        }
    }

    fn skip_ws_and_comments_and_newlines(&mut self) {
        loop {
            match self.peek_byte() {
                Some(b' ' | b'\t') => self.pos += 1,
                Some(b'\n') => {
                    self.pos += 1;
                    self.line += 1;
                }
                Some(b'\r') => {
                    self.pos += 1;
                    if self.peek_byte() == Some(b'\n') {
                        self.pos += 1;
                    }
                    self.line += 1;
                }
                Some(b'#') => self.skip_to_newline(),
                _ => break,
            }
        }
    }

    fn starts_with_keyword(&self, kw: &str) -> bool {
        if !self.src[self.pos..].starts_with(kw) {
            return false;
        }
        match self.bytes.get(self.pos + kw.len()) {
            None => true,
            Some(b) => !is_bare_key_byte(*b),
        }
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.src[self.pos..].chars().next()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_byte_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }
}

fn is_bare_key_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn ensure_table(
    root: &mut BTreeMap<String, TomlValue>,
    path: &[String],
    line: usize,
) -> Result<(), TomlError> {
    let mut cur = root;
    for (idx, seg) in path.iter().enumerate() {
        let entry = cur
            .entry(seg.clone())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(map) => cur = map,
            TomlValue::Array(arr) if idx + 1 < path.len() => {
                let last = arr
                    .last_mut()
                    .ok_or_else(|| TomlError::new(line, format!("empty array table `{seg}`")))?;
                match last {
                    TomlValue::Table(map) => cur = map,
                    _ => {
                        return Err(TomlError::new(
                            line,
                            format!("`{seg}` is not a table or array of tables"),
                        ));
                    }
                }
            }
            _ => {
                return Err(TomlError::new(
                    line,
                    format!("key `{seg}` is already defined as a non-table value"),
                ));
            }
        }
    }
    Ok(())
}

fn append_array_table(
    root: &mut BTreeMap<String, TomlValue>,
    path: &[String],
    line: usize,
) -> Result<(), TomlError> {
    let (last, prefix) = path
        .split_last()
        .ok_or_else(|| TomlError::new(line, "empty array-of-tables path"))?;
    let mut cur = root;
    for seg in prefix {
        let entry = cur
            .entry(seg.clone())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(map) => cur = map,
            TomlValue::Array(arr) => {
                let tail = arr
                    .last_mut()
                    .ok_or_else(|| TomlError::new(line, format!("empty array table `{seg}`")))?;
                match tail {
                    TomlValue::Table(map) => cur = map,
                    _ => {
                        return Err(TomlError::new(
                            line,
                            format!("`{seg}` does not hold tables"),
                        ));
                    }
                }
            }
            _ => {
                return Err(TomlError::new(
                    line,
                    format!("key `{seg}` is already defined as a non-table value"),
                ));
            }
        }
    }
    let entry = cur
        .entry(last.clone())
        .or_insert_with(|| TomlValue::Array(Vec::new()));
    match entry {
        TomlValue::Array(arr) => {
            arr.push(TomlValue::Table(BTreeMap::new()));
            Ok(())
        }
        _ => Err(TomlError::new(
            line,
            format!("key `{last}` is already defined as a non-array value"),
        )),
    }
}

fn current_table_mut<'a>(
    root: &'a mut BTreeMap<String, TomlValue>,
    target: &SectionTarget,
    line: usize,
) -> Result<&'a mut BTreeMap<String, TomlValue>, TomlError> {
    match target {
        SectionTarget::Root => Ok(root),
        SectionTarget::Table(path) => {
            let mut cur = root;
            for seg in path {
                match cur.get_mut(seg) {
                    Some(TomlValue::Table(map)) => cur = map,
                    Some(TomlValue::Array(arr)) => match arr.last_mut() {
                        Some(TomlValue::Table(map)) => cur = map,
                        _ => {
                            return Err(TomlError::new(
                                line,
                                format!("invalid table target `{seg}`"),
                            ));
                        }
                    },
                    _ => {
                        return Err(TomlError::new(
                            line,
                            format!("missing table target `{seg}`"),
                        ));
                    }
                }
            }
            Ok(cur)
        }
        SectionTarget::ArrayTable(path) => {
            let (last, prefix) = path
                .split_last()
                .ok_or_else(|| TomlError::new(line, "empty array-of-tables path"))?;
            let mut cur = root;
            for seg in prefix {
                match cur.get_mut(seg) {
                    Some(TomlValue::Table(map)) => cur = map,
                    Some(TomlValue::Array(arr)) => match arr.last_mut() {
                        Some(TomlValue::Table(map)) => cur = map,
                        _ => {
                            return Err(TomlError::new(
                                line,
                                format!("invalid prefix table `{seg}`"),
                            ));
                        }
                    },
                    _ => {
                        return Err(TomlError::new(
                            line,
                            format!("missing prefix table `{seg}`"),
                        ));
                    }
                }
            }
            match cur.get_mut(last) {
                Some(TomlValue::Array(arr)) => match arr.last_mut() {
                    Some(TomlValue::Table(map)) => Ok(map),
                    _ => Err(TomlError::new(
                        line,
                        format!("array table `{last}` has no active element"),
                    )),
                },
                _ => Err(TomlError::new(
                    line,
                    format!("missing array table `{last}`"),
                )),
            }
        }
    }
}

fn insert_key_path(
    table: &mut BTreeMap<String, TomlValue>,
    path: &[String],
    value: TomlValue,
    line: usize,
) -> Result<(), TomlError> {
    let (last, prefix) = path
        .split_last()
        .ok_or_else(|| TomlError::new(line, "empty key path"))?;
    let mut cur = table;
    for seg in prefix {
        let entry = cur
            .entry(seg.clone())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(map) => cur = map,
            _ => {
                return Err(TomlError::new(
                    line,
                    format!("cannot traverse non-table key `{seg}`"),
                ));
            }
        }
    }
    if cur.contains_key(last) {
        return Err(TomlError::new(
            line,
            format!("duplicate key `{}`", path.join(".")),
        ));
    }
    cur.insert(last.clone(), value);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tables_arrays_and_inline_tables() {
        let src = r#"
# comment
[meta]
name = "franken_chemistry"
count = 12
flag = true

[[row]]
id = "M0"
crates = [
  { name = "fchem-elements", layer = "L0" },
  { name = "fchem-formula", layer = "L1" },
]
"#;
        let doc = parse_toml(src).expect("valid toml");
        let meta = doc["meta"].as_table().expect("meta table");
        assert_eq!(meta["name"].as_str(), Some("franken_chemistry"));
        assert_eq!(meta["count"].as_i64(), Some(12));
        assert_eq!(meta["flag"].as_bool(), Some(true));
        let rows = doc["row"].as_array().expect("row array");
        assert_eq!(rows.len(), 1);
        let crates = rows[0].as_table().unwrap()["crates"].as_array().unwrap();
        assert_eq!(crates.len(), 2);
        assert_eq!(
            crates[0].as_table().unwrap()["name"].as_str(),
            Some("fchem-elements")
        );
    }

    #[test]
    fn rejects_malformed_syntax_with_line_number() {
        let bad = "[meta]\nname = \"ok\"\nbroken = [1, 2\n";
        let err = parse_toml(bad).expect_err("unclosed array must fail");
        assert_eq!(err.line, 3);
        assert!(err.to_string().contains("line 3"));
    }

    #[test]
    fn rejects_duplicate_keys_and_tables() {
        let dup_key = "[meta]\na = 1\na = 2\n";
        let err = parse_toml(dup_key).expect_err("duplicate key must fail");
        assert_eq!(err.line, 3);
        assert!(err.message.contains("duplicate key"));

        let dup_tbl = "[meta]\na = 1\n[meta]\nb = 2\n";
        let err2 = parse_toml(dup_tbl).expect_err("duplicate table must fail");
        assert_eq!(err2.line, 3);
        assert!(err2.message.contains("duplicate table"));
    }
}

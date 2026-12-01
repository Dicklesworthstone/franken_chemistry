//! Minimal std-only RFC 8259 JSON parser and string escaper for `xtask` (BD-017.05).
//!
//! Used to parse `cargo metadata --format-version 1 --locked` output and fixture metadata without
//! any external crate dependency. Rejects truncated JSON, trailing tokens, bad escapes, and
//! excessive nesting deterministically.

use std::collections::BTreeMap;
use std::fmt;

const MAX_JSON_DEPTH: usize = 128;
const MAX_JSON_BYTES: usize = 64 * 1024 * 1024;

/// A parsed JSON value with deterministic `BTreeMap` key ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Number(raw) => raw.parse::<u64>().ok(),
            _ => None,
        }
    }
}

/// Error returned when JSON input is malformed, truncated, or exceeds parser limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl JsonError {
    #[must_use]
    pub fn new(line: usize, col: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            col,
            message: message.into(),
        }
    }
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JSON line {}:{} — {}", self.line, self.col, self.message)
    }
}

impl std::error::Error for JsonError {}

/// Parse a complete RFC 8259 JSON value. A repeated object key keeps the last value; see [`parse_json_strict`].
pub fn parse_json(input: &str) -> Result<JsonValue, JsonError> {
    parse_with(input, false)
}

/// [`parse_json`], refusing a repeated object key (the claims registry's reader, BD-059.01).
pub fn parse_json_strict(input: &str) -> Result<JsonValue, JsonError> {
    parse_with(input, true)
}

fn parse_with(input: &str, strict_keys: bool) -> Result<JsonValue, JsonError> {
    if input.len() > MAX_JSON_BYTES {
        return Err(JsonError::new(
            1,
            1,
            format!(
                "JSON payload {} bytes exceeds {} byte cap",
                input.len(),
                MAX_JSON_BYTES
            ),
        ));
    }
    let mut parser = JsonParser::new(input);
    parser.strict_keys = strict_keys;
    parser.skip_ws();
    let val = parser.parse_value(0)?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(parser.err("unexpected trailing content after JSON root value"));
    }
    Ok(val)
}

/// Render a Rust string as a valid JSON string literal.
#[must_use]
pub fn format_json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                use fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The value of one ASCII hex digit (the caller has checked `b.is_ascii_hexdigit()`).
fn hex_value(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        _ => b - b'A' + 10,
    }
}

struct JsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
    /// Refuse a repeated object key instead of keeping the last (BD-059.01; `parse_json_strict`).
    strict_keys: bool,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
            strict_keys: false,
        }
    }

    fn err(&self, message: impl Into<String>) -> JsonError {
        JsonError::new(self.line, self.col, message)
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth > MAX_JSON_DEPTH {
            return Err(self.err("JSON nesting depth limit exceeded"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.expect_literal("null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.expect_literal("true")?;
                Ok(JsonValue::Bool(true))
            }
            Some(b'f') => {
                self.expect_literal("false")?;
                Ok(JsonValue::Bool(false))
            }
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonValue::Number),
            Some(b) => Err(self.err(format!(
                "unexpected byte `{}` starting JSON value",
                b as char
            ))),
            None => Err(self.err("unexpected end of JSON input")),
        }
    }

    fn expect_literal(&mut self, lit: &str) -> Result<(), JsonError> {
        if self.src[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            self.col += lit.len();
            Ok(())
        } else {
            Err(self.err(format!("expected `{lit}`")))
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        debug_assert_eq!(self.peek(), Some(b'"'));
        self.advance_ascii(1);
        let mut out = String::new();
        while !self.is_eof() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.advance_ascii(1);
                    return Ok(out);
                }
                b'\\' => {
                    self.advance_ascii(1);
                    let esc = self
                        .peek()
                        .ok_or_else(|| self.err("truncated escape in JSON string"))?;
                    self.advance_ascii(1);
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.peek() != Some(b'\\') || self.peek_at(1) != Some(b'u') {
                                    return Err(self.err("unpaired high UTF-16 surrogate"));
                                }
                                self.advance_ascii(2);
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(self.err("invalid low UTF-16 surrogate"));
                                }
                                let combined = 0x10000
                                    + (((u32::from(code) - 0xD800) << 10)
                                        | (u32::from(low) - 0xDC00));
                                let ch = char::from_u32(combined)
                                    .ok_or_else(|| self.err("invalid surrogate scalar"))?;
                                out.push(ch);
                            } else if (0xDC00..=0xDFFF).contains(&code) {
                                return Err(self.err("unpaired low UTF-16 surrogate"));
                            } else {
                                let ch = char::from_u32(u32::from(code))
                                    .ok_or_else(|| self.err("invalid unicode escape"))?;
                                out.push(ch);
                            }
                        }
                        other => {
                            return Err(
                                self.err(format!("invalid JSON escape `\\{}`", other as char))
                            );
                        }
                    }
                }
                c if c < 0x20 => {
                    return Err(self.err("unescaped control character in JSON string"));
                }
                _ => {
                    let ch = self
                        .next_char()
                        .ok_or_else(|| self.err("unterminated JSON string"))?;
                    out.push(ch);
                }
            }
        }
        Err(self.err("unterminated JSON string"))
    }

    fn parse_hex4(&mut self) -> Result<u16, JsonError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(self.err("truncated \\uXXXX escape"));
        }
        // Exactly four ASCII hex digits (RFC 8259 §7). Checked on bytes first: slicing `src` at `pos + 4` panics when
        // that lands inside a multi-byte character, and `from_str_radix` alone would accept a `+` sign (`\u+041`).
        let digits = &self.bytes[self.pos..self.pos + 4];
        if !digits.iter().all(u8::is_ascii_hexdigit) {
            return Err(self.err(format!(
                "invalid hex digits `{}` in \\u escape",
                String::from_utf8_lossy(digits)
            )));
        }
        let val = digits
            .iter()
            .fold(0u16, |acc, &b| (acc << 4) | u16::from(hex_value(b)));
        self.advance_ascii(4);
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<String, JsonError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.advance_ascii(1);
        }
        match self.peek() {
            Some(b'0') => self.advance_ascii(1),
            Some(b'1'..=b'9') => {
                self.advance_ascii(1);
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.advance_ascii(1);
                }
            }
            _ => return Err(self.err("malformed JSON number")),
        }
        if self.peek() == Some(b'.') {
            self.advance_ascii(1);
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("malformed fractional part in JSON number"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.advance_ascii(1);
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.advance_ascii(1);
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.advance_ascii(1);
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.err("malformed exponent in JSON number"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.advance_ascii(1);
            }
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        debug_assert_eq!(self.peek(), Some(b'['));
        self.advance_ascii(1);
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.advance_ascii(1);
            return Ok(JsonValue::Array(items));
        }
        loop {
            let item = self.parse_value(depth)?;
            items.push(item);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.advance_ascii(1);
                }
                Some(b']') => {
                    self.advance_ascii(1);
                    return Ok(JsonValue::Array(items));
                }
                Some(b) => {
                    return Err(self.err(format!(
                        "expected `,` or `]` in JSON array, found `{}`",
                        b as char
                    )));
                }
                None => return Err(self.err("unterminated JSON array")),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        debug_assert_eq!(self.peek(), Some(b'{'));
        self.advance_ascii(1);
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.advance_ascii(1);
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.err("expected string key in JSON object"));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err("expected `:` after JSON object key"));
            }
            self.advance_ascii(1);
            if self.strict_keys && map.contains_key(&key) {
                return Err(self.err(format!("duplicate JSON object key `{key}`")));
            }
            let value = self.parse_value(depth)?;
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.advance_ascii(1);
                }
                Some(b'}') => {
                    self.advance_ascii(1);
                    return Ok(JsonValue::Object(map));
                }
                Some(b) => {
                    return Err(self.err(format!(
                        "expected `,` or `}}` in JSON object, found `{}`",
                        b as char
                    )));
                }
                None => return Err(self.err("unterminated JSON object")),
            }
        }
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\r' => self.advance_ascii(1),
                b'\n' => {
                    self.pos += 1;
                    self.line += 1;
                    self.col = 1;
                }
                _ => break,
            }
        }
    }

    fn advance_ascii(&mut self, n: usize) {
        self.pos += n;
        self.col += n;
    }

    fn next_char(&mut self) -> Option<char> {
        let ch = self.src[self.pos..].chars().next()?;
        self.pos += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_json_and_escapes() {
        let raw = r#"{"ok":true,"n":42,"s":"a\nb\"\\\/\u0041","arr":[null,false,-3.5e+2]}"#;
        let val = parse_json(raw).expect("valid json");
        let obj = val.as_object().unwrap();
        assert_eq!(obj["s"].as_str(), Some("a\nb\"\\/A"));
        assert_eq!(obj["n"].as_u64(), Some(42));
    }

    #[test]
    fn a_unicode_escape_takes_exactly_four_hex_digits_and_never_panics() {
        // `\u000é`: the fourth "digit" is the first byte of a two-byte character (slicing there used to panic).
        assert!(parse_json("\"\\u000\u{e9}\"").is_err());
        assert!(parse_json("{\"k\":\"\\u00\u{e9}\"}").is_err());
        // A sign is not a hex digit (`from_str_radix` alone accepted `\u+041` as `A`).
        assert!(parse_json("\"\\u+041\"").is_err());
        assert!(parse_json("\"\\u-041\"").is_err());
        assert_eq!(
            parse_json("\"\\u00e9\\u00C9\\ud83d\\ude00\"").unwrap(),
            JsonValue::String("\u{e9}\u{c9}\u{1f600}".into())
        );
    }

    #[test]
    fn rejects_truncated_json() {
        let truncated = r#"{"workspace_members":["xtask"],"packages":[{"name":"xtask""#;
        assert!(parse_json(truncated).is_err());
    }
}

//! The strict TOML subset the slot registry file uses (BD-048.03): `#` comments, top-level `key = value` lines, then
//! `[[name]]` array-of-tables headers, each followed by its `key = value` lines. A value is a basic string (`"..."`
//! with `\"`, `\\`, `\n`, `\t` escapes), `true`/`false`, or a one-line array of basic strings. Anything else refuses:
//! `[table]` headers, duplicate keys, literal strings, numbers, multi-line values. Order is kept, so the loader can
//! show that its digest does not depend on it.

use crate::refusal::{Refusal, Result};

/// Registry files above this size refuse before parsing.
pub(crate) const MAX_BYTES: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Str(String),
    Bool(bool),
    List(Vec<String>),
}

/// One table: its header line (0 for the top level) and its entries in file order.
#[derive(Clone, Debug, Default)]
pub(crate) struct Table {
    pub(crate) line: usize,
    pub(crate) entries: Vec<(String, Value)>,
}

impl Table {
    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Document {
    pub(crate) top: Table,
    /// `[[name]]` tables in file order.
    pub(crate) arrays: Vec<(String, Table)>,
}

fn syntax(line: usize, reason: &str) -> Refusal {
    Refusal::malformed(&format!("slot registry line {line}: {reason}"))
}

fn is_key(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Read one basic string starting at `text[0] == '"'`; returns it and the rest after the closing quote.
fn basic_string(text: &str, line: usize) -> Result<(String, &str)> {
    let mut out = String::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, &text[i + 1..])),
            '\\' => match chars.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                _ => return Err(syntax(line, "unsupported escape in a string")),
            },
            c if u32::from(c) < 0x20 => {
                return Err(syntax(line, "a control character in a string"));
            }
            c => out.push(c),
        }
    }
    Err(syntax(line, "unterminated string"))
}

/// After a value: only spaces and an optional `#` comment.
fn end_of_line(rest: &str, line: usize) -> Result<()> {
    let rest = rest.trim_start();
    if rest.is_empty() || rest.starts_with('#') {
        Ok(())
    } else {
        Err(syntax(
            line,
            &format!("unexpected text {rest:?} after a value"),
        ))
    }
}

fn value(text: &str, line: usize) -> Result<Value> {
    if text.starts_with('"') {
        let (s, rest) = basic_string(text, line)?;
        end_of_line(rest, line)?;
        return Ok(Value::Str(s));
    }
    if let Some(rest) = text.strip_prefix("true") {
        end_of_line(rest, line)?;
        return Ok(Value::Bool(true));
    }
    if let Some(rest) = text.strip_prefix("false") {
        end_of_line(rest, line)?;
        return Ok(Value::Bool(false));
    }
    if let Some(mut rest) = text.strip_prefix('[') {
        let mut items = Vec::new();
        loop {
            rest = rest.trim_start();
            if let Some(after) = rest.strip_prefix(']') {
                end_of_line(after, line)?;
                return Ok(Value::List(items));
            }
            if !items.is_empty() {
                rest = rest
                    .strip_prefix(',')
                    .ok_or_else(|| syntax(line, "expected ',' or ']' in an array"))?
                    .trim_start();
                if let Some(after) = rest.strip_prefix(']') {
                    end_of_line(after, line)?;
                    return Ok(Value::List(items));
                }
            }
            if !rest.starts_with('"') {
                return Err(syntax(
                    line,
                    "an array holds basic strings only, on one line",
                ));
            }
            let (s, after) = basic_string(rest, line)?;
            items.push(s);
            rest = after;
        }
    }
    Err(syntax(
        line,
        "a value is a basic string, true, false or a one-line array of strings",
    ))
}

pub(crate) fn parse(text: &str) -> Result<Document> {
    if text.len() > MAX_BYTES {
        return Err(Refusal::malformed("the slot registry file is over 1 MiB"));
    }
    let mut doc = Document::default();
    let mut current: Option<(String, Table)> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = n + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(header) = trimmed.strip_prefix("[[") {
            let (name, rest) = header
                .split_once("]]")
                .ok_or_else(|| syntax(line, "unterminated [[header]]"))?;
            end_of_line(rest, line)?;
            if !is_key(name) {
                return Err(syntax(line, &format!("{name:?} is not a table name")));
            }
            if let Some(done) = current.take() {
                doc.arrays.push(done);
            }
            current = Some((
                name.to_owned(),
                Table {
                    line,
                    entries: Vec::new(),
                },
            ));
            continue;
        }
        if trimmed.starts_with('[') {
            return Err(syntax(
                line,
                "only [[name]] array-of-tables headers are used",
            ));
        }
        let (key, rest) = trimmed
            .split_once('=')
            .ok_or_else(|| syntax(line, "expected key = value"))?;
        let key = key.trim();
        if !is_key(key) {
            return Err(syntax(line, &format!("{key:?} is not a bare key")));
        }
        let parsed = value(rest.trim_start(), line)?;
        let table = match current.as_mut() {
            Some((_, t)) => t,
            None => &mut doc.top,
        };
        if table.get(key).is_some() {
            return Err(syntax(line, &format!("duplicate key {key:?}")));
        }
        table.entries.push((key.to_owned(), parsed));
    }
    if let Some(done) = current.take() {
        doc.arrays.push(done);
    }
    Ok(doc)
}

/// A TOML basic string for `text`.
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A one-line TOML array of basic strings.
pub(crate) fn quote_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let inner: Vec<String> = items.into_iter().map(quote).collect();
    format!("[{}]", inner.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_parses_and_refuses_what_it_does_not_use() {
        let doc = parse(
            "# c\nschema = \"x\"\n\n[[slot]]\na = \"q\\\"\" # trailing\nb = true\nc = [\"1\", \"2\"]\nd = []\n[[law]]\n",
        )
        .unwrap();
        assert_eq!(doc.top.get("schema"), Some(&Value::Str("x".into())));
        assert_eq!(doc.arrays.len(), 2);
        let slot = &doc.arrays[0].1;
        assert_eq!(slot.get("a"), Some(&Value::Str("q\"".into())));
        assert_eq!(slot.get("b"), Some(&Value::Bool(true)));
        assert_eq!(
            slot.get("c"),
            Some(&Value::List(vec!["1".into(), "2".into()]))
        );
        assert_eq!(slot.get("d"), Some(&Value::List(Vec::new())));
        for bad in [
            "[table]\n",
            "a = 1\n",
            "a = 'lit'\n",
            "a = \"x\"\na = \"y\"\n",
            "a = \"open\n",
            "a = [\"x\",\n",
            "a = \"x\" y\n",
            "A = \"x\"\n",
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must refuse");
        }
    }
}

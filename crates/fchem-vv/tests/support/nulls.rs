//! FW-60.02b: meaning-preserving respellings for fchem-vv's null runs, each written against the reader it feeds.
//!
//! - TOML ([`toml_variant`]), for `fchem_vv::gauntlet::toml::parse`: entries in another order, tables in another order
//!   where the caller's reader allows it ([`Tables`]), bare or quoted keys, padding around `=` and inside headers,
//!   indentation, blank and comment lines, trailing comments, `\uXXXX` escapes in basic strings, arrays split over
//!   lines with or without a trailing comma, CRLF line ends, and floats respelled with the same decimal value (point
//!   and exponent moved, trailing zeros, `E`, `+`, a leading zero in the exponent, `_` between digits), which the parser
//!   reads as the same double. Integers keep their value (`+` and `_` aside) and are written as floats only for the
//!   keys the caller names, whose reader reads both as the same `f64`. Apart from entry and table order and those named
//!   integers, every respelling parses to the same `Document`.
//! - JSON ([`json_variant`]), for `fchem_vv::journey::receipt::Json::parse`: object members in another order at every
//!   depth (the parser's objects are maps), padding between tokens, and `\uXXXX` or `\/` escapes in strings. Arrays
//!   keep their order and integers their spelling: the parser refuses `1.0`, `1e0`, `+1` and leading zeros.
//! - Markdown tables ([`table_variant`]), for readers that split rows with `det::rows::split_cells` (cells trimmed,
//!   dash rows skipped): cell padding, the separator's dash counts, a cell respelling the caller names, and data rows
//!   in another order where the reader judges each row alone.
//! - Rust source ([`rust_variant`]), for the harness's test-function scan (`harness::source::scan_test_fn`, which blanks
//!   comments and walks attributes upward): top-level items in another order, blank and comment lines between them,
//!   and a comment line between some `#[test]` attributes and their functions.
#![allow(dead_code)]

use fchem_vv::gauntlet::det::rows::split_cells;
use fchem_vv::gauntlet::toml::{Document, Value};
use fchem_vv::journey::receipt::Json;

use crate::support::Rng;

fn pick(rng: &mut Rng, xs: &[&'static str]) -> &'static str {
    xs[rng.below(xs.len() as u64) as usize]
}

/// True for a TOML bare key (`[A-Za-z0-9_-]+`).
fn bare(k: &str) -> bool {
    !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `s` as a basic string with the escapes TOML and JSON share (`\"`, `\\`, `\n`, `\t`, `\r`, `\uXXXX`), about one
/// character in ten written as `\uXXXX` (lower- or upper-case hex), and in JSON some `/` written `\/`.
fn string_lit(s: &str, rng: &mut Rng, json: bool) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        let code = u32::from(c);
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '/' if json && rng.below(3) == 0 => out.push_str("\\/"),
            _ if code < 0x20 || (code <= 0xFFFF && rng.below(10) == 0) => {
                if rng.below(2) == 0 {
                    out.push_str(&format!("\\u{code:04x}"));
                } else {
                    out.push_str(&format!("\\u{code:04X}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `_` between some digits of `d` (never leading, trailing or doubled).
fn underscores(d: &str, rng: &mut Rng) -> String {
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && rng.below(6) == 0 {
            out.push('_');
        }
        out.push(c);
    }
    out
}

/// Which `[table]` blocks may move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tables {
    /// Every table keeps its place.
    Fixed,
    /// `[[array]]` elements keep their relative order; plain tables move anywhere.
    ArraysKeepOrder,
    /// Every table moves anywhere (the reader keys each by content and refuses a repeat).
    Free,
}

/// What a TOML respelling may change beyond spelling.
#[derive(Debug, Clone, Copy)]
pub struct TomlOpts {
    /// Which tables may move.
    pub tables: Tables,
    /// The keys whose integer values may be written as floats (their reader reads both as the same `f64`).
    pub int_as_float: &'static [&'static str],
}

/// `f` respelled with the same decimal value as its shortest round-trip form, so the parser reads the same double:
/// the point moved with the exponent adjusted, trailing zeros, `e` or `E`, `+` on a positive sign or exponent, a
/// leading zero in the exponent, and `_` between digits. Always a TOML float: it keeps a `.` or an exponent.
pub fn toml_float(f: f64, rng: &mut Rng) -> String {
    let shortest = format!("{f:?}");
    let (neg, body) = match shortest.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, shortest.as_str()),
    };
    let (mantissa, exp) = match body.split_once('e') {
        Some((m, e)) => (m, e.parse::<i64>().expect("a decimal exponent")),
        None => (body, 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    // value = digits × 10^e, digits without leading zeros.
    let mut digits = format!("{int}{frac}").trim_start_matches('0').to_owned();
    let mut e = exp - frac.len() as i64;
    if digits.is_empty() {
        digits.push('0');
        e = 0;
    } else {
        while digits.len() > 1 && digits.ends_with('0') {
            digits.pop();
            e += 1;
        }
        for _ in 0..rng.below(3) {
            digits.push('0');
            e -= 1;
        }
    }
    // Write it as (digits × 10^-k) × 10^(e + k), with k fractional digits.
    let k = rng.below(digits.len() as u64 + 4) as usize;
    let padded = format!("{digits:0>width$}", width = k + 1);
    let (whole, part) = padded.split_at(padded.len() - k);
    let exp10 = e + k as i64;
    let mut out = String::new();
    if neg {
        out.push('-');
    } else if rng.below(4) == 0 {
        out.push('+');
    }
    out.push_str(&underscores(whole, rng));
    if !part.is_empty() {
        out.push('.');
        out.push_str(&underscores(part, rng));
    }
    if exp10 != 0 || part.is_empty() || rng.below(3) == 0 {
        out.push(if rng.below(2) == 0 { 'e' } else { 'E' });
        if exp10 < 0 {
            out.push('-');
        } else if rng.below(3) == 0 {
            out.push('+');
        }
        if rng.below(4) == 0 {
            out.push('0');
        }
        out.push_str(&exp10.unsigned_abs().to_string());
    }
    out
}

fn toml_int(i: i64, rng: &mut Rng) -> String {
    let sign = if i < 0 {
        "-"
    } else if rng.below(4) == 0 {
        "+"
    } else {
        ""
    };
    format!("{sign}{}", underscores(&i.unsigned_abs().to_string(), rng))
}

fn toml_key(k: &str, rng: &mut Rng) -> String {
    if bare(k) && rng.below(3) != 0 {
        k.to_owned()
    } else {
        string_lit(k, rng, false)
    }
}

/// A value; `nl` lets an array spread over lines (only a top-level entry's array may).
fn toml_value(v: &Value, rng: &mut Rng, o: &TomlOpts, key: &str, nl: bool) -> String {
    let inline = |rng: &mut Rng| pick(rng, &["", " ", " ", "  ", "\t"]);
    match v {
        Value::Str(s) => string_lit(s, rng, false),
        Value::Int(i) if o.int_as_float.contains(&key) && rng.below(2) == 0 => {
            toml_float(*i as f64, rng)
        }
        Value::Int(i) => toml_int(*i, rng),
        Value::Float(f) => toml_float(*f, rng),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => {
            let mut s = String::from("[");
            for (i, it) in items.iter().enumerate() {
                if nl && rng.below(2) == 0 {
                    s.push_str(pick(rng, &["\n", "\n  ", "\n    ", "\n\t"]));
                } else {
                    s.push_str(inline(rng));
                }
                s.push_str(&toml_value(it, rng, o, key, false));
                if i + 1 < items.len() || rng.below(2) == 0 {
                    s.push(',');
                }
            }
            if nl && rng.below(2) == 0 {
                s.push('\n');
            } else {
                s.push_str(inline(rng));
            }
            s.push(']');
            s
        }
        Value::Table(entries) => {
            let mut e = entries.clone();
            rng.shuffle(&mut e);
            let mut s = String::from("{");
            for (i, (k, v)) in e.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str(inline(rng));
                s.push_str(&toml_key(k, rng));
                s.push_str(inline(rng));
                s.push('=');
                s.push_str(inline(rng));
                s.push_str(&toml_value(v, rng, o, k, false));
            }
            s.push_str(inline(rng));
            s.push('}');
            s
        }
    }
}

/// Blank and comment lines (TOML comments may hold anything, quotes, `=` and brackets included).
fn toml_filler(out: &mut String, rng: &mut Rng) {
    for _ in 0..rng.below(3) {
        out.push_str(pick(
            rng,
            &[
                "",
                "",
                "# FW-60.02b null variant",
                "  # x = \"not a key\"",
                "#[not] a table",
            ],
        ));
        out.push('\n');
    }
}

/// A line's end: sometimes a trailing comment or trailing whitespace.
fn toml_trailer(out: &mut String, rng: &mut Rng) {
    match rng.below(8) {
        0 => out.push_str(" # trailing note"),
        1 => out.push_str("\t# k = [\"#\"]"),
        2 => out.push_str("  "),
        _ => {}
    }
    out.push('\n');
}

fn toml_entry(out: &mut String, rng: &mut Rng, o: &TomlOpts, k: &str, v: &Value) {
    out.push_str(pick(rng, &["", "", "", " ", "  ", "\t"]));
    out.push_str(&toml_key(k, rng));
    out.push_str(pick(rng, &["", " ", " ", "  ", "\t"]));
    out.push('=');
    out.push_str(pick(rng, &["", " ", " ", "  ", "\t"]));
    out.push_str(&toml_value(v, rng, o, k, true));
    toml_trailer(out, rng);
}

fn toml_header(out: &mut String, rng: &mut Rng, path: &[String], array: bool) {
    let pad = |rng: &mut Rng| pick(rng, &["", "", " ", "  "]);
    out.push_str(pick(rng, &["", "", "", " ", "\t"]));
    out.push_str(if array { "[[" } else { "[" });
    out.push_str(pad(rng));
    for (i, seg) in path.iter().enumerate() {
        if i > 0 {
            out.push_str(pick(rng, &[".", ".", " .", ". ", " . "]));
        }
        out.push_str(&toml_key(seg, rng));
    }
    out.push_str(pad(rng));
    out.push_str(if array { "]]" } else { "]" });
    toml_trailer(out, rng);
}

fn table_order(doc: &Document, rng: &mut Rng, mode: Tables) -> Vec<usize> {
    let n = doc.tables.len();
    match mode {
        Tables::Fixed => (0..n).collect(),
        Tables::Free => {
            let mut all: Vec<usize> = (0..n).collect();
            rng.shuffle(&mut all);
            all
        }
        Tables::ArraysKeepOrder => {
            let arrays: Vec<usize> = (0..n).filter(|&i| doc.tables[i].array).collect();
            let mut singles: Vec<usize> = (0..n).filter(|&i| !doc.tables[i].array).collect();
            rng.shuffle(&mut singles);
            let (mut a, mut s) = (
                arrays.into_iter().peekable(),
                singles.into_iter().peekable(),
            );
            let mut out = Vec::with_capacity(n);
            while a.peek().is_some() || s.peek().is_some() {
                let from_arrays = s.peek().is_none() || (a.peek().is_some() && rng.below(2) == 0);
                out.extend(if from_arrays { a.next() } else { s.next() });
            }
            out
        }
    }
}

/// A respelling of `doc` (see the module docs): its root entries, then its tables in the order `o.tables` allows.
pub fn toml_variant(doc: &Document, rng: &mut Rng, o: &TomlOpts) -> String {
    let mut out = String::new();
    toml_filler(&mut out, rng);
    let mut root = doc.root.clone();
    rng.shuffle(&mut root);
    for (k, v) in &root {
        toml_filler(&mut out, rng);
        toml_entry(&mut out, rng, o, k, v);
    }
    for i in table_order(doc, rng, o.tables) {
        let t = &doc.tables[i];
        toml_filler(&mut out, rng);
        toml_header(&mut out, rng, &t.path, t.array);
        let mut entries = t.entries.clone();
        rng.shuffle(&mut entries);
        for (k, v) in &entries {
            toml_filler(&mut out, rng);
            toml_entry(&mut out, rng, o, k, v);
        }
    }
    if rng.below(4) == 0 {
        out.pop();
    }
    if rng.below(3) == 0 {
        out = out.replace('\n', "\r\n");
    }
    out
}

fn json_ws(out: &mut String, rng: &mut Rng) {
    out.push_str(pick(rng, &["", "", " ", "\n", "\n  ", "\t", "\r\n    "]));
}

fn json_value(v: &Json, rng: &mut Rng, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Int(n) => out.push_str(&n.to_string()),
        Json::Str(s) => out.push_str(&string_lit(s, rng, true)),
        Json::Arr(items) => {
            out.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    json_ws(out, rng);
                    out.push(',');
                }
                json_ws(out, rng);
                json_value(it, rng, out);
            }
            json_ws(out, rng);
            out.push(']');
        }
        Json::Obj(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            rng.shuffle(&mut keys);
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    json_ws(out, rng);
                    out.push(',');
                }
                json_ws(out, rng);
                out.push_str(&string_lit(k, rng, true));
                json_ws(out, rng);
                out.push(':');
                json_ws(out, rng);
                json_value(&m[*k], rng, out);
            }
            json_ws(out, rng);
            out.push('}');
        }
    }
}

/// A respelling of `v` (see the module docs).
pub fn json_variant(v: &Json, rng: &mut Rng) -> String {
    let mut out = String::new();
    json_ws(&mut out, rng);
    json_value(v, rng, &mut out);
    json_ws(&mut out, rng);
    out
}

/// Every object key of a JSON text as written (escapes kept), in text order: a positional reading.
pub fn json_keys_in_text_order(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        if b[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i + 1;
        i += 1;
        while i < b.len() && b[i] != b'"' {
            i += if b[i] == b'\\' { 2 } else { 1 };
        }
        let raw = &text[start..i.min(b.len())];
        i += 1;
        let mut j = i;
        while j < b.len() && matches!(b[j], b' ' | b'\n' | b'\r' | b'\t') {
            j += 1;
        }
        if b.get(j) == Some(&b':') {
            out.push(raw.to_owned());
        }
    }
    out
}

/// `text` with the first Markdown table after the line `after` (from the start when `None`) whose header row
/// `is_header` accepts respelled: each cell padded with 0 to 3 spaces on each side, the separator written with 3 to 6
/// dashes per cell (colons kept), each data cell passed through `cell(column, text, rng)`, and the data rows in a
/// random order when `shuffle`.
pub fn table_variant(
    text: &str,
    rng: &mut Rng,
    after: Option<&str>,
    is_header: &dyn Fn(&[String]) -> bool,
    shuffle: bool,
    cell: &dyn Fn(usize, &str, &mut Rng) -> String,
) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let from = after.map_or(0, |a| {
        lines
            .iter()
            .position(|l| l.trim_end() == a)
            .expect("the section heading")
    });
    let head = (from..lines.len())
        .find(|&i| lines[i].starts_with('|') && is_header(split_cells(lines[i]).as_slice()))
        .expect("the table header");
    let end = (head..lines.len())
        .find(|&i| !lines[i].starts_with('|'))
        .unwrap_or(lines.len());
    let sep = head + 1;
    assert!(
        sep < end
            && split_cells(lines[sep])
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':')),
        "the table has a separator row"
    );
    let pad = |rng: &mut Rng| pick(rng, &["", " ", " ", "  ", "   "]);
    let mut rows: Vec<&str> = lines[sep + 1..end].to_vec();
    if shuffle {
        rng.shuffle(&mut rows);
    }
    let mut out: Vec<String> = lines[..head].iter().map(|l| (*l).to_owned()).collect();
    let mut h = String::from("|");
    for c in split_cells(lines[head]) {
        h.push_str(pad(rng));
        h.push_str(&c);
        h.push_str(pad(rng));
        h.push('|');
    }
    out.push(h);
    let mut s = String::from("|");
    for c in split_cells(lines[sep]) {
        s.push_str(pad(rng));
        if c.starts_with(':') {
            s.push(':');
        }
        s.push_str(&"-".repeat(3 + rng.below(4) as usize));
        if c.len() > 1 && c.ends_with(':') {
            s.push(':');
        }
        s.push_str(pad(rng));
        s.push('|');
    }
    out.push(s);
    for r in rows {
        let mut line = String::from("|");
        for (j, c) in split_cells(r).iter().enumerate() {
            line.push_str(pad(rng));
            line.push_str(&cell(j, c.as_str(), rng));
            line.push_str(pad(rng));
            line.push('|');
        }
        out.push(line);
    }
    out.extend(lines[end..].iter().map(|l| (*l).to_owned()));
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

/// The data rows of the table [`table_variant`] would respell, as trimmed cells, in text order: a positional reading.
pub fn table_rows(
    text: &str,
    after: Option<&str>,
    is_header: &dyn Fn(&[String]) -> bool,
) -> Vec<Vec<String>> {
    let lines: Vec<&str> = text.lines().collect();
    let from = after.map_or(0, |a| {
        lines
            .iter()
            .position(|l| l.trim_end() == a)
            .unwrap_or(lines.len())
    });
    let Some(head) = (from..lines.len())
        .find(|&i| lines[i].starts_with('|') && is_header(split_cells(lines[i]).as_slice()))
    else {
        return Vec::new();
    };
    lines[head + 2..]
        .iter()
        .take_while(|l| l.starts_with('|'))
        .map(|l| split_cells(l))
        .collect()
}

/// `src` (a Rust test file) respelled: its leading inner doc comments and attributes stay first; its top-level items
/// (each with the doc comments and attributes above it) move, with one or two blank lines and sometimes a comment line
/// between them; and a comment line sometimes follows a `#[test]` line. Item boundaries are read from
/// `blank_non_code` (comments and literals blanked): a line that closes every bracket and ends in `}` or `;`.
pub fn rust_variant(src: &str, rng: &mut Rng) -> String {
    let code = fchem_vv::gauntlet::lint::blank_non_code(src);
    let (s, c): (Vec<&str>, Vec<&str>) = (src.lines().collect(), code.lines().collect());
    assert_eq!(s.len(), c.len(), "blank_non_code keeps lines");
    let head = s
        .iter()
        .position(|l| {
            let t = l.trim_start();
            !(t.is_empty() || t.starts_with("//!") || t.starts_with("#!["))
        })
        .unwrap_or(s.len());
    let (mut items, mut cur, mut depth) = (Vec::new(), Vec::new(), 0i64);
    for i in head..s.len() {
        if cur.is_empty() && s[i].trim().is_empty() {
            continue;
        }
        cur.push(s[i]);
        for b in c[i].bytes() {
            match b {
                b'{' | b'[' | b'(' => depth += 1,
                b'}' | b']' | b')' => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 && matches!(c[i].trim_end().bytes().last(), Some(b'}' | b';')) {
            items.push(std::mem::take(&mut cur));
        }
    }
    assert_eq!(depth, 0, "the source's brackets balance");
    rng.shuffle(&mut items);
    let mut out: String = s[..head].iter().map(|l| format!("{l}\n")).collect();
    for item in items {
        for _ in 0..1 + rng.below(2) {
            out.push('\n');
        }
        if rng.below(3) == 0 {
            out.push_str("// FW-60.02b null variant: this item moved\n");
        }
        for l in item {
            out.push_str(l);
            out.push('\n');
            if l.trim() == "#[test]" && rng.below(2) == 0 {
                out.push_str("// a comment between the attribute and its function\n");
            }
        }
    }
    for l in cur {
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// The functions a Rust source declares, in text order (from the blanked code): a positional reading.
pub fn rust_fn_order(src: &str) -> Vec<String> {
    fchem_vv::gauntlet::lint::blank_non_code(src)
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("fn "))
        .map(|r| r.split(['(', '<']).next().unwrap_or("").trim().to_owned())
        .collect()
}

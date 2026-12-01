//! `data/chemreg/licence-map.toml` (plan §33.3; BD-013.01 wrote it, `planning/tools/make_licence_map.py --check`
//! checks it). This module reads the file as committed; it never writes or regenerates it.
//!
//! Rule (§33.3, §47.3, INV-DATA-09): a row's tier is its `proposed_tier` only when at least two distinct curators
//! attribute it, each with a non-blank rationale; every other row, and every string not byte-equal to a key, resolves
//! to T-QUARANTINE. An attribution is a recorded attribution, never an authenticated signature (§47.7 rule 4): the
//! map's BLAKE3 digest gives integrity, not identity, and nothing here holds a key.

use super::{LicenseTier, parse_tier};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::{BTreeMap, BTreeSet};

/// One curator attribution on a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    pub curator: String,
    pub date: String,
    pub rationale: String,
}

/// One row: a verbatim upstream licence string and its proposed tier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRow {
    pub licence: String,
    pub packs: u64,
    pub proposed_tier: LicenseTier,
    pub conditions: String,
    pub attributions: Vec<Attribution>,
}

impl MapRow {
    /// Distinct curators that carry a non-blank rationale. A curator name is compared trimmed, and a blank one is
    /// no curator: `"curator-a"` and `"curator-a "` are one signature, never two. Names are otherwise compared as
    /// written (§33.3 "Two curators sign each row" sets no case rule).
    pub fn signatures(&self) -> usize {
        self.attributions
            .iter()
            .filter(|a| !a.rationale.trim().is_empty())
            .map(|a| a.curator.trim())
            .filter(|c| !c.is_empty())
            .collect::<BTreeSet<_>>()
            .len()
    }
}

/// Why a string resolved as it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Two or more distinct curators with rationales: the proposed tier applies.
    Applied { signatures: usize },
    /// A row exists but lacks two distinct attributed curators: T-QUARANTINE.
    Unsigned { signatures: usize },
    /// No row is byte-equal to the string: T-QUARANTINE.
    Unmapped,
}

/// A resolved licence string.
#[derive(Clone, Copy, Debug)]
pub struct Resolved<'a> {
    pub tier: LicenseTier,
    pub row: Option<&'a MapRow>,
    pub resolution: Resolution,
}

/// The parsed map.
#[derive(Clone, Debug)]
pub struct LicenceMap {
    pub upstream: String,
    pub upstream_rev: String,
    pub manifests: u64,
    pub distinct_strings: u64,
    rows: BTreeMap<String, MapRow>,
    digest: [u8; 32],
}

impl LicenceMap {
    pub const SCHEMA: &'static str = "fchem.licence-map.v1";

    /// Parse the map. Refuses a wrong schema, a default tier other than T-QUARANTINE, a duplicate key, an unknown
    /// tier, or any construct outside the TOML subset the committed file uses.
    pub fn parse(text: &str) -> Result<Self> {
        let doc = toml::parse(text)?;
        let top = &doc.top;
        let schema = toml::get_str(top, "schema")?;
        if schema != Self::SCHEMA {
            return Err(bad(format!(
                "schema {schema:?}, expected {:?}",
                Self::SCHEMA
            )));
        }
        if toml::get_str(top, "default_tier")? != "T-QUARANTINE" {
            return Err(bad(
                "default_tier must be T-QUARANTINE (INV-DATA-09)".to_owned()
            ));
        }
        let mut rows = BTreeMap::new();
        for (name, table) in &doc.arrays {
            if name != "row" {
                return Err(bad(format!("unknown table array [[{name}]]")));
            }
            let row = parse_row(table)?;
            if rows.insert(row.licence.clone(), row).is_some() {
                return Err(bad("duplicate licence key".to_owned()));
            }
        }
        Ok(Self {
            upstream: toml::get_str(top, "upstream")?.to_owned(),
            upstream_rev: toml::get_str(top, "upstream_rev")?.to_owned(),
            manifests: toml::get_int(top, "manifests")?,
            distinct_strings: toml::get_int(top, "distinct_strings")?,
            rows,
            digest: *fs_blake3::hash_bytes(text.as_bytes()).as_bytes(),
        })
    }

    /// Read and parse a map file.
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).map_err(|e| Refusal::io("read licence map", &e))?;
        Self::parse(&text)
    }

    /// Resolve a verbatim licence string. No normalisation of whitespace, case or Unicode form.
    pub fn resolve(&self, licence: &str) -> Resolved<'_> {
        match self.rows.get(licence) {
            None => Resolved {
                tier: LicenseTier::QuarantinedNoRedistribute,
                row: None,
                resolution: Resolution::Unmapped,
            },
            Some(row) => {
                let signatures = row.signatures();
                if signatures >= 2 {
                    Resolved {
                        tier: row.proposed_tier,
                        row: Some(row),
                        resolution: Resolution::Applied { signatures },
                    }
                } else {
                    Resolved {
                        tier: LicenseTier::QuarantinedNoRedistribute,
                        row: Some(row),
                        resolution: Resolution::Unsigned { signatures },
                    }
                }
            }
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &MapRow> {
        self.rows.values()
    }

    /// BLAKE3 of the map text as read.
    pub fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

fn bad(reason: String) -> Refusal {
    Refusal::new(
        Rule::LicenceMap,
        reason,
        "repair data/chemreg/licence-map.toml through planning/tools/make_licence_map.py and its --check",
    )
}

fn parse_row(table: &[(String, toml::Value)]) -> Result<MapRow> {
    let tier = toml::get_str(table, "proposed_tier")?;
    let proposed_tier =
        parse_tier(tier).ok_or_else(|| bad(format!("unknown proposed_tier {tier:?}")))?;
    let mut attributions = Vec::new();
    for item in toml::get_array(table, "attributions")? {
        let toml::Value::Table(entry) = item else {
            return Err(bad("an attribution is not an inline table".to_owned()));
        };
        attributions.push(Attribution {
            curator: toml::get_str(entry, "curator")?.to_owned(),
            date: toml::get_str(entry, "date")?.to_owned(),
            rationale: toml::get_str(entry, "rationale")?.to_owned(),
        });
    }
    Ok(MapRow {
        licence: toml::get_str(table, "licence")?.to_owned(),
        packs: toml::get_int(table, "packs")?,
        proposed_tier,
        conditions: toml::get_str(table, "conditions")?.to_owned(),
        attributions,
    })
}

/// The TOML subset the map uses: comments, `key = value` with basic strings, non-negative integers, arrays (over
/// several lines) and inline tables, and `[[name]]` table arrays. Anything else refuses.
mod toml {
    use super::bad;
    use crate::refusal::Result;

    #[derive(Clone, Debug, PartialEq)]
    pub enum Value {
        Str(String),
        Int(u64),
        Array(Vec<Value>),
        Table(Vec<(String, Value)>),
    }

    pub struct Doc {
        pub top: Vec<(String, Value)>,
        pub arrays: Vec<(String, Vec<(String, Value)>)>,
    }

    pub fn get<'a>(table: &'a [(String, Value)], key: &str) -> Result<&'a Value> {
        table
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or_else(|| bad(format!("missing key {key:?}")))
    }

    pub fn get_str<'a>(table: &'a [(String, Value)], key: &str) -> Result<&'a str> {
        match get(table, key)? {
            Value::Str(s) => Ok(s),
            _ => Err(bad(format!("{key:?} is not a string"))),
        }
    }

    pub fn get_int(table: &[(String, Value)], key: &str) -> Result<u64> {
        match get(table, key)? {
            Value::Int(n) => Ok(*n),
            _ => Err(bad(format!("{key:?} is not an integer"))),
        }
    }

    pub fn get_array<'a>(table: &'a [(String, Value)], key: &str) -> Result<&'a [Value]> {
        match get(table, key)? {
            Value::Array(items) => Ok(items),
            _ => Err(bad(format!("{key:?} is not an array"))),
        }
    }

    struct Cursor<'a> {
        chars: Vec<char>,
        at: usize,
        _text: &'a str,
    }

    impl Cursor<'_> {
        fn peek(&self) -> Option<char> {
            self.chars.get(self.at).copied()
        }

        fn bump(&mut self) -> Option<char> {
            let c = self.peek();
            self.at += 1;
            c
        }

        /// Skip spaces and tabs, and with `newlines` also newlines and comments.
        fn skip(&mut self, newlines: bool) {
            while let Some(c) = self.peek() {
                match c {
                    ' ' | '\t' => self.at += 1,
                    '\n' | '\r' if newlines => self.at += 1,
                    '#' if newlines => {
                        while self.peek().is_some_and(|c| c != '\n') {
                            self.at += 1;
                        }
                    }
                    _ => break,
                }
            }
        }

        fn line(&self) -> usize {
            self.chars[..self.at.min(self.chars.len())]
                .iter()
                .filter(|&&c| c == '\n')
                .count()
                + 1
        }

        fn err(&self, what: &str) -> crate::refusal::Refusal {
            bad(format!("line {}: {what}", self.line()))
        }

        fn key(&mut self) -> Result<String> {
            let start = self.at;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                self.at += 1;
            }
            if self.at == start {
                return Err(self.err("expected a bare key"));
            }
            Ok(self.chars[start..self.at].iter().collect())
        }

        fn string(&mut self) -> Result<String> {
            self.bump();
            let mut out = String::new();
            loop {
                match self.bump() {
                    None | Some('\n') => return Err(self.err("unterminated string")),
                    Some('"') => return Ok(out),
                    Some('\\') => {
                        let c = match self.bump() {
                            Some('"') => '"',
                            Some('\\') => '\\',
                            Some('n') => '\n',
                            Some('t') => '\t',
                            Some('r') => '\r',
                            Some('b') => '\u{8}',
                            Some('f') => '\u{c}',
                            Some('u') => self.unicode(4)?,
                            Some('U') => self.unicode(8)?,
                            _ => return Err(self.err("invalid escape")),
                        };
                        out.push(c);
                    }
                    Some(c) if c != '\t' && (c as u32) < 0x20 => {
                        return Err(self.err("control character in string"));
                    }
                    Some(c) => out.push(c),
                }
            }
        }

        fn unicode(&mut self, digits: usize) -> Result<char> {
            let mut value = 0u32;
            for _ in 0..digits {
                let d = self
                    .bump()
                    .and_then(|c| c.to_digit(16))
                    .ok_or_else(|| self.err("invalid unicode escape"))?;
                value = value * 16 + d;
            }
            char::from_u32(value).ok_or_else(|| self.err("invalid unicode scalar"))
        }

        fn value(&mut self) -> Result<Value> {
            match self.peek() {
                Some('"') => Ok(Value::Str(self.string()?)),
                Some(c) if c.is_ascii_digit() => {
                    let start = self.at;
                    while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                        self.at += 1;
                    }
                    let text: String = self.chars[start..self.at].iter().collect();
                    text.parse()
                        .map(Value::Int)
                        .map_err(|_| self.err("integer out of range"))
                }
                Some('[') => {
                    self.bump();
                    let mut items = Vec::new();
                    loop {
                        self.skip(true);
                        if self.peek() == Some(']') {
                            self.bump();
                            return Ok(Value::Array(items));
                        }
                        items.push(self.value()?);
                        self.skip(true);
                        match self.bump() {
                            Some(',') => {}
                            Some(']') => return Ok(Value::Array(items)),
                            _ => return Err(self.err("expected ',' or ']' in an array")),
                        }
                    }
                }
                Some('{') => {
                    self.bump();
                    let mut table: Vec<(String, Value)> = Vec::new();
                    loop {
                        self.skip(false);
                        if self.peek() == Some('}') && table.is_empty() {
                            self.bump();
                            return Ok(Value::Table(table));
                        }
                        let key = self.key()?;
                        self.skip(false);
                        if self.bump() != Some('=') {
                            return Err(self.err("expected '=' in an inline table"));
                        }
                        self.skip(false);
                        let value = self.value()?;
                        if table.iter().any(|(k, _)| *k == key) {
                            return Err(self.err("duplicate key in an inline table"));
                        }
                        table.push((key, value));
                        self.skip(false);
                        match self.bump() {
                            Some(',') => {}
                            Some('}') => return Ok(Value::Table(table)),
                            _ => return Err(self.err("expected ',' or '}' in an inline table")),
                        }
                    }
                }
                _ => Err(self.err("unsupported value")),
            }
        }
    }

    pub fn parse(text: &str) -> Result<Doc> {
        let mut cur = Cursor {
            chars: text.chars().collect(),
            at: 0,
            _text: text,
        };
        let mut doc = Doc {
            top: Vec::new(),
            arrays: Vec::new(),
        };
        loop {
            cur.skip(true);
            match cur.peek() {
                None => return Ok(doc),
                Some('[') => {
                    cur.bump();
                    if cur.bump() != Some('[') {
                        return Err(cur.err("only [[table]] arrays are supported"));
                    }
                    let name = cur.key()?;
                    if cur.bump() != Some(']') || cur.bump() != Some(']') {
                        return Err(cur.err("expected ']]'"));
                    }
                    doc.arrays.push((name, Vec::new()));
                }
                Some(_) => {
                    let key = cur.key()?;
                    cur.skip(false);
                    if cur.bump() != Some('=') {
                        return Err(cur.err("expected '='"));
                    }
                    cur.skip(false);
                    let value = cur.value()?;
                    let table = match doc.arrays.last_mut() {
                        Some((_, table)) => table,
                        None => &mut doc.top,
                    };
                    if table.iter().any(|(k, _)| *k == key) {
                        return Err(cur.err("duplicate key"));
                    }
                    table.push((key, value));
                }
            }
            cur.skip(false);
            match cur.peek() {
                None | Some('\n') | Some('\r') | Some('#') => {}
                _ => return Err(cur.err("trailing characters after a value")),
            }
        }
    }
}

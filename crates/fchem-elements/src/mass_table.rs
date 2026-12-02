//! Versioned user-supplied tables of neutral-atom molar masses (g/mol).
//! Source strings are declarations. The fingerprint binds the entire input.
use crate::{Element, Rational, RationalInterval, Refusal, RefusalCode, Result};
use std::collections::BTreeMap;

pub const MAX_TABLE_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MassTableKind {
    NormalTerrestrial,
    Nuclides,
}

impl MassTableKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::NormalTerrestrial => "normal-terrestrial",
            Self::Nuclides => "nuclides",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableReference {
    pub kind: MassTableKind,
    pub version: String,
    pub source: String,
    /// Domain-separated hash of the input bytes, including source and version.
    pub fingerprint: String,
}

#[derive(Debug)]
pub struct MassTable {
    reference: TableReference,
    values: BTreeMap<(Element, Option<u16>), RationalInterval>,
}

fn malformed(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Supply a versioned fchem.mass-table.v1 TSV with neutral-atom molar masses in g/mol and one positive interval per key.",
    )
}

impl MassTable {
    /// Header: schema, kind, unit, version and source, tab separated.
    /// Rows: element symbol, '-' or mass number, lower and upper bounds.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_TABLE_BYTES {
            return Err(malformed("mass table exceeds 1 MiB"));
        }
        let mut lines = std::str::from_utf8(bytes)
            .map_err(|_| malformed("mass table must be UTF-8"))?
            .lines();
        let header = lines
            .next()
            .unwrap_or_default()
            .split('\t')
            .collect::<Vec<_>>();
        let ["fchem.mass-table.v1", kind, "g/mol", version, source] = header.as_slice() else {
            return Err(malformed("invalid mass table header or unit"));
        };
        if [version, source].iter().any(|field| {
            field.trim().is_empty() || field.len() > 1024 || field.chars().any(char::is_control)
        }) {
            return Err(malformed(
                "version and source must be bounded nonempty text",
            ));
        }
        let kind = match *kind {
            "normal-terrestrial" => MassTableKind::NormalTerrestrial,
            "nuclides" => MassTableKind::Nuclides,
            _ => return Err(malformed("unknown mass table kind")),
        };
        let mut values = BTreeMap::new();
        for line in lines {
            let mut columns = line.split('\t');
            let (Some(symbol), Some(label), Some(lo), Some(hi), None) = (
                columns.next(),
                columns.next(),
                columns.next(),
                columns.next(),
                columns.next(),
            ) else {
                return Err(malformed(
                    "expected four tab-separated columns per mass row",
                ));
            };
            let element = Element::parse(symbol)?;
            let mass_number = match kind {
                MassTableKind::NormalTerrestrial if label == "-" => None,
                MassTableKind::Nuclides => Some(
                    label
                        .parse::<u16>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or_else(|| malformed("nuclide rows require a positive mass number"))?,
                ),
                _ => {
                    return Err(malformed(
                        "normal terrestrial rows require an unlabelled element",
                    ));
                }
            };
            let bounds = RationalInterval::new(lo.parse()?, hi.parse()?)?;
            if bounds.lo() <= Rational::ZERO
                || values.insert((element, mass_number), bounds).is_some()
            {
                return Err(malformed(
                    "mass rows must be positive and each key must occur exactly once",
                ));
            }
        }
        if values.is_empty() {
            return Err(malformed("mass table has no rows"));
        }
        Ok(Self {
            reference: TableReference {
                kind,
                version: (*version).into(),
                source: (*source).into(),
                fingerprint: fs_blake3::hash_domain("fchem.mass-table.v1", bytes).to_hex(),
            },
            values,
        })
    }

    pub fn reference(&self) -> &TableReference {
        &self.reference
    }

    pub fn lookup(&self, element: Element, mass_number: Option<u16>) -> Result<RationalInterval> {
        self.values.get(&(element, mass_number)).copied().ok_or_else(|| {
            let label = mass_number.map_or_else(|| element.to_string(), |n| format!("[{n}]{element}"));
            Refusal::new(RefusalCode::UnknownElement, format!("no row for {label} in mass table {}", self.reference.version),
                "Supply an applicable versioned table containing this exact element or nuclide, with its mass interval.")
        })
    }
}

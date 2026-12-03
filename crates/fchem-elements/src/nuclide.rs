//! The pinned nuclide-mass table (BD-551.02; plan §13.1, §13.2, OPEN-DATA-13).
//!
//! `data/nuclide-masses-ame2020.tsv` holds AME2020 atomic masses of the nuclides the M0 tests and journeys need (the
//! stable sets of H, C, N and O), each transcribed as printed in micro-u with its standard uncertainty, one provenance
//! row per value and one independent check row (the CIAAW republication of the same AME2020 value). The loader keeps
//! a value with uncertainty `u` as the closed interval `[v − k·u, v + k·u]` with the pack's coverage factor `k` (6, the
//! factor CIAAW applies to AME uncertainties, cited in the pack), refuses the whole table on any structural fault or
//! any check row that differs from its value, and refuses a nuclide without a row (`FCHEM-ID-UNKNOWN-ELEMENT`, the
//! OPEN-DATA-13 default extended to isotopes).
//!
//! What a loaded table does NOT establish: that any sample contains the labelled nuclide, at what enrichment, or its
//! purity. A labelled formula states which nuclide each labelled atom is; the table only says what that nuclide's
//! atomic mass is. The licence tier is not decided here (§33, BD-052).

use crate::table::{IsotopeLabel, Provenance, Source, TableStamp, is_digest_hex};
use crate::{Element, Rational, RationalInterval, Refusal, RefusalCode, Result};
use fs_blake3::{ContentHash, hash_bytes};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The pinned nuclide table, compiled into the crate.
pub const NUCLIDE_PACK_TEXT: &str = include_str!("../data/nuclide-masses-ame2020.tsv");
/// The file's name under `crates/fchem-elements/data/`.
pub const NUCLIDE_PACK_FILE: &str = "nuclide-masses-ame2020.tsv";
/// BLAKE3 of the file, pinned when it was transcribed (b3sum, 2026-12-02).
pub const NUCLIDE_PACK_BLAKE3_HEX: &str =
    "b00c950507d3eeeb45923a787e6f4ea03c8d113130368f783628165bef128d28";
/// The schema this loader reads.
pub const NUCLIDE_PACK_SCHEMA: &str = "fchem.nuclide-mass-pack.v1";

/// One nuclide's atomic mass, as printed and as the exact enclosure the claims use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NuclideMass {
    pub label: IsotopeLabel,
    /// The printed value in micro-u (the space after the integer part removed).
    pub printed: String,
    /// The value in u (daltons), exactly.
    pub value: Rational,
    /// The source's standard uncertainty in u, exactly.
    pub standard_uncertainty: Rational,
    /// `[value − k·u, value + k·u]` in u: the atomic mass interval every isotope-specific claim uses.
    pub interval: RationalInterval,
    pub provenance: Provenance,
    /// The independent second publication the value was checked against at load.
    pub check: Provenance,
}

/// The loaded nuclide-mass table.
#[derive(Clone, Debug)]
pub struct NuclideMassTable {
    meta: BTreeMap<String, String>,
    sources: BTreeMap<String, Source>,
    masses: BTreeMap<IsotopeLabel, NuclideMass>,
    coverage_k: Rational,
    digest: ContentHash,
}

static PINNED: OnceLock<Result<NuclideMassTable>> = OnceLock::new();

const MICRO: i128 = 1_000_000;

struct Row {
    line: usize,
    label: IsotopeLabel,
    printed: String,
    value_micro: Rational,
    uncertainty_micro: Rational,
}

impl NuclideMassTable {
    /// The pinned table, parsed once and digest-checked against [`NUCLIDE_PACK_BLAKE3_HEX`].
    pub fn pinned() -> Result<&'static Self> {
        PINNED
            .get_or_init(|| Self::parse_with_digest(NUCLIDE_PACK_TEXT, NUCLIDE_PACK_BLAKE3_HEX))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Parse a table text and refuse it unless its BLAKE3 digest is `expected_hex` (64 lowercase hex digits).
    pub fn parse_with_digest(text: &str, expected_hex: &str) -> Result<Self> {
        if !is_digest_hex(expected_hex) {
            return Err(refusal(&format!(
                "the table has no pinned content hash ({expected_hex:?} is not 64 lowercase hex digits)"
            )));
        }
        let table = Self::parse(text)?;
        let digest = table.digest.to_hex();
        if digest != expected_hex {
            return Err(refusal(&format!(
                "table digest {digest} differs from the pinned {expected_hex}"
            )));
        }
        Ok(table)
    }

    /// Parse a table text. Every check refuses the whole table; nothing partial is returned.
    pub fn parse(text: &str) -> Result<Self> {
        let mut meta = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let mut rows: Vec<Row> = Vec::new();
        let mut provenance: BTreeMap<IsotopeLabel, Provenance> = BTreeMap::new();
        let mut checks: BTreeMap<IsotopeLabel, (Rational, Rational, Provenance)> = BTreeMap::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split('\t').collect();
            let expect = |count: usize| -> Result<()> {
                if fields.len() == count && fields.iter().all(|f| !f.is_empty()) {
                    Ok(())
                } else {
                    Err(refusal(&format!(
                        "line {number}: a {} record needs {count} non-empty tab-separated fields",
                        fields[0]
                    )))
                }
            };
            match fields[0] {
                "meta" => {
                    expect(3)?;
                    if meta
                        .insert(fields[1].to_owned(), fields[2].to_owned())
                        .is_some()
                    {
                        return Err(refusal(&format!(
                            "line {number}: duplicate meta key {}",
                            fields[1]
                        )));
                    }
                }
                "source" => {
                    expect(5)?;
                    let source = Source {
                        id: fields[1].to_owned(),
                        title: fields[2].to_owned(),
                        url: fields[3].to_owned(),
                        retrieved: fields[4].to_owned(),
                    };
                    if sources.insert(source.id.clone(), source).is_some() {
                        return Err(refusal(&format!(
                            "line {number}: duplicate source {}",
                            fields[1]
                        )));
                    }
                }
                "nuclide" => {
                    expect(6)?;
                    let element = element_at(number, fields[1], fields[2])?;
                    let label = IsotopeLabel {
                        element,
                        mass_number: mass_number(number, fields[3], element)?,
                    };
                    let value_micro = decimal(fields[4], false).ok_or_else(|| {
                        refusal(&format!("line {number}: atomic mass {:?}", fields[4]))
                    })?;
                    let uncertainty_micro = decimal(fields[5], true).ok_or_else(|| {
                        refusal(&format!("line {number}: uncertainty {:?}", fields[5]))
                    })?;
                    rows.push(Row {
                        line: number,
                        label,
                        printed: fields[4].to_owned(),
                        value_micro,
                        uncertainty_micro,
                    });
                }
                "provenance" => {
                    expect(5)?;
                    let label = label_of(number, fields[1], fields[2])?;
                    let row = Provenance {
                        source_id: fields[3].to_owned(),
                        locator: fields[4].to_owned(),
                    };
                    if provenance.insert(label, row).is_some() {
                        return Err(refusal(&format!(
                            "line {number}: duplicate provenance row for {}",
                            display(label)
                        )));
                    }
                }
                "check" => {
                    expect(7)?;
                    let label = label_of(number, fields[1], fields[2])?;
                    let mass = decimal(fields[3], false).ok_or_else(|| {
                        refusal(&format!("line {number}: check mass {:?}", fields[3]))
                    })?;
                    let uncertainty = decimal(fields[4], true).ok_or_else(|| {
                        refusal(&format!("line {number}: check uncertainty {:?}", fields[4]))
                    })?;
                    let row = Provenance {
                        source_id: fields[5].to_owned(),
                        locator: fields[6].to_owned(),
                    };
                    if checks.insert(label, (mass, uncertainty, row)).is_some() {
                        return Err(refusal(&format!(
                            "line {number}: duplicate check row for {}",
                            display(label)
                        )));
                    }
                }
                other => {
                    return Err(refusal(&format!(
                        "line {number}: unknown record type {other:?}"
                    )));
                }
            }
        }

        if meta.get("schema").map(String::as_str) != Some(NUCLIDE_PACK_SCHEMA) {
            return Err(refusal(&format!(
                "the table does not declare schema {NUCLIDE_PACK_SCHEMA}"
            )));
        }
        for key in [
            "edition",
            "unit",
            "coverage_k",
            "coverage_basis",
            "scope",
            "source_tier",
            "licence_tier",
            "transcribed_by",
            "checked_by",
        ] {
            if !meta.contains_key(key) {
                return Err(refusal(&format!("the table metadata lacks {key:?}")));
            }
        }
        if meta["unit"] != "micro-u" {
            return Err(refusal(
                "the table stores atomic masses in micro-u; any other unit is a mislabel",
            ));
        }
        let coverage_k: Rational = meta["coverage_k"].parse()?;
        if coverage_k.is_negative() || coverage_k.is_zero() {
            return Err(refusal("the coverage factor must be positive"));
        }
        let micro = Rational::integer(MICRO);
        let known = |id: &str| sources.contains_key(id);

        let mut masses = BTreeMap::new();
        for row in rows {
            let label = row.label;
            let name = display(label);
            // OPEN-DATA-13 default, extended to isotopes: a value without its provenance row refuses.
            let provenance_row = provenance.remove(&label).ok_or_else(|| {
                refusal(&format!(
                    "{name} has no provenance row in the nuclide-mass table (OPEN-DATA-13)"
                ))
            })?;
            let (check_mass, check_uncertainty, check_row) =
                checks.remove(&label).ok_or_else(|| {
                    refusal(&format!(
                        "{name} has no check row: every value needs its independent second publication"
                    ))
                })?;
            for source in [&provenance_row.source_id, &check_row.source_id] {
                if !known(source) {
                    return Err(refusal(&format!("{name} names unknown source {source:?}")));
                }
            }
            if provenance_row.source_id == check_row.source_id {
                return Err(refusal(&format!(
                    "{name}'s check row cites its own provenance source; a check needs a second publication"
                )));
            }
            let value = row.value_micro.checked_div(micro)?;
            let standard_uncertainty = row.uncertainty_micro.checked_div(micro)?;
            if check_mass != value || check_uncertainty != standard_uncertainty {
                return Err(refusal(&format!(
                    "line {}: {name} is {value} ± {standard_uncertainty} u but its check row gives {check_mass} ± \
                     {check_uncertainty} u",
                    row.line
                )));
            }
            let half_width = standard_uncertainty.checked_mul(coverage_k)?;
            let mass = NuclideMass {
                label,
                printed: row.printed,
                value,
                standard_uncertainty,
                interval: RationalInterval::new(
                    value.checked_sub(half_width)?,
                    value.checked_add(half_width)?,
                )?,
                provenance: provenance_row,
                check: check_row,
            };
            if masses.insert(label, mass).is_some() {
                return Err(refusal(&format!(
                    "line {}: duplicate nuclide row for {name}",
                    row.line
                )));
            }
        }
        if let Some(orphan) = provenance.keys().chain(checks.keys()).next() {
            return Err(refusal(&format!(
                "a provenance or check row for {}, which has no nuclide row",
                display(*orphan)
            )));
        }
        if masses.is_empty() {
            return Err(refusal("the table rows no nuclide"));
        }
        Ok(Self {
            meta,
            sources,
            masses,
            coverage_k,
            digest: hash_bytes(text.as_bytes()),
        })
    }

    /// The atomic mass of nuclide `[mass_number]element`, or `FCHEM-ID-UNKNOWN-ELEMENT` when the table has no row.
    pub fn mass(&self, element: Element, mass_number: u16) -> Result<&NuclideMass> {
        self.masses
            .get(&IsotopeLabel {
                element,
                mass_number,
            })
            .ok_or_else(|| {
                Refusal::new(
                    RefusalCode::UnknownElement,
                    format!(
                        "isotope [{mass_number}]{element} has no row in the pinned nuclide-mass table ({})",
                        self.edition()
                    ),
                    "Use a nuclide the pinned table rows, or extend the table from AME2020 with a provenance and a \
                     check row under OPEN-DATA-13; a standard atomic weight is never substituted for a labelled atom.",
                )
            })
    }

    /// Every rowed nuclide, in element then mass-number order.
    pub fn masses(&self) -> impl Iterator<Item = &NuclideMass> {
        self.masses.values()
    }

    pub fn meta(&self, key: &str) -> Option<&str> {
        self.meta.get(key).map(String::as_str)
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.sources.get(id)
    }

    pub fn edition(&self) -> &str {
        &self.meta["edition"]
    }

    /// The coverage factor `k` of every interval.
    pub fn coverage_k(&self) -> Rational {
        self.coverage_k
    }

    /// BLAKE3 of the table text.
    pub fn digest(&self) -> ContentHash {
        self.digest
    }

    /// The table version (edition) and content hash.
    pub fn stamp(&self) -> TableStamp {
        TableStamp {
            version: self.edition().to_owned(),
            digest: self.digest,
        }
    }
}

/// `[A]X`, the formula grammar's spelling of a label (§13.2).
pub fn display(label: IsotopeLabel) -> String {
    format!("[{}]{}", label.mass_number, label.element)
}

fn element_at(line: usize, z: &str, symbol: &str) -> Result<Element> {
    let number: u8 = z
        .parse()
        .map_err(|_| refusal(&format!("line {line}: atomic number {z:?} is not a number")))?;
    let element = Element::from_atomic_number(number)?;
    if element.symbol() != symbol {
        return Err(refusal(&format!(
            "line {line}: Z={number} is {}, not {symbol:?}",
            element.symbol()
        )));
    }
    Ok(element)
}

fn mass_number(line: usize, text: &str, element: Element) -> Result<u16> {
    text.parse::<u16>()
        .ok()
        .filter(|a| *a >= u16::from(element.atomic_number()))
        .ok_or_else(|| {
            refusal(&format!(
                "line {line}: mass number {text:?} for {element} (a positive integer, at least Z)"
            ))
        })
}

fn label_of(line: usize, symbol: &str, a: &str) -> Result<IsotopeLabel> {
    let element = Element::parse(symbol)
        .map_err(|_| refusal(&format!("line {line}: unknown symbol {symbol:?}")))?;
    Ok(IsotopeLabel {
        element,
        mass_number: mass_number(line, a, element)?,
    })
}

/// A finite decimal with digits on both sides of the point; positive, or non-negative when `zero_ok`.
fn decimal(text: &str, zero_ok: bool) -> Option<Rational> {
    let (whole, fraction) = text.split_once('.')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return None;
    }
    text.parse()
        .ok()
        .filter(|r: &Rational| !r.is_negative() && (zero_ok || !r.is_zero()))
}

/// A table that fails a structural check is refused whole: none of its nuclides is available.
fn refusal(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::UnknownElement,
        format!("nuclide-mass table refused: {reason}"),
        "Restore the pinned table (crates/fchem-elements/data/nuclide-masses-ame2020.tsv) or re-pin a corrected, \
         re-checked table.",
    )
}

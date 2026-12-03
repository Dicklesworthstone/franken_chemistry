//! The pinned atomic-weight pack (BD-032.01, BD-032.02; plan §13.1, OPEN-DATA-13).
//!
//! `data/ciaaw-2024.tsv` holds the CIAAW standard atomic weights as printed, one provenance row per weighted element,
//! the isotope mass numbers CIAAW lists, and the CODATA 2022 molar mass constant. The loader keeps published
//! intervals as intervals: `[a, b]` is the closed interval and `v(u)` is `[v - u, v + u]` with `u` in the last printed
//! digits. It never substitutes a conventional single value. A pack that fails any check is refused whole: a missing
//! provenance row, a duplicate or unknown element, a malformed value, or a digest that differs from the pinned one.
//!
//! What a loaded table does NOT establish: that a sample is a normal material, its purity or its isotopic
//! composition (§13.1, G-ID-92). The licence tier is not decided here (§33, BD-052).

use crate::{Element, Rational, RationalInterval, Refusal, RefusalCode, Result};
use fs_blake3::{ContentHash, hash_bytes};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// The pinned pack, compiled into the crate so no runtime path or locale can change it.
pub const PACK_TEXT: &str = include_str!("../data/ciaaw-2024.tsv");
/// The pack file's name under `crates/fchem-elements/data/`.
pub const PACK_FILE: &str = "ciaaw-2024.tsv";
/// BLAKE3 of the pack file, pinned when the pack was transcribed (b3sum, 2026-11-30). [`AtomicWeightTable::pinned`]
/// recomputes it and refuses a mismatch.
///
/// Re-pinned 2026-12-02 (BD-551.01) after the applicability predicate's four meta keys and its source row were added;
/// no weight, isotope, provenance or constant row changed.
pub const PACK_BLAKE3_HEX: &str =
    "b5852eded9755af6466f137101421d1526134eada14a194f8402db9f45a39100";
/// The pack schema this loader reads.
pub const PACK_SCHEMA: &str = "fchem.atomic-weight-pack.v1";

/// How the source printed a standard atomic weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightForm {
    /// `[a, b]`: an interval for normal materials.
    Interval,
    /// `v(u)`: a value with its uncertainty in the last digits, kept as `[v - u, v + u]`.
    ValueWithUncertainty {
        value: Rational,
        uncertainty: Rational,
    },
}

/// Where a row came from: a source record and a locator inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub source_id: String,
    pub locator: String,
}

/// A source record of the pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub url: String,
    pub retrieved: String,
}

/// One element's standard atomic weight, with its exact interval and its provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandardAtomicWeight {
    pub element: Element,
    /// Exact closed interval of the dimensionless standard atomic weight.
    pub interval: RationalInterval,
    pub form: WeightForm,
    /// The value as the source printed it (thin spaces removed).
    pub printed: String,
    /// CIAAW footnote letters, or `-`.
    pub footnotes: String,
    pub provenance: Provenance,
}

/// Whether CIAAW lists an isotope as part of natural isotopic composition or, for an element without a standard
/// atomic weight, as its longest-lived isotope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsotopeListing {
    Natural,
    LongestLived,
}

/// An isotope label the pack lists, e.g. `[2]H`. A label states a nuclide identity, never a mass (BD-551).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IsotopeLabel {
    pub element: Element,
    pub mass_number: u16,
}

/// The enumerated applicability predicates a pack can carry (BD-551.01 [U] default: one kind, plus the source's
/// wording hashed with the pack).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Applicability {
    /// Normal terrestrial material as CIAAW defines "normal material" (§13.1).
    NormalTerrestrial,
}

impl Applicability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NormalTerrestrial => "NormalTerrestrial",
        }
    }

    /// The kind a pack's `predicate` meta value names, or `None`.
    pub fn parse(text: &str) -> Option<Self> {
        (text == "NormalTerrestrial").then_some(Self::NormalTerrestrial)
    }
}

/// The pack's applicability predicate (INV-ID-92): the enumerated kind, the source's definition quoted, and where it
/// is quoted from. A standard atomic weight, and so every molar mass over one, holds only for material inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicabilityPredicate {
    pub kind: Applicability,
    /// The source's wording, verbatim with runs of whitespace collapsed to one space.
    pub text: String,
    pub provenance: Provenance,
}

/// A pinned table's version and canonical content hash (BLAKE3 of the pack text).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableStamp {
    pub version: String,
    pub digest: ContentHash,
}

impl TableStamp {
    /// `version@<hex64>`.
    pub fn display(&self) -> String {
        format!("{}@{}", self.version, self.digest.to_hex())
    }
}

/// What every molar mass over the pack is conditional on (INV-ID-92; BD-551.01): the table version, its content hash
/// and its applicability predicate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackMetadata {
    pub table: TableStamp,
    pub predicate: ApplicabilityPredicate,
}

/// The CODATA molar mass constant `M_u` in g/mol, as an exact interval `value ± k·u` with the pack's coverage `k`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MolarMassConstant {
    pub value: Rational,
    pub standard_uncertainty: Rational,
    pub coverage_k: Rational,
    pub interval_g_per_mol: RationalInterval,
}

/// The loaded pack.
#[derive(Clone, Debug)]
pub struct AtomicWeightTable {
    meta: BTreeMap<String, String>,
    sources: BTreeMap<String, Source>,
    weights: BTreeMap<Element, StandardAtomicWeight>,
    absent: BTreeSet<Element>,
    isotopes: BTreeMap<Element, (Vec<u16>, IsotopeListing)>,
    molar_mass_constant: MolarMassConstant,
    predicate: ApplicabilityPredicate,
    digest: ContentHash,
}

static PINNED: OnceLock<Result<AtomicWeightTable>> = OnceLock::new();

impl AtomicWeightTable {
    /// The pinned pack, parsed once and digest-checked against [`PACK_BLAKE3_HEX`].
    pub fn pinned() -> Result<&'static Self> {
        PINNED
            .get_or_init(|| Self::parse_with_digest(PACK_TEXT, PACK_BLAKE3_HEX))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Parse a pack text and refuse it unless its BLAKE3 digest is `expected_hex`. A pin that is not 64 lowercase hex
    /// digits is a pack without a hash and refuses before the text is read (BD-551.01).
    pub fn parse_with_digest(text: &str, expected_hex: &str) -> Result<Self> {
        if !is_digest_hex(expected_hex) {
            return Err(pack_refusal(&format!(
                "the pack has no pinned content hash ({expected_hex:?} is not 64 lowercase hex digits)"
            )));
        }
        let table = Self::parse(text)?;
        let digest = table.digest.to_hex();
        if digest != expected_hex {
            return Err(pack_refusal(&format!(
                "pack digest {digest} differs from the pinned {expected_hex}"
            )));
        }
        Ok(table)
    }

    /// Parse a pack text. Every check below refuses the whole pack; nothing partial is returned.
    pub fn parse(text: &str) -> Result<Self> {
        let mut meta = BTreeMap::new();
        let mut sources = BTreeMap::new();
        let mut weight_rows: Vec<(usize, Element, String, String)> = Vec::new();
        let mut absent = BTreeSet::new();
        let mut provenance: BTreeMap<Element, Provenance> = BTreeMap::new();
        let mut isotopes = BTreeMap::new();
        let mut constant: Option<(String, String, String, String)> = None;
        let mut cited_sources: Vec<(usize, String)> = Vec::new();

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
                    Err(pack_refusal(&format!(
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
                        return Err(pack_refusal(&format!(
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
                        return Err(pack_refusal(&format!(
                            "line {number}: duplicate source {}",
                            fields[1]
                        )));
                    }
                }
                "weight" => {
                    expect(5)?;
                    let element = element_at(number, fields[1], fields[2])?;
                    weight_rows.push((number, element, fields[3].to_owned(), fields[4].to_owned()));
                }
                "absent" => {
                    expect(4)?;
                    let element = element_at(number, fields[1], fields[2])?;
                    cited_sources.push((number, fields[3].to_owned()));
                    if !absent.insert(element) {
                        return Err(pack_refusal(&format!(
                            "line {number}: duplicate absent row for {element}"
                        )));
                    }
                }
                "provenance" => {
                    expect(4)?;
                    let element = Element::parse(fields[1]).map_err(|_| {
                        pack_refusal(&format!(
                            "line {number}: provenance for unknown symbol {:?}",
                            fields[1]
                        ))
                    })?;
                    let row = Provenance {
                        source_id: fields[2].to_owned(),
                        locator: fields[3].to_owned(),
                    };
                    if provenance.insert(element, row).is_some() {
                        return Err(pack_refusal(&format!(
                            "line {number}: duplicate provenance row for {element}"
                        )));
                    }
                }
                "isotopes" => {
                    expect(6)?;
                    let element = element_at(number, fields[1], fields[2])?;
                    let mass_numbers = parse_mass_numbers(number, fields[3])?;
                    cited_sources.push((number, fields[5].to_owned()));
                    let listing = match fields[4] {
                        "natural" => IsotopeListing::Natural,
                        "longest-lived" => IsotopeListing::LongestLived,
                        other => {
                            return Err(pack_refusal(&format!(
                                "line {number}: unknown isotope listing {other:?}"
                            )));
                        }
                    };
                    if isotopes.insert(element, (mass_numbers, listing)).is_some() {
                        return Err(pack_refusal(&format!(
                            "line {number}: duplicate isotope row for {element}"
                        )));
                    }
                }
                "constant" => {
                    expect(6)?;
                    if fields[1] != "M_u" || constant.is_some() {
                        return Err(pack_refusal(&format!(
                            "line {number}: the only constant record is a single M_u"
                        )));
                    }
                    constant = Some((
                        fields[2].to_owned(),
                        fields[3].to_owned(),
                        fields[4].to_owned(),
                        fields[5].to_owned(),
                    ));
                }
                other => {
                    return Err(pack_refusal(&format!(
                        "line {number}: unknown record type {other:?}"
                    )));
                }
            }
        }

        if let Some((number, id)) = cited_sources
            .iter()
            .find(|(_, id)| !sources.contains_key(id))
        {
            return Err(pack_refusal(&format!(
                "line {number}: unknown source {id:?}"
            )));
        }
        if meta.get("schema").map(String::as_str) != Some(PACK_SCHEMA) {
            return Err(pack_refusal(&format!(
                "the pack does not declare schema {PACK_SCHEMA}"
            )));
        }
        for key in [
            "edition",
            "applicability",
            "predicate",
            "predicate_text",
            "predicate_source",
            "predicate_locator",
            "source_tier",
            "licence_tier",
            "m_u_coverage_k",
            "transcribed_by",
            "checked_by",
        ] {
            if !meta.contains_key(key) {
                return Err(pack_refusal(&format!("the pack metadata lacks {key:?}")));
            }
        }

        let mut weights = BTreeMap::new();
        for (number, element, printed, footnotes) in weight_rows {
            if absent.contains(&element) {
                return Err(pack_refusal(&format!(
                    "line {number}: {element} has both a weight row and an absent row"
                )));
            }
            // OPEN-DATA-13 default: an element without a provenance row refuses.
            let row = provenance.remove(&element).ok_or_else(|| {
                Refusal::new(
                    RefusalCode::UnknownElement,
                    format!(
                        "{element} has no provenance row in the atomic-weight pack (OPEN-DATA-13); the pack is refused"
                    ),
                    "Add the element's provenance row (source id and locator) from the pinned source, then re-pin the digest.",
                )
            })?;
            if !sources.contains_key(&row.source_id) {
                return Err(pack_refusal(&format!(
                    "{element}'s provenance names unknown source {:?}",
                    row.source_id
                )));
            }
            let (interval, form) = parse_weight(number, &printed)?;
            let weight = StandardAtomicWeight {
                element,
                interval,
                form,
                printed,
                footnotes,
                provenance: row,
            };
            if weights.insert(element, weight).is_some() {
                return Err(pack_refusal(&format!(
                    "line {number}: duplicate weight row for {element}"
                )));
            }
        }
        if let Some(orphan) = provenance.keys().next() {
            return Err(pack_refusal(&format!(
                "provenance row for {orphan}, which has no weight row"
            )));
        }
        for number in 1..=118u8 {
            let element = Element::from_atomic_number(number)?;
            if !weights.contains_key(&element) && !absent.contains(&element) {
                return Err(pack_refusal(&format!(
                    "{element} has neither a weight row nor an absent row"
                )));
            }
        }

        let (unit, value, uncertainty, source) =
            constant.ok_or_else(|| pack_refusal("the pack has no M_u constant record"))?;
        if !sources.contains_key(&source) {
            return Err(pack_refusal(&format!(
                "M_u names unknown source {source:?}"
            )));
        }
        let coverage_k: Rational = meta["m_u_coverage_k"].parse()?;
        let molar_mass_constant = molar_mass_constant(&unit, &value, &uncertainty, coverage_k)?;
        let predicate = applicability_predicate(&meta, &sources)?;

        Ok(Self {
            meta,
            sources,
            weights,
            absent,
            isotopes,
            molar_mass_constant,
            predicate,
            digest: hash_bytes(text.as_bytes()),
        })
    }

    /// The standard atomic weight of `element`, or `FCHEM-ID-UNKNOWN-ELEMENT` when the pack has none.
    pub fn standard_atomic_weight(&self, element: Element) -> Result<&StandardAtomicWeight> {
        self.weights.get(&element).ok_or_else(|| {
            Refusal::new(
                RefusalCode::UnknownElement,
                format!(
                    "{element} has no standard atomic weight in the pinned pack ({})",
                    self.edition()
                ),
                "Supply a formula over elements with a standard atomic weight, or an isotope-resolved mass claim under BD-551.",
            )
        })
    }

    /// Validate an isotope label against the pack's listed mass numbers.
    pub fn isotope(&self, element: Element, mass_number: u16) -> Result<IsotopeLabel> {
        let listed = self
            .isotopes
            .get(&element)
            .is_some_and(|(numbers, _)| numbers.binary_search(&mass_number).is_ok());
        if listed {
            Ok(IsotopeLabel {
                element,
                mass_number,
            })
        } else {
            Err(Refusal::new(
                RefusalCode::UnknownElement,
                format!("isotope [{mass_number}]{element} is not listed in the pinned pack"),
                "Use an isotope label the pinned CIAAW isotope list contains, or extend the pinned pack under OPEN-DATA-13.",
            ))
        }
    }

    /// The mass numbers listed for `element` and how CIAAW lists them.
    pub fn isotopes(&self, element: Element) -> Option<(&[u16], IsotopeListing)> {
        self.isotopes
            .get(&element)
            .map(|(numbers, listing)| (numbers.as_slice(), *listing))
    }

    pub fn weights(&self) -> impl Iterator<Item = &StandardAtomicWeight> {
        self.weights.values()
    }

    /// Elements the source prints with no standard atomic weight.
    pub fn absent(&self) -> impl Iterator<Item = Element> + '_ {
        self.absent.iter().copied()
    }

    pub fn molar_mass_constant(&self) -> MolarMassConstant {
        self.molar_mass_constant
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

    /// The atomic-weight source tier recorded in the pack metadata (OPEN-DATA-13).
    pub fn source_tier(&self) -> &str {
        &self.meta["source_tier"]
    }

    /// The licence tier as recorded; it stays unassigned until the Stockroom decision (§33, BD-052).
    pub fn licence_tier(&self) -> &str {
        &self.meta["licence_tier"]
    }

    /// The normal-material applicability predicate the table carries (§13.1).
    pub fn applicability(&self) -> &str {
        &self.meta["applicability"]
    }

    /// BLAKE3 of the pack text.
    pub fn digest(&self) -> ContentHash {
        self.digest
    }

    /// The applicability predicate the pack carries (INV-ID-92): kind, the source's wording and its locator.
    pub fn predicate(&self) -> &ApplicabilityPredicate {
        &self.predicate
    }

    /// The table version (edition) and content hash.
    pub fn stamp(&self) -> TableStamp {
        TableStamp {
            version: self.edition().to_owned(),
            digest: self.digest,
        }
    }

    /// Version, hash and predicate together: what every molar mass over this pack is conditional on (BD-551.01).
    pub fn metadata(&self) -> PackMetadata {
        PackMetadata {
            table: self.stamp(),
            predicate: self.predicate.clone(),
        }
    }
}

/// Whether `text` is a BLAKE3 pin: 64 lowercase hex digits.
pub(crate) fn is_digest_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The predicate's four meta keys, each present (checked by the caller), the kind known and the source listed.
fn applicability_predicate(
    meta: &BTreeMap<String, String>,
    sources: &BTreeMap<String, Source>,
) -> Result<ApplicabilityPredicate> {
    let kind = Applicability::parse(&meta["predicate"]).ok_or_else(|| {
        pack_refusal(&format!(
            "unknown applicability predicate {:?}",
            meta["predicate"]
        ))
    })?;
    let source_id = meta["predicate_source"].clone();
    if !sources.contains_key(&source_id) {
        return Err(pack_refusal(&format!(
            "the applicability predicate names unknown source {source_id:?}"
        )));
    }
    Ok(ApplicabilityPredicate {
        kind,
        text: meta["predicate_text"].clone(),
        provenance: Provenance {
            source_id,
            locator: meta["predicate_locator"].clone(),
        },
    })
}

fn element_at(line: usize, z: &str, symbol: &str) -> Result<Element> {
    let number: u8 = z
        .parse()
        .map_err(|_| pack_refusal(&format!("line {line}: atomic number {z:?} is not a number")))?;
    let element = Element::from_atomic_number(number)?;
    if element.symbol() != symbol {
        return Err(pack_refusal(&format!(
            "line {line}: Z={number} is {}, not {symbol:?}",
            element.symbol()
        )));
    }
    Ok(element)
}

fn parse_mass_numbers(line: usize, text: &str) -> Result<Vec<u16>> {
    let mut numbers = Vec::new();
    for part in text.split(',') {
        let number: u16 = part
            .parse()
            .ok()
            .filter(|n| *n > 0)
            .ok_or_else(|| pack_refusal(&format!("line {line}: mass number {part:?}")))?;
        if numbers.last().is_some_and(|last| *last >= number) {
            return Err(pack_refusal(&format!(
                "line {line}: mass numbers must be strictly ascending"
            )));
        }
        numbers.push(number);
    }
    Ok(numbers)
}

/// `[a, b]` or `v(u)`, exact decimals only.
fn parse_weight(line: usize, printed: &str) -> Result<(RationalInterval, WeightForm)> {
    let bad = || pack_refusal(&format!("line {line}: standard atomic weight {printed:?}"));
    if let Some(inner) = printed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let (lo, hi) = inner.split_once(", ").ok_or_else(bad)?;
        let lo = decimal(lo).ok_or_else(bad)?;
        let hi = decimal(hi).ok_or_else(bad)?;
        if lo >= hi {
            return Err(bad());
        }
        return Ok((RationalInterval::new(lo, hi)?, WeightForm::Interval));
    }
    let (value_text, rest) = printed.split_once('(').ok_or_else(bad)?;
    let digits = rest.strip_suffix(')').ok_or_else(bad)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.starts_with('0') {
        return Err(bad());
    }
    let value = decimal(value_text).ok_or_else(bad)?;
    let places = value_text
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let scale = 10_i128
        .checked_pow(u32::try_from(places).map_err(|_| bad())?)
        .ok_or_else(bad)?;
    let uncertainty = Rational::new(digits.parse::<i128>().map_err(|_| bad())?, scale)?;
    let interval = RationalInterval::new(
        value.checked_sub(uncertainty)?,
        value.checked_add(uncertainty)?,
    )?;
    Ok((
        interval,
        WeightForm::ValueWithUncertainty { value, uncertainty },
    ))
}

/// A positive finite decimal with digits on both sides of the point.
fn decimal(text: &str) -> Option<Rational> {
    let (whole, fraction) = text.split_once('.')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return None;
    }
    text.parse()
        .ok()
        .filter(|r: &Rational| !r.is_negative() && !r.is_zero())
}

fn molar_mass_constant(
    unit: &str,
    value: &str,
    uncertainty: &str,
    coverage_k: Rational,
) -> Result<MolarMassConstant> {
    let bad = |why: &str| pack_refusal(&format!("M_u constant: {why}"));
    if unit != "g/mol" {
        return Err(bad("the pack stores M_u in g/mol"));
    }
    let value = decimal(value).ok_or_else(|| bad("value is not a positive decimal"))?;
    let standard_uncertainty =
        decimal(uncertainty).ok_or_else(|| bad("uncertainty is not a positive decimal"))?;
    if coverage_k.is_negative() || coverage_k.is_zero() {
        return Err(bad("coverage factor must be positive"));
    }
    // M_u is 1 g/mol to about 1e-9 since the 2019 SI; a value outside [0.999, 1.001] g/mol is a mislabelled unit
    // (a g/mol vs kg/mol slip on the data path, CG3-04), not a physical constant.
    let window = RationalInterval::new(Rational::new(999, 1000)?, Rational::new(1001, 1000)?)?;
    if !window.contains(value) {
        return Err(bad(
            "value is not within [0.999, 1.001] g/mol; check for a g/mol vs kg/mol mislabel",
        ));
    }
    let half_width = standard_uncertainty.checked_mul(coverage_k)?;
    Ok(MolarMassConstant {
        value,
        standard_uncertainty,
        coverage_k,
        interval_g_per_mol: RationalInterval::new(
            value.checked_sub(half_width)?,
            value.checked_add(half_width)?,
        )?,
    })
}

/// A pack that fails a structural check is refused whole: none of its elements is available.
fn pack_refusal(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::UnknownElement,
        format!("atomic-weight pack refused: {reason}"),
        "Restore the pinned pack file (crates/fchem-elements/data/ciaaw-2024.tsv) or re-pin a corrected, re-checked pack.",
    )
}

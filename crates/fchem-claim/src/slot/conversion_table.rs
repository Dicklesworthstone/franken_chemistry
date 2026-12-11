//! The §12.3 registered slot-semantics conversion table, loaded as data at start (BD-350.02; INV-RUNG-50).
//!
//! These ten rows are the only routes by which a provider's [`SlotSemantics`] may differ from a target slot's
//! [`SlotSemantics`]. Every row is a [`ConversionLaw`] with explicit constitutive assumptions, its own discrepancy,
//! mandatory declarations (`must_declare`) and refusal conditions — never a unit change.
//!
//! No [`ConversionLaw`] can be written in code: its fields are private and [`SlotConversionTable::load_str`] is its
//! only producer, so a struct literal fails to compile (`E0451`):
//!
//! ```compile_fail,E0451
//! use fchem_claim::slot::{ConversionLaw, ConversionLawId};
//! let forged = ConversionLaw {
//!     id: ConversionLawId::ShearToYoungElastic,
//!     from: todo!(),
//!     to: todo!(),
//!     bidirectional: false,
//!     law: String::new(),
//!     assumptions: Vec::new(),
//!     discrepancy: todo!(),
//!     must_declare: Vec::new(),
//!     refusal_conditions: Vec::new(),
//!     refusal_codes: Vec::new(),
//!     reservoirs: Vec::new(),
//! };
//! ```

use super::data::{self, Table, Value};
use super::semantics::{
    Contribution, DiffusionKind, Measure, ResponseLimit, SlotSemantics, VolumeBasis,
};
use crate::refusal::{Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::OnceLock;

/// Schema line of [`CONVERSIONS_PATH`].
pub const CONVERSIONS_SCHEMA: &str = "fchem.slot-conversions.v1";
/// Checked-in conversion table, relative to the workspace root.
pub const CONVERSIONS_PATH: &str = "crates/fchem-claim/data/slot_conversions.toml";
/// Checked-in conversion table bytes, compiled into the crate.
pub const CONVERSIONS_TEXT: &str = include_str!("../../data/slot_conversions.toml");
const DIGEST_DOMAIN: &str = "org.franken-chemistry.slot-conversion-table.v1";

/// The six §12.3 reservoirs that the `inventory-to-source-flux` row must declare (§39.2; R6X review, S10).
pub const REQUIRED_SOURCE_RESERVOIRS: [&str; 6] = [
    "bulk",
    "surface",
    "wipe",
    "counterface",
    "vapour",
    "external",
];

text_enum!(
    /// The ten §12.3 registered conversion rows.
    ConversionLawId {
        ShearToYoungElastic => "shear-to-young-elastic",
        ViscoelasticShearBulkToYoung => "viscoelastic-shear-bulk-to-young",
        PlateauToEquilibrium => "plateau-to-equilibrium",
        VolumeBasisDensityEnergy => "volume-basis-density-energy",
        VolumeBasisStress => "volume-basis-stress",
        VolumeBasisTangentModulus => "volume-basis-tangent-modulus",
        SelfToFickDilute => "self-to-fick-dilute",
        SelfToFickFiniteLoading => "self-to-fick-finite-loading",
        FluxFrameChange => "flux-frame-change",
        InventoryToSourceFlux => "inventory-to-source-flux",
    }
);

impl fmt::Display for ConversionLawId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Discrepancy carried by a registered §12.3 conversion law.
#[derive(Clone, Debug, PartialEq)]
pub enum ConversionDiscrepancy {
    /// Exact algebraic or kinematic identity under its declared constitutive assumptions (e.g. `E = 2G(1 + ν)`).
    ZeroExactIdentity,
    /// Discrepancy is `+∞` until fitted on `(rung, measured)` pairs (§12.3).
    UnfittedInfinite,
    /// Fitted discrepancy on declared calibration pairs; `value` is finite and `>= 0.0`, `basis` non-blank.
    Fitted { value: f64, basis: String },
}

impl ConversionDiscrepancy {
    /// Validate invariants on public fields (rejects `NaN`, negative, infinite `Fitted.value`, or blank `basis`).
    pub fn validate(&self) -> Result<()> {
        if let Self::Fitted { value, basis } = self {
            if !value.is_finite() || *value < 0.0 {
                return Err(Refusal::malformed(
                    "fitted conversion discrepancy must be finite and non-negative",
                ));
            }
            if basis.trim().is_empty() {
                return Err(Refusal::malformed(
                    "fitted conversion discrepancy requires a non-blank basis",
                ));
            }
        }
        Ok(())
    }

    /// Numeric discrepancy value (`0.0` for exact identity, `+∞` when unfitted, or the fitted value).
    pub const fn as_f64(&self) -> f64 {
        match self {
            Self::ZeroExactIdentity => 0.0,
            Self::UnfittedInfinite => f64::INFINITY,
            Self::Fitted { value, .. } => *value,
        }
    }

    /// Canonical TOML spelling.
    pub fn to_text(&self) -> String {
        match self {
            Self::ZeroExactIdentity => "zero-exact-identity".to_owned(),
            Self::UnfittedInfinite => "unfitted-infinite".to_owned(),
            Self::Fitted { value, basis } => {
                let v = if *value == 0.0 { 0.0 } else { *value };
                format!("fitted({v},{basis})")
            }
        }
    }

    /// Parse canonical TOML discrepancy spelling.
    pub fn parse_text(text: &str) -> Result<Self> {
        match text {
            "zero-exact-identity" => Ok(Self::ZeroExactIdentity),
            "unfitted-infinite" => Ok(Self::UnfittedInfinite),
            other => {
                let inner = other
                    .strip_prefix("fitted(")
                    .and_then(|s| s.strip_suffix(')'))
                    .ok_or_else(|| {
                        Refusal::malformed(&format!(
                            "conversion discrepancy {other:?} is not zero-exact-identity, unfitted-infinite, or fitted(v,basis)"
                        ))
                    })?;
                let (v_str, basis) = inner.split_once(',').ok_or_else(|| {
                    Refusal::malformed(&format!(
                        "fitted conversion discrepancy {other:?} missing ',' separator"
                    ))
                })?;
                let value: f64 = v_str.parse().map_err(|_| {
                    Refusal::malformed(&format!(
                        "fitted conversion discrepancy value {v_str:?} is not a number"
                    ))
                })?;
                let disc = Self::Fitted {
                    value: if value == 0.0 { 0.0 } else { value },
                    basis: basis.to_owned(),
                };
                disc.validate()?;
                Ok(disc)
            }
        }
    }
}

/// Canonical validated semantics pattern for a conversion row endpoint in `slot_conversions.toml`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemanticsPattern(String);

const KNOWN_PATTERNS: &[&str] = &[
    "mechanical(measure=shear,limit=equilibrium)",
    "mechanical(measure=young,limit=equilibrium)",
    "mechanical(measure=shear,limit=at-frequency)",
    "mechanical(measure=young,limit=at-frequency)",
    "mechanical(measure=shear,limit=plateau)",
    "mechanical(measure=shear,limit=equilibrium,contribution=permanent)",
    "scalar(basis=reference)",
    "scalar(basis=current)",
    "mechanical(volume_basis=reference)",
    "mechanical(volume_basis=current)",
    "mechanical(volume_basis=reference,prestate=declared)",
    "mechanical(volume_basis=current,prestate=declared)",
    "diffusion(kind=self-tracer)",
    "diffusion(kind=fick-mutual)",
    "diffusion(frame=any)",
    "source",
];

impl SemanticsPattern {
    /// Parse a validated semantics endpoint pattern; unknown patterns refuse to load.
    pub fn parse(text: &str) -> Result<Self> {
        if KNOWN_PATTERNS.contains(&text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Refusal::new(
                RefusalCode::SlotSemantics,
                format!("conversion table names unknown semantics pattern {text:?}"),
                "Use one of the §12.3 slot-semantics patterns declared in crates/fchem-claim/data/slot_conversions.toml.",
            ))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One registered §12.3 conversion row. Built only by [`SlotConversionTable::load_str`].
#[derive(Clone, Debug, PartialEq)]
pub struct ConversionLaw {
    id: ConversionLawId,
    from: SemanticsPattern,
    to: SemanticsPattern,
    bidirectional: bool,
    law: String,
    assumptions: Vec<String>,
    discrepancy: ConversionDiscrepancy,
    must_declare: Vec<String>,
    refusal_conditions: Vec<String>,
    refusal_codes: Vec<RefusalCode>,
    reservoirs: Vec<String>,
}

impl ConversionLaw {
    pub const fn id(&self) -> ConversionLawId {
        self.id
    }

    pub fn from_pattern(&self) -> &SemanticsPattern {
        &self.from
    }

    pub fn to_pattern(&self) -> &SemanticsPattern {
        &self.to
    }

    pub const fn bidirectional(&self) -> bool {
        self.bidirectional
    }

    pub fn law(&self) -> &str {
        &self.law
    }

    pub fn assumptions(&self) -> &[String] {
        &self.assumptions
    }

    pub fn discrepancy(&self) -> &ConversionDiscrepancy {
        &self.discrepancy
    }

    pub fn must_declare(&self) -> &[String] {
        &self.must_declare
    }

    pub fn refusal_conditions(&self) -> &[String] {
        &self.refusal_conditions
    }

    pub fn refusal_codes(&self) -> &[RefusalCode] {
        &self.refusal_codes
    }

    pub fn reservoirs(&self) -> &[String] {
        &self.reservoirs
    }

    /// True iff this registered conversion row applies to transforming `from` semantics into `to` semantics.
    pub fn matches_pair(&self, from: &SlotSemantics, to: &SlotSemantics) -> bool {
        if from == to {
            return false;
        }
        match self.id {
            ConversionLawId::ShearToYoungElastic => {
                let (SlotSemantics::Mechanical(f), SlotSemantics::Mechanical(t)) = (from, to)
                else {
                    return false;
                };
                f.measure == Measure::Shear
                    && t.measure == Measure::Young
                    && f.limit == ResponseLimit::Equilibrium
                    && t.limit == ResponseLimit::Equilibrium
                    && f.prestate.is_none()
                    && t.prestate.is_none()
                    && f.volume_basis == t.volume_basis
                    && f.contribution == t.contribution
            }
            ConversionLawId::ViscoelasticShearBulkToYoung => {
                let (SlotSemantics::Mechanical(f), SlotSemantics::Mechanical(t)) = (from, to)
                else {
                    return false;
                };
                f.measure == Measure::Shear
                    && t.measure == Measure::Young
                    && matches!(f.limit, ResponseLimit::AtFrequency { .. })
                    && f.limit == t.limit
                    && f.prestate.is_none()
                    && t.prestate.is_none()
                    && f.volume_basis == t.volume_basis
                    && f.contribution == t.contribution
            }
            ConversionLawId::PlateauToEquilibrium => {
                let (SlotSemantics::Mechanical(f), SlotSemantics::Mechanical(t)) = (from, to)
                else {
                    return false;
                };
                f.measure == Measure::Shear
                    && t.measure == Measure::Shear
                    && matches!(f.limit, ResponseLimit::Plateau { .. })
                    && t.limit == ResponseLimit::Equilibrium
                    && t.contribution == Contribution::Permanent
                    && f.prestate.is_none()
                    && t.prestate.is_none()
                    && f.mode == t.mode
                    && f.volume_basis == t.volume_basis
            }
            ConversionLawId::VolumeBasisDensityEnergy => {
                // Densities/energy densities are Scalar; explicit VolumeRatio conversion is invoked by id.
                false
            }
            ConversionLawId::VolumeBasisStress => {
                let (SlotSemantics::Mechanical(f), SlotSemantics::Mechanical(t)) = (from, to)
                else {
                    return false;
                };
                f.volume_basis != t.volume_basis
                    && f.prestate.is_none()
                    && t.prestate.is_none()
                    && f.measure == t.measure
                    && f.mode == t.mode
                    && f.limit == t.limit
                    && f.contribution == t.contribution
            }
            ConversionLawId::VolumeBasisTangentModulus => {
                let (SlotSemantics::Mechanical(f), SlotSemantics::Mechanical(t)) = (from, to)
                else {
                    return false;
                };
                f.volume_basis == VolumeBasis::Reference
                    && t.volume_basis == VolumeBasis::Current
                    && (f.prestate.is_some() || t.prestate.is_some())
                    && f.measure == t.measure
                    && f.mode == t.mode
                    && f.limit == t.limit
                    && f.contribution == t.contribution
            }
            ConversionLawId::SelfToFickDilute | ConversionLawId::SelfToFickFiniteLoading => {
                let (SlotSemantics::Diffusion(f), SlotSemantics::Diffusion(t)) = (from, to) else {
                    return false;
                };
                f.kind() == DiffusionKind::SelfTracer
                    && t.kind() == DiffusionKind::FickMutual
                    && f.frame() == t.frame()
                    && f.basis() == t.basis()
                    && f.dependence() == t.dependence()
            }
            ConversionLawId::FluxFrameChange => {
                let (SlotSemantics::Diffusion(f), SlotSemantics::Diffusion(t)) = (from, to) else {
                    return false;
                };
                f.frame() != t.frame()
                    && f.kind() == t.kind()
                    && f.basis() == t.basis()
                    && f.dependence() == t.dependence()
            }
            ConversionLawId::InventoryToSourceFlux => {
                let (SlotSemantics::Source(f), SlotSemantics::Source(t)) = (from, to) else {
                    return false;
                };
                f.inventory == t.inventory
            }
        }
    }
}

/// The loaded §12.3 conversion table with its order-independent canonical text and BLAKE3 digest.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotConversionTable {
    laws: BTreeMap<ConversionLawId, ConversionLaw>,
    canonical: String,
    digest: [u8; 32],
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

struct TableFields<'a> {
    table: &'a Table,
    seen: BTreeSet<&'static str>,
}

impl<'a> TableFields<'a> {
    fn new(table: &'a Table) -> Self {
        Self {
            table,
            seen: BTreeSet::new(),
        }
    }

    fn get(&mut self, key: &'static str) -> Option<&'a Value> {
        self.seen.insert(key);
        self.table.get(key)
    }

    fn string(&mut self, key: &'static str) -> Result<&'a str> {
        match self.get(key) {
            Some(Value::Str(s)) => Ok(s),
            Some(_) => Err(Refusal::malformed(&format!("{key} must be a string"))),
            None => Err(Refusal::malformed(&format!("missing {key}"))),
        }
    }

    fn bool(&mut self, key: &'static str) -> Result<bool> {
        match self.get(key) {
            Some(Value::Bool(b)) => Ok(*b),
            Some(_) => Err(Refusal::malformed(&format!("{key} must be true or false"))),
            None => Err(Refusal::malformed(&format!("missing {key}"))),
        }
    }

    fn list(&mut self, key: &'static str) -> Result<&'a [String]> {
        match self.get(key) {
            Some(Value::List(items)) => Ok(items),
            Some(_) => Err(Refusal::malformed(&format!(
                "{key} must be an array of strings"
            ))),
            None => Err(Refusal::malformed(&format!("missing {key}"))),
        }
    }

    fn finish(self) -> Result<()> {
        match self
            .table
            .entries
            .iter()
            .find(|(k, _)| !self.seen.contains(k.as_str()))
        {
            Some((k, _)) => Err(Refusal::malformed(&format!("unknown key {k:?}"))),
            None => Ok(()),
        }
    }
}

fn non_empty_list(items: &[String], key: &str, id: ConversionLawId) -> Result<Vec<String>> {
    if items.is_empty() {
        return Err(Refusal::malformed(&format!(
            "conversion {id}: {key} must be non-empty"
        )));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if blank(item) {
            return Err(Refusal::malformed(&format!(
                "conversion {id}: {key} contains a blank item"
            )));
        }
        out.push(item.clone());
    }
    Ok(out)
}

fn parse_row(table: &Table) -> Result<ConversionLaw> {
    let mut f = TableFields::new(table);
    let id_str = f.string("id")?;
    let id = ConversionLawId::parse(id_str).ok_or_else(|| {
        Refusal::malformed(&format!("unknown §12.3 conversion row id {id_str:?}"))
    })?;
    let from = SemanticsPattern::parse(f.string("from")?)?;
    let to = SemanticsPattern::parse(f.string("to")?)?;
    let bidirectional = f.bool("bidirectional")?;
    let law = f.string("law")?.to_owned();
    if blank(&law) {
        return Err(Refusal::malformed(&format!(
            "conversion {id}: law description must be non-blank"
        )));
    }
    let assumptions = non_empty_list(f.list("assumptions")?, "assumptions", id)?;
    let discrepancy = ConversionDiscrepancy::parse_text(f.string("discrepancy")?)?;
    let must_declare = non_empty_list(f.list("must_declare")?, "must_declare", id)?;
    let refusal_conditions =
        non_empty_list(f.list("refusal_conditions")?, "refusal_conditions", id)?;
    let raw_codes = non_empty_list(f.list("refusal_codes")?, "refusal_codes", id)?;
    let mut refusal_codes = Vec::with_capacity(raw_codes.len());
    for code_str in &raw_codes {
        let code = RefusalCode::parse(code_str).ok_or_else(|| {
            Refusal::malformed(&format!(
                "conversion {id}: unknown §29.6 refusal code {code_str:?}"
            ))
        })?;
        refusal_codes.push(code);
    }
    let reservoirs: Vec<String> = f.list("reservoirs")?.to_vec();
    for r in &reservoirs {
        if blank(r) {
            return Err(Refusal::malformed(&format!(
                "conversion {id}: reservoirs contains a blank entry"
            )));
        }
    }
    if id == ConversionLawId::InventoryToSourceFlux {
        for req in REQUIRED_SOURCE_RESERVOIRS {
            if !reservoirs.iter().any(|r| r == req) {
                return Err(Refusal::malformed(&format!(
                    "conversion {id}: missing required §12.3 reservoir {req:?}"
                )));
            }
        }
    }
    f.finish()?;
    Ok(ConversionLaw {
        id,
        from,
        to,
        bidirectional,
        law,
        assumptions,
        discrepancy,
        must_declare,
        refusal_conditions,
        refusal_codes,
        reservoirs,
    })
}

fn emit_canonical(laws: &BTreeMap<ConversionLawId, ConversionLaw>) -> String {
    let mut out = format!("schema = {}\n", data::quote(CONVERSIONS_SCHEMA));
    for row in laws.values() {
        let codes: Vec<&str> = row.refusal_codes.iter().map(|c| c.as_str()).collect();
        out.push_str(&format!(
            "\n[[conversion]]\nid = {}\nfrom = {}\nto = {}\nbidirectional = {}\nlaw = {}\n\
             assumptions = {}\ndiscrepancy = {}\nmust_declare = {}\nrefusal_conditions = {}\n\
             refusal_codes = {}\nreservoirs = {}\n",
            data::quote(row.id.as_str()),
            data::quote(row.from.as_str()),
            data::quote(row.to.as_str()),
            row.bidirectional,
            data::quote(&row.law),
            data::quote_list(row.assumptions.iter().map(String::as_str)),
            data::quote(&row.discrepancy.to_text()),
            data::quote_list(row.must_declare.iter().map(String::as_str)),
            data::quote_list(row.refusal_conditions.iter().map(String::as_str)),
            data::quote_list(codes),
            data::quote_list(row.reservoirs.iter().map(String::as_str)),
        ));
    }
    out
}

fn at(line: usize, refusal: Refusal) -> Refusal {
    Refusal {
        reason: format!("conversion table [[conversion]] at line {line}: {}", refusal.reason),
        ..refusal
    }
}

impl SlotConversionTable {
    /// Load the checked-in §12.3 conversion table ([`CONVERSIONS_PATH`]).
    pub fn load_default() -> Result<Self> {
        Self::load_str(CONVERSIONS_TEXT)
    }

    /// Load the checked-in table once per process.
    pub fn shared() -> Result<&'static Self> {
        static SHARED: OnceLock<Result<SlotConversionTable>> = OnceLock::new();
        SHARED
            .get_or_init(Self::load_default)
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Parse a conversion-table TOML file. Fails closed on wrong schema, unknown table/key, duplicate row id,
    /// unknown semantics pattern, empty assumptions/must_declare/refusal_conditions, or missing reservoirs.
    pub fn load_str(text: &str) -> Result<Self> {
        let doc = data::parse(text)?;
        let mut top = TableFields::new(&doc.top);
        let schema = top.string("schema")?;
        top.finish()?;
        if schema != CONVERSIONS_SCHEMA {
            return Err(Refusal::malformed(&format!(
                "conversion table schema {schema:?} is not {CONVERSIONS_SCHEMA:?}"
            )));
        }
        let mut laws = BTreeMap::new();
        for (name, table) in &doc.arrays {
            if name != "conversion" {
                return Err(Refusal::malformed(&format!(
                    "conversion table line {}: unknown table [[{name}]] (only [[conversion]] allowed)",
                    table.line
                )));
            }
            let row = parse_row(table).map_err(|r| at(table.line, r))?;
            if laws.insert(row.id, row).is_some() {
                return Err(at(
                    table.line,
                    Refusal::malformed("duplicate conversion row id"),
                ));
            }
        }
        let canonical = emit_canonical(&laws);
        let digest = *fs_blake3::hash_domain(DIGEST_DOMAIN, canonical.as_bytes()).as_bytes();
        Ok(Self {
            laws,
            canonical,
            digest,
        })
    }

    /// Number of loaded conversion rows.
    pub fn len(&self) -> usize {
        self.laws.len()
    }

    pub fn is_empty(&self) -> bool {
        self.laws.is_empty()
    }

    /// Look up one row by its canonical §12.3 id.
    pub fn get(&self, id: ConversionLawId) -> Option<&ConversionLaw> {
        self.laws.get(&id)
    }

    /// Iterate all rows in canonical id order.
    pub fn laws(&self) -> impl Iterator<Item = &ConversionLaw> {
        self.laws.values()
    }

    /// First registered row that applies to `(from, to)`, or `None` when absent (causing admission to refuse
    /// `FCHEM-RUNG-SLOT-SEMANTICS`).
    pub fn lookup(&self, from: &SlotSemantics, to: &SlotSemantics) -> Option<&ConversionLaw> {
        self.laws.values().find(|law| law.matches_pair(from, to))
    }

    /// All registered rows that apply to `(from, to)` (e.g., both dilute and finite-loading rows for
    /// `SelfTracer -> FickMutual`).
    pub fn lookup_all(&self, from: &SlotSemantics, to: &SlotSemantics) -> Vec<&ConversionLaw> {
        self.laws
            .values()
            .filter(|law| law.matches_pair(from, to))
            .collect()
    }

    /// Order-independent canonical TOML text.
    pub fn to_text(&self) -> &str {
        &self.canonical
    }

    /// Raw BLAKE3 digest bytes under `org.franken-chemistry.slot-conversion-table.v1`.
    pub fn digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// `b3:<hex64>` digest string.
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", fs_blake3::ContentHash(self.digest).to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot::{
        AxisId, Band, ConcentrationBasis, DeformationMode, DiffusionSpec, FluxFrame,
        MechanicalMeasure, Positive, VolumeBasis,
    };

    #[test]
    fn default_table_loads_all_ten_section_12_3_rows_and_reservoirs() {
        let table = SlotConversionTable::load_default().expect("checked-in conversion table");
        assert_eq!(table.len(), 10, "§12.3 defines exactly 10 conversion rows");
        for id in ConversionLawId::ALL {
            let row = table.get(*id).unwrap_or_else(|| panic!("missing row {id}"));
            assert!(!row.assumptions().is_empty(), "{id} has no assumptions");
            assert!(!row.must_declare().is_empty(), "{id} has no must_declare");
            assert!(
                !row.refusal_conditions().is_empty(),
                "{id} has no refusal_conditions"
            );
            assert!(!row.refusal_codes().is_empty(), "{id} has no refusal_codes");
        }
        let inv = table.get(ConversionLawId::InventoryToSourceFlux).unwrap();
        for reservoir in REQUIRED_SOURCE_RESERVOIRS {
            assert!(
                inv.reservoirs().iter().any(|r| r == reservoir),
                "missing reservoir {reservoir}"
            );
        }
        let reloaded = SlotConversionTable::load_str(table.to_text()).expect("canonical reload");
        assert_eq!(reloaded, table);
        assert_eq!(reloaded.digest(), table.digest());
        assert_eq!(SlotConversionTable::shared().expect("shared"), &table);
    }

    #[test]
    fn malformed_conversion_rows_fail_to_load() {
        let no_assumptions = CONVERSIONS_TEXT.replace(
            "assumptions = [\"linear isotropic elastic continuum\", \"homogeneous solid (not anisotropic or cellular)\"]",
            "assumptions = []",
        );
        assert!(SlotConversionTable::load_str(&no_assumptions).is_err());

        let unknown_sem = CONVERSIONS_TEXT.replace(
            "from = \"mechanical(measure=shear,limit=equilibrium)\"",
            "from = \"magic(measure=imaginary)\"",
        );
        let err = SlotConversionTable::load_str(&unknown_sem).unwrap_err();
        assert_eq!(err.code, RefusalCode::SlotSemantics);

        let missing_counterface = CONVERSIONS_TEXT.replace(
            "reservoirs = [\"bulk\", \"surface\", \"wipe\", \"counterface\", \"vapour\", \"external\"]",
            "reservoirs = [\"bulk\", \"surface\", \"wipe\", \"vapour\", \"external\"]",
        );
        assert!(SlotConversionTable::load_str(&missing_counterface).is_err());
    }

    #[test]
    fn lookup_finds_registered_pairs_and_returns_none_for_absent_pairs() {
        let table = SlotConversionTable::load_default().unwrap();
        let shear_eq = SlotSemantics::Mechanical(MechanicalMeasure {
            measure: Measure::Shear,
            mode: DeformationMode::Shear,
            volume_basis: VolumeBasis::Reference,
            prestate: None,
            limit: ResponseLimit::Equilibrium,
            contribution: Contribution::Permanent,
        });
        let young_eq = SlotSemantics::Mechanical(MechanicalMeasure {
            measure: Measure::Young,
            mode: DeformationMode::Tension,
            volume_basis: VolumeBasis::Reference,
            prestate: None,
            limit: ResponseLimit::Equilibrium,
            contribution: Contribution::Permanent,
        });
        assert_eq!(
            table.lookup(&shear_eq, &young_eq).map(ConversionLaw::id),
            Some(ConversionLawId::ShearToYoungElastic)
        );
        // Reverse Young -> Shear is NOT registered as a row; absent lookup returns None.
        assert_eq!(table.lookup(&young_eq, &shear_eq), None);

        // Direct plateau shear -> equilibrium Young is NOT registered (PD-156).
        let plateau = SlotSemantics::Mechanical(MechanicalMeasure {
            measure: Measure::Shear,
            mode: DeformationMode::Shear,
            volume_basis: VolumeBasis::Reference,
            prestate: None,
            limit: ResponseLimit::Plateau {
                omega: Band::new(0.1, 10.0).unwrap(),
                temperature_k: Positive::new(296.0).unwrap(),
            },
            contribution: Contribution::Total,
        });
        assert_eq!(table.lookup(&plateau, &young_eq), None);

        // Self -> Fick matches both dilute and finite-loading rows; Fick -> Self returns None.
        let axes = || {
            vec![
                AxisId::new("T").unwrap(),
                AxisId::new("c").unwrap(),
                AxisId::new("state").unwrap(),
            ]
        };
        let d_self = SlotSemantics::Diffusion(
            DiffusionSpec::new(
                DiffusionKind::SelfTracer,
                FluxFrame::Volume,
                ConcentrationBasis::VolumeFraction,
                axes(),
            )
            .unwrap(),
        );
        let d_fick = SlotSemantics::Diffusion(
            DiffusionSpec::new(
                DiffusionKind::FickMutual,
                FluxFrame::Volume,
                ConcentrationBasis::VolumeFraction,
                axes(),
            )
            .unwrap(),
        );
        let found: Vec<ConversionLawId> = table
            .lookup_all(&d_self, &d_fick)
            .into_iter()
            .map(ConversionLaw::id)
            .collect();
        assert_eq!(
            found,
            vec![
                ConversionLawId::SelfToFickDilute,
                ConversionLawId::SelfToFickFiniteLoading
            ]
        );
        assert!(table.lookup_all(&d_fick, &d_self).is_empty());
    }
}

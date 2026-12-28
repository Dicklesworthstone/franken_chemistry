//! Formulator-native semantic kinds (§31.2; BD-041.04): typed, sourced, interval-valued inputs.
//!
//! Every non-command input keeps its source label, its origin ([`InputKind`]) and its exact rational interval. A
//! datasheet range stays an interval; a nominal is a labelled point inside it, never a replacement (INV-DATA-04). A
//! measured OH number, NCO content, moisture or density stays an uncertain input although its decimal is rational
//! (§31.2; R3X review, D01, D12).

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use std::borrow::Cow;

pub(crate) const MAX_LABEL_BYTES: usize = 512;

pub(crate) fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::CompositionUnclosed, reason, repair)
}
pub(crate) fn label(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > MAX_LABEL_BYTES {
        return Err(invalid(
            format!("{field} must contain 1..={MAX_LABEL_BYTES} bytes and not be blank"),
            "Supply a nonblank, bounded ingredient or source label.",
        ));
    }
    Ok(())
}
pub(crate) fn nonnegative(value: Rational, field: &str) -> Result<()> {
    if value.is_negative() {
        return Err(invalid(
            format!("{field} must be nonnegative"),
            "Correct the commanded amount or supply nonnegative bounds; values are never clipped.",
        ));
    }
    Ok(())
}
pub(crate) fn positive_bounds(value: RationalInterval, field: &str) -> Result<()> {
    if value.lo() <= Rational::ZERO {
        return Err(invalid(
            format!("{field} must have a strictly positive lower bound"),
            "Supply bounds that exclude zero and negative values before dividing.",
        ));
    }
    Ok(())
}

/// Exact decimal encoding does not change an input's origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputKind {
    Command,
    Specification,
    Measurement,
    Illustrative,
    /// A calculation handed to another conditional calculation. This never
    /// represents an observation or grants authority to a model output.
    Derived,
}

/// Declared bounds and an immutable source label, carrying no admission authority.
///
/// A labelled nominal, when declared, lies inside the bounds and never replaces them (INV-DATA-04).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantityInput {
    bounds: RationalInterval,
    kind: InputKind,
    source: Cow<'static, str>,
    nominal: Option<Rational>,
}
impl QuantityInput {
    pub fn command(value: Rational) -> Self {
        Self {
            bounds: RationalInterval::point(value),
            kind: InputKind::Command,
            source: Cow::Borrowed("commanded value, not a measurement"),
            nominal: None,
        }
    }
    pub fn specified(bounds: RationalInterval, source: impl Into<String>) -> Result<Self> {
        Self::sourced(bounds, InputKind::Specification, source.into())
    }
    pub fn measured(bounds: RationalInterval, source: impl Into<String>) -> Result<Self> {
        Self::sourced(bounds, InputKind::Measurement, source.into())
    }
    pub fn illustrative(bounds: RationalInterval, source: impl Into<String>) -> Result<Self> {
        Self::sourced(bounds, InputKind::Illustrative, source.into())
    }
    /// Preserve the computed origin of an intermediate value. The owning
    /// result must retain its inputs and model declaration; `source` names it.
    pub fn derived(bounds: RationalInterval, source: impl Into<String>) -> Result<Self> {
        Self::sourced(bounds, InputKind::Derived, source.into())
    }
    fn sourced(bounds: RationalInterval, kind: InputKind, source: String) -> Result<Self> {
        if source.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "a bounded input needs a source for its declared uncertainty",
                "Supply a datasheet revision, measurement record, or explicitly illustrative source with its bounds.",
            ));
        }
        label(&source, "source")?;
        Ok(Self {
            bounds,
            kind,
            source: Cow::Owned(source),
            nominal: None,
        })
    }
    /// Attach a labelled nominal. It must lie inside the bounds; the bounds are kept unchanged (INV-DATA-04).
    pub fn with_nominal(mut self, nominal: Rational) -> Result<Self> {
        if !self.bounds.contains(nominal) {
            return Err(invalid(
                format!(
                    "nominal {nominal} lies outside the declared range {}",
                    self.bounds
                ),
                "A nominal is a labelled point inside the datasheet range; correct the nominal or the range.",
            ));
        }
        self.nominal = Some(nominal);
        Ok(self)
    }
    pub fn bounds(&self) -> RationalInterval {
        self.bounds
    }
    pub fn kind(&self) -> InputKind {
        self.kind
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    /// The labelled nominal, if one was declared. A command's nominal is its value.
    pub fn nominal(&self) -> Option<Rational> {
        match self.kind {
            InputKind::Command => Some(self.bounds.lo()),
            _ => self.nominal,
        }
    }
    /// The same input collapsed to its labelled nominal, kept with its kind and source and marked as the nominal
    /// evaluation. Refuses when no nominal was declared: a midpoint is never taken (INV-DATA-04).
    pub fn at_nominal(&self) -> Result<Self> {
        let nominal = self.nominal().ok_or_else(|| {
            Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!(
                    "input from {:?} declares the range {} but no labelled nominal",
                    self.source, self.bounds
                ),
                "Declare the datasheet's labelled nominal, or work with the interval; a midpoint is never taken as the value.",
            )
        })?;
        Ok(Self {
            bounds: RationalInterval::point(nominal),
            kind: self.kind,
            source: self.source.clone(),
            nominal: Some(nominal),
        })
    }
}

/// Hydroxyl number in mg KOH/g; its range is never replaced by a midpoint.
///
/// A range that ends above 1870 is refused. It is almost surely a molar mass, which datasheets print beside the OH
/// number, and it would dose many times the isocyanate. With at most one OH on each carbon the lightest unit per OH is
/// CHOH, 30.03 g/mol, which gives 1868; glycerol has 1828. There is no such limit at the low end: hydroxyl-terminated
/// polyurethanes have OH numbers near 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OhNumber(QuantityInput);
/// The highest OH number that [`OhNumber::new`] takes.
const MAX_OH_NUMBER: i128 = 1870;
impl OhNumber {
    pub fn new(input: QuantityInput) -> Result<Self> {
        nonnegative(input.bounds().lo(), "OH number")?;
        let hi = input.bounds().hi();
        if hi > Rational::integer(MAX_OH_NUMBER) {
            let hi = decimal(hi);
            return Err(invalid(
                format!(
                    "an OH number up to {hi} mg KOH/g is above {MAX_OH_NUMBER}, more than a polyol with one OH on every carbon has: it is almost surely a molar mass"
                ),
                "Give the OH number in mg KOH/g: a triol of 3000 g/mol has 56.1. Water and amines are not polyols: give water as water, and an amine by its equivalent weight in g/eq.",
            ));
        }
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
}
/// A number for a refusal: a finite decimal as a decimal, anything else as its exact ratio.
pub(crate) fn decimal(value: Rational) -> String {
    let (numerator, denominator) = (
        value.numerator().unsigned_abs(),
        value.denominator().unsigned_abs(),
    );
    let mut power = 1_u128;
    for places in 1..=30 {
        power *= 10;
        if power.is_multiple_of(denominator) {
            let Some(digits) = numerator.checked_mul(power / denominator) else {
                break;
            };
            let sign = if value.is_negative() { "-" } else { "" };
            let text = format!("{sign}{}.{:0places$}", digits / power, digits % power);
            return text.trim_end_matches('0').trim_end_matches('.').to_owned();
        }
    }
    value.to_string()
}
/// Acid number in mg KOH/g, counted only under an explicit convention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcidNumber(QuantityInput);
impl AcidNumber {
    pub fn new(input: QuantityInput) -> Result<Self> {
        nonnegative(input.bounds().lo(), "acid number")?;
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
}
/// NCO mass percent, with strictly positive bounds at most 100.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcoContent(QuantityInput);
impl NcoContent {
    /// An NCO content below 1 mass percent is refused. It is almost surely a mass fraction (0.218 for 21.8 %), which
    /// would dose a hundred times the isocyanate. A prepolymer that really holds less than 1 % is refused too.
    pub fn new(input: QuantityInput) -> Result<Self> {
        positive_bounds(input.bounds(), "NCO mass percent")?;
        if input.bounds().hi() > Rational::integer(100) {
            return Err(invalid(
                "NCO mass percent exceeds 100",
                "Supply NCO content as mass percent in (0, 100].",
            ));
        }
        let lo = input.bounds().lo();
        if lo < Rational::ONE {
            let lo = decimal(lo);
            return Err(invalid(
                format!(
                    "an NCO content from {lo} mass percent is below 1 %, the least accepted here: it is almost surely a mass fraction"
                ),
                "Give NCO content in mass percent: a mass fraction of 0.218 is 21.8.",
            ));
        }
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
}
/// Active-hydrogen equivalent weight in g/eq, including declared OH/NH sites.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquivalentWeight(QuantityInput);
impl EquivalentWeight {
    pub fn new(input: QuantityInput) -> Result<Self> {
        positive_bounds(input.bounds(), "equivalent weight")?;
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
}
/// A commanded index; 100 means one NCO equivalent per active hydrogen.
///
/// An index below 10 is refused. It is almost surely an NCO:OH ratio, which papers often give instead (1.05
/// for an index of 105), and it would dose a hundredth of the isocyanate. No cured polyurethane is dosed that low. There
/// is no upper limit: quasi-prepolymers run past 1000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsocyanateIndex(Rational);
/// The lowest index that [`IsocyanateIndex::new`] takes.
const MIN_INDEX: i128 = 10;
impl IsocyanateIndex {
    pub fn new(value: Rational) -> Result<Self> {
        nonnegative(value, "target isocyanate index")?;
        if value < Rational::integer(MIN_INDEX) {
            let value = decimal(value);
            return Err(invalid(
                format!(
                    "a target isocyanate index of {value} is below {MIN_INDEX}, so it doses less than a tenth of the isocyanate the active hydrogens take up"
                ),
                "Give the index as 100 times the NCO:OH ratio: NCO:OH 1.05 is index 105. An index of 0 asks for no isocyanate.",
            ));
        }
        Ok(Self(value))
    }
    pub fn value(self) -> Rational {
        self.0
    }
}

/// A density in g/cm³ at a stated temperature in kelvin. A density without its temperature does not exist here, so a
/// volume conversion always names the temperature it holds at (§31.2 `MixRatio`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Density {
    value: QuantityInput,
    temperature_k: Rational,
}
impl Density {
    /// A density above 25 g/cm³ is refused: osmium, the densest element, has 22.59, so such a number is in kg/m³. A
    /// temperature below 100 K is refused too: it is almost surely in degrees Celsius.
    pub fn new(value: QuantityInput, temperature_k: Rational) -> Result<Self> {
        positive_bounds(value.bounds(), "density")?;
        if temperature_k <= Rational::ZERO {
            return Err(invalid(
                "a density's temperature must be a positive kelvin value",
                "State the temperature, in kelvin, at which the density holds.",
            ));
        }
        let hi = value.bounds().hi();
        if hi > Rational::integer(25) {
            let hi = decimal(hi);
            return Err(invalid(
                format!(
                    "a density up to {hi} g/cm³ is above that of any substance: osmium has 22.59"
                ),
                "Give density in g/cm³: 1100 kg/m³ is 1.1 g/cm³.",
            ));
        }
        if temperature_k < Rational::integer(100) {
            let temperature_k = decimal(temperature_k);
            return Err(invalid(
                format!(
                    "a density temperature of {temperature_k} K is colder than any recipe is weighed at"
                ),
                "Give the temperature in kelvin: 25 °C is 298.15 K.",
            ));
        }
        Ok(Self {
            value,
            temperature_k,
        })
    }
    pub fn input(&self) -> &QuantityInput {
        &self.value
    }
    pub fn temperature_k(&self) -> Rational {
        self.temperature_k
    }
}

/// A capsule subassembly's core mass fraction: an interval with an optional labelled nominal (§31.1, §31.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreMassFraction(QuantityInput);
impl CoreMassFraction {
    pub fn new(input: QuantityInput) -> Result<Self> {
        nonnegative(input.bounds().lo(), "core mass fraction")?;
        if input.bounds().hi() > Rational::ONE {
            return Err(invalid(
                "a core mass fraction exceeds one",
                "State the core mass fraction of the capsule in [0, 1].",
            ));
        }
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
}

/// Units of the formulator kinds and their conversions (§31.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Grams,
    MilligramsKohPerGram,
    MassPercent,
    GramsPerEquivalent,
    Equivalents,
    Index,
    /// A dimensionless ratio or fraction (functionality, solids, mix ratio, loading).
    Dimensionless,
    /// Parts per hundred parts of the declared polyol reference set, by mass.
    PartsPerHundredPolyol,
    /// Parts per hundred parts of the declared resin reference set, by mass.
    PartsPerHundredResin,
    /// Parts per million by mass on a named basis.
    PartsPerMillion,
    GramsPerCubicCentimetre,
    CubicCentimetres,
    Kelvin,
    GramsPerMole,
    Moles,
}
impl Unit {
    /// A short unit symbol for traces.
    pub const fn symbol(self) -> &'static str {
        match self {
            Unit::Grams => "g",
            Unit::MilligramsKohPerGram => "mg KOH/g",
            Unit::MassPercent => "mass %",
            Unit::GramsPerEquivalent => "g/eq",
            Unit::Equivalents => "eq",
            Unit::Index => "index",
            Unit::Dimensionless => "1",
            Unit::PartsPerHundredPolyol => "pphp",
            Unit::PartsPerHundredResin => "phr",
            Unit::PartsPerMillion => "ppm",
            Unit::GramsPerCubicCentimetre => "g/cm3",
            Unit::CubicCentimetres => "cm3",
            Unit::Kelvin => "K",
            Unit::GramsPerMole => "g/mol",
            Unit::Moles => "mol",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedInput {
    pub name: String,
    pub unit: Unit,
    pub value: QuantityInput,
}
pub(crate) fn named(name: impl Into<String>, unit: Unit, value: QuantityInput) -> NamedInput {
    NamedInput {
        name: name.into(),
        unit,
        value,
    }
}

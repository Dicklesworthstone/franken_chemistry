#![forbid(unsafe_code)]

//! Exact commanded compositions and water-aware polyurethane stoichiometry.
//! Outputs are conditional arithmetic, not measurements or admission grants.
//! Supplied ranges and provenance survive conversions. Conventional constants
//! are the illustrative PU-CONV-1 values in plan section 31.2.

pub mod bound_pu;
pub mod coupled;
pub mod foam;
pub mod pcm_budget;
pub mod realized;
pub mod recipe;
pub mod route;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SLOTS: usize = 64;
const MAX_LABEL_BYTES: usize = 512;
const CONVENTION: &str = "PU-CONV-1\nH=1.008\nC=12.011\nN=14.007\nO=15.999\nK=39.098\nKOH=56.105\nNCO=42.017\nH2O=18.015\nCO2=44.009\nwater_equivalent_weight=9.0075\n";

fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::CompositionUnclosed, reason, repair)
}
fn label(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > MAX_LABEL_BYTES {
        return Err(invalid(
            format!("{field} must contain 1..={MAX_LABEL_BYTES} bytes and not be blank"),
            "Supply a nonblank, bounded ingredient or source label.",
        ));
    }
    Ok(())
}
fn nonnegative(value: Rational, field: &str) -> Result<()> {
    if value.is_negative() {
        return Err(invalid(
            format!("{field} must be nonnegative"),
            "Correct the commanded amount or supply nonnegative bounds; values are never clipped.",
        ));
    }
    Ok(())
}
fn positive_bounds(value: RationalInterval, field: &str) -> Result<()> {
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
    /// A calculation over retained inputs; never a new physical measurement.
    Derived,
}

/// Declared bounds and an immutable source label, carrying no admission authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantityInput {
    bounds: RationalInterval,
    kind: InputKind,
    source: String,
}
impl QuantityInput {
    pub fn command(value: Rational) -> Self {
        Self {
            bounds: RationalInterval::point(value),
            kind: InputKind::Command,
            source: "commanded value, not a measurement".into(),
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
    /// Label a derived input without promoting it to a command or measurement.
    /// The caller must retain its original inputs and transformation receipt.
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
            source,
        })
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
}

/// Hydroxyl number in mg KOH/g; its range is never replaced by a midpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OhNumber(QuantityInput);
impl OhNumber {
    pub fn new(input: QuantityInput) -> Result<Self> {
        nonnegative(input.bounds().lo(), "OH number")?;
        Ok(Self(input))
    }
    pub fn input(&self) -> &QuantityInput {
        &self.0
    }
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
    pub fn new(input: QuantityInput) -> Result<Self> {
        positive_bounds(input.bounds(), "NCO mass percent")?;
        if input.bounds().hi() > Rational::integer(100) {
            return Err(invalid(
                "NCO mass percent exceeds 100",
                "Supply NCO content as mass percent in (0, 100].",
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsocyanateIndex(Rational);
impl IsocyanateIndex {
    pub fn new(value: Rational) -> Result<Self> {
        nonnegative(value, "target isocyanate index")?;
        Ok(Self(value))
    }
    pub fn value(self) -> Rational {
        self.0
    }
}

/// Exact fractions on one commanded basis; construction never repairs a bad sum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSimplex(BTreeMap<String, Rational>);
impl ExactSimplex {
    pub fn new(fractions: BTreeMap<String, Rational>) -> Result<Self> {
        validate_amounts(&fractions)?;
        let sum = fractions
            .values()
            .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))?;
        if sum != Rational::ONE {
            return Err(invalid(
                format!("mass fractions must sum to exactly one; received {sum}"),
                "Correct the fractions, or declare masses/pphp and explicitly derive a feed basis.",
            ));
        }
        Ok(Self(fractions))
    }
    pub fn fractions(&self) -> &BTreeMap<String, Rational> {
        &self.0
    }
    /// Normalize commanded masses on an explicitly declared basis, not measured masses.
    pub fn from_masses(masses: BTreeMap<String, Rational>) -> Result<SimplexDerivation> {
        derive_simplex(masses, AmountBasis::MassGrams)
    }
    /// Reference slots must sum to exactly 100; pphp is never a simplex.
    pub fn from_pphp(
        parts: BTreeMap<String, Rational>,
        polyol_reference: BTreeSet<String>,
    ) -> Result<SimplexDerivation> {
        validate_amounts(&parts)?;
        if polyol_reference.is_empty() || polyol_reference.len() > MAX_SLOTS {
            return Err(invalid(
                "pphp needs a nonempty bounded polyol reference",
                "Name the polyol slots whose parts total 100.",
            ));
        }
        let mut sum = Rational::ZERO;
        for name in &polyol_reference {
            let amount = parts.get(name).ok_or_else(|| {
                invalid(
                    format!("pphp reference slot {name:?} is absent"),
                    "Declare every polyol reference slot and its commanded parts.",
                )
            })?;
            sum = sum.checked_add(*amount)?;
        }
        if sum != Rational::integer(100) {
            return Err(invalid(
                format!("pphp polyol reference totals {sum}, not 100"),
                "Express amounts as parts per hundred of the declared polyol slot set.",
            ));
        }
        derive_simplex(parts, AmountBasis::Pphp { polyol_reference })
    }
}
fn validate_amounts(amounts: &BTreeMap<String, Rational>) -> Result<()> {
    if amounts.is_empty() || amounts.len() > MAX_SLOTS {
        return Err(invalid(
            format!("a commanded composition needs 1..={MAX_SLOTS} slots"),
            "Supply a bounded nonempty list of named commanded amounts.",
        ));
    }
    for (name, value) in amounts {
        label(name, "slot name")?;
        nonnegative(*value, name)?;
    }
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmountBasis {
    MassGrams,
    Pphp { polyol_reference: BTreeSet<String> },
}
/// An explicit change of commanded basis with its exact inputs retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimplexDerivation {
    pub source_basis: AmountBasis,
    pub source_amounts: BTreeMap<String, Rational>,
    pub total: Rational,
    pub feed: ExactSimplex,
}
fn derive_simplex(
    amounts: BTreeMap<String, Rational>,
    basis: AmountBasis,
) -> Result<SimplexDerivation> {
    validate_amounts(&amounts)?;
    let total = amounts
        .values()
        .try_fold(Rational::ZERO, |a, b| a.checked_add(*b))?;
    if total.is_zero() {
        return Err(invalid(
            "all commanded amounts are zero",
            "Declare at least one positive commanded amount.",
        ));
    }
    let fractions: Result<BTreeMap<_, _>> = amounts
        .iter()
        .map(|(name, value)| Ok((name.clone(), value.checked_div(total)?)))
        .collect();
    Ok(SimplexDerivation {
        source_basis: basis,
        source_amounts: amounts,
        total,
        feed: ExactSimplex::new(fractions?)?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolyolInput {
    pub name: String,
    pub mass_g: Rational,
    pub oh_number: OhNumber,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquivalentInput {
    pub name: String,
    pub mass_g: Rational,
    pub equivalent_weight: EquivalentWeight,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcidInput {
    pub name: String,
    pub mass_g: Rational,
    pub acid_number: AcidNumber,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcidConvention {
    CountActiveHydrogen,
    ExcludeDeclared,
}
/// Masses may be grams or the numerically equivalent 100-polyol-gram pphp batch.
/// Water means total participating water including moisture. Explicit zero is a
/// declaration, not evidence that a real batch is dry.
/// Labels identify functional-site contributions and must be unique across all
/// channels. Separate contributions from one material need distinct labels and
/// disjoint declared sites; aliases of a physical ingredient are not inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuRecipe {
    pub polyols: Vec<PolyolInput>,
    pub additional_active_h: Vec<EquivalentInput>,
    pub acids: Vec<AcidInput>,
    pub acid_convention: AcidConvention,
    pub water_g: Option<QuantityInput>,
    pub nco_content: NcoContent,
    pub target_index: IsocyanateIndex,
}
/// Provenance of exact conventional constants, not an admitted mass-data pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionReceipt {
    pub id: &'static str,
    pub content_blake3: String,
    pub source: &'static str,
    pub applicability: &'static str,
    pub status: &'static str,
}
pub fn pu_convention() -> ConventionReceipt {
    ConventionReceipt {
        id: "PU-CONV-1",
        content_blake3: fs_blake3::hash_domain("fchem.pu-convention.v1", CONVENTION.as_bytes())
            .to_hex(),
        source: "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md §31.2",
        applicability: "normal terrestrial materials under the declared conventional weights",
        status: "illustrative conventional constants; not re-verified against CIAAW; no physical admission",
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Grams,
    MilligramsKohPerGram,
    MassPercent,
    GramsPerEquivalent,
    Equivalents,
    Index,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedInput {
    pub name: String,
    pub unit: Unit,
    pub value: QuantityInput,
}
/// A trace certifies no observation, model validity, or operation permission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionReceipt {
    pub operation: &'static str,
    pub convention: ConventionReceipt,
    pub inputs: Vec<NamedInput>,
    pub output: RationalInterval,
    pub output_unit: Unit,
}
impl ConversionReceipt {
    /// Arithmetic traces never carry admission authority.
    pub fn admitted(&self) -> bool {
        false
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuBalance {
    pub hydroxyl_equivalents: RationalInterval,
    pub water_equivalents: RationalInterval,
    pub additional_equivalents: RationalInterval,
    /// Declared acid equivalents are reported even under the exclusion convention.
    pub acid_equivalents: RationalInterval,
    pub acid_convention: AcidConvention,
    pub total_active_h_equivalents: RationalInterval,
    pub required_nco_equivalents: RationalInterval,
    pub nco_equivalent_weight: RationalInterval,
    pub required_isocyanate_mass_g: RationalInterval,
    pub receipts: Vec<ConversionReceipt>,
}
impl PuBalance {
    pub fn admitted(&self) -> bool {
        false
    }
}
fn named(name: impl Into<String>, unit: Unit, value: QuantityInput) -> NamedInput {
    NamedInput {
        name: name.into(),
        unit,
        value,
    }
}
fn receipt(
    operation: &'static str,
    inputs: Vec<NamedInput>,
    output: RationalInterval,
    unit: Unit,
) -> ConversionReceipt {
    ConversionReceipt {
        operation,
        convention: pu_convention(),
        inputs,
        output,
        output_unit: unit,
    }
}
fn validate_names<'a>(rows: impl Iterator<Item = (&'a str, Rational)>) -> Result<()> {
    let mut seen = BTreeSet::new();
    for (name, mass) in rows {
        label(name, "ingredient name")?;
        nonnegative(mass, name)?;
        if !seen.insert(name) {
            return Err(invalid(
                format!("active-hydrogen contribution label {name:?} occurs in more than one row"),
                "Give every OH, equivalent-weight and acid contribution a unique label; declare disjoint functional sites before using multiple channels for one ingredient.",
            ));
        }
    }
    Ok(())
}

/// Compile exact interval equivalents and the dose needed for a commanded index.
/// Propagation encloses all combinations of the declared inputs. It assigns no
/// probability distribution and does not claim the bounds are independent.
pub fn compile_pu(recipe: &PuRecipe) -> Result<PuBalance> {
    compile_pu_with_slots(recipe).map(|(balance, _)| balance)
}

pub(crate) fn compile_pu_with_slots(
    recipe: &PuRecipe,
) -> Result<(PuBalance, BTreeMap<String, RationalInterval>)> {
    if recipe
        .polyols
        .len()
        .saturating_add(recipe.additional_active_h.len())
        .saturating_add(recipe.acids.len())
        > MAX_SLOTS
    {
        return Err(invalid(
            "too many active-hydrogen slots",
            "Use at most 64 slots in one bounded formulation.",
        ));
    }
    let water = recipe.water_g.as_ref().ok_or_else(|| Refusal::new(RefusalCode::UnstatedUncertainty,
        "water accounting is missing; an absent water slot is not a dry-batch declaration",
        "Declare total participating water including residual moisture, with source and bounds; explicit zero is only a declared dry assumption."))?;
    nonnegative(water.bounds().lo(), "water mass")?;
    validate_names(
        recipe
            .polyols
            .iter()
            .map(|r| (r.name.as_str(), r.mass_g))
            .chain(
                recipe
                    .additional_active_h
                    .iter()
                    .map(|r| (r.name.as_str(), r.mass_g)),
            )
            .chain(recipe.acids.iter().map(|r| (r.name.as_str(), r.mass_g))),
    )?;
    let zero = RationalInterval::point(Rational::ZERO);
    let koh = RationalInterval::point(Rational::integer(56105));
    let nco_conversion = RationalInterval::point(Rational::new(42017, 10)?);
    let mut receipts = Vec::new();
    let mut active_h_by_slot = BTreeMap::new();
    let mut hydroxyl = zero;
    let mut polyols: Vec<_> = recipe.polyols.iter().collect();
    polyols.sort_by(|a, b| a.name.cmp(&b.name));
    for row in polyols {
        let eq = RationalInterval::point(row.mass_g)
            .checked_mul(row.oh_number.input().bounds())?
            .checked_div(koh)?;
        hydroxyl = hydroxyl.checked_add(eq)?;
        active_h_by_slot.insert(row.name.clone(), eq);
        receipts.push(receipt(
            "eq_oh = mass_g * oh_number / 56105",
            vec![
                named(
                    format!("{}.mass", row.name),
                    Unit::Grams,
                    QuantityInput::command(row.mass_g),
                ),
                named(
                    format!("{}.oh_number", row.name),
                    Unit::MilligramsKohPerGram,
                    row.oh_number.input().clone(),
                ),
            ],
            eq,
            Unit::Equivalents,
        ));
    }
    let water_eq = water_equivalents(water.bounds())?;
    receipts.push(receipt(
        "eq_water = water_g / 9.0075 (two equivalents per mole)",
        vec![named(
            "total_participating_water",
            Unit::Grams,
            water.clone(),
        )],
        water_eq,
        Unit::Equivalents,
    ));
    let mut additional = zero;
    let mut others: Vec<_> = recipe.additional_active_h.iter().collect();
    others.sort_by(|a, b| a.name.cmp(&b.name));
    for row in others {
        let eq = RationalInterval::point(row.mass_g)
            .checked_div(row.equivalent_weight.input().bounds())?;
        additional = additional.checked_add(eq)?;
        active_h_by_slot.insert(row.name.clone(), eq);
        receipts.push(receipt(
            "eq_active_h = mass_g / equivalent_weight",
            vec![
                named(
                    format!("{}.mass", row.name),
                    Unit::Grams,
                    QuantityInput::command(row.mass_g),
                ),
                named(
                    format!("{}.equivalent_weight", row.name),
                    Unit::GramsPerEquivalent,
                    row.equivalent_weight.input().clone(),
                ),
            ],
            eq,
            Unit::Equivalents,
        ));
    }
    let mut acid = zero;
    let mut acids: Vec<_> = recipe.acids.iter().collect();
    acids.sort_by(|a, b| a.name.cmp(&b.name));
    for row in acids {
        let eq = RationalInterval::point(row.mass_g)
            .checked_mul(row.acid_number.input().bounds())?
            .checked_div(koh)?;
        acid = acid.checked_add(eq)?;
        active_h_by_slot.insert(
            row.name.clone(),
            if recipe.acid_convention == AcidConvention::CountActiveHydrogen {
                eq
            } else {
                zero
            },
        );
        receipts.push(receipt(
            "eq_cooh = mass_g * acid_number / 56105",
            vec![
                named(
                    format!("{}.mass", row.name),
                    Unit::Grams,
                    QuantityInput::command(row.mass_g),
                ),
                named(
                    format!("{}.acid_number", row.name),
                    Unit::MilligramsKohPerGram,
                    row.acid_number.input().clone(),
                ),
            ],
            eq,
            Unit::Equivalents,
        ));
    }
    let mut total = hydroxyl.checked_add(water_eq)?.checked_add(additional)?;
    if recipe.acid_convention == AcidConvention::CountActiveHydrogen {
        total = total.checked_add(acid)?;
    }
    positive_bounds(total, "total active-hydrogen equivalents")?;
    let nco_ew = nco_conversion.checked_div(recipe.nco_content.input().bounds())?;
    receipts.push(receipt(
        "ew_nco = 4201.7 / nco_mass_percent",
        vec![named(
            "nco_content",
            Unit::MassPercent,
            recipe.nco_content.input().clone(),
        )],
        nco_ew,
        Unit::GramsPerEquivalent,
    ));
    let ratio = recipe
        .target_index
        .value()
        .checked_div(Rational::integer(100))?;
    let required_nco = total.checked_mul(RationalInterval::point(ratio))?;
    let dose = required_nco.checked_mul(nco_ew)?;
    // Retain original sources: derived intervals are never relabelled as
    // measurements or exact commanded values.
    let mut all_inputs: Vec<_> = receipts
        .iter()
        .flat_map(|r| r.inputs.iter().cloned())
        .collect();
    all_inputs.push(named(
        "target_index",
        Unit::Index,
        QuantityInput::command(recipe.target_index.value()),
    ));
    receipts.push(receipt(match recipe.acid_convention {
        AcidConvention::CountActiveHydrogen => "dose = (OH + water + additional_H + COOH) * index / 100 * ew_nco",
        AcidConvention::ExcludeDeclared => "dose = (OH + water + additional_H) * index / 100 * ew_nco; COOH explicitly excluded",
    }, all_inputs, dose, Unit::Grams));
    Ok((
        PuBalance {
            hydroxyl_equivalents: hydroxyl,
            water_equivalents: water_eq,
            additional_equivalents: additional,
            acid_equivalents: acid,
            acid_convention: recipe.acid_convention,
            total_active_h_equivalents: total,
            required_nco_equivalents: required_nco,
            nco_equivalent_weight: nco_ew,
            required_isocyanate_mass_g: dose,
            receipts,
        },
        active_h_by_slot,
    ))
}

/// Convert participating water grams to active-H equivalents under PU-CONV-1.
/// The two-NCO convention is shared by stoichiometry and the ideal network model.
pub fn water_equivalents(water_mass_g: RationalInterval) -> Result<RationalInterval> {
    nonnegative(water_mass_g.lo(), "water mass")?;
    water_mass_g.checked_div(RationalInterval::point(Rational::new(3603, 400)?))
}

/// Mass of NCO groups in a selected equivalent count under PU-CONV-1, in grams.
pub fn nco_group_mass_g(equivalents: Rational) -> Result<Rational> {
    nonnegative(equivalents, "NCO equivalents")?;
    equivalents.checked_mul(Rational::new(42017, 1000)?)
}

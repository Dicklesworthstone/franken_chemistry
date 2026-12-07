//! Water-aware polyurethane equivalent and dose compilation (SR0 slice; §31.2, §31.5–§31.7).
//!
//! Outputs are conditional arithmetic, not measurements or admission grants. Supplied ranges and provenance survive
//! conversions. Conventional constants are the illustrative PU-CONV-1 values in plan section 31.2.

pub mod bound;

use crate::MAX_SLOTS;
use crate::equivalents::{ConversionReceipt, receipt};
use crate::units::{
    AcidNumber, EquivalentWeight, IsocyanateIndex, NcoContent, OhNumber, QuantityInput, Unit,
    invalid, label, named, nonnegative, positive_bounds,
};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};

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

/// Compile exact interval equivalents, dose, and per-slot active-H demand intervals.
pub fn compile_pu_with_slots(
    recipe: &PuRecipe,
) -> Result<(PuBalance, BTreeMap<String, RationalInterval>)> {
    compile_pu_with_site_limit(recipe, MAX_SLOTS)
}

/// Compile disjoint site contributions after a recipe caller has validated at
/// most `MAX_SLOTS` physical slots, with at most OH and COOH on any one slot.
/// The unbound public kernel keeps its original `MAX_SLOTS` contribution cap.
pub(crate) fn compile_pu_for_recipe_sites(
    recipe: &PuRecipe,
) -> Result<(PuBalance, BTreeMap<String, RationalInterval>)> {
    compile_pu_with_site_limit(recipe, 2 * MAX_SLOTS)
}

fn compile_pu_with_site_limit(
    recipe: &PuRecipe,
    site_limit: usize,
) -> Result<(PuBalance, BTreeMap<String, RationalInterval>)> {
    let mut by_slot: BTreeMap<String, RationalInterval> = BTreeMap::new();
    if recipe
        .polyols
        .len()
        .saturating_add(recipe.additional_active_h.len())
        .saturating_add(recipe.acids.len())
        > site_limit
    {
        return Err(invalid(
            "too many active-hydrogen slots",
            format!(
                "Use at most {site_limit} disjoint active-hydrogen contributions in this bounded compilation."
            ),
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
    let water_ew = RationalInterval::point(Rational::new(3603, 400)?);
    let nco_conversion = RationalInterval::point(Rational::new(42017, 10)?);
    let mut receipts = Vec::new();
    let mut hydroxyl = zero;
    let mut polyols: Vec<_> = recipe.polyols.iter().collect();
    polyols.sort_by(|a, b| a.name.cmp(&b.name));
    for row in polyols {
        let eq = RationalInterval::point(row.mass_g)
            .checked_mul(row.oh_number.input().bounds())?
            .checked_div(koh)?;
        hydroxyl = hydroxyl.checked_add(eq)?;
        by_slot.insert(row.name.clone(), eq);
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
    let water_eq = water.bounds().checked_div(water_ew)?;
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
        by_slot.insert(row.name.clone(), eq);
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
        if recipe.acid_convention == AcidConvention::CountActiveHydrogen {
            by_slot.insert(row.name.clone(), eq);
        } else {
            by_slot.insert(row.name.clone(), zero);
        }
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
        by_slot,
    ))
}

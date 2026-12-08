//! Derived commanded bases (§31.1 `derived: Map<BasisName, ExactSimplex>`; BD-041.02) and the §31.6 `final-after-co2`
//! derivation rows.
//!
//! Every commanded basis is an exact simplex derived by one recorded step: `feed` (all slots), `package-<P>` (the slots
//! of package P) and `solids` (the non-volatile slots, derived when a slot is volatile). The entry basis is never a
//! simplex unless it is `mass_fraction`, whose amounts must already sum to exactly one; pphp is a ratio basis
//! (G-DATA-15 "pphp as a simplex" plant). A zero total, a negative amount or a sum that does not close refuses; nothing
//! is normalized away.
//!
//! `final-after-co2` is a realized basis, not a commanded one: the joint `RealizedComposition`, its sampled
//! realizations and G-DATA-90 belong to BD-554 (§31.8). [`FinalAfterCo2Rows`] reproduces only the §31.6 derivation
//! table rows at the labelled nominals, with the plan's stated assumption, and is marked derivation-only.

pub mod coupled;
pub mod foam;
pub mod pcm_budget;
pub mod realized;
pub mod weighed;

use crate::equivalents::{ConversionReceipt, pu_constants, receipt};
use crate::formulation::Role;
use crate::recipe::{BasisDecl, BasisName, CompiledRecipe, Slot, SlotName};
use crate::refusal::{FormulationCode, FormulationRefusal, FormulationResult};
use crate::simplex::{ExactSimplex, validate_amounts};
use crate::units::{QuantityInput, Unit, named};
use fchem_elements::{Rational, RationalInterval, RefusalCode};
use std::collections::{BTreeMap, BTreeSet};

/// The basis every slot belongs to.
pub const FEED: &str = "feed";
/// The non-volatile basis.
pub const SOLIDS: &str = "solids";
/// The realized basis owned by BD-554; named here only for the derivation rows.
pub const FINAL_AFTER_CO2: &str = "final-after-co2";

/// The `package-<P>` basis name.
pub fn package_basis(package: &str) -> BasisName {
    format!("package-{package}")
}

/// One recorded basis derivation: which slots, the exact total they are divided by, and the relation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisStep {
    pub basis: BasisName,
    pub members: BTreeSet<SlotName>,
    /// The exact divisor, in entry units (g, pphp, or 1 for `mass_fraction`).
    pub total: Rational,
    pub relation: &'static str,
}

fn unclosed(reason: impl Into<String>, repair: &str) -> FormulationRefusal {
    FormulationRefusal::core(RefusalCode::CompositionUnclosed, reason, repair)
}

fn normalize(
    basis: BasisName,
    members: BTreeSet<SlotName>,
    amounts: &BTreeMap<SlotName, Rational>,
    relation: &'static str,
) -> FormulationResult<(ExactSimplex, BasisStep)> {
    let mut total = Rational::ZERO;
    for name in &members {
        total = total.checked_add(amounts[name])?;
    }
    if total.is_zero() {
        return Err(unclosed(
            format!("basis {basis} has total zero, so it has no fractions"),
            "Give the basis at least one slot with a positive amount, or do not declare it.",
        ));
    }
    let mut fractions = BTreeMap::new();
    for name in &members {
        fractions.insert(name.clone(), amounts[name].checked_div(total)?);
    }
    let simplex = ExactSimplex::from_validated_amounts(fractions)?;
    Ok((
        simplex,
        BasisStep {
            basis,
            members,
            total,
            relation,
        },
    ))
}

fn normalize_feed(
    amounts: &BTreeMap<SlotName, Rational>,
    relation: &'static str,
) -> FormulationResult<(ExactSimplex, BasisStep)> {
    let mut total = Rational::ZERO;
    for amount in amounts.values() {
        total = total.checked_add(*amount)?;
    }
    if total.is_zero() {
        return Err(unclosed(
            format!("basis {FEED} has total zero, so it has no fractions"),
            "Give the basis at least one slot with a positive amount, or do not declare it.",
        ));
    }
    let mut fractions = BTreeMap::new();
    let mut members = BTreeSet::new();
    for (name, amount) in amounts {
        fractions.insert(name.clone(), amount.checked_div(total)?);
        members.insert(name.clone());
    }
    let simplex = ExactSimplex::from_validated_amounts(fractions)?;
    Ok((
        simplex,
        BasisStep {
            basis: FEED.into(),
            members,
            total,
            relation,
        },
    ))
}

/// Derive every commanded basis from exact amounts on the entry basis.
pub(crate) fn derive_bases(
    slots: &BTreeMap<SlotName, Slot>,
    amounts: &BTreeMap<SlotName, Rational>,
    entry: &BasisDecl,
) -> FormulationResult<(BTreeMap<BasisName, ExactSimplex>, Vec<BasisStep>)> {
    validate_amounts(amounts)?;
    let mut derived = BTreeMap::new();
    let mut steps = Vec::new();
    let (feed, step) = match entry {
        BasisDecl::MassGrams => {
            normalize_feed(amounts, "feed_i = mass_i / sum(mass) (entry mass_g)")?
        }
        BasisDecl::Pphp { reference } => {
            for name in reference {
                match slots.get(name) {
                    Some(slot) if slot.role() == Role::Polyol => {}
                    Some(_) => {
                        return Err(unclosed(
                            format!("pphp reference slot {name:?} is not a polyol"),
                            "Name only polyol slots in the pphp reference set.",
                        ));
                    }
                    None => {
                        return Err(unclosed(
                            format!("pphp reference slot {name:?} is not declared"),
                            "Declare every pphp reference slot.",
                        ));
                    }
                }
            }
            let all: BTreeSet<SlotName> = slots.keys().cloned().collect();
            // Refuses unless the reference parts total exactly 100 (pphp is a ratio basis, never a simplex).
            let derivation = ExactSimplex::from_pphp(amounts.clone(), reference.clone())?;
            (
                derivation.feed,
                BasisStep {
                    basis: FEED.into(),
                    members: all,
                    total: derivation.total,
                    relation: "feed_i = parts_i / sum(parts) (entry pphp; reference parts total exactly 100)",
                },
            )
        }
        BasisDecl::MassFraction => {
            let mut sum = Rational::ZERO;
            for value in amounts.values() {
                sum = sum.checked_add(*value)?;
            }
            if sum != Rational::ONE {
                return Err(unclosed(
                    format!(
                        "mass fractions sum to {sum}, not exactly 1; they are never normalized"
                    ),
                    "Correct the fractions so they sum to exactly 1, or enter the recipe in mass_g.",
                ));
            }
            let members: BTreeSet<SlotName> = amounts.keys().cloned().collect();
            (
                ExactSimplex::from_validated_unit_sum(amounts.clone()),
                BasisStep {
                    basis: FEED.into(),
                    members,
                    total: Rational::ONE,
                    relation: "feed_i = fraction_i (entry mass_fraction, sum exactly 1)",
                },
            )
        }
    };
    derived.insert(FEED.to_owned(), feed);
    steps.push(step);

    let mut packages: BTreeMap<&str, BTreeSet<SlotName>> = BTreeMap::new();
    for (name, slot) in slots {
        if let Some(package) = slot.package() {
            packages.entry(package).or_default().insert(name.clone());
        }
    }
    for (package, members) in packages {
        let (simplex, step) = normalize(
            package_basis(package),
            members,
            amounts,
            "package_i = amount_i / sum(amount over the package's slots)",
        )?;
        derived.insert(step.basis.clone(), simplex);
        steps.push(step);
    }
    if slots.values().any(Slot::volatile) {
        let members: BTreeSet<SlotName> = slots
            .iter()
            .filter(|(_, slot)| !slot.volatile())
            .map(|(name, _)| name.clone())
            .collect();
        if members.is_empty() {
            return Err(unclosed(
                "every slot is volatile, so the solids basis is empty",
                "Mark only the slots that leave the film as volatile.",
            ));
        }
        let (simplex, step) = normalize(
            SOLIDS.into(),
            members,
            amounts,
            "solids_i = amount_i / sum(amount over non-volatile slots)",
        )?;
        derived.insert(SOLIDS.to_owned(), simplex);
        steps.push(step);
    }
    Ok((derived, steps))
}

/// The §31.6 `final-after-co2` derivation rows at the labelled nominals. DERIVATION ONLY: the joint
/// `RealizedComposition` that carries these intervals together is BD-554's (§31.8). `admitted()` is false.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalAfterCo2Rows {
    /// The assumption each bound rests on, as the plan states it.
    pub assumption: &'static str,
    /// CO₂ lost, in entry units: lower bound when the NCO shortfall at the commanded index falls wholly on water,
    /// upper bound at complete water conversion (capped by the NCO available, two NCO per CO₂).
    pub co2_loss: RationalInterval,
    /// The final mass, in entry units: feed total − CO₂ loss. Its lower bound is strictly positive.
    pub final_mass: RationalInterval,
    pub capsule_fraction: RationalInterval,
    /// The capsule fraction at complete water conversion (the plan's displayed 0.0938 row).
    pub capsule_fraction_complete_conversion: Rational,
    /// Capsule fraction × core mass fraction; capsule fraction and core fraction both enter positively, so the
    /// interval endpoints are attained at the corners.
    pub core_fraction: RationalInterval,
    /// The core fraction at complete water conversion and the core's labelled nominal (the plan's 0.0797 row).
    pub core_fraction_nominal: Rational,
    pub receipts: Vec<ConversionReceipt>,
}

impl FinalAfterCo2Rows {
    pub fn admitted(&self) -> bool {
        false
    }
    /// Always true: these rows are §31.6 derivations, not a `RealizedComposition`.
    pub fn derivation_only(&self) -> bool {
        true
    }
}

fn point(value: Rational) -> RationalInterval {
    RationalInterval::point(value)
}

fn interval_input(value: RationalInterval, what: &str) -> FormulationResult<QuantityInput> {
    Ok(QuantityInput::specified(value, what)?)
}

impl CompiledRecipe {
    /// The §31.6 `final-after-co2` rows for the PCM capsule in `capsule_slot` (module docs).
    pub fn final_after_co2_rows(&self, capsule_slot: &str) -> FormulationResult<FinalAfterCo2Rows> {
        let missing = |reason: String, repair: &str| {
            FormulationRefusal::core(RefusalCode::MissingAxis, reason, repair)
        };
        let spec = &self.spec;
        spec.slots()
            .get(capsule_slot)
            .filter(|slot| slot.role() == Role::PcmCapsule)
            .ok_or_else(|| {
                missing(
                    format!("{capsule_slot:?} is not a pcm_capsule slot"),
                    "Name the recipe's pcm_capsule slot.",
                )
            })?;
        let core = self.core_fractions.get(capsule_slot).ok_or_else(|| {
            missing(
                format!("capsule slot {capsule_slot:?} has no declared core mass fraction"),
                "Declare the subassembly's core_mass_fraction range and nominal.",
            )
        })?;
        let core_nominal = core.input().at_nominal()?.bounds().lo();
        let balance = self.balance_nominal.as_ref().ok_or_else(|| {
            missing(
                "the CO2 rows need the compiled index balance".into(),
                "Declare target_index with count_water = true.",
            )
        })?;
        let constants = pu_constants()?;
        let mut water = Rational::ZERO;
        let mut iso = None;
        for (name, slot) in spec.slots() {
            match slot.role() {
                Role::Water => water = water.checked_add(spec.amounts()[name])?,
                Role::Isocyanate => iso = Some(name),
                _ => {}
            }
        }
        let iso = iso
            .ok_or_else(|| missing("no isocyanate slot".into(), "Declare the isocyanate slot."))?;
        let nco = self
            .cards
            .get(iso)
            .and_then(|card| card.nco_content())
            .ok_or_else(|| {
                missing(
                    format!("isocyanate slot {iso:?} has no NCO content"),
                    "State nco_pct.",
                )
            })?;
        let nco_pct = nco.input().at_nominal()?.bounds().lo();
        // eq_NCO = m · NCO% / 4201.7 at the labelled nominal.
        let nco_eq = spec.amounts()[iso]
            .checked_mul(nco_pct)?
            .checked_div(constants.m_nco.checked_mul(Rational::integer(100))?)?;
        let water_eq = balance.water_equivalents.lo();
        let other_eq = balance
            .total_active_h_equivalents
            .lo()
            .checked_sub(water_eq)?;
        let two = Rational::integer(2);
        let water_mol = water.checked_div(constants.m_h2o)?;
        let co2_mol_max = min(water_mol, nco_eq.checked_div(two)?);
        let shortfall_mol = nco_eq.checked_sub(other_eq)?.checked_div(two)?;
        let co2_mol_min = max(Rational::ZERO, min(water_mol, shortfall_mol));
        let co2 = RationalInterval::new(
            co2_mol_min.checked_mul(constants.m_co2)?,
            co2_mol_max.checked_mul(constants.m_co2)?,
        )?;
        let feed_total = spec
            .basis_total(FEED)
            .ok_or_else(|| missing("no feed basis".into(), "Compile the recipe."))?;
        let final_mass = point(feed_total).checked_sub(co2)?;
        if final_mass.lo() <= Rational::ZERO {
            return Err(FormulationRefusal::new(
                FormulationCode::CompositionEnclosure,
                format!(
                    "the final mass {final_mass} has a lower bound that is not strictly positive"
                ),
                "No finite fraction is issued over a vanishing denominator; check the water and feed amounts.",
            ));
        }
        let capsule_amount = spec.amounts()[capsule_slot];
        let capsule_fraction = point(capsule_amount).checked_div(final_mass)?;
        let complete = capsule_amount.checked_div(feed_total.checked_sub(co2.hi())?)?;
        let core_fraction = capsule_fraction.checked_mul(core.input().bounds())?;
        let core_fraction_nominal = complete.checked_mul(core_nominal)?;
        let receipts = vec![
            receipt(
                "co2_loss = M_CO2 * [max(0, min(n_water, (eq_nco - eq_other)/2)), min(n_water, eq_nco/2)]",
                vec![
                    named("water", Unit::Grams, QuantityInput::command(water)),
                    named(
                        "eq_nco",
                        Unit::Equivalents,
                        interval_input(point(nco_eq), "commanded isocyanate at nominal NCO")?,
                    ),
                    named(
                        "eq_other_active_h",
                        Unit::Equivalents,
                        interval_input(point(other_eq), "non-water active H at nominals")?,
                    ),
                ],
                co2,
                Unit::Grams,
            ),
            receipt(
                "capsule_fraction = capsule / (feed_total - co2_loss)",
                vec![
                    named(
                        "capsule",
                        Unit::Grams,
                        QuantityInput::command(capsule_amount),
                    ),
                    named(
                        "final_mass",
                        Unit::Grams,
                        interval_input(final_mass, "feed total minus CO2 loss")?,
                    ),
                ],
                capsule_fraction,
                Unit::Dimensionless,
            ),
            receipt(
                "core_fraction = capsule_fraction * core_mass_fraction",
                vec![
                    named(
                        "capsule_fraction",
                        Unit::Dimensionless,
                        interval_input(capsule_fraction, "derived capsule fraction")?,
                    ),
                    named(
                        "core_mass_fraction",
                        Unit::Dimensionless,
                        core.input().clone(),
                    ),
                ],
                core_fraction,
                Unit::Dimensionless,
            ),
        ];
        Ok(FinalAfterCo2Rows {
            assumption: "H2O + 2 NCO -> urea + CO2; no evaporation; lower CO2 bound puts the whole NCO shortfall at the \
                         commanded index on water, upper bound converts all water (capped by the NCO available); \
                         datasheet inputs at their labelled nominals (§31.6)",
            co2_loss: co2,
            final_mass,
            capsule_fraction,
            capsule_fraction_complete_conversion: complete,
            core_fraction,
            core_fraction_nominal,
            receipts,
        })
    }
}

fn min(a: Rational, b: Rational) -> Rational {
    if a <= b { a } else { b }
}
fn max(a: Rational, b: Rational) -> Rational {
    if a >= b { a } else { b }
}

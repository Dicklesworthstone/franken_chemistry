//! Bind the PU arithmetic kernel to an identified, complete commanded recipe.
//!
//! The caller declares one explicit batch mass and the active-hydrogen channel
//! (or an exclusion with a rationale) for each positive non-water/non-isocyanate
//! slot. Roles do not establish chemistry. Properties apply to the supplied slot
//! masses on the caller's declared basis; hidden functional sites, moisture
//! corrections to reported properties, and disjointness remain declarations.
//!
//! Residual water means participating moisture already contained in the other
//! ingredient masses, excluding all explicitly commanded `Role::Water` slots.
//! A water-role opaque grade declares that its entire mass is ordinary water.
//! A structured ingredient must identify ordinary neutral, unlabelled water.
//! Residual water is added to those slots once for equivalent accounting, never to the batch
//! mass. This does not predict evaporation, reaction extent, cure or performance.
//! All results are conditional arithmetic over supplied intervals, unadmitted.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use crate::recipe::{FormulationId, FormulationSpec, IngredientRef, Role};
use crate::{
    AcidConvention, AcidInput, AcidNumber, ConversionReceipt, EquivalentInput, EquivalentWeight,
    IsocyanateIndex, MAX_SLOTS, NcoContent, OhNumber, PolyolInput, PuBalance, PuRecipe,
    QuantityInput, Unit, compile_pu_with_slots, invalid, label, named, nonnegative, receipt,
};

/// Explicit chemistry assumptions bound by slot name to a formulation.
///
/// OH, equivalent-weight, acid and inactive maps are disjoint. An ingredient
/// with several active-site families needs one declared total equivalent weight
/// here; overlapping per-slot channels are refused rather than double-counted.
/// `inactive` is an accounting exclusion, not proof of chemical inertness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuBinding {
    /// Pins the ingredient/spec revisions, roles and composition these inputs describe.
    /// Uniform batch scaling and equivalent entry bases preserve this identity.
    pub expected_formulation: FormulationId,
    pub isocyanate_slot: String,
    pub nco_content: NcoContent,
    pub target_index: IsocyanateIndex,
    pub hydroxyl: BTreeMap<String, OhNumber>,
    pub active_h: BTreeMap<String, EquivalentWeight>,
    pub acids: BTreeMap<String, AcidNumber>,
    pub acid_convention: AcidConvention,
    pub inactive: BTreeMap<String, String>,
    /// Required, including explicit zero. Excludes separately commanded water.
    pub residual_water_g: Option<QuantityInput>,
}

/// An immutable arithmetic result with the complete recipe and input binding.
///
/// `supplied_index` describes the commanded dose under the declared property
/// ranges; it is not achieved conversion. The required-dose interval remains
/// separate. No endpoint or midpoint is chosen as a new manufacturing command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundPuBalance {
    formulation: FormulationSpec,
    formulation_id: FormulationId,
    batch_mass_g: Rational,
    slot_masses_g: BTreeMap<String, Rational>,
    binding: PuBinding,
    commanded_water_mass_g: Rational,
    water_receipt: ConversionReceipt,
    kernel_recipe: PuRecipe,
    balance: PuBalance,
    active_h_by_slot: BTreeMap<String, RationalInterval>,
    supplied_isocyanate_mass_g: Rational,
    supplied_index: RationalInterval,
    supplied_index_receipt: ConversionReceipt,
}

impl BoundPuBalance {
    pub fn formulation(&self) -> &FormulationSpec {
        &self.formulation
    }
    pub fn formulation_id(&self) -> FormulationId {
        self.formulation_id
    }
    pub fn batch_mass_g(&self) -> Rational {
        self.batch_mass_g
    }
    pub fn slot_masses_g(&self) -> &BTreeMap<String, Rational> {
        &self.slot_masses_g
    }
    pub fn binding(&self) -> &PuBinding {
        &self.binding
    }
    pub fn commanded_water_mass_g(&self) -> Rational {
        self.commanded_water_mass_g
    }
    pub fn water_receipt(&self) -> &ConversionReceipt {
        &self.water_receipt
    }
    pub fn kernel_recipe(&self) -> &PuRecipe {
        &self.kernel_recipe
    }
    pub fn balance(&self) -> &PuBalance {
        &self.balance
    }
    /// Nonwater active-H capacities by recipe slot, under the declared acid convention.
    pub fn active_h_by_slot(&self) -> &BTreeMap<String, RationalInterval> {
        &self.active_h_by_slot
    }
    pub fn supplied_isocyanate_mass_g(&self) -> Rational {
        self.supplied_isocyanate_mass_g
    }
    pub fn supplied_index(&self) -> RationalInterval {
        self.supplied_index
    }
    pub fn supplied_index_receipt(&self) -> &ConversionReceipt {
        &self.supplied_index_receipt
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

/// Evaluate an existing recipe at an explicit total commanded mass in grams.
///
/// Masses are `feed_fraction * batch_mass_g` for every entry basis, including
/// pphp and mass fractions. This is an explicit scaling of a composition; it
/// does not reinterpret pphp numbers as a measured batch or overwrite the
/// original entry trace. An explicitly zero isocyanate dose is permitted and
/// yields a zero supplied index while retaining the nonzero required dose.
pub fn compile_bound_pu(
    formulation: &FormulationSpec,
    batch_mass_g: Rational,
    binding: &PuBinding,
) -> Result<BoundPuBalance> {
    let formulation_id = formulation.id()?;
    if binding.expected_formulation != formulation_id {
        return Err(invalid(
            "PU properties are bound to a different formulation identity",
            "Recheck the ingredient specifications, roles and composition, then explicitly rebind the properties to the intended formulation; matching slot names do not establish matching material revisions.",
        ));
    }
    if batch_mass_g <= Rational::ZERO {
        return Err(invalid(
            "the commanded PU batch mass must be strictly positive",
            "Supply the total commanded batch mass in grams explicitly; entry ratios do not establish a physical batch size.",
        ));
    }
    label(&binding.isocyanate_slot, "isocyanate slot")?;
    let isocyanate_slots: Vec<_> = formulation
        .slots()
        .iter()
        .filter(|(_, slot)| slot.role() == Role::Isocyanate)
        .map(|(name, _)| name.as_str())
        .collect();
    if isocyanate_slots.as_slice() != [binding.isocyanate_slot.as_str()] {
        return Err(invalid(
            "the PU binding requires exactly one declared isocyanate slot matching its name",
            "Bind the formulation's single isocyanate slot to its NCO-content range; multiple isocyanate grades require a separately specified mixture model.",
        ));
    }
    let channel_count = binding
        .hydroxyl
        .len()
        .saturating_add(binding.active_h.len())
        .saturating_add(binding.acids.len())
        .saturating_add(binding.inactive.len());
    if channel_count > MAX_SLOTS {
        return Err(invalid(
            "too many PU slot declarations",
            "Declare at most one accounting channel per recipe slot.",
        ));
    }
    let mut accounted = BTreeSet::new();
    for name in binding
        .hydroxyl
        .keys()
        .chain(binding.active_h.keys())
        .chain(binding.acids.keys())
        .chain(binding.inactive.keys())
    {
        let slot = formulation.slots().get(name).ok_or_else(|| invalid(
            format!("PU input refers to undeclared slot {name:?}"),
            "Use exact slot names from the bound formulation; property aliases are not matched by guesswork.",
        ))?;
        if matches!(slot.role(), Role::Water | Role::Isocyanate) {
            return Err(invalid(
                format!(
                    "slot {name:?} is already accounted through its water or isocyanate channel"
                ),
                "Keep water and isocyanate slots out of OH, equivalent-weight, acid and inactive maps; their contributions are counted exactly once.",
            ));
        }
        if !accounted.insert(name.as_str()) {
            return Err(invalid(
                format!("slot {name:?} appears in more than one PU accounting channel"),
                "Declare one disjoint channel per ingredient; use a sourced total equivalent weight when multiple functional-site families must be counted.",
            ));
        }
    }
    for (name, rationale) in &binding.inactive {
        label(
            rationale,
            &format!("accounting exclusion rationale for {name}"),
        )?;
    }
    let slot_masses_g = formulation
        .feed()
        .fractions()
        .iter()
        .map(|(name, fraction)| Ok((name.clone(), fraction.checked_mul(batch_mass_g)?)))
        .collect::<Result<BTreeMap<_, _>>>()?;
    for (name, slot) in formulation.slots() {
        if slot_masses_g[name] > Rational::ZERO
            && !matches!(slot.role(), Role::Water | Role::Isocyanate)
            && !accounted.contains(name.as_str())
        {
            return Err(invalid(
                format!("positive recipe slot {name:?} has no PU accounting declaration"),
                "Supply OH, total active-H equivalent weight or acid number, or explicitly exclude the slot with a rationale; role names alone do not establish its chemistry.",
            ));
        }
    }
    let residual = binding.residual_water_g.as_ref().ok_or_else(|| Refusal::new(
        RefusalCode::UnstatedUncertainty,
        "residual moisture accounting is missing from the bound recipe",
        "Declare participating residual water excluding the explicit water slots, with source and bounds; explicit zero is a dry assumption, not a measurement.",
    ))?;
    nonnegative(residual.bounds().lo(), "residual water mass")?;
    let mut commanded_water_mass_g = Rational::ZERO;
    let mut water_inputs = Vec::new();
    for (name, slot) in formulation.slots() {
        if slot.role() == Role::Water {
            // Molecular graph equality folds ordinary attached hydrogens and
            // preserves isotope labels, charges, bonds and disconnected species.
            match slot.ingredient() {
                IngredientRef::OpaqueGrade(_) => {}
                IngredientRef::Molecule(molecule)
                    if *molecule == fchem_molgraph::smiles::parse("O")? => {}
                _ => {
                    return Err(invalid(
                        format!(
                            "water slot {name:?} does not identify the ordinary H2O molecule required by PU-CONV-1"
                        ),
                        "Supply neutral, unlabelled water, or account for water in another ingredient through its declared residual participating moisture.",
                    ));
                }
            }
            let mass = slot_masses_g[name];
            commanded_water_mass_g = commanded_water_mass_g.checked_add(mass)?;
            water_inputs.push(named(
                format!("{name}.commanded_water_mass"),
                Unit::Grams,
                QuantityInput::command(mass),
            ));
        }
    }
    let non_water_mass_g = batch_mass_g.checked_sub(commanded_water_mass_g)?;
    if residual.bounds().hi() > non_water_mass_g {
        return Err(invalid(
            "residual water exceeds the remaining commanded ingredient mass",
            "Express residual moisture in grams within the other supplied ingredient masses; exclude separately commanded water and do not add a second batch mass.",
        ));
    }
    let total_water_bounds =
        RationalInterval::point(commanded_water_mass_g).checked_add(residual.bounds())?;
    ensure_water_and_nco_fit(
        total_water_bounds.hi(),
        slot_masses_g[&binding.isocyanate_slot],
        &binding.nco_content,
        batch_mass_g,
    )?;
    water_inputs.push(named(
        "residual_participating_water",
        Unit::Grams,
        residual.clone(),
    ));
    let water_receipt = receipt(
        "total_water_g = sum(commanded water slot masses) + residual_water_g; residual already contained in other slot masses; opaque water-role grades are declared wholly ordinary H2O",
        water_inputs,
        total_water_bounds,
        Unit::Grams,
    );
    let total_water = QuantityInput::derived(
        total_water_bounds,
        "derived from commanded water slots plus residual moisture; original inputs retained in bound PU water receipt",
    )?;
    let kernel_recipe = PuRecipe {
        polyols: binding
            .hydroxyl
            .iter()
            .map(|(name, value)| PolyolInput {
                name: name.clone(),
                mass_g: slot_masses_g[name],
                oh_number: value.clone(),
            })
            .collect(),
        additional_active_h: binding
            .active_h
            .iter()
            .map(|(name, value)| EquivalentInput {
                name: name.clone(),
                mass_g: slot_masses_g[name],
                equivalent_weight: value.clone(),
            })
            .collect(),
        acids: binding
            .acids
            .iter()
            .map(|(name, value)| AcidInput {
                name: name.clone(),
                mass_g: slot_masses_g[name],
                acid_number: value.clone(),
            })
            .collect(),
        acid_convention: binding.acid_convention,
        water_g: Some(total_water),
        nco_content: binding.nco_content.clone(),
        target_index: binding.target_index,
    };
    let (balance, active_h_by_slot) = compile_pu_with_slots(&kernel_recipe)?;
    let supplied_isocyanate_mass_g = slot_masses_g[&binding.isocyanate_slot];
    let supplied_index = RationalInterval::point(supplied_isocyanate_mass_g)
        .checked_div(balance.nco_equivalent_weight)?
        .checked_div(balance.total_active_h_equivalents)?
        .checked_mul(RationalInterval::point(Rational::integer(100)))?;
    let supplied_index_receipt = receipt(
        "supplied_index = 100 * (supplied_isocyanate_mass_g / ew_nco) / total_active_h_equivalents",
        vec![
            named(
                "supplied_isocyanate_mass",
                Unit::Grams,
                QuantityInput::command(supplied_isocyanate_mass_g),
            ),
            named(
                "nco_content",
                Unit::MassPercent,
                binding.nco_content.input().clone(),
            ),
            named(
                "total_active_h_equivalents",
                Unit::Equivalents,
                QuantityInput::derived(
                    balance.total_active_h_equivalents,
                    "derived by the retained PU kernel recipe and conversion receipts under the declared acid convention",
                )?,
            ),
        ],
        supplied_index,
        Unit::Index,
    );
    Ok(BoundPuBalance {
        formulation: formulation.clone(),
        formulation_id,
        batch_mass_g,
        slot_masses_g,
        binding: binding.clone(),
        commanded_water_mass_g,
        water_receipt,
        kernel_recipe,
        balance,
        active_h_by_slot,
        supplied_isocyanate_mass_g,
        supplied_index,
        supplied_index_receipt,
    })
}

/// Both are masses already inside the input stream. Under the declared box
/// their maxima can occur together, and water contains no NCO groups.
pub(crate) fn ensure_water_and_nco_fit(
    water_upper_g: Rational,
    isocyanate_g: Rational,
    nco: &NcoContent,
    available_g: Rational,
) -> Result<()> {
    let nco_fraction_hi = nco
        .input()
        .bounds()
        .hi()
        .checked_div(Rational::integer(100))?;
    let nco_upper_g = isocyanate_g.checked_mul(nco_fraction_hi)?;
    if water_upper_g.checked_add(nco_upper_g)? > available_g {
        return Err(Refusal::new(
            RefusalCode::CompositionEnclosure,
            format!(
                "water ({water_upper_g} g) and NCO groups ({nco_upper_g} g) exceed the available {available_g} g at the declared upper corner"
            ),
            "Reconcile the moisture and as-supplied NCO-content bounds with the mass available to the reacting ingredients. Provide a joint support if their upper endpoints cannot occur together.",
        ));
    }
    Ok(())
}

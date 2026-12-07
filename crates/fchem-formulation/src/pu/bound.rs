//! Bind the PU arithmetic kernel to an identified, complete commanded recipe
//! (harmonized from `origin/main` `3857128`..`b2f4bfa`).

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

use crate::MAX_SLOTS;
use crate::design::FormulationId;
use crate::equivalents::{ConversionReceipt, receipt};
use crate::formulation::{IngredientRef, Role};
use crate::pu::{
    AcidConvention, AcidInput, EquivalentInput, PolyolInput, PuBalance, PuRecipe,
    compile_pu_for_recipe_sites,
};
use crate::recipe::FormulationSpec;
use crate::units::{
    AcidNumber, EquivalentWeight, IsocyanateIndex, NcoContent, OhNumber, QuantityInput, Unit,
    invalid, label, named, nonnegative,
};

/// Explicit chemistry assumptions bound by physical slot name to a formulation.
/// OH and COOH may describe disjoint site families on the same ingredient. A
/// total active-H equivalent weight excludes both component-site channels, and
/// an inactive declaration excludes every reactive channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuBinding {
    pub expected_formulation: FormulationId,
    pub isocyanate_slot: String,
    pub nco_content: NcoContent,
    pub target_index: IsocyanateIndex,
    pub hydroxyl: BTreeMap<String, OhNumber>,
    pub active_h: BTreeMap<String, EquivalentWeight>,
    pub acids: BTreeMap<String, AcidNumber>,
    pub acid_convention: AcidConvention,
    pub inactive: BTreeMap<String, String>,
    pub residual_water_g: Option<QuantityInput>,
}

/// An immutable arithmetic result with the complete recipe and input binding.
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
    /// Retained, individually labelled functional-site inputs. A physical slot
    /// with both OH and COOH has two contributions, so this may exceed the
    /// unbound public kernel's 64-row cap. Replay the complete bound declaration
    /// through [`compile_bound_pu`], which validates the physical-slot limit.
    pub fn kernel_recipe(&self) -> &PuRecipe {
        &self.kernel_recipe
    }
    pub fn balance(&self) -> &PuBalance {
        &self.balance
    }
    /// Total counted active-H demand under each original physical slot name;
    /// disjoint OH and included COOH sites are summed without duplicating mass.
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

/// Compile a complete commanded PU balance bound to an identified formulation and batch mass.
pub fn compile_bound_pu(
    formulation: &FormulationSpec,
    batch_mass_g: Rational,
    binding: &PuBinding,
) -> Result<BoundPuBalance> {
    let formulation_id = formulation.id();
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
    if channel_count > 2 * MAX_SLOTS {
        return Err(invalid(
            "too many PU slot declarations",
            "Use at most 64 physical recipe slots, with at most the disjoint OH and COOH channels on any one slot.",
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
        let slot = formulation.slots().get(name).ok_or_else(|| {
            invalid(
                format!("PU input refers to undeclared slot {name:?}"),
                "Use exact slot names from the bound formulation; property aliases are not matched by guesswork.",
            )
        })?;
        if matches!(slot.role(), Role::Water | Role::Isocyanate) {
            return Err(invalid(
                format!(
                    "slot {name:?} is already accounted through its water or isocyanate channel"
                ),
                "Keep water and isocyanate slots out of OH, equivalent-weight, acid and inactive maps; their contributions are counted exactly once.",
            ));
        }
        accounted.insert(name.as_str());
    }
    for name in &accounted {
        let has_oh = binding.hydroxyl.contains_key(*name);
        let has_active_h = binding.active_h.contains_key(*name);
        let has_acid = binding.acids.contains_key(*name);
        if has_active_h && (has_oh || has_acid) {
            return Err(invalid(
                format!(
                    "slot {name:?} declares a total active-H equivalent weight together with OH or acid capacity"
                ),
                "Use either the total active-H equivalent weight or disjoint OH and COOH site capacities; the same hydrogen sites cannot be counted twice.",
            ));
        }
        if binding.inactive.contains_key(*name) && (has_oh || has_active_h || has_acid) {
            return Err(invalid(
                format!("slot {name:?} is declared both inactive and reactive"),
                "Use an explicit inactive rationale only when no reactive accounting channel is declared for that slot.",
            ));
        }
    }
    for (name, rationale) in &binding.inactive {
        label(
            rationale,
            &format!("accounting exclusion rationale for {name}"),
        )?;
    }
    let feed = formulation.basis("feed").ok_or_else(|| {
        invalid(
            "the formulation has no derived feed simplex",
            "Compile or construct the formulation before binding PU stoichiometry.",
        )
    })?;
    let slot_masses_g = feed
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
    let residual = binding.residual_water_g.as_ref().ok_or_else(|| {
        Refusal::new(
            RefusalCode::UnstatedUncertainty,
            "residual moisture accounting is missing from the bound recipe",
            "Declare participating residual water excluding the explicit water slots, with source and bounds; explicit zero is a dry assumption, not a measurement.",
        )
    })?;
    nonnegative(residual.bounds().lo(), "residual water mass")?;
    let water_molecule_id = fchem_molgraph::read_smiles("O")
        .and_then(|m| m.id())
        .map_err(|e| {
            invalid(
                format!("internal ordinary water graph failed: {e}"),
                "Report internal H2O molecule perception defect.",
            )
        })?;
    let mut commanded_water_mass_g = Rational::ZERO;
    let mut water_inputs = Vec::new();
    for (name, slot) in formulation.slots() {
        if slot.role() == Role::Water {
            match slot.ingredient() {
                IngredientRef::OpaqueGrade(_) => {}
                IngredientRef::Molecule(mol_id) if *mol_id == water_molecule_id => {}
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
    let total_water = QuantityInput::specified(
        total_water_bounds,
        "derived from commanded water slots plus residual moisture; original inputs retained in bound PU water receipt",
    )?;
    // Qualify every contribution only when two site families share a physical
    // slot. Ordinal + family is injective even if a user names another slot like
    // one of our generated labels. Ordinary one-channel bindings keep their
    // exact existing labels and receipts.
    let qualify_sites = binding
        .hydroxyl
        .keys()
        .any(|name| binding.acids.contains_key(name));
    let slot_ordinals: BTreeMap<&str, usize> = formulation
        .slots()
        .keys()
        .enumerate()
        .map(|(ordinal, name)| (name.as_str(), ordinal))
        .collect();
    let site_name = |name: &str, family: &str| {
        if !qualify_sites {
            return name.to_owned();
        }
        let site = format!("slot:{:02}:{family}", slot_ordinals[name]);
        if site.len() + 1 + name.len() <= crate::units::MAX_LABEL_BYTES {
            format!("{site}:{name}")
        } else {
            site
        }
    };
    let site_slots: BTreeMap<_, _> = binding
        .hydroxyl
        .keys()
        .map(|name| (site_name(name, "OH"), name.as_str()))
        .chain(
            binding
                .active_h
                .keys()
                .map(|name| (site_name(name, "active-H"), name.as_str())),
        )
        .chain(
            binding
                .acids
                .keys()
                .map(|name| (site_name(name, "COOH"), name.as_str())),
        )
        .collect();
    let kernel_recipe = PuRecipe {
        polyols: binding
            .hydroxyl
            .iter()
            .map(|(name, value)| PolyolInput {
                name: site_name(name, "OH"),
                mass_g: slot_masses_g[name],
                oh_number: value.clone(),
            })
            .collect(),
        additional_active_h: binding
            .active_h
            .iter()
            .map(|(name, value)| EquivalentInput {
                name: site_name(name, "active-H"),
                mass_g: slot_masses_g[name],
                equivalent_weight: value.clone(),
            })
            .collect(),
        acids: binding
            .acids
            .iter()
            .map(|(name, value)| AcidInput {
                name: site_name(name, "COOH"),
                mass_g: slot_masses_g[name],
                acid_number: value.clone(),
            })
            .collect(),
        acid_convention: binding.acid_convention,
        water_g: Some(total_water),
        nco_content: binding.nco_content.clone(),
        target_index: binding.target_index,
    };
    let (balance, site_demands) = compile_pu_for_recipe_sites(&kernel_recipe)?;
    let mut active_h_by_slot = BTreeMap::new();
    for (site, demand) in site_demands {
        let slot = site_slots[&site].to_owned();
        let total = active_h_by_slot
            .entry(slot)
            .or_insert(RationalInterval::point(Rational::ZERO));
        *total = total.checked_add(demand)?;
    }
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
                QuantityInput::specified(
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

/// Check that upper water and NCO group masses fit within the available batch mass.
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
            RefusalCode::CompositionUnclosed,
            format!(
                "water ({water_upper_g} g) and NCO groups ({nco_upper_g} g) exceed the available {available_g} g at the declared upper corner"
            ),
            "Reconcile the moisture and as-supplied NCO-content bounds with the mass available to the reacting ingredients.",
        ));
    }
    Ok(())
}

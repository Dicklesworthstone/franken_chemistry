//! Bind the ideal A–B model to one selected property realization of a PU recipe.
//!
//! Active-H slots are family A and the supplied isocyanate is family B.
//! Functionality comes from a separate sourced declaration. The mass basis is
//! the participating precursor inventory. Excluded feed is reported separately.
//! Water is an explicitly chosen abstract bifunctional linker in this model.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::Role;
use fchem_formulation::pu::bound::BoundPuBalance;
use fchem_formulation::{QuantityInput, pu_constants};

use crate::input::MAX_FUNCTIONALITY;
use crate::{NetworkInput, NetworkSpecies, domain};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionalityBin {
    pub functionality: u32,
    pub number_fraction: Rational,
    pub mass_fraction: Rational,
}

/// Both population weights are explicit, so a broad functionality distribution
/// does not silently assert equal molecular masses or use mass to weight groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionalityProfile {
    bins: Vec<FunctionalityBin>,
    number_average: Rational,
    source: String,
}

impl FunctionalityProfile {
    pub fn new(mut bins: Vec<FunctionalityBin>, source: impl Into<String>) -> Result<Self> {
        let source = source.into();
        if source.trim().is_empty()
            || source.len() > 512
            || bins.is_empty()
            || bins.len() > MAX_FUNCTIONALITY as usize + 1
        {
            return Err(domain(
                "functionality needs a nonempty bounded distribution and source",
                "Provide number and mass fractions for each functionality, with its specification or assay source.",
            ));
        }
        bins.sort_by_key(|b| b.functionality);
        let mut seen = BTreeSet::new();
        let mut number_sum = Rational::ZERO;
        let mut mass_sum = Rational::ZERO;
        let mut average = Rational::ZERO;
        for b in &bins {
            if b.functionality > MAX_FUNCTIONALITY
                || !seen.insert(b.functionality)
                || b.number_fraction < Rational::ZERO
                || b.mass_fraction < Rational::ZERO
                || b.number_fraction.is_zero() != b.mass_fraction.is_zero()
            {
                return Err(domain(
                    "functionality bins have inconsistent counts, masses or duplicate functionality",
                    "Use one bin per functionality in 0..=64, with nonnegative number and mass fractions vanishing together.",
                ));
            }
            number_sum = number_sum.checked_add(b.number_fraction)?;
            mass_sum = mass_sum.checked_add(b.mass_fraction)?;
            average = average.checked_add(
                b.number_fraction
                    .checked_mul(Rational::integer(b.functionality.into()))?,
            )?;
        }
        if number_sum != Rational::ONE || mass_sum != Rational::ONE || average.is_zero() {
            return Err(domain(
                "number and mass fractions must each close to one with positive mean functionality",
                "Normalize both supplied distributions exactly and include the participating molecular population.",
            ));
        }
        Ok(Self {
            bins,
            number_average: average,
            source,
        })
    }

    pub fn uniform(functionality: u32, source: impl Into<String>) -> Result<Self> {
        Self::new(
            vec![FunctionalityBin {
                functionality,
                number_fraction: Rational::ONE,
                mass_fraction: Rational::ONE,
            }],
            source,
        )
    }
    pub fn bins(&self) -> &[FunctionalityBin] {
        &self.bins
    }
    pub fn number_average(&self) -> Rational {
        self.number_average
    }
    pub fn source(&self) -> &str {
        &self.source
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterNetworkModel {
    /// Idealized connectivity equivalent to an A2 precursor. The precursor
    /// mass basis retains the original water mass and models no CO2 escape.
    BifunctionalLinker,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkBinding {
    pub functionality: BTreeMap<String, FunctionalityProfile>,
    /// Explicit point selection in each non-singleton slot-equivalent interval.
    /// Singleton capacities can be read directly from the bound PU calculation.
    pub selected_equivalents: BTreeMap<String, Rational>,
    /// Residual water already inside named non-water slots, on the same batch.
    /// The sum selects a point in the PU binding's residual-water interval.
    /// A ranged interval requires an explicit attribution, even when selecting
    /// zero; only an exactly zero support may omit this declaration.
    pub residual_water_by_slot_g: BTreeMap<String, Rational>,
    pub water_model: Option<WaterNetworkModel>,
    pub conversion_a: QuantityInput,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundNetwork {
    pu: BoundPuBalance,
    binding: NetworkBinding,
    input: NetworkInput,
    selected_equivalents: BTreeMap<String, Rational>,
    species_slots: BTreeMap<String, String>,
    excluded_mass_g: BTreeMap<String, Rational>,
    water_mass_g: Rational,
}

impl BoundNetwork {
    pub fn pu(&self) -> &BoundPuBalance {
        &self.pu
    }
    pub fn binding(&self) -> &NetworkBinding {
        &self.binding
    }
    pub fn input(&self) -> &NetworkInput {
        &self.input
    }
    pub fn selected_equivalents(&self) -> &BTreeMap<String, Rational> {
        &self.selected_equivalents
    }
    pub fn species_slots(&self) -> &BTreeMap<String, String> {
        &self.species_slots
    }
    pub fn excluded_mass_g(&self) -> &BTreeMap<String, Rational> {
        &self.excluded_mass_g
    }
    pub fn water_mass_g(&self) -> Rational {
        self.water_mass_g
    }
}

fn select(
    slot: &str,
    support: RationalInterval,
    selections: &BTreeMap<String, Rational>,
) -> Result<Rational> {
    let value = match selections.get(slot).copied() {
        Some(value) => value,
        None if support.lo() == support.hi() => support.lo(),
        None => {
            return Err(domain(
                format!("slot {slot:?} needs an explicit equivalent-count selection"),
                "Choose a property realization in this slot's PU equivalent interval; conversion bounds are propagated separately.",
            ));
        }
    };
    if !support.contains(value) {
        return Err(domain(
            format!("selected equivalents for {slot:?} lie outside the bound property support"),
            "Use a value within the retained PU interval, or bind a revised property declaration.",
        ));
    }
    Ok(value)
}

/// Every selected capacity stays inside its original property interval, and
/// molecular counts are computed using number-average functionality. Mass
/// weights enter only the sol inventory. Full property-box propagation needs a
/// separate network uncertainty solver and is not inferred from one selection.
pub fn compile_bound_network(
    pu: &BoundPuBalance,
    binding: &NetworkBinding,
) -> Result<BoundNetwork> {
    let mut moisture = Rational::ZERO;
    for (name, water) in &binding.residual_water_by_slot_g {
        let slot = pu.formulation().slots().get(name).ok_or_else(|| {
            domain(
                "residual water references an unknown slot",
                "Attribute residual water to an existing non-water ingredient.",
            )
        })?;
        if slot.role() == Role::Water
            || *water < Rational::ZERO
            || *water > pu.slot_masses_g()[name]
        {
            return Err(domain(
                "residual water must fit inside its non-water ingredient",
                "Declare nonnegative moisture masses within each named supplied ingredient.",
            ));
        }
        moisture = moisture.checked_add(*water)?;
    }
    let residual_support = pu
        .binding()
        .residual_water_g
        .as_ref()
        .ok_or_else(|| {
            domain(
                "the PU binding lacks residual-water accounting",
                "Compile the complete PU binding first.",
            )
        })?
        .bounds();
    if residual_support.lo() != residual_support.hi() && binding.residual_water_by_slot_g.is_empty()
    {
        return Err(domain(
            "a ranged PU residual-water support needs an explicit per-slot residual-water selection",
            "Attribute a supported moisture realization to its non-water carrier slots. Selecting the dry endpoint requires an explicit zero attribution; an absent selection is not a dry-batch declaration.",
        ));
    }
    if !residual_support.contains(moisture) {
        return Err(domain(
            "attributed moisture lies outside the bound PU water support",
            "Attribute the selected residual-water mass to its carrier slots, without adding feed mass.",
        ));
    }
    let water_mass_g = pu.commanded_water_mass_g().checked_add(moisture)?;
    if !water_mass_g.is_zero() && binding.water_model != Some(WaterNetworkModel::BifunctionalLinker)
    {
        return Err(domain(
            "participating water requires an explicit network connectivity model",
            "Declare bifunctional-linker for the ideal precursor model, or use a reaction-specific network provider.",
        ));
    }
    let iso = &pu.binding().isocyanate_slot;
    let mut allowed = pu.active_h_by_slot().clone();
    allowed.insert(
        iso.clone(),
        RationalInterval::point(pu.supplied_isocyanate_mass_g())
            .checked_div(pu.balance().nco_equivalent_weight)?,
    );
    if binding
        .selected_equivalents
        .keys()
        .any(|name| !allowed.contains_key(name))
    {
        return Err(domain(
            "a selected equivalent count has no matching PU property channel",
            "Select equivalents only for an active-H slot or the supplied isocyanate.",
        ));
    }
    let mut selected = BTreeMap::new();
    let mut species_slots = BTreeMap::new();
    let mut excluded_mass_g = BTreeMap::new();
    let mut used_profiles = BTreeSet::new();
    let mut a = Vec::new();
    let mut b = Vec::new();
    for (index, (name, slot)) in pu.formulation().slots().iter().enumerate() {
        if slot.role() == Role::Water {
            continue;
        }
        let mass = pu.slot_masses_g()[name].checked_sub(
            binding
                .residual_water_by_slot_g
                .get(name)
                .copied()
                .unwrap_or(Rational::ZERO),
        )?;
        let eq = match allowed.get(name) {
            Some(support) => {
                let value = select(name, *support, &binding.selected_equivalents)?;
                selected.insert(name.clone(), value);
                value
            }
            None => Rational::ZERO,
        };
        if name == iso && eq.checked_mul(pu_constants()?.m_nco)? > mass {
            return Err(domain(
                "selected NCO groups exceed the isocyanate mass after attributed moisture",
                "Reconcile the selected NCO assay and water in the supplied isocyanate before modeling its molecular population.",
            ));
        }
        if eq.is_zero() {
            excluded_mass_g.insert(name.clone(), mass);
            continue;
        }
        let profile = binding.functionality.get(name).ok_or_else(|| domain(
            format!("reactive slot {name:?} has no functionality distribution"),
            "Declare the number and mass distribution from the molecular population or supplier specification."))?;
        used_profiles.insert(name);
        let molecules = eq.checked_div(profile.number_average())?;
        for bin in profile.bins() {
            let species_name = format!("slot-{index}/f-{}", bin.functionality);
            let amount_mol = molecules.checked_mul(bin.number_fraction)?;
            let mass_g = mass.checked_mul(bin.mass_fraction)?;
            if name == iso {
                let groups = amount_mol.checked_mul(Rational::integer(bin.functionality.into()))?;
                if groups.checked_mul(pu_constants()?.m_nco)? > mass_g {
                    return Err(domain(
                        format!(
                            "NCO groups exceed the mass of isocyanate functionality bin {}",
                            bin.functionality
                        ),
                        "Reconcile each isocyanate bin's number and mass fractions with its NCO-group mass before modeling its molecular population.",
                    ));
                }
            }
            let species =
                NetworkSpecies::new(&species_name, bin.functionality, amount_mol, mass_g)?;
            species_slots.insert(species_name, name.clone());
            if name == iso {
                b.push(species);
            } else {
                a.push(species);
            }
        }
    }
    if binding
        .functionality
        .keys()
        .any(|name| !used_profiles.contains(name))
    {
        return Err(domain(
            "a functionality profile does not describe a participating positive-capacity slot",
            "Attach each profile to exactly one positive-capacity slot in this selected PU realization.",
        ));
    }
    if !water_mass_g.is_zero() {
        let water_eq = water_mass_g.checked_div(pu_constants()?.ew_water)?;
        a.push(NetworkSpecies::new(
            "participating-water",
            2,
            water_eq.checked_div(Rational::integer(2))?,
            water_mass_g,
        )?);
    }
    let input = NetworkInput::new(a, b, binding.conversion_a.clone())?;
    let excluded = excluded_mass_g
        .values()
        .try_fold(Rational::ZERO, |sum, mass| sum.checked_add(*mass))?;
    if input.total_mass_g().checked_add(excluded)? != pu.batch_mass_g() {
        return Err(domain(
            "network precursor and excluded masses do not close to the commanded batch",
            "Reconcile the moisture attribution and the participating precursor basis.",
        ));
    }
    Ok(BoundNetwork {
        pu: pu.clone(),
        binding: binding.clone(),
        input,
        selected_equivalents: selected,
        species_slots,
        excluded_mass_g,
        water_mass_g,
    })
}

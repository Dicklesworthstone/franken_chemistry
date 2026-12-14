//! Recipe-bound thermal feedback and the capacity available on a later melting scan.
//!
//! A selected physical realization is explicit and retained beside its original
//! supports. Crystallization DSC supplies the exotherm; the separate melting DSC
//! supplies the next-melt inventory. Neither is silently substituted for the other.
//! The whole article's sensible capacity follows its final mass and a sourced
//! specific capacity. Class melting shares are independent of exotherm shares.

pub mod weighed;

use std::collections::BTreeMap;

use fchem_elements::enclosure::Interval;
use fchem_elements::molar_mass::outward as interval_enclosure;
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{
    CoreDscCard, DscBranch, DscScan, FoamComposition, FoamGasSupport, FoamRealization,
    LatentEnclosure, PcmJointState, PcmLatentBudget, PcmLatentSegment, QuantityInput,
    SpecRevisionRef,
};

use crate::domain;
use crate::pcm_coupled::{
    CoupledBathStage, CoupledControls, CoupledPopulation, CoupledRecharge, CoupledTrace,
    FiniteBath, FiniteBathRecharge, FiniteBathStage, coupled_recharge,
    coupled_recharge_finite_bath,
};
use crate::pcm_inventory::{AvailableMeltingCapacity, PopulationMaterialBinding};
use crate::pcm_population::{finite, label};

/// A declared evaluation within the original physical supports. A point is not
/// the uncertainty of the recipe, and never replaces its original bounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupledRecipePoint {
    pub escaped_co2_mass_g: Rational,
    pub capsule_core_share: Rational,
    pub crystallization_enthalpy_j_per_g_core: Rational,
    pub sensible_heat_capacity_j_per_g_k: Rational,
    pub source: String,
}

/// Select gas loss, core share and melting heat together. The cooling heat
/// and sensible capacity still require their own independent selections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentThermalPoint {
    pub coordinate: Rational,
    pub crystallization_enthalpy_j_per_g_core: Rational,
    pub sensible_heat_capacity_j_per_g_k: Rational,
    pub source: String,
}

/// Retained alongside the original melting card for conditional replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeltingSegmentSelection {
    pub start: PcmJointState,
    pub end: PcmJointState,
    pub source: String,
    pub coordinate: Rational,
    pub enthalpy_j_per_g_core: Rational,
}

/// Applicability of the two separate DSC records to this population and cycle.
/// Melting shares must identify every class, sum exactly to one and be declared
/// independently of the population's crystallization-energy shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoupledRecipeBinding {
    pub melting: PopulationMaterialBinding,
    pub crystallization_dsc: SpecRevisionRef,
    pub crystallization_scan: DscScan,
    pub crystallization_transfer_assumption: String,
    pub sensible_capacity_assumption: String,
    pub class_melting_shares: BTreeMap<String, Rational>,
}

/// Original recipe/DSC/supports plus one explicit conditional thermal inventory.
///
/// The selected gas loss and core loading are evaluated jointly. Later capacity
/// retains the melting DSC range unless an explicit segment selects its heat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmRecipeThermalInventory {
    gas: FoamGasSupport,
    composition: FoamComposition,
    melting_card: CoreDscCard,
    crystallization_card: CoreDscCard,
    specific_sensible_capacity_j_per_g_k: QuantityInput,
    point: CoupledRecipePoint,
    realization: FoamRealization,
    original_melting_budget: LatentEnclosure,
    original_crystallization_budget: LatentEnclosure,
    selected_melting_budget: LatentEnclosure,
    melting_selection: Option<MeltingSegmentSelection>,
    crystallization_energy_j: QuantityInput,
    sensible_capacity_j_k: QuantityInput,
    binding: CoupledRecipeBinding,
}

impl PcmRecipeThermalInventory {
    pub fn from_melting_segment(
        segment: &PcmLatentSegment<'_>,
        crystallization: &PcmLatentBudget<'_>,
        specific_sensible_capacity_j_per_g_k: QuantityInput,
        point: SegmentThermalPoint,
        binding: CoupledRecipeBinding,
    ) -> Result<Self> {
        let selected = segment.evaluate(point.coordinate)?;
        let mut inventory = Self::from_budgets(
            segment.budget(),
            crystallization,
            specific_sensible_capacity_j_per_g_k,
            CoupledRecipePoint {
                escaped_co2_mass_g: selected.inputs.escaped_co2_mass_g,
                capsule_core_share: selected.inputs.capsule_core_share,
                crystallization_enthalpy_j_per_g_core: point.crystallization_enthalpy_j_per_g_core,
                sensible_heat_capacity_j_per_g_k: point.sensible_heat_capacity_j_per_g_k,
                source: point.source,
            },
            binding,
        )?;
        // Only the projection onto the later melt changes. Both original
        // budgets and the independently calculated cooling energy survive.
        inventory.selected_melting_budget = LatentEnclosure {
            total_batch_j: RationalInterval::point(selected.latent.total_batch_j),
            per_final_g_j: RationalInterval::point(selected.latent.per_final_g_j),
        };
        inventory.melting_selection = Some(MeltingSegmentSelection {
            start: segment.start(),
            end: segment.end(),
            source: segment.source().to_owned(),
            coordinate: point.coordinate,
            enthalpy_j_per_g_core: selected.inputs.enthalpy_j_per_g_core,
        });
        Ok(inventory)
    }

    pub fn from_budgets(
        melting: &PcmLatentBudget<'_>,
        crystallization: &PcmLatentBudget<'_>,
        specific_sensible_capacity_j_per_g_k: QuantityInput,
        point: CoupledRecipePoint,
        binding: CoupledRecipeBinding,
    ) -> Result<Self> {
        let material = &binding.melting;
        for (value, name) in [
            (material.capsule_slot.as_str(), "bound capsule slot"),
            (material.specimen_state.as_str(), "bound specimen state"),
            (
                material.transfer_assumption.as_str(),
                "next-melt transfer assumption",
            ),
            (
                binding.crystallization_transfer_assumption.as_str(),
                "crystallization transfer assumption",
            ),
            (
                binding.sensible_capacity_assumption.as_str(),
                "whole-article sensible capacity assumption",
            ),
            (
                point.source.as_str(),
                "conditional physical realization source",
            ),
        ] {
            label(value, name)?;
        }
        if melting.card().scan().branch != DscBranch::Melting
            || crystallization.card().scan().branch != DscBranch::Crystallization
        {
            return Err(domain(
                "coupled recipe recharge requires separate melting and crystallization DSC branches",
                "Supply the core's melting reference for later absorption and a crystallization reference for released heat; an endotherm cannot substitute for the exotherm.",
            ));
        }
        if melting.gas() != crystallization.gas()
            || melting.composition() != crystallization.composition()
        {
            return Err(domain(
                "the two DSC budgets do not describe the same original recipe and conserved capsule stream",
                "Build both budgets from the same physical batch, gas-loss support, ordered core/shell and capsule slot.",
            ));
        }
        let composition = FoamComposition::from_foam(melting.gas(), &material.capsule_slot)?;
        if &composition != melting.composition()
            || material.expected_formulation != composition.formulation_id()
            || material.expected_capsule
                != melting.gas().bound().formulation().slots()[&material.capsule_slot]
                    .ingredient()
                    .id()
        {
            return Err(domain(
                "the coupled population binding does not match the full recipe and capsule identity",
                "Bind the exact formulation, capsule slot, ordered core/shell and original core-share support used by both budgets.",
            ));
        }
        if material.reference_dsc != *melting.card().record()
            || material.reference_scan != *melting.card().scan()
            || binding.crystallization_dsc != *crystallization.card().record()
            || binding.crystallization_scan != *crystallization.card().scan()
        {
            return Err(domain(
                "the coupled population binding does not match both DSC records and scan axes",
                "Retain each record revision, branch, scan rate, reference cycle and history; declare transfer to the queried cycle separately.",
            ));
        }
        crate::material_positive(
            &specific_sensible_capacity_j_per_g_k,
            "specific sensible heat capacity",
        )?;
        if !specific_sensible_capacity_j_per_g_k
            .bounds()
            .contains(point.sensible_heat_capacity_j_per_g_k)
        {
            return Err(domain(
                "the selected specific sensible heat capacity lies outside its original support",
                "Supply an explicitly declared selection within the sourced heat-capacity bounds; no midpoint or nominal is selected automatically.",
            ));
        }
        let realization =
            composition.evaluate(point.escaped_co2_mass_g, point.capsule_core_share)?;
        let crystal = crystallization.evaluate(
            point.escaped_co2_mass_g,
            point.capsule_core_share,
            point.crystallization_enthalpy_j_per_g_core,
        )?;
        let melt_lo = melting.evaluate(
            point.escaped_co2_mass_g,
            point.capsule_core_share,
            melting.card().enthalpy_j_per_g_core().bounds().lo(),
        )?;
        let melt_hi = melting.evaluate(
            point.escaped_co2_mass_g,
            point.capsule_core_share,
            melting.card().enthalpy_j_per_g_core().bounds().hi(),
        )?;
        let selected_melting_budget = LatentEnclosure {
            total_batch_j: RationalInterval::new(melt_lo.total_batch_j, melt_hi.total_batch_j)?,
            per_final_g_j: RationalInterval::new(melt_lo.per_final_g_j, melt_hi.per_final_g_j)?,
        };
        let crystallization_energy_j = QuantityInput::derived(
            RationalInterval::point(crystal.total_batch_j),
            "selected conserved core mass times separately bound crystallization DSC heat; original supports and selection retained in PcmRecipeThermalInventory",
        )?;
        let sensible_capacity_j_k = QuantityInput::derived(
            RationalInterval::point(
                realization
                    .final_mass_g
                    .checked_mul(point.sensible_heat_capacity_j_per_g_k)?,
            ),
            "selected final article mass times separately sourced sensible specific capacity; excludes latent heat and retains original supports in PcmRecipeThermalInventory",
        )?;
        Ok(Self {
            gas: melting.gas().clone(),
            composition,
            melting_card: melting.card().clone(),
            crystallization_card: crystallization.card().clone(),
            specific_sensible_capacity_j_per_g_k,
            point,
            realization,
            original_melting_budget: melting.enclosure()?,
            original_crystallization_budget: crystallization.enclosure()?,
            selected_melting_budget,
            melting_selection: None,
            crystallization_energy_j,
            sensible_capacity_j_k,
            binding,
        })
    }

    /// Connect the retained recipe to a prepared thermal population. Both energy
    /// inputs must be the recipe-derived inputs, preventing independently typed
    /// or stale total-energy/capacity values from silently taking precedence.
    pub fn couple(&self, population: CoupledPopulation) -> Result<BoundCoupledPcmRecharge> {
        check_bound_population(
            &population,
            &self.crystallization_energy_j,
            &self.sensible_capacity_j_k,
            &self.binding.class_melting_shares,
        )?;
        Ok(BoundCoupledPcmRecharge {
            inventory: self.clone(),
            population,
        })
    }
    pub fn gas(&self) -> &FoamGasSupport {
        &self.gas
    }
    pub fn composition(&self) -> &FoamComposition {
        &self.composition
    }
    pub fn melting_card(&self) -> &CoreDscCard {
        &self.melting_card
    }
    pub fn crystallization_card(&self) -> &CoreDscCard {
        &self.crystallization_card
    }
    pub fn specific_sensible_capacity_j_per_g_k(&self) -> &QuantityInput {
        &self.specific_sensible_capacity_j_per_g_k
    }
    pub fn point(&self) -> &CoupledRecipePoint {
        &self.point
    }
    pub fn realization(&self) -> FoamRealization {
        self.realization
    }
    pub fn original_melting_budget(&self) -> LatentEnclosure {
        self.original_melting_budget
    }
    pub fn original_crystallization_budget(&self) -> LatentEnclosure {
        self.original_crystallization_budget
    }
    pub fn selected_melting_budget(&self) -> LatentEnclosure {
        self.selected_melting_budget
    }
    pub fn melting_selection(&self) -> Option<&MeltingSegmentSelection> {
        self.melting_selection.as_ref()
    }
    pub fn crystallization_energy_j(&self) -> &QuantityInput {
        &self.crystallization_energy_j
    }
    pub fn sensible_capacity_j_k(&self) -> &QuantityInput {
        &self.sensible_capacity_j_k
    }
    pub fn binding(&self) -> &CoupledRecipeBinding {
        &self.binding
    }
}

fn check_bound_population(
    population: &CoupledPopulation,
    energy: &QuantityInput,
    capacity: &QuantityInput,
    shares: &BTreeMap<String, Rational>,
) -> Result<()> {
    if population.crystallization_energy_j() != energy
        || population.body().sensible_heat_capacity_j_k() != capacity
    {
        return Err(domain(
            "the coupled population does not carry this recipe's derived exotherm and sensible capacity",
            "Build the population with crystallization_energy_j() and sensible_capacity_j_k() from this retained inventory; separate typed totals cannot shadow the conserved recipe.",
        ));
    }
    if shares.len() != population.classes().len() {
        return Err(domain(
            "the next-melt allocation must cover every coupled class exactly once",
            "Declare a separate melting-capacity share for each original class, including slow and zero-hazard classes.",
        ));
    }
    let mut sum = Rational::ZERO;
    for class in population.classes() {
        let share = shares.get(class.class().name()).ok_or_else(|| domain(
                "the melting allocation names a different class set than the coupled population",
                "Use the exact retained class names; unknown and missing classes cannot be merged or renormalized.",
            ))?;
        if *share < Rational::ZERO || *share > Rational::ONE {
            return Err(domain(
                "a class melting-capacity share is outside [0, 1]",
                "Supply nonnegative exact shares of the original full melting capacity.",
            ));
        }
        sum = sum.checked_add(*share)?;
    }
    if sum != Rational::ONE {
        return Err(domain(
            "class melting-capacity shares do not sum exactly to one",
            "Retain the whole original next-melt inventory; do not renormalize a truncated population.",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundCoupledPcmRecharge {
    inventory: PcmRecipeThermalInventory,
    population: CoupledPopulation,
}
impl BoundCoupledPcmRecharge {
    pub fn inventory(&self) -> &PcmRecipeThermalInventory {
        &self.inventory
    }
    pub fn population(&self) -> &CoupledPopulation {
        &self.population
    }

    pub fn coupled_recharge(
        &self,
        stages: &[CoupledBathStage],
        controls: CoupledControls,
    ) -> Result<BoundCoupledRecharge> {
        let recharge = coupled_recharge(&self.population, stages, controls)?;
        let full = self.inventory.selected_melting_budget;
        let capacities = project_melting_history(
            &recharge,
            full,
            &self.inventory.binding.class_melting_shares,
        )?;
        Ok(BoundCoupledRecharge {
            bound: self.clone(),
            recharge,
            capacities,
        })
    }

    /// Recharge the same conserved recipe against one finite thermal receiver.
    /// The receiver is additional sensible storage, never another PCM inventory.
    pub fn finite_bath_recharge(
        &self,
        bath: &FiniteBath,
        stages: &[FiniteBathStage],
        controls: CoupledControls,
    ) -> Result<BoundFiniteBathRecharge> {
        let recharge = coupled_recharge_finite_bath(&self.population, bath, stages, controls)?;
        let capacities = project_finite_bath_melting_history(
            &recharge,
            self.inventory.selected_melting_budget,
            &self.inventory.binding.class_melting_shares,
        )?;
        Ok(BoundFiniteBathRecharge {
            bound: self.clone(),
            recharge,
            capacities,
        })
    }
}
fn project_melting_history(
    recharge: &CoupledRecharge,
    full: LatentEnclosure,
    shares: &BTreeMap<String, Rational>,
) -> Result<Vec<AvailableMeltingCapacity>> {
    project_melting_traces(recharge.traces(), full, shares)
}

fn project_finite_bath_melting_history(
    recharge: &FiniteBathRecharge,
    full: LatentEnclosure,
    shares: &BTreeMap<String, Rational>,
) -> Result<Vec<AvailableMeltingCapacity>> {
    project_melting_traces(
        recharge.traces().iter().map(|trace| &trace.specimen),
        full,
        shares,
    )
}

fn project_melting_traces<'a>(
    traces: impl IntoIterator<Item = &'a CoupledTrace>,
    full: LatentEnclosure,
    shares: &BTreeMap<String, Rational>,
) -> Result<Vec<AvailableMeltingCapacity>> {
    let mut capacities = Vec::new();
    for trace in traces {
        let mut recovered = Interval::point(0.0);
        let mut unrecovered = Interval::point(0.0);
        for class in &trace.classes {
            let share = interval_enclosure(RationalInterval::point(shares[&class.name]))?;
            recovered = finite(recovered + share * Interval::point(class.crystallized_fraction))?;
            // Unlike survival, this includes the uncrystallized material
            // within already nucleated, finite-growth capsules.
            unrecovered =
                finite(unrecovered + share * Interval::point(class.uncrystallized_fraction))?;
        }
        let recovered = physical_fraction(recovered)?;
        let unrecovered = physical_fraction(unrecovered)?;
        capacities.push(AvailableMeltingCapacity::project(
            full.total_batch_j,
            full.per_final_g_j,
            recovered,
            unrecovered,
        )?);
    }
    Ok(capacities)
}

fn physical_fraction(value: Interval) -> Result<Interval> {
    finite(value)?
        .intersect(Interval::new(0.0, 1.0))
        .ok_or_else(|| {
            domain(
                "the numerical coupled melting fraction has left its physical range",
                "Use supported numerical controls; no nonphysical capacity is returned.",
            )
        })
}

/// Model-dependent capacities at every bath-stage end. Interval projections
/// retain the supplied melting-enthalpy range and arithmetic rounding, but do
/// not enclose the coupled trajectory's global numerical or model error.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundCoupledRecharge {
    bound: BoundCoupledPcmRecharge,
    recharge: CoupledRecharge,
    capacities: Vec<AvailableMeltingCapacity>,
}
impl BoundCoupledRecharge {
    /// Continue this bound recipe checkpoint and refresh next-melt capacities.
    /// Both DSC records, the selected melting basis and class allocations remain
    /// attached to the original inventory. Capacities cover the full history.
    pub fn continue_recharge(&self, stages: &[CoupledBathStage]) -> Result<Self> {
        let recharge = self.recharge.continue_recharge(stages)?;
        let inventory = &self.bound.inventory;
        let capacities = project_melting_history(
            &recharge,
            inventory.selected_melting_budget,
            &inventory.binding.class_melting_shares,
        )?;
        Ok(Self {
            bound: self.bound.clone(),
            recharge,
            capacities,
        })
    }

    pub fn bound(&self) -> &BoundCoupledPcmRecharge {
        &self.bound
    }
    pub fn recharge(&self) -> &CoupledRecharge {
        &self.recharge
    }
    pub fn capacities(&self) -> &[AvailableMeltingCapacity] {
        &self.capacities
    }
    pub fn final_capacity(&self) -> &AvailableMeltingCapacity {
        &self.capacities[self.capacities.len() - 1]
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

/// The original recipe, DSC records and next-melt allocation remain attached to
/// every retained finite-receiver checkpoint. Capacity intervals have the same
/// conditional numerical scope as [`BoundCoupledRecharge`].
#[derive(Debug, Clone, PartialEq)]
pub struct BoundFiniteBathRecharge {
    bound: BoundCoupledPcmRecharge,
    recharge: FiniteBathRecharge,
    capacities: Vec<AvailableMeltingCapacity>,
}

impl BoundFiniteBathRecharge {
    /// Keep the warmed receiver, growing cohorts and shared work allowance while
    /// extending the same physical article's thermal and next-melt history.
    pub fn continue_recharge(&self, stages: &[FiniteBathStage]) -> Result<Self> {
        let recharge = self.recharge.continue_recharge(stages)?;
        let inventory = &self.bound.inventory;
        let capacities = project_finite_bath_melting_history(
            &recharge,
            inventory.selected_melting_budget,
            &inventory.binding.class_melting_shares,
        )?;
        Ok(Self {
            bound: self.bound.clone(),
            recharge,
            capacities,
        })
    }

    pub fn bound(&self) -> &BoundCoupledPcmRecharge {
        &self.bound
    }
    pub fn recharge(&self) -> &FiniteBathRecharge {
        &self.recharge
    }
    pub fn capacities(&self) -> &[AvailableMeltingCapacity] {
        &self.capacities
    }
    pub fn final_capacity(&self) -> &AvailableMeltingCapacity {
        &self.capacities[self.capacities.len() - 1]
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

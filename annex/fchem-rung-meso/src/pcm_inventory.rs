//! Recipe-bound available melting capacity after a conditional recharge.
//!
//! The full-transition reference comes from the conserved core mass and its
//! identified melting DSC card. Recharge supplies a fraction of that *melting
//! capacity*, not a crystallization exotherm. Applying the reference to every
//! recovered class is an explicit caller-declared transfer assumption. No
//! integrity, retained-core measurement, heat-flow prediction or grant follows.

pub mod weighed;

use fchem_elements::enclosure::Interval;
use fchem_elements::molar_mass::outward as interval_enclosure;
use fchem_elements::{RationalInterval, Result};
use fchem_formulation::{
    CoreDscCard, DscBranch, DscScan, FoamComposition, FoamGasSupport, FormulationId, IngredientId,
    LatentEnclosure, PcmLatentBudget, QuantityInput, SpecRevisionRef,
};

use crate::domain;
use crate::pcm_history::{HistoryRecharge, HistorySegment, prescribed_recharge};
use crate::pcm_population::{
    CapsulePopulation, PopulationRecharge, finite, isothermal_recharge, label,
};

/// Caller-declared material and protocol applicability of a population.
///
/// The capsule identity includes its ordered core, shell and core-share support.
/// The reference DSC record and scan must match the supplied melting budget.
/// `recharge_cycle_index` identifies this queried cycle separately: transferring
/// a reference scan to it is an assumption, never evidence of cycling durability.
/// All classes must describe this one conserved capsule stream; their weights
/// remain shares of its full melting capacity, not inferred number fractions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PopulationMaterialBinding {
    pub expected_formulation: FormulationId,
    pub capsule_slot: String,
    pub expected_capsule: IngredientId,
    pub reference_dsc: SpecRevisionRef,
    pub reference_scan: DscScan,
    pub recharge_cycle_index: u32,
    pub specimen_state: String,
    pub transfer_assumption: String,
}

impl PopulationMaterialBinding {
    pub(crate) fn check(
        &self,
        formulation: FormulationId,
        capsule: IngredientId,
        card: &CoreDscCard,
    ) -> Result<()> {
        label(&self.capsule_slot, "bound PCM capsule slot")?;
        label(&self.specimen_state, "bound PCM specimen state")?;
        label(
            &self.transfer_assumption,
            "PCM melting-capacity transfer assumption",
        )?;
        if card.scan().branch != DscBranch::Melting {
            return Err(domain(
                "available next-touch melting capacity requires the melting branch of the core DSC card",
                "Supply a full-transition melting scan for this core; crystallization heat is a separate observable and cannot replace the melting reference.",
            ));
        }
        if self.expected_formulation != formulation {
            return Err(domain(
                "the population binding names a different formulation than the PCM inventory",
                "Bind the population to the exact recipe whose conserved core mass supplies this latent budget.",
            ));
        }
        if self.expected_capsule != capsule {
            return Err(domain(
                "the population binding names a different core, shell or core-share support",
                "Provide a population for the complete identified PCM subassembly, including the same core and shell specification revisions.",
            ));
        }
        if self.reference_dsc != *card.record() || self.reference_scan != *card.scan() {
            return Err(domain(
                "the population binding does not match the melting reference record and scan axes",
                "Use the same full DSC record, revision, branch, scan rate, reference cycle and thermal history; declare any transfer to the queried recharge cycle separately.",
            ));
        }
        Ok(())
    }
}

/// The complete recipe/gas/DSC inputs and the bound population.
///
/// Construction checks identity and declared applicability, not the empirical
/// validity of the inputs. It retains the original joint composition support,
/// rather than treating independently displayed mass fractions as a recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundPcmRecharge {
    gas: FoamGasSupport,
    composition: FoamComposition,
    melting_card: CoreDscCard,
    full_melting_budget: LatentEnclosure,
    population: CapsulePopulation,
    binding: PopulationMaterialBinding,
}

impl BoundPcmRecharge {
    pub fn from_budget(
        budget: &PcmLatentBudget<'_>,
        population: CapsulePopulation,
        binding: PopulationMaterialBinding,
    ) -> Result<Self> {
        let composition = FoamComposition::from_foam(budget.gas(), &binding.capsule_slot)?;
        let capsule =
            budget.gas().bound().formulation().slots()[&binding.capsule_slot].ingredient();
        binding.check(
            budget.composition().formulation_id(),
            capsule.id(),
            budget.card(),
        )?;
        if &composition != budget.composition() {
            return Err(domain(
                "the capsule selection and latent budget have different joint mass supports",
                "Rebuild the melting budget and population binding from the same conserved capsule stream and gas-loss support.",
            ));
        }
        Ok(Self {
            gas: budget.gas().clone(),
            composition,
            melting_card: budget.card().clone(),
            full_melting_budget: budget.enclosure()?,
            population,
            binding,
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
    pub fn full_melting_budget(&self) -> LatentEnclosure {
        self.full_melting_budget
    }
    pub fn population(&self) -> &CapsulePopulation {
        &self.population
    }
    pub fn binding(&self) -> &PopulationMaterialBinding {
        &self.binding
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    /// Evaluate the bound population and its available melting inventory.
    pub fn isothermal_recharge(
        &self,
        temperature_k: QuantityInput,
        hold_s: QuantityInput,
    ) -> Result<BoundIsothermalRecharge> {
        let recharge = isothermal_recharge(&self.population, temperature_k, hold_s)?;
        let capacity = self.capacity(
            recharge.recovered_fraction(),
            recharge.uncrystallized_fraction(),
        )?;
        Ok(BoundIsothermalRecharge {
            inventory: self.clone(),
            recharge,
            capacity,
        })
    }

    /// Preserve the complete chronological history and the capacity at every
    /// stage end. Stage boundaries never reset the population or its inventory.
    pub fn prescribed_recharge(&self, segments: &[HistorySegment]) -> Result<BoundHistoryRecharge> {
        let recharge = prescribed_recharge(&self.population, segments)?;
        let capacities = recharge
            .traces()
            .iter()
            .map(|trace| self.capacity(trace.recovered_fraction, trace.uncrystallized_fraction))
            .collect::<Result<Vec<_>>>()?;
        Ok(BoundHistoryRecharge {
            inventory: self.clone(),
            recharge,
            capacities,
        })
    }

    fn capacity(
        &self,
        recovered: Interval,
        unrecovered: Interval,
    ) -> Result<AvailableMeltingCapacity> {
        AvailableMeltingCapacity::project(
            self.full_melting_budget.total_batch_j,
            self.full_melting_budget.per_final_g_j,
            recovered,
            unrecovered,
        )
    }
}

fn capacity_product(capacity: RationalInterval, fraction: Interval) -> Result<Interval> {
    if capacity.hi().is_zero() || fraction.hi() == 0.0 {
        return Ok(Interval::point(0.0));
    }
    let full = finite(interval_enclosure(capacity)?)?;
    let product = finite(full * fraction)?;
    // The exact physical factors are nonnegative and the fraction is at most
    // one. Intersect only outward-rounding overshoot, never declared inputs.
    product
        .intersect(Interval::new(0.0, full.hi()))
        .ok_or_else(|| {
            domain(
                "available melting capacity has no overlap with its full-transition budget",
                "Check the declared latent-capacity shares and full-transition melting reference.",
            )
        })
}

impl AvailableMeltingCapacity {
    pub(crate) fn project(
        total_j: RationalInterval,
        per_finished_g_j: RationalInterval,
        recovered: Interval,
        unrecovered: Interval,
    ) -> Result<Self> {
        let available_total_j = capacity_product(total_j, recovered)?;
        let unrecharged_total_j = capacity_product(total_j, unrecovered)?;
        Ok(AvailableMeltingCapacity {
            available_total_j,
            available_j_per_final_g: capacity_product(per_finished_g_j, recovered)?,
            unrecharged_total_j,
            unrecharged_j_per_final_g: capacity_product(per_finished_g_j, unrecovered)?,
            // Both projections draw on the same DSC reference. Test the two
            // supplied fractions for closure before scaling the discrepancy.
            capacity_balance_residual_j: finite(
                interval_enclosure(total_j)? * (Interval::point(1.0) - recovered - unrecovered),
            )?,
        })
    }
}

/// Conditional capacity to absorb latent heat on a later complete melting scan.
///
/// The mass basis is the finished article of the bound inventory, before any
/// unmodelled leakage or damage. Total joules and joules per final gram are
/// separate projections of the original joint inventory. Their independently
/// displayed bounds are not independently selectable physical states.
#[derive(Debug, Clone, PartialEq)]
pub struct AvailableMeltingCapacity {
    pub available_total_j: Interval,
    pub available_j_per_final_g: Interval,
    pub unrecharged_total_j: Interval,
    pub unrecharged_j_per_final_g: Interval,
    /// Shared full-transition joules times the unaccounted fraction. This checks
    /// inventory bookkeeping only. A closed partition must enclose zero.
    pub capacity_balance_residual_j: Interval,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundIsothermalRecharge {
    inventory: BoundPcmRecharge,
    recharge: PopulationRecharge,
    capacity: AvailableMeltingCapacity,
}

impl BoundIsothermalRecharge {
    pub fn inventory(&self) -> &BoundPcmRecharge {
        &self.inventory
    }
    pub fn recharge(&self) -> &PopulationRecharge {
        &self.recharge
    }
    pub fn capacity(&self) -> &AvailableMeltingCapacity {
        &self.capacity
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoundHistoryRecharge {
    inventory: BoundPcmRecharge,
    recharge: HistoryRecharge,
    capacities: Vec<AvailableMeltingCapacity>,
}

impl BoundHistoryRecharge {
    pub fn inventory(&self) -> &BoundPcmRecharge {
        &self.inventory
    }
    pub fn recharge(&self) -> &HistoryRecharge {
        &self.recharge
    }
    /// One entry per chronological stage, paired with `recharge().traces()`.
    pub fn capacities(&self) -> &[AvailableMeltingCapacity] {
        &self.capacities
    }
    pub fn final_capacity(&self) -> &AvailableMeltingCapacity {
        // The underlying history constructor requires at least one stage.
        &self.capacities[self.capacities.len() - 1]
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fchem_elements::Rational;

    #[test]
    fn shared_heat_cancels_only_for_a_closed_partition() {
        let full = RationalInterval::new(Rational::integer(10), Rational::integer(30)).unwrap();
        let residual = |left| {
            AvailableMeltingCapacity::project(
                full,
                full,
                Interval::point(0.25),
                Interval::point(left),
            )
            .unwrap()
            .capacity_balance_residual_j
        };
        let closed = residual(0.75);
        assert!(closed.lo() <= 0.0 && closed.hi() >= 0.0);
        assert!(closed.hi() - closed.lo() < 1e-12);
        let missing = residual(0.5);
        assert!(missing.lo() > 0.0 && missing.lo() <= 2.5 && missing.hi() >= 7.5);
        let excess = residual(1.0);
        assert!(excess.hi() < 0.0 && excess.hi() >= -2.5 && excess.lo() <= -7.5);
    }
}

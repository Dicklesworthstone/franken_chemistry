//! Thermal feedback for a single joint realization of a finished article's weighing record.
use super::{
    CoupledRecipeBinding, check_bound_population, project_finite_bath_melting_history,
    project_melting_history,
};
use crate::domain;
use crate::pcm_coupled::{
    CoupledBathStage, CoupledControls, CoupledPopulation, CoupledRecharge, FiniteBath,
    FiniteBathRecharge, FiniteBathStage, coupled_recharge, coupled_recharge_finite_bath,
};
use crate::pcm_inventory::AvailableMeltingCapacity;
use crate::pcm_inventory::weighed::whole_article_capacity;
use crate::pcm_population::label;
use fchem_formulation::basis::weighed::{
    ArticleBounds, ArticleDscTransfer, ArticleLatentCapacity, ArticlePoint,
};
use fchem_formulation::recipe::weighed::WeighedLatentInput;
use fchem_formulation::{
    CoreDscCard, DscBranch, FormulationResult, IngredientRef, LatentEnclosure, QuantityInput,
    Rational, RationalInterval,
};
use std::collections::BTreeMap;

/// Raw readings for one physically realizable run on a shared scale and offset.
#[derive(Clone, Debug)]
pub struct WeighedThermalPoint {
    pub indicated_feed_g: BTreeMap<String, Rational>,
    pub indicated_article_g: Rational,
    pub scale: Rational,
    pub offset_g: Rational,
    pub capsule_core_share: Rational,
    pub crystallization_j_per_g_core: Rational,
    pub sensible_j_per_g_k: Rational,
    pub source: String,
}

/// The full original mass and DSC supports accompany a conditional thermal calculation.
/// Each stage uses the same selected body and conserved core inventory.
#[derive(Clone)]
pub struct WeighedThermalInventory {
    input: WeighedLatentInput,
    crystal: CoreDscCard,
    specific: QuantityInput,
    core_share_support: RationalInterval,
    article_bounds: ArticleBounds,
    article: ArticlePoint,
    core_mass_g: Rational,
    full_melting: ArticleLatentCapacity,
    full_crystallization: ArticleLatentCapacity,
    selected_melting: LatentEnclosure,
    energy: QuantityInput,
    sensible: QuantityInput,
    binding: CoupledRecipeBinding,
    point: WeighedThermalPoint,
}

impl WeighedThermalInventory {
    pub fn select(
        input: &WeighedLatentInput,
        crystal: &CoreDscCard,
        specific: &QuantityInput,
        point: WeighedThermalPoint,
        binding: CoupledRecipeBinding,
    ) -> FormulationResult<Self> {
        let article = input.finish_article()?;
        let full_melting =
            whole_article_capacity(&input.compiled, &article, &input.transfer, &input.card)?;
        let slot_name = &input.transfer.capsule_slot;
        let slot = &input.compiled.slots()[slot_name];
        if &binding.melting.capsule_slot != slot_name {
            return Err(domain(
                "population names another capsule slot",
                "Bind the retained capsule slot in the weighing.",
            )
            .into());
        }
        binding
            .melting
            .check(input.compiled.id(), slot.ingredient().id(), &input.card)?;
        if crystal.scan().branch != DscBranch::Crystallization
            || crystal.record() != &binding.crystallization_dsc
            || crystal.scan() != &binding.crystallization_scan
        {
            return Err(domain(
                "crystallization DSC binding or scan does not match",
                "Specify a separate crystallization record and its exact scan for the exotherm.",
            )
            .into());
        }
        label(
            &binding.sensible_capacity_assumption,
            "whole-article sensible capacity applicability",
        )?;
        label(
            &point.source,
            "weighing and material point selection source",
        )?;
        label(
            &binding.crystallization_transfer_assumption,
            "crystallization DSC transfer",
        )?;
        let transfer = ArticleDscTransfer {
            branch: DscBranch::Crystallization,
            enthalpy_transfer_source: binding.crystallization_transfer_assumption.clone(),
            ..input.transfer.clone()
        };
        let full_crystallization =
            article.intact_core_capacity(&input.compiled, &transfer, crystal)?;
        let selected = article.evaluate(
            &point.indicated_feed_g,
            point.indicated_article_g,
            point.scale,
            point.offset_g,
        )?;
        let IngredientRef::PcmSubassembly {
            core_mass_fraction, ..
        } = slot.ingredient()
        else {
            return Err(domain(
                "selected ingredient lacks a core/shell identity",
                "Supply the retained PCM capsule slot.",
            )
            .into());
        };
        crate::material_positive(specific, "whole-article specific sensible capacity")?;
        if !core_mass_fraction.contains(point.capsule_core_share)
            || !crystal
                .enthalpy_j_per_g_core()
                .bounds()
                .contains(point.crystallization_j_per_g_core)
            || !specific.bounds().contains(point.sensible_j_per_g_k)
        {
            return Err(domain("selected material properties lie outside their source supports", "Choose a supported core share, crystallization enthalpy and specific sensible capacity.").into());
        }
        let core_fraction =
            selected.retained_fractions[slot_name].checked_mul(point.capsule_core_share)?;
        let core_mass_g = selected.article_mass_g.checked_mul(core_fraction)?;
        let h_melt = input.card.enthalpy_j_per_g_core().bounds();
        let selected_melting = LatentEnclosure {
            total_batch_j: h_melt.checked_mul(RationalInterval::point(core_mass_g))?,
            per_final_g_j: h_melt.checked_mul(RationalInterval::point(core_fraction))?,
        };
        let energy = QuantityInput::derived(
            RationalInterval::point(core_mass_g.checked_mul(point.crystallization_j_per_g_core)?),
            "selected intact retained core mass times the separate crystallization DSC magnitude",
        )?;
        let sensible = QuantityInput::derived(
            RationalInterval::point(
                selected
                    .article_mass_g
                    .checked_mul(point.sensible_j_per_g_k)?,
            ),
            "selected measured whole-article mass times the whole-article specific sensible capacity",
        )?;
        Ok(Self {
            input: input.clone(),
            crystal: crystal.clone(),
            specific: specific.clone(),
            core_share_support: *core_mass_fraction,
            article_bounds: article.bounds().clone(),
            article: selected,
            core_mass_g,
            full_melting,
            full_crystallization,
            selected_melting,
            energy,
            sensible,
            binding,
            point,
        })
    }
    pub fn coupled_recharge(
        &self,
        population: &CoupledPopulation,
        stages: &[CoupledBathStage],
        controls: CoupledControls,
    ) -> fchem_elements::Result<(CoupledRecharge, Vec<AvailableMeltingCapacity>)> {
        check_bound_population(
            population,
            &self.energy,
            &self.sensible,
            &self.binding.class_melting_shares,
        )?;
        let trajectory = coupled_recharge(population, stages, controls)?;
        let capacities = project_melting_history(
            &trajectory,
            self.selected_melting,
            &self.binding.class_melting_shares,
        )?;
        Ok((trajectory, capacities))
    }

    /// Attach the original joint weighing and DSC supports to a finite receiver
    /// history. Independently typed totals cannot replace the selected article.
    pub fn finite_bath_recharge(
        &self,
        population: &CoupledPopulation,
        bath: &FiniteBath,
        stages: &[FiniteBathStage],
        controls: CoupledControls,
    ) -> fchem_elements::Result<WeighedFiniteBathRecharge> {
        check_bound_population(
            population,
            &self.energy,
            &self.sensible,
            &self.binding.class_melting_shares,
        )?;
        let recharge = coupled_recharge_finite_bath(population, bath, stages, controls)?;
        let capacities = project_finite_bath_melting_history(
            &recharge,
            self.selected_melting,
            &self.binding.class_melting_shares,
        )?;
        Ok(WeighedFiniteBathRecharge {
            inventory: self.clone(),
            recharge,
            capacities,
        })
    }
    pub fn input(&self) -> &WeighedLatentInput {
        &self.input
    }
    pub fn crystallization_card(&self) -> &CoreDscCard {
        &self.crystal
    }
    pub fn specific_sensible_capacity(&self) -> &QuantityInput {
        &self.specific
    }
    pub fn core_share_support(&self) -> RationalInterval {
        self.core_share_support
    }
    pub fn article_bounds(&self) -> &ArticleBounds {
        &self.article_bounds
    }
    pub fn article_point(&self) -> &ArticlePoint {
        &self.article
    }
    pub fn core_mass_g(&self) -> Rational {
        self.core_mass_g
    }
    pub fn full_melting(&self) -> &ArticleLatentCapacity {
        &self.full_melting
    }
    pub fn full_crystallization(&self) -> &ArticleLatentCapacity {
        &self.full_crystallization
    }
    pub fn selected_melting(&self) -> LatentEnclosure {
        self.selected_melting
    }
    pub fn crystallization_energy_j(&self) -> &QuantityInput {
        &self.energy
    }
    pub fn sensible_capacity_j_k(&self) -> &QuantityInput {
        &self.sensible
    }
    pub fn point(&self) -> &WeighedThermalPoint {
        &self.point
    }
    pub fn binding(&self) -> &CoupledRecipeBinding {
        &self.binding
    }
}

/// A checkpoint bound to one complete feasible weighing selection. Continuing it
/// preserves that selection, partial-retention premises and both DSC records.
#[derive(Clone)]
pub struct WeighedFiniteBathRecharge {
    inventory: WeighedThermalInventory,
    recharge: FiniteBathRecharge,
    capacities: Vec<AvailableMeltingCapacity>,
}

impl WeighedFiniteBathRecharge {
    pub fn continue_recharge(&self, stages: &[FiniteBathStage]) -> fchem_elements::Result<Self> {
        let recharge = self.recharge.continue_recharge(stages)?;
        let capacities = project_finite_bath_melting_history(
            &recharge,
            self.inventory.selected_melting,
            &self.inventory.binding.class_melting_shares,
        )?;
        Ok(Self {
            inventory: self.inventory.clone(),
            recharge,
            capacities,
        })
    }

    pub fn inventory(&self) -> &WeighedThermalInventory {
        &self.inventory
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

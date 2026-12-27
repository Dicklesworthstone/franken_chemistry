//! Chronological recharge on the measured whole-article basis (plan §§31.8, 38).
use super::{AvailableMeltingCapacity, PopulationMaterialBinding};
use crate::domain;
use crate::pcm_history::{HistoryRecharge, HistorySegment, prescribed_recharge};
use crate::pcm_population::CapsulePopulation;
use fchem_formulation::basis::weighed::{
    ArticleBounds, ArticleDscTransfer, ArticleLatentCapacity, ArticleRecord, RetainedFraction,
    WeighedArticle,
};
use fchem_formulation::{CoreDscCard, FormulationResult, FormulationSpec, IngredientRef, Role};
use std::collections::BTreeMap;

/// Both recharge models apply one population to the whole article. The per-slot
/// observation checks the selected capsule, but cannot rule out other streams.
pub(crate) fn whole_article_capacity(
    recipe: &FormulationSpec,
    article: &WeighedArticle<'_>,
    transfer: &ArticleDscTransfer,
    card: &CoreDscCard,
) -> FormulationResult<ArticleLatentCapacity> {
    let capacity = article.intact_core_capacity(recipe, transfer, card)?;
    if recipe.slots().iter().any(|(name, slot)| {
        name != &transfer.capsule_slot
            && (slot.role() == Role::PcmCapsule
                || matches!(slot.ingredient(), IngredientRef::PcmSubassembly { .. }))
    }) {
        return Err(domain(
            "several slots have a PCM capsule role or structure",
            "Supply a single conserved capsule population or a model with multiple capsule streams.",
        )
        .into());
    }
    Ok(capacity)
}

/// The original full-transition projections and the share made available for
/// the next melt by each prescribed hold. A weighing records mass only; intact
/// core retention and transfer of thermal measurements remain declarations.
pub struct WeighedHistoryRecharge {
    binding: PopulationMaterialBinding,
    article: ArticleRecord,
    partial_retention: BTreeMap<String, RetainedFraction>,
    article_bounds: ArticleBounds,
    transfer: ArticleDscTransfer,
    melting_card: CoreDscCard,
    full_capacity: ArticleLatentCapacity,
    recharge: HistoryRecharge,
    capacities: Vec<AvailableMeltingCapacity>,
}

impl WeighedHistoryRecharge {
    /// Match the material, batch, retained capsule slot and DSC branch before
    /// integrating. The weighed article supplies the joint mass fraction for
    /// J/g; dividing independent total-J and final-mass endpoints is unsound.
    pub fn from_article(
        recipe: &FormulationSpec,
        article: &WeighedArticle<'_>,
        transfer: &ArticleDscTransfer,
        card: &CoreDscCard,
        population: &CapsulePopulation,
        binding: PopulationMaterialBinding,
        stages: &[HistorySegment],
    ) -> FormulationResult<Self> {
        if binding.capsule_slot != transfer.capsule_slot {
            return Err(domain(
                "population and weighed DSC transfer name different capsule slots",
                "Match the recharge population to the retained stream at this checkpoint.",
            )
            .into());
        }
        let full = whole_article_capacity(recipe, article, transfer, card)?;
        binding.check(
            recipe.id(),
            recipe.slots()[&transfer.capsule_slot].ingredient().id(),
            card,
        )?;
        let recharge = prescribed_recharge(population, stages)?;
        let capacities = recharge
            .traces()
            .iter()
            .map(|trace| {
                AvailableMeltingCapacity::project(
                    full.total_j,
                    full.per_finished_g_j,
                    trace.recovered_fraction,
                    trace.uncrystallized_fraction,
                )
            })
            .collect::<fchem_elements::Result<Vec<_>>>()?;
        Ok(Self {
            binding,
            article: article.record().clone(),
            partial_retention: article.partial_retention().clone(),
            article_bounds: article.bounds().clone(),
            transfer: transfer.clone(),
            melting_card: card.clone(),
            full_capacity: full,
            recharge,
            capacities,
        })
    }

    pub fn binding(&self) -> &PopulationMaterialBinding {
        &self.binding
    }

    pub fn article(&self) -> &ArticleRecord {
        &self.article
    }

    pub fn article_bounds(&self) -> &ArticleBounds {
        &self.article_bounds
    }

    pub fn partial_retention(&self) -> &BTreeMap<String, RetainedFraction> {
        &self.partial_retention
    }

    pub fn transfer(&self) -> &ArticleDscTransfer {
        &self.transfer
    }

    pub fn melting_card(&self) -> &CoreDscCard {
        &self.melting_card
    }

    pub fn full_capacity(&self) -> &ArticleLatentCapacity {
        &self.full_capacity
    }

    pub fn recharge(&self) -> &HistoryRecharge {
        &self.recharge
    }

    pub fn capacities(&self) -> &[AvailableMeltingCapacity] {
        &self.capacities
    }

    pub fn final_capacity(&self) -> &AvailableMeltingCapacity {
        // A completed recharge history always contains at least one stage.
        &self.capacities[self.capacities.len() - 1]
    }
}

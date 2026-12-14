//! Full-transition contribution of a retained PCM population to the whole article.

use super::super::{invalid, require_source};
use super::WeighedArticle;
use crate::{
    CoreDscCard, DscBranch, FormulationResult, FormulationSpec, IngredientRef, Rational,
    RationalInterval, Role,
};

/// Authored transfer from the recipe's core/shell composition and a specific
/// DSC scan to this retained population at the final weighing checkpoint.
#[derive(Clone, Debug)]
pub struct ArticleDscTransfer {
    pub capsule_slot: String,
    pub branch: DscBranch,
    /// Source for intact core and unchanged within-capsule core mass fraction.
    pub core_retention_source: String,
    /// Source for full transition on this scan's branch, cycle and history,
    /// additive core heat, and applicability of its range across the loading box.
    pub enthalpy_transfer_source: String,
}

#[derive(Clone, Debug)]
pub struct ArticleLatentCapacity {
    pub core_mass_g: RationalInterval,
    pub core_fraction: RationalInterval,
    pub total_j: RationalInterval,
    pub per_finished_g_j: RationalInterval,
}

impl WeighedArticle<'_> {
    /// Conditional full-transition magnitude of the selected capsule slot.
    /// The normalized result reuses its coupled retained fraction so the
    /// common balance scale and offset apply to both numerator and denominator.
    pub fn intact_core_capacity(
        &self,
        recipe: &FormulationSpec,
        transfer: &ArticleDscTransfer,
        card: &CoreDscCard,
    ) -> FormulationResult<ArticleLatentCapacity> {
        require_source(&transfer.core_retention_source)?;
        require_source(&transfer.enthalpy_transfer_source)?;
        if recipe.id() != self.feed.record.formulation {
            return Err(invalid(
                "latent-capacity recipe differs from the weighed batch",
                "Use the formulation identity bound to this weighing record.",
            ));
        }
        if transfer.branch != card.scan().branch {
            return Err(invalid(
                "requested transition branch differs from the core DSC scan",
                "Supply a measured core card for the requested melting or crystallization branch.",
            ));
        }
        let name = transfer.capsule_slot.as_str();
        if !self.record.retained_slots.contains_key(name) {
            return Err(invalid(
                "the selected capsule slot lacks complete whole-article retention",
                "Supply a source for complete capsule retention; partial capsule loss requires a separately identified retained-core model.",
            ));
        }
        let capsule_fraction = self.bounds.retained_fractions.get(name).ok_or_else(|| {
            invalid("the selected capsule slot lacks complete whole-article retention",
                "Identify the dispensed capsule slot and source its full mass retention at the final weighing.")
        })?;
        let slot = &recipe.slots()[name];
        let (
            Role::PcmCapsule,
            IngredientRef::PcmSubassembly {
                core,
                core_mass_fraction,
                ..
            },
        ) = (slot.role(), slot.ingredient())
        else {
            return Err(invalid(
                "selected retained slot is not a PCM core/shell capsule",
                "Select a PCM capsule role with an identified ordered core and shell.",
            ));
        };
        if core_mass_fraction.lo() < Rational::ZERO || core_mass_fraction.hi() > Rational::ONE {
            return Err(invalid(
                "the capsule core mass fraction extends outside [0,1]",
                "Supply a physical mass-fraction interval on the intact capsule basis.",
            ));
        }
        if core.id() != card.core().id() {
            return Err(invalid(
                "the DSC record identifies a different core than the retained capsule",
                "Match the ordered core ingredient identity, including any grade revision.",
            ));
        }
        let cal = &self.feed.record.calibration;
        let capsule_mass = self.feed.record.indicated_g[name]
            .checked_mul(cal.scale)?
            .checked_add(cal.offset_g)?;
        let core_mass_g = capsule_mass.checked_mul(*core_mass_fraction)?;
        let core_fraction = capsule_fraction.checked_mul(*core_mass_fraction)?;
        let enthalpy = card.enthalpy_j_per_g_core().bounds();
        Ok(ArticleLatentCapacity {
            core_mass_g,
            core_fraction,
            total_j: core_mass_g.checked_mul(enthalpy)?,
            per_finished_g_j: core_fraction.checked_mul(enthalpy)?,
        })
    }
}

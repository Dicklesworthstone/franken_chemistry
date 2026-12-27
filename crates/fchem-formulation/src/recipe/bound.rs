//! Bind a complete strict recipe to a physical PU batch without re-entering its
//! ingredient identities, property ranges, or nominal-resolved commands.

use std::collections::BTreeMap;

use fchem_elements::Rational;

use super::{BasisDecl, CompiledRecipe, RecipeDecl, missing_axis, unclosed};
use crate::formulation::{IngredientCard, Role};
use crate::pu::AcidConvention;
use crate::pu::bound::{BoundPuBalance, PuBinding, compile_bound_pu};
use crate::refusal::FormulationResult;
use crate::units::QuantityInput;

/// Additional declarations required to bind a strict recipe to a physical batch.
///
/// A gram recipe already commands its batch total, so `None` uses that exact
/// resolved total and `Some` must agree with it. Ratio recipes require `Some`:
/// neither a pphp reference nor a mass-fraction simplex defines a physical batch.
/// Residual water is in physical grams, already contained in other ingredient
/// masses and additional to the explicit water slots. Zero is an explicit dry
/// assumption. Every positive slot without a reactive assay needs an individual
/// exclusion rationale; role names do not establish chemical inactivity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipePuContext {
    pub batch_mass_g: Option<Rational>,
    pub residual_water_g: QuantityInput,
    pub inactive: BTreeMap<String, String>,
}

fn check_batch_mass(mass: Rational) -> FormulationResult<()> {
    if mass <= Rational::ZERO {
        return Err(unclosed(
            "the bound recipe's physical batch mass must be strictly positive",
            "Supply a positive batch_mass_g in grams.",
        ));
    }
    Ok(())
}

impl RecipePuContext {
    /// Check the supplemental declarations before opening a recipe, including a live input stream.
    /// Only binding the recipe can check its basis, slot membership and chemical compatibility.
    ///
    /// # Errors
    /// Refuses a nonpositive explicit mass, negative residual water, or an invalid exclusion label.
    pub fn validate_without_recipe(&self) -> FormulationResult<()> {
        if let Some(mass) = self.batch_mass_g {
            check_batch_mass(mass)?;
        }
        crate::units::nonnegative(self.residual_water_g.bounds().lo(), "residual water mass")?;
        for (name, rationale) in &self.inactive {
            crate::units::label(name, "slot name")?;
            crate::units::label(
                rationale,
                &format!("accounting exclusion rationale for {name}"),
            )?;
        }
        Ok(())
    }
}

/// The original compiled document and its separately scaled, recipe-bound PU
/// accounting. Neither commands nor the candidate route are rewritten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundRecipePu {
    compiled: CompiledRecipe,
    bound: BoundPuBalance,
    scale_factor: Rational,
}

impl BoundRecipePu {
    pub fn compiled(&self) -> &CompiledRecipe {
        &self.compiled
    }

    pub fn bound(&self) -> &BoundPuBalance {
        &self.bound
    }

    pub fn batch_mass_g(&self) -> Rational {
        self.bound.batch_mass_g()
    }

    /// Physical grams per original entry unit. This is exactly one for a gram
    /// recipe, and the declared batch mass divided by the entry total otherwise.
    pub fn scale_factor(&self) -> Rational {
        self.scale_factor
    }

    pub const fn admitted(&self) -> bool {
        false
    }
}

fn check_supported_chemistry(
    name: &str,
    role: Role,
    card: &IngredientCard,
) -> FormulationResult<()> {
    let incompatible = match role {
        Role::Water => {
            card.oh_number().is_some()
                || card.equivalent_weight().is_some()
                || card.acid_number().is_some()
                || card.nco_content().is_some()
        }
        Role::Isocyanate => {
            card.oh_number().is_some()
                || card.equivalent_weight().is_some()
                || card.acid_number().is_some()
        }
        _ => card.nco_content().is_some(),
    };
    if incompatible {
        return Err(unclosed(
            format!(
                "positive {} slot {name:?} declares reactive assay kinds that this bound PU model cannot account for",
                role.name()
            ),
            "Keep NCO content on the single isocyanate slot, disjoint OH/COOH or total active-H capacity on other reacting slots, and ordinary H2O on water slots; supply an explicit component model for mixed chemistry instead of discarding an assay.",
        ));
    }
    Ok(())
}

impl RecipeDecl {
    /// Compile and bind the original recipe to an explicitly scoped physical PU
    /// batch. Full assay ranges, origins, sources and labelled nominals are
    /// copied from validated cards; an additional moisture declaration changes
    /// achieved stoichiometry, not the original `from_index` command.
    ///
    /// This supplies the typed input to `FoamGasSupport`, but does not establish
    /// that all ingredients reach a particular route operation, infer a gas-loss
    /// model, or supply DSC or effective bulk foam properties.
    pub fn bind_pu(&self, context: &RecipePuContext) -> FormulationResult<BoundRecipePu> {
        // CompiledRecipe has public fields for reporting. Compile the immutable
        // declaration here so stale or externally modified cached results never
        // serve as evidence that a card matches this formulation.
        let compiled = self.compile()?;
        let target = compiled.target_index.ok_or_else(|| {
            missing_axis(
                "binding PU chemistry requires the recipe's target_index and counting conventions",
                "Declare target_index, count_water and the applicable amine/acid counting conventions in the recipe file.",
            )
        })?;
        let entry_total = compiled.spec.basis_total("feed").ok_or_else(|| {
            unclosed(
                "the compiled recipe has no feed total",
                "Compile a complete nonempty commanded recipe before binding a physical batch.",
            )
        })?;
        let batch_mass_g = match (compiled.spec.entry_basis(), context.batch_mass_g) {
            (BasisDecl::MassGrams, None) => entry_total,
            (_, Some(mass)) => mass,
            (_, None) => {
                return Err(missing_axis(
                    "a ratio recipe requires an explicit physical batch mass in grams",
                    "Supply batch_mass_g; pphp and mass fractions specify composition, not a physical batch size.",
                ));
            }
        };
        check_batch_mass(batch_mass_g)?;
        if matches!(compiled.spec.entry_basis(), BasisDecl::MassGrams)
            && batch_mass_g != entry_total
        {
            return Err(unclosed(
                format!(
                    "the mass_g recipe commands {entry_total} g, but the binding requests {batch_mass_g} g"
                ),
                "Use the recipe's resolved gram total or omit batch_mass_g; to change the gram commands, explicitly rescale the recipe rather than silently replacing its batch.",
            ));
        }
        let scale_factor = batch_mass_g.checked_div(entry_total)?;
        // Compilation already checked the unique role and card identity. Use
        // the card itself, never a nominal balance's derived equivalent weight.
        let (isocyanate_slot, nco_content) = self.isocyanate_card()?;
        let mut binding = PuBinding {
            expected_formulation: compiled.spec.id(),
            isocyanate_slot: isocyanate_slot.to_owned(),
            nco_content: nco_content.clone(),
            target_index: target.value,
            hydroxyl: BTreeMap::new(),
            active_h: BTreeMap::new(),
            acids: BTreeMap::new(),
            acid_convention: if target.count_acids {
                AcidConvention::CountActiveHydrogen
            } else {
                AcidConvention::ExcludeDeclared
            },
            inactive: context.inactive.clone(),
            residual_water_g: Some(context.residual_water_g.clone()),
        };
        for (name, slot) in compiled.spec.slots() {
            let Some(card) = compiled.cards.get(name) else {
                continue;
            };
            if compiled.spec.amounts()[name] > Rational::ZERO {
                check_supported_chemistry(name, slot.role(), card)?;
            }
            if matches!(slot.role(), Role::Water | Role::Isocyanate) {
                continue;
            }
            if let Some(oh) = card.oh_number() {
                binding.hydroxyl.insert(name.clone(), oh.clone());
            }
            if let Some(ew) = card.equivalent_weight() {
                binding.active_h.insert(name.clone(), ew.clone());
            }
            if let Some(acid) = card.acid_number() {
                binding.acids.insert(name.clone(), acid.clone());
            }
        }
        // The bound compiler validates every physical slot, excludes ambiguous
        // overlaps, scales exactly once, and retains the original water receipt.
        let bound = compile_bound_pu(&compiled.spec, batch_mass_g, &binding)?;
        Ok(BoundRecipePu {
            compiled,
            bound,
            scale_factor,
        })
    }
}

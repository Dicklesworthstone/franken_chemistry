//! Conditional final-after-CO2 composition of foam with one conserved PCM capsule population
//! (harmonized from `origin/main` `18c454f`).

use crate::basis::foam::FoamGasSupport;
use crate::design::FormulationId;
use crate::formulation::{IngredientRef, Role};
use crate::pu::AcidConvention;
use crate::pu::bound::ensure_water_and_nco_fit;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

fn enclosure_error(reason: &str, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::CompositionUnclosed, reason, repair)
}

/// Joint feasible compositions conditional on the declared batch and CO2 support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoamComposition {
    formulation_id: FormulationId,
    feed_mass_g: Rational,
    capsule_mass_g: Rational,
    escaped_co2_mass_g: RationalInterval,
    capsule_core_share: RationalInterval,
    final_mass_g: RationalInterval,
}

/// One feasible article, with masses in grams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoamRealization {
    pub final_mass_g: Rational,
    pub core_mass_g: Rational,
    pub shell_mass_g: Rational,
    pub matrix_mass_g: Rational,
    pub capsule_fraction: Rational,
    pub core_fraction: Rational,
    pub shell_fraction: Rational,
    pub matrix_fraction: Rational,
}

/// Exact coordinate projections of the joint box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoamEnclosure {
    pub final_mass_g: RationalInterval,
    pub capsule_fraction: RationalInterval,
    pub core_fraction: RationalInterval,
    pub shell_fraction: RationalInterval,
    pub matrix_fraction: RationalInterval,
}

impl FoamEnclosure {
    pub const EXPRESSION_CLASS: &str = "AffineOverPositiveAffine";
    pub const METHOD: &str = "analytic-monotone-extrema";
    pub const STATUS: &str = "Exact";
    pub const RESIDUAL_OPTIMIZATION_GAP: Rational = Rational::ZERO;
}

impl FoamComposition {
    /// Declare fixed feed and capsule masses and an escaped-mass range in grams.
    pub fn new(
        formulation_id: FormulationId,
        feed_mass_g: Rational,
        capsule_mass_g: Rational,
        escaped_co2_mass_g: RationalInterval,
        capsule_core_share: RationalInterval,
    ) -> Result<Self> {
        if capsule_mass_g < Rational::ZERO || escaped_co2_mass_g.lo() < Rational::ZERO {
            return Err(enclosure_error(
                "the foam balance needs nonnegative capsule and escaped masses",
                "Supply physical gram amounts on the same batch basis.",
            ));
        }
        if capsule_core_share.lo() < Rational::ZERO || capsule_core_share.hi() > Rational::ONE {
            return Err(enclosure_error(
                "the within-capsule core share extends outside [0, 1]",
                "Supply a bounded core mass fraction relative to the conserved capsule mass.",
            ));
        }
        // §31.8 requires strict positivity over the entire support, including its endpoints.
        if feed_mass_g <= escaped_co2_mass_g.hi() {
            return Err(Refusal::new(
                RefusalCode::CompositionEnclosure,
                "the final-after-co2 denominator can reach zero or become negative",
                "Supply a loss support strictly below the total feed mass.",
            ));
        }
        let final_mass_g = RationalInterval::point(feed_mass_g).checked_sub(escaped_co2_mass_g)?;
        if capsule_mass_g > final_mass_g.lo() {
            return Err(enclosure_error(
                "some supported CO2 losses leave less mass than the conserved capsule mass",
                "Check the capsule loading and the feasible escaped-gas support.",
            ));
        }
        Ok(Self {
            formulation_id,
            feed_mass_g,
            capsule_mass_g,
            escaped_co2_mass_g,
            capsule_core_share,
            final_mass_g,
        })
    }

    pub fn formulation_id(&self) -> FormulationId {
        self.formulation_id
    }

    pub fn feed_mass_g(&self) -> Rational {
        self.feed_mass_g
    }

    pub fn capsule_mass_g(&self) -> Rational {
        self.capsule_mass_g
    }

    pub fn escaped_co2_mass_g(&self) -> RationalInterval {
        self.escaped_co2_mass_g
    }

    pub fn capsule_core_share(&self) -> RationalInterval {
        self.capsule_core_share
    }

    /// Evaluate masses and fractions using the same gas loss and core share.
    pub fn evaluate(
        &self,
        escaped_co2_mass_g: Rational,
        capsule_core_share: Rational,
    ) -> Result<FoamRealization> {
        if !self.escaped_co2_mass_g.contains(escaped_co2_mass_g)
            || !self.capsule_core_share.contains(capsule_core_share)
        {
            return Err(enclosure_error(
                "the escaped mass and core share must belong to the declared joint support",
                "Choose one feasible pair of model inputs from their stated bounds.",
            ));
        }
        let final_mass_g = self.feed_mass_g.checked_sub(escaped_co2_mass_g)?;
        let core_mass_g = self.capsule_mass_g.checked_mul(capsule_core_share)?;
        let shell_mass_g = self.capsule_mass_g.checked_sub(core_mass_g)?;
        let matrix_mass_g = final_mass_g.checked_sub(self.capsule_mass_g)?;
        Ok(FoamRealization {
            final_mass_g,
            core_mass_g,
            shell_mass_g,
            matrix_mass_g,
            capsule_fraction: self.capsule_mass_g.checked_div(final_mass_g)?,
            core_fraction: core_mass_g.checked_div(final_mass_g)?,
            shell_fraction: shell_mass_g.checked_div(final_mass_g)?,
            matrix_fraction: matrix_mass_g.checked_div(final_mass_g)?,
        })
    }

    /// Exact analytical monotone extrema over the joint support box.
    pub fn marginals(&self) -> Result<FoamEnclosure> {
        let one = RationalInterval::point(Rational::ONE);
        let capsule = RationalInterval::point(self.capsule_mass_g);
        let core = capsule.checked_mul(self.capsule_core_share)?;
        let shell = capsule.checked_sub(core)?;
        let normalized = |mass: RationalInterval| {
            RationalInterval::new(
                mass.lo().checked_div(self.final_mass_g.hi())?,
                mass.hi().checked_div(self.final_mass_g.lo())?,
            )
        };
        let capsule_fraction = normalized(capsule)?;
        Ok(FoamEnclosure {
            final_mass_g: self.final_mass_g,
            capsule_fraction,
            core_fraction: normalized(core)?,
            shell_fraction: normalized(shell)?,
            matrix_fraction: one.checked_sub(capsule_fraction)?,
        })
    }

    /// Compile a formulation-bound support from a bound foam gas model.
    pub fn from_batch(gas: &FoamGasSupport) -> Result<(Option<&str>, Self)> {
        let batch = gas.bound();
        let mut capsules = batch.formulation().slots().iter().filter(|(_, slot)| {
            slot.role() == Role::PcmCapsule
                || matches!(slot.ingredient(), IngredientRef::PcmSubassembly { .. })
        });
        let selected = capsules.next();
        if capsules.next().is_some() {
            return Err(enclosure_error(
                "several slots have a PCM capsule role or structure",
                "Supply a single conserved capsule population or a model with multiple capsule streams.",
            ));
        }
        let (name, mass, share) = match selected {
            Some((name, slot)) => {
                let (
                    Role::PcmCapsule,
                    IngredientRef::PcmSubassembly {
                        core_mass_fraction, ..
                    },
                ) = (slot.role(), slot.ingredient())
                else {
                    return Err(enclosure_error(
                        "the PCM role and the identified core/shell subassembly must describe the same slot",
                        "Declare the capsule with its PCM role, core, shell and within-capsule core share.",
                    ));
                };
                let mass = batch.slot_masses_g()[name];
                let binding = batch.binding();
                let supplies_sites = binding.active_h.contains_key(name)
                    || binding
                        .hydroxyl
                        .get(name)
                        .is_some_and(|oh| oh.input().bounds().hi() > Rational::ZERO)
                    || (binding.acid_convention == AcidConvention::CountActiveHydrogen
                        && binding
                            .acids
                            .get(name)
                            .is_some_and(|acid| acid.input().bounds().hi() > Rational::ZERO));
                if mass > Rational::ZERO && supplies_sites {
                    return Err(enclosure_error(
                        "the PU binding assigns reactive sites to the conserved capsule",
                        "Model a reactive capsule with an explicit material-transfer balance, or provide a compatible capsule accounting declaration.",
                    ));
                }
                ensure_water_and_nco_fit(
                    batch.water_receipt().output.hi(),
                    batch.supplied_isocyanate_mass_g(),
                    &binding.nco_content,
                    batch.batch_mass_g().checked_sub(mass)?,
                )?;
                (Some(name.as_str()), mass, *core_mass_fraction)
            }
            None => (
                None,
                Rational::ZERO,
                RationalInterval::point(Rational::ZERO),
            ),
        };
        let support = Self::new(
            batch.formulation_id(),
            batch.batch_mass_g(),
            mass,
            gas.escaped_co2_mass_g(),
            share,
        )?;
        Ok((name, support))
    }

    /// Compile the joint support while requiring a specific capsule slot.
    pub fn from_foam(gas: &FoamGasSupport, capsule_slot: &str) -> Result<Self> {
        let (name, support) = Self::from_batch(gas)?;
        if name != Some(capsule_slot) {
            return Err(enclosure_error(
                "the selected slot does not identify this bound foam's PCM capsule",
                "Select the exact capsule slot name from the bound formulation.",
            ));
        }
        Ok(support)
    }
}

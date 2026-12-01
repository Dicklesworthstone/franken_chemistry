//! Conditional final-after-CO₂ composition of foam with one conserved PCM capsule population.
//!
//! The support is the closed rectangle of escaped CO₂ mass and within-capsule
//! core share. Every pair is feasible under the model, with no probability law
//! implied. Feed and capsule mass are fixed. All mass except the escaped gas is
//! retained. Retained gas belongs to the non-capsule remainder ("matrix").
//! Capsule damage, additional loss streams, and coupled core/gas constraints
//! require other models.

use crate::recipe::FormulationId;
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

fn enclosure_error(reason: &str, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::CompositionEnclosure, reason, repair)
}

/// Joint feasible compositions conditional on the declared batch and CO₂ support.
/// The commanded recipe identity is retained separately from the final basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoamComposition {
    formulation_id: FormulationId,
    feed_mass_g: Rational,
    capsule_mass_g: Rational,
    escaped_co2_mass_g: RationalInterval,
    capsule_core_share: RationalInterval,
    final_mass_g: RationalInterval,
}

/// One feasible article, with masses in grams. Core and shell partition the
/// capsule. Core, shell and matrix partition the final article.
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

/// Exact coordinate projections. Endpoints of different fields can require
/// different realizations. Evaluate the joint model for a composition at a point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoamEnclosure {
    /// Shared denominator range, with strictly positive lower endpoint.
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
    /// Declare fixed feed and capsule masses and an escaped-mass range in grams
    /// on the same batch basis. The caller must match these to the recipe.
    pub fn new(
        formulation_id: FormulationId,
        feed_mass_g: Rational,
        capsule_mass_g: Rational,
        escaped_co2_mass_g: RationalInterval,
        capsule_core_share: RationalInterval,
    ) -> Result<Self> {
        if feed_mass_g <= Rational::ZERO
            || capsule_mass_g < Rational::ZERO
            || escaped_co2_mass_g.lo() < Rational::ZERO
        {
            return Err(enclosure_error(
                "the foam balance needs a positive feed mass and nonnegative capsule and escaped masses",
                "Supply physical gram amounts on the same batch basis.",
            ));
        }
        if capsule_core_share.lo() < Rational::ZERO || capsule_core_share.hi() > Rational::ONE {
            return Err(enclosure_error(
                "the within-capsule core share extends outside [0, 1]",
                "Supply a bounded core mass fraction relative to the conserved capsule mass.",
            ));
        }
        let final_mass_g = RationalInterval::point(feed_mass_g).checked_sub(escaped_co2_mass_g)?;
        if final_mass_g.lo() <= Rational::ZERO {
            return Err(enclosure_error(
                "the final-after-co2 denominator can reach zero or become negative",
                "Supply a loss support strictly below the total feed mass.",
            ));
        }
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

    /// For fixed capsule mass M and core share c, the numerators are M, Mc,
    /// M(1−c), and F−g−M. Each is affine in (g, c), with F−g > 0 throughout.
    /// M/(F−g) increases in g, the core numerator increases in c, and the
    /// shell numerator decreases in c. The matrix fraction is the capsule
    /// complement. Thus every projected endpoint is attained on the box.
    pub fn marginals(&self) -> Result<FoamEnclosure> {
        let one = RationalInterval::point(Rational::ONE);
        let capsule = RationalInterval::point(self.capsule_mass_g);
        let core = capsule.checked_mul(self.capsule_core_share)?;
        let shell = capsule.checked_sub(core)?;
        // Each numerator here is nonnegative and depends only on c.
        // The positive denominator depends only on g, so opposing endpoints
        // are compatible. Compute only the two extremizing divisions.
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
}

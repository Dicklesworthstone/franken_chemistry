//! A declared correlated support for a recipe-bound PCM latent budget.
//!
//! One coordinate interpolates escaped gas, capsule core share and core DSC heat.
//! The segment is a caller-declared feasible set, not a covariance estimate or a
//! probability distribution. Its smaller bounds do not replace the parent box.

use super::{LatentPoint, PcmLatentBudget};
use crate::basis::coupled::{
    CoupledMassFraction, EnclosureMethod, EnclosureStatus, FractionEnclosure, MassState,
};
use crate::basis::realized::FoamRealization;
use crate::units::{invalid, label};
use fchem_elements::{Rational, RationalInterval, Result};

/// Simultaneous inputs to the same retained article and DSC reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmJointState {
    pub escaped_co2_mass_g: Rational,
    pub capsule_core_share: Rational,
    pub enthalpy_j_per_g_core: Rational,
}

/// A joint point with exact mass closure and conditional latent bookkeeping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JointLatentPoint {
    pub inputs: PcmJointState,
    pub article: FoamRealization,
    pub latent: LatentPoint,
}

/// A sound enclosure and attained inner range, in the output's physical unit.
///
/// `residual_gap` is the larger distance from an outer endpoint to its attained
/// inner endpoint. It is a numerical optimization gap, not measurement error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatentQuantityEnclosure {
    pub bounds: RationalInterval,
    pub attained: RationalInterval,
    pub residual_gap: Rational,
    pub method: EnclosureMethod,
    pub status: EnclosureStatus,
    pub subdivisions: u32,
}

/// Separate projections of one segment; they are not independently selectable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JointLatentEnclosure {
    pub total_batch_j: LatentQuantityEnclosure,
    pub per_final_g_j: LatentQuantityEnclosure,
    /// Exact minimum of the affine final mass over the complete segment.
    pub denominator_lower_bound_g: Rational,
}

/// Complete parent budget and a sourced line segment in its input support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmLatentSegment<'a> {
    budget: PcmLatentBudget<'a>,
    start: PcmJointState,
    end: PcmJointState,
    source: String,
}

fn interpolate(a: Rational, b: Rational, t: Rational) -> Result<Rational> {
    if t == Rational::ZERO || a == b {
        return Ok(a);
    }
    if t == Rational::ONE {
        return Ok(b);
    }
    a.checked_add(b.checked_sub(a)?.checked_mul(t)?)
}

fn scaled(value: FractionEnclosure, scale: Rational) -> Result<LatentQuantityEnclosure> {
    let scale_interval = RationalInterval::point(scale);
    Ok(LatentQuantityEnclosure {
        bounds: value.bounds.checked_mul(scale_interval)?,
        attained: value.attained.checked_mul(scale_interval)?,
        residual_gap: value.residual_gap.checked_mul(scale)?,
        method: value.method,
        status: value.status,
        subdivisions: value.subdivisions,
    })
}

impl<'a> PcmLatentSegment<'a> {
    pub(super) fn new(
        budget: PcmLatentBudget<'a>,
        start: PcmJointState,
        end: PcmJointState,
        source: String,
    ) -> Result<Self> {
        label(&source, "joint PCM support source")?;
        // The parent's input support is a closed box and final mass is affine.
        // Valid endpoints therefore prove membership and strictly positive final
        // mass everywhere on this segment; samples are not used as that proof.
        for state in [start, end] {
            budget.evaluate(
                state.escaped_co2_mass_g,
                state.capsule_core_share,
                state.enthalpy_j_per_g_core,
            )?;
        }
        Ok(Self {
            budget,
            start,
            end,
            source,
        })
    }

    pub fn budget(&self) -> &PcmLatentBudget<'a> {
        &self.budget
    }
    pub fn start(&self) -> PcmJointState {
        self.start
    }
    pub fn end(&self) -> PcmJointState {
        self.end
    }
    pub fn source(&self) -> &str {
        &self.source
    }
    pub const fn admitted(&self) -> bool {
        false
    }

    /// Evaluate one coordinate in [0,1], using it for every correlated input.
    pub fn evaluate(&self, t: Rational) -> Result<JointLatentPoint> {
        if t < Rational::ZERO || t > Rational::ONE {
            return Err(invalid(
                "the joint PCM coordinate lies outside [0, 1]",
                "Choose a coordinate inside the declared finite joint segment; do not independently select its displayed marginal bounds.",
            ));
        }
        let inputs = PcmJointState {
            escaped_co2_mass_g: interpolate(
                self.start.escaped_co2_mass_g,
                self.end.escaped_co2_mass_g,
                t,
            )?,
            capsule_core_share: interpolate(
                self.start.capsule_core_share,
                self.end.capsule_core_share,
                t,
            )?,
            enthalpy_j_per_g_core: interpolate(
                self.start.enthalpy_j_per_g_core,
                self.end.enthalpy_j_per_g_core,
                t,
            )?,
        };
        let article = self
            .budget
            .composition()
            .evaluate(inputs.escaped_co2_mass_g, inputs.capsule_core_share)?;
        let latent = self.budget.evaluate(
            inputs.escaped_co2_mass_g,
            inputs.capsule_core_share,
            inputs.enthalpy_j_per_g_core,
        )?;
        Ok(JointLatentPoint {
            inputs,
            article,
            latent,
        })
    }

    /// Enclose every point, including nonlinear interior extrema, using exact
    /// rational arithmetic. `subdivisions` is bounded by MAX_SUBDIVISIONS.
    /// Constant-denominator quadratics use their analytic stationary point;
    /// varying-denominator nonlinear maps use sound interval subdivision.
    pub fn enclosure(&self, subdivisions: u32) -> Result<JointLatentEnclosure> {
        let composition = self.budget.composition();
        let capsule_mass = composition.capsule_mass_g();
        let heat_scale = self
            .start
            .enthalpy_j_per_g_core
            .max(self.end.enthalpy_j_per_g_core);
        // Unit normalization only: zero heat is mapped to zero without division.
        // This scale is not a new empirical parameter or a change of mass basis.
        let heat_divisor = if heat_scale.is_zero() {
            Rational::ONE
        } else {
            heat_scale
        };
        let total_state = |input: PcmJointState| -> Result<MassState> {
            Ok(MassState {
                carrier_mass: input.capsule_core_share,
                payload_share: input.enthalpy_j_per_g_core.checked_div(heat_divisor)?,
                basis_mass: Rational::ONE,
            })
        };
        let final_state = |input: PcmJointState| -> Result<MassState> {
            Ok(MassState {
                carrier_mass: capsule_mass.checked_mul(input.capsule_core_share)?,
                payload_share: input.enthalpy_j_per_g_core.checked_div(heat_divisor)?,
                basis_mass: composition
                    .feed_mass_g()
                    .checked_sub(input.escaped_co2_mass_g)?,
            })
        };
        let total = CoupledMassFraction::new(total_state(self.start)?, total_state(self.end)?)?
            .enclose(subdivisions)?;
        let per_final = CoupledMassFraction::new(final_state(self.start)?, final_state(self.end)?)?
            .enclose(subdivisions)?;
        Ok(JointLatentEnclosure {
            denominator_lower_bound_g: per_final.denominator_lower_bound,
            total_batch_j: scaled(total, capsule_mass.checked_mul(heat_divisor)?)?,
            per_final_g_j: scaled(per_final, heat_divisor)?,
        })
    }
}

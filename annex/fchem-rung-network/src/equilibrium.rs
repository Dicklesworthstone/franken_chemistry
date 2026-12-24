//! Isotropic equilibrium Young's modulus on the network's dry reference volume.
//!
//! The conversion in plan §12.3 requires permanent shear and a bulk response
//! for the same state. The public input admits only permanent network members.

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fs_ivl::Interval;

use crate::entanglement::EntangledPlateauResponse;
use crate::plateau::{PlateauResponse, invalid, nonnegative, numeric};
use crate::tg::below_temperature_limit;

/// A permanent shear member tied to its complete underlying network response.
#[derive(Debug, Clone, Copy)]
pub enum PermanentMember<'a> {
    Affine(&'a PlateauResponse),
    Phantom(&'a PlateauResponse),
    Trapped(&'a EntangledPlateauResponse),
}

/// Caller-declared relaxed bulk modulus of a homogeneous isotropic material
/// on its dry reference volume, over the specified temperature and family-A
/// conversion bands. Positive finite K allows compressible materials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquilibriumBulk {
    scope: String,
    temperature_k: RationalInterval,
    conversion_a: RationalInterval,
    modulus_pa: QuantityInput,
}

impl EquilibriumBulk {
    pub fn isotropic_dry(
        scope: impl Into<String>,
        temperature_k: RationalInterval,
        conversion_a: RationalInterval,
        modulus_pa: QuantityInput,
    ) -> Result<Self> {
        let scope = scope.into();
        if scope.trim().is_empty() || scope.len() > 512 {
            return Err(invalid(
                "an equilibrium bulk response needs a bounded family/phase label",
                "Declare the same homogeneous isotropic phase as the network query.",
            ));
        }
        if modulus_pa.kind() == InputKind::Command || modulus_pa.bounds().lo() <= Rational::ZERO {
            return Err(invalid(
                "the entire sourced equilibrium bulk modulus must be positive",
                "Supply a measured or authored positive relaxed bulk modulus in Pa for this dry reference state.",
            ));
        }
        if let Some((reason, repair)) =
            below_temperature_limit("reference temperature of the bulk modulus", temperature_k)
        {
            return Err(invalid(reason, &repair));
        }
        if conversion_a.lo() < Rational::ZERO || conversion_a.hi() > Rational::ONE {
            return Err(invalid(
                "the conversions of the equilibrium bulk modulus are outside the physical domain",
                "Supply family-A conversions in [0,1].",
            ));
        }
        Ok(Self {
            scope,
            temperature_k,
            conversion_a,
            modulus_pa,
        })
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }
    pub fn temperature_k(&self) -> RationalInterval {
        self.temperature_k
    }
    pub fn conversion_a(&self) -> RationalInterval {
        self.conversion_a
    }
    pub fn modulus_pa(&self) -> &QuantityInput {
        &self.modulus_pa
    }

    /// Return the conditional equilibrium uniaxial Young's modulus in Pa.
    /// No temporary precursor plateau or finite-frequency response can enter.
    pub fn young_pa(&self, member: PermanentMember<'_>) -> Result<Interval> {
        let (response, shear) = match member {
            PermanentMember::Affine(r) => (r, r.affine_permanent_shear_pa()),
            PermanentMember::Phantom(r) => (r, r.phantom_permanent_shear_pa()),
            PermanentMember::Trapped(r) => (r.chemical(), r.permanent_shear_pa()),
        };
        let temperature = response.query().use_temperature_k().bounds();
        let conversion = response.density().input().conversion_a().bounds();
        if self.scope != response.query().scope()
            || temperature.lo() < self.temperature_k.lo()
            || temperature.hi() > self.temperature_k.hi()
            || conversion.lo() < self.conversion_a.lo()
            || conversion.hi() > self.conversion_a.hi()
        {
            return Err(invalid(
                "the network phase, temperature or conversion is outside the declared bulk response",
                "Supply a dry equilibrium bulk modulus covering the same phase and the complete temperature and cure-state supports.",
            ));
        }
        let bulk = numeric(self.modulus_pa.bounds());
        // For G >= 0 and K > 0, E increases in each variable. Evaluate the
        // two extreme corners with outward rounding to avoid treating K in
        // numerator and denominator as independent copies of a wide band.
        let corner = |k: f64, g: f64| -> Result<Interval> {
            if g == 0.0 {
                return Ok(Interval::point(0.0));
            }
            let k3 = Interval::point(3.0) * Interval::point(k);
            let g = Interval::point(g);
            nonnegative(Interval::point(3.0) * k3 * g / (k3 + g))
        };
        Ok(Interval::new(
            corner(bulk.lo(), shear.lo())?.lo(),
            corner(bulk.hi(), shear.hi())?.hi(),
        ))
    }
}

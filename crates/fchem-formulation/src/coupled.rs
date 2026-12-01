//! Exact rational enclosures for a declared one-dimensional joint support.
//!
//! Carrier mass, payload share and basis mass interpolate along the same segment.
//! For example, weighed capsule mass can covary with core loading. The caller
//! declares that relationship. The support carries no probability law.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};

/// One simultaneous state. The two masses must use the same unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MassState {
    pub carrier_mass: Rational,
    pub payload_share: Rational,
    pub basis_mass: Rational,
}

/// The closed line segment between two states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoupledMassFraction {
    start: MassState,
    end: MassState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnclosureMethod {
    LinearFractionalEndpoints,
    RationalIntervalSubdivision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnclosureStatus {
    Exact,
    Conservative,
}

/// The continuous map attains every value in the inner range. The outer
/// range covers every realization. The gap bounds the error at either end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FractionEnclosure {
    pub bounds: RationalInterval,
    pub attained: RationalInterval,
    pub residual_gap: Rational,
    pub denominator_lower_bound: Rational,
    pub method: EnclosureMethod,
    pub status: EnclosureStatus,
    pub subdivisions: u32,
}

pub const MAX_SUBDIVISIONS: u32 = 65_536;

fn invalid(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionEnclosure,
        reason,
        "Specify physical endpoints, a strictly positive basis, and a supported subdivision count.",
    )
}

fn range(a: Rational, b: Rational) -> Result<RationalInterval> {
    RationalInterval::new(a.min(b), a.max(b))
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

impl MassState {
    fn validate(self) -> Result<()> {
        if self.basis_mass <= Rational::ZERO {
            return Err(invalid(
                "basis mass must stay strictly positive over the support",
            ));
        }
        if self.carrier_mass < Rational::ZERO || self.carrier_mass > self.basis_mass {
            return Err(invalid("carrier mass must lie between zero and basis mass"));
        }
        if self.payload_share < Rational::ZERO || self.payload_share > Rational::ONE {
            return Err(invalid("payload share must lie in [0, 1]"));
        }
        Ok(())
    }

    fn carrier_fraction(self) -> Result<Rational> {
        self.carrier_mass.checked_div(self.basis_mass)
    }

    fn fraction(self) -> Result<Rational> {
        self.carrier_fraction()?.checked_mul(self.payload_share)
    }
}

impl CoupledMassFraction {
    pub fn new(start: MassState, end: MassState) -> Result<Self> {
        // All four physical inequalities are affine; validity at the endpoints
        // proves validity, including strict denominator positivity, throughout.
        start.validate()?;
        end.validate()?;
        Ok(Self { start, end })
    }

    fn state_at(self, t: Rational) -> Result<MassState> {
        Ok(MassState {
            carrier_mass: interpolate(self.start.carrier_mass, self.end.carrier_mass, t)?,
            payload_share: interpolate(self.start.payload_share, self.end.payload_share, t)?,
            basis_mass: interpolate(self.start.basis_mass, self.end.basis_mass, t)?,
        })
    }

    /// Evaluate at a shared segment coordinate in [0, 1].
    pub fn evaluate(self, t: Rational) -> Result<Rational> {
        if t < Rational::ZERO || t > Rational::ONE {
            return Err(invalid("realization is outside the declared segment"));
        }
        self.state_at(t)?.fraction()
    }

    /// Select the enclosure method from the expression and its declared support.
    pub fn enclose(self, subdivisions: u32) -> Result<FractionEnclosure> {
        if !(1..=MAX_SUBDIVISIONS).contains(&subdivisions) {
            return Err(invalid("subdivision count must be in 1..=65536"));
        }
        let denominator_lower_bound = self.start.basis_mass.min(self.end.basis_mass);
        let endpoints = range(self.start.fraction()?, self.end.fraction()?)?;
        if self.start.carrier_mass == self.end.carrier_mass
            || self.start.payload_share == self.end.payload_share
        {
            // A ratio of affine functions with positive divisor on a segment
            // is monotone or constant: its derivative has a fixed sign.
            return Ok(FractionEnclosure {
                bounds: endpoints,
                attained: endpoints,
                residual_gap: Rational::ZERO,
                denominator_lower_bound,
                method: EnclosureMethod::LinearFractionalEndpoints,
                status: EnclosureStatus::Exact,
                subdivisions: 1,
            });
        }
        let center = self.evaluate(Rational::new(1, 2)?)?;
        let mut inner_lo = endpoints.lo().min(center);
        let mut inner_hi = endpoints.hi().max(center);
        let mut outer_lo = endpoints.lo();
        let mut outer_hi = endpoints.hi();
        let mut left_share = self.start.payload_share;
        let mut left_carrier = self.start.carrier_fraction()?;
        for index in 1..=subdivisions {
            let right = self.state_at(Rational::new(index.into(), subdivisions.into())?)?;
            let right_carrier = right.carrier_fraction()?;
            // Carrier/basis has an exact local range between its endpoints.
            // Multiplying by the local share interval encloses the entire cell.
            let enclosure = range(left_carrier, right_carrier)?
                .checked_mul(range(left_share, right.payload_share)?)?;
            outer_lo = outer_lo.min(enclosure.lo());
            outer_hi = outer_hi.max(enclosure.hi());
            let witness = right_carrier.checked_mul(right.payload_share)?;
            inner_lo = inner_lo.min(witness);
            inner_hi = inner_hi.max(witness);
            left_carrier = right_carrier;
            left_share = right.payload_share;
        }
        let residual_gap = inner_lo
            .checked_sub(outer_lo)?
            .max(outer_hi.checked_sub(inner_hi)?);
        Ok(FractionEnclosure {
            bounds: RationalInterval::new(outer_lo, outer_hi)?,
            attained: RationalInterval::new(inner_lo, inner_hi)?,
            residual_gap,
            denominator_lower_bound,
            method: EnclosureMethod::RationalIntervalSubdivision,
            status: if residual_gap.is_zero() {
                EnclosureStatus::Exact
            } else {
                EnclosureStatus::Conservative
            },
            subdivisions,
        })
    }
}

//! Exact rational enclosures for a declared one-dimensional joint support
//! (harmonized from `origin/main` `f76d3bc`).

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
    QuadraticStationaryPoint,
    RationalIntervalSubdivision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnclosureStatus {
    Exact,
    Conservative,
}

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

pub(super) fn interpolate(a: Rational, b: Rational, t: Rational) -> Result<Rational> {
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

    /// Middle control value of the rational quadratic on this subinterval.
    /// Write carrier, share and basis as m, p and b. Expanding m(t)p(t)/b(t)
    /// in the quadratic Bernstein basis gives a weighted average of the two
    /// endpoint fractions and (m0 p1 + m1 p0)/(b0 + b1). The weights are
    /// b0 (1-t)^2, (b0+b1)t(1-t) and b1 t^2, all nonnegative with positive sum.
    /// The middle control lies between the two cross-products of the
    /// marginal intervals. It need not be attainable on the segment.
    fn middle_control(self, right: Self) -> Result<Rational> {
        self.carrier_mass
            .checked_mul(right.payload_share)?
            .checked_add(right.carrier_mass.checked_mul(self.payload_share)?)?
            .checked_div(self.basis_mass.checked_add(right.basis_mass)?)
    }
}

impl CoupledMassFraction {
    pub fn new(start: MassState, end: MassState) -> Result<Self> {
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
    /// An exact proof on the whole segment uses one interval regardless of budget.
    pub fn enclose(self, subdivisions: u32) -> Result<FractionEnclosure> {
        if !(1..=MAX_SUBDIVISIONS).contains(&subdivisions) {
            return Err(invalid("subdivision count must be in 1..=65536"));
        }
        let denominator_lower_bound = self.start.basis_mass.min(self.end.basis_mass);
        let exact = |bounds, method| FractionEnclosure {
            bounds,
            attained: bounds,
            residual_gap: Rational::ZERO,
            denominator_lower_bound,
            method,
            status: EnclosureStatus::Exact,
            subdivisions: 1,
        };
        let left = self.start.carrier_fraction()?;
        let right = self.end.carrier_fraction()?;
        let p = self.start.payload_share;
        let q = self.end.payload_share;
        let endpoints = range(left.checked_mul(p)?, right.checked_mul(q)?)?;
        if self.start.carrier_mass == self.end.carrier_mass
            || self.start.payload_share == self.end.payload_share
        {
            return Ok(exact(endpoints, EnclosureMethod::LinearFractionalEndpoints));
        }
        // With a constant denominator the product is a quadratic in the shared
        // coordinate. Its only possible interior extremum is rational, so there
        // is no need to approximate it by a grid (or miss it by using vertices).
        if self.start.basis_mass == self.end.basis_mass {
            let dc = self.end.carrier_mass.checked_sub(self.start.carrier_mass)?;
            let dp = self
                .end
                .payload_share
                .checked_sub(self.start.payload_share)?;
            let quadratic = dc.checked_mul(dp)?;
            let linear = self
                .start
                .carrier_mass
                .checked_mul(dp)?
                .checked_add(self.start.payload_share.checked_mul(dc)?)?;
            let stationary = Rational::ZERO
                .checked_sub(linear)?
                .checked_div(Rational::integer(2).checked_mul(quadratic)?)?;
            let bounds = if stationary > Rational::ZERO && stationary < Rational::ONE {
                let value = self.evaluate(stationary)?;
                RationalInterval::new(endpoints.lo().min(value), endpoints.hi().max(value))?
            } else {
                endpoints
            };
            return Ok(exact(bounds, EnclosureMethod::QuadraticStationaryPoint));
        }
        // Both factors are nonnegative and monotone. If they move together,
        // their product has the same ordering. Otherwise the middle control
        // can still prove the whole segment lies between the endpoints.
        if (left <= right && p <= q)
            || (left >= right && p >= q)
            || endpoints.contains(self.start.middle_control(self.end)?)
        {
            return Ok(exact(
                endpoints,
                EnclosureMethod::RationalIntervalSubdivision,
            ));
        }
        let center = self.evaluate(Rational::new(1, 2)?)?;
        let mut inner_lo = endpoints.lo().min(center);
        let mut inner_hi = endpoints.hi().max(center);
        let mut outer_lo = endpoints.lo();
        let mut outer_hi = endpoints.hi();
        let mut left = self.start;
        for index in 1..=subdivisions {
            let right = self.state_at(Rational::new(index.into(), subdivisions.into())?)?;
            let control = left.middle_control(right)?;
            let witness = right.fraction()?;
            outer_lo = outer_lo.min(control).min(witness);
            outer_hi = outer_hi.max(control).max(witness);
            inner_lo = inner_lo.min(witness);
            inner_hi = inner_hi.max(witness);
            left = right;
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

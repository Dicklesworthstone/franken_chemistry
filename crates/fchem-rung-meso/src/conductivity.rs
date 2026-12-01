//! Exact conduction bounds for two isotropic phases in three dimensions.
//!
//! The input fraction is a volume fraction. These models include neither
//! interface resistance nor radiation, convection, or a phase transition.
//! The bounds are conditional on that composite model, not measured material
//! uncertainty or an admission grant.

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::QuantityInput;

use crate::{fraction_input, material_positive};

/// Source-qualified conductivity supports in W/(m K) and phase-2 volume fraction.
/// The declared supports are enclosed independently; no correlation is inferred.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConductivityInput {
    phase1_k: QuantityInput,
    phase2_k: QuantityInput,
    phase2_volume_fraction: QuantityInput,
}

impl ConductivityInput {
    pub fn new(
        phase1_k: QuantityInput,
        phase2_k: QuantityInput,
        phase2_volume_fraction: QuantityInput,
    ) -> Result<Self> {
        material_positive(&phase1_k, "phase 1 conductivity in W/(m K)")?;
        material_positive(&phase2_k, "phase 2 conductivity in W/(m K)")?;
        fraction_input(&phase2_volume_fraction, "phase 2 volume fraction")?;
        Ok(Self {
            phase1_k,
            phase2_k,
            phase2_volume_fraction,
        })
    }

    pub fn phase1_k(&self) -> &QuantityInput {
        &self.phase1_k
    }
    pub fn phase2_k(&self) -> &QuantityInput {
        &self.phase2_k
    }
    pub fn phase2_volume_fraction(&self) -> &QuantityInput {
        &self.phase2_volume_fraction
    }
}

/// Ranges of the named model bounds, all in W/(m K), on the retained input box.
/// An interval on one bound encloses its variation with the supplied inputs;
/// `enclosure` additionally spans the two Hashin-Shtrikman model bounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConductivityBounds {
    input: ConductivityInput,
    wiener_series: RationalInterval,
    wiener_parallel: RationalInterval,
    hashin_shtrikman_lower: RationalInterval,
    hashin_shtrikman_upper: RationalInterval,
    maxwell_phase1_continuous: RationalInterval,
    maxwell_phase2_continuous: RationalInterval,
    enclosure: RationalInterval,
}

impl ConductivityBounds {
    pub fn input(&self) -> &ConductivityInput {
        &self.input
    }
    pub fn wiener_series(&self) -> RationalInterval {
        self.wiener_series
    }
    pub fn wiener_parallel(&self) -> RationalInterval {
        self.wiener_parallel
    }
    pub fn hashin_shtrikman_lower(&self) -> RationalInterval {
        self.hashin_shtrikman_lower
    }
    pub fn hashin_shtrikman_upper(&self) -> RationalInterval {
        self.hashin_shtrikman_upper
    }
    /// Maxwell-Eucken with phase 1 as the continuous matrix, regardless of
    /// which phase is less conductive. It can be either HS endpoint.
    pub fn maxwell_phase1_continuous(&self) -> RationalInterval {
        self.maxwell_phase1_continuous
    }
    /// Maxwell-Eucken with phase 2 as the continuous matrix.
    pub fn maxwell_phase2_continuous(&self) -> RationalInterval {
        self.maxwell_phase2_continuous
    }
    /// Outer HS enclosure: the smallest lower HS value through the largest
    /// upper HS value on the independent input supports. Wiener bounds remain
    /// separately available for their broader series/parallel topology range.
    pub fn enclosure(&self) -> RationalInterval {
        self.enclosure
    }
}

#[derive(Clone, Copy)]
struct ScalarBounds {
    series: Rational,
    parallel: Rational,
    lower: Rational,
    upper: Rational,
    phase1: Rational,
    phase2: Rational,
}

impl ScalarBounds {
    fn pure(k: Rational) -> Self {
        Self {
            series: k,
            parallel: k,
            lower: k,
            upper: k,
            phase1: k,
            phase2: k,
        }
    }
}

/// k_m [2(1-phi) k_m + (1+2phi) k_i] /
///     [(2+phi) k_m + (1-phi) k_i].
/// This positive-denominator form has no reciprocal conductivity contrast;
/// equal conductivities and pure-phase limits need no singular cancellation.
fn maxwell(matrix: Rational, inclusion: Rational, phi: Rational) -> Result<Rational> {
    let two = Rational::integer(2);
    let remaining = Rational::ONE.checked_sub(phi)?;
    let numerator = matrix
        .checked_mul(two.checked_mul(remaining)?)?
        .checked_add(inclusion.checked_mul(Rational::ONE.checked_add(two.checked_mul(phi)?)?)?)?;
    let denominator = matrix
        .checked_mul(two.checked_add(phi)?)?
        .checked_add(inclusion.checked_mul(remaining)?)?;
    matrix.checked_mul(numerator.checked_div(denominator)?)
}

fn scalar(k1: Rational, k2: Rational, phi: Rational) -> Result<ScalarBounds> {
    if phi.is_zero() || k1 == k2 {
        return Ok(ScalarBounds::pure(k1));
    }
    if phi == Rational::ONE {
        return Ok(ScalarBounds::pure(k2));
    }
    let remaining = Rational::ONE.checked_sub(phi)?;
    let series = Rational::ONE.checked_div(
        remaining
            .checked_div(k1)?
            .checked_add(phi.checked_div(k2)?)?,
    )?;
    let parallel = remaining
        .checked_mul(k1)?
        .checked_add(phi.checked_mul(k2)?)?;
    let phase1 = maxwell(k1, k2, phi)?;
    let phase2 = maxwell(k2, k1, remaining)?;
    Ok(ScalarBounds {
        series,
        parallel,
        lower: phase1.min(phase2),
        upper: phase1.max(phase2),
        phase1,
        phase2,
    })
}

fn range(
    candidates: &[ScalarBounds; 4],
    select: impl Fn(&ScalarBounds) -> Rational,
) -> Result<RationalInterval> {
    let first = select(&candidates[0]);
    let (lo, hi) = candidates.iter().fold((first, first), |(lo, hi), point| {
        let value = select(point);
        (lo.min(value), hi.max(value))
    });
    RationalInterval::new(lo, hi)
}

/// Enclose every named bound on the full independent input box, using exact
/// monotone extrema rather than evaluations at a nominal composition.
///
/// Both Maxwell forms are nondecreasing in each conductivity. For matrix x,
/// inclusion y, and fraction p, write their denominator as D=(2+p)x+(1-p)y.
/// The inclusion derivative is 9 p x^2/D^2; the matrix derivative numerator
/// is AC x^2 + 2BC xy + BD' y^2, where A=2+p, B=1-p, C=2(1-p), D'=1+2p.
/// Every coefficient is nonnegative. Their fraction derivatives both have the
/// sign of k2-k1. The min/max of these two forms (the HS bounds) preserve that
/// monotonicity, as do the harmonic and arithmetic Wiener means. Thus minima
/// use both conductivity lower endpoints, maxima use both upper endpoints,
/// and testing both fraction endpoints suffices even when the k supports cross.
pub fn evaluate(input: &ConductivityInput) -> Result<ConductivityBounds> {
    let k1 = input.phase1_k.bounds();
    let k2 = input.phase2_k.bounds();
    let phi = input.phase2_volume_fraction.bounds();
    let candidates = [
        scalar(k1.lo(), k2.lo(), phi.lo())?,
        scalar(k1.lo(), k2.lo(), phi.hi())?,
        scalar(k1.hi(), k2.hi(), phi.lo())?,
        scalar(k1.hi(), k2.hi(), phi.hi())?,
    ];
    let lower = range(&candidates, |point| point.lower)?;
    let upper = range(&candidates, |point| point.upper)?;
    Ok(ConductivityBounds {
        input: input.clone(),
        wiener_series: range(&candidates, |point| point.series)?,
        wiener_parallel: range(&candidates, |point| point.parallel)?,
        hashin_shtrikman_lower: lower,
        hashin_shtrikman_upper: upper,
        maxwell_phase1_continuous: range(&candidates, |point| point.phase1)?,
        maxwell_phase2_continuous: range(&candidates, |point| point.phase2)?,
        enclosure: RationalInterval::new(lower.lo(), upper.hi())?,
    })
}

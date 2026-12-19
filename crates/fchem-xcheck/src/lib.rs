//! `fchem-xcheck`: a second, independently written molar-mass enclosure checker (bead FW-58.02).
//!
//! It shares no code and no reading with the main workspace. Its only inputs are the FW-58.01 clean-room
//! transcriptions in `data/` and the FW-56.01 statement, which it implements as follows.
//!
//! - **Standard atomic weight.** For an element printed as `[a, b]`, lookup keeps the two printed ends. For
//!   `v(u)` it returns `[v − u, v + u]`, with `u` scaled to the last printed digit of `v`. Weights are
//!   dimensionless exact decimals. An element without a standard weight refuses.
//! - **M_u.** The CODATA 2022 molar mass constant lies in `(1.00000000105 ± 5 × 0.00000000031)` g/mol. The
//!   factor 5 is a coverage convention.
//! - **Molar mass from element counts.** For a nonzero, unlabelled count vector with `0 ≤ nₑ ≤ 2^53`, every
//!   `wₑ ∈ Wₑ` and every allowed `μ`, the value `μ Σ nₑwₑ` lies in the result. Every quantity is positive, so
//!   the tightest result is `[μ_lo · Σ nₑ·lowₑ, μ_hi · Σ nₑ·highₑ]`, and both ends are attained. [`enclosure`]
//!   returns exactly that interval as exact rationals.
//! - **The inference that fails.** A point at each interval's midpoint, or `M_u` taken as exactly 1 g/mol,
//!   does not cover all allowed weights. The tests show both.
//!
//! Arithmetic is exact on `i128` ([`Rational`]); an overflow is a typed refusal, never a wrapped value.

#![forbid(unsafe_code)]

mod data;
mod error;
mod formula;
mod rational;

pub use data::{
    CIAAW_TSV, CODATA_MU_TSV, MU_COVERAGE_FACTOR, MolarMassConstant, NO_STANDARD_WEIGHT,
    StandardWeight, Table, WeightKind, molar_mass_constant, table,
};
pub use error::XcheckError;
pub use formula::{Counts, MAX_COUNT, parse_formula};
pub use rational::Rational;

/// The molar-mass enclosure of `formula`, in g/mol: `(μ_lo · Σ nₑ·lowₑ, μ_hi · Σ nₑ·highₑ)`.
pub fn enclosure(formula: &str) -> Result<(Rational, Rational), XcheckError> {
    enclosure_of_counts(&parse_formula(formula)?)
}

/// [`enclosure`] with both ends as exact decimal strings (every end is a finite decimal).
pub fn enclosure_decimal(formula: &str) -> Result<(String, String), XcheckError> {
    let (lo, hi) = enclosure(formula)?;
    Ok((lo.to_decimal_string()?, hi.to_decimal_string()?))
}

/// A reduced `(numerator, denominator)` pair.
pub type Fraction = (i128, i128);

/// [`enclosure`] with both ends as reduced fractions.
pub fn enclosure_fraction(formula: &str) -> Result<(Fraction, Fraction), XcheckError> {
    let (lo, hi) = enclosure(formula)?;
    Ok((lo.to_pair(), hi.to_pair()))
}

/// The enclosure of an already-read count vector, with the pinned CODATA `M_u` interval.
pub fn enclosure_of_counts(counts: &Counts) -> Result<(Rational, Rational), XcheckError> {
    let mu = molar_mass_constant()?;
    enclosure_with_mu(counts, mu.lo, mu.hi)
}

/// The enclosure for an explicit `μ` interval `[mu_lo, mu_hi]` with `0 < mu_lo ≤ mu_hi`. The checker itself
/// always uses [`enclosure_of_counts`]; this is public so that a test can show what the wrong inference
/// `μ = 1` would return.
pub fn enclosure_with_mu(
    counts: &Counts,
    mu_lo: Rational,
    mu_hi: Rational,
) -> Result<(Rational, Rational), XcheckError> {
    if !(mu_lo.is_positive() && mu_lo <= mu_hi) {
        return Err(XcheckError::InvalidMuInterval);
    }
    let (sum_low, sum_high) = weighted_sums(counts)?;
    Ok((mu_lo.checked_mul(sum_low)?, mu_hi.checked_mul(sum_high)?))
}

/// `(Σ nₑ·lowₑ, Σ nₑ·highₑ)`, dimensionless and exact.
pub fn weighted_sums(counts: &Counts) -> Result<(Rational, Rational), XcheckError> {
    let t = table()?;
    let (mut lo, mut hi) = (Rational::ZERO, Rational::ZERO);
    for (symbol, n) in counts.iter() {
        let w = t.get(symbol).ok_or_else(|| XcheckError::UnknownElement {
            pos: 0,
            symbol: symbol.to_owned(),
        })?;
        let n = Rational::from_int(i128::from(n))?;
        lo = lo.checked_add(w.low.checked_mul(n)?)?;
        hi = hi.checked_add(w.high.checked_mul(n)?)?;
    }
    Ok((lo, hi))
}

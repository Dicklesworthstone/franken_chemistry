//! Exact moments of normalized, calibrated, discrete molar-mass populations.

use super::{DistributionBasis, MolarMassMoments};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};

pub const MAX_MOLAR_MASS_BINS: usize = 1024;

/// Positive point mass and its integrated fraction on the declared basis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MolarMassBin {
    pub molar_mass_g_mol: Rational,
    pub fraction: Rational,
}

fn invalid_table(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::MwdInvalid,
        reason,
        "Provide 1–1024 distinct positive molar masses in g/mol with positive integrated number or weight fractions summing exactly to one.",
    )
}

impl MolarMassMoments {
    /// Construct from point populations on a declared basis. The caller
    /// performs calibration and integration of any underlying detector trace.
    pub fn from_bins(
        mut bins: Vec<MolarMassBin>,
        basis: DistributionBasis,
        source: impl Into<String>,
        calibration: impl Into<String>,
    ) -> Result<Self> {
        if bins.is_empty() || bins.len() > MAX_MOLAR_MASS_BINS {
            return Err(invalid_table("molar-mass table outside bin-count limit"));
        }
        bins.sort_unstable_by_key(|bin| bin.molar_mass_g_mol);
        if bins
            .windows(2)
            .any(|p| p[0].molar_mass_g_mol == p[1].molar_mass_g_mol)
        {
            return Err(invalid_table("duplicate molar masses in table"));
        }
        let mut total = Rational::ZERO;
        for bin in &bins {
            if bin.molar_mass_g_mol <= Rational::ZERO
                || bin.fraction <= Rational::ZERO
                || bin.fraction > Rational::ONE
            {
                return Err(invalid_table(
                    "each populated bin needs a positive mass and a fraction in (0,1]",
                ));
            }
            total = total.checked_add(bin.fraction)?;
        }
        if total != Rational::ONE {
            return Err(invalid_table(
                "molar-mass fractions must sum exactly to one",
            ));
        }

        let weighted_mean = bins.iter().try_fold(Rational::ZERO, |sum, b| {
            sum.checked_add(b.fraction.checked_mul(b.molar_mass_g_mol)?)
        })?;
        let (mn, mw) = match basis {
            DistributionBasis::Number => {
                let mn = weighted_mean;
                // Form the weight fraction n_i M_i / Mn before multiplying by
                // M_i again, so even a very large pure mass needs no square.
                let mw = bins.iter().try_fold(Rational::ZERO, |sum, b| {
                    let w = b
                        .fraction
                        .checked_mul(b.molar_mass_g_mol)?
                        .checked_div(mn)?;
                    sum.checked_add(w.checked_mul(b.molar_mass_g_mol)?)
                })?;
                (mn, mw)
            }
            DistributionBasis::Weight => {
                let inverse_mn = bins.iter().try_fold(Rational::ZERO, |sum, b| {
                    sum.checked_add(b.fraction.checked_div(b.molar_mass_g_mol)?)
                })?;
                (Rational::ONE.checked_div(inverse_mn)?, weighted_mean)
            }
        };
        let mut result = Self::new(mn, mw, basis, source, calibration)?;
        result.bins = Some(bins.into_boxed_slice());
        Ok(result)
    }

    /// Declared discrete support, in mass order. Absent for moments-only input.
    pub fn bins(&self) -> Option<&[MolarMassBin]> {
        self.bins.as_deref()
    }
}

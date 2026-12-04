//! Polymer architecture (plan §13.4): linear, branched, star, or network precursor with a functionality
//! distribution. Branch-length distributions, sequence architecture and tacticity are separate explicit
//! [`crate::Microstructure`] fields (BD-552.05); none is inferred from this topology (§30.8).

use crate::refusal::SpecError;
use fchem_elements::Rational;
use std::collections::BTreeMap;

/// The architecture of a polymer spec.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Architecture {
    /// Every repeat unit bifunctional (checked by [`crate::PolymerSpec::new`]).
    Linear,
    /// Branched; branch-length distribution is a separate [`crate::Microstructure`] declaration.
    Branched,
    /// A star with a stated arm count.
    Star(StarArms),
    /// A network precursor with its stated functionality distribution.
    NetworkPrecursor(FunctionalityDistribution),
}

impl Architecture {
    /// The stable encoding byte. Never renumber: it is hashed into every `PolymerSpecId`.
    pub(crate) const fn tag(&self) -> u8 {
        match self {
            Architecture::Linear => 1,
            Architecture::Branched => 2,
            Architecture::Star(_) => 3,
            Architecture::NetworkPrecursor(_) => 4,
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Architecture::Linear => "linear",
            Architecture::Branched => "branched",
            Architecture::Star(_) => "star",
            Architecture::NetworkPrecursor(_) => "network-precursor",
        }
    }
}

/// The arm count of a star: at least three (two arms are a linear chain).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StarArms(u32);

impl StarArms {
    pub fn new(arms: u32) -> Result<Self, SpecError> {
        if arms < 3 {
            return Err(SpecError::Architecture(format!(
                "a star has at least 3 arms, not {arms}; two arms are a linear chain"
            )));
        }
        Ok(Self(arms))
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A functionality distribution by number fraction: functionality f ≥ 1 mapped to its exact number fraction. Every
/// fraction is positive and the fractions sum to exactly 1 (no float closure tolerance). It is stated, never inferred
/// from an average functionality.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionalityDistribution(BTreeMap<u32, Rational>);

impl FunctionalityDistribution {
    pub fn new(entries: impl IntoIterator<Item = (u32, Rational)>) -> Result<Self, SpecError> {
        let mut map = BTreeMap::new();
        let mut total = Rational::ZERO;
        let bad = |reason: String| Err(SpecError::Architecture(reason));
        for (functionality, fraction) in entries {
            if functionality == 0 {
                return bad("functionality 0 is not a reactive species".to_owned());
            }
            if fraction <= Rational::ZERO {
                return bad(format!(
                    "functionality {functionality} has a non-positive number fraction {fraction}"
                ));
            }
            if map.insert(functionality, fraction).is_some() {
                return bad(format!("functionality {functionality} is listed twice"));
            }
            total = match total.checked_add(fraction) {
                Ok(sum) => sum,
                Err(refusal) => return bad(refusal.reason),
            };
        }
        if map.is_empty() {
            return bad("a functionality distribution needs at least one entry".to_owned());
        }
        if total != Rational::ONE {
            return bad(format!(
                "number fractions sum to {total}, not exactly 1; state exact fractions"
            ));
        }
        Ok(Self(map))
    }

    /// Functionality to number fraction, in ascending functionality.
    pub fn fractions(&self) -> &BTreeMap<u32, Rational> {
        &self.0
    }
}

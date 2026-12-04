//! Declared polymer microstructure (BD-552.05; §13.4, §30.8).
//!
//! These are partial specifications, not properties inferred from a repeat-unit graph. In particular a sequence
//! class states no block length or composition profile, dyad fractions determine no triad distribution, and a
//! branch-length histogram states no correlation with functionality or molar mass. Unknowns remain explicit.

use crate::architecture::Architecture;
use crate::refusal::{Refusal, SpecError};
use fchem_elements::Rational;
use fchem_elements::codec::{self, Decoder, Encoder};
use std::collections::BTreeMap;

/// The declared sequence class, independent of the chain's topological architecture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SequenceArchitecture {
    #[default]
    Unknown,
    Block,
    Alternating,
    Gradient,
    Statistical,
}

impl SequenceArchitecture {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Block => "block",
            Self::Alternating => "alternating",
            Self::Gradient => "gradient",
            Self::Statistical => "statistical",
        }
    }

    const fn tag(self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::Block => 1,
            Self::Alternating => 2,
            Self::Gradient => 3,
            Self::Statistical => 4,
        }
    }
}

fn probability_sum(values: &[Rational]) -> Result<(), SpecError> {
    let mut total = Rational::ZERO;
    for value in values {
        if *value < Rational::ZERO || *value > Rational::ONE {
            return Err(SpecError::Field(
                "microstructure fractions must lie in [0, 1]".to_owned(),
            ));
        }
        total = total.checked_add(*value).map_err(Refusal::exact)?;
    }
    if total != Rational::ONE {
        return Err(SpecError::Field(format!(
            "microstructure fractions sum to {total}, not exactly 1; state exact fractions"
        )));
    }
    Ok(())
}

/// Number fractions of meso and racemo dyads. They sum to exactly one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DyadFractions {
    meso: Rational,
    racemo: Rational,
}

impl DyadFractions {
    pub fn new(meso: Rational, racemo: Rational) -> Result<Self, SpecError> {
        probability_sum(&[meso, racemo])?;
        Ok(Self { meso, racemo })
    }

    pub const fn meso(self) -> Rational {
        self.meso
    }

    pub const fn racemo(self) -> Rational {
        self.racemo
    }
}

/// Number fractions of unoriented `mm`, mixed (`mr` or `rm`), and `rr` triads.
///
/// The mixed bin includes both directions; it is counted once. No independent-dyad or Bernoulli assumption is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriadFractions {
    mm: Rational,
    mixed: Rational,
    rr: Rational,
}

impl TriadFractions {
    pub fn new(mm: Rational, mixed: Rational, rr: Rational) -> Result<Self, SpecError> {
        probability_sum(&[mm, mixed, rr])?;
        Ok(Self { mm, mixed, rr })
    }

    pub const fn mm(self) -> Rational {
        self.mm
    }

    pub const fn mixed(self) -> Rational {
        self.mixed
    }

    pub const fn rr(self) -> Rational {
        self.rr
    }
}

/// Stated stereochemical statistics. A dyad measurement never supplies unmeasured triad correlations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TacticityCorrelations {
    #[default]
    Unknown,
    Dyads(DyadFractions),
    Triads(TriadFractions),
}

/// A finite branch population: repeat-unit count per branch mapped to its exact number fraction.
///
/// This is a declared histogram, not an inferred distribution or a model for the branch chemistry. Empty, duplicate,
/// zero-length and zero-probability bins refuse, so each histogram has one sorted representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchLengthDistribution(BTreeMap<u32, Rational>);

impl BranchLengthDistribution {
    pub fn new(entries: impl IntoIterator<Item = (u32, Rational)>) -> Result<Self, SpecError> {
        let mut fractions = BTreeMap::new();
        for (length, fraction) in entries {
            if length == 0 || fraction <= Rational::ZERO {
                return Err(SpecError::Field(
                    "branch lengths and their number fractions must be positive".to_owned(),
                ));
            }
            if fractions.insert(length, fraction).is_some() {
                return Err(SpecError::Duplicate("branch length"));
            }
        }
        probability_sum(&fractions.values().copied().collect::<Vec<_>>())?;
        Ok(Self(fractions))
    }

    pub fn number_fractions(&self) -> &BTreeMap<u32, Rational> {
        &self.0
    }
}

/// Unknown branch lengths are distinct from the declaration that the chain has no branches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BranchLengths {
    #[default]
    Unknown,
    NoBranches,
    NumberFractions(BranchLengthDistribution),
}

/// The three independently declared microstructure fields. Every unknown is explicit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Microstructure {
    pub sequence: SequenceArchitecture,
    pub tacticity: TacticityCorrelations,
    pub branch_lengths: BranchLengths,
}

impl Microstructure {
    pub fn is_unknown(&self) -> bool {
        self.sequence == SequenceArchitecture::Unknown
            && self.tacticity == TacticityCorrelations::Unknown
            && self.branch_lengths == BranchLengths::Unknown
    }

    pub(crate) fn validate(&self, architecture: &Architecture) -> Result<(), SpecError> {
        if matches!(architecture, Architecture::Linear)
            && matches!(self.branch_lengths, BranchLengths::NumberFractions(_))
        {
            return Err(SpecError::Architecture(
                "a linear topology cannot carry a nonempty branch-length population".to_owned(),
            ));
        }
        if matches!(architecture, Architecture::Branched | Architecture::Star(_))
            && self.branch_lengths == BranchLengths::NoBranches
        {
            return Err(SpecError::Architecture(
                "a branched or star topology cannot declare that it has no branches".to_owned(),
            ));
        }
        Ok(())
    }

    pub(crate) fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.sequence.tag());
        match self.tacticity {
            TacticityCorrelations::Unknown => encoder.field(&0u8),
            TacticityCorrelations::Dyads(fractions) => {
                encoder.field(&1u8);
                encoder.field(&fractions.meso);
                encoder.field(&fractions.racemo);
            }
            TacticityCorrelations::Triads(fractions) => {
                encoder.field(&2u8);
                encoder.field(&fractions.mm);
                encoder.field(&fractions.mixed);
                encoder.field(&fractions.rr);
            }
        }
        match &self.branch_lengths {
            BranchLengths::Unknown => encoder.field(&0u8),
            BranchLengths::NoBranches => encoder.field(&1u8),
            BranchLengths::NumberFractions(distribution) => {
                encoder.field(&2u8);
                encoder.str_field("repeat-units");
                encoder.str_field("number-fraction");
                encoder.field(distribution.number_fractions());
            }
        }
    }

    pub(crate) fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let sequence = match decoder.field::<u8>()? {
            0 => SequenceArchitecture::Unknown,
            1 => SequenceArchitecture::Block,
            2 => SequenceArchitecture::Alternating,
            3 => SequenceArchitecture::Gradient,
            4 => SequenceArchitecture::Statistical,
            tag => {
                return Err(codec::malformed(&format!(
                    "sequence architecture tag {tag} is unknown"
                )));
            }
        };
        let invalid = |error: SpecError| codec::malformed(&error.to_string());
        let tacticity = match decoder.field::<u8>()? {
            0 => TacticityCorrelations::Unknown,
            1 => TacticityCorrelations::Dyads(
                DyadFractions::new(decoder.field()?, decoder.field()?).map_err(invalid)?,
            ),
            2 => TacticityCorrelations::Triads(
                TriadFractions::new(decoder.field()?, decoder.field()?, decoder.field()?)
                    .map_err(invalid)?,
            ),
            tag => return Err(codec::malformed(&format!("tacticity tag {tag} is unknown"))),
        };
        let branch_lengths = match decoder.field::<u8>()? {
            0 => BranchLengths::Unknown,
            1 => BranchLengths::NoBranches,
            2 => {
                let unit: String = decoder.field()?;
                let basis: String = decoder.field()?;
                if unit != "repeat-units" || basis != "number-fraction" {
                    return Err(codec::malformed(
                        "branch lengths require repeat-units and number-fraction basis",
                    ));
                }
                let fractions: BTreeMap<u32, Rational> = decoder.field()?;
                BranchLengths::NumberFractions(
                    BranchLengthDistribution::new(fractions).map_err(invalid)?,
                )
            }
            tag => {
                return Err(codec::malformed(&format!(
                    "branch-length tag {tag} is unknown"
                )));
            }
        };
        Ok(Self {
            sequence,
            tacticity,
            branch_lengths,
        })
    }
}

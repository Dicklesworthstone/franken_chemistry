//! Exact input accounting for the two distinct reactive-group families.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};

use crate::domain;

pub const MAX_SPECIES: usize = 128;
pub const MAX_FUNCTIONALITY: u32 = 64;

/// One declared molecular population carrying only A groups or only B groups.
/// Mass uses the caller's precursor inventory basis. Zero-functionality species
/// contribute mass and remain wholly in the chemical sol under this model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSpecies {
    name: String,
    functionality: u32,
    amount_mol: Rational,
    mass_g: Rational,
}

impl NetworkSpecies {
    pub fn new(
        name: impl Into<String>,
        functionality: u32,
        amount_mol: Rational,
        mass_g: Rational,
    ) -> Result<Self> {
        let name = name.into();
        if name.trim().is_empty() || name.len() > 512 {
            return Err(domain(
                "a network species needs a bounded nonblank name",
                "Supply a unique species name of at most 512 bytes.",
            ));
        }
        if functionality > MAX_FUNCTIONALITY {
            return Err(domain(
                "functionality exceeds the supported model envelope",
                "Declare a functionality distribution with every functionality at most 64.",
            ));
        }
        if amount_mol < Rational::ZERO
            || mass_g < Rational::ZERO
            || amount_mol.is_zero() != mass_g.is_zero()
        {
            return Err(domain(
                "species molecule count and mass must be nonnegative and vanish together",
                "Supply consistent molecule moles and precursor grams on one batch scale.",
            ));
        }
        Ok(Self {
            name,
            functionality,
            amount_mol,
            mass_g,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn functionality(&self) -> u32 {
        self.functionality
    }
    pub fn amount_mol(&self) -> Rational {
        self.amount_mol
    }
    pub fn mass_g(&self) -> Rational {
        self.mass_g
    }
}

/// Number and group distributions derived from the same counted population.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionalityDistribution {
    number_fractions: BTreeMap<u32, Rational>,
    group_fractions: BTreeMap<u32, Rational>,
    molecule_mol: Rational,
    group_mol: Rational,
    number_average: Rational,
    group_average: Rational,
}

impl FunctionalityDistribution {
    fn from_species(species: &[NetworkSpecies]) -> Result<Self> {
        let mut counts = BTreeMap::new();
        let mut molecule_mol = Rational::ZERO;
        let mut group_mol = Rational::ZERO;
        let mut second_moment = Rational::ZERO;
        for item in species {
            let n = item.amount_mol;
            if n.is_zero() {
                continue;
            }
            let f = Rational::integer(item.functionality.into());
            let groups = n.checked_mul(f)?;
            molecule_mol = molecule_mol.checked_add(n)?;
            group_mol = group_mol.checked_add(groups)?;
            second_moment = second_moment.checked_add(groups.checked_mul(f)?)?;
            let previous = counts.entry(item.functionality).or_insert(Rational::ZERO);
            *previous = previous.checked_add(n)?;
        }
        if group_mol.is_zero() {
            return Err(domain(
                "each reactive family requires a positive group count",
                "Supply at least one positive-mass population with positive functionality for each family.",
            ));
        }
        let mut number_fractions = BTreeMap::new();
        let mut group_fractions = BTreeMap::new();
        for (f, n) in counts {
            number_fractions.insert(f, n.checked_div(molecule_mol)?);
            if f > 0 {
                group_fractions.insert(
                    f,
                    n.checked_mul(Rational::integer(f.into()))?
                        .checked_div(group_mol)?,
                );
            }
        }
        Ok(Self {
            number_fractions,
            group_fractions,
            molecule_mol,
            group_mol,
            number_average: group_mol.checked_div(molecule_mol)?,
            group_average: second_moment.checked_div(group_mol)?,
        })
    }

    pub fn number_fractions(&self) -> &BTreeMap<u32, Rational> {
        &self.number_fractions
    }
    /// Fraction of all groups carried by each functionality, f N_f / Σ f N_f.
    pub fn groups(&self) -> &BTreeMap<u32, Rational> {
        &self.group_fractions
    }
    pub fn molecule_mol(&self) -> Rational {
        self.molecule_mol
    }
    pub fn group_mol(&self) -> Rational {
        self.group_mol
    }
    pub fn number_average(&self) -> Rational {
        self.number_average
    }
    pub fn group_average(&self) -> Rational {
        self.group_average
    }
}

/// A named pair of group families and their declared conversion support.
/// The definition of family A stays fixed even when A groups outnumber B.
/// Extent balance enforces p_B = (N_A/N_B) p_A throughout the support.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkInput {
    a: Vec<NetworkSpecies>,
    b: Vec<NetworkSpecies>,
    side_a: FunctionalityDistribution,
    side_b: FunctionalityDistribution,
    conversion_a: QuantityInput,
    conversion_b: RationalInterval,
    ratio_a_to_b: Rational,
    total_mass_g: Rational,
}

impl NetworkInput {
    pub fn new(
        mut a: Vec<NetworkSpecies>,
        mut b: Vec<NetworkSpecies>,
        conversion_a: QuantityInput,
    ) -> Result<Self> {
        if a.is_empty() || b.is_empty() || a.len().saturating_add(b.len()) > MAX_SPECIES {
            return Err(domain(
                "a network needs two nonempty families within 128 total species",
                "Declare the A and B populations on the same precursor basis.",
            ));
        }
        a.sort_by(|left, right| left.name.cmp(&right.name));
        b.sort_by(|left, right| left.name.cmp(&right.name));
        let mut names = BTreeSet::new();
        let mut total_mass_g = Rational::ZERO;
        for item in a.iter().chain(b.iter()) {
            if !names.insert(item.name.as_str()) {
                return Err(domain(
                    "network species names must be unique across both families",
                    "Use a unique population name once; mixed A/B functionality needs a model supporting it.",
                ));
            }
            total_mass_g = total_mass_g.checked_add(item.mass_g)?;
        }
        let side_a = FunctionalityDistribution::from_species(&a)?;
        let side_b = FunctionalityDistribution::from_species(&b)?;
        let ratio_a_to_b = side_a.group_mol.checked_div(side_b.group_mol)?;
        let p = conversion_a.bounds();
        if matches!(conversion_a.kind(), InputKind::Command) {
            return Err(domain(
                "conversion needs a sourced declared support",
                "Provide a measured, specified, illustrative, or traced derived conversion interval.",
            ));
        }
        if p.lo() < Rational::ZERO || p.hi() > Rational::ONE {
            return Err(domain(
                "A-group conversion extends outside [0, 1]",
                "Declare the fraction of family A groups reacted under the model.",
            ));
        }
        let conversion_b = p.checked_mul(RationalInterval::point(ratio_a_to_b))?;
        if conversion_b.hi() > Rational::ONE {
            return Err(domain(
                "declared conversion consumes more B groups than available",
                "Restrict A conversion to at most N_B/N_A, keeping the same declared family labels.",
            ));
        }
        Ok(Self {
            a,
            b,
            side_a,
            side_b,
            conversion_a,
            conversion_b,
            ratio_a_to_b,
            total_mass_g,
        })
    }

    pub fn a(&self) -> &[NetworkSpecies] {
        &self.a
    }
    pub fn b(&self) -> &[NetworkSpecies] {
        &self.b
    }
    pub fn side_a(&self) -> &FunctionalityDistribution {
        &self.side_a
    }
    pub fn side_b(&self) -> &FunctionalityDistribution {
        &self.side_b
    }
    pub fn conversion_a(&self) -> &QuantityInput {
        &self.conversion_a
    }
    pub fn conversion_b(&self) -> RationalInterval {
        self.conversion_b
    }
    pub fn ratio_a_to_b(&self) -> Rational {
        self.ratio_a_to_b
    }
    pub fn total_mass_g(&self) -> Rational {
        self.total_mass_g
    }
    pub fn mass_fraction(&self, name: &str) -> Result<Rational> {
        let species = self
            .a
            .iter()
            .chain(self.b.iter())
            .find(|s| s.name == name)
            .ok_or_else(|| {
                domain(
                    "unknown network species",
                    "Select a name in the declared A or B population.",
                )
            })?;
        species.mass_g.checked_div(self.total_mass_g)
    }
}

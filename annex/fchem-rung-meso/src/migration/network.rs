//! Retained network sol shares become explicitly assumed mobile mass bins.
//!
//! The recursion resolves precursor mass attribution, not independent molecular
//! fragments. This adapter requires a sourced bin and diffusivity assignment for
//! every precursor population. Its box-plus-total support is an outer relaxation
//! of the shared network-conversion correlations, never a fragment-size inference.

use std::collections::{BTreeMap, BTreeSet};

use fchem_elements::enclosure::{Interval, rational_enclosure};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_rung_network::ScissionSolution;
use fchem_rung_network::bound::BoundNetwork;
use fchem_rung_network::recursion::NetworkSolution;

use super::inventory::{MobileOrigin, MobileSpecies, MobileSpeciesInventory};
use super::{ConstantDiffusion, source_unresolved, text_present};
use crate::domain;

/// A declared transport pseudobin for one named precursor mass contribution.
/// A fragment spanning several precursor types is not thereby identified as
/// several independent molecules: this assignment is an explicit approximation.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkMobileAssignment {
    bin_id: String,
    diffusion: ConstantDiffusion,
    fragment_assumption: String,
    nonreacting_source: String,
}

impl NetworkMobileAssignment {
    pub fn new(
        bin_id: impl Into<String>,
        diffusion: ConstantDiffusion,
        fragment_assumption: impl Into<String>,
        nonreacting_source: impl Into<String>,
    ) -> Result<Self> {
        let bin_id = bin_id.into();
        let fragment_assumption = fragment_assumption.into();
        let nonreacting_source = nonreacting_source.into();
        text_present(&bin_id, "network mobile-bin identifier")?;
        text_present(&fragment_assumption, "network fragment-bin assumption")?;
        text_present(&nonreacting_source, "nonreacting network-bin premise")?;
        Ok(Self {
            bin_id,
            diffusion,
            fragment_assumption,
            nonreacting_source,
        })
    }

    pub fn bin_id(&self) -> &str {
        &self.bin_id
    }
    pub fn diffusion(&self) -> &ConstantDiffusion {
        &self.diffusion
    }
    pub fn fragment_assumption(&self) -> &str {
        &self.fragment_assumption
    }
    pub fn nonreacting_source(&self) -> &str {
        &self.nonreacting_source
    }
}

fn numeric_capacity(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::Overflow,
        reason,
        "Use a supported physical batch scale or a higher-capacity exact inventory provider; a tiny network mass support must not be rounded to zero or to an unrecorded midpoint.",
    )
}

/// Exact finite, nonnegative binary64-to-rational conversion. A checked shift
/// alone would not detect discarded high bits, so the numerator is checked
/// against the representable limit before shifting.
fn binary64_exact(value: f64) -> Result<Rational> {
    if !value.is_finite() || value < 0.0 {
        return Err(domain(
            "a network mobile-mass endpoint is not finite and nonnegative",
            "Supply a finite supported network mass enclosure.",
        ));
    }
    if value == 0.0 {
        return Ok(Rational::ZERO);
    }
    let bits = value.to_bits();
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (mut significand, mut exponent) = if raw_exponent == 0 {
        (fraction, -1074)
    } else {
        ((1_u64 << 52) | fraction, raw_exponent - 1023 - 52)
    };
    let trailing = significand.trailing_zeros();
    significand >>= trailing;
    exponent += trailing as i32;
    let numerator = i128::from(significand);
    if exponent >= 0 {
        let shift = exponent as u32;
        if shift > 126 || numerator > (i128::MAX >> shift) {
            return Err(numeric_capacity(
                "a network mobile-mass endpoint exceeds the exact numerator capacity",
            ));
        }
        Ok(Rational::integer(numerator << shift))
    } else {
        let shift = (-exponent) as u32;
        if shift > 126 {
            return Err(numeric_capacity(
                "a network mobile-mass endpoint exceeds the exact denominator capacity",
            ));
        }
        Rational::new(numerator, 1_i128 << shift)
    }
}

/// Scale using an outward enclosure of the exact participating mass. Converting
/// the resulting binary endpoints avoids manufacturing a denominator product
/// between the original recipe rational and a binary64 sol-share endpoint.
fn mass_support(
    share: Interval,
    participating_mass_kg: Rational,
    physical_cap_kg: Rational,
) -> Result<RationalInterval> {
    if share == Interval::point(0.0) {
        // Interval multiplication otherwise widens mathematical zero into
        // subnormal noise, which is not a positive physical source amount.
        return Ok(RationalInterval::point(Rational::ZERO));
    }
    let mass = share * rational_enclosure(participating_mass_kg);
    if !mass.lo().is_finite() || !mass.hi().is_finite() || mass.hi() < 0.0 {
        return Err(source_unresolved(
            "the network sol mass does not have a finite nonnegative support",
        ));
    }
    if physical_cap_kg.is_zero() {
        if mass.lo() > 0.0 {
            return Err(source_unresolved(
                "positive sol mass was attributed to an absent precursor",
            ));
        }
        return Ok(RationalInterval::point(Rational::ZERO));
    }
    let cap = rational_enclosure(physical_cap_kg);
    let lo = binary64_exact(mass.lo().max(0.0))?;
    // Use the exact physical cap when the outer numerical interval reaches it;
    // this also avoids an unrepresentable rounded endpoint at i128::MAX.
    let hi = if mass.hi() >= cap.hi() {
        physical_cap_kg
    } else {
        binary64_exact(mass.hi().max(0.0))?.min(physical_cap_kg)
    };
    if lo > hi {
        return Err(source_unresolved(
            "the network sol mass lies outside its retained precursor mass cap",
        ));
    }
    RationalInterval::new(lo, hi)
}

#[derive(Debug, Clone, PartialEq)]
enum NetworkState {
    Original(Box<NetworkSolution>),
    AfterScission(Box<ScissionSolution>),
}

impl NetworkState {
    fn solution(&self) -> &NetworkSolution {
        match self {
            Self::Original(solution) => solution,
            Self::AfterScission(scission) => scission.surviving_network(),
        }
    }
}

/// Immutable bridge retaining the entire recipe-bound network calculation,
/// optional sourced scission result, assignments and separate declared
/// supplements alongside the usable inventory. Damage changes connectivity,
/// never the original conversion declaration or conserved precursor masses.
#[derive(Debug, Clone, PartialEq)]
pub struct NetworkMobileInventory {
    bound: BoundNetwork,
    state: NetworkState,
    assignments: BTreeMap<String, NetworkMobileAssignment>,
    declared_non_sol: Vec<MobileSpecies>,
    inventory: MobileSpeciesInventory,
}

impl NetworkMobileInventory {
    pub fn from_network(
        bound: &BoundNetwork,
        solution: &NetworkSolution,
        film_mass_kg: Rational,
        assignments: BTreeMap<String, NetworkMobileAssignment>,
        declared_non_sol: Vec<MobileSpecies>,
        source: impl Into<String>,
    ) -> Result<Self> {
        if solution.input() != bound.input() {
            return Err(source_unresolved(
                "the supplied network solution does not belong to this retained PU/network binding",
            ));
        }
        Self::from_state(
            bound,
            NetworkState::Original(Box::new(solution.clone())),
            film_mass_kg,
            assignments,
            declared_non_sol,
            source,
        )
    }

    /// Use the sol inventory after declared uniform independent A-B bond
    /// deletion. The original chemical-conversion declaration must match the
    /// retained PU/network binding exactly. Precursor molecules remain intact;
    /// no reaction stoichiometry, mass loss or degradation kinetics is inferred.
    pub fn from_scission(
        bound: &BoundNetwork,
        scission: &ScissionSolution,
        film_mass_kg: Rational,
        assignments: BTreeMap<String, NetworkMobileAssignment>,
        declared_non_sol: Vec<MobileSpecies>,
        source: impl Into<String>,
    ) -> Result<Self> {
        if scission.initial() != bound.input() {
            return Err(source_unresolved(
                "the supplied scission result does not belong to this retained original PU/network binding",
            ));
        }
        Self::from_state(
            bound,
            NetworkState::AfterScission(Box::new(scission.clone())),
            film_mass_kg,
            assignments,
            declared_non_sol,
            source,
        )
    }

    fn from_state(
        bound: &BoundNetwork,
        state: NetworkState,
        film_mass_kg: Rational,
        assignments: BTreeMap<String, NetworkMobileAssignment>,
        declared_non_sol: Vec<MobileSpecies>,
        source: impl Into<String>,
    ) -> Result<Self> {
        let solution = state.solution();
        let participating_mass_kg = solution
            .total_mass_g()
            .checked_div(Rational::integer(1000))?;
        if film_mass_kg < participating_mass_kg {
            return Err(source_unresolved(
                "the film mass is smaller than the network's conserved participating precursor mass; scale the original recipe binding for an aliquot instead of discarding precursor mass",
            ));
        }
        if assignments.len() != solution.species_sol().len()
            || solution
                .species_sol()
                .keys()
                .any(|name| !assignments.contains_key(name))
        {
            return Err(source_unresolved(
                "every generated network precursor population, including water and zero-sol populations, requires exactly one explicit mobile-bin assignment",
            ));
        }
        let mut ids = BTreeSet::new();
        for assignment in assignments.values() {
            if !ids.insert(assignment.bin_id.as_str()) {
                return Err(source_unresolved(
                    "network assignments reuse a mobile-bin identifier; precursor masses must not be silently merged into an identified fragment",
                ));
            }
        }
        let mut supplemental_mass_hi = Rational::ZERO;
        for bin in &declared_non_sol {
            if bin.origin() == MobileOrigin::ChemicalSol || !ids.insert(bin.id()) {
                return Err(source_unresolved(
                    "declared supplements must be distinct additive or external bins, separate from the network chemical-sol inventory",
                ));
            }
            supplemental_mass_hi = supplemental_mass_hi.checked_add(bin.bulk_mass_kg().hi())?;
        }
        if participating_mass_kg.checked_add(supplemental_mass_hi)? > film_mass_kg {
            return Err(source_unresolved(
                "the conserved network precursor mass plus declared supplemental mass exceeds the film reference; gel mass is not available capacity for additives or external migrants",
            ));
        }
        let precursor_masses = bound
            .input()
            .a()
            .iter()
            .chain(bound.input().b())
            .map(|species| (species.name(), species.mass_g()))
            .collect::<BTreeMap<_, _>>();
        let mut species = declared_non_sol.clone();
        for (name, sol) in solution.species_sol() {
            let cap = precursor_masses[name.as_str()].checked_div(Rational::integer(1000))?;
            let support = mass_support(sol.sol_fraction(), participating_mass_kg, cap)?;
            if support.hi().is_zero() {
                // The assignment remains in the wrapper even if this model
                // support contains no mass to transport for that population.
                continue;
            }
            let assignment = &assignments[name];
            species.push(MobileSpecies::new(
                &assignment.bin_id,
                MobileOrigin::ChemicalSol,
                support,
                assignment.diffusion.clone(),
                &assignment.fragment_assumption,
                &assignment.nonreacting_source,
            )?);
        }
        let total = mass_support(
            solution.sol_fraction(),
            participating_mass_kg,
            participating_mass_kg,
        )?;
        let inventory = MobileSpeciesInventory::new(film_mass_kg, total, species, source)?;
        Ok(Self {
            bound: bound.clone(),
            state,
            assignments,
            declared_non_sol,
            inventory,
        })
    }

    pub fn bound(&self) -> &BoundNetwork {
        &self.bound
    }
    /// The network used to construct the mobile inventory. After scission,
    /// its conversion fields are surviving occupied-bond probabilities; the
    /// original chemical conversion is retained in `bound()` and `scission()`.
    pub fn solution(&self) -> &NetworkSolution {
        self.state.solution()
    }
    pub fn scission(&self) -> Option<&ScissionSolution> {
        match &self.state {
            NetworkState::Original(_) => None,
            NetworkState::AfterScission(scission) => Some(scission),
        }
    }
    pub fn assignments(&self) -> &BTreeMap<String, NetworkMobileAssignment> {
        &self.assignments
    }
    /// Independently declared supplements, not automatically verified against
    /// the original recipe's excluded quantities or ingredient identities.
    pub fn declared_non_sol(&self) -> &[MobileSpecies] {
        &self.declared_non_sol
    }
    pub fn inventory(&self) -> &MobileSpeciesInventory {
        &self.inventory
    }
    pub const fn correlation_status(&self) -> &'static str {
        "outer relaxation: precursor mass boxes plus chemical-sol total"
    }
    pub const fn model_status(&self) -> &'static str {
        "Estimated"
    }
    pub const fn admitted(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{binary64_exact, mass_support};
    use fchem_elements::enclosure::Interval;
    use fchem_elements::{Rational, RefusalCode};

    #[test]
    fn binary_endpoints_are_exact_and_capacity_failures_are_explicit() {
        assert_eq!(binary64_exact(1.5).unwrap(), Rational::new(3, 2).unwrap());
        assert_eq!(
            binary64_exact(2.0_f64.powi(-100)).unwrap(),
            Rational::new(1, 1_i128 << 100).unwrap()
        );
        assert_eq!(binary64_exact(-0.0).unwrap(), Rational::ZERO);
        for value in [f64::from_bits(1), 2.0_f64.powi(127), f64::MAX] {
            assert_eq!(
                binary64_exact(value).unwrap_err().code,
                RefusalCode::Overflow
            );
        }
        for value in [f64::NAN, f64::INFINITY, -1.0] {
            assert!(binary64_exact(value).is_err());
        }
    }

    #[test]
    fn absent_precursor_and_numerical_upper_overshoot_respect_physical_caps() {
        let fully_insoluble =
            mass_support(Interval::point(0.0), Rational::ONE, Rational::ONE).unwrap();
        assert_eq!(fully_insoluble.hi(), Rational::ZERO);
        let absent = mass_support(
            Interval::new(0.0, f64::from_bits(1)),
            Rational::ONE,
            Rational::ZERO,
        )
        .unwrap();
        assert_eq!(absent.hi(), Rational::ZERO);
        let complete = mass_support(
            Interval::new(1.0_f64.next_down(), 1.0_f64.next_up()),
            Rational::new(1, 10).unwrap(),
            Rational::new(1, 10).unwrap(),
        )
        .unwrap();
        assert_eq!(complete.hi(), Rational::new(1, 10).unwrap());
        assert!(complete.contains(Rational::new(1, 10).unwrap()));
    }
}

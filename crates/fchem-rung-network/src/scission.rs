//! Independent deletion of already formed A–B bonds in the ideal network.
//!
//! This is a topology sensitivity model under a declared scission fraction,
//! not a kinetic law. Every formed A–B bond has the same independent survival
//! probability. Selective cleavage, cleavage inside a precursor, new bonds,
//! loops, mass loss and transport require different models.

use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fs_ivl::Interval;

use crate::{NetworkInput, NetworkSolution, domain, gel_point, rational_enclosure, solve};

/// A declared fraction of the *initially formed* A–B bonds that are deleted.
/// The explicit constructor names the supported bond population and assumption;
/// it does not identify a chemical degradation mechanism.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RandomBondScission {
    fraction: QuantityInput,
}

impl RandomBondScission {
    pub fn uniform_independent_ab(fraction: QuantityInput) -> Result<Self> {
        if fraction.kind() == InputKind::Command {
            return Err(domain(
                "bond scission requires a sourced declared support",
                "Supply a measured, specified, illustrative or traced derived fraction of formed A–B bonds cleaved; a process command does not establish achieved scission.",
            ));
        }
        if fraction.bounds().lo() < Rational::ZERO || fraction.bounds().hi() > Rational::ONE {
            return Err(domain(
                "the fraction of initially formed bonds cleaved must lie in [0, 1]",
                "Supply nonnegative scission bounds no greater than one, on the initially formed A–B bond population.",
            ));
        }
        Ok(Self { fraction })
    }

    pub fn fraction(&self) -> &QuantityInput {
        &self.fraction
    }
}

/// Scission needed to remove the infinite network, over the initial conversion
/// support. A threshold is a conditional model result, not a service lifetime.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReverseGelPoint {
    /// No supported initial conversion has a positive infinite network.
    NoInitialNetwork,
    Threshold {
        /// At or above this model threshold no infinite network remains. If the
        /// initial support crosses gel, zero is the limit from its gelled side.
        fraction: Interval,
        /// Present only for a point initial conversion with a rational threshold.
        exact_fraction: Option<Rational>,
        /// Some initial conversions already have no infinite network. Those
        /// realizations need no scission and are not newly reverse-gelled.
        includes_initial_no_network: bool,
    },
}

/// Both original declarations remain available beside the surviving topology.
/// Species sol shares still use the original precursor mass inventory: broken
/// bonds do not themselves establish fragment escape or measured extractables.
#[derive(Debug, Clone, PartialEq)]
pub struct ScissionSolution {
    initial: NetworkInput,
    scission: RandomBondScission,
    surviving: NetworkSolution,
    reverse_gel: ReverseGelPoint,
}

impl ScissionSolution {
    pub fn initial(&self) -> &NetworkInput {
        &self.initial
    }
    pub fn scission(&self) -> &RandomBondScission {
        &self.scission
    }
    /// Marginal support for occupied A bonds: p_A,initial × (1 − p_scission).
    /// This is connectivity, not a new chemical conversion measurement.
    pub fn occupied_bond_probability_a(&self) -> RationalInterval {
        self.surviving.input().conversion_a().bounds()
    }
    pub fn occupied_bond_probability_b(&self) -> RationalInterval {
        self.surviving.input().conversion_b()
    }
    /// The reused recursion's conversion fields represent occupied-bond
    /// probabilities here. The unchanged chemical-conversion declaration is in
    /// `initial()`. No mechanics or measured Tg premise is carried across.
    pub fn surviving_network(&self) -> &NetworkSolution {
        &self.surviving
    }
    pub fn reverse_gel(&self) -> ReverseGelPoint {
        self.reverse_gel
    }
}

fn unit(value: Interval) -> Interval {
    // Intersect with the proven probability domain after outward arithmetic.
    Interval::new(value.lo().max(0.0), value.hi().min(1.0))
}

fn reverse_gel(initial: &NetworkInput) -> Result<ReverseGelPoint> {
    let gel = gel_point(initial)?;
    let Some(radicand) = gel.radicand else {
        return Ok(ReverseGelPoint::NoInitialNetwork);
    };
    let support = initial.conversion_a().bounds();
    if support.hi().checked_mul(support.hi())? <= radicand {
        return Ok(ReverseGelPoint::NoInitialNetwork);
    }
    let includes_initial_no_network = support.lo().checked_mul(support.lo())? <= radicand;
    // `root` accompanies every nonempty radicand. Recompute from the radicand
    // instead of relying on an unwrap if that public record ever changes.
    let threshold = match gel.exact_root {
        Some(value) => rational_enclosure(value),
        None => rational_enclosure(radicand).sqrt(),
    };
    let endpoint = |p| unit(Interval::point(1.0) - threshold / rational_enclosure(p));
    let high = endpoint(support.hi());
    let low = if includes_initial_no_network {
        0.0
    } else {
        endpoint(support.lo()).lo()
    };
    let exact_fraction = if support.lo() == support.hi() {
        gel.exact_root
            .map(|root| Rational::ONE.checked_sub(root.checked_div(support.lo())?))
            .transpose()?
    } else {
        None
    };
    Ok(ReverseGelPoint::Threshold {
        fraction: Interval::new(low, high.hi()),
        exact_fraction,
        includes_initial_no_network,
    })
}

/// Enclose the surviving ideal network over the full Cartesian product of
/// initial conversion and declared scission supports. This is a conservative
/// marginal support if their uncertainty is dependent; no joint distribution is
/// inferred. Since all formed A–B bonds have the same survival probability,
/// p_B,occupied = r × p_A,occupied and the existing recursion applies unchanged.
pub fn solve_scission(
    initial: &NetworkInput,
    scission: &RandomBondScission,
) -> Result<ScissionSolution> {
    let loss = scission.fraction.bounds();
    let survival = RationalInterval::new(
        Rational::ONE.checked_sub(loss.hi())?,
        Rational::ONE.checked_sub(loss.lo())?,
    )?;
    let occupied = initial.conversion_a().bounds().checked_mul(survival)?;
    let surviving_input = NetworkInput::new(
        initial.a().to_vec(),
        initial.b().to_vec(),
        QuantityInput::derived(
            occupied,
            "occupied-bond probability from uniform independent A-B scission; original conversion and scission sources retained in ScissionSolution",
        )?,
    )?;
    Ok(ScissionSolution {
        initial: initial.clone(),
        scission: scission.clone(),
        surviving: solve(&surviving_input)?,
        reverse_gel: reverse_gel(initial)?,
    })
}

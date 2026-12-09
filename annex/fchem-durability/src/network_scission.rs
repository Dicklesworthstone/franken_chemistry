//! Couple booked bond deletion to the existing ideal-network scission owner.
//!
//! The caller explicitly identifies one bound group per initially formed A–B
//! bond in the same physical population. Neither a species name nor chemical
//! formula establishes that identification. This adapter supports uniform,
//! independent deletion of that entire bond population only: precursor-internal
//! or pendant cleavage, selective deletion, bond formation, and healing require
//! different topology models. Bound reaction products are declared terminal
//! remnants that add no connectivity.
//!
//! Network outputs retain the original precursor mass basis. Sol fractions are
//! conditional topology statistics, not measured extractables or new ledger
//! material; this adapter infers no fragment escape, density, modulus, tack,
//! kinetics, or lifetime. Exact accounting supplies no scientific admission.

use crate::{
    BookedExtent, DeclaredLaw, Direction, InventoryAmount, Location, Mechanism, MigrantState,
    MigrantTransition, Rational, Result, ReverseLaw, SpeciesBasis, text_field, undeclared,
};
use fchem_elements::RationalInterval;
use fchem_formulation::QuantityInput;
use fchem_rung_network::{NetworkInput, RandomBondScission, ScissionSolution, solve_scission};

/// The chemically identified bond population, not a classification inferred
/// from an ester, acid, or other species name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BondPopulation {
    InitiallyFormedAb,
    PrecursorInternal,
    Pendant,
}

impl BondPopulation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InitiallyFormedAb => "initially-formed-ab",
            Self::PrecursorInternal => "precursor-internal",
            Self::Pendant => "pendant",
        }
    }
}

/// An authored, one-group-per-bond mapping on a named network.
///
/// Constructing this value explicitly declares that each consumed intact group
/// deletes exactly one initially formed A–B bond, that deletion is uniform and
/// independent over the complete population, and that its bound products add
/// no connectivity. These groups count non-overlapping intact edges in the
/// same physical precursor batch. Initial precursor masses remain caller-declared
/// weights; they are not reconstructed from this partial reacting-group inventory.
/// The source and topology premise justify that conditional model choice; they
/// are retained, not promoted into experimental evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkScissionMapping {
    network: String,
    intact_group: String,
    source: String,
    topology_premise: String,
}

impl NetworkScissionMapping {
    pub fn uniform_independent_formed_ab(
        network: String,
        intact_group: String,
        source: String,
        topology_premise: String,
    ) -> Result<Self> {
        Self::for_population(
            BondPopulation::InitiallyFormedAb,
            network,
            intact_group,
            source,
            topology_premise,
        )
    }

    /// Explicit unsupported populations refuse before any group loss is
    /// mistaken for deletion of a formed A–B connection.
    pub fn for_population(
        population: BondPopulation,
        network: String,
        intact_group: String,
        source: String,
        topology_premise: String,
    ) -> Result<Self> {
        if population != BondPopulation::InitiallyFormedAb {
            return Err(undeclared(format!(
                "{} cleavage is outside the uniform-independent initially formed A-B bond model; supply a topology owner for that bond population",
                population.as_str()
            )));
        }
        text_field(&network, "scission network identifier")?;
        text_field(&intact_group, "intact bond-group identifier")?;
        text_field(&source, "bond-population mapping source")?;
        text_field(
            &topology_premise,
            "uniform-independent deletion topology premise",
        )?;
        Ok(Self {
            network,
            intact_group,
            source,
            topology_premise,
        })
    }

    pub fn network(&self) -> &str {
        &self.network
    }

    pub fn intact_group(&self) -> &str {
        &self.intact_group
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn topology_premise(&self) -> &str {
        &self.topology_premise
    }

    pub const fn population(&self) -> BondPopulation {
        BondPopulation::InitiallyFormedAb
    }
}

/// One actual reaction receipt's contribution to the deleted-bond census.
/// Chemical attribution remains the authored mechanism; no name-based
/// hydrolysis/oxidation label or kinetic law is inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CleavageContribution {
    pub step: usize,
    pub transition_id: String,
    pub mechanism: Mechanism,
    pub direction: Direction,
    pub signed_extent_mol: Rational,
    pub lost_bond_mol: Rational,
    pub law: DeclaredLaw,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryScissionSolution {
    mapping: NetworkScissionMapping,
    initial_intact_mol: Rational,
    current_intact_mol: Rational,
    lost_bond_mol: Rational,
    scission_fraction: Rational,
    contributions: Vec<CleavageContribution>,
    network: ScissionSolution,
}

impl HistoryScissionSolution {
    pub fn initial(&self) -> &NetworkInput {
        self.network.initial()
    }

    pub fn mapping(&self) -> &NetworkScissionMapping {
        &self.mapping
    }

    pub const fn initial_intact_mol(&self) -> Rational {
        self.initial_intact_mol
    }

    pub const fn current_intact_mol(&self) -> Rational {
        self.current_intact_mol
    }

    pub const fn lost_bond_mol(&self) -> Rational {
        self.lost_bond_mol
    }

    pub const fn scission_fraction(&self) -> Rational {
        self.scission_fraction
    }

    pub fn contributions(&self) -> &[CleavageContribution] {
        &self.contributions
    }

    pub fn network(&self) -> &ScissionSolution {
        &self.network
    }
}

/// Solve the surviving ideal topology from a closed reaction history and an
/// explicit compatible bond-population mapping.
///
/// The initial conversion must be a declared point so that the ledger's exact
/// group census can match N_A × p_A without erasing conversion uncertainty or
/// treating dependent supports as independent. Every mapped-network change
/// must belong to a reaction that consumes the tracked intact group. Binding,
/// regeneration, other consumed network groups, and changes to a second network
/// in the same cleavage receipt refuse. Unrelated free-species changes remain
/// in the chemical ledger without being reinterpreted as topology changes.
pub fn solve_history_scission(
    state: &MigrantState,
    initial: &NetworkInput,
    mapping: &NetworkScissionMapping,
) -> Result<HistoryScissionSolution> {
    state.audit()?;
    let conversion = initial.conversion_a().bounds();
    if conversion.lo() != conversion.hi() {
        return Err(undeclared(
            "ledger-to-network scission requires an explicitly declared point initial conversion; an uncertain conversion cannot be silently selected or decoupled from its bond census",
        ));
    }
    let formed_bonds = initial.side_a().group_mol().checked_mul(conversion.lo())?;
    if formed_bonds <= Rational::ZERO {
        return Err(undeclared(
            "ledger-to-network scission requires a positive initially formed A-B bond population",
        ));
    }
    let group = state
        .initial_inventory()
        .species()
        .get(mapping.intact_group())
        .ok_or_else(|| {
            undeclared("the mapped intact bond group is absent from the initial chemical inventory")
        })?;
    match &group.basis {
        SpeciesBasis::BoundGroup { network, .. } if network == mapping.network() => {}
        _ => {
            return Err(undeclared(
                "the intact bond population must be an exact molar bound group in the declared network; free molecules and mass-only bins do not identify network bonds",
            ));
        }
    }
    let location = Location::Network(mapping.network().to_owned());
    let moles = |amount| match amount {
        InventoryAmount::Moles(value) => Ok(value),
        InventoryAmount::MassKg(_) => {
            Err(undeclared("an intact network bond census requires moles"))
        }
    };
    let initial_intact_mol = moles(
        state
            .initial_inventory()
            .amount(mapping.intact_group(), &location)?,
    )?;
    if initial_intact_mol != formed_bonds {
        return Err(undeclared(format!(
            "initial intact-group census {initial_intact_mol} mol does not equal the complete initially formed A-B population {formed_bonds} mol (N_A times p_A); a subset or another physical basis needs a different mapping"
        )));
    }
    let current_intact_mol = moles(
        state
            .inventory()
            .amount(mapping.intact_group(), &location)?,
    )?;
    let mut lost_bond_mol = Rational::ZERO;
    let mut contributions = Vec::new();
    for receipt in state.ledger() {
        let changed_here = receipt
            .deltas
            .iter()
            .any(|delta| delta.location == location && !delta.amount.value().is_zero());
        if !changed_here {
            continue;
        }
        let MigrantTransition::Reaction(change) = &receipt.declaration else {
            return Err(undeclared(format!(
                "step {} changes the mapped network through {}; only explicitly booked bond-cleaving reactions are supported",
                receipt.step,
                receipt.declaration.kind()
            )));
        };
        let intact_delta = receipt.deltas.iter().find(|delta| {
            delta.species == mapping.intact_group() && delta.location == location
        }).ok_or_else(|| undeclared(format!(
            "step {} changes bound groups without consuming the mapped intact A-B bond group; its topology effect is undeclared",
            receipt.step
        )))?;
        let change_mol = moles(intact_delta.amount)?;
        if !change_mol.is_negative() {
            return Err(undeclared(format!(
                "step {} does not delete intact A-B bonds; regeneration, repair and other network changes require a topology model beyond independent deletion",
                receipt.step
            )));
        }
        for delta in &receipt.deltas {
            if delta.amount.value().is_zero() {
                continue;
            }
            if let Location::Network(network) = &delta.location {
                if network != mapping.network() {
                    return Err(undeclared(format!(
                        "step {} couples the mapped cleavage to a second network; independent deletion of one population does not cover it",
                        receipt.step
                    )));
                }
                if delta.species != mapping.intact_group() && delta.amount.value().is_negative() {
                    return Err(undeclared(format!(
                        "step {} also consumes another bound group; precursor-internal cleavage or additional topology changes are not identified by the one-group-per-bond mapping",
                        receipt.step
                    )));
                }
            }
        }
        let BookedExtent::ReactionMoles(signed_extent_mol) = receipt.extent else {
            return Err(undeclared(
                "a bond-cleaving reaction receipt lacks its signed molar reaction extent",
            ));
        };
        let law = match receipt.direction {
            Direction::Forward => change.laws.forward.clone(),
            Direction::Reverse => match &change.laws.reverse {
                ReverseLaw::Declared(law) => law.clone(),
                ReverseLaw::Irreversible { .. } => {
                    return Err(undeclared(
                        "a reverse bond-cleaving receipt requires its declared reverse law",
                    ));
                }
            },
        };
        let deleted = change_mol.checked_neg()?;
        lost_bond_mol = lost_bond_mol.checked_add(deleted)?;
        contributions.push(CleavageContribution {
            step: receipt.step,
            transition_id: change.id.clone(),
            mechanism: change.mechanism.clone(),
            direction: receipt.direction,
            signed_extent_mol,
            lost_bond_mol: deleted,
            law,
        });
    }
    if lost_bond_mol > initial_intact_mol
        || current_intact_mol != initial_intact_mol.checked_sub(lost_bond_mol)?
    {
        return Err(undeclared(
            "the reaction-derived bond loss does not reconcile with the initial and current intact-group inventories",
        ));
    }
    let scission_fraction = lost_bond_mol.checked_div(initial_intact_mol)?;
    let scission = RandomBondScission::uniform_independent_ab(QuantityInput::derived(
        RationalInterval::point(scission_fraction),
        "exact booked deletion / initial formed A-B bonds; full mapping and reaction sources retained in HistoryScissionSolution",
    )?)?;
    let network = solve_scission(initial, &scission)?;
    Ok(HistoryScissionSolution {
        mapping: mapping.clone(),
        initial_intact_mol,
        current_intact_mol,
        lost_bond_mol,
        scission_fraction,
        contributions,
        network,
    })
}

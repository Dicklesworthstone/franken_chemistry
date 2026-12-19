//! What a reaction network conserves, and what its shape alone says about equilibrium (FW-72.03).
//!
//! [`NetworkStructure::analyze`] refuses any reaction that loses an element, an isotope label or charge. It then finds
//! every independent conservation law exactly, counts the complexes `n` and linkage classes `l`, and gives Feinberg's
//! deficiency `n - l - s`, where `s` is the rank of the stoichiometric matrix. No rate constant enters.
//!
//! Reactions are directed: write a reversible step as two. [`NetworkStructure::analyze_open`] holds chosen species, such
//! as the water of a humid room or a vented gas, at fixed amounts.

use crate::Formula;
use crate::stoichiometry::{primitive_integers, reduce};
use fchem_elements::{Rational, Refusal, RefusalCode, Result};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_NETWORK_SPECIES: usize = 128;
pub const MAX_NETWORK_REACTIONS: usize = 256;
/// Enough for a dense network at both limits.
const MAX_OPERATIONS: usize = 10_000_000;

/// One directed reaction between named species, with positive coefficients. A species on both sides is a catalyst.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkReaction {
    pub id: String,
    pub reactants: Vec<(String, Rational)>,
    pub products: Vec<(String, Rational)>,
}

/// What the deficiency-zero theorem (Feinberg, Horn and Jackson) says when **every reaction follows mass action**, with
/// the declared coefficients as exponents and any positive rate constants. It says nothing about other kinetics, such as
/// diffusion-limited or gel-frozen steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassActionVerdict {
    /// Deficiency zero and weakly reversible. Each set of positive amounts sharing the conserved totals holds exactly
    /// one equilibrium `c*`. It is locally asymptotically stable: `sum c_i (ln(c_i / c*_i) - 1) + c*_i` never rises.
    /// The theorem does not say that every positive start reaches it.
    OnePositiveEquilibrium,
    /// Deficiency zero and not weakly reversible. No state with every species present is steady, and no repeating cycle
    /// keeps every species present.
    NoPositiveEquilibrium,
    /// Positive deficiency. Several steady states or oscillations are not ruled out, and are not shown either.
    NotDecided,
}

/// The exact structure of one network, over the species whose amounts can change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkStructure {
    species: Vec<String>,
    laws: Vec<Vec<i128>>,
    complexes: usize,
    linkage_classes: usize,
    rank: usize,
    weakly_reversible: bool,
}

impl NetworkStructure {
    /// A closed network: every species can change.
    ///
    /// # Errors
    /// `FCHEM-ID-COMPOSITION-UNCLOSED` for a reaction that does not balance (naming it and everything it loses or gains)
    /// or a malformed declaration; `FCHEM-NUM-OVERFLOW` for a network over the limits or arithmetic that leaves `i128`.
    pub fn analyze(
        species: &BTreeMap<String, Formula>,
        reactions: &[NetworkReaction],
    ) -> Result<Self> {
        Self::analyze_open(species, &BTreeSet::new(), reactions)
    }

    /// The same network with the `held` species kept at fixed positive amounts from outside.
    ///
    /// Each reaction must still balance with them counted. They then leave the complexes, so a step fed only by them
    /// starts from nothing, and their amounts become part of its rate constant. The laws and the verdict are about the
    /// other species. Holding a species can change the verdict: Schlögl's network has deficiency zero with every species
    /// free, and deficiency one, with up to three steady states, when its feeds are held.
    ///
    /// # Errors
    /// As [`Self::analyze`], and for a held species that is not declared or a reaction that changes held species only.
    pub fn analyze_open(
        species: &BTreeMap<String, Formula>,
        held: &BTreeSet<String>,
        reactions: &[NetworkReaction],
    ) -> Result<Self> {
        if species.len() > MAX_NETWORK_SPECIES || reactions.len() > MAX_NETWORK_REACTIONS {
            return Err(Refusal::new(
                RefusalCode::Overflow,
                format!(
                    "a network is limited to {MAX_NETWORK_SPECIES} species and {MAX_NETWORK_REACTIONS} reactions"
                ),
                "Analyze independent parts of the network separately.",
            ));
        }
        if let Some(name) = held.iter().find(|name| !species.contains_key(*name)) {
            return Err(unclosed(format!("held species {name} is not declared")));
        }
        let free: Vec<usize> = species
            .keys()
            .enumerate()
            .filter(|(_, name)| !held.contains(*name))
            .map(|(at, _)| at)
            .collect();
        if free.is_empty() || reactions.is_empty() {
            return Err(unclosed(
                "a network needs a reaction and a species whose amount can change",
            ));
        }
        let mut complexes = BTreeMap::new();
        let mut edges = Vec::with_capacity(reactions.len());
        let mut changes = Vec::with_capacity(reactions.len());
        for reaction in reactions {
            let reactant = side(species, reaction, &reaction.reactants)?;
            let product = side(species, reaction, &reaction.products)?;
            if reactant == product {
                return Err(unclosed(format!(
                    "reaction {} has the same reactants and products",
                    reaction.id
                )));
            }
            let change = product
                .iter()
                .zip(&reactant)
                .map(|(after, before)| after.checked_sub(*before))
                .collect::<Result<Vec<_>>>()?;
            check_closed(species, &reaction.id, &change)?;
            let of_free = |all: &[Rational]| free.iter().map(|&at| all[at]).collect::<Vec<_>>();
            let change = of_free(&change);
            if change.iter().all(|x| x.is_zero()) {
                return Err(unclosed(format!(
                    "reaction {} changes only held species",
                    reaction.id
                )));
            }
            changes.push(change);
            let mut index = |complex: Vec<Rational>| {
                let key: Vec<_> = complex
                    .iter()
                    .map(|x| (x.numerator(), x.denominator()))
                    .collect();
                let next = complexes.len();
                *complexes.entry(key).or_insert(next)
            };
            edges.push((index(of_free(&reactant)), index(of_free(&product))));
        }

        let pivots = reduce(&mut changes, free.len(), MAX_OPERATIONS)?;
        let mut laws = Vec::new();
        for column in (0..free.len()).filter(|column| !pivots.contains(column)) {
            let mut law = vec![Rational::ZERO; free.len()];
            law[column] = Rational::ONE;
            for (row, pivot) in pivots.iter().enumerate() {
                law[*pivot] = changes[row][column].checked_neg()?;
            }
            let mut law = primitive_integers(&law)?;
            if law.iter().find(|x| **x != 0).is_some_and(|x| *x < 0) {
                law.iter_mut().for_each(|x| *x = -*x);
            }
            laws.push(law);
        }

        let both_ways: Vec<_> = edges.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
        let mut seen = vec![false; complexes.len()];
        let mut linkage_classes = 0;
        for start in 0..complexes.len() {
            if !seen[start] {
                linkage_classes += 1;
                mark_reachable(&both_ways, start, &mut seen);
            }
        }
        // Weakly reversible: every reaction lies on a directed cycle.
        let weakly_reversible = edges.iter().all(|&(reactant, product)| {
            let mut seen = vec![false; complexes.len()];
            mark_reachable(&edges, product, &mut seen);
            seen[reactant]
        });
        Ok(Self {
            species: species
                .keys()
                .filter(|name| !held.contains(*name))
                .cloned()
                .collect(),
            laws,
            complexes: complexes.len(),
            linkage_classes,
            rank: pivots.len(),
            weakly_reversible,
        })
    }

    /// The species whose amounts can change, in the order the conservation laws use.
    pub fn species(&self) -> &[String] {
        &self.species
    }

    /// A basis of every linear conservation law: integer weights over [`Self::species`] whose total no reaction changes.
    pub fn conservation_laws(&self) -> &[Vec<i128>] {
        &self.laws
    }

    pub const fn complexes(&self) -> usize {
        self.complexes
    }

    pub const fn linkage_classes(&self) -> usize {
        self.linkage_classes
    }

    pub const fn rank(&self) -> usize {
        self.rank
    }

    pub const fn weakly_reversible(&self) -> bool {
        self.weakly_reversible
    }

    /// Never negative: a linkage class of `k` complexes adds at most `k - 1` to the rank.
    pub const fn deficiency(&self) -> usize {
        self.complexes - self.linkage_classes - self.rank
    }

    pub const fn mass_action_verdict(&self) -> MassActionVerdict {
        match (self.deficiency(), self.weakly_reversible) {
            (0, true) => MassActionVerdict::OnePositiveEquilibrium,
            (0, false) => MassActionVerdict::NoPositiveEquilibrium,
            _ => MassActionVerdict::NotDecided,
        }
    }
}

/// One side of a reaction as a coefficient for every species.
fn side(
    species: &BTreeMap<String, Formula>,
    reaction: &NetworkReaction,
    terms: &[(String, Rational)],
) -> Result<Vec<Rational>> {
    let mut complex = vec![Rational::ZERO; species.len()];
    for (name, coefficient) in terms {
        let at = species.keys().position(|x| x == name).ok_or_else(|| {
            unclosed(format!(
                "reaction {} names undeclared species {name}",
                reaction.id
            ))
        })?;
        if coefficient.is_zero() || coefficient.is_negative() || !complex[at].is_zero() {
            return Err(unclosed(format!(
                "reaction {} needs one positive coefficient for {name} on each side that has it",
                reaction.id
            )));
        }
        complex[at] = *coefficient;
    }
    if terms.is_empty() {
        return Err(unclosed(format!(
            "reaction {} has an empty side; name what feeds or receives it, and hold that species if its amount is fixed",
            reaction.id
        )));
    }
    Ok(complex)
}

/// Elements, isotope labels and charge each balance exactly.
fn check_closed(species: &BTreeMap<String, Formula>, id: &str, change: &[Rational]) -> Result<()> {
    let mut atoms = BTreeMap::new();
    let mut charge = Rational::ZERO;
    for (formula, change) in species.values().zip(change) {
        for (atom, count) in formula.atoms() {
            let total = atoms.entry(*atom).or_insert(Rational::ZERO);
            *total = total.checked_add(change.checked_mul(Rational::integer(*count))?)?;
        }
        charge = charge.checked_add(change.checked_mul(Rational::integer(formula.charge()))?)?;
    }
    let mut gained: Vec<String> = atoms
        .iter()
        .filter(|(_, net)| !net.is_zero())
        .map(|(atom, net)| {
            let label = atom.isotope.map_or_else(String::new, |a| format!("[{a}]"));
            format!("{label}{} by {net}", atom.element.symbol())
        })
        .collect();
    if !charge.is_zero() {
        gained.push(format!("net charge by {charge}"));
    }
    if gained.is_empty() {
        return Ok(());
    }
    Err(unclosed(format!(
        "reaction {id} does not balance; it changes {}",
        gained.join(", ")
    )))
}

fn mark_reachable(edges: &[(usize, usize)], start: usize, seen: &mut [bool]) {
    let mut open = vec![start];
    seen[start] = true;
    while let Some(at) = open.pop() {
        for &(_, to) in edges.iter().filter(|(from, _)| *from == at) {
            if !seen[to] {
                seen[to] = true;
                open.push(to);
            }
        }
    }
}

fn unclosed(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CompositionUnclosed,
        reason,
        "Declare every species and by-product of each step, with its formula and a positive coefficient on its side.",
    )
}

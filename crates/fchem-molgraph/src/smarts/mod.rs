//! SMARTS subset grammar, parser, canonical printer and substructure matcher
//! (plan §13.3, §14.1, OPEN-RUNG-15; BD-182).
//!
//! Every construct outside the declared subset, and every recursive environment `$(...)`
//! nested deeper than [`MAX_RECURSION_DEPTH`], is refused with
//! [`crate::IoCode::SmartsUnsupported`] (`FCHEM-IO-SMARTS-UNSUPPORTED`). Nothing is
//! repaired or silently ignored.
//!
//! A match is a structural fact about a perceived [`Molecule`] under
//! [`crate::AROMATICITY_MODEL`] and [`crate::H_CONVENTION`]; it carries no colour, grant
//! or physical property claim (INV-RUNG-07). Undetermined stereochemistry is never
//! resolved by a stereo-specific query primitive (INV-RUNG-08).

mod matcher;
mod parse;
mod print;

use crate::graph::{Chirality, Convention, H_CONVENTION};
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::AROMATICITY_MODEL;
use std::fmt;

/// Named version of the declared SMARTS subset grammar (OPEN-RUNG-15 default).
pub const SMARTS_SUBSET_ID: &str = "fchem.smarts-subset.v1";

/// Maximum nesting depth of recursive SMARTS environments `$(...)`.
/// Depth 0 is top-level; depth `MAX_RECURSION_DEPTH` is accepted; depth
/// `MAX_RECURSION_DEPTH + 1` is refused with `FCHEM-IO-SMARTS-UNSUPPORTED`.
pub const MAX_RECURSION_DEPTH: usize = 8;

/// Maximum number of query atoms permitted in a single SMARTS pattern (matching the
/// heavy-atom size cap budget).
pub const MAX_QUERY_ATOMS: usize = 200;

/// Aromaticity qualifier on an element atom primitive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ElementAromaticity {
    /// Matches by atomic number regardless of aromaticity (`[#6]`, `[#7]`, `[#0]`).
    Any,
    /// Matches aliphatic (non-aromatic) atoms of that element (`C`, `N`, `O`, `Cl`, ...).
    Aliphatic,
    /// Matches aromatic atoms of that element under `AROMATICITY_MODEL` (`c`, `n`, `o`, ...).
    Aromatic,
}

/// One atomic query primitive in the declared SMARTS subset.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AtomPrimitive {
    /// `*`: matches any element atom (`Vertex::Atom(_)`).
    Wildcard,
    /// `A`: matches any aliphatic (non-aromatic) element atom.
    AnyAliphatic,
    /// `a`: matches any aromatic element atom under `AROMATICITY_MODEL`.
    AnyAromatic,
    /// Element or attachment-site query (`atomic_number == 0` with `Any` is `[#0]`,
    /// matching `Vertex::AttachmentSite`).
    Element {
        atomic_number: u8,
        aromaticity: ElementAromaticity,
    },
    /// `H` / `H<n>`: exact total hydrogen count (`atom.hydrogens` plus any un-folded
    /// explicit H neighbor vertices).
    TotalHydrogens(u8),
    /// `h` (`None` => `>= 1`) or `h<n>` (`Some(n)` => exact counted hydrogens under
    /// `H_CONVENTION`).
    ImplicitHydrogens(Option<u8>),
    /// `D` / `D<n>`: exact explicit graph degree (number of incident graph bonds).
    Degree(u8),
    /// `X` / `X<n>`: exact total connectivity (`graph.degree(v) + atom.hydrogens`).
    Connectivity(u8),
    /// `v` / `v<n>`: exact total valence (sum of Kekulé bond orders + `atom.hydrogens`).
    Valence(u8),
    /// Formal charge (`+`, `-`, `+<n>`, `-<n>`, `++`, `--`, `+0`).
    Charge(i8),
    /// Isotope mass-number label (`> 0`, e.g. `[13C]`, `[2H]`).
    Isotope(u16),
    /// `R` (`None` => in at least one ring), `R0` (`Some(0)` => in no ring), or `R<n>`
    /// (`Some(n)` => member of exactly `n` canonical relevant cycles).
    RingMembership(Option<u8>),
    /// `r` (`None` => in at least one ring) or `r<n>` (`Some(n)` => smallest simple ring
    /// containing the atom has size `n`).
    SmallestRingSize(Option<u8>),
    /// `x` (`None` => at least one incident ring bond) or `x<n>` (`Some(n)` => exact
    /// incident ring-bond count).
    RingBondCount(Option<u8>),
    /// `@` (`Anticlockwise`) or `@@` (`Clockwise`): matches ONLY when the target atom has
    /// `StereoState::Specified` with matching tetrahedral parity; never matches
    /// `UnspecifiedPossible` or `NotStereogenic` (INV-RUNG-08).
    Chirality(Chirality),
    /// `$(...)`: depth-bounded recursive SMARTS anchored with inner atom 0 mapped to the
    /// candidate target atom.
    Recursive(Box<SmartsPattern>),
}

/// Boolean atom expression in canonical Daylight precedence:
/// `!` (highest) > `&` (high-precedence AND) > `,` (OR) > `;` (low-precedence AND).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AtomExpr {
    Prim(AtomPrimitive),
    Not(Box<AtomExpr>),
    AndHigh(Vec<AtomExpr>),
    Or(Vec<AtomExpr>),
    AndLow(Vec<AtomExpr>),
}

impl AtomExpr {
    pub(crate) fn contains_chirality(&self) -> bool {
        match self {
            AtomExpr::Prim(AtomPrimitive::Chirality(_)) => true,
            AtomExpr::Prim(AtomPrimitive::Recursive(pat)) => pat.contains_chirality(),
            AtomExpr::Prim(_) => false,
            AtomExpr::Not(inner) => inner.contains_chirality(),
            AtomExpr::AndHigh(items) | AtomExpr::Or(items) | AtomExpr::AndLow(items) => {
                items.iter().any(AtomExpr::contains_chirality)
            }
        }
    }
}

/// One bond query primitive in the declared SMARTS subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BondPrimitive {
    Single,
    Double,
    Triple,
    Quadruple,
    Aromatic,
    Any,
    Ring,
}

/// Boolean bond expression in canonical Daylight precedence (`!` > `&` > `,` > `;`),
/// plus `Implicit` (unmarked bond between two SMARTS atoms: single or aromatic).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BondExpr {
    /// Implicit SMARTS bond: matches `BondOrder::Single` or `BondOrder::Aromatic`.
    Implicit,
    Prim(BondPrimitive),
    Not(Box<BondExpr>),
    AndHigh(Vec<BondExpr>),
    Or(Vec<BondExpr>),
    AndLow(Vec<BondExpr>),
}

/// Ordered neighbor slot used for tetrahedral `@`/`@@` parity in SMARTS text order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum QueryLigand {
    Atom(usize),
    ImplicitHydrogen,
}

/// One vertex of a parsed [`SmartsPattern`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QueryAtom {
    pub expr: AtomExpr,
    /// Parse-tree parent vertex index (`None` for component roots), used solely by the
    /// deterministic printer so `parse -> print -> parse` preserves vertex numbering.
    pub(crate) tree_parent: Option<usize>,
    /// Neighbor slots in SMARTS text order (for `@`/`@@` parity checks).
    pub(crate) stereo_slots: Vec<QueryLigand>,
}

/// One bond of a parsed [`SmartsPattern`], stored with `a < b`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct QueryBond {
    pub a: usize,
    pub b: usize,
    pub expr: BondExpr,
}

impl QueryBond {
    pub fn other(&self, atom: usize) -> usize {
        if self.a == atom { self.b } else { self.a }
    }
}

/// A parsed SMARTS query graph from the declared subset (`SMARTS_SUBSET_ID`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SmartsPattern {
    atoms: Vec<QueryAtom>,
    bonds: Vec<QueryBond>,
    max_depth: usize,
}

impl SmartsPattern {
    /// Parse a SMARTS string within the declared subset, or refuse with
    /// `FCHEM-IO-SMARTS-UNSUPPORTED`.
    pub fn parse(input: &str) -> Result<Self, Refusal> {
        parse::parse_smarts(input)
    }

    /// Match this pattern against a perceived [`Molecule`] under
    /// [`crate::AROMATICITY_MODEL`] and [`crate::H_CONVENTION`].
    /// Stereo predicates require a target within the canonicalization size cap.
    pub fn matches(&self, molecule: &Molecule) -> Result<MatchSummary, Refusal> {
        matcher::match_smarts(molecule, self)
    }

    pub fn atoms(&self) -> &[QueryAtom] {
        &self.atoms
    }

    pub fn bonds(&self) -> &[QueryBond] {
        &self.bonds
    }

    pub fn atom_count(&self) -> usize {
        self.atoms.len()
    }

    pub fn bond_count(&self) -> usize {
        self.bonds.len()
    }

    /// Maximum `$(...)` recursion nesting depth present inside this pattern (0 if none).
    pub fn recursion_depth(&self) -> usize {
        self.max_depth
    }

    /// Canonical subset SMARTS spelling that re-parses to an equal [`SmartsPattern`].
    pub fn to_smarts(&self) -> String {
        print::print_smarts(self)
    }

    pub(crate) fn contains_chirality(&self) -> bool {
        self.atoms.iter().any(|a| a.expr.contains_chirality())
    }
}

impl fmt::Display for SmartsPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_smarts())
    }
}

/// One injective embedding of a [`SmartsPattern`] into a perceived [`Molecule`]:
/// `atoms[q]` is the target molecule vertex index matched to query atom `q`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SmartsMatch {
    pub atoms: Vec<usize>,
}

/// Complete, deterministic match result returning both embeddings and unique atom sets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchSummary {
    pub embeddings: Vec<SmartsMatch>,
    pub unique_atom_sets: Vec<Vec<usize>>,
}

impl MatchSummary {
    /// Number of injective embeddings (order-sensitive over query atom indices).
    pub fn embedding_count(&self) -> usize {
        self.embeddings.len()
    }

    /// Number of distinct target-molecule atom sets covered by at least one embedding.
    pub fn unique_match_count(&self) -> usize {
        self.unique_atom_sets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.embeddings.is_empty()
    }

    pub const fn aromaticity_model(&self) -> Convention {
        AROMATICITY_MODEL
    }

    pub const fn h_convention(&self) -> Convention {
        H_CONVENTION
    }
}

/// Parse a SMARTS string within the declared subset (`SMARTS_SUBSET_ID`), or refuse with
/// `FCHEM-IO-SMARTS-UNSUPPORTED`.
pub fn parse_smarts(input: &str) -> Result<SmartsPattern, Refusal> {
    SmartsPattern::parse(input)
}

/// Match a parsed [`SmartsPattern`] against a perceived [`Molecule`] under
/// [`crate::AROMATICITY_MODEL`] and [`crate::H_CONVENTION`].
/// Returns `FCHEM-IO-GRAPH-SIZE-CAP` when stereo classification would exceed its cap.
pub fn match_smarts(molecule: &Molecule, pattern: &SmartsPattern) -> Result<MatchSummary, Refusal> {
    pattern.matches(molecule)
}

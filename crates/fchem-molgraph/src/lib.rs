//! Molecular graphs: canonical identity, valence, rings and stereo indeterminacy
//! (plan §13.3; BD-035, BD-036).
//!
//! The crate turns a molecular graph (built through [`GraphBuilder`] or read from
//! OpenSMILES) into a perceived [`Molecule`] and gives it a canonical [`MoleculeId`]: a
//! domain-separated BLAKE3 hash (§30.1) of the canonical certificate, the declared H
//! convention ([`H_CONVENTION`]), the declared aromaticity model ([`AROMATICITY_MODEL`]),
//! the stereo tri-state and the tautomer/protonation flags. A graph is structure only and
//! claims no property (INV-RUNG-07); nothing here mints `Verified` or `Validated`.
//!
//! Every refusal is a typed `FCHEM-IO-*` code from §29.6 with ranked repairs
//! ([`Refusal`]); invalid valence is refused and never repaired.

#![forbid(unsafe_code)]

mod aromaticity;
mod canon;
mod encoding;
mod graph;
mod id;
mod matching;
mod perceive;
mod refusal;
mod rings;
pub mod smarts;
pub mod smiles;
mod stereo;
mod valence;

pub use aromaticity::AROMATICITY_MODEL;
pub use graph::{
    AtomSpec, Bond, BondOrder, Chirality, Convention, Determination, DoubleBondConfig,
    DoubleBondSpec, GraphBuilder, GraphError, H_CONVENTION, Indeterminacy, Ligand, MolGraph,
    Nuclide, TetrahedralSpec, Vertex,
};
pub use id::{
    CERTIFICATE_FORMAT, MOLECULE_DOMAIN, MoleculeId, MoleculeIdParseError, SIZE_CAP_HEAVY_ATOMS,
};
pub use perceive::Molecule;
pub use refusal::{
    FCHEM_IO_GRAPH_SIZE_CAP, FCHEM_IO_SMARTS_UNSUPPORTED, FCHEM_IO_SMILES_STEREO_AMBIG,
    FCHEM_IO_SMILES_SYNTAX, FCHEM_IO_SMILES_VALENCE, IoCode, Refusal,
};
pub use rings::{Ring, RingInfo, perceive_rings};
pub use smarts::{
    AtomExpr, AtomPrimitive, BondExpr, BondPrimitive, ElementAromaticity, MAX_QUERY_ATOMS,
    MAX_RECURSION_DEPTH, MatchSummary, QueryAtom, QueryBond, SMARTS_SUBSET_ID, SmartsMatch,
    SmartsPattern, match_smarts, parse_smarts,
};
pub use smiles::{
    AromaticForm, SmilesOutput, WriteError, parse_smiles, read_smiles, write_canonical_smiles,
    write_smiles,
};
pub use stereo::{StereoAssignment, StereoElement, StereoState};
pub use valence::{VALENCE_TABLE_TEXT, ValenceRow, ValenceTable, check_valence, valence_table};

/// Canonicalization runs started on this thread (test instrumentation for the size-cap
/// check: a refused molecule never enters canonicalization).
#[doc(hidden)]
pub use canon::canonicalization_entries;

//! Typed `FCHEM-IO-*` refusals owned by `fchem-molgraph` (plan §29.6, IO row).
//!
//! The shared IO constants live here and are re-exported by `fchem-io`, so the crate
//! graph stays acyclic (§44.2 row 4). `fchem_elements::RefusalCode` is a closed enum
//! without IO codes, so this crate carries its own code type with the same shape
//! (code, reason, ranked repairs). No code outside §29.6 is minted.

use std::fmt;

/// `FCHEM-IO-SMILES-SYNTAX`: the string fails the OpenSMILES grammar.
pub const FCHEM_IO_SMILES_SYNTAX: &str = "FCHEM-IO-SMILES-SYNTAX";
/// `FCHEM-IO-SMILES-VALENCE`: an atom outside its allowed valences; never repaired.
pub const FCHEM_IO_SMILES_VALENCE: &str = "FCHEM-IO-SMILES-VALENCE";
/// `FCHEM-IO-SMILES-STEREO-AMBIG`: SMILES stereo ambiguous.
pub const FCHEM_IO_SMILES_STEREO_AMBIG: &str = "FCHEM-IO-SMILES-STEREO-AMBIG";
/// `FCHEM-IO-GRAPH-SIZE-CAP`: molecule above the canonicalization heavy-atom cap.
pub const FCHEM_IO_GRAPH_SIZE_CAP: &str = "FCHEM-IO-GRAPH-SIZE-CAP";
/// `FCHEM-IO-SMARTS-UNSUPPORTED`: SMARTS token, construct or recursion depth outside the declared subset (§13.3, BD-182).
pub const FCHEM_IO_SMARTS_UNSUPPORTED: &str = "FCHEM-IO-SMARTS-UNSUPPORTED";

/// The five §29.6 IO-row codes this crate emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IoCode {
    SmilesSyntax,
    SmilesValence,
    SmilesStereoAmbig,
    GraphSizeCap,
    SmartsUnsupported,
}

impl IoCode {
    /// Every code this crate can return.
    pub const ALL: [IoCode; 5] = [
        IoCode::SmilesSyntax,
        IoCode::SmilesValence,
        IoCode::SmilesStereoAmbig,
        IoCode::GraphSizeCap,
        IoCode::SmartsUnsupported,
    ];

    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            IoCode::SmilesSyntax => FCHEM_IO_SMILES_SYNTAX,
            IoCode::SmilesValence => FCHEM_IO_SMILES_VALENCE,
            IoCode::SmilesStereoAmbig => FCHEM_IO_SMILES_STEREO_AMBIG,
            IoCode::GraphSizeCap => FCHEM_IO_GRAPH_SIZE_CAP,
            IoCode::SmartsUnsupported => FCHEM_IO_SMARTS_UNSUPPORTED,
        }
    }
}

impl fmt::Display for IoCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: no graph or identity is returned with it, and the input is never repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: IoCode,
    pub reason: String,
    /// Ranked repairs, first is the recommended one (FrankenSim §11.3 style).
    pub next_actions: Vec<String>,
    /// Byte offset in the SMILES input where reading stopped, when the input was text.
    pub offset: Option<usize>,
    /// Graph vertex index the refusal names, when it concerns one atom.
    pub atom: Option<usize>,
}

impl Refusal {
    pub(crate) fn syntax(offset: usize, reason: impl Into<String>) -> Self {
        Self {
            code: IoCode::SmilesSyntax,
            reason: reason.into(),
            next_actions: vec![
                format!(
                    "Correct the SMILES at byte {offset} to the OpenSMILES grammar; nothing is guessed or dropped."
                ),
                "SMARTS, BigSMILES, atom classes and non-tetrahedral chirality classes are not read here; write the structure in plain OpenSMILES.".to_string(),
            ],
            offset: Some(offset),
            atom: None,
        }
    }

    pub(crate) fn valence(atom: Option<usize>, reason: impl Into<String>) -> Self {
        Self {
            code: IoCode::SmilesValence,
            reason: reason.into(),
            next_actions: vec![
                "Supply the intended hydrogen count, charge or bond orders explicitly; the reader never adds or removes hydrogens or charges.".to_string(),
                "For an aromatic system, supply a Kekulé form or the missing [nH]/charge so that the declared aromaticity model can assign it.".to_string(),
            ],
            offset: None,
            atom,
        }
    }

    pub(crate) fn stereo(atom: Option<usize>, reason: impl Into<String>) -> Self {
        Self {
            code: IoCode::SmilesStereoAmbig,
            reason: reason.into(),
            next_actions: vec![
                "Write one consistent configuration per stereo element, or omit the markers to state that the configuration is unspecified.".to_string(),
                "Mark single bonds next to the double bond. If marking both ends of a ring bond, reverse the slash at the second label.".to_string(),
            ],
            offset: None,
            atom,
        }
    }

    pub(crate) fn size_cap(heavy_atoms: usize, cap: usize) -> Self {
        Self {
            code: IoCode::GraphSizeCap,
            reason: format!(
                "molecule has {heavy_atoms} heavy atoms, above the canonicalization cap of {cap}; nothing was hashed"
            ),
            next_actions: vec![
                "Split the structure into repeat units or fragments at or below the cap (a polymer belongs in PolymerSpec).".to_string(),
                "Raising the cap needs a §46.4 budget decision; it is never raised per call.".to_string(),
            ],
            offset: None,
            atom: None,
        }
    }

    pub(crate) fn smarts_unsupported(offset: usize, reason: impl Into<String>) -> Self {
        Self {
            code: IoCode::SmartsUnsupported,
            reason: reason.into(),
            next_actions: vec![
                format!(
                    "Rewrite the pattern at byte {offset} using only the declared SMARTS subset in crates/fchem-molgraph/CONTRACT.md."
                ),
                "Out-of-subset tokens (component grouping, reaction maps, atom-map classes, non-tetrahedral/permissive chirality, directional bonds) and recursion beyond MAX_RECURSION_DEPTH are refused without repair.".to_string(),
            ],
            offset: Some(offset),
            atom: None,
        }
    }

    pub(crate) fn at_offset(mut self, offset: Option<usize>) -> Self {
        if self.offset.is_none() {
            self.offset = offset;
        }
        self
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)?;
        if let Some(offset) = self.offset {
            write!(f, " (byte {offset})")?;
        }
        if let Some(atom) = self.atom {
            write!(f, " (atom {atom})")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

//! `MoleculeId`: the canonical BLAKE3 identity of a perceived molecule (§13.3, §30.1,
//! §30.2; BD-036.05, BD-036.07, INV-ID-09).

use crate::aromaticity::AROMATICITY_MODEL;
use crate::canon::canonicalize;
use crate::encoding::frame_fields;
use crate::graph::{Convention, Determination, H_CONVENTION, MolGraph};
use crate::perceive::Molecule;
use crate::refusal::Refusal;
use crate::stereo::classify;
use fs_blake3::{ContentHash, hash_domain};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// Heavy-atom cap for canonicalization (§13.3): above it, identity refuses
/// `FCHEM-IO-GRAPH-SIZE-CAP` before any canonicalization; exactly the cap is evaluated.
pub const SIZE_CAP_HEAVY_ATOMS: usize = 200;

/// The BLAKE3 domain tag (§30.1: `org.franken-chemistry.<kind>.v<n>`).
pub const MOLECULE_DOMAIN: &str = "org.franken-chemistry.molecule.v1";

/// Version of the canonical certificate layout hashed into every identity.
pub const CERTIFICATE_FORMAT: Convention = Convention {
    id: "fchem.molgraph.certificate",
    version: 1,
};

const DISPLAY_PREFIX: &str = "fchem:molecule:";
const PACK_SAFE_PREFIX: &str = "fchem.molecule.";

/// The canonical identity of a molecule: all 32 bytes of a domain-separated BLAKE3 hash.
///
/// Equal ids mean isomorphic perceived graphs (stereo states and indeterminacy flags
/// included) under the declared H convention and aromaticity model. There is no
/// constructor from fewer than 32 bytes:
///
/// ```compile_fail
/// let id: fchem_molgraph::MoleculeId = [0u8; 8].into();
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MoleculeId(ContentHash);

pub(crate) fn check_size_cap(graph: &MolGraph) -> Result<(), Refusal> {
    let heavy = graph.heavy_atom_count();
    if heavy > SIZE_CAP_HEAVY_ATOMS {
        return Err(Refusal::size_cap(heavy, SIZE_CAP_HEAVY_ATOMS));
    }
    Ok(())
}

fn determination_byte(value: Determination) -> u8 {
    match value {
        Determination::Undetermined => 0,
        Determination::Asserted => 1,
    }
}

impl MoleculeId {
    /// Canonicalize and hash. Refuses `FCHEM-IO-GRAPH-SIZE-CAP` above the cap without
    /// entering canonicalization.
    pub fn of(molecule: &Molecule) -> Result<Self, Refusal> {
        let graph = molecule.graph();
        check_size_cap(graph)?;
        let classified = classify(graph);
        let canonical = canonicalize(&classified.colored, &classified.settings);
        Ok(Self(hash_domain(
            MOLECULE_DOMAIN,
            &preimage(
                graph,
                canonical.certificate,
                H_CONVENTION,
                AROMATICITY_MODEL,
            ),
        )))
    }

    /// Wrap a full 32-byte hash (for reading stored identities).
    pub fn from_content_hash(hash: ContentHash) -> Self {
        Self(hash)
    }

    pub fn from_full_bytes(bytes: [u8; 32]) -> Self {
        Self(ContentHash(bytes))
    }

    pub fn content_hash(&self) -> ContentHash {
        self.0
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        self.0.as_bytes()
    }

    /// `fchem:molecule:<64 hex>`.
    pub fn display(&self) -> String {
        format!("{DISPLAY_PREFIX}{}", self.0.to_hex())
    }

    /// `fchem.molecule.<64 hex>` (xtask identifier bytes only).
    pub fn pack_safe(&self) -> String {
        format!("{PACK_SAFE_PREFIX}{}", self.0.to_hex())
    }
}

/// The §30.1 preimage: length-framed fields in key order. The conventions are parameters
/// only so the in-crate field-sensitivity test can vary them; callers pass the constants.
fn preimage(
    graph: &MolGraph,
    certificate: Vec<u8>,
    h_convention: Convention,
    aromaticity_model: Convention,
) -> Vec<u8> {
    let indeterminacy = graph.indeterminacy();
    let mut fields: BTreeMap<&'static str, Vec<u8>> = BTreeMap::new();
    fields.insert(
        "aromaticity_model",
        aromaticity_model.to_string().into_bytes(),
    );
    fields.insert("certificate", certificate);
    fields.insert(
        "certificate_format",
        CERTIFICATE_FORMAT.to_string().into_bytes(),
    );
    fields.insert(
        "component_count",
        (graph.component_count() as u64).to_le_bytes().to_vec(),
    );
    fields.insert("h_convention", h_convention.to_string().into_bytes());
    fields.insert(
        "protonation",
        vec![determination_byte(indeterminacy.protonation)],
    );
    fields.insert("tautomer", vec![determination_byte(indeterminacy.tautomer)]);
    frame_fields(&fields)
}

impl fmt::Display for MoleculeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display())
    }
}

impl fmt::Debug for MoleculeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MoleculeId({})", self.0.to_hex())
    }
}

/// Why a string is not a full `MoleculeId`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoleculeIdParseError {
    /// Neither `fchem:molecule:` nor `fchem.molecule.`.
    Prefix,
    /// Not exactly 64 hex digits (a truncated id is never accepted).
    Length { found: usize },
    /// A byte other than `0-9a-f`.
    NotLowerHex,
}

impl fmt::Display for MoleculeIdParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoleculeIdParseError::Prefix => {
                f.write_str("expected the prefix fchem:molecule: or fchem.molecule.")
            }
            MoleculeIdParseError::Length { found } => write!(
                f,
                "expected 64 hex digits (all 32 bytes), found {found}; truncated ids are not accepted"
            ),
            MoleculeIdParseError::NotLowerHex => f.write_str("expected lowercase hex digits"),
        }
    }
}

impl std::error::Error for MoleculeIdParseError {}

impl FromStr for MoleculeId {
    type Err = MoleculeIdParseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let hex = text
            .strip_prefix(DISPLAY_PREFIX)
            .or_else(|| text.strip_prefix(PACK_SAFE_PREFIX))
            .ok_or(MoleculeIdParseError::Prefix)?;
        if hex.len() != 64 {
            return Err(MoleculeIdParseError::Length { found: hex.len() });
        }
        if !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(MoleculeIdParseError::NotLowerHex);
        }
        ContentHash::from_hex(hex)
            .map(Self)
            .ok_or(MoleculeIdParseError::NotLowerHex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smiles::read_smiles;

    fn hash_with(text: &str, h: Convention, model: Convention) -> ContentHash {
        let molecule = read_smiles(text).unwrap();
        let classified = classify(molecule.graph());
        let canonical = canonicalize(&classified.colored, &classified.settings);
        hash_domain(
            MOLECULE_DOMAIN,
            &preimage(molecule.graph(), canonical.certificate, h, model),
        )
    }

    /// Field sensitivity for the two declared conventions (BD-036.05): changing the H
    /// convention or the aromaticity model version changes the id. The other fields are
    /// varied through the public API in `tests/identity.rs`.
    #[test]
    fn h_convention_and_aromaticity_model_version_are_hashed() {
        let base = hash_with("c1ccccc1O", H_CONVENTION, AROMATICITY_MODEL);
        assert_eq!(
            base,
            MoleculeId::of(&read_smiles("c1ccccc1O").unwrap())
                .unwrap()
                .content_hash()
        );
        let h_bumped = Convention {
            version: H_CONVENTION.version + 1,
            ..H_CONVENTION
        };
        let model_bumped = Convention {
            version: AROMATICITY_MODEL.version + 1,
            ..AROMATICITY_MODEL
        };
        assert_ne!(base, hash_with("c1ccccc1O", h_bumped, AROMATICITY_MODEL));
        assert_ne!(base, hash_with("c1ccccc1O", H_CONVENTION, model_bumped));
    }
}

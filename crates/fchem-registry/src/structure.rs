//! `StructureRef = (StructureKind, ContentHash)` over the five structure kinds (§30.2; BD-043.02).
//!
//! Each kind is built from its source identity by its own constructor; there is no constructor from a bare hash and
//! no conversion between kinds, and kind and hash both enter equality, ordering and the record id.
//!
//! Source identities are their owners' full-width [`Id<K>`] types, re-exported here: [`FormulationId`] and
//! [`ProcessRouteId`] (`fchem-formulation`, BD-041.05) and [`NetworkModelId`] (`fchem-polymer`, BD-038.04), with the
//! same kind strings the interim aliases had, so bytes and display are unchanged. The `RepeatUnit` kind is keyed by the
//! repeat-unit graph's `MoleculeId` (its graph with `*` attachment sites), the BD-043.02 step 2 default; it ignores site
//! typing (`fchem_polymer::RepeatUnit::key` is the typed key). `MoleculeId` is `fchem-molgraph`'s own.
//!
//! Identities of different kinds never convert into one another; a route id offered where a formulation id is
//! expected does not compile:
//!
//! ```compile_fail
//! use fchem_registry::{FormulationId, ProcessRouteId, StructureRef};
//! let route = ProcessRouteId::from_full_bytes([1u8; 32]);
//! let _ = StructureRef::formulation(&route);
//! ```

use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_molgraph::MoleculeId;
use fs_blake3::ContentHash;
use std::fmt;

pub use fchem_formulation::design::FormulationKind;
pub use fchem_formulation::route::RouteKind;
pub use fchem_formulation::{FormulationId, ProcessRouteId};
pub use fchem_polymer::{NetworkKind, NetworkModelId, PolymerSpecId};

/// Identity kind of a `StructureRef` record (§30.2 kind `structure`).
#[derive(Debug)]
pub enum StructureTag {}

impl IdKind for StructureTag {
    const KIND: &'static str = "structure";
}

/// The closed set of structure kinds (§30.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureKind {
    Molecule,
    RepeatUnit,
    Network,
    Formulation,
    ProcessRoute,
}

impl StructureKind {
    pub const ALL: [Self; 5] = [
        Self::Molecule,
        Self::RepeatUnit,
        Self::Network,
        Self::Formulation,
        Self::ProcessRoute,
    ];

    /// The stable encoding byte. Never renumber: it is hashed into every `StructureRef` id.
    pub const fn tag(self) -> u8 {
        match self {
            Self::Molecule => 1,
            Self::RepeatUnit => 2,
            Self::Network => 3,
            Self::Formulation => 4,
            Self::ProcessRoute => 5,
        }
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.tag() == tag)
            .ok_or_else(|| {
                codec::malformed(&format!(
                    "structure kind byte {tag} is not one of the five kinds"
                ))
            })
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Molecule => "molecule",
            Self::RepeatUnit => "repeat-unit",
            Self::Network => "network",
            Self::Formulation => "formulation",
            Self::ProcessRoute => "process-route",
        }
    }
}

impl fmt::Display for StructureKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A structure kind with the full 32-byte content hash of its source identity's canonical encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StructureRef {
    kind: StructureKind,
    hash: ContentHash,
}

impl StructureRef {
    pub fn molecule(id: &MoleculeId) -> Self {
        Self::of(StructureKind::Molecule, id.content_hash())
    }

    /// The repeat-unit graph's `MoleculeId` (the graph with its `*` attachment sites; BD-043.02 step 2 default).
    pub fn repeat_unit(repeat_unit_graph: &MoleculeId) -> Self {
        Self::of(StructureKind::RepeatUnit, repeat_unit_graph.content_hash())
    }

    pub fn network(id: &NetworkModelId) -> Self {
        Self::of(StructureKind::Network, id.content_hash())
    }

    pub fn formulation(id: &FormulationId) -> Self {
        Self::of(StructureKind::Formulation, id.content_hash())
    }

    pub fn process_route(id: &ProcessRouteId) -> Self {
        Self::of(StructureKind::ProcessRoute, id.content_hash())
    }

    const fn of(kind: StructureKind, hash: ContentHash) -> Self {
        Self { kind, hash }
    }

    pub const fn kind(&self) -> StructureKind {
        self.kind
    }

    pub const fn content_hash(&self) -> ContentHash {
        self.hash
    }

    /// The record id: BLAKE3 over the kind byte and the 32-byte hash under `org.franken-chemistry.structure.v1`.
    pub fn id(&self) -> Id<StructureTag> {
        Id::of(self)
    }

    /// `fchem:structure:<hex64>` of the record id.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// `fchem.structure.<hex64>` of the record id.
    pub fn pack_safe(&self) -> String {
        self.id().pack_safe()
    }
}

/// A 32-byte hash as a field: exactly 32 payload bytes, so a shorter one refuses on decode (INV-ID-09).
pub(crate) struct FullHash(pub(crate) ContentHash);

impl Field for FullHash {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.0);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(ContentHash(decoder.raw::<32>()?)))
    }
}

impl Canonical for StructureRef {
    type Kind = StructureTag;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.kind.tag());
        encoder.field(&FullHash(self.hash));
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let kind = StructureKind::from_tag(decoder.field::<u8>()?)?;
        let FullHash(hash) = decoder.field()?;
        Ok(Self { kind, hash })
    }
}

//! The `MaterialStateId` mapping (§30.3; DR-X5-13; BD-043.04): FrankenChemistry identities as fs-matdb's four public
//! fields, so FrankenSim cards and packs carry them without a fork (§32.5).
//!
//! | fs-matdb field | Holds |
//! |---|---|
//! | `chemistry` | `fchem:formulation:<hex64>` or `fchem:molecule:<hex64>` |
//! | `phase` | an achieved phase/morphology tag from the closed `chemreg` vocabulary ([`PhaseTag`]) |
//! | `process` | `fchem:route:<hex64>` |
//! | `revision` | `0`: the xtask path writes revision 0 only; later revisions are `MaterialCard::supersede`'s |
//!
//! The recipe and the route are separate inputs, so two formulations under one route, or one formulation under two
//! routes, give distinct states (INV-ID-12). There is no specimen, cut, exposure or lot input, so none can change a
//! state (INV-ID-11, INV-ID-08). A state-sensitive law calls [`MaterialState::require_stated_phase`], which refuses
//! `unstated` with `FCHEM-ID-STATE-REQUIRED`.

use crate::refusal::{Error, Refusal, RefusalCode, Result};
use crate::state::PhaseTag;
use crate::structure::{FormulationId, FullHash, ProcessRouteId, RouteKind};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fchem_molgraph::MoleculeId;
use std::str::FromStr;

/// The only revision this crate writes (§30.3).
pub const XTASK_REVISION: u32 = 0;

const FORMULATION_PREFIX: &str = "fchem:formulation:";
const MOLECULE_PREFIX: &str = "fchem:molecule:";

/// The `chemistry` source: a formulation or a molecule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Chemistry {
    Formulation(FormulationId),
    Molecule(MoleculeId),
}

impl Chemistry {
    /// The `chemistry` field: the full 64-hex display form (INV-ID-09).
    pub fn field(&self) -> String {
        match self {
            Self::Formulation(id) => id.display(),
            Self::Molecule(id) => id.display(),
        }
    }

    /// Parse a `chemistry` field. A truncated digest, another kind or any other text refuses.
    pub fn parse(text: &str) -> std::result::Result<Self, Refusal> {
        if text.starts_with(FORMULATION_PREFIX) {
            Ok(Self::Formulation(FormulationId::from_display(text)?))
        } else if text.starts_with(MOLECULE_PREFIX) {
            MoleculeId::from_str(text)
                .map(Self::Molecule)
                .map_err(|e| codec::malformed(&format!("chemistry {text:?}: {e}")).into())
        } else {
            Err(codec::malformed(&format!(
                "chemistry {text:?} is neither {FORMULATION_PREFIX}<hex64> nor {MOLECULE_PREFIX}<hex64>"
            ))
            .into())
        }
    }

    const fn tag(&self) -> u8 {
        match self {
            Self::Formulation(_) => 1,
            Self::Molecule(_) => 2,
        }
    }

    fn hash(&self) -> fs_blake3::ContentHash {
        match self {
            Self::Formulation(id) => id.content_hash(),
            Self::Molecule(id) => id.content_hash(),
        }
    }
}

/// Identity kind of a material-state mapping record.
#[derive(Debug)]
pub enum MaterialStateKind {}

impl IdKind for MaterialStateKind {
    const KIND: &'static str = "material-state";
}

/// A named material state: chemistry, achieved phase and process route (§30.3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialState {
    chemistry: Chemistry,
    phase: PhaseTag,
    process: ProcessRouteId,
}

impl MaterialState {
    pub fn new(chemistry: Chemistry, phase: PhaseTag, process: ProcessRouteId) -> Self {
        Self {
            chemistry,
            phase,
            process,
        }
    }

    pub fn chemistry(&self) -> &Chemistry {
        &self.chemistry
    }

    pub fn phase(&self) -> &PhaseTag {
        &self.phase
    }

    pub fn process(&self) -> &ProcessRouteId {
        &self.process
    }

    /// `fchem:formulation:<hex64>` or `fchem:molecule:<hex64>`.
    pub fn chemistry_field(&self) -> String {
        self.chemistry.field()
    }

    /// `fchem:route:<hex64>`.
    pub fn process_field(&self) -> String {
        self.process.display()
    }

    /// fs-matdb's `MaterialStateId` at revision 0.
    pub fn to_fs_matdb(&self) -> fs_matdb::MaterialStateId {
        fs_matdb::MaterialStateId {
            chemistry: self.chemistry_field(),
            phase: self.phase.as_str().to_owned(),
            process: self.process_field(),
            revision: XTASK_REVISION,
        }
    }

    /// Read fs-matdb's `MaterialStateId` back. A revision other than 0 is refused on this path; each field must be the
    /// full-width form and the phase a committed tag.
    pub fn from_fs_matdb(state: &fs_matdb::MaterialStateId) -> Result<Self> {
        if state.revision != XTASK_REVISION {
            return Err(Error::RevisionNotZero {
                revision: state.revision,
            });
        }
        Ok(Self {
            chemistry: Chemistry::parse(&state.chemistry)?,
            phase: PhaseTag::parse(&state.phase)?,
            process: Id::<RouteKind>::from_display(&state.process)?,
        })
    }

    /// The four `--material-state CHEMISTRY PHASE PROCESS REVISION` arguments of FrankenSim's xtask, which takes
    /// revision 0 only.
    pub fn xtask_args(&self, revision: u32) -> Result<[String; 4]> {
        if revision != XTASK_REVISION {
            return Err(Error::RevisionNotZero { revision });
        }
        Ok([
            self.chemistry_field(),
            self.phase.as_str().to_owned(),
            self.process_field(),
            revision.to_string(),
        ])
    }

    /// The guard every state-sensitive law calls: `unstated` refuses `FCHEM-ID-STATE-REQUIRED`.
    pub fn require_stated_phase(&self) -> std::result::Result<&Self, Refusal> {
        if self.phase.is_unstated() {
            Err(Refusal::new(
                RefusalCode::StateRequired,
                format!(
                    "material state {} / {} has phase `unstated`; a state-sensitive law needs the achieved state",
                    self.chemistry_field(),
                    self.process_field()
                ),
                "Measure or record the achieved phase/morphology and re-key the card with a listed tag.",
            ))
        } else {
            Ok(self)
        }
    }

    /// The record id of this mapping.
    pub fn id(&self) -> Id<MaterialStateKind> {
        Id::of(self)
    }
}

impl Canonical for MaterialState {
    type Kind = MaterialStateKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.chemistry.tag());
        encoder.field(&FullHash(self.chemistry.hash()));
        encoder.str_field(self.phase.as_str());
        encoder.field(&self.process);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let FullHash(hash) = decoder.field()?;
        let chemistry = match tag {
            1 => Chemistry::Formulation(FormulationId::from_full_bytes(hash.0)),
            2 => Chemistry::Molecule(MoleculeId::from_full_bytes(hash.0)),
            other => {
                return Err(codec::malformed(&format!(
                    "chemistry kind byte {other} is neither 1 nor 2"
                )));
            }
        };
        let phase: String = decoder.field()?;
        let phase = PhaseTag::parse(&phase).map_err(|refusal| codec::malformed(&refusal.reason))?;
        let process = decoder.field()?;
        Ok(Self {
            chemistry,
            phase,
            process,
        })
    }
}

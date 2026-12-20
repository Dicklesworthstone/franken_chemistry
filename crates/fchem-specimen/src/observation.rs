//! `ObservationRef` (kind `observation`): one measured observation, wrapping fs-matdb's `ObservationId` (§30.2;
//! BD-045.04).
//!
//! Hashed content (§30.2): the fs-matdb observation id, the raw artefact, the specimen, the method and its revision,
//! the instrument and its calibration, the condition trace, censoring, the `RightsRecordId`, the
//! `PhysicalMeasurementEventId`, and the root of its `ProvenanceStep` chain (a [`ChainRoot`]: lab acquisition, reported
//! event or evaluated reference, §36.8). Measured only: a simulated trace never qualifies as a root (NL-05), so a
//! solver run offered as the root, or any observation of a synthetic specimen, is refused with
//! [`Error::SimulatedRoot`](crate::Error::SimulatedRoot), and [`ChainRoot`] has no simulated variant to store.
//!
//! M0 scope (BD-045.04 step 2 default): `RightsRecordId` (contents `fchem-packs`', §33.7) and
//! `PhysicalMeasurementEventId` (BD-555, M1) are typed 32-byte id fields here, required on every observation; the
//! intermediate `ProvenanceStep`s and their roles are BD-557's (M1), so only the chain's root is carried.

// BD-453.01 / .02: target-scoped MeasurementModel, UncertaintyComponent, ComponentKind, ReferenceScope,
// AnchorObservationRef, and C128 decomposition/variance formulas (§8.4, INV-ID-05).
pub mod measurement;
// BD-557.01: ProvenanceStep, StepInput, StepReceipt, six TransformRoles, §36.8 role table and origin map.
pub mod provenance;
// BD-453.03: scope-follows-budget evaluator and ER-E1 declared brackets (G-ID-04, OPEN-ID-04).
pub mod scope;

use crate::refusal::{Error, Refusal, Result};
use crate::specimen::{SpecimenId, SpecimenRef};
use crate::{Hash32, blank, undecodable};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fs_blake3::ContentHash;
use fs_matdb::ObservationId;

macro_rules! typed_id {
    ($(#[$doc:meta])* $kind:ident, $tag:literal, $alias:ident) => {
        #[doc(hidden)]
        #[derive(Debug)]
        pub enum $kind {}

        impl IdKind for $kind {
            const KIND: &'static str = $tag;
        }

        $(#[$doc])*
        pub type $alias = Id<$kind>;
    };
}

typed_id!(
    /// The use-rights record of the observation's source (§33.7; contents owned by `fchem-packs`).
    RightsRecordKind,
    "rights-record",
    RightsRecordId
);
typed_id!(
    /// The physical measurement event the observation is an extraction of (§30.9; owned by BD-555).
    MeasurementEventKind,
    "measurement-event",
    PhysicalMeasurementEventId
);

/// Identity kind of an observation reference (§30.2 kind `observation`).
#[derive(Debug)]
pub enum ObservationKind {}

impl IdKind for ObservationKind {
    const KIND: &'static str = "observation";
}

/// The authenticated root of an observation's provenance chain (§36.8 `ChainRoot`), by its record's content hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChainRoot {
    LabAcquisition(ContentHash),
    ReportedEvent(ContentHash),
    EvaluatedReference(ContentHash),
}

impl ChainRoot {
    const fn parts(self) -> (u8, ContentHash) {
        match self {
            Self::LabAcquisition(h) => (1, h),
            Self::ReportedEvent(h) => (2, h),
            Self::EvaluatedReference(h) => (3, h),
        }
    }
}

/// What a caller offers as the root. A simulated trace is representable here so it can be refused; it never reaches
/// an [`ObservationRef`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferedRoot {
    Chain(ChainRoot),
    /// A solver run's trace, by its run receipt.
    SimulatedTrace {
        run_receipt: ContentHash,
    },
}

/// Censoring of the observed value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Censoring {
    Uncensored,
    Left,
    Right,
    Interval,
}

impl Censoring {
    const ALL: [Self; 4] = [Self::Uncensored, Self::Left, Self::Right, Self::Interval];

    const fn tag(self) -> u8 {
        match self {
            Self::Uncensored => 1,
            Self::Left => 2,
            Self::Right => 3,
            Self::Interval => 4,
        }
    }
}

/// The fields of an observation as offered, checked by [`ObservationRef::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationDraft {
    pub matdb: ObservationId,
    pub raw_artefact: ContentHash,
    pub method: String,
    pub method_revision: String,
    pub instrument: String,
    pub calibration: ContentHash,
    pub condition_trace: ContentHash,
    pub censoring: Censoring,
    pub rights: Option<RightsRecordId>,
    pub event: Option<PhysicalMeasurementEventId>,
    pub root: OfferedRoot,
}

/// A checked observation reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationRef {
    matdb: ObservationId,
    raw_artefact: ContentHash,
    specimen: SpecimenId,
    method: String,
    method_revision: String,
    instrument: String,
    calibration: ContentHash,
    condition_trace: ContentHash,
    censoring: Censoring,
    rights: RightsRecordId,
    event: PhysicalMeasurementEventId,
    root: ChainRoot,
}

fn label(text: &str, field: &str, repair: &str) -> std::result::Result<(), Refusal> {
    if blank(text) {
        Err(Refusal::missing(field, repair))
    } else {
        Ok(())
    }
}

impl ObservationRef {
    /// Check and bind an observation of `specimen`. Refuses, in this order: a synthetic specimen or a simulated-trace
    /// root ([`Error::SimulatedRoot`], NL-05); a missing `RightsRecordId` or `PhysicalMeasurementEventId`, or a blank
    /// method, method revision or instrument (`FCHEM-ID-MISSING-AXIS`).
    pub fn new(specimen: &SpecimenRef, draft: ObservationDraft) -> Result<Self> {
        if specimen.is_synthetic() {
            return Err(Error::SimulatedRoot {
                offered: format!("a trace of synthetic specimen {}", specimen.display()),
            });
        }
        let root = match draft.root {
            OfferedRoot::Chain(root) => root,
            OfferedRoot::SimulatedTrace { run_receipt } => {
                return Err(Error::SimulatedRoot {
                    offered: format!("run receipt b3:{}", run_receipt.to_hex()),
                });
            }
        };
        let rights = draft.rights.ok_or_else(|| {
            Refusal::missing(
                "the RightsRecordId",
                "Attach the source's rights record (§33.7) before binding the observation.",
            )
        })?;
        let event = draft.event.ok_or_else(|| {
            Refusal::missing(
                "the PhysicalMeasurementEventId",
                "Name the physical measurement event this observation extracts (§30.9).",
            )
        })?;
        label(&draft.method, "the method", "Name the measurement method.")?;
        label(
            &draft.method_revision,
            "the method revision",
            "State the method's revision or edition.",
        )?;
        label(
            &draft.instrument,
            "the instrument",
            "Name the instrument the observation was taken on.",
        )?;
        Ok(Self {
            matdb: draft.matdb,
            raw_artefact: draft.raw_artefact,
            specimen: specimen.id(),
            method: draft.method,
            method_revision: draft.method_revision,
            instrument: draft.instrument,
            calibration: draft.calibration,
            condition_trace: draft.condition_trace,
            censoring: draft.censoring,
            rights,
            event,
            root,
        })
    }

    /// The wrapped fs-matdb observation id.
    pub const fn matdb_id(&self) -> ObservationId {
        self.matdb
    }

    pub const fn specimen(&self) -> SpecimenId {
        self.specimen
    }

    pub const fn raw_artefact(&self) -> ContentHash {
        self.raw_artefact
    }

    pub fn method(&self) -> (&str, &str) {
        (&self.method, &self.method_revision)
    }

    pub fn instrument(&self) -> (&str, ContentHash) {
        (&self.instrument, self.calibration)
    }

    pub const fn condition_trace(&self) -> ContentHash {
        self.condition_trace
    }

    pub const fn censoring(&self) -> Censoring {
        self.censoring
    }

    pub const fn rights(&self) -> RightsRecordId {
        self.rights
    }

    pub const fn event(&self) -> PhysicalMeasurementEventId {
        self.event
    }

    pub const fn root(&self) -> ChainRoot {
        self.root
    }

    /// The observation's id: BLAKE3 over its canonical encoding under `org.franken-chemistry.observation.v1`.
    pub fn id(&self) -> Id<ObservationKind> {
        Id::of(self)
    }

    /// `fchem:observation:<hex64>`.
    pub fn display(&self) -> String {
        self.id().display()
    }

    /// `fchem.observation.<hex64>`.
    pub fn pack_safe(&self) -> String {
        self.id().pack_safe()
    }

    /// Mark this observation as an anchor with its mandatory [`measurement::MeasurementModel`] (INV-ID-05; §8.4).
    pub fn into_anchor(
        self,
        model: measurement::MeasurementModel,
    ) -> Result<measurement::AnchorObservationRef> {
        measurement::AnchorObservationRef::new(self, measurement::AnchorRole::Anchor, model)
    }

    /// Mark this observation as a reference with its mandatory [`measurement::MeasurementModel`] (INV-ID-05; §8.4).
    pub fn into_reference(
        self,
        model: measurement::MeasurementModel,
    ) -> Result<measurement::AnchorObservationRef> {
        measurement::AnchorObservationRef::new(self, measurement::AnchorRole::Reference, model)
    }
}

impl Canonical for ObservationRef {
    type Kind = ObservationKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&Hash32(self.matdb.0));
        encoder.field(&Hash32(self.raw_artefact));
        encoder.field(&self.specimen);
        encoder.str_field(&self.method);
        encoder.str_field(&self.method_revision);
        encoder.str_field(&self.instrument);
        encoder.field(&Hash32(self.calibration));
        encoder.field(&Hash32(self.condition_trace));
        encoder.field(&self.censoring.tag());
        encoder.field(&self.rights);
        encoder.field(&self.event);
        let (root_tag, root_hash) = self.root.parts();
        encoder.field(&root_tag);
        encoder.field(&Hash32(root_hash));
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let Hash32(matdb) = decoder.field()?;
        let Hash32(raw_artefact) = decoder.field()?;
        let specimen: SpecimenId = decoder.field()?;
        let method: String = decoder.field()?;
        let method_revision: String = decoder.field()?;
        let instrument: String = decoder.field()?;
        let Hash32(calibration) = decoder.field()?;
        let Hash32(condition_trace) = decoder.field()?;
        let censoring_tag: u8 = decoder.field()?;
        let censoring = Censoring::ALL
            .into_iter()
            .find(|c| c.tag() == censoring_tag)
            .ok_or_else(|| codec::malformed(&format!("censoring byte {censoring_tag}")))?;
        let rights: RightsRecordId = decoder.field()?;
        let event: PhysicalMeasurementEventId = decoder.field()?;
        let root_tag: u8 = decoder.field()?;
        let Hash32(root_hash) = decoder.field()?;
        let root = match root_tag {
            1 => ChainRoot::LabAcquisition(root_hash),
            2 => ChainRoot::ReportedEvent(root_hash),
            3 => ChainRoot::EvaluatedReference(root_hash),
            other => {
                return Err(codec::malformed(&format!(
                    "chain root byte {other} is not a ChainRoot kind (a simulated trace is never one)"
                )));
            }
        };
        for (text, field) in [
            (&method, "method"),
            (&method_revision, "method revision"),
            (&instrument, "instrument"),
        ] {
            label(text, field, "").map_err(undecodable)?;
        }
        Ok(Self {
            matdb: ObservationId(matdb),
            raw_artefact,
            specimen,
            method,
            method_revision,
            instrument,
            calibration,
            condition_trace,
            censoring,
            rights,
            event,
            root,
        })
    }
}

//! Opaque content-addressed references to records other beads own (§6.3).
//!
//! `RunReceiptRef`, `CalibrationSplitRef`, `RungId`, `StudyId`, `ModelCardRef` (BD-047.01), `ObservationRef`,
//! `SpecimenRef`, `StateCheckpointRef` (BD-045), `CandidateDesignRef` (BD-041), `AnchorRef`, `MechanismId` and the
//! rest are not built by this crate. Until their owners land, each is a full 32-byte [`Id<K>`] newtype declared here
//! (BD-047.01 step 2 default), replaced by the owner's type when it exists. None of them carries authority: a
//! reference names a record, it never vouches for one.

use fchem_elements::codec::{Decoder, Encoder, Field, Id, IdKind};

/// Shared §30.1 codec and the exact event type consumed by ObservationRef. This keeps
/// fchem-packs on its two permitted §44.2 dependencies without a second event type.
pub mod measurement {
    pub use fchem_elements::{Result as CodecResult, codec};
    pub use fchem_specimen::observation::MeasurementEventKind;
    pub use fchem_specimen::{ExposureHistoryId, PhysicalMeasurementEventId, SpecimenId};
}

macro_rules! opaque_ref {
    ($(#[$doc:meta])* $name:ident, $kind:ident, $tag:literal) => {
        #[doc(hidden)]
        #[derive(Debug)]
        pub enum $kind {}

        impl IdKind for $kind {
            const KIND: &'static str = $tag;
        }

        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(Id<$kind>);

        impl $name {
            /// Wrap the full 32-byte identity of the referenced record.
            pub fn from_id(id: Id<$kind>) -> Self {
                Self(id)
            }

            /// Rebuild from all 32 bytes (there is no shorter constructor; INV-ID-09).
            pub fn from_full_bytes(bytes: [u8; 32]) -> Self {
                Self(Id::from_full_bytes(bytes))
            }

            pub fn id(&self) -> Id<$kind> {
                self.0
            }

            /// `fchem:<kind>:<hex64>`.
            pub fn display(&self) -> String {
                self.0.display()
            }
        }

        impl Field for $name {
            fn encode_payload(&self, encoder: &mut Encoder) {
                encoder.raw(self.0.as_bytes());
            }
            fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
                Ok(Self(Id::from_full_bytes(decoder.raw::<32>()?)))
            }
        }
    };
}

opaque_ref!(
    /// A run receipt (§22.4): the execution a `Computed` or `Calibrated` value came from.
    RunReceiptRef,
    RunReceiptKind,
    "run-receipt"
);
opaque_ref!(
    /// A frozen calibration/validation/blind split (fs-evidence `CalibrationSplit`, §6.2).
    CalibrationSplitRef,
    CalibrationSplitKind,
    "calibration-split"
);
opaque_ref!(
    /// A ladder rung (§12.1).
    RungId,
    RungKind,
    "rung"
);
opaque_ref!(
    /// A fitting study (§36).
    StudyId,
    StudyKind,
    "study"
);
opaque_ref!(
    /// A fitted model card (a `ConstitutiveFit` card, §36.8).
    ModelCardRef,
    ModelCardKind,
    "model-card"
);
opaque_ref!(
    /// An observation on a real specimen (BD-045's `ObservationRef`).
    ObservationRef,
    ObservationKind,
    "observation"
);
opaque_ref!(
    /// A physical specimen (BD-045's `SpecimenRef`).
    SpecimenRef,
    SpecimenKind,
    "specimen"
);
opaque_ref!(
    /// A specimen state checkpoint (BD-045's `StateCheckpointRef`).
    StateCheckpointRef,
    StateCheckpointKind,
    "state-checkpoint"
);
opaque_ref!(
    /// A candidate design (BD-041's `CandidateDesign`), by identity.
    CandidateDesignRef,
    CandidateDesignKind,
    "candidate-design"
);
opaque_ref!(
    /// A measured anchor of an `AnchoredContrast` (INV-CLM-13).
    AnchorRef,
    AnchorKind,
    "anchor"
);
opaque_ref!(
    /// A mechanism hypothesis (§39.2).
    MechanismId,
    MechanismKind,
    "mechanism"
);
opaque_ref!(
    /// A method-keyed property (§8) used as a mechanism marker.
    PropertyKeyRef,
    PropertyKeyKind,
    "property-key"
);
opaque_ref!(
    /// A flip-probability calibration receipt (INV-CLM-05). No producer exists at M0.
    CalibrationReceiptRef,
    CalibrationReceiptKind,
    "calibration-receipt"
);
opaque_ref!(
    /// A blind-set scoring record (ER-E1, §6.5; `fchem-vv`, M2).
    ScoreRecordRef,
    ScoreRecordKind,
    "score-record"
);
opaque_ref!(
    /// An anchoring dataset (ER-V, §6.5; `fchem-admit`, M4).
    DatasetRef,
    DatasetKind,
    "dataset"
);
opaque_ref!(
    /// A declared monotone map (INV-CLM-06; `SlotSpec.monotone_maps`).
    MonotoneMapRef,
    MonotoneMapKind,
    "monotone-map"
);
opaque_ref!(
    /// A protocol (§24), one link key of a contrast chain (§6.7 Form row).
    ProtocolRef,
    ProtocolKind,
    "protocol"
);
opaque_ref!(
    /// A property family (§25), one link key of a contrast chain (§6.7 Form row).
    FamilyRef,
    FamilyKind,
    "family"
);
opaque_ref!(
    /// A mobile-species inventory (§16.4; `SourceSpec.inventory`, §12.2 S04): the species-resolved migration source,
    /// never a scalar sol total.
    MobileSpeciesInventoryRef,
    MobileSpeciesInventoryKind,
    "mobile-species-inventory"
);
opaque_ref!(
    /// A held-out rank-validity record (`SlotClaim.rank_validity`, §6.3: family, QoI, n_pairs, τ with CI). No
    /// producer exists at M0; a reference names a record and vouches for nothing.
    RankValidityRef,
    RankValidityKind,
    "rank-validity"
);
// BD-450 (§6.3, §6.4): the scope references of operation grants. None is built from a record here; each names one.
opaque_ref!(
    /// A target population or applicability predicate a threshold grant is scoped to (`TargetFrameRef`, §6.3; for a
    /// K-VER enclosure, the applicability predicate its receipt names, §13.1).
    TargetFrameRef,
    TargetFrameKind,
    "target-frame"
);
opaque_ref!(
    /// A pinned convention a `Verified` enclosure is computed under (an atomic-weight table version, an exact
    /// simplex convention; §13.1, GR-7). Two enclosures order under IR-2 only under one convention.
    ConventionRef,
    ConventionKind,
    "convention"
);
opaque_ref!(
    /// A `PredictiveGuarantee` (§6.3; BD-451). Every grant entry carries this slot; it is empty at M0 (OPEN-CLM-70).
    PredictiveGuaranteeRef,
    PredictiveGuaranteeKind,
    "predictive-guarantee"
);
opaque_ref!(
    /// One joint guarantee two absolute predictive intervals are admitted under (IR-2, §6.4). K-PROMO issues it;
    /// deny-all at M0 (D-005).
    JointGuaranteeRef,
    JointGuaranteeKind,
    "joint-guarantee"
);
opaque_ref!(
    /// A BD-555 dependence-cluster identity (`DependenceGroupId`) for anti-pseudoreplication checks (`FW-72.09`).
    DependenceGroupRef,
    DependenceGroupKind,
    "dependence-group"
);
opaque_ref!(
    /// A recorded uncertainty-propagation specification for an [`crate::identified::IdentifiedResult`] (§26.6; BD-128.01).
    UncertaintyPropagationRef,
    UncertaintyPropagationKind,
    "uncertainty-propagation"
);

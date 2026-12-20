//! Specimen, exposure-history, state-checkpoint and observation identities (plan §8.6, §24, §30.2; §44.2 row 8;
//! BD-044, BD-045).
//!
//! - [`specimen`]: [`SpecimenRef`] (kind `specimen`): recipe and route, lot or virtual binding, geometry, cut, parents.
//!   A virtual specimen binds solver versions, seed and a conditioning stage and is marked synthetic (§24.1).
//! - [`exposure`]: [`ExposureSegment`], one commanded interval (T, ambient RH, medium, strain, irradiance, duration).
//! - [`history`]: [`ExposureHistory`] and [`ExposureHistoryId`] (kind `exposure`): ordered segments, hashed in order,
//!   never as a dose (G-ID-01; A-4).
//! - [`checkpoint`]: [`StateCheckpointRef`] (kind `checkpoint`), bound to its parent, and the readout binding a cache
//!   keys on; a chain that does not match its history refuses `FCHEM-ID-HISTORY-MISMATCH`.
//! - [`observation`]: [`ObservationRef`] (kind `observation`) wrapping `fs_matdb::ObservationId`; a simulated trace is
//!   never an observation root (NL-05).
//! - [`interpretation`]: competing knowledge revisions of one unchanged specimen, citing stored observations without
//!   re-ingestion (BD-552.04; INV-ID-90).
//! - [`refusal`]: the typed refusals and errors.
//!
//! Specimen and exposure history never enter `MaterialStateId` (INV-ID-11): [`SpecimenRef::material_state`] reads only
//! the recipe, the nominal route and the achieved phase. These are identities, not property claims: nothing here emits
//! a number about a material, carries an epistemic colour, or mints `Verified` or `Validated` (§6.0).

#![forbid(unsafe_code)]

pub mod checkpoint;
pub mod exposure;
pub mod history;
pub mod interpretation;
pub mod observation;
pub mod refusal;
pub mod specimen;

pub use checkpoint::{
    CheckpointId, CheckpointParent, ReadoutBinding, Reservoirs, StateCheckpointRef,
};
pub use exposure::{ExposureSegment, SegmentKind, SegmentSpec};
pub use history::{ExposureHistory, ExposureHistoryId};
pub use interpretation::{
    EnsembleRef, InterpretationAssertion, InterpretationRevision, InterpretationRevisionId,
    InterpretationStore, ObservationRefId,
};
pub use observation::measurement::{
    self, AnchorObservationRef, AnchorRole, CalibrationRegime, ComponentKind,
    DecomposedReproducibility, DispersionInput, IndependenceGroupId, LabId, MeasurementModel,
    MethodId, ReferenceScope, SigmaSource, TransferCondition, UncertaintyComponent,
    UncertaintySourceId, VarianceEstimate, accept_as_sigma, c128_l_lab_mean, c128_single_lab_mean,
    c128_single_new, decompose_reproducibility,
};
pub use observation::provenance::{
    self, AnalyticalRecordId, AssumptionId, CardRefId, EvidenceEligibility, MappedClaimOrigin,
    MeasurementModelRef, OriginBy, OriginContext, OriginMapping, ProvenanceStep, ProvenanceStepId,
    RoleDestination, RoleTableEntry, StepInput, StepReceipt, StepReceiptKind, TransformRole,
    measurement_model_ref,
};
pub use observation::scope::{
    self, ClaimScope, DeclaredBracket, EvidenceRungTarget, REQUIRED_SAME_LAB_COMPONENTS,
    ScopeDecision, evaluate_reference_scope, has_identified_between_lab_transfer,
    missing_same_lab_components,
};
pub use observation::{
    Censoring, ChainRoot, ObservationDraft, ObservationRef, OfferedRoot,
    PhysicalMeasurementEventId, RightsRecordId,
};
pub use refusal::{Error, Refusal, RefusalCode, Result};
pub use specimen::{CandidateDesign, SpecimenId, SpecimenRef, VirtualSpecimen};
/// Re-exported so a consumer that may not depend on `fchem-registry` directly (such as the `fchem-vv` journey target
/// or `fchem-claim` tests) can name the recipe, route, phase-state, and estimand types passed into `SpecimenRef` and
/// `MeasurementModel`.
pub use fchem_registry::estimand::EstimandId;
pub use fchem_registry::{FormulationId, MaterialState, MaterialStateKind, PhaseTag, ProcessRouteId};

use fchem_elements::codec::{Decoder, Encoder, Field};
use fs_blake3::ContentHash;

/// A 32-byte content hash as a field: exactly 32 payload bytes, so a shorter one refuses on decode (INV-ID-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hash32(pub(crate) ContentHash);

impl Field for Hash32 {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.raw(&self.0.0);
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Ok(Self(ContentHash(decoder.raw::<32>()?)))
    }
}

/// A decoded value that its constructor refuses was not written by the encoder: refuse it with the codec's code.
pub(crate) fn undecodable(error: impl std::fmt::Display) -> fchem_elements::Refusal {
    fchem_elements::codec::malformed(&error.to_string())
}

/// `true` when a label is empty or only whitespace.
pub(crate) fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

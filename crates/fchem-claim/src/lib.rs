//! `fchem-claim`: the claim and colour core (plan §6.0, §6.3, §6.7, §12; ADR-003).
//!
//! A chemistry claim is FrankenSim's `fs_evidence::Evidence<T>` envelope, carried unchanged, plus two axes the
//! envelope does not encode: **origin** (where a number came from: a model run, a calibrated model, or an instrument
//! through the ingest capability) and **form** (value, ordering, anchored contrast, mechanism preference, or a
//! refusal). Every computed or calibrated record declares a sealed [`claim::EstimatedDeclaration`]; nothing in this
//! crate mints `Verified` or `Validated` (that is `fchem-admit`'s claim-bound admission, BD-050). Composition takes
//! the weakest input on numerical kind, colour and evidence rung, keeps form only through declared maps, and never
//! inherits authority ([`claim::compose`]).
//!
//! Layer L1. Downward edge: `fchem-elements` (the shared canonical codec, `Id<K>`, `Rational`, the codec refusal).
//! The plan's `fchem-registry` edge is absent; claim-level references are opaque content-addressed newtypes in
//! [`refs`], replaced by the owners' types when they are wired in. BD-048 adds the `fchem-specimen` edge and the
//! `fchem-formulation` edge for [`slot::SlotClaim`]'s `(CandidateDesign, Option<StateCheckpointRef>)` subject.

#![forbid(unsafe_code)]

// BD-452: joint uncertainty source graph and budget compiler (§6.3, §6.7, §6.9; ADR-073; INV-CLM-73).
pub mod budget;
pub mod claim;
mod codec;
pub mod evidence_bridge;
pub mod form;
// BD-128.01: §26.6 first-class partial identification outputs (IdentifiedResult, IdentifiedForm, SetEnclosure).
pub mod identified;
pub mod origin;
// FW-72.11: Galaxy-Brain Transparency Cards (Levels 0-3) and Unified Artifact Graph.
pub mod passport;
// BD-450: operation-scoped grants, IR-1…IR-4 and permission policy v1 (§6.3, §6.4, §6.0 rule 4).
pub mod permission;
pub mod refs;
pub mod refusal;
pub mod slot;

#[cfg(test)]
mod test_support;

pub use budget::{
    BudgetUnit, CompiledBudget, SensitivityRef, SourceContribution, SourceGraph, UncertaintyKind,
    UncertaintySourceId,
};
pub use claim::{ChemClaim, ClaimId, ClaimKey, ClaimParts, EstimatedDeclaration, EvidenceRung};
pub use form::{ClaimForm, EditClassId};
pub use identified::{
    CompatibilityTolerance, CompatibleMember, ExtrapolationStatus, FunctionalId, IdentifiedForm,
    IdentifiedResult, InvarianceVerdict, InverseClaimKind, SetEnclosure, SetRepresentation,
};
pub use origin::{ClaimOrigin, IngestCapability, ModelSource};
pub use refusal::{Refusal, RefusalCode, Result};

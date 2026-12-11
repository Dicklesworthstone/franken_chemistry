//! Content-addressed records, `StructureRef` and the `MaterialStateId` mapping (plan §30; §44.2 row 7; BD-042,
//! BD-043).
//!
//! - [`record`]: the record store, keyed only by full 32-byte [`Id<K>`](fchem_elements::codec::Id) over the §30.1
//!   encoding, with its seal, the full-width join and both spellings of every reused upstream key (INV-ID-09; §30.7
//!   rule 6).
//! - [`record::keys`]: the property-key registry, §8.2's method-keyed Tg family and the legacy key with mandatory axes
//!   (BD-055.01); [`record::rekey`]: the `rekey.v1` mapping record of the lossless `seed-v1` re-key (BD-055.02).
//! - [`structure`]: [`StructureRef`] over the five structure kinds (§30.2).
//! - [`state`]: the closed `chemreg` phase/morphology vocabulary (`data/chemreg/phase_vocabulary.toml`; §30.3).
//! - [`material`]: the `MaterialStateId` mapping to fs-matdb's four fields (§30.3; INV-ID-08, -11, -12).
//! - [`registry`]: `fchem-formulation`'s ingredient references (opaque grades included), re-exported, and their
//!   resolution to a `StructureRef` or a typed refusal.
//! - [`equivalence`] and [`transport`]: immutable purpose-typed normalized classes, retained input receipts and
//!   checked exact-graph invariant queries (§30.8; BD-552.01/.06).
//! - [`equivalence_mapping`] and [`formulation_concept`]: attributed normalizer migrations and founder-stable,
//!   append-only recipe lineage (§30.8; BD-552.02/.03), without property or evidence transfer.
//! - [`estimand`]: first-class [`Estimand`], [`ProtocolTransfer`], canonical [`estimand_digest`],
//!   [`comparable`], `FCHEM-ID-SOURCE-AMBIGUOUS` card selection, and `FCHEM-ID-JOINT-SUPPORT`
//!   joint-support validation (§8.1, §29.6; BD-454; ADR-073; G-ID-70).
//! - [`refusal`]: the `FCHEM-ID-*` refusals this crate raises, and the Sev-0 collision fault.
//!
//! Records are identity, never property claims. Nothing here emits a number about a material, so nothing here carries
//! an epistemic colour, and nothing mints `Verified` or `Validated` (§6.0).

#![forbid(unsafe_code)]

pub mod equivalence;
pub mod equivalence_mapping;
pub mod estimand;
pub mod formulation_concept;
pub mod material;
pub mod record;
pub mod refusal;
pub mod registry;
pub mod state;
pub mod structure;
pub mod transport;

pub use equivalence::{
    EquivalenceClass, EquivalenceClassId, EquivalenceKind, EquivalencePurpose, Normalization,
    NormalizationId, NormalizationReceipt, NormalizationReceiptId,
};
pub use equivalence_mapping::{
    EquivalenceMapping, EquivalenceMappingId, EquivalenceMappingKind, MappingVariant,
};
pub use estimand::{
    CalibrationStatus, CardSelector, CheckpointClass, Comparability, ConditionAxis, EligibleCard,
    Estimand, EstimandId, EstimandKeyId, EstimandKeyKind, EstimandKind, EstimandOrImpl,
    IncomparableReason, InterventionSpec, JointSupportQuery, MeasurementOperatorRef,
    PopulationScale, ProtocolTransfer, ProtocolTransferId, ProtocolTransferKind, QUANTITY_KINDS,
    SelectedCard, SupportRecord, TargetCondition, TransferModelRef, TransferRegistry,
    UncertaintySourceId, check_comparable_for_use, check_joint_support, comparable,
    compare_selected_cards, estimand_digest, estimand_for_seed_v1_row, estimand_of_rekey,
    parse_quantity_kind, quantity_kind_name, select_card,
};
pub use formulation_concept::{
    FormulationConcept, FormulationConceptId, FormulationConceptKind, FormulationLineage,
    FormulationReencoding, FormulationReencodingId, FormulationReencodingKind,
};
pub use material::{Chemistry, MaterialState, MaterialStateKind, XTASK_REVISION};
pub use record::chemreg::ChemregSeal;
pub use record::keys::{
    AnchorRole, AxisState, KeyEntry, KeyQuery, KeyRegistry, LEGACY_TG, LEGACY_TG_COMPILED,
    MethodFamily,
};
pub use record::rekey::{AddedAxis, PackRef, Rekey, RekeyFields, RekeyKind};
pub use record::{RecordStore, StoreSeal, UpstreamKey, UpstreamKeyKind, join_on_id};
pub use refusal::{Collision, Error, Refusal, RefusalCode, Result};
pub use registry::{
    IngredientKind, IngredientRef, LicenseTier, OpaqueGrade, ResolveStructure, SpecRevisionRef,
    Supplier,
};
pub use state::{PhaseTag, PhaseVocabulary, UNSTATED};
pub use structure::{
    FormulationId, NetworkModelId, ProcessRouteId, StructureKind, StructureRef, StructureTag,
};
pub use transport::{
    ExactGraphInvariant, GraphInvariantProof, TransportQuery, TransportReport, TransportRequest,
    check_transport,
};

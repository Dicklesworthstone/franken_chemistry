//! Parameter slots (§12.2), the rung handoff contract (§6.3, §12.3) and the slot registry (BD-048).
//!
//! A rung output exists only as a value for a slot. A slot is one named parameter of one consuming law,
//! `SlotId = "<consumer-crate>::<law>::<parameter>"`, and its [`SlotSpec`] is registered once, as data: the checked-in
//! file `crates/fchem-claim/data/slots.toml` ([`registry::REGISTRY_PATH`]), parsed by [`SlotRegistry::load_default`] at
//! start. No `SlotSpec` can be written in code: its fields are private and its only producer is the loader, so a
//! literal does not compile (E0451):
//!
//! ```compile_fail,E0451
//! use fchem_claim::slot::SlotSpec;
//! let forged = SlotSpec {
//!     slot: todo!(), consumer: todo!(), kind: todo!(), semantics: todo!(), state_sensitive: false,
//!     state_class: None, state_independence: None, mandatory_axes: Vec::new(), cheaper_nulls: Vec::new(),
//!     admissions: Vec::new(), monotone_maps: Vec::new(),
//! };
//! ```
//!
//! - [`semantics`]: `SlotId`, `SlotSemantics` and their records (BD-048.01; INV-RUNG-50 types).
//! - [`verdict`]: `AdmissionVerdict` with append-only tombstones; `Admitted` is not constructible before BD-450
//!   (BD-048.02).
//! - [`registry`]: `SlotSpec`, the consumer-law catalogue, the §8.6 state-sensitivity defaults and the
//!   order-independent registry digest (BD-048.03).
//! - [`claim`]: `SlotClaim` with its `(CandidateDesign, Option<StateCheckpointRef>)` subject, `FCHEM-ID-STATE-REQUIRED`,
//!   `FCHEM-RUNG-SLOT-SEMANTICS` and the state-bound cache key (BD-048.04).
//!
//! Nothing here mints colour: a slot value is a `ChemClaim`, whose colour comes only through its sealed
//! `EstimatedDeclaration` (CGR-03, NL-06), and no slot carries a grant (BD-450).

/// A closed vocabulary with one canonical spelling per member.
macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($(#[$vdoc])* $variant),+
        }

        impl $name {
            /// Every member, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The canonical spelling.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text),+
                }
            }

            /// The member spelled `text`, or `None`.
            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|v| v.as_str() == text)
            }
        }
    };
}

pub mod claim;
pub mod conversion_table;
pub mod conversions;
mod data;
pub mod registry;
pub mod semantics;
pub mod verdict;

#[cfg(test)]
mod properties;

pub use claim::{
    CalibrationReceipt, SlotCacheKey, SlotClaim, SlotClaimId, SlotFill, SlotSubject, SlotValue,
    claim_subject,
};
pub use conversion_table::{
    CONVERSIONS_PATH, CONVERSIONS_SCHEMA, CONVERSIONS_TEXT, ConversionDiscrepancy, ConversionLaw,
    ConversionLawId, REQUIRED_SOURCE_RESERVOIRS, SemanticsPattern, SlotConversionTable,
};
pub use conversions::{
    AdmittedDiscrepancyReceipt, AdmittedGammaProvider, AppliedConversion, BookedReaction,
    BookedTransfer, ComplexBulkResponse,
    ComplexModulus, ComplexShearToYoungInput, ComplexShearToYoungOutput, ConversionInvocation,
    DiluteDiffusionInput, DiluteDiffusionOutput, ElasticBulkClosure, ElasticShearToYoungInput,
    ElasticShearToYoungOutput, FiniteLoadingDiffusionInput, FluxFrameConversionInput,
    FluxFrameConversionOutput, GAS_CONSTANT_R_J_MOL_K, GaussianNetworkState, GelState,
    IncrementalProtocol, Mat3, MaterialClass, PlateauToEquilibriumInput,
    PlateauToEquilibriumOutput, ReservoirAmounts, SlotRefusal, SourceFluxOutput, SourceOffer,
    SourceReservoir, SpeciesAmountBalance, SpinodalRegularization, StressConversionInput,
    StressConversionOffer, StressConversionOutput, StressMeasure, StressPowerCheck,
    TangentConversionDecl, TangentConversionOutput, VolumeBasisScalarInput,
    VolumeBasisScalarOutput, VolumeDirection, VolumeQuantityKind, VolumeRatioDecl,
    admit_incremental_modulus, check_stress_power_conjugacy, convert_complex_shear_to_young,
    convert_flux_frame, convert_inventory_to_source_flux, convert_plateau_to_equilibrium,
    convert_self_to_fick_dilute, convert_self_to_fick_finite_loading,
    convert_shear_to_young_elastic, convert_stress_volume_basis, convert_volume_basis_scalar,
    push_forward_gaussian_tangent,
};
pub use registry::{
    Admission, LawEntry, LawRef, NullRef, ProviderRef, SlotRegistry, SlotSpec, StateClass,
};
pub use semantics::{
    AxisFrame, AxisId, Band, ConcentrationBasis, Contribution, DeformationMode, DiffusionKind,
    DiffusionSpec, FluxFrame, FractionInterval, FrameAxis, Label, MaterialSymmetry, Measure,
    MechanicalMeasure, Positive, Prestate, ResponseLimit, SlotId, SlotIdError, SlotSemantics,
    SourceSpec, TensorOrder, TensorSpec, VolumeBasis,
};
pub use verdict::{
    AdmissionVerdict, EvidenceReading, HistoryError, OperationGrant, VerdictClass, VerdictHistory,
};

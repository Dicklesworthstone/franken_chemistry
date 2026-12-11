//! Polymer specifications: `PolymerSpec`, the MWD artefact with its basis, architecture, network-model records and
//! the BigSMILES subset (plan §13.4, §30.2; ADR-016.1; D-009; BD-037, BD-038).
//!
//! A [`PolymerSpec`] holds repeat units (molgraphs with typed `*` attachment sites), an [`Architecture`], its
//! [`EndGroups`], a validated [`Mwd`] and declared [`Microstructure`]; its [`PolymerSpecId`] (kind `polymer`) hashes
//! all these fields (§30.2). Legacy v1 records explicitly mean unknown microstructure and keep their original bytes.
//! A stated microstructure uses v2; no sequence or tacticity is inferred from a repeat-unit graph. The MWD is
//! a measurement- or supplier-backed artefact: Mn and Mw are exact rationals or intervals taken from it, never
//! integers and never derived from a name, and no API infers a distribution from moments (INV-ID-91, CG0-12).
//! [`NetworkModelRecord`] is an output record only; there are no network maths here (ADR-016.3).
//!
//! SR0 infers no property (INV-RUNG-07): identity is not a property claim and carries no colour. Nothing here mints
//! `Verified` or `Validated`. Every refusal is a typed `FCHEM-IO-*` code from §29.6 with ranked repairs.

#![forbid(unsafe_code)]

pub mod ambiguity;
mod architecture;
mod bigsmiles;
mod microstructure;
mod mwd;
mod network;
mod polymer;
mod record;
mod refusal;
mod spec;

pub use ambiguity::{
    AmbiguityArchitecture, ExactMomentBounds, FiniteMwdSupport, MomentConstraint,
    MwdAmbiguityId, MwdAmbiguityKind, MwdAmbiguitySet, MwdMoment, PopulationExclusion,
    PopulationPoint,
};
pub use architecture::{Architecture, FunctionalityDistribution, StarArms};
pub use bigsmiles::{BigSmiles, Terminal, parse_bigsmiles};
pub use microstructure::{
    BranchLengthDistribution, BranchLengths, DyadFractions, Microstructure, SequenceArchitecture,
    TacticityCorrelations, TriadFractions,
};
pub use mwd::{
    CalibrationBasis, Dispersity, GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, Value,
};
pub use network::{EnsembleReceipt, NetworkKind, NetworkModelId, NetworkModelRecord, SupportRef};
pub use polymer::{PolymerKind, PolymerSpecContent, PolymerSpecId};
pub use record::MwdRecord;
pub use refusal::{Code, FCHEM_IO_BIGSMILES_DESC, FCHEM_IO_MWD_INVALID, Refusal, SpecError};
pub use spec::{EndGroup, EndGroups, PolymerSpec, RepeatUnit, SiteType};

#![forbid(unsafe_code)]

//! Ideal A–B step-growth network statistics under declared functionality and conversion.
//!
//! These are conditional model estimates with no admission grants. Group counts
//! determine the branching statistics. Gram masses determine species sol shares.

// The command modules and the files they share in `annex/support/` name this crate from outside.
extern crate self as fchem_rung_network;

pub mod ambiguity;
pub mod bound;
pub mod cli;
pub mod deformation;
pub mod entanglement;
pub mod equilibrium;
pub mod gel;
pub mod input;
pub mod krawczyk;
pub mod plateau;
pub mod range;
pub mod recursion;
pub mod scission;
pub mod tg;

pub use ambiguity::{AmbiguityGelPoint, GelSetVerdict, GelThresholdRange, gel_point_over_sets};
pub use entanglement::{
    EntangledPlateauResponse, EntanglementModel, EntanglementReference, LangleyLinearPrecursors,
};
pub use gel::{GelPoint, gel_point, rational_enclosure};
pub use input::{FunctionalityDistribution, NetworkInput, NetworkSpecies};
pub use scission::{RandomBondScission, ReverseGelPoint, ScissionSolution, solve_scission};
pub use tg::{DiBenedettoModel, DiBenedettoValidity, TgParameter, TgPrediction};

pub use krawczyk::{
    BOUND_UNPROVEN_CODE, KrawczykCertificate, KrawczykRefusal, MacoskoMillerSystem,
    PolynomialIdentityWitness, RewriteWitnessError, RootCertification, krawczyk_step,
    verify_survival_identity_q,
};
pub use recursion::{
    GroupSide, NetworkPoint, NetworkRegime, NetworkSolution, RootReceipt, SpeciesSol, solve,
    solve_at,
};

use fchem_elements::{Refusal, RefusalCode};

pub(crate) fn domain(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, repair)
}

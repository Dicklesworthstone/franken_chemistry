//! `fchem-admit`: the only FrankenChemistry `AdmissionVerifier` (plan §7.1; ADR-004 as amended; INV-CLM-02).
//!
//! - K-VER mints `Verified{lo,hi}` for a model-free definitional claim only from an enclosure this crate recomputes
//!   from the definition's identity and the pinned input ([`enclosure`]); never from a model output or a measurement.
//! - K-OBS and K-PROMO deny every request at M0 with a typed code (OPEN-CLM-01 default; [`verifier::evidence`]).
//! - Every admission binds a canonical claim digest and is re-resolved at every use ([`admit`], §7.3); receipts are
//!   in-memory recomputation receipts (OPEN-CLM-03 default).
//!
//! Admission never changes a claim: `ChemClaim` carries no authority field, and composition folds declared
//! `Estimated` colours only, so an admitted claim composes exactly as an unadmitted one and a handle never transfers
//! to a composite.

#![forbid(unsafe_code)]

pub mod admit;
pub mod enclosure;
pub mod policy;
pub mod refusal;
pub mod verifier;

/// The tangent-plane witness check (`FW-72.05`) lives in the `verifier` family of this crate's charter.
pub use verifier::phase_tpd;

// The integration tests' support module, shared with the crate's own unit tests (it names this crate by path).
#[cfg(test)]
extern crate self as fchem_admit;
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod test_support;

pub use admit::{
    AdmissionReceiptId, AdmissionRecord, ClaimAdmissionHandle, ClaimDigest, DigestField, Query,
};
pub use enclosure::{Definition, Family, PuQuantity};
/// Re-exported so a consumer that may not depend on `fchem-elements` directly (such as the `fchem-vv` journey target)
/// can invoke `Definition::MolarMass` without widening its normal dependency set.
pub use fchem_elements::molar_mass::MolarMassUnit;
pub use policy::{DecisionKind, POLICY_ID, PolicyFingerprint};
pub use refusal::{NoAdmissionCause, Refusal, RefusalCode, Result};
pub use verifier::evidence::EvidenceRequest;
pub use verifier::{Admission, Admitter, KVerRequest, KverValue};

//! Claim-bound admission (§7.3; OPEN-CLM-03 default): the in-memory recomputation receipt, the scope it authorizes,
//! and the private `ClaimAdmissionHandle`.
//!
//! Upstream `AdmittedColor` is `Clone`, exposes its receipt, and `AdmissionVerifier::verify` sees only a colour and a
//! receipt, so a genuine admission for claim A could be attached to claim B (§7.3 FACT). Here an admission is a
//! receipt that binds the decision kind, the declared colour payload, the policy fingerprint and the canonical
//! [`ClaimDigest`]; the handle names that receipt and digest and carries no colour. Every use re-resolves the receipt
//! and recomputes the digest ([`crate::Admitter::resolve`]). The handle's fields are private, so only this crate
//! issues one (INV-CLM-02); outside code cannot build one around the verifier (E0451):
//!
//! ```compile_fail,E0451
//! use fchem_admit::admit::ClaimAdmissionHandle;
//! fn forge(other: ClaimAdmissionHandle) -> ClaimAdmissionHandle {
//!     ClaimAdmissionHandle { receipt: other.receipt(), claim: *other.claim(), scope: other.scope().clone() }
//! }
//! ```

pub mod checks;
pub mod digest;
pub mod render;

pub use digest::{ClaimDigest, DigestField};

use crate::enclosure::Proposition;
use crate::policy::{DecisionKind, PolicyFingerprint};
use fchem_elements::codec::{Id, IdKind};
use fs_evidence::Color;
use std::collections::BTreeMap;

#[doc(hidden)]
#[derive(Debug)]
pub enum AdmissionReceiptKind {}

impl IdKind for AdmissionReceiptKind {
    const KIND: &'static str = "admission-receipt";
}

/// `fchem:admission-receipt:<hex64>`; also the upstream `AdmissionReceipt` node hash.
pub type AdmissionReceiptId = Id<AdmissionReceiptKind>;

/// What an admission authorizes: its decision kind and the context every consuming query must state exactly (the
/// proposition's definition, table version and predicate; §7.1 conditional propositions).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedScope {
    kind: DecisionKind,
    requires: BTreeMap<String, String>,
}

impl AdmittedScope {
    pub(crate) fn new(kind: DecisionKind, requires: BTreeMap<String, String>) -> Self {
        Self { kind, requires }
    }

    pub fn kind(&self) -> DecisionKind {
        self.kind
    }

    /// The context keys and values a query must state.
    pub fn requires(&self) -> &BTreeMap<String, String> {
        &self.requires
    }

    /// Whether `query` states every required key with exactly the required value (a missing key fails, as a query
    /// omitting a declared axis fails containment).
    pub fn admits(&self, query: &Query) -> bool {
        self.requires
            .iter()
            .all(|(k, v)| query.context.get(k) == Some(v))
    }
}

/// A consuming query's context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    context: BTreeMap<String, String>,
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    /// State one context value.
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.context.insert(key.to_owned(), value.to_owned());
        self
    }

    /// A query stating exactly the context `scope` requires.
    pub fn matching(scope: &AdmittedScope) -> Self {
        Self {
            context: scope.requires.clone(),
        }
    }

    pub fn context(&self) -> &BTreeMap<String, String> {
        &self.context
    }
}

/// The private claim-bound handle (§6.3, §7.3). It admits nothing by itself: [`crate::Admitter::resolve`] re-resolves
/// its receipt, recomputes the claim digest and checks scope at every use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimAdmissionHandle {
    receipt: AdmissionReceiptId,
    claim: ClaimDigest,
    scope: AdmittedScope,
}

impl ClaimAdmissionHandle {
    pub(crate) fn issue(
        receipt: AdmissionReceiptId,
        claim: ClaimDigest,
        scope: AdmittedScope,
    ) -> Self {
        Self {
            receipt,
            claim,
            scope,
        }
    }

    pub fn receipt(&self) -> AdmissionReceiptId {
        self.receipt
    }

    /// The digest of the claim this handle was issued for.
    pub fn claim(&self) -> &ClaimDigest {
        &self.claim
    }

    pub fn scope(&self) -> &AdmittedScope {
        &self.scope
    }

    /// The wire frame: receipt id, bound digest and kind, never a colour (INV-CLM-11). Reading it back goes through
    /// [`crate::Admitter::reimport`], which trusts nothing in it.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"kind\":\"{}\",\"receipt\":\"{}\",\"claim\":\"{}\"}}",
            self.scope.kind.as_str(),
            self.receipt.display(),
            self.claim.hex()
        )
    }
}

/// An in-memory recomputation receipt (OPEN-CLM-03 default). Read-only outside this crate.
#[derive(Clone, Debug, PartialEq)]
pub struct AdmissionRecord {
    pub(crate) id: AdmissionReceiptId,
    pub(crate) colour: Color,
    pub(crate) policy: PolicyFingerprint,
    pub(crate) claim: ClaimDigest,
    pub(crate) scope: AdmittedScope,
    pub(crate) proposition: Proposition,
    pub(crate) independent_checks: Vec<checks::CheckFingerprint>,
    pub(crate) sequence: u64,
    pub(crate) active: bool,
}

impl AdmissionRecord {
    pub fn id(&self) -> AdmissionReceiptId {
        self.id
    }

    pub fn kind(&self) -> DecisionKind {
        self.scope.kind
    }

    /// The declared colour payload the receipt admitted.
    pub fn colour(&self) -> &Color {
        &self.colour
    }

    pub fn policy(&self) -> PolicyFingerprint {
        self.policy
    }

    pub fn claim(&self) -> &ClaimDigest {
        &self.claim
    }

    pub fn scope(&self) -> &AdmittedScope {
        &self.scope
    }

    /// The conditional proposition: table version, predicate and input claims (§7.1; D12).
    pub fn proposition(&self) -> &Proposition {
        &self.proposition
    }

    /// All attempted checks, including disagreements and unavailable comparisons.
    pub fn independent_checks(&self) -> &[checks::CheckFingerprint] {
        &self.independent_checks
    }

    /// Maximum number of passing computations with disjoint code and table transcriptions.
    pub fn effective_passes(&self) -> usize {
        checks::effective_passes(self.independent_checks())
    }

    /// The store's issue order; every admission, including a re-admission, gets a new receipt.
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

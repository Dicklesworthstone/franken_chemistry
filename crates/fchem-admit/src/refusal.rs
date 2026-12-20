//! Typed refusals raised by `fchem-admit` (plan §7.2, §7.6; §29.6 CLM authority and use rows, and
//! `FCHEM-ID-POOLED-METHOD`). `fchem-claim`'s codes (`FCHEM-CLM-RAW-COLOR` among them) are reused, never re-minted,
//! and a K-VER definition that cannot be recomputed keeps the recomputing crate's own `FCHEM-ID-*`/`FCHEM-NUM-*` code.

use crate::admit::DigestField;
use std::fmt;

/// Why a handle does not admit its claim: `FCHEM-CLM-NO-ADMISSION` names the cause (§7.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoAdmissionCause {
    /// The handle names no receipt this verifier issued, or does not match the receipt it names (a deserialized,
    /// forged or foreign handle; L7).
    UnknownReceipt,
    /// The receipt was revoked (L12).
    Revoked,
    /// The claim is not the one the receipt binds; the field is the first covered field whose digest differs (L12).
    ClaimChanged(DigestField),
    /// The query lies outside the admitted scope (exact categorical joins on the admitted context).
    OutOfScope,
    /// Authority read back from bytes (JSON, a pack or a worker reply): never trusted, always re-admitted (L7).
    Deserialized,
}

impl NoAdmissionCause {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnknownReceipt => "unknown-receipt",
            Self::Revoked => "revoked",
            Self::ClaimChanged(field) => field.as_str(),
            Self::OutOfScope => "out-of-scope",
            Self::Deserialized => "deserialized",
        }
    }
}

/// The codes this crate raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// `FCHEM-CLM-NO-ADMISSION`, with its cause.
    NoAdmission(NoAdmissionCause),
    /// `FCHEM-CLM-VERIFIER-DENY`: the verifier denies (K-VER mismatch, a model or measured value offered to K-VER,
    /// K-OBS and K-PROMO deny-all).
    VerifierDeny,
    /// `FCHEM-CLM-POLICY-MISMATCH` (A10).
    PolicyMismatch,
    /// `FCHEM-CLM-SEAL-AFTER-ACQUISITION` (A1).
    SealAfterAcquisition,
    /// `FCHEM-CLM-NONCE-PRESEAL` (A2).
    NoncePreseal,
    /// `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` (A3).
    NoAcquisitionCommitment,
    /// `FCHEM-CLM-VVREG-CAP` (A4).
    VvregCap,
    /// `FCHEM-CLM-SYNTHETIC-PROVENANCE` (A8).
    SyntheticProvenance,
    /// `FCHEM-CLM-RUN-DERIVED-ANCHOR` (INV-CLM-13).
    RunDerivedAnchor,
    /// `FCHEM-CLM-MISSING-ANCHOR` (INV-CLM-13).
    MissingAnchor,
    /// `FCHEM-ID-POOLED-METHOD` (INV-ID-04, -06).
    PooledMethod,
    /// `FCHEM-CLM-BOUND-UNPROVEN` (§45.5 rule 5; §29.6 CLM authority row, raised by `fchem-vv` with `fchem-admit`):
    /// K-VER's minting step refuses a recomputation whose bound provenance is not `Proof`, `ExhaustiveDomain` or
    /// `VerifiedInterval` over its declared domain. The rule and the spelling are `fchem-elements`'
    /// (`codec::bound::require_sound_bound`), reused here, never re-minted.
    BoundUnproven,
    /// `FCHEM-GYM-WITNESS-SCOPE` (§29.6 GYM row): feasibility/impossibility certificate verifier
    /// called outside the declared linear recipe family or with mismatched dimensions/scope.
    WitnessScope,
    /// A code owned by `fchem-claim`.
    Claim(fchem_claim::RefusalCode),
    /// The recomputing crate's code for a K-VER definition that cannot be recomputed.
    Input(fchem_elements::RefusalCode),
}

impl RefusalCode {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoAdmission(_) => "FCHEM-CLM-NO-ADMISSION",
            Self::VerifierDeny => "FCHEM-CLM-VERIFIER-DENY",
            Self::PolicyMismatch => "FCHEM-CLM-POLICY-MISMATCH",
            Self::SealAfterAcquisition => "FCHEM-CLM-SEAL-AFTER-ACQUISITION",
            Self::NoncePreseal => "FCHEM-CLM-NONCE-PRESEAL",
            Self::NoAcquisitionCommitment => "FCHEM-CLM-NO-ACQUISITION-COMMITMENT",
            Self::VvregCap => "FCHEM-CLM-VVREG-CAP",
            Self::SyntheticProvenance => "FCHEM-CLM-SYNTHETIC-PROVENANCE",
            Self::RunDerivedAnchor => "FCHEM-CLM-RUN-DERIVED-ANCHOR",
            Self::MissingAnchor => "FCHEM-CLM-MISSING-ANCHOR",
            Self::PooledMethod => "FCHEM-ID-POOLED-METHOD",
            Self::BoundUnproven => fchem_elements::RefusalCode::BoundUnproven.as_str(),
            Self::WitnessScope => "FCHEM-GYM-WITNESS-SCOPE",
            Self::Claim(code) => code.as_str(),
            Self::Input(code) => code.as_str(),
        }
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: nothing is admitted with it and no input is repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: RefusalCode,
    pub reason: String,
    /// Ranked repairs; the first is the recommended one.
    pub next_actions: Vec<String>,
}

impl Refusal {
    pub(crate) fn new(
        code: RefusalCode,
        reason: impl Into<String>,
        fix: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            next_actions: vec![fix.into()],
        }
    }

    pub(crate) fn deny(reason: impl Into<String>, fix: impl Into<String>) -> Self {
        Self::new(RefusalCode::VerifierDeny, reason, fix)
    }

    pub(crate) fn no_admission(cause: NoAdmissionCause, reason: impl Into<String>) -> Self {
        Self::new(
            RefusalCode::NoAdmission(cause),
            reason,
            "Re-admit this exact claim through fchem-admit; a handle authorizes only the claim, scope and receipt it \
             was issued for.",
        )
    }

    pub(crate) fn raw_color(variant: &str, at: &str) -> Self {
        Self::new(
            RefusalCode::Claim(fchem_claim::RefusalCode::RawColor),
            format!(
                "a caller-supplied `{variant}` colour reached {at}; only fchem-admit mints a positive colour, from its \
                 own decision, and K-OBS and K-PROMO are deny-all at M0 (INV-CLM-01, INV-CLM-11)"
            ),
            "Submit the claim itself (K-VER for a model-free definitional enclosure); never present a colour as \
             authority.",
        )
    }
}

impl Refusal {
    /// K-VER's minting step refused by §45.5 rule 5: `fchem-elements`' reason and repair, under this crate's
    /// `BoundUnproven` code.
    pub(crate) fn bound_unproven(refusal: fchem_elements::Refusal) -> Self {
        Self {
            code: RefusalCode::BoundUnproven,
            reason: format!(
                "K-VER does not mint Verified without a sound bound (§45.5 rule 5): {}",
                refusal.reason
            ),
            next_actions: refusal.next_actions,
        }
    }
}

impl From<fchem_elements::Refusal> for Refusal {
    fn from(refusal: fchem_elements::Refusal) -> Self {
        Self {
            code: RefusalCode::Input(refusal.code),
            reason: format!("K-VER cannot recompute the definition: {}", refusal.reason),
            next_actions: refusal.next_actions,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

impl std::error::Error for Refusal {}

pub type Result<T> = std::result::Result<T, Refusal>;

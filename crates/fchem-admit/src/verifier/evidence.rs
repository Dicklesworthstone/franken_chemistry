//! K-OBS and K-PROMO at M0: deny-all (§7.1; OPEN-CLM-01 default). A request is checked against the P-FCHEM-ADMIT-1
//! clauses in a fixed order so a forgery refuses with its own code (§7.5 L2-L7, INV-CLM-13); a request that passes
//! every check still refuses, because no `ReceiptStore` and no approved independent acquisition commitment exist yet.
//! Nothing here returns an admission.

use super::{Admission, Admitter, check_policy_and_proposal};
use crate::admit::AdmissionReceiptId;
use crate::policy::{DecisionKind, PolicyFingerprint};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_claim::evidence_bridge::ClaimValue;
use fchem_claim::{ChemClaim, ClaimKey, ClaimOrigin};
use fs_evidence::Color;

/// Where a provenance chain starts (A8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainRoot {
    /// An authenticated physical acquisition.
    AuthenticatedAcquisition,
    /// A run receipt: the chain starts at a computation.
    RunReceipt,
    VirtualSpecimen,
    /// A Shadow Lab world.
    ShadowWorld,
}

/// One step of a provenance chain (A8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainStep {
    Acquisition,
    InstrumentCorrection,
    ObservableExtraction,
    ConstitutiveFit,
    LatentStateInference,
    ForwardPrediction,
}

impl ChainStep {
    /// The observational steps A8 allows.
    pub const fn is_observational(self) -> bool {
        matches!(
            self,
            Self::Acquisition | Self::InstrumentCorrection | Self::ObservableExtraction
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceChain {
    pub root: ChainRoot,
    pub steps: Vec<ChainStep>,
}

/// The requester's statement of the dataset's fs-vvreg grade (A4). At M0 there is no `admit_dataset` call, so only
/// `OriginalRaw` passes A4, and the request is still denied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatasetGrade {
    OriginalRaw,
    Digitized,
    LiteratureCompilation,
    Unknown,
}

/// The prediction seal of a scored prediction: its logical time and the canonical prediction-body hash (A1, A2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PredictionSeal {
    pub sealed_at: u64,
    pub body: [u8; 32],
}

/// A specimen nonce as the raw artefact's metadata records it (A2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecimenNonce {
    pub derived_from: [u8; 32],
    pub issued_at: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitmentAuthor {
    Predictor,
    Independent,
}

/// A record stating when the scored observation was acquired (A3). No mechanism that authenticates one is approved
/// at M0 (OPEN-CLM-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcquisitionCommitment {
    pub author: CommitmentAuthor,
    pub acquired_at: u64,
}

/// What a scored observation brings: the seal, the ingest record and whatever commitment and nonce exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scoring {
    pub seal: PredictionSeal,
    pub ingested_at: u64,
    /// Ledger order of the ingest; never evidence of acquisition order (A3).
    pub ledger_seq: u64,
    /// Whether the raw payload's checksum verifies; never evidence of acquisition order (A3).
    pub raw_checksum_ok: bool,
    pub nonce: Option<SpecimenNonce>,
    pub commitment: Option<AcquisitionCommitment>,
}

/// The use the requested admission names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationUse {
    /// A physical reference value.
    Reference,
    /// An anchor for contrasts (INV-CLM-13).
    Anchor,
    /// A holdout reference (A13).
    Holdout,
    /// Scoring a sealed prediction (A1-A3).
    Scoring(Scoring),
}

/// A K-OBS or K-PROMO request: the claim (the observation, or for K-PROMO the prediction whose reference it is), the
/// use, and the reference observation's provenance.
///
/// A colour the requester proposes is a private field (INV-CLM-01: no `fchem-*` public type exposes a raw
/// `fs_evidence::Color` field); [`EvidenceRequest::new`] proposes none and [`EvidenceRequest::proposing`] attaches
/// one.
#[derive(Clone, Debug)]
pub struct EvidenceRequest<'a, T> {
    pub kind: DecisionKind,
    pub policy: PolicyFingerprint,
    /// A colour the requester proposes; a positive one refuses `FCHEM-CLM-RAW-COLOR` (L6, A-2).
    proposed: Option<&'a Color>,
    pub claim: &'a ChemClaim<T>,
    pub purpose: ObservationUse,
    pub chain: ProvenanceChain,
    pub grade: DatasetGrade,
    pub regime: String,
    pub dataset: String,
    /// Method keys of other observations pooled with this one (INV-ID-04, -06).
    pub pooled_with: Vec<ClaimKey>,
    /// A receipt the requester cites; at M0 no K-OBS or K-PROMO receipt exists, so a citation is never authority.
    pub cites: Option<AdmissionReceiptId>,
}

impl<'a, T> EvidenceRequest<'a, T> {
    /// A request that proposes no colour, with the fail-closed defaults for what it does not state: dataset grade
    /// `Unknown` (A4 refuses it until the requester states `OriginalRaw`), regime and dataset unstated (empty), no
    /// pooled method keys and no cited receipt. Set the public fields to state them.
    pub fn new(
        kind: DecisionKind,
        policy: PolicyFingerprint,
        claim: &'a ChemClaim<T>,
        purpose: ObservationUse,
        chain: ProvenanceChain,
    ) -> Self {
        Self {
            kind,
            policy,
            proposed: None,
            claim,
            purpose,
            chain,
            grade: DatasetGrade::Unknown,
            regime: String::new(),
            dataset: String::new(),
            pooled_with: Vec::new(),
            cites: None,
        }
    }

    /// The same request with a colour the requester proposes. It is never authority: a positive proposal refuses
    /// `FCHEM-CLM-RAW-COLOR` (A-2, L6).
    #[must_use]
    pub fn proposing(mut self, colour: &'a Color) -> Self {
        self.proposed = Some(colour);
        self
    }
}

fn refuse(code: RefusalCode, reason: impl Into<String>, fix: impl Into<String>) -> Refusal {
    Refusal::new(code, reason, fix)
}

impl Admitter {
    /// K-OBS or K-PROMO: always a typed refusal at M0.
    pub fn admit_evidence<T: ClaimValue>(
        &self,
        request: &EvidenceRequest<'_, T>,
    ) -> Result<Admission> {
        Err(Self::evidence_refusal(request))
    }

    fn evidence_refusal<T: ClaimValue>(request: &EvidenceRequest<'_, T>) -> Refusal {
        let kind = request.kind;
        if kind == DecisionKind::KVer {
            return Refusal::deny(
                "a K-VER request was sent to the K-OBS/K-PROMO path",
                "Send definitional claims through admit_kver with their definition.",
            );
        }
        let at = format!("a {} request", kind.as_str());
        if let Err(refusal) = check_policy_and_proposal(request.policy, request.proposed, &at) {
            return refusal;
        }
        let claim = request.claim;
        let measured = matches!(claim.origin(), ClaimOrigin::Measured { .. });
        let latent = request
            .chain
            .steps
            .contains(&ChainStep::LatentStateInference);
        if request.purpose == ObservationUse::Anchor {
            if !measured {
                return refuse(
                    RefusalCode::RunDerivedAnchor,
                    format!(
                        "a {} claim is offered as an anchor; an anchor is Measured (INV-CLM-13, L2)",
                        claim.origin().class().as_str()
                    ),
                    "Anchor on a measured observation with stated uncertainty and an A8 chain.",
                );
            }
            if latent {
                return refuse(
                    RefusalCode::MissingAnchor,
                    "the offered anchor's chain carries a latent-state-inference step (a source-reported derived \
                     quantity such as ν_e); it is not an anchor (INV-CLM-13)",
                    "Anchor on the observable the source measured, not on a quantity inferred from it.",
                );
            }
        }
        let synthetic_root = !matches!(request.chain.root, ChainRoot::AuthenticatedAcquisition);
        let model_step = request.chain.steps.iter().find(|s| !s.is_observational());
        if !measured || synthetic_root || model_step.is_some() {
            return refuse(
                RefusalCode::SyntheticProvenance,
                format!(
                    "A8: the reference is not a closed observational chain (origin {}, root {:?}, first \
                     non-observational step {:?}); synthetic traces never become physical references (L7)",
                    claim.origin().class().as_str(),
                    request.chain.root,
                    model_step
                ),
                "Reference an authenticated acquisition whose chain holds only acquisition, instrument correction \
                 and observable extraction steps.",
            );
        }
        if request.grade != DatasetGrade::OriginalRaw {
            return refuse(
                RefusalCode::VvregCap,
                format!(
                    "A4: dataset {:?} is graded {:?}; the physical cap is reached only from OriginalRaw data (L4)",
                    request.dataset, request.grade
                ),
                "Retain and grade the original raw data through fs-vvreg admit_dataset.",
            );
        }
        if let Some(other) = request.pooled_with.iter().find(|k| *k != claim.key()) {
            return refuse(
                RefusalCode::PooledMethod,
                format!(
                    "observations keyed {} and {} are pooled without a registered transfer model (L5)",
                    claim.key().as_str(),
                    other.as_str()
                ),
                "Keep method-keyed observations separate, or register a transfer model between the methods.",
            );
        }
        if let ObservationUse::Scoring(scoring) = request.purpose {
            let seal = scoring.seal;
            if let Some(c) = scoring
                .commitment
                .filter(|c| c.acquired_at < seal.sealed_at)
            {
                return refuse(
                    RefusalCode::SealAfterAcquisition,
                    format!(
                        "A1: the acquisition record ({:?}) dates acquisition at {} before the prediction seal at {} \
                         (L3)",
                        c.author, c.acquired_at, seal.sealed_at
                    ),
                    "Seal the prediction before acquisition, or score only data acquired after the seal.",
                );
            }
            if let Some(n) = scoring
                .nonce
                .filter(|n| n.derived_from != seal.body || n.issued_at < seal.sealed_at)
            {
                return refuse(
                    RefusalCode::NoncePreseal,
                    format!(
                        "A2: the specimen nonce (issued at {}) is not derived from the sealed prediction body after \
                         the seal at {} (L3)",
                        n.issued_at, seal.sealed_at
                    ),
                    "Derive specimen nonces from the canonical prediction-body hash after sealing.",
                );
            }
            return refuse(
                RefusalCode::NoAcquisitionCommitment,
                format!(
                    "A3: acquisition order rests on ledger order (seq {}, ingested at {}) and the raw checksum ({}); \
                     neither binds acquisition time, and no independent acquisition commitment mechanism is \
                     approved at M0 (OPEN-CLM-01, L3)",
                    scoring.ledger_seq,
                    scoring.ingested_at,
                    if scoring.raw_checksum_ok {
                        "valid"
                    } else {
                        "invalid"
                    }
                ),
                "Wait for an approved independent acquisition commitment (OPEN-CLM-01); keep the observation \
                 Estimated.",
            );
        }
        Refusal::deny(
            format!(
                "{} is deny-all at M0: no ReceiptStore and no approved independent acquisition commitment exist \
                 (OPEN-CLM-01){}",
                kind.as_str(),
                if kind == DecisionKind::KPromo {
                    "; K-PROMO also waits for K-OBS and G-CLM-05"
                } else {
                    ""
                }
            ),
            "Keep the claim Estimated; K-OBS opens with fchem-ledger's ReceiptStore and OPEN-CLM-01's commitment.",
        )
    }
}

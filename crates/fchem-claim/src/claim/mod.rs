//! `ChemClaim<T>` (§6.3): the upstream `Evidence<T>` envelope with its origin, form, declared status and derived
//! evidence rung, under one content identity.
//!
//! Every field is private and read through an accessor, so a claim is immutable once built and copying a field into
//! another claim moves no authority: the rung is re-derived from the new claim's own fields (§7.3; R1 review).
//! Uncertainty `sources` (`BD-452`) live on `ChemClaim`, and `GrantSet` lives in `crate::permission` (`BD-450`).
//! Fields of the §6.3 sketch owned by later beads remain absent, never stubbed: authority (`ClaimAdmissionHandle`,
//! BD-050), `proposition` and `claim_class` (§48.12), `dur` (§9), `properties` (BD-604), `blockers` and `promote`.
//! Absent authority means no positive authority; absent grants mean no grant.
//!
//! A `Computed` or `Calibrated` claim does not construct without an `EstimatedDeclaration` (E0061, the declaration
//! argument is required):
//!
//! ```compile_fail,E0061
//! use fchem_claim::claim::{ChemClaim, ClaimParts};
//! use fchem_claim::origin::ModelSource;
//! use fchem_claim::refs::{RunReceiptRef, RungId};
//! fn undeclared(parts: ClaimParts<f64>) -> ChemClaim<f64> {
//!     ChemClaim::computed(parts, ModelSource::Rung(RungId::from_full_bytes([1; 32])), RunReceiptRef::from_full_bytes([2; 32]))
//! }
//! ```
//!
//! nor with a raw colour in place of the declaration, so a caller-minted `Validated` cannot reach a constructor
//! except through `EstimatedDeclaration::new`, which refuses it (E0308, G-CLM-02):
//!
//! ```compile_fail,E0308
//! use fchem_claim::claim::{ChemClaim, ClaimParts};
//! use fchem_claim::origin::ModelSource;
//! use fchem_claim::refs::{RunReceiptRef, RungId};
//! fn raw(parts: ClaimParts<f64>) -> ChemClaim<f64> {
//!     let validated = fs_evidence::Color::Validated {
//!         regime: fs_evidence::ValidityDomain::unconstrained().with("T", 1.0, 2.0),
//!         dataset: "fchem:dataset:forged".into(),
//!     };
//!     let (by, run) = (ModelSource::Rung(RungId::from_full_bytes([1; 32])), RunReceiptRef::from_full_bytes([2; 32]));
//!     ChemClaim::computed(parts, by, run, validated)
//! }
//! ```
//!
//! and a rung cannot be set by a caller (E0616, private field):
//!
//! ```compile_fail,E0616
//! use fchem_claim::claim::{ChemClaim, EvidenceRung};
//! fn promote(mut claim: ChemClaim<f64>) { claim.rung = Some(EvidenceRung::E0); }
//! ```

pub mod compose;
mod declaration;
#[cfg(test)]
mod properties;
mod rung;

pub use crate::form::{ClaimSubject, SubjectRef};
pub use declaration::EstimatedDeclaration;
pub use rung::{EvidenceRung, MaturityLevel, QuantityKind, RungLevel};

use crate::budget::{
    BudgetUnit, SensitivityRef, SourceContribution, UncertaintyKind, UncertaintySourceId,
    claim_carries_uncertainty, validate_claim_sources,
};
use crate::codec::{self, ClaimCodec, DecodeCtx, Nested, bad_tag, tag};
use crate::evidence_bridge::{ClaimValue, decode_evidence, encode_domain, encode_evidence};
use crate::form::ClaimForm;
use crate::origin::{ClaimOrigin, IngestCapability, ModelSource, OriginClass};
use crate::permission::GrantSet;
use crate::refs::{CalibrationSplitRef, ObservationRef, RunReceiptRef};
use crate::refusal::{Refusal, Result};
use fchem_elements::codec::{Decoder, Encoder, Id, IdKind};
use fs_evidence::{Color, Evidence, NumericalKind};
use rung::RungInputs;

#[doc(hidden)]
#[derive(Debug)]
pub enum ClaimKind {}

impl IdKind for ClaimKind {
    const KIND: &'static str = "claim";
}

/// `fchem:claim:<hex64>`: the full 32-byte BLAKE3 identity of a claim's canonical encoding.
pub type ClaimId = Id<ClaimKind>;

/// A method-keyed property key (§8), e.g. `latent-heat.dsc`. Staged: `fchem-registry`'s method key and the upstream
/// `fs_matdb::PropertyKey` replace it when they are wired in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimKey(String);

impl ClaimKey {
    /// 1 to 128 bytes of `[a-z0-9._:-]`, starting with a letter; anything else does not construct.
    pub fn new(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let ok = !bytes.is_empty()
            && bytes.len() <= 128
            && bytes[0].is_ascii_lowercase()
            && bytes.iter().all(|b| {
                b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'.' | b'_' | b':' | b'-')
            });
        ok.then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The caller-supplied parts of a claim. The origin, the declaration and the rung are not among them: the origin
/// comes from the constructor used, the declaration is a separate argument, and the rung is derived.
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimParts<T> {
    pub key: ClaimKey,
    pub subject: ClaimSubject,
    /// The upstream envelope, carried unchanged (never wrapped twice).
    pub evidence: Evidence<T>,
    pub form: ClaimForm,
    pub quantity: QuantityKind,
    /// The provider capability's maturity (§6.6). No `capability-maturity.json` or `xtask check-maturity` exists
    /// yet, so this is the caller's statement; it can only move the derived rung between ER-N and ER-E0.
    pub provider_level: MaturityLevel,
}

/// A claim (§6.3).
#[derive(Clone, Debug, PartialEq)]
pub struct ChemClaim<T> {
    id: ClaimId,
    key: ClaimKey,
    subject: ClaimSubject,
    evidence: Evidence<T>,
    origin: ClaimOrigin,
    form: ClaimForm,
    declared: Option<EstimatedDeclaration>,
    quantity: QuantityKind,
    provider_level: MaturityLevel,
    rung: Option<EvidenceRung>,
    /// BD-450: the claim's grants, derived by `permission::grant()` and attached only through
    /// [`ChemClaim::with_grants`]; `None` (no grant) at construction and after decode. Not part of the canonical
    /// encoding or the id: grants are re-derived per context and re-intersected at each endpoint (§6.4).
    grants: Option<GrantSet>,
    /// BD-452: the claim's entries in the joint uncertainty source graph (§6.3, §6.7; INV-CLM-73).
    /// Encoded in the canonical bytes so `ChemClaim.sources` survives every claim round-trip.
    sources: Vec<SourceContribution>,
}

/// The colour axis of a claim with no declaration and no admitted authority: Estimated with no spread claim, the
/// weakest colour, so it can never strengthen a composite.
pub(crate) fn undeclared_colour() -> Color {
    Color::Estimated {
        estimator: "fchem:undeclared".into(),
        dispersion: f64::INFINITY,
    }
}

impl<T: ClaimValue> ChemClaim<T> {
    /// A model output, including a virtual run. The declaration is required (NL-06).
    pub fn computed(
        parts: ClaimParts<T>,
        by: ModelSource,
        run: RunReceiptRef,
        declared: EstimatedDeclaration,
    ) -> Self {
        Self::assemble(
            parts,
            ClaimOrigin::Computed { by, run },
            Some(declared),
            None,
        )
    }

    /// A model calibrated on `calibration_set`. The declaration is required (NL-06).
    pub fn calibrated(
        parts: ClaimParts<T>,
        by: ModelSource,
        run: RunReceiptRef,
        calibration_set: CalibrationSplitRef,
        declared: EstimatedDeclaration,
    ) -> Self {
        Self::assemble(
            parts,
            ClaimOrigin::Calibrated {
                by,
                run,
                calibration_set,
            },
            Some(declared),
            None,
        )
    }

    /// A model output, including a virtual run, with explicit [`SourceContribution`]s (`BD-452.01`).
    /// Rejects a claim that carries finite uncertainty with an empty `sources` list.
    pub fn computed_with_sources(
        parts: ClaimParts<T>,
        by: ModelSource,
        run: RunReceiptRef,
        declared: EstimatedDeclaration,
        sources: Vec<SourceContribution>,
    ) -> Result<Self> {
        validate_claim_sources(&parts.evidence, Some(declared.dispersion()), &sources)?;
        Ok(Self::assemble_with_sources(
            parts,
            ClaimOrigin::Computed { by, run },
            Some(declared),
            None,
            sources,
        ))
    }

    /// A calibrated model output with explicit [`SourceContribution`]s (`BD-452.01`).
    /// Rejects a claim that carries finite uncertainty with an empty `sources` list.
    pub fn calibrated_with_sources(
        parts: ClaimParts<T>,
        by: ModelSource,
        run: RunReceiptRef,
        calibration_set: CalibrationSplitRef,
        declared: EstimatedDeclaration,
        sources: Vec<SourceContribution>,
    ) -> Result<Self> {
        validate_claim_sources(&parts.evidence, Some(declared.dispersion()), &sources)?;
        Ok(Self::assemble_with_sources(
            parts,
            ClaimOrigin::Calibrated {
                by,
                run,
                calibration_set,
            },
            Some(declared),
            None,
            sources,
        ))
    }

    /// Build a claim; `rung` is `Some` only for a composite, whose rung `compose` has already bounded by its inputs.
    pub(crate) fn assemble(
        parts: ClaimParts<T>,
        origin: ClaimOrigin,
        declared: Option<EstimatedDeclaration>,
        rung: Option<EvidenceRung>,
    ) -> Self {
        let sources = default_legacy_sources(&parts.evidence, declared.as_ref());
        Self::assemble_with_sources(parts, origin, declared, rung, sources)
    }

    pub(crate) fn assemble_with_sources(
        parts: ClaimParts<T>,
        origin: ClaimOrigin,
        declared: Option<EstimatedDeclaration>,
        rung: Option<EvidenceRung>,
        sources: Vec<SourceContribution>,
    ) -> Self {
        let mut claim = Self {
            id: Id::from_full_bytes([0; 32]),
            key: parts.key,
            subject: parts.subject,
            evidence: parts.evidence,
            origin,
            form: parts.form,
            declared,
            quantity: parts.quantity,
            provider_level: parts.provider_level,
            rung: None,
            grants: None,
            sources,
        };
        claim.rung = match rung {
            Some(bounded) => Some(bounded),
            None => rung::derive(&claim.rung_inputs()),
        };
        claim.id = codec::identity(&claim);
        claim
    }

    fn rung_inputs(&self) -> RungInputs {
        RungInputs {
            numerical: self.evidence.numerical.kind,
            no_useful_bound: self.form.is_no_useful_bound(),
            in_domain: self.evidence.model.in_domain,
            declared_dispersion: self.declared.as_ref().map(EstimatedDeclaration::dispersion),
            quantity: self.quantity,
            provider_level: self.provider_level,
        }
    }

    pub fn id(&self) -> ClaimId {
        self.id
    }

    pub fn key(&self) -> &ClaimKey {
        &self.key
    }

    pub fn subject(&self) -> &ClaimSubject {
        &self.subject
    }

    pub fn evidence(&self) -> &Evidence<T> {
        &self.evidence
    }

    pub fn origin(&self) -> &ClaimOrigin {
        &self.origin
    }

    pub fn form(&self) -> &ClaimForm {
        &self.form
    }

    pub fn declared(&self) -> Option<&EstimatedDeclaration> {
        self.declared.as_ref()
    }

    pub fn quantity(&self) -> QuantityKind {
        self.quantity
    }

    pub fn provider_level(&self) -> MaturityLevel {
        self.provider_level
    }

    /// The derived evidence rung; `None` only for a definitional quantity (§6.3, §6.8 #1).
    pub fn rung(&self) -> Option<&EvidenceRung> {
        self.rung.as_ref()
    }

    /// The grants attached by [`ChemClaim::with_grants`]; `None` means no grant (BD-450).
    pub fn grants(&self) -> Option<&GrantSet> {
        self.grants.as_ref()
    }

    /// The claim's entries in the joint uncertainty source graph (§6.3, §6.7; BD-452.01).
    pub fn sources(&self) -> &[SourceContribution] {
        &self.sources
    }

    /// Replace `sources` on this claim, rejecting an empty list whenever the claim carries finite
    /// uncertainty (`BD-452.01`, `INV-CLM-73`). Recomputes the canonical claim identity and clears
    /// any previously attached `GrantSet` so grants must be re-derived for the updated claim id.
    pub fn with_sources(mut self, sources: Vec<SourceContribution>) -> Result<Self> {
        validate_claim_sources(
            &self.evidence,
            self.declared.as_ref().map(EstimatedDeclaration::dispersion),
            &sources,
        )?;
        self.sources = sources;
        self.grants = None;
        self.id = codec::identity(&self);
        Ok(self)
    }

    /// Attach the `GrantSet` `permission::grant()` (or `compose_grants`) computed for this claim. A set computed for
    /// another claim refuses `FCHEM-CLM-PERMISSION-EXCEEDED`: grants never move between claims (§7.3).
    pub fn with_grants(mut self, grants: GrantSet) -> Result<Self> {
        if grants.claim() != self.id {
            return Err(Refusal::new(
                crate::refusal::RefusalCode::PermissionExceeded,
                format!(
                    "a GrantSet computed for {} cannot attach to {} (§7.3: copying moves no authority)",
                    grants.claim().display(),
                    self.id.display()
                ),
                "Run permission::grant() for this claim.",
            ));
        }
        self.grants = Some(grants);
        Ok(self)
    }

    pub fn numerical_kind(&self) -> NumericalKind {
        self.evidence.numerical.kind
    }

    /// The claim's colour on the ordered colour axis: its declaration, or [`undeclared_colour`]. Positive authority
    /// would come from an admission handle (BD-050), which does not exist at M0.
    pub(crate) fn colour_axis(&self) -> Color {
        self.declared
            .as_ref()
            .map_or_else(undeclared_colour, EstimatedDeclaration::colour)
    }

    /// Canonical bytes (domain `org.franken-chemistry.claim.v1`); the id is BLAKE3 over the same fields.
    pub fn encode(&self) -> Vec<u8> {
        codec::encode(self)
    }

    /// Decode a claim and re-derive what bytes may not assert. A `Verified` or `Validated` declaration refuses
    /// `FCHEM-CLM-RAW-COLOR`; a `Measured` origin refuses without the ingest capability; a `Computed` or `Calibrated`
    /// record without a declaration, or a rung above its own derivation (or ER-E1/ER-V, unreachable at M0), refuses
    /// as a malformed encoding.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        codec::decode(bytes, DecodeCtx::default())
    }
}

impl IngestCapability {
    /// A measured claim: the only constructor whose origin is `Measured` (NL-01).
    pub fn measured_claim<T: ClaimValue>(
        &self,
        parts: ClaimParts<T>,
        observation: ObservationRef,
        declared: Option<EstimatedDeclaration>,
    ) -> ChemClaim<T> {
        ChemClaim::assemble(parts, self.measured(observation), declared, None)
    }

    /// A measured claim with explicit [`SourceContribution`]s (`BD-452.01`).
    /// Rejects a claim carrying finite uncertainty with empty `sources`.
    pub fn measured_claim_with_sources<T: ClaimValue>(
        &self,
        parts: ClaimParts<T>,
        observation: ObservationRef,
        declared: Option<EstimatedDeclaration>,
        sources: Vec<SourceContribution>,
    ) -> Result<ChemClaim<T>> {
        validate_claim_sources(
            &parts.evidence,
            declared.as_ref().map(EstimatedDeclaration::dispersion),
            &sources,
        )?;
        Ok(ChemClaim::assemble_with_sources(
            parts,
            self.measured(observation),
            declared,
            None,
            sources,
        ))
    }

    /// Decode a claim whose origin may be `Measured`.
    pub fn decode_claim<T: ClaimValue>(&self, bytes: &[u8]) -> Result<ChemClaim<T>> {
        codec::decode(bytes, DecodeCtx { ingest: Some(self) })
    }
}

const fn quantity_tag(q: QuantityKind) -> u8 {
    match q {
        QuantityKind::Definitional => 0,
        QuantityKind::Empirical => 1,
    }
}

impl<T: ClaimValue> ClaimCodec for ChemClaim<T> {
    const KIND: &'static str = "claim";
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        self.write_fields(encoder, self.declared.as_ref().map(codec::encode));
    }

    fn decode_fields(decoder: &mut Decoder<'_>, ctx: DecodeCtx<'_>) -> Result<Self> {
        Self::read_fields(decoder, ctx)
    }
}

impl<T: ClaimValue> ChemClaim<T> {
    /// The claim's fields with `declared` as the declaration's encoding (this crate's tests pass forged bytes here).
    fn write_fields(&self, encoder: &mut Encoder, declared: Option<Vec<u8>>) {
        encoder.str_field(self.key.as_str());
        encoder.field(&self.subject);
        encode_evidence(encoder, &self.evidence);
        codec::put(encoder, &self.origin);
        codec::put(encoder, &self.form);
        encoder.field(&declared.map(Nested));
        encoder.field(&quantity_tag(self.quantity));
        encoder.field(&(self.provider_level as u8));
        match &self.rung {
            None => encoder.field(&0u8),
            Some(EvidenceRung::N) => encoder.field(&1u8),
            Some(EvidenceRung::E0) => encoder.field(&2u8),
            Some(EvidenceRung::E1 { blind_set, score }) => {
                encoder.field(&3u8);
                encoder.field(blind_set);
                encoder.field(score);
            }
            Some(EvidenceRung::V { regime, dataset }) => {
                encoder.field(&4u8);
                encode_domain(encoder, regime);
                encoder.field(dataset);
            }
        }
        encoder.field(&self.sources);
    }

    fn read_fields(decoder: &mut Decoder<'_>, ctx: DecodeCtx<'_>) -> Result<Self> {
        let key_text: String = decoder.field()?;
        let key = ClaimKey::new(&key_text)
            .ok_or_else(|| Refusal::malformed(&format!("{key_text:?} is not a claim key")))?;
        let subject = decoder.field()?;
        let evidence = decode_evidence(decoder)?;
        let origin: ClaimOrigin = codec::get(decoder, ctx)?;
        let form: ClaimForm = codec::get(decoder, ctx)?;
        let declared = match decoder.field::<Option<Nested>>()? {
            None => None,
            Some(Nested(bytes)) => Some(codec::decode::<EstimatedDeclaration>(&bytes, ctx)?),
        };
        if declared.is_none() && origin.class() != OriginClass::Measured {
            return Err(Refusal::malformed(
                "a Computed or Calibrated record without an EstimatedDeclaration (NL-06)",
            ));
        }
        let quantity = match tag(decoder)? {
            0 => QuantityKind::Definitional,
            1 => QuantityKind::Empirical,
            other => return Err(bad_tag("quantity kind", other)),
        };
        let level = tag(decoder)?;
        let provider_level = *MaturityLevel::ALL
            .get(usize::from(level))
            .ok_or_else(|| bad_tag("maturity level", level))?;
        let encoded_rung = match tag(decoder)? {
            0 => None,
            1 => Some(EvidenceRung::N),
            2 => Some(EvidenceRung::E0),
            3 | 4 => {
                return Err(Refusal::malformed(
                    "an ER-E1 or ER-V rung read from bytes: no scoring record or admission resolves at M0, and a rung \
                     is derived, never asserted",
                ));
            }
            other => return Err(bad_tag("evidence rung", other)),
        };
        let sources: Vec<SourceContribution> = decoder.field()?;
        validate_claim_sources(
            &evidence,
            declared.as_ref().map(EstimatedDeclaration::dispersion),
            &sources,
        )?;
        let claim = Self::assemble_with_sources(
            ClaimParts {
                key,
                subject,
                evidence,
                form,
                quantity,
                provider_level,
            },
            origin,
            declared,
            None,
            sources,
        );
        let derived = claim.rung.as_ref().map(EvidenceRung::level);
        let fits = match (&encoded_rung, derived) {
            (None, None) => true,
            (Some(encoded), Some(derived)) => encoded.level() <= derived,
            _ => false,
        };
        if !fits {
            return Err(Refusal::malformed(&format!(
                "encoded rung {:?} is not at or below the rung its own fields derive ({derived:?})",
                encoded_rung.as_ref().map(EvidenceRung::level)
            )));
        }
        Ok(Self::assemble_with_sources(
            ClaimParts {
                key: claim.key,
                subject: claim.subject,
                evidence: claim.evidence,
                form: claim.form,
                quantity: claim.quantity,
                provider_level: claim.provider_level,
            },
            claim.origin,
            claim.declared,
            encoded_rung,
            claim.sources,
        ))
    }
}

fn default_legacy_sources<T>(
    evidence: &Evidence<T>,
    declared: Option<&EstimatedDeclaration>,
) -> Vec<SourceContribution> {
    let disp = declared.map(EstimatedDeclaration::dispersion);
    if !claim_carries_uncertainty(evidence, disp) {
        return Vec::new();
    }
    let raw = declared.map_or("fchem:declared-uncertainty", EstimatedDeclaration::estimator);
    let sanitized: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '-') {
                c
            } else {
                '_'
            }
        })
        .take(120)
        .collect();
    let id = UncertaintySourceId::new(&sanitized)
        .unwrap_or_else(|_| UncertaintySourceId::new("fchem:declared-uncertainty").expect("valid"));
    let kind = if evidence.numerical.kind == NumericalKind::Enclosure {
        UncertaintyKind::DeterministicEnclosure
    } else {
        UncertaintyKind::StandardUncertainty
    };
    let sensitivity = SensitivityRef::unit_scale(1.0, BudgetUnit::dimensionless())
        .expect("dimensionless identity sensitivity");
    vec![SourceContribution::new(id, sensitivity, kind)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::{FchemCode, RefusalCause};
    use crate::refs::{CandidateDesignRef, RungId, ScoreRecordRef};
    use crate::refusal::RefusalCode;
    use crate::test_support::{self, LogLine, Rng};
    use fchem_elements::Rational;
    use fs_evidence::{NoUsefulBoundCause, NumericalCertificate, ProvenanceHash, ValidityDomain};
    use std::time::Instant;

    fn subject(b: u8) -> ClaimSubject {
        ClaimSubject {
            subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes([b; 32])),
            checkpoint: None,
        }
    }

    fn est(estimator: &str, dispersion: f64) -> Color {
        Color::Estimated {
            estimator: estimator.into(),
            dispersion,
        }
    }

    fn declared(d: f64) -> EstimatedDeclaration {
        EstimatedDeclaration::new(est("fchem:gc-model", d)).unwrap()
    }

    fn parts(
        numerical: NumericalCertificate,
        quantity: QuantityKind,
        level: MaturityLevel,
    ) -> ClaimParts<f64> {
        let mut evidence = Evidence::exact(200.0, ProvenanceHash(1));
        evidence.numerical = numerical;
        ClaimParts {
            key: ClaimKey::new("latent-heat.dsc").unwrap(),
            subject: subject(1),
            evidence,
            form: ClaimForm::Absolute,
            quantity,
            provider_level: level,
        }
    }

    fn computed(parts: ClaimParts<f64>, d: f64) -> ChemClaim<f64> {
        ChemClaim::computed(
            parts,
            ModelSource::Rung(RungId::from_full_bytes([2; 32])),
            RunReceiptRef::from_full_bytes([3; 32]),
            declared(d),
        )
    }

    fn estimate() -> NumericalCertificate {
        NumericalCertificate::estimate(190.0, 210.0)
    }

    /// Green proves: the id displays as `fchem:claim:<64 hex>`, equal claims share it, and any field change moves it.
    /// Green does NOT prove ids are collision-free beyond BLAKE3's own guarantee.
    #[test]
    fn claim_id_is_fchem_claim_hex64_and_equal_claims_share_it() {
        let a = computed(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L2),
            0.05,
        );
        let b = computed(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L2),
            0.05,
        );
        let text = a.id().display();
        let hex = text.strip_prefix("fchem:claim:").expect("claim id prefix");
        assert_eq!(hex.len(), 64);
        assert!(
            hex.bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
        assert_eq!(a.id(), b.id());
        let c = computed(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L2),
            0.06,
        );
        assert_ne!(a.id(), c.id());
        // The id is BLAKE3 over the canonical fields under the claim domain, exactly as `Id::of` hashes.
        let bytes = a.encode();
        let back = ChemClaim::<f64>::decode(&bytes).unwrap();
        assert_eq!(back.id(), a.id());
    }

    /// Green proves: the three M0 outcomes of the private derived rung (None, ER-N, ER-E0) on constructed claims, and
    /// that copying an E0 claim's fields into a claim with weaker facts re-derives ER-N. Green does NOT prove ER-E1
    /// or ER-V derivations (M2 and M4).
    #[test]
    fn rung_is_derived_none_n_e0_and_copying_fields_moves_no_authority() {
        let mut lines = Vec::new();
        let definitional = computed(
            parts(
                NumericalCertificate::enclosure(199.0, 201.0),
                QuantityKind::Definitional,
                MaturityLevel::L1,
            ),
            0.0,
        );
        let e0 = computed(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L2),
            0.05,
        );
        let mut gr0_parts = parts(estimate(), QuantityKind::Empirical, MaturityLevel::L3);
        gr0_parts.evidence.model.in_domain = false;
        let gr0 = computed(gr0_parts, 0.05);
        let cases = [
            ("definitional", &definitional, None),
            ("e0", &e0, Some(EvidenceRung::E0)),
            ("gr0", &gr0, Some(EvidenceRung::N)),
        ];
        for (name, claim, expected) in cases {
            let started = Instant::now();
            assert_eq!(claim.rung(), expected.as_ref(), "{name}");
            lines.push(
                LogLine {
                    bead: "BD-047.04",
                    journey: None,
                    stage: &format!("claim/rung-{name}"),
                    inputs: test_support::inputs_of(&claim.id().display()),
                    outcome: test_support::json_str(rung_label(claim.rung())),
                    refusal: None,
                    colour: Some("Estimated"),
                    started,
                }
                .render(),
            );
        }
        // Copying the E0 claim's evidence, form and key into an L1 provider's claim re-derives: no authority moves.
        let copied = ChemClaim::computed(
            ClaimParts {
                provider_level: MaturityLevel::L1,
                key: e0.key().clone(),
                subject: *e0.subject(),
                evidence: e0.evidence().clone(),
                form: e0.form().clone(),
                quantity: e0.quantity(),
            },
            ModelSource::Rung(RungId::from_full_bytes([2; 32])),
            RunReceiptRef::from_full_bytes([3; 32]),
            e0.declared().cloned().unwrap(),
        );
        assert_eq!(copied.rung(), Some(&EvidenceRung::N));
        // A Measured claim without a declaration has no stated spread: ER-N.
        let capability = IngestCapability::issue_for_crate_tests();
        let measured = capability.measured_claim(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L5),
            ObservationRef::from_full_bytes([4; 32]),
            None,
        );
        assert_eq!(measured.rung(), Some(&EvidenceRung::N));
        test_support::emit("bd-047-04-rung.jsonl", &lines);
    }

    fn rung_label(rung: Option<&EvidenceRung>) -> &'static str {
        rung.map_or("none", |r| r.level().as_str())
    }

    /// Re-encode `claim` with `declared` as the declaration's bytes and `rung` as its stored rung.
    fn forge<T: ClaimValue>(
        claim: &ChemClaim<T>,
        declared: Option<Vec<u8>>,
        rung: Option<EvidenceRung>,
    ) -> Vec<u8> {
        let mut forged = claim.clone();
        forged.rung = rung;
        let mut encoder = Encoder::new();
        encoder.str_field(&codec::domain_tag::<ChemClaim<T>>());
        forged.write_fields(&mut encoder, declared);
        encoder.finish()
    }

    /// A declaration's bytes naming `colour`: for a positive colour, fs-evidence's own variant byte (byte 1 of
    /// `Color::canonical_bytes`; byte 0 is the algebra version) and payload; for `Estimated`, the crate's encoding.
    fn raw_declaration(colour: &Color) -> Vec<u8> {
        let mut encoder = Encoder::new();
        encoder.str_field(&codec::domain_tag::<EstimatedDeclaration>());
        match colour {
            Color::Estimated {
                estimator,
                dispersion,
            } => {
                encoder.field(&2u8);
                encoder.str_field(estimator);
                encoder.field(&crate::codec::Bits(*dispersion));
            }
            positive => {
                let bytes = positive.canonical_bytes();
                // The variant byte: Verified 0, Validated 1 (fs-evidence `color.rs`).
                assert_eq!(
                    bytes[1],
                    u8::from(matches!(positive, Color::Validated { .. }))
                );
                encoder.field(&bytes[1]);
                encoder.field(&Nested(bytes[2..].to_vec()));
            }
        }
        encoder.finish()
    }

    /// Planted decode inputs. Green proves: claim bytes with no declaration on a Computed record, with a stored rung
    /// above the derivation, with ER-E1 or ER-V, or with a Verified/Validated declaration all refuse; the unforged
    /// bytes decode. Green does NOT prove every malformed byte string refuses (the codec's identity check covers the
    /// rest).
    #[test]
    fn decode_refuses_undeclared_records_asserted_rungs_and_raw_colours() {
        let claim = computed(
            parts(estimate(), QuantityKind::Empirical, MaturityLevel::L1),
            0.05,
        );
        assert_eq!(claim.rung(), Some(&EvidenceRung::N));
        let honest = forge(
            &claim,
            claim.declared().map(EstimatedDeclaration::encode),
            Some(EvidenceRung::N),
        );
        assert_eq!(honest, claim.encode());
        assert_eq!(ChemClaim::<f64>::decode(&honest).unwrap(), claim);
        let regime = ValidityDomain::unconstrained().with("T", 250.0, 350.0);
        let planted = [
            (
                "no declaration",
                forge(&claim, None, Some(EvidenceRung::N)),
                RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
            ),
            (
                "E0 above derived N",
                forge(
                    &claim,
                    claim.declared().map(EstimatedDeclaration::encode),
                    Some(EvidenceRung::E0),
                ),
                RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
            ),
            (
                "E1 asserted",
                forge(
                    &claim,
                    claim.declared().map(EstimatedDeclaration::encode),
                    Some(EvidenceRung::E1 {
                        blind_set: CalibrationSplitRef::from_full_bytes([5; 32]),
                        score: ScoreRecordRef::from_full_bytes([6; 32]),
                    }),
                ),
                RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
            ),
            (
                "V asserted",
                forge(
                    &claim,
                    claim.declared().map(EstimatedDeclaration::encode),
                    Some(EvidenceRung::V {
                        regime: regime.clone(),
                        dataset: crate::refs::DatasetRef::from_full_bytes([7; 32]),
                    }),
                ),
                RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
            ),
            (
                "Verified declaration",
                forge(
                    &claim,
                    Some(raw_declaration(&Color::Verified { lo: 1.0, hi: 2.0 })),
                    Some(EvidenceRung::N),
                ),
                RefusalCode::RawColor,
            ),
            (
                "Validated declaration",
                forge(
                    &claim,
                    Some(raw_declaration(&Color::Validated {
                        regime,
                        dataset: "fchem:dataset:dsc-01".into(),
                    })),
                    Some(EvidenceRung::N),
                ),
                RefusalCode::RawColor,
            ),
        ];
        for (name, bytes, code) in planted {
            let refusal = ChemClaim::<f64>::decode(&bytes).unwrap_err();
            assert_eq!(refusal.code, code, "{name}: {refusal}");
        }
        // The raw-declaration forge is faithful: with an Estimated colour it reproduces the honest bytes.
        assert_eq!(
            raw_declaration(&est("fchem:gc-model", 0.05)),
            declared(0.05).encode()
        );
    }

    /// G-CLM-02 at the two boundaries only the ingest capability reaches (`measured_claim`, `decode_claim`), every
    /// colour variant, 128 seeded payloads per pair. Green proves: Verified and Validated refuse
    /// `FCHEM-CLM-RAW-COLOR` (at `EstimatedDeclaration::new` for `measured_claim`, the only door to its declaration;
    /// at the nested declaration for `decode_claim`) and Estimated crosses unchanged. Green does NOT prove the
    /// CGR-03 source lint (`xtask check-color`, BD-023, unbuilt).
    #[test]
    fn g_clm_02_capability_boundaries_refuse_raw_colour() {
        let master = test_support::master_seed(0x0047_0006_0000_0002);
        let capability = IngestCapability::issue_for_crate_tests();
        let mut lines = Vec::new();
        for boundary in [
            "IngestCapability::measured_claim",
            "IngestCapability::measured_claim_with_sources",
            "IngestCapability::decode_claim",
        ] {
            for variant in ["Verified", "Validated", "Estimated"] {
                let started = Instant::now();
                for i in 0..128u64 {
                    let seed = test_support::case_seed(master, i);
                    let mut rng = Rng::new(seed);
                    let colour = match variant {
                        "Verified" => Color::Verified {
                            lo: rng.below(50) as f64,
                            hi: 60.0 + rng.below(50) as f64,
                        },
                        "Validated" => Color::Validated {
                            regime: ValidityDomain::unconstrained().with(
                                "T",
                                rng.below(100) as f64,
                                200.0,
                            ),
                            dataset: format!("fchem:dataset:ds-{}", rng.below(8)),
                        },
                        _ => est(
                            &format!("fchem:est-{}", rng.below(16)),
                            (1 + rng.below(100)) as f64 / 100.0,
                        ),
                    };
                    let mut p = parts(
                        estimate(),
                        QuantityKind::Empirical,
                        MaturityLevel::ALL[rng.index(5)],
                    );
                    p.evidence.value = rng.below(1000) as f64;
                    let observation = ObservationRef::from_full_bytes(rng.bytes32());
                    let crossed: Result<Color> = match boundary {
                        "IngestCapability::measured_claim" => {
                            EstimatedDeclaration::new(colour.clone()).map(|d| {
                                capability
                                    .measured_claim(p, observation, Some(d))
                                    .colour_axis()
                            })
                        }
                        "IngestCapability::measured_claim_with_sources" => {
                            let src = vec![SourceContribution::new(
                                UncertaintySourceId::new("g-clm-02:meas").expect("id"),
                                SensitivityRef::unit_scale(
                                    1.0,
                                    BudgetUnit::parse("K").expect("K"),
                                )
                                .expect("sens"),
                                UncertaintyKind::StandardUncertainty,
                            )];
                            EstimatedDeclaration::new(colour.clone()).and_then(|d| {
                                capability
                                    .measured_claim_with_sources(p, observation, Some(d), src)
                                    .map(|c| c.colour_axis())
                            })
                        }
                        _ => {
                            let base =
                                capability.measured_claim(p, observation, Some(declared(0.01)));
                            let bytes =
                                forge(&base, Some(raw_declaration(&colour)), base.rung().cloned());
                            capability
                                .decode_claim::<f64>(&bytes)
                                .map(|c| c.colour_axis())
                        }
                    };
                    match (variant, crossed) {
                        ("Estimated", Ok(c)) => assert_eq!(
                            c, colour,
                            "seed {seed}: {boundary} altered an Estimated colour"
                        ),
                        ("Estimated", Err(e)) => {
                            panic!("seed {seed}: {boundary} refused an Estimated colour: {e}")
                        }
                        (_, Ok(c)) => {
                            panic!("seed {seed}: {boundary} let a {variant} colour cross as {c:?}")
                        }
                        (_, Err(e)) => assert_eq!(
                            e.code,
                            RefusalCode::RawColor,
                            "seed {seed}: {boundary}, {variant}: {e}"
                        ),
                    }
                }
                lines.push(
                    LogLine {
                        bead: "BD-047.06",
                        journey: None,
                        stage: &format!("g-clm-02/{boundary}"),
                        inputs: test_support::inputs_of(&format!(
                            "seed={master};payloads=128;colour={variant}"
                        )),
                        outcome: format!(
                            "{{\"payloads\":128,\"crossed\":{}}}",
                            variant == "Estimated"
                        ),
                        refusal: (variant != "Estimated").then_some("FCHEM-CLM-RAW-COLOR"),
                        colour: Some(variant),
                        started,
                    }
                    .render(),
                );
            }
        }
        test_support::emit("bd-047-06-capability-boundaries.jsonl", &lines);
    }

    fn random_claim(rng: &mut Rng, capability: &IngestCapability) -> ChemClaim<f64> {
        let kinds = [
            NumericalCertificate::exact(5.0),
            NumericalCertificate::enclosure(4.0, 6.0),
            NumericalCertificate::estimate(4.0, 6.0),
            NumericalCertificate::no_claim(),
        ];
        let mut evidence = Evidence::exact(
            rng.below(10_000) as f64 / 7.0,
            ProvenanceHash(rng.next_u64()),
        );
        evidence.numerical = rng.pick(&kinds);
        evidence.model.in_domain = rng.chance(85);
        if rng.chance(30) {
            evidence.model.validity =
                ValidityDomain::unconstrained().with("T", rng.below(300) as f64, 400.0);
        }
        let form = match rng.below(4) {
            0 => ClaimForm::Prior,
            1 => ClaimForm::Absolute,
            2 => ClaimForm::NoUsefulBound {
                cause: RefusalCause::Upstream(NoUsefulBoundCause::BudgetExhausted),
            },
            _ => ClaimForm::NoUsefulBound {
                cause: RefusalCause::Code(
                    FchemCode::parse("FCHEM-CLM-UNSTATED-UNCERTAINTY").unwrap(),
                ),
            },
        };
        let parts = ClaimParts {
            key: ClaimKey::new(rng.pick(&["latent-heat.dsc", "tg.dsc", "density.pycnometer"]))
                .unwrap(),
            subject: ClaimSubject {
                subject: SubjectRef::Design(CandidateDesignRef::from_full_bytes(rng.bytes32())),
                checkpoint: None,
            },
            evidence,
            form,
            quantity: if rng.chance(20) {
                QuantityKind::Definitional
            } else {
                QuantityKind::Empirical
            },
            provider_level: MaturityLevel::ALL[rng.index(5)],
        };
        let d = EstimatedDeclaration::new(est(
            &format!("fchem:est-{}", rng.below(9)),
            if rng.chance(20) {
                f64::INFINITY
            } else {
                rng.below(100) as f64 / 100.0
            },
        ))
        .unwrap();
        let by = ModelSource::Rung(RungId::from_full_bytes(rng.bytes32()));
        let run = RunReceiptRef::from_full_bytes(rng.bytes32());
        match rng.below(3) {
            0 => ChemClaim::computed(parts, by, run, d),
            1 => ChemClaim::calibrated(
                parts,
                by,
                run,
                CalibrationSplitRef::from_full_bytes(rng.bytes32()),
                d,
            ),
            _ => capability.measured_claim(
                parts,
                ObservationRef::from_full_bytes(rng.bytes32()),
                rng.chance(50).then_some(d),
            ),
        }
    }

    /// BD-047.04 property. Green proves: for 4,096 seeded random claims (every origin; `declared` present on every
    /// Computed and Calibrated record), encode, decode, encode is byte-identical, the id is stable, and a Rational
    /// payload round-trips too. Green does NOT prove anything about the values carried.
    #[test]
    fn random_claims_round_trip_byte_identically_with_stable_ids() {
        const CASES: u64 = 4_096;
        let master = test_support::master_seed(0x0047_0004_0000_0001);
        let started = Instant::now();
        let capability = IngestCapability::issue_for_crate_tests();
        for i in 0..CASES {
            let seed = test_support::case_seed(master, i);
            let claim = random_claim(&mut Rng::new(seed), &capability);
            let bytes = claim.encode();
            let back = capability.decode_claim::<f64>(&bytes).unwrap_or_else(|e| {
                panic!(
                    "seed {seed}: claim {} field at fault: {e}",
                    claim.id().display()
                )
            });
            assert_eq!(back.encode(), bytes, "seed {seed}");
            assert_eq!(back.id(), claim.id(), "seed {seed}");
            assert_eq!(
                ChemClaim::<f64>::decode(&bytes).is_err(),
                claim.origin().is_measured(),
                "seed {seed}"
            );
        }
        let rational = ChemClaim::computed(
            ClaimParts {
                key: ClaimKey::new("latent-budget.composite").unwrap(),
                subject: subject(2),
                evidence: {
                    let e = parts(estimate(), QuantityKind::Empirical, MaturityLevel::L2).evidence;
                    Evidence {
                        value: Rational::new(3, 10).unwrap(),
                        qoi: e.qoi,
                        numerical: e.numerical,
                        statistical: e.statistical,
                        model: e.model,
                        sensitivity: e.sensitivity,
                        provenance: e.provenance,
                        adjoint_ref: e.adjoint_ref,
                    }
                },
                form: ClaimForm::Prior,
                quantity: QuantityKind::Empirical,
                provider_level: MaturityLevel::L2,
            },
            ModelSource::Rung(RungId::from_full_bytes([1; 32])),
            RunReceiptRef::from_full_bytes([2; 32]),
            declared(0.05),
        );
        assert_eq!(
            ChemClaim::<Rational>::decode(&rational.encode()).unwrap(),
            rational
        );
        assert!(
            ChemClaim::<f64>::decode(&rational.encode()).is_err(),
            "a Rational record is not an f64 record"
        );
        let line = LogLine {
            bead: "BD-047.04",
            journey: None,
            stage: "claim/random-round-trip",
            inputs: test_support::inputs_of(&format!("seed={master};cases={CASES}")),
            outcome: format!("{{\"cases\":{CASES},\"pass\":{CASES}}}"),
            refusal: None,
            colour: Some("Estimated"),
            started,
        }
        .render();
        test_support::emit("bd-047-04-claim.jsonl", &[line]);
    }
}

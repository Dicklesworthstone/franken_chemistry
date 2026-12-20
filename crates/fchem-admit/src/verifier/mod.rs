//! The one FrankenChemistry `AdmissionVerifier` (§7.1; ADR-004 as amended; INV-CLM-02) and the [`Admitter`] that
//! owns its in-memory recomputation receipts (OPEN-CLM-03 default).
//!
//! The upstream trait is implemented on a private type, [`Gate`], so no code outside this crate can hand this
//! verifier to `AdmittedColor::from_receipt`: every `AdmittedColor` this verifier authenticates is built here, from
//! this crate's own decision. `Gate` accepts only a `Verified` candidate whose payload, policy and active K-VER
//! receipt it finds in the store; K-OBS and K-PROMO receipts never exist at M0 and are denied if presented.

pub mod evidence;
pub mod phase_tpd;
#[cfg(test)]
mod tests;

use crate::admit::checks::{self, CheckFingerprint};
use crate::admit::digest::hash_as;
use crate::admit::{
    AdmissionReceiptId, AdmissionRecord, AdmittedScope, ClaimAdmissionHandle, ClaimDigest, Query,
};
use crate::enclosure::{Definition, Family, Recomputed};
use crate::policy::{DecisionKind, PolicyFingerprint};
use crate::refusal::{NoAdmissionCause, Refusal, RefusalCode, Result};
use fchem_claim::ChemClaim;
use fchem_claim::claim::QuantityKind;
use fchem_claim::evidence_bridge::ClaimValue;
use fchem_claim::form::ClaimForm;
use fchem_claim::origin::{ClaimOrigin, ModelSource};
use fchem_elements::codec::Encoder;
use fchem_elements::codec::bound::require_sound_bound;
use fchem_elements::{Rational, RationalInterval};
use fs_evidence::{
    AdmissionDecision, AdmissionReceipt, AdmissionVerifier, AdmittedColor, COLOR_ALGEBRA_VERSION,
    Color, NumericalCertificate, NumericalKind,
};
use std::collections::BTreeMap;

/// Schema version of this crate's admission rows, bound into every upstream receipt.
pub const ROW_SCHEMA_VERSION: u32 = 2;

/// A claim value K-VER can compare with the recomputed enclosure.
pub trait KverValue: ClaimValue {
    /// Whether the value lies in the recomputed enclosure: a rational exactly, an `f64` within its `f64` interval.
    fn within(&self, exact: RationalInterval, lo: f64, hi: f64) -> bool;
}

impl KverValue for f64 {
    fn within(&self, _exact: RationalInterval, lo: f64, hi: f64) -> bool {
        self.is_finite() && lo <= *self && *self <= hi
    }
}

impl KverValue for Rational {
    fn within(&self, exact: RationalInterval, _lo: f64, _hi: f64) -> bool {
        exact.contains(*self)
    }
}

/// A K-VER request: the claim, the definition it states, and the policy the requester decides under.
///
/// A colour the requester proposes is a private field (INV-CLM-01: no `fchem-*` public type exposes a raw
/// `fs_evidence::Color` field); [`KVerRequest::new`] proposes none and [`KVerRequest::proposing`] attaches one.
#[derive(Clone, Copy, Debug)]
pub struct KVerRequest<'a, T> {
    pub claim: &'a ChemClaim<T>,
    pub definition: &'a Definition,
    pub policy: PolicyFingerprint,
    /// A colour the requester proposes. K-VER mints only from its own recomputation, so a positive one refuses
    /// `FCHEM-CLM-RAW-COLOR`; `None` or an `Estimated` proposal is ignored.
    proposed: Option<&'a Color>,
}

impl<'a, T> KVerRequest<'a, T> {
    /// A request that proposes no colour.
    pub fn new(
        claim: &'a ChemClaim<T>,
        definition: &'a Definition,
        policy: PolicyFingerprint,
    ) -> Self {
        Self {
            claim,
            definition,
            policy,
            proposed: None,
        }
    }

    /// The same request with a colour the requester proposes. It is never authority: a positive proposal refuses
    /// `FCHEM-CLM-RAW-COLOR` (A-2, L6) and an `Estimated` one is ignored.
    #[must_use]
    pub fn proposing(mut self, colour: &'a Color) -> Self {
        self.proposed = Some(colour);
        self
    }
}

/// A successful admission: the upstream admitted colour and the claim-bound handle.
#[derive(Clone, Debug, PartialEq)]
pub struct Admission {
    colour: AdmittedColor,
    handle: ClaimAdmissionHandle,
}

impl Admission {
    pub fn colour(&self) -> &AdmittedColor {
        &self.colour
    }

    pub fn handle(&self) -> &ClaimAdmissionHandle {
        &self.handle
    }
}

/// The admitting authority: P-FCHEM-ADMIT-1 and the in-memory receipt store.
#[derive(Debug, Default)]
pub struct Admitter {
    store: BTreeMap<AdmissionReceiptId, AdmissionRecord>,
    issued: u64,
}

/// The private implementor of the upstream trait (INV-CLM-02).
struct Gate<'a> {
    store: &'a BTreeMap<AdmissionReceiptId, AdmissionRecord>,
}

impl AdmissionVerifier for Gate<'_> {
    fn verify(&self, candidate: &Color, receipt: &AdmissionReceipt) -> AdmissionDecision {
        let policy = PolicyFingerprint::current().id().content_hash();
        let id = AdmissionReceiptId::from_full_bytes(*receipt.node_hash().as_bytes());
        let accepted = receipt.policy_fingerprint() == policy
            && receipt.row_schema_version() == ROW_SCHEMA_VERSION
            && matches!(candidate, Color::Verified { .. })
            && self.store.get(&id).is_some_and(|record| {
                record.active
                    && record.kind() == DecisionKind::KVer
                    && record.policy.id().content_hash() == policy
                    && record.colour.canonical_bytes() == candidate.canonical_bytes()
            });
        if accepted {
            AdmissionDecision::accept(policy)
        } else {
            AdmissionDecision::reject(policy)
        }
    }
}

fn upstream_receipt(id: AdmissionReceiptId, policy: PolicyFingerprint) -> AdmissionReceipt {
    AdmissionReceipt::from_parts(
        id.content_hash(),
        ROW_SCHEMA_VERSION,
        COLOR_ALGEBRA_VERSION,
        policy.id().content_hash(),
    )
}

pub(crate) fn colour_variant(colour: &Color) -> &'static str {
    match colour {
        Color::Verified { .. } => "Verified",
        Color::Validated { .. } => "Validated",
        Color::Estimated { .. } => "Estimated",
    }
}

/// A10, then A-2: the checks every request kind runs first.
pub(crate) fn check_policy_and_proposal(
    policy: PolicyFingerprint,
    proposed: Option<&Color>,
    at: &str,
) -> Result<()> {
    let current = PolicyFingerprint::current();
    if policy != current {
        return Err(Refusal::new(
            RefusalCode::PolicyMismatch,
            format!(
                "the request names policy {}, but this verifier decides under {} ({})",
                policy.display(),
                crate::policy::POLICY_ID,
                current.display()
            ),
            "Re-issue the request under the current P-FCHEM-ADMIT-1 fingerprint; a revised policy gets a new id.",
        ));
    }
    match proposed {
        Some(colour @ (Color::Verified { .. } | Color::Validated { .. })) => {
            Err(Refusal::raw_color(colour_variant(colour), at))
        }
        _ => Ok(()),
    }
}

fn bits(lo: f64, hi: f64) -> String {
    format!(
        "[{lo:e}, {hi:e}] (bits {:016x}, {:016x})",
        lo.to_bits(),
        hi.to_bits()
    )
}

impl Admitter {
    pub fn new() -> Self {
        Self::default()
    }

    /// The fingerprint every decision of this admitter names.
    pub fn policy(&self) -> PolicyFingerprint {
        PolicyFingerprint::current()
    }

    /// The receipt `id` names, active or revoked.
    pub fn record(&self, id: AdmissionReceiptId) -> Option<&AdmissionRecord> {
        self.store.get(&id)
    }

    /// K-VER (§7.1): admit `Verified{lo,hi}` for a model-free definitional claim whose certificate equals, bit for
    /// bit, the enclosure this verifier recomputes from the definition and the pinned input.
    pub fn admit_kver<T: KverValue>(&mut self, request: &KVerRequest<'_, T>) -> Result<Admission> {
        check_policy_and_proposal(request.policy, request.proposed, "a K-VER request")?;
        let claim = request.claim;
        Self::kver_eligible(claim)?;
        let recomputed = request.definition.recompute()?;
        Self::kver_matches(claim, &recomputed)?;
        self.mint(claim, request.definition, recomputed)
    }

    /// The minting step of K-VER. §45.5 rule 5 runs first: `Verified` only when the recomputation's bound provenance
    /// is `Proof`, `ExhaustiveDomain` or `VerifiedInterval` over its declared domain (`fchem-elements`'
    /// `require_sound_bound`), else `FCHEM-CLM-BOUND-UNPROVEN` and nothing is stored or issued. Only then is the
    /// receipt recorded and the upstream `AdmittedColor` built through the one verifier.
    fn mint<T: ClaimValue>(
        &mut self,
        claim: &ChemClaim<T>,
        definition: &Definition,
        recomputed: Recomputed,
    ) -> Result<Admission> {
        require_sound_bound(&recomputed.bound).map_err(Refusal::bound_unproven)?;
        // Bitwise replay alone cannot catch the same inward rounding on both paths.
        // Decode each final binary64 mass bound exactly, including after unit scaling.
        if definition.family() == Family::MolarMass
            && !(Rational::from_f64_exact(recomputed.lo)
                .is_ok_and(|lo| lo <= recomputed.exact.lo())
                && Rational::from_f64_exact(recomputed.hi)
                    .is_ok_and(|hi| recomputed.exact.hi() <= hi))
        {
            return Err(Refusal::deny(
                format!(
                    "cannot certify that binary64 mass bounds {} enclose the exact interval {}",
                    bits(recomputed.lo, recomputed.hi),
                    recomputed.exact
                ),
                "Check the atomic masses, unit scaling and outward rounding against both exact endpoints.",
            ));
        }
        let certificate = if recomputed.lo.to_bits() == recomputed.hi.to_bits() {
            NumericalCertificate::exact(recomputed.lo)
        } else {
            NumericalCertificate::enclosure(recomputed.lo, recomputed.hi)
        };
        let candidate = fs_evidence::verified_from(&certificate).map_err(|e| {
            Refusal::deny(
                format!("the recomputed enclosure is not a valid Verified payload: {e:?}"),
                "Report the definition: a recomputation that yields no enclosure is a defect in the recomputing crate.",
            )
        })?;
        let policy = PolicyFingerprint::current();
        let digest = ClaimDigest::of(claim);
        let scope = AdmittedScope::new(DecisionKind::KVer, recomputed.proposition.scope());
        // FW-58.04 records agreement without changing P-FCHEM-ADMIT-1.
        let independent_checks = checks::record(definition, &recomputed);
        self.issued += 1;
        let id = receipt_id(
            DecisionKind::KVer,
            &candidate,
            policy,
            &digest,
            &recomputed,
            &independent_checks,
            self.issued,
        );
        self.store.insert(
            id,
            AdmissionRecord {
                id,
                colour: candidate.clone(),
                policy,
                claim: digest,
                scope: scope.clone(),
                proposition: recomputed.proposition,
                independent_checks,
                sequence: self.issued,
                active: true,
            },
        );
        let gate = Gate { store: &self.store };
        match AdmittedColor::from_receipt(candidate, upstream_receipt(id, policy), &gate) {
            Ok(colour) => Ok(Admission {
                colour,
                handle: ClaimAdmissionHandle::issue(id, digest, scope),
            }),
            Err(rejection) => {
                self.store.remove(&id);
                Err(Refusal::deny(
                    format!(
                        "the upstream admission gate rejected the K-VER candidate: {rejection}"
                    ),
                    "Report the rejection: a recomputed K-VER candidate should pass the upstream local gates.",
                ))
            }
        }
    }

    /// Origin, quantity, form and model-freedom: what makes a claim eligible for K-VER at all.
    fn kver_eligible<T: ClaimValue>(claim: &ChemClaim<T>) -> Result<()> {
        let to_kobs =
            "A measured value goes to K-OBS (deny-all at M0, OPEN-CLM-01); keep it Estimated.";
        match claim.origin() {
            ClaimOrigin::Measured { .. } => {
                return Err(Refusal::deny(
                    "a Measured claim is never Verified: K-VER admits definitional quantities, not measurements",
                    to_kobs,
                ));
            }
            ClaimOrigin::Calibrated { .. } => {
                return Err(Refusal::deny(
                    "a Calibrated claim is a model output; K-VER never admits a model output",
                    "Keep the claim Estimated; K-PROMO is the route for model outputs (deny-all at M0).",
                ));
            }
            ClaimOrigin::Computed { by, .. } if !matches!(by, ModelSource::Rung(_)) => {
                return Err(Refusal::deny(
                    "a claim computed by a fitter or a fitted card is a model output; K-VER never admits it",
                    "Keep the claim Estimated; K-PROMO is the route for model outputs (deny-all at M0).",
                ));
            }
            ClaimOrigin::Computed { .. } => {}
        }
        if claim.quantity() != QuantityKind::Definitional {
            return Err(Refusal::deny(
                "an Empirical quantity is not definitional; K-VER admits only definitional quantities",
                to_kobs,
            ));
        }
        if !matches!(claim.form(), ClaimForm::Absolute) {
            return Err(Refusal::deny(
                "K-VER admits an Absolute value only; a contrast, ordinal, prior or refusal form is not a definition",
                "Submit the definitional value itself as an Absolute claim.",
            ));
        }
        let evidence = claim.evidence();
        let colour = fs_evidence::color_of(&evidence.numerical, &evidence.model);
        if !matches!(colour, Color::Verified { .. }) {
            return Err(Refusal::deny(
                format!(
                    "the claim's evidence is a model output or not an enclosure (color_of gives {}): a model \
                     Enclosure stays Estimated",
                    colour_variant(&colour)
                ),
                "Keep the claim Estimated; K-VER admits only model-free Exact or Enclosure certificates.",
            ));
        }
        Ok(())
    }

    /// The caller's interval must be the recomputed one, bit for bit, and the value must lie in it.
    fn kver_matches<T: KverValue>(claim: &ChemClaim<T>, recomputed: &Recomputed) -> Result<()> {
        let n = &claim.evidence().numerical;
        let same = matches!(n.kind, NumericalKind::Exact | NumericalKind::Enclosure)
            && n.lo.to_bits() == recomputed.lo.to_bits()
            && n.hi.to_bits() == recomputed.hi.to_bits();
        if !same {
            return Err(Refusal::deny(
                format!(
                    "the claim states {} but K-VER recomputes {} for {} (exact {}); a widened, narrowed or shifted \
                     interval is never admitted",
                    bits(n.lo, n.hi),
                    bits(recomputed.lo, recomputed.hi),
                    recomputed.proposition.definition.display(),
                    recomputed.exact
                ),
                "State the enclosure K-VER recomputes from the definition and the pinned input.",
            ));
        }
        let value = &claim.evidence().value;
        let qoi = claim.evidence().qoi;
        if !value.within(recomputed.exact, recomputed.lo, recomputed.hi)
            || !(qoi.is_finite() && recomputed.lo <= qoi && qoi <= recomputed.hi)
        {
            return Err(Refusal::deny(
                format!(
                    "the claim's value or QoI {qoi:e} lies outside the recomputed enclosure {} (exact {})",
                    bits(recomputed.lo, recomputed.hi),
                    recomputed.exact
                ),
                "State a value inside the recomputed enclosure.",
            ));
        }
        Ok(())
    }

    /// Re-resolve a handle at a use (§7.3): the receipt must be one this admitter issued and the handle must match
    /// it, the receipt must be active, the claim's recomputed digest must equal the bound one, and the query must
    /// state the admitted scope. The colour is re-authenticated through the verifier every time.
    pub fn resolve<T: ClaimValue>(
        &self,
        handle: &ClaimAdmissionHandle,
        claim: &ChemClaim<T>,
        query: &Query,
    ) -> Result<AdmittedColor> {
        let record = self
            .store
            .get(&handle.receipt())
            .filter(|r| r.claim == *handle.claim() && r.scope == *handle.scope())
            .ok_or_else(|| {
                Refusal::no_admission(
                    NoAdmissionCause::UnknownReceipt,
                    format!(
                        "handle names {}, which this verifier did not issue for this claim and scope",
                        handle.receipt().display()
                    ),
                )
            })?;
        if !record.active {
            return Err(Refusal::no_admission(
                NoAdmissionCause::Revoked,
                format!("receipt {} was revoked", record.id.display()),
            ));
        }
        let digest = ClaimDigest::of(claim);
        if let Some(field) = record.claim.first_difference(&digest) {
            return Err(Refusal::no_admission(
                NoAdmissionCause::ClaimChanged(field),
                format!(
                    "the claim's {} differs from the claim receipt {} binds (digest {} != {})",
                    field.as_str(),
                    record.id.display(),
                    digest.hex(),
                    record.claim.hex()
                ),
            ));
        }
        if !record.scope.admits(query) {
            return Err(Refusal::no_admission(
                NoAdmissionCause::OutOfScope,
                format!(
                    "the query {:?} does not state the admitted scope {:?}",
                    query.context(),
                    record.scope.requires()
                ),
            ));
        }
        let gate = Gate { store: &self.store };
        AdmittedColor::from_receipt(
            record.colour.clone(),
            upstream_receipt(record.id, record.policy),
            &gate,
        )
        .map_err(|rejection| {
            Refusal::no_admission(
                NoAdmissionCause::UnknownReceipt,
                format!(
                    "the verifier no longer authenticates {}: {rejection}",
                    record.id.display()
                ),
            )
        })
    }

    /// Revoke a receipt: it stays recorded and inactive, and every later use refuses (L12). Returns whether it was
    /// active.
    pub fn revoke(&mut self, id: AdmissionReceiptId) -> bool {
        self.store
            .get_mut(&id)
            .is_some_and(|record| std::mem::replace(&mut record.active, false))
    }

    /// Authority read back from bytes (§7.3; L7): never trusted. A frame that carries a positive colour refuses
    /// `FCHEM-CLM-RAW-COLOR`; anything else, including a well-formed handle frame, refuses `FCHEM-CLM-NO-ADMISSION`
    /// (`deserialized`). Re-admit the claim instead.
    pub fn reimport(&self, frame: &str) -> Refusal {
        if let Some(variant) = positive_colour_in(frame) {
            return Refusal::raw_color(variant, "a re-imported frame");
        }
        Refusal::no_admission(
            NoAdmissionCause::Deserialized,
            "authority read from JSON, a pack or a worker reply is never trusted; the frame names no admission \
             this verifier will honour",
        )
    }
}

fn receipt_id(
    kind: DecisionKind,
    colour: &Color,
    policy: PolicyFingerprint,
    digest: &ClaimDigest,
    recomputed: &Recomputed,
    checks: &[CheckFingerprint],
    sequence: u64,
) -> AdmissionReceiptId {
    let mut e = Encoder::new();
    e.str_field(kind.as_str());
    e.field(&colour.canonical_bytes());
    e.field(&policy.id());
    e.raw(digest.as_bytes());
    e.field(&recomputed.proposition.definition);
    e.field(&ROW_SCHEMA_VERSION);
    e.field(&(checks.len() as u64));
    for check in checks {
        check.encode(&mut e);
    }
    e.field(&sequence);
    hash_as(e.finish())
}

/// The positive colour a JSON frame carries under a `colour` or `color` key, as a string value or an externally
/// tagged object (`{"Validated": …}`).
fn positive_colour_in(frame: &str) -> Option<&'static str> {
    for key in ["\"colour\"", "\"color\""] {
        let mut rest = frame;
        while let Some(at) = rest.find(key) {
            rest = &rest[at + key.len()..];
            let Some(value) = rest.trim_start().strip_prefix(':') else {
                continue;
            };
            let value = value.trim_start();
            let value = value.strip_prefix('{').map_or(value, str::trim_start);
            for variant in ["Verified", "Validated"] {
                if value.starts_with(&format!("\"{variant}")) {
                    return Some(variant);
                }
            }
        }
    }
    None
}

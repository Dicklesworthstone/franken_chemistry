//! `fchem_claim::grant()` (§6.4; BD-450.04): GR-0…GR-8 over records it can check, at construction, and
//! [`GrantSet::authorize`] at every consuming endpoint, where each grant is intersected with the endpoint's own
//! requirement (DR-X3-05).
//!
//! What `grant()` checks itself, and what it takes on the caller's word at M0:
//! - GR-0 and GR-1 read the claim: its form, domain flag, numerical kind, origin and provider maturity.
//! - GR-2 and GR-3 recompute their statistics from the record's raw pairs (sign agreement at the scored separation;
//!   the ordinal and magnitude arms) with the exact binomial test; a record's own "passed" flag does not exist. The
//!   pairs themselves, the family registration (its ranking-risk contract) and the provider's policy scope are the
//!   caller's statements until the ledger (BD-063), the per-slot admission registry (BD-117, G-RUNG-06) and the
//!   method-card registry bind them to receipts.
//! - GR-3's anchor must be a `Measured` claim (its origin is sealed by the ingest capability), named by its id.
//! - GR-4 (K-OBS, K-PROMO) and GR-8 (`EndpointValidation`) take inputs that have no value at M0 (D-005; BD-050,
//!   BD-459), so they grant nothing.
//! - GR-7 takes a [`KverAdmission`], which no production build can construct (`fchem-admit` depends on this crate,
//!   §44.2). BD-075.07 checks the rule against live K-VER handles through a dev-only door
//!   (`crates/fchem-admit/tests/gr7_ir2_live_kver.rs`).
//! - Every kind is then checked against the provider scope's permission-policy row (INV-CLM-71).

use super::UsePermission;
use super::implication::Z_MARGINAL_95;
use super::endpoint::{
    EndpointQueryContext, EndpointValidation, check_endpoint_inputs_gr0, check_endpoint_scope,
    endpoint_scope_refusal, parse_policy_fingerprint_b3,
};
use super::policy::GrantContext;
use super::types::{
    ArmContract, Authorization, ContrastContract, ContrastGrant, ContrastPurpose, GrantBasis,
    GrantEntry, GrantSet, OperationGrant, PriorUse, RankGrant, RiskTarget, Side, ThresholdDecision,
    ThresholdGrant, Withheld, exceeded, no_implication,
};
use crate::budget::CompiledBudget;
use crate::claim::compose::ContrastLink;
use crate::claim::{ChemClaim, ClaimId, ClaimKey, MaturityLevel, QuantityKind};
use crate::evidence_bridge::ClaimValue;
use crate::form::{ClaimForm, EditClassId};
use crate::origin::{ClaimOrigin, ModelSource, OriginClass};
use crate::refs::{AnchorRef, ConventionRef, FamilyRef, ProtocolRef, TargetFrameRef};
use crate::refusal::{Refusal, RefusalCode, Result};
use fs_evidence::{NumericalKind, ValidityDomain};
use std::collections::BTreeMap;

/// A family's registration for GR-2: the declared family, the QoI and its ranking-risk contract (the pair-reversal
/// rate at the scored separation, at its allocated level, read as sign accuracy reaching `p0`). Registered by the
/// caller at M0; BD-117's per-slot admission registry owns it from M1.
#[derive(Clone, Debug, PartialEq)]
pub struct FamilyRegistration {
    pub family: FamilyRef,
    pub qoi: ClaimKey,
    pub contract: ArmContract,
}

/// One scored pair: two absolute predictions and the two measured values they are scored against.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoredPair {
    pub predicted: (f64, f64),
    pub observed: (f64, f64),
}

/// A held-out rank-agreement record (GR-2): family, QoI, the scored separation and the raw pairs.
#[derive(Clone, Debug, PartialEq)]
pub struct RankAgreementRecord {
    family: FamilyRef,
    qoi: ClaimKey,
    separation: f64,
    pairs: Vec<ScoredPair>,
}

impl RankAgreementRecord {
    /// `separation` must be finite and positive and every value finite.
    pub fn new(
        family: FamilyRef,
        qoi: ClaimKey,
        separation: f64,
        pairs: Vec<ScoredPair>,
    ) -> Result<Self> {
        let finite = pairs.iter().all(|p| {
            [p.predicted.0, p.predicted.1, p.observed.0, p.observed.1]
                .iter()
                .all(|v| v.is_finite())
        });
        if !(separation.is_finite() && separation > 0.0 && finite) {
            return Err(Refusal::malformed(
                "a rank-agreement record needs a finite positive separation and finite values",
            ));
        }
        Ok(Self {
            family,
            qoi,
            separation,
            pairs,
        })
    }

    pub fn family(&self) -> FamilyRef {
        self.family
    }

    pub fn separation(&self) -> f64 {
        self.separation
    }

    pub fn pairs(&self) -> &[ScoredPair] {
        &self.pairs
    }

    /// `(correct, scored)`: pairs whose predicted separation is at or above the record's, and of those the ones
    /// whose predicted order matches the measured order (a measured tie counts as a reversal).
    pub fn sign_agreement(&self) -> (u32, u32) {
        let mut scored = 0u32;
        let mut correct = 0u32;
        for p in &self.pairs {
            let predicted = p.predicted.0 - p.predicted.1;
            if predicted.abs() < self.separation {
                continue;
            }
            scored += 1;
            let observed = p.observed.0 - p.observed.1;
            if observed != 0.0 && (observed > 0.0) == (predicted > 0.0) {
                correct += 1;
            }
        }
        (correct, scored)
    }
}

/// One contrast pair: a predicted and a measured delta for one edit from the anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastPair {
    pub predicted_delta: f64,
    pub observed_delta: f64,
}

/// A held-out contrast record (GR-3): the link (protocol, rung, family), edit class, anchor, delta domain and raw
/// pairs; `grant()` recomputes both G-CLM-01 arms from the pairs.
#[derive(Clone, Debug, PartialEq)]
pub struct ContrastRecord {
    link: ContrastLink,
    edit_class: EditClassId,
    anchor: AnchorRef,
    delta_domain: ValidityDomain,
    pairs: Vec<ContrastPair>,
}

impl ContrastRecord {
    pub fn new(
        link: ContrastLink,
        edit_class: EditClassId,
        anchor: AnchorRef,
        delta_domain: ValidityDomain,
        pairs: Vec<ContrastPair>,
    ) -> Result<Self> {
        if pairs
            .iter()
            .any(|p| !(p.predicted_delta.is_finite() && p.observed_delta.is_finite()))
        {
            return Err(Refusal::malformed("a contrast record needs finite deltas"));
        }
        Ok(Self {
            link,
            edit_class,
            anchor,
            delta_domain,
            pairs,
        })
    }

    pub fn pairs(&self) -> &[ContrastPair] {
        &self.pairs
    }

    /// `(correct signs, within tolerance, n)`.
    pub fn arms(&self, tolerance: f64) -> (u32, u32, u32) {
        let mut signs = 0u32;
        let mut within = 0u32;
        for p in &self.pairs {
            if p.observed_delta != 0.0 && (p.observed_delta > 0.0) == (p.predicted_delta > 0.0) {
                signs += 1;
            }
            if (p.observed_delta - p.predicted_delta).abs() <= tolerance {
                within += 1;
            }
        }
        (signs, within, self.pairs.len() as u32)
    }
}

/// A measured in-family anchor (INV-CLM-13): the anchor's own claim, read for its origin and id, with the protocol and
/// family it was measured under. Its [`AnchorRef`] is the anchor claim's id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredAnchor {
    anchor: AnchorRef,
    origin: OriginClass,
    protocol: ProtocolRef,
    family: FamilyRef,
    uncertainty_stated: bool,
}

impl MeasuredAnchor {
    pub fn of<U: ClaimValue>(
        claim: &ChemClaim<U>,
        protocol: ProtocolRef,
        family: FamilyRef,
    ) -> Self {
        let uncertainty_stated = claim.declared().is_some_and(|d| d.dispersion().is_finite());
        Self {
            anchor: anchor_ref(claim.id()),
            origin: claim.origin().class(),
            protocol,
            family,
            uncertainty_stated,
        }
    }

    pub fn anchor(&self) -> AnchorRef {
        self.anchor
    }

    /// True iff the measured anchor carries finite stated uncertainty (GR-5 / GR-0; BD-452.06).
    pub fn uncertainty_stated(&self) -> bool {
        self.uncertainty_stated
    }
}

/// The `AnchorRef` that names a claim: its full 32-byte id.
pub(crate) fn anchor_ref(id: ClaimId) -> AnchorRef {
    AnchorRef::from_full_bytes(*id.as_bytes())
}

/// A current claim-bound K-VER admission of a `Verified` enclosure of a definitional quantity (GR-7), under a pinned
/// convention and applicability predicate. No production build can construct one: `fchem-admit` issues K-VER and depends
/// on this crate (§44.2). This crate's test fixture builds one, and `fchem-admit`'s tests carry live handles here
/// through [`KverAdmission::issue_for_admission_fixtures`] (BD-075.07).
#[derive(Clone, Debug, PartialEq)]
pub struct KverAdmission {
    pub(crate) claim: ClaimId,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) convention: ConventionRef,
    pub(crate) predicate: TargetFrameRef,
}

impl KverAdmission {
    /// Fixture-only door (`admission-fixtures` feature, dev-only; guarded by `tests/admission_door_guard.rs`):
    /// `fchem-admit`'s test of GR-7 and IR-2 states here what a live K-VER handle admits. The door checks nothing, so
    /// a grant through it is worth what its caller checked.
    #[cfg(feature = "admission-fixtures")]
    #[doc(hidden)]
    pub fn issue_for_admission_fixtures(
        claim: ClaimId,
        (lo, hi): (f64, f64),
        convention: ConventionRef,
        predicate: TargetFrameRef,
    ) -> Self {
        Self {
            claim,
            lo,
            hi,
            convention,
            predicate,
        }
    }
}

/// A current claim-bound K-PROMO or K-OBS admission (GR-4). Uninhabited: both are deny-all at M0 (D-005; BD-050).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimBoundAdmission {}

/// What `grant()` reads besides the claim. `scope` names the provider's permission-policy row (the caller's statement
/// at M0; the method-card registry binds it later).
#[derive(Clone, Copy, Debug, Default)]
pub struct GrantRequest<'a> {
    pub scope: &'a str,
    pub family: Option<&'a FamilyRegistration>,
    pub rank_record: Option<&'a RankAgreementRecord>,
    pub anchor: Option<&'a MeasuredAnchor>,
    pub contrast_record: Option<&'a ContrastRecord>,
    pub contrast_contract: Option<&'a ContrastContract>,
    pub kver: Option<&'a KverAdmission>,
    pub admission: Option<&'a ClaimBoundAdmission>,
    pub endpoint_validation: Option<&'a EndpointValidation>,
    /// BD-459.02: query context (six bound axes, endpoint-node flag, and GR-0 load-bearing input
    /// states) verified whenever `endpoint_validation` is `Some(...)`.
    pub endpoint_query: Option<&'a EndpointQueryContext<'a>>,
    /// BD-452.06: compiled joint uncertainty budget feeding GR-3 contrast band widths and GR-0
    /// `Unstated` anchor refusal without ever altering grant kinds, colour, or origin.
    pub compiled_budget: Option<&'a CompiledBudget>,
    /// Coverage multiplier for translating `compiled_budget.standard_sd()` into GR-3's band
    /// (`None` defaults to `Z_MARGINAL_95`).
    pub contrast_coverage_z: Option<f64>,
}

/// One use a consuming endpoint asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UseRequest<'a> {
    /// Seed a search or calibration.
    SeedPrior,
    /// Order a pair inside `family` whose predicted separation is `separation`.
    Rank { family: FamilyRef, separation: f64 },
    /// Add an edit of `edit_class` to `anchor`, at a point of the delta domain.
    AnchoredDelta {
        edit_class: EditClassId,
        anchor: AnchorRef,
        at: &'a BTreeMap<String, f64>,
    },
    /// Use this measured value as the anchor `anchor`.
    AnchorUse { anchor: AnchorRef },
    /// Decide against `threshold` for `endpoint` in `population`.
    Threshold {
        endpoint: &'a ClaimKey,
        threshold: f64,
        population: TargetFrameRef,
    },
}

impl UseRequest<'_> {
    pub fn kind(&self) -> UsePermission {
        match self {
            Self::SeedPrior => UsePermission::SeedPrior,
            Self::Rank { .. } => UsePermission::Rank,
            Self::AnchoredDelta { .. } | Self::AnchorUse { .. } => UsePermission::AnchoredDelta,
            Self::Threshold { .. } => UsePermission::AbsoluteThreshold,
        }
    }
}

/// A consuming endpoint's own requirement (DR-X3-05): the kinds it accepts, and the scope it narrows a grant to.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointRequirement {
    accepts: Vec<UsePermission>,
    min_separation: Option<f64>,
    population: Option<TargetFrameRef>,
}

impl EndpointRequirement {
    /// An endpoint accepting `kinds` (an unordered set; repeats are dropped).
    pub fn accepting(kinds: &[UsePermission]) -> Self {
        let mut accepts = Vec::new();
        for kind in kinds {
            if !accepts.contains(kind) {
                accepts.push(*kind);
            }
        }
        Self {
            accepts,
            min_separation: None,
            population: None,
        }
    }

    /// Narrow rank uses to pairs at or above `separation` as well.
    pub fn with_min_separation(mut self, separation: f64) -> Self {
        self.min_separation = Some(separation);
        self
    }

    /// Narrow threshold uses to `population`.
    pub fn with_population(mut self, population: TargetFrameRef) -> Self {
        self.population = Some(population);
        self
    }

    pub fn accepts(&self, kind: UsePermission) -> bool {
        self.accepts.contains(&kind)
    }
}

fn refusal(code: RefusalCode, reason: String, fix: &str) -> Refusal {
    Refusal::new(code, reason, fix)
}

fn model_rung<U: ClaimValue>(claim: &ChemClaim<U>) -> Option<crate::refs::RungId> {
    match claim.origin() {
        ClaimOrigin::Computed {
            by: ModelSource::Rung(rung),
            ..
        }
        | ClaimOrigin::Calibrated {
            by: ModelSource::Rung(rung),
            ..
        } => Some(*rung),
        _ => None,
    }
}

/// GR-1's conditions on a Computed or Calibrated claim (GR-0 already passed): typed in domain and a provider at L2.
fn gr1<U: ClaimValue>(claim: &ChemClaim<U>) -> std::result::Result<(), String> {
    if claim.provider_level() < MaturityLevel::L2 {
        return Err(format!(
            "GR-1 needs the provider at L2 for its method card; it is {:?} (§6.6)",
            claim.provider_level()
        ));
    }
    if claim.declared().is_none() {
        return Err("GR-1 needs a typed Estimated declaration (NL-06)".into());
    }
    Ok(())
}

fn gr2<U: ClaimValue>(
    claim: &ChemClaim<U>,
    request: &GrantRequest<'_>,
) -> std::result::Result<RankGrant, String> {
    let record = request
        .rank_record
        .ok_or("GR-2 needs a passed rank-agreement record; none was offered")?;
    let family = request
        .family
        .ok_or("GR-2 needs the family's registered ranking-risk contract; none was offered")?;
    if record.family != family.family {
        return Err("the rank-agreement record is for another family than the registration".into());
    }
    if record.qoi != family.qoi || &record.qoi != claim.key() {
        return Err(format!(
            "the rank-agreement record's QoI {} is not the registration's {} and the claim's {}",
            record.qoi.as_str(),
            family.qoi.as_str(),
            claim.key().as_str()
        ));
    }
    let (correct, scored) = record.sign_agreement();
    if !family.contract.passes(correct, scored) {
        return Err(format!(
            "the rank-agreement record does not meet the ranking-risk contract: {correct}/{scored} pairs at separation \
             >= {} in order, needing >= {} pairs and an exact lower bound reaching p0 {} at alpha {}",
            record.separation,
            family.contract.min_pairs(),
            family.contract.p0(),
            family.contract.alpha()
        ));
    }
    Ok(RankGrant::new(
        family.family,
        record.qoi.clone(),
        record.separation,
        RiskTarget::Statistical(family.contract),
    ))
}

fn gr3<U: ClaimValue>(
    claim: &ChemClaim<U>,
    request: &GrantRequest<'_>,
) -> std::result::Result<ContrastGrant, String> {
    let anchor = request
        .anchor
        .ok_or("GR-3 needs a measured in-family anchor (INV-CLM-13); none was offered")?;
    if anchor.origin != OriginClass::Measured {
        return Err(format!(
            "the anchor is {:?}, not Measured: a contrast anchored on a model record (FCHEM-CLM-RUN-DERIVED-ANCHOR)",
            anchor.origin
        ));
    }
    let (form_anchor, form_delta, form_band, form_class) = match claim.form() {
        ClaimForm::AnchoredContrast {
            anchor,
            delta,
            band,
            edit_class,
        } => (*anchor, delta.value, *band, *edit_class),
        other => {
            return Err(format!(
                "GR-3 needs an AnchoredContrast claim; this one is {}",
                other.name()
            ));
        }
    };
    if !anchor.uncertainty_stated {
        return Err(
            "GR-0: measured anchor carries Unstated uncertainty; absolute value is NoClaim and contrast is refused (§12.3)"
                .into(),
        );
    }
    if form_anchor != anchor.anchor {
        return Err(
            "the claim's contrast is anchored on another record than the measured anchor offered"
                .into(),
        );
    }
    let record = request
        .contrast_record
        .ok_or("GR-3 needs a passed contrast record with both G-CLM-01 arms; none was offered")?;
    let contract = request
        .contrast_contract
        .ok_or("GR-3 needs the registered contrast contract (ordinal and magnitude arms); none was offered")?;
    if record.anchor != anchor.anchor || record.edit_class != form_class {
        return Err("the contrast record is for another anchor or edit class".into());
    }
    if record.link.protocol != anchor.protocol || record.link.family != anchor.family {
        return Err("the contrast record's protocol or family differs from the anchor's (same protocol and family)".into());
    }
    if model_rung(claim) != Some(record.link.rung) {
        return Err(
            "the contrast record was scored on another rung than the claim's provider (same rung)"
                .into(),
        );
    }
    let (signs, within, n) = record.arms(contract.magnitude.tolerance());
    if !contract.ordinal.passes(signs, n) {
        return Err(format!(
            "the ordinal arm fails: {signs}/{n} signs (G-CLM-01)"
        ));
    }
    if !contract.magnitude.arm().passes(within, n) {
        return Err(format!(
            "the magnitude arm fails: {within}/{n} deltas within {} (G-CLM-01, §25.8)",
            contract.magnitude.tolerance()
        ));
    }
    let band = match request.compiled_budget {
        Some(budget) => {
            let z = request.contrast_coverage_z.unwrap_or(Z_MARGINAL_95);
            budget
                .contrast_band(form_delta, z)
                .map_err(|r| r.reason)?
        }
        None => form_band,
    };
    Ok(ContrastGrant::edited(
        anchor.anchor,
        form_class,
        record.delta_domain.clone(),
        band,
    ))
}

fn gr7<U: ClaimValue>(
    claim: &ChemClaim<U>,
    kver: &KverAdmission,
) -> std::result::Result<ThresholdGrant, String> {
    if kver.claim != claim.id() {
        return Err("the K-VER admission is bound to another claim (§7.3)".into());
    }
    if claim.origin().class() != OriginClass::Computed {
        return Err("GR-7 grants only for a model-free Computed enclosure (§6.8 #1)".into());
    }
    if claim.quantity() != QuantityKind::Definitional {
        return Err("GR-7 grants only for a definitional quantity".into());
    }
    if !matches!(
        claim.numerical_kind(),
        NumericalKind::Exact | NumericalKind::Enclosure
    ) {
        return Err("GR-7 needs an Exact or Enclosure numerical certificate".into());
    }
    if !(kver.lo.is_finite() && kver.hi.is_finite() && kver.lo <= kver.hi) {
        return Err("the K-VER enclosure is not a finite ordered interval".into());
    }
    Ok(ThresholdGrant::new(
        claim.id(),
        GrantBasis::Gr7,
        claim.key().clone(),
        None,
        0.0,
        kver.predicate,
        RiskTarget::ModelFree,
        (kver.lo, kver.hi),
        Some(kver.convention),
    ))
}

/// GR-0…GR-8 (§6.4) for `claim` under the context's policy. `Err` is GR-0's typed refusal (no grant), or a policy
/// that did not load or names no row for the scope; otherwise the set holds what the rules grant and the scope's policy
/// row allows, and records why every other kind is withheld.
pub fn grant<U: ClaimValue>(
    claim: &ChemClaim<U>,
    request: &GrantRequest<'_>,
    context: &GrantContext,
) -> Result<GrantSet> {
    let policy = context.policy()?;
    if let Some(admission) = request.admission {
        match *admission {}
    }
    // GR-0 (always runs BEFORE GR-8 EndpointValidation; §6.4, §6.7, BD-459.02).
    if claim.form().is_no_useful_bound() {
        return Err(refusal(
            RefusalCode::NoUsefulBound,
            "GR-0: a NoUsefulBound claim holds no grant".into(),
            "Reformulate as the bound's cause suggests, or measure the quantity.",
        ));
    }
    if !claim.evidence().model.in_domain {
        let code = if request.endpoint_validation.is_some() {
            RefusalCode::OutOfDomain
        } else {
            RefusalCode::OutOfRegime
        };
        return Err(refusal(
            code,
            "GR-0: the claim is out of its model's domain".into(),
            "Query inside the provider's declared domain, or extend the domain with new evidence.",
        ));
    }
    if claim.numerical_kind() == NumericalKind::NoClaim
        || (request.endpoint_validation.is_some()
            && claim.declared().is_none_or(|d| !d.dispersion().is_finite()))
    {
        return Err(refusal(
            RefusalCode::UnstatedUncertainty,
            "GR-0: NoClaim or Unstated uncertainty on a load-bearing input".into(),
            "State the input's numerical certificate and uncertainty sources (A6).",
        ));
    }
    if let Some(eq) = request.endpoint_query {
        check_endpoint_inputs_gr0(eq.input_states)?;
    }
    // BD-452.06 (GR-0; §12.3): an Unstated anchor or NoClaim compiled budget makes the absolute
    // value NoClaim and refuses the contrast before any grant is constructed.
    if request
        .compiled_budget
        .is_some_and(CompiledBudget::is_no_claim)
        || (matches!(claim.form(), ClaimForm::AnchoredContrast { .. })
            && request.anchor.is_some_and(|a| !a.uncertainty_stated()))
    {
        return Err(refusal(
            RefusalCode::UnstatedUncertainty,
            "GR-0: Unstated anchor or load-bearing uncertainty makes the absolute value NoClaim and refuses the contrast (§12.3)".into(),
            "State finite uncertainty on the anchor and every load-bearing source in the joint graph.",
        ));
    }
    // BD-459.02 (GR-8, NL-70): check EndpointValidation strictly AFTER GR-0. On any mismatch,
    // refuse FCHEM-CLM-ENDPOINT-SCOPE (plus FCHEM-CLM-SELECTION-NOT-COVERED on selection axis).
    // On exact match, bind the endpoint's GR-8 ThresholdGrant and ER rung exclusively to this
    // endpoint claim (zero propagation back to components).
    let matched_endpoint = if let Some(validation) = request.endpoint_validation {
        let query = request.endpoint_query.ok_or_else(|| {
            endpoint_scope_refusal(
                "EndpointValidation offered without EndpointQueryContext declaring the six bound axes and endpoint-node role (GR-8, BD-459.02)"
                    .into(),
                "Provide EndpointQueryContext naming pipeline_digest, endpoint, loss, population, selection_policy, protocol, risk_contract and is_endpoint_node.",
            )
        })?;
        let active_fp = parse_policy_fingerprint_b3(policy.fingerprint())?;
        check_endpoint_scope(validation, claim.id(), active_fp, query)
            .map_err(|mismatch| mismatch.refusal)?;
        Some((
            GrantEntry::with_guarantee(
                OperationGrant::ThresholdGrant(validation.to_threshold_grant()),
                GrantBasis::Gr8,
                validation.guarantee().id(),
            ),
            validation.endpoint_rung().clone(),
        ))
    } else {
        None
    };
    let mut candidates: Vec<(OperationGrant, GrantBasis)> = Vec::new();
    let mut withheld: Vec<Withheld> = Vec::new();
    let mut unmet = |kind: UsePermission, why: String| {
        withheld.push(Withheld::new(kind, no_implication(kind, &why)))
    };
    match claim.origin().class() {
        OriginClass::Computed | OriginClass::Calibrated => match gr1(claim) {
            Err(why) => {
                for kind in UsePermission::KINDS {
                    unmet(kind, why.clone());
                }
            }
            Ok(()) => {
                candidates.push((OperationGrant::PriorUse(PriorUse::new()), GrantBasis::Gr1));
                match gr2(claim, request) {
                    Ok(rank) => candidates.push((OperationGrant::RankGrant(rank), GrantBasis::Gr2)),
                    Err(why) => unmet(UsePermission::Rank, why),
                }
                match gr3(claim, request) {
                    Ok(contrast) => {
                        candidates.push((OperationGrant::ContrastGrant(contrast), GrantBasis::Gr3))
                    }
                    Err(why) => unmet(UsePermission::AnchoredDelta, why),
                }
            }
        },
        OriginClass::Measured => {
            let stated = claim.declared().is_some_and(|d| d.dispersion().is_finite());
            if stated {
                candidates.push((
                    OperationGrant::ContrastGrant(ContrastGrant::anchor_only(anchor_ref(
                        claim.id(),
                    ))),
                    GrantBasis::Gr5,
                ));
            } else {
                candidates.push((OperationGrant::PriorUse(PriorUse::new()), GrantBasis::Gr6));
                unmet(
                    UsePermission::AnchoredDelta,
                    "GR-5 needs the measurement's uncertainty stated; it is Unstated (GR-6: PriorUse only)".into(),
                );
            }
            unmet(
                UsePermission::Rank,
                "a measured claim without K-OBS holds no RankGrant (GR-5, GR-6)".into(),
            );
        }
    }
    match request.kver {
        Some(kver) => match gr7(claim, kver) {
            Ok(threshold) => candidates.push((OperationGrant::ThresholdGrant(threshold), GrantBasis::Gr7)),
            Err(why) => unmet(UsePermission::AbsoluteThreshold, why),
        },
        None => unmet(
            UsePermission::AbsoluteThreshold,
            "no current claim-bound admission resolves: K-OBS and K-PROMO are deny-all at M0 (GR-4, D-005), no \
             EndpointValidation exists (GR-8, BD-459), and no K-VER admission was offered (GR-7)"
                .into(),
        ),
    }
    // INV-CLM-71: a method family's grants stay inside its policy row, and a kind outside the row refuses
    // PERMISSION-EXCEEDED whatever records were offered. A measured claim is no method family: GR-5 and GR-6 are
    // §6.4's own rules for it.
    let mut entries = Vec::new();
    if claim.origin().class() == OriginClass::Measured {
        entries = candidates
            .into_iter()
            .map(|(g, b)| GrantEntry::new(g, b))
            .collect();
    } else {
        let row = policy.row(request.scope).ok_or_else(|| {
            exceeded(
                format!(
                    "no row of permission policy {} binds the provider scope {:?}: a use outside every policy row \
                     needs a policy amendment and an independent admission route (INV-CLM-71)",
                    policy.fingerprint(),
                    request.scope
                ),
                "Name the provider's policy scope, or seek a policy amendment (new fingerprint, owner-approved ADR).",
            )
        })?;
        let mut outside = Vec::new();
        for kind in UsePermission::KINDS {
            if !row.allows(kind) {
                let why = if row.via_composition() {
                    format!(
                        "scope {} holds only the grants its source supports (row {}, {}): compose from the source (NL-07)",
                        row.scope(),
                        row.id(),
                        row.citation()
                    )
                } else {
                    format!(
                        "{kind} is outside permission-policy row {} ({}: \"{}\"); it needs a policy amendment (new \
                         fingerprint, owner-approved ADR) plus an independent admission route (INV-CLM-71)",
                        row.id(),
                        row.citation(),
                        row.quote()
                    )
                };
                outside.push(Withheld::new(
                    kind,
                    exceeded(
                        why,
                        "Use the claim inside its policy row, or seek a policy amendment (§7.2).",
                    ),
                ));
            }
        }
        for (g, b) in candidates {
            if row.allows(g.kind()) {
                entries.push(GrantEntry::new(g, b));
            }
        }
        outside.append(&mut withheld);
        withheld = outside;
    }
    let mut endpoint_rung_out = None;
    if let Some((gr8_entry, er_rung)) = matched_endpoint {
        entries.push(gr8_entry);
        endpoint_rung_out = Some(er_rung);
    }
    let mut assembled = GrantSet::assemble(
        claim.id(),
        policy.fingerprint().to_owned(),
        entries,
        withheld,
    );
    if let Some(er_rung) = endpoint_rung_out {
        assembled = assembled.with_endpoint_rung(er_rung);
    }
    Ok(assembled)
}

impl GrantSet {
    /// Re-apply the grants at a consuming endpoint (§6.4): the request is checked against the held grant of its kind,
    /// intersected with the endpoint's own requirement (DR-X3-05). A kind no held grant supports refuses
    /// `FCHEM-CLM-NO-IMPLICATION` (or the recorded policy refusal); a held kind used outside its scope, or outside
    /// the endpoint's requirement, refuses `FCHEM-CLM-PERMISSION-EXCEEDED`.
    pub fn authorize(
        &self,
        claim: ClaimId,
        request: &UseRequest<'_>,
        endpoint: &EndpointRequirement,
    ) -> Result<Authorization> {
        let kind = request.kind();
        if claim != self.claim() {
            return Err(exceeded(
                "a GrantSet computed for another claim was offered; grants never move between claims (§7.3)",
                "Run grant() for this claim.",
            ));
        }
        if !endpoint.accepts(kind) {
            return Err(exceeded(
                format!(
                    "the consuming endpoint's own requirement does not accept {kind} (DR-X3-05)"
                ),
                "Request a kind the consuming law accepts.",
            ));
        }
        let ok = |basis: GrantBasis, decision: Option<ThresholdDecision>| {
            Ok(Authorization::new(
                claim,
                kind,
                basis,
                self.policy_fingerprint().to_owned(),
                decision,
            ))
        };
        match request {
            UseRequest::SeedPrior => match self.entries().first() {
                None => Err(self.unheld(kind)),
                Some(_) => match self.of_kind(UsePermission::SeedPrior).next() {
                    Some(entry) => ok(entry.basis(), None),
                    None => ok(GrantBasis::Ir1, None),
                },
            },
            UseRequest::Rank { family, separation } => {
                let mut held = false;
                for entry in self.of_kind(UsePermission::Rank) {
                    held = true;
                    if let OperationGrant::RankGrant(rank) = entry.grant() {
                        let floor = rank
                            .separation()
                            .max(endpoint.min_separation.unwrap_or(0.0));
                        if rank.family() == *family
                            && separation.is_finite()
                            && *separation >= floor
                        {
                            return ok(entry.basis(), None);
                        }
                    }
                }
                if held {
                    Err(exceeded(
                        format!(
                            "the RankGrant covers its own family at its scored separation (and the endpoint's floor); \
                             a pair at predicted separation {separation} or another family is outside it"
                        ),
                        "Order only pairs at or above the scored separation inside the family.",
                    ))
                } else {
                    Err(self.unheld(kind))
                }
            }
            UseRequest::AnchoredDelta {
                edit_class,
                anchor,
                at,
            } => {
                let mut held = false;
                for entry in self.of_kind(UsePermission::AnchoredDelta) {
                    held = true;
                    if let OperationGrant::ContrastGrant(contrast) = entry.grant() {
                        let in_scope = contrast.purpose() == ContrastPurpose::EditedCandidate
                            && contrast.edit_class() == Some(*edit_class)
                            && contrast.anchor() == *anchor
                            && contrast.delta_domain().is_some_and(|d| d.contains(at));
                        if in_scope {
                            return ok(entry.basis(), None);
                        }
                    }
                }
                if held {
                    Err(exceeded(
                        "the ContrastGrant covers one edit class from one anchor inside its delta domain (or anchor use \
                         only, GR-5); this request is outside it",
                        "Request the granted edit class, anchor and domain.",
                    ))
                } else {
                    Err(self.unheld(kind))
                }
            }
            UseRequest::AnchorUse { anchor } => {
                let mut held = false;
                for entry in self.of_kind(UsePermission::AnchoredDelta) {
                    held = true;
                    if let OperationGrant::ContrastGrant(contrast) = entry.grant()
                        && contrast.anchor() == *anchor
                    {
                        return ok(entry.basis(), None);
                    }
                }
                if held {
                    Err(exceeded(
                        "the ContrastGrant names another anchor",
                        "Use the granted anchor.",
                    ))
                } else {
                    Err(self.unheld(kind))
                }
            }
            UseRequest::Threshold {
                endpoint: key,
                threshold,
                population,
            } => {
                let mut held = false;
                let mut last = None;
                for entry in self.of_kind(UsePermission::AbsoluteThreshold) {
                    held = true;
                    if let OperationGrant::ThresholdGrant(grant) = entry.grant() {
                        let in_scope = grant.endpoint() == *key
                            && grant.population() == *population
                            && endpoint.population.is_none_or(|p| p == *population);
                        if !in_scope {
                            continue;
                        }
                        match grant.decide(*threshold) {
                            Ok(decision) => return ok(decision.basis(), Some(decision)),
                            Err(e) => last = Some(e),
                        }
                    }
                }
                match (held, last) {
                    (_, Some(e)) => Err(e),
                    (true, None) => Err(exceeded(
                        "the ThresholdGrant covers another endpoint or population",
                        "Request the granted endpoint inside its population.",
                    )),
                    (false, None) => Err(self.unheld(kind)),
                }
            }
        }
    }
}

impl ThresholdGrant {
    /// IR-4: a decision at `threshold` iff the admitted interval clears it by the receipt's margin; otherwise the use
    /// is outside the grant (`FCHEM-CLM-PERMISSION-EXCEEDED`). Strict inequalities: an interval touching
    /// `threshold ± margin` decides nothing.
    pub fn decide(&self, threshold: f64) -> Result<ThresholdDecision> {
        let (lo, hi) = self.interval();
        let margin = self.margin();
        // A decision at the admitted threshold (or, for a K-VER enclosure, at any threshold) rests on the grant's own
        // rule; one at a moved threshold rests on IR-4.
        let basis = match self.threshold() {
            Some(admitted) if admitted != threshold => GrantBasis::Ir4,
            _ => self.basis(),
        };
        if threshold.is_finite() && lo > threshold + margin {
            Ok(ThresholdDecision::new(
                self.claim_id(),
                threshold,
                Side::Above,
                basis,
            ))
        } else if threshold.is_finite() && hi < threshold - margin {
            Ok(ThresholdDecision::new(
                self.claim_id(),
                threshold,
                Side::Below,
                basis,
            ))
        } else {
            Err(exceeded(
                format!(
                    "IR-4: the admitted interval [{lo}, {hi}] does not clear threshold {threshold} by the margin \
                     {margin}; a threshold moved inside the margin invalidates the decision"
                ),
                "Decide only at thresholds the admitted interval clears by its margin, or obtain new evidence.",
            ))
        }
    }
}

impl ThresholdDecision {
    /// IR-4 for a moved threshold: re-derive the decision at `moved_to` from the same grant; a threshold moved inside
    /// the margin invalidates it (`Err`), never keeps the earlier side.
    pub fn revalidate(&self, grant: &ThresholdGrant, moved_to: f64) -> Result<ThresholdDecision> {
        if grant.claim_id() != self.claim() {
            return Err(exceeded(
                "the decision was made under another claim's grant",
                "Re-derive under the claim's own grant.",
            ));
        }
        grant.decide(moved_to)
    }
}

#[cfg(test)]
mod tests;

//! The grant types (§6.3; ADR-070; BD-450.01): `OperationGrant` with its four scoped variants, `GrantBasis`, the
//! private `GrantSet`, and the contracts and authorizations around them.
//!
//! Every grant variant wraps a struct whose fields are private and which has no public constructor, so no grant exists
//! outside this crate except as a copy of one [`super::grant()`] or [`super::compose_grants`] built (INV-CLM-03). A copy
//! moves nothing: a `GrantSet` is bound to the claim it was computed for, and has no public insert.

use super::UsePermission;
use crate::claim::{ClaimId, ClaimKey, EvidenceRung};
use crate::form::EditClassId;
use crate::refs::{
    AnchorRef, ConventionRef, FamilyRef, MonotoneMapRef, PredictiveGuaranteeRef, TargetFrameRef,
};
use crate::refusal::{Refusal, RefusalCode, Result};
use fs_evidence::{BoundInterval, ValidityDomain};

/// The floors a registered arm contract must meet [U: defaults from G-CLM-01's ordinal arm, §50.2: p₀ ≥ 0.75 is the
/// registered default there; here a contract below a coin (p₀ ≤ 0.5), with α above 0.05 or fewer than 20 independent
/// units is refused, since it could pass by chance].
pub const MIN_PAIRS_FLOOR: u32 = 20;
/// See [`MIN_PAIRS_FLOOR`].
pub const ALPHA_CEILING: f64 = 0.05;

/// One arm's registered contract: the exact one-sided lower bound on its success probability must reach `p0` at level
/// `alpha` over at least `min_pairs` independent units (G-CLM-01, §25.8; GR-2's ranking-risk contract).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmContract {
    p0: f64,
    alpha: f64,
    min_pairs: u32,
}

impl ArmContract {
    /// Refuses (`FCHEM-CLM-PERMISSION-EXCEEDED`) a contract a coin could pass: `p0` not in (0.5, 1), `alpha` not in
    /// (0, 0.05], or fewer than 20 units.
    pub fn new(p0: f64, alpha: f64, min_pairs: u32) -> Result<Self> {
        let ok = p0.is_finite()
            && p0 > 0.5
            && p0 < 1.0
            && alpha.is_finite()
            && alpha > 0.0
            && alpha <= ALPHA_CEILING
            && min_pairs >= MIN_PAIRS_FLOOR;
        if ok {
            Ok(Self {
                p0,
                alpha,
                min_pairs,
            })
        } else {
            Err(Refusal::new(
                RefusalCode::PermissionExceeded,
                format!(
                    "arm contract p0 {p0}, alpha {alpha}, min_pairs {min_pairs} is below the floor (0.5 < p0 < 1, \
                     0 < alpha <= {ALPHA_CEILING}, min_pairs >= {MIN_PAIRS_FLOOR}): it could pass by chance"
                ),
                "Register the family's contract at or above G-CLM-01's defaults (p0 0.75, alpha 0.05, >= 20 pairs).",
            ))
        }
    }

    pub fn p0(&self) -> f64 {
        self.p0
    }

    pub fn alpha(&self) -> f64 {
        self.alpha
    }

    pub fn min_pairs(&self) -> u32 {
        self.min_pairs
    }

    /// Whether `successes` of `n` units pass: `n >= min_pairs` and the exact lower bound reaches `p0` at `alpha`.
    pub fn passes(&self, successes: u32, n: u32) -> bool {
        n >= self.min_pairs && super::stats::lower_bound_reaches(successes, n, self.p0, self.alpha)
    }
}

/// The magnitude arm (§25.8): a unit succeeds when its absolute delta error is at most `tolerance` (endpoint units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MagnitudeContract {
    tolerance: f64,
    arm: ArmContract,
}

impl MagnitudeContract {
    /// `tolerance` must be finite and positive.
    pub fn new(tolerance: f64, arm: ArmContract) -> Result<Self> {
        if tolerance.is_finite() && tolerance > 0.0 {
            Ok(Self { tolerance, arm })
        } else {
            Err(Refusal::new(
                RefusalCode::PermissionExceeded,
                format!("magnitude tolerance {tolerance} is not finite and positive"),
                "Predeclare the magnitude arm's tolerance δ in endpoint units (§25.8).",
            ))
        }
    }

    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }

    pub fn arm(&self) -> &ArmContract {
        &self.arm
    }
}

/// GR-3's contract: both G-CLM-01 validity arms, ordinal and magnitude (§25.8).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastContract {
    pub ordinal: ArmContract,
    pub magnitude: MagnitudeContract,
}

/// The risk a grant is scoped to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RiskTarget {
    /// An empirical grant's registered contract.
    Statistical(ArmContract),
    /// A K-VER `Verified` enclosure: model-free, no statistical risk (GR-7).
    ModelFree,
}

/// The loss a `RankGrant` was scored under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RankLoss {
    /// The pair-reversal rate at the scored separation (GR-2).
    PairReversal,
}

impl RankLoss {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PairReversal => "pair-reversal",
        }
    }
}

/// `PriorUse` (kind `SeedPrior`): seed a search or calibration; decides nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct PriorUse {
    private: (),
}

/// `RankGrant{family, separation, loss, risk}` (kind `Rank`): orderings inside that family of pairs at or above the
/// predicted separation the record scored (GR-2).
#[derive(Clone, Debug, PartialEq)]
pub struct RankGrant {
    family: FamilyRef,
    /// The scored quantity. A family alone does not put separations in the same coordinates or units.
    qoi: ClaimKey,
    separation: f64,
    loss: RankLoss,
    risk: RiskTarget,
    /// The complete map path from the scored input coordinates to this composite (NL-07). Retaining only the last
    /// map would conflate different coordinate histories after one common downstream step.
    through: Vec<MonotoneMapRef>,
}

/// Why a `ContrastGrant` exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastPurpose {
    /// GR-3: a contrast for edits of one class from a measured anchor.
    EditedCandidate,
    /// GR-5: a measured value with stated uncertainty, for use as an anchor only.
    AnchorOnly,
}

/// `ContrastGrant{edit_class, anchor, delta_domain, band}` (kind `AnchoredDelta`).
#[derive(Clone, Debug, PartialEq)]
pub struct ContrastGrant {
    purpose: ContrastPurpose,
    anchor: AnchorRef,
    edit_class: Option<EditClassId>,
    delta_domain: Option<ValidityDomain>,
    band: Option<BoundInterval>,
}

/// `ThresholdGrant{endpoint, threshold, margin, population, risk}` (kind `AbsoluteThreshold`), with the admitted
/// interval IR-4 re-derives decisions from.
#[derive(Clone, Debug, PartialEq)]
pub struct ThresholdGrant {
    endpoint: ClaimKey,
    threshold: Option<f64>,
    margin: f64,
    population: TargetFrameRef,
    risk: RiskTarget,
    lo: f64,
    hi: f64,
    claim: ClaimId,
    convention: Option<ConventionRef>,
    basis: GrantBasis,
}

/// An operation-scoped grant (§6.3). No variant is constructible outside this crate.
#[derive(Clone, Debug, PartialEq)]
pub enum OperationGrant {
    PriorUse(PriorUse),
    RankGrant(RankGrant),
    ContrastGrant(ContrastGrant),
    ThresholdGrant(ThresholdGrant),
}

/// The rule a grant entry rests on: a GR rule (§6.4), an implication rule IR-1…IR-4, or a declared monotone map that
/// carried it through a composition (NL-07). INV-CLM-70: a derived grant cites its rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrantBasis {
    Gr1,
    Gr2,
    Gr3,
    Gr4,
    Gr5,
    Gr6,
    Gr7,
    Gr8,
    Ir1,
    Ir2,
    Ir3,
    Ir4,
    MonotoneMap(MonotoneMapRef),
}

impl GrantBasis {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Gr1 => "GR-1",
            Self::Gr2 => "GR-2",
            Self::Gr3 => "GR-3",
            Self::Gr4 => "GR-4",
            Self::Gr5 => "GR-5",
            Self::Gr6 => "GR-6",
            Self::Gr7 => "GR-7",
            Self::Gr8 => "GR-8",
            Self::Ir1 => "IR-1",
            Self::Ir2 => "IR-2",
            Self::Ir3 => "IR-3",
            Self::Ir4 => "IR-4",
            Self::MonotoneMap(_) => "monotone-map",
        }
    }
}

/// One `GrantSet` entry: the grant, its basis and its `PredictiveGuaranteeRef` slot (empty at M0: OPEN-CLM-70, the
/// selection-aware bound and `PredictiveGuarantee` are BD-451's).
#[derive(Clone, Debug, PartialEq)]
pub struct GrantEntry {
    grant: OperationGrant,
    basis: GrantBasis,
    guarantee: Option<PredictiveGuaranteeRef>,
}

/// A kind `grant()` or `compose_grants` did not grant, and the refusal a request for it gets.
#[derive(Clone, Debug, PartialEq)]
pub struct Withheld {
    kind: UsePermission,
    refusal: Refusal,
}

/// The grants of one claim under one permission policy (§6.3: private, derived, re-intersected at each endpoint).
#[derive(Clone, Debug, PartialEq)]
pub struct GrantSet {
    claim: ClaimId,
    policy: String,
    entries: Vec<GrantEntry>,
    withheld: Vec<Withheld>,
    endpoint_rung: Option<EvidenceRung>,
}

/// Which side of a threshold a decision puts the admitted interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Above,
    Below,
}

/// A threshold decision (IR-4): valid only while the same admitted interval clears its threshold by the margin.
#[derive(Clone, Debug, PartialEq)]
pub struct ThresholdDecision {
    claim: ClaimId,
    threshold: f64,
    side: Side,
    basis: GrantBasis,
}

/// A `Verified` enclosure read off a GR-7 `ThresholdGrant`, for IR-2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VerifiedEnclosure {
    pub(crate) claim: ClaimId,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) convention: ConventionRef,
    pub(crate) predicate: TargetFrameRef,
}

/// What a consuming endpoint was authorized to do, and on which rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Authorization {
    claim: ClaimId,
    kind: UsePermission,
    basis: GrantBasis,
    policy: String,
    decision: Option<ThresholdDecision>,
}

// ---------------------------------------------------------------------------------------------------------------
// Construction (crate-private: `grant()`, `compose_grants` and the implication rules are the only callers).

impl PriorUse {
    pub(crate) fn new() -> Self {
        Self { private: () }
    }
}

impl RankGrant {
    pub(crate) fn new(family: FamilyRef, qoi: ClaimKey, separation: f64, risk: RiskTarget) -> Self {
        Self {
            family,
            qoi,
            separation,
            loss: RankLoss::PairReversal,
            risk,
            through: Vec::new(),
        }
    }

    pub(crate) fn through_map(&self, map: MonotoneMapRef) -> Self {
        let mut out = self.clone();
        out.through.push(map);
        out
    }

    /// Intersect scopes in the same input coordinates. Different risk contracts are not interchangeable evidence:
    /// neither choosing one nor taking componentwise minima establishes a joint guarantee. Until such a guarantee
    /// is supplied, incompatible scopes have no supported rank intersection (NL-07).
    pub(crate) fn intersection(&self, other: &Self) -> Option<Self> {
        if self.family != other.family
            || self.qoi != other.qoi
            || self.loss != other.loss
            || self.risk != other.risk
            || self.through != other.through
        {
            return None;
        }
        Some(Self {
            separation: self.separation.max(other.separation),
            ..self.clone()
        })
    }

    pub fn family(&self) -> FamilyRef {
        self.family
    }

    /// The quantity whose input-coordinate separation was scored (GR-2). A monotone map does not silently replace
    /// it with the composite's quantity or rescale its supported separation.
    pub fn qoi(&self) -> &ClaimKey {
        &self.qoi
    }

    /// The predicted separation the record scored: orderings of pairs at or above it only.
    pub fn separation(&self) -> f64 {
        self.separation
    }

    pub fn loss(&self) -> RankLoss {
        self.loss
    }

    pub fn risk(&self) -> &RiskTarget {
        &self.risk
    }

    /// `Some` when a composite holds this grant through a declared monotone map (separation in input coordinates).
    pub fn through(&self) -> Option<MonotoneMapRef> {
        self.through.last().copied()
    }

    /// The complete sequence of monotone maps from the scored input coordinates, oldest first. Equal last maps do
    /// not make different coordinate histories interchangeable.
    pub fn map_chain(&self) -> &[MonotoneMapRef] {
        &self.through
    }
}

impl ContrastGrant {
    pub(crate) fn edited(
        anchor: AnchorRef,
        edit_class: EditClassId,
        delta_domain: ValidityDomain,
        band: BoundInterval,
    ) -> Self {
        Self {
            purpose: ContrastPurpose::EditedCandidate,
            anchor,
            edit_class: Some(edit_class),
            delta_domain: Some(delta_domain),
            band: Some(band),
        }
    }

    pub(crate) fn anchor_only(anchor: AnchorRef) -> Self {
        Self {
            purpose: ContrastPurpose::AnchorOnly,
            anchor,
            edit_class: None,
            delta_domain: None,
            band: None,
        }
    }

    pub fn purpose(&self) -> ContrastPurpose {
        self.purpose
    }

    pub fn anchor(&self) -> AnchorRef {
        self.anchor
    }

    pub fn edit_class(&self) -> Option<EditClassId> {
        self.edit_class
    }

    pub fn delta_domain(&self) -> Option<&ValidityDomain> {
        self.delta_domain.as_ref()
    }

    pub fn band(&self) -> Option<BoundInterval> {
        self.band
    }
}

impl ThresholdGrant {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        claim: ClaimId,
        basis: GrantBasis,
        endpoint: ClaimKey,
        threshold: Option<f64>,
        margin: f64,
        population: TargetFrameRef,
        risk: RiskTarget,
        (lo, hi): (f64, f64),
        convention: Option<ConventionRef>,
    ) -> Self {
        Self {
            endpoint,
            threshold,
            margin,
            population,
            risk,
            lo,
            hi,
            claim,
            convention,
            basis,
        }
    }

    pub(crate) fn claim_id(&self) -> ClaimId {
        self.claim
    }

    /// The GR rule that granted it (GR-7 at M0; GR-4 and GR-8 once their admissions exist).
    pub fn basis(&self) -> GrantBasis {
        self.basis
    }

    pub fn endpoint(&self) -> &ClaimKey {
        &self.endpoint
    }

    /// The threshold the admission named; `None` for a K-VER enclosure (any threshold it clears, GR-7).
    pub fn threshold(&self) -> Option<f64> {
        self.threshold
    }

    pub fn margin(&self) -> f64 {
        self.margin
    }

    pub fn population(&self) -> TargetFrameRef {
        self.population
    }

    pub fn risk(&self) -> &RiskTarget {
        &self.risk
    }

    /// The admitted interval `[lo, hi]`.
    pub fn interval(&self) -> (f64, f64) {
        (self.lo, self.hi)
    }

    /// The `Verified` enclosure, when this grant came from a K-VER admission (GR-7).
    pub fn verified_enclosure(&self) -> Option<VerifiedEnclosure> {
        self.convention.map(|convention| VerifiedEnclosure {
            claim: self.claim,
            lo: self.lo,
            hi: self.hi,
            convention,
            predicate: self.population,
        })
    }
}

impl OperationGrant {
    /// The operation kind this grant licenses.
    pub fn kind(&self) -> UsePermission {
        match self {
            Self::PriorUse(_) => UsePermission::SeedPrior,
            Self::RankGrant(_) => UsePermission::Rank,
            Self::ContrastGrant(_) => UsePermission::AnchoredDelta,
            Self::ThresholdGrant(_) => UsePermission::AbsoluteThreshold,
        }
    }
}

impl GrantEntry {
    pub(crate) fn new(grant: OperationGrant, basis: GrantBasis) -> Self {
        Self {
            grant,
            basis,
            guarantee: None,
        }
    }

    pub(crate) fn with_guarantee(
        grant: OperationGrant,
        basis: GrantBasis,
        guarantee: PredictiveGuaranteeRef,
    ) -> Self {
        Self {
            grant,
            basis,
            guarantee: Some(guarantee),
        }
    }

    pub fn grant(&self) -> &OperationGrant {
        &self.grant
    }

    pub fn basis(&self) -> GrantBasis {
        self.basis
    }

    /// The `PredictiveGuaranteeRef` slot (BD-451 / INV-CLM-72 binds it on every empirical grant).
    pub fn guarantee(&self) -> Option<PredictiveGuaranteeRef> {
        self.guarantee
    }
}

impl Withheld {
    pub(crate) fn new(kind: UsePermission, refusal: Refusal) -> Self {
        Self { kind, refusal }
    }

    pub fn kind(&self) -> UsePermission {
        self.kind
    }

    pub fn refusal(&self) -> &Refusal {
        &self.refusal
    }
}

impl GrantSet {
    pub(crate) fn assemble(
        claim: ClaimId,
        policy: String,
        entries: Vec<GrantEntry>,
        withheld: Vec<Withheld>,
    ) -> Self {
        let mut set = Self {
            claim,
            policy,
            entries: Vec::new(),
            withheld: Vec::new(),
            endpoint_rung: None,
        };
        for entry in entries {
            set.entries.push(entry);
        }
        for w in withheld {
            // A kind that is held is not also withheld; the first reason for a kind is kept.
            if !set.holds(w.kind) && !set.withheld.iter().any(|x| x.kind == w.kind) {
                set.withheld.push(w);
            }
        }
        set
    }

    pub(crate) fn with_endpoint_rung(mut self, rung: EvidenceRung) -> Self {
        self.endpoint_rung = Some(rung);
        self
    }

    /// The bound endpoint's [`EvidenceRung`] when a GR-8 [`super::EndpointValidation`] matched;
    /// `None` otherwise (never written to any component node; NL-70, BD-459.02).
    pub fn endpoint_rung(&self) -> Option<&EvidenceRung> {
        self.endpoint_rung.as_ref()
    }

    /// The claim this set was computed for.
    pub fn claim(&self) -> ClaimId {
        self.claim
    }

    /// The permission-policy fingerprint (`b3:<hex64>`) it was computed under.
    pub fn policy_fingerprint(&self) -> &str {
        &self.policy
    }

    pub fn entries(&self) -> &[GrantEntry] {
        &self.entries
    }

    pub fn withheld(&self) -> &[Withheld] {
        &self.withheld
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether a grant of this kind is held directly (not by implication).
    pub fn holds(&self, kind: UsePermission) -> bool {
        self.entries.iter().any(|e| e.grant.kind() == kind)
    }

    /// The kinds held directly, in [`UsePermission::KINDS`] listing order.
    pub fn kinds(&self) -> Vec<UsePermission> {
        UsePermission::KINDS
            .into_iter()
            .filter(|k| self.holds(*k))
            .collect()
    }

    /// The entries of one kind.
    pub fn of_kind(&self, kind: UsePermission) -> impl Iterator<Item = &GrantEntry> {
        self.entries.iter().filter(move |e| e.grant.kind() == kind)
    }

    /// `[{"kind":"Rank","basis":"GR-2"}, …]`: the §56.0 `grants` log value.
    pub fn summary_json(&self) -> String {
        let items: Vec<String> = self
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{{\"kind\":\"{}\",\"basis\":\"{}\"}}",
                    e.grant.kind(),
                    e.basis.as_str()
                )
            })
            .collect();
        format!("[{}]", items.join(","))
    }

    /// The refusal a request for an unheld `kind` gets: the recorded reason, else `FCHEM-CLM-NO-IMPLICATION`.
    pub(crate) fn unheld(&self, kind: UsePermission) -> Refusal {
        self.withheld
            .iter()
            .find(|w| w.kind == kind)
            .map(|w| w.refusal.clone())
            .unwrap_or_else(|| {
                no_implication(
                    kind,
                    "no held grant supports it and no implication rule derives it",
                )
            })
    }

    /// Test door: a grant inserted without `grant()` (G-CLM-03's planted "grant not built by grant()").
    #[cfg(test)]
    pub(crate) fn plant(&mut self, grant: OperationGrant, basis: GrantBasis) {
        self.withheld.retain(|w| w.kind != grant.kind());
        self.entries.push(GrantEntry::new(grant, basis));
    }

    /// Test door: the set with every grant of `kind` removed (the NL-07 metamorphic relation's input change).
    #[cfg(test)]
    pub(crate) fn without(&self, kind: UsePermission) -> Self {
        let mut out = self.clone();
        out.entries.retain(|e| e.grant.kind() != kind);
        out
    }
}

impl ThresholdDecision {
    pub(crate) fn new(claim: ClaimId, threshold: f64, side: Side, basis: GrantBasis) -> Self {
        Self {
            claim,
            threshold,
            side,
            basis,
        }
    }

    pub fn claim(&self) -> ClaimId {
        self.claim
    }

    pub fn threshold(&self) -> f64 {
        self.threshold
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn basis(&self) -> GrantBasis {
        self.basis
    }
}

impl Authorization {
    pub(crate) fn new(
        claim: ClaimId,
        kind: UsePermission,
        basis: GrantBasis,
        policy: String,
        decision: Option<ThresholdDecision>,
    ) -> Self {
        Self {
            claim,
            kind,
            basis,
            policy,
            decision,
        }
    }

    pub fn claim(&self) -> ClaimId {
        self.claim
    }

    pub fn kind(&self) -> UsePermission {
        self.kind
    }

    /// The GR or IR rule the use rests on (INV-CLM-70: every derived use cites one).
    pub fn basis(&self) -> GrantBasis {
        self.basis
    }

    pub fn policy_fingerprint(&self) -> &str {
        &self.policy
    }

    /// The threshold decision, for an `AbsoluteThreshold` use.
    pub fn decision(&self) -> Option<&ThresholdDecision> {
        self.decision.as_ref()
    }
}

pub(crate) fn no_implication(kind: UsePermission, why: &str) -> Refusal {
    Refusal::new(
        RefusalCode::NoImplication,
        format!(
            "a {kind} use was requested but {why} (§6.4: no grant kind follows from another without IR-1…IR-4)"
        ),
        "Supply the record the grant rule for this kind checks (GR-2 rank agreement, GR-3 contrast with both G-CLM-01 \
         arms, GR-7 K-VER admission), or request a kind a held grant supports.",
    )
}

pub(crate) fn exceeded(why: impl Into<String>, fix: &str) -> Refusal {
    Refusal::new(RefusalCode::PermissionExceeded, why, fix)
}

//! `EndpointValidation` and GR-8 endpoint-only scope checking (BD-459.01, BD-459.02; plan §0.4,
//! §6.0 rules 2 & 4, §6.4 GR-0 & GR-8, §6.7 NL-70, §6.9 INV-CLM-04/71/72, §7.3 L12; **ADR-071**).
//!
//! ## Decision record (ADR-071, App. J; COVERAGE_CLOSURE row ADR-071)
//!
//! Composition keeps the per-axis default of §6.7 — weakest input on ordered axes and intersection
//! of grants (NL-07); a frozen whole pipeline may earn its own [`EndpointValidation`] for one
//! endpoint, population, selection policy, protocol and risk, which upgrades **no component**
//! (GR-8, NL-70). Every permission ceiling is a row of the versioned permission policy (v1 at M0);
//! a use outside its policy row, for any method family (MD transfer models, surrogates, GC or
//! QSPR, pipelines), needs a policy amendment with a new `P-FCHEM-ADMIT` fingerprint, an
//! owner-approved ADR and an independent admission route (INV-CLM-71).
//!
//! `EndpointValidation` has a private constructor: no caller outside `fchem-admit`'s admission
//! path can construct one directly (BD-459.01):
//!
//! ```compile_fail
//! use fchem_claim::permission::EndpointValidation;
//! fn forge() -> EndpointValidation {
//!     EndpointValidation { pipeline_digest: [0u8; 32] }
//! }
//! ```
//!
//! Nor can any caller outside this crate mint an `EndpointAdmissionCapability` in a normal build:
//!
//! ```compile_fail
//! use fchem_claim::permission::EndpointAdmissionCapability;
//! fn forge_cap() -> EndpointAdmissionCapability {
//!     EndpointAdmissionCapability { sealed: () }
//! }
//! ```

use super::guarantee::PredictiveGuarantee;
use super::selection::SelectionPolicy;
use super::types::{GrantBasis, RiskTarget, ThresholdGrant};
use crate::claim::{ClaimId, ClaimKey, EvidenceRung};
use crate::evidence_bridge::encode_domain;
use crate::refs::{ProtocolRef, TargetFrameRef};
use crate::refusal::{Refusal, RefusalCode, Result};
use fchem_elements::codec::Encoder;
use std::fmt::Write as _;

const FROZEN_PIPELINE_DOMAIN: &str = "org.franken-chemistry.frozen-pipeline.v1";
const ENDPOINT_VALIDATION_DOMAIN: &str = "org.franken-chemistry.endpoint-validation.v1";
const ENDPOINT_RECEIPT_DOMAIN: &str = "org.franken-chemistry.endpoint-admission-receipt.v1";

/// Kind of frozen component hashed into a pipeline digest (BD-459.01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PipelineComponentKind {
    Provider,
    Card,
    ParameterSet,
    ModelVersion,
}

impl PipelineComponentKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Card => "card",
            Self::ParameterSet => "parameter-set",
            Self::ModelVersion => "model-version",
        }
    }
}

/// One frozen provider, card, parameter set or model version inside a whole pipeline (BD-459.01).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PipelineComponent {
    kind: PipelineComponentKind,
    id: String,
    version: String,
    digest: [u8; 32],
}

impl PipelineComponent {
    pub fn new(
        kind: PipelineComponentKind,
        id: impl Into<String>,
        version: impl Into<String>,
        digest: [u8; 32],
    ) -> Result<Self> {
        let id = id.into();
        let version = version.into();
        if id.trim().is_empty() || version.trim().is_empty() {
            return Err(Refusal::malformed(
                "PipelineComponent requires non-blank id and version",
            ));
        }
        Ok(Self {
            kind,
            id,
            version,
            digest,
        })
    }

    pub const fn kind(&self) -> PipelineComponentKind {
        self.kind
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

/// Frozen whole pipeline specification whose canonical digest is order-invariant over component
/// listing and sensitive to every component's kind, id, version, and 32-byte digest (BD-459.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenPipelineSpec {
    components: Vec<PipelineComponent>,
}

impl FrozenPipelineSpec {
    pub fn new(components: Vec<PipelineComponent>) -> Result<Self> {
        if components.is_empty() {
            return Err(Refusal::malformed(
                "FrozenPipelineSpec requires at least one component",
            ));
        }
        Ok(Self { components })
    }

    pub fn components(&self) -> &[PipelineComponent] {
        &self.components
    }

    /// Canonical 32-byte BLAKE3 digest over the sorted components (exact, cross-ISA, order-invariant).
    #[must_use]
    pub fn pipeline_digest(&self) -> [u8; 32] {
        let mut sorted: Vec<&PipelineComponent> = self.components.iter().collect();
        sorted.sort_by(|a, b| {
            (a.kind.as_str(), a.id.as_str(), a.version.as_str(), a.digest).cmp(&(
                b.kind.as_str(),
                b.id.as_str(),
                b.version.as_str(),
                b.digest,
            ))
        });
        let mut e = Encoder::new();
        e.field(&(sorted.len() as u64));
        for c in sorted {
            e.str_field(c.kind.as_str());
            e.str_field(&c.id);
            e.str_field(&c.version);
            e.raw(&c.digest);
        }
        *fs_blake3::hash_domain(FROZEN_PIPELINE_DOMAIN, &e.finish()).as_bytes()
    }
}

/// Bound endpoint identifier (§6.7; BD-459.01).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EndpointId(String);

impl EndpointId {
    pub fn new(id: impl Into<String>) -> Result<Self> {
        let id = id.into();
        if id.trim().is_empty() || id.contains(['\t', '\n', '\r']) {
            return Err(Refusal::malformed(
                "EndpointId must be non-blank single-line text",
            ));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Bound endpoint loss specification (BD-459.01).
#[derive(Clone, Debug, PartialEq)]
pub struct LossSpec {
    kind: String,
    tolerance: f64,
    units: String,
}

impl LossSpec {
    pub fn new(kind: impl Into<String>, tolerance: f64, units: impl Into<String>) -> Result<Self> {
        let kind = kind.into();
        let units = units.into();
        if kind.trim().is_empty() || units.trim().is_empty() {
            return Err(Refusal::malformed("LossSpec requires non-blank kind and units"));
        }
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(Refusal::malformed(
                "LossSpec tolerance must be finite and positive",
            ));
        }
        Ok(Self {
            kind,
            tolerance,
            units,
        })
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub const fn tolerance(&self) -> f64 {
        self.tolerance
    }

    pub fn units(&self) -> &str {
        &self.units
    }

    fn canonical_eq(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.units == other.units
            && self.tolerance.to_bits() == other.tolerance.to_bits()
    }
}

/// Bound target population scope (BD-459.01). Never broadens: an endpoint receipt covers only the
/// exact bound frame, label and canonical strata set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopulationScope {
    frame: TargetFrameRef,
    label: String,
    strata: Vec<String>,
}

impl PopulationScope {
    pub fn new(
        frame: TargetFrameRef,
        label: impl Into<String>,
        mut strata: Vec<String>,
    ) -> Result<Self> {
        let label = label.into();
        if label.trim().is_empty() {
            return Err(Refusal::malformed("PopulationScope requires a non-blank label"));
        }
        if strata.iter().any(|s| s.trim().is_empty()) {
            return Err(Refusal::malformed(
                "PopulationScope strata entries must be non-blank",
            ));
        }
        strata.sort();
        strata.dedup();
        Ok(Self {
            frame,
            label,
            strata,
        })
    }

    pub const fn frame(&self) -> TargetFrameRef {
        self.frame
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn strata(&self) -> &[String] {
        &self.strata
    }
}

/// 32-byte digest of a validity/risk contract record ONLY — never a utility or preference function
/// (BD-459.01; §6.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RiskContractDigest([u8; 32]);

impl RiskContractDigest {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn display(&self) -> String {
        format!("b3:{}", hex32(&self.0))
    }
}

/// Claim-bound admission handle carried by [`EndpointValidation`] (§7.3 L12; BD-459.01).
/// All fields are private; only [`EndpointAdmissionCapability`] mints one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndpointAdmissionHandle {
    receipt_id: [u8; 32],
    claim_digest: [u8; 32],
    bound_claim: ClaimId,
}

impl EndpointAdmissionHandle {
    pub const fn receipt_id(&self) -> [u8; 32] {
        self.receipt_id
    }

    pub const fn claim_digest(&self) -> [u8; 32] {
        self.claim_digest
    }

    pub const fn bound_claim(&self) -> ClaimId {
        self.bound_claim
    }
}

/// Threshold parameters emitted exclusively on the bound endpoint upon GR-8 match.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointThresholdSpec {
    endpoint_key: ClaimKey,
    threshold: Option<f64>,
    margin: f64,
    risk_target: RiskTarget,
    enclosure: (f64, f64),
}

impl EndpointThresholdSpec {
    pub fn new(
        endpoint_key: ClaimKey,
        threshold: Option<f64>,
        margin: f64,
        risk_target: RiskTarget,
        enclosure: (f64, f64),
    ) -> Result<Self> {
        if let Some(t) = threshold
            && !t.is_finite()
        {
            return Err(Refusal::malformed("endpoint threshold must be finite"));
        }
        if !margin.is_finite() || margin < 0.0 {
            return Err(Refusal::malformed(
                "endpoint margin must be finite and non-negative",
            ));
        }
        if !enclosure.0.is_finite() || !enclosure.1.is_finite() || enclosure.0 > enclosure.1 {
            return Err(Refusal::malformed(
                "endpoint enclosure must be a finite ordered interval",
            ));
        }
        Ok(Self {
            endpoint_key,
            threshold,
            margin,
            risk_target,
            enclosure,
        })
    }

    pub fn endpoint_key(&self) -> &ClaimKey {
        &self.endpoint_key
    }

    pub const fn threshold(&self) -> Option<f64> {
        self.threshold
    }

    pub const fn margin(&self) -> f64 {
        self.margin
    }

    pub const fn risk_target(&self) -> RiskTarget {
        self.risk_target
    }

    pub const fn enclosure(&self) -> (f64, f64) {
        self.enclosure
    }
}

/// Sealed capability authorizing `fchem-admit` (and crate tests / `admission-fixtures` before
/// BD-459.03 wires `fchem-admit`) to mint an [`EndpointValidation`] receipt. No public constructor
/// exists in normal builds.
#[derive(Clone, Copy, Debug)]
pub struct EndpointAdmissionCapability {
    sealed: (),
}

impl EndpointAdmissionCapability {
    #[cfg(test)]
    pub(crate) const fn for_crate_tests() -> Self {
        Self { sealed: () }
    }

    /// Fixture-only capability door (`admission-fixtures` feature, dev-only; guarded by
    /// `tests/admission_door_guard.rs`) so `fchem-admit` and fixture tests can build
    /// `EndpointValidation` handles without exposing a production constructor.
    #[cfg(feature = "admission-fixtures")]
    #[doc(hidden)]
    pub const fn issue_for_admission_fixtures() -> Self {
        Self { sealed: () }
    }

    /// Mint a claim-digest-bound [`EndpointValidation`] receipt (BD-459.01, §7.3 L12, ADR-071).
    #[allow(clippy::too_many_arguments)]
    pub fn mint(
        &self,
        pipeline_digest: [u8; 32],
        endpoint_claim: ClaimId,
        endpoint: EndpointId,
        loss: LossSpec,
        population: PopulationScope,
        guarantee: PredictiveGuarantee,
        protocol: ProtocolRef,
        risk_contract: RiskContractDigest,
        policy_fingerprint: [u8; 32],
        endpoint_rung: EvidenceRung,
        threshold_spec: EndpointThresholdSpec,
    ) -> EndpointValidation {
        let Self { sealed: () } = self;
        let claim_digest = compute_endpoint_claim_digest(
            pipeline_digest,
            endpoint_claim,
            &endpoint,
            &loss,
            &population,
            &guarantee,
            protocol,
            risk_contract,
            policy_fingerprint,
            &endpoint_rung,
            &threshold_spec,
        );
        let receipt_id = *fs_blake3::hash_domain(ENDPOINT_RECEIPT_DOMAIN, &claim_digest).as_bytes();
        let admission = EndpointAdmissionHandle {
            receipt_id,
            claim_digest,
            bound_claim: endpoint_claim,
        };
        EndpointValidation {
            pipeline_digest,
            endpoint_claim,
            endpoint,
            loss,
            population,
            guarantee,
            protocol,
            risk_contract,
            policy_fingerprint,
            endpoint_rung,
            threshold_spec,
            admission,
        }
    }
}

/// Whole-pipeline endpoint validation receipt (GR-8, NL-70, INV-CLM-04, INV-CLM-71, INV-CLM-72,
/// **ADR-071**; BD-459.01, BD-459.02).
///
/// Bound canonically to:
/// 1. one frozen whole pipeline digest (`pipeline_digest`),
/// 2. one bound endpoint claim id + `EndpointId` + `LossSpec`,
/// 3. one `PopulationScope`,
/// 4. one `PredictiveGuarantee` (scope + covered `SelectionPolicy` set),
/// 5. one `ProtocolRef`,
/// 6. one `RiskContractDigest` (validity/risk record ONLY, never utility), and
/// 7. one permission `policy_fingerprint` and claim-bound `EndpointAdmissionHandle` (§7.3 L12).
///
/// Grants authority **exclusively** to the bound frozen pipeline's bound endpoint and **never**
/// propagates authority back to any component, never changes an origin, never establishes
/// mechanism truth, and never overrides GR-0 refusals.
#[derive(Clone, Debug, PartialEq)]
pub struct EndpointValidation {
    pipeline_digest: [u8; 32],
    endpoint_claim: ClaimId,
    endpoint: EndpointId,
    loss: LossSpec,
    population: PopulationScope,
    guarantee: PredictiveGuarantee,
    protocol: ProtocolRef,
    risk_contract: RiskContractDigest,
    policy_fingerprint: [u8; 32],
    endpoint_rung: EvidenceRung,
    threshold_spec: EndpointThresholdSpec,
    admission: EndpointAdmissionHandle,
}

impl EndpointValidation {
    pub const fn pipeline_digest(&self) -> [u8; 32] {
        self.pipeline_digest
    }

    pub const fn endpoint_claim(&self) -> ClaimId {
        self.endpoint_claim
    }

    pub fn endpoint(&self) -> &EndpointId {
        &self.endpoint
    }

    pub fn loss(&self) -> &LossSpec {
        &self.loss
    }

    pub fn population(&self) -> &PopulationScope {
        &self.population
    }

    pub fn guarantee(&self) -> &PredictiveGuarantee {
        &self.guarantee
    }

    pub const fn protocol(&self) -> ProtocolRef {
        self.protocol
    }

    pub const fn risk_contract(&self) -> RiskContractDigest {
        self.risk_contract
    }

    pub const fn policy_fingerprint(&self) -> [u8; 32] {
        self.policy_fingerprint
    }

    pub fn endpoint_rung(&self) -> &EvidenceRung {
        &self.endpoint_rung
    }

    pub fn threshold_spec(&self) -> &EndpointThresholdSpec {
        &self.threshold_spec
    }

    pub const fn admission(&self) -> EndpointAdmissionHandle {
        self.admission
    }

    /// Recompute the canonical claim digest from every bound field (§7.3 L12) and verify it
    /// matches `admission.claim_digest` and that `claim_id` is the bound endpoint claim.
    /// Any post-admission mutation or transfer to another claim refuses `FCHEM-CLM-ENDPOINT-SCOPE`.
    pub fn verify_binding(&self, claim_id: ClaimId) -> Result<[u8; 32]> {
        let recomputed = compute_endpoint_claim_digest(
            self.pipeline_digest,
            self.endpoint_claim,
            &self.endpoint,
            &self.loss,
            &self.population,
            &self.guarantee,
            self.protocol,
            self.risk_contract,
            self.policy_fingerprint,
            &self.endpoint_rung,
            &self.threshold_spec,
        );
        if recomputed != self.admission.claim_digest {
            return Err(endpoint_scope_refusal(
                format!(
                    "EndpointValidation claim-digest binding failed (recomputed b3:{} != admitted b3:{}): \
                     receipt was modified after admission (§7.3 L12)",
                    hex32(&recomputed),
                    hex32(&self.admission.claim_digest)
                ),
                "Admit a new EndpointValidation receipt for the unmodified claim.",
            ));
        }
        if claim_id != self.endpoint_claim || claim_id != self.admission.bound_claim {
            return Err(endpoint_scope_refusal(
                format!(
                    "EndpointValidation bound to {} cannot be transferred to {} (NL-70, PD-172)",
                    self.endpoint_claim.display(),
                    claim_id.display()
                ),
                "Use the queried claim's own grants or admit a new EndpointValidation for that claim.",
            ));
        }
        Ok(recomputed)
    }

    pub(crate) fn to_threshold_grant(&self) -> ThresholdGrant {
        ThresholdGrant::new(
            self.endpoint_claim,
            GrantBasis::Gr8,
            self.threshold_spec.endpoint_key.clone(),
            self.threshold_spec.threshold,
            self.threshold_spec.margin,
            self.population.frame(),
            self.threshold_spec.risk_target,
            self.threshold_spec.enclosure,
            None,
        )
    }

    /// Crate-test-only field tamper hooks so BD-459.01 unit tests can prove mutating ANY field
    /// after admission breaks `verify_binding` with `FCHEM-CLM-ENDPOINT-SCOPE`.
    #[cfg(test)]
    pub(crate) fn tamper_pipeline_digest(&mut self, digest: [u8; 32]) {
        self.pipeline_digest = digest;
    }

    #[cfg(test)]
    pub(crate) fn tamper_endpoint(&mut self, endpoint: EndpointId) {
        self.endpoint = endpoint;
    }

    #[cfg(test)]
    pub(crate) fn tamper_loss(&mut self, loss: LossSpec) {
        self.loss = loss;
    }

    #[cfg(test)]
    pub(crate) fn tamper_population(&mut self, population: PopulationScope) {
        self.population = population;
    }

    #[cfg(test)]
    pub(crate) fn tamper_guarantee(&mut self, guarantee: PredictiveGuarantee) {
        self.guarantee = guarantee;
    }

    #[cfg(test)]
    pub(crate) fn tamper_protocol(&mut self, protocol: ProtocolRef) {
        self.protocol = protocol;
    }

    #[cfg(test)]
    pub(crate) fn tamper_risk_contract(&mut self, risk_contract: RiskContractDigest) {
        self.risk_contract = risk_contract;
    }

    #[cfg(test)]
    pub(crate) fn tamper_policy_fingerprint(&mut self, fp: [u8; 32]) {
        self.policy_fingerprint = fp;
    }

    #[cfg(test)]
    pub(crate) fn tamper_endpoint_rung(&mut self, rung: EvidenceRung) {
        self.endpoint_rung = rung;
    }

    #[cfg(test)]
    pub(crate) fn tamper_threshold_spec(&mut self, threshold_spec: EndpointThresholdSpec) {
        self.threshold_spec = threshold_spec;
    }
}

/// GR-0 state of one load-bearing pipeline input checked BEFORE any `EndpointValidation` receipt
/// is inspected (§6.7 GR-0 preservation; BD-459.02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndpointInputState {
    pub in_domain: bool,
    pub uncertainty_stated: bool,
    pub no_claim: bool,
    pub no_useful_bound: bool,
}

impl EndpointInputState {
    pub const fn healthy() -> Self {
        Self {
            in_domain: true,
            uncertainty_stated: true,
            no_claim: false,
            no_useful_bound: false,
        }
    }
}

/// Query axes compared against an [`EndpointValidation`] receipt in `grant()` (BD-459.02).
#[derive(Clone, Copy, Debug)]
pub struct EndpointQueryContext<'a> {
    pub pipeline_digest: [u8; 32],
    pub endpoint: &'a EndpointId,
    pub loss: &'a LossSpec,
    pub population: &'a PopulationScope,
    pub selection_policy: &'a SelectionPolicy,
    pub protocol: ProtocolRef,
    pub risk_contract: RiskContractDigest,
    /// `true` iff the queried node is the bound pipeline's endpoint; `false` for any component
    /// node (`NL-70`, `PD-172`).
    pub is_endpoint_node: bool,
    /// Load-bearing pipeline input states checked under GR-0 before any GR-8 match.
    pub input_states: &'a [EndpointInputState],
}

/// Axis that failed an `EndpointValidation` scope check (BD-459.02 diagnostics).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeMismatchAxis {
    ClaimBinding,
    PolicyFingerprint,
    ComponentNode,
    PipelineDigest,
    Endpoint,
    Loss,
    Population,
    SelectionPolicy,
    Protocol,
    RiskContract,
}

impl ScopeMismatchAxis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClaimBinding => "claim_binding",
            Self::PolicyFingerprint => "policy_fingerprint",
            Self::ComponentNode => "endpoint_node",
            Self::PipelineDigest => "pipeline_digest",
            Self::Endpoint => "endpoint",
            Self::Loss => "loss",
            Self::Population => "population",
            Self::SelectionPolicy => "selection_policy",
            Self::Protocol => "protocol",
            Self::RiskContract => "risk_contract",
        }
    }
}

/// Structured mismatch from [`check_endpoint_scope`], carrying primary `FCHEM-CLM-ENDPOINT-SCOPE`
/// and optional companion `FCHEM-CLM-SELECTION-NOT-COVERED` on the selection axis (BD-459.02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointScopeMismatch {
    pub axis: ScopeMismatchAxis,
    pub refusal: Refusal,
    pub companion_code: Option<RefusalCode>,
}

/// Parse a `"b3:<64-lower-hex>"` policy fingerprint string into 32 raw bytes.
pub fn parse_policy_fingerprint_b3(fp: &str) -> Result<[u8; 32]> {
    let hex = fp
        .strip_prefix("b3:")
        .ok_or_else(|| Refusal::malformed("policy fingerprint must start with `b3:`"))?;
    super::selection::unhex32(hex).map_err(|_| {
        Refusal::malformed("policy fingerprint must have 64 lowercase hex characters after `b3:`")
    })
}

/// Check GR-0 over declared load-bearing pipeline inputs (fires before GR-8; BD-459.02).
pub(crate) fn check_endpoint_inputs_gr0(inputs: &[EndpointInputState]) -> Result<()> {
    for (idx, inp) in inputs.iter().enumerate() {
        if inp.no_useful_bound {
            return Err(Refusal::new(
                RefusalCode::NoUsefulBound,
                format!("GR-0: load-bearing pipeline input[{idx}] is NoUsefulBound"),
                "Reformulate as the bound's cause suggests, or measure the quantity.",
            ));
        }
        if !inp.in_domain {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("GR-0: load-bearing pipeline input[{idx}] is out of domain"),
                "Query inside the provider's declared domain, or extend the domain with new evidence.",
            ));
        }
        if inp.no_claim || !inp.uncertainty_stated {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!(
                    "GR-0: load-bearing pipeline input[{idx}] has NoClaim or Unstated uncertainty"
                ),
                "State finite uncertainty on every load-bearing pipeline input (A6).",
            ));
        }
    }
    Ok(())
}

/// Exact six-axis + node + claim-binding + policy-fingerprint check for an [`EndpointValidation`]
/// receipt (BD-459.02; GR-8, NL-70, PD-172). Exact and deterministic (`cross-isa`).
pub fn check_endpoint_scope(
    validation: &EndpointValidation,
    claim_id: ClaimId,
    active_policy_fingerprint: [u8; 32],
    query: &EndpointQueryContext<'_>,
) -> std::result::Result<[u8; 32], EndpointScopeMismatch> {
    let digest = validation
        .verify_binding(claim_id)
        .map_err(|refusal| EndpointScopeMismatch {
            axis: ScopeMismatchAxis::ClaimBinding,
            refusal,
            companion_code: None,
        })?;
    if !query.is_endpoint_node {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::ComponentNode,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation for {} cannot be reused on a pipeline component node (NL-70, PD-172)",
                    validation.endpoint.as_str()
                ),
                "Use the component's own grants or admit the component independently.",
            ),
            companion_code: None,
        });
    }
    if validation.policy_fingerprint != active_policy_fingerprint {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::PolicyFingerprint,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation policy_fingerprint b3:{} != active policy b3:{} (INV-CLM-71)",
                    hex32(&validation.policy_fingerprint),
                    hex32(&active_policy_fingerprint)
                ),
                "Re-admit the EndpointValidation under the active permission policy fingerprint.",
            ),
            companion_code: None,
        });
    }
    if validation.pipeline_digest != query.pipeline_digest {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::PipelineDigest,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation pipeline_digest b3:{} != queried pipeline b3:{} (PD-172)",
                    hex32(&validation.pipeline_digest),
                    hex32(&query.pipeline_digest)
                ),
                "Re-validate the modified frozen pipeline for the target endpoint.",
            ),
            companion_code: None,
        });
    }
    if &validation.endpoint != query.endpoint {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::Endpoint,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation bound to endpoint {:?} != queried {:?} (PD-172)",
                    validation.endpoint.as_str(),
                    query.endpoint.as_str()
                ),
                "Re-validate the pipeline for the queried endpoint.",
            ),
            companion_code: None,
        });
    }
    if !validation.loss.canonical_eq(query.loss) {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::Loss,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation loss ({}, {}, {}) != queried ({}, {}, {})",
                    validation.loss.kind(),
                    validation.loss.tolerance(),
                    validation.loss.units(),
                    query.loss.kind(),
                    query.loss.tolerance(),
                    query.loss.units()
                ),
                "Re-validate the pipeline under the queried loss specification.",
            ),
            companion_code: None,
        });
    }
    if &validation.population != query.population {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::Population,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation population {:?} ({}) != queried {:?} ({}) — broader or different population refused (PD-172)",
                    validation.population.label(),
                    validation.population.frame().display(),
                    query.population.label(),
                    query.population.frame().display()
                ),
                "Restrict query to the bound population or run new endpoint validation covering the queried population.",
            ),
            companion_code: None,
        });
    }
    if !validation.guarantee.covers_selection(query.selection_policy) {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::SelectionPolicy,
            refusal: Refusal {
                code: RefusalCode::EndpointScope,
                reason: format!(
                    "EndpointValidation PredictiveGuarantee {} does not cover queried SelectionPolicy {} \
                     (companion refusal: FCHEM-CLM-SELECTION-NOT-COVERED; INV-CLM-72, NL-71)",
                    validation.guarantee.id().display(),
                    query.selection_policy.digest_b3()
                ),
                next_actions: vec![
                    "FCHEM-CLM-SELECTION-NOT-COVERED: run new endpoint validation covering the queried SelectionPolicy (or prospective selected-candidate confirmation)."
                        .to_owned(),
                ],
            },
            companion_code: Some(RefusalCode::SelectionNotCovered),
        });
    }
    if validation.protocol != query.protocol {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::Protocol,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation protocol {} != queried {}",
                    validation.protocol.display(),
                    query.protocol.display()
                ),
                "Re-validate the frozen pipeline under the queried protocol.",
            ),
            companion_code: None,
        });
    }
    if validation.risk_contract != query.risk_contract {
        return Err(EndpointScopeMismatch {
            axis: ScopeMismatchAxis::RiskContract,
            refusal: endpoint_scope_refusal(
                format!(
                    "EndpointValidation risk_contract {} != queried {}",
                    validation.risk_contract.display(),
                    query.risk_contract.display()
                ),
                "Re-validate the frozen pipeline under the queried validity/risk contract.",
            ),
            companion_code: None,
        });
    }
    Ok(digest)
}

pub(crate) fn endpoint_scope_refusal(reason: String, fix: &str) -> Refusal {
    Refusal::new(RefusalCode::EndpointScope, reason, fix)
}

#[allow(clippy::too_many_arguments)]
fn compute_endpoint_claim_digest(
    pipeline_digest: [u8; 32],
    endpoint_claim: ClaimId,
    endpoint: &EndpointId,
    loss: &LossSpec,
    population: &PopulationScope,
    guarantee: &PredictiveGuarantee,
    protocol: ProtocolRef,
    risk_contract: RiskContractDigest,
    policy_fingerprint: [u8; 32],
    endpoint_rung: &EvidenceRung,
    threshold_spec: &EndpointThresholdSpec,
) -> [u8; 32] {
    let mut e = Encoder::new();
    e.raw(&pipeline_digest);
    e.raw(endpoint_claim.as_bytes());
    e.str_field(endpoint.as_str());
    e.str_field(loss.kind());
    e.field(&loss.tolerance().to_bits());
    e.str_field(loss.units());
    e.field(&population.frame());
    e.str_field(population.label());
    e.field(&(population.strata().len() as u64));
    for stratum in population.strata() {
        e.str_field(stratum);
    }
    e.field(&guarantee.id());
    e.field(&protocol);
    e.raw(risk_contract.as_bytes());
    e.raw(&policy_fingerprint);
    match endpoint_rung {
        EvidenceRung::N => e.field(&0u8),
        EvidenceRung::E0 => e.field(&1u8),
        EvidenceRung::E1 { blind_set, score } => {
            e.field(&2u8);
            e.field(blind_set);
            e.field(score);
        }
        EvidenceRung::V { regime, dataset } => {
            e.field(&3u8);
            encode_domain(&mut e, regime);
            e.field(dataset);
        }
    }
    e.str_field(threshold_spec.endpoint_key().as_str());
    match threshold_spec.threshold() {
        None => e.field(&0u8),
        Some(t) => {
            e.field(&1u8);
            e.field(&t.to_bits());
        }
    }
    e.field(&threshold_spec.margin().to_bits());
    match threshold_spec.risk_target() {
        RiskTarget::ModelFree => e.field(&0u8),
        RiskTarget::Statistical(arm) => {
            e.field(&1u8);
            e.field(&arm.p0().to_bits());
            e.field(&arm.alpha().to_bits());
            e.field(&arm.min_pairs());
        }
    }
    e.field(&threshold_spec.enclosure().0.to_bits());
    e.field(&threshold_spec.enclosure().1.to_bits());
    *fs_blake3::hash_domain(ENDPOINT_VALIDATION_DOMAIN, &e.finish()).as_bytes()
}

fn hex32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

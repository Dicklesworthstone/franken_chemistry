//! Role-, root-, and rights-based `place` eligibility (BD-557.03; §6.7, §32.7 item 4, §32.8 NL-05/NL-08,
//! §33.7, §34.7, §36.8, NL-07, NL-10, INV-CLM-13, INV-CLM-70, INV-DATA-161, OPEN-OWN-03).
//!
//! Destination eligibility is computed as the intersection of what the root and every step on the load-bearing
//! provenance chain admit (never a minimum over a use order; appending a step never widens the set), combined
//! with §32.7 item 4's partition-role rules and §33.7 `RightsRecord` purpose checks.

use crate::identity::{
    ChainRoot, DependenceGroupId, MeasurementModelRef, RootEvidenceCap, admit_chain_root,
};
use crate::licence::LicenseTier;
use crate::pack::{PackRole, Sidecar};
use crate::refusal::{Refusal, Result, Rule};
use crate::rights::{
    Date, FreezeLatch, GrantDecision, Purpose, RightsRecord, UseContext, evaluate_use,
    meet_grants, narrower_tier, tier_of,
};
use fchem_claim::budget::{BudgetUnit, CompiledBudget, DerivedTerm, SourceGraph, compile_derived};
use fchem_claim::origin::OriginClass;
use std::collections::BTreeSet;

/// The four local §32.7 item 4 storage destinations (OPEN-OWN-03 default; `UpstreamStaging` out of scope).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Destination {
    /// Physical observations and measured-derived extractions (`data/chemdb`).
    Chemdb,
    /// Calibrated constitutive cards fit to chemdb observations (`data/chemdb/models/`).
    ChemdbModels,
    /// Role-bound latent-state inferences on authenticated-root chains (`data/inferred/`).
    Inferred,
    /// Computed transient / forward-prediction packs with NL-08 sidecars (`ledger/computed`).
    LedgerComputed,
}

impl Destination {
    pub const ALL: [Self; 4] = [
        Self::Chemdb,
        Self::ChemdbModels,
        Self::Inferred,
        Self::LedgerComputed,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chemdb => "Chemdb",
            Self::ChemdbModels => "ChemdbModels",
            Self::Inferred => "Inferred",
            Self::LedgerComputed => "LedgerComputed",
        }
    }

    /// Relative workspace partition path under OPEN-OWN-03's unanswered default (§32.7).
    pub const fn partition_path(self) -> &'static str {
        match self {
            Self::Chemdb => "data/chemdb",
            Self::ChemdbModels => "data/chemdb/models/",
            Self::Inferred => "data/inferred/",
            Self::LedgerComputed => "ledger/computed",
        }
    }

    /// §33.7 `Purpose` checked against the `RightsRecord` for this destination.
    pub const fn required_purpose(self) -> Purpose {
        match self {
            Self::Chemdb | Self::ChemdbModels | Self::Inferred => Purpose::Retain,
            Self::LedgerComputed => Purpose::Compute,
        }
    }
}

/// The six §36.8 transformation roles deciding evidence eligibility and storage destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TransformRole {
    Acquisition,
    InstrumentCorrection,
    ObservableExtraction,
    ConstitutiveFit,
    LatentStateInference,
    ForwardPrediction,
}

impl TransformRole {
    pub const ALL: [Self; 6] = [
        Self::Acquisition,
        Self::InstrumentCorrection,
        Self::ObservableExtraction,
        Self::ConstitutiveFit,
        Self::LatentStateInference,
        Self::ForwardPrediction,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Acquisition => "acquisition",
            Self::InstrumentCorrection => "instrument-correction",
            Self::ObservableExtraction => "observable-extraction",
            Self::ConstitutiveFit => "constitutive-fit",
            Self::LatentStateInference => "latent-state-inference",
            Self::ForwardPrediction => "forward-prediction",
        }
    }
}

/// Receipt kind attached to a step (a run, fit or extraction receipt is never by itself a refusal; INV-DATA-94).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepReceiptKind {
    IngestReceipt,
    ExtractionReceipt,
    FitReceipt,
    RunReceipt,
}

/// Root offered for a provenance chain (§32.7 item 4, §36.8, G-DATA-02).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OfferedChainRoot {
    /// Authenticated physical/reported/evaluated root (§36.8 `ChainRoot`).
    Authenticated(ChainRoot),
    /// Simulation / workflow run receipt (never enters `Chemdb`, `ChemdbModels`, or `Inferred`).
    RunReceipt([u8; 32]),
    /// Synthetic virtual specimen (never enters `Chemdb`, `ChemdbModels`, or `Inferred`).
    VirtualSpecimen([u8; 32]),
    /// Shadow Lab world (never enters `Chemdb`, `ChemdbModels`, or `Inferred`).
    ShadowWorld(String),
    /// Rootless handbook / review `SecondaryCompilation` (never enters `Chemdb`).
    RootlessSecondaryCompilation,
}

/// Required role-bound metadata on a [`TransformRole::LatentStateInference`] step (INV-DATA-161).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LatentInferenceSpec {
    pub equation: String,
    pub input_digests: Vec<[u8; 32]>,
    pub group: DependenceGroupId,
}

/// One step on a provenance chain (§36.8).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChainStep {
    pub role: TransformRole,
    pub receipt: StepReceiptKind,
    pub measurement_model: Option<MeasurementModelRef>,
    pub uncertainty_stated: bool,
    pub latent: Option<LatentInferenceSpec>,
}

impl ChainStep {
    /// Destinations this single step allows downstream. Intersecting across steps is strictly monotone
    /// non-increasing as steps are appended (NL-07, INV-CLM-70, R4 review).
    pub fn admitted_destinations(&self, primary_event_groups: &[DependenceGroupId]) -> BTreeSet<Destination> {
        let mut set = BTreeSet::new();
        set.insert(Destination::LedgerComputed);
        match self.role {
            TransformRole::Acquisition
            | TransformRole::InstrumentCorrection
            | TransformRole::ObservableExtraction => {
                if self.measurement_model.is_some() && self.uncertainty_stated {
                    set.insert(Destination::Chemdb);
                    set.insert(Destination::ChemdbModels);
                    set.insert(Destination::Inferred);
                }
            }
            TransformRole::ConstitutiveFit => {
                set.insert(Destination::ChemdbModels);
            }
            TransformRole::LatentStateInference => {
                if let Some(spec) = &self.latent
                    && !spec.equation.trim().is_empty()
                    && !spec.input_digests.is_empty()
                    && !primary_event_groups.is_empty()
                    && primary_event_groups.iter().all(|g| *g == spec.group)
                {
                    set.insert(Destination::Inferred);
                }
            }
            TransformRole::ForwardPrediction => {}
        }
        set
    }
}

/// A load-bearing provenance chain evaluated by `place`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceChain {
    pub root: OfferedChainRoot,
    pub primary_event_groups: Vec<DependenceGroupId>,
    pub steps: Vec<ChainStep>,
}

impl ProvenanceChain {
    /// Destinations the root alone permits.
    pub fn root_admitted_destinations(&self) -> BTreeSet<Destination> {
        let mut set = BTreeSet::new();
        set.insert(Destination::LedgerComputed);
        if let OfferedChainRoot::Authenticated(root) = &self.root
            && admit_chain_root(Some(root), &self.primary_event_groups).is_ok()
        {
            set.insert(Destination::Chemdb);
            set.insert(Destination::ChemdbModels);
            set.insert(Destination::Inferred);
        }
        set
    }

    /// Exact intersection of the root's and every step's admitted destination sets (NL-07, INV-CLM-70).
    /// Appending any step can only remove elements from this set, never add one.
    pub fn step_intersection_destinations(&self) -> BTreeSet<Destination> {
        if self.steps.is_empty() {
            return BTreeSet::new();
        }
        let mut acc = self.root_admitted_destinations();
        for step in &self.steps {
            let allowed = step.admitted_destinations(&self.primary_event_groups);
            acc.retain(|d| allowed.contains(d));
        }
        acc
    }

    pub fn has_role(&self, role: TransformRole) -> bool {
        self.steps.iter().any(|s| s.role == role)
    }

    pub fn is_pure_observation_chain(&self) -> bool {
        !self.steps.is_empty()
            && self.steps.iter().all(|s| {
                matches!(
                    s.role,
                    TransformRole::Acquisition
                        | TransformRole::InstrumentCorrection
                        | TransformRole::ObservableExtraction
                )
            })
    }
}

/// Validation authority cap assigned by `place` (§32.7 item 4, §34.6, §34.7, INV-DATA-161).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValidationCap {
    /// Physical observation in `Chemdb` (capped by `RootEvidenceCap`: ER-V for `LabAcquisition`, ER-E1 otherwise).
    DirectPhysical(RootEvidenceCap),
    /// Calibrated constitutive model card in `ChemdbModels`; never an observation (NL-10).
    CalibratedModelOnly,
    /// Role-bound latent-state inference in `Inferred`; validates ONLY as `IndirectUnderModel` (§34.7, INV-DATA-161).
    IndirectUnderModel,
    /// Computed transient pack in `LedgerComputed`; never physical evidence (NL-08).
    ComputedOnly,
}

/// Candidate record offered to `check_place_eligibility`.
pub struct PlacementCandidate<'a> {
    pub chain: &'a ProvenanceChain,
    pub origin: OriginClass,
    pub pack_role: PackRole,
    /// `fchem.sidecar.v1` bytes (required for `LedgerComputed`, NL-08).
    pub sidecar: Option<&'a str>,
    /// Governing `RightsRecord` for this record (checked via BD-550.02 `evaluate_use`).
    pub rights: &'a RightsRecord,
    /// For `ConstitutiveFit` cards (NL-10): upstream chemdb observation input `RightsRecord`s.
    pub input_rights: &'a [&'a RightsRecord],
    /// Evaluation date and use scope for `RightsRecord` purpose checking.
    pub as_of: Date,
    pub commercial: bool,
    pub internal: bool,
    pub freeze: Option<&'a FreezeLatch>,
}

/// Result of admitting a record to a [`Destination`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacementDecision {
    pub destination: Destination,
    pub partition_path: &'static str,
    pub validation_cap: ValidationCap,
    pub effective_tier: LicenseTier,
    pub grant: GrantDecision,
}

fn role_dest_refusal(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(Rule::RoleDestination, reason, repair)
}

/// Compute the NL-10 most restrictive licence tier of a fitted card's inputs (§33.2, §36).
pub fn fitted_card_tier(inputs: &[&RightsRecord], as_of: Date) -> LicenseTier {
    let Some((first, rest)) = inputs.split_first() else {
        return LicenseTier::QuarantinedNoRedistribute;
    };
    let mut acc = tier_of(first, as_of);
    for r in rest {
        acc = narrower_tier(acc, tier_of(r, as_of));
    }
    acc
}

/// Check rights for `dest` and evaluate full §32.7 item 4 placement eligibility (BD-557.03).
pub fn check_place_eligibility(
    cand: &PlacementCandidate<'_>,
    dest: Destination,
) -> Result<PlacementDecision> {
    let purpose = dest.required_purpose();
    let ctx = UseContext {
        purpose,
        commercial: cand.commercial,
        internal: cand.internal,
        named_scope: None,
        as_of: cand.as_of,
    };
    let grant = evaluate_use(cand.rights, &ctx, cand.freeze)?;

    // Step-intersection check (NL-07, INV-CLM-70): every step and the root must admit `dest`.
    if cand.chain.steps.is_empty() {
        return Err(role_dest_refusal(
            format!("empty provenance chain cannot be placed in {}", dest.as_str()),
            "supply at least one typed ProvenanceStep with its ChainRoot",
        ));
    }
    let intersected = cand.chain.step_intersection_destinations();
    if !intersected.contains(&dest) {
        return Err(role_dest_refusal(
            format!(
                "provenance chain root/steps bar destination {} (step intersection admits {:?})",
                dest.as_str(),
                intersected
            ),
            "route the record to a destination admitted by its root and every transformation step",
        ));
    }

    match dest {
        Destination::Chemdb => {
            let OfferedChainRoot::Authenticated(root) = &cand.chain.root else {
                return Err(role_dest_refusal(
                    "Chemdb requires an authenticated ChainRoot (LabAcquisition, ReportedEvent, or EvaluatedReference)",
                    "supply an authenticated ChainRoot; run, virtual-specimen, Shadow and rootless records go to LedgerComputed only",
                ));
            };
            let root_cap = admit_chain_root(Some(root), &cand.chain.primary_event_groups)?;
            if !cand.chain.is_pure_observation_chain() {
                return Err(role_dest_refusal(
                    "Chemdb admits only Acquisition, InstrumentCorrection and ObservableExtraction steps",
                    "place ConstitutiveFit cards in ChemdbModels, LatentStateInference in Inferred, and ForwardPrediction in LedgerComputed",
                ));
            }
            Ok(PlacementDecision {
                destination: dest,
                partition_path: dest.partition_path(),
                validation_cap: ValidationCap::DirectPhysical(root_cap),
                effective_tier: tier_of(cand.rights, cand.as_of),
                grant,
            })
        }
        Destination::ChemdbModels => {
            if !cand.chain.has_role(TransformRole::ConstitutiveFit) {
                return Err(role_dest_refusal(
                    "ChemdbModels admits ConstitutiveFit cards only, never an observation (NL-05, §32.7 item 4)",
                    "place observations in Chemdb, or supply a ConstitutiveFit card with origin=Calibrated and role=calibrated-model",
                ));
            }
            if cand.origin != OriginClass::Calibrated || cand.pack_role != PackRole::CalibratedModel
            {
                return Err(role_dest_refusal(
                    format!(
                        "ChemdbModels requires origin=Calibrated and role=calibrated-model (got origin={}, role={})",
                        cand.origin.as_str(),
                        cand.pack_role.as_str()
                    ),
                    "bind origin=Calibrated and role=calibrated-model in the seal (NL-10)",
                ));
            }
            // NL-10: fitted card holds only grants its inputs support (respecting freeze, expiry, and use scope)
            // and takes the most restrictive input tier.
            let effective_tier = if cand.input_rights.is_empty() {
                tier_of(cand.rights, cand.as_of)
            } else {
                for inp in cand.input_rights {
                    let _ = evaluate_use(inp, &ctx, cand.freeze)?;
                }
                let met = meet_grants(cand.input_rights);
                let Some(met_grant) = met.get(&purpose) else {
                    return Err(Refusal::new(
                        Rule::RightsPurpose,
                        format!(
                            "fitted card inputs do not jointly support purpose {} (NL-10)",
                            purpose.as_str()
                        ),
                        "ensure every input RightsRecord grants the required purpose",
                    ));
                };
                if met_grant
                    .conditions
                    .iter()
                    .any(|c| matches!(c, crate::rights::Condition::Expiry(d) if ctx.as_of >= *d))
                    || !met_grant
                        .all_scopes()
                        .all(|sc| crate::rights::eval::scope_allows(sc, &ctx))
                {
                    return Err(Refusal::new(
                        Rule::RightsPurpose,
                        format!(
                            "fitted card inputs' joint grant for {} does not cover requested commercial/internal use at {} (NL-10)",
                            purpose.as_str(),
                            ctx.as_of
                        ),
                        "restrict placement to a use context covered by every input RightsRecord",
                    ));
                }
                narrower_tier(
                    tier_of(cand.rights, cand.as_of),
                    fitted_card_tier(cand.input_rights, cand.as_of),
                )
            };
            Ok(PlacementDecision {
                destination: dest,
                partition_path: dest.partition_path(),
                validation_cap: ValidationCap::CalibratedModelOnly,
                effective_tier,
                grant,
            })
        }
        Destination::Inferred => {
            if !cand.chain.has_role(TransformRole::LatentStateInference) {
                return Err(role_dest_refusal(
                    "Inferred admits role-bound LatentStateInference records only, never an observation (NL-05, §32.7 item 4)",
                    "place observations in Chemdb, or supply a role-bound LatentStateInference record with equation, inputs and shared DependenceGroupId",
                ));
            }
            Ok(PlacementDecision {
                destination: dest,
                partition_path: dest.partition_path(),
                validation_cap: ValidationCap::IndirectUnderModel,
                effective_tier: tier_of(cand.rights, cand.as_of),
                grant,
            })
        }
        Destination::LedgerComputed => {
            let Some(raw_sidecar) = cand.sidecar else {
                return Err(role_dest_refusal(
                    "LedgerComputed requires a fchem.sidecar.v1 binding origin, role, wire_version and input_selection (NL-08)",
                    "attach a canonical fchem.sidecar.v1 naming the run receipt and input selection",
                ));
            };
            let sc = Sidecar::parse(raw_sidecar).map_err(|e| {
                role_dest_refusal(
                    format!("LedgerComputed sidecar invalid: {}", e.reason),
                    "regenerate a canonical fchem.sidecar.v1 binding origin, role, wire_version and input_selection",
                )
            })?;
            if sc.origin != cand.origin
                || sc.wire_version == 0
                || sc.input_selection.trim().is_empty()
                || sc.input_selection == "-"
            {
                return Err(role_dest_refusal(
                    "LedgerComputed sidecar must match origin, have wire_version >= 1, and bind input_selection (NL-08)",
                    "bind origin, role, wire_version and input_selection in fchem.sidecar.v1",
                ));
            }
            Ok(PlacementDecision {
                destination: dest,
                partition_path: dest.partition_path(),
                validation_cap: ValidationCap::ComputedOnly,
                effective_tier: tier_of(cand.rights, cand.as_of),
                grant,
            })
        }
    }
}

/// Kind of `Measured` record consumer checked by [`check_measured_use`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeasuredUseKind {
    /// Physical reference / observation consumer (K-OBS; refuses `FCHEM-DATA-ROLE-DESTINATION`).
    ReferenceOrObservation,
    /// Measured anchor consumer (INV-CLM-13; refuses `FCHEM-CLM-MISSING-ANCHOR`).
    Anchor,
}

/// Enforce INV-DATA-161 & INV-CLM-13: every use needing a `Measured` record refuses any chain carrying
/// `LatentStateInference` (or lacking an authenticated observation chain). Anchors refuse
/// `FCHEM-CLM-MISSING-ANCHOR`.
pub fn check_measured_use(
    chain: &ProvenanceChain,
    use_kind: MeasuredUseKind,
) -> Result<RootEvidenceCap> {
    if chain.has_role(TransformRole::LatentStateInference) {
        return Err(match use_kind {
            MeasuredUseKind::Anchor => Refusal::new(
                Rule::MissingAnchor,
                "anchor use refused: chain carries LatentStateInference (INV-CLM-13, INV-DATA-161)",
                "supply a Measured physical observation chain without LatentStateInference as the anchor",
            ),
            MeasuredUseKind::ReferenceOrObservation => role_dest_refusal(
                "Measured use refused: chain carries LatentStateInference (validates only as IndirectUnderModel; INV-DATA-161)",
                "use a Measured acquisition/correction/extraction chain, or route through IndirectUnderModel",
            ),
        });
    }
    if !chain.step_intersection_destinations().contains(&Destination::Chemdb)
        || !chain.is_pure_observation_chain()
    {
        return Err(match use_kind {
            MeasuredUseKind::Anchor => Refusal::new(
                Rule::MissingAnchor,
                "anchor use refused: chain is not an authenticated physical observation chain (INV-CLM-13)",
                "supply an authenticated physical observation chain with stated measurement model and uncertainty",
            ),
            MeasuredUseKind::ReferenceOrObservation => role_dest_refusal(
                "Measured use refused: chain is not eligible for Chemdb",
                "supply an authenticated Acquisition/InstrumentCorrection/ObservableExtraction chain",
            ),
        });
    }
    let OfferedChainRoot::Authenticated(root) = &chain.root else {
        unreachable!("Chemdb intersection guarantees Authenticated root");
    };
    admit_chain_root(Some(root), &chain.primary_event_groups)
}

/// Destinations whose required §33.7 `Purpose` is granted by `rights` at `as_of`.
pub fn rights_admitted_destinations(
    rights: &RightsRecord,
    as_of: Date,
    commercial: bool,
    internal: bool,
    freeze: Option<&FreezeLatch>,
) -> BTreeSet<Destination> {
    let mut set = BTreeSet::new();
    for dest in Destination::ALL {
        let ctx = UseContext {
            purpose: dest.required_purpose(),
            commercial,
            internal,
            named_scope: None,
            as_of,
        };
        if evaluate_use(rights, &ctx, freeze).is_ok() {
            set.insert(dest);
        }
    }
    set
}

/// Intersection of root, every step, and rights-admitted destinations (NL-07, INV-CLM-70).
pub fn eligible_destinations_with_rights(
    chain: &ProvenanceChain,
    rights: &RightsRecord,
    as_of: Date,
    commercial: bool,
    internal: bool,
    freeze: Option<&FreezeLatch>,
) -> BTreeSet<Destination> {
    let rights_set = rights_admitted_destinations(rights, as_of, commercial, internal, freeze);
    chain
        .step_intersection_destinations()
        .into_iter()
        .filter(|d| rights_set.contains(d))
        .collect()
}

/// Propagate chain inputs' uncertainty through the §6.7 joint source-graph compiler (BD-452.02),
/// counting any shared calibration source exactly once across all steps and inputs.
pub fn propagate_chain_uncertainty(
    graph: &SourceGraph,
    terms: &[DerivedTerm],
    target_output_unit: &BudgetUnit,
) -> std::result::Result<CompiledBudget, fchem_claim::refusal::Refusal> {
    compile_derived(graph, terms, target_output_unit)
}

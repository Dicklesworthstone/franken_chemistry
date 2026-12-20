//! Transformation-role provenance steps, §36.8 role table, and origin map (plan §6.0 rule 5, §32.7 item 4,
//! §36.8, ADR-094; BD-557.01; R3X review, D11; R6X review, ED-10).
//!
//! Provenance is a graph of [`ProvenanceStep`]s: the step's [`TransformRole`], not the claim's three-valued
//! origin field alone, determines admissibility and storage destination, while the immutable origin stays the
//! root's.

use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Id, IdKind};
use fs_blake3::ContentHash;

use crate::observation::ObservationRef;
use crate::observation::measurement::MeasurementModel;
use crate::refusal::{Refusal, Result};
use crate::{Hash32, undecodable};

macro_rules! prov_id {
    ($(#[$doc:meta])* $kind:ident, $tag:literal, $alias:ident) => {
        #[doc(hidden)]
        #[derive(Debug)]
        pub enum $kind {}

        impl IdKind for $kind {
            const KIND: &'static str = $tag;
        }

        $(#[$doc])*
        pub type $alias = Id<$kind>;
    };
}

prov_id!(
    /// Canonical identity of a [`ProvenanceStep`] (§36.8).
    ProvenanceStepKind,
    "provenance-step",
    ProvenanceStepId
);
prov_id!(
    /// Identity of a raw `AnalyticalRecord` (§35, §36.8).
    AnalyticalRecordKind,
    "analytical-record",
    AnalyticalRecordId
);
prov_id!(
    /// Identity of a constitutive or property card input to a [`ProvenanceStep`] (§36.8).
    CardRefKind,
    "card-ref",
    CardRefId
);
prov_id!(
    /// Content-addressed reference to a [`MeasurementModel`] (§8.4, §36.8).
    MeasurementModelRefKind,
    "measurement-model",
    MeasurementModelRef
);
prov_id!(
    /// Content-addressed reference to a registered assumption (§36.8).
    AssumptionKind,
    "assumption",
    AssumptionId
);

/// Derive a content-addressed [`MeasurementModelRef`] from a validated [`MeasurementModel`].
#[must_use]
pub fn measurement_model_ref(model: &MeasurementModel) -> MeasurementModelRef {
    MeasurementModelRef::from_full_bytes(model.canonical_content_hash().0)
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

    #[must_use]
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

    const fn tag(self) -> u8 {
        match self {
            Self::Acquisition => 1,
            Self::InstrumentCorrection => 2,
            Self::ObservableExtraction => 3,
            Self::ConstitutiveFit => 4,
            Self::LatentStateInference => 5,
            Self::ForwardPrediction => 6,
        }
    }

    fn from_tag(tag: u8) -> fchem_elements::Result<Self> {
        Self::ALL
            .into_iter()
            .find(|r| r.tag() == tag)
            .ok_or_else(|| codec::malformed(&format!("unknown TransformRole tag {tag}")))
    }

    /// Look up this role's normative §36.8 role-table row (evidence eligibility, destination, receipt kind,
    /// and ED-10 no-silent-scoring guard).
    #[must_use]
    pub const fn role_table_entry(self) -> RoleTableEntry {
        match self {
            Self::Acquisition => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::IngestReceipt,
                output_origin_summary: "Measured",
                may_serve_as_physical_evidence: EvidenceEligibility::PhysicalEvidence,
                destination: RoleDestination::EvidenceOrChemdbByRights,
                ed10_no_silent_scoring: false,
            },
            Self::InstrumentCorrection => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::ExtractionReceipt,
                output_origin_summary: "Measured (correction and uncertainty explicit)",
                may_serve_as_physical_evidence: EvidenceEligibility::PhysicalEvidenceWithCorrection,
                destination: RoleDestination::EvidenceOrChemdbByRights,
                ed10_no_silent_scoring: false,
            },
            Self::ObservableExtraction => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::ExtractionReceipt,
                output_origin_summary: "Measured-derived",
                may_serve_as_physical_evidence: EvidenceEligibility::PhysicalEvidenceWithinMeasurementModel,
                destination: RoleDestination::DataChemdb,
                ed10_no_silent_scoring: false,
            },
            Self::ConstitutiveFit => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::FitReceipt,
                output_origin_summary: "Calibrated model",
                may_serve_as_physical_evidence: EvidenceEligibility::NeverPhysicalEvidence,
                destination: RoleDestination::DataChemdbModels,
                ed10_no_silent_scoring: true,
            },
            Self::LatentStateInference => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::RunReceipt,
                output_origin_summary: "Inferred under stated model",
                may_serve_as_physical_evidence: EvidenceEligibility::IndirectUnderModelOnly,
                destination: RoleDestination::DataInferredRoleBound,
                ed10_no_silent_scoring: true,
            },
            Self::ForwardPrediction => RoleTableEntry {
                role: self,
                expected_receipt_kind: StepReceiptKind::RunReceipt,
                output_origin_summary: "Computed",
                may_serve_as_physical_evidence: EvidenceEligibility::NeverEvidence,
                destination: RoleDestination::LedgerComputedOnly,
                ed10_no_silent_scoring: false,
            },
        }
    }

    /// Map this role and provenance context to the three-valued §6.3 / §36.8 origin and its `by` actor.
    #[must_use]
    pub const fn origin_mapping(self, context: OriginContext) -> OriginMapping {
        match self {
            Self::Acquisition => OriginMapping {
                origin: MappedClaimOrigin::Measured,
                by: OriginBy::PhysicalRoot,
                seal_role_binding: None,
                requires_measurement_model: false,
            },
            Self::InstrumentCorrection => OriginMapping {
                origin: MappedClaimOrigin::Measured,
                by: OriginBy::PhysicalRoot,
                seal_role_binding: None,
                requires_measurement_model: false,
            },
            Self::ObservableExtraction => OriginMapping {
                origin: MappedClaimOrigin::Measured,
                by: OriginBy::PhysicalRoot,
                seal_role_binding: None,
                requires_measurement_model: true,
            },
            Self::ConstitutiveFit => OriginMapping {
                origin: MappedClaimOrigin::Calibrated,
                by: OriginBy::ModelSourceFitter,
                seal_role_binding: None,
                requires_measurement_model: false,
            },
            Self::LatentStateInference => match context {
                OriginContext::SourceReportedInference => OriginMapping {
                    origin: MappedClaimOrigin::Measured,
                    by: OriginBy::SourceReportedEvent,
                    seal_role_binding: Some("latent-state"),
                    requires_measurement_model: false,
                },
                OriginContext::PlanWorkflow | OriginContext::EvaluatedFittedCard | OriginContext::RungRun => {
                    OriginMapping {
                        origin: MappedClaimOrigin::Computed,
                        by: OriginBy::FrozenSection36Workflow,
                        seal_role_binding: Some("latent-state"),
                        requires_measurement_model: false,
                    }
                }
            },
            Self::ForwardPrediction => match context {
                OriginContext::EvaluatedFittedCard => OriginMapping {
                    origin: MappedClaimOrigin::Computed,
                    by: OriginBy::ModelSourceFittedCard,
                    seal_role_binding: None,
                    requires_measurement_model: false,
                },
                OriginContext::RungRun | OriginContext::PlanWorkflow | OriginContext::SourceReportedInference => {
                    OriginMapping {
                        origin: MappedClaimOrigin::Computed,
                        by: OriginBy::Rung,
                        seal_role_binding: None,
                        requires_measurement_model: false,
                    }
                }
            },
        }
    }
}

/// Physical-evidence eligibility column of the §36.8 role table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceEligibility {
    PhysicalEvidence,
    PhysicalEvidenceWithCorrection,
    PhysicalEvidenceWithinMeasurementModel,
    NeverPhysicalEvidence,
    IndirectUnderModelOnly,
    NeverEvidence,
}

/// Destination column of the §36.8 role table (§32.7 item 4; NL-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RoleDestination {
    /// `evidence/` or `data/chemdb` by rights.
    EvidenceOrChemdbByRights,
    /// `data/chemdb`.
    DataChemdb,
    /// `data/chemdb/models/`.
    DataChemdbModels,
    /// `data/inferred/` with role bound (§32.4); NEVER `data/chemdb` (NL-05).
    DataInferredRoleBound,
    /// `ledger/computed` only.
    LedgerComputedOnly,
}

impl RoleDestination {
    #[must_use]
    pub const fn path_label(self) -> &'static str {
        match self {
            Self::EvidenceOrChemdbByRights => "evidence/ or data/chemdb (by rights)",
            Self::DataChemdb => "data/chemdb",
            Self::DataChemdbModels => "data/chemdb/models/",
            Self::DataInferredRoleBound => "data/inferred/ (role-bound; never data/chemdb)",
            Self::LedgerComputedOnly => "ledger/computed",
        }
    }
}

/// Discriminant of [`StepReceipt`] (§36.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepReceiptKind {
    FitReceipt,
    ExtractionReceipt,
    RunReceipt,
    IngestReceipt,
}

/// One row of the §36.8 transformation-role table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleTableEntry {
    pub role: TransformRole,
    pub expected_receipt_kind: StepReceiptKind,
    pub output_origin_summary: &'static str,
    pub may_serve_as_physical_evidence: EvidenceEligibility,
    pub destination: RoleDestination,
    /// ED-10 (§36.8): `true` for `ConstitutiveFit` and `LatentStateInference` — never passed silently as
    /// error-free latent truth into §10.2 proper scoring without a registered `ScoringTarget` and its
    /// `scored_distribution` mode.
    pub ed10_no_silent_scoring: bool,
}

/// Three-valued §6.3 `ClaimOrigin` mapped by the §36.8 origin map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MappedClaimOrigin {
    Measured,
    Calibrated,
    Computed,
}

/// Context distinguishing source-reported inference vs this plan's workflow, and fitted-card vs rung forward runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OriginContext {
    PlanWorkflow,
    SourceReportedInference,
    EvaluatedFittedCard,
    RungRun,
}

/// The `by` producer named in the §36.8 origin map (`ModelSource::Fitter`, `ModelSource::FittedCard`, frozen §36 workflow, rung).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OriginBy {
    PhysicalRoot,
    SourceReportedEvent,
    ModelSourceFitter,
    ModelSourceFittedCard,
    FrozenSection36Workflow,
    Rung,
}

/// Result of applying the §36.8 origin map to a [`TransformRole`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginMapping {
    pub origin: MappedClaimOrigin,
    pub by: OriginBy,
    pub seal_role_binding: Option<&'static str>,
    pub requires_measurement_model: bool,
}

/// An input edge to a [`ProvenanceStep`] (§36.8: `ObservationRef`, `AnalyticalRecordId`, card, or earlier step).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepInput {
    Observation(Box<ObservationRef>),
    AnalyticalRecord(AnalyticalRecordId),
    Card(CardRefId),
    EarlierStep(ProvenanceStepId),
}

impl StepInput {
    fn encode(&self, encoder: &mut Encoder) {
        match self {
            Self::Observation(obs) => {
                encoder.field(&1u8);
                encoder.canonical(obs.as_ref());
            }
            Self::AnalyticalRecord(id) => {
                encoder.field(&2u8);
                encoder.field(id);
            }
            Self::Card(id) => {
                encoder.field(&3u8);
                encoder.field(id);
            }
            Self::EarlierStep(id) => {
                encoder.field(&4u8);
                encoder.field(id);
            }
        }
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        match tag {
            1 => Ok(Self::Observation(Box::new(decoder.canonical::<ObservationRef>()?))),
            2 => Ok(Self::AnalyticalRecord(decoder.field()?)),
            3 => Ok(Self::Card(decoder.field()?)),
            4 => Ok(Self::EarlierStep(decoder.field()?)),
            other => Err(codec::malformed(&format!("unknown StepInput tag {other}"))),
        }
    }
}

/// The receipt attesting execution of a [`ProvenanceStep`] (§36.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepReceipt {
    FitReceipt(ContentHash),
    ExtractionReceipt(ContentHash),
    RunReceipt(ContentHash),
    IngestReceipt(ContentHash),
}

impl StepReceipt {
    #[must_use]
    pub const fn kind(self) -> StepReceiptKind {
        match self {
            Self::FitReceipt(_) => StepReceiptKind::FitReceipt,
            Self::ExtractionReceipt(_) => StepReceiptKind::ExtractionReceipt,
            Self::RunReceipt(_) => StepReceiptKind::RunReceipt,
            Self::IngestReceipt(_) => StepReceiptKind::IngestReceipt,
        }
    }

    #[must_use]
    pub const fn digest(self) -> ContentHash {
        match self {
            Self::FitReceipt(h)
            | Self::ExtractionReceipt(h)
            | Self::RunReceipt(h)
            | Self::IngestReceipt(h) => h,
        }
    }

    fn encode(self, encoder: &mut Encoder) {
        let (tag, h) = match self {
            Self::FitReceipt(h) => (1u8, h),
            Self::ExtractionReceipt(h) => (2u8, h),
            Self::RunReceipt(h) => (3u8, h),
            Self::IngestReceipt(h) => (4u8, h),
        };
        encoder.field(&tag);
        encoder.field(&Hash32(h));
    }

    fn decode(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let tag: u8 = decoder.field()?;
        let Hash32(h) = decoder.field()?;
        match tag {
            1 => Ok(Self::FitReceipt(h)),
            2 => Ok(Self::ExtractionReceipt(h)),
            3 => Ok(Self::RunReceipt(h)),
            4 => Ok(Self::IngestReceipt(h)),
            other => Err(codec::malformed(&format!("unknown StepReceipt tag {other}"))),
        }
    }
}

/// One node in a transformation provenance graph (§36.8 verbatim fields; BD-557.01).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceStep {
    pub id: ProvenanceStepId,
    pub role: TransformRole,
    pub inputs: Vec<StepInput>,
    pub model: Option<MeasurementModelRef>,
    pub receipt: StepReceipt,
    pub assumptions: Vec<AssumptionId>,
    pub output: ContentHash,
}

struct StepBody<'a> {
    role: TransformRole,
    inputs: &'a [StepInput],
    model: Option<MeasurementModelRef>,
    receipt: StepReceipt,
    assumptions: &'a [AssumptionId],
    output: ContentHash,
}

impl Canonical for StepBody<'_> {
    type Kind = ProvenanceStepKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.role.tag());
        encoder.field(&(self.inputs.len() as u64));
        for inp in self.inputs {
            inp.encode(encoder);
        }
        match self.model {
            None => encoder.field(&0u8),
            Some(m) => {
                encoder.field(&1u8);
                encoder.field(&m);
            }
        }
        self.receipt.encode(encoder);
        encoder.field(&(self.assumptions.len() as u64));
        for a in self.assumptions {
            encoder.field(a);
        }
        encoder.field(&Hash32(self.output));
    }

    fn decode_fields(_decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        Err(codec::malformed("decode ProvenanceStep via ProvenanceStep::canonical_decode"))
    }
}

impl ProvenanceStep {
    /// Construct a content-addressed [`ProvenanceStep`], deriving `id` canonically from all fields.
    ///
    /// Enforces that `ObservableExtraction` binds a [`MeasurementModelRef`] (§36.8) and non-`Acquisition` steps
    /// cite at least one input.
    pub fn new(
        role: TransformRole,
        inputs: Vec<StepInput>,
        model: Option<MeasurementModelRef>,
        receipt: StepReceipt,
        assumptions: Vec<AssumptionId>,
        output: ContentHash,
    ) -> Result<Self> {
        if role != TransformRole::Acquisition && inputs.is_empty() {
            return Err(Refusal::missing(
                "step inputs",
                "Non-Acquisition ProvenanceStep must name at least one StepInput.",
            )
            .into());
        }
        if role == TransformRole::ObservableExtraction && model.is_none() {
            return Err(Refusal::missing(
                "measurement model",
                "ObservableExtraction must bind a MeasurementModelRef (§36.8).",
            )
            .into());
        }
        let body = StepBody {
            role,
            inputs: &inputs,
            model,
            receipt,
            assumptions: &assumptions,
            output,
        };
        let id = Id::of(&body);
        Ok(Self {
            id,
            role,
            inputs,
            model,
            receipt,
            assumptions,
            output,
        })
    }

    #[must_use]
    pub const fn role_table_entry(&self) -> RoleTableEntry {
        self.role.role_table_entry()
    }

    #[must_use]
    pub const fn origin_mapping(&self, context: OriginContext) -> OriginMapping {
        self.role.origin_mapping(context)
    }

    #[must_use]
    pub fn canonical_encode(&self) -> Vec<u8> {
        let mut e = Encoder::new();
        let body = StepBody {
            role: self.role,
            inputs: &self.inputs,
            model: self.model,
            receipt: self.receipt,
            assumptions: &self.assumptions,
            output: self.output,
        };
        body.encode_fields(&mut e);
        e.finish()
    }

    pub fn canonical_decode(bytes: &[u8]) -> Result<Self> {
        let mut d = Decoder::new(bytes);
        let role = TransformRole::from_tag(d.field()?)?;
        let in_count: u64 = d.field()?;
        let in_len = usize::try_from(in_count)
            .map_err(|_| codec::malformed("input count overflow"))?;
        let mut inputs = Vec::with_capacity(in_len.min(64));
        for _ in 0..in_len {
            inputs.push(StepInput::decode(&mut d)?);
        }
        let model_tag: u8 = d.field()?;
        let model = match model_tag {
            0 => None,
            1 => Some(d.field()?),
            other => {
                return Err(codec::malformed(&format!(
                    "invalid Option<MeasurementModelRef> tag {other}"
                ))
                .into());
            }
        };
        let receipt = StepReceipt::decode(&mut d)?;
        let a_count: u64 = d.field()?;
        let a_len = usize::try_from(a_count)
            .map_err(|_| codec::malformed("assumption count overflow"))?;
        let mut assumptions = Vec::with_capacity(a_len.min(64));
        for _ in 0..a_len {
            assumptions.push(d.field()?);
        }
        let Hash32(output) = d.field()?;
        d.finish()?;
        Self::new(role, inputs, model, receipt, assumptions, output).map_err(|e| undecodable(e).into())
    }
}

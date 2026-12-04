//! Competing interpretations of one unchanged specimen (BD-552.04; §30.8; INV-ID-90).
//!
//! An [`InterpretationRevision`] records a belief, its observation references and an optional predecessor. It is
//! not another specimen or another measurement. [`InterpretationStore`] keeps one canonical copy of each specimen,
//! observation and revision in `fchem-registry`'s [`RecordStore`], with typed indexes for reference checks and live
//! revisions. Inserting a revision never inserts observations and never changes a historical record.
//!
//! This module lives with `SpecimenRef` and `ObservationRef`: putting their consumer in `fchem-registry` would create
//! a registry → specimen → registry dependency cycle. It uses the existing downward edge, not another record codec.
//! At M0, evidence-unit counts are counts of distinct `ObservationRef` identities, not independent physical events
//! (§30.7; BD-555). A structure or ensemble assertion carries no property authority or completeness claim (§6.0).

use std::collections::{BTreeMap, BTreeSet};

use crate::observation::ObservationKind;
use crate::{Hash32, ObservationRef, SpecimenId, SpecimenRef};
use fchem_elements::codec::{self, Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_registry::{Error, RecordStore, Result, StructureRef};
use fs_blake3::ContentHash;

/// The full-width identity of an observation record, distinct from its wrapped fs-matdb `ObservationId`.
pub type ObservationRefId = Id<ObservationKind>;

/// Identity kind of a knowledge revision (§30.2 kind `interp`).
#[derive(Debug)]
pub enum InterpretationKind {}

impl IdKind for InterpretationKind {
    const KIND: &'static str = "interp";
}

/// The full-width identity of a knowledge revision. It never converts to a specimen identity.
///
/// ```compile_fail
/// use fchem_specimen::{InterpretationRevisionId, SpecimenId};
/// fn specimen(revision: InterpretationRevisionId) -> SpecimenId { revision }
/// ```
pub type InterpretationRevisionId = Id<InterpretationKind>;

/// A reference to a declared ensemble's complete record. The schema identifies its owning format; the digest
/// identifies its bytes. This is not a model implementation, an equivalence relation or evidence that the ensemble
/// completely specifies the material. The owner must resolve and validate the referenced record before using it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnsembleRef {
    schema: String,
    record: ContentHash,
}

fn rejected(reason: impl Into<String>) -> Error {
    Error::Rejected {
        reason: reason.into(),
    }
}

impl EnsembleRef {
    /// Bind a full record digest to its named schema: 1–128 ASCII bytes, starting with a lowercase letter and
    /// containing only lowercase letters, digits, `.`, `_`, `:`, or `-`. No schema is guessed or normalized.
    pub fn new(schema: &str, record: ContentHash) -> Result<Self> {
        let bytes = schema.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 128
            || !bytes[0].is_ascii_lowercase()
            || !bytes.iter().all(|b| {
                b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'.' | b'_' | b':' | b'-')
            })
        {
            return Err(rejected(
                "an ensemble reference needs its exact named schema (1–128 bytes of [a-z0-9._:-], starting with a \
                 letter); supply that schema and the full content hash of the ensemble record",
            ));
        }
        Ok(Self {
            schema: schema.to_owned(),
            record,
        })
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    pub const fn record(&self) -> ContentHash {
        self.record
    }
}

impl Field for EnsembleRef {
    fn encode_payload(&self, encoder: &mut Encoder) {
        encoder.str_field(&self.schema);
        encoder.field(&Hash32(self.record));
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let schema: String = decoder.field()?;
        let Hash32(record) = decoder.field()?;
        Self::new(&schema, record).map_err(crate::undecodable)
    }
}

/// The asserted structure or ensemble, kept separate from the identity of the measured object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterpretationAssertion {
    Structure(StructureRef),
    Ensemble(EnsembleRef),
}

impl Field for InterpretationAssertion {
    fn encode_payload(&self, encoder: &mut Encoder) {
        match self {
            Self::Structure(structure) => {
                encoder.field(&1u8);
                encoder.canonical(structure);
            }
            Self::Ensemble(ensemble) => {
                encoder.field(&2u8);
                encoder.field(ensemble);
            }
        }
    }

    fn decode_payload(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        match decoder.field::<u8>()? {
            1 => Ok(Self::Structure(decoder.canonical()?)),
            2 => Ok(Self::Ensemble(decoder.field()?)),
            tag => Err(codec::malformed(&format!(
                "interpretation assertion tag {tag} is neither structure (1) nor ensemble (2)"
            ))),
        }
    }
}

/// One immutable interpretation of a specimen. Observation references are a canonical set; their order does not
/// assert a new measurement order or increase the evidence count. A missing predecessor means an independent live
/// interpretation, so several alternatives can coexist. A superseded record remains retrievable unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterpretationRevision {
    subject: SpecimenId,
    assertion: InterpretationAssertion,
    evidence: Vec<ObservationRefId>,
    supersedes: Option<InterpretationRevisionId>,
}

impl InterpretationRevision {
    /// Build a record, sorting and de-duplicating its observation references. Reference existence and specimen
    /// scope are checked by [`InterpretationStore::insert_revision`], including after decoding an imported record.
    /// An empty evidence set explicitly asserts no supporting observations; it conveys no authority.
    pub fn new(
        subject: SpecimenId,
        assertion: InterpretationAssertion,
        evidence: impl IntoIterator<Item = ObservationRefId>,
        supersedes: Option<InterpretationRevisionId>,
    ) -> Self {
        Self {
            subject,
            assertion,
            evidence: evidence
                .into_iter()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            supersedes,
        }
    }

    pub const fn subject(&self) -> SpecimenId {
        self.subject
    }

    pub fn assertion(&self) -> &InterpretationAssertion {
        &self.assertion
    }

    pub fn evidence(&self) -> &[ObservationRefId] {
        &self.evidence
    }

    pub const fn supersedes(&self) -> Option<InterpretationRevisionId> {
        self.supersedes
    }

    pub fn id(&self) -> InterpretationRevisionId {
        Id::of(self)
    }
}

impl Canonical for InterpretationRevision {
    type Kind = InterpretationKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, encoder: &mut Encoder) {
        encoder.field(&self.subject);
        encoder.field(&self.assertion);
        encoder.field(&self.evidence);
        encoder.field(&self.supersedes);
    }

    fn decode_fields(decoder: &mut Decoder<'_>) -> fchem_elements::Result<Self> {
        let subject = decoder.field()?;
        let assertion = decoder.field()?;
        let evidence: Vec<ObservationRefId> = decoder.field()?;
        if evidence.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(codec::malformed(
                "interpretation evidence references are not strictly ascending and unique",
            ));
        }
        Ok(Self {
            subject,
            assertion,
            evidence,
            supersedes: decoder.field()?,
        })
    }
}

/// An append-only record store and typed indexes. Records use `fchem-registry`'s canonical store; the indexes hold
/// only IDs and are not another source of evidence. Observations must be registered independently of revisions.
/// Failed insertions leave the records, indexes, evidence count and live revision set unchanged.
///
/// Missing or cross-specimen references return `fchem_registry::Error::Rejected` with a repair in its reason;
/// §29.6 assigns no interpretation-specific refusal code. Codec errors and Sev-0 collisions retain the registry's
/// existing error types.
#[derive(Clone, Debug, Default)]
pub struct InterpretationStore {
    records: RecordStore,
    specimens: BTreeSet<SpecimenId>,
    observations: BTreeMap<ObservationRefId, SpecimenId>,
    revisions: BTreeMap<InterpretationRevisionId, SpecimenId>,
    superseded: BTreeSet<InterpretationRevisionId>,
}

impl InterpretationStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a specimen once. Re-registering identical canonical content is a no-op.
    pub fn insert_specimen(&mut self, specimen: &SpecimenRef) -> Result<SpecimenId> {
        let id = self.records.insert(specimen)?;
        self.specimens.insert(id);
        Ok(id)
    }

    /// Register an observation once, after resolving its specimen as physical. This origin check also applies to
    /// imported records: canonical observation decoding alone cannot resolve a specimen's synthetic mark. This does
    /// not interpret the specimen or make its measurement event independent of any other event (BD-555).
    pub fn insert_observation(&mut self, observation: &ObservationRef) -> Result<ObservationRefId> {
        self.require_specimen(observation.specimen())?;
        let specimen = self
            .records
            .get::<SpecimenRef>(&observation.specimen())?
            .ok_or_else(|| rejected("the observation's registered specimen record is missing"))?;
        if specimen.is_synthetic() {
            return Err(rejected(format!(
                "observation {} names synthetic specimen {}; keep simulated output as a run receipt, not physical \
                 evidence (NL-05)",
                observation.id(),
                specimen.id()
            )));
        }
        let id = self.records.insert(observation)?;
        self.observations.insert(id, observation.specimen());
        Ok(id)
    }

    /// Add one revision, preserving every predecessor and each competing branch. All referenced observations and
    /// the optional predecessor must already exist and belong to the same specimen. This API accepts no observation
    /// payload, so revisions cannot re-ingest evidence. Replaying an old revision never makes it live again.
    pub fn insert_revision(
        &mut self,
        revision: &InterpretationRevision,
    ) -> Result<InterpretationRevisionId> {
        self.require_specimen(revision.subject)?;
        for evidence in &revision.evidence {
            let subject = self.observations.get(evidence).ok_or_else(|| {
                rejected(format!(
                    "observation {evidence} is not registered; register the existing observation once before citing it"
                ))
            })?;
            if *subject != revision.subject {
                return Err(rejected(format!(
                    "observation {evidence} belongs to specimen {subject}, not {}; cite evidence of the unchanged \
                     subject specimen, without copying or relabelling it",
                    revision.subject
                )));
            }
        }
        if let Some(predecessor) = revision.supersedes {
            let subject = self.revisions.get(&predecessor).ok_or_else(|| {
                rejected(format!(
                    "predecessor {predecessor} is not registered; insert the original revision before its successor"
                ))
            })?;
            if *subject != revision.subject {
                return Err(rejected(format!(
                    "predecessor {predecessor} belongs to specimen {subject}, not {}; link a predecessor for the \
                     same specimen or record an independent interpretation",
                    revision.subject
                )));
            }
        }
        let id = self.records.insert(revision)?;
        self.revisions.insert(id, revision.subject);
        if let Some(predecessor) = revision.supersedes {
            self.superseded.insert(predecessor);
        }
        Ok(id)
    }

    fn require_specimen(&self, subject: SpecimenId) -> Result<()> {
        if self.specimens.contains(&subject) {
            Ok(())
        } else {
            Err(rejected(format!(
                "specimen {subject} is not registered; insert the original specimen before its evidence or \
                 interpretations"
            )))
        }
    }

    /// Read the original immutable specimen, not a specimen reconstructed from a newer interpretation.
    pub fn specimen(&self, id: &SpecimenId) -> Result<Option<SpecimenRef>> {
        self.records.get(id)
    }

    pub fn observation(&self, id: &ObservationRefId) -> Result<Option<ObservationRef>> {
        self.records.get(id)
    }

    pub fn revision(
        &self,
        id: &InterpretationRevisionId,
    ) -> Result<Option<InterpretationRevision>> {
        self.records.get(id)
    }

    /// Live alternatives in content-ID order. Superseding one branch leaves other alternatives live.
    pub fn live_revisions(&self, subject: SpecimenId) -> Vec<InterpretationRevisionId> {
        self.revisions
            .iter()
            .filter_map(|(id, specimen)| {
                (*specimen == subject && !self.superseded.contains(id)).then_some(*id)
            })
            .collect()
    }

    pub fn specimen_count(&self) -> usize {
        self.specimens.len()
    }

    /// Distinct stored observation records, not independent physical events (§30.7's M0 default).
    pub fn observation_count(&self) -> usize {
        self.observations.len()
    }

    /// The M0 evidence units for one specimen. Adding, superseding or replaying interpretations cannot change it.
    pub fn evidence_count(&self, subject: SpecimenId) -> usize {
        self.observations
            .values()
            .filter(|s| **s == subject)
            .count()
    }

    pub fn revision_count(&self) -> usize {
        self.revisions.len()
    }

    /// Content seal over every historical record, including superseded interpretations.
    pub fn seal(&self) -> fchem_registry::record::StoreSeal {
        self.records.seal()
    }
}

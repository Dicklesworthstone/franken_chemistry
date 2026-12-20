//! Count physical measurements, keeping their transcription and dependence separate
//! (§30.9, §33.5, ADR-091). These references confer neither rights nor admission.

use crate::{Refusal, Result, Rule};
pub use codec::SourceF64;
use codec::{Canonical, Decoder, Encoder, Field, Id, IdKind};
use fchem_claim::refs::measurement::{CodecResult, MeasurementEventKind, codec};
pub use fchem_claim::refs::measurement::{
    ExposureHistoryId, PhysicalMeasurementEventId, SpecimenId,
};
use std::collections::BTreeMap;

pub mod audit;
mod census;
pub mod chain_root;
pub mod curation;
mod groups;
mod lineage;
mod sample;
pub use census::{Adjudication, Census, Disagreement, Side, Split};
pub use chain_root::{
    ChainRoot, MeasurementModelRef, RawPayloadRef, RootEvidenceCap, admit_chain_root,
};
pub use groups::{
    DependenceGroupId, Extraction, ExtractionOccurrenceId, Groupings, Transcription,
    dependence_groups,
};
pub use lineage::{HandbookLineage, LineageSplit, RegimeCount};
pub use sample::{AuditFrame, AuditMember, AuditSample, RegisteredSample};

fn invalid(reason: &str) -> Refusal {
    Refusal::new(
        Rule::MeasurementRecord,
        reason,
        "Supply the source's stable work key, specimen, method and unit-bearing conditions. Reconcile conflicting transcriptions with the primary record.",
    )
}

fn valid(text: &str) -> bool {
    !text.is_empty() && text.trim() == text && !text.chars().any(char::is_control)
}

#[derive(Debug)]
pub enum WorkKind {}
impl IdKind for WorkKind {
    const KIND: &'static str = "work";
}

pub type SourceWorkId = Id<WorkKind>;
/// The root work that first reported this event, even when it is later reprinted.
pub type LineageKey = SourceWorkId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WorkType {
    Publication = 1,
    Report = 2,
    Thesis = 3,
    DatasetRelease = 4,
    LabNotebook = 5,
}

/// A canonical accession (including release/version when applicable), never a formatted citation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceWork {
    kind: WorkType,
    accession: String,
    derived_from: Vec<SourceWorkId>,
}

impl SourceWork {
    pub fn new(
        kind: WorkType,
        accession: &str,
        mut derived_from: Vec<SourceWorkId>,
    ) -> Result<Self> {
        if !valid(accession) {
            return Err(invalid("missing or ambiguous work accession"));
        }
        derived_from.sort_unstable();
        if derived_from.windows(2).any(|w| w[0] == w[1]) {
            return Err(invalid("duplicate derived_from edge"));
        }
        Ok(Self {
            kind,
            accession: accession.to_owned(),
            derived_from,
        })
    }

    pub fn id(&self) -> SourceWorkId {
        Id::of(self)
    }
    pub fn derived_from(&self) -> &[SourceWorkId] {
        &self.derived_from
    }
}

impl Canonical for SourceWork {
    type Kind = WorkKind;
    const VERSION: u32 = 1;

    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&(self.kind as u8));
        e.str_field(&self.accession);
        e.field(&self.derived_from);
    }

    fn decode_fields(d: &mut Decoder<'_>) -> CodecResult<Self> {
        let kind = match d.field::<u8>()? {
            1 => WorkType::Publication,
            2 => WorkType::Report,
            3 => WorkType::Thesis,
            4 => WorkType::DatasetRelease,
            5 => WorkType::LabNotebook,
            _ => return Err(codec::malformed("unknown source work kind")),
        };
        let accession: String = d.field()?;
        let parents: Vec<SourceWorkId> = d.field()?;
        if !parents.windows(2).all(|w| w[0] < w[1]) {
            return Err(codec::malformed("unordered or repeated source work edge"));
        }
        Self::new(kind, &accession, parents).map_err(|err| codec::malformed(&err.reason))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Specimen {
    Identified(SpecimenId),
    /// Local to the first reporting work.
    Label(String),
}

/// A reported condition. The exact source bits and the unit both participate in identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub value: SourceF64,
    pub unit: String,
}

impl Field for Reading {
    fn encode_payload(&self, e: &mut Encoder) {
        e.field(&self.value);
        e.str_field(&self.unit);
    }
    fn decode_payload(d: &mut Decoder<'_>) -> CodecResult<Self> {
        let value = d.field()?;
        let unit: String = d.field()?;
        if !valid(&unit) {
            return Err(codec::malformed("absent condition unit"));
        }
        Ok(Self { value, unit })
    }
}

/// An ordered exposure is part of the condition point when the source provides it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventFields {
    pub specimen: Specimen,
    pub property: String,
    pub method: String,
    pub conditions: BTreeMap<String, Reading>,
    pub history: Option<ExposureHistoryId>,
    pub replicate: u64,
    pub first_report: SourceWorkId,
}

/// One event, independently of the table locator, citation spelling or curator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalMeasurementEvent(EventFields);

impl PhysicalMeasurementEvent {
    pub fn new(fields: EventFields) -> Result<Self> {
        if matches!(&fields.specimen, Specimen::Label(label) if !valid(label))
            || !valid(&fields.property)
            || !valid(&fields.method)
            || fields.conditions.is_empty()
            || fields
                .conditions
                .iter()
                .any(|(axis, r)| !valid(axis) || !valid(&r.unit))
        {
            return Err(invalid(
                "a measurement needs an unambiguous specimen, property, method and condition point",
            ));
        }
        Ok(Self(fields))
    }
    pub fn id(&self) -> PhysicalMeasurementEventId {
        Id::of(self)
    }
    pub fn fields(&self) -> &EventFields {
        &self.0
    }
    /// The first report, before resolving any derived sources. For holdouts
    /// use [`Census::lineage_split`], which traces every upstream root.
    pub fn lineage(&self) -> SourceWorkId {
        self.0.first_report
    }
}

impl Canonical for PhysicalMeasurementEvent {
    type Kind = MeasurementEventKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        let f = &self.0;
        match &f.specimen {
            Specimen::Identified(id) => {
                e.field(&1u8);
                e.field(id);
            }
            Specimen::Label(label) => {
                e.field(&2u8);
                e.str_field(label);
            }
        }
        e.str_field(&f.property);
        e.str_field(&f.method);
        e.field(&f.conditions);
        e.field(&f.history);
        e.field(&f.replicate);
        e.field(&f.first_report);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> CodecResult<Self> {
        let specimen = match d.field::<u8>()? {
            1 => Specimen::Identified(d.field()?),
            2 => Specimen::Label(d.field()?),
            _ => return Err(codec::malformed("unknown specimen reference")),
        };
        Self::new(EventFields {
            specimen,
            property: d.field()?,
            method: d.field()?,
            conditions: d.field()?,
            history: d.field()?,
            replicate: d.field()?,
            first_report: d.field()?,
        })
        .map_err(|err| codec::malformed(&err.reason))
    }
}

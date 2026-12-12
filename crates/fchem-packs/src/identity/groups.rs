//! §30.9. An extraction is a record. A connected component is a split block.
//! Neither is a substitute for a physical event in an evidence count.

use super::{
    Canonical, CodecResult, Decoder, Encoder, Id, IdKind, PhysicalMeasurementEvent,
    PhysicalMeasurementEventId, Result, SourceWork, SourceWorkId, Specimen, SpecimenId, codec,
    invalid, valid,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub enum ExtractKind {}
impl IdKind for ExtractKind {
    const KIND: &'static str = "extract";
}
pub type ExtractionOccurrenceId = Id<ExtractKind>;

#[derive(Debug)]
pub enum GroupKind {}
impl IdKind for GroupKind {
    const KIND: &'static str = "depgroup";
}
pub type DependenceGroupId = Id<GroupKind>;

/// Source units are explicit integer ticks (for instance mK). The unsigned digitization
/// radius is in the same ticks. Neither a statistical error model nor a rounding rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extraction {
    pub publication: SourceWorkId,
    pub locator: String,
    pub extractor: String,
    pub two_key_record: [u8; 32],
    pub unit: String,
    pub digitization_radius: u128,
}

/// Each field is its own namespace. Equal spellings across fields never connect events.
/// Publication is carried separately by Extraction. Family is a split stratum, not a lab.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Groupings {
    pub repeatability: Option<String>,
    pub batch: Option<String>,
    pub lot: Option<String>,
    pub laboratory: Option<String>,
    pub calibration: Option<String>,
    pub thesis: Option<String>,
    pub copied_table: Option<String>,
    pub operator: Option<String>,
    pub pipeline: Option<String>,
    pub family: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transcription {
    pub event: PhysicalMeasurementEvent,
    pub extraction: Extraction,
    pub value: i128,
    pub groups: Groupings,
}

impl Transcription {
    pub fn occurrence(&self) -> Result<ExtractionOccurrenceId> {
        Ok(Id::of(&Occurrence::new(
            self.event.id(),
            self.extraction.clone(),
        )?))
    }
}

/// The two-key record binds the original extracted value. A second value under the
/// same occurrence key is an inconsistent record, never an additional occurrence.
#[derive(Debug)]
struct Occurrence(PhysicalMeasurementEventId, Extraction);
struct TwoKeyDigest([u8; 32]);
impl codec::Field for TwoKeyDigest {
    fn encode_payload(&self, e: &mut Encoder) {
        e.raw(&self.0);
    }
    fn decode_payload(d: &mut Decoder<'_>) -> CodecResult<Self> {
        Ok(Self(d.raw()?))
    }
}
impl Occurrence {
    fn new(event: PhysicalMeasurementEventId, extraction: Extraction) -> Result<Self> {
        if !valid(&extraction.locator) || !valid(&extraction.extractor) || !valid(&extraction.unit)
        {
            return Err(invalid("missing locator, extractor or digitization unit"));
        }
        Ok(Self(event, extraction))
    }
}

impl Canonical for Occurrence {
    type Kind = ExtractKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        let x = &self.1;
        e.field(&self.0);
        e.field(&x.publication);
        e.str_field(&x.locator);
        e.str_field(&x.extractor);
        e.field(&TwoKeyDigest(x.two_key_record));
        e.str_field(&x.unit);
        e.field(&x.digitization_radius);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> CodecResult<Self> {
        let event = d.field()?;
        let x = Extraction {
            publication: d.field()?,
            locator: d.field()?,
            extractor: d.field()?,
            two_key_record: d.field::<TwoKeyDigest>()?.0,
            unit: d.field()?,
            digitization_radius: d.field()?,
        };
        Self::new(event, x).map_err(|e| codec::malformed(&e.reason))
    }
}

struct Component(Vec<PhysicalMeasurementEventId>);
impl Canonical for Component {
    type Kind = GroupKind;
    const VERSION: u32 = 1;
    fn encode_fields(&self, e: &mut Encoder) {
        e.field(&self.0);
    }
    fn decode_fields(d: &mut Decoder<'_>) -> CodecResult<Self> {
        let ids: Vec<PhysicalMeasurementEventId> = d.field()?;
        if ids.is_empty() || !ids.windows(2).all(|w| w[0] < w[1]) {
            return Err(codec::malformed("empty or unordered dependence component"));
        }
        Ok(Self(ids))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Node<'a> {
    Event(PhysicalMeasurementEventId),
    Work(SourceWorkId),
    Specimen(SpecimenId),
    Shared(&'static str, &'a str),
}

type Graph<'a> = BTreeMap<Node<'a>, Vec<Node<'a>>>;

fn connect<'a>(graph: &mut Graph<'a>, a: Node<'a>, b: Node<'a>) {
    graph.entry(a).or_default().push(b);
    graph.entry(b).or_default().push(a);
}

/// Recompute all dependence components, including transitive ties through a work
/// with no transcriptions of its own. Only the sorted unique event IDs enter a group ID.
/// All referenced work records must be available or a missing edge could split a block.
pub fn dependence_groups(
    works: &[SourceWork],
    rows: &[Transcription],
) -> Result<BTreeMap<PhysicalMeasurementEventId, DependenceGroupId>> {
    let mut graph = Graph::new();
    let works: BTreeMap<_, _> = works.iter().map(|work| (work.id(), work)).collect();
    for (&id, work) in &works {
        for &parent in work.derived_from() {
            if !works.contains_key(&parent) {
                return Err(invalid("missing parent work in corpus"));
            }
            connect(&mut graph, Node::Work(id), Node::Work(parent));
        }
    }
    // A shared lab or another undirected connection does not establish a reprint.
    // Require a directed citation chain back to the claimed first report.
    let mut verified = BTreeSet::new();
    for row in rows {
        let id = Node::Event(row.event.id());
        let primary = row.event.lineage();
        let publication = row.extraction.publication;
        if !works.contains_key(&primary) || !works.contains_key(&publication) {
            return Err(invalid("unresolved first report or publication"));
        }
        if publication != primary && verified.insert((publication, primary)) {
            let mut pending = vec![publication];
            let mut seen = BTreeSet::new();
            while let Some(work) = pending.pop() {
                if work == primary {
                    break;
                }
                if seen.insert(work) {
                    pending.extend(works[&work].derived_from());
                }
                if pending.is_empty() {
                    return Err(invalid("copy lacks a derivation path to its first report"));
                }
            }
        }
        connect(&mut graph, id, Node::Work(primary));
        connect(&mut graph, id, Node::Work(publication));
        if let Specimen::Identified(s) = &row.event.fields().specimen {
            connect(&mut graph, id, Node::Specimen(*s));
        }
        let g = &row.groups;
        for (kind, value) in [
            ("repeatability", &g.repeatability),
            ("batch", &g.batch),
            ("lot", &g.lot),
            ("laboratory", &g.laboratory),
            ("calibration", &g.calibration),
            ("thesis", &g.thesis),
            ("table", &g.copied_table),
            ("operator", &g.operator),
            ("pipeline", &g.pipeline),
        ] {
            if let Some(key) = value {
                if !valid(key) {
                    return Err(invalid("blank shared source identifier"));
                }
                connect(&mut graph, id, Node::Shared(kind, key));
            }
        }
    }
    // Visit each adjacency list at most once. No all-pairs comparison within a lab.
    let mut result = BTreeMap::new();
    while let Some((&first, _)) = graph.first_key_value() {
        let mut pending = vec![first];
        let mut members = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if let Some(adjacent) = graph.remove(&node) {
                pending.extend(adjacent);
                if let Node::Event(id) = node {
                    members.insert(id);
                }
            }
        }
        if !members.is_empty() {
            let component = Component(members.into_iter().collect());
            let group = DependenceGroupId::of(&component);
            result.extend(component.0.into_iter().map(|id| (id, group)));
        }
    }
    Ok(result)
}

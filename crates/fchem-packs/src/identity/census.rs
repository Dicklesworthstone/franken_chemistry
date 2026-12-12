//! Count on physical events, split on whole groups. ADR-091, INV-DATA-91.
//! This is the §33.5 fallback pending UA-17. It never estimates lab effects,
//! assigns a consensus value, or grants validation.

use super::{
    DependenceGroupId, ExtractionOccurrenceId as Occurrence, PhysicalMeasurementEventId as Event,
    SourceWork, Transcription, groups::group_records, invalid, lineage::Sources, valid,
};
use crate::manifest::{MvcManifest, TypedRoot};
use crate::{Refusal, Result, Rule};
use std::collections::{BTreeMap, BTreeSet};

/// A two-key decision about two copies of one event. It records the basis of
/// equivalence and cannot turn two separate measurements into one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjudication {
    pub left: Occurrence,
    pub right: Occurrence,
    pub reviewers: [String; 2],
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Disagreement {
    pub event: Event,
    pub left: Occurrence,
    pub right: Occurrence,
}

impl Transcription {
    /// Compare like ticks only. The maximum possible distance is u128::MAX,
    /// so radii whose sum overflows always overlap, even at both i128 limits.
    pub(super) fn outside_bounds(&self, other: &Self) -> bool {
        self.value.abs_diff(other.value)
            > self
                .extraction
                .digitization_radius
                .saturating_add(other.extraction.digitization_radius)
    }
}

/// Immutable audit of a set of reported measurements. All readings remain available,
/// including a discordant pair later adjudicated equivalent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Census {
    pub(super) sources: Sources,
    groups: BTreeMap<Event, DependenceGroupId>,
    occurrences: BTreeMap<Occurrence, Transcription>,
    pub(super) row_counts: BTreeMap<Occurrence, usize>,
    alternatives: BTreeMap<Occurrence, Occurrence>,
    disagreements: Vec<Disagreement>,
    decisions: BTreeMap<(Occurrence, Occurrence), Adjudication>,
}

impl Census {
    /// Exact retranscriptions share a representative. Overlapping bounds alone never
    /// merge distinct readings. Connected equivalences use the lowest full ID as key.
    pub fn build(
        works: &[SourceWork],
        rows: &[Transcription],
        decisions: &[Adjudication],
    ) -> Result<Self> {
        let mut occurrences = BTreeMap::new();
        let mut row_counts = BTreeMap::new();
        let mut per_event: BTreeMap<Event, Vec<Occurrence>> = BTreeMap::new();
        for row in rows {
            let id = row.occurrence()?;
            *row_counts.entry(id).or_default() += 1;
            if let Some(previous) = occurrences.insert(id, row.clone()) {
                if previous != *row {
                    return Err(invalid("inconsistent records for one extraction id"));
                }
                continue;
            }
            per_event.entry(row.event.id()).or_default().push(id);
        }
        let sources = Sources::new(works);
        let groups = group_records(&sources, rows)?;
        let mut disagreements = Vec::new();
        let mut edges: BTreeMap<Occurrence, Vec<Occurrence>> = BTreeMap::new();
        for (event, mut ids) in per_event {
            ids.sort_unstable();
            let mut exact = BTreeMap::new();
            for (i, &id) in ids.iter().enumerate() {
                let row = &occurrences[&id];
                edges.entry(id).or_default();
                if let Some(peer) = exact.insert(row.value, id) {
                    edges.entry(id).or_default().push(peer);
                    edges.entry(peer).or_default().push(id);
                }
                for &peer in &ids[..i] {
                    let other = &occurrences[&peer];
                    if row.extraction.unit != other.extraction.unit {
                        return Err(invalid(
                            "incomparable units for one event; record both copies in a common exact tick",
                        ));
                    }
                    if row.outside_bounds(other) {
                        disagreements.push(Disagreement {
                            event,
                            left: peer,
                            right: id,
                        });
                    }
                }
            }
        }
        let mut reviewed = BTreeMap::new();
        for decision in decisions {
            let mut d = decision.clone();
            if d.right < d.left {
                std::mem::swap(&mut d.left, &mut d.right);
            }
            let (Some(a), Some(b)) = (occurrences.get(&d.left), occurrences.get(&d.right)) else {
                return Err(invalid("unknown occurrence in two-key decision"));
            };
            if d.left == d.right
                || a.event != b.event
                || !valid(&d.reason)
                || !d.reviewers.iter().all(|key| valid(key))
                || d.reviewers[0] == d.reviewers[1]
            {
                return Err(invalid(
                    "equivalence requires two different copies of one event, two reviewers and a reason",
                ));
            }
            d.reviewers.sort();
            edges.entry(d.left).or_default().push(d.right);
            edges.entry(d.right).or_default().push(d.left);
            if reviewed.insert((d.left, d.right), d).is_some() {
                return Err(invalid("duplicate adjudication for one pair"));
            }
        }
        let mut alternatives = BTreeMap::new();
        while let Some((&first, _)) = edges.first_key_value() {
            let mut pending = vec![first];
            while let Some(id) = pending.pop() {
                if let Some(peers) = edges.remove(&id) {
                    alternatives.insert(id, first);
                    pending.extend(peers);
                }
            }
        }
        Ok(Self {
            sources,
            groups,
            occurrences,
            row_counts,
            alternatives,
            disagreements,
            decisions: reviewed,
        })
    }

    /// Strict M1 path for an MVC slice consisting of reported events. A displayed
    /// tag alone cannot introduce evidence. Every occurrence needs a matching root,
    /// and the inventory must be complete in both directions.
    pub fn for_manifest(
        manifest: &MvcManifest,
        works: &[SourceWork],
        rows: &[Transcription],
        decisions: &[Adjudication],
    ) -> Result<Self> {
        let mut census = Self::build(works, rows, decisions)?;
        // The source rows here are MVC claims. Several may cite one occurrence.
        let mut covered = BTreeMap::new();
        for item in manifest.rows() {
            let Some(TypedRoot::ReportedEvent { event, occurrence }) = &item.typed_root else {
                return Err(invalid("expected an MVC reported-event root"));
            };
            let id = Occurrence::from_display(occurrence)
                .map_err(|_| invalid("malformed occurrence id"))?;
            let Some(record) = census.occurrences.get(&id) else {
                return Err(invalid("unresolved occurrence"));
            };
            if item.event_id.as_ref() != Some(event) || *event != record.event.id().display() {
                return Err(invalid("MVC event does not match the source transcription"));
            }
            *covered.entry(id).or_default() += 1;
        }
        if covered.len() != census.occurrences.len() || covered.is_empty() {
            return Err(invalid("empty or incomplete MVC occurrence inventory"));
        }
        census.row_counts = covered;
        Ok(census)
    }

    pub fn events(&self) -> &BTreeMap<Event, DependenceGroupId> {
        &self.groups
    }
    pub fn occurrences(&self) -> &BTreeMap<Occurrence, Transcription> {
        &self.occurrences
    }
    pub fn disagreements(&self) -> &[Disagreement] {
        &self.disagreements
    }
    pub fn adjudications(&self) -> impl Iterator<Item = &Adjudication> {
        self.decisions.values()
    }
    /// An equivalence key only. Never use its associated reading as an estimate.
    pub fn equivalence_key(&self, id: Occurrence) -> Option<Occurrence> {
        self.alternatives.get(&id).copied()
    }
    pub fn group_count(&self) -> usize {
        self.groups.values().collect::<BTreeSet<_>>().len()
    }

    /// Assign each observed event exactly once. Shared source components and
    /// declared family strata must both stay intact (INV-DATA-91).
    pub fn split(&self, requested: &BTreeMap<Event, Side>) -> Result<Split> {
        if requested.is_empty() || !requested.keys().eq(self.groups.keys()) {
            return Err(invalid(
                "split must cover exactly the nonempty event inventory",
            ));
        }
        let mut blocks = BTreeMap::new();
        let mut families = BTreeMap::new();
        let mut split = Split::default();
        for (&id, &side) in requested {
            let group = self.groups[&id];
            if blocks.insert(group, side).is_some_and(|old| old != side) {
                return Err(cut(group, "dependence group"));
            }
            match side {
                Side::Calibration => split.calibration.push(id),
                Side::Confirmation => split.confirmation.push(id),
            }
        }
        for row in self.occurrences.values() {
            let Some(family) = row.groups.family.as_ref().filter(|s| valid(s)) else {
                return Err(invalid("missing family for a family-grouped split"));
            };
            let id = row.event.id();
            let side = requested[&id];
            if families.insert(family, side).is_some_and(|old| old != side) {
                return Err(cut(self.groups[&id], "family stratum"));
            }
        }
        Ok(split)
    }
}

fn cut(group: DependenceGroupId, kind: &str) -> Refusal {
    Refusal::new(
        Rule::SplitCutsGroup,
        format!("split cuts {kind} containing {}", group.display()),
        "Keep every event in the shared group and family on one side. Obtain independent measurements for the other side.",
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Calibration,
    Confirmation,
}
/// Assignment only. Nonempty arms and adequacy for a particular study require its design.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Split {
    pub calibration: Vec<Event>,
    pub confirmation: Vec<Event>,
}

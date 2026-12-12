//! §33.5 / §14.3. Resolve the primary sources behind a reported measurement.
//! A first report can itself be a compilation. No citation order can decide
//! which of several ancestors supplied a result, so retain them all.

use super::{
    Census, DependenceGroupId, LineageKey, PhysicalMeasurementEventId, SourceWork, SourceWorkId,
    invalid,
};
use crate::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Retain exactly the directed edges used to construct the dependence groups.
/// A caller cannot change the graph between counting events and tracing them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Sources {
    pub(super) parents: BTreeMap<SourceWorkId, Vec<SourceWorkId>>,
}

impl Sources {
    pub(super) fn new(works: &[SourceWork]) -> Self {
        Self {
            parents: works
                .iter()
                .map(|w| (w.id(), w.derived_from().to_vec()))
                .collect(),
        }
    }

    /// Includes the start. All referenced works are checked in group_records
    /// before the first walk. Iterative traversal handles deep chains and diamonds.
    pub(super) fn ancestors(&self, start: SourceWorkId) -> impl Iterator<Item = SourceWorkId> + '_ {
        let mut pending = vec![start];
        let mut seen = BTreeSet::new();
        std::iter::from_fn(move || {
            while let Some(id) = pending.pop() {
                if seen.insert(id) {
                    pending.extend(&self.parents[&id]);
                    return Some(id);
                }
            }
            None
        })
    }
}

/// Both flags can be true. Neither handbook can use such a cluster as a holdout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandbookLineage {
    pub bicerano: bool,
    pub van_krevelen: bool,
}

/// The curator's reference works, the original sources per physical event,
/// and the exclusions per whole dependence group. No performance claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineageSplit {
    pub bicerano: BTreeSet<SourceWorkId>,
    pub van_krevelen: BTreeSet<SourceWorkId>,
    pub roots: BTreeMap<PhysicalMeasurementEventId, BTreeSet<LineageKey>>,
    pub clusters: BTreeMap<DependenceGroupId, HandbookLineage>,
}

impl Census {
    /// Resolve the declared first reports to primary roots. An alias cannot
    /// change those roots. A shared handbook in a secondary compilation still
    /// excludes the entire block from the corresponding holdout.
    ///
    /// Supply both curated reference lists in the work inventory, including
    /// unused editions. An unresolved ID must never classify every row as outside.
    pub fn lineage_split(
        &self,
        bicerano: &BTreeSet<SourceWorkId>,
        van_krevelen: &BTreeSet<SourceWorkId>,
    ) -> Result<LineageSplit> {
        let sources = &self.sources;
        if bicerano.is_empty()
            || van_krevelen.is_empty()
            || bicerano
                .union(van_krevelen)
                .any(|id| !sources.parents.contains_key(id))
        {
            return Err(invalid(
                "provide both handbook reference lists and resolve each work in the source inventory",
            ));
        }
        let mut roots = BTreeMap::new();
        let mut clusters = BTreeMap::<_, HandbookLineage>::new();
        let mut by_report = BTreeMap::<_, BTreeSet<_>>::new();
        let mut traced = BTreeSet::new();
        for row in self.occurrences().values() {
            let event = row.event.id();
            let group = self.events()[&event];
            let report = row.event.fields().first_report;
            let primary = by_report.entry(report).or_insert_with(|| {
                sources
                    .ancestors(report)
                    .filter(|id| sources.parents[id].is_empty())
                    .collect()
            });
            if primary.is_empty() {
                return Err(invalid(
                    "unresolved lineage: supply a primary source for this measurement",
                ));
            }
            roots.entry(event).or_insert_with(|| primary.clone());
            let flags = clusters.entry(group).or_default();
            // Each publication has a directed path to the first report, and
            // all events touching the same work are in the same group.
            if traced.insert((group, row.extraction.publication)) {
                for id in sources.ancestors(row.extraction.publication) {
                    flags.bicerano |= bicerano.contains(&id);
                    flags.van_krevelen |= van_krevelen.contains(&id);
                }
            }
        }
        Ok(LineageSplit {
            bicerano: bicerano.clone(),
            van_krevelen: van_krevelen.clone(),
            roots,
            clusters,
        })
    }
}

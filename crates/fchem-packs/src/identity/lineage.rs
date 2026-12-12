//! §33.5 / §14.3. Resolve the primary sources behind a reported measurement.
//! A first report can itself be a compilation. No citation order can decide
//! which of several ancestors supplied a result, so retain them all.

use super::{
    Census, DependenceGroupId, LineageKey, PhysicalMeasurementEventId, SourceWork, SourceWorkId,
    invalid, valid,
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

/// The keys of `blocks` are global. A group spanning two regimes contributes
/// once to each and still has one ID. Never sum those counts across regimes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegimeCount {
    pub rows: usize,
    pub occurrences: usize,
    pub events: usize,
    pub blocks: BTreeMap<DependenceGroupId, HandbookLineage>,
}

impl Census {
    /// Count a complete audit slice after freezing the whole dependence graph.
    /// Use the family already bound to each transcription. Rows count input
    /// transcriptions for build() or MVC claims for for_manifest().
    pub fn regime_counts(
        &self,
        regimes: &[&str],
        bicerano: &BTreeSet<SourceWorkId>,
        van_krevelen: &BTreeSet<SourceWorkId>,
    ) -> Result<BTreeMap<String, RegimeCount>> {
        self.count_selected(regimes, bicerano, van_krevelen, &self.row_counts)
    }

    // Restrict the counts, never the graph. Unselected rows can still bridge
    // laboratory, batch or source dependencies between two sampled events.
    pub(super) fn count_selected(
        &self,
        regimes: &[&str],
        bicerano: &BTreeSet<SourceWorkId>,
        van_krevelen: &BTreeSet<SourceWorkId>,
        selected: &BTreeMap<super::ExtractionOccurrenceId, usize>,
    ) -> Result<BTreeMap<String, RegimeCount>> {
        let mut counts = BTreeMap::new();
        for &name in regimes {
            if !valid(name)
                || counts
                    .insert(name.to_owned(), RegimeCount::default())
                    .is_some()
            {
                return Err(invalid("supply distinct nonempty family regimes"));
            }
        }
        let split = self.lineage_split(bicerano, van_krevelen)?;
        let mut families = BTreeMap::new();
        for row in self.occurrences().values() {
            let name = row
                .groups
                .family
                .as_deref()
                .ok_or_else(|| invalid("missing audit family"))?;
            if !counts.contains_key(name) {
                return Err(invalid("undeclared family regime"));
            }
            let event = row.event.id();
            if families
                .insert(event, name)
                .is_some_and(|prior| prior != name)
            {
                return Err(invalid("copies of an event disagree on family regime"));
            }
        }
        let mut seen = BTreeSet::new();
        for (id, &rows) in selected {
            let event = self.occurrences()[id].event.id();
            let count = counts
                .get_mut(families[&event])
                .ok_or_else(|| invalid("undeclared family regime"))?;
            count.rows += rows;
            count.occurrences += 1;
            if !seen.insert(event) {
                continue;
            }
            let group = self.events()[&event];
            count.events += 1;
            count.blocks.insert(group, split.clusters[&group]);
        }
        if counts.is_empty() || counts.values().any(|c| c.rows == 0) {
            return Err(invalid("audit needs observations in each declared regime"));
        }
        Ok(counts)
    }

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

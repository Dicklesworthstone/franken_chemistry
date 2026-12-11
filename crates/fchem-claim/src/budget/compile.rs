//! Joint uncertainty source-graph compiler (`BD-452.02`, `.03`, `.04`, `.06`; §6.7, §12.3;
//! **ADR-073**, **INV-CLM-73**).
//!
//! Compiles budgets in canonical order independent of source naming and input order:
//! - Counts each source once per derived quantity (`FCHEM-CLM-SOURCE-DOUBLE-COUNT` on duplicates
//!   or re-added noise already contained in a fitted discrepancy, `PD-174`).
//! - Checks every unit and sensitivity through `fs-qty` before arithmetic (`FCHEM-CLM-UNIT-SENSITIVITY`,
//!   never coercing).
//! - Keeps `DeterministicEnclosure`, `StandardUncertainty`, `PredictiveSpread`, and `DiscrepancySet`
//!   strictly apart (never summed across kinds).
//! - Cancels shared sources analytically ONLY where the graph shows sharing; uses the conservative
//!   bound `Σ |s_i| * u_i` (`+|c_i c_j|` per unknown pair) wherever dependence is unknown so
//!   deleting any covariance block NEVER narrows a reported bound (`PD-173`, bit-exact monotonicity).
//! - Never tightens a conjunction through shared uncertainty (§25.3).

use super::source::{SourceContribution, SourceScope, UncertaintyKind, UncertaintySourceId};
use super::units::{BudgetUnit, unit_refusal};
use crate::refusal::{Refusal, RefusalCode, Result};
use fs_evidence::BoundInterval;
use std::collections::{BTreeMap, BTreeSet};

/// Magnitude of an uncertainty source node in its declared unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SourceMagnitude {
    /// Finite non-negative standard uncertainty / half-width in `SourceNode::unit`.
    Stated(f64),
    /// Explicitly unstated uncertainty (`NoClaim` on absolute values; refuses contrasts under GR-0).
    Unstated,
}

/// Named node in a [`SourceGraph`] carrying scope, kind, unit, magnitude, and contained sources.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceNode {
    pub id: UncertaintySourceId,
    pub scope: SourceScope,
    pub kind: UncertaintyKind,
    pub unit: BudgetUnit,
    pub magnitude: SourceMagnitude,
    /// Sources whose uncertainty is already contained inside this node (e.g. reference noise inside
    /// a fitted `DiscrepancySet`, `PD-174`). Re-adding any contained source refuses double-count.
    pub contained_sources: BTreeSet<UncertaintySourceId>,
}

impl SourceNode {
    pub fn stated(
        id: UncertaintySourceId,
        scope: SourceScope,
        kind: UncertaintyKind,
        unit: BudgetUnit,
        magnitude: f64,
    ) -> Result<Self> {
        if !magnitude.is_finite() || magnitude < 0.0 {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!(
                    "source `{}` magnitude {magnitude} must be finite and non-negative",
                    id.as_str()
                ),
                "State a finite non-negative standard uncertainty or mark the source Unstated.",
            ));
        }
        let _qty = unit.to_qty_any(magnitude)?;
        Ok(Self {
            id,
            scope,
            kind,
            unit,
            magnitude: SourceMagnitude::Stated(magnitude),
            contained_sources: BTreeSet::new(),
        })
    }

    pub fn unstated(
        id: UncertaintySourceId,
        scope: SourceScope,
        kind: UncertaintyKind,
        unit: BudgetUnit,
    ) -> Self {
        Self {
            id,
            scope,
            kind,
            unit,
            magnitude: SourceMagnitude::Unstated,
            contained_sources: BTreeSet::new(),
        }
    }

    /// Record sources already contained inside this node (e.g. fitted discrepancy containing model
    /// and reference noise, `BD-452.03` / `PD-174`).
    pub fn with_contained(
        mut self,
        contained: impl IntoIterator<Item = UncertaintySourceId>,
    ) -> Result<Self> {
        for c in contained {
            if c == self.id {
                return Err(double_count_refusal(
                    &self.id,
                    &self.id,
                    "a source cannot contain itself",
                ));
            }
            self.contained_sources.insert(c);
        }
        Ok(self)
    }
}

/// Declared dependence between sources in a [`SourceGraph`]. Any pair not covered defaults to
/// unknown dependence (`+|c_i c_j|` conservative bound, `INV-CLM-73` / `PD-173`).
#[derive(Clone, Debug, PartialEq)]
pub enum DependenceBlock {
    /// Pair explicitly shown statistically independent (`ρ = 0.0`).
    IndependentPair(UncertaintySourceId, UncertaintySourceId),
    /// Symmetric positive-semidefinite correlation matrix over `sources` (`diag == 1`, `|ρ| <= 1`).
    CorrelationBlock {
        sources: Vec<UncertaintySourceId>,
        corr: Vec<Vec<f64>>,
    },
    /// Joint realization samples (`samples[draw][source_idx]`) yielding exact sample covariance.
    JointSamples {
        sources: Vec<UncertaintySourceId>,
        samples: Vec<Vec<f64>>,
    },
}

/// Joint uncertainty source graph (`BD-452.02`, `INV-CLM-73`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SourceGraph {
    nodes: BTreeMap<UncertaintySourceId, SourceNode>,
    blocks: Vec<DependenceBlock>,
}

impl SourceGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a named source node, rejecting duplicate IDs or containment cycles atomically.
    pub fn add_source(&mut self, node: SourceNode) -> Result<()> {
        if self.nodes.contains_key(&node.id) {
            return Err(double_count_refusal(
                &node.id,
                &node.id,
                "duplicate source registration in SourceGraph",
            ));
        }
        let id = node.id.clone();
        self.nodes.insert(id.clone(), node);
        if let Err(err) = self.check_containment_acyclic() {
            self.nodes.remove(&id);
            return Err(err);
        }
        Ok(())
    }

    /// Check that none of `pairs` is already covered by an existing dependence block.
    fn reject_overlapping_pairs(
        &self,
        pairs: &[(UncertaintySourceId, UncertaintySourceId)],
    ) -> Result<()> {
        let existing = self.pairwise_correlations();
        for (a, b) in pairs {
            let key = canon_pair(a, b);
            if existing.contains_key(&key) {
                return Err(Refusal::malformed(&format!(
                    "dependence for pair (`{}`, `{}`) is already declared in SourceGraph",
                    key.0.as_str(),
                    key.1.as_str()
                )));
            }
        }
        Ok(())
    }

    /// Declare an explicit independence pair (`ρ = 0`) between `a` and `b`.
    pub fn add_independent_pair(
        &mut self,
        a: UncertaintySourceId,
        b: UncertaintySourceId,
    ) -> Result<()> {
        if a == b {
            return Err(Refusal::malformed("cannot declare a source independent of itself"));
        }
        self.reject_overlapping_pairs(&[(a.clone(), b.clone())])?;
        self.blocks.push(DependenceBlock::IndependentPair(a, b));
        Ok(())
    }

    /// Declare mutual independence across every distinct pair in `sources` atomically.
    pub fn add_mutually_independent(&mut self, sources: &[UncertaintySourceId]) -> Result<()> {
        let uniq: BTreeSet<&UncertaintySourceId> = sources.iter().collect();
        if uniq.len() != sources.len() {
            return Err(Refusal::malformed(
                "mutually independent set contains duplicate source ids",
            ));
        }
        let mut pairs = Vec::with_capacity(sources.len() * sources.len().saturating_sub(1) / 2);
        for i in 0..sources.len() {
            for j in (i + 1)..sources.len() {
                pairs.push((sources[i].clone(), sources[j].clone()));
            }
        }
        self.reject_overlapping_pairs(&pairs)?;
        for (a, b) in pairs {
            self.blocks.push(DependenceBlock::IndependentPair(a, b));
        }
        Ok(())
    }

    /// Add a symmetric PSD correlation block (`diag = 1`, `|ρ_ij| <= 1`).
    pub fn add_correlation_block(
        &mut self,
        sources: Vec<UncertaintySourceId>,
        corr: Vec<Vec<f64>>,
    ) -> Result<()> {
        let m = sources.len();
        if m < 2 || corr.len() != m || corr.iter().any(|r| r.len() != m) {
            return Err(Refusal::malformed(
                "correlation block requires m >= 2 sources and an m x m matrix",
            ));
        }
        let uniq: BTreeSet<&UncertaintySourceId> = sources.iter().collect();
        if uniq.len() != m {
            return Err(Refusal::malformed("correlation block contains duplicate source ids"));
        }
        for i in 0..m {
            if !corr[i][i].is_finite() || (corr[i][i] - 1.0).abs() > 1e-12 {
                return Err(Refusal::malformed("correlation diagonal must equal 1.0"));
            }
            for j in (i + 1)..m {
                let rij = corr[i][j];
                let rji = corr[j][i];
                if !rij.is_finite() || !rji.is_finite() || (rij - rji).abs() > 1e-12 || rij.abs() > 1.0 {
                    return Err(Refusal::malformed(
                        "correlation matrix must be symmetric with entries in [-1, 1]",
                    ));
                }
            }
        }
        if !is_psd(&corr) {
            return Err(Refusal::malformed("correlation matrix is not positive semidefinite"));
        }
        let mut pairs = Vec::with_capacity(m * (m - 1) / 2);
        for i in 0..m {
            for j in (i + 1)..m {
                pairs.push((sources[i].clone(), sources[j].clone()));
            }
        }
        self.reject_overlapping_pairs(&pairs)?;
        self.blocks.push(DependenceBlock::CorrelationBlock { sources, corr });
        Ok(())
    }

    /// Add a joint-samples block (`samples.len() >= 2`, finite entries).
    pub fn add_joint_samples(
        &mut self,
        sources: Vec<UncertaintySourceId>,
        samples: Vec<Vec<f64>>,
    ) -> Result<()> {
        let m = sources.len();
        if m == 0 || samples.len() < 2 || samples.iter().any(|r| r.len() != m) {
            return Err(Refusal::malformed(
                "joint samples require >= 1 source, >= 2 draws, and uniform row lengths",
            ));
        }
        let uniq: BTreeSet<&UncertaintySourceId> = sources.iter().collect();
        if uniq.len() != m {
            return Err(Refusal::malformed("joint samples contain duplicate source ids"));
        }
        if samples.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Refusal::malformed("joint samples must be finite"));
        }
        let mut pairs = Vec::with_capacity(m * m.saturating_sub(1) / 2);
        for i in 0..m {
            for j in (i + 1)..m {
                pairs.push((sources[i].clone(), sources[j].clone()));
            }
        }
        self.reject_overlapping_pairs(&pairs)?;
        self.blocks.push(DependenceBlock::JointSamples { sources, samples });
        Ok(())
    }

    pub fn node(&self, id: &UncertaintySourceId) -> Option<&SourceNode> {
        self.nodes.get(id)
    }

    pub fn nodes(&self) -> &BTreeMap<UncertaintySourceId, SourceNode> {
        &self.nodes
    }

    pub fn blocks(&self) -> &[DependenceBlock] {
        &self.blocks
    }

    /// Return a clone with dependence block `index` deleted (used by `PD-173` checks).
    pub fn without_block(&self, index: usize) -> Option<Self> {
        if index >= self.blocks.len() {
            return None;
        }
        let mut next = self.clone();
        next.blocks.remove(index);
        Some(next)
    }

    /// Return a clone with every source renamed bijectively via `map` (used by `BD-452.05`
    /// metamorphic renaming invariance checks).
    pub fn rename_sources(&self, map: &BTreeMap<UncertaintySourceId, UncertaintySourceId>) -> Result<Self> {
        let tr = |id: &UncertaintySourceId| map.get(id).cloned().unwrap_or_else(|| id.clone());
        let mut out = Self::new();
        for node in self.nodes.values() {
            let mut n = node.clone();
            n.id = tr(&node.id);
            n.contained_sources = node.contained_sources.iter().map(tr).collect();
            out.add_source(n)?;
        }
        for b in &self.blocks {
            let renamed = match b {
                DependenceBlock::IndependentPair(a, b) => DependenceBlock::IndependentPair(tr(a), tr(b)),
                DependenceBlock::CorrelationBlock { sources, corr } => DependenceBlock::CorrelationBlock {
                    sources: sources.iter().map(tr).collect(),
                    corr: corr.clone(),
                },
                DependenceBlock::JointSamples { sources, samples } => DependenceBlock::JointSamples {
                    sources: sources.iter().map(tr).collect(),
                    samples: samples.clone(),
                },
            };
            out.blocks.push(renamed);
        }
        Ok(out)
    }

    /// Build pairwise correlation lookup from all declared blocks (last valid declaration wins on
    /// identical pair, or exact sample correlation from `JointSamples`).
    pub fn pairwise_correlations(&self) -> BTreeMap<(UncertaintySourceId, UncertaintySourceId), f64> {
        let mut map = BTreeMap::new();
        for block in &self.blocks {
            match block {
                DependenceBlock::IndependentPair(a, b) => {
                    map.insert(canon_pair(a, b), 0.0);
                }
                DependenceBlock::CorrelationBlock { sources, corr } => {
                    for i in 0..sources.len() {
                        for j in (i + 1)..sources.len() {
                            map.insert(canon_pair(&sources[i], &sources[j]), corr[i][j]);
                        }
                    }
                }
                DependenceBlock::JointSamples { sources, samples } => {
                    let n = samples.len() as f64;
                    let m = sources.len();
                    let mut means = vec![0.0; m];
                    for row in samples {
                        for j in 0..m {
                            means[j] += row[j];
                        }
                    }
                    for mean in &mut means {
                        *mean /= n;
                    }
                    let mut sds = vec![0.0; m];
                    for j in 0..m {
                        let ss: f64 = samples
                            .iter()
                            .map(|r| {
                                let d = r[j] - means[j];
                                d * d
                            })
                            .sum();
                        sds[j] = (ss / (n - 1.0)).sqrt();
                    }
                    for i in 0..m {
                        for j in (i + 1)..m {
                            let cov: f64 = samples
                                .iter()
                                .map(|r| (r[i] - means[i]) * (r[j] - means[j]))
                                .sum::<f64>()
                                / (n - 1.0);
                            let denom = sds[i] * sds[j];
                            if denom.is_finite() && denom > 0.0 && cov.is_finite() {
                                let rho = (cov / denom).clamp(-1.0, 1.0);
                                map.insert(canon_pair(&sources[i], &sources[j]), rho);
                            }
                        }
                    }
                }
            }
        }
        map
    }

    fn transitive_contained(&self, root: &UncertaintySourceId) -> BTreeSet<UncertaintySourceId> {
        let mut visited = BTreeSet::new();
        let mut stack = vec![root.clone()];
        while let Some(cur) = stack.pop() {
            if let Some(node) = self.nodes.get(&cur) {
                for child in &node.contained_sources {
                    if visited.insert(child.clone()) {
                        stack.push(child.clone());
                    }
                }
            }
        }
        visited
    }

    fn check_containment_acyclic(&self) -> Result<()> {
        for id in self.nodes.keys() {
            if self.transitive_contained(id).contains(id) {
                return Err(double_count_refusal(
                    id,
                    id,
                    "cyclic source containment detected in SourceGraph",
                ));
            }
        }
        Ok(())
    }
}

/// One operand term in a derived expression (`Σ weight_k * contributions_k`), e.g. `(+1, run_a)`
/// and `(-1, run_c)` for an anchored difference `â - ĉ` (`BD-452.02`, `.06`).
#[derive(Clone, Debug, PartialEq)]
pub struct DerivedTerm {
    pub label: String,
    pub weight: f64,
    pub contributions: Vec<SourceContribution>,
}

impl DerivedTerm {
    pub fn new(
        label: impl Into<String>,
        weight: f64,
        contributions: Vec<SourceContribution>,
    ) -> Self {
        Self {
            label: label.into(),
            weight,
            contributions,
        }
    }
}

/// Compiled budget status: `Stated` when every active source has stated finite uncertainty, or
/// `NoClaim` if any load-bearing source is `Unstated` (GR-0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BudgetStatus {
    Stated,
    NoClaim {
        unstated_sources: Vec<UncertaintySourceId>,
    },
}

/// Per-source accounting row emitted by the budget compiler (canonical source order).
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledContribution {
    pub source: UncertaintySourceId,
    pub scope: SourceScope,
    pub kind: UncertaintyKind,
    pub net_sensitivity: f64,
    pub source_unit: BudgetUnit,
    pub source_magnitude: SourceMagnitude,
    /// Effective signed linear term `s_net * u` in `CompiledBudget::output_unit` (`None` if unstated).
    pub linear_term: Option<f64>,
}

/// Compiled bound for a single [`UncertaintyKind`]. Kinds are NEVER summed across buckets (§6.7).
#[derive(Clone, Debug, PartialEq)]
pub struct KindBudget {
    pub kind: UncertaintyKind,
    /// Compiled spread/bound in `output_unit` (exact under known blocks, conservative under unknown).
    pub bound: f64,
    /// Pure conservative upper bound `Σ |s_i| * u_i` assuming unknown dependence for all pairs.
    pub conservative_bound: f64,
    pub known_pairs: usize,
    pub unknown_pairs: usize,
    pub source_count: usize,
}

/// Compiled joint uncertainty budget (`INV-CLM-73`; §6.7).
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledBudget {
    pub output_unit: BudgetUnit,
    pub status: BudgetStatus,
    pub deterministic_enclosure: Option<KindBudget>,
    pub standard_uncertainty: Option<KindBudget>,
    pub predictive_spread: Option<KindBudget>,
    pub discrepancy_set: Option<KindBudget>,
    pub contributions: Vec<CompiledContribution>,
}

impl CompiledBudget {
    pub fn is_no_claim(&self) -> bool {
        matches!(self.status, BudgetStatus::NoClaim { .. })
    }

    pub fn kind_budget(&self, kind: UncertaintyKind) -> Option<&KindBudget> {
        match kind {
            UncertaintyKind::DeterministicEnclosure => self.deterministic_enclosure.as_ref(),
            UncertaintyKind::StandardUncertainty => self.standard_uncertainty.as_ref(),
            UncertaintyKind::PredictiveSpread => self.predictive_spread.as_ref(),
            UncertaintyKind::DiscrepancySet => self.discrepancy_set.as_ref(),
        }
    }

    /// Standard uncertainty SD (from `StandardUncertainty` bucket ONLY; never sums across kinds).
    pub fn standard_sd(&self) -> Option<f64> {
        self.standard_uncertainty.as_ref().map(|k| k.bound)
    }

    /// Predictive spread SD (from `PredictiveSpread` bucket ONLY).
    pub fn predictive_sd(&self) -> Option<f64> {
        self.predictive_spread.as_ref().map(|k| k.bound)
    }

    /// Discrepancy bound (from `DiscrepancySet` bucket ONLY).
    pub fn discrepancy_bound(&self) -> Option<f64> {
        self.discrepancy_set.as_ref().map(|k| k.bound)
    }

    /// Deterministic enclosure half-width (from `DeterministicEnclosure` bucket ONLY).
    pub fn enclosure_half_width(&self) -> Option<f64> {
        self.deterministic_enclosure.as_ref().map(|k| k.bound)
    }

    /// Build a symmetric [`BoundInterval`] centered on `delta` from `StandardUncertainty` scaled by
    /// `coverage_z > 0` (`GR-3` contrast band consumer, `BD-452.06`). Refuses if `NoClaim`.
    pub fn contrast_band(&self, delta: f64, coverage_z: f64) -> Result<BoundInterval> {
        if self.is_no_claim() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "GR-0: contrast budget has Unstated uncertainty (NoClaim); contrast refused (§12.3)",
                "State finite uncertainty for the anchor and every load-bearing source.",
            ));
        }
        if !delta.is_finite() || !coverage_z.is_finite() || coverage_z <= 0.0 {
            return Err(Refusal::malformed("contrast_band requires finite delta and positive coverage_z"));
        }
        let sd = self.standard_sd().ok_or_else(|| {
            Refusal::new(
                RefusalCode::UnstatedUncertainty,
                "GR-0: contrast_band requires a StandardUncertainty bucket; refusing to fabricate zero width for non-standard or empty budget",
                "Include stated StandardUncertainty contributions before requesting an anchored contrast band.",
            )
        })?;
        let half = coverage_z * sd;
        BoundInterval::try_new(delta - half, delta + half)
            .map_err(|e| Refusal::malformed(&format!("contrast band interval invalid: {e}")))
    }
}

/// Compile a single budget from one list of [`SourceContribution`]s (`BD-452.02`, `.03`, `.04`).
///
/// Rejects duplicate source IDs OR any source contained inside another contribution's
/// `contained_sources` with `FCHEM-CLM-SOURCE-DOUBLE-COUNT`, and checks every unit/sensitivity via
/// `fs-qty` before arithmetic (`FCHEM-CLM-UNIT-SENSITIVITY`).
pub fn compile_budget(
    graph: &SourceGraph,
    contributions: &[SourceContribution],
    target_output_unit: &BudgetUnit,
) -> Result<CompiledBudget> {
    compile_derived(
        graph,
        &[DerivedTerm::new("budget", 1.0, contributions.to_vec())],
        target_output_unit,
    )
}

/// Compile a derived linear expression `Σ weight_k * contributions_k` over `graph` (`INV-CLM-73`):
/// - Each term's own contribution list refuses duplicate source IDs (`FCHEM-CLM-SOURCE-DOUBLE-COUNT`).
/// - Shared sources across distinct terms merge by chain rule (`s_net = Σ w_k * s_k`), cancelling
///   analytically where the graph shows sharing (e.g. shared anchor `+1 - 1 = 0`) and counting
///   multi-path sources exactly once.
/// - Any source contained inside another active contribution's `contained_sources` (directly or
///   transitively) refuses `FCHEM-CLM-SOURCE-DOUBLE-COUNT` naming BOTH contributions (`PD-174`).
/// - Units and sensitivities are checked via `fs-qty` before any arithmetic (`FCHEM-CLM-UNIT-SENSITIVITY`).
pub fn compile_derived(
    graph: &SourceGraph,
    terms: &[DerivedTerm],
    target_output_unit: &BudgetUnit,
) -> Result<CompiledBudget> {
    // 1. Validate every term: source resolution, within-term uniqueness, kind match, fs-qty units.
    //    Accumulate chain-rule net sensitivities per canonical UncertaintySourceId.
    struct MergedEntry {
        kind: UncertaintyKind,
        sens_values: Vec<f64>,
    }
    let mut merged: BTreeMap<UncertaintySourceId, MergedEntry> = BTreeMap::new();

    for term in terms {
        if !term.weight.is_finite() {
            return Err(unit_refusal(format!(
                "term `{}` weight {} is not finite",
                term.label, term.weight
            )));
        }
        let mut seen_in_term: BTreeSet<UncertaintySourceId> = BTreeSet::new();
        for contrib in &term.contributions {
            if !seen_in_term.insert(contrib.source.clone()) {
                return Err(double_count_refusal(
                    &contrib.source,
                    &contrib.source,
                    &format!(
                        "source `{}` listed twice in term `{}` (PD-174)",
                        contrib.source.as_str(),
                        term.label
                    ),
                ));
            }
            let node = graph.node(&contrib.source).ok_or_else(|| {
                Refusal::new(
                    RefusalCode::UnstatedUncertainty,
                    format!(
                        "uncertainty source `{}` in term `{}` does not resolve in SourceGraph",
                        contrib.source.as_str(),
                        term.label
                    ),
                    "Register every UncertaintySourceId in the SourceGraph before compiling.",
                )
            })?;
            if node.kind != contrib.kind {
                return Err(Refusal::malformed(&format!(
                    "source `{}` declared as {:?} in graph but {:?} in contribution",
                    contrib.source.as_str(),
                    node.kind,
                    contrib.kind
                )));
            }
            // BD-452.04: verify units and sensitivities through fs-qty BEFORE any arithmetic!
            let _checked = contrib
                .sensitivity
                .check_units(&node.unit, target_output_unit)?;
            let scaled = contrib.sensitivity.scaled(term.weight)?;
            let entry = merged
                .entry(contrib.source.clone())
                .or_insert_with(|| MergedEntry {
                    kind: contrib.kind,
                    sens_values: Vec::new(),
                });
            entry.sens_values.push(scaled.value);
        }
    }

    // 2. Contained-source double-count check across all participating sources (`BD-452.03` / `PD-174`):
    //    rejects both direct/transitive containment (`other_id ∈ contained(container_id)`) AND two
    //    distinct containers sharing a common contained source (`contained(c1) ∩ contained(c2) ≠ ∅`).
    let present_ids: Vec<UncertaintySourceId> = merged.keys().cloned().collect();
    let contained_sets: Vec<BTreeSet<UncertaintySourceId>> = present_ids
        .iter()
        .map(|id| graph.transitive_contained(id))
        .collect();
    for (i, container_id) in present_ids.iter().enumerate() {
        for (j, other_id) in present_ids.iter().enumerate() {
            if i != j && contained_sets[i].contains(other_id) {
                return Err(double_count_refusal(
                    container_id,
                    other_id,
                    &format!(
                        "source `{}` is already contained inside fitted contribution `{}` (PD-174)",
                        other_id.as_str(),
                        container_id.as_str()
                    ),
                ));
            }
            if i < j
                && let Some(shared) = contained_sets[i].intersection(&contained_sets[j]).next()
            {
                return Err(double_count_refusal(
                    container_id,
                    other_id,
                    &format!(
                        "fitted contributions `{}` and `{}` share contained source `{}` (PD-174)",
                        container_id.as_str(),
                        other_id.as_str(),
                        shared.as_str()
                    ),
                ));
            }
        }
    }

    // 3. Compute canonical net sensitivities (value-sorted summation -> permutation/renaming invariant)
    //    and collect unstated sources.
    let mut unstated_sources = Vec::new();
    let mut contributions = Vec::with_capacity(merged.len());
    let mut buckets: BTreeMap<UncertaintyKind, Vec<(UncertaintySourceId, f64)>> = BTreeMap::new();

    for (id, entry) in merged {
        let node = graph.node(&id).expect("validated in pass 1");
        let s_net = sorted_sum(entry.sens_values);
        if !s_net.is_finite() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!(
                    "net sensitivity for source `{}` overflows finite f64 range",
                    id.as_str()
                ),
                "Rescale sensitivities so summed contributions remain finite.",
            ));
        }
        let linear_term = match node.magnitude {
            SourceMagnitude::Unstated => {
                // An unstated source with nonzero sensitivity (or an unstated anchor) yields NoClaim.
                if s_net != 0.0 || node.scope == SourceScope::Anchor {
                    unstated_sources.push(id.clone());
                }
                None
            }
            SourceMagnitude::Stated(u) => {
                let c = s_net * u;
                if !c.is_finite() {
                    return Err(Refusal::new(
                        RefusalCode::UnstatedUncertainty,
                        format!(
                            "linear contribution for source `{}` overflows finite f64 range",
                            id.as_str()
                        ),
                        "Rescale units and sensitivities so contributions remain finite.",
                    ));
                }
                if c != 0.0 {
                    buckets.entry(entry.kind).or_default().push((id.clone(), c));
                } else {
                    // Keep cancelled source visible with 0.0 linear term in contributions,
                    // while contributing 0.0 to variance.
                    buckets.entry(entry.kind).or_default().push((id.clone(), 0.0));
                }
                Some(c)
            }
        };
        contributions.push(CompiledContribution {
            source: id,
            scope: node.scope,
            kind: entry.kind,
            net_sensitivity: s_net,
            source_unit: node.unit.clone(),
            source_magnitude: node.magnitude,
            linear_term,
        });
    }

    let status = if unstated_sources.is_empty() {
        BudgetStatus::Stated
    } else {
        BudgetStatus::NoClaim { unstated_sources }
    };

    // 4. Compile each UncertaintyKind bucket STRICTLY APART (§6.7; INV-CLM-73).
    let corr_map = graph.pairwise_correlations();
    let compile_kind = |kind: UncertaintyKind| -> Result<Option<KindBudget>> {
        let Some(items) = buckets.get(&kind) else {
            return Ok(None);
        };
        let active: Vec<&(UncertaintySourceId, f64)> =
            items.iter().filter(|(_, c)| *c != 0.0).collect();
        let conservative = sorted_sum(active.iter().map(|(_, c)| c.abs()).collect());
        if active.is_empty() {
            return Ok(Some(KindBudget {
                kind,
                bound: 0.0,
                conservative_bound: 0.0,
                known_pairs: 0,
                unknown_pairs: 0,
                source_count: items.len(),
            }));
        }
        let max_abs = active.iter().map(|(_, c)| c.abs()).fold(0.0_f64, f64::max);
        if !conservative.is_finite() || !max_abs.is_finite() || max_abs == 0.0 {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!("compiled {kind:?} uncertainty budget overflows finite f64 range"),
                "Rescale units and sensitivities so compiled contributions remain finite.",
            ));
        }
        // DeterministicEnclosure is always worst-case interval half-width sum Σ |c_i| (already
        // cancelled analytically for any shared source via s_net above).
        if kind == UncertaintyKind::DeterministicEnclosure {
            return Ok(Some(KindBudget {
                kind,
                bound: conservative,
                conservative_bound: conservative,
                known_pairs: 0,
                unknown_pairs: active.len() * active.len().saturating_sub(1) / 2,
                source_count: items.len(),
            }));
        }
        // Scale by max_abs (hypot normalization) so extreme magnitudes neither overflow
        // squares to inf-inf=NaN nor underflow subnormal squares to 0.0.
        let mut diag_terms: Vec<f64> = active
            .iter()
            .map(|(_, c)| {
                let sc = c / max_abs;
                sc * sc
            })
            .collect();
        let mut pos_pair_terms: Vec<f64> = Vec::new();
        let mut neg_pair_terms: Vec<f64> = Vec::new();
        let mut known_pairs = 0usize;
        let mut unknown_pairs = 0usize;
        for a in 0..active.len() {
            for b in (a + 1)..active.len() {
                let (id_a, ca) = active[a];
                let (id_b, cb) = active[b];
                let sa = ca / max_abs;
                let sb = cb / max_abs;
                let term = if let Some(&rho) = corr_map.get(&canon_pair(id_a, id_b)) {
                    known_pairs += 1;
                    sa * sb * rho
                } else {
                    unknown_pairs += 1;
                    // Unknown dependence takes the tightest valid upper bound +|s_a * s_b|
                    // (never independence!), so deleting any covariance block can NEVER narrow
                    // the reported bound (PD-173).
                    (sa * sb).abs()
                };
                if term < 0.0 {
                    neg_pair_terms.push(term);
                } else {
                    pos_pair_terms.push(term);
                }
            }
        }
        diag_terms.sort_by(f64::total_cmp);
        pos_pair_terms.sort_by(f64::total_cmp);
        neg_pair_terms.sort_by(|a, b| b.total_cmp(a));
        let diag: f64 = diag_terms.into_iter().sum();
        let pos_off: f64 = pos_pair_terms.into_iter().sum();
        let neg_off: f64 = neg_pair_terms.into_iter().sum();
        let raw_var = (diag + 2.0 * pos_off) + 2.0 * neg_off;
        if !raw_var.is_finite() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!("compiled {kind:?} variance is non-finite"),
                "Rescale units and sensitivities so compiled contributions remain finite.",
            ));
        }
        let bound = max_abs * raw_var.max(0.0).sqrt();
        if !bound.is_finite() {
            return Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!("compiled {kind:?} standard bound overflows finite f64 range"),
                "Rescale units and sensitivities so compiled contributions remain finite.",
            ));
        }
        Ok(Some(KindBudget {
            kind,
            bound,
            conservative_bound: conservative,
            known_pairs,
            unknown_pairs,
            source_count: items.len(),
        }))
    };

    Ok(CompiledBudget {
        output_unit: target_output_unit.clone(),
        status,
        deterministic_enclosure: compile_kind(UncertaintyKind::DeterministicEnclosure)?,
        standard_uncertainty: compile_kind(UncertaintyKind::StandardUncertainty)?,
        predictive_spread: compile_kind(UncertaintyKind::PredictiveSpread)?,
        discrepancy_set: compile_kind(UncertaintyKind::DiscrepancySet)?,
        contributions,
    })
}

/// Compile the joint budget of an anchored contrast `run_edited - run_anchor + anchor_ref`
/// (`BD-452.06`; §12.3): cancels the anchor ONLY where the graph shows it shared; an `Unstated`
/// anchor sets `BudgetStatus::NoClaim` and refuses contrast band construction under GR-0.
pub fn compile_anchored_contrast_budget(
    graph: &SourceGraph,
    run_edited: &[SourceContribution],
    run_anchor: &[SourceContribution],
    extra_contrast_sources: &[SourceContribution],
    target_output_unit: &BudgetUnit,
) -> Result<CompiledBudget> {
    let mut terms = vec![
        DerivedTerm::new("run-edited", 1.0, run_edited.to_vec()),
        DerivedTerm::new("run-anchor", -1.0, run_anchor.to_vec()),
    ];
    if !extra_contrast_sources.is_empty() {
        terms.push(DerivedTerm::new(
            "contrast-extra",
            1.0,
            extra_contrast_sources.to_vec(),
        ));
    }
    compile_derived(graph, &terms, target_output_unit)
}

/// §25.3 conjunction rule: shared uncertainty NEVER tightens a conjunction bound below either
/// conjunct's own bound (`max(bound_a, bound_b)`).
#[must_use]
pub fn conjunction_bound(bound_a: f64, bound_b: f64) -> f64 {
    bound_a.max(bound_b)
}

pub(crate) fn double_count_refusal(
    first: &UncertaintySourceId,
    second: &UncertaintySourceId,
    detail: &str,
) -> Refusal {
    Refusal::new(
        RefusalCode::SourceDoubleCount,
        format!(
            "source double-count between `{}` and `{}`: {detail}",
            first.as_str(),
            second.as_str()
        ),
        "Remove the duplicated or already-contained reference source contribution so each source is counted once.",
    )
}

fn canon_pair(
    a: &UncertaintySourceId,
    b: &UncertaintySourceId,
) -> (UncertaintySourceId, UncertaintySourceId) {
    if a <= b {
        (a.clone(), b.clone())
    } else {
        (b.clone(), a.clone())
    }
}

fn sorted_sum(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.into_iter().sum()
}

/// Exact Cholesky / pivoted-diagonal PSD check (`R + 1e-12 * I` tolerance for boundary rank-deficient PSD).
fn is_psd(mat: &[Vec<f64>]) -> bool {
    let n = mat.len();
    let mut a: Vec<Vec<f64>> = mat.to_vec();
    for (i, row) in a.iter_mut().enumerate() {
        row[i] += 1e-12;
    }
    let mut l = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i][j];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            if i == j {
                if sum < 0.0 || !sum.is_finite() {
                    return false;
                }
                l[i][j] = sum.sqrt();
            } else if l[j][j] > 0.0 {
                l[i][j] = sum / l[j][j];
            } else if sum.abs() > 1e-10 {
                return false;
            }
        }
    }
    true
}

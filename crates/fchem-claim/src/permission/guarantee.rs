//! `PredictiveGuarantee`, empirical grant guarantee binding, Passport scope rendering, and A12's
//! selection-policy check in `grant()` (BD-451.01, BD-451.03; plan §6.0, §6.3, §6.4, §6.9, §7.2 A12;
//! **ADR-072**, **INV-CLM-72**, **NL-71**, **OPEN-CLM-70**, **OPEN-CLM-02**, `G-CLM-71`).
//!
//! Decision record: **ADR-072** (Appendix J; COVERAGE_CLOSURE row ADR-072) establishes that every
//! empirical grant binds a [`PredictiveGuarantee`] by [`PredictiveGuaranteeRef`] and names the
//! [`SelectionPolicy`] values it covers; an optimizer-selected query requires prospective
//! selected-candidate confirmation across independent episodes (§27.3), a registered selection-aware
//! bound (`OPEN-CLM-70`, default: none registered), or the explicit fallback label
//! `"Estimated, exploratory: selection not covered"` holding `PriorUse` only and preserving the
//! truthful marginal score.
//!
//! No `PredictiveGuarantee` can be forged via struct literal outside this crate (private fields):
//!
//! ```compile_fail
//! use fchem_claim::permission::PredictiveGuarantee;
//! fn forge() -> PredictiveGuarantee {
//!     PredictiveGuarantee { level: 0.95 }
//! }
//! ```
//!
//! No `GrantEntry` for an empirical grant can be forged without a `PredictiveGuaranteeRef`:
//!
//! ```compile_fail,E0451
//! use fchem_claim::permission::{GrantEntry, GrantBasis, OperationGrant, PriorUse};
//! fn forge_entry(g: OperationGrant) -> GrantEntry {
//!     GrantEntry { grant: g, basis: GrantBasis::Gr2, guarantee: None }
//! }
//! ```

use super::grant::{GrantRequest, grant};
use super::policy::GrantContext;
use super::selection::{EpisodeDependenceDesign, SelectionPolicy, hex32};
use super::stats::lower_bound_reaches;
use super::types::{
    ArmContract, GrantBasis, GrantEntry, GrantSet, OperationGrant, PriorUse, Withheld,
};
use super::UsePermission;
use crate::claim::ChemClaim;
use crate::evidence_bridge::ClaimValue;
use crate::refs::{PredictiveGuaranteeRef, TargetFrameRef};
use crate::refusal::{Refusal, RefusalCode, Result};
use std::collections::BTreeMap;

/// Verbatim fallback label under ADR-072 / NL-71 / OPEN-CLM-70 for an uncovered optimizer-selected query.
pub const EXPLORATORY_SELECTION_LABEL: &str = "Estimated, exploratory: selection not covered";

const GUARANTEE_DOMAIN: &str = "org.franken-chemistry.predictive-guarantee.v1";

/// Scope of a [`PredictiveGuarantee`] (§6.3; ADR-072).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuaranteeScope {
    /// Average over the admitted target frame; no conditional validity claimed.
    Marginal,
    /// Conditional validity over named disjoint registered groups supported by a group-conditional design.
    GroupConditional { groups: Vec<String> },
    /// Pointwise validity strictly under a named explicit assumption set.
    PointwiseUnder { assumptions: Vec<String> },
}

/// Support diagnostics attached to a [`PredictiveGuarantee`]: local support, extrapolation distance,
/// and error concentration are diagnostics ONLY and NEVER widen Passport scope beyond `Marginal` (§6.4).
#[derive(Clone, Debug, PartialEq)]
pub enum SupportDiagnostic {
    LocalSupport { summary: String },
    ExtrapolationDistance { metric: String, value: f64 },
    ErrorConcentration { summary: String, fraction: f64 },
}

/// Predictive guarantee bound by [`PredictiveGuaranteeRef`] into every empirical grant (INV-CLM-72;
/// **ADR-072**; §6.3, §6.4).
///
/// Fields are private so guarantees are constructed only through [`PredictiveGuarantee::register`],
/// which validates every field and derives the content-addressed [`PredictiveGuaranteeRef`].
#[derive(Clone, Debug, PartialEq)]
pub struct PredictiveGuarantee {
    id: PredictiveGuaranteeRef,
    frame: TargetFrameRef,
    sampling: String,
    grouping: String,
    event: String,
    level: f64,
    scope: GuaranteeScope,
    selection: Vec<SelectionPolicy>,
    diagnostics: Vec<SupportDiagnostic>,
}

impl PredictiveGuarantee {
    /// Register a validated [`PredictiveGuarantee`] (ADR-072; INV-CLM-72).
    #[allow(clippy::too_many_arguments)]
    pub fn register(
        frame: TargetFrameRef,
        sampling: impl Into<String>,
        grouping: impl Into<String>,
        event: impl Into<String>,
        level: f64,
        scope: GuaranteeScope,
        selection: Vec<SelectionPolicy>,
        diagnostics: Vec<SupportDiagnostic>,
    ) -> Result<Self> {
        let sampling = sampling.into();
        let grouping = grouping.into();
        let event = event.into();
        if sampling.trim().is_empty() || grouping.trim().is_empty() || event.trim().is_empty() {
            return Err(Refusal::malformed(
                "PredictiveGuarantee requires non-blank sampling, grouping, and event descriptions",
            ));
        }
        if !level.is_finite() || !(level > 0.0 && level < 1.0) {
            return Err(Refusal::malformed(&format!(
                "PredictiveGuarantee level {level} must lie strictly in (0, 1)"
            )));
        }
        match &scope {
            GuaranteeScope::Marginal => {}
            GuaranteeScope::GroupConditional { groups } => {
                if groups.is_empty() || groups.iter().any(|g| g.trim().is_empty()) {
                    return Err(Refusal::malformed(
                        "GroupConditional scope requires at least one non-blank group",
                    ));
                }
            }
            GuaranteeScope::PointwiseUnder { assumptions } => {
                if assumptions.is_empty() || assumptions.iter().any(|a| a.trim().is_empty()) {
                    return Err(Refusal::malformed(
                        "PointwiseUnder scope requires at least one non-blank assumption",
                    ));
                }
            }
        }
        for d in &diagnostics {
            match d {
                SupportDiagnostic::ExtrapolationDistance { value, .. } if !value.is_finite() => {
                    return Err(Refusal::malformed("ExtrapolationDistance must be finite"));
                }
                SupportDiagnostic::ErrorConcentration { fraction, .. }
                    if !fraction.is_finite() || !(0.0..=1.0).contains(fraction) =>
                {
                    return Err(Refusal::malformed(
                        "ErrorConcentration fraction must lie in [0, 1]",
                    ));
                }
                _ => {}
            }
        }

        let canonical = canonical_guarantee_bytes(
            frame,
            &sampling,
            &grouping,
            &event,
            level,
            &scope,
            &selection,
        );
        let h = fs_blake3::hash_domain(GUARANTEE_DOMAIN, canonical.as_bytes());
        let id = PredictiveGuaranteeRef::from_full_bytes(*h.as_bytes());

        Ok(Self {
            id,
            frame,
            sampling,
            grouping,
            event,
            level,
            scope,
            selection,
            diagnostics,
        })
    }

    #[must_use]
    pub fn id(&self) -> PredictiveGuaranteeRef {
        self.id
    }

    #[must_use]
    pub fn frame(&self) -> TargetFrameRef {
        self.frame
    }

    #[must_use]
    pub fn sampling(&self) -> &str {
        &self.sampling
    }

    #[must_use]
    pub fn grouping(&self) -> &str {
        &self.grouping
    }

    #[must_use]
    pub fn event(&self) -> &str {
        &self.event
    }

    #[must_use]
    pub fn level(&self) -> f64 {
        self.level
    }

    #[must_use]
    pub fn scope(&self) -> &GuaranteeScope {
        &self.scope
    }

    #[must_use]
    pub fn selection(&self) -> &[SelectionPolicy] {
        &self.selection
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[SupportDiagnostic] {
        &self.diagnostics
    }

    /// Canonical BLAKE3 digest string `b3:<64-hex>` for §56.0 `inputs`.
    #[must_use]
    pub fn digest_b3(&self) -> String {
        format!("b3:{}", hex32(self.id.id().as_bytes()))
    }

    /// Passport scope line (§6.4; BD-451.01): prints `"Marginal"` unless a `GroupConditional`
    /// design or named `PointwiseUnder` assumption set supports more. Support diagnostics NEVER
    /// upgrade `"Marginal"` to conditional validity.
    #[must_use]
    pub fn passport_scope(&self) -> String {
        match &self.scope {
            GuaranteeScope::Marginal => "Marginal".to_owned(),
            GuaranteeScope::GroupConditional { groups } => {
                format!("GroupConditional({})", groups.join(", "))
            }
            GuaranteeScope::PointwiseUnder { assumptions } => {
                format!("PointwiseUnder({})", assumptions.join(", "))
            }
        }
    }

    /// Whether this guarantee explicitly covers `query` (exact field-wise match on policy kind,
    /// episode id, frame law, pool size `M`, estimand, revealed info, and replication level; A12).
    #[must_use]
    pub fn covers_selection(&self, query: &SelectionPolicy) -> bool {
        self.selection.iter().any(|p| p == query)
    }

    /// Return a new guarantee with `removed` dropped from `selection` (monotonicity helper:
    /// removing a policy from a guarantee never adds a grant).
    pub fn without_policy(&self, removed: &SelectionPolicy) -> Result<Self> {
        let kept: Vec<SelectionPolicy> = self
            .selection
            .iter()
            .filter(|p| *p != removed)
            .cloned()
            .collect();
        Self::register(
            self.frame,
            self.sampling.clone(),
            self.grouping.clone(),
            self.event.clone(),
            self.level,
            self.scope.clone(),
            kept,
            self.diagnostics.clone(),
        )
    }
}

fn canonical_guarantee_bytes(
    frame: TargetFrameRef,
    sampling: &str,
    grouping: &str,
    event: &str,
    level: f64,
    scope: &GuaranteeScope,
    selection: &[SelectionPolicy],
) -> String {
    let mut out = String::from("fchem.predictive-guarantee.v1\n");
    out.push_str(&format!("frame\t{}\n", hex32(frame.id().as_bytes())));
    out.push_str(&format!("sampling\t{sampling}\n"));
    out.push_str(&format!("grouping\t{grouping}\n"));
    out.push_str(&format!("event\t{event}\n"));
    out.push_str(&format!("level_bits\t{:016x}\n", level.to_bits()));
    match scope {
        GuaranteeScope::Marginal => out.push_str("scope\tMarginal\n"),
        GuaranteeScope::GroupConditional { groups } => {
            out.push_str(&format!("scope\tGroupConditional\t{}\n", groups.join(",")));
        }
        GuaranteeScope::PointwiseUnder { assumptions } => {
            out.push_str(&format!("scope\tPointwiseUnder\t{}\n", assumptions.join(",")));
        }
    }
    let mut enc_policies: Vec<String> = selection.iter().map(SelectionPolicy::encode).collect();
    enc_policies.sort();
    for p in enc_policies {
        out.push_str("policy_begin\n");
        out.push_str(&p);
        out.push_str("policy_end\n");
    }
    out
}

/// Registry resolving [`PredictiveGuaranteeRef`]s on every empirical grant in a [`GrantSet`] (INV-CLM-72).
#[derive(Clone, Debug, Default)]
pub struct GuaranteeRegistry {
    by_id: BTreeMap<PredictiveGuaranteeRef, PredictiveGuarantee>,
}

impl GuaranteeRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, guarantee: PredictiveGuarantee) -> PredictiveGuaranteeRef {
        let id = guarantee.id();
        self.by_id.insert(id, guarantee);
        id
    }

    #[must_use]
    pub fn get(&self, id: PredictiveGuaranteeRef) -> Option<&PredictiveGuarantee> {
        self.by_id.get(&id)
    }

    /// Verify INV-CLM-72: every empirical grant in `grants` carries a `PredictiveGuaranteeRef`
    /// resolving to exactly one registered [`PredictiveGuarantee`].
    pub fn resolve_empirical_grants<'a>(
        &'a self,
        grants: &GrantSet,
    ) -> Result<Vec<&'a PredictiveGuarantee>> {
        let mut resolved = Vec::new();
        for entry in grants.entries() {
            if is_empirical_grant(entry) {
                let gref = entry.guarantee().ok_or_else(|| {
                    Refusal::new(
                        RefusalCode::SelectionNotCovered,
                        format!(
                            "empirical grant {:?} ({}) lacks a bound PredictiveGuaranteeRef (INV-CLM-72)",
                            entry.grant().kind(),
                            entry.basis().as_str()
                        ),
                        "Bind a registered PredictiveGuaranteeRef on every empirical grant via grant_under_selection().",
                    )
                })?;
                let g = self.get(gref).ok_or_else(|| {
                    Refusal::new(
                        RefusalCode::SelectionNotCovered,
                        format!(
                            "empirical grant {:?} references unregistered PredictiveGuaranteeRef {}",
                            entry.grant().kind(),
                            hex32(gref.id().as_bytes())
                        ),
                        "Register the PredictiveGuarantee in the GuaranteeRegistry before checking grants.",
                    )
                })?;
                resolved.push(g);
            }
        }
        Ok(resolved)
    }
}

/// Whether a [`GrantEntry`] is an empirical grant subject to INV-CLM-72 (all grants except model-free
/// K-VER `GR-7` enclosures and pure `PriorUse` seed-prior entries).
#[must_use]
pub fn is_empirical_grant(entry: &GrantEntry) -> bool {
    !matches!(entry.basis(), GrantBasis::Gr7)
        && !matches!(entry.grant(), OperationGrant::PriorUse(_))
}

/// Prospective selected-candidate confirmation record for route (a) of §6.4 / ADR-072.
///
/// Judged under **OPEN-CLM-02** (FWER by Bonferroni over Clopper–Pearson exact one-sided tests)
/// across distinct independent selection episodes ([`EpisodeDependenceDesign`]; A9; ED-20).
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedCandidateConfirmation {
    pub design: EpisodeDependenceDesign,
    pub successes: u32,
    pub total_units: u32,
    pub contract: ArmContract,
    /// Number of simultaneously tested hypotheses under OPEN-CLM-02 Bonferroni correction (`>= 1`).
    pub bonferroni_m: u32,
}

impl SelectedCandidateConfirmation {
    pub fn verify(&self) -> Result<()> {
        if self.bonferroni_m == 0 {
            return Err(Refusal::malformed("bonferroni_m must be >= 1 (OPEN-CLM-02)"));
        }
        if self.successes > self.total_units || self.total_units == 0 {
            return Err(Refusal::malformed(
                "confirmation requires 0 < total_units and successes <= total_units",
            ));
        }
        // A9 / ED-20: correlated picks inside one episode cannot supply independent episodes.
        self.design
            .require_independent_episodes(self.contract.min_pairs() as usize)?;
        // OPEN-CLM-02: Bonferroni-adjusted Clopper-Pearson exact test.
        let alpha_adj = self.contract.alpha() / f64::from(self.bonferroni_m);
        if !lower_bound_reaches(self.successes, self.total_units, self.contract.p0(), alpha_adj) {
            return Err(Refusal::new(
                RefusalCode::SelectionNotCovered,
                format!(
                    "selected-candidate confirmation failed OPEN-CLM-02 Bonferroni Clopper-Pearson test: \
                     {}/{} successes do not clear p0={} at alpha_adj={alpha_adj:.6}",
                    self.successes,
                    self.total_units,
                    self.contract.p0()
                ),
                "Gather prospective selected-candidate confirmation passing the registered contract, or carry the exploratory label (PriorUse only).",
            ));
        }
        Ok(())
    }
}

/// Selection query accompanying a consuming request to `grant()` (A12; BD-451.03; ADR-072).
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionQuery {
    pub policy: SelectionPolicy,
    /// Route (a): prospective selected-candidate confirmation across independent episodes (§27.3).
    pub confirmation: Option<SelectedCandidateConfirmation>,
    /// Route (b): named selection-aware bound (refuses under OPEN-CLM-70 default until registered).
    pub selection_bound_id: Option<String>,
    /// Route (c): allow fallback to `"Estimated, exploratory: selection not covered"` holding `PriorUse` only.
    pub allow_exploratory_label: bool,
    /// Truthful marginal score preserved unchanged when falling back to the exploratory label.
    pub marginal_score: Option<f64>,
}

/// Outcome of A12's selection-scope check in [`grant_under_selection`] (ADR-072; INV-CLM-72).
#[derive(Clone, Debug, PartialEq)]
pub enum SelectionGrantOutcome {
    /// Guarantee covers the query's policy (or route (a) prospective confirmation passed).
    Covered {
        guarantee: PredictiveGuaranteeRef,
        grants: GrantSet,
    },
    /// Route (c) fallback: `"Estimated, exploratory: selection not covered"`, holding `PriorUse`
    /// only and preserving the truthful marginal score (NL-71; OPEN-CLM-70).
    Exploratory {
        label: &'static str,
        marginal_score: Option<f64>,
        guarantee: PredictiveGuaranteeRef,
        grants: GrantSet,
    },
}

impl SelectionGrantOutcome {
    #[must_use]
    pub fn grants(&self) -> &GrantSet {
        match self {
            Self::Covered { grants, .. } | Self::Exploratory { grants, .. } => grants,
        }
    }

    #[must_use]
    pub fn guarantee(&self) -> PredictiveGuaranteeRef {
        match self {
            Self::Covered { guarantee, .. } | Self::Exploratory { guarantee, .. } => *guarantee,
        }
    }

    #[must_use]
    pub fn exploratory_label(&self) -> Option<&'static str> {
        match self {
            Self::Covered { .. } => None,
            Self::Exploratory { label, .. } => Some(*label),
        }
    }
}

/// Run [`grant()`] with INV-CLM-72 guarantee binding and A12's selection-scope check (BD-451.01,
/// BD-451.03; ADR-072; NL-71; OPEN-CLM-70).
///
/// - Every empirical grant entry in the returned [`GrantSet`] carries `guarantee.id()` (INV-CLM-72).
/// - A grant applies ONLY if `guarantee` lists `query.policy` with matching kind, episode scope,
///   frame law, pool size `M`, estimand, revealed info, and replication level; otherwise refuses
///   `FCHEM-CLM-SELECTION-NOT-COVERED` unless an optimizer-selected query passes route (a)
///   confirmation or takes route (c) exploratory fallback (`PriorUse` only).
/// - Route (b) (registered selection-aware bound) refuses `FCHEM-CLM-SELECTION-NOT-COVERED` while
///   OPEN-CLM-70 registers no bound.
pub fn grant_under_selection<U: ClaimValue>(
    claim: &ChemClaim<U>,
    request: &GrantRequest<'_>,
    context: &GrantContext,
    guarantee: &PredictiveGuarantee,
    query: &SelectionQuery,
) -> Result<SelectionGrantOutcome> {
    let base = grant(claim, request, context)?;

    // Bind guarantee.id() onto every empirical grant entry (INV-CLM-72).
    let bound_entries: Vec<GrantEntry> = base
        .entries()
        .iter()
        .map(|e| {
            if is_empirical_grant(e) {
                GrantEntry::with_guarantee(e.grant().clone(), e.basis(), guarantee.id())
            } else {
                e.clone()
            }
        })
        .collect();
    let bound_set = GrantSet::assemble(
        base.claim(),
        base.policy_fingerprint().to_owned(),
        bound_entries,
        base.withheld().to_vec(),
    );

    // Direct A12 coverage: guarantee explicitly lists the query's SelectionPolicy (exact match on
    // policy kind, episode scope, frame law, pool size M, estimand, revealed info, replication).
    if guarantee.covers_selection(&query.policy) {
        return Ok(SelectionGrantOutcome::Covered {
            guarantee: guarantee.id(),
            grants: bound_set,
        });
    }

    // Uncovered non-optimizer query (`RandomFromFrame` or `PreNamed` with mismatched policy/episode/M):
    // always refuses FCHEM-CLM-SELECTION-NOT-COVERED (A12).
    if !query.policy.kind.is_optimizer_selected() {
        return Err(selection_not_covered(&query.policy, guarantee));
    }

    // Uncovered OptimizerSelected query (§6.4 / ADR-072 routes (a), (b), (c)):
    // Route (b): OPEN-CLM-70 default registers NO selection-aware bound -> refuses.
    if let Some(bound_id) = &query.selection_bound_id {
        return Err(Refusal::new(
            RefusalCode::SelectionNotCovered,
            format!(
                "selection-aware bound `{bound_id}` is not registered under OPEN-CLM-70 default (no selection-aware bounds admitted yet)"
            ),
            "Supply prospective selected-candidate confirmation across independent episodes (route a) or carry the exploratory label (route c, PriorUse only).",
        ));
    }

    // Route (a): prospective selected-candidate confirmation across independent episodes (§27.3).
    if let Some(conf) = &query.confirmation {
        conf.verify()?;
        return Ok(SelectionGrantOutcome::Covered {
            guarantee: guarantee.id(),
            grants: bound_set,
        });
    }

    // Route (c): explicit exploratory label holding PriorUse ONLY and keeping the truthful marginal score.
    if query.allow_exploratory_label {
        let mut withheld = bound_set.withheld().to_vec();
        for kind in [
            UsePermission::Rank,
            UsePermission::AnchoredDelta,
            UsePermission::AbsoluteThreshold,
        ] {
            withheld.push(Withheld::new(
                kind,
                selection_not_covered(&query.policy, guarantee),
            ));
        }
        // Only PriorUse survives under the exploratory label (never Rank, Contrast, or Threshold).
        let prior_entries = vec![GrantEntry::with_guarantee(
            OperationGrant::PriorUse(PriorUse::new()),
            GrantBasis::Gr1,
            guarantee.id(),
        )];
        let exploratory_set = GrantSet::assemble(
            bound_set.claim(),
            bound_set.policy_fingerprint().to_owned(),
            prior_entries,
            withheld,
        );
        return Ok(SelectionGrantOutcome::Exploratory {
            label: EXPLORATORY_SELECTION_LABEL,
            marginal_score: query.marginal_score,
            guarantee: guarantee.id(),
            grants: exploratory_set,
        });
    }

    Err(selection_not_covered(&query.policy, guarantee))
}

fn selection_not_covered(query: &SelectionPolicy, guarantee: &PredictiveGuarantee) -> Refusal {
    Refusal::new(
        RefusalCode::SelectionNotCovered,
        format!(
            "A12 (INV-CLM-72): query selection policy (kind={}, pool_size_m={}, estimand={}) is not covered by \
             PredictiveGuarantee {} (lists {} policy/policies)",
            query.kind.tag_name(),
            query.pool_size_m,
            query.estimand.as_str(),
            guarantee.digest_b3(),
            guarantee.selection().len()
        ),
        "Run prospective selected-candidate confirmation across independent episodes (§27.3) or carry the exploratory label (PriorUse only).",
    )
}

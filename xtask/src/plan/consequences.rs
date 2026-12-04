//! Scoped consequences, six-field scope enforcement, §54.0 rule 7 conclusion conditions (including
//! PD-458 rejection, the 63-per-arm superiority fixture, and PD-15 deterministic violations), and
//! the evidence-dependency query `cargo xtask plan check --consequences <event>`
//! (BD-610.01–.10; G-VV-101; §54.0 rule 7; ADR-114; R3X review, AR19; R6X review, ED-21).
//!
//! Propagation traverses ONLY evidence dependencies (`science` bead edges, dataset→record
//! `required_evidence` / `evidence_deps` links, and `produces` links), NEVER `policy` or
//! `resource` edges and NEVER phase adjacency.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use crate::json::format_json_string as jstr;
use crate::plan::spec::{EdgeKind, PlanSpec};
use crate::plan::status::{
    PortfolioAction, ScientificConclusion, StatusRecord, StatusScope, TestDisposition,
    validate_status_record,
};

/// Two-sided 95% normal quantile (`z_{0.975}`, matching one-sided `α = 0.025`).
pub const Z_ALPHA_0_025: f64 = 1.959_963_984_540_054;

/// Missing or blank six-field scope tuple on a gate, kill, or branch record (`BD-610.01`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeViolation {
    pub record_kind: String,
    pub record_id: String,
    pub detail: String,
}

impl ScopeViolation {
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"record_kind\":{},\"record_id\":{},\"detail\":{}}}",
            jstr(&self.record_kind),
            jstr(&self.record_id),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for ScopeViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FAIL [G-VV-101/missing-scope] {} `{}`: {}",
            self.record_kind, self.record_id, self.detail
        )
    }
}

/// Verify that every gate, kill, and branch_condition record in `spec` carries a complete,
/// non-empty six-field `(hypothesis, operation, material_family, observable, domain, intended_use)`
/// scope tuple (`BD-610.01`; §54.0 rule 7).
#[must_use]
pub fn check_record_scopes(spec: &PlanSpec) -> Vec<ScopeViolation> {
    let mut violations = Vec::new();
    let mut check_opt = |kind: &str, id: &str, scope: Option<&StatusScope>| match scope {
        None => violations.push(ScopeViolation {
            record_kind: kind.to_owned(),
            record_id: id.to_owned(),
            detail: format!("{kind} `{id}` missing required six-field §54.0 rule 7 `scope` tuple"),
        }),
        Some(sc) => {
            if let Err(err) = sc.validate() {
                violations.push(ScopeViolation {
                    record_kind: kind.to_owned(),
                    record_id: id.to_owned(),
                    detail: format!("{kind} `{id}` invalid `scope`: {err}"),
                });
            }
        }
    };
    for g in &spec.gates {
        check_opt("gate", &g.id, g.scope.as_ref());
    }
    for k in &spec.kills {
        check_opt("kill", &k.id, k.scope.as_ref());
    }
    for b in &spec.branch_conditions {
        check_opt("branch_condition", &b.id, b.scope.as_ref());
    }
    violations.sort();
    violations
}

/// Evaluated §54.0 rule 7 two-arm superiority trial outcome (`BD-610.03`, `BD-610.08`).
#[derive(Debug, Clone, PartialEq)]
pub struct SuperiorityTrialOutcome {
    pub observed_diff: f64,
    pub standard_error: f64,
    pub z_stat: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
    pub min_useful_effect: f64,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub conclusion_rule: Option<String>,
}

/// Evaluate a two-arm superiority comparison under §54.0 rule 7 (`BD-610.03`, `BD-610.08`).
///
/// Matches the §54.0 rule 7 computed fixture (`σ = 1.0`, `n = 63` per arm, one-sided `α = 0.025`,
/// registered minimum useful effect `0.30`):
/// - `observed_diff = 0.20` -> `SE ≈ 0.1782`, 95% CI `[-0.149, 0.549]` -> `CriterionNotMet`,
///   `Inconclusive`, `Stop`.
/// - `observed_diff = -0.10` -> 95% CI `[-0.449, 0.249]` (wholly below `0.30`) ->
///   `CriterionNotMet`, `EvidenceOfNoMaterialBenefit`, `Stop`.
///
/// # Errors
/// Fails on non-finite/non-positive `sigma`, zero `n_per_arm`, or non-finite inputs.
pub fn evaluate_superiority_trial(
    sigma: f64,
    n_per_arm: u64,
    min_useful_effect: f64,
    observed_diff: f64,
    z_critical: f64,
) -> Result<SuperiorityTrialOutcome, String> {
    if !sigma.is_finite() || sigma <= 0.0 {
        return Err(format!("sigma must be finite and > 0, got {sigma}"));
    }
    if n_per_arm == 0 {
        return Err("n_per_arm must be >= 1".to_owned());
    }
    if !min_useful_effect.is_finite() || !observed_diff.is_finite() || !z_critical.is_finite() {
        return Err("trial parameters must be finite".to_owned());
    }
    if z_critical <= 0.0 {
        return Err(format!("z_critical must be > 0, got {z_critical}"));
    }
    let se = (2.0 * sigma * sigma / (n_per_arm as f64)).sqrt();
    let z_stat = observed_diff / se;
    let half_width = z_critical * se;
    let ci_lower = observed_diff - half_width;
    let ci_upper = observed_diff + half_width;

    if z_stat >= z_critical {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            conclusion_rule: None,
        })
    } else if ci_upper < min_useful_effect {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::EvidenceOfNoMaterialBenefit,
            portfolio_action: PortfolioAction::Stop,
            conclusion_rule: Some(format!(
                "registered equivalence/upper-effect bound: observed 95% CI upper {ci_upper:.3} < min_useful_effect {min_useful_effect:.3}"
            )),
        })
    } else {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            conclusion_rule: None,
        })
    }
}

/// Construct and validate a §54.0 rule 7 [`StatusRecord`] for a deterministic universal-assertion
/// violation such as PD-15 mass-closure failure (`BD-610.09`).
///
/// # Errors
/// Fails if scope or witness fields are empty or violate §54.0 rule 7.
pub fn record_deterministic_counterexample(
    id: impl Into<String>,
    subject_id: impl Into<String>,
    evidence: impl Into<String>,
    witness_rule: impl Into<String>,
    scope: StatusScope,
) -> Result<StatusRecord, String> {
    let rec = StatusRecord {
        id: id.into(),
        subject_id: subject_id.into(),
        evidence: evidence.into(),
        scope,
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::CounterexampleFound,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: None,
        conclusion_rule: Some(witness_rule.into()),
        reopen_conditions: None,
    };
    validate_status_record(&rec)?;
    Ok(rec)
}

/// Policy descriptor for a status-mapping table checked against PD-458 (`BD-610.03`, `BD-610.09`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusMapPolicy {
    pub maps_every_criterion_not_met_to_disproven: bool,
    pub infers_no_benefit_from_planned_power_alone: bool,
    pub requires_registered_observed_bound_for_no_benefit: bool,
    pub requires_named_refuting_observation_for_disproven: bool,
}

impl StatusMapPolicy {
    /// Honest §54.0 rule 7 policy.
    #[must_use]
    pub const fn honest_rule_7() -> Self {
        Self {
            maps_every_criterion_not_met_to_disproven: false,
            infers_no_benefit_from_planned_power_alone: false,
            requires_registered_observed_bound_for_no_benefit: true,
            requires_named_refuting_observation_for_disproven: true,
        }
    }
}

/// Reject PD-458 status maps that conflate `CriterionNotMet` with `Disproven` or infer
/// `EvidenceOfNoMaterialBenefit` from planned power alone (`BD-610.03`, `BD-610.09`).
///
/// # Errors
/// Returns every PD-458 / §54.0 rule 7 violation found.
pub fn validate_status_map_policy(policy: &StatusMapPolicy) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    if policy.maps_every_criterion_not_met_to_disproven {
        errs.push(
            "PD-458: status map must never send every `CriterionNotMet` to `Disproven` (§54.0 rule 7)"
                .to_owned(),
        );
    }
    if policy.infers_no_benefit_from_planned_power_alone {
        errs.push(
            "PD-458: status map must never infer `EvidenceOfNoMaterialBenefit` from planned power alone without an observed bound"
                .to_owned(),
        );
    }
    if !policy.requires_registered_observed_bound_for_no_benefit {
        errs.push(
            "§54.0 rule 7: `EvidenceOfNoMaterialBenefit` requires a registered observed equivalence/upper-effect/futility bound"
                .to_owned(),
        );
    }
    if !policy.requires_named_refuting_observation_for_disproven {
        errs.push(
            "§54.0 rule 7: `Disproven` requires a registered rule naming the scoped hypothesis and refuting observation"
                .to_owned(),
        );
    }
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

/// Directed evidence-dependency edge relation permitted in the BD-610 graph (`BD-610.04`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceRelation {
    /// Bead `to` consumes bead `from`'s scientific output (`EdgeKind::Science` ONLY).
    ScienceBeadEdge,
    /// Dataset / artifact / law `from` supplies evidence to record `to`.
    DatasetToRecord,
    /// Bead `from` produces output artifact / gate / claim `to`.
    BeadProduces,
    /// Claim effect `to` depends on gate `from`.
    GateToClaimEffect,
    /// Operation `to` depends on required evidence `from`.
    EvidenceToOperation,
    /// Claim effect `to` depends on operation `from`.
    OperationToClaimEffect,
}

impl EvidenceRelation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ScienceBeadEdge => "science_edge",
            Self::DatasetToRecord => "dataset_to_record",
            Self::BeadProduces => "bead_produces",
            Self::GateToClaimEffect => "gate_to_claim_effect",
            Self::EvidenceToOperation => "evidence_to_operation",
            Self::OperationToClaimEffect => "operation_to_claim_effect",
        }
    }
}

/// One directed edge in the forward impact graph (`source_dependency -> dependent_record`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EvidenceEdge {
    pub from: String,
    pub to: String,
    pub relation: EvidenceRelation,
}

/// Evidence-dependency graph built strictly from `science` edges and dataset→record links
/// (`BD-610.04`; NEVER `policy` or `resource` edges).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceGraph {
    pub forward: BTreeMap<String, Vec<EvidenceEdge>>,
    pub ignored_policy_edges: usize,
    pub ignored_resource_edges: usize,
}

impl EvidenceGraph {
    /// Build the forward evidence-dependency graph from a compiled [`PlanSpec`].
    #[must_use]
    pub fn from_spec(spec: &PlanSpec) -> Self {
        let mut edge_set: BTreeSet<EvidenceEdge> = BTreeSet::new();
        let mut ignored_policy_edges = 0usize;
        let mut ignored_resource_edges = 0usize;

        for bead in &spec.beads {
            for e in &bead.edges {
                match e.kind {
                    EdgeKind::Science => {
                        // `bead` depends on `e.to` -> forward impact runs `e.to -> bead.id`.
                        edge_set.insert(EvidenceEdge {
                            from: e.to.clone(),
                            to: bead.id.clone(),
                            relation: EvidenceRelation::ScienceBeadEdge,
                        });
                    }
                    EdgeKind::Policy => ignored_policy_edges += 1,
                    EdgeKind::Resource => ignored_resource_edges += 1,
                }
            }
            for dep in &bead.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: bead.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
            for prod in &bead.produces {
                edge_set.insert(EvidenceEdge {
                    from: bead.id.clone(),
                    to: prod.clone(),
                    relation: EvidenceRelation::BeadProduces,
                });
            }
        }

        for ev in &spec.required_evidence {
            edge_set.insert(EvidenceEdge {
                from: ev.id.clone(),
                to: ev.subject_id.clone(),
                relation: EvidenceRelation::DatasetToRecord,
            });
            if let Some(ref pb) = ev.producer_bead {
                edge_set.insert(EvidenceEdge {
                    from: pb.clone(),
                    to: ev.id.clone(),
                    relation: EvidenceRelation::BeadProduces,
                });
            }
        }

        for gate in &spec.gates {
            for dep in &gate.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: gate.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
            for eff_id in &gate.allowed_claim_effects {
                edge_set.insert(EvidenceEdge {
                    from: gate.id.clone(),
                    to: eff_id.clone(),
                    relation: EvidenceRelation::GateToClaimEffect,
                });
            }
        }
        for kill in &spec.kills {
            for dep in &kill.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: kill.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
        }
        for br in &spec.branch_conditions {
            for dep in &br.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: br.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
        }
        for op in &spec.operations {
            for ev in &op.required_evidence {
                edge_set.insert(EvidenceEdge {
                    from: ev.clone(),
                    to: op.id.clone(),
                    relation: EvidenceRelation::EvidenceToOperation,
                });
            }
            for eff_id in &op.allowed_claim_effects {
                edge_set.insert(EvidenceEdge {
                    from: op.id.clone(),
                    to: eff_id.clone(),
                    relation: EvidenceRelation::OperationToClaimEffect,
                });
            }
        }
        for eff in &spec.allowed_claim_effects {
            for gid in &eff.requires_gates {
                edge_set.insert(EvidenceEdge {
                    from: gid.clone(),
                    to: eff.id.clone(),
                    relation: EvidenceRelation::GateToClaimEffect,
                });
            }
        }

        let mut forward: BTreeMap<String, Vec<EvidenceEdge>> = BTreeMap::new();
        for edge in edge_set {
            forward.entry(edge.from.clone()).or_default().push(edge);
        }
        Self {
            forward,
            ignored_policy_edges,
            ignored_resource_edges,
        }
    }

    /// Compute the exact forward reachable set (strictly downstream of `event`)
    /// along with deterministic shortest witness paths.
    #[must_use]
    pub fn forward_closure(&self, event: &str) -> BTreeMap<String, Vec<String>> {
        let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut queue: VecDeque<(String, Vec<String>)> = VecDeque::new();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(event.to_owned());
        queue.push_back((event.to_owned(), vec![event.to_owned()]));

        while let Some((curr, path)) = queue.pop_front() {
            if let Some(edges) = self.forward.get(&curr) {
                for edge in edges {
                    if visited.insert(edge.to.clone()) {
                        let mut next_path = path.clone();
                        next_path.push(edge.to.clone());
                        paths.insert(edge.to.clone(), next_path.clone());
                        queue.push_back((edge.to.clone(), next_path));
                    }
                }
            }
        }
        paths
    }
}

/// One downstream record reached by `xtask plan check --consequences <event>` (`BD-610.05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffectedRecord {
    pub id: String,
    pub kind: String,
    pub scope: Option<StatusScope>,
    pub witness_path: Vec<String>,
}

impl AffectedRecord {
    #[must_use]
    pub fn to_json(&self) -> String {
        let sc = match &self.scope {
            None => "null".to_owned(),
            Some(s) => format!(
                "{{\"hypothesis\":{},\"operation\":{},\"material_family\":{},\"observable\":{},\"domain\":{},\"intended_use\":{}}}",
                jstr(&s.hypothesis),
                jstr(&s.operation),
                jstr(&s.material_family),
                jstr(&s.observable),
                jstr(&s.domain),
                jstr(&s.intended_use)
            ),
        };
        let wp: Vec<String> = self.witness_path.iter().map(|s| jstr(s)).collect();
        format!(
            "{{\"id\":{},\"kind\":{},\"scope\":{sc},\"witness_path\":[{}]}}",
            jstr(&self.id),
            jstr(&self.kind),
            wp.join(",")
        )
    }
}

/// Full result of `cargo xtask plan check --consequences <event>` (`BD-610.05`; `G-VV-101`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsequenceReport {
    pub event: String,
    pub affected: Vec<AffectedRecord>,
    pub requalification_set: Vec<String>,
    pub unaffected_beads: Vec<String>,
    pub ignored_policy_edges: usize,
    pub ignored_resource_edges: usize,
}

impl ConsequenceReport {
    /// True if `record_id` lies in the event's affected consequence set.
    #[must_use]
    pub fn reaches(&self, record_id: &str) -> bool {
        self.affected.iter().any(|a| a.id == record_id)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let aff: Vec<String> = self.affected.iter().map(AffectedRecord::to_json).collect();
        let req: Vec<String> = self.requalification_set.iter().map(|s| jstr(s)).collect();
        let unaff: Vec<String> = self.unaffected_beads.iter().map(|s| jstr(s)).collect();
        format!(
            "{{\"gate\":\"G-VV-101\",\"event\":{},\"affected_count\":{},\"affected\":[{}],\"requalification_set\":[{}],\"unaffected_beads\":[{}],\"ignored_policy_edges\":{},\"ignored_resource_edges\":{}}}",
            jstr(&self.event),
            self.affected.len(),
            aff.join(","),
            req.join(","),
            unaff.join(","),
            self.ignored_policy_edges,
            self.ignored_resource_edges
        )
    }
}

impl fmt::Display for ConsequenceReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "G-VV-101 consequences for `{}`: {} affected record(s), {} in requalification set, {} unaffected bead(s) (ignored policy_edges={}, resource_edges={})",
            self.event,
            self.affected.len(),
            self.requalification_set.len(),
            self.unaffected_beads.len(),
            self.ignored_policy_edges,
            self.ignored_resource_edges
        )?;
        for a in &self.affected {
            let scope_tag = a.scope.as_ref().map_or_else(
                || "unscoped".to_owned(),
                |s| format!("{}/{}", s.material_family, s.observable),
            );
            writeln!(
                f,
                "  affected [{}] `{}` ({scope_tag}) via {}",
                a.kind,
                a.id,
                a.witness_path.join(" -> ")
            )?;
        }
        if !self.requalification_set.is_empty() {
            writeln!(
                f,
                "  requalification_set: {}",
                self.requalification_set.join(", ")
            )?;
        }
        if !self.unaffected_beads.is_empty() {
            writeln!(
                f,
                "  unaffected_beads: {}",
                self.unaffected_beads.join(", ")
            )?;
        }
        Ok(())
    }
}

/// Propagate `event` strictly along evidence dependencies in `spec` (`BD-610.05`; `G-VV-101`).
#[must_use]
pub fn query_consequences(spec: &PlanSpec, event: &str) -> ConsequenceReport {
    let graph = EvidenceGraph::from_spec(spec);
    let closure = graph.forward_closure(event);

    let status_by_id: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.id.as_str(), s))
        .collect();
    let status_by_subject: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.subject_id.as_str(), s))
        .collect();

    let mut kind_map: BTreeMap<&str, (&'static str, Option<StatusScope>)> = BTreeMap::new();
    for g in &spec.gates {
        let sc = g
            .scope
            .clone()
            .or_else(|| {
                g.status_id
                    .as_deref()
                    .and_then(|sid| status_by_id.get(sid))
                    .map(|s| s.scope.clone())
            })
            .or_else(|| {
                status_by_subject
                    .get(g.id.as_str())
                    .map(|s| s.scope.clone())
            });
        kind_map.insert(g.id.as_str(), ("gate", sc));
    }
    for k in &spec.kills {
        let sc = k
            .scope
            .clone()
            .or_else(|| {
                k.status_id
                    .as_deref()
                    .and_then(|sid| status_by_id.get(sid))
                    .map(|s| s.scope.clone())
            })
            .or_else(|| {
                status_by_subject
                    .get(k.id.as_str())
                    .map(|s| s.scope.clone())
            });
        kind_map.insert(k.id.as_str(), ("kill", sc));
    }
    for b in &spec.branch_conditions {
        let sc = b.scope.clone().or_else(|| {
            status_by_subject
                .get(b.id.as_str())
                .map(|s| s.scope.clone())
        });
        kind_map.insert(b.id.as_str(), ("branch_condition", sc));
    }
    for b in &spec.beads {
        let sc = status_by_subject
            .get(b.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(b.id.as_str(), ("bead", sc));
    }
    for ev in &spec.required_evidence {
        kind_map
            .entry(ev.id.as_str())
            .or_insert(("required_evidence", None));
    }
    for op in &spec.operations {
        let sc = status_by_subject
            .get(op.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(op.id.as_str(), ("operation", sc));
    }
    for eff in &spec.allowed_claim_effects {
        let sc = status_by_subject
            .get(eff.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(eff.id.as_str(), ("allowed_claim_effect", sc));
    }

    let mut affected = Vec::with_capacity(closure.len());
    let mut requal: BTreeSet<String> = BTreeSet::new();
    for (id, witness_path) in closure {
        let (kind, scope) = kind_map
            .get(id.as_str())
            .cloned()
            .unwrap_or(("external_node", None));
        if matches!(
            kind,
            "gate" | "kill" | "branch_condition" | "allowed_claim_effect" | "operation"
        ) {
            requal.insert(id.clone());
        }
        affected.push(AffectedRecord {
            id,
            kind: kind.to_owned(),
            scope,
            witness_path,
        });
    }

    let affected_ids: BTreeSet<&str> = affected.iter().map(|a| a.id.as_str()).collect();
    let mut unaffected_beads: Vec<String> = spec
        .beads
        .iter()
        .filter(|b| b.id != event && !affected_ids.contains(b.id.as_str()))
        .map(|b| b.id.clone())
        .collect();
    unaffected_beads.sort();

    ConsequenceReport {
        event: event.to_owned(),
        affected,
        requalification_set: requal.into_iter().collect(),
        unaffected_beads,
        ignored_policy_edges: graph.ignored_policy_edges,
        ignored_resource_edges: graph.ignored_resource_edges,
    }
}

/// G-VV-101 arm validator (`BD-610.06`, `BD-610.07`): verify that every expected affected record
/// is reached and NO record in `must_stay_unaffected` was leaked into by phase adjacency.
///
/// # Errors
/// Names any missing affected record or any leaked unaffected record.
pub fn validate_scoped_propagation(
    report: &ConsequenceReport,
    must_affect: &[&str],
    must_stay_unaffected: &[&str],
) -> Result<(), String> {
    for &id in must_affect {
        if !report.reaches(id) {
            return Err(format!(
                "G-VV-101: event `{}` failed to reach dependent record `{id}`",
                report.event
            ));
        }
    }
    for &id in must_stay_unaffected {
        if report.reaches(id) {
            return Err(format!(
                "G-VV-101: event `{}` leaked into unrelated record `{id}` (phase-adjacency / non-evidence propagation forbidden)",
                report.event
            ));
        }
    }
    Ok(())
}

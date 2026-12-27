//! Measurement-model audit and dependency-graph circularity check (BD-560.01–.05; plan §6.7, §30.9,
//! §34.7, §50.1 `G-DATA-99`, INV-DATA-96, INV-CLM-13, ADR-099, ED-07, ED-10, PD-441).
//!
//! Before a datum counts toward any gate, its [`TargetAudit`] records the directed dependency graph
//! linking the target's measurement equation, fitted or assumed inputs, raw channels (if available),
//! calibration/nuisance sources (carrying `UncertaintySourceId`), exogenous conditions, and the
//! evaluated provider.
//!
//! - Refuses `Tautology` and `TrainTestLeakage` with `FCHEM-DATA-CIRCULAR-TARGET`.
//! - Permits `SharedExogenousCondition` and `CommonMeasurementError` at conditional scope with each
//!   shared `UncertaintySourceId` counted once in §6.7's `fchem_claim::budget::SourceGraph` (never
//!   refuses on set intersection alone; PD-441).
//! - Keeps derived targets (`nu_e`) and observed endpoints (`E'`) in one `DependenceGroupId`, and
//!   never upgrades a target's class without a new independent `PhysicalMeasurementEventId`.
//! - At M1, refuses `FittedParameter` and `LatentStateInference` targets offered as observations with
//!   `FCHEM-GYM-SCORING-TARGET` (until BD-456's §10.2 `ScoringTarget` lands in M2), and refuses any
//!   anchor chain containing a `LatentStateInference` step (INV-CLM-13).
//!
//! No `.powi()` calls are used (CG5-03).

use fchem_claim::budget::{
    BudgetUnit, CompiledBudget, DerivedTerm, SensitivityRef, SourceContribution, SourceGraph,
    SourceNode, SourceScope, UncertaintyKind, UncertaintySourceId, compile_derived,
};
use fchem_packs::identity::{ChainRoot, DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{ProvenanceStep, TransformRole};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

/// Canonical §29.6 refusal code for circular targets (`Tautology` or `TrainTestLeakage`; INV-DATA-96).
pub const CODE_CIRCULAR_TARGET: &str = "FCHEM-DATA-CIRCULAR-TARGET";

/// Canonical §29.6 refusal code for M1 `FittedParameter` / `LatentStateInference` scoring attempts (ED-10).
pub const CODE_SCORING_TARGET: &str = "FCHEM-GYM-SCORING-TARGET";

/// Canonical §29.6 refusal code when an anchor chain has no steps or carries a `LatentStateInference` step (INV-CLM-13).
pub const CODE_MISSING_ANCHOR: &str = "FCHEM-CLM-MISSING-ANCHOR";

/// Canonical §29.6 refusal code when an anchor chain carries a fit or forward-prediction step (A8, §7.2).
pub const CODE_SYNTHETIC_PROVENANCE: &str = "FCHEM-CLM-SYNTHETIC-PROVENANCE";

/// Exact 2019 SI molar gas constant `R = N_A * k_B` in `J / (mol * K)`.
pub const GAS_CONSTANT_R_J_MOL_K: f64 = 8.314_462_618;

/// Typed refusal from target-audit construction, classification, or scoring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetAuditRefusal {
    /// Canonical §29.6 `FCHEM-<AREA>-<CODE>`, or `None` for structural/malformed audit errors.
    pub code: Option<&'static str>,
    pub reason: String,
    pub repair: String,
}

impl TargetAuditRefusal {
    fn coded(code: &'static str, reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: Some(code),
            reason: reason.into(),
            repair: repair.into(),
        }
    }

    fn structural(reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: None,
            reason: reason.into(),
            repair: repair.into(),
        }
    }
}

impl fmt::Display for TargetAuditRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (repair: {})",
            self.code.unwrap_or("target-audit-invalid"),
            self.reason,
            self.repair
        )
    }
}

impl std::error::Error for TargetAuditRefusal {}

/// The four shared-node kinds in §34.7 (`TargetAudit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SharedNodeKind {
    /// Relationship assumed to derive the target is also used by the evaluated provider.
    Tautology,
    /// Directed path from the target into the provider's fitting, tuning, or inversion.
    TrainTestLeakage,
    /// Shared calibration or instrument nuisance source (counted once in §6.7's graph).
    CommonMeasurementError,
    /// Shared measured exogenous condition (T, geometry, mass, boundary condition).
    SharedExogenousCondition,
}

impl SharedNodeKind {
    pub const ALL: [Self; 4] = [
        Self::Tautology,
        Self::TrainTestLeakage,
        Self::CommonMeasurementError,
        Self::SharedExogenousCondition,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tautology => "Tautology",
            Self::TrainTestLeakage => "TrainTestLeakage",
            Self::CommonMeasurementError => "CommonMeasurementError",
            Self::SharedExogenousCondition => "SharedExogenousCondition",
        }
    }

    pub fn parse(s: &str) -> Result<Self, TargetAuditRefusal> {
        match s {
            "Tautology" => Ok(Self::Tautology),
            "TrainTestLeakage" => Ok(Self::TrainTestLeakage),
            "CommonMeasurementError" => Ok(Self::CommonMeasurementError),
            "SharedExogenousCondition" => Ok(Self::SharedExogenousCondition),
            other => Err(TargetAuditRefusal::structural(
                format!("unknown SharedNodeKind `{other}`"),
                "use one of Tautology, TrainTestLeakage, CommonMeasurementError, SharedExogenousCondition",
            )),
        }
    }
}

/// The four §34.7 validation target classes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetClass {
    /// Direct experimental endpoint (e.g. DMA E' at stated frequency and T, sol fraction).
    IndependentEndpoint,
    /// Derived under a stated physical or evaluation model (e.g. nu_e from E' = 3 nu_e R T).
    IndirectUnderModel {
        equation: String,
        assumptions: Vec<String>,
    },
    /// Fitted constitutive parameter (Prony spectrum, WLF pair, Avrami exponent); validates nothing as observation.
    FittedParameter,
    /// Untraced compilation / handbook table; validates nothing until traced to primary events.
    SecondaryCompilation,
}

impl TargetClass {
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::IndependentEndpoint => "IndependentEndpoint",
            Self::IndirectUnderModel { .. } => "IndirectUnderModel",
            Self::FittedParameter => "FittedParameter",
            Self::SecondaryCompilation => "SecondaryCompilation",
        }
    }

    /// Monotone rank used by BD-560.04 to enforce that a target's class never upgrades without a new
    /// independent `PhysicalMeasurementEventId`.
    pub const fn monotone_rank(&self) -> u8 {
        match self {
            Self::SecondaryCompilation => 0,
            Self::FittedParameter => 1,
            Self::IndirectUnderModel { .. } => 2,
            Self::IndependentEndpoint => 3,
        }
    }
}

/// Provenance root of a validation target (§30.9, §34.7, §36.8).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TargetRoot {
    /// Authenticated physical lab acquisition or reported event (`ChainRoot`).
    Authenticated(ChainRoot),
    /// Critically evaluated reference root — always classed `IndirectUnderModel { evaluation model }`.
    EvaluatedReference {
        evaluation_model: String,
        root: ChainRoot,
    },
    /// Secondary compilation not yet traced to primary events.
    SecondarySource { label: String },
}

/// Role of a node in a [`TargetAudit`] directed dependency graph (§34.7).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuditNodeRole {
    /// The validation target observable being audited.
    TargetObservable { label: String },
    /// The measurement equation deriving the target (or evaluation model).
    MeasurementEquation { label: String },
    /// Fitted or assumed input used by the target derivation and/or provider.
    FittedOrAssumedInput { label: String },
    /// Raw instrument channel feeding the target (if available).
    RawChannel { label: String },
    /// Calibration or nuisance source carrying its canonical §6.7 `UncertaintySourceId`.
    CalibrationOrNuisance { source: UncertaintySourceId },
    /// Exogenous measured condition (T, geometry, mass, boundary condition).
    ExogenousCondition {
        label: String,
        source: Option<UncertaintySourceId>,
    },
    /// The evaluated predictor / provider being tested against the target.
    EvaluatedProvider { label: String },
}

impl AuditNodeRole {
    pub const fn tag_name(&self) -> &'static str {
        match self {
            Self::TargetObservable { .. } => "TargetObservable",
            Self::MeasurementEquation { .. } => "MeasurementEquation",
            Self::FittedOrAssumedInput { .. } => "FittedOrAssumedInput",
            Self::RawChannel { .. } => "RawChannel",
            Self::CalibrationOrNuisance { .. } => "CalibrationOrNuisance",
            Self::ExogenousCondition { .. } => "ExogenousCondition",
            Self::EvaluatedProvider { .. } => "EvaluatedProvider",
        }
    }

    pub fn uncertainty_source(&self) -> Option<&UncertaintySourceId> {
        match self {
            Self::CalibrationOrNuisance { source } => Some(source),
            Self::ExogenousCondition { source, .. } => source.as_ref(),
            _ => None,
        }
    }
}

/// Directed edge semantics in a [`TargetAudit`] graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuditEdgeKind {
    /// Measurement equation / assumed law or input feeds the target's derivation.
    DerivesTarget,
    /// Evaluated provider uses the same assumed law / equation to compute its prediction.
    ProviderAssumesLaw,
    /// Target (or its outputs) flowed into the provider's fitting, tuning, or inversion.
    ConsumedInProviderFit,
    /// Shared calibration/nuisance or exogenous condition feeds the target.
    ConditionsTarget,
    /// Shared calibration/nuisance or exogenous condition feeds the provider.
    ConditionsProvider,
    /// General upstream-to-downstream dependency link inside the graph.
    Feeds,
}

impl AuditEdgeKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DerivesTarget => "DerivesTarget",
            Self::ProviderAssumesLaw => "ProviderAssumesLaw",
            Self::ConsumedInProviderFit => "ConsumedInProviderFit",
            Self::ConditionsTarget => "ConditionsTarget",
            Self::ConditionsProvider => "ConditionsProvider",
            Self::Feeds => "Feeds",
        }
    }

    pub fn parse(s: &str) -> Result<Self, TargetAuditRefusal> {
        match s {
            "DerivesTarget" => Ok(Self::DerivesTarget),
            "ProviderAssumesLaw" => Ok(Self::ProviderAssumesLaw),
            "ConsumedInProviderFit" => Ok(Self::ConsumedInProviderFit),
            "ConditionsTarget" => Ok(Self::ConditionsTarget),
            "ConditionsProvider" => Ok(Self::ConditionsProvider),
            "Feeds" => Ok(Self::Feeds),
            other => Err(TargetAuditRefusal::structural(
                format!("unknown AuditEdgeKind `{other}`"),
                "use a valid AuditEdgeKind token",
            )),
        }
    }
}

/// One named node in a [`TargetAudit`] directed dependency graph.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuditNode {
    pub id: String,
    pub role: AuditNodeRole,
}

/// One directed edge `from -> to` in a [`TargetAudit`] dependency graph.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuditEdge {
    pub from: String,
    pub to: String,
    pub kind: AuditEdgeKind,
}

/// Target audit linking a validation target's dependency graph to an evaluated provider (§34.7, INV-DATA-96).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetAudit {
    pub target_id: String,
    pub target_class: TargetClass,
    pub root: TargetRoot,
    pub dependence_group: DependenceGroupId,
    pub events: Vec<PhysicalMeasurementEventId>,
    pub has_latent_state_inference_step: bool,
    pub nodes: Vec<AuditNode>,
    pub edges: Vec<AuditEdge>,
    /// Optional dependence group of the observed endpoint from which an `IndirectUnderModel` target
    /// was derived; when present, MUST equal `dependence_group` (BD-560.04).
    pub derived_from_group: Option<DependenceGroupId>,
}

impl TargetAudit {
    /// Construct and validate a [`TargetAudit`].
    ///
    /// Enforces:
    /// - Non-blank `target_id`.
    /// - Graph contains at least one `TargetObservable` and at least one `EvaluatedProvider`.
    /// - Unique non-blank node IDs, and all edge endpoints resolve in `nodes`.
    /// - `EvaluatedReference` root must be classed `IndirectUnderModel` citing its evaluation model.
    /// - `SecondarySource` root must be classed `SecondaryCompilation`.
    /// - Non-`SecondaryCompilation` targets must name at least one `PhysicalMeasurementEventId`.
    /// - If `derived_from_group` is `Some(g)`, it MUST equal `dependence_group` (BD-560.04).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        target_id: impl Into<String>,
        target_class: TargetClass,
        root: TargetRoot,
        dependence_group: Option<DependenceGroupId>,
        events: Vec<PhysicalMeasurementEventId>,
        has_latent_state_inference_step: bool,
        mut nodes: Vec<AuditNode>,
        mut edges: Vec<AuditEdge>,
        derived_from_group: Option<DependenceGroupId>,
    ) -> Result<Self, TargetAuditRefusal> {
        let target_id = target_id.into();
        if target_id.trim().is_empty() || target_id.contains('\t') || target_id.contains('\n') {
            return Err(TargetAuditRefusal::structural(
                "target_id must be non-blank single-line text",
                "supply a canonical target_id",
            ));
        }
        let Some(dependence_group) = dependence_group else {
            return Err(TargetAuditRefusal::structural(
                format!("target `{target_id}` has no DependenceGroupId"),
                "attach the BD-555 DependenceGroupId before constructing TargetAudit",
            ));
        };
        if let Some(parent_group) = derived_from_group
            && parent_group != dependence_group
        {
            return Err(TargetAuditRefusal::structural(
                format!(
                    "derived target `{target_id}` recorded in DependenceGroupId {} different from observed endpoint group {}",
                    hex32(dependence_group.as_bytes()),
                    hex32(parent_group.as_bytes())
                ),
                "record the source-derived target in the same DependenceGroupId as its observed endpoint",
            ));
        }

        // Enforce root <-> class consistency (§34.7, §36.8).
        match &root {
            TargetRoot::EvaluatedReference {
                evaluation_model,
                root: chain_root,
            } => {
                if evaluation_model.trim().is_empty() {
                    return Err(TargetAuditRefusal::structural(
                        "EvaluatedReference root requires a non-blank evaluation_model",
                        "state the evaluation model",
                    ));
                }
                if !matches!(chain_root, ChainRoot::EvaluatedReference { .. }) {
                    return Err(TargetAuditRefusal::structural(
                        "TargetRoot::EvaluatedReference must wrap ChainRoot::EvaluatedReference",
                        "supply an EvaluatedReference ChainRoot",
                    ));
                }
                match &target_class {
                    TargetClass::IndirectUnderModel { equation, assumptions } => {
                        if equation.trim().is_empty()
                            || !assumptions.iter().any(|a| a == evaluation_model)
                        {
                            return Err(TargetAuditRefusal::structural(
                                "EvaluatedReference target must be classed IndirectUnderModel naming its evaluation_model",
                                "classify EvaluatedReference as IndirectUnderModel including its evaluation_model assumption",
                            ));
                        }
                    }
                    other => {
                        return Err(TargetAuditRefusal::structural(
                            format!(
                                "EvaluatedReference root cannot be classed `{}`; must be IndirectUnderModel",
                                other.tag_name()
                            ),
                            "classify EvaluatedReference as IndirectUnderModel{evaluation model}",
                        ));
                    }
                }
            }
            TargetRoot::SecondarySource { label } => {
                if label.trim().is_empty() {
                    return Err(TargetAuditRefusal::structural(
                        "SecondarySource requires a non-blank label",
                        "name the secondary compilation source",
                    ));
                }
                if !matches!(target_class, TargetClass::SecondaryCompilation) {
                    return Err(TargetAuditRefusal::structural(
                        "SecondarySource root must be classed SecondaryCompilation",
                        "use TargetClass::SecondaryCompilation until traced to primary events",
                    ));
                }
            }
            TargetRoot::Authenticated(chain_root) => {
                if matches!(chain_root, ChainRoot::EvaluatedReference { .. })
                    && !matches!(target_class, TargetClass::IndirectUnderModel { .. })
                {
                    return Err(TargetAuditRefusal::structural(
                        "ChainRoot::EvaluatedReference must be classed IndirectUnderModel",
                        "use TargetRoot::EvaluatedReference with TargetClass::IndirectUnderModel",
                    ));
                }
            }
        }

        if let TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } = &target_class
            && (equation.trim().is_empty() || assumptions.is_empty())
        {
            return Err(TargetAuditRefusal::structural(
                "IndirectUnderModel requires a non-blank equation and at least one assumption",
                "state the derivation equation and model assumptions",
            ));
        }

        let mut dedup_events: Vec<PhysicalMeasurementEventId> = events;
        dedup_events.sort();
        dedup_events.dedup();
        if !matches!(target_class, TargetClass::SecondaryCompilation) && dedup_events.is_empty() {
            return Err(TargetAuditRefusal::structural(
                format!("target `{target_id}` must cite at least one PhysicalMeasurementEventId"),
                "attach the underlying BD-555 PhysicalMeasurementEventId(s)",
            ));
        }

        // Validate nodes and require both TargetObservable and EvaluatedProvider.
        let mut node_ids = BTreeSet::new();
        let mut has_provider = false;
        let mut has_target = false;
        let mut seen_cal_sources = BTreeSet::new();
        for n in &nodes {
            if n.id.trim().is_empty() || n.id.contains('\t') || n.id.contains('\n') {
                return Err(TargetAuditRefusal::structural(
                    "node id must be non-blank single-line text",
                    "supply valid node ids",
                ));
            }
            if !node_ids.insert(n.id.clone()) {
                return Err(TargetAuditRefusal::structural(
                    format!("duplicate node id `{}` in TargetAudit graph", n.id),
                    "keep each node id unique in TargetAudit",
                ));
            }
            match &n.role {
                AuditNodeRole::EvaluatedProvider { label } => {
                    if label.trim().is_empty() {
                        return Err(TargetAuditRefusal::structural(
                            "EvaluatedProvider node requires a non-blank label",
                            "name the evaluated provider",
                        ));
                    }
                    has_provider = true;
                }
                AuditNodeRole::TargetObservable { label } => {
                    if label.trim().is_empty() {
                        return Err(TargetAuditRefusal::structural(
                            "TargetObservable node requires a non-blank label",
                            "name the target observable",
                        ));
                    }
                    has_target = true;
                }
                // Calibration/nuisance nodes carry UncertaintySourceId so a shared source is one node.
                AuditNodeRole::CalibrationOrNuisance { source }
                    if !seen_cal_sources.insert(source.clone()) =>
                {
                    return Err(TargetAuditRefusal::structural(
                        format!(
                            "duplicate CalibrationOrNuisance node for UncertaintySourceId `{}`",
                            source.as_str()
                        ),
                        "represent each shared UncertaintySourceId by one node in the graph",
                    ));
                }
                _ => {}
            }
        }
        if !has_provider {
            return Err(TargetAuditRefusal::structural(
                format!("TargetAudit `{target_id}` omits an EvaluatedProvider node"),
                "include the EvaluatedProvider node in the dependency graph",
            ));
        }
        if !has_target {
            return Err(TargetAuditRefusal::structural(
                format!("TargetAudit `{target_id}` omits a TargetObservable node"),
                "include the TargetObservable node in the dependency graph",
            ));
        }

        for e in &edges {
            if !node_ids.contains(&e.from) || !node_ids.contains(&e.to) {
                return Err(TargetAuditRefusal::structural(
                    format!(
                        "edge `{} -> {}` references an unknown node in TargetAudit `{target_id}`",
                        e.from, e.to
                    ),
                    "ensure every edge endpoint exists in `nodes`",
                ));
            }
        }

        nodes.sort();
        edges.sort();
        edges.dedup();

        Ok(Self {
            target_id,
            target_class,
            root,
            dependence_group,
            events: dedup_events,
            has_latent_state_inference_step,
            nodes,
            edges,
            derived_from_group,
        })
    }

    /// Return a copy of this audit with an additional unrelated (disconnected) node (metamorphics).
    pub fn with_unrelated_node(&self, node: AuditNode) -> Result<Self, TargetAuditRefusal> {
        let mut nodes = self.nodes.clone();
        nodes.push(node);
        Self::new(
            self.target_id.clone(),
            self.target_class.clone(),
            self.root.clone(),
            Some(self.dependence_group),
            self.events.clone(),
            self.has_latent_state_inference_step,
            nodes,
            self.edges.clone(),
            self.derived_from_group,
        )
    }

    /// Return a copy of this audit with node IDs bijectively renamed via `rename_map` (metamorphics).
    pub fn with_renamed_nodes(
        &self,
        rename_map: &BTreeMap<String, String>,
    ) -> Result<Self, TargetAuditRefusal> {
        let map_id = |id: &str| rename_map.get(id).cloned().unwrap_or_else(|| id.to_owned());
        let nodes = self
            .nodes
            .iter()
            .map(|n| AuditNode {
                id: map_id(&n.id),
                role: n.role.clone(),
            })
            .collect();
        let edges = self
            .edges
            .iter()
            .map(|e| AuditEdge {
                from: map_id(&e.from),
                to: map_id(&e.to),
                kind: e.kind,
            })
            .collect();
        Self::new(
            self.target_id.clone(),
            self.target_class.clone(),
            self.root.clone(),
            Some(self.dependence_group),
            self.events.clone(),
            self.has_latent_state_inference_step,
            nodes,
            edges,
            self.derived_from_group,
        )
    }

    /// Canonical `fchem.target-audit.v1` text serialization (exact round-trip; BD-560.01).
    pub fn encode(&self) -> String {
        let mut out = String::from("fchem.target-audit.v1\n");
        out.push_str(&format!("target_id\t{}\n", escape_field(&self.target_id)));
        match &self.target_class {
            TargetClass::IndependentEndpoint => out.push_str("class\tIndependentEndpoint\n"),
            TargetClass::FittedParameter => out.push_str("class\tFittedParameter\n"),
            TargetClass::SecondaryCompilation => out.push_str("class\tSecondaryCompilation\n"),
            TargetClass::IndirectUnderModel {
                equation,
                assumptions,
            } => {
                out.push_str(&format!(
                    "class\tIndirectUnderModel\t{}\n",
                    escape_field(equation)
                ));
                for a in assumptions {
                    out.push_str(&format!("assumption\t{}\n", escape_field(a)));
                }
            }
        }
        match &self.root {
            TargetRoot::Authenticated(cr) => {
                out.push_str(&format!(
                    "root\tAuthenticated\t{}\n",
                    escape_field(&cr.encode())
                ));
            }
            TargetRoot::EvaluatedReference {
                evaluation_model,
                root,
            } => {
                out.push_str(&format!(
                    "root\tEvaluatedReference\t{}\t{}\n",
                    escape_field(evaluation_model),
                    escape_field(&root.encode())
                ));
            }
            TargetRoot::SecondarySource { label } => {
                out.push_str(&format!(
                    "root\tSecondarySource\t{}\n",
                    escape_field(label)
                ));
            }
        }
        out.push_str(&format!(
            "dependence_group\t{}\n",
            hex32(self.dependence_group.as_bytes())
        ));
        if let Some(dg) = self.derived_from_group {
            out.push_str(&format!("derived_from_group\t{}\n", hex32(dg.as_bytes())));
        }
        out.push_str(&format!(
            "latent_step\t{}\n",
            if self.has_latent_state_inference_step {
                "1"
            } else {
                "0"
            }
        ));
        for ev in &self.events {
            out.push_str(&format!("event\t{}\n", hex32(ev.as_bytes())));
        }
        for n in &self.nodes {
            match &n.role {
                AuditNodeRole::TargetObservable { label } => {
                    out.push_str(&format!(
                        "node\t{}\tTargetObservable\t{}\n",
                        escape_field(&n.id),
                        escape_field(label)
                    ));
                }
                AuditNodeRole::MeasurementEquation { label } => {
                    out.push_str(&format!(
                        "node\t{}\tMeasurementEquation\t{}\n",
                        escape_field(&n.id),
                        escape_field(label)
                    ));
                }
                AuditNodeRole::FittedOrAssumedInput { label } => {
                    out.push_str(&format!(
                        "node\t{}\tFittedOrAssumedInput\t{}\n",
                        escape_field(&n.id),
                        escape_field(label)
                    ));
                }
                AuditNodeRole::RawChannel { label } => {
                    out.push_str(&format!(
                        "node\t{}\tRawChannel\t{}\n",
                        escape_field(&n.id),
                        escape_field(label)
                    ));
                }
                AuditNodeRole::CalibrationOrNuisance { source } => {
                    out.push_str(&format!(
                        "node\t{}\tCalibrationOrNuisance\t{}\n",
                        escape_field(&n.id),
                        escape_field(source.as_str())
                    ));
                }
                AuditNodeRole::ExogenousCondition { label, source } => {
                    out.push_str(&format!(
                        "node\t{}\tExogenousCondition\t{}\t{}\n",
                        escape_field(&n.id),
                        escape_field(label),
                        source
                            .as_ref()
                            .map(|s| escape_field(s.as_str()))
                            .unwrap_or_default()
                    ));
                }
                AuditNodeRole::EvaluatedProvider { label } => {
                    out.push_str(&format!(
                        "node\t{}\tEvaluatedProvider\t{}\n",
                        escape_field(&n.id),
                        escape_field(label)
                    ));
                }
            }
        }
        for e in &self.edges {
            out.push_str(&format!(
                "edge\t{}\t{}\t{}\n",
                escape_field(&e.from),
                escape_field(&e.to),
                e.kind.as_str()
            ));
        }
        out
    }

    /// Decode canonical `fchem.target-audit.v1` text back into a validated [`TargetAudit`].
    pub fn decode(raw: &str) -> Result<Self, TargetAuditRefusal> {
        let mut lines = raw.lines();
        match lines.next() {
            Some("fchem.target-audit.v1") => {}
            other => {
                return Err(TargetAuditRefusal::structural(
                    format!("unexpected TargetAudit header {other:?}"),
                    "supply fchem.target-audit.v1 bytes produced by TargetAudit::encode",
                ));
            }
        }
        let mut target_id = None;
        let mut class_tag = None;
        let mut class_eq = None;
        let mut assumptions = Vec::new();
        let mut root = None;
        let mut dep_group = None;
        let mut derived_from = None;
        let mut latent_step = None;
        let mut events = Vec::new();
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        for line in lines {
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            match parts.as_slice() {
                ["target_id", id] => target_id = Some(unescape_field(id)?),
                ["class", tag] => class_tag = Some((*tag).to_owned()),
                ["class", "IndirectUnderModel", eq] => {
                    class_tag = Some("IndirectUnderModel".to_owned());
                    class_eq = Some(unescape_field(eq)?);
                }
                ["assumption", a] => assumptions.push(unescape_field(a)?),
                ["root", "Authenticated", enc] => {
                    let text = unescape_field(enc)?;
                    let cr = ChainRoot::parse(&text).map_err(|e| {
                        TargetAuditRefusal::structural(
                            format!("bad ChainRoot in TargetAudit: {e}"),
                            "supply valid encoded ChainRoot",
                        )
                    })?;
                    root = Some(TargetRoot::Authenticated(cr));
                }
                ["root", "EvaluatedReference", em, enc] => {
                    let text = unescape_field(enc)?;
                    let cr = ChainRoot::parse(&text).map_err(|e| {
                        TargetAuditRefusal::structural(
                            format!("bad EvaluatedReference ChainRoot: {e}"),
                            "supply valid encoded EvaluatedReference ChainRoot",
                        )
                    })?;
                    root = Some(TargetRoot::EvaluatedReference {
                        evaluation_model: unescape_field(em)?,
                        root: cr,
                    });
                }
                ["root", "SecondarySource", lbl] => {
                    root = Some(TargetRoot::SecondarySource {
                        label: unescape_field(lbl)?,
                    });
                }
                ["dependence_group", h] => {
                    dep_group = Some(DependenceGroupId::from_full_bytes(unhex32(h)?));
                }
                ["derived_from_group", h] => {
                    derived_from = Some(DependenceGroupId::from_full_bytes(unhex32(h)?));
                }
                ["latent_step", flag] => {
                    latent_step = match *flag {
                        "1" => Some(true),
                        "0" => Some(false),
                        other => {
                            return Err(TargetAuditRefusal::structural(
                                format!("invalid latent_step `{other}`"),
                                "use 0 or 1",
                            ));
                        }
                    };
                }
                ["event", h] => {
                    events.push(PhysicalMeasurementEventId::from_full_bytes(unhex32(h)?));
                }
                ["node", id, "TargetObservable", lbl] => nodes.push(AuditNode {
                    id: unescape_field(id)?,
                    role: AuditNodeRole::TargetObservable {
                        label: unescape_field(lbl)?,
                    },
                }),
                ["node", id, "MeasurementEquation", lbl] => nodes.push(AuditNode {
                    id: unescape_field(id)?,
                    role: AuditNodeRole::MeasurementEquation {
                        label: unescape_field(lbl)?,
                    },
                }),
                ["node", id, "FittedOrAssumedInput", lbl] => nodes.push(AuditNode {
                    id: unescape_field(id)?,
                    role: AuditNodeRole::FittedOrAssumedInput {
                        label: unescape_field(lbl)?,
                    },
                }),
                ["node", id, "RawChannel", lbl] => nodes.push(AuditNode {
                    id: unescape_field(id)?,
                    role: AuditNodeRole::RawChannel {
                        label: unescape_field(lbl)?,
                    },
                }),
                ["node", id, "CalibrationOrNuisance", src] => {
                    let s = unescape_field(src)?;
                    let sid = UncertaintySourceId::new(&s).map_err(|e| {
                        TargetAuditRefusal::structural(
                            format!("bad UncertaintySourceId `{s}`: {e}"),
                            "use canonical UncertaintySourceId",
                        )
                    })?;
                    nodes.push(AuditNode {
                        id: unescape_field(id)?,
                        role: AuditNodeRole::CalibrationOrNuisance { source: sid },
                    });
                }
                ["node", id, "ExogenousCondition", lbl, src] => {
                    let source = if src.is_empty() {
                        None
                    } else {
                        let s = unescape_field(src)?;
                        Some(UncertaintySourceId::new(&s).map_err(|e| {
                            TargetAuditRefusal::structural(
                                format!("bad ExogenousCondition source `{s}`: {e}"),
                                "use canonical UncertaintySourceId",
                            )
                        })?)
                    };
                    nodes.push(AuditNode {
                        id: unescape_field(id)?,
                        role: AuditNodeRole::ExogenousCondition {
                            label: unescape_field(lbl)?,
                            source,
                        },
                    });
                }
                ["node", id, "EvaluatedProvider", lbl] => nodes.push(AuditNode {
                    id: unescape_field(id)?,
                    role: AuditNodeRole::EvaluatedProvider {
                        label: unescape_field(lbl)?,
                    },
                }),
                ["edge", from, to, kind] => edges.push(AuditEdge {
                    from: unescape_field(from)?,
                    to: unescape_field(to)?,
                    kind: AuditEdgeKind::parse(kind)?,
                }),
                _ => {
                    return Err(TargetAuditRefusal::structural(
                        format!("malformed TargetAudit line `{line}`"),
                        "supply canonical fchem.target-audit.v1 text",
                    ));
                }
            }
        }

        let target_id = target_id.ok_or_else(|| {
            TargetAuditRefusal::structural("missing target_id", "supply target_id")
        })?;
        let target_class = match class_tag.as_deref() {
            Some("IndependentEndpoint") => TargetClass::IndependentEndpoint,
            Some("FittedParameter") => TargetClass::FittedParameter,
            Some("SecondaryCompilation") => TargetClass::SecondaryCompilation,
            Some("IndirectUnderModel") => TargetClass::IndirectUnderModel {
                equation: class_eq.unwrap_or_default(),
                assumptions,
            },
            other => {
                return Err(TargetAuditRefusal::structural(
                    format!("missing or unknown TargetClass {other:?}"),
                    "supply valid TargetClass",
                ));
            }
        };
        let root = root.ok_or_else(|| {
            TargetAuditRefusal::structural("missing root", "supply TargetRoot")
        })?;
        let latent_step = latent_step.ok_or_else(|| {
            TargetAuditRefusal::structural(
                "missing latent_step",
                "state latent_step as 0 or 1; a latent target cannot be scored as an observation",
            )
        })?;
        let audit = Self::new(
            target_id,
            target_class,
            root,
            dep_group,
            events,
            latent_step,
            nodes,
            edges,
            derived_from,
        )?;
        // A repeated row would otherwise let its last copy win.
        if audit.encode() != raw {
            return Err(TargetAuditRefusal::structural(
                "TargetAudit text is not canonical: a row is repeated, out of order or malformed",
                "supply the exact bytes TargetAudit::encode writes",
            ));
        }
        Ok(audit)
    }
}

/// One classified shared node reported by [`classify_target`] (BD-560.02).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedNodeReport {
    pub node_id: String,
    pub kind: SharedNodeKind,
    pub source: Option<UncertaintySourceId>,
}

/// What a validation target is allowed to validate per the §34.7 table (BD-560.02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidationScope {
    /// `IndependentEndpoint` without circularity: validates provider's prediction of that endpoint.
    EndpointPrediction,
    /// `IndirectUnderModel` without `Tautology` or `TrainTestLeakage`: validates conditional on stated
    /// assumptions (e.g. coupled network-plus-elasticity model, never microscopic truth).
    ConditionalUnderAssumption {
        equation: String,
        assumptions: Vec<String>,
    },
    /// `FittedParameter`: validates nothing as an observation (§34.7, ED-10).
    NothingAsObservation,
    /// `SecondaryCompilation`: validates nothing until traced to primary events (§34.7).
    NothingUntilTraced,
    /// Circular target (`Tautology` and/or `TrainTestLeakage`): refused `FCHEM-DATA-CIRCULAR-TARGET`.
    RefusedCircular(Vec<SharedNodeKind>),
}

/// Output of [`classify_target`] (BD-560.02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassificationReport {
    pub target_id: String,
    pub target_class: TargetClass,
    pub shared_nodes: Vec<SharedNodeReport>,
    pub may_validate: ValidationScope,
}

/// Classify every shared node between target and evaluated provider and determine what the target
/// may validate per the §34.7 table (BD-560.02; INV-DATA-96; ED-07).
#[must_use]
pub fn classify_target(audit: &TargetAudit) -> ClassificationReport {
    let mut node_map: BTreeMap<&str, &AuditNode> = BTreeMap::new();
    let mut target_nodes: Vec<&str> = Vec::new();
    let mut provider_nodes: Vec<&str> = Vec::new();
    for n in &audit.nodes {
        node_map.insert(n.id.as_str(), n);
        match n.role {
            AuditNodeRole::TargetObservable { .. } => target_nodes.push(n.id.as_str()),
            AuditNodeRole::EvaluatedProvider { .. } => provider_nodes.push(n.id.as_str()),
            _ => {}
        }
    }

    // Build forward and reverse adjacency maps.
    let mut fwd: BTreeMap<&str, Vec<(&str, AuditEdgeKind)>> = BTreeMap::new();
    let mut rev: BTreeMap<&str, Vec<(&str, AuditEdgeKind)>> = BTreeMap::new();
    for e in &audit.edges {
        fwd.entry(e.from.as_str())
            .or_default()
            .push((e.to.as_str(), e.kind));
        rev.entry(e.to.as_str())
            .or_default()
            .push((e.from.as_str(), e.kind));
    }

    // Upstream ancestors of target (ignoring edges that leave TargetObservable via ConsumedInProviderFit).
    let target_ancestors = reverse_reachable(&target_nodes, &rev, |k| {
        !matches!(k, AuditEdgeKind::ConsumedInProviderFit | AuditEdgeKind::ProviderAssumesLaw | AuditEdgeKind::ConditionsProvider)
    });
    // Upstream ancestors of provider (ignoring target-only derivation edges).
    let provider_ancestors = reverse_reachable(&provider_nodes, &rev, |k| {
        !matches!(k, AuditEdgeKind::DerivesTarget | AuditEdgeKind::ConditionsTarget)
    });

    let leakage_nodes = detect_leakage_nodes(&target_nodes, &provider_nodes, &fwd, &rev, &node_map);

    let mut shared: BTreeSet<SharedNodeReport> = BTreeSet::new();

    for ln in &leakage_nodes {
        shared.insert(SharedNodeReport {
            node_id: (*ln).to_owned(),
            kind: SharedNodeKind::TrainTestLeakage,
            source: None,
        });
    }

    // Check every node shared by both target's upstream graph and provider's upstream graph.
    for id in target_ancestors.intersection(&provider_ancestors) {
        let Some(node) = node_map.get(id) else {
            continue;
        };
        match &node.role {
            AuditNodeRole::TargetObservable { .. } => {}
            AuditNodeRole::EvaluatedProvider { .. } => {
                // The evaluated provider is upstream of the target: the target was derived with it.
                shared.insert(SharedNodeReport {
                    node_id: (*id).to_owned(),
                    kind: SharedNodeKind::Tautology,
                    source: None,
                });
            }
            AuditNodeRole::MeasurementEquation { .. } | AuditNodeRole::FittedOrAssumedInput { .. } => {
                // Tautology when an assumed equation/input derives the target AND the provider assumes it.
                let feeds_target_law = reaches_any_using_kind(
                    id,
                    &target_nodes,
                    &fwd,
                    AuditEdgeKind::DerivesTarget,
                );
                let feeds_provider_law = reaches_any_using_kind(
                    id,
                    &provider_nodes,
                    &fwd,
                    AuditEdgeKind::ProviderAssumesLaw,
                );
                if feeds_target_law && feeds_provider_law {
                    shared.insert(SharedNodeReport {
                        node_id: (*id).to_owned(),
                        kind: SharedNodeKind::Tautology,
                        source: None,
                    });
                }
            }
            AuditNodeRole::CalibrationOrNuisance { source } => {
                shared.insert(SharedNodeReport {
                    node_id: (*id).to_owned(),
                    kind: SharedNodeKind::CommonMeasurementError,
                    source: Some(source.clone()),
                });
            }
            AuditNodeRole::ExogenousCondition { source, .. } => {
                shared.insert(SharedNodeReport {
                    node_id: (*id).to_owned(),
                    kind: SharedNodeKind::SharedExogenousCondition,
                    source: source.clone(),
                });
            }
            AuditNodeRole::RawChannel { .. } => {
                // A raw channel of the target that the provider was fitted to is leakage (above). One that both
                // read without a fit is common measurement error.
                if !leakage_nodes.contains(id) {
                    shared.insert(SharedNodeReport {
                        node_id: (*id).to_owned(),
                        kind: SharedNodeKind::CommonMeasurementError,
                        source: None,
                    });
                }
            }
        }
    }

    let shared_nodes: Vec<SharedNodeReport> = shared.into_iter().collect();
    let circular_kinds: Vec<SharedNodeKind> = shared_nodes
        .iter()
        .map(|s| s.kind)
        .filter(|k| matches!(k, SharedNodeKind::Tautology | SharedNodeKind::TrainTestLeakage))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let may_validate = match &audit.target_class {
        TargetClass::FittedParameter => ValidationScope::NothingAsObservation,
        TargetClass::SecondaryCompilation => ValidationScope::NothingUntilTraced,
        TargetClass::IndependentEndpoint => {
            if circular_kinds.is_empty() {
                ValidationScope::EndpointPrediction
            } else {
                ValidationScope::RefusedCircular(circular_kinds)
            }
        }
        TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } => {
            if circular_kinds.is_empty() {
                ValidationScope::ConditionalUnderAssumption {
                    equation: equation.clone(),
                    assumptions: assumptions.clone(),
                }
            } else {
                ValidationScope::RefusedCircular(circular_kinds)
            }
        }
    };

    ClassificationReport {
        target_id: audit.target_id.clone(),
        target_class: audit.target_class.clone(),
        shared_nodes,
        may_validate,
    }
}

fn reverse_reachable<'a>(
    starts: &[&'a str],
    rev: &BTreeMap<&'a str, Vec<(&'a str, AuditEdgeKind)>>,
    allow: impl Fn(AuditEdgeKind) -> bool,
) -> BTreeSet<&'a str> {
    let mut visited = BTreeSet::new();
    let mut q = VecDeque::new();
    for &s in starts {
        if visited.insert(s) {
            q.push_back(s);
        }
    }
    while let Some(cur) = q.pop_front() {
        if let Some(in_edges) = rev.get(cur) {
            for &(prev, kind) in in_edges {
                if allow(kind) && visited.insert(prev) {
                    q.push_back(prev);
                }
            }
        }
    }
    visited
}

/// The target data the provider consumed (`TrainTestLeakage`, §34.7):
/// - every target observable with a directed path into a provider, whatever the edge kinds;
/// - every raw channel that carries the target's signal and also reaches a provider through a fit.
///
/// A raw channel that acts only through a shared condition or calibration is not leakage: those are permitted with
/// their covariance (ED-07; PD-441).
fn detect_leakage_nodes<'a>(
    target_nodes: &[&'a str],
    provider_nodes: &[&'a str],
    fwd: &BTreeMap<&'a str, Vec<(&'a str, AuditEdgeKind)>>,
    rev: &BTreeMap<&'a str, Vec<(&'a str, AuditEdgeKind)>>,
    node_map: &BTreeMap<&'a str, &'a AuditNode>,
) -> BTreeSet<&'a str> {
    let upstream_of_provider = reverse_reachable(provider_nodes, rev, |_| true);
    let mut out: BTreeSet<&str> = target_nodes
        .iter()
        .copied()
        .filter(|t| upstream_of_provider.contains(t))
        .collect();
    for (&id, node) in node_map {
        if matches!(node.role, AuditNodeRole::RawChannel { .. })
            && signal_reaches(id, target_nodes, fwd, node_map, false)
            && signal_reaches(id, provider_nodes, fwd, node_map, true)
        {
            out.insert(id);
        }
    }
    out
}

/// True when a directed path leads from `start` into one of `goals` without passing through an exogenous condition or
/// a calibration. With `through_fit`, the path must also cross a `ConsumedInProviderFit` edge or a
/// `FittedOrAssumedInput` node.
fn signal_reaches<'a>(
    start: &'a str,
    goals: &[&'a str],
    fwd: &BTreeMap<&'a str, Vec<(&'a str, AuditEdgeKind)>>,
    node_map: &BTreeMap<&'a str, &'a AuditNode>,
    through_fit: bool,
) -> bool {
    let mut seen: BTreeSet<(&str, bool)> = BTreeSet::from([(start, false)]);
    let mut q: VecDeque<(&str, bool)> = VecDeque::from([(start, false)]);
    while let Some((cur, fitted)) = q.pop_front() {
        if goals.contains(&cur) && (fitted || !through_fit) {
            return true;
        }
        for &(next, kind) in fwd.get(cur).into_iter().flatten() {
            let role = node_map.get(next).map(|n| &n.role);
            if matches!(
                role,
                Some(AuditNodeRole::ExogenousCondition { .. } | AuditNodeRole::CalibrationOrNuisance { .. })
            ) {
                continue;
            }
            let next_fitted = fitted
                || kind == AuditEdgeKind::ConsumedInProviderFit
                || matches!(role, Some(AuditNodeRole::FittedOrAssumedInput { .. }));
            if seen.insert((next, next_fitted)) {
                q.push_back((next, next_fitted));
            }
        }
    }
    false
}

fn reaches_any_using_kind<'a>(
    start: &'a str,
    goals: &[&'a str],
    fwd: &BTreeMap<&'a str, Vec<(&'a str, AuditEdgeKind)>>,
    required_kind: AuditEdgeKind,
) -> bool {
    let goal_set: BTreeSet<&str> = goals.iter().copied().collect();
    let mut seen: BTreeSet<(&str, bool)> = BTreeSet::new();
    let mut q: VecDeque<(&str, bool)> = VecDeque::new();
    seen.insert((start, false));
    q.push_back((start, false));
    while let Some((cur, used)) = q.pop_front() {
        if used && goal_set.contains(cur) {
            return true;
        }
        if let Some(outs) = fwd.get(cur) {
            for &(next, kind) in outs {
                let next_used = used || kind == required_kind;
                if seen.insert((next, next_used)) {
                    q.push_back((next, next_used));
                }
            }
        }
    }
    false
}

/// Optional shared-exogenous residual specification compiled through §6.7's `SourceGraph` (BD-560.03).
#[derive(Clone, Debug, PartialEq)]
pub struct SharedExogenousResidualSpec {
    pub sigma_dma_mpa: f64,
    pub sigma_t_k: f64,
    pub slope_obs_mpa_per_k: f64,
    pub slope_pred_mpa_per_k: f64,
    pub temp_source_id: String,
    pub dma_source_id: String,
}

/// Scope at which a passing target score is valid (§34.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScoreScope {
    Unconditional,
    Conditional {
        shared_sources: Vec<UncertaintySourceId>,
        assumptions: Vec<String>,
        epistemic_note: String,
    },
}

/// Verdict returned by [`score_target`] when a validation target is admissible (BD-560.03, .05).
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreVerdict {
    pub target_id: String,
    pub target_class: TargetClass,
    pub scope: ScoreScope,
    pub residual_sd_mpa: Option<f64>,
    pub compiled_budget: Option<CompiledBudget>,
    pub shared_nodes: Vec<SharedNodeReport>,
}

/// Score (admit for validation scoring) a [`TargetAudit`] under M1 rules (BD-560.03, BD-560.05).
///
/// - Refuses `FittedParameter` or any target carrying a `LatentStateInference` step with
///   `FCHEM-GYM-SCORING-TARGET` at M1 (ED-10; BD-456 lifts this via `ScoringTarget` in M2).
/// - Refuses untraced `SecondaryCompilation` targets.
/// - Refuses `Tautology` and `TrainTestLeakage` with `FCHEM-DATA-CIRCULAR-TARGET` (INV-DATA-96).
/// - Accepts `SharedExogenousCondition` and `CommonMeasurementError` at conditional scope with each
///   shared `UncertaintySourceId` counted once through `fchem_claim::budget::compile_derived` (PD-441).
pub fn score_target(
    audit: &TargetAudit,
    residual_spec: Option<&SharedExogenousResidualSpec>,
) -> Result<ScoreVerdict, TargetAuditRefusal> {
    // BD-560.05 (M1 rule): FittedParameter and LatentStateInference never scored as observations.
    if matches!(audit.target_class, TargetClass::FittedParameter)
        || audit.has_latent_state_inference_step
    {
        return Err(TargetAuditRefusal::coded(
            CODE_SCORING_TARGET,
            format!(
                "target `{}` (class={}, latent_step={}) cannot be scored as an observation at M1",
                audit.target_id,
                audit.target_class.tag_name(),
                audit.has_latent_state_inference_step
            ),
            "wait for BD-456's §10.2 ScoringTarget in M2 or score the raw observable endpoint instead",
        ));
    }

    if matches!(audit.target_class, TargetClass::SecondaryCompilation) {
        return Err(TargetAuditRefusal::structural(
            format!(
                "SecondaryCompilation target `{}` validates nothing until traced to primary events",
                audit.target_id
            ),
            "trace the compilation entry to primary PhysicalMeasurementEventIds before scoring",
        ));
    }

    let report = classify_target(audit);
    let circular: Vec<SharedNodeKind> = report
        .shared_nodes
        .iter()
        .map(|s| s.kind)
        .filter(|k| matches!(k, SharedNodeKind::Tautology | SharedNodeKind::TrainTestLeakage))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !circular.is_empty() {
        let kinds_s: Vec<&str> = circular.iter().map(|k| k.as_str()).collect();
        return Err(TargetAuditRefusal::coded(
            CODE_CIRCULAR_TARGET,
            format!(
                "target `{}` is circular with its evaluated provider ({})",
                audit.target_id,
                kinds_s.join(", ")
            ),
            "remove tautological shared derivation laws or train-test leakage before scoring",
        ));
    }

    // Permitted shared sources (CommonMeasurementError / SharedExogenousCondition) yield conditional scope.
    let shared_sources: Vec<UncertaintySourceId> = report
        .shared_nodes
        .iter()
        .filter_map(|s| s.source.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let (compiled_budget, residual_sd_mpa) = match residual_spec {
        Some(spec) => {
            // The standalone residual calculation assumes the same thermometer
            // on both sides. A matching slope alone cannot justify cancellation.
            if !report.shared_nodes.iter().any(|node| {
                node.kind == SharedNodeKind::SharedExogenousCondition
                    && node
                        .source
                        .as_ref()
                        .is_some_and(|id| id.as_str() == spec.temp_source_id)
            }) {
                return Err(TargetAuditRefusal::structural(
                    format!(
                        "temperature source {:?} is not a shared exogenous input of target {:?} and its provider",
                        spec.temp_source_id, audit.target_id
                    ),
                    "link the same measured temperature source to both sides of the audit, or omit the shared-temperature residual",
                ));
            }
            // This two-source model adds DMA noise only to the observation.
            // An audited shared calibration also affects the provider and
            // cannot be silently counted as independent instrument noise.
            if shared_sources
                .iter()
                .any(|id| id.as_str() == spec.dma_source_id)
            {
                return Err(TargetAuditRefusal::structural(
                    format!(
                        "DMA noise source {:?} is shared with the provider for target {:?}",
                        spec.dma_source_id, audit.target_id
                    ),
                    "name the observation-only DMA noise or model the shared covariance separately",
                ));
            }
            let b = compile_shared_t_residual_budget(
                spec.sigma_dma_mpa,
                spec.sigma_t_k,
                spec.slope_obs_mpa_per_k,
                spec.slope_pred_mpa_per_k,
                &spec.temp_source_id,
                &spec.dma_source_id,
            )?;
            let sd = b.standard_sd();
            (Some(b), sd)
        }
        None => (None, None),
    };

    let scope = match &audit.target_class {
        TargetClass::IndirectUnderModel {
            equation,
            assumptions,
        } => {
            let mut all_assumptions = vec![format!("equation: {equation}")];
            all_assumptions.extend(assumptions.iter().cloned());
            ScoreScope::Conditional {
                shared_sources,
                assumptions: all_assumptions,
                epistemic_note: "tests the coupled model-plus-derivation law conditional on stated assumptions, never microscopic mechanism truth (§34.7)".to_owned(),
            }
        }
        TargetClass::IndependentEndpoint if !report.shared_nodes.is_empty() => {
            ScoreScope::Conditional {
                shared_sources,
                assumptions: vec!["shared exogenous or common measurement error counted once in §6.7 source graph".to_owned()],
                epistemic_note: "conditional validation scope over shared exogenous/nuisance sources (§34.7; ED-07)".to_owned(),
            }
        }
        _ => ScoreScope::Unconditional,
    };

    Ok(ScoreVerdict {
        target_id: audit.target_id.clone(),
        target_class: audit.target_class.clone(),
        scope,
        residual_sd_mpa,
        compiled_budget,
        shared_nodes: report.shared_nodes,
    })
}

/// Admit an anchor chain only when it has at least one step and every step is an `Acquisition`,
/// `InstrumentCorrection` or `ObservableExtraction` (A8; BD-560.05; INV-CLM-13; G-CLM-04). The codes match
/// `fchem-admit`: a latent-state step is a missing anchor whatever its origin, a fit or a forward prediction is
/// synthetic provenance.
pub fn admit_anchor_chain(steps: &[ProvenanceStep]) -> Result<(), TargetAuditRefusal> {
    const REPAIR: &str =
        "anchor claims only on observed Acquisition / InstrumentCorrection / ObservableExtraction steps";
    if steps.is_empty() {
        return Err(TargetAuditRefusal::coded(
            CODE_MISSING_ANCHOR,
            "anchor chain has no steps, so it shows no measurement (INV-CLM-13)",
            REPAIR,
        ));
    }
    if let Some(step) = steps.iter().find(|s| s.role == TransformRole::LatentStateInference) {
        return Err(TargetAuditRefusal::coded(
            CODE_MISSING_ANCHOR,
            format!("anchor chain carries LatentStateInference step `{:?}` (INV-CLM-13)", step.id),
            REPAIR,
        ));
    }
    for step in steps {
        match step.role {
            TransformRole::Acquisition
            | TransformRole::InstrumentCorrection
            | TransformRole::ObservableExtraction => {}
            TransformRole::ConstitutiveFit
            | TransformRole::LatentStateInference
            | TransformRole::ForwardPrediction => {
                return Err(TargetAuditRefusal::coded(
                    CODE_SYNTHETIC_PROVENANCE,
                    format!("anchor chain carries {} step `{:?}` (A8)", step.role.as_str(), step.id),
                    REPAIR,
                ));
            }
        }
    }
    Ok(())
}

/// §34.7 tautology arithmetic: infer affine network density `nu_e = E' / (3 R T)` in `mol/m^3` from
/// `E'` in `MPa` and `T` in `K` (e.g. `10 MPa` at `400 K` gives `1002.27 mol/m^3`).
#[must_use]
pub fn affine_nu_e_from_modulus(e_prime_mpa: f64, temp_k: f64) -> f64 {
    (e_prime_mpa * 1.0e6) / (3.0 * GAS_CONSTANT_R_J_MOL_K * temp_k)
}

/// §34.7 affine elasticity law: predict `E' = 3 nu_e R T` in `MPa` from `nu_e` in `mol/m^3` and `T` in `K`.
#[must_use]
pub fn affine_modulus_from_nu_e(nu_e_mol_m3: f64, temp_k: f64) -> f64 {
    (3.0 * nu_e_mol_m3 * GAS_CONSTANT_R_J_MOL_K * temp_k) * 1.0e-6
}

/// Compile the §34.7 shared-`T` residual `r = E_obs - E_pred` through BD-452.02's joint uncertainty
/// `SourceGraph` (`fchem_claim::budget::compile_derived`), counting the shared thermometer `T` once.
///
/// At `sigma_dma = 0.20 MPa`, `sigma_t = 2.0 K`, `slope_pred = 0.024943387854 MPa/K`:
/// - matching slope (`slope_obs = slope_pred`) -> `0.20000 MPa` (shared T cancels cleanly);
/// - opposite slope (`slope_obs = -0.05 MPa/K`) -> `0.24993 MPa` (shared T adds coherently).
pub fn compile_shared_t_residual_budget(
    sigma_dma_mpa: f64,
    sigma_t_k: f64,
    slope_obs_mpa_per_k: f64,
    slope_pred_mpa_per_k: f64,
    temp_source_id: &str,
    dma_source_id: &str,
) -> Result<CompiledBudget, TargetAuditRefusal> {
    let u_mpa = BudgetUnit::parse("MPa").map_err(map_claim_err)?;
    let u_k = BudgetUnit::parse("K").map_err(map_claim_err)?;
    let id_t = UncertaintySourceId::new(temp_source_id).map_err(map_claim_err)?;
    let id_dma = UncertaintySourceId::new(dma_source_id).map_err(map_claim_err)?;

    let mut graph = SourceGraph::new();
    graph
        .add_source(
            SourceNode::stated(
                id_t.clone(),
                SourceScope::Anchor,
                UncertaintyKind::StandardUncertainty,
                u_k.clone(),
                sigma_t_k,
            )
            .map_err(map_claim_err)?,
        )
        .map_err(map_claim_err)?;
    graph
        .add_source(
            SourceNode::stated(
                id_dma.clone(),
                SourceScope::MeasurementNoise,
                UncertaintyKind::StandardUncertainty,
                u_mpa.clone(),
                sigma_dma_mpa,
            )
            .map_err(map_claim_err)?,
        )
        .map_err(map_claim_err)?;
    graph
        .add_independent_pair(id_t.clone(), id_dma.clone())
        .map_err(map_claim_err)?;

    let sens_dma = SensitivityRef::new(1.0, u_mpa.clone(), u_mpa.clone()).map_err(map_claim_err)?;
    let sens_t_obs =
        SensitivityRef::new(slope_obs_mpa_per_k, u_mpa.clone(), u_k.clone()).map_err(map_claim_err)?;
    let sens_t_pred =
        SensitivityRef::new(slope_pred_mpa_per_k, u_mpa.clone(), u_k).map_err(map_claim_err)?;

    let terms = vec![
        DerivedTerm::new(
            "E_obs",
            1.0,
            vec![
                SourceContribution::new(id_dma, sens_dma, UncertaintyKind::StandardUncertainty),
                SourceContribution::new(
                    id_t.clone(),
                    sens_t_obs,
                    UncertaintyKind::StandardUncertainty,
                ),
            ],
        ),
        DerivedTerm::new(
            "E_pred",
            -1.0,
            vec![SourceContribution::new(
                id_t,
                sens_t_pred,
                UncertaintyKind::StandardUncertainty,
            )],
        ),
    ];
    compile_derived(&graph, &terms, &u_mpa).map_err(map_claim_err)
}

/// Naive (wrong) double-counted residual SD treating the shared thermometer in `E_obs` and `E_pred`
/// as two independent noise terms (`0.21208` matching slope, `0.22910` opposite slope).
#[must_use]
pub fn naive_double_counted_shared_t_sd(
    sigma_dma_mpa: f64,
    sigma_t_k: f64,
    slope_obs_mpa_per_k: f64,
    slope_pred_mpa_per_k: f64,
) -> f64 {
    let a = sigma_dma_mpa * sigma_dma_mpa;
    let b = (slope_obs_mpa_per_k * sigma_t_k) * (slope_obs_mpa_per_k * sigma_t_k);
    let c = (slope_pred_mpa_per_k * sigma_t_k) * (slope_pred_mpa_per_k * sigma_t_k);
    (a + b + c).sqrt()
}

/// Count distinct evidence units across a slice of audited targets: one evidence unit per unique
/// `DependenceGroupId` (BD-560.04; so `nu_e` and `E'` of the same specimens count once). A target that
/// [`score_target`] refuses is no evidence and adds nothing.
#[must_use]
pub fn count_evidence_units(audits: &[&TargetAudit]) -> usize {
    let groups: BTreeSet<DependenceGroupId> = audits
        .iter()
        .filter(|a| score_target(a, None).is_ok())
        .map(|a| a.dependence_group)
        .collect();
    groups.len()
}

/// Verify that a source-derived target shares the exact `DependenceGroupId` of the observed endpoint
/// it was derived from (BD-560.04).
pub fn verify_derived_shares_group(
    derived: &TargetAudit,
    observed: &TargetAudit,
) -> Result<(), TargetAuditRefusal> {
    if derived.dependence_group != observed.dependence_group {
        return Err(TargetAuditRefusal::structural(
            format!(
                "derived target `{}` group {} differs from observed endpoint `{}` group {}",
                derived.target_id,
                hex32(derived.dependence_group.as_bytes()),
                observed.target_id,
                hex32(observed.dependence_group.as_bytes())
            ),
            "assign the derived target the same DependenceGroupId as its observed endpoint",
        ));
    }
    Ok(())
}

/// Enforce class monotonicity under graph/event edits (BD-560.04): a target's class may NEVER upgrade
/// unless `edited` introduces at least one new independent `PhysicalMeasurementEventId` absent from
/// `base.events`. Re-adding an existing event or copy never qualifies as a new independent event.
pub fn enforce_class_monotonicity(
    base: &TargetAudit,
    edited: &TargetAudit,
) -> Result<TargetClass, TargetAuditRefusal> {
    let base_events: BTreeSet<PhysicalMeasurementEventId> = base.events.iter().copied().collect();
    let has_new_independent_event = edited.events.iter().any(|e| !base_events.contains(e));
    if edited.target_class.monotone_rank() > base.target_class.monotone_rank()
        && !has_new_independent_event
    {
        return Err(TargetAuditRefusal::structural(
            format!(
                "target `{}` attempted class upgrade {} -> {} without a new independent PhysicalMeasurementEventId",
                edited.target_id,
                base.target_class.tag_name(),
                edited.target_class.tag_name()
            ),
            "acquire and attach a new independent PhysicalMeasurementEventId before upgrading target class",
        ));
    }
    Ok(edited.target_class.clone())
}

/// Entry in a validation-target census (BD-560.08; G-DATA-99 fallback: unaudited targets uncounted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CensusTarget {    Audited {
        stage: String,
        audit: Box<TargetAudit>,
    },
    Unaudited {
        target_id: String,
        stage: Option<String>,
    },
}

/// Per-target census row emitted by [`evaluate_census_entry`] (BD-560.08).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CensusRow {
    pub target_id: String,
    pub stage: String,
    pub counted_toward_gate: bool,
    pub class_label: &'static str,
    pub refusal: Option<&'static str>,
}

/// Evaluate one census entry: unaudited targets are NEVER counted toward any gate (INV-DATA-96).
#[must_use]
pub fn evaluate_census_entry(entry: &CensusTarget) -> CensusRow {
    match entry {
        CensusTarget::Unaudited { target_id, stage } => CensusRow {
            target_id: target_id.clone(),
            stage: stage
                .clone()
                .unwrap_or_else(|| "unlisted-stage".to_owned()),
            counted_toward_gate: false,
            class_label: "Unaudited",
            refusal: None,
        },
        CensusTarget::Audited { stage, audit } => match score_target(audit, None) {
            Ok(v) => CensusRow {
                target_id: v.target_id,
                stage: stage.clone(),
                counted_toward_gate: true,
                class_label: v.target_class.tag_name(),
                refusal: None,
            },
            Err(r) => CensusRow {
                target_id: audit.target_id.clone(),
                stage: stage.clone(),
                counted_toward_gate: false,
                class_label: audit.target_class.tag_name(),
                refusal: r.code,
            },
        },
    }
}

fn map_claim_err(err: fchem_claim::Refusal) -> TargetAuditRefusal {
    TargetAuditRefusal::structural(
        format!("budget compilation failed: {err}"),
        "supply valid §6.7 SourceGraph units and sensitivities",
    )
}

fn hex32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(64);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

fn unhex32(s: &str) -> Result<[u8; 32], TargetAuditRefusal> {
    let bytes = s.as_bytes();
    if bytes.len() != 64 {
        return Err(TargetAuditRefusal::structural(
            format!("expected 64 hex chars, got {}", bytes.len()),
            "supply a 32-byte lowercase hex digest",
        ));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = from_hex(bytes[2 * i])?;
        let lo = from_hex(bytes[2 * i + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn from_hex(b: u8) -> Result<u8, TargetAuditRefusal> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(TargetAuditRefusal::structural(
            format!("non-hex byte 0x{b:02x}"),
            "supply lowercase hex",
        )),
    }
}

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn unescape_field(s: &str) -> Result<String, TargetAuditRefusal> {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                other => {
                    return Err(TargetAuditRefusal::structural(
                        format!("invalid escape \\{other:?}"),
                        "supply valid escaped field",
                    ));
                }
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

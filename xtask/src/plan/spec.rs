//! Typed data model for all 18 `plan/spec/` normative record kinds (BD-600.01, BD-600.02;
//! §56.7 item 6; ADR-113, ADR-117).

use crate::plan::status::{
    FallbackAction, PortfolioAction, ScientificConclusion, StatusRecord, StatusScope,
    TestDisposition,
};

/// Closed §54.16 bead-edge kind enum (`{science, policy, resource}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeKind {
    Science,
    Policy,
    Resource,
}

impl EdgeKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Science => "science",
            Self::Policy => "policy",
            Self::Resource => "resource",
        }
    }

    /// Parse `"science"`, `"policy"`, or `"resource"`.
    ///
    /// # Errors
    /// Fails for any value outside the closed §54.16 enum.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "science" => Ok(Self::Science),
            "policy" => Ok(Self::Policy),
            "resource" => Ok(Self::Resource),
            _ => Err(format!(
                "invalid §54.16 edge kind `{raw}` (expected `science`, `policy`, or `resource`)"
            )),
        }
    }
}

/// Directed typed edge from a bead to its dependency (`BD-NNN` -> `to`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BeadEdge {
    pub to: String,
    pub kind: EdgeKind,
}

/// Host-class resource enforcement level (§46.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HostEnforcement {
    HardOs,
    Cooperative,
}

impl HostEnforcement {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HardOs => "hard-os",
            Self::Cooperative => "cooperative",
        }
    }

    /// Parse `"hard-os"` or `"cooperative"`.
    ///
    /// # Errors
    /// Fails on any unknown enforcement value.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "hard-os" => Ok(Self::HardOs),
            "cooperative" => Ok(Self::Cooperative),
            _ => Err(format!(
                "invalid host_class enforcement `{raw}` (expected `hard-os` or `cooperative`)"
            )),
        }
    }
}

/// 1. Normative operation record (`plan/spec/operations.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OperationRecord {
    pub id: String,
    pub name: String,
    pub crate_name: String,
    pub determinism_class: String,
    pub required_evidence: Vec<String>,
    pub allowed_claim_effects: Vec<String>,
}

/// 2. Normative gate record (`plan/spec/gates.toml`; covers all 264 gates across §50 & §48 CG rows).
///
/// Keeps separate `engineering_completion`, `empirical_test`, `allowed_claim_effects`,
/// `fallback`, and `status_id` fields (ADR-117; §37.5; PD-456).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GateRecord {
    pub id: String,
    pub family: String,
    pub section: String,
    pub phase: String,
    pub owner_crate: String,
    pub failing_implementation: String,
    pub acceptance_region: String,
    pub baseline_acceptance_region: Option<String>,
    pub requalification_history: Vec<String>,
    pub engineering_completion: Vec<String>,
    pub empirical_test: Vec<String>,
    pub research_targets: Vec<String>,
    pub allowed_claim_effects: Vec<String>,
    pub engineering_claim_effects: Vec<String>,
    pub fallback: String,
    pub required_arms: Vec<String>,
    pub cross_isa_arms: Vec<String>,
    pub status_id: Option<String>,
    pub deferred_owner: Option<String>,
    pub deferred_date: Option<String>,
    pub deferred_acquisition: Option<String>,
    pub honest_arm_live: bool,
    pub claimed_outcome_override: Option<String>,
    pub scope: Option<StatusScope>,
    pub evidence_deps: Vec<String>,
    pub test_disposition: Option<TestDisposition>,
    pub scientific_conclusion: Option<ScientificConclusion>,
    pub portfolio_action: Option<PortfolioAction>,
}

/// 3. Normative kill record (`plan/spec/kills.toml`; IDs never deleted, tombstones keep `superseded_by`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct KillRecord {
    pub id: String,
    pub family: String,
    pub phase_or_date: String,
    pub trigger: String,
    pub fallback: String,
    pub fallback_action: FallbackAction,
    pub reentry_criteria: Option<String>,
    pub registered_policy: Option<String>,
    pub superseded_by: Option<String>,
    pub status_id: Option<String>,
    pub scope: Option<StatusScope>,
    pub evidence_deps: Vec<String>,
    pub test_disposition: Option<TestDisposition>,
    pub scientific_conclusion: Option<ScientificConclusion>,
    pub portfolio_action: Option<PortfolioAction>,
}

/// 4. Normative OPEN item record (`plan/spec/open_items.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OpenItemRecord {
    pub id: String,
    pub owner: String,
    pub deadline: String,
    pub fail_closed_default: String,
    pub resolution_path: String,
    pub status_id: Option<String>,
}

/// 5. Normative ADR record (`plan/spec/adrs.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AdrRecord {
    pub id: String,
    pub title: String,
    pub decision: String,
    pub source: String,
    pub superseded_by: Option<String>,
}

/// 6. Normative bead record (`plan/spec/beads.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BeadRecord {
    pub id: String,
    pub title: String,
    pub wp: String,
    pub phase: String,
    pub produces: Vec<String>,
    pub edges: Vec<BeadEdge>,
    pub evidence_deps: Vec<String>,
}

/// 7. Normative branch condition record (`plan/spec/branch_conditions.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BranchConditionRecord {
    pub id: String,
    pub name: String,
    pub requires_min_isas: u32,
    pub requires_workspace_non_empty: bool,
    pub requires_locked_immutable: bool,
    pub generates_lock_under_locked: bool,
    pub allows_empty_workspace_compile: bool,
    pub incompatible_with: Vec<String>,
    pub requires_branches: Vec<String>,
    pub activates_obligations: Vec<String>,
    pub defers_arms: Vec<String>,
    pub scope: Option<StatusScope>,
    pub evidence_deps: Vec<String>,
    pub test_disposition: Option<TestDisposition>,
    pub scientific_conclusion: Option<ScientificConclusion>,
    pub portfolio_action: Option<PortfolioAction>,
}

/// 9. Normative allowed claim effect (`plan/spec/allowed_claim_effects.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AllowedClaimEffectRecord {
    pub id: String,
    pub label: String,
    pub empirical: bool,
    pub requires_min_isas: u32,
    pub requires_gates: Vec<String>,
}

/// 10. Normative required evidence record (`plan/spec/required_evidence.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RequiredEvidenceRecord {
    pub id: String,
    pub subject_id: String,
    pub artifact_kind: String,
    pub producer_bead: Option<String>,
    pub recorded: bool,
}

/// 11. Normative dependency version range (`plan/spec/version_ranges.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VersionRangeRecord {
    pub id: String,
    pub dependency: String,
    pub scope: String,
    pub min_inclusive: String,
    pub max_inclusive: Option<String>,
    pub max_exclusive: Option<String>,
    pub source: String,
}

/// 12. Normative resource unit constraint (`plan/spec/resource_units.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceUnitRecord {
    pub id: String,
    pub resource: String,
    pub unit: String,
    pub limit: Option<i64>,
    pub source: String,
}

/// 13. Normative refusal code record (`plan/spec/refusal_codes.toml`; §29.6 + aliases).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RefusalCodeRecord {
    pub id: String,
    pub area: String,
    pub summary: String,
    pub aliases: Vec<String>,
    pub deciding_measurement: String,
}

/// 14. Normative FD ledger row (`plan/spec/fd_rows.toml`; §41.4).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FdRowRecord {
    pub id: String,
    pub crate_name: String,
    pub dependency: String,
    pub surface: String,
    pub disposition: String,
}

/// 15. Normative crate row (`plan/spec/crate_rows.toml`; §44.1–§44.3 & §54.11).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CrateRowRecord {
    pub id: String,
    pub layer: String,
    pub workspace: String,
    pub phase: String,
    pub charter: String,
}

/// 16. Normative host class (`plan/spec/host_classes.toml`; §46.6 / `registries/host-classes.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HostClassRecord {
    pub id: String,
    pub isa: String,
    pub os: String,
    pub max_gib: u32,
    pub max_cores: u32,
    pub max_wall_s: u32,
    pub enforcement: HostEnforcement,
}

/// Summary-table gate obligation projection checked against the gate's defining record (PD-456).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SummaryObligation {
    pub gate_id: String,
    pub rows: Vec<String>,
}

/// 17. Normative phase acceptance & summary table (`plan/spec/phase_tables.toml`; §54).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhaseTableRecord {
    pub id: String,
    pub months: String,
    pub exit_gate: String,
    pub tooling_exit: bool,
    pub acceptance_gates: Vec<String>,
    pub summary_obligations: Vec<SummaryObligation>,
    pub phase_obligations: Vec<String>,
}

/// 18. Normative work package record (`plan/spec/work_packages.toml`; §55.1; `Draws on` is derived).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorkPackageRecord {
    pub id: String,
    pub title: String,
    pub phase: String,
    pub owner: String,
}

/// Complete typed plan specification across all 18 normative record kinds (BD-600.01).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanSpec {
    pub operations: Vec<OperationRecord>,
    pub gates: Vec<GateRecord>,
    pub kills: Vec<KillRecord>,
    pub open_items: Vec<OpenItemRecord>,
    pub adrs: Vec<AdrRecord>,
    pub beads: Vec<BeadRecord>,
    pub branch_conditions: Vec<BranchConditionRecord>,
    pub status_records: Vec<StatusRecord>,
    pub allowed_claim_effects: Vec<AllowedClaimEffectRecord>,
    pub required_evidence: Vec<RequiredEvidenceRecord>,
    pub version_ranges: Vec<VersionRangeRecord>,
    pub resource_units: Vec<ResourceUnitRecord>,
    pub refusal_codes: Vec<RefusalCodeRecord>,
    pub fd_rows: Vec<FdRowRecord>,
    pub crate_rows: Vec<CrateRowRecord>,
    pub host_classes: Vec<HostClassRecord>,
    pub phase_tables: Vec<PhaseTableRecord>,
    pub work_packages: Vec<WorkPackageRecord>,
}

impl PlanSpec {
    /// Canonicalize record order deterministically by `id` (preserving duplicates if present so
    /// the plan compiler can report them cleanly).
    pub fn canonicalize(&mut self) {
        self.operations.sort();
        self.gates.sort();
        self.kills.sort();
        self.open_items.sort();
        self.adrs.sort();
        for b in &mut self.beads {
            b.edges.sort();
        }
        self.beads.sort();
        self.branch_conditions.sort();
        self.status_records.sort();
        self.allowed_claim_effects.sort();
        self.required_evidence.sort();
        self.version_ranges.sort();
        self.resource_units.sort();
        self.refusal_codes.sort();
        self.fd_rows.sort();
        self.crate_rows.sort();
        self.host_classes.sort();
        for p in &mut self.phase_tables {
            p.summary_obligations.sort();
        }
        self.phase_tables.sort();
        self.work_packages.sort();
    }

    /// Total number of normative records across all 18 kinds.
    #[must_use]
    pub fn total_records(&self) -> usize {
        self.operations.len()
            + self.gates.len()
            + self.kills.len()
            + self.open_items.len()
            + self.adrs.len()
            + self.beads.len()
            + self.branch_conditions.len()
            + self.status_records.len()
            + self.allowed_claim_effects.len()
            + self.required_evidence.len()
            + self.version_ranges.len()
            + self.resource_units.len()
            + self.refusal_codes.len()
            + self.fd_rows.len()
            + self.crate_rows.len()
            + self.host_classes.len()
            + self.phase_tables.len()
            + self.work_packages.len()
    }
}

/// Canonical `(filename, table_key)` list for all 18 normative record kinds.
pub const ALL_SPEC_KINDS: &[(&str, &str)] = &[
    ("operations.toml", "operation"),
    ("gates.toml", "gate"),
    ("kills.toml", "kill"),
    ("open_items.toml", "open_item"),
    ("adrs.toml", "adr"),
    ("beads.toml", "bead"),
    ("branch_conditions.toml", "branch_condition"),
    ("status_records.toml", "status_record"),
    ("allowed_claim_effects.toml", "allowed_claim_effect"),
    ("required_evidence.toml", "required_evidence"),
    ("version_ranges.toml", "version_range"),
    ("resource_units.toml", "resource_unit"),
    ("refusal_codes.toml", "refusal_code"),
    ("fd_rows.toml", "fd_row"),
    ("crate_rows.toml", "crate_row"),
    ("host_classes.toml", "host_class"),
    ("phase_tables.toml", "phase_table"),
    ("work_packages.toml", "work_package"),
];

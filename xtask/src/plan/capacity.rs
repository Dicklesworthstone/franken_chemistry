//! Capacity-layer schema, std-only `registries/capacity.toml` loader, §54.16 item 2 edge
//! classifier, scenario input builder, runner-slot reconciliation, and lead-time actuals
//! comparison (BD-601.01, .02, .03, .06, .07; §54.16; ADR-116).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::plan::spec::{BeadEdge, EdgeKind, PlanSpec};
use crate::registry_toml::{TomlValue, parse_toml};

/// Six §54.16 per-bead operation kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OperationKind {
    ActiveImplementation,
    IndependentReview,
    Revision,
    AuthorityAction,
    ExternalWait,
    InstrumentOrRunnerOccupancy,
}

impl OperationKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ActiveImplementation => "active_implementation",
            Self::IndependentReview => "independent_review",
            Self::Revision => "revision",
            Self::AuthorityAction => "authority_action",
            Self::ExternalWait => "external_wait",
            Self::InstrumentOrRunnerOccupancy => "instrument_or_runner_occupancy",
        }
    }

    /// Parse one of the six §54.16 operation kinds.
    ///
    /// # Errors
    /// Fails on any unknown operation kind.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "active_implementation" => Ok(Self::ActiveImplementation),
            "independent_review" => Ok(Self::IndependentReview),
            "revision" => Ok(Self::Revision),
            "authority_action" => Ok(Self::AuthorityAction),
            "external_wait" => Ok(Self::ExternalWait),
            "instrument_or_runner_occupancy" => Ok(Self::InstrumentOrRunnerOccupancy),
            _ => Err(format!("unknown operation kind `{raw}`")),
        }
    }
}

/// Preemption policy declared on each operation (§54.16 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PreemptionRule {
    NonPreemptive,
    PreemptiveResume,
}

impl PreemptionRule {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NonPreemptive => "non_preemptive",
            Self::PreemptiveResume => "preemptive_resume",
        }
    }

    /// Parse `"non_preemptive"` or `"preemptive_resume"`.
    ///
    /// # Errors
    /// Fails on unknown preemption rule.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "non_preemptive" => Ok(Self::NonPreemptive),
            "preemptive_resume" => Ok(Self::PreemptiveResume),
            _ => Err(format!("unknown preemption rule `{raw}`")),
        }
    }
}

/// OPEN-OWN-01 build-path state (§54.16 "Default inputs").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BuildPathState {
    ApprovedOrCooperative,
    NothingBuilds,
}

impl BuildPathState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ApprovedOrCooperative => "approved-or-cooperative",
            Self::NothingBuilds => "nothing-builds",
        }
    }

    /// Parse `"approved-or-cooperative"` or `"nothing-builds"`.
    ///
    /// # Errors
    /// Fails on unknown build-path state.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "approved-or-cooperative" => Ok(Self::ApprovedOrCooperative),
            "nothing-builds" => Ok(Self::NothingBuilds),
            _ => Err(format!(
                "invalid `open_own_01_build_path` `{raw}` (expected `approved-or-cooperative` or `nothing-builds`)"
            )),
        }
    }
}

/// Resource class entry from the §54.16 scarce-resource table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceClass {
    pub id: String,
    pub label: String,
    pub scarce: bool,
    pub optimistic_slots: u32,
    pub base_slots: u32,
    pub stress_slots: u32,
    pub calendar_hours_per_week: u32,
    pub host_capacity_max_slots: u32,
}

/// Single ordered operation inside a bead's capacity profile (§54.16 item 1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BeadOperation {
    pub id: String,
    pub kind: OperationKind,
    pub demand: BTreeMap<String, u32>,
    pub reserved_resources: Vec<String>,
    pub min_hours: u32,
    pub base_hours: u32,
    pub max_hours: u32,
    pub calendar: String,
    pub preemption: PreemptionRule,
    pub info_value: u32,
    pub uncertainty_pct: u32,
}

/// Per-bead capacity profile in `registries/capacity.toml`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BeadCapacity {
    pub bead_id: String,
    pub primary_resource: String,
    pub build_dependent: bool,
    pub requires_qualified_linux_runner: bool,
    pub requires_lab: bool,
    pub rework_rate_pct: u32,
    pub operations: Vec<BeadOperation>,
}

/// Phase latest-close deadline in calendar hours (ADR-017).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhaseDeadline {
    pub phase: String,
    pub latest_close_hours: u32,
}

/// Retained operation execution receipt for predicted vs observed lead-time calibration (BD-601.07).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OperationReceipt {
    pub bead_id: String,
    pub op_id: String,
    pub predicted_hours: u32,
    pub observed_hours: u32,
    pub rework_cycles: u32,
}

/// Complete typed `registries/capacity.toml` registry (BD-601.01).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacityRegistry {
    pub schema_version: u32,
    pub open_port_100_resolved: bool,
    pub open_own_01_build_path: BuildPathState,
    pub open_own_02_campaigns_allowed: bool,
    pub calendars_and_observed_controls_present: bool,
    pub resource_classes: Vec<ResourceClass>,
    pub phase_deadlines: Vec<PhaseDeadline>,
    pub bead_capacities: Vec<BeadCapacity>,
    pub receipts: Vec<OperationReceipt>,
}

impl CapacityRegistry {
    /// Canonicalize record order deterministically (ensuring order-independent parsing).
    pub fn canonicalize(&mut self) {
        self.resource_classes.sort();
        self.phase_deadlines.sort();
        self.bead_capacities
            .sort_by(|a, b| a.bead_id.cmp(&b.bead_id));
        self.receipts.sort();
    }

    /// Load and validate `registries/capacity.toml` from disk.
    ///
    /// # Errors
    /// Fails on I/O, syntax, or capacity-schema validation errors.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("read capacity registry `{}` failed: {e}", path.display()))?;
        Self::parse_toml(&text).map_err(|e| format!("capacity registry `{}`: {e}", path.display()))
    }

    /// Parse and strictly validate a `capacity.toml` document (std-only).
    ///
    /// # Errors
    /// Refuses missing/unknown resource classes, missing demands, inverted duration ranges,
    /// external waits occupying unreserved resources, or duplicate IDs.
    pub fn parse_toml(src: &str) -> Result<Self, String> {
        let root = parse_toml(src).map_err(|e| format!("line {}: {}", e.line, e.message))?;
        let allowed_root = [
            "schema_version",
            "open_port_100_resolved",
            "open_own_01_build_path",
            "open_own_02_campaigns_allowed",
            "calendars_and_observed_controls_present",
            "resource_class",
            "phase_deadline",
            "bead_capacity",
            "operation_receipt",
        ];
        for key in root.keys() {
            if !allowed_root.contains(&key.as_str()) {
                return Err(format!("unknown top-level key `{key}` in capacity.toml"));
            }
        }

        let schema_version = req_u32(&root, "schema_version")?;
        if schema_version != 1 {
            return Err(format!(
                "unsupported `schema_version` {schema_version} (expected 1)"
            ));
        }
        let open_port_100_resolved = req_bool(&root, "open_port_100_resolved")?;
        let bp_raw = req_str(&root, "open_own_01_build_path")?;
        let open_own_01_build_path = BuildPathState::parse(bp_raw)?;
        let open_own_02_campaigns_allowed =
            opt_bool(&root, "open_own_02_campaigns_allowed", false)?;
        let calendars_and_observed_controls_present =
            opt_bool(&root, "calendars_and_observed_controls_present", false)?;

        let mut resource_classes = Vec::new();
        let mut known_resources: BTreeSet<String> = BTreeSet::new();
        if let Some(val) = root.get("resource_class") {
            let arr = val
                .as_array()
                .ok_or("`resource_class` must be an array of tables")?;
            for (i, item) in arr.iter().enumerate() {
                let tbl = item
                    .as_table()
                    .ok_or_else(|| format!("`resource_class[{i}]` must be a table"))?;
                check_allowed_keys(
                    tbl,
                    &[
                        "id",
                        "label",
                        "scarce",
                        "optimistic_slots",
                        "base_slots",
                        "stress_slots",
                        "calendar_hours_per_week",
                        "host_capacity_max_slots",
                    ],
                    &format!("resource_class[{i}]"),
                )?;
                let id = req_str(tbl, "id")?.to_owned();
                if !known_resources.insert(id.clone()) {
                    return Err(format!("duplicate `resource_class` id `{id}`"));
                }
                let optimistic_slots = req_u32(tbl, "optimistic_slots")?;
                let base_slots = req_u32(tbl, "base_slots")?;
                let stress_slots = req_u32(tbl, "stress_slots")?;
                if stress_slots > base_slots || base_slots > optimistic_slots {
                    return Err(format!(
                        "`resource_class` `{id}` has inverted scenario slots (stress={stress_slots}, base={base_slots}, optimistic={optimistic_slots})"
                    ));
                }
                resource_classes.push(ResourceClass {
                    id,
                    label: req_str(tbl, "label")?.to_owned(),
                    scarce: req_bool(tbl, "scarce")?,
                    optimistic_slots,
                    base_slots,
                    stress_slots,
                    calendar_hours_per_week: req_u32(tbl, "calendar_hours_per_week")?,
                    host_capacity_max_slots: req_u32(tbl, "host_capacity_max_slots")?,
                });
            }
        }
        if resource_classes.is_empty() {
            return Err("`resource_class` must define at least one resource class".to_owned());
        }

        let mut phase_deadlines = Vec::new();
        let mut seen_phases = BTreeSet::new();
        if let Some(val) = root.get("phase_deadline") {
            let arr = val
                .as_array()
                .ok_or("`phase_deadline` must be an array of tables")?;
            for (i, item) in arr.iter().enumerate() {
                let tbl = item
                    .as_table()
                    .ok_or_else(|| format!("`phase_deadline[{i}]` must be a table"))?;
                check_allowed_keys(
                    tbl,
                    &["phase", "latest_close_hours"],
                    &format!("phase_deadline[{i}]"),
                )?;
                let phase = req_str(tbl, "phase")?.to_owned();
                if !seen_phases.insert(phase.clone()) {
                    return Err(format!("duplicate `phase_deadline` for `{phase}`"));
                }
                phase_deadlines.push(PhaseDeadline {
                    phase,
                    latest_close_hours: req_u32(tbl, "latest_close_hours")?,
                });
            }
        }

        let mut bead_capacities = Vec::new();
        let mut seen_beads = BTreeSet::new();
        let mut seen_ops = BTreeSet::new();
        if let Some(val) = root.get("bead_capacity") {
            let arr = val
                .as_array()
                .ok_or("`bead_capacity` must be an array of tables")?;
            for (i, item) in arr.iter().enumerate() {
                let tbl = item
                    .as_table()
                    .ok_or_else(|| format!("`bead_capacity[{i}]` must be a table"))?;
                check_allowed_keys(
                    tbl,
                    &[
                        "bead_id",
                        "primary_resource",
                        "build_dependent",
                        "requires_qualified_linux_runner",
                        "requires_lab",
                        "rework_rate_pct",
                        "operations",
                    ],
                    &format!("bead_capacity[{i}]"),
                )?;
                let bead_id = req_str(tbl, "bead_id")?.to_owned();
                if !seen_beads.insert(bead_id.clone()) {
                    return Err(format!("duplicate `bead_capacity` for `{bead_id}`"));
                }
                let primary_resource = req_str(tbl, "primary_resource")?.to_owned();
                if !known_resources.contains(&primary_resource) {
                    return Err(format!(
                        "bead `{bead_id}` references unknown `primary_resource` `{primary_resource}`"
                    ));
                }
                let ops_arr = tbl
                    .get("operations")
                    .and_then(TomlValue::as_array)
                    .ok_or_else(|| format!("bead `{bead_id}` missing `operations` array"))?;
                if ops_arr.is_empty() {
                    return Err(format!(
                        "bead `{bead_id}` must declare at least one operation"
                    ));
                }
                let mut operations = Vec::with_capacity(ops_arr.len());
                for (j, op_val) in ops_arr.iter().enumerate() {
                    let otbl = op_val.as_table().ok_or_else(|| {
                        format!("bead `{bead_id}` `operations[{j}]` must be an inline table")
                    })?;
                    check_allowed_keys(
                        otbl,
                        &[
                            "id",
                            "kind",
                            "demand",
                            "reserved_resources",
                            "min_hours",
                            "base_hours",
                            "max_hours",
                            "calendar",
                            "preemption",
                            "info_value",
                            "uncertainty_pct",
                        ],
                        &format!("bead `{bead_id}` operations[{j}]"),
                    )?;
                    let op_id = req_str(otbl, "id")?.to_owned();
                    if !seen_ops.insert(op_id.clone()) {
                        return Err(format!("bead `{bead_id}` duplicate operation id `{op_id}`"));
                    }
                    let kind = OperationKind::parse(req_str(otbl, "kind")?)?;
                    let min_hours = req_u32(otbl, "min_hours")?;
                    let base_hours = req_u32(otbl, "base_hours")?;
                    let max_hours = req_u32(otbl, "max_hours")?;
                    if min_hours == 0 || min_hours > base_hours || base_hours > max_hours {
                        return Err(format!(
                            "operation `{op_id}` has invalid or inverted duration range ({min_hours}, {base_hours}, {max_hours})"
                        ));
                    }
                    let calendar = req_str(otbl, "calendar")?.to_owned();
                    let preemption = PreemptionRule::parse(req_str(otbl, "preemption")?)?;
                    let info_value = req_u32(otbl, "info_value")?;
                    let uncertainty_pct = req_u32(otbl, "uncertainty_pct")?;
                    let reserved_resources = opt_str_vec(otbl, "reserved_resources")?;
                    for r in &reserved_resources {
                        if !known_resources.contains(r) {
                            return Err(format!(
                                "operation `{op_id}` references unknown reserved resource `{r}`"
                            ));
                        }
                    }

                    let demand_tbl = otbl
                        .get("demand")
                        .and_then(TomlValue::as_table)
                        .ok_or_else(|| {
                            format!("operation `{op_id}` missing required `demand` table")
                        })?;
                    let mut demand = BTreeMap::new();
                    for (r_name, slots_v) in demand_tbl {
                        if !known_resources.contains(r_name) {
                            return Err(format!(
                                "operation `{op_id}` demand references unknown resource class `{r_name}`"
                            ));
                        }
                        let raw_n = slots_v.as_i64().ok_or_else(|| {
                            format!("operation `{op_id}` demand `{r_name}` must be an integer")
                        })?;
                        let n = u32::try_from(raw_n).map_err(|_| {
                            format!("operation `{op_id}` demand `{r_name}` must be non-negative")
                        })?;
                        if n > 0 {
                            demand.insert(r_name.clone(), n);
                        }
                    }

                    // §54.16 item 1: ExternalWait occupies ONLY separately reserved resources.
                    if kind == OperationKind::ExternalWait {
                        let reserved_set: BTreeSet<&str> =
                            reserved_resources.iter().map(String::as_str).collect();
                        for r_name in demand.keys() {
                            if !reserved_set.contains(r_name.as_str()) {
                                return Err(format!(
                                    "external_wait operation `{op_id}` occupies unreserved resource `{r_name}` (must be listed in `reserved_resources`)"
                                ));
                            }
                        }
                    } else if demand.is_empty() {
                        return Err(format!(
                            "operation `{op_id}` ({}) must declare a non-empty `demand` vector",
                            kind.as_str()
                        ));
                    }

                    operations.push(BeadOperation {
                        id: op_id,
                        kind,
                        demand,
                        reserved_resources,
                        min_hours,
                        base_hours,
                        max_hours,
                        calendar,
                        preemption,
                        info_value,
                        uncertainty_pct,
                    });
                }

                bead_capacities.push(BeadCapacity {
                    bead_id,
                    primary_resource,
                    build_dependent: opt_bool(tbl, "build_dependent", true)?,
                    requires_qualified_linux_runner: opt_bool(
                        tbl,
                        "requires_qualified_linux_runner",
                        false,
                    )?,
                    requires_lab: opt_bool(tbl, "requires_lab", false)?,
                    rework_rate_pct: opt_u32(tbl, "rework_rate_pct", 0)?,
                    operations,
                });
            }
        }

        let mut receipts = Vec::new();
        if let Some(val) = root.get("operation_receipt") {
            let arr = val
                .as_array()
                .ok_or("`operation_receipt` must be an array of tables")?;
            for (i, item) in arr.iter().enumerate() {
                let tbl = item
                    .as_table()
                    .ok_or_else(|| format!("`operation_receipt[{i}]` must be a table"))?;
                check_allowed_keys(
                    tbl,
                    &[
                        "bead_id",
                        "op_id",
                        "predicted_hours",
                        "observed_hours",
                        "rework_cycles",
                    ],
                    &format!("operation_receipt[{i}]"),
                )?;
                receipts.push(OperationReceipt {
                    bead_id: req_str(tbl, "bead_id")?.to_owned(),
                    op_id: req_str(tbl, "op_id")?.to_owned(),
                    predicted_hours: req_u32(tbl, "predicted_hours")?,
                    observed_hours: req_u32(tbl, "observed_hours")?,
                    rework_cycles: opt_u32(tbl, "rework_cycles", 0)?,
                });
            }
        }

        let mut reg = Self {
            schema_version,
            open_port_100_resolved,
            open_own_01_build_path,
            open_own_02_campaigns_allowed,
            calendars_and_observed_controls_present,
            resource_classes,
            phase_deadlines,
            bead_capacities,
            receipts,
        };
        reg.canonicalize();
        Ok(reg)
    }

    /// Resolve a bead's capacity profile, applying the §54.16 item 3 inheritance rule:
    /// a decomposed child bead (`BD-NNN.MM`) inherits its parent bead (`BD-NNN`)'s record when no
    /// child-specific override exists.
    #[must_use]
    pub fn resolve_bead_capacity(&self, bead_id: &str) -> Option<BeadCapacity> {
        if let Some(exact) = self.bead_capacities.iter().find(|b| b.bead_id == bead_id) {
            return Some(exact.clone());
        }
        if let Some((parent, _suffix)) = bead_id.split_once('.')
            && let Some(parent_cap) = self.bead_capacities.iter().find(|b| b.bead_id == parent)
        {
            let mut inherited = parent_cap.clone();
            inherited.bead_id = bead_id.to_owned();
            for op in &mut inherited.operations {
                if let Some(rest) = op.id.strip_prefix(parent) {
                    op.id = format!("{bead_id}{rest}");
                } else {
                    op.id = format!("{bead_id}/{}", op.id);
                }
            }
            return Some(inherited);
        }
        None
    }

    /// Verify every bead in `spec.beads` has an explicit or inherited capacity profile (BD-601.01).
    ///
    /// # Errors
    /// Lists every uncovered bead ID.
    pub fn check_bead_coverage(&self, spec: &PlanSpec) -> Result<(), Vec<String>> {
        let missing: Vec<String> = spec
            .beads
            .iter()
            .filter(|b| self.resolve_bead_capacity(&b.id).is_none())
            .map(|b| b.id.clone())
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(missing)
        }
    }
}

/// Normative §54.16 item 2 edge-kind rules verified by BD-601.02.
pub const CANONICAL_EDGE_KINDS: &[(&str, &str, EdgeKind)] = &[
    ("BD-505", "BD-075", EdgeKind::Policy),
    ("BD-010", "BD-005", EdgeKind::Science),
    ("BD-402", "BD-505", EdgeKind::Science),
    ("BD-559", "BD-057", EdgeKind::Science),
    ("BD-559", "BD-453", EdgeKind::Science),
    ("BD-557", "BD-555", EdgeKind::Science),
    ("BD-127", "BD-557", EdgeKind::Science),
    ("BD-306", "BD-158", EdgeKind::Science),
    ("BD-302", "BD-306", EdgeKind::Science),
    ("BD-303", "BD-400", EdgeKind::Science),
    ("BD-180", "BD-400", EdgeKind::Policy),
    ("BD-081", "BD-606", EdgeKind::Science),
    ("BD-120", "BD-606", EdgeKind::Science),
    ("BD-189", "BD-606", EdgeKind::Science),
    ("BD-451", "BD-505", EdgeKind::Science),
    ("BD-109", "BD-675", EdgeKind::Policy),
    ("BD-607", "BD-675", EdgeKind::Science),
    ("BD-172", "BD-403", EdgeKind::Science),
    ("BD-172", "BD-404", EdgeKind::Science),
    ("BD-091", "BD-087", EdgeKind::Science),
    ("BD-131", "BD-100", EdgeKind::Science),
    ("BD-136", "BD-134", EdgeKind::Science),
    ("BD-300", "BD-452", EdgeKind::Science),
    ("BD-300", "BD-557", EdgeKind::Science),
    ("BD-401", "BD-182", EdgeKind::Science),
    ("BD-555", "BD-039", EdgeKind::Science),
    ("BD-557", "BD-453", EdgeKind::Science),
    ("BD-559", "BD-555", EdgeKind::Science),
    ("BD-600", "BD-018", EdgeKind::Science),
    ("BD-108", "BD-103", EdgeKind::Science),
];

/// Classified edge record returned by [`classify_spec_edges`] (BD-601.02).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClassifiedEdge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub constrains_precedence: bool,
}

/// Classify every registered bead edge in `spec` through BD-600's typed schema and verify all
/// present §54.16 item 2 normative edges match verbatim (BD-601.02).
///
/// # Errors
/// Fails if any present canonical edge contradicts §54.16 item 2.
pub fn classify_spec_edges(spec: &PlanSpec) -> Result<Vec<ClassifiedEdge>, Vec<String>> {
    let canonical: BTreeMap<(&str, &str), EdgeKind> = CANONICAL_EDGE_KINDS
        .iter()
        .map(|&(from, to, kind)| ((from, to), kind))
        .collect();
    let mut out = Vec::new();
    let mut violations = Vec::new();
    for bead in &spec.beads {
        for BeadEdge { to, kind } in &bead.edges {
            if let Some(&expected) = canonical.get(&(bead.id.as_str(), to.as_str()))
                && *kind != expected
            {
                violations.push(format!(
                    "edge `{} -> {}` has kind `{}` (expected §54.16 item 2 `{}`)",
                    bead.id,
                    to,
                    kind.as_str(),
                    expected.as_str()
                ));
            }
            out.push(ClassifiedEdge {
                from: bead.id.clone(),
                to: to.clone(),
                kind: *kind,
                constrains_precedence: matches!(kind, EdgeKind::Science | EdgeKind::Policy),
            });
        }
    }
    out.sort();
    if violations.is_empty() {
        Ok(out)
    } else {
        Err(violations)
    }
}

/// Three §54.16 planning scenarios (BD-601.03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ScenarioKind {
    Optimistic,
    Base,
    Stress,
}

impl ScenarioKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Optimistic => "optimistic",
            Self::Base => "base",
            Self::Stress => "stress",
        }
    }
}

/// Effective scenario input set derived from [`CapacityRegistry`] (BD-601.03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioInputs {
    pub scenario: ScenarioKind,
    pub effective_source: ScenarioKind,
    pub open_port_100_fail_closed: bool,
    pub build_path: BuildPathState,
    pub slots: BTreeMap<String, u32>,
    pub lab_delay_hours: u32,
    pub linux_runner_available: bool,
    pub campaigns_allowed: bool,
}

/// Build the effective [`ScenarioInputs`] for `scenario`, applying OPEN-PORT-100's fail-closed
/// default (`base` takes `stress` inputs until resolved), OPEN-OWN-01 build-path state, and
/// OPEN-OWN-02 no-campaigns default (BD-601.03).
#[must_use]
pub fn build_scenario_inputs(
    reg: &CapacityRegistry,
    scenario: ScenarioKind,
    lab_delay_hours: u32,
    force_no_linux_runner: bool,
) -> ScenarioInputs {
    let open_port_100_fail_closed = !reg.open_port_100_resolved && scenario == ScenarioKind::Base;
    let effective_source = if open_port_100_fail_closed {
        ScenarioKind::Stress
    } else {
        scenario
    };
    let mut slots = BTreeMap::new();
    for rc in &reg.resource_classes {
        let mut s = match effective_source {
            ScenarioKind::Optimistic => rc.optimistic_slots,
            ScenarioKind::Base => rc.base_slots,
            ScenarioKind::Stress => rc.stress_slots,
        };
        if force_no_linux_runner && rc.id == "qualified_linux_runner" {
            s = 0;
        }
        slots.insert(rc.id.clone(), s);
    }
    let linux_runner_available = slots.get("qualified_linux_runner").copied().unwrap_or(0) > 0;
    ScenarioInputs {
        scenario,
        effective_source,
        open_port_100_fail_closed,
        build_path: reg.open_own_01_build_path,
        slots,
        lab_delay_hours,
        linux_runner_available,
        campaigns_allowed: reg.open_own_02_campaigns_allowed,
    }
}

/// Result of reconciling runner slots against declared `HostCapacity` / `ResourceContract` schema
/// in `plan/spec/` (BD-601.06; live BD-602 allocator reconciliation handed off to BD-075).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerSlotReconciliation {
    pub ok: bool,
    pub declared_max_slots: BTreeMap<String, u32>,
    pub violations: Vec<String>,
    pub live_allocator_handoff: String,
}

/// Reconcile `capacity.toml` resource/runner slots against `plan/spec/` `HostClassRecord` and
/// `ResourceUnitRecord` declarations (BD-601.06).
#[must_use]
pub fn reconcile_runner_slots(spec: &PlanSpec, reg: &CapacityRegistry) -> RunnerSlotReconciliation {
    let mut declared_max_slots: BTreeMap<String, u32> = BTreeMap::new();
    for rc in &reg.resource_classes {
        declared_max_slots.insert(rc.id.clone(), rc.host_capacity_max_slots);
    }
    // Incorporate `plan/spec/` host_classes max_cores (matched by OS) and resource_units slot limits as tighter caps.
    if let Some(max_linux_cores) = spec
        .host_classes
        .iter()
        .filter(|h| h.os == "linux")
        .map(|h| h.max_cores)
        .max()
    {
        declared_max_slots
            .entry("qualified_linux_runner".to_owned())
            .and_modify(|v| *v = (*v).min(max_linux_cores))
            .or_insert(max_linux_cores);
    }
    if let Some(max_macos_cores) = spec
        .host_classes
        .iter()
        .filter(|h| h.os == "macos")
        .map(|h| h.max_cores)
        .max()
    {
        declared_max_slots
            .entry("macos_host".to_owned())
            .and_modify(|v| *v = (*v).min(max_macos_cores))
            .or_insert(max_macos_cores);
    }
    for ru in &spec.resource_units {
        if ru.unit == "slots"
            && let Some(lim) = ru.limit
            && let Ok(lim_u32) = u32::try_from(lim)
        {
            declared_max_slots
                .entry(ru.resource.clone())
                .and_modify(|v| *v = (*v).min(lim_u32))
                .or_insert(lim_u32);
        }
    }

    let mut violations = Vec::new();
    for rc in &reg.resource_classes {
        let cap = declared_max_slots
            .get(&rc.id)
            .copied()
            .unwrap_or(rc.host_capacity_max_slots);
        for (tier, slots) in [
            ("optimistic", rc.optimistic_slots),
            ("base", rc.base_slots),
            ("stress", rc.stress_slots),
        ] {
            if slots > cap {
                violations.push(format!(
                    "resource `{}` {tier}_slots={slots} exceeds declared HostCapacity/ResourceContract max_slots={cap}",
                    rc.id
                ));
            }
        }
    }
    for bc in &reg.bead_capacities {
        for op in &bc.operations {
            for (r_name, &req_slots) in &op.demand {
                if let Some(&cap) = declared_max_slots.get(r_name)
                    && req_slots > cap
                {
                    violations.push(format!(
                        "operation `{}` demands {req_slots} slot(s) of `{r_name}`, exceeding declared max_slots={cap}",
                        op.id
                    ));
                }
            }
        }
    }

    RunnerSlotReconciliation {
        ok: violations.is_empty(),
        declared_max_slots,
        violations,
        live_allocator_handoff:
            "BD-075 (live reconciliation against BD-602 HostCapacity/ResourceContract allocator grants)"
                .to_owned(),
    }
}

/// Per-operation predicted vs observed lead-time residual (BD-601.07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadTimeResidual {
    pub bead_id: String,
    pub op_id: String,
    pub predicted_hours: u32,
    pub observed_hours: u32,
    pub residual_hours: i64,
    pub rework_cycles: u32,
}

/// Summary comparison of predicted vs observed operation lead times for G-WEDGE-00 and M1+
/// calibration (BD-601.07; §54.16 item 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeadTimeComparison {
    pub residuals: Vec<LeadTimeResidual>,
    pub total_predicted_hours: u64,
    pub total_observed_hours: u64,
    pub mean_abs_error_tenths: u64,
    pub calibration_ratio_milli: u64,
    pub m1_calibration_ready: bool,
}

/// Compare retained operation receipts against predicted lead times (BD-601.07).
#[must_use]
pub fn compare_lead_times(receipts: &[OperationReceipt]) -> LeadTimeComparison {
    let mut residuals = Vec::with_capacity(receipts.len());
    let mut total_pred = 0u64;
    let mut total_obs = 0u64;
    let mut sum_abs_err = 0u64;
    for r in receipts {
        let residual = i64::from(r.observed_hours) - i64::from(r.predicted_hours);
        total_pred += u64::from(r.predicted_hours);
        total_obs += u64::from(r.observed_hours);
        sum_abs_err += residual.unsigned_abs();
        residuals.push(LeadTimeResidual {
            bead_id: r.bead_id.clone(),
            op_id: r.op_id.clone(),
            predicted_hours: r.predicted_hours,
            observed_hours: r.observed_hours,
            residual_hours: residual,
            rework_cycles: r.rework_cycles,
        });
    }
    let mean_abs_error_tenths = if receipts.is_empty() {
        0
    } else {
        (sum_abs_err * 10) / (receipts.len() as u64)
    };
    let calibration_ratio_milli = (total_obs * 1_000)
        .checked_div(total_pred)
        .unwrap_or(1_000);
    LeadTimeComparison {
        residuals,
        total_predicted_hours: total_pred,
        total_observed_hours: total_obs,
        mean_abs_error_tenths,
        calibration_ratio_milli,
        m1_calibration_ready: !receipts.is_empty(),
    }
}

pub(super) fn check_allowed_keys(
    tbl: &BTreeMap<String, TomlValue>,
    allowed: &[&str],
    context: &str,
) -> Result<(), String> {
    for key in tbl.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("unknown key `{key}` in {context}"));
        }
    }
    Ok(())
}

pub(super) fn req_str<'a>(
    tbl: &'a BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<&'a str, String> {
    tbl.get(key)
        .and_then(TomlValue::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("missing or empty required string `{key}`"))
}

fn req_bool(tbl: &BTreeMap<String, TomlValue>, key: &str) -> Result<bool, String> {
    tbl.get(key)
        .and_then(TomlValue::as_bool)
        .ok_or_else(|| format!("missing required boolean `{key}`"))
}

fn opt_bool(tbl: &BTreeMap<String, TomlValue>, key: &str, default: bool) -> Result<bool, String> {
    match tbl.get(key) {
        None => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| format!("expected boolean for `{key}`")),
    }
}

pub(super) fn req_u32(tbl: &BTreeMap<String, TomlValue>, key: &str) -> Result<u32, String> {
    let raw = tbl
        .get(key)
        .and_then(TomlValue::as_i64)
        .ok_or_else(|| format!("missing required integer `{key}`"))?;
    u32::try_from(raw).map_err(|_| format!("`{key}` must be a non-negative integer, got {raw}"))
}

fn opt_u32(tbl: &BTreeMap<String, TomlValue>, key: &str, default: u32) -> Result<u32, String> {
    match tbl.get(key) {
        None => Ok(default),
        Some(v) => {
            let raw = v
                .as_i64()
                .ok_or_else(|| format!("expected integer for `{key}`"))?;
            u32::try_from(raw).map_err(|_| format!("`{key}` must be non-negative, got {raw}"))
        }
    }
}

fn opt_str_vec(tbl: &BTreeMap<String, TomlValue>, key: &str) -> Result<Vec<String>, String> {
    let Some(val) = tbl.get(key) else {
        return Ok(Vec::new());
    };
    let arr = val
        .as_array()
        .ok_or_else(|| format!("expected array of strings for `{key}`"))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let s = item
            .as_str()
            .ok_or_else(|| format!("expected string at `{key}[{i}]`"))?;
        out.push(s.to_owned());
    }
    Ok(out)
}

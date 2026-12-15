//! Typed model, parser, validator, and canonical serializer for `registries/schedule.toml`
//! (BD-017.03, BD-017.04, BD-017.05, BD-017.07; plan §44.2, §44.3, §44.4).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use crate::registry_toml::{TomlError, TomlValue, format_toml_string, parse_toml};

/// Schema identifier expected in `[meta].schema_version`.
pub const SCHEDULE_SCHEMA_VERSION: &str = "fchem.schedule.v1";

/// Built-in ADR-001 and ADR-002 forbidden alias names that must never appear on any row.
pub const BUILTIN_FORBIDDEN_ALIASES: &[(&str, &str, &str)] = &[
    ("fchem-gc", "fchem-rung-gc", "ADR-001"),
    ("fchem-network", "fchem-rung-network", "ADR-001"),
    ("fchem-meso", "fchem-rung-meso", "ADR-001"),
    ("fchem-md", "fchem-rung-md", "ADR-001"),
    ("fchem-cg", "fchem-rung-cg", "ADR-001"),
    ("fchem-qm", "fchem-rung-qm", "ADR-001"),
    ("fchem-mlip", "fchem-rung-mlip", "ADR-001"),
    ("fchem-phasefield", "fchem-rung-phasefield", "ADR-001"),
    ("fchem-graph", "fchem-molgraph", "ADR-002"),
    ("fchem-structure", "fchem-molgraph", "ADR-002"),
    ("fchem-mol", "fchem-molgraph", "ADR-002"),
];

/// Closed set of §44.3 schedule row identifiers, ordered chronologically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowId {
    M0,
    M1,
    M2,
    M3,
    M3ToM6,
}

impl RowId {
    pub fn parse(raw: &str) -> Result<Self, ScheduleError> {
        match raw {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M3-M6" => Ok(Self::M3ToM6),
            _ => Err(ScheduleError::UnknownRowId {
                row_id: raw.to_string(),
            }),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M3ToM6 => "M3-M6",
        }
    }
}

impl fmt::Display for RowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Gate state of a creation schedule row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowStatus {
    Open,
    Gated,
}

impl RowStatus {
    pub fn parse(raw: &str, context: &str) -> Result<Self, ScheduleError> {
        match raw {
            "open" => Ok(Self::Open),
            "gated" => Ok(Self::Gated),
            _ => Err(ScheduleError::Schema(format!(
                "{context}: invalid status `{raw}` (expected `open` or `gated`)"
            ))),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Gated => "gated",
        }
    }
}

/// §44.3 `Closed` column value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedKind {
    Yes,
    ByConstruction,
}

impl ClosedKind {
    pub fn parse(raw: &str, context: &str) -> Result<Self, ScheduleError> {
        match raw {
            "yes" => Ok(Self::Yes),
            "by construction" => Ok(Self::ByConstruction),
            _ => Err(ScheduleError::Schema(format!(
                "{context}: invalid closed value `{raw}` (expected `yes` or `by construction`)"
            ))),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::ByConstruction => "by construction",
        }
    }
}

/// FrankenSim-compatible layer column (§44.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    L0,
    L1,
    L2,
    L3,
    L4,
    L5,
    L6,
    Util,
    Ci,
}

impl Layer {
    pub fn parse(raw: &str, context: &str) -> Result<Self, ScheduleError> {
        match raw {
            "L0" => Ok(Self::L0),
            "L1" => Ok(Self::L1),
            "L2" => Ok(Self::L2),
            "L3" => Ok(Self::L3),
            "L4" => Ok(Self::L4),
            "L5" => Ok(Self::L5),
            "L6" => Ok(Self::L6),
            "UTIL" => Ok(Self::Util),
            "CI" => Ok(Self::Ci),
            _ => Err(ScheduleError::Schema(format!(
                "{context}: invalid layer `{raw}`"
            ))),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::L0 => "L0",
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::L4 => "L4",
            Self::L5 => "L5",
            Self::L6 => "L6",
            Self::Util => "UTIL",
            Self::Ci => "CI",
        }
    }

    #[must_use]
    pub const fn numeric_rank(self) -> Option<u8> {
        match self {
            Self::L0 => Some(0),
            Self::L1 => Some(1),
            Self::L2 => Some(2),
            Self::L3 => Some(3),
            Self::L4 => Some(4),
            Self::L5 => Some(5),
            Self::L6 => Some(6),
            Self::Util | Self::Ci => None,
        }
    }

    /// True iff `self` is strictly downward in L from `other` (e.g., L3 is strictly below L5).
    #[must_use]
    pub fn is_strictly_below(self, other: Self) -> bool {
        match (self.numeric_rank(), other.numeric_rank()) {
            (Some(a), Some(b)) => a < b,
            _ => false,
        }
    }

    /// True iff `self` is at or below `other` in numeric L rank.
    #[must_use]
    pub fn is_at_or_below(self, other: Self) -> bool {
        match (self.numeric_rank(), other.numeric_rank()) {
            (Some(a), Some(b)) => a <= b,
            _ => false,
        }
    }
}

/// Lifecycle state of an off-graph probe (ADR-016.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStatus {
    Live,
    Retired,
}

impl ProbeStatus {
    pub fn parse(raw: &str, context: &str) -> Result<Self, ScheduleError> {
        match raw {
            "live" => Ok(Self::Live),
            "retired" => Ok(Self::Retired),
            _ => Err(ScheduleError::Schema(format!(
                "{context}: invalid probe status `{raw}` (expected `live` or `retired`)"
            ))),
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Retired => "retired",
        }
    }
}

/// Metadata header of `registries/schedule.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleMeta {
    pub schema_version: String,
    pub source_section: String,
    pub xtask_crate: String,
    pub composition_roots: Vec<String>,
    pub open_own_09_policy: String,
    pub open_own_09_authority: String,
    pub open_own_09_note: String,
}

/// OPEN-ID-06 and OPEN-VV-01 schedule confirmation records (BD-017.07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenConfirmations {
    pub open_id_06_authority: String,
    pub open_id_06_status: String,
    pub open_id_06_note: String,
    pub open_vv_01_authority: String,
    pub open_vv_01_status: String,
    pub open_vv_01_note: String,
}

/// Forbidden crate alias mapped to its canonical ADR name (ADR-001, ADR-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasRecord {
    pub alias: String,
    pub canonical: String,
    pub adr: String,
}

/// Off-graph expiring probe declaration (ADR-016.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeRecord {
    pub id: String,
    pub path: String,
    pub status: ProbeStatus,
    pub bet_or_gate: String,
    pub expires_at: String,
    pub adr: String,
    pub note: String,
}

/// `[probes]` policy header plus all `[[probe]]` entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbesSection {
    pub max_live: usize,
    pub probes_root: String,
    pub entries: Vec<ProbeRecord>,
}

/// Excluded admission harness declaration (`tests/admission-smoke/`; §44.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarnessRecord {
    pub path: String,
    pub role: String,
    pub is_probe: bool,
    pub is_row_crate: bool,
    pub packages: Vec<String>,
    pub note: String,
}

/// Separate non-main workspace entry (`workers/fsim-worker`, `adapters/mcp`, `adapters/viz`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeparateWorkspaceRecord {
    pub id: String,
    pub path: String,
    pub row: RowId,
    pub outside_main_count: bool,
    pub crates: Vec<String>,
    pub adr: String,
    pub condition: String,
}

/// One scheduled main-workspace crate on a §44.3 row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledCrate {
    pub name: String,
    pub layer: Layer,
    pub adr: String,
    pub condition: String,
}

/// One row of the §44.3 dependency-closed creation schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleRow {
    pub id: RowId,
    pub opens_at: String,
    pub exits_at: String,
    pub latest_close_month: Option<u32>,
    pub status: RowStatus,
    pub closed: ClosedKind,
    pub cumulative_main_crates: usize,
    pub cumulative_note: String,
    pub worker_crates: Option<usize>,
    pub mcp_crates: Option<usize>,
    pub worker_mcp_note: String,
    pub condition: String,
    pub crates: Vec<ScheduledCrate>,
}

/// Pre-approved semantic extraction record (§44.4; ADR-118), e.g., `fchem-elements` -> `fchem-core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractionRecord {
    pub source_crate: String,
    pub extracted_crate: String,
    pub adr: String,
    pub minted_rows: Vec<String>,
    pub row: RowId,
    pub layer: Layer,
    pub counts_as_breadth: bool,
}

/// Full parsed `registries/schedule.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub meta: ScheduleMeta,
    pub open_confirmations: Option<OpenConfirmations>,
    pub aliases: Vec<AliasRecord>,
    pub probes: ProbesSection,
    pub harness: HarnessRecord,
    pub separate_workspaces: Vec<SeparateWorkspaceRecord>,
    pub rows: Vec<ScheduleRow>,
    pub extractions: Vec<ExtractionRecord>,
}

/// Error returned when parsing or validating `registries/schedule.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    Toml(TomlError),
    UnknownRowId {
        row_id: String,
    },
    DuplicateRowId {
        row_id: RowId,
    },
    DuplicateCrate {
        crate_name: String,
        first_row: RowId,
        second_row: RowId,
    },
    AliasCrateOnRow {
        crate_name: String,
        canonical: String,
        adr: String,
        row: RowId,
    },
    MissingHarness,
    InvalidHarness(String),
    InvalidExtraction(String),
    Schema(String),
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(err) => write!(f, "malformed schedule.toml ({err})"),
            Self::UnknownRowId { row_id } => {
                write!(
                    f,
                    "unknown row id `{row_id}` (expected one of M0, M1, M2, M3, M3-M6)"
                )
            }
            Self::DuplicateRowId { row_id } => {
                write!(f, "duplicate schedule row id `{row_id}`")
            }
            Self::DuplicateCrate {
                crate_name,
                first_row,
                second_row,
            } => {
                write!(
                    f,
                    "crate `{crate_name}` appears on multiple rows (`{first_row}` and `{second_row}`)"
                )
            }
            Self::AliasCrateOnRow {
                crate_name,
                canonical,
                adr,
                row,
            } => {
                write!(
                    f,
                    "alias crate `{crate_name}` cannot appear on row `{row}` (canonical crate is `{canonical}` per {adr})"
                )
            }
            Self::MissingHarness => {
                write!(
                    f,
                    "missing `[harness]` record for excluded admission harness (`tests/admission-smoke/`)"
                )
            }
            Self::InvalidHarness(detail) => {
                write!(f, "invalid `[harness]` record: {detail}")
            }
            Self::InvalidExtraction(detail) => {
                write!(f, "invalid `[[extraction]]` record: {detail}")
            }
            Self::Schema(detail) => write!(f, "schedule schema error: {detail}"),
        }
    }
}

impl std::error::Error for ScheduleError {}

impl Schedule {
    /// Parse and validate `registries/schedule.toml` from UTF-8 text.
    pub fn parse(input: &str) -> Result<Self, ScheduleError> {
        let root = parse_toml(input).map_err(ScheduleError::Toml)?;

        let meta_tbl = req_table(&root, "meta", "root")?;
        let schema_version = req_non_empty_str(meta_tbl, "schema_version", "[meta]")?;
        if schema_version != SCHEDULE_SCHEMA_VERSION {
            return Err(ScheduleError::Schema(format!(
                "[meta].schema_version `{schema_version}` does not match `{SCHEDULE_SCHEMA_VERSION}`"
            )));
        }
        let meta = ScheduleMeta {
            schema_version,
            source_section: req_non_empty_str(meta_tbl, "source_section", "[meta]")?,
            xtask_crate: req_non_empty_str(meta_tbl, "xtask_crate", "[meta]")?,
            composition_roots: req_string_array(meta_tbl, "composition_roots", "[meta]")?,
            open_own_09_policy: req_non_empty_str(meta_tbl, "open_own_09_policy", "[meta]")?,
            open_own_09_authority: req_non_empty_str(meta_tbl, "open_own_09_authority", "[meta]")?,
            open_own_09_note: req_non_empty_str(meta_tbl, "open_own_09_note", "[meta]")?,
        };

        let open_confirmations = match root.get("open_confirmations") {
            None => None,
            Some(v) => {
                let tbl = v.as_table().ok_or_else(|| {
                    ScheduleError::Schema("`[open_confirmations]` must be a table".to_string())
                })?;
                Some(OpenConfirmations {
                    open_id_06_authority: req_non_empty_str(
                        tbl,
                        "open_id_06_authority",
                        "[open_confirmations]",
                    )?,
                    open_id_06_status: req_non_empty_str(
                        tbl,
                        "open_id_06_status",
                        "[open_confirmations]",
                    )?,
                    open_id_06_note: req_non_empty_str(
                        tbl,
                        "open_id_06_note",
                        "[open_confirmations]",
                    )?,
                    open_vv_01_authority: req_non_empty_str(
                        tbl,
                        "open_vv_01_authority",
                        "[open_confirmations]",
                    )?,
                    open_vv_01_status: req_non_empty_str(
                        tbl,
                        "open_vv_01_status",
                        "[open_confirmations]",
                    )?,
                    open_vv_01_note: req_non_empty_str(
                        tbl,
                        "open_vv_01_note",
                        "[open_confirmations]",
                    )?,
                })
            }
        };

        let mut aliases = Vec::new();
        let mut alias_map: BTreeMap<String, (String, String)> = BTreeMap::new();
        for &(a, c, adr) in BUILTIN_FORBIDDEN_ALIASES {
            alias_map.insert(a.to_string(), (c.to_string(), adr.to_string()));
        }
        if let Some(arr) = opt_array(&root, "alias", "root")? {
            let mut seen_aliases = BTreeSet::new();
            for (i, item) in arr.iter().enumerate() {
                let ctx = format!("[[alias]][{i}]");
                let tbl = item
                    .as_table()
                    .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: expected table")))?;
                let alias = req_non_empty_str(tbl, "alias", &ctx)?;
                let canonical = req_non_empty_str(tbl, "canonical", &ctx)?;
                let adr = req_non_empty_str(tbl, "adr", &ctx)?;
                if !seen_aliases.insert(alias.clone()) {
                    return Err(ScheduleError::Schema(format!(
                        "{ctx}: duplicate alias `{alias}`"
                    )));
                }
                alias_map.insert(alias.clone(), (canonical.clone(), adr.clone()));
                aliases.push(AliasRecord {
                    alias,
                    canonical,
                    adr,
                });
            }
        }

        let probes_tbl = req_table(&root, "probes", "root")?;
        let max_live = req_usize(probes_tbl, "max_live", "[probes]")?;
        let probes_root =
            normalize_rel_path(&req_non_empty_str(probes_tbl, "probes_root", "[probes]")?);
        let mut probe_entries = Vec::new();
        let mut seen_probe_ids = BTreeSet::new();
        let mut seen_probe_paths = BTreeSet::new();
        if let Some(arr) = opt_array(&root, "probe", "root")? {
            for (i, item) in arr.iter().enumerate() {
                let ctx = format!("[[probe]][{i}]");
                let tbl = item
                    .as_table()
                    .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: expected table")))?;
                let id = req_non_empty_str(tbl, "id", &ctx)?;
                let path = normalize_rel_path(&req_non_empty_str(tbl, "path", &ctx)?);
                let status = ProbeStatus::parse(&req_non_empty_str(tbl, "status", &ctx)?, &ctx)?;
                let bet_or_gate = req_non_empty_str(tbl, "bet_or_gate", &ctx)?;
                let expires_at = req_non_empty_str(tbl, "expires_at", &ctx)?;
                let adr = req_non_empty_str(tbl, "adr", &ctx)?;
                let note = opt_str(tbl, "note", &ctx)?.unwrap_or_default();
                if !seen_probe_ids.insert(id.clone()) {
                    return Err(ScheduleError::Schema(format!(
                        "{ctx}: duplicate probe id `{id}`"
                    )));
                }
                if !seen_probe_paths.insert(path.clone()) {
                    return Err(ScheduleError::Schema(format!(
                        "{ctx}: duplicate probe path `{path}`"
                    )));
                }
                probe_entries.push(ProbeRecord {
                    id,
                    path,
                    status,
                    bet_or_gate,
                    expires_at,
                    adr,
                    note,
                });
            }
        }
        let probes = ProbesSection {
            max_live,
            probes_root,
            entries: probe_entries,
        };

        let harness_tbl = match root.get("harness") {
            None => return Err(ScheduleError::MissingHarness),
            Some(v) => v.as_table().ok_or_else(|| {
                ScheduleError::InvalidHarness("`[harness]` must be a table".to_string())
            })?,
        };
        let harness_path = normalize_rel_path(
            &req_non_empty_str(harness_tbl, "path", "[harness]")
                .map_err(|e| ScheduleError::InvalidHarness(e.to_string()))?,
        );
        let harness_role = req_non_empty_str(harness_tbl, "role", "[harness]")
            .map_err(|e| ScheduleError::InvalidHarness(e.to_string()))?;
        let is_probe = req_bool(harness_tbl, "is_probe", "[harness]")
            .map_err(|e| ScheduleError::InvalidHarness(e.to_string()))?;
        let is_row_crate = req_bool(harness_tbl, "is_row_crate", "[harness]")
            .map_err(|e| ScheduleError::InvalidHarness(e.to_string()))?;
        if is_probe {
            return Err(ScheduleError::InvalidHarness(
                "excluded admission harness must have `is_probe = false`".to_string(),
            ));
        }
        if is_row_crate {
            return Err(ScheduleError::InvalidHarness(
                "excluded admission harness must have `is_row_crate = false`".to_string(),
            ));
        }
        let harness_packages = req_string_array(harness_tbl, "packages", "[harness]")
            .map_err(|e| ScheduleError::InvalidHarness(e.to_string()))?;
        let harness_note = opt_str(harness_tbl, "note", "[harness]")?.unwrap_or_default();
        let harness = HarnessRecord {
            path: harness_path,
            role: harness_role,
            is_probe,
            is_row_crate,
            packages: harness_packages,
            note: harness_note,
        };

        let mut separate_workspaces = Vec::new();
        if let Some(arr) = opt_array(&root, "separate_workspace", "root")? {
            for (i, item) in arr.iter().enumerate() {
                let ctx = format!("[[separate_workspace]][{i}]");
                let tbl = item
                    .as_table()
                    .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: expected table")))?;
                separate_workspaces.push(SeparateWorkspaceRecord {
                    id: req_non_empty_str(tbl, "id", &ctx)?,
                    path: normalize_rel_path(&req_non_empty_str(tbl, "path", &ctx)?),
                    row: RowId::parse(&req_non_empty_str(tbl, "row", &ctx)?)?,
                    outside_main_count: req_bool(tbl, "outside_main_count", &ctx)?,
                    crates: req_string_array(tbl, "crates", &ctx)?,
                    adr: req_non_empty_str(tbl, "adr", &ctx)?,
                    condition: opt_str(tbl, "condition", &ctx)?.unwrap_or_default(),
                });
            }
        }

        let rows_arr = opt_array(&root, "row", "root")?
            .ok_or_else(|| ScheduleError::Schema("missing `[[row]]` entries".to_string()))?;
        if rows_arr.is_empty() {
            return Err(ScheduleError::Schema(
                "`[[row]]` must contain at least one row".to_string(),
            ));
        }
        let mut rows = Vec::with_capacity(rows_arr.len());
        let mut seen_rows = BTreeSet::new();
        let mut crate_to_row: BTreeMap<String, (RowId, Layer)> = BTreeMap::new();

        for (i, item) in rows_arr.iter().enumerate() {
            let ctx = format!("[[row]][{i}]");
            let tbl = item
                .as_table()
                .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: expected table")))?;
            let id = RowId::parse(&req_non_empty_str(tbl, "id", &ctx)?)?;
            if !seen_rows.insert(id) {
                return Err(ScheduleError::DuplicateRowId { row_id: id });
            }
            let opens_at = req_non_empty_str(tbl, "opens_at", &ctx)?;
            let exits_at = req_non_empty_str(tbl, "exits_at", &ctx)?;
            let latest_close_month = opt_u32(tbl, "latest_close_month", &ctx)?;
            let status = RowStatus::parse(&req_non_empty_str(tbl, "status", &ctx)?, &ctx)?;
            let closed = ClosedKind::parse(&req_non_empty_str(tbl, "closed", &ctx)?, &ctx)?;
            let cumulative_main_crates = req_usize(tbl, "cumulative_main_crates", &ctx)?;
            let cumulative_note = opt_str(tbl, "cumulative_note", &ctx)?.unwrap_or_default();
            let worker_crates = opt_usize(tbl, "worker_crates", &ctx)?;
            let mcp_crates = opt_usize(tbl, "mcp_crates", &ctx)?;
            let worker_mcp_note = opt_str(tbl, "worker_mcp_note", &ctx)?.unwrap_or_default();
            let condition = opt_str(tbl, "condition", &ctx)?.unwrap_or_default();

            let crates_arr = opt_array(tbl, "crates", &ctx)?
                .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing `crates` array")))?;
            let mut crates = Vec::with_capacity(crates_arr.len());
            for (j, crate_val) in crates_arr.iter().enumerate() {
                let cctx = format!("{ctx}.crates[{j}]");
                let ctbl = crate_val
                    .as_table()
                    .ok_or_else(|| ScheduleError::Schema(format!("{cctx}: expected table")))?;
                let name = req_non_empty_str(ctbl, "name", &cctx)?;
                let layer = Layer::parse(&req_non_empty_str(ctbl, "layer", &cctx)?, &cctx)?;
                let adr = req_non_empty_str(ctbl, "adr", &cctx)?;
                let ccond = opt_str(ctbl, "condition", &cctx)?.unwrap_or_default();

                if let Some((canonical, alias_adr)) = alias_map.get(&name) {
                    return Err(ScheduleError::AliasCrateOnRow {
                        crate_name: name,
                        canonical: canonical.clone(),
                        adr: alias_adr.clone(),
                        row: id,
                    });
                }
                if let Some(&(first_row, _)) = crate_to_row.get(&name) {
                    return Err(ScheduleError::DuplicateCrate {
                        crate_name: name,
                        first_row,
                        second_row: id,
                    });
                }
                crate_to_row.insert(name.clone(), (id, layer));
                crates.push(ScheduledCrate {
                    name,
                    layer,
                    adr,
                    condition: ccond,
                });
            }

            rows.push(ScheduleRow {
                id,
                opens_at,
                exits_at,
                latest_close_month,
                status,
                closed,
                cumulative_main_crates,
                cumulative_note,
                worker_crates,
                mcp_crates,
                worker_mcp_note,
                condition,
                crates,
            });
        }

        let mut extractions = Vec::new();
        let mut seen_extracted = BTreeSet::new();
        if let Some(arr) = opt_array(&root, "extraction", "root")? {
            for (i, item) in arr.iter().enumerate() {
                let ctx = format!("[[extraction]][{i}]");
                let tbl = item.as_table().ok_or_else(|| {
                    ScheduleError::InvalidExtraction(format!("{ctx}: expected table"))
                })?;
                let source_crate = req_non_empty_str(tbl, "source_crate", &ctx)
                    .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?;
                let extracted_crate = req_non_empty_str(tbl, "extracted_crate", &ctx)
                    .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?;
                let adr = req_non_empty_str(tbl, "adr", &ctx)
                    .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?;
                if !adr.starts_with("ADR-") || adr.len() <= 4 {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: `adr` must be a valid ADR id (`ADR-...`), got `{adr}`"
                    )));
                }
                let minted_rows = req_string_array(tbl, "minted_rows", &ctx)
                    .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?;
                if minted_rows.is_empty() {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: `minted_rows` must list the minted plan rows (§44.1-§44.3, §54.11, §55.1)"
                    )));
                }
                let row = RowId::parse(
                    &req_non_empty_str(tbl, "row", &ctx)
                        .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?,
                )?;
                let layer = Layer::parse(
                    &req_non_empty_str(tbl, "layer", &ctx)
                        .map_err(|e| ScheduleError::InvalidExtraction(e.to_string()))?,
                    &ctx,
                )?;
                let counts_as_breadth = match tbl.get("counts_as_breadth") {
                    None => false,
                    Some(v) => v.as_bool().ok_or_else(|| {
                        ScheduleError::InvalidExtraction(format!(
                            "{ctx}: `counts_as_breadth` must be boolean"
                        ))
                    })?,
                };
                let Some(&(source_row, source_layer)) = crate_to_row.get(&source_crate) else {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: unknown `source_crate` `{source_crate}`"
                    )));
                };
                if row > source_row {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: extracted crate `{extracted_crate}` row `{row}` cannot be later than source `{source_crate}` row `{source_row}`"
                    )));
                }
                if !layer.is_at_or_below(source_layer) {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: extracted crate `{extracted_crate}` layer `{}` cannot sit above source `{source_crate}` layer `{}`",
                        layer.as_str(),
                        source_layer.as_str()
                    )));
                }
                if crate_to_row.contains_key(&extracted_crate)
                    || alias_map.contains_key(&extracted_crate)
                    || !seen_extracted.insert(extracted_crate.clone())
                {
                    return Err(ScheduleError::InvalidExtraction(format!(
                        "{ctx}: extracted crate `{extracted_crate}` duplicates a scheduled crate, alias, or extraction"
                    )));
                }
                extractions.push(ExtractionRecord {
                    source_crate,
                    extracted_crate,
                    adr,
                    minted_rows,
                    row,
                    layer,
                    counts_as_breadth,
                });
            }
        }

        Ok(Self {
            meta,
            open_confirmations,
            aliases,
            probes,
            harness,
            separate_workspaces,
            rows,
            extractions,
        })
    }

    /// Look up a row by its `RowId`.
    #[must_use]
    pub fn row(&self, id: RowId) -> Option<&ScheduleRow> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// Look up a forbidden alias by crate name, checking both file-declared and built-in aliases.
    #[must_use]
    pub fn find_alias(&self, crate_name: &str) -> Option<(String, String)> {
        if let Some(a) = self.aliases.iter().find(|a| a.alias == crate_name) {
            return Some((a.canonical.clone(), a.adr.clone()));
        }
        BUILTIN_FORBIDDEN_ALIASES
            .iter()
            .find(|&&(alias, _, _)| alias == crate_name)
            .map(|&(_, canonical, adr)| (canonical.to_string(), adr.to_string()))
    }

    /// Look up a scheduled crate across all rows.
    #[must_use]
    pub fn find_scheduled_crate(
        &self,
        crate_name: &str,
    ) -> Option<(&ScheduleRow, &ScheduledCrate)> {
        for row in &self.rows {
            if let Some(c) = row.crates.iter().find(|c| c.name == crate_name) {
                return Some((row, c));
            }
        }
        None
    }

    /// Look up an ADR-118 extraction record by extracted crate name.
    #[must_use]
    pub fn find_extraction(&self, crate_name: &str) -> Option<&ExtractionRecord> {
        self.extractions
            .iter()
            .find(|e| e.extracted_crate == crate_name)
    }

    /// Deterministically serialize this schedule to canonical TOML for round-trip testing.
    #[must_use]
    pub fn to_toml_string(&self) -> String {
        let mut out = String::new();
        writeln!(out, "[meta]").unwrap();
        writeln!(
            out,
            "schema_version = {}",
            format_toml_string(&self.meta.schema_version)
        )
        .unwrap();
        writeln!(
            out,
            "source_section = {}",
            format_toml_string(&self.meta.source_section)
        )
        .unwrap();
        writeln!(
            out,
            "xtask_crate = {}",
            format_toml_string(&self.meta.xtask_crate)
        )
        .unwrap();
        writeln!(
            out,
            "composition_roots = {}",
            format_string_array(&self.meta.composition_roots)
        )
        .unwrap();
        writeln!(
            out,
            "open_own_09_policy = {}",
            format_toml_string(&self.meta.open_own_09_policy)
        )
        .unwrap();
        writeln!(
            out,
            "open_own_09_authority = {}",
            format_toml_string(&self.meta.open_own_09_authority)
        )
        .unwrap();
        writeln!(
            out,
            "open_own_09_note = {}",
            format_toml_string(&self.meta.open_own_09_note)
        )
        .unwrap();

        if let Some(oc) = &self.open_confirmations {
            writeln!(out, "\n[open_confirmations]").unwrap();
            writeln!(
                out,
                "open_id_06_authority = {}",
                format_toml_string(&oc.open_id_06_authority)
            )
            .unwrap();
            writeln!(
                out,
                "open_id_06_status = {}",
                format_toml_string(&oc.open_id_06_status)
            )
            .unwrap();
            writeln!(
                out,
                "open_id_06_note = {}",
                format_toml_string(&oc.open_id_06_note)
            )
            .unwrap();
            writeln!(
                out,
                "open_vv_01_authority = {}",
                format_toml_string(&oc.open_vv_01_authority)
            )
            .unwrap();
            writeln!(
                out,
                "open_vv_01_status = {}",
                format_toml_string(&oc.open_vv_01_status)
            )
            .unwrap();
            writeln!(
                out,
                "open_vv_01_note = {}",
                format_toml_string(&oc.open_vv_01_note)
            )
            .unwrap();
        }

        for a in &self.aliases {
            writeln!(out, "\n[[alias]]").unwrap();
            writeln!(out, "alias = {}", format_toml_string(&a.alias)).unwrap();
            writeln!(out, "canonical = {}", format_toml_string(&a.canonical)).unwrap();
            writeln!(out, "adr = {}", format_toml_string(&a.adr)).unwrap();
        }

        writeln!(out, "\n[probes]").unwrap();
        writeln!(out, "max_live = {}", self.probes.max_live).unwrap();
        writeln!(
            out,
            "probes_root = {}",
            format_toml_string(&self.probes.probes_root)
        )
        .unwrap();

        for p in &self.probes.entries {
            writeln!(out, "\n[[probe]]").unwrap();
            writeln!(out, "id = {}", format_toml_string(&p.id)).unwrap();
            writeln!(out, "path = {}", format_toml_string(&p.path)).unwrap();
            writeln!(out, "status = {}", format_toml_string(p.status.as_str())).unwrap();
            writeln!(out, "bet_or_gate = {}", format_toml_string(&p.bet_or_gate)).unwrap();
            writeln!(out, "expires_at = {}", format_toml_string(&p.expires_at)).unwrap();
            writeln!(out, "adr = {}", format_toml_string(&p.adr)).unwrap();
            writeln!(out, "note = {}", format_toml_string(&p.note)).unwrap();
        }

        writeln!(out, "\n[harness]").unwrap();
        writeln!(out, "path = {}", format_toml_string(&self.harness.path)).unwrap();
        writeln!(out, "role = {}", format_toml_string(&self.harness.role)).unwrap();
        writeln!(out, "is_probe = {}", self.harness.is_probe).unwrap();
        writeln!(out, "is_row_crate = {}", self.harness.is_row_crate).unwrap();
        writeln!(
            out,
            "packages = {}",
            format_string_array(&self.harness.packages)
        )
        .unwrap();
        writeln!(out, "note = {}", format_toml_string(&self.harness.note)).unwrap();

        for sw in &self.separate_workspaces {
            writeln!(out, "\n[[separate_workspace]]").unwrap();
            writeln!(out, "id = {}", format_toml_string(&sw.id)).unwrap();
            writeln!(out, "path = {}", format_toml_string(&sw.path)).unwrap();
            writeln!(out, "row = {}", format_toml_string(sw.row.as_str())).unwrap();
            writeln!(out, "outside_main_count = {}", sw.outside_main_count).unwrap();
            writeln!(out, "crates = {}", format_string_array(&sw.crates)).unwrap();
            writeln!(out, "adr = {}", format_toml_string(&sw.adr)).unwrap();
            writeln!(out, "condition = {}", format_toml_string(&sw.condition)).unwrap();
        }

        for row in &self.rows {
            writeln!(out, "\n[[row]]").unwrap();
            writeln!(out, "id = {}", format_toml_string(row.id.as_str())).unwrap();
            writeln!(out, "opens_at = {}", format_toml_string(&row.opens_at)).unwrap();
            writeln!(out, "exits_at = {}", format_toml_string(&row.exits_at)).unwrap();
            if let Some(m) = row.latest_close_month {
                writeln!(out, "latest_close_month = {m}").unwrap();
            }
            writeln!(out, "status = {}", format_toml_string(row.status.as_str())).unwrap();
            writeln!(out, "closed = {}", format_toml_string(row.closed.as_str())).unwrap();
            writeln!(
                out,
                "cumulative_main_crates = {}",
                row.cumulative_main_crates
            )
            .unwrap();
            writeln!(
                out,
                "cumulative_note = {}",
                format_toml_string(&row.cumulative_note)
            )
            .unwrap();
            if let Some(w) = row.worker_crates {
                writeln!(out, "worker_crates = {w}").unwrap();
            }
            if let Some(m) = row.mcp_crates {
                writeln!(out, "mcp_crates = {m}").unwrap();
            }
            writeln!(
                out,
                "worker_mcp_note = {}",
                format_toml_string(&row.worker_mcp_note)
            )
            .unwrap();
            writeln!(out, "condition = {}", format_toml_string(&row.condition)).unwrap();
            writeln!(out, "crates = [").unwrap();
            for c in &row.crates {
                writeln!(
                    out,
                    "  {{ name = {}, layer = {}, adr = {}, condition = {} }},",
                    format_toml_string(&c.name),
                    format_toml_string(c.layer.as_str()),
                    format_toml_string(&c.adr),
                    format_toml_string(&c.condition),
                )
                .unwrap();
            }
            writeln!(out, "]").unwrap();
        }

        for ex in &self.extractions {
            writeln!(out, "\n[[extraction]]").unwrap();
            writeln!(
                out,
                "source_crate = {}",
                format_toml_string(&ex.source_crate)
            )
            .unwrap();
            writeln!(
                out,
                "extracted_crate = {}",
                format_toml_string(&ex.extracted_crate)
            )
            .unwrap();
            writeln!(out, "adr = {}", format_toml_string(&ex.adr)).unwrap();
            writeln!(
                out,
                "minted_rows = {}",
                format_string_array(&ex.minted_rows)
            )
            .unwrap();
            writeln!(out, "row = {}", format_toml_string(ex.row.as_str())).unwrap();
            writeln!(out, "layer = {}", format_toml_string(ex.layer.as_str())).unwrap();
            writeln!(out, "counts_as_breadth = {}", ex.counts_as_breadth).unwrap();
        }

        out
    }
}

/// Normalize a relative path using forward slashes without leading `./` or trailing `/`.
#[must_use]
pub fn normalize_rel_path(path: &str) -> String {
    let slash = path.replace('\\', "/");
    let trimmed = slash.trim().trim_start_matches("./").trim_end_matches('/');
    trimmed.to_string()
}

fn format_string_array(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format_toml_string(s)).collect();
    format!("[{}]", inner.join(", "))
}

fn req_table<'a>(
    tbl: &'a BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<&'a BTreeMap<String, TomlValue>, ScheduleError> {
    tbl.get(key)
        .and_then(TomlValue::as_table)
        .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing required table `{key}`")))
}

fn opt_array<'a>(
    tbl: &'a BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<&'a [TomlValue]>, ScheduleError> {
    match tbl.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_array()
            .map(Some)
            .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: `{key}` must be an array"))),
    }
}

fn req_non_empty_str(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<String, ScheduleError> {
    let s = tbl
        .get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing string field `{key}`")))?;
    if s.trim().is_empty() {
        return Err(ScheduleError::Schema(format!(
            "{ctx}: field `{key}` must not be empty"
        )));
    }
    Ok(s.to_string())
}

fn opt_str(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<String>, ScheduleError> {
    match tbl.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: `{key}` must be a string"))),
    }
}

fn req_bool(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<bool, ScheduleError> {
    tbl.get(key)
        .and_then(TomlValue::as_bool)
        .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing boolean field `{key}`")))
}

fn req_usize(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<usize, ScheduleError> {
    let n = tbl
        .get(key)
        .and_then(TomlValue::as_i64)
        .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing integer field `{key}`")))?;
    usize::try_from(n).map_err(|_| {
        ScheduleError::Schema(format!("{ctx}: `{key}` must be a non-negative integer"))
    })
}

fn opt_usize(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<usize>, ScheduleError> {
    match tbl.get(key) {
        None => Ok(None),
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| {
                ScheduleError::Schema(format!("{ctx}: `{key}` must be an integer"))
            })?;
            usize::try_from(n).map(Some).map_err(|_| {
                ScheduleError::Schema(format!("{ctx}: `{key}` must be a non-negative integer"))
            })
        }
    }
}

fn opt_u32(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<Option<u32>, ScheduleError> {
    match tbl.get(key) {
        None => Ok(None),
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| {
                ScheduleError::Schema(format!("{ctx}: `{key}` must be an integer"))
            })?;
            u32::try_from(n).map(Some).map_err(|_| {
                ScheduleError::Schema(format!("{ctx}: `{key}` must be a non-negative u32"))
            })
        }
    }
}

fn req_string_array(
    tbl: &BTreeMap<String, TomlValue>,
    key: &str,
    ctx: &str,
) -> Result<Vec<String>, ScheduleError> {
    let arr = tbl
        .get(key)
        .and_then(TomlValue::as_array)
        .ok_or_else(|| ScheduleError::Schema(format!("{ctx}: missing array field `{key}`")))?;
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let s = item.as_str().ok_or_else(|| {
            ScheduleError::Schema(format!("{ctx}: `{key}[{idx}]` must be a string"))
        })?;
        out.push(s.to_string());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMITTED_SCHEDULE: &str = include_str!("../../registries/schedule.toml");

    #[test]
    fn committed_schedule_round_trips_every_row() {
        let parsed = Schedule::parse(COMMITTED_SCHEDULE).expect("committed schedule parses");
        assert_eq!(parsed.rows.len(), 5);
        let serialized = parsed.to_toml_string();
        let reparsed = Schedule::parse(&serialized).expect("round-tripped schedule parses");
        assert_eq!(parsed, reparsed);

        // Verify §44.3 row counts, Closed values, and §17.7 citation. M0 holds the 12 crates of ADR-016.9 plus
        // fchem-xcheck, admitted by owner ruling 2026-12-15 (FW-58.02), so every cumulative count is one above §44.3.
        let m0 = parsed.row(RowId::M0).unwrap();
        assert_eq!(m0.crates.len(), 13);
        assert_eq!(m0.cumulative_main_crates, 13);
        assert_eq!(m0.closed, ClosedKind::Yes);
        assert_eq!(m0.worker_crates, Some(0));
        assert_eq!(m0.mcp_crates, Some(0));

        let m1 = parsed.row(RowId::M1).unwrap();
        assert_eq!(m1.crates.len(), 10);
        assert_eq!(m1.cumulative_main_crates, 23);
        assert_eq!(m1.closed, ClosedKind::Yes);
        assert_eq!(m1.worker_crates, Some(1));
        assert_eq!(m1.mcp_crates, Some(0));

        let m2 = parsed.row(RowId::M2).unwrap();
        assert_eq!(m2.crates.len(), 5);
        assert_eq!(m2.cumulative_main_crates, 28);
        assert_eq!(m2.closed, ClosedKind::Yes);
        assert_eq!(m2.worker_crates, Some(2));
        assert_eq!(m2.mcp_crates, Some(1));
        assert!(m2.cumulative_note.contains("27"));
        assert!(m2.cumulative_note.contains("26"));
        assert!(m2.condition.contains("ADR-040"));

        let m3 = parsed.row(RowId::M3).unwrap();
        assert_eq!(m3.crates.len(), 1);
        assert_eq!(m3.cumulative_main_crates, 29);
        assert_eq!(m3.closed, ClosedKind::Yes);
        assert!(m3.condition.contains("BET-09"));
        assert!(m3.condition.contains("§17.7"));
        assert!(m3.condition.contains("KILL-RUNG-04"));

        let m3_m6 = parsed.row(RowId::M3ToM6).unwrap();
        assert_eq!(m3_m6.crates.len(), 4);
        assert_eq!(m3_m6.closed, ClosedKind::ByConstruction);
        assert!(m3_m6.condition.contains("ADR-042"));

        // Verify cumulative arithmetic: the 28 main-workspace crates of §44.2-§44.3 plus fchem-xcheck.
        assert_eq!(m0.crates.len(), m0.cumulative_main_crates);
        assert_eq!(m0.crates.len() + m1.crates.len(), m1.cumulative_main_crates);
        assert_eq!(
            m0.crates.len() + m1.crates.len() + m2.crates.len(),
            m2.cumulative_main_crates
        );
        assert_eq!(
            m0.crates.len() + m1.crates.len() + m2.crates.len() + m3.crates.len(),
            m3.cumulative_main_crates
        );
        assert_eq!(parsed.meta.open_own_09_authority, "ADR-016");
        assert_eq!(parsed.meta.open_own_09_policy, "separate_crates_default");
        assert_eq!(parsed.harness.path, "tests/admission-smoke");
        assert!(!parsed.harness.is_probe);
        assert!(!parsed.harness.is_row_crate);
        assert_eq!(parsed.probes.max_live, 5);
        assert_eq!(parsed.probes.entries.len(), 5);
    }

    #[test]
    fn rejects_unknown_row_id() {
        let mutated = COMMITTED_SCHEDULE.replace("id = \"M3-M6\"", "id = \"M9\"");
        let err = Schedule::parse(&mutated).expect_err("unknown row id must fail");
        assert!(
            matches!(err, ScheduleError::UnknownRowId { ref row_id } if row_id == "M9"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn rejects_crate_on_two_rows() {
        let mutated = COMMITTED_SCHEDULE.replace(
            "{ name = \"fchem-rung-md\", layer = \"L3\", adr = \"ADR-001, ADR-016.8\", condition = \"if BET-09 passed (G-RUNG-07; united-atom scope, all-atom only if G-RUNG-15 grants entry, §17.7)\" },",
            "{ name = \"fchem-elements\", layer = \"L0\", adr = \"ADR-016\", condition = \"dup\" },",
        );
        let err = Schedule::parse(&mutated).expect_err("duplicate crate across rows must fail");
        assert!(
            matches!(
                err,
                ScheduleError::DuplicateCrate {
                    ref crate_name,
                    first_row: RowId::M0,
                    second_row: RowId::M3,
                } if crate_name == "fchem-elements"
            ),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn rejects_missing_harness_record() {
        let start = COMMITTED_SCHEDULE
            .find("[harness]")
            .expect("harness header exists");
        let end = COMMITTED_SCHEDULE[start..]
            .find("\n# Separate")
            .map(|rel| start + rel)
            .expect("next section exists");
        let mut without_harness = String::new();
        without_harness.push_str(&COMMITTED_SCHEDULE[..start]);
        without_harness.push_str(&COMMITTED_SCHEDULE[end..]);
        let err = Schedule::parse(&without_harness).expect_err("missing harness must fail");
        assert!(
            matches!(err, ScheduleError::MissingHarness),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn rejects_malformed_toml_naming_line() {
        let malformed = "[meta]\nschema_version = \"fchem.schedule.v1\"\nbad_line_without_equals\n";
        let err = Schedule::parse(malformed).expect_err("malformed schedule must fail");
        match err {
            ScheduleError::Toml(te) => {
                assert_eq!(te.line, 3);
                assert!(te.to_string().contains("line 3"));
            }
            other => panic!("expected Toml error, got {other}"),
        }
    }

    #[test]
    fn rejects_alias_name_placed_on_a_row() {
        let mutated = COMMITTED_SCHEDULE.replace("name = \"fchem-rung-gc\"", "name = \"fchem-gc\"");
        let err = Schedule::parse(&mutated).expect_err("alias crate on row must fail");
        assert!(
            matches!(
                err,
                ScheduleError::AliasCrateOnRow {
                    ref crate_name,
                    ref canonical,
                    ref adr,
                    row: RowId::M1,
                } if crate_name == "fchem-gc" && canonical == "fchem-rung-gc" && adr == "ADR-001"
            ),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn verifies_open_id_06_and_open_vv_01_records_on_committed_schedule() {
        let parsed = Schedule::parse(COMMITTED_SCHEDULE).expect("committed schedule parses");
        // ADR-006 / OPEN-ID-06: specimen (M0) and durability (M2) are separate rows from registry (M0).
        let (spec_row, spec) = parsed
            .find_scheduled_crate("fchem-specimen")
            .expect("fchem-specimen present");
        let (dur_row, dur) = parsed
            .find_scheduled_crate("fchem-durability")
            .expect("fchem-durability present");
        let (reg_row, reg) = parsed
            .find_scheduled_crate("fchem-registry")
            .expect("fchem-registry present");
        assert_eq!(spec_row.id, RowId::M0);
        assert_eq!(dur_row.id, RowId::M2);
        assert_eq!(reg_row.id, RowId::M0);
        assert!(spec.adr.contains("ADR-006"));
        assert!(dur.adr.contains("ADR-006"));
        assert!(reg.adr.contains("ADR-006"));

        // ADR-001 / ADR-002 / OPEN-VV-01: canonical names and open_confirmations present.
        for rung in [
            "fchem-rung-gc",
            "fchem-rung-network",
            "fchem-rung-meso",
            "fchem-rung-md",
        ] {
            let (_, c) = parsed
                .find_scheduled_crate(rung)
                .unwrap_or_else(|| panic!("missing rung crate {rung}"));
            assert!(c.adr.contains("ADR-001"));
        }
        let (_, mg) = parsed
            .find_scheduled_crate("fchem-molgraph")
            .expect("fchem-molgraph present");
        assert!(mg.adr.contains("ADR-002"));

        let oc = parsed
            .open_confirmations
            .as_ref()
            .expect("open_confirmations present");
        assert_eq!(oc.open_id_06_authority, "ADR-006");
        assert_eq!(oc.open_vv_01_authority, "ADR-001..ADR-014");
    }
}

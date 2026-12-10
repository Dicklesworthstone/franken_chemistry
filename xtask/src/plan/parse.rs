//! Std-only `plan/spec/` TOML parser and loader (BD-600.02; §56.7 item 6).
//!
//! Uses `crate::registry_toml::parse_toml` (zero external dependencies) and indexes exact
//! 1-based line numbers so every unknown kind, unknown field, missing required field, duplicate
//! id, forbidden derived/second-lattice field, and malformed value reports `(file, line, field)`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::plan::spec::{
    AdrRecord, AllowedClaimEffectRecord, BeadEdge, BeadRecord, BranchConditionRecord,
    CrateRowRecord, EdgeKind, FdRowRecord, GateRecord, HostClassRecord, HostEnforcement,
    KillRecord, OpenItemRecord, OperationRecord, PhaseTableRecord, PlanSpec, RefusalCodeRecord,
    RequiredEvidenceRecord, ResourceUnitRecord, SummaryObligation, VersionRangeRecord,
    WorkPackageRecord,
};
use crate::plan::status::{
    FallbackAction, KillRecordKind, PortfolioAction, ScientificConclusion, StatusRecord,
    StatusScope, TestDisposition, reject_second_outcome_lattice, validate_status_record_with_field,
};
use crate::registry_toml::{TomlValue, parse_toml};

/// Derived-output keys that must NEVER appear as `plan/spec/` inputs (§56.7 item 6; BD-600.01).
const FORBIDDEN_OUTPUT_KEYS: &[&str] = &[
    "draws_on",
    "count",
    "counts",
    "appendix_k",
    "cross_references",
    "rendered_status",
];

/// Structured parse/validation error naming exact `file`, 1-based `line`, and `field`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub file: String,
    pub line: usize,
    pub field: String,
    pub message: String,
}

impl ParseError {
    #[must_use]
    pub fn new(
        file: impl Into<String>,
        line: usize,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            line,
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: field `{}`: {}",
            self.file, self.line, self.field, self.message
        )
    }
}

impl std::error::Error for ParseError {}

/// Parse strict `major.minor.patch` semver tuple.
///
/// # Errors
/// Fails if `raw` does not consist of exactly three decimal `u64` components.
pub fn parse_semver(raw: &str) -> Result<(u64, u64, u64), String> {
    let mut parts = raw.split('.');
    let Some(a) = parts.next() else {
        return Err(format!("invalid semver `{raw}`"));
    };
    let Some(b) = parts.next() else {
        return Err(format!(
            "invalid semver `{raw}` (expected major.minor.patch)"
        ));
    };
    let Some(c) = parts.next() else {
        return Err(format!(
            "invalid semver `{raw}` (expected major.minor.patch)"
        ));
    };
    if parts.next().is_some() {
        return Err(format!("invalid semver `{raw}` (too many components)"));
    }
    let maj = a
        .parse::<u64>()
        .map_err(|_| format!("invalid semver major `{a}` in `{raw}`"))?;
    let min = b
        .parse::<u64>()
        .map_err(|_| format!("invalid semver minor `{b}` in `{raw}`"))?;
    let pat = c
        .parse::<u64>()
        .map_err(|_| format!("invalid semver patch `{c}` in `{raw}`"))?;
    Ok((maj, min, pat))
}

#[derive(Debug, Default)]
struct BlockLines {
    header_line: usize,
    fields: BTreeMap<String, usize>,
}

#[derive(Debug, Default)]
struct LineIndex {
    root_keys: BTreeMap<String, usize>,
    blocks: BTreeMap<String, Vec<BlockLines>>,
}

impl LineIndex {
    fn from_toml(src: &str) -> Self {
        let mut idx = Self::default();
        let mut active: Option<(String, usize)> = None;
        let mut nest_depth: i32 = 0;
        for (i, raw_line) in src.lines().enumerate() {
            let line_no = i + 1;
            let trimmed = strip_comment_outside_quotes(raw_line).trim();
            if trimmed.is_empty() {
                continue;
            }
            if nest_depth == 0 {
                if let Some(rest) = trimmed.strip_prefix("[[")
                    && let Some(end) = rest.find("]]")
                {
                    let key = rest[..end].trim().trim_matches(['"', '\'']).to_owned();
                    idx.root_keys.entry(key.clone()).or_insert(line_no);
                    let vec = idx.blocks.entry(key.clone()).or_default();
                    vec.push(BlockLines {
                        header_line: line_no,
                        fields: BTreeMap::new(),
                    });
                    active = Some((key, vec.len() - 1));
                    continue;
                }
                if let Some(rest) = trimmed.strip_prefix('[')
                    && let Some(end) = rest.find(']')
                {
                    let key = rest[..end].trim().trim_matches(['"', '\'']).to_owned();
                    let root = key.split('.').next().unwrap_or(&key).to_owned();
                    idx.root_keys.entry(root).or_insert(line_no);
                    active = None;
                    continue;
                }
                let first_b = trimmed.as_bytes()[0];
                let starts_key = first_b.is_ascii_alphanumeric()
                    || matches!(first_b, b'_' | b'-' | b'"' | b'\'');
                if starts_key && let Some(eq_pos) = trimmed.find('=') {
                    let raw_key = trimmed[..eq_pos].trim();
                    let key = raw_key
                        .split('.')
                        .next()
                        .unwrap_or(raw_key)
                        .trim()
                        .trim_matches(['"', '\''])
                        .to_owned();
                    if let Some((ref kind, block_idx)) = active {
                        if let Some(b) = idx.blocks.get_mut(kind).and_then(|v| v.get_mut(block_idx))
                        {
                            b.fields.entry(key).or_insert(line_no);
                        }
                    } else {
                        idx.root_keys.entry(key).or_insert(line_no);
                    }
                }
            }
            nest_depth = (nest_depth + bracket_delta_outside_quotes(trimmed)).max(0);
        }
        idx
    }

    fn root_line(&self, key: &str) -> usize {
        self.root_keys.get(key).copied().unwrap_or(1)
    }

    fn block_header_line(&self, kind: &str, ordinal: usize) -> usize {
        self.blocks
            .get(kind)
            .and_then(|v| v.get(ordinal))
            .map_or(1, |b| b.header_line)
    }

    fn field_line(&self, kind: &str, ordinal: usize, field: &str) -> usize {
        self.blocks
            .get(kind)
            .and_then(|v| v.get(ordinal))
            .map_or(1, |b| b.fields.get(field).copied().unwrap_or(b.header_line))
    }
}

fn bracket_delta_outside_quotes(line: &str) -> i32 {
    let mut in_basic = false;
    let mut in_lit = false;
    let mut escaped = false;
    let mut delta = 0i32;
    for b in line.bytes() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_basic {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_basic = false;
            }
        } else if in_lit {
            if b == b'\'' {
                in_lit = false;
            }
        } else {
            match b {
                b'"' => in_basic = true,
                b'\'' => in_lit = true,
                b'[' | b'{' => delta += 1,
                b']' | b'}' => delta -= 1,
                _ => {}
            }
        }
    }
    delta
}

fn strip_comment_outside_quotes(line: &str) -> &str {
    let mut in_basic = false;
    let mut in_lit = false;
    let mut escaped = false;
    for (idx, b) in line.bytes().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_basic {
            if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_basic = false;
            }
        } else if in_lit {
            if b == b'\'' {
                in_lit = false;
            }
        } else {
            match b {
                b'"' => in_basic = true,
                b'\'' => in_lit = true,
                b'#' => return &line[..idx],
                _ => {}
            }
        }
    }
    line
}

struct RecCtx<'a> {
    file: &'a str,
    kind: &'a str,
    ordinal: usize,
    lines: &'a LineIndex,
    table: &'a BTreeMap<String, TomlValue>,
}

type OptInlineStatus = (
    Option<TestDisposition>,
    Option<ScientificConclusion>,
    Option<PortfolioAction>,
);

impl<'a> RecCtx<'a> {
    fn err(&self, field: &str, msg: impl Into<String>) -> ParseError {
        ParseError::new(
            self.file,
            self.lines.field_line(self.kind, self.ordinal, field),
            field,
            msg,
        )
    }

    fn header_err(&self, field: &str, msg: impl Into<String>) -> ParseError {
        ParseError::new(
            self.file,
            self.lines.block_header_line(self.kind, self.ordinal),
            field,
            msg,
        )
    }

    fn check_keys(&self, allowed: &[&str]) -> Result<(), ParseError> {
        if let Err((key, msg)) = reject_second_outcome_lattice(self.table) {
            return Err(self.err(key, msg));
        }
        for &out_key in FORBIDDEN_OUTPUT_KEYS {
            if self.table.contains_key(out_key) {
                return Err(self.err(
                    out_key,
                    format!(
                        "derived output field `{out_key}` is never an input to `plan/spec/` (§56.7 item 6)"
                    ),
                ));
            }
        }
        for key in self.table.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(self.err(
                    key,
                    format!("unknown field `{key}` for record kind `{}`", self.kind),
                ));
            }
        }
        Ok(())
    }

    fn req_str(&self, field: &str) -> Result<String, ParseError> {
        let Some(val) = self.table.get(field) else {
            return Err(self.header_err(
                field,
                format!("missing required field `{field}` for `{}`", self.kind),
            ));
        };
        val.as_str()
            .map(str::to_owned)
            .ok_or_else(|| self.err(field, format!("expected string for `{field}`")))
    }

    fn req_non_empty_str(&self, field: &str) -> Result<String, ParseError> {
        let s = self.req_str(field)?;
        if s.trim().is_empty() {
            return Err(self.err(field, format!("`{field}` must be non-empty")));
        }
        Ok(s)
    }

    fn opt_str(&self, field: &str) -> Result<Option<String>, ParseError> {
        match self.table.get(field) {
            None => Ok(None),
            Some(v) => v
                .as_str()
                .map(|s| Some(s.to_owned()))
                .ok_or_else(|| self.err(field, format!("expected string for `{field}`"))),
        }
    }

    fn req_bool(&self, field: &str) -> Result<bool, ParseError> {
        let Some(val) = self.table.get(field) else {
            return Err(self.header_err(
                field,
                format!("missing required field `{field}` for `{}`", self.kind),
            ));
        };
        val.as_bool()
            .ok_or_else(|| self.err(field, format!("expected boolean for `{field}`")))
    }

    fn opt_bool(&self, field: &str, default: bool) -> Result<bool, ParseError> {
        match self.table.get(field) {
            None => Ok(default),
            Some(v) => v
                .as_bool()
                .ok_or_else(|| self.err(field, format!("expected boolean for `{field}`"))),
        }
    }

    fn req_u32(&self, field: &str) -> Result<u32, ParseError> {
        let Some(val) = self.table.get(field) else {
            return Err(self.header_err(
                field,
                format!("missing required field `{field}` for `{}`", self.kind),
            ));
        };
        let n = val
            .as_i64()
            .ok_or_else(|| self.err(field, format!("expected integer for `{field}`")))?;
        u32::try_from(n).map_err(|_| {
            self.err(
                field,
                format!("expected non-negative u32 for `{field}`, got {n}"),
            )
        })
    }

    fn opt_i64(&self, field: &str) -> Result<Option<i64>, ParseError> {
        match self.table.get(field) {
            None => Ok(None),
            Some(v) => v
                .as_i64()
                .map(Some)
                .ok_or_else(|| self.err(field, format!("expected integer for `{field}`"))),
        }
    }

    fn opt_str_vec(&self, field: &str) -> Result<Vec<String>, ParseError> {
        let Some(val) = self.table.get(field) else {
            return Ok(Vec::new());
        };
        let arr = val
            .as_array()
            .ok_or_else(|| self.err(field, format!("expected array of strings for `{field}`")))?;
        let mut out = Vec::with_capacity(arr.len());
        for (i, item) in arr.iter().enumerate() {
            let s = item
                .as_str()
                .ok_or_else(|| self.err(field, format!("expected string at `{field}[{i}]`")))?;
            out.push(s.to_owned());
        }
        Ok(out)
    }

    fn opt_table(
        &self,
        field: &str,
    ) -> Result<Option<&'a BTreeMap<String, TomlValue>>, ParseError> {
        match self.table.get(field) {
            None => Ok(None),
            Some(v) => v
                .as_table()
                .map(Some)
                .ok_or_else(|| self.err(field, format!("expected inline table for `{field}`"))),
        }
    }

    fn req_table(&self, field: &str) -> Result<&'a BTreeMap<String, TomlValue>, ParseError> {
        let Some(val) = self.table.get(field) else {
            return Err(self.header_err(
                field,
                format!("missing required table `{field}` for `{}`", self.kind),
            ));
        };
        val.as_table()
            .ok_or_else(|| self.err(field, format!("expected inline table for `{field}`")))
    }

    fn opt_scope(&self) -> Result<Option<StatusScope>, ParseError> {
        match self.opt_table("scope")? {
            None => Ok(None),
            Some(tbl) => parse_scope_table(self, tbl).map(Some),
        }
    }

    fn opt_inline_status(&self) -> Result<OptInlineStatus, ParseError> {
        let disp = match self.opt_str("test_disposition")? {
            None => None,
            Some(raw) => {
                Some(TestDisposition::parse(&raw).map_err(|e| self.err("test_disposition", e))?)
            }
        };
        let conc = match self.opt_str("scientific_conclusion")? {
            None => None,
            Some(raw) => Some(
                ScientificConclusion::parse(&raw)
                    .map_err(|e| self.err("scientific_conclusion", e))?,
            ),
        };
        let act = match self.opt_str("portfolio_action")? {
            None => None,
            Some(raw) => {
                Some(PortfolioAction::parse(&raw).map_err(|e| self.err("portfolio_action", e))?)
            }
        };
        Ok((disp, conc, act))
    }
}

fn parse_scope_table(
    ctx: &RecCtx<'_>,
    scope_tbl: &BTreeMap<String, TomlValue>,
) -> Result<StatusScope, ParseError> {
    let rec_id = ctx
        .table
        .get("id")
        .and_then(TomlValue::as_str)
        .unwrap_or("<unnamed>");
    let allowed_scope = [
        "hypothesis",
        "operation",
        "material_family",
        "observable",
        "domain",
        "intended_use",
    ];
    for k in scope_tbl.keys() {
        if !allowed_scope.contains(&k.as_str()) {
            return Err(ctx.err(
                "scope",
                format!("record `{rec_id}` has unknown scope field `{k}`"),
            ));
        }
    }
    let scope_str = |k: &str| -> Result<String, ParseError> {
        scope_tbl
            .get(k)
            .and_then(TomlValue::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                ctx.err(
                    "scope",
                    format!("record `{rec_id}` missing or empty `scope.{k}`"),
                )
            })
    };
    Ok(StatusScope {
        hypothesis: scope_str("hypothesis")?,
        operation: scope_str("operation")?,
        material_family: scope_str("material_family")?,
        observable: scope_str("observable")?,
        domain: scope_str("domain")?,
        intended_use: scope_str("intended_use")?,
    })
}

fn register_id(
    seen: &mut BTreeMap<String, (String, String, usize)>,
    id: &str,
    ctx: &RecCtx<'_>,
    allow_same_kind_dup: bool,
) -> Result<(), ParseError> {
    let line = ctx.lines.field_line(ctx.kind, ctx.ordinal, "id");
    if let Some((first_kind, first_file, first_line)) = seen.get(id) {
        if allow_same_kind_dup && first_kind == ctx.kind {
            return Ok(());
        }
        return Err(ParseError::new(
            ctx.file,
            line,
            "id",
            format!(
                "duplicate id `{id}` (first defined as `{first_kind}` at {first_file}:{first_line})"
            ),
        ));
    }
    seen.insert(
        id.to_owned(),
        (ctx.kind.to_owned(), ctx.file.to_owned(), line),
    );
    Ok(())
}

/// Load and strictly validate every `.toml` file in `dir` (sorted deterministically by filename).
///
/// # Errors
/// Returns [`ParseError`] naming `(file, line, field)` on any I/O, syntax, or schema defect.
pub fn load_spec_dir(dir: &Path) -> Result<PlanSpec, ParseError> {
    load_spec_dir_with_mode(dir, false)
}

/// Load `dir` with optional `allow_duplicate_gates` so `xtask plan check` can emit structured
/// `G-VV-102` `DuplicateGateDefinition` findings instead of aborting during parsing.
///
/// # Errors
/// Returns [`ParseError`] on any I/O, syntax, or schema defect.
pub fn load_spec_dir_with_mode(
    dir: &Path,
    allow_duplicate_gates: bool,
) -> Result<PlanSpec, ParseError> {
    let entries = std::fs::read_dir(dir).map_err(|e| {
        ParseError::new(
            dir.display().to_string(),
            1,
            "spec_dir",
            format!("cannot read spec directory: {e}"),
        )
    })?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| {
            ParseError::new(
                dir.display().to_string(),
                1,
                "spec_dir",
                format!("dir entry error: {e}"),
            )
        })?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            let name = entry.file_name().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).map_err(|e| {
                ParseError::new(name.clone(), 1, "file", format!("read failed: {e}"))
            })?;
            files.push((name, text));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    parse_spec_sources_with_mode(&files, allow_duplicate_gates)
}

/// Parse an ordered slice of `(filename, toml_source)` pairs strictly (rejecting duplicate IDs).
///
/// # Errors
/// Returns [`ParseError`] naming `(file, line, field)` on any schema or syntax defect.
pub fn parse_spec_sources(sources: &[(String, String)]) -> Result<PlanSpec, ParseError> {
    parse_spec_sources_with_mode(sources, false)
}

/// Parse `(filename, toml_source)` pairs with configurable duplicate-gate handling.
///
/// # Errors
/// Returns [`ParseError`] naming `(file, line, field)` on any schema or syntax defect.
pub fn parse_spec_sources_with_mode(
    sources: &[(String, String)],
    allow_duplicate_gates: bool,
) -> Result<PlanSpec, ParseError> {
    let mut spec = PlanSpec::default();
    let mut seen_ids: BTreeMap<String, (String, String, usize)> = BTreeMap::new();

    for (file, text) in sources {
        let lines = LineIndex::from_toml(text);
        let root = parse_toml(text)
            .map_err(|e| ParseError::new(file.clone(), e.line, "toml", e.message))?;

        for (kind, value) in &root {
            if FORBIDDEN_OUTPUT_KEYS.contains(&kind.as_str()) {
                return Err(ParseError::new(
                    file.clone(),
                    lines.root_line(kind),
                    kind.clone(),
                    format!("derived output `{kind}` is never an input to `plan/spec/`"),
                ));
            }
            let Some(arr) = value.as_array() else {
                return Err(ParseError::new(
                    file.clone(),
                    lines.root_line(kind),
                    kind.clone(),
                    format!("expected `[[{kind}]]` array of tables"),
                ));
            };
            for (ordinal, item) in arr.iter().enumerate() {
                let Some(table) = item.as_table() else {
                    return Err(ParseError::new(
                        file.clone(),
                        lines.block_header_line(kind, ordinal),
                        kind.clone(),
                        format!("expected table entry inside `[[{kind}]]`"),
                    ));
                };
                let ctx = RecCtx {
                    file,
                    kind,
                    ordinal,
                    lines: &lines,
                    table,
                };
                match kind.as_str() {
                    "operation" => {
                        let rec = parse_operation(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.operations.push(rec);
                    }
                    "gate" => {
                        let rec = parse_gate(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, allow_duplicate_gates)?;
                        spec.gates.push(rec);
                    }
                    "kill" => {
                        let rec = parse_kill(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.kills.push(rec);
                    }
                    "open_item" => {
                        let rec = parse_open_item(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.open_items.push(rec);
                    }
                    "adr" => {
                        let rec = parse_adr(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.adrs.push(rec);
                    }
                    "bead" => {
                        let rec = parse_bead(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.beads.push(rec);
                    }
                    "branch_condition" => {
                        let rec = parse_branch_condition(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.branch_conditions.push(rec);
                    }
                    "status_record" => {
                        let rec = parse_status_record(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.status_records.push(rec);
                    }
                    "allowed_claim_effect" => {
                        let rec = parse_allowed_claim_effect(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.allowed_claim_effects.push(rec);
                    }
                    "required_evidence" => {
                        let rec = parse_required_evidence(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.required_evidence.push(rec);
                    }
                    "version_range" => {
                        let rec = parse_version_range(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.version_ranges.push(rec);
                    }
                    "resource_unit" => {
                        let rec = parse_resource_unit(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.resource_units.push(rec);
                    }
                    "refusal_code" => {
                        let rec = parse_refusal_code(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.refusal_codes.push(rec);
                    }
                    "fd_row" => {
                        let rec = parse_fd_row(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.fd_rows.push(rec);
                    }
                    "crate_row" => {
                        let rec = parse_crate_row(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.crate_rows.push(rec);
                    }
                    "host_class" => {
                        let rec = parse_host_class(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.host_classes.push(rec);
                    }
                    "phase_table" => {
                        let rec = parse_phase_table(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.phase_tables.push(rec);
                    }
                    "work_package" => {
                        let rec = parse_work_package(&ctx)?;
                        register_id(&mut seen_ids, &rec.id, &ctx, false)?;
                        spec.work_packages.push(rec);
                    }
                    unknown => {
                        return Err(ParseError::new(
                            file.clone(),
                            lines.root_line(unknown),
                            unknown.to_owned(),
                            format!("unknown `plan/spec/` record kind `{unknown}`"),
                        ));
                    }
                }
            }
        }
    }
    Ok(spec)
}

fn parse_operation(ctx: &RecCtx<'_>) -> Result<OperationRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "name",
        "crate_name",
        "determinism_class",
        "required_evidence",
        "allowed_claim_effects",
    ])?;
    Ok(OperationRecord {
        id: ctx.req_non_empty_str("id")?,
        name: ctx.req_non_empty_str("name")?,
        crate_name: ctx.req_non_empty_str("crate_name")?,
        determinism_class: ctx.req_non_empty_str("determinism_class")?,
        required_evidence: ctx.opt_str_vec("required_evidence")?,
        allowed_claim_effects: ctx.opt_str_vec("allowed_claim_effects")?,
    })
}

fn parse_gate(ctx: &RecCtx<'_>) -> Result<GateRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "family",
        "section",
        "phase",
        "owner_crate",
        "failing_implementation",
        "acceptance_region",
        "baseline_acceptance_region",
        "requalification_history",
        "engineering_completion",
        "empirical_test",
        "research_targets",
        "allowed_claim_effects",
        "engineering_claim_effects",
        "fallback",
        "required_arms",
        "cross_isa_arms",
        "status_id",
        "deferred_owner",
        "deferred_date",
        "deferred_acquisition",
        "honest_arm_live",
        "claimed_outcome_override",
        "scope",
        "evidence_deps",
        "test_disposition",
        "scientific_conclusion",
        "portfolio_action",
    ])?;
    let required_arms = ctx.opt_str_vec("required_arms")?;
    let cross_isa_arms = ctx.opt_str_vec("cross_isa_arms")?;
    for c in &cross_isa_arms {
        if !required_arms.iter().any(|r| r == c) {
            return Err(ctx.err(
                "cross_isa_arms",
                format!("cross-ISA arm `{c}` must also be listed in `required_arms`"),
            ));
        }
    }
    let (test_disposition, scientific_conclusion, portfolio_action) = ctx.opt_inline_status()?;
    Ok(GateRecord {
        id: ctx.req_non_empty_str("id")?,
        family: ctx.req_non_empty_str("family")?,
        section: ctx.req_non_empty_str("section")?,
        phase: ctx.req_non_empty_str("phase")?,
        owner_crate: ctx.req_str("owner_crate")?,
        failing_implementation: ctx.req_str("failing_implementation")?,
        acceptance_region: ctx.req_non_empty_str("acceptance_region")?,
        baseline_acceptance_region: ctx.opt_str("baseline_acceptance_region")?,
        requalification_history: ctx.opt_str_vec("requalification_history")?,
        engineering_completion: ctx.opt_str_vec("engineering_completion")?,
        empirical_test: ctx.opt_str_vec("empirical_test")?,
        research_targets: ctx.opt_str_vec("research_targets")?,
        allowed_claim_effects: ctx.opt_str_vec("allowed_claim_effects")?,
        engineering_claim_effects: ctx.opt_str_vec("engineering_claim_effects")?,
        fallback: ctx.req_non_empty_str("fallback")?,
        required_arms,
        cross_isa_arms,
        status_id: ctx.opt_str("status_id")?,
        deferred_owner: ctx.opt_str("deferred_owner")?,
        deferred_date: ctx.opt_str("deferred_date")?,
        deferred_acquisition: ctx.opt_str("deferred_acquisition")?,
        honest_arm_live: ctx.opt_bool("honest_arm_live", true)?,
        claimed_outcome_override: ctx.opt_str("claimed_outcome_override")?,
        scope: ctx.opt_scope()?,
        evidence_deps: ctx.opt_str_vec("evidence_deps")?,
        test_disposition,
        scientific_conclusion,
        portfolio_action,
    })
}

fn parse_kill(ctx: &RecCtx<'_>) -> Result<KillRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "family",
        "phase_or_date",
        "trigger",
        "fallback",
        "fallback_action",
        "reentry_criteria",
        "registered_policy",
        "superseded_by",
        "status_id",
        "scope",
        "evidence_deps",
        "test_disposition",
        "scientific_conclusion",
        "portfolio_action",
    ])?;
    let fb_raw = ctx.req_non_empty_str("fallback_action")?;
    let fallback_action =
        FallbackAction::parse(&fb_raw).map_err(|e| ctx.err("fallback_action", e))?;
    let (test_disposition, scientific_conclusion, portfolio_action) = ctx.opt_inline_status()?;
    Ok(KillRecord {
        id: ctx.req_non_empty_str("id")?,
        family: ctx.req_non_empty_str("family")?,
        phase_or_date: ctx.req_non_empty_str("phase_or_date")?,
        trigger: ctx.req_non_empty_str("trigger")?,
        fallback: ctx.req_non_empty_str("fallback")?,
        fallback_action,
        reentry_criteria: ctx.opt_str("reentry_criteria")?,
        registered_policy: ctx.opt_str("registered_policy")?,
        superseded_by: ctx.opt_str("superseded_by")?,
        status_id: ctx.opt_str("status_id")?,
        scope: ctx.opt_scope()?,
        evidence_deps: ctx.opt_str_vec("evidence_deps")?,
        test_disposition,
        scientific_conclusion,
        portfolio_action,
    })
}

fn parse_open_item(ctx: &RecCtx<'_>) -> Result<OpenItemRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "owner",
        "deadline",
        "fail_closed_default",
        "resolution_path",
        "status_id",
    ])?;
    Ok(OpenItemRecord {
        id: ctx.req_non_empty_str("id")?,
        owner: ctx.req_non_empty_str("owner")?,
        deadline: ctx.req_non_empty_str("deadline")?,
        fail_closed_default: ctx.req_non_empty_str("fail_closed_default")?,
        resolution_path: ctx.req_non_empty_str("resolution_path")?,
        status_id: ctx.opt_str("status_id")?,
    })
}

fn parse_adr(ctx: &RecCtx<'_>) -> Result<AdrRecord, ParseError> {
    ctx.check_keys(&["id", "title", "decision", "source", "superseded_by"])?;
    Ok(AdrRecord {
        id: ctx.req_non_empty_str("id")?,
        title: ctx.req_non_empty_str("title")?,
        decision: ctx.req_non_empty_str("decision")?,
        source: ctx.req_non_empty_str("source")?,
        superseded_by: ctx.opt_str("superseded_by")?,
    })
}

fn parse_bead(ctx: &RecCtx<'_>) -> Result<BeadRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "title",
        "wp",
        "phase",
        "produces",
        "edges",
        "evidence_deps",
    ])?;
    let mut edges = Vec::new();
    if let Some(val) = ctx.table.get("edges") {
        let arr = val
            .as_array()
            .ok_or_else(|| ctx.err("edges", "expected array of `{ to, kind }` tables"))?;
        for (i, item) in arr.iter().enumerate() {
            let tbl = item.as_table().ok_or_else(|| {
                ctx.err("edges", format!("expected inline table at `edges[{i}]`"))
            })?;
            for k in tbl.keys() {
                if k != "to" && k != "kind" {
                    return Err(ctx.err(
                        "edges",
                        format!("unknown field `{k}` in `edges[{i}]` (allowed: `to`, `kind`)"),
                    ));
                }
            }
            let to = tbl
                .get("to")
                .and_then(TomlValue::as_str)
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| {
                    ctx.err(
                        "edges",
                        format!("`edges[{i}].to` must be a non-empty string"),
                    )
                })?;
            let kind_raw = tbl
                .get("kind")
                .and_then(TomlValue::as_str)
                .ok_or_else(|| ctx.err("edges", format!("`edges[{i}].kind` must be a string")))?;
            let kind = EdgeKind::parse(kind_raw).map_err(|e| ctx.err("edges", e))?;
            edges.push(BeadEdge {
                to: to.to_owned(),
                kind,
            });
        }
    }
    Ok(BeadRecord {
        id: ctx.req_non_empty_str("id")?,
        title: ctx.req_non_empty_str("title")?,
        wp: ctx.req_non_empty_str("wp")?,
        phase: ctx.req_non_empty_str("phase")?,
        produces: ctx.opt_str_vec("produces")?,
        edges,
        evidence_deps: ctx.opt_str_vec("evidence_deps")?,
    })
}

fn parse_branch_condition(ctx: &RecCtx<'_>) -> Result<BranchConditionRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "name",
        "requires_min_isas",
        "requires_workspace_non_empty",
        "requires_locked_immutable",
        "generates_lock_under_locked",
        "allows_empty_workspace_compile",
        "incompatible_with",
        "requires_branches",
        "activates_obligations",
        "defers_arms",
        "scope",
        "evidence_deps",
        "test_disposition",
        "scientific_conclusion",
        "portfolio_action",
    ])?;
    let (test_disposition, scientific_conclusion, portfolio_action) = ctx.opt_inline_status()?;
    Ok(BranchConditionRecord {
        id: ctx.req_non_empty_str("id")?,
        name: ctx.req_non_empty_str("name")?,
        requires_min_isas: ctx.req_u32("requires_min_isas")?,
        requires_workspace_non_empty: ctx.opt_bool("requires_workspace_non_empty", true)?,
        requires_locked_immutable: ctx.opt_bool("requires_locked_immutable", true)?,
        generates_lock_under_locked: ctx.opt_bool("generates_lock_under_locked", false)?,
        allows_empty_workspace_compile: ctx.opt_bool("allows_empty_workspace_compile", false)?,
        incompatible_with: ctx.opt_str_vec("incompatible_with")?,
        requires_branches: ctx.opt_str_vec("requires_branches")?,
        activates_obligations: ctx.opt_str_vec("activates_obligations")?,
        defers_arms: ctx.opt_str_vec("defers_arms")?,
        scope: ctx.opt_scope()?,
        evidence_deps: ctx.opt_str_vec("evidence_deps")?,
        test_disposition,
        scientific_conclusion,
        portfolio_action,
    })
}

fn parse_status_record(ctx: &RecCtx<'_>) -> Result<StatusRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "subject_id",
        "evidence",
        "scope",
        "test_disposition",
        "scientific_conclusion",
        "portfolio_action",
        "kill_kind",
        "conclusion_rule",
        "reopen_conditions",
    ])?;
    let scope_tbl = ctx.req_table("scope")?;
    let scope = parse_scope_table(ctx, scope_tbl)?;
    let disp_raw = ctx.req_non_empty_str("test_disposition")?;
    let test_disposition =
        TestDisposition::parse(&disp_raw).map_err(|e| ctx.err("test_disposition", e))?;
    let conc_raw = ctx.req_non_empty_str("scientific_conclusion")?;
    let scientific_conclusion =
        ScientificConclusion::parse(&conc_raw).map_err(|e| ctx.err("scientific_conclusion", e))?;
    let act_raw = ctx.req_non_empty_str("portfolio_action")?;
    let portfolio_action =
        PortfolioAction::parse(&act_raw).map_err(|e| ctx.err("portfolio_action", e))?;
    let kill_kind = match ctx.opt_str("kill_kind")? {
        None => None,
        Some(raw) => Some(KillRecordKind::parse(&raw).map_err(|e| ctx.err("kill_kind", e))?),
    };
    let rec = StatusRecord {
        id: ctx.req_non_empty_str("id")?,
        subject_id: ctx.req_non_empty_str("subject_id")?,
        evidence: ctx.req_str("evidence")?,
        scope,
        test_disposition,
        scientific_conclusion,
        portfolio_action,
        kill_kind,
        conclusion_rule: ctx.opt_str("conclusion_rule")?,
        reopen_conditions: ctx.opt_str("reopen_conditions")?,
    };
    validate_status_record_with_field(&rec).map_err(|(field, e)| ctx.err(field, e))?;
    Ok(rec)
}

fn parse_allowed_claim_effect(ctx: &RecCtx<'_>) -> Result<AllowedClaimEffectRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "label",
        "empirical",
        "requires_min_isas",
        "requires_gates",
    ])?;
    Ok(AllowedClaimEffectRecord {
        id: ctx.req_non_empty_str("id")?,
        label: ctx.req_non_empty_str("label")?,
        empirical: ctx.req_bool("empirical")?,
        requires_min_isas: ctx.req_u32("requires_min_isas")?,
        requires_gates: ctx.opt_str_vec("requires_gates")?,
    })
}

fn parse_required_evidence(ctx: &RecCtx<'_>) -> Result<RequiredEvidenceRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "subject_id",
        "artifact_kind",
        "producer_bead",
        "recorded",
    ])?;
    Ok(RequiredEvidenceRecord {
        id: ctx.req_non_empty_str("id")?,
        subject_id: ctx.req_non_empty_str("subject_id")?,
        artifact_kind: ctx.req_non_empty_str("artifact_kind")?,
        producer_bead: ctx.opt_str("producer_bead")?,
        recorded: ctx.req_bool("recorded")?,
    })
}

fn parse_version_range(ctx: &RecCtx<'_>) -> Result<VersionRangeRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "dependency",
        "scope",
        "min_inclusive",
        "max_inclusive",
        "max_exclusive",
        "source",
    ])?;
    let min_inclusive = ctx.req_non_empty_str("min_inclusive")?;
    parse_semver(&min_inclusive).map_err(|e| ctx.err("min_inclusive", e))?;
    let max_inclusive = ctx.opt_str("max_inclusive")?;
    if let Some(ref s) = max_inclusive {
        parse_semver(s).map_err(|e| ctx.err("max_inclusive", e))?;
    }
    let max_exclusive = ctx.opt_str("max_exclusive")?;
    if let Some(ref s) = max_exclusive {
        parse_semver(s).map_err(|e| ctx.err("max_exclusive", e))?;
    }
    if max_inclusive.is_some() && max_exclusive.is_some() {
        return Err(ctx.err(
            "max_exclusive",
            "cannot specify both `max_inclusive` and `max_exclusive`",
        ));
    }
    Ok(VersionRangeRecord {
        id: ctx.req_non_empty_str("id")?,
        dependency: ctx.req_non_empty_str("dependency")?,
        scope: ctx.req_non_empty_str("scope")?,
        min_inclusive,
        max_inclusive,
        max_exclusive,
        source: ctx.req_non_empty_str("source")?,
    })
}

fn parse_resource_unit(ctx: &RecCtx<'_>) -> Result<ResourceUnitRecord, ParseError> {
    ctx.check_keys(&["id", "resource", "unit", "limit", "source"])?;
    Ok(ResourceUnitRecord {
        id: ctx.req_non_empty_str("id")?,
        resource: ctx.req_non_empty_str("resource")?,
        unit: ctx.req_non_empty_str("unit")?,
        limit: ctx.opt_i64("limit")?,
        source: ctx.req_non_empty_str("source")?,
    })
}

fn parse_refusal_code(ctx: &RecCtx<'_>) -> Result<RefusalCodeRecord, ParseError> {
    ctx.check_keys(&["id", "area", "summary", "aliases", "deciding_measurement"])?;
    let id = ctx.req_non_empty_str("id")?;
    if !id.starts_with("FCHEM-") {
        return Err(ctx.err(
            "id",
            format!("refusal code `{id}` must start with `FCHEM-`"),
        ));
    }
    Ok(RefusalCodeRecord {
        id,
        area: ctx.req_non_empty_str("area")?,
        summary: ctx.req_non_empty_str("summary")?,
        aliases: ctx.opt_str_vec("aliases")?,
        deciding_measurement: ctx.req_non_empty_str("deciding_measurement")?,
    })
}

fn parse_fd_row(ctx: &RecCtx<'_>) -> Result<FdRowRecord, ParseError> {
    ctx.check_keys(&["id", "crate_name", "dependency", "surface", "disposition"])?;
    Ok(FdRowRecord {
        id: ctx.req_non_empty_str("id")?,
        crate_name: ctx.req_non_empty_str("crate_name")?,
        dependency: ctx.req_non_empty_str("dependency")?,
        surface: ctx.req_non_empty_str("surface")?,
        disposition: ctx.req_non_empty_str("disposition")?,
    })
}

fn parse_crate_row(ctx: &RecCtx<'_>) -> Result<CrateRowRecord, ParseError> {
    ctx.check_keys(&["id", "layer", "workspace", "phase", "charter"])?;
    Ok(CrateRowRecord {
        id: ctx.req_non_empty_str("id")?,
        layer: ctx.req_non_empty_str("layer")?,
        workspace: ctx.req_non_empty_str("workspace")?,
        phase: ctx.req_non_empty_str("phase")?,
        charter: ctx.req_non_empty_str("charter")?,
    })
}

fn parse_host_class(ctx: &RecCtx<'_>) -> Result<HostClassRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "isa",
        "os",
        "max_gib",
        "max_cores",
        "max_wall_s",
        "enforcement",
    ])?;
    let enf_raw = ctx.req_non_empty_str("enforcement")?;
    let enforcement = HostEnforcement::parse(&enf_raw).map_err(|e| ctx.err("enforcement", e))?;
    Ok(HostClassRecord {
        id: ctx.req_non_empty_str("id")?,
        isa: ctx.req_non_empty_str("isa")?,
        os: ctx.req_non_empty_str("os")?,
        max_gib: ctx.req_u32("max_gib")?,
        max_cores: ctx.req_u32("max_cores")?,
        max_wall_s: ctx.req_u32("max_wall_s")?,
        enforcement,
    })
}

fn parse_phase_table(ctx: &RecCtx<'_>) -> Result<PhaseTableRecord, ParseError> {
    ctx.check_keys(&[
        "id",
        "months",
        "exit_gate",
        "tooling_exit",
        "acceptance_gates",
        "summary_obligations",
        "phase_obligations",
    ])?;
    let mut summary_obligations = Vec::new();
    if let Some(val) = ctx.table.get("summary_obligations") {
        let arr = val.as_array().ok_or_else(|| {
            ctx.err(
                "summary_obligations",
                "expected array of `{ gate_id, rows }` tables",
            )
        })?;
        for (i, item) in arr.iter().enumerate() {
            let tbl = item.as_table().ok_or_else(|| {
                ctx.err(
                    "summary_obligations",
                    format!("expected inline table at `summary_obligations[{i}]`"),
                )
            })?;
            for k in tbl.keys() {
                if k != "gate_id" && k != "rows" {
                    return Err(ctx.err(
                        "summary_obligations",
                        format!("unknown field `{k}` in `summary_obligations[{i}]`"),
                    ));
                }
            }
            let gate_id = tbl
                .get("gate_id")
                .and_then(TomlValue::as_str)
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| {
                    ctx.err(
                        "summary_obligations",
                        format!("`summary_obligations[{i}].gate_id` must be a non-empty string"),
                    )
                })?;
            let rows_arr = tbl
                .get("rows")
                .and_then(TomlValue::as_array)
                .ok_or_else(|| {
                    ctx.err(
                        "summary_obligations",
                        format!("`summary_obligations[{i}].rows` must be an array of strings"),
                    )
                })?;
            let mut rows = Vec::with_capacity(rows_arr.len());
            for (j, r) in rows_arr.iter().enumerate() {
                let s = r.as_str().ok_or_else(|| {
                    ctx.err(
                        "summary_obligations",
                        format!("`summary_obligations[{i}].rows[{j}]` must be a string"),
                    )
                })?;
                rows.push(s.to_owned());
            }
            summary_obligations.push(SummaryObligation {
                gate_id: gate_id.to_owned(),
                rows,
            });
        }
    }
    Ok(PhaseTableRecord {
        id: ctx.req_non_empty_str("id")?,
        months: ctx.req_non_empty_str("months")?,
        exit_gate: ctx.req_non_empty_str("exit_gate")?,
        tooling_exit: ctx.req_bool("tooling_exit")?,
        acceptance_gates: ctx.opt_str_vec("acceptance_gates")?,
        summary_obligations,
        phase_obligations: ctx.opt_str_vec("phase_obligations")?,
    })
}

fn parse_work_package(ctx: &RecCtx<'_>) -> Result<WorkPackageRecord, ParseError> {
    ctx.check_keys(&["id", "title", "phase", "owner"])?;
    Ok(WorkPackageRecord {
        id: ctx.req_non_empty_str("id")?,
        title: ctx.req_non_empty_str("title")?,
        phase: ctx.req_non_empty_str("phase")?,
        owner: ctx.req_non_empty_str("owner")?,
    })
}

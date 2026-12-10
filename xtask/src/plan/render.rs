//! Deterministic `xtask plan render` and `xtask plan check --rendered` (BD-600.08, BD-600.09;
//! §56.7 item 6; ADR-117; R3X review, AR22).
//!
//! Produces two deterministic outputs from a [`PlanSpec`]:
//! 1. Canonical per-kind TOML spec files (`render_canonical_spec`) satisfying `parse ∘ render == id`.
//! 2. All 14 §56.7 item 6 repeated registers (`render_registers`), including derived counts,
//!    §50.0 `PASS`/`PENDING` from rule-7 values, §55.1 derived `Draws on`, §56.1 graph facts,
//!    tombstone-preserving §51 kill rows, import TSV, branch manifests, and Appendix K.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

use crate::journey::b3;
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::plan::check::gate_rendered_50_0_status;
use crate::plan::spec::{EdgeKind, PlanSpec};
use crate::registry_toml::{TomlValue, format_toml_string as tstr, parse_toml};

/// Complete deterministic rendered bundle of all 14 §56.7 item 6 registers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedBundle {
    pub spec_blake3: String,
    pub bundle_blake3: String,
    pub files: BTreeMap<String, String>,
}

/// First mismatch between an in-memory fresh render and a committed generated register (`BD-600.09`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedDiff {
    pub register: String,
    pub first_diff_line: usize,
    pub expected_blake3: String,
    pub actual_blake3: String,
    pub detail: String,
}

impl RenderedDiff {
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"register\":{},\"first_diff_line\":{},\"expected_blake3\":{},\"actual_blake3\":{},\"detail\":{}}}",
            jstr(&self.register),
            self.first_diff_line,
            jstr(&self.expected_blake3),
            jstr(&self.actual_blake3),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for RenderedDiff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FAIL [rendered-drift] `{}` line {}: {}",
            self.register, self.first_diff_line, self.detail
        )
    }
}

fn fmt_scope(sc: &crate::plan::status::StatusScope) -> String {
    format!(
        "{{ hypothesis = {}, operation = {}, material_family = {}, observable = {}, domain = {}, intended_use = {} }}",
        tstr(&sc.hypothesis),
        tstr(&sc.operation),
        tstr(&sc.material_family),
        tstr(&sc.observable),
        tstr(&sc.domain),
        tstr(&sc.intended_use)
    )
}

fn fmt_str_array(items: &[String]) -> String {
    let parts: Vec<String> = items.iter().map(|s| tstr(s)).collect();
    format!("[{}]", parts.join(", "))
}

fn md_cell(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '|' => out.push_str("\\|"),
            '`' => out.push_str("\\`"),
            '\n' => out.push_str("<br>"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Render a [`PlanSpec`] into canonical per-kind TOML files satisfying exact `parse ∘ render == id`.
#[must_use]
pub fn render_canonical_spec(spec: &PlanSpec) -> BTreeMap<String, String> {
    let mut canon = spec.clone();
    canon.canonicalize();
    let mut out = BTreeMap::new();

    // 1. operations.toml
    let mut s = String::from("# plan/spec/operations.toml\n");
    for r in &canon.operations {
        let _ = writeln!(s, "\n[[operation]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "name = {}", tstr(&r.name));
        let _ = writeln!(s, "crate_name = {}", tstr(&r.crate_name));
        let _ = writeln!(s, "determinism_class = {}", tstr(&r.determinism_class));
        if !r.required_evidence.is_empty() {
            let _ = writeln!(
                s,
                "required_evidence = {}",
                fmt_str_array(&r.required_evidence)
            );
        }
        if !r.allowed_claim_effects.is_empty() {
            let _ = writeln!(
                s,
                "allowed_claim_effects = {}",
                fmt_str_array(&r.allowed_claim_effects)
            );
        }
    }
    out.insert("operations.toml".to_owned(), s);

    // 2. gates.toml
    let mut s = String::from("# plan/spec/gates.toml\n");
    for r in &canon.gates {
        let _ = writeln!(s, "\n[[gate]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "family = {}", tstr(&r.family));
        let _ = writeln!(s, "section = {}", tstr(&r.section));
        let _ = writeln!(s, "phase = {}", tstr(&r.phase));
        let _ = writeln!(s, "owner_crate = {}", tstr(&r.owner_crate));
        let _ = writeln!(
            s,
            "failing_implementation = {}",
            tstr(&r.failing_implementation)
        );
        let _ = writeln!(s, "acceptance_region = {}", tstr(&r.acceptance_region));
        if let Some(ref b) = r.baseline_acceptance_region {
            let _ = writeln!(s, "baseline_acceptance_region = {}", tstr(b));
        }
        if !r.requalification_history.is_empty() {
            let _ = writeln!(
                s,
                "requalification_history = {}",
                fmt_str_array(&r.requalification_history)
            );
        }
        if !r.engineering_completion.is_empty() {
            let _ = writeln!(
                s,
                "engineering_completion = {}",
                fmt_str_array(&r.engineering_completion)
            );
        }
        if !r.empirical_test.is_empty() {
            let _ = writeln!(s, "empirical_test = {}", fmt_str_array(&r.empirical_test));
        }
        if !r.research_targets.is_empty() {
            let _ = writeln!(
                s,
                "research_targets = {}",
                fmt_str_array(&r.research_targets)
            );
        }
        if !r.allowed_claim_effects.is_empty() {
            let _ = writeln!(
                s,
                "allowed_claim_effects = {}",
                fmt_str_array(&r.allowed_claim_effects)
            );
        }
        if !r.engineering_claim_effects.is_empty() {
            let _ = writeln!(
                s,
                "engineering_claim_effects = {}",
                fmt_str_array(&r.engineering_claim_effects)
            );
        }
        let _ = writeln!(s, "fallback = {}", tstr(&r.fallback));
        if !r.required_arms.is_empty() {
            let _ = writeln!(s, "required_arms = {}", fmt_str_array(&r.required_arms));
        }
        if !r.cross_isa_arms.is_empty() {
            let _ = writeln!(s, "cross_isa_arms = {}", fmt_str_array(&r.cross_isa_arms));
        }
        if let Some(ref sid) = r.status_id {
            let _ = writeln!(s, "status_id = {}", tstr(sid));
        }
        if let Some(ref v) = r.deferred_owner {
            let _ = writeln!(s, "deferred_owner = {}", tstr(v));
        }
        if let Some(ref v) = r.deferred_date {
            let _ = writeln!(s, "deferred_date = {}", tstr(v));
        }
        if let Some(ref v) = r.deferred_acquisition {
            let _ = writeln!(s, "deferred_acquisition = {}", tstr(v));
        }
        if !r.honest_arm_live {
            let _ = writeln!(s, "honest_arm_live = false");
        }
        if let Some(ref v) = r.claimed_outcome_override {
            let _ = writeln!(s, "claimed_outcome_override = {}", tstr(v));
        }
        if let Some(ref sc) = r.scope {
            let _ = writeln!(s, "scope = {}", fmt_scope(sc));
        }
        if !r.evidence_deps.is_empty() {
            let _ = writeln!(s, "evidence_deps = {}", fmt_str_array(&r.evidence_deps));
        }
        if let Some(d) = r.test_disposition {
            let _ = writeln!(s, "test_disposition = {}", tstr(d.as_str()));
        }
        if let Some(c) = r.scientific_conclusion {
            let _ = writeln!(s, "scientific_conclusion = {}", tstr(c.as_str()));
        }
        if let Some(a) = r.portfolio_action {
            let _ = writeln!(s, "portfolio_action = {}", tstr(a.as_str()));
        }
    }
    out.insert("gates.toml".to_owned(), s);

    // 3. kills.toml
    let mut s = String::from("# plan/spec/kills.toml\n");
    for r in &canon.kills {
        let _ = writeln!(s, "\n[[kill]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "family = {}", tstr(&r.family));
        let _ = writeln!(s, "phase_or_date = {}", tstr(&r.phase_or_date));
        let _ = writeln!(s, "trigger = {}", tstr(&r.trigger));
        let _ = writeln!(s, "fallback = {}", tstr(&r.fallback));
        let _ = writeln!(s, "fallback_action = {}", tstr(r.fallback_action.as_str()));
        if let Some(ref v) = r.reentry_criteria {
            let _ = writeln!(s, "reentry_criteria = {}", tstr(v));
        }
        if let Some(ref v) = r.registered_policy {
            let _ = writeln!(s, "registered_policy = {}", tstr(v));
        }
        if let Some(ref v) = r.superseded_by {
            let _ = writeln!(s, "superseded_by = {}", tstr(v));
        }
        if let Some(ref v) = r.status_id {
            let _ = writeln!(s, "status_id = {}", tstr(v));
        }
        if let Some(ref sc) = r.scope {
            let _ = writeln!(s, "scope = {}", fmt_scope(sc));
        }
        if !r.evidence_deps.is_empty() {
            let _ = writeln!(s, "evidence_deps = {}", fmt_str_array(&r.evidence_deps));
        }
        if let Some(d) = r.test_disposition {
            let _ = writeln!(s, "test_disposition = {}", tstr(d.as_str()));
        }
        if let Some(c) = r.scientific_conclusion {
            let _ = writeln!(s, "scientific_conclusion = {}", tstr(c.as_str()));
        }
        if let Some(a) = r.portfolio_action {
            let _ = writeln!(s, "portfolio_action = {}", tstr(a.as_str()));
        }
    }
    out.insert("kills.toml".to_owned(), s);

    // 4. open_items.toml
    let mut s = String::from("# plan/spec/open_items.toml\n");
    for r in &canon.open_items {
        let _ = writeln!(s, "\n[[open_item]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "owner = {}", tstr(&r.owner));
        let _ = writeln!(s, "deadline = {}", tstr(&r.deadline));
        let _ = writeln!(s, "fail_closed_default = {}", tstr(&r.fail_closed_default));
        let _ = writeln!(s, "resolution_path = {}", tstr(&r.resolution_path));
        if let Some(ref v) = r.status_id {
            let _ = writeln!(s, "status_id = {}", tstr(v));
        }
    }
    out.insert("open_items.toml".to_owned(), s);

    // 5. adrs.toml
    let mut s = String::from("# plan/spec/adrs.toml\n");
    for r in &canon.adrs {
        let _ = writeln!(s, "\n[[adr]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "title = {}", tstr(&r.title));
        let _ = writeln!(s, "decision = {}", tstr(&r.decision));
        let _ = writeln!(s, "source = {}", tstr(&r.source));
        if let Some(ref v) = r.superseded_by {
            let _ = writeln!(s, "superseded_by = {}", tstr(v));
        }
    }
    out.insert("adrs.toml".to_owned(), s);

    // 6. beads.toml
    let mut s = String::from("# plan/spec/beads.toml\n");
    for r in &canon.beads {
        let _ = writeln!(s, "\n[[bead]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "title = {}", tstr(&r.title));
        let _ = writeln!(s, "wp = {}", tstr(&r.wp));
        let _ = writeln!(s, "phase = {}", tstr(&r.phase));
        if !r.produces.is_empty() {
            let _ = writeln!(s, "produces = {}", fmt_str_array(&r.produces));
        }
        if !r.edges.is_empty() {
            let edges: Vec<String> = r
                .edges
                .iter()
                .map(|e| {
                    format!(
                        "{{ to = {}, kind = {} }}",
                        tstr(&e.to),
                        tstr(e.kind.as_str())
                    )
                })
                .collect();
            let _ = writeln!(s, "edges = [{}]", edges.join(", "));
        }
        if !r.evidence_deps.is_empty() {
            let _ = writeln!(s, "evidence_deps = {}", fmt_str_array(&r.evidence_deps));
        }
    }
    out.insert("beads.toml".to_owned(), s);

    // 7. branch_conditions.toml
    let mut s = String::from("# plan/spec/branch_conditions.toml\n");
    for r in &canon.branch_conditions {
        let _ = writeln!(s, "\n[[branch_condition]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "name = {}", tstr(&r.name));
        let _ = writeln!(s, "requires_min_isas = {}", r.requires_min_isas);
        if !r.requires_workspace_non_empty {
            let _ = writeln!(s, "requires_workspace_non_empty = false");
        }
        if !r.requires_locked_immutable {
            let _ = writeln!(s, "requires_locked_immutable = false");
        }
        if r.generates_lock_under_locked {
            let _ = writeln!(s, "generates_lock_under_locked = true");
        }
        if r.allows_empty_workspace_compile {
            let _ = writeln!(s, "allows_empty_workspace_compile = true");
        }
        if !r.incompatible_with.is_empty() {
            let _ = writeln!(
                s,
                "incompatible_with = {}",
                fmt_str_array(&r.incompatible_with)
            );
        }
        if !r.requires_branches.is_empty() {
            let _ = writeln!(
                s,
                "requires_branches = {}",
                fmt_str_array(&r.requires_branches)
            );
        }
        if !r.activates_obligations.is_empty() {
            let _ = writeln!(
                s,
                "activates_obligations = {}",
                fmt_str_array(&r.activates_obligations)
            );
        }
        if !r.defers_arms.is_empty() {
            let _ = writeln!(s, "defers_arms = {}", fmt_str_array(&r.defers_arms));
        }
        if let Some(ref sc) = r.scope {
            let _ = writeln!(s, "scope = {}", fmt_scope(sc));
        }
        if !r.evidence_deps.is_empty() {
            let _ = writeln!(s, "evidence_deps = {}", fmt_str_array(&r.evidence_deps));
        }
        if let Some(d) = r.test_disposition {
            let _ = writeln!(s, "test_disposition = {}", tstr(d.as_str()));
        }
        if let Some(c) = r.scientific_conclusion {
            let _ = writeln!(s, "scientific_conclusion = {}", tstr(c.as_str()));
        }
        if let Some(a) = r.portfolio_action {
            let _ = writeln!(s, "portfolio_action = {}", tstr(a.as_str()));
        }
    }
    out.insert("branch_conditions.toml".to_owned(), s);

    // 8. status_records.toml
    let mut s = String::from("# plan/spec/status_records.toml\n");
    for r in &canon.status_records {
        let _ = writeln!(s, "\n[[status_record]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "subject_id = {}", tstr(&r.subject_id));
        let _ = writeln!(s, "evidence = {}", tstr(&r.evidence));
        let _ = writeln!(s, "scope = {}", fmt_scope(&r.scope));
        let _ = writeln!(
            s,
            "test_disposition = {}",
            tstr(r.test_disposition.as_str())
        );
        let _ = writeln!(
            s,
            "scientific_conclusion = {}",
            tstr(r.scientific_conclusion.as_str())
        );
        let _ = writeln!(
            s,
            "portfolio_action = {}",
            tstr(r.portfolio_action.as_str())
        );
        if let Some(kk) = r.kill_kind {
            let _ = writeln!(s, "kill_kind = {}", tstr(kk.as_str()));
        }
        if let Some(ref v) = r.conclusion_rule {
            let _ = writeln!(s, "conclusion_rule = {}", tstr(v));
        }
        if let Some(ref v) = r.reopen_conditions {
            let _ = writeln!(s, "reopen_conditions = {}", tstr(v));
        }
    }
    out.insert("status_records.toml".to_owned(), s);

    // 9. allowed_claim_effects.toml
    let mut s = String::from("# plan/spec/allowed_claim_effects.toml\n");
    for r in &canon.allowed_claim_effects {
        let _ = writeln!(s, "\n[[allowed_claim_effect]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "label = {}", tstr(&r.label));
        let _ = writeln!(s, "empirical = {}", r.empirical);
        let _ = writeln!(s, "requires_min_isas = {}", r.requires_min_isas);
        if !r.requires_gates.is_empty() {
            let _ = writeln!(s, "requires_gates = {}", fmt_str_array(&r.requires_gates));
        }
    }
    out.insert("allowed_claim_effects.toml".to_owned(), s);

    // 10. required_evidence.toml
    let mut s = String::from("# plan/spec/required_evidence.toml\n");
    for r in &canon.required_evidence {
        let _ = writeln!(s, "\n[[required_evidence]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "subject_id = {}", tstr(&r.subject_id));
        let _ = writeln!(s, "artifact_kind = {}", tstr(&r.artifact_kind));
        if let Some(ref v) = r.producer_bead {
            let _ = writeln!(s, "producer_bead = {}", tstr(v));
        }
        let _ = writeln!(s, "recorded = {}", r.recorded);
    }
    out.insert("required_evidence.toml".to_owned(), s);

    // 11. version_ranges.toml
    let mut s = String::from("# plan/spec/version_ranges.toml\n");
    for r in &canon.version_ranges {
        let _ = writeln!(s, "\n[[version_range]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "dependency = {}", tstr(&r.dependency));
        let _ = writeln!(s, "scope = {}", tstr(&r.scope));
        let _ = writeln!(s, "min_inclusive = {}", tstr(&r.min_inclusive));
        if let Some(ref v) = r.max_inclusive {
            let _ = writeln!(s, "max_inclusive = {}", tstr(v));
        }
        if let Some(ref v) = r.max_exclusive {
            let _ = writeln!(s, "max_exclusive = {}", tstr(v));
        }
        let _ = writeln!(s, "source = {}", tstr(&r.source));
    }
    out.insert("version_ranges.toml".to_owned(), s);

    // 12. resource_units.toml
    let mut s = String::from("# plan/spec/resource_units.toml\n");
    for r in &canon.resource_units {
        let _ = writeln!(s, "\n[[resource_unit]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "resource = {}", tstr(&r.resource));
        let _ = writeln!(s, "unit = {}", tstr(&r.unit));
        if let Some(lim) = r.limit {
            let _ = writeln!(s, "limit = {lim}");
        }
        let _ = writeln!(s, "source = {}", tstr(&r.source));
    }
    out.insert("resource_units.toml".to_owned(), s);

    // 13. refusal_codes.toml
    let mut s = String::from("# plan/spec/refusal_codes.toml\n");
    for r in &canon.refusal_codes {
        let _ = writeln!(s, "\n[[refusal_code]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "area = {}", tstr(&r.area));
        let _ = writeln!(s, "summary = {}", tstr(&r.summary));
        if !r.aliases.is_empty() {
            let _ = writeln!(s, "aliases = {}", fmt_str_array(&r.aliases));
        }
        let _ = writeln!(
            s,
            "deciding_measurement = {}",
            tstr(&r.deciding_measurement)
        );
    }
    out.insert("refusal_codes.toml".to_owned(), s);

    // 14. fd_rows.toml
    let mut s = String::from("# plan/spec/fd_rows.toml\n");
    for r in &canon.fd_rows {
        let _ = writeln!(s, "\n[[fd_row]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "crate_name = {}", tstr(&r.crate_name));
        let _ = writeln!(s, "dependency = {}", tstr(&r.dependency));
        let _ = writeln!(s, "surface = {}", tstr(&r.surface));
        let _ = writeln!(s, "disposition = {}", tstr(&r.disposition));
    }
    out.insert("fd_rows.toml".to_owned(), s);

    // 15. crate_rows.toml
    let mut s = String::from("# plan/spec/crate_rows.toml\n");
    for r in &canon.crate_rows {
        let _ = writeln!(s, "\n[[crate_row]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "layer = {}", tstr(&r.layer));
        let _ = writeln!(s, "workspace = {}", tstr(&r.workspace));
        let _ = writeln!(s, "phase = {}", tstr(&r.phase));
        let _ = writeln!(s, "charter = {}", tstr(&r.charter));
    }
    out.insert("crate_rows.toml".to_owned(), s);

    // 16. host_classes.toml
    let mut s = String::from("# plan/spec/host_classes.toml\n");
    for r in &canon.host_classes {
        let _ = writeln!(s, "\n[[host_class]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "isa = {}", tstr(&r.isa));
        let _ = writeln!(s, "os = {}", tstr(&r.os));
        let _ = writeln!(s, "max_gib = {}", r.max_gib);
        let _ = writeln!(s, "max_cores = {}", r.max_cores);
        let _ = writeln!(s, "max_wall_s = {}", r.max_wall_s);
        let _ = writeln!(s, "enforcement = {}", tstr(r.enforcement.as_str()));
    }
    out.insert("host_classes.toml".to_owned(), s);

    // 17. phase_tables.toml
    let mut s = String::from("# plan/spec/phase_tables.toml\n");
    for r in &canon.phase_tables {
        let _ = writeln!(s, "\n[[phase_table]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "months = {}", tstr(&r.months));
        let _ = writeln!(s, "exit_gate = {}", tstr(&r.exit_gate));
        let _ = writeln!(s, "tooling_exit = {}", r.tooling_exit);
        if !r.acceptance_gates.is_empty() {
            let _ = writeln!(
                s,
                "acceptance_gates = {}",
                fmt_str_array(&r.acceptance_gates)
            );
        }
        if !r.summary_obligations.is_empty() {
            let items: Vec<String> = r
                .summary_obligations
                .iter()
                .map(|so| {
                    format!(
                        "{{ gate_id = {}, rows = {} }}",
                        tstr(&so.gate_id),
                        fmt_str_array(&so.rows)
                    )
                })
                .collect();
            let _ = writeln!(s, "summary_obligations = [{}]", items.join(", "));
        }
        if !r.phase_obligations.is_empty() {
            let _ = writeln!(
                s,
                "phase_obligations = {}",
                fmt_str_array(&r.phase_obligations)
            );
        }
    }
    out.insert("phase_tables.toml".to_owned(), s);

    // 18. work_packages.toml
    let mut s = String::from("# plan/spec/work_packages.toml\n");
    for r in &canon.work_packages {
        let _ = writeln!(s, "\n[[work_package]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "title = {}", tstr(&r.title));
        let _ = writeln!(s, "phase = {}", tstr(&r.phase));
        let _ = writeln!(s, "owner = {}", tstr(&r.owner));
    }
    out.insert("work_packages.toml".to_owned(), s);

    out
}

fn hash_file_map(files: &BTreeMap<String, String>) -> String {
    let mut buf = Vec::new();
    for (k, v) in files {
        buf.extend_from_slice(k.as_bytes());
        buf.push(0);
        buf.extend_from_slice(v.as_bytes());
        buf.push(0xFF);
    }
    b3::digest(&buf)
}

/// Deterministically render all 14 §56.7 item 6 repeated registers from `spec` (BD-600.08).
#[must_use]
pub fn render_registers(spec: &PlanSpec) -> RenderedBundle {
    let mut canon = spec.clone();
    canon.canonicalize();
    let spec_files = render_canonical_spec(&canon);
    let spec_blake3 = hash_file_map(&spec_files);
    let marker = format!(
        "<!-- generated by xtask plan render; spec_blake3={spec_blake3}; do not hand-edit -->"
    );

    let mut files = BTreeMap::new();

    // 1. §29.6 Refusal catalogue
    let mut s = format!(
        "{marker}\n# §29.6 Refusal Catalogue (count: {})\n\n",
        canon.refusal_codes.len()
    );
    s.push_str(
        "| Code | Area | Aliases | Summary | Deciding measurement |\n|---|---|---|---|---|\n",
    );
    for r in &canon.refusal_codes {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&r.id),
            md_cell(&r.area),
            md_cell(&r.aliases.join(", ")),
            md_cell(&r.summary),
            md_cell(&r.deciding_measurement)
        );
    }
    files.insert("sec29_6_refusal_catalogue.md".to_owned(), s);

    // 2. §41.4 FD ledger
    let mut s = format!(
        "{marker}\n# §41.4 FD Ledger (count: {})\n\n",
        canon.fd_rows.len()
    );
    s.push_str("| ID | Crate | Dependency | Surface | Disposition |\n|---|---|---|---|---|\n");
    for r in &canon.fd_rows {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&r.id),
            md_cell(&r.crate_name),
            md_cell(&r.dependency),
            md_cell(&r.surface),
            md_cell(&r.disposition)
        );
    }
    files.insert("sec41_4_fd_ledger.md".to_owned(), s);

    // 3. §44.1–§44.3 & §54.11 Crates
    let mut s = format!(
        "{marker}\n# §44 / §54.11 Crate Schedule (count: {})\n\n",
        canon.crate_rows.len()
    );
    s.push_str("| Crate | Layer | Workspace | Phase | Charter |\n|---|---|---|---|---|\n");
    for r in &canon.crate_rows {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&r.id),
            md_cell(&r.layer),
            md_cell(&r.workspace),
            md_cell(&r.phase),
            md_cell(&r.charter)
        );
    }
    files.insert("sec44_crates.md".to_owned(), s);

    // 4. §46.6 Host classes (`registries/host-classes.toml`)
    let mut s = format!(
        "# generated by xtask plan render; spec_blake3={spec_blake3}; host_class_count={}\n",
        canon.host_classes.len()
    );
    for r in &canon.host_classes {
        let _ = writeln!(s, "\n[[host_class]]");
        let _ = writeln!(s, "id = {}", tstr(&r.id));
        let _ = writeln!(s, "isa = {}", tstr(&r.isa));
        let _ = writeln!(s, "os = {}", tstr(&r.os));
        let _ = writeln!(s, "max_gib = {}", r.max_gib);
        let _ = writeln!(s, "max_cores = {}", r.max_cores);
        let _ = writeln!(s, "max_wall_s = {}", r.max_wall_s);
        let _ = writeln!(s, "enforcement = {}", tstr(r.enforcement.as_str()));
    }
    files.insert("sec46_6_host_classes.toml".to_owned(), s);

    // 5. §48 CG rows (counted in §48.14 and §50.3)
    let cg_gates: Vec<_> = canon
        .gates
        .iter()
        .filter(|g| g.id.starts_with("G-VV-CG") || g.section.starts_with("§48"))
        .collect();
    let mut s = format!("{marker}\n# §48 CG Rows (count: {})\n\n", cg_gates.len());
    s.push_str(
        "| Gate | Phase | Owner | Status (§50.0) | Acceptance region |\n|---|---|---|---|---|\n",
    );
    for g in &cg_gates {
        let st = gate_rendered_50_0_status(&canon, g);
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&g.id),
            md_cell(&g.phase),
            md_cell(&g.owner_crate),
            st,
            md_cell(&g.acceptance_region)
        );
    }
    files.insert("sec48_cg_rows.md".to_owned(), s);

    // 6. §50 Gate register (all gates + §50.0 PASS/PENDING derived from rule-7 values)
    let mut s = format!(
        "{marker}\n# §50 Gate Register (total: {}, cg_rows: {})\n\n",
        canon.gates.len(),
        cg_gates.len()
    );
    s.push_str("| Gate | Family | Section | Phase | Owner | Engineering completion | Empirical test | Allowed claim effects | Fallback | Status (§50.0) |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for g in &canon.gates {
        let st = gate_rendered_50_0_status(&canon, g);
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            md_cell(&g.id),
            md_cell(&g.family),
            md_cell(&g.section),
            md_cell(&g.phase),
            md_cell(&g.owner_crate),
            md_cell(&g.engineering_completion.join("; ")),
            md_cell(&g.empirical_test.join("; ")),
            md_cell(&g.allowed_claim_effects.join("; ")),
            md_cell(&g.fallback),
            st
        );
    }
    files.insert("sec50_gate_register.md".to_owned(), s);

    // 7. §51 Kill register (tombstones preserved with `superseded_by`)
    let active_kills = canon
        .kills
        .iter()
        .filter(|k| k.superseded_by.is_none())
        .count();
    let tombstones = canon.kills.len() - active_kills;
    let mut s = format!(
        "{marker}\n# §51 Kill Register (total: {}, active: {}, superseded: {})\n\n",
        canon.kills.len(),
        active_kills,
        tombstones
    );
    s.push_str("| Kill | Family | Phase/Date | Trigger | Fallback | Fallback action | Superseded by |\n|---|---|---|---|---|---|---|\n");
    for k in &canon.kills {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} | {} |",
            md_cell(&k.id),
            md_cell(&k.family),
            md_cell(&k.phase_or_date),
            md_cell(&k.trigger),
            md_cell(&k.fallback),
            k.fallback_action.as_str(),
            md_cell(k.superseded_by.as_deref().unwrap_or("—"))
        );
    }
    files.insert("sec51_kill_register.md".to_owned(), s);

    // 8. §53 OPEN register
    let mut s = format!(
        "{marker}\n# §53 OPEN Register (count: {})\n\n",
        canon.open_items.len()
    );
    s.push_str("| ID | Owner | Deadline | Fail-closed default | Resolution path |\n|---|---|---|---|---|\n");
    for o in &canon.open_items {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&o.id),
            md_cell(&o.owner),
            md_cell(&o.deadline),
            md_cell(&o.fail_closed_default),
            md_cell(&o.resolution_path)
        );
    }
    files.insert("sec53_open_register.md".to_owned(), s);

    // 9. §54 Phase tables (regenerated cleanly from defining gate `engineering_completion` rows!)
    let gate_map: BTreeMap<&str, _> = canon.gates.iter().map(|g| (g.id.as_str(), g)).collect();
    let mut s = format!(
        "{marker}\n# §54 Phase Acceptance & Summary Tables (count: {})\n\n",
        canon.phase_tables.len()
    );
    s.push_str("| Phase | Months | Exit gate | Tooling exit | §50 gates due | Exit rows (from defining gate) |\n|---|---|---|---|---|---|\n");
    for p in &canon.phase_tables {
        let due_gates: Vec<&str> = canon
            .gates
            .iter()
            .filter(|g| g.phase == p.id)
            .map(|g| g.id.as_str())
            .collect();
        let exit_rows = gate_map
            .get(p.exit_gate.as_str())
            .map(|g| g.engineering_completion.join("; "))
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} |",
            md_cell(&p.id),
            md_cell(&p.months),
            md_cell(&p.exit_gate),
            p.tooling_exit,
            md_cell(&due_gates.join(", ")),
            md_cell(&exit_rows)
        );
    }
    files.insert("sec54_phase_tables.md".to_owned(), s);

    // 10. §55.1 Work packages (`Draws on` derived purely from §56 bead edges, ignoring edges
    // through the five §55.0 rule 3 phase-control records!).
    const PHASE_CONTROL_RECORDS: &[&str] = &["BD-016", "BD-075", "BD-142", "BD-143", "BD-180"];
    let bead_wp: BTreeMap<&str, &str> = canon
        .beads
        .iter()
        .map(|b| (b.id.as_str(), b.wp.as_str()))
        .collect();
    let mut wp_draws: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for b in &canon.beads {
        if PHASE_CONTROL_RECORDS.contains(&b.id.as_str()) {
            continue;
        }
        for e in &b.edges {
            if PHASE_CONTROL_RECORDS.contains(&e.to.as_str()) {
                continue;
            }
            if let Some(&target_wp) = bead_wp.get(e.to.as_str())
                && target_wp != b.wp.as_str()
            {
                wp_draws.entry(b.wp.as_str()).or_default().insert(target_wp);
            }
        }
    }
    let mut s = format!(
        "{marker}\n# §55.1 Work Packages (count: {})\n\n",
        canon.work_packages.len()
    );
    s.push_str("| WP | Title | Phase | Owner | Draws on (derived) |\n|---|---|---|---|---|\n");
    for wp in &canon.work_packages {
        let draws: Vec<&str> = wp_draws
            .get(wp.id.as_str())
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            md_cell(&wp.id),
            md_cell(&wp.title),
            md_cell(&wp.phase),
            md_cell(&wp.owner),
            md_cell(&draws.join(", "))
        );
    }
    files.insert("sec55_1_work_packages.md".to_owned(), s);

    // 11. §56 Beads & §56.1 graph facts
    let (mut sci, mut pol, mut res) = (0usize, 0usize, 0usize);
    for b in &canon.beads {
        for e in &b.edges {
            match e.kind {
                EdgeKind::Science => sci += 1,
                EdgeKind::Policy => pol += 1,
                EdgeKind::Resource => res += 1,
            }
        }
    }
    let mut s = format!(
        "{marker}\n# §56 Beads & §56.1 Graph Facts (beads: {}, edges: {}, science: {sci}, policy: {pol}, resource: {res})\n\n",
        canon.beads.len(),
        sci + pol + res
    );
    s.push_str("| Bead | Title | WP | Phase | Produces | Edges |\n|---|---|---|---|---|---|\n");
    for b in &canon.beads {
        let edges: Vec<String> = b
            .edges
            .iter()
            .map(|e| format!("{}:{}", e.to, e.kind.as_str()))
            .collect();
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} | {} |",
            md_cell(&b.id),
            md_cell(&b.title),
            md_cell(&b.wp),
            md_cell(&b.phase),
            md_cell(&b.produces.join(", ")),
            md_cell(&edges.join(", "))
        );
    }
    files.insert("sec56_beads.md".to_owned(), s);

    // 12. Deterministic bead import TSV
    let mut s = format!(
        "# spec_blake3={spec_blake3} count={}\nbead_id\ttitle\twp\tphase\tedges\n",
        canon.beads.len()
    );
    for b in &canon.beads {
        let edges: Vec<String> = b
            .edges
            .iter()
            .map(|e| format!("{}:{}", e.to, e.kind.as_str()))
            .collect();
        let edges_col = if edges.is_empty() {
            "-".to_owned()
        } else {
            edges.join(",")
        };
        let clean_title = b.title.replace(['\t', '\n', '\r'], " ");
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}",
            b.id, clean_title, b.wp, b.phase, edges_col
        );
    }
    files.insert("import_beads.tsv".to_owned(), s);

    // 13. Branch manifests TOML
    let mut s = format!(
        "# generated by xtask plan render; spec_blake3={spec_blake3}; branch_count={}\n",
        canon.branch_conditions.len()
    );
    for br in &canon.branch_conditions {
        let _ = writeln!(s, "\n[[branch_manifest]]");
        let _ = writeln!(s, "id = {}", tstr(&br.id));
        let _ = writeln!(s, "name = {}", tstr(&br.name));
        let _ = writeln!(s, "requires_min_isas = {}", br.requires_min_isas);
        let _ = writeln!(
            s,
            "activates_obligations = {}",
            fmt_str_array(&br.activates_obligations)
        );
        let _ = writeln!(s, "defers_arms = {}", fmt_str_array(&br.defers_arms));
    }
    files.insert("branch_manifests.toml".to_owned(), s);

    // 14. Appendix K unified ID index (derived output — never an input!)
    let mut index_rows: Vec<(String, &'static str, String)> = Vec::new();
    for r in &canon.operations {
        index_rows.push((r.id.clone(), "operation", r.name.clone()));
    }
    for r in &canon.gates {
        index_rows.push((r.id.clone(), "gate", format!("{} ({})", r.section, r.phase)));
    }
    for r in &canon.kills {
        index_rows.push((r.id.clone(), "kill", r.phase_or_date.clone()));
    }
    for r in &canon.open_items {
        index_rows.push((r.id.clone(), "open_item", r.deadline.clone()));
    }
    for r in &canon.adrs {
        index_rows.push((r.id.clone(), "adr", r.title.clone()));
    }
    for r in &canon.beads {
        index_rows.push((r.id.clone(), "bead", format!("{} ({})", r.wp, r.phase)));
    }
    for r in &canon.refusal_codes {
        index_rows.push((r.id.clone(), "refusal_code", r.area.clone()));
        for alias in &r.aliases {
            index_rows.push((alias.clone(), "refusal_alias", format!("alias of {}", r.id)));
        }
    }
    for r in &canon.fd_rows {
        index_rows.push((r.id.clone(), "fd_row", r.crate_name.clone()));
    }
    for r in &canon.crate_rows {
        index_rows.push((r.id.clone(), "crate_row", r.layer.clone()));
    }
    for r in &canon.host_classes {
        index_rows.push((r.id.clone(), "host_class", r.isa.clone()));
    }
    for r in &canon.work_packages {
        index_rows.push((r.id.clone(), "work_package", r.phase.clone()));
    }
    for r in &canon.version_ranges {
        index_rows.push((
            r.id.clone(),
            "version_range",
            format!("{} ({} >= {})", r.dependency, r.scope, r.min_inclusive),
        ));
    }
    for r in &canon.resource_units {
        index_rows.push((
            r.id.clone(),
            "resource_unit",
            format!("{} [{}]", r.resource, r.unit),
        ));
    }
    index_rows.sort();

    let mut s = format!(
        "{marker}\n# Appendix K · Unified ID Index (count: {})\n\n",
        index_rows.len()
    );
    s.push_str("| ID | Kind | Summary |\n|---|---|---|\n");
    for (id, kind, summary) in &index_rows {
        let _ = writeln!(s, "| {} | {} | {} |", md_cell(id), kind, md_cell(summary));
    }
    files.insert("appendix_k_index.md".to_owned(), s);

    let bundle_blake3 = hash_file_map(&files);
    RenderedBundle {
        spec_blake3,
        bundle_blake3,
        files,
    }
}

/// Write a [`RenderedBundle`] deterministically to `out_dir`.
///
/// # Errors
/// Fails on directory creation or file write error.
pub fn write_rendered_bundle(bundle: &RenderedBundle, out_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("mkdir `{}` failed: {e}", out_dir.display()))?;
    for (name, content) in &bundle.files {
        let path = out_dir.join(name);
        std::fs::write(&path, content.as_bytes())
            .map_err(|e| format!("write `{}` failed: {e}", path.display()))?;
    }
    Ok(())
}

/// Compare in-memory fresh renders against committed files in `rendered_dir` byte-for-byte
/// (`xtask plan check --rendered`; BD-600.09).
///
/// Reports the exact register filename and 1-based first differing line on any hand edit.
#[must_use]
pub fn verify_rendered_dir(spec: &PlanSpec, rendered_dir: &Path) -> Vec<RenderedDiff> {
    let expected = render_registers(spec);
    let mut diffs = Vec::new();
    for (name, exp_text) in &expected.files {
        let exp_hash = b3::digest(exp_text.as_bytes());
        let path = rendered_dir.join(name);
        let actual_text = match std::fs::read(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                diffs.push(RenderedDiff {
                    register: name.clone(),
                    first_diff_line: 1,
                    expected_blake3: exp_hash,
                    actual_blake3: "missing".to_owned(),
                    detail: format!("rendered register `{}` is missing on disk", path.display()),
                });
                continue;
            }
            Err(e) => {
                diffs.push(RenderedDiff {
                    register: name.clone(),
                    first_diff_line: 1,
                    expected_blake3: exp_hash,
                    actual_blake3: "unreadable".to_owned(),
                    detail: format!("cannot read `{}`: {e}", path.display()),
                });
                continue;
            }
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(err) => {
                    let act_hash = b3::digest(err.as_bytes());
                    let detail = format!(
                        "rendered register `{name}` contains invalid UTF-8 bytes (expected blake3 {exp_hash}, found {act_hash})"
                    );
                    diffs.push(RenderedDiff {
                        register: name.clone(),
                        first_diff_line: 1,
                        expected_blake3: exp_hash,
                        actual_blake3: act_hash,
                        detail,
                    });
                    continue;
                }
            },
        };
        if actual_text != *exp_text {
            let act_hash = b3::digest(actual_text.as_bytes());
            let first_diff_line = first_differing_line(exp_text, &actual_text);
            let detail = format!(
                "hand edit or drift detected in `{name}` at line {first_diff_line} (expected blake3 {exp_hash}, found {act_hash})"
            );
            diffs.push(RenderedDiff {
                register: name.clone(),
                first_diff_line,
                expected_blake3: exp_hash,
                actual_blake3: act_hash,
                detail,
            });
        }
    }
    diffs
}

fn first_differing_line(expected: &str, actual: &str) -> usize {
    let mut exp_lines = expected.lines();
    let mut act_lines = actual.lines();
    let mut line_no = 1usize;
    loop {
        match (exp_lines.next(), act_lines.next()) {
            (Some(a), Some(b)) if a == b => line_no += 1,
            (None, None) => return line_no.saturating_sub(1).max(1), // trailing newline difference
            _ => return line_no,
        }
    }
}

/// Rendered M0 exit record form (§37.5 rows 1–9, §54.2 acceptance, §48.14 29 M0 gates; BD-600.12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M0ExitForm {
    pub markdown: String,
    pub blake3: String,
    pub spec_blake3: String,
    pub branch_manifest_blake3: Option<String>,
    pub claims_blake3: Option<String>,
    pub selected_branch: String,
    pub selected_branch_id: String,
    pub section_37_5_rows: usize,
    pub section_54_2_gates: usize,
    pub section_48_14_m0_gates: usize,
    pub met_count: usize,
    pub pending_count: usize,
    pub not_applicable_count: usize,
    pub not_met_count: usize,
}

#[derive(Debug, Clone)]
struct RecordedDisposition {
    disposition: String,
    source: String,
}

fn is_hex_n(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn parse_claims_gate_evidence(
    claims_path: &Path,
    closing_rev: &str,
) -> Result<(String, BTreeMap<String, RecordedDisposition>), String> {
    let raw = std::fs::read_to_string(claims_path)
        .map_err(|e| format!("read `{}` failed: {e}", claims_path.display()))?;
    let digest = b3::digest(raw.as_bytes());
    let root = parse_json_strict(&raw)
        .map_err(|e| format!("parse `{}` failed: {e}", claims_path.display()))?;
    let Some(obj) = root.as_object() else {
        return Err(format!(
            "`{}` top-level value must be a JSON object",
            claims_path.display()
        ));
    };
    let mut map = BTreeMap::new();
    let Some(ge_val) = obj.get("gate_evidence") else {
        return Ok((digest, map));
    };
    let Some(ge) = ge_val.as_object() else {
        return Err(format!(
            "`{}` `gate_evidence` must be a JSON object",
            claims_path.display()
        ));
    };
    for (gate_id, rec_val) in ge {
        let Some(rec) = rec_val.as_object() else {
            return Err(format!(
                "FCHEM-VV-GATE-COERCION: `gate_evidence.{gate_id}` must be an object"
            ));
        };
        let declared = rec
            .get("outcome")
            .or_else(|| rec.get("declared_outcome"))
            .and_then(JsonValue::as_str)
            .unwrap_or("Pending");
        let commit = rec.get("commit").and_then(JsonValue::as_str).unwrap_or("");
        let artefact = rec
            .get("artefact_digest")
            .and_then(JsonValue::as_str)
            .unwrap_or("");
        let method = rec.get("method").and_then(JsonValue::as_str).unwrap_or("");
        let planted = rec
            .get("planted_outcome")
            .and_then(JsonValue::as_str)
            .unwrap_or("PENDING");
        let honest = rec
            .get("honest_outcome")
            .and_then(JsonValue::as_str)
            .unwrap_or("PENDING");
        let claims_met = matches!(declared, "PASS" | "CriterionMet");
        if claims_met {
            if method == "desk_check" {
                return Err(format!(
                    "FCHEM-VV-GATE-COERCION: gate `{gate_id}` cannot coerce desk_check to CriterionMet (§50.0)"
                ));
            }
            if !is_hex_n(commit, 40)
                || !artefact
                    .strip_prefix("b3:")
                    .is_some_and(|h| is_hex_n(h, 64))
            {
                return Err(format!(
                    "FCHEM-VV-GATE-COERCION: gate `{gate_id}` declares `{declared}` without valid 40-hex commit and b3:64-hex artefact_digest (§50.3)"
                ));
            }
            if planted == "PASS" || matches!(honest, "FAIL" | "PENDING") || planted == "PENDING" {
                return Err(format!(
                    "FCHEM-VV-GATE-COERCION: gate `{gate_id}` declares `{declared}` with planted={planted}, honest={honest} (§50.3)"
                ));
            }
        }
        let disp = if method == "desk_check" {
            if matches!(declared, "FAIL" | "CriterionNotMet") || honest == "FAIL" {
                "CriterionNotMet"
            } else {
                "Pending"
            }
        } else if is_hex_n(closing_rev, 40) && !commit.is_empty() && commit != closing_rev {
            "Pending"
        } else {
            match declared {
                "PASS" | "CriterionMet" => "CriterionMet",
                "FAIL" | "CriterionNotMet" => "CriterionNotMet",
                "NotApplicable" => "NotApplicable",
                "PENDING" | "Pending" => "Pending",
                other => {
                    return Err(format!(
                        "FCHEM-VV-GATE-COERCION: gate `{gate_id}` has unknown declared_outcome `{other}`"
                    ));
                }
            }
        };
        map.insert(
            gate_id.clone(),
            RecordedDisposition {
                disposition: disp.to_owned(),
                source: format!("fchem-claims.json@{commit} ({artefact})"),
            },
        );
    }
    Ok((digest, map))
}

fn parse_branch_manifest(
    path: &Path,
) -> Result<(String, String, String, String, String, bool), String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("read branch manifest `{}` failed: {e}", path.display()))?;
    let digest = b3::digest(raw.as_bytes());
    let doc = parse_toml(&raw)
        .map_err(|e| format!("parse branch manifest `{}` failed: {e}", path.display()))?;
    let sel = doc
        .get("selection")
        .and_then(TomlValue::as_table)
        .ok_or_else(|| format!("branch manifest `{}` missing `[selection]`", path.display()))?;
    let get_s = |k: &str| -> Result<String, String> {
        sel.get(k)
            .and_then(TomlValue::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                format!(
                    "branch manifest `{}` missing `[selection].{k}`",
                    path.display()
                )
            })
    };
    let branch = get_s("selected_branch")?;
    let branch_id = get_s("selected_branch_id")?;
    let g_wk_00 = get_s("g_wk_00_outcome")?;
    let receipt = get_s("g_wk_00_receipt")?;
    let unbuilt = sel
        .get("worker_unbuilt_branch_active")
        .and_then(TomlValue::as_bool)
        .ok_or_else(|| {
            format!(
                "branch manifest `{}` missing bool `[selection].worker_unbuilt_branch_active`",
                path.display()
            )
        })?;
    Ok((digest, branch, branch_id, g_wk_00, receipt, unbuilt))
}

/// Render the deterministic M0 exit record form from `plan/spec/` (`BD-600.12`).
///
/// Covers §37.5 rows 1–9 (`G-WEDGE-00`), §54.2 M0 acceptance gates, and the 29 M0 CG gates of
/// §48.14, paired with the selected branch from BD-016's `branch_manifest.toml`. Gates without a
/// closing-revision record strictly render `Pending` and never coerce to `CriterionMet` (§50.3).
///
/// # Errors
/// Fails closed if `M0` or `G-WEDGE-00` is missing, the §48.14 M0 CG gate count is not 29, the
/// branch manifest is malformed, or any recorded disposition attempts §50.3 coercion.
pub fn render_m0_exit_record_form(
    spec: &PlanSpec,
    branch_manifest: Option<&Path>,
    claims_path: Option<&Path>,
    closing_rev: &str,
) -> Result<M0ExitForm, String> {
    let mut canon = spec.clone();
    canon.canonicalize();
    let spec_blake3 = hash_file_map(&render_canonical_spec(&canon));

    let m0 = canon
        .phase_tables
        .iter()
        .find(|p| p.id == "M0")
        .ok_or_else(|| "plan/spec missing `M0` phase_table".to_owned())?;
    let wedge_rows: Vec<&str> = m0
        .summary_obligations
        .iter()
        .find(|o| o.gate_id == "G-WEDGE-00")
        .map(|o| o.rows.iter().map(String::as_str).collect())
        .unwrap_or_default();
    if wedge_rows.len() != 9 {
        return Err(format!(
            "M0 §37.5 G-WEDGE-00 must declare 9 rows, found {}",
            wedge_rows.len()
        ));
    }
    let m0_cg_gates: Vec<_> = canon
        .gates
        .iter()
        .filter(|g| {
            g.section.starts_with("§48") && (g.phase == "M0" || g.phase.starts_with("M0 "))
        })
        .collect();
    if m0_cg_gates.len() != 29 {
        return Err(format!(
            "§48.14 M0 CG gate count must equal 29, found {}",
            m0_cg_gates.len()
        ));
    }

    let (branch_manifest_blake3, selected_branch, selected_branch_id, g_wk_00, wk_receipt, unbuilt) =
        match branch_manifest {
            Some(p) => {
                let (d, b, bid, g, r, u) = parse_branch_manifest(p)?;
                (Some(d), b, bid, g, r, u)
            }
            None => (
                None,
                "unselected".to_owned(),
                "NONE".to_owned(),
                "Pending".to_owned(),
                "unrecorded".to_owned(),
                false,
            ),
        };

    let mut recorded: BTreeMap<String, RecordedDisposition> = BTreeMap::new();
    for sr in &canon.status_records {
        let disp = sr.test_disposition.as_str();
        if disp == "CriterionMet" && sr.evidence.trim().is_empty() {
            return Err(format!(
                "FCHEM-VV-GATE-COERCION: status_record `{}` claims CriterionMet with empty evidence",
                sr.id
            ));
        }
        recorded.insert(
            sr.subject_id.clone(),
            RecordedDisposition {
                disposition: disp.to_owned(),
                source: format!("plan/spec/status_records.toml ({})", sr.id),
            },
        );
    }
    let claims_blake3 = match claims_path {
        Some(p) => {
            let (d, cmap) = parse_claims_gate_evidence(p, closing_rev)?;
            for (k, v) in cmap {
                recorded.insert(k, v);
            }
            Some(d)
        }
        None => None,
    };

    let (mut met_count, mut pending_count, mut na_count, mut not_met_count) = (0usize, 0, 0, 0);
    let mut bump = |disp: &str| match disp {
        "CriterionMet" => met_count += 1,
        "NotApplicable" => na_count += 1,
        "CriterionNotMet" => not_met_count += 1,
        _ => pending_count += 1,
    };

    let gate_map: BTreeMap<&str, _> = canon.gates.iter().map(|g| (g.id.as_str(), g)).collect();
    let mut md = String::new();
    let _ = writeln!(
        md,
        "<!-- generated by xtask plan render --m0-exit-form; schema=fchem.m0-exit-record-form.v1; spec_blake3={spec_blake3} -->"
    );
    let _ = writeln!(md, "# M0 Exit Record Form (`G-WEDGE-00` · BD-600.12)\n");
    let _ = writeln!(
        md,
        "- **Closing revision:** `{closing_rev}`\n\
         - **Spec BLAKE3:** `{spec_blake3}`\n\
         - **Selected branch (BD-016):** `{selected_branch}` (`{selected_branch_id}`, `G-WK-00 = {g_wk_00}`, `worker_unbuilt_branch_active = {unbuilt}`)\n\
         - **Branch manifest BLAKE3:** `{}`\n\
         - **Claims registry BLAKE3:** `{}`\n\
         - **Scope notice:** Form and current dispositions only (BD-600.12). Gates without a closing-revision record render `Pending` and never coerce to `CriterionMet` (§50.3, §54.0 rule 7). Activating the 29 M0 gates and publishing all 74 CG rows belongs to `BD-063`; the completed M0 exit record belongs to `BD-075`.\n",
        branch_manifest_blake3.as_deref().unwrap_or("none"),
        claims_blake3.as_deref().unwrap_or("none"),
    );

    let _ = writeln!(md, "## 1. Selected Branch (`docs/delivery/branch_manifest.toml`)\n");
    let _ = writeln!(md, "| Field | Value |\n|---|---|");
    let _ = writeln!(md, "| selected_branch | `{selected_branch}` |");
    let _ = writeln!(md, "| selected_branch_id | `{selected_branch_id}` |");
    let _ = writeln!(md, "| g_wk_00_outcome | `{g_wk_00}` |");
    let _ = writeln!(md, "| g_wk_00_receipt | `{}` |", md_cell(&wk_receipt));
    let _ = writeln!(md, "| worker_unbuilt_branch_active | `{unbuilt}` |\n");

    let _ = writeln!(md, "## 2. §37.5 `G-WEDGE-00` Exit Rows (Rows 1–9)\n");
    let _ = writeln!(md, "| Row | Criterion (§37.5 / `plan/spec/phase_tables.toml`) | Disposition | Evidence |\n|---|---|---|---|");
    for (idx, row_text) in wedge_rows.iter().enumerate() {
        let key = format!("G-WEDGE-00/row-{}", idx + 1);
        let (disp, src) = match recorded.get(&key) {
            Some(r) => (r.disposition.as_str(), r.source.as_str()),
            None => ("Pending", "unrecorded at closing revision"),
        };
        bump(disp);
        let _ = writeln!(
            md,
            "| Row {} | {} | `{}` | {} |",
            idx + 1,
            md_cell(row_text),
            disp,
            md_cell(src)
        );
    }

    let _ = writeln!(md, "\n## 3. §54.2 M0 Acceptance Gates (count: {})\n", m0.acceptance_gates.len());
    let _ = writeln!(md, "| Gate | Owner | Disposition | Evidence | Fallback |\n|---|---|---|---|---|");
    for gid in &m0.acceptance_gates {
        let g = gate_map.get(gid.as_str());
        let owner = g.map_or("unlisted", |x| x.owner_crate.as_str());
        let fallback = g.map_or("none", |x| x.fallback.as_str());
        let (disp, src) = match recorded.get(gid) {
            Some(r) => (r.disposition.as_str(), r.source.as_str()),
            None => ("Pending", "unrecorded at closing revision"),
        };
        bump(disp);
        let _ = writeln!(
            md,
            "| `{}` | {} | `{}` | {} | {} |",
            md_cell(gid),
            md_cell(owner),
            disp,
            md_cell(src),
            md_cell(fallback)
        );
    }

    let _ = writeln!(md, "\n## 4. §48.14 The 29 M0 CG Gates (count: {})\n", m0_cg_gates.len());
    let _ = writeln!(md, "| Gate | Section | Phase | Owner | Disposition | Evidence |\n|---|---|---|---|---|---|");
    for g in &m0_cg_gates {
        let (disp, src) = match recorded.get(&g.id) {
            Some(r) => (r.disposition.as_str(), r.source.as_str()),
            None => ("Pending", "unrecorded at closing revision"),
        };
        bump(disp);
        let _ = writeln!(
            md,
            "| `{}` | {} | {} | {} | `{}` | {} |",
            md_cell(&g.id),
            md_cell(&g.section),
            md_cell(&g.phase),
            md_cell(&g.owner_crate),
            disp,
            md_cell(src)
        );
    }

    let _ = writeln!(md, "\n## 5. Disposition Summary (§50.3 Non-Coercion Check)\n");
    let _ = writeln!(
        md,
        "- **Section 37.5 rows:** `{}`\n\
         - **Section 54.2 acceptance gates:** `{}`\n\
         - **Section 48.14 M0 CG gates:** `{}`\n\
         - **CriterionMet:** `{met_count}`\n\
         - **Pending:** `{pending_count}`\n\
         - **NotApplicable:** `{na_count}`\n\
         - **CriterionNotMet:** `{not_met_count}`\n\
         - **Coercions to CriterionMet:** `0` (enforced fail-closed)\n",
        wedge_rows.len(),
        m0.acceptance_gates.len(),
        m0_cg_gates.len(),
    );

    let blake3 = b3::digest(md.as_bytes());
    Ok(M0ExitForm {
        markdown: md,
        blake3,
        spec_blake3,
        branch_manifest_blake3,
        claims_blake3,
        selected_branch,
        selected_branch_id,
        section_37_5_rows: wedge_rows.len(),
        section_54_2_gates: m0.acceptance_gates.len(),
        section_48_14_m0_gates: m0_cg_gates.len(),
        met_count,
        pending_count,
        not_applicable_count: na_count,
        not_met_count,
    })
}

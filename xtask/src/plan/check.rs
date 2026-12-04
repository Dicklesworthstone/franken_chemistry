//! G-VV-102 plan compiler (BD-600.06; §50.3, §50.5, §56.7 item 6; ADR-117; R3X AR05/AR14/AR17;
//! R6X R06 / PD-456).
//!
//! Enforces all 8 compiler checks and all 3 §50.5 gate-register rules over a typed [`PlanSpec`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::json::format_json_string as jstr;
use crate::plan::parse::parse_semver;
use crate::plan::spec::{GateRecord, PlanSpec};
use crate::plan::status::{StatusRecord, TestDisposition, render_50_0_status};

/// Closed enum of G-VV-102 compiler checks (8 checks + 3 §50.5 rules).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CompilerCheck {
    UnsatisfiablePhaseObligation,
    OrphanObligation,
    ContradictoryVersionRange,
    ConflictingResourceUnit,
    InvalidBranchComposition,
    DuplicateGateDefinition,
    SummaryOnlyObligation,
    SummaryDropsObligation,
    UnmeasuredGateNotPending,
    GateMissingOwnerOrFailingImpl,
    UnrequalifiedAcceptanceChange,
}

impl CompilerCheck {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnsatisfiablePhaseObligation => "G-VV-102/unsatisfiable-phase-obligation",
            Self::OrphanObligation => "G-VV-102/orphan-obligation",
            Self::ContradictoryVersionRange => "G-VV-102/contradictory-version-range",
            Self::ConflictingResourceUnit => "G-VV-102/conflicting-resource-unit",
            Self::InvalidBranchComposition => "G-VV-102/invalid-branch-composition",
            Self::DuplicateGateDefinition => "G-VV-102/duplicate-gate-definition",
            Self::SummaryOnlyObligation => "G-VV-102/summary-only-obligation",
            Self::SummaryDropsObligation => "G-VV-102/summary-drops-obligation",
            Self::UnmeasuredGateNotPending => "G-VV-102/50.5-unmeasured-not-pending",
            Self::GateMissingOwnerOrFailingImpl => "G-VV-102/50.5-missing-owner-or-failing-impl",
            Self::UnrequalifiedAcceptanceChange => "G-VV-102/50.5-unrequalified-acceptance-change",
        }
    }
}

/// Single compiler finding blocking merge (§50.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompilerFinding {
    pub check: CompilerCheck,
    pub subject: String,
    pub detail: String,
}

impl CompilerFinding {
    fn new(check: CompilerCheck, subject: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            check,
            subject: subject.into(),
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"check\":{},\"subject\":{},\"detail\":{}}}",
            jstr(self.check.code()),
            jstr(&self.subject),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for CompilerFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FAIL [{}] `{}`: {}",
            self.check.code(),
            self.subject,
            self.detail
        )
    }
}

/// Result of running the G-VV-102 plan compiler over a [`PlanSpec`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileReport {
    pub findings: Vec<CompilerFinding>,
}

impl CompileReport {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn has_check(&self, check: CompilerCheck) -> bool {
        self.findings.iter().any(|f| f.check == check)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.findings.iter().map(CompilerFinding::to_json).collect();
        format!(
            "{{\"gate\":\"G-VV-102\",\"ok\":{},\"finding_count\":{},\"findings\":[{}]}}",
            self.is_ok(),
            self.findings.len(),
            items.join(",")
        )
    }
}

impl fmt::Display for CompileReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_ok() {
            writeln!(f, "PASS G-VV-102: 0 compiler findings")
        } else {
            writeln!(
                f,
                "FAIL G-VV-102: {} compiler finding(s)",
                self.findings.len()
            )?;
            for finding in &self.findings {
                writeln!(f, "  {finding}")?;
            }
            Ok(())
        }
    }
}

/// Derive §50.0 rendered status for a gate strictly from §54.0 rule 7 and §50.5:
/// a gate without a recorded measurement ALWAYS renders `PENDING`, never `PASS`.
#[must_use]
pub fn gate_rendered_50_0_status(spec: &PlanSpec, gate: &GateRecord) -> &'static str {
    let Some(ref sid) = gate.status_id else {
        return "PENDING";
    };
    let Some(status) = spec.status_records.iter().find(|s| s.id == *sid) else {
        return "PENDING";
    };
    if !gate_has_recorded_measurement(spec, gate, status)
        && status.test_disposition == TestDisposition::CriterionMet
    {
        return "PENDING";
    }
    render_50_0_status(status.test_disposition)
}

fn gate_has_recorded_measurement(
    spec: &PlanSpec,
    gate: &GateRecord,
    status: &StatusRecord,
) -> bool {
    if status.evidence.trim().is_empty() {
        return false;
    }
    let linked: Vec<_> = spec
        .required_evidence
        .iter()
        .filter(|e| e.subject_id == gate.id)
        .collect();
    if linked.is_empty() {
        return true;
    }
    linked.iter().all(|e| e.recorded)
}

/// Run all 8 G-VV-102 compiler checks and all 3 §50.5 rules over `spec`.
#[must_use]
pub fn compile_plan(spec: &PlanSpec) -> CompileReport {
    let mut findings = Vec::new();
    let gate_map = check_duplicate_gates(spec, &mut findings);
    check_50_5_rules(spec, &mut findings);
    check_version_ranges(spec, &mut findings);
    check_resource_units(spec, &mut findings);
    let invalid_branches = check_branch_compositions(spec, &gate_map, &mut findings);
    check_orphan_obligations(spec, &mut findings);
    check_unsatisfiable_phase_obligations(spec, &gate_map, &invalid_branches, &mut findings);
    check_summary_obligations(spec, &gate_map, &mut findings);
    CompileReport { findings }
}

fn check_duplicate_gates<'a>(
    spec: &'a PlanSpec,
    findings: &mut Vec<CompilerFinding>,
) -> BTreeMap<&'a str, &'a GateRecord> {
    let mut map = BTreeMap::new();
    let mut seen_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for g in &spec.gates {
        let count = seen_counts.entry(g.id.as_str()).or_insert(0);
        *count += 1;
        if *count == 2 {
            findings.push(CompilerFinding::new(
                CompilerCheck::DuplicateGateDefinition,
                &g.id,
                format!(
                    "gate `{}` has multiple defining records (violates ADR-117 single defining source)",
                    g.id
                ),
            ));
        }
        map.entry(g.id.as_str()).or_insert(g);
    }
    map
}

fn check_50_5_rules(spec: &PlanSpec, findings: &mut Vec<CompilerFinding>) {
    let status_map: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.id.as_str(), s))
        .collect();

    for g in &spec.gates {
        // §50.5 rule 2: gate with no owner crate or no stated failing implementation is refused.
        if g.owner_crate.trim().is_empty() {
            findings.push(CompilerFinding::new(
                CompilerCheck::GateMissingOwnerOrFailingImpl,
                &g.id,
                "§50.5: gate has empty `owner_crate`",
            ));
        }
        if g.failing_implementation.trim().is_empty() {
            findings.push(CompilerFinding::new(
                CompilerCheck::GateMissingOwnerOrFailingImpl,
                &g.id,
                "§50.5: gate has empty `failing_implementation` (gates that never fire are prohibited)",
            ));
        }

        // §50.5 rule 3 / INV-VV-02: acceptance-region change requires CGR-05 requalification.
        if let Some(ref base) = g.baseline_acceptance_region
            && base != &g.acceptance_region
            && g.requalification_history.is_empty()
        {
            findings.push(CompilerFinding::new(
                CompilerCheck::UnrequalifiedAcceptanceChange,
                &g.id,
                format!(
                    "§50.5 / INV-VV-02: acceptance_region changed from `{base}` to `{}` with empty `requalification_history` (requires CGR-05 requalification)",
                    g.acceptance_region
                ),
            ));
        }

        // §50.5 rule 1: gate without recorded measurement cannot claim CriterionMet/PASS.
        if let Some(ref sid) = g.status_id {
            match status_map.get(sid.as_str()) {
                None => findings.push(CompilerFinding::new(
                    CompilerCheck::UnmeasuredGateNotPending,
                    &g.id,
                    format!("§50.5: `status_id` `{sid}` does not resolve to a status_record"),
                )),
                Some(status) => {
                    if status.test_disposition == TestDisposition::CriterionMet
                        && !gate_has_recorded_measurement(spec, g, status)
                    {
                        findings.push(CompilerFinding::new(
                            CompilerCheck::UnmeasuredGateNotPending,
                            &g.id,
                            "§50.5: gate claims `CriterionMet` without recorded measurement (must remain `PENDING`)",
                        ));
                    }
                }
            }
        }
    }
}

fn check_version_ranges(spec: &PlanSpec, findings: &mut Vec<CompilerFinding>) {
    let mut parsed = Vec::with_capacity(spec.version_ranges.len());
    for vr in &spec.version_ranges {
        let Ok(min) = parse_semver(&vr.min_inclusive) else {
            findings.push(CompilerFinding::new(
                CompilerCheck::ContradictoryVersionRange,
                &vr.id,
                format!("malformed min_inclusive semver `{}`", vr.min_inclusive),
            ));
            continue;
        };
        let max_inc = match vr.max_inclusive.as_deref() {
            None => None,
            Some(s) => match parse_semver(s) {
                Ok(v) => Some(v),
                Err(e) => {
                    findings.push(CompilerFinding::new(
                        CompilerCheck::ContradictoryVersionRange,
                        &vr.id,
                        e,
                    ));
                    continue;
                }
            },
        };
        let max_exc = match vr.max_exclusive.as_deref() {
            None => None,
            Some(s) => match parse_semver(s) {
                Ok(v) => Some(v),
                Err(e) => {
                    findings.push(CompilerFinding::new(
                        CompilerCheck::ContradictoryVersionRange,
                        &vr.id,
                        e,
                    ));
                    continue;
                }
            },
        };
        if max_inc.is_some_and(|hi| min > hi) || max_exc.is_some_and(|hi| min >= hi) {
            findings.push(CompilerFinding::new(
                CompilerCheck::ContradictoryVersionRange,
                &vr.id,
                format!(
                    "version range `{}` for `{}` is self-contradictory",
                    vr.id, vr.dependency
                ),
            ));
            continue;
        }
        parsed.push((vr, min, max_inc, max_exc));
    }

    for i in 0..parsed.len() {
        for j in (i + 1)..parsed.len() {
            let (a, a_min, a_hi_inc, a_hi_exc) = parsed[i];
            let (b, b_min, b_hi_inc, b_hi_exc) = parsed[j];
            if a.dependency != b.dependency {
                continue;
            }
            let scopes_overlap = a.scope == b.scope || a.scope == "global" || b.scope == "global";
            if !scopes_overlap {
                continue;
            }
            let lo = a_min.max(b_min);
            let empty = a_hi_inc.is_some_and(|hi| lo > hi)
                || b_hi_inc.is_some_and(|hi| lo > hi)
                || a_hi_exc.is_some_and(|hi| lo >= hi)
                || b_hi_exc.is_some_and(|hi| lo >= hi);
            if empty {
                findings.push(CompilerFinding::new(
                    CompilerCheck::ContradictoryVersionRange,
                    format!("{} vs {}", a.id, b.id),
                    format!(
                        "contradictory version ranges for `{}` across scopes `{}` and `{}`",
                        a.dependency, a.scope, b.scope
                    ),
                ));
            }
        }
    }
}

fn check_resource_units(spec: &PlanSpec, findings: &mut Vec<CompilerFinding>) {
    let mut by_resource: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
    for ru in &spec.resource_units {
        by_resource
            .entry(ru.resource.as_str())
            .or_default()
            .push((ru.id.as_str(), ru.unit.as_str()));
    }
    for (resource, entries) in by_resource {
        let units: BTreeSet<&str> = entries.iter().map(|(_, u)| *u).collect();
        if units.len() > 1 {
            let list: Vec<&str> = units.into_iter().collect();
            let ids: Vec<&str> = entries.iter().map(|(id, _)| *id).collect();
            findings.push(CompilerFinding::new(
                CompilerCheck::ConflictingResourceUnit,
                resource,
                format!(
                    "conflicting units [{}] declared for resource `{resource}` across records [{}]",
                    list.join(", "),
                    ids.join(", ")
                ),
            ));
        }
    }
}

fn check_branch_compositions(
    spec: &PlanSpec,
    gate_map: &BTreeMap<&str, &GateRecord>,
    findings: &mut Vec<CompilerFinding>,
) -> BTreeSet<String> {
    let mut invalid = BTreeSet::new();
    let branch_map: BTreeMap<&str, _> = spec
        .branch_conditions
        .iter()
        .map(|b| (b.id.as_str(), b))
        .collect();

    for b in &spec.branch_conditions {
        if b.allows_empty_workspace_compile {
            invalid.insert(b.id.clone());
            findings.push(CompilerFinding::new(
                CompilerCheck::InvalidBranchComposition,
                &b.id,
                "AR05: branch cannot allow compile acceptance on an empty workspace",
            ));
        }
        if b.generates_lock_under_locked {
            invalid.insert(b.id.clone());
            findings.push(CompilerFinding::new(
                CompilerCheck::InvalidBranchComposition,
                &b.id,
                "AR05: branch cannot require a `--locked` command to generate Cargo.lock",
            ));
        }
        if b.incompatible_with.iter().any(|x| x == &b.id) {
            invalid.insert(b.id.clone());
            findings.push(CompilerFinding::new(
                CompilerCheck::InvalidBranchComposition,
                &b.id,
                "branch declares itself in `incompatible_with`",
            ));
        }
        for req in &b.requires_branches {
            if !branch_map.contains_key(req.as_str()) {
                invalid.insert(b.id.clone());
                findings.push(CompilerFinding::new(
                    CompilerCheck::InvalidBranchComposition,
                    &b.id,
                    format!("branch requires unknown branch `{req}`"),
                ));
            }
        }
        for inc in &b.incompatible_with {
            if !branch_map.contains_key(inc.as_str()) {
                invalid.insert(b.id.clone());
                findings.push(CompilerFinding::new(
                    CompilerCheck::InvalidBranchComposition,
                    &b.id,
                    format!("branch references unknown incompatible branch `{inc}`"),
                ));
            }
        }

        // Transitive closure of `requires_branches` must be acyclic and contain no incompatible pair.
        let mut closure: BTreeSet<&str> = BTreeSet::new();
        let mut stack: Vec<(&str, Vec<&str>)> = vec![(b.id.as_str(), vec![b.id.as_str()])];
        while let Some((curr, path)) = stack.pop() {
            closure.insert(curr);
            if let Some(cb) = branch_map.get(curr) {
                for r in &cb.requires_branches {
                    if !branch_map.contains_key(r.as_str()) {
                        continue;
                    }
                    if path.iter().any(|p| *p == r.as_str()) {
                        invalid.insert(b.id.clone());
                        findings.push(CompilerFinding::new(
                            CompilerCheck::InvalidBranchComposition,
                            &b.id,
                            format!(
                                "invalid branch composition: cyclic `requires_branches` reaching `{r}` from `{}`",
                                b.id
                            ),
                        ));
                        continue;
                    }
                    if !closure.contains(r.as_str()) {
                        let mut next_path = path.clone();
                        next_path.push(r.as_str());
                        stack.push((r.as_str(), next_path));
                    }
                }
            }
        }
        for &member in &closure {
            if let Some(mb) = branch_map.get(member) {
                for inc in &mb.incompatible_with {
                    if closure.contains(inc.as_str()) {
                        invalid.insert(b.id.clone());
                        findings.push(CompilerFinding::new(
                            CompilerCheck::InvalidBranchComposition,
                            &b.id,
                            format!(
                                "invalid branch composition: `{}` transitively requires incompatible pair `{member}` and `{inc}`",
                                b.id
                            ),
                        ));
                    }
                }
            }
        }

        // AR17: single-ISA branch (`requires_min_isas < 2`) activating a gate with cross-ISA arms
        // must defer those cross-ISA arms.
        if b.requires_min_isas < 2 {
            let deferred: BTreeSet<&str> = b.defers_arms.iter().map(String::as_str).collect();
            for ob in &b.activates_obligations {
                if let Some(gate) = gate_map.get(ob.as_str()) {
                    for arm in &gate.cross_isa_arms {
                        if !deferred.contains(arm.as_str()) {
                            invalid.insert(b.id.clone());
                            findings.push(CompilerFinding::new(
                                CompilerCheck::InvalidBranchComposition,
                                &b.id,
                                format!(
                                    "AR17: single-ISA branch `{}` requires cross-ISA arm `{arm}` on gate `{}` without deferring it",
                                    b.id, gate.id
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }

    invalid
}

fn check_orphan_obligations(spec: &PlanSpec, findings: &mut Vec<CompilerFinding>) {
    let bead_ids: BTreeSet<&str> = spec.beads.iter().map(|b| b.id.as_str()).collect();
    let mut produced: BTreeSet<&str> = BTreeSet::new();
    for b in &spec.beads {
        for p in &b.produces {
            produced.insert(p.as_str());
        }
    }
    for ev in &spec.required_evidence {
        match ev.producer_bead.as_deref() {
            Some(bid) if bead_ids.contains(bid) => {
                produced.insert(ev.id.as_str());
                produced.insert(ev.subject_id.as_str());
            }
            Some(bid) => {
                findings.push(CompilerFinding::new(
                    CompilerCheck::OrphanObligation,
                    &ev.id,
                    format!(
                        "required_evidence `{}` references unknown producer_bead `{bid}`",
                        ev.id
                    ),
                ));
            }
            None => {
                findings.push(CompilerFinding::new(
                    CompilerCheck::OrphanObligation,
                    &ev.id,
                    format!(
                        "required_evidence `{}` has no producing bead (orphan obligation)",
                        ev.id
                    ),
                ));
            }
        }
    }

    for pt in &spec.phase_tables {
        for ob in &pt.phase_obligations {
            if !produced.contains(ob.as_str()) {
                findings.push(CompilerFinding::new(
                    CompilerCheck::OrphanObligation,
                    format!("{}/{ob}", pt.id),
                    format!(
                        "phase `{}` obligation `{ob}` has no producing bead (orphan obligation)",
                        pt.id
                    ),
                ));
            }
        }
    }
    for b in &spec.branch_conditions {
        for ob in &b.activates_obligations {
            if !produced.contains(ob.as_str()) {
                findings.push(CompilerFinding::new(
                    CompilerCheck::OrphanObligation,
                    format!("{}/{ob}", b.id),
                    format!(
                        "branch `{}` obligation `{ob}` has no producing bead (orphan obligation)",
                        b.id
                    ),
                ));
            }
        }
    }
}

fn check_unsatisfiable_phase_obligations(
    spec: &PlanSpec,
    gate_map: &BTreeMap<&str, &GateRecord>,
    invalid_branches: &BTreeSet<String>,
    findings: &mut Vec<CompilerFinding>,
) {
    let available_isas: BTreeSet<&str> = spec.host_classes.iter().map(|h| h.isa.as_str()).collect();
    let has_host_inventory = !available_isas.is_empty();
    let host_isa_count = available_isas.len() as u32;

    let valid_branches: Vec<_> = spec
        .branch_conditions
        .iter()
        .filter(|b| !invalid_branches.contains(&b.id))
        .filter(|b| !has_host_inventory || b.requires_min_isas <= host_isa_count)
        .collect();

    for pt in &spec.phase_tables {
        if pt.phase_obligations.is_empty() {
            continue;
        }
        // If branch conditions are declared, at least one valid host-satisfiable branch must exist.
        if !spec.branch_conditions.is_empty() && valid_branches.is_empty() {
            for ob in &pt.phase_obligations {
                findings.push(CompilerFinding::new(
                    CompilerCheck::UnsatisfiablePhaseObligation,
                    format!("{}/{ob}", pt.id),
                    format!(
                        "phase `{}` exit obligation `{ob}` has no valid satisfiable branch condition",
                        pt.id
                    ),
                ));
            }
            continue;
        }
        for ob in &pt.phase_obligations {
            if let Some(gate) = gate_map.get(ob.as_str())
                && !gate.cross_isa_arms.is_empty()
                && has_host_inventory
                && host_isa_count < 2
            {
                let any_defers = valid_branches.iter().any(|b| {
                    gate.cross_isa_arms
                        .iter()
                        .all(|arm| b.defers_arms.iter().any(|d| d == arm))
                });
                if !any_defers {
                    findings.push(CompilerFinding::new(
                        CompilerCheck::UnsatisfiablePhaseObligation,
                        format!("{}/{ob}", pt.id),
                        format!(
                            "AR17: phase `{}` requires cross-ISA gate `{ob}` with only {} host ISA(s) and no valid branch deferring its cross-ISA arm(s)",
                            pt.id, host_isa_count
                        ),
                    ));
                }
            }
        }
    }
}

fn check_summary_obligations(
    spec: &PlanSpec,
    gate_map: &BTreeMap<&str, &GateRecord>,
    findings: &mut Vec<CompilerFinding>,
) {
    // PD-456 arm 2: a gate record must never file an empirical criterion or research target
    // inside `engineering_completion`.
    for g in &spec.gates {
        let empirical: BTreeSet<&str> = g.empirical_test.iter().map(String::as_str).collect();
        let targets: BTreeSet<&str> = g.research_targets.iter().map(String::as_str).collect();
        for row in &g.engineering_completion {
            if empirical.contains(row.as_str()) {
                findings.push(CompilerFinding::new(
                    CompilerCheck::SummaryOnlyObligation,
                    &g.id,
                    format!(
                        "PD-456: gate `{}` files empirical criterion `{row}` as an engineering_completion exit row",
                        g.id
                    ),
                ));
            }
            if targets.contains(row.as_str()) {
                findings.push(CompilerFinding::new(
                    CompilerCheck::SummaryOnlyObligation,
                    &g.id,
                    format!(
                        "PD-456: gate `{}` files research TARGET `{row}` as an engineering_completion exit row",
                        g.id
                    ),
                ));
            }
        }
    }

    // PD-456 arms 1 & 3: phase summary obligations must match the defining gate's
    // `engineering_completion` set exactly (no additions, no drops).
    for pt in &spec.phase_tables {
        for so in &pt.summary_obligations {
            let Some(gate) = gate_map.get(so.gate_id.as_str()) else {
                findings.push(CompilerFinding::new(
                    CompilerCheck::SummaryOnlyObligation,
                    format!("{}/{}", pt.id, so.gate_id),
                    format!(
                        "phase `{}` summary references undefined gate `{}`",
                        pt.id, so.gate_id
                    ),
                ));
                continue;
            };
            let def_rows: BTreeSet<&str> = gate
                .engineering_completion
                .iter()
                .map(String::as_str)
                .collect();
            let sum_rows: BTreeSet<&str> = so.rows.iter().map(String::as_str).collect();
            for row in &so.rows {
                if !def_rows.contains(row.as_str()) {
                    findings.push(CompilerFinding::new(
                        CompilerCheck::SummaryOnlyObligation,
                        format!("{}/{}", pt.id, so.gate_id),
                        format!(
                            "PD-456: phase `{}` summary for `{}` adds obligation `{row}` absent from defining gate's `engineering_completion`",
                            pt.id, so.gate_id
                        ),
                    ));
                }
            }
            for row in &gate.engineering_completion {
                if !sum_rows.contains(row.as_str()) {
                    findings.push(CompilerFinding::new(
                        CompilerCheck::SummaryDropsObligation,
                        format!("{}/{}", pt.id, so.gate_id),
                        format!(
                            "PD-456: phase `{}` summary for `{}` drops required obligation `{row}` from defining gate's `engineering_completion`",
                            pt.id, so.gate_id
                        ),
                    ));
                }
            }
        }
    }
}

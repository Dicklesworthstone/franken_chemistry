//! G-VV-100 phase evaluator over claimed host coverage (BD-600.07; ADR-113; §54.0 rule 2;
//! R3X review, AR17; R6/R7 reviews).
//!
//! Generates each gate's required arms from claimed capabilities, host ISA coverage, and selected
//! branch. Enforces:
//! - §50-over-§54 rule: every gate due at phase `P` in §50 is evaluated even if omitted from §54.
//! - Neither `Pending` nor `NotApplicable` ever coerces to `CriterionMet` / `PASS`.
//! - A dead honest arm is never counted live.
//! - A single-ISA phase exits with honest same-ISA claims and cross-ISA arms deferred (with owner,
//!   date, and acquisition), never a cross-ISA pass.
//! - Engineering completion with an OPEN empirical test yields `EngineeringCompleteNoEmpiricalGrant`
//!   and grants zero empirical claim effects.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use crate::json::format_json_string as jstr;
use crate::plan::spec::{GateRecord, PlanSpec};
use crate::plan::status::TestDisposition;
use crate::registry_toml::{TomlValue, parse_toml};

/// Recorded evidence for one arm of a gate supplied in a host-coverage manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedArm {
    pub arm: String,
    pub disposition: TestDisposition,
    pub planted_failed: bool,
    pub honest_passed: bool,
    pub recorded_measurement: bool,
    pub claimed_pass_override: Option<bool>,
}

/// Host-coverage and branch manifest evaluated by G-VV-100 (`xtask plan check --manifest`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCoverageManifest {
    pub branch: String,
    pub host_isas: Vec<String>,
    pub claimed_capabilities: Vec<String>,
    pub recorded_arms: BTreeMap<String, Vec<RecordedArm>>,
}

impl HostCoverageManifest {
    /// Load a TOML host-coverage manifest from disk (std-only).
    ///
    /// # Errors
    /// Fails on I/O, TOML syntax, or schema violation.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("read manifest `{}` failed: {e}", path.display()))?;
        Self::parse_toml(&text).map_err(|e| format!("manifest `{}`: {e}", path.display()))
    }

    /// Parse a TOML host-coverage manifest string.
    ///
    /// # Errors
    /// Fails on malformed TOML or missing/invalid fields.
    pub fn parse_toml(src: &str) -> Result<Self, String> {
        let root = parse_toml(src).map_err(|e| format!("line {}: {}", e.line, e.message))?;
        let allowed_root = [
            "branch",
            "host_isas",
            "claimed_capabilities",
            "recorded_arm",
        ];
        for key in root.keys() {
            if !allowed_root.contains(&key.as_str()) {
                return Err(format!("unknown top-level manifest key `{key}`"));
            }
        }
        let branch = root
            .get("branch")
            .and_then(TomlValue::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or("missing required `branch` string")?
            .to_owned();
        let str_list = |k: &str| -> Result<Vec<String>, String> {
            let arr = root
                .get(k)
                .and_then(TomlValue::as_array)
                .ok_or_else(|| format!("missing required array `{k}`"))?;
            let mut out = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                let s = item
                    .as_str()
                    .ok_or_else(|| format!("`{k}[{i}]` must be a string"))?;
                out.push(s.to_owned());
            }
            Ok(out)
        };
        let host_isas = str_list("host_isas")?;
        let claimed_capabilities = str_list("claimed_capabilities")?;

        let mut recorded_arms: BTreeMap<String, Vec<RecordedArm>> = BTreeMap::new();
        if let Some(val) = root.get("recorded_arm") {
            let arr = val
                .as_array()
                .ok_or("`recorded_arm` must be an array of tables")?;
            let allowed_arm = [
                "gate_id",
                "arm",
                "disposition",
                "planted_failed",
                "honest_passed",
                "recorded_measurement",
                "claimed_pass_override",
            ];
            let mut seen_arms: BTreeSet<(String, String)> = BTreeSet::new();
            for (i, item) in arr.iter().enumerate() {
                let tbl = item
                    .as_table()
                    .ok_or_else(|| format!("`recorded_arm[{i}]` must be a table"))?;
                for key in tbl.keys() {
                    if !allowed_arm.contains(&key.as_str()) {
                        return Err(format!("unknown key `{key}` in `recorded_arm[{i}]`"));
                    }
                }
                let gate_id = tbl
                    .get("gate_id")
                    .and_then(TomlValue::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| format!("`recorded_arm[{i}]` missing `gate_id`"))?;
                let arm = tbl
                    .get("arm")
                    .and_then(TomlValue::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| format!("`recorded_arm[{i}]` missing `arm`"))?;
                if !seen_arms.insert((gate_id.to_owned(), arm.to_owned())) {
                    return Err(format!(
                        "duplicate `recorded_arm` entry for gate `{gate_id}` arm `{arm}`"
                    ));
                }
                let disp_raw = tbl
                    .get("disposition")
                    .and_then(TomlValue::as_str)
                    .ok_or_else(|| format!("`recorded_arm[{i}]` missing `disposition`"))?;
                let disposition = TestDisposition::parse(disp_raw)?;
                let planted_failed = tbl
                    .get("planted_failed")
                    .and_then(TomlValue::as_bool)
                    .unwrap_or(false);
                let honest_passed = tbl
                    .get("honest_passed")
                    .and_then(TomlValue::as_bool)
                    .unwrap_or(false);
                let recorded_measurement = tbl
                    .get("recorded_measurement")
                    .and_then(TomlValue::as_bool)
                    .unwrap_or(false);
                let claimed_pass_override = match tbl.get("claimed_pass_override") {
                    None => None,
                    Some(v) => Some(v.as_bool().ok_or_else(|| {
                        format!("`recorded_arm[{i}].claimed_pass_override` must be bool")
                    })?),
                };
                recorded_arms
                    .entry(gate_id.to_owned())
                    .or_default()
                    .push(RecordedArm {
                        arm: arm.to_owned(),
                        disposition,
                        planted_failed,
                        honest_passed,
                        recorded_measurement,
                        claimed_pass_override,
                    });
            }
        }
        Ok(Self {
            branch,
            host_isas,
            claimed_capabilities,
            recorded_arms,
        })
    }

    /// Count distinct declared host ISAs.
    #[must_use]
    pub fn distinct_isa_count(&self) -> u32 {
        let set: BTreeSet<&str> = self.host_isas.iter().map(String::as_str).collect();
        set.len() as u32
    }
}

/// Deferred cross-ISA or branch-deferred arm with required provenance (ADR-113; OPEN-SUB-102).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeferredObligation {
    pub gate_id: String,
    pub arm: String,
    pub owner: String,
    pub date: String,
    pub acquisition: String,
}

/// Blocking violation detected by the G-VV-100 phase evaluator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatorViolation {
    pub code: String,
    pub phase: String,
    pub gate_id: String,
    pub detail: String,
}

impl EvaluatorViolation {
    fn new(
        code: impl Into<String>,
        phase: impl Into<String>,
        gate_id: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            phase: phase.into(),
            gate_id: gate_id.into(),
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"code\":{},\"phase\":{},\"gate_id\":{},\"detail\":{}}}",
            jstr(&self.code),
            jstr(&self.phase),
            jstr(&self.gate_id),
            jstr(&self.detail)
        )
    }
}

/// Honest exit status produced by the G-VV-100 phase evaluator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseExitStatus {
    Passed,
    EngineeringCompleteNoEmpiricalGrant,
    Pending,
    Blocked,
}

impl PhaseExitStatus {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "PASSED",
            Self::EngineeringCompleteNoEmpiricalGrant => "ENGINEERING-COMPLETE-NO-EMPIRICAL-GRANT",
            Self::Pending => "PENDING",
            Self::Blocked => "BLOCKED",
        }
    }
}

/// Per-phase output of the G-VV-100 evaluator (ADR-113).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseEvaluation {
    pub phase: String,
    pub evaluated_gates: Vec<String>,
    pub required_arms: BTreeMap<String, Vec<String>>,
    pub deferred_obligations: Vec<DeferredObligation>,
    pub permitted_claims: Vec<String>,
    pub engineering_complete: bool,
    pub empirical_grants: Vec<String>,
    pub exit_status: PhaseExitStatus,
    pub violations: Vec<EvaluatorViolation>,
}

impl PhaseEvaluation {
    #[must_use]
    pub fn to_json(&self) -> String {
        let gates: Vec<String> = self.evaluated_gates.iter().map(|s| jstr(s)).collect();
        let claims: Vec<String> = self.permitted_claims.iter().map(|s| jstr(s)).collect();
        let emp: Vec<String> = self.empirical_grants.iter().map(|s| jstr(s)).collect();
        let defs: Vec<String> = self
            .deferred_obligations
            .iter()
            .map(|d| {
                format!(
                    "{{\"gate_id\":{},\"arm\":{},\"owner\":{},\"date\":{},\"acquisition\":{}}}",
                    jstr(&d.gate_id),
                    jstr(&d.arm),
                    jstr(&d.owner),
                    jstr(&d.date),
                    jstr(&d.acquisition)
                )
            })
            .collect();
        let viols: Vec<String> = self
            .violations
            .iter()
            .map(EvaluatorViolation::to_json)
            .collect();
        format!(
            "{{\"phase\":{},\"exit_status\":{},\"engineering_complete\":{},\"evaluated_gates\":[{}],\"permitted_claims\":[{}],\"empirical_grants\":[{}],\"deferred_obligations\":[{}],\"violations\":[{}]}}",
            jstr(&self.phase),
            jstr(self.exit_status.as_str()),
            self.engineering_complete,
            gates.join(","),
            claims.join(","),
            emp.join(","),
            defs.join(","),
            viols.join(",")
        )
    }
}

/// Full G-VV-100 evaluation report across all phases in a spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationReport {
    pub branch: String,
    pub distinct_isas: u32,
    pub phases: Vec<PhaseEvaluation>,
    pub global_violations: Vec<EvaluatorViolation>,
}

impl EvaluationReport {
    #[must_use]
    pub fn has_blocking_violations(&self) -> bool {
        !self.global_violations.is_empty()
            || self
                .phases
                .iter()
                .any(|p| !p.violations.is_empty() || p.exit_status == PhaseExitStatus::Blocked)
    }

    #[must_use]
    pub fn phase(&self, id: &str) -> Option<&PhaseEvaluation> {
        self.phases.iter().find(|p| p.phase == id)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let ps: Vec<String> = self.phases.iter().map(PhaseEvaluation::to_json).collect();
        let gv: Vec<String> = self
            .global_violations
            .iter()
            .map(EvaluatorViolation::to_json)
            .collect();
        format!(
            "{{\"gate\":\"G-VV-100\",\"branch\":{},\"distinct_isas\":{},\"ok\":{},\"global_violations\":[{}],\"phases\":[{}]}}",
            jstr(&self.branch),
            self.distinct_isas,
            !self.has_blocking_violations(),
            gv.join(","),
            ps.join(",")
        )
    }
}

impl fmt::Display for EvaluationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.has_blocking_violations() {
            "FAIL"
        } else {
            "PASS"
        };
        writeln!(
            f,
            "{status} G-VV-100 (branch={}, distinct_isas={}):",
            self.branch, self.distinct_isas
        )?;
        for v in &self.global_violations {
            writeln!(f, "  BLOCK [{}] {}: {}", v.code, v.gate_id, v.detail)?;
        }
        for p in &self.phases {
            writeln!(
                f,
                "  phase {}: {} (gates={}, deferred={}, claims={}, empirical_grants={}, violations={})",
                p.phase,
                p.exit_status.as_str(),
                p.evaluated_gates.len(),
                p.deferred_obligations.len(),
                p.permitted_claims.len(),
                p.empirical_grants.len(),
                p.violations.len()
            )?;
            for v in &p.violations {
                writeln!(f, "    BLOCK [{}] {}: {}", v.code, v.gate_id, v.detail)?;
            }
        }
        Ok(())
    }
}

/// Evaluate all phases in `spec` against `manifest` (G-VV-100; ADR-113; §54.0 rule 2).
#[must_use]
pub fn evaluate_phases(spec: &PlanSpec, manifest: &HostCoverageManifest) -> EvaluationReport {
    let distinct_isas = manifest.distinct_isa_count();
    let mut global_violations = Vec::new();

    let branch_rec = spec
        .branch_conditions
        .iter()
        .find(|b| b.id == manifest.branch);
    if !spec.branch_conditions.is_empty() && branch_rec.is_none() {
        global_violations.push(EvaluatorViolation::new(
            "G-VV-100/unknown-branch",
            "*",
            &manifest.branch,
            format!("manifest selects unknown branch `{}`", manifest.branch),
        ));
    }
    if let Some(br) = branch_rec
        && distinct_isas < br.requires_min_isas
    {
        global_violations.push(EvaluatorViolation::new(
            "G-VV-100/insufficient-host-isas",
            "*",
            &br.id,
            format!(
                "branch `{}` requires >= {} distinct ISA(s), manifest supplies {distinct_isas}",
                br.id, br.requires_min_isas
            ),
        ));
    }
    if distinct_isas < 2
        && manifest
            .claimed_capabilities
            .iter()
            .any(|c| c == "cross-isa")
    {
        global_violations.push(EvaluatorViolation::new(
            "G-VV-100/cross-isa-claim-on-single-isa",
            "*",
            &manifest.branch,
            "ADR-113: single-ISA manifest cannot claim `cross-isa` capability",
        ));
    }

    let deferred_arm_names: BTreeSet<&str> = branch_rec
        .map(|b| b.defers_arms.iter().map(String::as_str).collect())
        .unwrap_or_default();

    // Collect every phase present in `phase_tables` or referenced by §50 `gate.phase`.
    let mut phase_ids: BTreeSet<&str> = BTreeSet::new();
    for pt in &spec.phase_tables {
        phase_ids.insert(pt.id.as_str());
    }
    for g in &spec.gates {
        phase_ids.insert(g.phase.as_str());
    }

    let mut phases = Vec::with_capacity(phase_ids.len());
    for phase_id in phase_ids {
        phases.push(evaluate_single_phase(
            spec,
            manifest,
            phase_id,
            distinct_isas,
            &deferred_arm_names,
            !global_violations.is_empty(),
        ));
    }

    EvaluationReport {
        branch: manifest.branch.clone(),
        distinct_isas,
        phases,
        global_violations,
    }
}

fn evaluate_single_phase(
    spec: &PlanSpec,
    manifest: &HostCoverageManifest,
    phase_id: &str,
    distinct_isas: u32,
    deferred_arm_names: &BTreeSet<&str>,
    has_global_violations: bool,
) -> PhaseEvaluation {
    // §50-over-§54 rule: every gate due at `phase_id` under §50 (`gate.phase == phase_id`) is
    // evaluated on its applicable arms whether or not §54's acceptance list names it.
    let mut phase_gates: Vec<&GateRecord> =
        spec.gates.iter().filter(|g| g.phase == phase_id).collect();
    phase_gates.sort_by(|a, b| a.id.cmp(&b.id));

    let mut evaluated_gates = Vec::with_capacity(phase_gates.len());
    let mut required_arms: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut deferred_obligations = Vec::new();
    let mut violations = Vec::new();

    let mut any_failed = false;
    let mut any_pending = false;
    let mut passed_gates: BTreeSet<&str> = BTreeSet::new();
    let mut empirically_passed_gates: BTreeSet<&str> = BTreeSet::new();
    let mut has_open_empirical = false;

    for gate in &phase_gates {
        evaluated_gates.push(gate.id.clone());
        let cross_set: BTreeSet<&str> = gate.cross_isa_arms.iter().map(String::as_str).collect();
        let all_arms: Vec<String> =
            if gate.required_arms.is_empty() && gate.cross_isa_arms.is_empty() {
                vec!["default".to_owned()]
            } else {
                let mut union: BTreeSet<String> = gate.required_arms.iter().cloned().collect();
                for c in &gate.cross_isa_arms {
                    union.insert(c.clone());
                }
                union.into_iter().collect()
            };

        let mut active_arms = Vec::new();
        for arm in all_arms {
            let is_cross = cross_set.contains(arm.as_str());
            if is_cross && distinct_isas < 2 {
                if deferred_arm_names.contains(arm.as_str()) {
                    let owner = gate.deferred_owner.as_deref().unwrap_or("").trim();
                    let date = gate.deferred_date.as_deref().unwrap_or("").trim();
                    let acq = gate.deferred_acquisition.as_deref().unwrap_or("").trim();
                    if owner.is_empty() || date.is_empty() || acq.is_empty() {
                        violations.push(EvaluatorViolation::new(
                            "G-VV-100/incomplete-deferred-metadata",
                            phase_id,
                            &gate.id,
                            format!(
                                "deferred cross-ISA arm `{arm}` must name non-empty owner, date, and acquisition (OPEN-SUB-102)"
                            ),
                        ));
                    }
                    deferred_obligations.push(DeferredObligation {
                        gate_id: gate.id.clone(),
                        arm,
                        owner: owner.to_owned(),
                        date: date.to_owned(),
                        acquisition: acq.to_owned(),
                    });
                } else {
                    active_arms.push(arm.clone());
                    violations.push(EvaluatorViolation::new(
                        "G-VV-100/cross-isa-arm-missing-second-isa",
                        phase_id,
                        &gate.id,
                        format!(
                            "AR17: cross-ISA arm `{arm}` is active but only {distinct_isas} ISA(s) exist"
                        ),
                    ));
                }
            } else {
                active_arms.push(arm);
            }
        }
        active_arms.sort();
        required_arms.insert(gate.id.clone(), active_arms.clone());

        // Check gate-level planted coercion overrides (e.g., Pending/NotApplicable -> PASS, or
        // dead honest arm claiming PASS).
        let linked_status = gate
            .status_id
            .as_deref()
            .and_then(|sid| spec.status_records.iter().find(|s| s.id == sid));
        if let Some(ref ov) = gate.claimed_outcome_override
            && (ov == "PASS" || ov == "CriterionMet")
        {
            if !gate.honest_arm_live {
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/dead-honest-arm-counted-live",
                    phase_id,
                    &gate.id,
                    format!(
                        "ADR-113: gate `{}` has dead honest arm and cannot claim `{ov}`",
                        gate.id
                    ),
                ));
            }
            let disp = linked_status.map_or(TestDisposition::Pending, |s| s.test_disposition);
            if matches!(
                disp,
                TestDisposition::Pending | TestDisposition::NotApplicable
            ) {
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/coerced-pending-or-na-to-pass",
                    phase_id,
                    &gate.id,
                    format!(
                        "§54.0 rule 7: `{}` arm cannot coerce to `{ov}`",
                        disp.as_str()
                    ),
                ));
            }
        }

        let recorded_list = manifest
            .recorded_arms
            .get(&gate.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        let mut gate_all_active_passed = true;
        for arm in &active_arms {
            let Some(rec) = recorded_list.iter().find(|r| r.arm == *arm) else {
                // Evaluator NEVER creates a pass from a spec entry alone.
                gate_all_active_passed = false;
                any_pending = true;
                continue;
            };

            if rec.claimed_pass_override == Some(true)
                && matches!(
                    rec.disposition,
                    TestDisposition::Pending | TestDisposition::NotApplicable
                )
            {
                gate_all_active_passed = false;
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/coerced-pending-or-na-to-pass",
                    phase_id,
                    &gate.id,
                    format!(
                        "arm `{arm}` has disposition `{}` and must never coerce to `CriterionMet`/`PASS`",
                        rec.disposition.as_str()
                    ),
                ));
                continue;
            }

            if !gate.honest_arm_live {
                gate_all_active_passed = false;
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/dead-honest-arm-counted-live",
                    phase_id,
                    &gate.id,
                    format!(
                        "ADR-113: gate `{}` has dead honest arm `{arm}` and must never be counted live",
                        gate.id
                    ),
                ));
                continue;
            }

            if !rec.honest_passed
                && (rec.claimed_pass_override == Some(true)
                    || rec.disposition == TestDisposition::CriterionMet)
            {
                gate_all_active_passed = false;
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/dead-honest-arm-counted-live",
                    phase_id,
                    &gate.id,
                    format!(
                        "ADR-113: dead honest arm `{arm}` on `{}` must never be counted live",
                        gate.id
                    ),
                ));
                continue;
            }

            if !rec.recorded_measurement
                && (rec.disposition == TestDisposition::CriterionMet
                    || rec.claimed_pass_override == Some(true))
            {
                gate_all_active_passed = false;
                violations.push(EvaluatorViolation::new(
                    "G-VV-100/unmeasured-pass-attempt",
                    phase_id,
                    &gate.id,
                    format!(
                        "§50.5: arm `{arm}` cannot claim `CriterionMet` without a recorded measurement"
                    ),
                ));
                continue;
            }

            match rec.disposition {
                TestDisposition::CriterionMet => {
                    if !rec.planted_failed {
                        gate_all_active_passed = false;
                        any_failed = true;
                        violations.push(EvaluatorViolation::new(
                            "G-VV-100/dead-planted-arm",
                            phase_id,
                            &gate.id,
                            format!(
                                "CGR-06: arm `{arm}` planted defect did not fail; gate is not two-directionally live"
                            ),
                        ));
                    }
                }
                TestDisposition::CriterionNotMet => {
                    gate_all_active_passed = false;
                    any_failed = true;
                }
                TestDisposition::Pending
                | TestDisposition::NotApplicable
                | TestDisposition::Underpowered
                | TestDisposition::Unavailable
                | TestDisposition::AwaitingAcquisition
                | TestDisposition::OperationallyBlocked => {
                    gate_all_active_passed = false;
                    any_pending = true;
                }
                TestDisposition::Superseded => {
                    gate_all_active_passed = false;
                    any_pending = true;
                }
            }
        }

        if gate_all_active_passed && !active_arms.is_empty() {
            passed_gates.insert(gate.id.as_str());
            if gate.empirical_test.is_empty() {
                empirically_passed_gates.insert(gate.id.as_str());
            } else {
                // Empirical test is met ONLY if linked status_record is explicitly CriterionMet
                // with recorded measurement and non-empty evidence.
                let emp_ok = linked_status.is_some_and(|s| {
                    s.test_disposition == TestDisposition::CriterionMet
                        && !s.evidence.trim().is_empty()
                }) && spec
                    .required_evidence
                    .iter()
                    .filter(|e| e.subject_id == gate.id)
                    .all(|e| e.recorded);
                if emp_ok {
                    empirically_passed_gates.insert(gate.id.as_str());
                } else {
                    has_open_empirical = true;
                }
            }
        }
    }

    let blocked = has_global_violations || !violations.is_empty() || any_failed;
    let engineering_complete = !blocked && !any_pending && !phase_gates.is_empty();

    let mut permitted_claims: BTreeSet<String> = BTreeSet::new();
    let mut empirical_grants: BTreeSet<String> = BTreeSet::new();

    if engineering_complete {
        let effect_map: BTreeMap<&str, _> = spec
            .allowed_claim_effects
            .iter()
            .map(|e| (e.id.as_str(), e))
            .collect();
        // Non-empirical engineering claim effects on passed gates (respecting ISA & empirical caps).
        for gate in &phase_gates {
            if passed_gates.contains(gate.id.as_str()) {
                for eff_id in &gate.engineering_claim_effects {
                    let allowed = effect_map
                        .get(eff_id.as_str())
                        .is_none_or(|e| !e.empirical && e.requires_min_isas <= distinct_isas);
                    if allowed {
                        permitted_claims.insert(eff_id.clone());
                    }
                }
            }
        }
        // Registry `allowed_claim_effects`: filter by ISA coverage and empirical readiness.
        for eff in &spec.allowed_claim_effects {
            if eff.requires_min_isas > distinct_isas {
                continue;
            }
            if eff.requires_gates.is_empty() {
                continue;
            }
            let all_in_phase = eff
                .requires_gates
                .iter()
                .all(|gid| passed_gates.contains(gid.as_str()));
            if !all_in_phase {
                continue;
            }
            if eff.empirical {
                let emp_ready = eff
                    .requires_gates
                    .iter()
                    .all(|gid| empirically_passed_gates.contains(gid.as_str()));
                if emp_ready {
                    permitted_claims.insert(eff.id.clone());
                    empirical_grants.insert(eff.id.clone());
                }
            } else {
                permitted_claims.insert(eff.id.clone());
            }
        }
    }

    let exit_status = if blocked {
        PhaseExitStatus::Blocked
    } else if any_pending || phase_gates.is_empty() {
        PhaseExitStatus::Pending
    } else if has_open_empirical {
        PhaseExitStatus::EngineeringCompleteNoEmpiricalGrant
    } else {
        PhaseExitStatus::Passed
    };

    deferred_obligations.sort();
    PhaseEvaluation {
        phase: phase_id.to_owned(),
        evaluated_gates,
        required_arms,
        deferred_obligations,
        permitted_claims: permitted_claims.into_iter().collect(),
        engineering_complete,
        empirical_grants: empirical_grants.into_iter().collect(),
        exit_status,
        violations,
    }
}

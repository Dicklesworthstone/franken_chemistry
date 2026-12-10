//! §54.0 rule 7 single-vocabulary status records, fallback-as-policy, and §50.0 rendering
//! (BD-600.03; ADR-114, ADR-117; R6X review, ED-21; R7 review).
//!
//! Reuses the single `TestDisposition` / `ScientificConclusion` / `PortfolioAction` enums from
//! `crate::loc::thresholds` so no second outcome lattice exists anywhere in `xtask`.

use std::collections::BTreeMap;

use crate::registry_toml::TomlValue;

pub use crate::loc::thresholds::{
    PortfolioAction, ScientificConclusion, TestDisposition, VALID_ACTIONS, VALID_CONCLUSIONS,
    VALID_DISPOSITIONS,
};

/// Forbidden key names representing a merged or second outcome lattice (§54.0 rule 7).
pub const FORBIDDEN_LATTICE_KEYS: &[&str] = &[
    "status",
    "outcome_lattice",
    "gate_status",
    "kill_status",
    "verdict",
    "pass_fail",
    "result_state",
    "outcome_enum",
];

/// Six-tuple scope binding every gate, kill, and branch status record (§54.0 rule 7).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatusScope {
    pub hypothesis: String,
    pub operation: String,
    pub material_family: String,
    pub observable: String,
    pub domain: String,
    pub intended_use: String,
}

impl StatusScope {
    /// Validate that all six scope components are non-empty.
    ///
    /// # Errors
    /// Names the first blank scope component.
    pub fn validate(&self) -> Result<(), String> {
        for (name, val) in [
            ("scope.hypothesis", &self.hypothesis),
            ("scope.operation", &self.operation),
            ("scope.material_family", &self.material_family),
            ("scope.observable", &self.observable),
            ("scope.domain", &self.domain),
            ("scope.intended_use", &self.intended_use),
        ] {
            if val.trim().is_empty() {
                return Err(format!("status record missing required `{name}`"));
            }
        }
        Ok(())
    }
}

/// Kill-record governance class separating measured misses from unmeasured deadline kills (E036, D-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KillRecordKind {
    MeasuredMiss,
    UnmeasuredKilled,
}

impl KillRecordKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MeasuredMiss => "MEASURED-MISS",
            Self::UnmeasuredKilled => "UNMEASURED-KILLED",
        }
    }

    /// Parse `"MEASURED-MISS"` or `"UNMEASURED-KILLED"`.
    ///
    /// # Errors
    /// Fails on any unknown kill kind string.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "MEASURED-MISS" => Ok(Self::MeasuredMiss),
            "UNMEASURED-KILLED" => Ok(Self::UnmeasuredKilled),
            _ => Err(format!(
                "invalid kill_kind `{raw}` (expected `MEASURED-MISS` or `UNMEASURED-KILLED`)"
            )),
        }
    }
}

/// Fallback portfolio action used by §51.1 fallback-as-policy before a registered policy exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FallbackAction {
    Stop,
    Shelve,
}

impl FallbackAction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "Stop",
            Self::Shelve => "Shelve",
        }
    }

    #[must_use]
    pub const fn into_portfolio_action(self) -> PortfolioAction {
        match self {
            Self::Stop => PortfolioAction::Stop,
            Self::Shelve => PortfolioAction::Shelve,
        }
    }

    /// Parse `"Stop"` or `"Shelve"`.
    ///
    /// # Errors
    /// Fails for any other string.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "Stop" => Ok(Self::Stop),
            "Shelve" => Ok(Self::Shelve),
            _ => Err(format!(
                "invalid fallback_action `{raw}` (expected `Stop` or `Shelve`)"
            )),
        }
    }
}

/// Normative §54.0 rule 7 status record: three separate fields with evidence and six-tuple scope.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StatusRecord {
    pub id: String,
    pub subject_id: String,
    pub evidence: String,
    pub scope: StatusScope,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub kill_kind: Option<KillRecordKind>,
    pub conclusion_rule: Option<String>,
    pub reopen_conditions: Option<String>,
}

/// Reject any table carrying a forbidden merged or second outcome-lattice key (§54.0 rule 7).
///
/// # Errors
/// Returns the offending key name and violation message.
pub fn reject_second_outcome_lattice(
    table: &BTreeMap<String, TomlValue>,
) -> Result<(), (&'static str, String)> {
    for &key in FORBIDDEN_LATTICE_KEYS {
        if table.contains_key(key) {
            return Err((
                key,
                format!(
                    "forbidden second outcome lattice key `{key}`: §54.0 rule 7 requires three separate fields (`test_disposition`, `scientific_conclusion`, `portfolio_action`)"
                ),
            ));
        }
    }
    Ok(())
}

/// Validate a [`StatusRecord`] against all §54.0 rule 7 invariants, returning the exact offending
/// field name on failure so callers can report `(file, line, field)`.
///
/// # Errors
/// Returns `(field_name, message)` naming the failing field and rule.
pub fn validate_status_record_with_field(rec: &StatusRecord) -> Result<(), (&'static str, String)> {
    if rec.id.trim().is_empty() {
        return Err(("id", "status record `id` must be non-empty".to_owned()));
    }
    if rec.subject_id.trim().is_empty() {
        return Err((
            "subject_id",
            format!("status `{}`: `subject_id` must be non-empty", rec.id),
        ));
    }
    rec.scope
        .validate()
        .map_err(|e| ("scope", format!("status `{}`: {e}", rec.id)))?;

    if let Some(kk) = rec.kill_kind {
        match kk {
            KillRecordKind::MeasuredMiss => {
                if rec.test_disposition != TestDisposition::CriterionNotMet {
                    return Err((
                        "test_disposition",
                        format!(
                            "status `{}`: `MEASURED-MISS` requires test_disposition=`CriterionNotMet`, got `{}`",
                            rec.id,
                            rec.test_disposition.as_str()
                        ),
                    ));
                }
                if rec.evidence.trim().is_empty() {
                    return Err((
                        "evidence",
                        format!(
                            "status `{}`: `MEASURED-MISS` requires a non-empty recorded measurement in `evidence` (§56.7 item 5)",
                            rec.id
                        ),
                    ));
                }
            }
            KillRecordKind::UnmeasuredKilled => {
                let valid = matches!(
                    rec.test_disposition,
                    TestDisposition::Underpowered
                        | TestDisposition::Unavailable
                        | TestDisposition::AwaitingAcquisition
                        | TestDisposition::OperationallyBlocked
                );
                if !valid {
                    return Err((
                        "test_disposition",
                        format!(
                            "status `{}`: `UNMEASURED-KILLED` requires one of Underpowered|Unavailable|AwaitingAcquisition|OperationallyBlocked, never `{}`",
                            rec.id,
                            rec.test_disposition.as_str()
                        ),
                    ));
                }
            }
        }
    }

    match rec.scientific_conclusion {
        ScientificConclusion::Inconclusive => {}
        ScientificConclusion::EvidenceOfNoMaterialBenefit => {
            let rule = rec.conclusion_rule.as_deref().unwrap_or("").trim();
            if rule.is_empty() || rec.evidence.trim().is_empty() {
                return Err((
                    "conclusion_rule",
                    format!(
                        "status `{}`: `EvidenceOfNoMaterialBenefit` requires non-empty `evidence` and `conclusion_rule` naming a registered equivalence/upper-effect/futility bound",
                        rec.id
                    ),
                ));
            }
            let lower = rule.to_ascii_lowercase();
            if (lower.contains("power calculation") || lower.contains("planned power"))
                && !lower.contains("observed")
            {
                return Err((
                    "conclusion_rule",
                    format!(
                        "status `{}`: `EvidenceOfNoMaterialBenefit` cannot rely on a pre-experiment power calculation alone",
                        rec.id
                    ),
                ));
            }
        }
        ScientificConclusion::CounterexampleFound => {
            if rec
                .conclusion_rule
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
                || rec.evidence.trim().is_empty()
            {
                return Err((
                    "conclusion_rule",
                    format!(
                        "status `{}`: `CounterexampleFound` requires non-empty `evidence` and `conclusion_rule` naming the witnessed violation",
                        rec.id
                    ),
                ));
            }
        }
        ScientificConclusion::Disproven => {
            if rec
                .conclusion_rule
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
                || rec.evidence.trim().is_empty()
            {
                return Err((
                    "conclusion_rule",
                    format!(
                        "status `{}`: `Disproven` requires non-empty `evidence` and `conclusion_rule` naming the scoped hypothesis and refuting observation",
                        rec.id
                    ),
                ));
            }
        }
    }

    if matches!(
        rec.portfolio_action,
        PortfolioAction::Shelve | PortfolioAction::Reopen
    ) && rec
        .reopen_conditions
        .as_deref()
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        return Err((
            "reopen_conditions",
            format!(
                "status `{}`: portfolio_action `{}` requires non-empty `reopen_conditions`",
                rec.id,
                rec.portfolio_action.as_str()
            ),
        ));
    }

    Ok(())
}

/// Validate a [`StatusRecord`] against all §54.0 rule 7 invariants (BD-600.03).
///
/// # Errors
/// Returns a descriptive violation naming the failing field and rule.
pub fn validate_status_record(rec: &StatusRecord) -> Result<(), String> {
    validate_status_record_with_field(rec).map_err(|(_, msg)| msg)
}

/// Resolve the effective `PortfolioAction` for a kill under the §54.0 rule 7 fallback-as-policy
/// rule (beads PRP / BD-600.03 item 4):
/// - When a registered policy supplies `registered_action`, that action governs.
/// - Otherwise, the kill's §51.1 fallback governs: `Continue` when unfired, or `Stop` / `Shelve`
///   (requiring non-empty `reentry_criteria` for `Shelve`) when fired.
///
/// # Errors
/// Fails when a fired `Shelve` fallback lacks `reentry_criteria`.
pub fn resolve_kill_action(
    fallback_action: FallbackAction,
    reentry_criteria: Option<&str>,
    registered_policy: Option<&str>,
    registered_action: Option<PortfolioAction>,
    fired: bool,
) -> Result<PortfolioAction, String> {
    if registered_policy.is_some_and(|p| !p.trim().is_empty())
        && let Some(action) = registered_action
    {
        return Ok(action);
    }
    if !fired {
        return Ok(PortfolioAction::Continue);
    }
    if fallback_action == FallbackAction::Shelve && reentry_criteria.unwrap_or("").trim().is_empty()
    {
        return Err(
            "fired kill with `Shelve` fallback requires non-empty `reentry_criteria` (§54.9)"
                .to_owned(),
        );
    }
    Ok(fallback_action.into_portfolio_action())
}

/// Validate a kill's recorded [`PortfolioAction`] when no registered decision policy exists
/// (§54.0 rule 7 fallback-as-policy; `BD-610.02`):
/// - Fired kills without a registered policy must record their §51.1 fallback's action
///   (`Stop`, or `Shelve` with non-empty `reentry_criteria`); `Continue` or `None` is rejected.
/// - Unfired kills without a registered policy must record `Continue`; `Stop`/`Shelve`/`None`
///   is rejected.
///
/// # Errors
/// Returns a message naming the kill ID, `portfolio_action`, and expected action.
pub fn validate_kill_policy_action(
    kill_id: &str,
    fallback_action: FallbackAction,
    reentry_criteria: Option<&str>,
    registered_policy: Option<&str>,
    fired: bool,
    recorded_action: Option<PortfolioAction>,
) -> Result<(), String> {
    let Some(actual) = recorded_action else {
        return Err(format!(
            "kill `{kill_id}`: missing `portfolio_action` (empty action is rejected under §54.0 rule 7)"
        ));
    };
    if registered_policy.is_some_and(|p| !p.trim().is_empty()) {
        return Ok(());
    }
    let expected = resolve_kill_action(fallback_action, reentry_criteria, None, None, fired)?;
    if actual != expected {
        return Err(format!(
            "kill `{kill_id}` (no registered policy, fired={fired}): `portfolio_action` must be `{}` from §51.1 fallback, got `{}`",
            expected.as_str(),
            actual.as_str()
        ));
    }
    Ok(())
}

/// Render §50.0's `PASS` / `PENDING` / disposition label directly from §54.0 rule 7's
/// `TestDisposition` — never a separate outcome lattice.
#[must_use]
pub const fn render_50_0_status(disp: TestDisposition) -> &'static str {
    match disp {
        TestDisposition::CriterionMet => "PASS",
        TestDisposition::CriterionNotMet => "FAIL",
        TestDisposition::Pending => "PENDING",
        TestDisposition::NotApplicable => "NOT-APPLICABLE",
        TestDisposition::Underpowered => "UNDERPOWERED",
        TestDisposition::Unavailable => "UNAVAILABLE",
        TestDisposition::AwaitingAcquisition => "AWAITING-ACQUISITION",
        TestDisposition::OperationallyBlocked => "OPERATIONALLY-BLOCKED",
        TestDisposition::Superseded => "SUPERSEDED",
    }
}

/// True ONLY for `CriterionMet`; `Pending` and `NotApplicable` NEVER coerce to pass.
#[must_use]
pub const fn is_criterion_met(disp: TestDisposition) -> bool {
    matches!(disp, TestDisposition::CriterionMet)
}

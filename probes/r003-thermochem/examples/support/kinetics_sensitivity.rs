#![forbid(unsafe_code)]
//! FW-52.05: bounded, local Arrhenius-prefactor sensitivities.
//!
//! The caller supplies one unperturbed observation and an evaluator for the
//! selected reaction with its complete prefactor multiplied by a given factor.
//! Reversible channels must keep their thermodynamic reverse-rate relation;
//! falloff channels must scale both low- and high-pressure prefactors.
//!
//! Four fresh runs per channel estimate S = (A/Q) dQ/dA at relative steps 0.01
//! and 0.005. This is a local finite-difference diagnostic, not a statistical
//! uncertainty, an empirical grant, or a certified derivative enclosure.
//! A finite-horizon ignition/nonignition switch is distinguished from failed
//! integration and from finite values that fail the step-size check. A zero
//! sampled difference is not proof that the physical outcome is insensitive.
//!
//! The wall cap is cooperative: the caller must also pass the shared deadline
//! into its solver. This module checks before and after every synchronous call.

use std::collections::BTreeSet;
use std::fmt;
use std::time::Instant;

pub const EPSILON: f64 = 0.01;
pub const MAX_RELATIVE_CHANGE: f64 = 0.05;
pub const MAX_REACTIONS: usize = 512;
pub const MAX_EVALUATIONS: usize = 4 * MAX_REACTIONS;
pub const KIND: &str = "local_parametric_sensitivity";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Observation {
    /// A finite nonnegative endpoint; zero has no logarithmic sensitivity.
    Value(f64),
    /// The declared ignition criterion was not reached within the same horizon.
    /// Never use this for failed or prematurely stopped integration.
    NotIgnited,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluationFailure {
    pub code: String,
    pub message: String,
}

impl EvaluationFailure {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SensitivityControl {
    pub max_evaluations: usize,
    pub max_wall_s: f64,
    pub as_confidence_interval: bool,
}

impl Default for SensitivityControl {
    fn default() -> Self {
        Self {
            max_evaluations: MAX_EVALUATIONS,
            max_wall_s: 240.0,
            as_confidence_interval: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SensitivityError {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl fmt::Display for SensitivityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for SensitivityError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensitivityStatus {
    Converged,
    /// Finite outcomes disagree between the two steps. This alone does not
    /// identify a physical cliff: solver and sampling errors may also cause it.
    StepSizeUnstable,
    /// At least one successfully completed run ignited and one did not within
    /// the horizon. This does not prove a mathematical discontinuity at infinity.
    CliffDiscontinuity,
    NoIgnition,
    ZeroObservable,
    EvaluationFailed,
    /// Normalized differences overflowed or lost a nonzero change to underflow.
    NumericalResolution,
}

impl SensitivityStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Converged => "converged",
            Self::StepSizeUnstable => "step_size_unstable",
            Self::CliffDiscontinuity => "CLIFF_DISCONTINUITY",
            Self::NoIgnition => "no_ignition_within_horizon",
            Self::ZeroObservable => "zero_observable",
            Self::EvaluationFailed => "evaluation_failed",
            Self::NumericalResolution => "numerical_resolution",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Perturbation {
    pub multiplier: f64,
    pub result: Result<Observation, EvaluationFailure>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SensitivityRow {
    /// Index in the supplied selection, not necessarily in the full mechanism.
    pub reaction_index: usize,
    pub reaction_id: String,
    pub status: SensitivityStatus,
    /// Only the converged half-step estimate is eligible for ranking.
    pub sensitivity: Option<f64>,
    pub coarse: Option<f64>,
    pub fine: Option<f64>,
    /// |S(eps)-S(eps/2)| / max(|S(eps)|, |S(eps/2)|); zero when both vanish.
    pub relative_change: Option<f64>,
    /// Evaluation order: +eps, -eps, +eps/2, -eps/2.
    pub perturbations: Vec<Perturbation>,
    /// One-based order among converged channels, greatest |S| first.
    pub rank: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SensitivityReport {
    pub kind: &'static str,
    pub baseline: Observation,
    pub epsilon: f64,
    pub relative_tolerance: f64,
    pub evaluations: usize,
    pub elapsed_s: f64,
    /// Preserves the caller's reaction selection order.
    pub rows: Vec<SensitivityRow>,
    /// Row indices ordered by |S|, with reaction-ID lexical tie breaking.
    pub ranking: Vec<usize>,
}

fn invalid(message: impl Into<String>) -> SensitivityError {
    SensitivityError {
        code: "FCHEM-CLM-INVALID-AMOUNT",
        message: message.into(),
        remediation: "Supply 1..=512 unique nonblank reaction IDs, a finite nonnegative baseline or an honestly censored ignition observation, and positive bounded evaluation and wall budgets.",
    }
}

fn budget(message: impl Into<String>) -> SensitivityError {
    SensitivityError {
        code: "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
        message: message.into(),
        remediation: "Select fewer channels or cheaper supported reactor controls within the declared shared budget; incomplete runs cannot be reported as nonignition or as a completed sensitivity analysis.",
    }
}

fn validate_observation(value: Observation) -> Result<Observation, EvaluationFailure> {
    match value {
        Observation::Value(q) if !q.is_finite() => Err(EvaluationFailure::new(
            "FCHEM-NUM-NONFINITE",
            "the endpoint is nonfinite; it cannot be used in a logarithmic sensitivity",
        )),
        Observation::Value(q) if q < 0.0 => Err(EvaluationFailure::new(
            "FCHEM-CLM-INVALID-AMOUNT",
            "the selected endpoint must be nonnegative",
        )),
        _ => Ok(value),
    }
}

fn central(base: f64, plus: f64, minus: f64, epsilon: f64) -> Option<f64> {
    // Nonnegative finite plus/minus cannot overflow their subtraction.
    // Dividing before multiplying by 1/(2 eps) avoids overflowing 2 eps Q.
    let difference = plus - minus;
    let sensitivity = (difference / base) / (2.0 * epsilon);
    if sensitivity.is_finite() && (difference == 0.0 || sensitivity != 0.0) {
        Some(sensitivity)
    } else {
        None
    }
}

fn summarize(row: &mut SensitivityRow, baseline: Observation) {
    // A numerical failure takes precedence over any apparent ignition switch.
    if row.perturbations.iter().any(|run| run.result.is_err()) {
        row.status = SensitivityStatus::EvaluationFailed;
        return;
    }
    let observations = std::iter::once(baseline)
        .chain(
            row.perturbations
                .iter()
                .filter_map(|run| run.result.as_ref().ok().copied()),
        )
        .collect::<Vec<_>>();
    if observations
        .iter()
        .any(|q| matches!(q, Observation::Value(v) if *v == 0.0))
    {
        row.status = SensitivityStatus::ZeroObservable;
        return;
    }
    let censored = observations
        .iter()
        .filter(|q| matches!(q, Observation::NotIgnited))
        .count();
    if censored == observations.len() {
        row.status = SensitivityStatus::NoIgnition;
        return;
    }
    if censored > 0 {
        row.status = SensitivityStatus::CliffDiscontinuity;
        return;
    }
    let values = observations
        .iter()
        .filter_map(|q| match q {
            Observation::Value(value) => Some(*value),
            Observation::NotIgnited => None,
        })
        .collect::<Vec<_>>();
    let (Some(coarse), Some(fine)) = (
        central(values[0], values[1], values[2], EPSILON),
        central(values[0], values[3], values[4], EPSILON / 2.0),
    ) else {
        row.status = SensitivityStatus::NumericalResolution;
        return;
    };
    // Normalize before subtraction so opposite finite estimates near f64::MAX
    // cannot overflow the agreement diagnostic.
    let scale = coarse.abs().max(fine.abs());
    let relative_change = if scale == 0.0 {
        0.0
    } else {
        (coarse / scale - fine / scale).abs()
    };
    row.coarse = Some(coarse);
    row.fine = Some(fine);
    row.relative_change = Some(relative_change);
    if relative_change <= MAX_RELATIVE_CHANGE {
        row.status = SensitivityStatus::Converged;
        row.sensitivity = Some(fine);
    } else {
        row.status = SensitivityStatus::StepSizeUnstable;
    }
}

/// Analyze one fixed QoI at one fixed input state and horizon.
///
/// The callback receives the index in reaction_ids and an absolute multiplier
/// relative to the unmodified mechanism. It must start every run from the same
/// initial state, never compound perturbations, and preserve the solver failures.
/// The supplied baseline must be from that same unmodified run.
///
/// The scalar interface deliberately has no parameter covariance or uncertainty
/// calibration. Requests for confidence intervals always refuse before any run.
pub fn analyze<F>(
    reaction_ids: &[String],
    baseline: Observation,
    control: SensitivityControl,
    mut evaluate: F,
) -> Result<SensitivityReport, SensitivityError>
where
    F: FnMut(usize, f64) -> Result<Observation, EvaluationFailure>,
{
    if control.as_confidence_interval {
        return Err(SensitivityError {
            code: "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL",
            message: "local Arrhenius sensitivities alone cannot produce a calibrated confidence interval".into(),
            remediation: "Retain the local_parametric_sensitivity label. Obtain parameter covariance and a justified sampling/measurement model through an uncertainty workflow before requesting statistical uncertainty.",
        });
    }
    if reaction_ids.is_empty() || reaction_ids.len() > MAX_REACTIONS {
        return Err(invalid("sensitivity requires 1..=512 selected reactions"));
    }
    let mut unique = BTreeSet::new();
    for id in reaction_ids {
        if id.trim().is_empty()
            || id.len() > 512
            || id.chars().any(char::is_control)
            || !unique.insert(id)
        {
            return Err(invalid(
                "reaction IDs must be nonblank, unique, at most 512 bytes, and contain no control characters",
            ));
        }
    }
    validate_observation(baseline).map_err(|error| invalid(error.message))?;
    if control.max_evaluations == 0
        || control.max_evaluations > MAX_EVALUATIONS
        || !control.max_wall_s.is_finite()
        || control.max_wall_s <= 0.0
        || control.max_wall_s > 3600.0
    {
        return Err(invalid(
            "sensitivity budgets require 1..=2048 evaluations and 0 < max_wall_s <= 3600",
        ));
    }
    let zero_baseline = matches!(baseline, Observation::Value(value) if value == 0.0);
    let required = if zero_baseline {
        0
    } else {
        reaction_ids.len() * 4
    };
    if required > control.max_evaluations {
        return Err(budget(format!(
            "{required} perturbation runs exceed the declared {}-evaluation budget",
            control.max_evaluations,
        )));
    }

    let started = Instant::now();
    let mut rows = Vec::with_capacity(reaction_ids.len());
    let mut evaluations = 0;
    for (reaction_index, reaction_id) in reaction_ids.iter().enumerate() {
        let mut row = SensitivityRow {
            reaction_index,
            reaction_id: reaction_id.clone(),
            status: SensitivityStatus::ZeroObservable,
            sensitivity: None,
            coarse: None,
            fine: None,
            relative_change: None,
            perturbations: Vec::with_capacity(4),
            rank: None,
        };
        if !zero_baseline {
            for multiplier in [
                1.0 + EPSILON,
                1.0 - EPSILON,
                1.0 + EPSILON / 2.0,
                1.0 - EPSILON / 2.0,
            ] {
                if started.elapsed().as_secs_f64() >= control.max_wall_s {
                    return Err(budget(format!(
                        "sensitivity wall budget exhausted after {evaluations} perturbation runs"
                    )));
                }
                let result = evaluate(reaction_index, multiplier).and_then(validate_observation);
                evaluations += 1;
                if started.elapsed().as_secs_f64() >= control.max_wall_s {
                    return Err(budget(format!(
                        "sensitivity wall budget exhausted after {evaluations} perturbation runs"
                    )));
                }
                row.perturbations.push(Perturbation { multiplier, result });
            }
            summarize(&mut row, baseline);
        }
        rows.push(row);
    }
    let mut ranking = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| row.sensitivity.map(|_| index))
        .collect::<Vec<_>>();
    ranking.sort_by(|&left, &right| {
        let a = rows[left].sensitivity.unwrap_or(0.0).abs();
        let b = rows[right].sensitivity.unwrap_or(0.0).abs();
        b.total_cmp(&a)
            .then_with(|| rows[left].reaction_id.cmp(&rows[right].reaction_id))
    });
    for (rank, &index) in ranking.iter().enumerate() {
        rows[index].rank = Some(rank + 1);
    }
    Ok(SensitivityReport {
        kind: KIND,
        baseline,
        epsilon: EPSILON,
        relative_tolerance: MAX_RELATIVE_CHANGE,
        evaluations,
        elapsed_s: started.elapsed().as_secs_f64(),
        rows,
        ranking,
    })
}

fn json_quote(value: &str) -> String {
    use std::fmt::Write as _;
    let mut output = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

fn json_number(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        // analyze() never issues nonfinite results. Keep JSON well formed even
        // if a caller manually constructs or mutates a public report.
        "null".to_owned()
    }
}

fn json_optional_number(value: Option<f64>) -> String {
    value.map_or_else(|| "null".to_owned(), json_number)
}

fn observation_json(observation: Observation) -> String {
    match observation {
        Observation::Value(value) => {
            format!("{{\"outcome\":\"value\",\"value\":{}}}", json_number(value))
        }
        Observation::NotIgnited => {
            "{\"outcome\":\"not_ignited_within_horizon\",\"value\":null}".to_owned()
        }
    }
}

impl SensitivityReport {
    /// Complete diagnostics as a self-contained JSON object. Values with no
    /// defined or converged sensitivity are null, never substituted zeros.
    pub fn to_json(&self) -> String {
        let rows = self.rows.iter().map(|row| {
            let perturbations = row.perturbations.iter().map(|run| {
                let result = match &run.result {
                    Ok(value) => observation_json(*value),
                    Err(error) => format!(
                        "{{\"outcome\":\"evaluation_failed\",\"error\":{{\"code\":{},\"message\":{}}}}}",
                        json_quote(&error.code),
                        json_quote(&error.message),
                    ),
                };
                format!("{{\"multiplier\":{},\"result\":{result}}}", json_number(run.multiplier))
            }).collect::<Vec<_>>().join(",");
            let rank = row.rank.map_or_else(|| "null".to_owned(), |rank| rank.to_string());
            format!(
                "{{\"reaction_index\":{},\"reaction_id\":{},\"status\":{},\"sensitivity\":{},\"coarse\":{},\"fine\":{},\"relative_change\":{},\"rank\":{rank},\"perturbations\":[{perturbations}]}}",
                row.reaction_index,
                json_quote(&row.reaction_id),
                json_quote(row.status.as_str()),
                json_optional_number(row.sensitivity),
                json_optional_number(row.coarse),
                json_optional_number(row.fine),
                json_optional_number(row.relative_change),
            )
        }).collect::<Vec<_>>().join(",");
        let ranking = self
            .ranking
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",");
        format!(
            concat!(
                "{{\"schema\":\"fchem.kinetics.sensitivity.v1\",\"kind\":{},",
                "\"statistical_uncertainty\":false,\"admitted\":false,\"grants\":[],",
                "\"sensitivity_units\":\"1\",\"method\":\"central prefactor finite differences normalized by the unperturbed Q; half-step estimate ranked only after the relative agreement check\",",
                "\"cliff_semantics\":\"successful ignition/nonignition switch within the fixed observation horizon; not an integration failure or proof of an infinite-time discontinuity\",",
                "\"zero_semantics\":\"a zero sampled difference does not prove physical insensitivity\",",
                "\"baseline\":{},\"epsilon\":{},\"half_epsilon\":{},",
                "\"relative_tolerance\":{},\"evaluations\":{},\"elapsed_s\":{},",
                "\"rows\":[{}],\"ranking\":[{}]}}"
            ),
            json_quote(self.kind),
            observation_json(self.baseline),
            json_number(self.epsilon),
            json_number(self.epsilon / 2.0),
            json_number(self.relative_tolerance),
            self.evaluations,
            json_number(self.elapsed_s),
            rows,
            ranking,
        )
    }
}

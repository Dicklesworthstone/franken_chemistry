//! Gate-kind declarer validation, CGR-80 OC-record registration (PD-185b), sealed-seed OC-envelope
//! driver, and candidate-bound `gate_evidence` binding verification (BD-505.01, .03, .04, .06, .07;
//! plan §48.2, §48.10 CGR-80, §48.13, §50.0).

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::binomial::{
    CountOracle, ExactProb, exact_ge_tail, exact_le_tail, exact_lower_tail, exact_upper_tail,
};
use super::register::GateLine;
use super::tolerances::{Semantics, TolKey, ToleranceFile};
use super::toml::{self, Value};
use super::{FixtureRef, GateId, GateKind, Prob, SamplerDiagnostic, SlowObservable};
use crate::harness::log::{b3, json_str};

/// Committed OC-record schema (`registries/oc/*.toml`).
pub const OC_RECORD_SCHEMA: &str = "franken-chemistry-oc-record-v1";
/// Envelope receipt schema.
pub const ENVELOPE_RECEIPT_SCHEMA: &str = "franken-chemistry-oc-envelope-receipt-v1";
/// Candidate-bound `gate_evidence` record schema (BD-063 / §50.0 form).
pub const GATE_EVIDENCE_SCHEMA: &str = "franken-chemistry-gate-evidence-v1";

/// The four pass-rule classes in §48.2's gate-kind table (BD-505.01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassRuleClass {
    /// Residual <= bound on every input (identity, conservation, schema, lint, refusal).
    ExactOrBoundedResidual,
    /// Asymptotic-range refinement fit (§48.4) or convergence order/rate/limit.
    AsymptoticRefinementFit,
    /// Agreement with measured data under §10.5 and §25 designs.
    MeasuredDataValidation,
    /// Property of a randomized algorithm or statistical test judged by an OC envelope.
    StochasticEnvelope,
}

impl PassRuleClass {
    /// Expected `GateKind` register tag per §48.2's table.
    #[must_use]
    pub const fn expected_kind_tag(self) -> &'static str {
        match self {
            PassRuleClass::ExactOrBoundedResidual => "DeterministicInvariant",
            PassRuleClass::AsymptoticRefinementFit => "NumericalConvergence",
            PassRuleClass::MeasuredDataValidation => "EmpiricalValidation",
            PassRuleClass::StochasticEnvelope => "StochasticOperatingCharacteristic",
        }
    }
}

/// How an asymptotic scaling check (such as SE ∝ t^(-1/2)) is tested (§48.2; BD-505.03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalingTestMode {
    /// Expectation or distributional test over independent seeds (admitted).
    ExpectationOrDistributional,
    /// Gate has no asymptotic-scaling clause (admitted).
    NotApplicable,
    /// Fixed observed ratio on one run (refused by §48.2 / BD-505.03).
    FixedObservedRatio,
}

/// Registration and validation errors for CGR-80 (`INV-VV-80`, `PD-185b`, `BD-505`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OcError {
    /// Declared `GateKind` contradicts the gate's §48.2 pass rule.
    KindContradictsPassRule {
        /// Gate id.
        gate: GateId,
        /// Declared kind tag.
        declared: String,
        /// Expected kind tag from pass rule.
        expected: &'static str,
    },
    /// A gate's `GateKind` was declared outside its single register row (`registers/gates.txt`).
    DuplicateDeclarationSite {
        /// Gate id.
        gate: GateId,
        /// Second site naming the gate.
        site: String,
    },
    /// `PD-185b`: a stochastic gate written as "every honest run passes" (`accept_max_honest_failures == 0`
    /// with nontrivial failure probability or `every_honest_run_must_pass = true`).
    Pd185bEveryHonestRunPasses {
        /// Gate id.
        gate: String,
        /// Detail including exact all-pass probability.
        detail: String,
    },
    /// Missing or empty required OC registration parameter.
    MissingParameter {
        /// Gate id.
        gate: String,
        /// Missing parameter name.
        parameter: &'static str,
    },
    /// Scaling check written as a fixed observed ratio (forbidden by §48.2).
    FixedRatioScalingRefused {
        /// Gate id.
        gate: String,
    },
    /// Near-null planted alternative (e.g. 0.03 passing `<= 11/500` w.p. 0.181) is not a valid planted arm (R5 review).
    NearNullPlantedAlternative {
        /// Gate id.
        gate: String,
        /// Alternative rate.
        alternative_rate: String,
        /// Exact pass probability at the honest cutoff.
        pass_prob_display: String,
    },
    /// Cutoff fails exact binomial bound for the declared null or power rate.
    BinomialBoundViolated {
        /// Gate id.
        gate: String,
        /// Detail.
        detail: String,
    },
    /// Tolerance-file entry missing, non-statistical, or inconsistent with the OC record.
    ToleranceMismatch {
        /// Gate id.
        gate: String,
        /// Detail.
        detail: String,
    },
    /// Parse error in OC record TOML.
    Parse(String),
}

impl fmt::Display for OcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OcError::KindContradictsPassRule {
                gate,
                declared,
                expected,
            } => write!(
                f,
                "gate-kind/pass-rule-contradiction: {gate} declared `{declared}`, pass rule requires `{expected}` (§48.2)"
            ),
            OcError::DuplicateDeclarationSite { gate, site } => write!(
                f,
                "gate-kind/second-declaration: {gate} re-declared outside register row at `{site}` (§48.2)"
            ),
            OcError::Pd185bEveryHonestRunPasses { gate, detail } => write!(
                f,
                "cgr-80/pd-185b: {gate} written as every-honest-run-passes (refused at registration): {detail}"
            ),
            OcError::MissingParameter { gate, parameter } => write!(
                f,
                "cgr-80/missing-parameter: {gate} missing required OC parameter `{parameter}`"
            ),
            OcError::FixedRatioScalingRefused { gate } => write!(
                f,
                "cgr-80/fixed-ratio-scaling: {gate} tests asymptotic scaling as a fixed observed ratio (§48.2 refuses)"
            ),
            OcError::NearNullPlantedAlternative {
                gate,
                alternative_rate,
                pass_prob_display,
            } => write!(
                f,
                "cgr-80/near-null-planted: {gate} alternative rate {alternative_rate} passes honest cutoff w.p. {pass_prob_display} (no planted arm; R5)"
            ),
            OcError::BinomialBoundViolated { gate, detail } => {
                write!(f, "cgr-80/binomial-bound: {gate}: {detail}")
            }
            OcError::ToleranceMismatch { gate, detail } => {
                write!(f, "cgr-80/tolerance-mismatch: {gate}: {detail}")
            }
            OcError::Parse(msg) => write!(f, "cgr-80/parse: {msg}"),
        }
    }
}

impl std::error::Error for OcError {}

/// Verify that `gate`'s declared register kind agrees with its §48.2 pass rule (BD-505.01).
pub fn validate_kind_matches_pass_rule(
    gate: GateId,
    declared_tag: &str,
    pass_rule: PassRuleClass,
) -> Result<(), OcError> {
    let expected = pass_rule.expected_kind_tag();
    if declared_tag != expected {
        return Err(OcError::KindContradictsPassRule {
            gate,
            declared: declared_tag.to_owned(),
            expected,
        });
    }
    Ok(())
}

/// Verify that no gate's `GateKind` is re-declared outside its single register row (BD-505.01 §48.2 declarer rule).
pub fn validate_single_declaration_site(
    register_lines: &[GateLine],
    external_declarations: &[(GateId, &str)],
) -> Result<(), OcError> {
    let registered: BTreeSet<&str> = register_lines.iter().map(|g| g.id.as_str()).collect();
    for &(gate, site) in external_declarations {
        if registered.contains(gate.as_str()) {
            return Err(OcError::DuplicateDeclarationSite {
                gate,
                site: site.to_owned(),
            });
        }
    }
    Ok(())
}

/// Full CGR-80 operating-characteristic registration record (`registries/oc/*.toml`; BD-505.03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcSpec {
    /// Gate id, e.g. `"G-VV-CGR-80"`.
    pub gate: String,
    /// Optional arm name.
    pub arm: Option<String>,
    /// Number of independent sealed honest seeds.
    pub seeds: u32,
    /// Honest arm passes iff failures `<= accept_max_honest_failures`.
    pub accept_max_honest_failures: u32,
    /// Registered false-failure rate of an honest gate.
    pub null_rate: ExactProb,
    /// Registered maximum gate error (honest false rejection bound).
    pub max_false_rejection: ExactProb,
    /// Stated exact false rejection `P[Binomial(seeds, null_rate) > accept_max_honest_failures]`.
    pub false_rejection: ExactProb,
    /// Registered power at the named alternative.
    pub power: Option<ExactProb>,
    /// Number of independent planted seeds (when power arm uses its own seed count).
    pub planted_seeds: Option<u32>,
    /// Minimum detections required for a detection-power arm.
    pub accept_min_planted_detections: Option<u32>,
    /// Named separated alternative description or fixture path.
    pub alternative: Option<String>,
    /// Alternative failure/detection rate (for exact separation / power analysis).
    pub alternative_rate: Option<ExactProb>,
    /// Minimum required detection probability `1 - P[planted accepted]` at the alternative.
    pub min_detection: Option<ExactProb>,
    /// Stated detection probability at the alternative.
    pub detection: Option<ExactProb>,
    /// Sampler diagnostics (ESS, autocorrelation, equilibration).
    pub diagnostics: Vec<SamplerDiagnostic>,
    /// Equilibration criterion description.
    pub equilibration: Option<String>,
    /// Registered starting states.
    pub start_states: Vec<String>,
    /// Unsupported slow observables and metastable transitions.
    pub unsupported: Vec<SlowObservable>,
    /// Dependence assumptions across seeds and within time series.
    pub dependence: Option<String>,
    /// Multiplicity treatment.
    pub multiplicity: Option<String>,
    /// How asymptotic scaling is tested.
    pub scaling_test_mode: ScalingTestMode,
    /// Explicit PD-185b flag ("every honest run passes"); must be false.
    pub every_honest_run_must_pass: bool,
}

/// Extract raw unquoted decimal literals from top-level `key = value` lines so exact rationals suffer zero f64 loss.
fn raw_decimal_map(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw_line in text.lines() {
        let stripped = raw_line.split('#').next().unwrap_or("").trim();
        if stripped.is_empty() || stripped.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = stripped.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if !key.is_empty() && !val.starts_with('"') && !val.starts_with('[') {
                out.insert(key.to_owned(), val.to_owned());
            }
        }
    }
    out
}

fn find_root<'a>(entries: &'a [(String, Value)], key: &str) -> Option<&'a Value> {
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn opt_str(entries: &[(String, Value)], key: &str) -> Result<Option<String>, OcError> {
    match find_root(entries, key) {
        None => Ok(None),
        Some(Value::Str(s)) => Ok(Some(s.clone())),
        Some(_) => Err(OcError::Parse(format!("`{key}` must be a string"))),
    }
}

fn opt_u32(entries: &[(String, Value)], key: &str) -> Result<Option<u32>, OcError> {
    match find_root(entries, key) {
        None => Ok(None),
        Some(Value::Int(i)) => u32::try_from(*i)
            .map(Some)
            .map_err(|_| OcError::Parse(format!("`{key}` out of u32 range"))),
        Some(_) => Err(OcError::Parse(format!("`{key}` must be an integer"))),
    }
}

fn opt_str_list(entries: &[(String, Value)], key: &str) -> Result<Vec<String>, OcError> {
    match find_root(entries, key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Str(s) if !s.trim().is_empty() => out.push(s.clone()),
                    Value::Str(_) => {
                        return Err(OcError::Parse(format!("`{key}` contains an empty string")));
                    }
                    _ => return Err(OcError::Parse(format!("`{key}` must be an array of strings"))),
                }
            }
            Ok(out)
        }
        Some(_) => Err(OcError::Parse(format!("`{key}` must be an array of strings"))),
    }
}

fn opt_prob(
    entries: &[(String, Value)],
    raw_dec: &BTreeMap<String, String>,
    key: &str,
) -> Result<Option<ExactProb>, OcError> {
    match find_root(entries, key) {
        None => Ok(None),
        Some(Value::Str(s)) => ExactProb::parse(s).map(Some).map_err(OcError::Parse),
        Some(Value::Float(_) | Value::Int(_)) => {
            let raw = raw_dec
                .get(key)
                .ok_or_else(|| OcError::Parse(format!("missing raw decimal for `{key}`")))?;
            ExactProb::parse(raw).map(Some).map_err(OcError::Parse)
        }
        Some(_) => Err(OcError::Parse(format!("`{key}` must be a probability"))),
    }
}

impl OcSpec {
    /// Parse a CGR-80 OC record from TOML text.
    pub fn parse(text: &str) -> Result<Self, OcError> {
        let doc = toml::parse(text).map_err(|e| OcError::Parse(e.to_string()))?;
        let raw_dec = raw_decimal_map(text);
        let r = &doc.root;
        let schema = opt_str(r, "schema")?
            .ok_or_else(|| OcError::Parse("missing `schema`".to_owned()))?;
        if schema != OC_RECORD_SCHEMA {
            return Err(OcError::Parse(format!(
                "schema `{schema}` is not `{OC_RECORD_SCHEMA}`"
            )));
        }
        let gate = opt_str(r, "gate")?
            .ok_or_else(|| OcError::Parse("missing `gate`".to_owned()))?;
        let arm = opt_str(r, "arm")?;
        let seeds = opt_u32(r, "seeds")?
            .ok_or_else(|| OcError::MissingParameter {
                gate: gate.clone(),
                parameter: "seeds",
            })?;
        let accept_max_honest_failures = opt_u32(r, "accept_max_honest_failures")?
            .ok_or_else(|| OcError::MissingParameter {
                gate: gate.clone(),
                parameter: "accept_max_honest_failures",
            })?;
        let null_rate = opt_prob(r, &raw_dec, "null_rate")?
            .ok_or_else(|| OcError::MissingParameter {
                gate: gate.clone(),
                parameter: "null_rate",
            })?;
        let max_false_rejection = opt_prob(r, &raw_dec, "max_false_rejection")?
            .ok_or_else(|| OcError::MissingParameter {
                gate: gate.clone(),
                parameter: "max_false_rejection",
            })?;
        let false_rejection = opt_prob(r, &raw_dec, "false_rejection")?
            .ok_or_else(|| OcError::MissingParameter {
                gate: gate.clone(),
                parameter: "false_rejection",
            })?;
        let power = opt_prob(r, &raw_dec, "power")?;
        let planted_seeds = opt_u32(r, "planted_seeds")?;
        let accept_min_planted_detections = opt_u32(r, "accept_min_planted_detections")?;
        let alternative = opt_str(r, "alternative")?;
        let alternative_rate = opt_prob(r, &raw_dec, "alternative_rate")?;
        let min_detection = opt_prob(r, &raw_dec, "min_detection")?;
        let detection = opt_prob(r, &raw_dec, "detection")?;
        let equilibration = opt_str(r, "equilibration")?;
        let diag_strings = opt_str_list(r, "diagnostics")?;
        let mut diagnostics = Vec::new();
        for d in diag_strings {
            if let Some(rest) = d.strip_prefix("ess:") {
                diagnostics.push(SamplerDiagnostic::EffectiveSampleSize(rest.trim().to_owned()));
            } else if let Some(rest) = d.strip_prefix("autocorrelation:") {
                diagnostics.push(SamplerDiagnostic::Autocorrelation(rest.trim().to_owned()));
            } else if let Some(rest) = d.strip_prefix("equilibration:") {
                diagnostics.push(SamplerDiagnostic::Equilibration(rest.trim().to_owned()));
            } else if let Some(rest) = d.strip_prefix("start_states:") {
                diagnostics.push(SamplerDiagnostic::StartStates(rest.trim().to_owned()));
            } else {
                return Err(OcError::Parse(format!(
                    "diagnostic `{d}` must start with `ess:`, `autocorrelation:`, `equilibration:`, or `start_states:`"
                )));
            }
        }
        if let Some(eq) = &equilibration
            && !eq.trim().is_empty()
            && !diagnostics
                .iter()
                .any(|d| matches!(d, SamplerDiagnostic::Equilibration(_)))
        {
            diagnostics.push(SamplerDiagnostic::Equilibration(eq.clone()));
        }
        let start_states = opt_str_list(r, "start_states")?;
        if !start_states.is_empty()
            && !diagnostics
                .iter()
                .any(|d| matches!(d, SamplerDiagnostic::StartStates(_)))
        {
            diagnostics.push(SamplerDiagnostic::StartStates(start_states.join("; ")));
        }
        let unsupported = opt_str_list(r, "unsupported")?
            .into_iter()
            .map(SlowObservable)
            .collect();
        let dependence = opt_str(r, "dependence")?;
        let multiplicity = opt_str(r, "multiplicity")?;
        let scaling_test_mode = match opt_str(r, "scaling_test_mode")?.as_deref() {
            None | Some("not_applicable") => ScalingTestMode::NotApplicable,
            Some("expectation_or_distributional") => ScalingTestMode::ExpectationOrDistributional,
            Some("fixed_observed_ratio") => ScalingTestMode::FixedObservedRatio,
            Some(other) => {
                return Err(OcError::Parse(format!(
                    "unknown scaling_test_mode `{other}`"
                )));
            }
        };
        let every_honest_run_must_pass = match find_root(r, "every_honest_run_must_pass") {
            None => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => {
                return Err(OcError::Parse(
                    "`every_honest_run_must_pass` must be a boolean".to_owned(),
                ));
            }
        };
        Ok(Self {
            gate,
            arm,
            seeds,
            accept_max_honest_failures,
            null_rate,
            max_false_rejection,
            false_rejection,
            power,
            planted_seeds,
            accept_min_planted_detections,
            alternative,
            alternative_rate,
            min_detection,
            detection,
            diagnostics,
            equilibration,
            start_states,
            unsupported,
            dependence,
            multiplicity,
            scaling_test_mode,
            every_honest_run_must_pass,
        })
    }

    /// Validate full CGR-80 registration rules (`PD-185b`, all 7 required parameters, dependence,
    /// multiplicity, scaling mode, exact binomial bounds, planted separation, and optional `ToleranceFile`).
    pub fn validate(&self, tolerances: Option<&ToleranceFile>) -> Result<(), OcError> {
        let g = &self.gate;
        if self.scaling_test_mode == ScalingTestMode::FixedObservedRatio {
            return Err(OcError::FixedRatioScalingRefused { gate: g.clone() });
        }
        // PD-185b: a stochastic gate written as "every honest run passes" is refused at registration.
        if self.every_honest_run_must_pass {
            let all_pass = exact_le_tail(self.seeds, self.null_rate, 0).to_f64();
            return Err(OcError::Pd185bEveryHonestRunPasses {
                gate: g.clone(),
                detail: format!(
                    "every_honest_run_must_pass=true over {} seeds at rate {} passes all w.p. {:.6e}",
                    self.seeds, self.null_rate, all_pass
                ),
            });
        }
        if self.seeds < 2 {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "seeds",
            });
        }
        if self.null_rate.num() == 0 || self.null_rate.num() == self.null_rate.den() {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "null_rate",
            });
        }
        if self.accept_max_honest_failures == 0 {
            let gt0 = exact_upper_tail(self.seeds, self.null_rate, 0);
            if !gt0.le_prob(self.max_false_rejection) {
                return Err(OcError::Pd185bEveryHonestRunPasses {
                    gate: g.clone(),
                    detail: format!(
                        "accept_max_honest_failures=0 over {} seeds at rate {} has P[X>0]={:.6} > max_false_rejection {}",
                        self.seeds,
                        self.null_rate,
                        gt0.to_f64(),
                        self.max_false_rejection
                    ),
                });
            }
        }
        // Required 7 stochastic-gate parameters (§48.2, BD-505.03):
        let Some(power) = self.power else {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "power",
            });
        };
        if power.num() == 0 {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "power",
            });
        }
        if self
            .alternative
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "alternative",
            });
        }
        let has_ess = self
            .diagnostics
            .iter()
            .any(|d| matches!(d, SamplerDiagnostic::EffectiveSampleSize(_)));
        let has_ac = self
            .diagnostics
            .iter()
            .any(|d| matches!(d, SamplerDiagnostic::Autocorrelation(_)));
        let has_eq = self
            .diagnostics
            .iter()
            .any(|d| matches!(d, SamplerDiagnostic::Equilibration(_)));
        if !(has_ess && has_ac && has_eq) {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "diagnostics",
            });
        }
        if self.start_states.is_empty() {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "start_states",
            });
        }
        if self.unsupported.is_empty() {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "unsupported",
            });
        }
        if self
            .dependence
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "dependence",
            });
        }
        if self
            .multiplicity
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "multiplicity",
            });
        }

        if self.accept_max_honest_failures >= self.seeds {
            return Err(OcError::BinomialBoundViolated {
                gate: g.clone(),
                detail: format!(
                    "accept_max_honest_failures={} >= seeds={} is vacuous (every run passes)",
                    self.accept_max_honest_failures, self.seeds
                ),
            });
        }
        // Exact honest binomial bound check.
        let exact_fr = exact_upper_tail(self.seeds, self.null_rate, self.accept_max_honest_failures);
        if !exact_fr.le_prob(self.max_false_rejection) {
            return Err(OcError::BinomialBoundViolated {
                gate: g.clone(),
                detail: format!(
                    "P[Binomial({}, {}) > {}] = {:.6} exceeds max_false_rejection {}",
                    self.seeds,
                    self.null_rate,
                    self.accept_max_honest_failures,
                    exact_fr.to_f64(),
                    self.max_false_rejection
                ),
            });
        }

        // If a planted rate & min_detection are declared, verify planted separation (R5 review: e.g. 0.03 fails).
        if let (Some(alt_rate), Some(min_det)) = (self.alternative_rate, self.min_detection) {
            if alt_rate <= self.null_rate {
                return Err(OcError::NearNullPlantedAlternative {
                    gate: g.clone(),
                    alternative_rate: alt_rate.to_string(),
                    pass_prob_display: exact_le_tail(
                        self.seeds,
                        alt_rate,
                        self.accept_max_honest_failures,
                    )
                    .to_f64()
                    .to_string(),
                });
            }
            let max_planted_pass = min_det.complement();
            let planted_pass =
                exact_le_tail(self.seeds, alt_rate, self.accept_max_honest_failures);
            if !planted_pass.le_prob(max_planted_pass) {
                return Err(OcError::NearNullPlantedAlternative {
                    gate: g.clone(),
                    alternative_rate: alt_rate.to_string(),
                    pass_prob_display: format!("{:.6}", planted_pass.to_f64()),
                });
            }
        }

        // If a detection-power arm is declared, reject vacuous cutoffs/seed counts and verify exact lower tail.
        if let Some(p_seeds) = self.planted_seeds
            && p_seeds < 2
        {
            return Err(OcError::MissingParameter {
                gate: g.clone(),
                parameter: "planted_seeds",
            });
        }
        if self.accept_min_planted_detections == Some(0) {
            return Err(OcError::BinomialBoundViolated {
                gate: g.clone(),
                detail: "accept_min_planted_detections=0 is vacuous (accepts zero detections)"
                    .to_owned(),
            });
        }
        if let (Some(p_seeds), Some(min_k)) = (self.planted_seeds, self.accept_min_planted_detections)
        {
            if min_k > p_seeds {
                return Err(OcError::BinomialBoundViolated {
                    gate: g.clone(),
                    detail: format!(
                        "accept_min_planted_detections={min_k} exceeds planted_seeds={p_seeds}"
                    ),
                });
            }
            let miss = exact_lower_tail(p_seeds, power, min_k);
            if !miss.le_prob(self.max_false_rejection) {
                return Err(OcError::BinomialBoundViolated {
                    gate: g.clone(),
                    detail: format!(
                        "P[Binomial({}, {}) < {}] = {:.6} exceeds max_false_rejection {}",
                        p_seeds,
                        power,
                        min_k,
                        miss.to_f64(),
                        self.max_false_rejection
                    ),
                });
            }
        }

        // Optional consistency check with `fchem-gate-tolerances.toml` (§48.13).
        if let Some(tol) = tolerances {
            let gid = GateId::parse(g).map_err(|e| OcError::ToleranceMismatch {
                gate: g.clone(),
                detail: e.to_string(),
            })?;
            let entry = tol
                .get(&TolKey::gate(gid))
                .ok_or_else(|| OcError::ToleranceMismatch {
                    gate: g.clone(),
                    detail: "no gate-level entry in fchem-gate-tolerances.toml".to_owned(),
                })?;
            match &entry.semantics {
                Semantics::Statistical {
                    accept_max_honest_failures,
                    oc_record,
                } => {
                    if *accept_max_honest_failures != u64::from(self.accept_max_honest_failures) {
                        return Err(OcError::ToleranceMismatch {
                            gate: g.clone(),
                            detail: format!(
                                "tolerance accept_max_honest_failures={accept_max_honest_failures} != oc_record {}",
                                self.accept_max_honest_failures
                            ),
                        });
                    }
                    if !oc_record.starts_with("registries/oc/") || !oc_record.ends_with(".toml") {
                        return Err(OcError::ToleranceMismatch {
                            gate: g.clone(),
                            detail: format!(
                                "oc_record `{oc_record}` must sit under `registries/oc/*.toml`"
                            ),
                        });
                    }
                }
                other => {
                    return Err(OcError::ToleranceMismatch {
                        gate: g.clone(),
                        detail: format!(
                            "expected semantics = \"statistical\", found `{}`",
                            other.name()
                        ),
                    });
                }
            }
        }
        Ok(())
    }

    /// Convert a validated `OcSpec` into the typed `GateKind::StochasticOperatingCharacteristic` variant.
    #[must_use]
    pub fn to_gate_kind(&self, alternative_ref: FixtureRef) -> Option<GateKind> {
        let ff = Prob::new(self.null_rate.to_f64())?;
        let pw = Prob::new(self.power?.to_f64())?;
        Some(GateKind::StochasticOperatingCharacteristic {
            false_failure: ff,
            power: pw,
            alternative: alternative_ref,
            seeds: self.seeds,
            diagnostics: self.diagnostics.clone(),
            unsupported: self.unsupported.clone(),
        })
    }
}

/// Sealed counter-based independent seed sequence derived from a root before any arm runs (BD-505.04; §45.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedSeeds {
    /// BLAKE3 digest (`b3:<64hex>`) of the seed root.
    pub seed_root_digest: String,
    /// Arm label bound into the counter stream.
    pub arm_label: String,
    /// Fixed deterministic seeds (never mutated by arm outcomes).
    pub seeds: Vec<u64>,
    /// BLAKE3 digest (`b3:<64hex>`) of the canonical little-endian seed list.
    pub list_digest: String,
}

impl SealedSeeds {
    /// Derive `count` independent counter-based 64-bit seeds via BLAKE3 before any arm executes.
    #[must_use]
    pub fn derive(seed_root: &[u8], arm_label: &str, count: u32) -> Self {
        let seed_root_digest = b3(seed_root);
        let mut seeds = Vec::with_capacity(count as usize);
        let mut list_bytes = Vec::with_capacity((count as usize) * 8);
        for idx in 0..count {
            let mut msg = Vec::with_capacity(32 + seed_root.len() + arm_label.len() + 8);
            msg.extend_from_slice(b"fchem-oc-seed-v1|");
            msg.extend_from_slice(seed_root);
            msg.push(b'|');
            msg.extend_from_slice(arm_label.as_bytes());
            msg.push(b'|');
            msg.extend_from_slice(&idx.to_le_bytes());
            let hash = fs_blake3::hash_bytes(&msg);
            let b = hash.0;
            let seed = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
            seeds.push(seed);
            list_bytes.extend_from_slice(&seed.to_le_bytes());
        }
        let list_digest = b3(&list_bytes);
        Self {
            seed_root_digest,
            arm_label: arm_label.to_owned(),
            seeds,
            list_digest,
        }
    }
}

/// Outcome of evaluating one seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedOutcome {
    /// 0-based seed index.
    pub index: u32,
    /// Sealed 64-bit seed value.
    pub seed: u64,
    /// True iff this seed passed the gate check (false = failure / detection).
    pub passed: bool,
}

/// Envelope receipt produced by [`OcEnvelopeDriver`] (BD-505.04, .06).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeReceipt {
    /// Gate id, e.g. `"G-VV-CGR-80"`.
    pub gate: String,
    /// Candidate revision (40 lowercase hex).
    pub revision: String,
    /// Workspace-relative OC record path.
    pub oc_record: String,
    /// `b3:<64hex>` digest of the OC record.
    pub oc_record_blake3: String,
    /// `b3:<64hex>` digest of the sealed seed root.
    pub seed_root_digest: String,
    /// Number of honest seeds executed.
    pub honest_seeds: u32,
    /// Observed honest failures.
    pub honest_failures: u32,
    /// Registered honest failure cutoff (`accept_max_honest_failures`).
    pub accept_max_honest_failures: u32,
    /// True iff `honest_failures <= accept_max_honest_failures`.
    pub honest_accepted: bool,
    /// Number of planted seeds executed.
    pub planted_seeds: u32,
    /// Observed planted failures (detections).
    pub planted_failures: u32,
    /// Registered planted cutoff (either `accept_max_honest_failures` to exceed or `accept_min_planted_detections`).
    pub planted_cutoff: u32,
    /// True iff the planted arm was rejected / detected by the envelope.
    pub planted_detected: bool,
    /// True iff `honest_accepted && planted_detected`.
    pub overall_accepted: bool,
    /// Optional `b3:<64hex>` digest of the per-seed JSON-lines log.
    pub per_seed_log_blake3: Option<String>,
}

impl EnvelopeReceipt {
    /// Canonical JSON rendering of the envelope receipt.
    #[must_use]
    pub fn render_json(&self) -> String {
        let log_digest = self
            .per_seed_log_blake3
            .as_deref()
            .map_or_else(|| "null".to_owned(), json_str);
        format!(
            "{{\"schema\":{},\"gate\":{},\"revision\":{},\"oc_record\":{},\"oc_record_blake3\":{},\"seed_root_digest\":{},\"honest_seeds\":{},\"honest_failures\":{},\"accept_max_honest_failures\":{},\"honest_accepted\":{},\"planted_seeds\":{},\"planted_failures\":{},\"planted_cutoff\":{},\"planted_detected\":{},\"overall_accepted\":{},\"per_seed_log_blake3\":{}}}\n",
            json_str(ENVELOPE_RECEIPT_SCHEMA),
            json_str(&self.gate),
            json_str(&self.revision),
            json_str(&self.oc_record),
            json_str(&self.oc_record_blake3),
            json_str(&self.seed_root_digest),
            self.honest_seeds,
            self.honest_failures,
            self.accept_max_honest_failures,
            self.honest_accepted,
            self.planted_seeds,
            self.planted_failures,
            self.planted_cutoff,
            self.planted_detected,
            self.overall_accepted,
            log_digest,
        )
    }
}

/// Run metadata shared by [`OcEnvelopeDriver`] evaluations.
#[derive(Debug, Clone, Copy)]
pub struct EnvelopeRunContext<'a> {
    /// Validated CGR-80 OC specification.
    pub spec: &'a OcSpec,
    /// Candidate revision (40 lowercase hex).
    pub revision: &'a str,
    /// Workspace-relative path of the OC record.
    pub oc_record_path: &'a str,
    /// Raw bytes of the OC record (for BLAKE3 binding).
    pub oc_record_bytes: &'a [u8],
}

/// Operating-characteristic envelope driver over sealed independent seeds (BD-505.04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OcEnvelopeDriver;

impl OcEnvelopeDriver {
    /// Evaluate honest and planted arms where the planted arm is judged against the honest cutoff
    /// (e.g., BD-505.06: honest 0.01 stream passes `<= 11/500`, planted 0.05 stream fails `<= 11/500`).
    ///
    /// Returns `(EnvelopeReceipt, honest_outcomes, planted_outcomes)`.
    pub fn run_cutoff_envelope<FH, FP>(
        ctx: EnvelopeRunContext<'_>,
        honest_seeds: &SealedSeeds,
        mut honest_arm: FH,
        planted_seeds: &SealedSeeds,
        mut planted_arm: FP,
    ) -> Result<(EnvelopeReceipt, Vec<SeedOutcome>, Vec<SeedOutcome>), OcError>
    where
        FH: FnMut(u64) -> bool,
        FP: FnMut(u64) -> bool,
    {
        let spec = ctx.spec;
        spec.validate(None)?;
        if honest_seeds.seeds.len() != spec.seeds as usize {
            return Err(OcError::BinomialBoundViolated {
                gate: spec.gate.clone(),
                detail: format!(
                    "honest seed count {} != registered {}",
                    honest_seeds.seeds.len(),
                    spec.seeds
                ),
            });
        }
        if planted_seeds.seeds.len() != spec.seeds as usize {
            return Err(OcError::BinomialBoundViolated {
                gate: spec.gate.clone(),
                detail: format!(
                    "planted seed count {} != registered {}",
                    planted_seeds.seeds.len(),
                    spec.seeds
                ),
            });
        }
        let mut h_out = Vec::with_capacity(honest_seeds.seeds.len());
        let mut h_failures = 0_u32;
        for (i, &seed) in honest_seeds.seeds.iter().enumerate() {
            let passed = honest_arm(seed);
            if !passed {
                h_failures += 1;
            }
            h_out.push(SeedOutcome {
                index: i as u32,
                seed,
                passed,
            });
        }
        let mut p_out = Vec::with_capacity(planted_seeds.seeds.len());
        let mut p_failures = 0_u32;
        for (i, &seed) in planted_seeds.seeds.iter().enumerate() {
            let passed = planted_arm(seed);
            if !passed {
                p_failures += 1;
            }
            p_out.push(SeedOutcome {
                index: i as u32,
                seed,
                passed,
            });
        }
        let honest_accepted =
            CountOracle::accept_honest_failures(h_failures, spec.accept_max_honest_failures);
        // Planted arm is detected iff it is NOT accepted by the honest cutoff (i.e., failures > cutoff).
        let planted_detected =
            !CountOracle::accept_honest_failures(p_failures, spec.accept_max_honest_failures);
        let receipt = EnvelopeReceipt {
            gate: spec.gate.clone(),
            revision: ctx.revision.to_owned(),
            oc_record: ctx.oc_record_path.to_owned(),
            oc_record_blake3: b3(ctx.oc_record_bytes),
            seed_root_digest: honest_seeds.seed_root_digest.clone(),
            honest_seeds: spec.seeds,
            honest_failures: h_failures,
            accept_max_honest_failures: spec.accept_max_honest_failures,
            honest_accepted,
            planted_seeds: planted_seeds.seeds.len() as u32,
            planted_failures: p_failures,
            planted_cutoff: spec.accept_max_honest_failures,
            planted_detected,
            overall_accepted: honest_accepted && planted_detected,
            per_seed_log_blake3: None,
        };
        Ok((receipt, h_out, p_out))
    }

    /// Evaluate honest and planted arms where the planted arm uses its own detection-power count
    /// (`planted_detections >= accept_min_planted_detections`, e.g. `>= 170 / 200` at power 0.90).
    pub fn run_power_envelope<FH, FP>(
        ctx: EnvelopeRunContext<'_>,
        honest_seeds: &SealedSeeds,
        mut honest_arm: FH,
        planted_seeds: &SealedSeeds,
        mut planted_detects: FP,
    ) -> Result<(EnvelopeReceipt, Vec<SeedOutcome>, Vec<SeedOutcome>), OcError>
    where
        FH: FnMut(u64) -> bool,
        FP: FnMut(u64) -> bool,
    {
        let spec = ctx.spec;
        spec.validate(None)?;
        let min_det = spec
            .accept_min_planted_detections
            .ok_or_else(|| OcError::MissingParameter {
                gate: spec.gate.clone(),
                parameter: "accept_min_planted_detections",
            })?;
        let expected_planted = spec
            .planted_seeds
            .ok_or_else(|| OcError::MissingParameter {
                gate: spec.gate.clone(),
                parameter: "planted_seeds",
            })?;
        if honest_seeds.seeds.len() != spec.seeds as usize {
            return Err(OcError::BinomialBoundViolated {
                gate: spec.gate.clone(),
                detail: format!(
                    "honest seed count {} != registered {}",
                    honest_seeds.seeds.len(),
                    spec.seeds
                ),
            });
        }
        if planted_seeds.seeds.len() != expected_planted as usize {
            return Err(OcError::BinomialBoundViolated {
                gate: spec.gate.clone(),
                detail: format!(
                    "planted seed count {} != registered {}",
                    planted_seeds.seeds.len(),
                    expected_planted
                ),
            });
        }
        let mut h_out = Vec::with_capacity(honest_seeds.seeds.len());
        let mut h_failures = 0_u32;
        for (i, &seed) in honest_seeds.seeds.iter().enumerate() {
            let passed = honest_arm(seed);
            if !passed {
                h_failures += 1;
            }
            h_out.push(SeedOutcome {
                index: i as u32,
                seed,
                passed,
            });
        }
        let mut p_out = Vec::with_capacity(planted_seeds.seeds.len());
        let mut detections = 0_u32;
        for (i, &seed) in planted_seeds.seeds.iter().enumerate() {
            let detected = planted_detects(seed);
            if detected {
                detections += 1;
            }
            p_out.push(SeedOutcome {
                index: i as u32,
                seed,
                passed: !detected,
            });
        }
        let honest_accepted =
            CountOracle::accept_honest_failures(h_failures, spec.accept_max_honest_failures);
        let planted_detected = CountOracle::accept_planted_detections(detections, min_det);
        let receipt = EnvelopeReceipt {
            gate: spec.gate.clone(),
            revision: ctx.revision.to_owned(),
            oc_record: ctx.oc_record_path.to_owned(),
            oc_record_blake3: b3(ctx.oc_record_bytes),
            seed_root_digest: honest_seeds.seed_root_digest.clone(),
            honest_seeds: honest_seeds.seeds.len() as u32,
            honest_failures: h_failures,
            accept_max_honest_failures: spec.accept_max_honest_failures,
            honest_accepted,
            planted_seeds: planted_seeds.seeds.len() as u32,
            planted_failures: detections,
            planted_cutoff: min_det,
            planted_detected,
            overall_accepted: honest_accepted && planted_detected,
            per_seed_log_blake3: None,
        };
        Ok((receipt, h_out, p_out))
    }

    /// Exact Bernoulli acceptance probability of the honest cutoff `P[Binomial(n, rate) <= cutoff]`.
    #[must_use]
    pub fn exact_honest_acceptance_prob(n: u32, rate: ExactProb, cutoff: u32) -> f64 {
        exact_le_tail(n, rate, cutoff).to_f64()
    }

    /// Exact Bernoulli detection-power acceptance probability `P[Binomial(n, rate) >= min_detections]`.
    #[must_use]
    pub fn exact_power_acceptance_prob(n: u32, rate: ExactProb, min_detections: u32) -> f64 {
        exact_ge_tail(n, rate, min_detections).to_f64()
    }
}

/// Candidate-bound `gate_evidence` record in BD-063 / §50.0 form (BD-505.07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateEvidenceRecord {
    /// Gate id, e.g. `"G-VV-CGR-80"`.
    pub gate: String,
    /// Owning bead, e.g. `"BD-505"`.
    pub bead: String,
    /// Candidate revision (40 lowercase hex).
    pub revision: String,
    /// ISO date `"YYYY-MM-DD"`.
    pub date: String,
    /// Summary value string.
    pub value: String,
    /// Primary artefact path.
    pub artefact: String,
    /// `b3:<64hex>` of the artefact.
    pub artefact_blake3: String,
    /// `b3:<64hex>` of the per-seed JSON-lines log.
    pub per_seed_log_blake3: String,
}

/// Result of checking a [`GateEvidenceRecord`] against a candidate revision (§50.0; BD-505.07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingVerdict {
    /// Bound to the exact candidate revision with valid schema and digests.
    CurrentPass,
    /// Bound to a different revision: stale, gate stays `PENDING` (§50.0).
    StalePending {
        /// Revision recorded in the gate record.
        record_rev: String,
        /// Candidate revision under review.
        candidate_rev: String,
    },
    /// Malformed schema or digest.
    Invalid(String),
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_b3_digest(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| is_lower_hex(h, 64))
}

/// Check schema and candidate binding of a `gate_evidence` record (§50.0; BD-505.07).
#[must_use]
pub fn check_gate_evidence_binding(
    rec: &GateEvidenceRecord,
    candidate_rev: &str,
) -> BindingVerdict {
    if GateId::parse(&rec.gate).is_err() {
        return BindingVerdict::Invalid(format!("unknown gate id `{}`", rec.gate));
    }
    if !is_lower_hex(&rec.revision, 40) {
        return BindingVerdict::Invalid(format!("invalid record revision `{}`", rec.revision));
    }
    if !is_lower_hex(candidate_rev, 40) {
        return BindingVerdict::Invalid(format!("invalid candidate revision `{candidate_rev}`"));
    }
    if !is_b3_digest(&rec.artefact_blake3) {
        return BindingVerdict::Invalid(format!(
            "invalid artefact_blake3 `{}`",
            rec.artefact_blake3
        ));
    }
    if !is_b3_digest(&rec.per_seed_log_blake3) {
        return BindingVerdict::Invalid(format!(
            "invalid per_seed_log_blake3 `{}`",
            rec.per_seed_log_blake3
        ));
    }
    if rec.value.trim().is_empty() || rec.artefact.trim().is_empty() || rec.date.trim().is_empty() {
        return BindingVerdict::Invalid("missing required value, artefact, or date".to_owned());
    }
    if rec.revision != candidate_rev {
        return BindingVerdict::StalePending {
            record_rev: rec.revision.clone(),
            candidate_rev: candidate_rev.to_owned(),
        };
    }
    BindingVerdict::CurrentPass
}

/// Draw a uniform `u64` from `seed` and step into `[0, den)` to realize an exact rational Bernoulli trial `p = num/den`.
///
/// Uses rejection-free exact 128-bit Lemire mapping (`(u128::from(u) * u128::from(den)) >> 64 < num`)
/// with a SplitMix64 mixing step on `seed`.
#[must_use]
pub fn bernoulli_trial(seed: u64, rate: ExactProb) -> bool {
    let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    let scaled = (u128::from(z) * u128::from(rate.den())) >> 64;
    scaled < u128::from(rate.num())
}

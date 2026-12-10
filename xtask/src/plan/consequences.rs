//! Scoped consequences, six-field scope enforcement, §54.0 rule 7 conclusion conditions (including
//! PD-458 rejection, the 63-per-arm superiority fixture, and PD-15 deterministic violations), and
//! the evidence-dependency query `cargo xtask plan check --consequences <event>`
//! (BD-610.01–.10; G-VV-101; §54.0 rule 7; ADR-114; R3X review, AR19; R6X review, ED-21).
//!
//! Propagation traverses ONLY evidence dependencies (`science` bead edges, dataset→record
//! `required_evidence` / `evidence_deps` links, and `produces` links), NEVER `policy` or
//! `resource` edges and NEVER phase adjacency.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::path::Path;

use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::plan::spec::{EdgeKind, PlanSpec};
use crate::plan::status::{
    PortfolioAction, ScientificConclusion, StatusRecord, StatusScope, TestDisposition,
    validate_kill_policy_action, validate_status_record,
};
use crate::registry_toml::parse_toml;

/// Two-sided 95% normal quantile (`z_{0.975}`, matching one-sided `α = 0.025`).
pub const Z_ALPHA_0_025: f64 = 1.959_963_984_540_054;

/// Missing or blank six-field scope tuple on a gate, kill, or branch record (`BD-610.01`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeViolation {
    pub record_kind: String,
    pub record_id: String,
    pub detail: String,
}

impl ScopeViolation {
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"record_kind\":{},\"record_id\":{},\"detail\":{}}}",
            jstr(&self.record_kind),
            jstr(&self.record_id),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for ScopeViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FAIL [G-VV-101/missing-scope] {} `{}`: {}",
            self.record_kind, self.record_id, self.detail
        )
    }
}

/// Verify that every gate, kill, and branch_condition record in `spec` carries a complete,
/// non-empty six-field `(hypothesis, operation, material_family, observable, domain, intended_use)`
/// scope tuple (`BD-610.01`; §54.0 rule 7).
#[must_use]
pub fn check_record_scopes(spec: &PlanSpec) -> Vec<ScopeViolation> {
    let mut violations = Vec::new();
    let mut check_opt = |kind: &str, id: &str, scope: Option<&StatusScope>| match scope {
        None => violations.push(ScopeViolation {
            record_kind: kind.to_owned(),
            record_id: id.to_owned(),
            detail: format!("{kind} `{id}` missing required six-field §54.0 rule 7 `scope` tuple"),
        }),
        Some(sc) => {
            if let Err(err) = sc.validate() {
                violations.push(ScopeViolation {
                    record_kind: kind.to_owned(),
                    record_id: id.to_owned(),
                    detail: format!("{kind} `{id}` invalid `scope`: {err}"),
                });
            }
        }
    };
    for g in &spec.gates {
        check_opt("gate", &g.id, g.scope.as_ref());
    }
    for k in &spec.kills {
        check_opt("kill", &k.id, k.scope.as_ref());
    }
    for b in &spec.branch_conditions {
        check_opt("branch_condition", &b.id, b.scope.as_ref());
    }
    violations.sort();
    violations
}

type InlineStatusTuple = (
    Option<TestDisposition>,
    Option<ScientificConclusion>,
    Option<PortfolioAction>,
);

fn check_inline_status_fields(
    status_by_id: &BTreeMap<&str, &StatusRecord>,
    violations: &mut Vec<ScopeViolation>,
    kind: &str,
    id: &str,
    inline: InlineStatusTuple,
    status_id: Option<&str>,
) -> InlineStatusTuple {
    let (disp, conc, act) = inline;
    let linked = status_id.and_then(|sid| status_by_id.get(sid).copied());
    let eff_disp = disp.or_else(|| linked.map(|s| s.test_disposition));
    let eff_conc = conc.or_else(|| linked.map(|s| s.scientific_conclusion));
    let eff_act = act.or_else(|| linked.map(|s| s.portfolio_action));
    for (field, present) in [
        ("test_disposition", eff_disp.is_some()),
        ("scientific_conclusion", eff_conc.is_some()),
        ("portfolio_action", eff_act.is_some()),
    ] {
        if !present {
            violations.push(ScopeViolation {
                record_kind: kind.to_owned(),
                record_id: id.to_owned(),
                detail: format!(
                    "{kind} `{id}` missing required §54.0 rule 7 status field `{field}`"
                ),
            });
        }
    }
    if let Some(sr) = linked {
        if let Some(d) = disp
            && d != sr.test_disposition
        {
            violations.push(ScopeViolation {
                record_kind: kind.to_owned(),
                record_id: id.to_owned(),
                detail: format!(
                    "{kind} `{id}` inline `test_disposition` (`{}`) conflicts with status_id `{}` (`{}`)",
                    d.as_str(),
                    sr.id,
                    sr.test_disposition.as_str()
                ),
            });
        }
        if let Some(c) = conc
            && c != sr.scientific_conclusion
        {
            violations.push(ScopeViolation {
                record_kind: kind.to_owned(),
                record_id: id.to_owned(),
                detail: format!(
                    "{kind} `{id}` inline `scientific_conclusion` (`{}`) conflicts with status_id `{}` (`{}`)",
                    c.as_str(),
                    sr.id,
                    sr.scientific_conclusion.as_str()
                ),
            });
        }
        if let Some(a) = act
            && a != sr.portfolio_action
        {
            violations.push(ScopeViolation {
                record_kind: kind.to_owned(),
                record_id: id.to_owned(),
                detail: format!(
                    "{kind} `{id}` inline `portfolio_action` (`{}`) conflicts with status_id `{}` (`{}`)",
                    a.as_str(),
                    sr.id,
                    sr.portfolio_action.as_str()
                ),
            });
        }
    } else if let Some(c) = eff_conc
        && c != ScientificConclusion::Inconclusive
    {
        violations.push(ScopeViolation {
            record_kind: kind.to_owned(),
            record_id: id.to_owned(),
            detail: format!(
                "{kind} `{id}` declares non-default `scientific_conclusion = {}` without a linked `status_id` carrying observed evidence (§54.0 rule 7)",
                c.as_str()
            ),
        });
    }
    (eff_disp, eff_conc, eff_act)
}

/// Verify that every gate, kill, and branch_condition record in `spec` carries all three §54.0
/// rule 7 status fields (`test_disposition`, `scientific_conclusion`, `portfolio_action`),
/// respects unmeasured-gate non-coercion, and obeys the kill fallback-as-policy rule (`BD-610.02`).
#[must_use]
pub fn check_record_statuses(spec: &PlanSpec) -> Vec<ScopeViolation> {
    let status_by_id: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.id.as_str(), s))
        .collect();
    let mut violations = Vec::new();

    for g in &spec.gates {
        let (disp, _, _) = check_inline_status_fields(
            &status_by_id,
            &mut violations,
            "gate",
            &g.id,
            (
                g.test_disposition,
                g.scientific_conclusion,
                g.portfolio_action,
            ),
            g.status_id.as_deref(),
        );
        if disp == Some(TestDisposition::CriterionMet) {
            let has_evidence = g
                .status_id
                .as_deref()
                .and_then(|sid| status_by_id.get(sid))
                .is_some_and(|sr| !sr.evidence.trim().is_empty());
            if !has_evidence {
                violations.push(ScopeViolation {
                    record_kind: "gate".to_owned(),
                    record_id: g.id.clone(),
                    detail: format!(
                        "gate `{}` declares `test_disposition = CriterionMet` without a recorded measurement (§50.5 / §54.0 rule 7)",
                        g.id
                    ),
                });
            }
        }
    }

    for k in &spec.kills {
        let (disp, _, act) = check_inline_status_fields(
            &status_by_id,
            &mut violations,
            "kill",
            &k.id,
            (
                k.test_disposition,
                k.scientific_conclusion,
                k.portfolio_action,
            ),
            k.status_id.as_deref(),
        );
        if let Some(d) = disp {
            let fired = matches!(
                d,
                TestDisposition::CriterionNotMet
                    | TestDisposition::Underpowered
                    | TestDisposition::Unavailable
                    | TestDisposition::AwaitingAcquisition
                    | TestDisposition::OperationallyBlocked
            );
            if let Err(err) = validate_kill_policy_action(
                &k.id,
                k.fallback_action,
                k.reentry_criteria.as_deref(),
                k.registered_policy.as_deref(),
                fired,
                act,
            ) {
                violations.push(ScopeViolation {
                    record_kind: "kill".to_owned(),
                    record_id: k.id.clone(),
                    detail: err,
                });
            }
        }
    }

    for b in &spec.branch_conditions {
        let _ = check_inline_status_fields(
            &status_by_id,
            &mut violations,
            "branch_condition",
            &b.id,
            (
                b.test_disposition,
                b.scientific_conclusion,
                b.portfolio_action,
            ),
            None,
        );
    }

    violations.sort();
    violations
}

/// Pure-Rust cross-ISA deterministic `exp(-u)` for `u >= 0.0` (zero platform-libm calls; CG5-03).
///
/// Uses Cody-Waite range reduction `u = k*ln(2) + r` (`|r| <= ln(2)/2`), a 13-term Horner Taylor
/// polynomial (`|err| < 3e-14` relative over `[0, 709)`), and exact IEEE-754 exponent scaling `2^(-k)`.
#[must_use]
fn det_exp_neg(u: f64) -> f64 {
    if u <= 0.0 {
        return 1.0;
    }
    if u >= 745.0 {
        return 0.0;
    }
    // Exact split: LN2_HI has its low 11 mantissa bits zeroed so `k * LN2_HI` is exact for k <= 1075.
    const LN2_HI: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000);
    const LN2_LO: f64 = 1.908_214_697_365_906_4e-10;
    let k = (u * std::f64::consts::LOG2_E + 0.5) as u32;
    let kf = f64::from(k);
    let r = -((u - kf * LN2_HI) - kf * LN2_LO);
    let mut p = 1.0;
    for n in (1_u32..=13).rev() {
        p = 1.0 + r * p / f64::from(n);
    }
    let scale = if k <= 1022 {
        f64::from_bits(u64::from(1023 - k) << 52)
    } else {
        let half = f64::from_bits(511_u64 << 52);
        let rem = f64::from_bits(u64::from(1023 - (k - 512)) << 52);
        half * rem
    };
    p * scale
}

/// Standard normal cumulative distribution function `Φ(x)` (std-only cross-ISA deterministic
/// Abramowitz-Stegun 7.1.26, uniform error `<= 1.5e-7`, exact `Φ(0) = 0.5`, exact symmetry
/// `Φ(-x) = 1 - Φ(x)`, zero platform-libm calls per CG5-03).
#[must_use]
pub fn standard_normal_cdf(x: f64) -> f64 {
    if x == 0.0 {
        return 0.5;
    }
    let z = x / std::f64::consts::SQRT_2;
    let sign = if z < 0.0 { -1.0 } else { 1.0 };
    let az = z.abs();
    let t = 1.0 / (1.0 + 0.327_591_1 * az);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf_abs = 1.0 - poly * det_exp_neg(az * az);
    0.5 * (1.0 + sign * erf_abs)
}

/// Recomputed §54.0 rule 7 two-arm superiority design metrics (`BD-610.08`).
#[derive(Debug, Clone, PartialEq)]
pub struct SuperiorityDesignMetrics {
    pub standard_error: f64,
    pub power_at_true_effect: f64,
    pub no_benefit_fire_prob_at_true: f64,
    pub no_benefit_fire_prob_at_min: f64,
}

/// Recompute exact SE, planned power at `true_effect`, and `EvidenceOfNoMaterialBenefit` firing
/// probabilities at `true_effect` and at `min_useful_effect` (`BD-610.08`; §54.0 rule 7).
///
/// # Errors
/// Fails on invalid `sigma`, `n_per_arm`, or `z_critical`.
pub fn superiority_design_metrics(
    sigma: f64,
    n_per_arm: u64,
    true_effect: f64,
    min_useful_effect: f64,
    z_critical: f64,
) -> Result<SuperiorityDesignMetrics, String> {
    if !sigma.is_finite() || sigma <= 0.0 {
        return Err(format!("sigma must be finite and > 0, got {sigma}"));
    }
    if n_per_arm == 0 {
        return Err("n_per_arm must be >= 1".to_owned());
    }
    if !true_effect.is_finite() || !min_useful_effect.is_finite() || !z_critical.is_finite() {
        return Err("design parameters must be finite".to_owned());
    }
    let se = (2.0 * sigma * sigma / (n_per_arm as f64)).sqrt();
    let power_at_true_effect = standard_normal_cdf(true_effect / se - z_critical);
    let no_benefit_fire_prob_at_true =
        standard_normal_cdf((min_useful_effect - true_effect) / se - z_critical);
    let no_benefit_fire_prob_at_min = standard_normal_cdf(-z_critical);
    Ok(SuperiorityDesignMetrics {
        standard_error: se,
        power_at_true_effect,
        no_benefit_fire_prob_at_true,
        no_benefit_fire_prob_at_min,
    })
}

/// Validate that a [`StatusRecord`] matches all three exact categorical fields implied by an
/// evaluated [`SuperiorityTrialOutcome`] using its unrounded interval endpoints (`BD-610.08`).
///
/// # Errors
/// Fails if any of `test_disposition`, `scientific_conclusion`, or `portfolio_action` diverges
/// from the outcome or fails §54.0 rule 7 status validation.
pub fn validate_superiority_status_assignment(
    outcome: &SuperiorityTrialOutcome,
    rec: &StatusRecord,
) -> Result<(), String> {
    validate_status_record(rec)?;
    if rec.test_disposition != outcome.test_disposition {
        return Err(format!(
            "status `{}`: test_disposition mismatch (expected `{}`, got `{}`)",
            rec.id,
            outcome.test_disposition.as_str(),
            rec.test_disposition.as_str()
        ));
    }
    if rec.scientific_conclusion != outcome.scientific_conclusion {
        return Err(format!(
            "status `{}`: scientific_conclusion mismatch (expected `{}`, got `{}`; unrounded ci_upper={:.6}, min_useful_effect={:.6})",
            rec.id,
            outcome.scientific_conclusion.as_str(),
            rec.scientific_conclusion.as_str(),
            outcome.ci_upper,
            outcome.min_useful_effect
        ));
    }
    if rec.portfolio_action != outcome.portfolio_action {
        return Err(format!(
            "status `{}`: portfolio_action mismatch (expected `{}`, got `{}`)",
            rec.id,
            outcome.portfolio_action.as_str(),
            rec.portfolio_action.as_str()
        ));
    }
    Ok(())
}

/// Condition evidence paired with a [`ScientificConclusion`] under §54.0 rule 7 (`BD-610.03`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConclusionEvidence {
    pub registered_bound_present: bool,
    pub observed_upper_bound: Option<f64>,
    pub min_useful_effect: f64,
    pub planned_power_only: bool,
    pub witnessed_violation: bool,
    pub registered_refuting_rule: bool,
    pub refuting_observation_made: bool,
}

/// Enforce §54.0 rule 7 conclusion conditions (`BD-610.03`):
/// - `Inconclusive`: always accepted (default).
/// - `EvidenceOfNoMaterialBenefit`: accepted iff a registered bound is present with a finite
///   observed upper bound strictly below `min_useful_effect` (never planned power alone).
/// - `CounterexampleFound`: accepted iff `witnessed_violation` is true.
/// - `Disproven`: accepted iff both `registered_refuting_rule` and `refuting_observation_made`
///   are true.
///
/// # Errors
/// Names the conclusion and missing condition on refusal.
pub fn validate_conclusion_evidence(
    conclusion: ScientificConclusion,
    ev: &ConclusionEvidence,
) -> Result<(), String> {
    match conclusion {
        ScientificConclusion::Inconclusive => Ok(()),
        ScientificConclusion::EvidenceOfNoMaterialBenefit => {
            if ev.planned_power_only {
                return Err(
                    "PD-458: `EvidenceOfNoMaterialBenefit` cannot be inferred from planned power alone"
                        .to_owned(),
                );
            }
            if !ev.registered_bound_present {
                return Err(
                    "§54.0 rule 7: `EvidenceOfNoMaterialBenefit` requires a registered equivalence/upper-effect/futility bound"
                        .to_owned(),
                );
            }
            match ev.observed_upper_bound {
                Some(u)
                    if u.is_finite()
                        && ev.min_useful_effect.is_finite()
                        && u < ev.min_useful_effect =>
                {
                    Ok(())
                }
                Some(u) => Err(format!(
                    "§54.0 rule 7: `EvidenceOfNoMaterialBenefit` requires observed upper bound ({u:.4}) < min_useful_effect ({:.4})",
                    ev.min_useful_effect
                )),
                None => Err(
                    "§54.0 rule 7: `EvidenceOfNoMaterialBenefit` requires an observed upper bound"
                        .to_owned(),
                ),
            }
        }
        ScientificConclusion::CounterexampleFound => {
            if ev.witnessed_violation {
                Ok(())
            } else {
                Err(
                    "§54.0 rule 7: `CounterexampleFound` requires a witnessed deterministic/universal violation"
                        .to_owned(),
                )
            }
        }
        ScientificConclusion::Disproven => {
            if ev.registered_refuting_rule && ev.refuting_observation_made {
                Ok(())
            } else {
                Err(
                    "§54.0 rule 7: `Disproven` requires both a registered refuting rule naming the scoped hypothesis and the refuting observation recorded"
                        .to_owned(),
                )
            }
        }
    }
}

/// Evaluated §54.0 rule 7 two-arm superiority trial outcome (`BD-610.03`, `BD-610.08`).
#[derive(Debug, Clone, PartialEq)]
pub struct SuperiorityTrialOutcome {
    pub observed_diff: f64,
    pub standard_error: f64,
    pub z_stat: f64,
    pub ci_lower: f64,
    pub ci_upper: f64,
    pub min_useful_effect: f64,
    pub test_disposition: TestDisposition,
    pub scientific_conclusion: ScientificConclusion,
    pub portfolio_action: PortfolioAction,
    pub conclusion_rule: Option<String>,
}

/// Evaluate a two-arm superiority comparison under §54.0 rule 7 (`BD-610.03`, `BD-610.08`).
///
/// Matches the §54.0 rule 7 computed fixture (`σ = 1.0`, `n = 63` per arm, one-sided `α = 0.025`,
/// registered minimum useful effect `0.30`):
/// - `observed_diff = 0.20` -> `SE ≈ 0.1782`, 95% CI `[-0.149, 0.549]` -> `CriterionNotMet`,
///   `Inconclusive`, `Stop`.
/// - `observed_diff = -0.10` -> 95% CI `[-0.449, 0.249]` (wholly below `0.30`) ->
///   `CriterionNotMet`, `EvidenceOfNoMaterialBenefit`, `Stop`.
///
/// # Errors
/// Fails on non-finite/non-positive `sigma`, zero `n_per_arm`, or non-finite inputs.
pub fn evaluate_superiority_trial(
    sigma: f64,
    n_per_arm: u64,
    min_useful_effect: f64,
    observed_diff: f64,
    z_critical: f64,
) -> Result<SuperiorityTrialOutcome, String> {
    if !sigma.is_finite() || sigma <= 0.0 {
        return Err(format!("sigma must be finite and > 0, got {sigma}"));
    }
    if n_per_arm == 0 {
        return Err("n_per_arm must be >= 1".to_owned());
    }
    if !min_useful_effect.is_finite() || !observed_diff.is_finite() || !z_critical.is_finite() {
        return Err("trial parameters must be finite".to_owned());
    }
    if z_critical <= 0.0 {
        return Err(format!("z_critical must be > 0, got {z_critical}"));
    }
    let se = (2.0 * sigma * sigma / (n_per_arm as f64)).sqrt();
    let z_stat = observed_diff / se;
    let half_width = z_critical * se;
    let ci_lower = observed_diff - half_width;
    let ci_upper = observed_diff + half_width;

    if z_stat >= z_critical {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Continue,
            conclusion_rule: None,
        })
    } else if ci_upper < min_useful_effect {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::EvidenceOfNoMaterialBenefit,
            portfolio_action: PortfolioAction::Stop,
            conclusion_rule: Some(format!(
                "registered equivalence/upper-effect bound: observed 95% CI upper {ci_upper:.3} < min_useful_effect {min_useful_effect:.3}"
            )),
        })
    } else {
        Ok(SuperiorityTrialOutcome {
            observed_diff,
            standard_error: se,
            z_stat,
            ci_lower,
            ci_upper,
            min_useful_effect,
            test_disposition: TestDisposition::CriterionNotMet,
            scientific_conclusion: ScientificConclusion::Inconclusive,
            portfolio_action: PortfolioAction::Stop,
            conclusion_rule: None,
        })
    }
}

/// Construct and validate a §54.0 rule 7 [`StatusRecord`] for a deterministic universal-assertion
/// violation such as PD-15 mass-closure failure (`BD-610.09`).
///
/// # Errors
/// Fails if scope or witness fields are empty or violate §54.0 rule 7.
pub fn record_deterministic_counterexample(
    id: impl Into<String>,
    subject_id: impl Into<String>,
    evidence: impl Into<String>,
    witness_rule: impl Into<String>,
    scope: StatusScope,
) -> Result<StatusRecord, String> {
    let rec = StatusRecord {
        id: id.into(),
        subject_id: subject_id.into(),
        evidence: evidence.into(),
        scope,
        test_disposition: TestDisposition::CriterionNotMet,
        scientific_conclusion: ScientificConclusion::CounterexampleFound,
        portfolio_action: PortfolioAction::Stop,
        kill_kind: None,
        conclusion_rule: Some(witness_rule.into()),
        reopen_conditions: None,
    };
    validate_status_record(&rec)?;
    Ok(rec)
}

/// Policy descriptor for a status-mapping table checked against PD-458 (`BD-610.03`, `BD-610.09`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusMapPolicy {
    pub maps_every_criterion_not_met_to_disproven: bool,
    pub infers_no_benefit_from_planned_power_alone: bool,
    pub requires_registered_observed_bound_for_no_benefit: bool,
    pub requires_named_refuting_observation_for_disproven: bool,
}

impl StatusMapPolicy {
    /// Honest §54.0 rule 7 policy.
    #[must_use]
    pub const fn honest_rule_7() -> Self {
        Self {
            maps_every_criterion_not_met_to_disproven: false,
            infers_no_benefit_from_planned_power_alone: false,
            requires_registered_observed_bound_for_no_benefit: true,
            requires_named_refuting_observation_for_disproven: true,
        }
    }

    /// Load a [`StatusMapPolicy`] from a TOML file (`BD-610.03`, `BD-610.09`).
    ///
    /// # Errors
    /// Fails on I/O, TOML syntax, or missing/non-boolean policy keys.
    pub fn load_toml(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("read status map `{}` failed: {e}", path.display()))?;
        let root = parse_toml(&raw)
            .map_err(|e| format!("parse status map `{}` failed: {e}", path.display()))?;
        let tbl = root
            .get("status_map")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .unwrap_or(&root);
        let req_bool = |key: &str| -> Result<bool, String> {
            tbl.get(key)
                .and_then(crate::registry_toml::TomlValue::as_bool)
                .ok_or_else(|| {
                    format!(
                        "status map `{}` missing boolean field `{key}`",
                        path.display()
                    )
                })
        };
        Ok(Self {
            maps_every_criterion_not_met_to_disproven: req_bool(
                "maps_every_criterion_not_met_to_disproven",
            )?,
            infers_no_benefit_from_planned_power_alone: req_bool(
                "infers_no_benefit_from_planned_power_alone",
            )?,
            requires_registered_observed_bound_for_no_benefit: req_bool(
                "requires_registered_observed_bound_for_no_benefit",
            )?,
            requires_named_refuting_observation_for_disproven: req_bool(
                "requires_named_refuting_observation_for_disproven",
            )?,
        })
    }
}

/// Reject PD-458 status maps that conflate `CriterionNotMet` with `Disproven` or infer
/// `EvidenceOfNoMaterialBenefit` from planned power alone (`BD-610.03`, `BD-610.09`).
///
/// # Errors
/// Returns every PD-458 / §54.0 rule 7 violation found.
pub fn validate_status_map_policy(policy: &StatusMapPolicy) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    if policy.maps_every_criterion_not_met_to_disproven {
        errs.push(
            "PD-458: status map must never send every `CriterionNotMet` to `Disproven` (§54.0 rule 7)"
                .to_owned(),
        );
    }
    if policy.infers_no_benefit_from_planned_power_alone {
        errs.push(
            "PD-458: status map must never infer `EvidenceOfNoMaterialBenefit` from planned power alone without an observed bound"
                .to_owned(),
        );
    }
    if !policy.requires_registered_observed_bound_for_no_benefit {
        errs.push(
            "§54.0 rule 7: `EvidenceOfNoMaterialBenefit` requires a registered observed equivalence/upper-effect/futility bound"
                .to_owned(),
        );
    }
    if !policy.requires_named_refuting_observation_for_disproven {
        errs.push(
            "§54.0 rule 7: `Disproven` requires a registered rule naming the scoped hypothesis and refuting observation"
                .to_owned(),
        );
    }
    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

/// Directed evidence-dependency edge relation permitted in the BD-610 graph (`BD-610.04`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceRelation {
    /// Bead `to` consumes bead `from`'s scientific output (`EdgeKind::Science` ONLY).
    ScienceBeadEdge,
    /// Dataset / artifact / law `from` supplies evidence to record `to`.
    DatasetToRecord,
    /// Bead `from` produces output artifact / gate / claim `to`.
    BeadProduces,
    /// Claim effect `to` depends on gate `from`.
    GateToClaimEffect,
    /// Operation `to` depends on required evidence `from`.
    EvidenceToOperation,
    /// Claim effect `to` depends on operation `from`.
    OperationToClaimEffect,
}

impl EvidenceRelation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ScienceBeadEdge => "science_edge",
            Self::DatasetToRecord => "dataset_to_record",
            Self::BeadProduces => "bead_produces",
            Self::GateToClaimEffect => "gate_to_claim_effect",
            Self::EvidenceToOperation => "evidence_to_operation",
            Self::OperationToClaimEffect => "operation_to_claim_effect",
        }
    }
}

/// One directed edge in the forward impact graph (`source_dependency -> dependent_record`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EvidenceEdge {
    pub from: String,
    pub to: String,
    pub relation: EvidenceRelation,
}

/// Evidence-dependency graph built strictly from `science` edges and dataset→record links
/// (`BD-610.04`; NEVER `policy` or `resource` edges).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceGraph {
    pub forward: BTreeMap<String, Vec<EvidenceEdge>>,
    pub ignored_policy_edges: usize,
    pub ignored_resource_edges: usize,
}

impl EvidenceGraph {
    /// Build the forward evidence-dependency graph from a compiled [`PlanSpec`].
    #[must_use]
    pub fn from_spec(spec: &PlanSpec) -> Self {
        let mut edge_set: BTreeSet<EvidenceEdge> = BTreeSet::new();
        let mut ignored_policy_edges = 0usize;
        let mut ignored_resource_edges = 0usize;

        for bead in &spec.beads {
            for e in &bead.edges {
                match e.kind {
                    EdgeKind::Science => {
                        // `bead` depends on `e.to` -> forward impact runs `e.to -> bead.id`.
                        edge_set.insert(EvidenceEdge {
                            from: e.to.clone(),
                            to: bead.id.clone(),
                            relation: EvidenceRelation::ScienceBeadEdge,
                        });
                    }
                    EdgeKind::Policy => ignored_policy_edges += 1,
                    EdgeKind::Resource => ignored_resource_edges += 1,
                }
            }
            for dep in &bead.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: bead.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
            for prod in &bead.produces {
                edge_set.insert(EvidenceEdge {
                    from: bead.id.clone(),
                    to: prod.clone(),
                    relation: EvidenceRelation::BeadProduces,
                });
            }
        }

        for ev in &spec.required_evidence {
            edge_set.insert(EvidenceEdge {
                from: ev.id.clone(),
                to: ev.subject_id.clone(),
                relation: EvidenceRelation::DatasetToRecord,
            });
            if let Some(ref pb) = ev.producer_bead {
                edge_set.insert(EvidenceEdge {
                    from: pb.clone(),
                    to: ev.id.clone(),
                    relation: EvidenceRelation::BeadProduces,
                });
            }
        }

        for gate in &spec.gates {
            for dep in &gate.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: gate.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
            for eff_id in &gate.allowed_claim_effects {
                edge_set.insert(EvidenceEdge {
                    from: gate.id.clone(),
                    to: eff_id.clone(),
                    relation: EvidenceRelation::GateToClaimEffect,
                });
            }
        }
        for kill in &spec.kills {
            for dep in &kill.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: kill.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
        }
        for br in &spec.branch_conditions {
            for dep in &br.evidence_deps {
                edge_set.insert(EvidenceEdge {
                    from: dep.clone(),
                    to: br.id.clone(),
                    relation: EvidenceRelation::DatasetToRecord,
                });
            }
        }
        for op in &spec.operations {
            for ev in &op.required_evidence {
                edge_set.insert(EvidenceEdge {
                    from: ev.clone(),
                    to: op.id.clone(),
                    relation: EvidenceRelation::EvidenceToOperation,
                });
            }
            for eff_id in &op.allowed_claim_effects {
                edge_set.insert(EvidenceEdge {
                    from: op.id.clone(),
                    to: eff_id.clone(),
                    relation: EvidenceRelation::OperationToClaimEffect,
                });
            }
        }
        for eff in &spec.allowed_claim_effects {
            for gid in &eff.requires_gates {
                edge_set.insert(EvidenceEdge {
                    from: gid.clone(),
                    to: eff.id.clone(),
                    relation: EvidenceRelation::GateToClaimEffect,
                });
            }
        }

        let mut forward: BTreeMap<String, Vec<EvidenceEdge>> = BTreeMap::new();
        for edge in edge_set {
            forward.entry(edge.from.clone()).or_default().push(edge);
        }
        Self {
            forward,
            ignored_policy_edges,
            ignored_resource_edges,
        }
    }

    /// Compute the exact forward reachable set (strictly downstream of `event`)
    /// along with deterministic shortest witness paths.
    #[must_use]
    pub fn forward_closure(&self, event: &str) -> BTreeMap<String, Vec<String>> {
        let mut paths: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut queue: VecDeque<(String, Vec<String>)> = VecDeque::new();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(event.to_owned());
        queue.push_back((event.to_owned(), vec![event.to_owned()]));

        while let Some((curr, path)) = queue.pop_front() {
            if let Some(edges) = self.forward.get(&curr) {
                for edge in edges {
                    if visited.insert(edge.to.clone()) {
                        let mut next_path = path.clone();
                        next_path.push(edge.to.clone());
                        paths.insert(edge.to.clone(), next_path.clone());
                        queue.push_back((edge.to.clone(), next_path));
                    }
                }
            }
        }
        paths
    }
}

/// One downstream record reached by `xtask plan check --consequences <event>` (`BD-610.05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffectedRecord {
    pub id: String,
    pub kind: String,
    pub scope: Option<StatusScope>,
    pub witness_path: Vec<String>,
}

impl AffectedRecord {
    #[must_use]
    pub fn to_json(&self) -> String {
        let sc = match &self.scope {
            None => "null".to_owned(),
            Some(s) => format!(
                "{{\"hypothesis\":{},\"operation\":{},\"material_family\":{},\"observable\":{},\"domain\":{},\"intended_use\":{}}}",
                jstr(&s.hypothesis),
                jstr(&s.operation),
                jstr(&s.material_family),
                jstr(&s.observable),
                jstr(&s.domain),
                jstr(&s.intended_use)
            ),
        };
        let wp: Vec<String> = self.witness_path.iter().map(|s| jstr(s)).collect();
        format!(
            "{{\"id\":{},\"kind\":{},\"scope\":{sc},\"witness_path\":[{}]}}",
            jstr(&self.id),
            jstr(&self.kind),
            wp.join(",")
        )
    }
}

/// Full result of `cargo xtask plan check --consequences <event>` (`BD-610.05`; `G-VV-101`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsequenceReport {
    pub event: String,
    pub affected: Vec<AffectedRecord>,
    pub requalification_set: Vec<String>,
    pub unaffected_beads: Vec<String>,
    pub ignored_policy_edges: usize,
    pub ignored_resource_edges: usize,
}

impl ConsequenceReport {
    /// True if `record_id` lies in the event's affected consequence set.
    #[must_use]
    pub fn reaches(&self, record_id: &str) -> bool {
        self.affected.iter().any(|a| a.id == record_id)
    }

    #[must_use]
    pub fn to_json(&self) -> String {
        let aff: Vec<String> = self.affected.iter().map(AffectedRecord::to_json).collect();
        let req: Vec<String> = self.requalification_set.iter().map(|s| jstr(s)).collect();
        let unaff: Vec<String> = self.unaffected_beads.iter().map(|s| jstr(s)).collect();
        format!(
            "{{\"gate\":\"G-VV-101\",\"event\":{},\"affected_count\":{},\"affected\":[{}],\"requalification_set\":[{}],\"unaffected_beads\":[{}],\"ignored_policy_edges\":{},\"ignored_resource_edges\":{}}}",
            jstr(&self.event),
            self.affected.len(),
            aff.join(","),
            req.join(","),
            unaff.join(","),
            self.ignored_policy_edges,
            self.ignored_resource_edges
        )
    }
}

impl fmt::Display for ConsequenceReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "G-VV-101 consequences for `{}`: {} affected record(s), {} in requalification set, {} unaffected bead(s) (ignored policy_edges={}, resource_edges={})",
            self.event,
            self.affected.len(),
            self.requalification_set.len(),
            self.unaffected_beads.len(),
            self.ignored_policy_edges,
            self.ignored_resource_edges
        )?;
        for a in &self.affected {
            let scope_tag = a.scope.as_ref().map_or_else(
                || "unscoped".to_owned(),
                |s| format!("{}/{}", s.material_family, s.observable),
            );
            writeln!(
                f,
                "  affected [{}] `{}` ({scope_tag}) via {}",
                a.kind,
                a.id,
                a.witness_path.join(" -> ")
            )?;
        }
        if !self.requalification_set.is_empty() {
            writeln!(
                f,
                "  requalification_set: {}",
                self.requalification_set.join(", ")
            )?;
        }
        if !self.unaffected_beads.is_empty() {
            writeln!(
                f,
                "  unaffected_beads: {}",
                self.unaffected_beads.join(", ")
            )?;
        }
        Ok(())
    }
}

/// Propagate `event` strictly along evidence dependencies in `spec` (`BD-610.05`; `G-VV-101`).
///
/// Accepts both bare record/dataset/law IDs (e.g. `DS-PU-SERIES`, `LAW-VISCO-WLF`) and prefixed
/// §54.0 event tokens (`dataset:<id>`, `law:<id>`).
#[must_use]
pub fn query_consequences(spec: &PlanSpec, event: &str) -> ConsequenceReport {
    let canonical_event = event
        .strip_prefix("dataset:")
        .or_else(|| event.strip_prefix("law:"))
        .unwrap_or(event);
    let graph = EvidenceGraph::from_spec(spec);
    let closure = graph.forward_closure(canonical_event);

    let status_by_id: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.id.as_str(), s))
        .collect();
    let status_by_subject: BTreeMap<&str, &StatusRecord> = spec
        .status_records
        .iter()
        .map(|s| (s.subject_id.as_str(), s))
        .collect();

    let mut kind_map: BTreeMap<&str, (&'static str, Option<StatusScope>)> = BTreeMap::new();
    for g in &spec.gates {
        let sc = g
            .scope
            .clone()
            .or_else(|| {
                g.status_id
                    .as_deref()
                    .and_then(|sid| status_by_id.get(sid))
                    .map(|s| s.scope.clone())
            })
            .or_else(|| {
                status_by_subject
                    .get(g.id.as_str())
                    .map(|s| s.scope.clone())
            });
        kind_map.insert(g.id.as_str(), ("gate", sc));
    }
    for k in &spec.kills {
        let sc = k
            .scope
            .clone()
            .or_else(|| {
                k.status_id
                    .as_deref()
                    .and_then(|sid| status_by_id.get(sid))
                    .map(|s| s.scope.clone())
            })
            .or_else(|| {
                status_by_subject
                    .get(k.id.as_str())
                    .map(|s| s.scope.clone())
            });
        kind_map.insert(k.id.as_str(), ("kill", sc));
    }
    for b in &spec.branch_conditions {
        let sc = b.scope.clone().or_else(|| {
            status_by_subject
                .get(b.id.as_str())
                .map(|s| s.scope.clone())
        });
        kind_map.insert(b.id.as_str(), ("branch_condition", sc));
    }
    for b in &spec.beads {
        let sc = status_by_subject
            .get(b.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(b.id.as_str(), ("bead", sc));
    }
    for ev in &spec.required_evidence {
        kind_map
            .entry(ev.id.as_str())
            .or_insert(("required_evidence", None));
    }
    for op in &spec.operations {
        let sc = status_by_subject
            .get(op.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(op.id.as_str(), ("operation", sc));
    }
    for eff in &spec.allowed_claim_effects {
        let sc = status_by_subject
            .get(eff.id.as_str())
            .map(|s| s.scope.clone());
        kind_map.insert(eff.id.as_str(), ("allowed_claim_effect", sc));
    }

    let mut affected = Vec::with_capacity(closure.len());
    let mut requal: BTreeSet<String> = BTreeSet::new();
    for (id, witness_path) in closure {
        let (kind, scope) = kind_map
            .get(id.as_str())
            .cloned()
            .unwrap_or(("external_node", None));
        if matches!(
            kind,
            "gate" | "kill" | "branch_condition" | "allowed_claim_effect" | "operation"
        ) {
            requal.insert(id.clone());
        }
        affected.push(AffectedRecord {
            id,
            kind: kind.to_owned(),
            scope,
            witness_path,
        });
    }

    let affected_ids: BTreeSet<&str> = affected.iter().map(|a| a.id.as_str()).collect();
    let mut unaffected_beads: Vec<String> = spec
        .beads
        .iter()
        .filter(|b| {
            b.id != event && b.id != canonical_event && !affected_ids.contains(b.id.as_str())
        })
        .map(|b| b.id.clone())
        .collect();
    unaffected_beads.sort();

    ConsequenceReport {
        event: event.to_owned(),
        affected,
        requalification_set: requal.into_iter().collect(),
        unaffected_beads,
        ignored_policy_edges: graph.ignored_policy_edges,
        ignored_resource_edges: graph.ignored_resource_edges,
    }
}

/// G-VV-101 arm validator (`BD-610.06`, `BD-610.07`): verify that every expected affected record
/// is reached and NO record in `must_stay_unaffected` was leaked into by phase adjacency.
///
/// # Errors
/// Names any missing affected record or any leaked unaffected record.
pub fn validate_scoped_propagation(
    report: &ConsequenceReport,
    must_affect: &[&str],
    must_stay_unaffected: &[&str],
) -> Result<(), String> {
    for &id in must_affect {
        if !report.reaches(id) {
            return Err(format!(
                "G-VV-101: event `{}` failed to reach dependent record `{id}`",
                report.event
            ));
        }
    }
    for &id in must_stay_unaffected {
        if report.reaches(id) {
            return Err(format!(
                "G-VV-101: event `{}` leaked into unrelated record `{id}` (phase-adjacency / non-evidence propagation forbidden)",
                report.event
            ));
        }
    }
    Ok(())
}

/// Required G-VV-101 arms (each must appear in both planted=`FAIL` and honest=`PASS` directions).
pub const REQUIRED_G_VV_101_ARMS: &[&str] = &[
    "pu-series-removal",
    "single-law-failure",
    "rule7-fixture-020",
    "rule7-twin-neg010",
    "pd15-counterexample",
    "pd458-status-map",
];

/// Required §50.0 / D1P-025 ledger-ingestion marker on the BD-610.11 G-VV-101 gate record.
pub const BD610_LEDGER_MARKER: &str =
    "ingested into fchem-ledger at BD-142 (§50.0; D1P-025, no BD-084 wait)";

/// Candidate-binding outcome of validating a BD-610.11 G-VV-101 `gate_evidence` record (§50.0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateRecordBinding {
    CurrentPass {
        bound_rev: String,
        arm_count: usize,
    },
    StalePending {
        bound_rev: String,
        candidate_rev: String,
        reason: String,
    },
}

/// Validate a BD-610.11 candidate-bound `docs/delivery/` `gate_evidence` JSON record (BD-063 form)
/// against `candidate_rev` (`§50.0`; `§49.3 rule 2`).
///
/// # Errors
/// Returns every schema defect (missing arm, single-direction arm, missing value/artefact/commit/
/// date, missing `last_run` fields, or missing `fchem_ledger` D1P-025 marker).
pub fn validate_g_vv_101_gate_record(
    json_text: &str,
    candidate_rev: &str,
) -> Result<GateRecordBinding, Vec<String>> {
    let val = parse_json_strict(json_text).map_err(|e| vec![format!("invalid JSON: {e}")])?;
    let Some(root) = val.as_object() else {
        return Err(vec!["gate_evidence record must be a JSON object".to_owned()]);
    };
    let mut errs = Vec::new();
    let req_str = |obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str, errs: &mut Vec<String>| -> String {
        match obj.get(key).and_then(JsonValue::as_str) {
            Some(s) if !s.trim().is_empty() => s.to_owned(),
            _ => {
                errs.push(format!("{ctx}: missing non-empty string `{key}`"));
                String::new()
            }
        }
    };

    let schema = req_str(root, "schema", "root", &mut errs);
    if schema != "fchem.gate-arm-record.v1" {
        errs.push(format!(
            "root: schema must be `fchem.gate-arm-record.v1`, got `{schema}`"
        ));
    }
    let gate_id = req_str(root, "gate_id", "root", &mut errs);
    if gate_id != "G-VV-101" {
        errs.push(format!("root: gate_id must be `G-VV-101`, got `{gate_id}`"));
    }
    let commit = req_str(root, "commit", "root", &mut errs);
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        errs.push(format!(
            "root: commit must be 40-char hex git revision, got `{commit}`"
        ));
    }
    let _date = req_str(root, "date", "root", &mut errs);
    let ledger = req_str(root, "fchem_ledger", "root", &mut errs);
    if !ledger.contains(BD610_LEDGER_MARKER) {
        errs.push(format!(
            "root: `fchem_ledger` must contain `{BD610_LEDGER_MARKER}`"
        ));
    }

    let mut last_run_rev = commit.clone();
    match root.get("last_run").and_then(JsonValue::as_object) {
        None => errs.push("root: missing required `last_run` execution receipt object".to_owned()),
        Some(lr) => {
            last_run_rev = req_str(lr, "commit", "last_run", &mut errs);
            let _ = req_str(lr, "date", "last_run", &mut errs);
            let _ = req_str(lr, "gate_rev", "last_run", &mut errs);
            let _ = req_str(lr, "fixture_rev", "last_run", &mut errs);
            let _ = req_str(lr, "policy_blake3", "last_run", &mut errs);
            let _ = req_str(lr, "scope", "last_run", &mut errs);
            let _ = req_str(lr, "run_env", "last_run", &mut errs);
            let out = req_str(lr, "outcome", "last_run", &mut errs);
            if out != "PASS" {
                errs.push(format!("last_run: outcome must be `PASS`, got `{out}`"));
            }
            if last_run_rev != commit {
                errs.push(format!(
                    "last_run: commit `{last_run_rev}` disagrees with root commit `{commit}`"
                ));
            }
        }
    }

    let mut seen_arms: BTreeSet<String> = BTreeSet::new();
    match root.get("arms").and_then(JsonValue::as_array) {
        None => errs.push("root: missing required `arms` array".to_owned()),
        Some(arms) => {
            for (idx, arm_val) in arms.iter().enumerate() {
                let ctx = format!("arms[{idx}]");
                let Some(arm) = arm_val.as_object() else {
                    errs.push(format!("{ctx}: must be a JSON object"));
                    continue;
                };
                let arm_id = req_str(arm, "arm_id", &ctx, &mut errs);
                if !arm_id.is_empty() && !seen_arms.insert(arm_id.clone()) {
                    errs.push(format!("{ctx}: duplicate arm_id `{arm_id}`"));
                }
                for (dir, expected_outcome) in [("planted", "FAIL"), ("honest", "PASS")] {
                    let dctx = format!("{ctx}({arm_id}).{dir}");
                    match arm.get(dir).and_then(JsonValue::as_object) {
                        None => errs.push(format!(
                            "{dctx}: missing required `{dir}` direction object"
                        )),
                        Some(dobj) => {
                            let outcome = req_str(dobj, "outcome", &dctx, &mut errs);
                            if outcome != expected_outcome {
                                errs.push(format!(
                                    "{dctx}: expected outcome `{expected_outcome}`, got `{outcome}`"
                                ));
                            }
                            let _ = req_str(dobj, "value", &dctx, &mut errs);
                            let _ = req_str(dobj, "artefact", &dctx, &mut errs);
                            let dc = req_str(dobj, "commit", &dctx, &mut errs);
                            if dc != commit {
                                errs.push(format!(
                                    "{dctx}: commit `{dc}` disagrees with record commit `{commit}`"
                                ));
                            }
                            let _ = req_str(dobj, "date", &dctx, &mut errs);
                        }
                    }
                }
            }
        }
    }
    for &req in REQUIRED_G_VV_101_ARMS {
        if !seen_arms.contains(req) {
            errs.push(format!("root: missing required G-VV-101 arm `{req}`"));
        }
    }

    if !errs.is_empty() {
        return Err(errs);
    }
    if last_run_rev != candidate_rev {
        return Ok(GateRecordBinding::StalePending {
            bound_rev: last_run_rev.clone(),
            candidate_rev: candidate_rev.to_owned(),
            reason: format!(
                "gate_evidence bound to `{last_run_rev}`, not candidate `{candidate_rev}`; gate stays PENDING (§50.0)"
            ),
        });
    }
    Ok(GateRecordBinding::CurrentPass {
        bound_rev: last_run_rev,
        arm_count: seen_arms.len(),
    })
}

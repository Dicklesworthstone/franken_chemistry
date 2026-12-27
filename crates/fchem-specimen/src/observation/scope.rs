//! Scope-follows-budget evaluation for [`MeasurementModel`] (plan §7.2 A6, §8.4, §8.7 G-ID-04, OPEN-ID-04; BD-453.03).
//!
//! - Complete same-lab budget (`Repeatability`, `Calibration`, `SpecimenHeterogeneity`, `SystematicCorrection`, each
//!   with a stated dispersion) admits [`ClaimScope::SameLab`] matching the model's `(lab, instrument, method)`.
//! - Arbitrary-lab transfer, [`ClaimScope::CrossLab`], or [`ClaimScope::NewLab`] requires a stated
//!   [`ComponentKind::BetweenLab`] component backed by a [`TransferCondition::RegisteredTransfer`]; otherwise it
//!   refuses `FCHEM-ID-REFERENCE-SCOPE` (never widening scope silently).
//! - An incomplete budget is ALWAYS refused for [`EvidenceRungTarget::ErV`] with `FCHEM-CLM-UNSTATED-UNCERTAINTY`
//!   (A6); for [`EvidenceRungTarget::ErE1`] it is admitted ONLY with an explicit [`DeclaredBracket`] reporting
//!   bounds, their source, and sensitivity (G-ID-04; OPEN-ID-04).

use crate::observation::measurement::{
    ComponentKind, LabId, MeasurementModel, MethodId, ReferenceScope, TransferCondition,
    VarianceEstimate,
};
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use crate::blank;

/// The four components mandatory for a complete same-lab uncertainty budget (§7.2 A6, §8.4).
pub const REQUIRED_SAME_LAB_COMPONENTS: [ComponentKind; 4] = [
    ComponentKind::Repeatability,
    ComponentKind::Calibration,
    ComponentKind::SpecimenHeterogeneity,
    ComponentKind::SystematicCorrection,
];

/// Evidence rung at which a reference observation is being admitted (§6.5, §8.7 G-ID-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceRungTarget {
    /// Reference-anchored validation (strict A6 completeness and scope match; incomplete budgets always refuse).
    ErV,
    /// Benchmark / exploration evaluation (incomplete budgets or OPEN-ID-04 cross-lab DSC may enter ONLY with a
    /// declared bracket and sensitivity report).
    ErE1,
}

/// Claim scope requested against a reference's [`MeasurementModel`] (§8.4, §8.7).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimScope {
    SameLab {
        lab: LabId,
        instrument: String,
        method: MethodId,
    },
    CrossLab {
        target_population: String,
        required_applicability: Option<String>,
    },
    NewLab {
        target_lab: LabId,
        method: MethodId,
        required_applicability: Option<String>,
    },
}

impl ClaimScope {
    /// Validate non-blank text fields on a [`ClaimScope`].
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::SameLab { instrument, .. } => {
                if blank(instrument) {
                    return Err(Refusal::missing(
                        "claim instrument",
                        "Supply a non-blank instrument for ClaimScope::SameLab.",
                    )
                    .into());
                }
            }
            Self::CrossLab {
                target_population,
                required_applicability,
            } => {
                if blank(target_population) {
                    return Err(Refusal::missing(
                        "target_population",
                        "Supply a non-blank target_population for ClaimScope::CrossLab.",
                    )
                    .into());
                }
                if required_applicability.as_deref().is_some_and(blank) {
                    return Err(Refusal::missing(
                        "required_applicability",
                        "Supply a non-blank applicability or None for ClaimScope::CrossLab.",
                    )
                    .into());
                }
            }
            Self::NewLab {
                required_applicability,
                ..
            } => {
                if required_applicability.as_deref().is_some_and(blank) {
                    return Err(Refusal::missing(
                        "required_applicability",
                        "Supply a non-blank applicability or None for ClaimScope::NewLab.",
                    )
                    .into());
                }
            }
        }
        Ok(())
    }
}

/// Explicit uncertainty bracket for an incomplete budget or OPEN-ID-04 DSC cross-lab use under ER-E1 (§8.7 G-ID-04).
#[derive(Clone, Debug, PartialEq)]
pub struct DeclaredBracket {
    pub lower_sd: f64,
    pub upper_sd: f64,
    pub unit: String,
    pub bounds_source: String,
    pub sensitivity_report: String,
}

impl DeclaredBracket {
    pub fn new(
        lower_sd: f64,
        upper_sd: f64,
        unit: impl Into<String>,
        bounds_source: impl Into<String>,
        sensitivity_report: impl Into<String>,
    ) -> Result<Self> {
        let bracket = Self {
            lower_sd,
            upper_sd,
            unit: unit.into(),
            bounds_source: bounds_source.into(),
            sensitivity_report: sensitivity_report.into(),
        };
        bracket.validate()?;
        Ok(bracket)
    }

    /// Validate all bounds and metadata fields (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        if !self.lower_sd.is_finite() || self.lower_sd < 0.0 {
            return Err(Error::OutOfDomain {
                field: "lower_sd",
                value: self.lower_sd.to_string(),
            });
        }
        if !self.upper_sd.is_finite() || self.upper_sd < self.lower_sd {
            return Err(Error::OutOfDomain {
                field: "upper_sd",
                value: format!("{} < lower_sd {}", self.upper_sd, self.lower_sd),
            });
        }
        if blank(&self.unit) {
            return Err(Refusal::missing(
                "bracket unit",
                "Supply a non-blank unit for DeclaredBracket.",
            )
            .into());
        }
        if blank(&self.bounds_source) {
            return Err(Refusal::missing(
                "bounds_source",
                "Cite the source of the declared bracket bounds.",
            )
            .into());
        }
        if blank(&self.sensitivity_report) {
            return Err(Refusal::missing(
                "sensitivity_report",
                "Report sensitivity of the ER-E1 metric across the declared bracket.",
            )
            .into());
        }
        Ok(())
    }
}

/// Admission outcome of [`evaluate_reference_scope`].
#[derive(Clone, Debug, PartialEq)]
pub enum ScopeDecision {
    /// Budget is complete and covers the requested claim scope; carries the compiled C128 variance estimate.
    Admitted {
        scope_covered: ReferenceScope,
        compiled: VarianceEstimate,
    },
    /// ER-E1-only admission with an explicit declared bracket for missing uncertainty components (G-ID-04; OPEN-ID-04).
    AdmittedErE1WithBracket {
        bracket: DeclaredBracket,
        missing_components: Vec<ComponentKind>,
    },
}

/// Return the subset of [`REQUIRED_SAME_LAB_COMPONENTS`] absent or `Unstated` in `model`.
#[must_use]
pub fn missing_same_lab_components(model: &MeasurementModel) -> Vec<ComponentKind> {
    REQUIRED_SAME_LAB_COMPONENTS
        .into_iter()
        .filter(|kind| {
            !model
                .components
                .iter()
                .any(|c| c.kind == *kind && c.value.effective_sigma().is_some())
        })
        .collect()
}

/// Check whether `model` has a stated `BetweenLab` component whose [`TransferCondition`] authorizes transfer to
/// `required_applicability` (if specified).
#[must_use]
pub fn has_identified_between_lab_transfer(
    model: &MeasurementModel,
    required_applicability: Option<&str>,
) -> bool {
    model.components.iter().any(|c| {
        if c.kind != ComponentKind::BetweenLab || c.value.effective_sigma().is_none() {
            return false;
        }
        match &c.transfer {
            TransferCondition::RegisteredTransfer { applicability, .. } => {
                required_applicability.is_none_or(|req| applicability == req)
            }
            TransferCondition::SameScopeOnly { .. }
            | TransferCondition::NoTransferEvidence { .. } => false,
        }
    })
}

/// Evaluate whether `model` supports `claim_scope` at `target` (G-ID-04; OPEN-ID-04; BD-453.03).
///
/// Order- and source-renaming-invariant: permuting `model.components` or consistently renaming `source` IDs
/// produces an identical [`ScopeDecision`] or refusal code.
pub fn evaluate_reference_scope(
    model: &MeasurementModel,
    claim_scope: &ClaimScope,
    target: EvidenceRungTarget,
    er_e1_bracket: Option<DeclaredBracket>,
) -> Result<ScopeDecision> {
    // 1. Validate model and claim scope integrity (including BD-452 FCHEM-CLM-SOURCE-DOUBLE-COUNT).
    model.validate()?;
    claim_scope.validate()?;

    // 2. Check same-lab budget completeness (A6).
    let missing = missing_same_lab_components(model);
    if !missing.is_empty() {
        return match target {
            EvidenceRungTarget::ErV => Err(Refusal::new(
                RefusalCode::UnstatedUncertainty,
                format!(
                    "incomplete MeasurementModel for ER-V (A6): missing stated components {missing:?}"
                ),
                "Supply stated Repeatability, Calibration, SpecimenHeterogeneity, and SystematicCorrection components before ER-V admission.",
            )
            .into()),
            EvidenceRungTarget::ErE1 => match er_e1_bracket {
                Some(bracket) => {
                    bracket.validate()?;
                    Ok(ScopeDecision::AdmittedErE1WithBracket {
                        bracket,
                        missing_components: missing,
                    })
                }
                None => Err(Refusal::new(
                    RefusalCode::UnstatedUncertainty,
                    format!(
                        "incomplete MeasurementModel for ER-E1 without a DeclaredBracket: missing {missing:?}"
                    ),
                    "Supply a DeclaredBracket with bounds_source and sensitivity_report for ER-E1, or complete the MeasurementModel.",
                )
                .into()),
            },
        };
    }

    // 3. Budget has all four same-lab components; now enforce Scope-follows-budget (§8.4, §8.7).
    match claim_scope {
        ClaimScope::SameLab {
            lab,
            instrument,
            method,
        } => {
            let exact_same_lab = matches!(
                &model.scope,
                ReferenceScope::SameLab {
                    lab: ml,
                    instrument: mi,
                    method: mm,
                } if ml == lab && mi == instrument && mm == method
            );
            if exact_same_lab {
                let compiled = model.compile_c128_l_lab_mean(1)?;
                return Ok(ScopeDecision::Admitted {
                    scope_covered: model.scope.clone(),
                    compiled,
                });
            }
            // Different lab/instrument/method or cross-lab reference offered for a lab claim:
            // requires an identified BetweenLab component with RegisteredTransfer.
            if has_identified_between_lab_transfer(model, None) {
                let compiled = model.compile_c128_l_lab_mean(1)?;
                Ok(ScopeDecision::Admitted {
                    scope_covered: model.scope.clone(),
                    compiled,
                })
            } else {
                Err(Refusal::new(
                    RefusalCode::ReferenceScope,
                    format!(
                        "same-lab reference ({:?}) cannot transfer to different lab/instrument/method ({}, {}, {}) without an identified BetweenLab component and RegisteredTransfer",
                        model.scope,
                        lab.as_str(),
                        instrument,
                        method.as_str()
                    ),
                    "Match the reference's (lab, instrument, method) for SameLab use, or acquire an identified BetweenLab transfer study.",
                )
                .into())
            }
        }
        ClaimScope::CrossLab {
            target_population,
            required_applicability,
        } => {
            if has_identified_between_lab_transfer(model, required_applicability.as_deref()) {
                let compiled = model.compile_c128_l_lab_mean(1)?;
                Ok(ScopeDecision::Admitted {
                    scope_covered: model.scope.clone(),
                    compiled,
                })
            } else if target == EvidenceRungTarget::ErE1
                && let Some(bracket) = er_e1_bracket
            {
                bracket.validate()?;
                // OPEN-ID-04: e.g. DSC reference at ER-E1 may report a declared bracket and sensitivity
                // when BetweenLab is unmeasured; ER-V ALWAYS refuses FCHEM-ID-REFERENCE-SCOPE.
                Ok(ScopeDecision::AdmittedErE1WithBracket {
                    bracket,
                    missing_components: vec![ComponentKind::BetweenLab],
                })
            } else {
                Err(Refusal::new(
                    RefusalCode::ReferenceScope,
                    format!(
                        "cross-lab claim for `{target_population}` refused: MeasurementModel lacks an identified BetweenLab component with matching RegisteredTransfer"
                    ),
                    "Keep the claim at SameLab scope, supply a BetweenLab component with a matching RegisteredTransfer, or for ER-E1 supply a DeclaredBracket (OPEN-ID-04).",
                )
                .into())
            }
        }
        ClaimScope::NewLab {
            target_lab,
            method,
            required_applicability,
        } => {
            if has_identified_between_lab_transfer(model, required_applicability.as_deref()) {
                let compiled = model.compile_c128_l_lab_mean(1)?;
                Ok(ScopeDecision::Admitted {
                    scope_covered: model.scope.clone(),
                    compiled,
                })
            } else if target == EvidenceRungTarget::ErE1
                && let Some(bracket) = er_e1_bracket
            {
                bracket.validate()?;
                Ok(ScopeDecision::AdmittedErE1WithBracket {
                    bracket,
                    missing_components: vec![ComponentKind::BetweenLab],
                })
            } else {
                Err(Refusal::new(
                    RefusalCode::ReferenceScope,
                    format!(
                        "new-lab transfer to lab `{}` (method `{}`) refused: MeasurementModel lacks an identified BetweenLab component with matching RegisteredTransfer",
                        target_lab.as_str(),
                        method.as_str()
                    ),
                    "Keep the claim within the reference lab's SameLab scope, or supply an identified BetweenLab transfer component.",
                )
                .into())
            }
        }
    }
}

//! G-ID-04 pack-level lint over a reference card's declared §8.4 uncertainty-component fields (BD-126.03).
//!
//! Reads ONLY declared card fields — NEVER a `MeasurementModel` type (BD-453 owns `MeasurementModel` and G-ID-04's
//! scope arms; R1P-096). A reference card offered for ER-V missing a required component for its scope, carrying only
//! an undecomposed `sigma_r` / `sigma_R` field, or offering a DSC reference cross-lab (OPEN-ID-04) is refused
//! `FCHEM-DATA-AXES-MISSING` at lint; its ER-V use refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY` (A6). Never emits
//! query-time codes `FCHEM-ID-MISSING-AXIS` or `FCHEM-ID-REFERENCE-SCOPE`.

use crate::lint::durability_axes::{AxisValue, axes_refusal, parse_card_fields};
use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;

/// The four declared §8.4 components required for a complete same-lab ER-V budget.
pub const SAME_LAB_COMPONENT_FIELDS: [&str; 4] = [
    "repeatability",
    "calibration",
    "specimen_heterogeneity",
    "systematic",
];

/// Additional declared §8.4 fields required for cross-lab ER-V use (A6; EP-11).
pub const CROSS_LAB_EXTRA_FIELDS: [&str; 2] = ["between_lab", "transfer_design"];

/// Declared scope on a reference card (raw card field, not `fchem_specimen::ReferenceScope`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeclaredReferenceScope {
    SameLab,
    CrossLab,
}

impl DeclaredReferenceScope {
    pub fn parse(raw: &str) -> Result<Self> {
        match raw {
            "same_lab" | "same-lab" => Ok(Self::SameLab),
            "cross_lab" | "cross-lab" | "new_lab" => Ok(Self::CrossLab),
            other => Err(axes_refusal(format!(
                "invalid `reference_scope` {other:?} (expected `same_lab` or `cross_lab`)"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SameLab => "same_lab",
            Self::CrossLab => "cross_lab",
        }
    }
}

/// Declared target evidence rung on a reference card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeclaredRung {
    ErV,
    ErE1,
}

/// A reference card's raw declared §8.4 uncertainty-component fields (never `MeasurementModel`).
#[derive(Clone, Debug, PartialEq)]
pub struct DeclaredReferenceCard {
    pub card_id: String,
    pub method: String,
    pub scope: DeclaredReferenceScope,
    pub rung: DeclaredRung,
    pub fields: BTreeMap<String, AxisValue>,
}

impl DeclaredReferenceCard {
    /// Parse declared reference-card fields from line-oriented text (order-independent).
    pub fn parse(text: &str) -> Result<Self> {
        let mut fields = parse_card_fields(text)?;
        let card_id = match fields.remove("card_id").or_else(|| fields.remove("id")) {
            Some(AxisValue::Declared(s)) => s,
            _ => "unnamed-reference-card".to_owned(),
        };
        let method = match fields.remove("method") {
            Some(AxisValue::Declared(s)) => s.to_ascii_lowercase(),
            _ => "unspecified".to_owned(),
        };
        let scope = match fields.remove("reference_scope").or_else(|| fields.remove("scope")) {
            Some(AxisValue::Declared(s)) => DeclaredReferenceScope::parse(&s)?,
            _ => DeclaredReferenceScope::SameLab,
        };
        let rung = match fields.remove("offered_for").or_else(|| fields.remove("rung")) {
            Some(AxisValue::Declared(s)) if s.eq_ignore_ascii_case("ER-E1") => DeclaredRung::ErE1,
            _ => DeclaredRung::ErV,
        };
        Ok(Self { card_id, method, scope, rung, fields })
    }
}

/// Pack-level lint record storing whether a reference card passed for ER-V.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceLintRecord {
    pub card_id: String,
    pub scope: DeclaredReferenceScope,
    admitted_for_er_v: bool,
    pub missing_fields: Vec<String>,
    pub lint_refusal: Option<Refusal>,
}

impl ReferenceLintRecord {
    /// Whether the pack-level lint admitted the card for ER-V. Only [`lint_reference_card`] sets it, so a consumer
    /// cannot assemble an admitted record by hand and pass it to [`check_er_v_admissibility`] (FW-56.03).
    #[must_use]
    pub fn admitted_for_er_v(&self) -> bool {
        self.admitted_for_er_v
    }
}

fn component_declared(fields: &BTreeMap<String, AxisValue>, canonical: &str) -> bool {
    let aliases: &[&str] = match canonical {
        "specimen_heterogeneity" => &["specimen_heterogeneity", "specimen"],
        "systematic" => &["systematic", "systematic_correction"],
        _ => &[canonical],
    };
    aliases.iter().any(|&k| match fields.get(k) {
        Some(AxisValue::Numeric { lo, hi }) => lo.is_finite() && hi.is_finite() && *lo >= 0.0 && lo <= hi,
        Some(AxisValue::Declared(s)) => !s.trim().is_empty(),
        Some(AxisValue::KnownUnknown) | None => false,
    })
}

/// Lint a reference card's declared §8.4 component fields (G-ID-04 pack-level lint arm; BD-126.03).
pub fn lint_reference_card(card: &DeclaredReferenceCard) -> ReferenceLintRecord {
    if card.rung == DeclaredRung::ErE1 {
        return ReferenceLintRecord {
            card_id: card.card_id.clone(),
            scope: card.scope,
            admitted_for_er_v: false,
            missing_fields: Vec::new(),
            lint_refusal: None,
        };
    }
    let mut missing = Vec::new();
    for &field in &SAME_LAB_COMPONENT_FIELDS {
        if !component_declared(&card.fields, field) {
            missing.push(field.to_owned());
        }
    }
    if card.scope == DeclaredReferenceScope::CrossLab {
        for &field in &CROSS_LAB_EXTRA_FIELDS {
            if !component_declared(&card.fields, field) {
                missing.push(field.to_owned());
            }
        }
    }
    let has_only_sigma_r = card.fields.contains_key("sigma_R")
        || card.fields.contains_key("sigma_r_reproducibility")
        || card.fields.contains_key("reproducibility_sigma_R");
    let dsc_cross_lab = card.method == "dsc" && card.scope == DeclaredReferenceScope::CrossLab;

    if dsc_cross_lab {
        let refusal = axes_refusal(format!(
            "DSC reference card `{}` cannot be offered at cross_lab scope for ER-V under OPEN-ID-04 (same_lab only until a between-lab DSC component is identified)",
            card.card_id
        ));
        return ReferenceLintRecord {
            card_id: card.card_id.clone(),
            scope: card.scope,
            admitted_for_er_v: false,
            missing_fields: if missing.is_empty() {
                vec!["between_lab".to_owned()]
            } else {
                missing
            },
            lint_refusal: Some(refusal),
        };
    }
    if !missing.is_empty() {
        let note = if has_only_sigma_r {
            " (a single undecomposed sigma_R field never supplies §8.4 component fields)"
        } else {
            ""
        };
        let refusal = axes_refusal(format!(
            "ER-V reference card `{}` (scope `{}`) is missing declared §8.4 component fields [{}]{note}",
            card.card_id,
            card.scope.as_str(),
            missing.join(", ")
        ));
        return ReferenceLintRecord {
            card_id: card.card_id.clone(),
            scope: card.scope,
            admitted_for_er_v: false,
            missing_fields: missing,
            lint_refusal: Some(refusal),
        };
    }
    ReferenceLintRecord {
        card_id: card.card_id.clone(),
        scope: card.scope,
        admitted_for_er_v: true,
        missing_fields: Vec::new(),
        lint_refusal: None,
    }
}

/// Parse and lint reference-card text (verdict independent of field order).
pub fn lint_reference_text(text: &str) -> Result<ReferenceLintRecord> {
    Ok(lint_reference_card(&DeclaredReferenceCard::parse(text)?))
}

/// Consumer-side ER-V admissibility check (§7.2 A6; BD-126.03): refuses `FCHEM-CLM-UNSTATED-UNCERTAINTY`
/// whenever the pack-level lint refused the card for ER-V.
pub fn check_er_v_admissibility(record: &ReferenceLintRecord) -> Result<()> {
    if record.admitted_for_er_v {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::UnstatedUncertainty,
        format!(
            "ER-V use of reference card `{}` (scope `{}`) refused under A6: missing §8.4 component fields [{}]",
            record.card_id,
            record.scope.as_str(),
            record.missing_fields.join(", ")
        ),
        "declare every required §8.4 uncertainty-component field on the reference card, or downgrade to ER-E1 with a declared bracket",
    ))
}

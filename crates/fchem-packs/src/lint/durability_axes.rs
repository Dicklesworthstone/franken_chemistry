//! Durability-card mandatory-axis lint (plan §8.3, §8.7, §30.4 rules 3–4; G-ID-03; BD-126.01).
//!
//! Any key on a durability card requires the seven §8.3 axes. Declared values (`dark`, `air`, `no-cleaner`) are
//! never defaulted when absent, unknown context is declared explicitly via `*_known [0,0]` (INV-ID-03), specimen
//! state never appears in the property key (INV-ID-02), and this lint emits only `FCHEM-DATA-AXES-MISSING` (never
//! query-time codes `FCHEM-ID-MISSING-AXIS` or `FCHEM-ID-REFERENCE-SCOPE`).

use crate::refusal::{Refusal, Result, Rule};
use std::collections::BTreeMap;

/// The seven mandatory §8.3 durability-card axes.
pub const DURABILITY_REQUIRED_AXES: [&str; 7] = [
    "skin_oil_exposure",
    "sebum_condition_known",
    "recovery_time",
    "counterface_class",
    "radiant_dose_known",
    "oxygen_availability",
    "cleaner_exposure_known",
];

/// Specimen-state axes that must never be folded into a property key (INV-ID-02; §30.4 rule 3).
pub const STATE_AXES: [&str; 5] = [
    "cure_state",
    "aging_checkpoint",
    "moisture_content",
    "recovery_time",
    "counterface_class",
];

/// Suffix for explicit unknown-context flags (`*_known [0,0]`, INV-ID-03).
pub const KNOWN_SUFFIX: &str = "_known";

/// One declared field or axis value on a card (never defaulted when absent).
#[derive(Clone, Debug, PartialEq)]
pub enum AxisValue {
    /// Finite scalar or closed interval `[lo, hi]` with `lo <= hi`.
    Numeric { lo: f64, hi: f64 },
    /// Non-blank declared label (e.g. `"dark"`, `"air"`, `"no-cleaner"`, `"original_thickness"`).
    Declared(String),
    /// Explicitly unknown context (`*_known [0,0]`, INV-ID-03); never treated as numeric zero.
    KnownUnknown,
}

impl AxisValue {
    pub fn scalar(v: f64) -> Self {
        Self::Numeric { lo: v, hi: v }
    }

    pub fn declared(s: impl Into<String>) -> Self {
        Self::Declared(s.into())
    }

    pub(crate) fn is_valid_stated(&self) -> bool {
        match self {
            Self::Numeric { lo, hi } => lo.is_finite() && hi.is_finite() && lo <= hi,
            Self::Declared(s) => !s.trim().is_empty(),
            Self::KnownUnknown => false,
        }
    }
}

/// Order-independent `key = value` (or `key\tvalue`) card parser shared across BD-126 lints.
pub fn parse_card_fields(text: &str) -> Result<BTreeMap<String, AxisValue>> {
    let mut fields = BTreeMap::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .or_else(|| line.split_once('\t'))
            .ok_or_else(|| axes_refusal(format!("line {}: malformed card field {line:?}", idx + 1)))?;
        let key = k.trim();
        let val = parse_axis_value(key, v.trim())?;
        if let Some(prev) = fields.insert(key.to_owned(), val.clone())
            && prev != val
        {
            return Err(axes_refusal(format!("conflicting duplicate field `{key}`")));
        }
    }
    Ok(fields)
}

fn parse_axis_value(key: &str, raw: &str) -> Result<AxisValue> {
    if raw.is_empty() {
        return Err(axes_refusal(format!("axis `{key}` has blank value")));
    }
    if let Some(inner) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        let mut parts = inner.split(',').map(str::trim);
        let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
            return Err(axes_refusal(format!("axis `{key}` interval must have two bounds")));
        };
        let lo: f64 = a.parse().map_err(|_| axes_refusal(format!("axis `{key}` bad lower bound {a:?}")))?;
        let hi: f64 = b.parse().map_err(|_| axes_refusal(format!("axis `{key}` bad upper bound {b:?}")))?;
        if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
            return Err(axes_refusal(format!("axis `{key}` has non-finite or inverted interval")));
        }
        if key.ends_with(KNOWN_SUFFIX) && lo == 0.0 && hi == 0.0 {
            return Ok(AxisValue::KnownUnknown);
        }
        return Ok(AxisValue::Numeric { lo, hi });
    }
    if let Some(quoted) = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        if quoted.trim().is_empty() {
            return Err(axes_refusal(format!("axis `{key}` has empty string value")));
        }
        return Ok(AxisValue::Declared(quoted.to_owned()));
    }
    if let Ok(num) = raw.parse::<f64>() {
        if !num.is_finite() {
            return Err(axes_refusal(format!("axis `{key}` has non-finite number")));
        }
        return Ok(AxisValue::Numeric { lo: num, hi: num });
    }
    Ok(AxisValue::Declared(raw.to_owned()))
}

pub(crate) fn axes_refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        Rule::AxesMissing,
        reason,
        "declare every mandatory axis explicitly on the card (or `<axis>_known [0,0]` where unknown; never default)",
    )
}

/// Check whether `axis` is satisfied in `fields` (accepting explicit `*_known [0,0]` unless `forbid_unknown`).
pub(crate) fn axis_satisfied(fields: &BTreeMap<String, AxisValue>, axis: &str, forbid_unknown: bool) -> bool {
    if axis.ends_with(KNOWN_SUFFIX) {
        return match fields.get(axis) {
            Some(AxisValue::KnownUnknown) => !forbid_unknown,
            Some(v) => v.is_valid_stated(),
            None => false,
        };
    }
    let known_key = format!("{axis}{KNOWN_SUFFIX}");
    if matches!(fields.get(&known_key), Some(AxisValue::KnownUnknown)) {
        return !forbid_unknown;
    }
    match fields.get(axis) {
        Some(AxisValue::Numeric { lo, hi }) => lo.is_finite() && hi.is_finite() && lo <= hi,
        Some(AxisValue::Declared(s)) => !s.trim().is_empty(),
        Some(AxisValue::KnownUnknown) | None => false,
    }
}

/// Check that a property key never folds in specimen state (INV-ID-02; §30.4 rule 3).
pub(crate) fn reject_state_in_key(key: &str, state_axes: &[&str]) -> Result<()> {
    for &state in state_axes {
        if key.contains(state) {
            return Err(axes_refusal(format!(
                "property key `{key}` embeds specimen state `{state}` (INV-ID-02); carry `{state}` as a mandatory axis"
            )));
        }
    }
    Ok(())
}

/// A parsed durability card subject to G-ID-03.
#[derive(Clone, Debug, PartialEq)]
pub struct DurabilityCard {
    pub card_id: String,
    pub property_key: String,
    pub axes: BTreeMap<String, AxisValue>,
}

impl DurabilityCard {
    /// Parse a durability card from line-oriented `key = value` text (order-independent).
    pub fn parse(text: &str) -> Result<Self> {
        let mut fields = parse_card_fields(text)?;
        let card_id = match fields.remove("card_id").or_else(|| fields.remove("id")) {
            Some(AxisValue::Declared(s)) => s,
            _ => "unnamed-durability-card".to_owned(),
        };
        let property_key = match fields.remove("property").or_else(|| fields.remove("key")) {
            Some(AxisValue::Declared(s)) => s,
            _ => return Err(axes_refusal("durability card omits `property` key")),
        };
        Ok(Self { card_id, property_key, axes: fields })
    }
}

/// Lint one durability card against the seven mandatory §8.3 axes (G-ID-03; BD-126.01).
pub fn lint_durability_card(card: &DurabilityCard) -> Result<()> {
    reject_state_in_key(&card.property_key, &STATE_AXES)?;
    for &axis in &DURABILITY_REQUIRED_AXES {
        if !axis_satisfied(&card.axes, axis, false) {
            return Err(axes_refusal(format!(
                "durability card `{}` (key `{}`) is missing mandatory §8.3 axis `{axis}`",
                card.card_id, card.property_key
            )));
        }
    }
    Ok(())
}

/// Parse and lint durability-card text in one call (verdict independent of field order).
pub fn lint_durability_text(text: &str) -> Result<()> {
    lint_durability_card(&DurabilityCard::parse(text)?)
}

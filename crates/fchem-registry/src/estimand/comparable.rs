//! Metrological comparability (`comparable`), card-selection ambiguity (`FCHEM-ID-SOURCE-AMBIGUOUS`),
//! and joint axis support (`FCHEM-ID-JOINT-SUPPORT`) (`BD-454.03`, `.04`, `.05`; §8.1, §8.7, §29.6;
//! **INV-ID-04**, **INV-ID-06**, **OPEN-ID-01**, **G-ID-70**).

use super::{
    CalibrationStatus, ConditionAxis, Estimand, EstimandId, ProtocolTransfer, ProtocolTransferId,
    canon_zero,
};
use crate::record::keys::{AnchorRole, AxisState, KeyQuery, KeyRegistry, is_snake_case};
use crate::refusal::{Error, Refusal, RefusalCode, Result};
use std::collections::BTreeMap;

/// Structured explanation for [`Comparability::Incomparable`], carrying the canonical §29.6 code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncomparableReason {
    pub code: RefusalCode,
    pub detail: String,
}

impl IncomparableReason {
    pub fn new(code: RefusalCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }

    pub fn into_refusal(self, repair: impl Into<String>) -> Refusal {
        Refusal::new(self.code, self.detail, repair)
    }
}

/// Verdict of [`comparable`] (§8.1 verbatim; `BD-454.03`): run BEFORE any pooling, scoring or anchoring.
#[derive(Clone, Debug, PartialEq)]
pub enum Comparability {
    /// Identical calibrated estimand (all 5 fields match, including exact operator reference).
    Same,
    /// Distinct estimands or implementations bridged by a registered, in-domain [`ProtocolTransfer`]
    /// whose `uncertainty: UncertaintySourceId` MUST be carried into `fchem-claim::budget` (`BD-452.02`).
    TransferRequired(Box<ProtocolTransfer>),
    /// Cannot be pooled, scored, or anchored together; carries the canonical §29.6 refusal code.
    Incomparable(IncomparableReason),
}

/// Registry of explicit [`ProtocolTransfer`] records (`BD-454.03`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransferRegistry {
    transfers: BTreeMap<ProtocolTransferId, ProtocolTransfer>,
}

impl TransferRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a [`ProtocolTransfer`], validating all invariants and rejecting duplicate IDs or
    /// conflicting registrations for the same `(from, to, version)` endpoint pair.
    pub fn register(&mut self, transfer: ProtocolTransfer) -> Result<ProtocolTransferId> {
        transfer.validate()?;
        let id = transfer.id();
        if self.transfers.contains_key(&id) {
            return Err(Error::rejected(format!(
                "ProtocolTransfer `{}` is already registered",
                id.display()
            )));
        }
        if self.transfers.values().any(|t| {
            t.from == transfer.from && t.to == transfer.to && t.version == transfer.version
        }) {
            return Err(Error::rejected(
                "conflicting ProtocolTransfer already registered for (from, to, version)",
            ));
        }
        self.transfers.insert(id, transfer);
        Ok(id)
    }

    pub fn len(&self) -> usize {
        self.transfers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transfers.is_empty()
    }

    /// Look up the highest-version registered transfer covering `(from -> to)` within its domain.
    /// Deterministic regardless of registration order (`BTreeMap` + `(version, id)` tie-break).
    pub fn find(&self, from: &Estimand, to: &Estimand) -> Option<&ProtocolTransfer> {
        self.transfers
            .iter()
            .filter(|(_, t)| {
                t.validate().is_ok()
                    && t.from.matches(from)
                    && t.to.matches(to)
                    && t.domain_covers(&from.condition)
                    && t.domain_covers(&to.condition)
            })
            .max_by(|(id_a, a), (id_b, b)| a.version.cmp(&b.version).then_with(|| id_a.cmp(id_b)))
            .map(|(_, t)| t)
    }
}

/// Metrological comparability check (§8.1; `BD-454.03`, `G-ID-70`).
///
/// Rules (fail closed, evaluated in strict order):
/// 1. Any `CalibrationStatus::Uncalibrated` operator/axis inherits NO metrological equivalence and
///    is ALWAYS `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)` (even for identical extraction code).
/// 2. Exact equality across all five [`Estimand`] fields (including `MeasurementOperatorRef`)
///    returns `Same` (symmetric; never crosses differing operators, `BD-454.06`).
/// 3. A registered in-domain [`ProtocolTransfer`] matching `(a -> b)` returns
///    `TransferRequired(transfer)` carrying `transfer.uncertainty: UncertaintySourceId`.
/// 4. Differing `MethodFamily` without a transfer returns `Incomparable(FCHEM-ID-POOLED-METHOD)`
///    (INV-ID-04).
/// 5. Any other convention or estimand mismatch (including PD-176 DSC midpoint relabelled as onset)
///    returns `Incomparable(FCHEM-ID-ESTIMAND-MISMATCH)`.
pub fn comparable(a: &Estimand, b: &Estimand, transfers: &TransferRegistry) -> Comparability {
    if let Err(err) = a.validate() {
        return Comparability::Incomparable(IncomparableReason::new(
            RefusalCode::EstimandMismatch,
            format!("left estimand failed validation: {err}"),
        ));
    }
    if let Err(err) = b.validate() {
        return Comparability::Incomparable(IncomparableReason::new(
            RefusalCode::EstimandMismatch,
            format!("right estimand failed validation: {err}"),
        ));
    }
    if a.operator.calibration == CalibrationStatus::Uncalibrated
        || b.operator.calibration == CalibrationStatus::Uncalibrated
    {
        return Comparability::Incomparable(IncomparableReason::new(
            RefusalCode::EstimandMismatch,
            format!(
                "uncalibrated measurement axis/channel (`{}` vs `{}`) inherits no metrological equivalence (§8.1; G-ID-70)",
                a.operator.operator_id, b.operator.operator_id
            ),
        ));
    }

    if a == b {
        return Comparability::Same;
    }

    if let Some(transfer) = transfers.find(a, b) {
        return Comparability::TransferRequired(Box::new(transfer.clone()));
    }

    if a.operator.method_family != b.operator.method_family {
        return Comparability::Incomparable(IncomparableReason::new(
            RefusalCode::PooledMethod,
            format!(
                "cross-method pooling across `{}` and `{}` without a registered ProtocolTransfer is refused (INV-ID-04)",
                a.operator.method_family.as_str(),
                b.operator.method_family.as_str()
            ),
        ));
    }

    Comparability::Incomparable(IncomparableReason::new(
        RefusalCode::EstimandMismatch,
        format!(
            "estimand mismatch (`{}` / `{}` vs `{}` / `{}`) without a registered ProtocolTransfer (PD-176; §8.1)",
            a.operator.operator_id,
            a.operator.convention,
            b.operator.operator_id,
            b.operator.convention
        ),
    ))
}

/// Gate pooling, scoring, or anchoring on mandatory axes (`OPEN-ID-01`), legacy-key anchor
/// prohibition (`INV-ID-06`), and [`comparable`] (`BD-454.03`).
///
/// Returns `Ok(None)` for `Same`, `Ok(Some(transfer))` for `TransferRequired` (so the caller carries
/// `transfer.uncertainty` into `fchem-claim::budget`), or `Err(Refused)` on any violation.
pub fn check_comparable_for_use(
    registry: &KeyRegistry,
    query_a: &KeyQuery,
    query_b: &KeyQuery,
    estimand_a: &Estimand,
    estimand_b: &Estimand,
    transfers: &TransferRegistry,
    require_anchor_a: bool,
) -> Result<Option<ProtocolTransfer>> {
    let entry_a = registry.check_query(query_a)?;
    let entry_b = registry.check_query(query_b)?;
    if require_anchor_a && entry_a.anchor() != AnchorRole::AnchorKey {
        return Err(Refusal::new(
            RefusalCode::EstimandMismatch,
            format!(
                "key `{}` (anchor role {:?}) cannot serve as an anchor (INV-ID-06 / §8.2 requires AnchorKey)",
                entry_a.name(),
                entry_a.anchor()
            ),
            "Use the §8.2 anchor key (`tg_dsc_midpoint`) with stated heating_rate.",
        )
        .into());
    }
    for (side, query, entry, estimand) in [
        ("left", query_a, entry_a, estimand_a),
        ("right", query_b, entry_b, estimand_b),
    ] {
        if estimand.operator.method_family != entry.method() {
            return Err(Refusal::new(
                RefusalCode::EstimandMismatch,
                format!(
                    "{side} query key `{}` (method `{}`) does not match estimand operator method `{}`",
                    entry.name(),
                    entry.method().as_str(),
                    estimand.operator.method_family.as_str()
                ),
                "Pair each property query with an Estimand whose operator belongs to that key's method family.",
            )
            .into());
        }
        if let Some(bound) = entry.estimand()
            && (estimand.quantity != bound.quantity
                || estimand.operator.convention != bound.operator.convention)
        {
            return Err(Refusal::new(
                RefusalCode::EstimandMismatch,
                format!(
                    "{side} query key `{}` binds quantity/convention ({:?}, `{}`) but estimand carries ({:?}, `{}`) (PD-176)",
                    entry.name(),
                    bound.quantity,
                    bound.operator.convention,
                    estimand.quantity,
                    estimand.operator.convention
                ),
                "Pair each registered key only with an Estimand matching its declared quantity and convention.",
            )
            .into());
        }
        for (axis, q_state) in query.axes() {
            match q_state {
                AxisState::Stated { lo, hi } => {
                    let ok = match estimand.condition.axes().get(axis) {
                        Some(ConditionAxis::Stated { lo_bits, hi_bits }) => {
                            let e_lo = f64::from_bits(*lo_bits);
                            let e_hi = f64::from_bits(*hi_bits);
                            e_lo.is_finite()
                                && e_hi.is_finite()
                                && lo.is_finite()
                                && hi.is_finite()
                                && e_lo <= e_hi
                                && *lo <= *hi
                                && e_lo <= *lo
                                && *hi <= e_hi
                        }
                        _ => false,
                    };
                    if !ok {
                        return Err(Refusal::new(
                            RefusalCode::EstimandMismatch,
                            format!(
                                "{side} query states `{axis}` = [{lo}, {hi}] which is not covered by estimand condition"
                            ),
                            "Align query condition axes with the Estimand's declared TargetCondition.",
                        )
                        .into());
                    }
                }
                AxisState::Unknown => {
                    if matches!(
                        estimand.condition.axes().get(axis),
                        Some(ConditionAxis::Stated { .. })
                    ) {
                        return Err(Refusal::new(
                            RefusalCode::EstimandMismatch,
                            format!(
                                "{side} query declares `{axis}` unknown (`{axis}_known [0,0]`) but estimand requires a stated `{axis}`"
                            ),
                            "Supply the measured axis value or use an estimand with ConditionAxis::Unknown on that axis.",
                        )
                        .into());
                    }
                }
            }
        }
        for (axis, e_state) in estimand.condition.axes() {
            if matches!(e_state, ConditionAxis::Stated { .. })
                && !matches!(query.axes().get(axis), Some(AxisState::Stated { .. }))
            {
                return Err(Refusal::new(
                    RefusalCode::EstimandMismatch,
                    format!(
                        "{side} query omits required stated axis `{axis}` declared on estimand condition"
                    ),
                    "Supply the measured axis value matching the Estimand's declared TargetCondition.",
                )
                .into());
            }
        }
    }
    match comparable(estimand_a, estimand_b, transfers) {
        Comparability::Same => Ok(None),
        Comparability::TransferRequired(t) => Ok(Some(*t)),
        Comparability::Incomparable(reason) => Err(reason
            .into_refusal(
                "Register a validated ProtocolTransfer with uncertainty and ValidityDomain, or keep estimands unpooled.",
            )
            .into()),
    }
}

/// Candidate card metadata offered to card-selection queries (`BD-454.04`).
/// Pure identity & eligibility metadata (never emits material property values or colour).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EligibleCard {
    pub card_id: String,
    pub estimand: Estimand,
    pub eligible: bool,
}

impl EligibleCard {
    pub fn new(card_id: impl Into<String>, estimand: Estimand, eligible: bool) -> Result<Self> {
        let card = Self {
            card_id: card_id.into(),
            estimand,
            eligible,
        };
        card.validate()?;
        Ok(card)
    }

    /// Validate card token and estimand invariants (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        super::check_token("card_id", &self.card_id)?;
        self.estimand.validate()?;
        Ok(())
    }
}

/// Registered disambiguating selector recorded when resolving multiple eligible cards (`BD-454.04`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardSelector {
    pub selector_id: String,
    pub preferred_card_id: String,
    pub rationale: String,
}

impl CardSelector {
    pub fn new(
        selector_id: impl Into<String>,
        preferred_card_id: impl Into<String>,
        rationale: impl Into<String>,
    ) -> Result<Self> {
        let sel = Self {
            selector_id: selector_id.into(),
            preferred_card_id: preferred_card_id.into(),
            rationale: rationale.into(),
        };
        sel.validate()?;
        Ok(sel)
    }

    /// Validate selector tokens and non-blank rationale (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        super::check_token("selector_id", &self.selector_id)?;
        super::check_token("preferred_card_id", &self.preferred_card_id)?;
        if self.rationale.trim().is_empty() || self.rationale.len() > 256 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "CardSelector rationale must be 1..=256 non-blank bytes",
                "State why this registered selector disambiguates the eligible cards.",
            )
            .into());
        }
        Ok(())
    }
}

/// Result of [`select_card`]: the selected eligible card and any disambiguating selector used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedCard {
    pub card: EligibleCard,
    pub selector_used: Option<CardSelector>,
}

/// Resolve a query for `estimand` across `cards` after eligibility checks (`BD-454.04`; §8.1, §29.6).
///
/// Order-invariant over `cards`:
/// - `0` eligible matches -> `FCHEM-ID-MISSING-AXIS`
/// - `1` eligible match -> returned cleanly (ignoring any ineligible matches)
/// - `>= 2` eligible matches without a registered selector uniquely naming one ->
///   refuses `FCHEM-ID-SOURCE-AMBIGUOUS`, never picking arbitrarily
/// - `>= 2` eligible matches with a valid registered selector -> returns the chosen card with
///   `selector_used = Some(selector)` recorded.
pub fn select_card(
    estimand: &Estimand,
    cards: &[EligibleCard],
    selector: Option<&CardSelector>,
) -> Result<SelectedCard> {
    estimand.validate()?;
    if let Some(sel) = selector {
        sel.validate()?;
    }
    for card in cards {
        card.validate()?;
    }
    let mut eligible: Vec<&EligibleCard> = cards
        .iter()
        .filter(|c| c.eligible && c.estimand == *estimand)
        .collect();
    eligible.sort_by(|a, b| a.card_id.cmp(&b.card_id));

    match eligible.len() {
        0 => Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!(
                "no eligible card matches estimand `{}`",
                estimand.digest().display()
            ),
            "Supply at least one eligible card matching the requested estimand.",
        )
        .into()),
        1 => {
            if let Some(sel) = selector {
                if eligible[0].card_id == sel.preferred_card_id {
                    Ok(SelectedCard {
                        card: eligible[0].clone(),
                        selector_used: Some(sel.clone()),
                    })
                } else {
                    Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        format!(
                            "registered CardSelector `{}` names preferred card `{}` which is not among the eligible cards for estimand `{}`",
                            sel.selector_id,
                            sel.preferred_card_id,
                            estimand.digest().display()
                        ),
                        "Update CardSelector to reference an eligible card or omit it when unambiguous.",
                    )
                    .into())
                }
            } else {
                Ok(SelectedCard {
                    card: eligible[0].clone(),
                    selector_used: None,
                })
            }
        }
        n => {
            if let Some(sel) = selector {
                let mut picked: Vec<&&EligibleCard> = eligible
                    .iter()
                    .filter(|c| c.card_id == sel.preferred_card_id)
                    .collect();
                if picked.len() == 1 {
                    return Ok(SelectedCard {
                        card: (*picked.remove(0)).clone(),
                        selector_used: Some(sel.clone()),
                    });
                }
            }
            let ids: Vec<&str> = eligible.iter().map(|c| c.card_id.as_str()).collect();
            Err(Refusal::new(
                RefusalCode::SourceAmbiguous,
                format!(
                    "{n} eligible cards ({}) match estimand `{}` with no disambiguating selector (FCHEM-ID-SOURCE-AMBIGUOUS)",
                    ids.join(", "),
                    estimand.digest().display()
                ),
                "Register an explicit CardSelector naming which eligible card governs this query.",
            )
            .into())
        }
    }
}

/// Resolve both sides through [`select_card`] BEFORE calling [`comparable`] (`BD-454.04`).
pub fn compare_selected_cards(
    estimand_a: &Estimand,
    cards_a: &[EligibleCard],
    selector_a: Option<&CardSelector>,
    estimand_b: &Estimand,
    cards_b: &[EligibleCard],
    selector_b: Option<&CardSelector>,
    transfers: &TransferRegistry,
) -> Result<(SelectedCard, SelectedCard, Comparability)> {
    let sel_a = select_card(estimand_a, cards_a, selector_a)?;
    let sel_b = select_card(estimand_b, cards_b, selector_b)?;
    let verdict = comparable(&sel_a.card.estimand, &sel_b.card.estimand, transfers);
    Ok((sel_a, sel_b, verdict))
}

/// One record's joint axis-support envelope for an [`EstimandId`] (`BD-454.05`).
#[derive(Clone, Debug, PartialEq)]
pub struct SupportRecord {
    pub record_id: String,
    pub estimand: EstimandId,
    pub covered_axes: BTreeMap<String, (f64, f64)>,
}

impl SupportRecord {
    pub fn new(
        record_id: impl Into<String>,
        estimand: EstimandId,
        covered_axes: BTreeMap<String, (f64, f64)>,
    ) -> Result<Self> {
        let record_id = record_id.into();
        super::check_token("record_id", &record_id)?;
        let mut normalized = BTreeMap::new();
        for (axis, (lo, hi)) in covered_axes {
            if !is_snake_case(&axis) {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("support axis `{axis}` is not snake_case"),
                    "Use snake_case axis names (§8.1).",
                )
                .into());
            }
            if !lo.is_finite() || !hi.is_finite() || lo > hi {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("support axis `{axis}` has invalid bounds [{lo}, {hi}]"),
                    "Provide finite ordered bounds.",
                )
                .into());
            }
            normalized.insert(axis, (canon_zero(lo), canon_zero(hi)));
        }
        Ok(Self {
            record_id,
            estimand,
            covered_axes: normalized,
        })
    }

    /// Validate all fields (including for struct-literal instances).
    pub fn validate(&self) -> Result<()> {
        super::check_token("record_id", &self.record_id)?;
        for (axis, (lo, hi)) in &self.covered_axes {
            if !is_snake_case(axis) {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("support axis `{axis}` is not snake_case"),
                    "Use snake_case axis names (§8.1).",
                )
                .into());
            }
            if !lo.is_finite() || !hi.is_finite() || lo > hi {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("support axis `{axis}` has invalid bounds [{lo}, {hi}]"),
                    "Provide finite ordered bounds.",
                )
                .into());
            }
        }
        Ok(())
    }

    /// True iff this single record is valid and jointly covers every finite `(axis, value)` in
    /// non-empty `requested_axes` (fail-closed on empty queries or non-finite bounds).
    pub fn jointly_covers(
        &self,
        estimand: EstimandId,
        requested_axes: &BTreeMap<String, f64>,
    ) -> bool {
        if self.estimand != estimand || requested_axes.is_empty() || self.validate().is_err() {
            return false;
        }
        requested_axes.iter().all(|(axis, val)| {
            val.is_finite()
                && self.covered_axes.get(axis).is_some_and(|(lo, hi)| {
                    lo.is_finite() && hi.is_finite() && *lo <= *hi && *lo <= *val && *val <= *hi
                })
        })
    }
}

/// Joint axis-support query (`BD-454.05`; §8.1, §29.6 `FCHEM-ID-JOINT-SUPPORT`).
#[derive(Clone, Debug, PartialEq)]
pub struct JointSupportQuery {
    pub estimand: EstimandId,
    pub requested_axes: BTreeMap<String, f64>,
}

impl JointSupportQuery {
    pub fn new(estimand: EstimandId, requested_axes: BTreeMap<String, f64>) -> Result<Self> {
        let mut normalized = BTreeMap::new();
        for (axis, val) in requested_axes {
            normalized.insert(axis, canon_zero(val));
        }
        let query = Self {
            estimand,
            requested_axes: normalized,
        };
        query.validate()?;
        Ok(query)
    }

    /// Validate query non-emptiness, axis naming, and finiteness (including for struct literals).
    pub fn validate(&self) -> Result<()> {
        if self.requested_axes.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "JointSupportQuery requires at least one requested axis",
                "Declare the requested axis combination to check for joint support.",
            )
            .into());
        }
        for (axis, val) in &self.requested_axes {
            if !is_snake_case(axis) {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("requested axis `{axis}` is not snake_case"),
                    "Use snake_case axis names (§8.1).",
                )
                .into());
            }
            if !val.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("requested axis `{axis}` value {val} must be finite"),
                    "Provide finite axis values.",
                )
                .into());
            }
        }
        Ok(())
    }
}

/// Check that at least one single [`SupportRecord`] holds every requested axis value together
/// (`BD-454.05`; §8.1, §29.6). Disjoint marginal records are NEVER pooled to fill a combination;
/// lacking joint support refuses `FCHEM-ID-JOINT-SUPPORT`.
pub fn check_joint_support<'a>(
    query: &JointSupportQuery,
    records: &'a [SupportRecord],
) -> Result<Vec<&'a SupportRecord>> {
    query.validate()?;
    let mut supporting: Vec<&'a SupportRecord> = records
        .iter()
        .filter(|r| r.jointly_covers(query.estimand, &query.requested_axes))
        .collect();
    supporting.sort_by(|a, b| a.record_id.cmp(&b.record_id));
    if supporting.is_empty() {
        let axes: Vec<&str> = query.requested_axes.keys().map(String::as_str).collect();
        return Err(Refusal::new(
            RefusalCode::JointSupport,
            format!(
                "no single record jointly supports estimand `{}` across axes [{}]; disjoint marginal supports are never pooled (FCHEM-ID-JOINT-SUPPORT)",
                query.estimand.display(),
                axes.join(", ")
            ),
            "Acquire or cite a record measuring all requested axes jointly.",
        )
        .into());
    }
    Ok(supporting)
}

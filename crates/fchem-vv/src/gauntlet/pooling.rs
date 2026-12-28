//! Registered hierarchical pooling over dependence groups and transfer conditions (BD-559.03;
//! §6.0, §8.4, §10.4, §30.9, §34.3, §34.7, G-DATA-98).
//!
//! - Pooling is admitted ONLY through an explicit [`HierarchicalPoolingModel`] naming
//!   `DependenceGroupId`s and a `fchem_specimen::TransferCondition`; requests without one refuse
//!   `FCHEM-DATA-POOLING-UNREGISTERED` and emit no pooled uncertainty.
//! - Copies/reprints of one physical event collapse to one [`PhysicalMeasurementEventId`] (§30.9):
//!   ten copies of one table yield one event with an undefined spread (`UndefinedSingleEvent`),
//!   never a small uncertainty; offering copies-as-sources refuses `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`.
//!   Conflicting transcriptions refuse `FCHEM-ID-SOURCE-AMBIGUOUS` before any observation is shifted.
//! - Differing protocol conditions (e.g. two DSC scan rates for one Tg) are not pooled without a
//!   registered [`PoolingTransferRule::RegisteredMethodTransfer`].
//! - A between-lab component `sigma_L` is emitted ONLY when two or more independent labs are
//!   covered by an identifying [`BetweenLabDesign`] and a between-lab `TransferCondition` (OPEN-ID-04).
//! - Duplicating any source (reprint or copied table in a dependence group) NEVER shrinks the
//!   pooled uncertainty.

use super::spread::{CODE_SPREAD_AS_UNCERTAINTY, SpreadRefusal};
use fchem_packs::identity::{DependenceGroupId, PhysicalMeasurementEventId};
use fchem_specimen::{LabId, TransferCondition};
use std::collections::{BTreeMap, BTreeSet};

/// Canonical §29.6 refusal code for pooling without a registered hierarchical model (BD-559.03).
pub const CODE_POOLING_UNREGISTERED: &str = "FCHEM-DATA-POOLING-UNREGISTERED";

/// One curated observation row offered to hierarchical pooling.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceObservation {
    pub row_id: String,
    pub event_id: PhysicalMeasurementEventId,
    pub dependence_group: DependenceGroupId,
    pub lab_id: LabId,
    pub method_key: String,
    pub protocol_condition: String,
    pub value: f64,
    pub sigma_r: f64,
}

/// Protocol-transfer rule declared on a [`HierarchicalPoolingModel`].
#[derive(Clone, Debug, PartialEq)]
pub enum PoolingTransferRule {
    /// Only observations sharing the exact same protocol condition may be pooled.
    SameProtocolOnly,
    /// Registered method-transfer mapping from `from_condition` to `to_condition` with stated
    /// additive shift and finite non-negative transfer uncertainty `sigma_transfer`.
    RegisteredMethodTransfer {
        transfer_model_id: String,
        from_condition: String,
        to_condition: String,
        shift: f64,
        sigma_transfer: f64,
    },
}

/// Registered inter-laboratory design that identifies a between-lab component (§8.4, OPEN-ID-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BetweenLabDesign {
    pub design_id: String,
    pub material_id: String,
    pub method_key: String,
    pub independent_labs: BTreeSet<LabId>,
    pub identified_by_transfer_design: bool,
}

/// Explicitly registered hierarchical measurement model for pooling (§34.7; BD-559.03).
#[derive(Clone, Debug, PartialEq)]
pub struct HierarchicalPoolingModel {
    pub model_id: String,
    pub registered_groups: BTreeSet<DependenceGroupId>,
    pub transfer_condition: TransferCondition,
    pub protocol_rule: PoolingTransferRule,
    pub between_lab_design: Option<BetweenLabDesign>,
}

/// Outcome of hierarchical pooling.
#[derive(Clone, Debug, PartialEq)]
pub enum PooledUncertainty {
    /// Only one distinct physical event exists (e.g. ten copies of one table): spread is undefined,
    /// NEVER a small reference uncertainty (§30.9, G-DATA-98 arm (a)).
    UndefinedSingleEvent {
        distinct_events: usize,
        raw_row_count: usize,
    },
    /// Pooled hierarchical summary over `distinct_events >= 2` physical events.
    Pooled {
        mean: f64,
        sigma_pooled: f64,
        sigma_between_lab: Option<f64>,
        distinct_events: usize,
        distinct_groups: usize,
        raw_row_count: usize,
    },
}

/// Complete output of [`pool_observations`].
#[derive(Clone, Debug, PartialEq)]
pub struct PoolingResult {
    pub model_id: String,
    pub method_key: String,
    pub uncertainty: PooledUncertainty,
}

fn unregistered(reason: impl Into<String>) -> SpreadRefusal {
    SpreadRefusal {
        code: Some(CODE_POOLING_UNREGISTERED),
        reason: reason.into(),
        repair: "register the hierarchical model with the claim naming DependenceGroupId and TransferCondition".to_owned(),
    }
}

fn spread_as_uncert(reason: impl Into<String>, repair: impl Into<String>) -> SpreadRefusal {
    SpreadRefusal {
        code: Some(CODE_SPREAD_AS_UNCERTAINTY),
        reason: reason.into(),
        repair: repair.into(),
    }
}

fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> SpreadRefusal {
    SpreadRefusal {
        code: None,
        reason: reason.into(),
        repair: repair.into(),
    }
}

fn finite(value: f64, field: &str) -> Result<f64, SpreadRefusal> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(SpreadRefusal {
            code: Some("FCHEM-NUM-NONFINITE"),
            reason: format!("{field} cannot be represented as a finite pooled quantity"),
            repair: "check the protocol transfer and express all readings and uncertainties in common units with a representable scale".to_owned(),
        })
    }
}

/// Pair by logical ID order and carry the Neumaier correction from each
/// subtree through the final rounding (§45.3).
fn corrected_sum(values: &[f64], term: &impl Fn(f64) -> f64) -> (f64, f64) {
    match values {
        [] => (0.0, 0.0),
        [x] => (term(*x), 0.0),
        _ => {
            let (left, right) = values.split_at(values.len() / 2);
            let (a, ca) = corrected_sum(left, term);
            let (b, cb) = corrected_sum(right, term);
            let total = a + b;
            let roundoff = if a.abs() >= b.abs() {
                (a - total) + b
            } else {
                (b - total) + a
            };
            (total, (ca + cb) + roundoff)
        }
    }
}

/// Reduce by a power of two when a sum of finite readings might overflow.
/// Every caller has at least one observation.
fn mean(values: &[f64]) -> f64 {
    let divisor = values.len().next_power_of_two() as f64;
    let scale = if values.iter().any(|x| x.abs() > f64::MAX / divisor) {
        divisor
    } else {
        1.0
    };
    let (sum, error) = corrected_sum(values, &|x| x / scale);
    ((sum + error) / values.len() as f64) * scale
}

/// Compute sqrt(sum(x²)) / divisor without squaring the measurement scale.
fn normalized_norm(values: &[f64], divisor: f64) -> f64 {
    let scale = values.iter().fold(0.0_f64, |s, x| s.max(x.abs()));
    if scale == 0.0 {
        return 0.0;
    }
    let (sum, error) = corrected_sum(values, &|x| {
        let ratio = x / scale;
        ratio * ratio
    });
    scale * ((sum + error).sqrt() / divisor)
}

/// Compare the original readings before protocol transfer. A shifted copy
/// can agree numerically with a reading made under a different protocol.
fn distinct_observations(
    rows: &[SourceObservation],
) -> Result<BTreeMap<PhysicalMeasurementEventId, &SourceObservation>, SpreadRefusal> {
    let mut events = BTreeMap::new();
    for row in rows {
        let prior = events.entry(row.event_id).or_insert(row);
        let difference = if prior.protocol_condition != row.protocol_condition {
            "protocol condition"
        } else if prior.lab_id != row.lab_id {
            "laboratory"
        } else if prior.dependence_group != row.dependence_group {
            "dependence group"
        } else if prior.value != row.value {
            "measured value"
        } else {
            // Multiple extractions of one event contribute at most once.
            if row.sigma_r > prior.sigma_r {
                *prior = row;
            }
            continue;
        };
        let mut ids = [&prior.row_id, &row.row_id];
        ids.sort_unstable();
        return Err(SpreadRefusal {
            code: Some("FCHEM-ID-SOURCE-AMBIGUOUS"),
            reason: format!(
                "rows `{}` and `{}` disagree on the {difference} of one physical measurement event",
                ids[0], ids[1]
            ),
            repair: "reconcile the transcriptions with the primary record and check the event identifiers before pooling".to_owned(),
        });
    }
    Ok(events)
}

/// Pool observations ONLY through a registered [`HierarchicalPoolingModel`] (BD-559.03).
pub fn pool_observations(
    model: Option<&HierarchicalPoolingModel>,
    observations: &[SourceObservation],
    require_between_lab: bool,
) -> Result<PoolingResult, SpreadRefusal> {
    let Some(model) = model else {
        return Err(unregistered(
            "pooling requested without a registered HierarchicalPoolingModel (missing DependenceGroupId and TransferCondition)",
        ));
    };
    if model.model_id.trim().is_empty() {
        return Err(unregistered(
            "registered HierarchicalPoolingModel has blank model_id",
        ));
    }
    if model.registered_groups.is_empty() {
        return Err(unregistered(
            "registered HierarchicalPoolingModel names no DependenceGroupId",
        ));
    }
    if observations.is_empty() {
        return Err(invalid(
            "cannot pool zero observations",
            "supply at least one curated SourceObservation",
        ));
    }

    // Validate observations, method-key homogeneity, and dependence-group registration.
    let method_key = observations[0].method_key.clone();
    if method_key.trim().is_empty() {
        return Err(invalid(
            "blank method_key",
            "declare a registered §30.5 method key",
        ));
    }
    for obs in observations {
        if obs.method_key != method_key {
            return Err(SpreadRefusal {
                code: Some("FCHEM-ID-POOLED-METHOD"),
                reason: format!(
                    "cannot pool distinct method keys `{method_key}` and `{}` (§34.7)",
                    obs.method_key
                ),
                repair:
                    "keep distinct method keys separate or apply an explicit registered transfer"
                        .to_owned(),
            });
        }
        if !obs.value.is_finite() || !obs.sigma_r.is_finite() || obs.sigma_r <= 0.0 {
            return Err(SpreadRefusal {
                code: Some("FCHEM-NUM-NONFINITE"),
                reason: format!(
                    "observation `{}` has invalid value={} or sigma_r={}",
                    obs.row_id, obs.value, obs.sigma_r
                ),
                repair: "supply finite value and strictly positive sigma_r".to_owned(),
            });
        }
        if !model.registered_groups.contains(&obs.dependence_group) {
            return Err(unregistered(format!(
                "observation `{}` belongs to unregistered DependenceGroupId (not named in model `{}`)",
                obs.row_id, model.model_id
            )));
        }
    }

    // Check protocol homogeneity / registered method-transfer rule (G-DATA-98 arm (b)).
    let mut conditions: BTreeSet<&str> = BTreeSet::new();
    for obs in observations {
        conditions.insert(obs.protocol_condition.as_str());
    }
    let transfer_sigma: f64 = match &model.protocol_rule {
        PoolingTransferRule::SameProtocolOnly => {
            if conditions.len() > 1 {
                return Err(unregistered(format!(
                    "protocol conditions {:?} differ for `{method_key}` with no registered transfer model; rows are distinct measurands and are not pooled (§34.7)",
                    conditions
                )));
            }
            0.0
        }
        PoolingTransferRule::RegisteredMethodTransfer {
            transfer_model_id,
            from_condition,
            to_condition,
            shift,
            sigma_transfer,
        } => {
            if transfer_model_id.trim().is_empty()
                || !shift.is_finite()
                || !sigma_transfer.is_finite()
                || *sigma_transfer < 0.0
            {
                return Err(invalid(
                    "invalid RegisteredMethodTransfer parameters",
                    "declare non-blank transfer_model_id, finite shift, and sigma_transfer >= 0",
                ));
            }
            for cond in &conditions {
                if *cond != from_condition.as_str() && *cond != to_condition.as_str() {
                    return Err(unregistered(format!(
                        "protocol condition `{cond}` not covered by transfer model `{transfer_model_id}`"
                    )));
                }
            }
            // A pool of source-only rows still uses the mapping, even when its shift is zero.
            if conditions.contains(from_condition.as_str()) {
                *sigma_transfer
            } else {
                0.0
            }
        }
    };

    let events = distinct_observations(observations)?;

    let distinct_events = events.len();
    let raw_row_count = observations.len();
    if distinct_events == 1 {
        if require_between_lab {
            return Err(invalid(
                "cannot identify a between-lab component from a single physical event (§8.4, OPEN-ID-04)",
                "supply >= 2 independent labs under an identifying BetweenLabDesign",
            ));
        }
        return Ok(PoolingResult {
            model_id: model.model_id.clone(),
            method_key,
            uncertainty: PooledUncertainty::UndefinedSingleEvent {
                distinct_events: 1,
                raw_row_count,
            },
        });
    }

    // Group deduplicated physical events by DependenceGroupId.
    // Within each dependence group, use a conservative monotone variance bound:
    //   var_g = (max_{e in g} sigma_r(e))^2 + (0.5 * (max_val_g - min_val_g))^2 + transfer_sigma^2
    // so adding a duplicate/copied row inside a dependence group NEVER shrinks var_g or sigma_pooled!
    struct GroupAgg {
        min_val: f64,
        max_val: f64,
        max_sigma_r: f64,
        values: Vec<f64>,
    }
    let mut by_group: BTreeMap<DependenceGroupId, GroupAgg> = BTreeMap::new();
    let mut by_lab: BTreeMap<LabId, Vec<f64>> = BTreeMap::new();
    for obs in events.values() {
        let val = match &model.protocol_rule {
            PoolingTransferRule::RegisteredMethodTransfer {
                from_condition,
                shift,
                ..
            } if obs.protocol_condition == *from_condition => obs.value + *shift,
            _ => obs.value,
        };
        finite(val, "reading after protocol transfer")?;
        by_lab.entry(obs.lab_id.clone()).or_default().push(val);
        by_group
            .entry(obs.dependence_group)
            .and_modify(|g| {
                g.min_val = g.min_val.min(val);
                g.max_val = g.max_val.max(val);
                g.max_sigma_r = g.max_sigma_r.max(obs.sigma_r);
                g.values.push(val);
            })
            .or_insert(GroupAgg {
                min_val: val,
                max_val: val,
                max_sigma_r: obs.sigma_r,
                values: vec![val],
            });
    }

    let distinct_groups = by_group.len();
    let group_means: Vec<_> = by_group.values().map(|g| mean(&g.values)).collect();
    let overall_mean = finite(mean(&group_means), "mean")?;

    // Between-lab component identification (§8.4, OPEN-ID-04, G-DATA-98 arm (c)).
    let transfer_identifies_between_lab = matches!(
        model.transfer_condition,
        TransferCondition::RegisteredTransfer { .. }
    );
    let sigma_between_lab = match &model.between_lab_design {
        Some(design)
            if design.identified_by_transfer_design
                && transfer_identifies_between_lab
                && design.method_key == method_key
                && by_lab.len() >= 2
                && by_lab.keys().all(|l| design.independent_labs.contains(l)) =>
        {
            let mut lab_means: Vec<_> = by_lab.values().map(|values| mean(values)).collect();
            let grand = finite(mean(&lab_means), "laboratory mean")?;
            // A single deviation can exceed binary64 when the laboratory
            // means have opposite signs, even for representable sample SD.
            let scale = if lab_means.iter().any(|m| m.abs() > f64::MAX / 2.0) {
                2.0
            } else {
                1.0
            };
            for value in &mut lab_means {
                *value = *value / scale - grand / scale;
            }
            let divisor = ((lab_means.len() - 1) as f64).sqrt();
            let sigma = normalized_norm(&lab_means, divisor) * scale;
            Some(finite(sigma, "between-laboratory standard deviation")?)
        }
        _ => {
            if require_between_lab {
                return Err(invalid(
                    "between-lab component claimed without an identifying BetweenLabDesign and >= 2 independent labs (§8.4, OPEN-ID-04, G-DATA-98 arm (c))",
                    "supply an identifying BetweenLabDesign with >= 2 independent labs and an InterLabStudy/TransferModel TransferCondition",
                ));
            }
            None
        }
    };

    // Accumulate standard deviations in quadrature. Squaring a raw
    // measurement scale can underflow to a false zero or overflow to infinity.
    let group_count = distinct_groups as f64;
    let mut components = Vec::with_capacity(3 * distinct_groups);
    for g in by_group.values() {
        let half_range = if g.min_val < 0.0 && g.max_val > 0.0 {
            0.5 * g.max_val - 0.5 * g.min_val
        } else {
            0.5 * (g.max_val - g.min_val)
        };
        components.extend([g.max_sigma_r, half_range, transfer_sigma]);
    }
    let group_sigma = normalized_norm(&components, group_count);

    // A lab effect is shared by all of that lab's events. Sum its event
    // weights before taking the norm. For L balanced labs this is σ_L / √L.
    let lab_sigma = sigma_between_lab.map_or(0.0, |sigma| {
        let mut weights = BTreeMap::<&LabId, Vec<f64>>::new();
        for obs in events.values() {
            let n = by_group[&obs.dependence_group].values.len();
            weights.entry(&obs.lab_id).or_default().push(1.0 / n as f64);
        }
        let totals: Vec<_> = weights
            .values()
            .map(|ws| {
                let (sum, error) = corrected_sum(ws, &|x| x);
                sum + error
            })
            .collect();
        sigma * normalized_norm(&totals, group_count)
    });
    let sigma_pooled = finite(
        normalized_norm(&[group_sigma, lab_sigma], 1.0),
        "pooled uncertainty",
    )?;
    if sigma_pooled == 0.0 {
        return Err(SpreadRefusal {
            code: Some("FCHEM-CLM-UNSTATED-UNCERTAINTY"),
            reason: "the strictly positive repeatability uncertainty rounded to zero".to_owned(),
            repair: "rescale the readings and all uncertainty terms to smaller common units"
                .to_owned(),
        });
    }

    Ok(PoolingResult {
        model_id: model.model_id.clone(),
        method_key,
        uncertainty: PooledUncertainty::Pooled {
            mean: overall_mean,
            sigma_pooled,
            sigma_between_lab,
            distinct_events,
            distinct_groups,
            raw_row_count,
        },
    })
}

/// Refuse offering copied rows of a single event as independent reference uncertainty (G-DATA-98 arm (a)).
pub fn reject_copies_counted_as_sources(
    observations: &[SourceObservation],
    claimed_independent_sources: usize,
) -> Result<(), SpreadRefusal> {
    let distinct_events: BTreeSet<PhysicalMeasurementEventId> =
        observations.iter().map(|o| o.event_id).collect();
    if claimed_independent_sources > distinct_events.len() {
        return Err(spread_as_uncert(
            format!(
                "claimed {claimed_independent_sources} independent sources from {} row(s) representing only {} distinct physical event(s) (G-DATA-98 arm (a))",
                observations.len(),
                distinct_events.len()
            ),
            "deduplicate copies on PhysicalMeasurementEventId; a single physical event yields no reference uncertainty from copy dispersion",
        ));
    }
    Ok(())
}

/// Refuse adding a cross-scan-rate spread to a single measurand's uncertainty without a transfer model (G-DATA-98 arm (b)).
pub fn reject_scan_rate_spread_as_uncertainty(
    observations: &[SourceObservation],
    protocol_rule: &PoolingTransferRule,
) -> Result<(), SpreadRefusal> {
    let distinct_conditions: BTreeSet<&str> = observations
        .iter()
        .map(|o| o.protocol_condition.as_str())
        .collect();
    if distinct_conditions.len() > 1
        && matches!(protocol_rule, PoolingTransferRule::SameProtocolOnly)
    {
        return Err(spread_as_uncert(
            format!(
                "scan-rate / protocol spread across {:?} cannot be added to a single measurand's uncertainty without a registered transfer model (G-DATA-98 arm (b))",
                distinct_conditions
            ),
            "keep distinct scan-rate measurands unpooled or register a PoolingTransferRule::RegisteredMethodTransfer",
        ));
    }
    Ok(())
}

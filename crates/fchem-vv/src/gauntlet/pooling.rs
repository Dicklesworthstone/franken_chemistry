//! Registered hierarchical pooling over dependence groups and transfer conditions (BD-559.03;
//! §6.0, §8.4, §10.4, §30.9, §34.3, §34.7, G-DATA-98).
//!
//! - Pooling is admitted ONLY through an explicit [`HierarchicalPoolingModel`] naming
//!   `DependenceGroupId`s and a `fchem_specimen::TransferCondition`; requests without one refuse
//!   `FCHEM-DATA-POOLING-UNREGISTERED` and emit no pooled uncertainty.
//! - Copies/reprints of one physical event collapse to one [`PhysicalMeasurementEventId`] (§30.9):
//!   ten copies of one table yield one event with an undefined spread (`UndefinedSingleEvent`),
//!   never a small uncertainty; offering copies-as-sources refuses `FCHEM-DATA-SPREAD-AS-UNCERTAINTY`.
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
        return Err(invalid("blank method_key", "declare a registered §30.5 method key"));
    }
    for obs in observations {
        if obs.method_key != method_key {
            return Err(SpreadRefusal {
                code: Some("FCHEM-ID-POOLED-METHOD"),
                reason: format!(
                    "cannot pool distinct method keys `{method_key}` and `{}` (§34.7)",
                    obs.method_key
                ),
                repair: "keep distinct method keys separate or apply an explicit registered transfer"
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
    let transfer_extra_var: f64 = match &model.protocol_rule {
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
            if conditions.len() > 1 {
                *sigma_transfer * *sigma_transfer
            } else {
                0.0
            }
        }
    };

    // Deduplicate copies/reprints by PhysicalMeasurementEventId (§30.9, BD-555.03).
    let mut events: BTreeMap<PhysicalMeasurementEventId, (f64, f64, DependenceGroupId, LabId)> =
        BTreeMap::new();
    for obs in observations {
        let adjusted_value = match &model.protocol_rule {
            PoolingTransferRule::RegisteredMethodTransfer {
                from_condition,
                shift,
                ..
            } if obs.protocol_condition == *from_condition => obs.value + *shift,
            _ => obs.value,
        };
        events
            .entry(obs.event_id)
            .and_modify(|existing| {
                // Keep conservative max sigma_r if identical event has multiple extractions.
                if obs.sigma_r > existing.1 {
                    existing.1 = obs.sigma_r;
                }
            })
            .or_insert((adjusted_value, obs.sigma_r, obs.dependence_group, obs.lab_id.clone()));
    }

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
    //   var_g = (max_{e in g} sigma_r(e))^2 + (0.5 * (max_val_g - min_val_g))^2 + transfer_extra_var
    // so adding a duplicate/copied row inside a dependence group NEVER shrinks var_g or sigma_pooled!
    struct GroupAgg {
        min_val: f64,
        max_val: f64,
        max_sigma_r: f64,
        sum_val: f64,
        count: usize,
    }
    let mut by_group: BTreeMap<DependenceGroupId, GroupAgg> = BTreeMap::new();
    let mut by_lab: BTreeMap<LabId, Vec<f64>> = BTreeMap::new();
    for (val, sig_r, dg, lab) in events.values() {
        by_lab.entry(lab.clone()).or_default().push(*val);
        by_group
            .entry(*dg)
            .and_modify(|g| {
                if *val < g.min_val {
                    g.min_val = *val;
                }
                if *val > g.max_val {
                    g.max_val = *val;
                }
                if *sig_r > g.max_sigma_r {
                    g.max_sigma_r = *sig_r;
                }
                g.sum_val += *val;
                g.count += 1;
            })
            .or_insert(GroupAgg {
                min_val: *val,
                max_val: *val,
                max_sigma_r: *sig_r,
                sum_val: *val,
                count: 1,
            });
    }

    let distinct_groups = by_group.len();
    let group_means: Vec<f64> = by_group
        .values()
        .map(|g| g.sum_val / (g.count as f64))
        .collect();
    let overall_mean = group_means.iter().sum::<f64>() / (distinct_groups as f64);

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
            let lab_means: Vec<f64> = by_lab
                .values()
                .map(|vs| vs.iter().sum::<f64>() / (vs.len() as f64))
                .collect();
            let grand = lab_means.iter().sum::<f64>() / (lab_means.len() as f64);
            let ss: f64 = lab_means
                .iter()
                .map(|m| {
                    let d = m - grand;
                    d * d
                })
                .sum();
            let var_l = ss / ((lab_means.len() - 1) as f64);
            Some(var_l.sqrt())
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

    // Conservative group-level variance aggregation (never divides by raw_row_count or within-group count!).
    let mut sum_group_var = 0.0;
    for g in by_group.values() {
        let half_range = 0.5 * (g.max_val - g.min_val);
        let var_g = g.max_sigma_r * g.max_sigma_r + half_range * half_range + transfer_extra_var;
        sum_group_var += var_g;
    }
    let g_f = distinct_groups as f64;
    let between_var = sigma_between_lab.map_or(0.0, |s| s * s);
    let pooled_var = (sum_group_var / (g_f * g_f)) + (between_var / g_f);
    let sigma_pooled = pooled_var.sqrt();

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
    if distinct_conditions.len() > 1 && matches!(protocol_rule, PoolingTransferRule::SameProtocolOnly)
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

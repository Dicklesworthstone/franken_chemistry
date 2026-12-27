//! Probabilities of endpoint failure over a finite coating exposure schedule (§9.7).
//! All probabilities and times are authored, exact inputs. Calculations neither
//! fit a degradation model nor qualify a transfer to another population or horizon.

use crate::{Rational, Refusal, RefusalCode, Result};
use fchem_elements::RationalInterval;

pub const MAX_CHECKPOINTS: usize = 256;
pub const MAX_PATHS: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureEvent {
    First,
    Terminal,
    Persistent { dwell_s: Rational },
}

impl FailureEvent {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Terminal => "terminal",
            Self::Persistent { .. } => "persistent",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectionRule {
    Discrete,
    /// Marginal-only bounds allow arbitrary excursions and recoveries between inspections.
    Continuous,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectionPath {
    pub weight: Rational,
    pub failed: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailureLaw {
    /// One failed-state probability for each inspection. No dependence model is inferred.
    Marginals(Vec<Rational>),
    /// Whole trajectories at the declared inspections; weights sum to one exactly.
    WeightedInspections(Vec<InspectionPath>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureSchedule {
    pub times_s: Vec<Rational>,
    pub maximum_horizon_s: Rational,
    pub absorbing: bool,
    pub law: FailureLaw,
}

pub fn path_refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::DurabilityPathLawUndeclared,
        reason,
        "Supply an ordered checkpoint schedule, a covered horizon, the failure event and inspection rule, and coherent sourced marginals or weighted joint failure paths.",
    )
}

const ZERO: Rational = Rational::ZERO;
const ONE: Rational = Rational::ONE;

fn unknown() -> Result<RationalInterval> {
    RationalInterval::new(ZERO, ONE)
}

fn capped_sum(left: Rational, right: Rational) -> Result<Rational> {
    if right >= ONE.checked_sub(left)? { Ok(ONE) } else { left.checked_add(right) }
}

impl FailureSchedule {
    /// Conditional probability or conservative support for the requested event.
    /// Every call validates the full authored schedule, including future states.
    pub fn probability(
        &self,
        event: FailureEvent,
        rule: InspectionRule,
        horizon_s: Rational,
    ) -> Result<RationalInterval> {
        let times = &self.times_s;
        if times.is_empty() || times.len() > MAX_CHECKPOINTS
            || times[0] < ZERO || times[times.len() - 1] > self.maximum_horizon_s
            || times.windows(2).any(|p| p[0] >= p[1])
        {
            return Err(path_refusal("need 1–256 strictly increasing nonnegative checkpoints within the declared horizon"));
        }
        if horizon_s < ZERO || horizon_s > self.maximum_horizon_s {
            return Err(path_refusal("query is outside the declared exposure horizon"));
        }
        if matches!(event, FailureEvent::Persistent { dwell_s } if dwell_s <= ZERO) {
            return Err(path_refusal("persistent failure needs a strictly positive dwell"));
        }
        let count = times.partition_point(|&time| time <= horizon_s);
        match &self.law {
            FailureLaw::Marginals(p) => {
                if p.len() != times.len() || p.iter().any(|v| !(ZERO..=ONE).contains(v)) {
                    return Err(path_refusal("need one probability in [0,1] per checkpoint"));
                }
                if self.absorbing && p.windows(2).any(|pair| pair[0] > pair[1]) {
                    return Err(path_refusal("absorbing failure conflicts with a decreasing marginal"));
                }
                self.marginal_bounds(p, event, rule, horizon_s, count)
            }
            FailureLaw::WeightedInspections(paths) => {
                if paths.is_empty() || paths.len() > MAX_PATHS {
                    return Err(path_refusal("need 1–1024 positive-weight inspection paths"));
                }
                if rule != InspectionRule::Discrete {
                    return Err(path_refusal("inspection paths specify no continuous-time bridge for intervening exposure"));
                }
                let mut weight = ZERO;
                let mut hit_weight = ZERO;
                let off_grid_terminal = !self.absorbing
                    && event == FailureEvent::Terminal && !times[..count].contains(&horizon_s);
                for path in paths {
                    if path.failed.len() != times.len() || path.weight <= ZERO || path.weight > ONE {
                        return Err(path_refusal("every path needs a positive probability and one failure indicator per checkpoint"));
                    }
                    if self.absorbing && path.failed.windows(2).any(|pair| pair == [true, false]) {
                        return Err(path_refusal("absorbing failure conflicts with recovery in a positive-weight path"));
                    }
                    weight = weight.checked_add(path.weight)?;
                    let failed = &path.failed[..count];
                    let hit = inspected_event(failed, &times[..count], event)?;
                    if hit { hit_weight = hit_weight.checked_add(path.weight)?; }
                }
                if weight != ONE { return Err(path_refusal("inspection path weights must sum to one")); }
                if off_grid_terminal { unknown() } else { Ok(RationalInterval::point(hit_weight)) }
            }
        }
    }

    /// Satisfy an explicit point-probability request only when the declared
    /// law and inspection rule identify the event probability at this horizon.
    pub fn point_probability(
        &self,
        event: FailureEvent,
        rule: InspectionRule,
        horizon_s: Rational,
    ) -> Result<Rational> {
        let support = self.probability(event, rule, horizon_s)?;
        if support.lo() == support.hi() {
            Ok(support.lo())
        } else {
            Err(path_refusal(format!(
                "the probability bounds [{}, {}] do not give a single value under the declared rule",
                support.lo(), support.hi(),
            )))
        }
    }

    fn marginal_bounds(
        &self, p: &[Rational], event: FailureEvent, rule: InspectionRule,
        horizon: Rational, count: usize,
    ) -> Result<RationalInterval> {
        let times = &self.times_s;
        let last = p[..count].last().copied().unwrap_or(ZERO);
        let on_grid = count > 0 && times[count - 1] == horizon;
        if let FailureEvent::Persistent { dwell_s } = event {
            if dwell_s > horizon {
                return Ok(RationalInterval::point(ZERO));
            }
            if rule == InspectionRule::Continuous {
                if !self.absorbing { return unknown(); }
                return self.absorbing_at(p, horizon.checked_sub(dwell_s)?);
            }
            return self.dwell_windows(&p[..count], dwell_s);
        }
        if self.absorbing {
            return match rule {
                InspectionRule::Discrete => Ok(RationalInterval::point(last)),
                InspectionRule::Continuous => self.absorbing_at(p, horizon),
            };
        }
        if event == FailureEvent::Terminal {
            return if on_grid { Ok(RationalInterval::point(last)) } else { unknown() };
        }
        let lower = p[..count].iter().copied().max().unwrap_or(ZERO);
        if rule == InspectionRule::Continuous && horizon != ZERO {
            return RationalInterval::new(lower, ONE);
        }
        if rule == InspectionRule::Continuous && !on_grid { return unknown(); }
        let upper = p[..count].iter().copied().try_fold(ZERO, capped_sum)?;
        RationalInterval::new(lower, upper)
    }

    fn absorbing_at(&self, p: &[Rational], time: Rational) -> Result<RationalInterval> {
        match self.times_s.binary_search(&time) {
            Ok(i) => Ok(RationalInterval::point(p[i])),
            Err(i) => {
                let before = p[..i].last().copied().unwrap_or(ZERO);
                RationalInterval::new(before, p.get(i).copied().unwrap_or(ONE))
            }
        }
    }

    fn dwell_windows(&self, p: &[Rational], dwell: Rational) -> Result<RationalInterval> {
        // Inspect only inclusion-minimal contiguous windows spanning the dwell.
        // Any longer run contains one. Each window is an intersection of failed
        // states; the event is the union of those windows.
        let mut end = 0;
        let mut low = ZERO;
        let mut high = ZERO;
        for start in 0..p.len() {
            end = end.max(start);
            while end < p.len() && self.times_s[end].checked_sub(self.times_s[start])? < dwell {
                end += 1;
            }
            if end == p.len() { break; }
            if self.absorbing {
                low = p[start];
                high = low;
                continue;
            }
            if self.times_s[end].checked_sub(self.times_s[start + 1])? >= dwell {
                continue;
            }
            let window = &p[start..=end];
            let mut not_failed = ZERO;
            for &probability in window {
                not_failed = capped_sum(not_failed, ONE.checked_sub(probability)?)?;
            }
            low = low.max(ONE.checked_sub(not_failed)?);
            high = capped_sum(high, *window.iter().min().expect("nonempty dwell window"))?;
        }
        RationalInterval::new(low, high)
    }
}

/// The caller supplies the time prefix through the inspection horizon and
/// matching indicators in chronological order, with a positive dwell if used.
pub(crate) fn inspected_event(failed: &[bool], times: &[Rational], event: FailureEvent) -> Result<bool> {
    Ok(match event {
    FailureEvent::First => failed.contains(&true),
    FailureEvent::Terminal => failed.last() == Some(&true),
    FailureEvent::Persistent { dwell_s } => {
        let mut start = None;
        let mut persisted = false;
        for (&is_failed, &time) in failed.iter().zip(times) {
            if is_failed {
                let onset = *start.get_or_insert(time);
                if time.checked_sub(onset)? >= dwell_s {
                    persisted = true;
                    break;
                }
            } else {
                start = None;
            }
        }
        persisted
    }
    })
}

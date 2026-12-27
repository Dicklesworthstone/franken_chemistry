//! Instrumental probe-tack events on a finite inspected panel (§9.7, §39).
//! Counts describe only the named specimens and inspected sites. They carry
//! no sampling law, DUT reliability claim or population forecast.

use crate::crossing::{FailureEvent, MAX_CHECKPOINTS, inspected_event, path_refusal};
use crate::{ProbeTackTrace, Rational, Result, TackCalibration, TackTraceOrigin};
use fchem_elements::RationalInterval;
use std::collections::BTreeSet;

pub const MAX_PANEL_VISITS: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TackEndpoint {
    PeakStressPa,
    WorkPerArea,
}

impl TackEndpoint {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::PeakStressPa => "probe_tack_max_stress",
            Self::WorkPerArea => "probe_tack_work",
        }
    }

    #[must_use]
    pub fn unit(self) -> &'static str {
        match self {
            Self::PeakStressPa => "Pa",
            Self::WorkPerArea => "J/m2",
        }
    }
}

pub struct Checkpoint<'a> {
    pub label: &'a str,
    pub time_s: Rational,
}

pub enum TackVisit<'a> {
    /// Legacy synthetic control with a site declared only in the roster.
    Withdrawal {
        site: &'a str,
        trace: &'a ProbeTackTrace,
        calibration: &'a TackCalibration,
    },
    /// The acquisition record supplies its own site and exposure protocol.
    RecordedWithdrawal {
        planned_site: &'a str,
        recorded_site: &'a str,
        recorded_exposure_protocol: &'a str,
        trace: &'a ProbeTackTrace,
        calibration: &'a TackCalibration,
    },
    Missing {
        reason: &'a str,
    },
}

pub struct SpecimenVisits<'a> {
    pub specimen: &'a str,
    /// One entry per planned checkpoint, in schedule order.
    pub visits: Vec<TackVisit<'a>>,
}

pub struct TackPanel<'a> {
    pub exposure_protocol: &'a str,
    /// Source for distinct sampled sites representing the same specimen at
    /// each inspection without disturbance of subsequent inspection sites.
    pub site_sampling_premise: &'a str,
    pub threshold_source: &'a str,
    pub origin: TackTraceOrigin,
    pub endpoint: TackEndpoint,
    /// Failure means strictly greater than this value, in Pa or J/m².
    pub threshold: Rational,
    pub checkpoints: Vec<Checkpoint<'a>>,
    pub specimens: Vec<SpecimenVisits<'a>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecimenEvent {
    pub specimen: String,
    /// Same order as the planned checkpoint schedule. None is an explicitly
    /// missing acquisition. Each present support is conditional on its calibration.
    pub supports: Vec<Option<RationalInterval>>,
    pub certain: bool,
    pub possible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TackPanelResult {
    pub specimens: Vec<SpecimenEvent>,
    pub certain_count: usize,
    pub possible_count: usize,
    pub fraction: RationalInterval,
    /// True when the evaluated endpoint is work per area and at least one visit's calibrated work
    /// integral rounded outwards.
    pub work_rounded: bool,
}

fn label(text: &str, field: &str) -> Result<()> {
    if text.trim().is_empty() || text.len() > 1024 || text.chars().any(char::is_control) {
        return Err(path_refusal(format!("invalid {field} label")));
    }
    Ok(())
}

impl<'a> TackVisit<'a> {
    fn acquisition(
        &self,
        protocol: &str,
        at: &str,
    ) -> Result<Option<(&'a str, &'a ProbeTackTrace, &'a TackCalibration)>> {
        match self {
            Self::Missing { reason } => {
                label(reason, "missing inspection reason")?;
                Ok(None)
            }
            Self::Withdrawal {
                site,
                trace,
                calibration,
            } => {
                if trace.origin == TackTraceOrigin::DeclaredMeasurement {
                    return Err(path_refusal(format!(
                        "{at}: a declared measurement needs a probe site and exposure protocol recorded with the acquisition"
                    )));
                }
                Ok(Some((*site, *trace, *calibration)))
            }
            Self::RecordedWithdrawal {
                planned_site,
                recorded_site,
                recorded_exposure_protocol,
                trace,
                calibration,
            } => {
                if planned_site != recorded_site || *recorded_exposure_protocol != protocol {
                    return Err(path_refusal(format!(
                        "{at}: recorded probe site or exposure protocol disagrees with the planned visit"
                    )));
                }
                Ok(Some((*recorded_site, *trace, *calibration)))
            }
        }
    }
}

impl TackPanel<'_> {
    /// Evaluate one of the three increasing path events on the known-failure
    /// and possible-failure paths. These enclose every joint realization,
    /// including repeated/shared calibration errors, without choosing any
    /// dependence law. The resulting bounds can be conservative.
    pub fn evaluate(&self, event: FailureEvent, horizon_s: Rational) -> Result<TackPanelResult> {
        label(self.exposure_protocol, "exposure protocol")?;
        label(self.site_sampling_premise, "site sampling premise")?;
        label(self.threshold_source, "threshold source")?;
        if self.threshold.is_negative() {
            return Err(path_refusal(
                "instrumental tack threshold must be nonnegative",
            ));
        }
        if matches!(event, FailureEvent::Persistent { dwell_s } if dwell_s <= Rational::ZERO) {
            return Err(path_refusal("persistent failure requires positive dwell"));
        }
        if self.checkpoints.is_empty()
            || self.checkpoints.len() > MAX_CHECKPOINTS
            || self.specimens.is_empty()
            || self.specimens.len() > MAX_PANEL_VISITS / self.checkpoints.len()
        {
            return Err(path_refusal(
                "need a nonempty rectangular panel of at most 256 inspections and 4096 specimen visits",
            ));
        }
        let times: Vec<_> = self.checkpoints.iter().map(|c| c.time_s).collect();
        if times[0].is_negative() || times.windows(2).any(|w| w[0] >= w[1]) {
            return Err(path_refusal(
                "inspection times must be nonnegative and strictly increasing",
            ));
        }
        let through = times
            .binary_search(&horizon_s)
            .map_err(|_| path_refusal("observed panel horizon must be a scheduled inspection"))?
            + 1;
        let mut checkpoints = BTreeSet::new();
        for c in &self.checkpoints {
            label(c.label, "checkpoint")?;
            if !checkpoints.insert(c.label) {
                return Err(path_refusal("checkpoint labels must be unique"));
            }
        }
        let mut method = None;
        let mut unit_ids = BTreeSet::new();
        let mut acquisitions = BTreeSet::new();
        let mut specimens = Vec::new();
        let (mut certain_count, mut possible_count) = (0, 0);
        let mut work_rounded = false;
        for unit in &self.specimens {
            label(unit.specimen, "specimen")?;
            if !unit_ids.insert(unit.specimen) || unit.visits.len() != times.len() {
                return Err(path_refusal(
                    "each distinct specimen needs one withdrawal or explicit missing record per checkpoint",
                ));
            }
            let mut sites = BTreeSet::new();
            let mut supports = Vec::with_capacity(times.len());
            let (mut low, mut high) = (Vec::with_capacity(through), Vec::with_capacity(through));
            for (c, visit) in self.checkpoints.iter().zip(&unit.visits) {
                let at = format!("specimen {:?} at {:?}", unit.specimen, c.label);
                let support = match visit.acquisition(self.exposure_protocol, &at)? {
                    None => None,
                    Some((site, trace, calibration)) => {
                        label(site, "probe site")?;
                        if trace.specimen != unit.specimen
                            || trace.checkpoint != c.label
                            || trace.origin != self.origin
                        {
                            return Err(path_refusal(format!(
                                "{at}: withdrawal specimen, checkpoint or acquisition origin differs from the panel binding"
                            )));
                        }
                        if !sites.insert(site) || !acquisitions.insert(trace.trace_source.as_str())
                        {
                            return Err(path_refusal(format!(
                                "{at}: each withdrawal needs a distinct fresh site on its specimen and a unique acquisition reference"
                            )));
                        }
                        if method.is_some_and(|previous| previous != &trace.method) {
                            return Err(path_refusal(format!(
                                "{at}: the eleven PROT-TACK-01 method axes must agree across the panel"
                            )));
                        }
                        method = Some(&trace.method);
                        let reduced = trace.reduce_with_calibration(calibration)?;
                        Some(match self.endpoint {
                            TackEndpoint::PeakStressPa => reduced.max_stress_pa,
                            TackEndpoint::WorkPerArea => {
                                work_rounded |= reduced.work_rounded;
                                reduced.work_j_m2
                            }
                        })
                    }
                };
                if c.time_s <= horizon_s {
                    low.push(support.is_some_and(|s| s.lo() > self.threshold));
                    high.push(support.is_none_or(|s| s.hi() > self.threshold));
                }
                supports.push(support);
            }
            let certain = inspected_event(&low, &times[..through], event)?;
            let possible = inspected_event(&high, &times[..through], event)?;
            certain_count += certain as usize;
            possible_count += possible as usize;
            specimens.push(SpecimenEvent {
                specimen: unit.specimen.into(),
                supports,
                certain,
                possible,
            });
        }
        if method.is_none() {
            return Err(path_refusal(
                "at least one withdrawal must identify the panel method",
            ));
        }
        let units = self.specimens.len() as i128;
        let fraction = RationalInterval::new(
            Rational::new(certain_count as i128, units)?,
            Rational::new(possible_count as i128, units)?,
        )?;
        Ok(TackPanelResult {
            specimens,
            certain_count,
            possible_count,
            fraction,
            work_rounded,
        })
    }
}

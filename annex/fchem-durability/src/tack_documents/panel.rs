//! A panel: the complete schedule of visits, and one withdrawal document or a stated reason for each of them.

use std::collections::BTreeMap;

use super::{AcquisitionLocation, MAX_DOCUMENT_BYTES, Withdrawal};
use crate::crossing::{FailureEvent, MAX_CHECKPOINTS, inspected_event, path_refusal};
use crate::tack_panel::{
    Checkpoint, MAX_PANEL_VISITS, SpecimenVisits, TackEndpoint, TackPanel, TackPanelResult,
    TackVisit,
};
use crate::{
    ProbeTackTrace, Rational, Refusal, RefusalCode, Result, TackCalibration, TackTraceOrigin,
};

/// The most bytes in the schedule and its withdrawals together.
pub const MAX_PANEL_BYTES: usize = 16 * MAX_DOCUMENT_BYTES;

pub(crate) fn number(text: &str, name: &str) -> Result<Rational> {
    text.parse().map_err(|err: Refusal| {
        if err.code == RefusalCode::Overflow {
            err
        } else {
            path_refusal(format!("invalid exact number for {name}"))
        }
    })
}

pub(crate) fn take<'a>(fields: &mut BTreeMap<&str, &'a str>, key: &str) -> Result<&'a str> {
    fields
        .remove(key)
        .ok_or_else(|| path_refusal(format!("missing {key}")))
}

/// A visit that can decide whether the event happened to its specimen, and what a clear answer at this visit alone would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenVisit {
    /// The places in `result.specimens` and in `checkpoints`.
    pub specimen: usize,
    pub checkpoint: usize,
    /// Whether the event happened if this visit was at or below the threshold. `None`: another visit keeps it open.
    pub if_clear: Option<bool>,
    /// The same if this visit was above the threshold.
    pub if_above: Option<bool>,
}

impl PanelAnswer {
    /// The lowest and highest state of one visit: whether it was above the threshold. A missing one can be either.
    #[must_use]
    pub fn state(&self, specimen: usize, checkpoint: usize) -> [bool; 2] {
        let support = self.result.specimens[specimen].supports[checkpoint];
        [
            support.is_some_and(|s| s.lo() > self.threshold),
            support.is_none_or(|s| s.hi() > self.threshold),
        ]
    }

    /// Whether the open visit `at` decides the event for some outcome of the other open ones. `states` are the bounds of
    /// each visit: certainly above the threshold, and possibly above it. The event itself is open.
    fn decides(&self, states: &[[bool; 2]], times: &[Rational], at: usize) -> Result<bool> {
        let dwell_s = match self.event {
            FailureEvent::First => return Ok(true),
            FailureEvent::Terminal => return Ok(at + 1 == states.len()),
            FailureEvent::Persistent { dwell_s } => dwell_s,
        };
        // The longest run through this visit whose two parts are each too short without it. A run cannot begin right
        // after a visit that is certainly above the threshold, or end right before one.
        let (mut from, mut to) = (at, at);
        for i in (0..at).rev() {
            if !states[i][1] || times[at - 1].checked_sub(times[i])? >= dwell_s {
                break;
            }
            if i == 0 || !states[i - 1][0] {
                from = i;
            }
        }
        for i in at + 1..states.len() {
            if !states[i][1] || times[i].checked_sub(times[at + 1])? >= dwell_s {
                break;
            }
            if i + 1 == states.len() || !states[i + 1][0] {
                to = i;
            }
        }
        Ok(times[to].checked_sub(times[from])? >= dwell_s)
    }

    fn inspection_times(&self) -> Vec<Rational> {
        self.checkpoints
            .iter()
            .map(|(_, time_s)| *time_s)
            .take_while(|time_s| *time_s <= self.horizon_s)
            .collect()
    }

    /// One flag per checkpoint for acquisition warnings. A visit is irrelevant
    /// only if it cannot affect the event under *any* set of readings. A noisy
    /// reading might itself be the reason a specimen looks settled.
    #[must_use]
    pub fn potentially_decisive(&self) -> Vec<bool> {
        let times = self.inspection_times();
        let unknown = vec![[false, true]; times.len()];
        let mut relevant = vec![false; self.checkpoints.len()];
        for (at, flag) in relevant.iter_mut().take(times.len()).enumerate() {
            // Some hypothetical spans can exceed rational capacity even if
            // no actual run does. Keep the warning when we cannot exclude it.
            *flag = self.decides(&unknown, &times, at).unwrap_or(true);
        }
        relevant
    }

    /// The visits up to the horizon that can still decide the event of a specimen for which it is open.
    pub fn open_visits(&self) -> Result<Vec<OpenVisit>> {
        let times = self.inspection_times();
        let mut open = Vec::new();
        for (specimen, row) in self.result.specimens.iter().enumerate() {
            if row.certain == row.possible {
                continue;
            }
            let states: Vec<_> = (0..times.len()).map(|c| self.state(specimen, c)).collect();
            for checkpoint in 0..times.len() {
                if states[checkpoint] != [false, true]
                    || !self.decides(&states, &times, checkpoint)?
                {
                    continue;
                }
                let known = |above: bool| -> Result<Option<bool>> {
                    let bound = |side: usize| {
                        let mut path: Vec<bool> = states.iter().map(|s| s[side]).collect();
                        path[checkpoint] = above;
                        inspected_event(&path, &times, self.event)
                    };
                    let (certain, possible) = (bound(0)?, bound(1)?);
                    Ok((certain == possible).then_some(certain))
                };
                open.push(OpenVisit {
                    specimen,
                    checkpoint,
                    if_clear: known(false)?,
                    if_above: known(true)?,
                });
            }
        }
        Ok(open)
    }
}

struct Acquisition {
    trace: ProbeTackTrace,
    calibration: TackCalibration,
    location: Option<AcquisitionLocation>,
}

/// The documents of one panel, taken one by one under the size limits. Their order carries no meaning.
pub struct PanelDocuments {
    schedule: String,
    acquisitions: Vec<Acquisition>,
    /// Bytes that may still come.
    left: usize,
}

/// A planned visit without a trace, as the schedule declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingVisit {
    pub specimen: String,
    pub checkpoint: String,
    pub reason: String,
}

/// What the traces say about the named specimens at the named inspections, and nothing beyond them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelAnswer {
    pub exposure_protocol: String,
    pub site_sampling_premise: String,
    pub threshold_source: String,
    pub origin: TackTraceOrigin,
    pub endpoint: TackEndpoint,
    /// In the unit of the endpoint. Only a value strictly above it is a failure.
    pub threshold: Rational,
    pub event: FailureEvent,
    pub horizon_s: Rational,
    /// Label and time in seconds, in schedule order.
    pub checkpoints: Vec<(String, Rational)>,
    pub missing: Vec<MissingVisit>,
    pub result: TackPanelResult,
}

fn columns<const N: usize>(value: &str) -> Result<[&str; N]> {
    let row: Vec<_> = value.split('|').take(N + 1).map(str::trim).collect();
    row.try_into()
        .map_err(|_| path_refusal(format!("expected {N} pipe-separated columns")))
}

enum Binding<'a> {
    Trace { site: &'a str, source: &'a str },
    Missing(&'a str),
}

impl PanelDocuments {
    pub fn new(schedule: impl Into<String>) -> Result<Self> {
        let schedule = schedule.into();
        let left = room(&schedule, MAX_PANEL_BYTES)?;
        Ok(Self {
            schedule,
            acquisitions: Vec::new(),
            left,
        })
    }

    /// How long the next document may be.
    #[must_use]
    pub fn next_limit(&self) -> usize {
        self.left.min(MAX_DOCUMENT_BYTES)
    }

    /// Read one withdrawal document. A panel needs its calibration support.
    pub fn add(&mut self, document: &str) -> Result<()> {
        if self.acquisitions.len() == MAX_PANEL_VISITS {
            return Err(path_refusal("a panel takes at most 4096 withdrawals"));
        }
        let left = room(document, self.left)?;
        let read = Withdrawal::parse(document)?;
        let calibration = read.calibration.ok_or_else(|| path_refusal("a panel withdrawal must declare its calibration support; nominal values alone cannot identify a threshold crossing"))?;
        self.left = left;
        self.acquisitions.push(Acquisition {
            trace: read.trace,
            calibration,
            location: read.location,
        });
        Ok(())
    }

    /// Match every planned visit with its trace or its stated reason, and evaluate the event over the whole roster.
    pub fn evaluate(&self) -> Result<PanelAnswer> {
        let mut fields = BTreeMap::new();
        let mut checkpoints = Vec::new();
        let mut roster = Vec::new();
        let mut bindings = BTreeMap::new();
        for (index, line) in self.schedule.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| {
                path_refusal(format!("expected key=value on panel line {}", index + 1))
            })?;
            let (key, value) = (key.trim(), value.trim());
            match key {
                "checkpoint" => {
                    let [seconds, label] = columns(value)?;
                    checkpoints.push(Checkpoint {
                        label,
                        time_s: number(seconds, "checkpoint time")?,
                    });
                }
                "specimen" => roster.push(value),
                "visit" | "missing" => {
                    let (id, binding) = if key == "visit" {
                        let [unit, checkpoint, site, source] = columns(value)?;
                        ((unit, checkpoint), Binding::Trace { site, source })
                    } else {
                        let [unit, checkpoint, reason] = columns(value)?;
                        ((unit, checkpoint), Binding::Missing(reason))
                    };
                    if bindings.insert(id, binding).is_some() {
                        return Err(path_refusal("duplicate specimen/checkpoint visit"));
                    }
                }
                _ if fields.insert(key, value).is_some() => {
                    return Err(path_refusal(format!("duplicate panel field {key}")));
                }
                _ => {}
            }
            if checkpoints.len() > MAX_CHECKPOINTS
                || roster.len() > MAX_PANEL_VISITS
                || bindings.len() > MAX_PANEL_VISITS
            {
                return Err(path_refusal(
                    "inspection roster exceeds the panel size limit",
                ));
            }
        }
        if checkpoints.is_empty() || roster.len() > MAX_PANEL_VISITS / checkpoints.len() {
            return Err(path_refusal("invalid panel size"));
        }
        let endpoint = match take(&mut fields, "endpoint")? {
            "probe_tack_work" => TackEndpoint::WorkPerArea,
            "probe_tack_max_stress" => TackEndpoint::PeakStressPa,
            _ => {
                return Err(path_refusal(
                    "instrumental tack needs probe_tack_work or probe_tack_max_stress",
                ));
            }
        };
        let threshold = number(take(&mut fields, "threshold")?, "threshold")?;
        if take(&mut fields, "unit")? != endpoint.unit() {
            return Err(path_refusal(format!(
                "threshold for {} requires {}",
                endpoint.name(),
                endpoint.unit()
            )));
        }
        let event = match take(&mut fields, "event")? {
            "first" => FailureEvent::First,
            "terminal" => FailureEvent::Terminal,
            "persistent" => FailureEvent::Persistent {
                dwell_s: number(take(&mut fields, "dwell_s")?, "dwell_s")?,
            },
            _ => {
                return Err(path_refusal(
                    "panel event must be first, terminal or persistent",
                ));
            }
        };
        let horizon_s = number(take(&mut fields, "horizon_s")?, "horizon_s")?;
        let origin = match take(&mut fields, "origin")? {
            "declared-measurement" => TackTraceOrigin::DeclaredMeasurement,
            "synthetic-control" => TackTraceOrigin::SyntheticControl,
            _ => return Err(path_refusal("invalid panel withdrawal origin")),
        };
        let mut remaining: BTreeMap<_, _> = self
            .acquisitions
            .iter()
            .map(|doc| (doc.trace.trace_source.as_str(), doc))
            .collect();
        if remaining.len() != self.acquisitions.len() {
            return Err(path_refusal(
                "withdrawal files must have unique acquisition references",
            ));
        }
        let mut specimens = Vec::new();
        let mut missing = Vec::new();
        for specimen in roster {
            let mut visits = Vec::new();
            for cp in &checkpoints {
                let binding = bindings.remove(&(specimen, cp.label)).ok_or_else(|| {
                    path_refusal(format!(
                        "missing planned visit of specimen {specimen:?} at {:?}; supply the withdrawal or declare its absence",
                        cp.label
                    ))
                })?;
                visits.push(match binding {
                    Binding::Missing(reason) => {
                        missing.push(MissingVisit {
                            specimen: specimen.into(),
                            checkpoint: cp.label.into(),
                            reason: reason.into(),
                        });
                        TackVisit::Missing { reason }
                    }
                    Binding::Trace { site, source } => {
                        let doc = remaining.remove(source).ok_or_else(|| {
                            path_refusal(format!(
                                "missing or reused withdrawal {source:?}, planned for specimen {specimen:?} at {:?}",
                                cp.label
                            ))
                        })?;
                        match &doc.location {
                            Some(location) => TackVisit::RecordedWithdrawal {
                                planned_site: site,
                                recorded_site: &location.probe_site,
                                recorded_exposure_protocol: &location.exposure_protocol,
                                trace: &doc.trace,
                                calibration: &doc.calibration,
                            },
                            None => TackVisit::Withdrawal {
                                site,
                                trace: &doc.trace,
                                calibration: &doc.calibration,
                            },
                        }
                    }
                });
            }
            specimens.push(SpecimenVisits { specimen, visits });
        }
        if !remaining.is_empty() || !bindings.is_empty() {
            return Err(path_refusal(
                "unassigned withdrawal file or off-roster inspection",
            ));
        }
        let panel = TackPanel {
            exposure_protocol: take(&mut fields, "exposure_protocol")?,
            site_sampling_premise: take(&mut fields, "site_sampling_premise")?,
            threshold_source: take(&mut fields, "threshold_source")?,
            origin,
            endpoint,
            threshold,
            checkpoints,
            specimens,
        };
        if let Some(key) = fields.keys().next() {
            return Err(path_refusal(format!("unknown panel field {key}")));
        }
        let result = panel.evaluate(event, horizon_s)?;
        Ok(PanelAnswer {
            exposure_protocol: panel.exposure_protocol.into(),
            site_sampling_premise: panel.site_sampling_premise.into(),
            threshold_source: panel.threshold_source.into(),
            origin,
            endpoint,
            threshold,
            event,
            horizon_s,
            checkpoints: panel
                .checkpoints
                .iter()
                .map(|c| (c.label.to_owned(), c.time_s))
                .collect(),
            missing,
            result,
        })
    }
}

fn room(document: &str, left: usize) -> Result<usize> {
    if document.len() > left.min(MAX_DOCUMENT_BYTES) {
        return Err(path_refusal(
            "panel exceeds per-document or total input byte limit",
        ));
    }
    Ok(left - document.len())
}

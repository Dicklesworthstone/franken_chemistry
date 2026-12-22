//! Link a finite inspection roster to explicitly supplied withdrawal documents.
use super::{number, quoted, tack_input, take};
use fchem_durability::crossing::{FailureEvent, MAX_CHECKPOINTS, path_refusal};
use fchem_durability::tack_panel::{
    Checkpoint, MAX_PANEL_VISITS, SpecimenVisits, TackEndpoint, TackPanel, TackVisit,
};
use fchem_durability::{ProbeTackTrace, Result, TackCalibration, TackTraceOrigin};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};

const MAX_DOCUMENT_BYTES: usize = 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 16 * MAX_DOCUMENT_BYTES;

struct Withdrawal {
    document: String,
    trace: ProbeTackTrace,
    calibration: TackCalibration,
    location: Option<tack_input::AcquisitionLocation>,
}

fn withdrawal(document: String) -> Result<Withdrawal> {
    let (trace, cal, location) = tack_input::parse(&document)?;
    let calibration = cal.ok_or_else(|| path_refusal("a panel withdrawal must declare its calibration support; nominal values alone cannot identify a threshold crossing"))?;
    Ok(Withdrawal {
        document,
        trace,
        calibration,
        location,
    })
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

fn inspect(manifest: &str, withdrawals: &[Withdrawal]) -> Result<String> {
    let mut fields = BTreeMap::new();
    let mut checkpoints = Vec::new();
    let mut roster = Vec::new();
    let mut bindings = BTreeMap::new();
    for (index, line) in manifest.lines().enumerate() {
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
    let endpoint_name = take(&mut fields, "endpoint")?;
    let (endpoint, unit) = match endpoint_name {
        "probe_tack_work" => (TackEndpoint::WorkPerArea, "J/m2"),
        "probe_tack_max_stress" => (TackEndpoint::PeakStressPa, "Pa"),
        _ => {
            return Err(path_refusal(
                "instrumental tack needs probe_tack_work or probe_tack_max_stress",
            ));
        }
    };
    let threshold = number(take(&mut fields, "threshold")?, "threshold")?;
    if take(&mut fields, "unit")? != unit {
        return Err(path_refusal(format!(
            "threshold for {endpoint_name} requires {unit}"
        )));
    }
    let event_name = take(&mut fields, "event")?;
    let event = match event_name {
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
    let origin_name = take(&mut fields, "origin")?;
    let origin = match origin_name {
        "declared-measurement" => TackTraceOrigin::DeclaredMeasurement,
        "synthetic-control" => TackTraceOrigin::SyntheticControl,
        _ => return Err(path_refusal("invalid panel withdrawal origin")),
    };
    let mut remaining: BTreeMap<_, _> = withdrawals
        .iter()
        .map(|doc| (doc.trace.trace_source.as_str(), doc))
        .collect();
    if remaining.len() != withdrawals.len() {
        return Err(path_refusal(
            "withdrawal files must have unique acquisition references",
        ));
    }
    let mut specimens = Vec::new();
    for specimen in roster {
        let mut visits = Vec::new();
        for cp in &checkpoints {
            let binding = bindings.remove(&(specimen, cp.label)).ok_or_else(|| {
                path_refusal("missing planned visit; supply the withdrawal or declare its absence")
            })?;
            visits.push(match binding {
                Binding::Missing(reason) => TackVisit::Missing { reason },
                Binding::Trace { site, source } => {
                    let doc = remaining.remove(source).ok_or_else(|| {
                        path_refusal(format!("missing or reused withdrawal {source:?}"))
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
    let rows = result
        .specimens
        .iter()
        .map(|row| {
            let visits = row
                .supports
                .iter()
                .zip(&panel.checkpoints)
                .map(|(support, cp)| {
                    let bounds = support.map_or_else(
                        || String::from("null"),
                        |s| format!(r#"{{"lo":"{}","hi":"{}"}}"#, s.lo(), s.hi()),
                    );
                    format!(
                        r#"{{"checkpoint":{},"time_s":"{}","support":{}}}"#,
                        quoted(cp.label),
                        cp.time_s,
                        bounds
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{{"specimen":{},"certain":{},"possible":{},"inspections":[{}]}}"#,
                quoted(&row.specimen),
                row.certain,
                row.possible,
                visits
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let documents = withdrawals
        .iter()
        .map(|w| quoted(&w.document))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        concat!(
            r#"{{"protocol":"PROT-TACK-01","estimand":"instrumental tack in inspected panel","origin":{},"#,
            r#""endpoint":{},"failure_if":"strictly-above","threshold":"{}","unit":{},"event":{},"horizon_s":"{}","#,
            r#""specimen_count":{},"certain_count":{},"possible_count":{},"panel_fraction":{{"lo":"{}","hi":"{}"}},"#,
            r#""specimens":[{}],"admitted":false,"grants":[],"panel_document":{},"withdrawal_documents":[{}]}}"#
        ),
        quoted(origin_name),
        quoted(endpoint_name),
        threshold,
        quoted(unit),
        quoted(event_name),
        horizon_s,
        result.specimens.len(),
        result.certain_count,
        result.possible_count,
        result.fraction.lo(),
        result.fraction.hi(),
        rows,
        quoted(manifest),
        documents,
    ))
}

fn read(path: &str, remaining: usize) -> Result<String> {
    let reader: Box<dyn Read> = if path == "-" {
        Box::new(io::stdin())
    } else {
        Box::new(
            File::open(path).map_err(|e| path_refusal(format!("cannot open panel input: {e}")))?,
        )
    };
    let limit = remaining.min(MAX_DOCUMENT_BYTES);
    let mut document = String::new();
    reader
        .take(limit as u64 + 1)
        .read_to_string(&mut document)
        .map_err(|e| path_refusal(format!("cannot read panel input: {e}")))?;
    if document.len() > limit {
        return Err(path_refusal(
            "panel exceeds per-document or total input byte limit",
        ));
    }
    Ok(document)
}

pub(super) fn run(paths: &[String]) -> Result<String> {
    if !(2..=MAX_PANEL_VISITS + 1).contains(&paths.len())
        || paths.iter().filter(|p| p.as_str() == "-").count() > 1
    {
        return Err(path_refusal(
            "supply a panel file followed by its withdrawal files; at most one may use stdin",
        ));
    }
    let manifest = read(&paths[0], MAX_TOTAL_BYTES)?;
    let mut remaining = MAX_TOTAL_BYTES - manifest.len();
    let mut withdrawals = Vec::new();
    for path in &paths[1..] {
        let doc = read(path, remaining)?;
        remaining -= doc.len();
        withdrawals.push(withdrawal(doc)?);
    }
    inspect(&manifest, &withdrawals)
}

#[cfg(test)]
mod tests {
    use super::*;
    const MANIFEST: &str = include_str!("../inputs/tack-panel/panel.exposure");
    const A_WET: &str = include_str!("../inputs/tack-panel/a-wet.tack");
    const A_DRY: &str = include_str!("../inputs/tack-panel/a-dry.tack");
    const B_WET: &str = include_str!("../inputs/tack-panel/b-wet.tack");

    fn inputs() -> Vec<Withdrawal> {
        [A_WET, A_DRY, B_WET]
            .into_iter()
            .map(|s| withdrawal(s.to_owned()).unwrap())
            .collect()
    }

    #[test]
    fn linked_withdrawals_produce_replayable_panel_bounds_for_three_events() {
        let docs = inputs();
        let first = inspect(MANIFEST, &docs).unwrap();
        assert!(first.contains(r#""certain_count":1,"possible_count":2"#));
        assert!(first.contains(r#""panel_fraction":{"lo":"1/2","hi":"1"}"#));
        assert!(first.contains(&quoted(B_WET)));
        assert!(first.contains(r#""time_s":"20","support":null"#));
        for query in ["event=terminal", "event=persistent\ndwell_s=10"] {
            let result = inspect(&MANIFEST.replace("event=first", query), &docs).unwrap();
            assert!(result.contains(r#""certain_count":0,"possible_count":1"#));
        }
    }

    #[test]
    fn measured_acquisitions_must_independently_match_the_planned_site_and_exposure() {
        let manifest = MANIFEST.replace("origin=synthetic-control", "origin=declared-measurement");
        let declared = |text: &str| {
            withdrawal(text.replace("origin=synthetic-control", "origin=declared-measurement"))
                .unwrap()
        };
        let mut docs = vec![declared(A_WET), declared(A_DRY), declared(B_WET)];
        assert!(inspect(&manifest, &docs).is_ok());

        // Renaming the second site in the schedule cannot repair a reused physical site.
        docs[1] = declared(&A_DRY.replace("probe_site=right", "probe_site=left"));
        assert!(inspect(&manifest, &docs).is_err());
        docs[1] = declared(&A_DRY.replace(
            "exposure_protocol=synthetic wet exposure followed by drying",
            "exposure_protocol=another humidity program",
        ));
        assert!(inspect(&manifest, &docs).is_err());
        let unlabeled = A_DRY
            .lines()
            .filter(|l| !l.starts_with("probe_site=") && !l.starts_with("exposure_protocol="))
            .collect::<Vec<_>>()
            .join("\n");
        docs[1] = declared(&unlabeled);
        assert!(inspect(&manifest, &docs).is_err());
        assert!(withdrawal(A_DRY.replace("probe_site=right\n", "")).is_err());
    }

    #[test]
    fn malformed_bindings_unrepresented_units_and_missing_calibrations_refuse() {
        let docs = inputs();
        for manifest in [
            MANIFEST.replace("missing=B|dry|post-drying acquisition unavailable", ""),
            MANIFEST.replace("B/wet", "A/wet"),
            MANIFEST.replace("A|dry|right", "A|dry|left"),
            MANIFEST.replace("unit=J/m2", "unit=Pa"),
            MANIFEST.replace("specimen=B", "specimen=C"),
        ] {
            assert!(inspect(&manifest, &docs).is_err());
        }
        assert!(inspect(MANIFEST, &docs[..2]).is_err());
        let uncalibrated = A_WET.split("calibration_source=").next().unwrap();
        assert!(withdrawal(uncalibrated.to_owned()).is_err());
    }
}

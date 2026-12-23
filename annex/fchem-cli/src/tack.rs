//! `fchem tack trace` and `fchem tack panel`: what recorded probe-tack pull-offs show (FW-82.02).
//!
//! `fchem_durability::tack_documents` reads the documents and does the arithmetic. This module names the evidence and
//! says which visit leaves a count open. It says nothing beyond the named specimens and inspections.

use std::collections::BTreeMap;

use fchem_durability::crossing::FailureEvent;
use fchem_durability::tack_documents::panel::{
    MAX_PANEL_BYTES, OpenVisit, PanelAnswer, PanelDocuments,
};
use fchem_durability::tack_documents::{MAX_DOCUMENT_BYTES, Withdrawal};
use fchem_durability::{ProbeTackMethod, TackTraceOrigin};
use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval, Refusal};

use crate::decide::{down, exact, up};
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::Sources;

pub(crate) const TRACE_USAGE: &str = "fchem tack trace TRACE|- [--product]";
pub(crate) const PANEL_USAGE: &str = "fchem tack panel SCHEDULE TRACE... [--product]";

const NO_LIMIT: &str = "FCHEM-GYM-THRESHOLD-UNSET";
const NO_SCHEDULE: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const TOO_LARGE: &str = "FCHEM-WK-BUDGET";

const PRODUCT: &str = "Indeterminate";
const NOT_EXACT: &str = "The force crosses zero so often that the exact work does not fit in one fraction. The bounds of the work are rounded outwards.";
const PRODUCT_WHY: &str = "No owner limit is set for tack (OPEN-OWN-11), so nothing here says whether a coating is good enough. A limit in a schedule is only the limit of that schedule.";

const ONE_METHOD: &str = "This is instrumental tack with one probe and one method. It is not finger tack, and another probe, speed, contact time or film thickness gives other numbers.";
const STRAIGHT: &str =
    "A curve is taken as straight between two samples. A peak between them is not seen.";
const NOT_CHECKED: &str =
    "The documents say where and how each trace was taken. Nothing here checks that.";
const SYNTHETIC: &str = "The traces are synthetic controls. They describe no material.";

/// The files on the command line, and whether a verdict about a product is asked.
fn arguments<'a>(args: &'a [String], usage: &str) -> Result<(Vec<&'a str>, bool), Refused> {
    let (mut files, mut product) = (Vec::new(), false);
    for arg in args {
        match arg.as_str() {
            "--product" if !product => product = true,
            other if other.starts_with("--") => {
                return Err(Refused::usage(
                    format!("unknown argument {other}"),
                    format!("Usage: {usage}"),
                ));
            }
            file => files.push(file),
        }
    }
    Ok((files, product))
}

/// Nobody but the owner can say how much tack is acceptable.
fn no_product_verdict() -> Refused {
    let mut refused = Refused::typed(
        NO_LIMIT,
        "no owner limit is set for tack (OPEN-OWN-11), so no coating can be called good enough. A limit in a schedule is only the limit of that schedule",
        "Leave out --product to see what the traces show.",
    );
    refused.deciding = Some(
        "The owner's limit for tack, with its probe and method (OPEN-OWN-11), then pull-offs from the exposed coating (PROT-TACK-01).".to_owned(),
    );
    refused.protocols = vec!["PROT-TACK-01".to_owned()];
    refused
}

/// The text of one document. The reader has the same limit, and this one names the file.
fn document<'a>(file: &str, sources: &'a Sources) -> Result<&'a str, Refused> {
    let text = sources
        .text(file)
        .map_err(|why| Refused::usage(format!("cannot read {file}: {why}"), "Check the path."))?;
    if text.len() > MAX_DOCUMENT_BYTES {
        return Err(Refused::resource(
            TOO_LARGE,
            format!("{file} is larger than 1 MiB"),
            "Shorten it. A trace has at most 16384 samples.",
        ));
    }
    Ok(text)
}

/// A refusal of the reader, with the file that caused it.
fn in_file(file: &str, refusal: Refusal) -> Refused {
    let refused = Refused::from(refusal);
    Refused {
        what: format!("{file}: {}", refused.what),
        ..refused
    }
}

/// Whether the document has a line `name=...`.
fn has(text: &str, name: &str) -> bool {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .any(|(key, _)| key.trim() == name)
}

fn blake3(text: &str) -> String {
    json::string(&format!("b3:{}", document_hash(text).to_hex()))
}

/// Rounded down to six decimals.
fn amount(value: Rational, unit: &str) -> Outcome {
    let unit = json::string(unit);
    Ok(format!("{{\"value\":{},\"unit\":{unit}}}", down(value)?))
}

/// Rounded outward to six decimals.
fn range(range: RationalInterval, unit: &str) -> Outcome {
    Ok(format!(
        "{{\"lo\":{},\"hi\":{},\"unit\":{}}}",
        down(range.lo())?,
        up(range.hi())?,
        json::string(unit)
    ))
}

fn both(range: RationalInterval) -> String {
    format!("[{},{}]", exact(range.lo()), exact(range.hi()))
}

/// The eleven axes of PROT-TACK-01, numbers as exact text.
fn method(method: &ProbeTackMethod) -> String {
    format!(
        "{{\"probe_material\":{},\"probe_geometry\":{},\"probe_surface_finish\":{},\"contact_time_s\":{},\"contact_pressure_pa\":{},\"debond_rate_m_s\":{},\"temperature_k\":{},\"relative_humidity\":{},\"film_thickness_m\":{},\"substrate\":{},\"contamination\":{}}}",
        json::string(&method.probe_material),
        json::string(&method.probe_geometry),
        json::string(&method.probe_surface_finish),
        exact(method.contact_time_s),
        exact(method.contact_pressure_pa),
        exact(method.debond_rate_m_s),
        exact(method.temperature_k),
        exact(method.relative_humidity),
        exact(method.film_thickness_m),
        json::string(&method.substrate),
        json::string(&method.contamination),
    )
}

/// Peak stress and work of one recorded pull-off.
pub(crate) fn trace(args: &[String], sources: &Sources) -> Outcome {
    let (files, product) = arguments(args, TRACE_USAGE)?;
    let [file] = files[..] else {
        return Err(Refused::usage(
            "expected one trace",
            format!("Usage: {TRACE_USAGE}"),
        ));
    };
    if product {
        return Err(no_product_verdict());
    }
    let text = document(file, sources)?;
    if has(text, "visit") || has(text, "endpoint") {
        return Err(Refused::usage(
            format!("{file} is a schedule of visits, not a trace"),
            format!("Run `{PANEL_USAGE}` with it and its traces."),
        ));
    }
    let read = Withdrawal::parse(text).map_err(|refusal| in_file(file, refusal))?;
    let trace = &read.trace;
    let (nominal, calibration, bounds) = match &read.calibration {
        None => {
            let nominal = trace.reduce().map_err(|refusal| in_file(file, refusal))?;
            (nominal, "null".to_owned(), "null".to_owned())
        }
        Some(calibration) => {
            let bounded = trace
                .reduce_with_calibration(calibration)
                .map_err(|refusal| in_file(file, refusal))?;
            let (stress, work) = (bounded.max_stress_pa, bounded.work_j_m2);
            let shown = format!(
                "{{\"max_stress\":{},\"work\":{},\"source\":{},\"baseline_offset_n\":{},\"force_gain\":{},\"separation_gain\":{},\"original_area_m2\":{}}}",
                range(stress, "Pa")?,
                range(work, "J/m2")?,
                json::string(&calibration.source),
                both(calibration.baseline_offset_n),
                both(calibration.force_gain),
                both(calibration.separation_gain),
                both(calibration.original_area_m2),
            );
            let exact = format!(
                "{{\"max_stress_pa\":{},\"work_j_m2\":{}}}",
                both(stress),
                both(work)
            );
            (bounded.nominal, shown, exact)
        }
    };
    let location = read.location.as_ref();
    let mut limitations = vec![
        "These are the numbers of one recorded pull-off. One specimen says nothing about how others vary.",
        ONE_METHOD,
        STRAIGHT,
        NOT_CHECKED,
    ];
    if read.calibration.is_none() {
        limitations.push("The document states no calibration bounds, so the error of the instrument is unknown and not included.");
    }
    if trace.origin == TackTraceOrigin::SyntheticControl {
        limitations.push(SYNTHETIC);
    }
    let work = nominal.work_j_m2;
    let only = (work.lo() == work.hi()).then(|| work.lo());
    if only.is_none() {
        limitations.push(NOT_EXACT);
    }
    Ok(format!(
        "{{\"schema\":\"fchem.tack-trace.v1\",\"observable\":\"instrumental probe tack (PROT-TACK-01), one pull-off\",\"max_stress\":{},\"work\":{},\"with_calibration\":{calibration},\"exact\":{{\"max_stress_pa\":{},\"work_j_m2\":{},\"with_calibration\":{bounds}}},\"extraction\":\"tension above the baseline, per original contact area\",\"product_verdict\":{},\"product_verdict_because\":{},\"origin\":{},\"specimen\":{},\"checkpoint\":{},\"trace_source\":{},\"probe_site\":{},\"exposure_protocol\":{},\"failure_mode\":{},\"residue\":{},\"baseline_source\":{},\"original_area_m2\":{},\"area_source\":{},\"samples\":{},\"method\":{},\"document\":{{\"file\":{},\"blake3\":{}}},\"limitations\":{}}}",
        amount(nominal.max_stress_pa, "Pa")?,
        match only {
            Some(work) => amount(work, "J/m2")?,
            None => range(work, "J/m2")?,
        },
        exact(nominal.max_stress_pa),
        only.map_or_else(|| "null".to_owned(), exact),
        json::string(PRODUCT),
        json::string(PRODUCT_WHY),
        json::string(trace.origin.name()),
        json::string(&trace.specimen),
        json::string(&trace.checkpoint),
        json::string(&trace.trace_source),
        json::optional(location.map(|l| l.probe_site.as_str())),
        json::optional(location.map(|l| l.exposure_protocol.as_str())),
        json::string(&trace.failure_mode),
        json::string(&trace.residue),
        json::string(&trace.baseline_source),
        exact(trace.original_area_m2),
        json::string(&trace.area_source),
        trace.samples.len(),
        method(&trace.method),
        json::string(file),
        blake3(text),
        json::strings(&limitations),
    ))
}

/// One trace of a panel, as its own document describes it.
struct Filed<'a> {
    file: &'a str,
    blake3: String,
    read: Withdrawal,
}

/// By specimen and inspection. `PanelDocuments` has made sure that there is one for each planned visit.
type Files<'a> = BTreeMap<(String, String), Filed<'a>>;

fn event_means(answer: &PanelAnswer) -> String {
    let horizon = answer.horizon_s;
    match answer.event {
        FailureEvent::First => format!(
            "above the limit at one inspection or more, up to and including {horizon} s. When it went above between two inspections is not known"
        ),
        FailureEvent::Terminal => format!(
            "above the limit at the inspection at {horizon} s. Earlier inspections do not count"
        ),
        FailureEvent::Persistent { dwell_s } => format!(
            "above the limit at consecutive inspections that span at least {dwell_s} s, up to and including {horizon} s. It is tested at the inspections only, so a recovery between two of them is not seen"
        ),
    }
}

/// Whether an event happened, for a table.
fn happened(known: Option<bool>) -> &'static str {
    match known {
        Some(true) => "yes",
        Some(false) => "no",
        None => "open",
    }
}

fn state(answer: &PanelAnswer, specimen: usize, checkpoint: usize) -> &'static str {
    match answer.state(specimen, checkpoint) {
        [true, _] => "above",
        [_, false] => "not above",
        _ if answer.result.specimens[specimen].supports[checkpoint].is_none() => "missing",
        _ => "open",
    }
}

/// What would settle the count, without promising that one measurement does.
fn next(answer: &PanelAnswer, open: &[OpenVisit]) -> String {
    let result = &answer.result;
    let Some(first) = open.first() else {
        return format!(
            "Nothing is open: the event happened in {} of {} specimens, wherever the values lie in their bounds.",
            result.certain_count,
            result.specimens.len()
        );
    };
    let left = result.possible_count - result.certain_count;
    let settles = |visit: &&OpenVisit| visit.if_clear.is_some() && visit.if_above.is_some();
    let Some(visit) = open.iter().find(settles) else {
        return format!(
            "No single visit settles specimen {} whichever way it comes out. `open` says what each would do alone.",
            result.specimens[first.specimen].specimen
        );
    };
    let (label, time_s) = &answer.checkpoints[visit.checkpoint];
    let needs = if state(answer, visit.specimen, visit.checkpoint) == "missing" {
        "a trace with calibration bounds from a fresh site on that specimen, in the state it had then. If that state is gone, the visit stays open".to_owned()
    } else {
        format!(
            "calibration bounds that leave the limit of {} {} outside its range",
            answer.threshold,
            answer.endpoint.unit()
        )
    };
    format!(
        "Specimen {} at {label} ({time_s} s) settles {} either way. It needs {needs}.",
        result.specimens[visit.specimen].specimen,
        if left == 1 {
            "the count"
        } else {
            "that specimen"
        },
    )
}

fn visits(answer: &PanelAnswer, files: &Files<'_>) -> Result<Vec<String>, Refused> {
    let unit = json::string(answer.endpoint.unit());
    let mut missing = answer.missing.iter();
    let mut rows = Vec::new();
    for (specimen, row) in answer.result.specimens.iter().enumerate() {
        for (checkpoint, support) in row.supports.iter().enumerate() {
            let (label, time_s) = &answer.checkpoints[checkpoint];
            let (values, why) = match support {
                Some(support) => (
                    format!(
                        "\"lo\":{},\"hi\":{},\"exact\":{}",
                        down(support.lo())?,
                        up(support.hi())?,
                        both(*support)
                    ),
                    None,
                ),
                // Both lists go through the specimens and their inspections in the order of the schedule.
                None => (
                    "\"lo\":null,\"hi\":null,\"exact\":null".to_owned(),
                    missing.next().map(|visit| visit.reason.as_str()),
                ),
            };
            let filed = files.get(&(row.specimen.clone(), label.clone()));
            let read = filed.map(|filed| &filed.read);
            let site = read.and_then(|read| read.location.as_ref());
            let calibration = read.and_then(|read| read.calibration.as_ref());
            rows.push(format!(
                "{{\"specimen\":{},\"checkpoint\":{},\"time_s\":{},\"counts\":{},\"state\":{},{values},\"unit\":{unit},\"missing_because\":{},\"trace_source\":{},\"probe_site\":{},\"calibration_source\":{}}}",
                json::string(&row.specimen),
                json::string(label),
                exact(*time_s),
                *time_s <= answer.horizon_s,
                json::string(state(answer, specimen, checkpoint)),
                json::optional(why),
                json::optional(read.map(|read| read.trace.trace_source.as_str())),
                json::optional(site.map(|site| site.probe_site.as_str())),
                json::optional(calibration.map(|calibration| calibration.source.as_str())),
            ));
        }
    }
    Ok(rows)
}

/// The schedule, then the traces in its order, whatever the order on the command line.
fn documents(schedule: &str, text: &str, answer: &PanelAnswer, files: &Files<'_>) -> Vec<String> {
    let mut rows = vec![format!(
        "{{\"role\":\"schedule\",\"file\":{},\"blake3\":{},\"specimen\":null,\"checkpoint\":null}}",
        json::string(schedule),
        blake3(text)
    )];
    for row in &answer.result.specimens {
        for (label, _) in &answer.checkpoints {
            if let Some(filed) = files.get(&(row.specimen.clone(), label.clone())) {
                rows.push(format!(
                    "{{\"role\":\"trace\",\"file\":{},\"blake3\":{},\"specimen\":{},\"checkpoint\":{}}}",
                    json::string(filed.file),
                    filed.blake3,
                    json::string(&row.specimen),
                    json::string(label)
                ));
            }
        }
    }
    rows
}

/// How many of the inspected specimens were above the limit of the schedule.
pub(crate) fn panel(args: &[String], sources: &Sources) -> Outcome {
    let (files, product) = arguments(args, PANEL_USAGE)?;
    let [schedule, traces @ ..] = &files[..] else {
        return Err(Refused::usage(
            "expected a schedule and its traces",
            format!("Usage: {PANEL_USAGE}"),
        ));
    };
    if traces.is_empty() {
        return Err(Refused::usage(
            "expected the traces of the schedule",
            format!("Usage: {PANEL_USAGE}"),
        ));
    }
    if product {
        return Err(no_product_verdict());
    }
    let plan = document(schedule, sources)?;
    if has(plan, "law") {
        return Err(Refused::typed(
            NO_SCHEDULE,
            format!(
                "{schedule} states a failure law with probabilities. This command counts inspected specimens"
            ),
            "Name a schedule with `specimen`, `checkpoint` and `visit` lines, and its traces.",
        ));
    }
    if has(plan, "sample") {
        return Err(Refused::usage(
            format!("{schedule} is a trace, and the schedule comes first"),
            format!("Usage: {PANEL_USAGE}"),
        ));
    }
    let mut panel = PanelDocuments::new(plan).map_err(|refusal| in_file(schedule, refusal))?;
    let mut held = plan.len();
    let mut filed = Files::new();
    for file in traces {
        let text = document(file, sources)?;
        held += text.len();
        if held > MAX_PANEL_BYTES {
            return Err(Refused::resource(
                TOO_LARGE,
                "the schedule and its traces are larger than 16 MiB together",
                "Inspect fewer specimens at a time, or shorten the traces.",
            ));
        }
        panel.add(text).map_err(|refusal| in_file(file, refusal))?;
        let read = Withdrawal::parse(text).map_err(|refusal| in_file(file, refusal))?;
        let key = (read.trace.specimen.clone(), read.trace.checkpoint.clone());
        let blake3 = blake3(text);
        filed.insert(key, Filed { file, blake3, read });
    }
    let answer = panel.evaluate()?;
    let open = answer.open_visits()?;
    let result = &answer.result;

    let specimens = result.specimens.iter().map(|row| {
        let known = (row.certain == row.possible).then_some(row.certain);
        format!(
            "{{\"specimen\":{},\"event\":{}}}",
            json::string(&row.specimen),
            json::string(happened(known))
        )
    });
    let left = open.iter().map(|visit| {
        format!(
            "{{\"specimen\":{},\"checkpoint\":{},\"state\":{},\"if_clear\":{},\"if_above\":{}}}",
            json::string(&result.specimens[visit.specimen].specimen),
            json::string(&answer.checkpoints[visit.checkpoint].0),
            json::string(state(&answer, visit.specimen, visit.checkpoint)),
            json::string(happened(visit.if_clear)),
            json::string(happened(visit.if_above))
        )
    });
    let one = filed.values().next();
    let one = one.map_or_else(|| "null".to_owned(), |one| method(&one.read.trace.method));
    let mut limitations = vec![
        "The counts are for the named specimens at the named inspections. They are no probability, no forecast for other specimens and no service life. `fchem durability screen` says what a lifetime needs.",
        "The lowest and the highest count hold whatever links the errors of the visits. They are bounds and not the history of any specimen.",
        "The premise about fresh sites is the schedule's. If an earlier pull-off changed a later site, the traces do not show the coating alone.",
        ONE_METHOD,
        STRAIGHT,
        NOT_CHECKED,
    ];
    if answer.origin == TackTraceOrigin::SyntheticControl {
        limitations.push(SYNTHETIC);
    }
    Ok(format!(
        "{{\"schema\":\"fchem.tack-panel.v1\",\"question\":\"How many of the named specimens had the event, at the named inspections?\",\"event\":{},\"event_means\":{},\"above\":{{\"lo\":{},\"hi\":{}}},\"planned_specimens\":{},\"share\":{{\"lo\":{},\"hi\":{}}},\"next\":{},\"product_verdict\":{},\"product_verdict_because\":{},\"limit\":{{\"observable\":{},\"value\":{},\"unit\":{},\"rule\":\"above means strictly above; a value equal to the limit is not above\",\"source\":{}}},\"horizon_s\":{},\"dwell_s\":{},\"specimens\":[{}],\"visits\":[{}],\"open\":[{}],\"origin\":{},\"exposure_protocol\":{},\"site_sampling_premise\":{},\"method\":{one},\"documents\":[{}],\"limitations\":{}}}",
        json::string(answer.event.name()),
        json::string(&event_means(&answer)),
        result.certain_count,
        result.possible_count,
        result.specimens.len(),
        exact(result.fraction.lo()),
        exact(result.fraction.hi()),
        json::string(&next(&answer, &open)),
        json::string(PRODUCT),
        json::string(PRODUCT_WHY),
        json::string(answer.endpoint.name()),
        exact(answer.threshold),
        json::string(answer.endpoint.unit()),
        json::string(&answer.threshold_source),
        exact(answer.horizon_s),
        match answer.event {
            FailureEvent::Persistent { dwell_s } => exact(dwell_s),
            _ => "null".to_owned(),
        },
        specimens.collect::<Vec<_>>().join(","),
        visits(&answer, &filed)?.join(","),
        left.collect::<Vec<_>>().join(","),
        json::string(answer.origin.name()),
        json::string(&answer.exposure_protocol),
        json::string(&answer.site_sampling_premise),
        documents(schedule, plan, &answer, &filed).join(","),
        json::strings(&limitations),
    ))
}

//! `fchem tack trace` and `fchem tack panel`: what recorded probe-tack pull-offs show (FW-82.02).
//!
//! `fchem_durability::tack_documents` reads the documents and does the arithmetic. This module names the evidence and
//! says which visit leaves a count open. It says nothing beyond the named specimens and inspections.

mod schedule;

use std::collections::BTreeMap;

use fchem_durability::crossing::FailureEvent;
use fchem_durability::tack_documents::panel::{
    MAX_PANEL_BYTES, OpenVisit, PanelAnswer, PanelDocuments,
};
use fchem_durability::tack_documents::{MAX_DOCUMENT_BYTES, Withdrawal};
use fchem_durability::tack_panel::TackEndpoint;
use fchem_durability::{ProbeTackMethod, ProbeTackTrace, TackTraceOrigin};
use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval, Refusal};
use fchem_rung_network::digits as shown;

use crate::crossing::time;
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

fn is_help(args: &[String]) -> bool {
    matches!(args, [only] if matches!(only.as_str(), "--help" | "-h"))
}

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

/// Machines export up to 17 digits, which can be too many for the exact calculation. The library's own advice is about
/// expressions, and here nobody can split one.
fn rounding_helps(refusal: Refusal) -> Refused {
    let mut refused = Refused::from(refusal);
    if refused.code == "FCHEM-NUM-OVERFLOW" {
        refused.fix = "The numbers have too many digits for an exact calculation. Round them in the trace: eight decimals of a `sample=` line are 10 nm and 10 nN.".to_owned();
    }
    refused
}

/// Noise alone stays below this many times its own scatter, even in a trace with the most samples.
const ABOVE_NOISE: f64 = 5.0;
/// With fewer samples, their scatter is not known well enough.
const FEWEST: usize = 20;

/// The standard deviation of the force from one sample to the next. It is taken from the bends between three neighbours, so
/// a steady rise or fall does not count, and from their median, so a few steep places do not either. Noise that lasts for
/// many samples is not seen.
fn scatter(force: &[f64]) -> Option<f64> {
    if force.len() < FEWEST {
        return None;
    }
    let bends = force.windows(3).map(|f| (f[0] - 2.0 * f[1] + f[2]).abs());
    let mut bends: Vec<f64> = bends.collect();
    bends.sort_by(f64::total_cmp);
    // Half of all normally distributed values lie within 0.6745 standard deviations, and a bend has 1 + 4 + 1 variances.
    Some(bends[bends.len() / 2] / (0.6745 * 6_f64.sqrt()))
}

/// Work that was added after the force was first back at the baseline, in percent of all work. The numbers of samples count
/// from 1.
struct Tail {
    at: usize,
    share: String,
    /// The same at the upper end of the calibration, if the trace states one.
    highest: Option<String>,
    /// How much of the work a cut there loses, and the sample at which that pull has ended.
    lost: String,
    ends: usize,
    samples: usize,
}

/// What the noise of a trace leaves open. These are numbers to read. Nothing is decided by them.
struct Noise {
    /// The highest force in units of the scatter, if noise alone can reach it.
    peak: Option<String>,
    tail: Option<Tail>,
}

fn noise(file: &str, read: &Withdrawal) -> Result<Noise, Refused> {
    let (trace, bounds) = (&read.trace, read.calibration.as_ref());
    let or_refuse = |refusal| in_file(file, refusal);
    let float = |v: Rational| v.numerator() as f64 / v.denominator() as f64;
    let shown = |value: f64| format!("{value:.1}");
    let force = trace.samples.iter().map(|s| float(s.tensile_force_n));
    let force: Vec<f64> = force.collect();
    let top = force.iter().copied().fold(0.0, f64::max);
    let peak = scatter(&force)
        .filter(|scatter| top > 0.0 && top < ABOVE_NOISE * scatter)
        .map(|scatter| shown(top / scatter));
    let Some(tail) = trace.free_tail(bounds).map_err(or_refuse)? else {
        return Ok(Noise { peak, tail: None });
    };
    let percent = |part: Rational, whole: Rational| {
        if whole.is_zero() {
            return 0.0;
        }
        100.0 * (float(part) / float(whole)).min(1.0)
    };
    let work = trace.reduce().map_err(or_refuse)?.work_j_m2.hi();
    let share = percent(tail.work_j_m2.hi(), work);
    let highest = match bounds {
        None => None,
        Some(bounds) => {
            let whole = trace.reduce_with_calibration(bounds).map_err(or_refuse)?;
            Some(percent(tail.highest_j_m2, whole.work_j_m2.hi()))
        }
    };
    // Less than 0.1 % is not worth a sentence.
    let tail = (share.max(highest.unwrap_or(0.0)) >= 0.1).then(|| Tail {
        at: tail.back_at_sample,
        share: shown(share),
        highest: highest.map(shown),
        lost: shown(percent(tail.pull_j_m2, work)),
        ends: tail.pull_ends_at_sample,
        samples: force.len(),
    });
    Ok(Noise { peak, tail })
}

impl Tail {
    /// For the answer about this one trace.
    fn of_a_trace(&self) -> String {
        let Self {
            at, share, lost, ..
        } = self;
        let (line, upper) = match &self.highest {
            None => ("zero", String::new()),
            Some(highest) => (
                "the lowest baseline of the calibration",
                format!(" ({highest} % at the upper end of `with_calibration`)"),
            ),
        };
        let keep = if self.ends == self.samples {
            "leave the trace as it is".to_owned()
        } else {
            format!("take out only those behind sample {}", self.ends)
        };
        format!(
            "{share} % of the work was added behind sample {at}{upper}, the first one behind the peak with the force back at {line}. If the probe hung free from there on, that is noise: take out the samples behind it. If the film still pulled, {keep}. To tell the two apart, the force below zero can be subtracted, because noise cancels that way: {lost} % of the work are left then. That is about what the first cut would lose of a real pull."
        )
    }
}

/// For the answer about one trace.
fn of_a_peak(times: &str) -> String {
    format!(
        "The highest force is only {times} times the scatter from one sample to the next. Noise alone can reach that, so the peak may be noise and not the film. A more sensitive load cell or a larger probe can tell."
    )
}

/// A refusal of the reader, with the file that caused it.
fn in_file(file: &str, refusal: Refusal) -> Refused {
    let refused = rounding_helps(refusal);
    Refused {
        what: format!("{file}: {}", refused.what),
        ..refused
    }
}

/// Screen for instrument units in fields that require SI. Values within the supported range can still have wrong units.
fn in_si_units(file: &str, read: &Withdrawal) -> Result<(), Refused> {
    let trace = &read.trace;
    let method = &trace.method;
    let ratio = Rational::new;
    let (film, area) = (method.film_thickness_m, trace.original_area_m2);
    if area <= Rational::ZERO {
        return Err(Refused::typed(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!(
                "{file}: the contact area is {} m², and it must be positive",
                shown(area)
            ),
            "`original_area_m2` is the area of the probe face that touched the film, in square metres: 1 cm² is 0.0001.",
        ));
    }
    if film <= Rational::ZERO {
        return Err(Refused::typed(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!(
                "{file}: the film thickness is {} m, and it must be positive",
                shown(film)
            ),
            "`film_thickness_m` is the film thickness in metres: 100 µm is 0.0001.",
        ));
    }
    let ends = trace.samples.first().zip(trace.samples.last());
    let travel = ends.map_or(Ok(Rational::ZERO), |(first, last)| {
        last.separation_m.checked_sub(first.separation_m)
    })?;
    let force = trace.samples.iter().map(|sample| sample.tensile_force_n);
    let peak = force.max().unwrap_or(Rational::ZERO);
    let stress = peak.checked_div(area)?;
    // The probe may travel on after the release. What counts for the film is how long it pulled with a tenth of the peak.
    let mut pull = Rational::ZERO;
    for sample in &trace.samples {
        let pulling = sample.tensile_force_n > Rational::ZERO
            && sample.tensile_force_n.checked_mul(Rational::integer(10))? >= peak;
        if let (true, Some(first)) = (pulling, trace.samples.first()) {
            pull = sample.separation_m.checked_sub(first.separation_m)?;
        }
    }
    // A free probe with much noise looks like a pull that never ends.
    let tail = trace.free_tail(read.calibration.as_ref()).ok().flatten();
    let still = tail.map_or_else(String::new, |tail| {
        format!(
            " If the probe hung free from sample {} on, that is noise: take out the samples behind it.",
            tail.back_at_sample
        )
    });
    let still = format!(
        "`sample=` takes the separation in metres and then the force in newtons: 2 N at 2 mm is `sample=0.002,2`.{still}"
    );
    let kelvin = method.temperature_k;
    for (wrong, what, fix) in [
        (
            film > ratio(1, 100)?,
            format!("the film is {} m thick", shown(film)),
            "`film_thickness_m` is in metres: 100 µm is 0.0001.",
        ),
        (
            area > ratio(1, 100)?,
            format!("the contact area is {} m²", shown(area)),
            "`original_area_m2` is in square metres: 1 cm² is 0.0001.",
        ),
        (
            travel > ratio(1, 10)?,
            format!("the probe moves {} m", shown(travel)),
            "`sample=` takes the separation in metres and then the force in newtons: 2 N at 2 mm is `sample=0.002,2`.",
        ),
        (
            pull > film.checked_mul(Rational::integer(1000))?,
            format!(
                "the film is {} m thick and still pulls at {} m",
                shown(film),
                shown(pull)
            ),
            still.as_str(),
        ),
        (
            stress > Rational::integer(10_000_000),
            format!("the peak stress is {} Pa", shown(stress)),
            "`sample=` takes the separation in metres and then the force in newtons: 20 mN at 2 mm is `sample=0.002,0.02`.",
        ),
        (
            method.debond_rate_m_s > ratio(1, 2)?,
            format!("the probe moves at {} m/s", shown(method.debond_rate_m_s)),
            "`debond_rate_m_s` is in metres per second: 1 mm/s is 0.001.",
        ),
        (
            kelvin < Rational::integer(150) || kelvin > Rational::integer(800),
            format!("the temperature is {} K", shown(kelvin)),
            "`temperature_k` is in kelvin: 25 °C is 298.15.",
        ),
    ] {
        if wrong {
            let what =
                format!("{file}: {what}. That is outside what this command takes for a tack test");
            let fix = format!(
                "Check the unit. {fix} A value with the right unit stays as it is; this command has no answer for it."
            );
            return Err(Refused::typed("FCHEM-PROT-EXTRACT-UNDEFINED", what, fix));
        }
    }
    Ok(())
}

/// Whether the force goes far below zero where a pull belongs.
///
/// A trace recorded with negative tension can hide the pull. Screen two shapes for a possible sign or baseline error.
/// Allow a compressive start relaxing toward zero and a truncated pull ending just below zero.
fn sign_turned(trace: &ProbeTackTrace) -> fchem_elements::Result<bool> {
    let mut force = trace.samples.iter().map(|sample| sample.tensile_force_n);
    let Some(first) = force.next() else {
        return Ok(false);
    };
    let (low, peak) = force.fold((first, first), |(low, peak), x| (low.min(x), peak.max(x)));
    // Apply a screening threshold of one tenth of the contact pressure, with a floor of 100 Pa.
    let pressure = trace
        .method
        .contact_pressure_pa
        .max(Rational::integer(1000));
    let noise = pressure
        .checked_mul(trace.original_area_m2)?
        .checked_div(Rational::integer(10))?;
    let depth = low.checked_neg()?;
    if trace.original_area_m2 <= Rational::ZERO || depth <= noise {
        return Ok(false);
    }
    let near_zero = first.checked_neg()? <= depth.checked_div(Rational::integer(10))?;
    let hardly_pulls = peak <= depth.checked_div(Rational::integer(2))?;
    let presses = first > Rational::ZERO && peak == first;
    let falls_far = first <= depth.checked_mul(Rational::integer(2))?;
    Ok((near_zero && hardly_pulls) || (presses && falls_far))
}

/// Refuse a trace whose sign is turned round.
fn tension_is_positive(file: &str, trace: &ProbeTackTrace) -> Result<(), Refused> {
    if sign_turned(trace).map_err(|refusal| in_file(file, refusal))? {
        return Err(Refused::typed(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!("{file}: the force goes far below zero where a pull belongs"),
            "`sample=` takes the separation and then the force, with tension positive. If the machine writes tension as negative, change the sign of every force. If tension is positive already, the zero of the force has drifted: correct the baseline first.",
        ));
    }
    Ok(())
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
    if is_help(args) {
        return Ok(schedule::trace_help());
    }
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
    if has(text, "law") && !has(text, "sample") {
        return Err(Refused::usage(
            format!("{file} states a failure law, and this command reads a trace"),
            format!("Run `fchem durability crossing {file}` for the probability of failure."),
        ));
    }
    let read = schedule::trace(file, text)?;
    let trace = &read.trace;
    // Before the reduction, which would only say that the pull is not complete.
    tension_is_positive(file, trace)?;
    let (nominal, calibration, bounds) = match &read.calibration {
        None => {
            let nominal = trace
                .reduce()
                .map_err(|refusal| schedule::unusable(file, text, refusal))?;
            (nominal, "null".to_owned(), "null".to_owned())
        }
        Some(calibration) => {
            schedule::is_centred(file, &read)?;
            let bounded = trace
                .reduce_with_calibration(calibration)
                .map_err(|refusal| schedule::unusable(file, text, refusal))?;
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
    in_si_units(file, &read)?;
    let location = read.location.as_ref();
    let noise = noise(file, &read)?;
    let (peak, tail) = (noise.peak, noise.tail);
    let (peak, tail) = (
        peak.map(|times| of_a_peak(&times)),
        tail.map(|tail| tail.of_a_trace()),
    );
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
    if nominal.max_stress_pa.is_zero() {
        limitations.push("No sample shows tension, so the peak and the work are zero. Tension has to be positive in this file.");
    }
    limitations.extend(peak.as_deref());
    limitations.extend(tail.as_deref());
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
    let horizon = time(answer.horizon_s);
    match answer.event {
        FailureEvent::First => format!(
            "above the limit at one inspection or more, up to and including {horizon}. When it went above between two inspections is not known"
        ),
        FailureEvent::Terminal => format!(
            "above the limit at the inspection at {horizon}. Earlier inspections do not count"
        ),
        FailureEvent::Persistent { dwell_s } => format!(
            "above the limit at consecutive inspections that span at least {}, up to and including {horizon}. It is tested at the inspections only, so a recovery between two of them is not seen",
            time(dwell_s)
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
    if is_help(args) {
        return Ok(schedule::panel_help());
    }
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
    if has(plan, "visit") && has(plan, "sample") {
        return Err(Refused::usage(
            format!("{schedule} holds a schedule and a trace"),
            "Put the trace into a file of its own.",
        ));
    }
    if has(plan, "law") && has(plan, "visit") {
        return Err(Refused::typed(
            NO_SCHEDULE,
            format!("{schedule} has a `law` line, and this command counts specimens without one"),
            "Take that line out.",
        ));
    }
    if has(plan, "sample") {
        return Err(Refused::usage(
            format!("{schedule} is a trace, and the schedule comes first"),
            format!("Usage: {PANEL_USAGE}"),
        ));
    }
    if has(plan, "law") {
        return Err(Refused::typed(
            NO_SCHEDULE,
            format!(
                "{schedule} states a failure law with probabilities. This command counts inspected specimens"
            ),
            format!(
                "For the probability of failure under that law run `fchem durability crossing {schedule}`. To count specimens, name a schedule with `specimen`, `checkpoint` and `visit` lines, and its traces."
            ),
        ));
    }
    let mut planned = schedule::Plan::read(schedule, plan)?;
    let mut panel =
        PanelDocuments::new(plan).map_err(|refusal| schedule::left_over(schedule, refusal))?;
    let texts: Result<Vec<&str>, Refused> =
        traces.iter().map(|file| document(file, sources)).collect();
    let texts = texts?;
    let held: usize = texts.iter().map(|text| text.len()).sum();
    if plan.len() + held > MAX_PANEL_BYTES {
        return Err(Refused::resource(
            TOO_LARGE,
            "the schedule and its traces are larger than 16 MiB together",
            "Inspect fewer specimens at a time, or shorten the traces.",
        ));
    }
    let mut filed = Files::new();
    let (mut noisy, mut weak) = (Vec::new(), Vec::new());
    for (file, text) in traces.iter().zip(texts) {
        let read = schedule::trace(file, text)?;
        schedule::is_bounded(file, &read)?;
        panel
            .add(text)
            .map_err(|refusal| schedule::unusable(file, text, refusal))?;
        in_si_units(file, &read)?;
        tension_is_positive(file, &read.trace)?;
        schedule::is_centred(file, &read)?;
        // The panel reduces the traces too, but its refusal would not name the file.
        match &read.calibration {
            Some(bounds) => read.trace.reduce_with_calibration(bounds).map(|_| ()),
            None => read.trace.reduce().map(|_| ()),
        }
        .map_err(|refusal| schedule::unusable(file, text, refusal))?;
        planned.takes(file, &read)?;
        let noise = noise(file, &read)?;
        if let Some(times) = noise.peak {
            weak.push(format!("{times} times in {file}"));
        }
        if let Some(Tail {
            at, share, highest, ..
        }) = noise.tail
        {
            let share = highest.unwrap_or(share);
            noisy.push(format!("{share} % in {file} behind sample {at}"));
        }
        let key = (read.trace.specimen.clone(), read.trace.checkpoint.clone());
        let blake3 = blake3(text);
        filed.insert(key, Filed { file, blake3, read });
    }
    planned.complete()?;
    let answer = panel
        .evaluate()
        .map_err(|refusal| schedule::left_over(schedule, refusal))?;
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
    let noise = (answer.endpoint == TackEndpoint::WorkPerArea && !noisy.is_empty()).then(|| {
        format!(
            "Of the highest work that the calibration allows, a part was added after the force was back at the baseline: {}. If the probe hung free there, that is noise, and it can lift a visit above the limit. `fchem tack trace FILE` says how to tell.",
            noisy.join(", ")
        )
    });
    let weak = (!weak.is_empty()).then(|| {
        format!(
            "The highest force is less than 5 times the scatter from one sample to the next: {}. Noise alone can reach that, so these visits may count noise and not the film. A more sensitive load cell or a larger probe can tell.",
            weak.join(", ")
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
    limitations.extend(noise.as_deref());
    limitations.extend(weak.as_deref());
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

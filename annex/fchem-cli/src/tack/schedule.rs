//! The lines of a trace and of a schedule: what `--help` says about them, and what is wrong with files that do not fit.
//!
//! `fchem_durability` reads both files and counts. It refuses what it cannot use without naming the value, and with an
//! advice about probability laws, which a panel does not have. So this module looks at the files first.

use std::collections::{BTreeMap, BTreeSet};

use fchem_durability::crossing::MAX_CHECKPOINTS;
use fchem_durability::tack_documents::Withdrawal;
use fchem_durability::tack_panel::MAX_PANEL_VISITS;
use fchem_durability::{ProbeTackMethod, TackTraceOrigin};
use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode};
use fchem_rung_network::digits as shown;

use super::NO_SCHEDULE;
use crate::crossing::time;
use crate::decide::{down, up};
use crate::envelope::Refused;
use crate::json;

/// The name of a line, the line as one types it, and what it says.
type Explained = (&'static str, &'static str, &'static str);

const SCHEDULE: [Explained; 14] = [
    (
        "exposure_protocol",
        "exposure_protocol=one week humid, then a day dry",
        "what the specimens went through; in the same words in every trace",
    ),
    (
        "site_sampling_premise",
        "site_sampling_premise=a fresh place for each pull-off",
        "why no pull-off has changed the place of a later one",
    ),
    (
        "origin",
        "origin=declared-measurement",
        "declared-measurement: measured; synthetic-control: made up; the same in every trace",
    ),
    (
        "endpoint",
        "endpoint=probe_tack_work",
        "what has the limit. probe_tack_work: the work of a pull-off; probe_tack_max_stress: its highest stress",
    ),
    (
        "threshold",
        "threshold=20",
        "the limit; only a value above it counts",
    ),
    (
        "unit",
        "unit=J/m2",
        "J/m2 for probe_tack_work, Pa for probe_tack_max_stress",
    ),
    (
        "threshold_source",
        "threshold_source=test plan 4",
        "where the limit comes from",
    ),
    (
        "event",
        "event=first",
        "first: above the limit at any inspection; terminal: at the one at horizon_s; persistent: for as long as dwell_s",
    ),
    (
        "dwell_s",
        "dwell_s=86400",
        "only for event=persistent; in seconds",
    ),
    (
        "horizon_s",
        "horizon_s=604800",
        "the time of the last inspection that counts, in seconds",
    ),
    (
        "checkpoint",
        "checkpoint=604800|wet",
        "one line for each inspection, in order: seconds since the exposure began, and a name",
    ),
    ("specimen", "specimen=A", "one line for each specimen"),
    (
        "visit",
        "visit=A|wet|left|pull 1",
        "one line for each pull-off: specimen, inspection, place on the specimen, trace_source of its trace",
    ),
    (
        "missing",
        "missing=A|dry|film peeled off",
        "one line for each pull-off that was not made: specimen, inspection, reason",
    ),
];

const TRACE: [Explained; 21] = [
    (
        "origin",
        "origin=declared-measurement",
        "declared-measurement: measured; synthetic-control: made up",
    ),
    ("specimen", "specimen=A", "which specimen"),
    ("checkpoint", "checkpoint=wet", "at which inspection"),
    (
        "trace_source",
        "trace_source=pull 1",
        "a name for this pull-off, such as the number of its record",
    ),
    (
        "baseline_source",
        "baseline_source=free probe before contact",
        "how the zero of the force was found",
    ),
    (
        "original_area_m2",
        "original_area_m2=0.0001",
        "the area of the probe that touched the film, in m2; 1 cm2 is 0.0001",
    ),
    (
        "area_source",
        "area_source=drawing of the probe",
        "where the area comes from",
    ),
    (
        "failure_mode",
        "failure_mode=adhesive",
        "how it came off, or unknown",
    ),
    (
        "residue",
        "residue=none",
        "what stayed on the probe, or unknown",
    ),
    ("probe_material", "probe_material=steel", ""),
    (
        "probe_geometry",
        "probe_geometry=flat punch, 10 mm square",
        "shape and size",
    ),
    ("probe_surface_finish", "probe_surface_finish=polished", ""),
    (
        "contact_time_s",
        "contact_time_s=2",
        "how long the probe pressed, in seconds",
    ),
    (
        "contact_pressure_pa",
        "contact_pressure_pa=10000",
        "in Pa; 10 kPa is 10000",
    ),
    (
        "debond_rate_m_s",
        "debond_rate_m_s=0.001",
        "speed of the pull, in m/s; 1 mm/s is 0.001",
    ),
    (
        "temperature_k",
        "temperature_k=298.15",
        "in kelvin; 25 °C is 298.15",
    ),
    (
        "relative_humidity",
        "relative_humidity=0.5",
        "from 0 to 1; 50 % is 0.5",
    ),
    (
        "film_thickness_m",
        "film_thickness_m=0.0001",
        "in m; 100 µm is 0.0001",
    ),
    ("substrate", "substrate=glass", "what is under the film"),
    (
        "contamination",
        "contamination=clean",
        "what was on the film or on the probe",
    ),
    (
        "sample",
        "sample=0.002,2",
        "one line for each reading: separation in m, force in N; tension is positive",
    ),
];

const CALIBRATION: [Explained; 5] = [
    (
        "calibration_source",
        "calibration_source=certificate 17",
        "where the bounds below come from",
    ),
    (
        "baseline_offset_n",
        "baseline_offset_n=0,0",
        "how far the zero of the force can be off, in N: the lowest and the highest, with 0 between them; 0,0 if it is exact",
    ),
    (
        "force_gain",
        "force_gain=0.99,1.01",
        "the lowest and the highest factor from the reading to the true force, with 1 between them; 1,1 if it is exact",
    ),
    (
        "separation_gain",
        "separation_gain=1,1",
        "the same for the separation",
    ),
    (
        "area_support_m2",
        "area_support_m2=0.0001,0.0001",
        "the lowest and the highest area; original_area_m2 lies between them",
    ),
];

const LOCATION: [Explained; 2] = [
    (
        "probe_site",
        "probe_site=left",
        "the place on the specimen, as in the visit line",
    ),
    (
        "exposure_protocol",
        "exposure_protocol=one week humid, then a day dry",
        "in the same words as in the schedule",
    ),
];

/// Lines of a schedule that may come more than once.
const ROWS: [&str; 4] = ["checkpoint", "specimen", "visit", "missing"];

/// Lines with a fixed choice of words.
const WORDS: [(&str, &[&str]); 3] = [
    ("origin", &["declared-measurement", "synthetic-control"]),
    ("endpoint", &[WORK, "probe_tack_max_stress"]),
    ("event", &["first", "terminal", PERSISTENT]),
];
const WORK: &str = "probe_tack_work";
const PERSISTENT: &str = "persistent";

/// Lines of a trace that hold one number.
const MEASURED: [&str; 7] = [
    "original_area_m2",
    "contact_time_s",
    "contact_pressure_pa",
    "debond_rate_m_s",
    "temperature_k",
    "relative_humidity",
    "film_thickness_m",
];

const OVERFLOW: &str = "FCHEM-NUM-OVERFLOW";
const MAX_LABEL_BYTES: usize = 1024;
/// Some editors write this at the start of a file. It is not visible, and the readers do not know it.
const MARK: char = '\u{feff}';
const WITHOUT_MARK: &str = "Save the file as UTF-8 without a byte order mark (BOM).";
/// How many names an advice lists.
const NAMED: usize = 8;
/// How much of a line a reason repeats.
const QUOTED: usize = 80;

const OTHERWISE: &str = "measured in another way";
const START: &str = "To start a schedule, copy annex/fchem-durability/examples/inputs/tack-panel/panel.exposure. `fchem tack panel --help` explains its lines.";
const NUMBERS: &str = "Write numbers like 20, 0.5 or 604800: with a decimal point, and without a unit or an exponent.";
const PLAIN: &str = "Write numbers with a decimal point and without a unit.";
const NOT_MADE: &str = "If this pull-off was not made, write";
const ONE_EACH: &str = "A panel takes one pull-off for each specimen and inspection.";

/// What people type for a time, and its seconds.
const TIMES: [(&[&str], i128); 5] = [
    (&["s", "sec", "second", "seconds"], 1),
    (&["min", "minute", "minutes"], 60),
    (&["h", "hr", "hour", "hours"], 3_600),
    (&["d", "day", "days"], 86_400),
    (&["w", "wk", "week", "weeks"], 604_800),
];

fn layout(lines: &[Explained]) -> String {
    let lines = lines.iter().map(|(_, line, meaning)| {
        let line = format!("{line:<56}{meaning}");
        format!("{}\n", line.trim_end())
    });
    lines.collect()
}

const COMMENTS: &str = "One name=value on each line. Lines that start with # are comments.";

/// The lines of a trace, for `fchem tack trace --help`.
pub(super) fn trace_help() -> String {
    let text = format!(
        "{COMMENTS}\n\n{}\nTogether, if you have a calibration certificate:\n{}\nTogether, for a panel:\n{}",
        layout(&TRACE),
        layout(&CALIBRATION),
        layout(&LOCATION)
    );
    format!("{{\"input_format\":{}}}", json::string(&text))
}

/// The lines of a schedule, for `fchem tack panel --help`.
pub(super) fn panel_help() -> String {
    let text = format!(
        "{COMMENTS}\n\nThe schedule:\n{}\nEach trace of a panel also needs these lines. `fchem tack trace --help` explains the others.\n{}{}",
        layout(&SCHEDULE),
        layout(&CALIBRATION),
        layout(&LOCATION)
    );
    format!("{{\"input_format\":{}}}", json::string(&text))
}

fn refused(what: String, fix: impl Into<String>) -> Refused {
    Refused::typed(NO_SCHEDULE, what, fix)
}

/// These lines as one types them, with their meaning.
fn typed(lines: &[Explained]) -> String {
    let lines = lines.iter().map(|(_, line, meaning)| {
        if meaning.is_empty() {
            format!("`{line}`")
        } else {
            format!("`{line}` ({meaning})")
        }
    });
    lines.collect::<Vec<_>>().join(", ")
}

/// The lines that a trace can have.
fn of_a_trace() -> impl Iterator<Item = Explained> {
    TRACE.into_iter().chain(CALIBRATION).chain(LOCATION)
}

fn example(mut lines: impl Iterator<Item = Explained>, name: &str) -> String {
    let line = lines.find(|(n, ..)| *n == name);
    format!("The line looks like this: {}.", typed(line.as_slice()))
}

/// How a line of the schedule looks.
fn like(name: &str) -> String {
    example(SCHEDULE.into_iter(), name)
}

/// The names of these lines.
fn listed(lines: &[Explained]) -> String {
    let names = lines.iter().map(|(name, ..)| format!("`{name}`"));
    names.collect::<Vec<_>>().join(", ")
}

/// What is wrong if some of these lines have no value, and what to write.
fn empty(
    file: &str,
    lines: &[&Line],
    known: impl Iterator<Item = Explained>,
) -> Option<[String; 2]> {
    let empty = || lines.iter().filter(|line| line.value.is_empty());
    let named: Vec<String> = empty()
        .map(|line| format!("`{}` (line {})", line.name, line.at))
        .collect();
    if named.is_empty() {
        return None;
    }
    let like: Vec<Explained> = known
        .filter(|(name, ..)| empty().any(|line| line.name == *name))
        .collect();
    Some([
        format!("{file} has no value for {}", named.join(", ")),
        format!("Write, for example, {}.", typed(&like)),
    ])
}

/// Whether this can be the name of a line. `sample 0.001` holds a reading, and a refusal repeats none.
fn is_word(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphabetic() || c == '_')
}

/// A line that nobody knows, by its name if it has one.
fn called(name: &str) -> String {
    if is_word(name) {
        format!("`{}`", brief(name))
    } else {
        "something".to_owned()
    }
}

/// Whether this is a number, alone or with one of these units behind it.
fn measures(text: &str, units: &[&str]) -> bool {
    let text = text.trim();
    let number = text.trim_end_matches(char::is_alphabetic);
    units.contains(&&text[number.len()..]) && is_number(number.trim_end())
}

/// Whether this is the two numbers of a reading, a separation and a force, and nothing else.
fn is_pair(text: &str) -> bool {
    let text = text.to_lowercase();
    text.split_once(',').is_some_and(|(separation, force)| {
        measures(separation, &["", "m", "cm", "mm", "um", "µm", "μm", "nm"])
            && measures(force, &["", "n", "mn", "kn"])
    })
}

/// The lines on which a reading stands behind something else, and whether that is a comment. The text ahead of it would
/// swallow the reading. A reading ends its line. So `sample 12, 3 mm wide` is the number of a specimen and no reading.
fn swallowed(text: &str) -> impl Iterator<Item = (usize, bool)> {
    let hides = |line: &str| {
        let line = line.to_lowercase();
        let mut found = line.match_indices("sample");
        found.any(|(at, word)| {
            let rest = line[at + word.len()..].trim_start();
            at > 0 && is_pair(rest.strip_prefix('=').unwrap_or(rest))
        })
    };
    let lines = (1..).zip(text.lines().map(str::trim));
    lines.filter_map(move |(at, line)| {
        // Whoever leaves a reading out on purpose writes `# sample=`, and nothing stands ahead of it.
        let without_mark = line.trim_start_matches(|c: char| c == '#' || c.is_whitespace());
        hides(without_mark).then_some((at, line.starts_with('#')))
    })
}

fn brief(text: &str) -> String {
    match text.char_indices().nth(QUOTED) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// Two values that differ. They are shortened only if one still sees the difference.
fn apart(one: &str, other: &str) -> [String; 2] {
    let short = [brief(one), brief(other)];
    if short[0] == short[1] {
        [one.to_owned(), other.to_owned()]
    } else {
        short
    }
}

/// The first of these names.
fn names<'a>(all: impl Iterator<Item = &'a str>) -> String {
    let all: Vec<&str> = all.collect();
    let listed: Vec<String> = all.iter().take(NAMED).map(|n| brief(n)).collect();
    let rest = all.len().saturating_sub(NAMED);
    let more = if rest > 0 {
        format!(" and {rest} more")
    } else {
        String::new()
    };
    format!("{}{more}", listed.join(", "))
}

/// Whether the library refuses this as a name or a description.
fn is_unfit(text: &str) -> bool {
    text.len() > MAX_LABEL_BYTES || text.chars().any(char::is_control)
}

/// The first two that are equal.
fn twice<T: Ord>(mut all: impl Iterator<Item = (usize, T)>) -> Option<(usize, usize)> {
    let mut seen = BTreeMap::new();
    all.find_map(|(at, item)| seen.insert(item, at).map(|before| (before, at)))
}

/// A line of the schedule and its number in the file.
#[derive(Clone, Copy)]
struct Line<'a> {
    at: usize,
    name: &'a str,
    value: &'a str,
}

impl<'a> Line<'a> {
    fn quoted(&self, file: &str) -> String {
        format!(
            "{file} has `{}={}` on line {}",
            self.name,
            brief(self.value),
            self.at
        )
    }

    /// The parts between the bars.
    fn columns<const N: usize>(&self, file: &str) -> Result<[&'a str; N], Refused> {
        let parts: Vec<&str> = self.value.split('|').map(str::trim).collect();
        let wrong = |says: String| refused(self.quoted(file) + &says, like(self.name));
        let found = parts.len();
        let parts: [&str; N] = parts
            .try_into()
            .map_err(|_| wrong(format!(". It has {found} of the {N} parts between bars")))?;
        match parts.iter().position(|part| part.is_empty()) {
            Some(empty) => Err(wrong(format!(". Part {} is empty", empty + 1))),
            None => Ok(parts),
        }
    }

    /// The number `text`, which is this line or a part of it. `units` are those that people add to it, with their size.
    fn number(
        &self,
        file: &str,
        text: &str,
        units: &[(&[&str], Rational)],
    ) -> Result<Rational, Refused> {
        let fault = match text.parse::<Rational>() {
            Ok(number) => return Ok(number),
            Err(fault) => fault,
        };
        let quoted = self.quoted(file);
        if fault.code == RefusalCode::Overflow {
            return Err(Refused::typed(
                OVERFLOW,
                format!("{quoted}, with too many digits for an exact calculation"),
                "Round the number.",
            ));
        }
        let what = format!("{quoted}, and {} is not a plain number", brief(text));
        let fix = match without_unit(text, units) {
            Some(number) => {
                let line = self.value.replacen(text, &shown(number), 1);
                format!("Write `{}={line}`. {NUMBERS}", self.name)
            }
            None => format!("{} {NUMBERS}", like(self.name)),
        };
        Err(refused(what, fix))
    }
}

/// The number that somebody meant who typed a unit with it, or a comma for the decimal point.
fn without_unit(text: &str, units: &[(&[&str], Rational)]) -> Option<Rational> {
    // 604,800 can be a number of either kind.
    let text = match text.split_once(',') {
        Some((whole, part)) if part.bytes().take_while(u8::is_ascii_digit).count() != 3 => {
            format!("{whole}.{part}")
        }
        _ => text.to_owned(),
    };
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || "+-./".contains(c)))
        .unwrap_or(text.len());
    let (number, unit) = (text[..end].trim(), text[end..].trim());
    let size = if unit.is_empty() {
        Rational::ONE
    } else {
        units.iter().find(|(names, _)| names.contains(&unit))?.1
    };
    number.parse::<Rational>().ok()?.checked_mul(size).ok()
}

/// A planned pull-off, or one that was not made.
struct Visit<'a> {
    at: usize,
    specimen: &'a str,
    checkpoint: &'a str,
    /// The place on the specimen, and the `trace_source` of the trace.
    trace: Option<(&'a str, &'a str)>,
}

/// A schedule in which every line fits the others, and what the traces so far have said.
pub(super) struct Plan<'a> {
    file: &'a str,
    fields: BTreeMap<&'a str, Line<'a>>,
    inspections: Vec<&'a str>,
    specimens: Vec<&'a str>,
    visits: Vec<Visit<'a>>,
    /// The files that came, by their `trace_source`.
    came: BTreeMap<String, &'a str>,
    /// The first trace and the line of its visit. The others must be measured in the same way.
    first: Option<(&'a str, usize, ProbeTackMethod)>,
}

impl<'a> Plan<'a> {
    pub(super) fn read(file: &'a str, text: &'a str) -> Result<Self, Refused> {
        let lines = lines(file, text)?;
        let fields = single(file, &lines)?;
        let plan = Self {
            file,
            inspections: inspections(file, &lines, &fields)?,
            specimens: specimens(file, &lines)?,
            visits: visits(file, &lines)?,
            fields,
            came: BTreeMap::new(),
            first: None,
        };
        plan.has_every_visit_once()?;
        Ok(plan)
    }

    fn has_every_visit_once(&self) -> Result<(), Refused> {
        let file = self.file;
        let (times, units) = (self.inspections.len(), self.specimens.len());
        if times > MAX_CHECKPOINTS || units > MAX_PANEL_VISITS / times {
            return Err(refused(
                format!(
                    "{file} has {units} specimens and {times} inspections. The most are {MAX_CHECKPOINTS} inspections and {MAX_PANEL_VISITS} visits"
                ),
                if times > MAX_CHECKPOINTS {
                    "Put fewer inspections into one panel, for example those of a shorter time."
                } else {
                    "Make a panel for each part of the specimens, and add up the counts."
                },
            ));
        }
        for visit in &self.visits {
            for (name, given, known) in [
                ("specimen", visit.specimen, &self.specimens),
                ("checkpoint", visit.checkpoint, &self.inspections),
            ] {
                if !known.contains(&given) {
                    return Err(refused(
                        format!(
                            "{file} has `{}` on line {}, and no `{name}` line has that name",
                            brief(given),
                            visit.at
                        ),
                        format!(
                            "The `{name}` lines have the names {}. Correct the name, or add a `{name}` line.",
                            names(known.iter().copied())
                        ),
                    ));
                }
            }
        }
        let each = || self.visits.iter();
        let planned = each().map(|v| (v.at, (v.specimen, v.checkpoint)));
        if let Some((one, other)) = twice(planned) {
            let made = |at: usize| each().any(|visit| visit.at == at && visit.trace.is_some());
            let fix = match (made(one), made(other)) {
                (true, true) => format!(
                    "{ONE_EACH} Keep one line, and leave the trace of the other one out of the command. Do not choose by the values: take the first one, for example."
                ),
                (false, false) => "Keep one of them.".to_owned(),
                _ => "One of the lines says that there was no pull-off. Take out the line that is not true.".to_owned(),
            };
            return Err(refused(
                format!(
                    "{file} has the same specimen and inspection on the lines {one} and {other}"
                ),
                fix,
            ));
        }
        let traces = || each().filter_map(|v| v.trace.map(|trace| (v, trace)));
        if let Some((one, other)) = twice(traces().map(|(v, (_, source))| (v.at, source))) {
            return Err(refused(
                format!("{file} has the same trace on the lines {one} and {other}"),
                "Each pull-off has a trace of its own. The last part of a `visit` line is the `trace_source` of its trace.",
            ));
        }
        if let Some((one, other)) = twice(traces().map(|(v, (site, _))| (v.at, (v.specimen, site))))
        {
            let when = |at: usize| {
                let visit = each().find(|visit| visit.at == at)?;
                let name = visit.checkpoint;
                self.inspections.iter().position(|known| *known == name)
            };
            let later = if when(one) > when(other) { one } else { other };
            return Err(refused(
                format!(
                    "{file} has the same specimen and the same place on the lines {one} and {other}"
                ),
                format!(
                    "A film that was pulled once is not the same any more, so each pull-off needs a fresh place. If the places were different, give them different names here and in `probe_site` of the traces. If they were not, the later pull-off does not count: leave its trace out and write {} instead of line {later}.",
                    self.missing(later, "second pull at one place")
                ),
            ));
        }
        let there: BTreeSet<_> = each().map(|v| (v.specimen, v.checkpoint)).collect();
        let mut silent = self
            .specimens
            .iter()
            .flat_map(|unit| self.inspections.iter().map(move |at| (*unit, *at)))
            .filter(|visit| !there.contains(visit));
        let Some((unit, at)) = silent.next() else {
            return Ok(());
        };
        let more = match silent.count() {
            0 => String::new(),
            more => format!(", and {more} more"),
        };
        Err(refused(
            format!(
                "{file} has no line about specimen `{}` at the inspection `{}`{more}",
                brief(unit),
                brief(at)
            ),
            format!(
                "Add `visit={unit}|{at}|PLACE|TRACE` with the place on the specimen and the `trace_source` of the trace. {NOT_MADE} `missing={unit}|{at}|REASON`."
            ),
        ))
    }

    /// The line that says why the pull-off on this line was not made.
    fn missing(&self, at: usize, reason: &str) -> String {
        let visit = self.visits.iter().find(|visit| visit.at == at);
        visit.map_or_else(String::new, |v| {
            format!("`missing={}|{}|{reason}`", v.specimen, v.checkpoint)
        })
    }

    fn field(&self, name: &str) -> &'a str {
        self.fields.get(name).map_or("", |line| line.value)
    }

    /// Compare a trace with its place in the schedule.
    pub(super) fn takes(&mut self, file: &'a str, read: &Withdrawal) -> Result<(), Refused> {
        let (plan, trace) = (self.file, &read.trace);
        let site = read.location.as_ref().map(|place| &place.probe_site);
        let labels = [
            ("specimen", Some(&trace.specimen)),
            ("checkpoint", Some(&trace.checkpoint)),
            ("trace_source", Some(&trace.trace_source)),
            ("probe_site", site),
        ];
        for (name, label) in labels {
            if let Some(label) = label.filter(|label| label.contains('|')) {
                return Err(refused(
                    format!(
                        "{file} has `{name}={}`, and in a panel a name cannot have a bar",
                        brief(label)
                    ),
                    "Bars stand between the parts of a line in the schedule. Write the name without a bar in the trace, and in the schedule too.",
                ));
            }
        }
        let source = brief(&trace.trace_source);
        if let Some(before) = self.came.insert(trace.trace_source.clone(), file) {
            return Err(refused(
                format!("{before} and {file} have the same `trace_source={source}`"),
                "If this is one pull-off, name one file. If there were two, of different specimens or at different inspections, give each trace a `trace_source` of its own and write it at the end of its `visit` line.",
            ));
        }
        let named = |v: &&Visit| v.trace.is_some_and(|(_, name)| name == trace.trace_source);
        let Some(visit) = self.visits.iter().find(named) else {
            return Err(self.unplanned(file, read));
        };
        let Some((site, _)) = visit.trace else {
            return Ok(());
        };
        let place = read.location.as_ref();
        let (exposure, at) = (self.field("exposure_protocol"), visit.at);
        let compared = [
            ("specimen", visit.specimen, Some(&trace.specimen[..])),
            ("checkpoint", visit.checkpoint, Some(&trace.checkpoint[..])),
            ("probe_site", site, place.map(|p| &p.probe_site[..])),
        ];
        for (name, planned, given) in compared {
            if let Some(given) = given.filter(|given| *given != planned) {
                let [given, planned] = apart(given, planned);
                return Err(refused(
                    format!(
                        "{file} has `{name}={given}`, and line {at} of {plan} has `{planned}` for this trace"
                    ),
                    "Correct the one that is wrong. The parts of a `visit` line are the specimen, the inspection, the place on the specimen and the `trace_source` of the trace.",
                ));
            }
        }
        let (origin, given) = (self.field("origin"), trace.origin.name());
        if origin != given {
            return Err(refused(
                format!("{file} has `origin={given}`, and {plan} has `origin={origin}`"),
                "All files of a panel have the same origin: declared-measurement if the pull-offs were measured, synthetic-control if they are made up.",
            ));
        }
        match place {
            Some(place) if place.exposure_protocol != exposure => {
                let [given, planned] = apart(&place.exposure_protocol, exposure);
                return Err(refused(
                    format!(
                        "{file} has `exposure_protocol={given}`, and {plan} has `exposure_protocol={planned}`"
                    ),
                    "If both mean the same exposure, write it in the same words. A trace after another exposure does not belong in this panel.",
                ));
            }
            None if trace.origin == TackTraceOrigin::DeclaredMeasurement => {
                return Err(refused(
                    format!(
                        "{file} does not say at which place of the specimen and after which exposure it was measured"
                    ),
                    format!(
                        "Add the lines `probe_site={site}` and `exposure_protocol={exposure}` to it if they are true. They are what {plan} has for this trace."
                    ),
                ));
            }
            _ => {}
        }
        if let Some((other, line, before)) = &self.first {
            let differs = axes(&trace.method)
                .into_iter()
                .zip(axes(before))
                .find(|(new, old)| new != old);
            if let Some(((name, new), (_, old))) = differs {
                let [new, old] = apart(&new, &old);
                return Err(refused(
                    format!("{file} has `{name}={new}`, and {other} has `{name}={old}`"),
                    format!(
                        "A panel compares pull-offs that were made in the same way. Correct the value if it is wrong. Otherwise leave out the file that was measured in another way, and say so in the schedule: for {file} write {} instead of line {at}, for {other} write {} instead of line {line}.",
                        self.missing(at, OTHERWISE),
                        self.missing(*line, OTHERWISE)
                    ),
                ));
            }
        } else {
            self.first = Some((file, at, trace.method.clone()));
        }
        Ok(())
    }

    /// A trace whose `trace_source` is on no `visit` line.
    fn unplanned(&self, file: &str, read: &Withdrawal) -> Refused {
        let (plan, trace) = (self.file, &read.trace);
        let (unit, at) = (brief(&trace.specimen), brief(&trace.checkpoint));
        let source = &trace.trace_source;
        let site = read.location.as_ref();
        let site = site.map_or("PLACE", |place| place.probe_site.as_str());
        let line = format!(
            "`visit={}|{}|{site}|{source}`",
            trace.specimen, trace.checkpoint
        );
        let same = self
            .visits
            .iter()
            .find(|v| (v.specimen, v.checkpoint) == (&trace.specimen[..], &trace.checkpoint[..]));
        match same {
            Some(Visit {
                at,
                trace: Some((_, planned)),
                ..
            }) => {
                let [source, planned] = apart(source, planned);
                refused(
                    format!(
                        "{file} has `trace_source={source}`, and line {at} of {plan} has `{planned}` for this specimen and inspection"
                    ),
                    format!(
                        "If this is the trace of that line, write the same name in both: the last part of a `visit` line is the `trace_source` of its trace. If it is a second pull-off, leave the file out. {ONE_EACH}"
                    ),
                )
            }
            Some(Visit { at: row, .. }) => refused(
                format!(
                    "{file} is a pull-off of specimen `{unit}` at `{at}`, and line {row} of {plan} says that there was none"
                ),
                format!("Write {line} instead of that line, or leave the file out."),
            ),
            None => refused(
                format!(
                    "{file} is a pull-off of specimen `{unit}` at `{at}`, and {plan} has no line about it"
                ),
                format!(
                    "Add {line} to the schedule, or leave the file out. The schedule has the specimens {} and the inspections {}.",
                    names(self.specimens.iter().copied()),
                    names(self.inspections.iter().copied())
                ),
            ),
        }
    }

    /// Whether every planned trace came.
    pub(super) fn complete(&self) -> Result<(), Refused> {
        let absent = self.visits.iter().find_map(|visit| {
            let (_, source) = visit.trace?;
            (!self.came.contains_key(source)).then_some((visit, source))
        });
        let Some((visit, source)) = absent else {
            return Ok(());
        };
        let source = brief(source);
        Err(refused(
            format!(
                "{} plans a pull-off of specimen `{}` at `{}` on line {}, and no file has its `trace_source={source}`",
                self.file,
                brief(visit.specimen),
                brief(visit.checkpoint),
                visit.at
            ),
            format!(
                "Add the file of this trace to the command. {NOT_MADE} {} instead of that line.",
                self.missing(visit.at, "REASON")
            ),
        ))
    }
}

/// The lines of the file, all of them known.
fn lines<'a>(file: &str, text: &'a str) -> Result<Vec<Line<'a>>, Refused> {
    if text.starts_with(MARK) {
        return Err(refused(marked(file), WITHOUT_MARK));
    }
    // A comment in a schedule loses nothing.
    if let Some((at, _)) = swallowed(text).find(|(_, is_comment)| !is_comment) {
        return Err(refused(
            format!("{file} has a `sample` behind something else on line {at}"),
            "A schedule has no samples. They belong in the trace of a pull-off, each on a line of its own. If these two numbers are no reading, write them without the comma.",
        ));
    }
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let (at, line) = (index + 1, line.trim());
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            // The rest of the line is not repeated. Somebody can give a trace instead of a schedule.
            let word = line.split([' ', '\t', ':']).next();
            let behind = SCHEDULE.iter().find(|(name, ..)| Some(*name) == word);
            let behind = behind.map_or_else(String::new, |(name, ..)| format!(", behind `{name}`"));
            return Err(refused(
                format!("{file} has no equals sign on line {at}{behind}"),
                "Each line is `name=value`. A comment starts with #.",
            ));
        };
        let line = Line {
            at,
            name: name.trim(),
            value: value.trim(),
        };
        if !SCHEDULE.iter().any(|(known, ..)| *known == line.name) {
            let of_a_trace = of_a_trace().any(|(known, ..)| known == line.name);
            return Err(refused(
                format!(
                    "{file} has {} on line {at}, which is not a line of a schedule",
                    called(line.name)
                ),
                if of_a_trace {
                    "It says something about one pull-off. Put it into the trace of that pull-off."
                } else {
                    START
                },
            ));
        }
        // Tabs beside the bars are no part of a name.
        let has_bars = ["checkpoint", "visit", "missing"].contains(&line.name);
        let parts = line.value.split(|c| has_bars && c == '|');
        if parts.map(str::trim).any(is_unfit) {
            return Err(refused(
                format!(
                    "{file} has a tab or more than {MAX_LABEL_BYTES} bytes in `{}` on line {at}",
                    line.name
                ),
                "Say it in a few words, without tabs.",
            ));
        }
        lines.push(line);
    }
    Ok(lines)
}

/// The lines that come once, with words that this command knows. Names all lines that are absent.
fn single<'a>(file: &str, lines: &[Line<'a>]) -> Result<BTreeMap<&'a str, Line<'a>>, Refused> {
    let mut fields: BTreeMap<&str, Line> = BTreeMap::new();
    for line in lines {
        let before = fields.insert(line.name, *line);
        if let Some(before) = before.filter(|_| !ROWS.contains(&line.name)) {
            return Err(refused(
                format!(
                    "{file} has `{}` on the lines {} and {}",
                    line.name, before.at, line.at
                ),
                "Keep one of them.",
            ));
        }
    }
    let once: Vec<&Line> = lines.iter().filter(|l| !ROWS.contains(&l.name)).collect();
    if let Some([what, mut fix]) = empty(file, &once, SCHEDULE.into_iter()) {
        if fields
            .get("dwell_s")
            .is_some_and(|line| line.value.is_empty())
        {
            fix += " A schedule without `event=persistent` has no `dwell_s`: take that line out.";
        }
        return Err(refused(what, fix));
    }
    for (name, words) in WORDS {
        if let Some(line) = fields.get(name)
            && !words.contains(&line.value)
        {
            return Err(refused(
                format!("{}, which this command does not know", line.quoted(file)),
                format!("`{name}` is one of: {}. {}", words.join(", "), like(name)),
            ));
        }
    }
    let lasting = fields.get("event").map(|line| line.value == PERSISTENT);
    if let (Some(false), Some(dwell)) = (lasting, fields.get("dwell_s")) {
        return Err(refused(
            format!(
                "{}, which goes only with `event={PERSISTENT}`",
                dwell.quoted(file)
            ),
            format!("Take that line out, or write `event={PERSISTENT}`."),
        ));
    }
    let needed = |name: &str| match name {
        "missing" => false,
        "dwell_s" => lasting == Some(true),
        _ => true,
    };
    let absent: Vec<Explained> = SCHEDULE
        .into_iter()
        .filter(|(name, ..)| needed(name) && !fields.contains_key(name))
        .collect();
    if !absent.is_empty() {
        return Err(refused(
            format!("{file} has no line for {}", listed(&absent)),
            format!("Add lines like these: {}. {START}", typed(&absent)),
        ));
    }
    let of_work = fields.get("endpoint").map(|line| line.value) == Some(WORK);
    let unit = if of_work { "J/m2" } else { "Pa" };
    if let Some(line) = fields.get("unit").filter(|line| line.value != unit) {
        return Err(refused(
            format!(
                "{}, and `{}` is in {unit}",
                line.quoted(file),
                if of_work {
                    WORK
                } else {
                    "probe_tack_max_stress"
                }
            ),
            format!(
                "Write `unit={unit}`, with the limit in {unit}. For the work the lines are `endpoint={WORK}` and `unit=J/m2`, for the highest stress `endpoint=probe_tack_max_stress` and `unit=Pa`."
            ),
        ));
    }
    if let Some(line) = fields.get("threshold") {
        let times = Rational::integer;
        let thousandth = Rational::new(1, 1000)?;
        let work: [(&[&str], Rational); 3] = [
            (&["J/m2", "J/m²", "J/m^2", "N/m"], Rational::ONE),
            (&["mJ/m2", "mJ/m²", "mJ/m^2", "mN/m"], thousandth),
            (&["kJ/m2", "kJ/m²", "kJ/m^2"], times(1000)),
        ];
        let stress: [(&[&str], Rational); 3] = [
            (&["Pa", "N/m2", "N/m²", "N/m^2"], Rational::ONE),
            (&["kPa"], times(1000)),
            (&["MPa", "N/mm2", "N/mm²", "N/mm^2"], times(1_000_000)),
        ];
        let limit = line.number(file, line.value, if of_work { &work } else { &stress })?;
        if limit < Rational::ZERO {
            return Err(refused(
                format!("{}, and a limit is not below zero", line.quoted(file)),
                like("threshold"),
            ));
        }
    }
    Ok(fields)
}

fn seconds() -> [(&'static [&'static str], Rational); 5] {
    TIMES.map(|(names, size)| (names, Rational::integer(size)))
}

/// The names of the inspections, in the order of time. The question must fit them.
fn inspections<'a>(
    file: &str,
    lines: &[Line<'a>],
    fields: &BTreeMap<&str, Line<'a>>,
) -> Result<Vec<&'a str>, Refused> {
    let units = seconds();
    let rows: Vec<&Line> = lines
        .iter()
        .filter(|line| line.name == "checkpoint")
        .collect();
    let mut found: Vec<(&'a str, Rational)> = Vec::new();
    for line in &rows {
        let [at, name] = line.columns(file)?;
        if at.parse::<Rational>().is_err()
            && let Ok(number) = name.parse::<Rational>()
        {
            let turned = format!("`checkpoint={name}|{at}`");
            let given = without_unit(at, &units);
            // Something that begins with a digit can be a time in another unit, or a name.
            let is_time = at.starts_with(|c: char| c.is_ascii_digit() || c == '.');
            if !is_time || given == Some(number) {
                return Err(refused(
                    format!("{}. The name stands ahead of the time", line.quoted(file)),
                    format!(
                        "Write {turned}: the seconds since the exposure began, and then the name."
                    ),
                ));
            }
            let time = given.map_or_else(
                || "the seconds as a plain number: 7 days are 604800".to_owned(),
                |seconds| format!("`checkpoint={}|{name}`", shown(seconds)),
            );
            return Err(refused(
                format!("{}, and {at} is not a plain number", line.quoted(file)),
                format!("If {at} is the time, write {time}. If it is the name, write {turned}."),
            ));
        }
        found.push((name, line.number(file, at, &units)?));
    }
    if let Some((one, other)) = twice(rows.iter().zip(&found).map(|(row, f)| (row.at, f.0))) {
        return Err(refused(
            format!("{file} has inspections with the same name on the lines {one} and {other}"),
            "Give each inspection a name of its own, and use it in the `visit` and `missing` lines and in `checkpoint` of the traces.",
        ));
    }
    if let Some((name, at)) = found.iter().find(|(_, at)| *at < Rational::ZERO) {
        return Err(refused(
            format!(
                "{file} has the inspection `{}` at {} s, before the exposure began",
                brief(name),
                shown(*at)
            ),
            "Count the seconds from the start of the exposure, which is 0.",
        ));
    }
    if let Some(pair) = found.windows(2).find(|pair| pair[0].1 >= pair[1].1) {
        let [(first, early), (second, late)] = [pair[0], pair[1]];
        return Err(refused(
            format!(
                "{file} has the inspection `{}` at {}, and after it `{}` at {}",
                brief(first),
                time(early),
                brief(second),
                time(late)
            ),
            "List the inspections in the order of time, each at a later time than the one ahead of it. The time is in seconds since the exposure began.",
        ));
    }
    if let Some(line) = fields.get("dwell_s")
        && line.number(file, line.value, &units)? <= Rational::ZERO
    {
        return Err(refused(
            format!(
                "{}, and a stretch of time is longer than zero",
                line.quoted(file)
            ),
            "Write how long a specimen must stay above the limit, in seconds: a day is `dwell_s=86400`. If one inspection is enough, write `event=first` and take the `dwell_s` line out.",
        ));
    }
    if let Some(line) = fields.get("horizon_s") {
        let horizon = line.number(file, line.value, &units)?;
        if !found.iter().any(|(_, at)| *at == horizon) {
            let choice = |(name, at): &(&str, Rational)| {
                format!("`horizon_s={}` ({})", shown(*at), brief(name))
            };
            let meant = TIMES.iter().find_map(|(names, size)| {
                let at = horizon.checked_mul(Rational::integer(*size)).ok()?;
                let row = found.iter().find(|(_, seconds)| *seconds == at)?;
                let (number, unit) = (shown(horizon), names.last()?);
                Some(format!("If {number} is in {unit}, write {}. ", choice(row)))
            });
            let earlier = found.len().saturating_sub(NAMED);
            let last: Vec<String> = found[earlier..].iter().map(choice).collect();
            let more = if earlier > 0 {
                format!(". There are {earlier} more ahead of these")
            } else {
                String::new()
            };
            return Err(refused(
                format!(
                    "{}, and no inspection is at {}",
                    line.quoted(file),
                    time(horizon)
                ),
                format!(
                    "{}Write the time of the last inspection that counts: {}{more}.",
                    meant.unwrap_or_default(),
                    last.join(", ")
                ),
            ));
        }
    }
    Ok(found.into_iter().map(|(name, _)| name).collect())
}

fn specimens<'a>(file: &str, lines: &[Line<'a>]) -> Result<Vec<&'a str>, Refused> {
    let rows = || lines.iter().filter(|line| line.name == "specimen");
    if let Some(empty) = rows().find(|line| line.value.is_empty()) {
        return Err(refused(
            format!("{file} has a specimen without a name on line {}", empty.at),
            like("specimen"),
        ));
    }
    if let Some((one, other)) = twice(rows().map(|line| (line.at, line.value))) {
        return Err(refused(
            format!("{file} has the same specimen on the lines {one} and {other}"),
            "Keep one of them. Two specimens need two names.",
        ));
    }
    Ok(rows().map(|line| line.value).collect())
}

fn visits<'a>(file: &str, lines: &[Line<'a>]) -> Result<Vec<Visit<'a>>, Refused> {
    let mut visits = Vec::new();
    for line in lines {
        let (specimen, checkpoint, trace) = match line.name {
            "visit" => {
                let [specimen, checkpoint, site, source] = line.columns(file)?;
                (specimen, checkpoint, Some((site, source)))
            }
            "missing" => {
                let [specimen, checkpoint, _] = line.columns(file)?;
                (specimen, checkpoint, None)
            }
            _ => continue,
        };
        visits.push(Visit {
            at: line.at,
            specimen,
            checkpoint,
            trace,
        });
    }
    Ok(visits)
}

/// The eleven parts of the method, by the names of their lines.
fn axes(method: &ProbeTackMethod) -> [(&'static str, String); 11] {
    [
        ("probe_material", method.probe_material.clone()),
        ("probe_geometry", method.probe_geometry.clone()),
        ("probe_surface_finish", method.probe_surface_finish.clone()),
        ("contact_time_s", shown(method.contact_time_s)),
        ("contact_pressure_pa", shown(method.contact_pressure_pa)),
        ("debond_rate_m_s", shown(method.debond_rate_m_s)),
        ("temperature_k", shown(method.temperature_k)),
        ("relative_humidity", shown(method.relative_humidity)),
        ("film_thickness_m", shown(method.film_thickness_m)),
        ("substrate", method.substrate.clone()),
        ("contamination", method.contamination.clone()),
    ]
}

/// A panel needs the bounds of the calibration, which a single trace can leave out.
pub(super) fn is_bounded(file: &str, read: &Withdrawal) -> Result<(), Refused> {
    if read.calibration.is_some() {
        return Ok(());
    }
    let area = shown(read.trace.original_area_m2);
    Err(refused(
        format!(
            "{file} has no bounds of the calibration, and without them nobody knows whether a value near the limit is above it"
        ),
        format!(
            "Add these lines, with the bounds of your instrument: {}. The area of this trace is {area}, so if it is exact write `area_support_m2={area},{area}`.",
            typed(&CALIBRATION)
        ),
    ))
}

/// The library takes bounds with 1 between those of a factor and 0 between those of the zero. A certificate can say
/// otherwise: the corrected force is the factor times what the reading is above the zero. So the readings can take the
/// known part of the error, and the bounds keep the rest.
pub(super) fn is_centred(file: &str, read: &Withdrawal) -> Result<(), Refused> {
    let Some(bounds) = &read.calibration else {
        return Ok(());
    };
    let refused = |name: &str, range: RationalInterval, says: String, fix: String| {
        let (lo, hi) = (shown(range.lo()), shown(range.hi()));
        let what = format!("{file} has `{name}={lo},{hi}`, and {says}");
        Err(Refused::typed("FCHEM-PROT-EXTRACT-UNDEFINED", what, fix))
    };
    let (area, stated) = (bounds.original_area_m2, read.trace.original_area_m2);
    let (is_positive, exact) = (area.lo() > Rational::ZERO, shown(stated));
    if stated > Rational::ZERO && !(is_positive && area.contains(stated)) {
        let says = if is_positive {
            format!("`original_area_m2={exact}` is not between them")
        } else {
            "an area is larger than 0".to_owned()
        };
        return refused(
            "area_support_m2",
            area,
            says,
            format!(
                "Check both lines. `area_support_m2` is the smallest and the largest area that the contact can have, in m2: 1 cm2 is 0.0001. If `original_area_m2` is right and exact, write `area_support_m2={exact},{exact}`."
            ),
        );
    }
    let zero = bounds.baseline_offset_n;
    if !zero.contains(Rational::ZERO) {
        let known = middle(zero)?;
        let (lo, hi) = (zero.lo().checked_sub(known)?, zero.hi().checked_sub(known)?);
        let (lo, hi) = (shown(lo), shown(hi));
        let correct = if known.is_negative() {
            let known = shown(Rational::ZERO.checked_sub(known)?);
            format!("Add {known} to the force of every `sample` line")
        } else {
            format!(
                "Subtract {} from the force of every `sample` line",
                shown(known)
            )
        };
        return refused(
            "baseline_offset_n",
            zero,
            "0 is not between them".to_owned(),
            format!(
                "The zero of the force is off by a known amount. {correct}, and write `baseline_offset_n={lo},{hi}`. The first and the last sample then have to be at {lo} N or below. If they are not, the zero has to be known more closely."
            ),
        );
    }
    for (name, gain, scaled) in [
        (
            "force_gain",
            bounds.force_gain,
            "the force of every `sample` line and both numbers of `baseline_offset_n`",
        ),
        (
            "separation_gain",
            bounds.separation_gain,
            "the separation of every `sample` line",
        ),
    ] {
        let is_positive = gain.lo() > Rational::ZERO;
        if is_positive && gain.contains(Rational::ONE) {
            continue;
        }
        let says = if is_positive {
            "1 is not between them"
        } else {
            "a factor is larger than 0"
        };
        return refused(name, gain, says.to_owned(), factor(name, gain, scaled)?);
    }
    Ok(())
}

fn middle(range: RationalInterval) -> fchem_elements::Result<Rational> {
    let sum = range.lo().checked_add(range.hi())?;
    sum.checked_mul(Rational::new(1, 2)?)
}

/// What to do with a factor whose bounds do not have 1 between them. `scaled` is what it belongs to. A certificate can also
/// give percentages, of the reading or of the force, with either sign. Nobody can tell from the numbers, so this says what
/// the factor is.
fn factor(name: &str, gain: RationalInterval, scaled: &str) -> Result<String, Refused> {
    let meaning = format!(
        "`{name}` is what a reading has to be multiplied by: 1.02 adds 2 % to it, and 0.98 takes 2 % off. If it can be off by 1 % either way, write `{name}=0.99,1.01`."
    );
    let (lo, hi, known) = (gain.lo(), gain.hi(), middle(gain)?);
    if lo <= Rational::ZERO {
        return Ok(meaning);
    }
    let short = |text: String| text.trim_end_matches('0').trim_end_matches('.').to_owned();
    let ratio = lo.checked_div(known)?;
    let lo = match short(down(ratio)?) {
        zero if zero == "0" => ratio.to_string(),
        text => text,
    };
    let hi = short(up(hi.checked_div(known)?)?);
    Ok(format!(
        "{meaning} If your two numbers are such factors, multiply {scaled} by {}, and write `{name}={lo},{hi}`.",
        shown(known)
    ))
}

fn marked(file: &str) -> String {
    format!("{file} begins with a byte order mark, which some editors add and do not show")
}

/// Parse a trace number the same way `tack_documents` does, including powers of ten from -30 to 30.
fn trace_number(text: &str) -> Option<Rational> {
    let split = text.split_once(['e', 'E']);
    let Some((digits, Ok(power @ -30..=30))) = split.map(|(d, p)| (d, p.parse::<i32>())) else {
        return text.parse().ok();
    };
    if digits.contains('/') {
        return None;
    }
    let mut scale = Rational::ONE;
    for _ in 0..power.unsigned_abs() {
        scale = scale.checked_mul(Rational::integer(10)).ok()?;
    }
    let digits: Rational = digits.parse().ok()?;
    if power < 0 {
        digits.checked_div(scale).ok()
    } else {
        digits.checked_mul(scale).ok()
    }
}

/// Whether the reader of traces takes this as a number. It also takes a power of ten.
fn is_number(text: &str) -> bool {
    trace_number(text).is_some()
}

fn is_range(text: &str) -> bool {
    let Some((lo, hi)) = text.split_once(',') else {
        return false;
    };
    matches!(
        (trace_number(lo.trim()), trace_number(hi.trim())),
        (Some(lo), Some(hi)) if lo <= hi
    )
}

/// Read a trace. A reading behind another line is refused here, because the library would take it as a part of that text and
/// calculate without it.
pub(super) fn trace(file: &str, text: &str) -> Result<Withdrawal, Refused> {
    if !text.starts_with(MARK)
        && let Some((at, is_comment)) = swallowed(text).next()
    {
        let [ahead, left_out] = if is_comment {
            [
                "a comment",
                " To leave a reading out, begin its line with `# sample=`.",
            ]
        } else {
            ["something else", ""]
        };
        return Err(Refused::typed(
            "FCHEM-PROT-EXTRACT-UNDEFINED",
            format!("{file} has a `sample` behind {ahead} on line {at}"),
            format!(
                "Put it on a line of its own. It looks as if a line break was lost there.{left_out} If these two numbers are no reading, write them without the comma."
            ),
        ));
    }
    Withdrawal::parse(text).map_err(|refusal| unread(file, text, refusal))
}

/// A trace that the library has read and cannot use. Only for a field that is empty or unfit there is a line to show.
pub(super) fn unusable(file: &str, text: &str, refusal: Refusal) -> Refused {
    if refusal.code == RefusalCode::MissingAxis {
        unread(file, text, refusal)
    } else {
        left_over(file, refusal)
    }
}

/// A trace that the library cannot read. It looks for the line only after the library has refused, so it refuses nothing
/// by itself, and the code stays the one of the library.
fn unread(file: &str, text: &str, refusal: Refusal) -> Refused {
    let refused = left_over(file, refusal);
    if refused.code == OVERFLOW {
        return refused;
    }
    match wrong_line(file, text) {
        Some([what, fix]) => Refused {
            what,
            fix,
            ..refused
        },
        None => refused,
    }
}

/// The first line of a trace that is wrong, and what to write. A `sample` line is left to the library, which names it and
/// repeats no reading: a trace can be confidential.
fn wrong_line(file: &str, text: &str) -> Option<[String; 2]> {
    const HELP: &str = "`fchem tack trace --help` explains the lines.";
    if text.starts_with(MARK) {
        return Some([marked(file), WITHOUT_MARK.to_owned()]);
    }
    let known = |name: &str| of_a_trace().any(|(line, ..)| line == name);
    let mut fields: BTreeMap<&str, Line> = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        let (at, line) = (index + 1, line.trim());
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            return Some([
                format!("{file} has no equals sign on line {at}"),
                format!(
                    "Each line is `name=value`, and a reading is `sample=0.002,2`: the separation in m, a comma and the force in N. A comment starts with #. {HELP}"
                ),
            ]);
        };
        let (name, value) = (name.trim(), value.trim());
        if name == "sample" {
            continue;
        }
        match fields.get(name) {
            Some(before) if known(name) => {
                return Some([
                    format!("{file} has `{name}` on the lines {} and {at}", before.at),
                    "Keep one of them.".to_owned(),
                ]);
            }
            Some(_) => {}
            None => {
                fields.insert(name, Line { at, name, value });
            }
        }
    }
    let any = |group: &[Explained]| group.iter().any(|(name, ..)| fields.contains_key(name));
    // The lines of a group come together or not at all.
    let absent = |group: &[Explained]| -> Vec<Explained> {
        let absent = group.iter().filter(|(name, ..)| !fields.contains_key(name));
        absent
            .filter(|(name, ..)| *name != "sample")
            .copied()
            .collect()
    };
    let mut all = absent(&TRACE);
    let mut together = String::new();
    if any(&CALIBRATION) && !absent(&CALIBRATION).is_empty() {
        all.extend(absent(&CALIBRATION));
        together += " The five lines of a calibration go together.";
    }
    if any(&LOCATION) && !absent(&LOCATION).is_empty() {
        all.extend(absent(&LOCATION));
        together += " `probe_site` and `exposure_protocol` go together.";
    }
    let others: Vec<&Line> = fields.values().filter(|line| !known(line.name)).collect();
    let other = others.iter().min_by_key(|line| line.at);
    if !all.is_empty() {
        let typing = other.map_or_else(String::new, |line| {
            format!(
                ", and {} on line {} is not a line of a trace",
                called(line.name),
                line.at
            )
        });
        return Some([
            format!("{file} has no line for {}{typing}", listed(&all)),
            format!("Add lines like these: {}.{together} {HELP}", typed(&all)),
        ]);
    }
    let mut lines: Vec<&Line> = fields.values().filter(|line| known(line.name)).collect();
    lines.sort_by_key(|line| line.at);
    if let Some(found) = empty(file, &lines, of_a_trace()) {
        return Some(found);
    }
    for line in lines {
        let shape = |says: &str, more: &str| {
            let fix = format!("{} {more}", example(of_a_trace(), line.name));
            Some([format!("{}, which is {says}", line.quoted(file)), fix])
        };
        let is_bound = CALIBRATION[1..].iter().any(|(name, ..)| *name == line.name);
        if MEASURED.contains(&line.name) && !is_number(line.value) {
            return shape("not a plain number", PLAIN);
        }
        if is_bound && !is_range(line.value) {
            return shape("not a lower number, a comma and a higher number", PLAIN);
        }
        if is_unfit(line.value) {
            return Some([
                format!(
                    "{file} has a tab or more than {MAX_LABEL_BYTES} bytes in `{}` on line {}",
                    line.name, line.at
                ),
                "Say it in a few words, without tabs.".to_owned(),
            ]);
        }
        if line.name == "origin" && !WORDS[0].1.contains(&line.value) {
            return shape("neither declared-measurement nor synthetic-control", HELP);
        }
    }
    let other = other?;
    // Whoever writes `Sample=` or `point=` must not be told to take a reading out.
    let is_reading = !is_word(other.name)
        || other.name.to_lowercase().starts_with("sample")
        || is_pair(other.value);
    Some([
        format!(
            "{file} has {} on line {}, which is not a line of a trace",
            called(other.name),
            other.at
        ),
        if SCHEDULE.iter().any(|(name, ..)| *name == other.name) {
            "It belongs to the schedule of a panel. Take it out of the trace.".to_owned()
        } else if is_reading {
            format!(
                "If it is a reading, write `sample=0.002,2`: the separation in m, a comma and the force in N. If it is a note, put a # in front of it. {HELP}"
            )
        } else {
            format!("Take it out, or put a # in front of it to keep it as a comment. {HELP}")
        },
    ])
}

/// A refusal of the library that nothing here has foreseen. Its advice would be about another command.
pub(super) fn left_over(file: &str, refusal: Refusal) -> Refused {
    let refused = super::in_file(file, refusal);
    if refused.code == NO_SCHEDULE {
        Refused {
            fix: START.to_owned(),
            ..refused
        }
    } else {
        refused
    }
}

#[cfg(test)]
mod tests {
    use fchem_durability::tack_documents::panel::PanelDocuments;

    use super::*;

    /// The library refuses for reasons that nothing here foresees, and its advice is about probability laws.
    #[test]
    fn a_refusal_that_is_left_over_gets_the_advice_of_a_panel() {
        let refusal = PanelDocuments::new("").unwrap().evaluate().unwrap_err();
        assert!(
            refusal.next_actions.concat().contains("marginals"),
            "{refusal:?}"
        );
        let refused = left_over("plan.exposure", refusal);
        assert_eq!(
            (refused.code.as_str(), refused.fix.as_str()),
            (NO_SCHEDULE, START)
        );
        assert!(
            refused.what.starts_with("plan.exposure: "),
            "{}",
            refused.what
        );
    }

    #[test]
    fn long_values_are_shortened_only_if_the_difference_stays() {
        let [wet, dry] = ["wet", "dry"].map(|end| "µ".repeat(QUOTED) + end);
        assert_eq!(apart(&wet, &dry), [wet.clone(), dry]);
        assert_eq!(
            apart(&wet, "dry"),
            ["µ".repeat(QUOTED) + "…", "dry".to_owned()]
        );
    }

    #[test]
    fn a_long_list_of_names_is_cut() {
        let all: Vec<String> = (0..10).map(|n| n.to_string()).collect();
        let shown = |count: usize| names(all[..count].iter().map(String::as_str));
        assert_eq!(shown(NAMED), "0, 1, 2, 3, 4, 5, 6, 7");
        assert_eq!(shown(10), "0, 1, 2, 3, 4, 5, 6, 7 and 2 more");
    }
}

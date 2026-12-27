//! `fchem durability crossing`: how likely it is that a coated part has failed by a given time (plan §9.7).
//!
//! `fchem_durability` reads the document and calculates the probability or its bounds. This module checks what people
//! mistype, says in words what the event means, and names what would narrow the bounds.

use fchem_durability::cli::coating_crossing::CrossingQuestion;
use fchem_durability::crossing::{
    FailureEvent, FailureLaw, InspectionRule, MAX_CHECKPOINTS, MAX_PATHS,
};
use fchem_elements::codec::document_hash;
use fchem_elements::{Rational, RationalInterval, Refusal};
use fchem_rung_network::digits as shown;

use crate::decide::{down, exact, up};
use crate::envelope::{Outcome, Refused};
use crate::json;
use crate::sources::{Sources, unread};

pub(crate) const USAGE: &str = "fchem durability crossing FILE|-";

const UNDECLARED: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const MAX_BYTES: usize = 1 << 20;

/// The lines of a document: the name, the line as one types it, and what it says.
const LINES: [(&str, &str, &str); 16] = [
    (
        "population",
        "population=20 coated panels, lot 7",
        "which parts",
    ),
    (
        "exposure_protocol",
        "exposure_protocol=one week humid, one week dry",
        "what they went through",
    ),
    (
        "endpoint_contract",
        "endpoint_contract=PROT-TACK-01 work",
        "what was measured, and how",
    ),
    (
        "failure_definition",
        "failure_definition=work above 40 J/m2",
        "when a part counts as failed",
    ),
    (
        "law_source",
        "law_source=inspection sheet 12",
        "where the shares below come from",
    ),
    (
        "event",
        "event=first",
        "first: failed at any time; terminal: failed at the time asked about; persistent: failed for as long as dwell_s",
    ),
    (
        "dwell_s",
        "dwell_s=86400",
        "only for event=persistent; in seconds",
    ),
    (
        "rule",
        "rule=discrete",
        "discrete: only the inspections count; continuous: the time between them counts too",
    ),
    (
        "absorbing",
        "absorbing=false",
        "true: a part that has failed can never recover",
    ),
    (
        "times_s",
        "times_s=604800,1209600",
        "the inspections in order, in seconds since the exposure began",
    ),
    (
        "maximum_horizon_s",
        "maximum_horizon_s=1209600",
        "the end of the exposure, in seconds",
    ),
    (
        "horizon_s",
        "horizon_s=1209600",
        "the time you ask about, in seconds",
    ),
    (
        "law",
        "law=marginals",
        "marginals: with a probabilities line; weighted-inspections: with path lines",
    ),
    (
        "probabilities",
        "probabilities=0.1,0.1",
        "the share that had failed at each inspection",
    ),
    (
        "path",
        "path=0.81,00",
        "one line for each history: its share of the parts, then for each inspection 1 if failed and 0 if not",
    ),
    (
        "answer",
        "answer=point",
        "optional; refuses bounds, so that you get one number or nothing",
    ),
];

/// Lines with a fixed choice of words.
const WORDS: [(&str, &[&str]); 5] = [
    ("event", &["first", "terminal", "persistent"]),
    ("rule", &["discrete", "continuous"]),
    ("absorbing", &["true", "false"]),
    ("law", &["marginals", "weighted-inspections"]),
    ("answer", &["support", "point"]),
];

/// Lines that belong to one choice only.
const ONLY_WITH: [(&str, &str, &str); 3] = [
    ("dwell_s", "event", "persistent"),
    ("probabilities", "law", "marginals"),
    ("path", "law", "weighted-inspections"),
];

/// Lines in free words.
const LABELS: [&str; 5] = [
    "population",
    "exposure_protocol",
    "endpoint_contract",
    "failure_definition",
    "law_source",
];
const MAX_LABEL_BYTES: usize = 1024;

const START: &str = "To start a document, copy annex/fchem-durability/examples/inputs/tack-crossing.exposure. `fchem durability crossing --help` explains its lines.";
const NUMBERS: &str =
    "Write numbers like 0.1, 604800 or 1/3, without a unit, a percent sign or an exponent.";
const FROM_START: &str = "Times are in seconds since the exposure began: 7 days are 604800.";
const SHARES: &str = "A share is a number from 0 to 1: 7.5 % is 0.075, and 3 of 40 parts are 3/40.";
const RECOVERS: &str = "Set `absorbing=false` if a part can recover, as a tacky film can when it dries. If it cannot, check these values.";

const AS_GIVEN: &str = "The shares are taken from the document as they are. If they come from counted parts, their sampling error is not included: no failure among 10 parts does not mean a probability of 0.";
const NOT_CHECKED: &str =
    "Nothing here checks that the parts were exposed and inspected as the document says.";
const UNSEEN: &str =
    "Only the inspections count. A failure that came and went between two of them is not seen.";
const WIDE: &str = "The probability cannot lie outside these bounds, but part of the range between them may be impossible.";

fn help() -> String {
    let mut text =
        String::from("One name=value on each line. Lines that start with # are comments.\n\n");
    for (_, line, meaning) in LINES {
        text.push_str(&format!("{line:<48}{meaning}\n"));
    }
    format!("{{\"input_format\":{}}}", json::string(&text))
}

/// The lines of a document, without comments.
fn lines(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.trim(), value.trim()))
}

/// The value of the line `name=...`. An empty one counts as absent.
fn value<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    lines(text)
        .find(|(key, value)| *key == name && !value.is_empty())
        .map(|(_, value)| value)
}

/// Lines that are unknown, repeated, misspelt, out of place or absent. The reader would name only the first absent one,
/// and it cannot say why a line is out of place.
fn shape(file: &str, text: &str) -> Result<(), Refused> {
    let refuse =
        |what: String, fix: String| Err(Refused::typed(UNDECLARED, format!("{file} {what}"), fix));
    let stray = text.lines().position(|line| {
        let line = line.trim();
        !line.is_empty() && !line.starts_with('#') && !line.contains('=')
    });
    if let Some(at) = stray {
        return refuse(
            format!("has no equals sign on line {}", at + 1),
            "Each line is `name=value`. A comment starts with #.".to_owned(),
        );
    }
    let mut names: Vec<&str> = Vec::new();
    for (name, _) in lines(text) {
        if !LINES.iter().any(|(known, ..)| *known == name) {
            return refuse(
                format!("has a line `{name}`, which this command does not know"),
                START.to_owned(),
            );
        }
        if name != "path" && names.contains(&name) {
            return refuse(
                format!("has more than one line for `{name}`"),
                "Keep one of them.".to_owned(),
            );
        }
        names.push(name);
    }
    // The reader words these limits without naming the line.
    for name in LABELS {
        let label = value(text, name).unwrap_or_default();
        if label.len() > MAX_LABEL_BYTES || label.chars().any(char::is_control) {
            return refuse(
                format!("has a tab in `{name}`, or more than {MAX_LABEL_BYTES} bytes"),
                "Say it in a few words, without tabs.".to_owned(),
            );
        }
    }
    let inspections = value(text, "times_s").map_or(0, |times| times.split(',').count());
    if inspections > MAX_CHECKPOINTS {
        return refuse(
            format!("has {inspections} inspections, and {MAX_CHECKPOINTS} are the most"),
            "Leave out some inspections, with their shares or digits.".to_owned(),
        );
    }
    let paths = names.iter().filter(|name| **name == "path").count();
    if paths > MAX_PATHS {
        return refuse(
            format!("has {paths} `path` lines, and {MAX_PATHS} are the most"),
            "Histories with the same digits can share one line: add their shares.".to_owned(),
        );
    }
    for (name, words) in WORDS {
        if let Some(word) = value(text, name).filter(|word| !words.contains(word)) {
            return refuse(
                format!("has `{name}={word}`"),
                format!("`{name}` is one of: {}.", words.join(", ")),
            );
        }
    }
    let absent = |name: &str| value(text, name).is_none();
    for (name, choice, word) in ONLY_WITH {
        if let (true, Some(other)) = (names.contains(&name), value(text, choice))
            && other != word
        {
            return refuse(
                format!("has a line for `{name}`, which does not go with `{choice}={other}`"),
                format!("Take that line out, or use `{choice}={word}`."),
            );
        }
    }
    let needed = |name: &str| match ONLY_WITH.iter().find(|(only, ..)| *only == name) {
        Some((_, choice, word)) => value(text, choice) == Some(*word),
        None => name != "answer",
    };
    let missing: Vec<&str> = LINES
        .iter()
        .map(|(name, ..)| *name)
        .filter(|name| needed(name) && absent(name))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let named: Vec<String> = missing.iter().map(|name| format!("`{name}`")).collect();
    refuse(
        format!("does not say {}", named.join(", ")),
        format!("Add lines like these: {}. {START}", typed_as(&missing)),
    )
}

/// These lines as one types them, with their meaning.
fn typed_as(names: &[&str]) -> String {
    let lines = LINES.iter().filter(|(name, ..)| names.contains(name));
    let lines: Vec<String> = lines
        .map(|(_, line, meaning)| format!("`{line}` ({meaning})"))
        .collect();
    lines.join(", ")
}

/// A line that the reader refuses. Its reason names the line, and the advice shows how that one is typed.
fn unreadable(file: &str, refusal: Refusal) -> Refused {
    let refused = rounding_helps(refusal);
    let words = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    let named = LINES
        .iter()
        .map(|(name, ..)| *name)
        .find(|name| refused.what.split(words).any(|word| word == *name));
    let fix = match named {
        _ if refused.code != UNDECLARED => refused.fix,
        Some(name) => format!("The line looks like this: {}. {NUMBERS}", typed_as(&[name])),
        None => START.to_owned(),
    };
    Refused {
        what: format!("{file}: {}", refused.what),
        fix,
        ..refused
    }
}

fn rounding_helps(refusal: Refusal) -> Refused {
    let mut refused = Refused::from(refusal);
    if refused.code == "FCHEM-NUM-OVERFLOW" {
        refused.fix = "The numbers have too many digits for an exact calculation. Round them: six decimals are enough for a share.".to_owned();
    }
    refused
}

fn count(number: usize, name: &str) -> String {
    format!("{number} {name}{}", if number == 1 { "" } else { "s" })
}

/// Seconds, and days or hours if they come out even.
pub(crate) fn time(seconds: Rational) -> String {
    for (unit, length) in [("days", 86_400), ("hours", 3_600)] {
        if let Ok(count) = seconds.checked_div(Rational::integer(length))
            && count.denominator() == 1
            && count.numerator() > 1
        {
            return format!("{} s ({} {unit})", shown(seconds), shown(count));
        }
    }
    format!("{} s", shown(seconds))
}

/// The inspections that count: those up to the time asked about.
fn seen<'a>(question: &'a CrossingQuestion<'_>) -> &'a [Rational] {
    let times = &question.schedule.times_s;
    &times[..times.partition_point(|time| *time <= question.horizon_s)]
}

/// The last inspection that counts, if it stands for the time asked about: a part that never recovers is as it was
/// then, as far as anybody saw.
fn seen_last(question: &CrossingQuestion<'_>) -> Option<Rational> {
    let last = *seen(question).last()?;
    (question.schedule.absorbing && last < question.horizon_s).then_some(last)
}

/// What the library would refuse with one general advice, and two questions that it would answer with an empty zero.
fn check(question: &CrossingQuestion<'_>) -> Result<(), Refused> {
    let refuse = |what: String, fix: &str| Err(Refused::typed(UNDECLARED, what, fix));
    let (times, horizon) = (&question.schedule.times_s, question.horizon_s);
    let (end, absorbing) = (
        question.schedule.maximum_horizon_s,
        question.schedule.absorbing,
    );
    if let Some(pair) = times.windows(2).find(|pair| pair[0] >= pair[1]) {
        return refuse(
            format!(
                "`times_s` has {} s after {} s, and the inspections must be in order",
                shown(pair[1]),
                shown(pair[0])
            ),
            "List each inspection once, the earliest first. Put the shares or the digits of the paths in the same order.",
        );
    }
    let (first, last) = (times[0], times[times.len() - 1]);
    if first < Rational::ZERO || horizon < Rational::ZERO {
        let (name, early) = if first < Rational::ZERO {
            ("times_s", first)
        } else {
            ("horizon_s", horizon)
        };
        return refuse(
            format!("`{name}` has {} s, before the exposure began", shown(early)),
            FROM_START,
        );
    }
    if last > end {
        return refuse(
            format!(
                "the last inspection is at {}, after the end of the exposure at {} (`maximum_horizon_s`)",
                time(last),
                time(end)
            ),
            &format!(
                "`maximum_horizon_s` is at least the time of the last inspection: `maximum_horizon_s={}`.",
                shown(last)
            ),
        );
    }
    if horizon > end {
        return refuse(
            format!(
                "the question is about {}, and the exposure ends at {} (`maximum_horizon_s`)",
                time(horizon),
                time(end)
            ),
            &format!(
                "Ask about a time up to {}. The shares say nothing about a longer exposure. For that, parts have to be exposed for longer.",
                time(end)
            ),
        );
    }
    if let FailureEvent::Persistent { dwell_s } = question.event
        && dwell_s <= Rational::ZERO
    {
        return refuse(
            format!("`dwell_s` is {} s, and it must be above 0", shown(dwell_s)),
            "`dwell_s` says how long a failure has to last. If every failure counts, however short, use `event=first` and take the `dwell_s` line out.",
        );
    }
    // The other rule refuses this too, because no inspections up to the horizon span the dwell.
    if let FailureEvent::Persistent { dwell_s } = question.event
        && question.rule == InspectionRule::Continuous
        && dwell_s > horizon
    {
        return refuse(
            format!(
                "a failure that lasts {} does not fit into the time up to {}",
                time(dwell_s),
                time(horizon)
            ),
            &if dwell_s <= end {
                format!("Ask with `horizon_s={}` or later.", shown(dwell_s))
            } else if end.is_zero() {
                "The exposure has no length. Ask with `event=first` and take the `dwell_s` line out."
                    .to_owned()
            } else {
                format!(
                    "The exposure ends at {0}. Ask with `horizon_s={1}` and `dwell_s={1}` or less.",
                    time(end),
                    shown(end)
                )
            },
        );
    }
    match &question.schedule.law {
        FailureLaw::Marginals(shares) => {
            if shares.len() != times.len() {
                return refuse(
                    format!(
                        "`probabilities` has {}, and `times_s` has {}",
                        count(shares.len(), "value"),
                        times.len()
                    ),
                    "Give one share for each inspection, in the same order.",
                );
            }
            let mut both = shares.iter().zip(times);
            if let Some((share, at)) =
                both.find(|(p, _)| **p < Rational::ZERO || **p > Rational::ONE)
            {
                return refuse(
                    format!("the share at {} is {}", time(*at), shown(*share)),
                    SHARES,
                );
            }
            let falls = (1..shares.len()).find(|&i| shares[i] < shares[i - 1]);
            if let (true, Some(i)) = (absorbing, falls) {
                return refuse(
                    format!(
                        "the share falls from {} at {} to {} at {}, and `absorbing=true` says that no part recovers",
                        shown(shares[i - 1]),
                        time(times[i - 1]),
                        shown(shares[i]),
                        time(times[i])
                    ),
                    RECOVERS,
                );
            }
        }
        FailureLaw::WeightedInspections(paths) => {
            if question.rule == InspectionRule::Continuous {
                return refuse(
                    "the `path` lines show the parts at the inspections, and `rule=continuous` asks about the time between them too".to_owned(),
                    "Use `rule=discrete`. To ask about the time between the inspections, use `law=marginals` with a `probabilities` line. That gives bounds.",
                );
            }
            let mut sum = Rational::ZERO;
            for (i, path) in paths.iter().enumerate() {
                let number = i + 1;
                if path.failed.len() != times.len() {
                    return refuse(
                        format!(
                            "`path` line {number} has {}, and `times_s` has {}",
                            count(path.failed.len(), "digit"),
                            count(times.len(), "inspection")
                        ),
                        "After the share and a comma comes one digit for each inspection: 1 if the part had failed then, 0 if not.",
                    );
                }
                if path.weight <= Rational::ZERO || path.weight > Rational::ONE {
                    return refuse(
                        format!(
                            "the share in `path` line {number} is {}",
                            shown(path.weight)
                        ),
                        &format!("{SHARES} Leave out a history that no part had."),
                    );
                }
                let back = path
                    .failed
                    .windows(2)
                    .position(|pair| pair == [true, false]);
                if let (true, Some(at)) = (absorbing, back) {
                    return refuse(
                        format!(
                            "`path` line {number} recovers between {} and {}, and `absorbing=true` says that no part recovers",
                            time(times[at]),
                            time(times[at + 1])
                        ),
                        RECOVERS,
                    );
                }
                sum = sum.checked_add(path.weight).map_err(rounding_helps)?;
            }
            if sum != Rational::ONE {
                return refuse(
                    format!(
                        "the shares of the `path` lines add up to {}, not to 1",
                        shown(sum)
                    ),
                    "Every part has one history, so the shares must add up to 1 exactly. Is a history missing, or was a share rounded? 1/3 is exact, 0.333 is not.",
                );
            }
        }
    }
    if question.rule == InspectionRule::Continuous {
        return Ok(());
    }
    shows_anything(question)
}

/// The time from the first of these inspections to the last.
fn span(times: &[Rational]) -> Result<Rational, Refused> {
    match times {
        [first, .., last] => last.checked_sub(*first).map_err(rounding_helps),
        _ => Ok(Rational::ZERO),
    }
}

/// Without an inspection that could show the failure, the discrete rule gives 0, or 0 to 1 for `terminal` of parts that can
/// recover. That says nothing about the parts.
fn shows_anything(question: &CrossingQuestion<'_>) -> Result<(), Refused> {
    let (times, seen) = (&question.schedule.times_s, seen(question));
    let dwell = match question.event {
        FailureEvent::Persistent { dwell_s } => Some(dwell_s),
        _ => None,
    };
    let by = time(question.horizon_s);
    let what = match dwell {
        _ if seen.is_empty() => {
            format!("no part was inspected up to {by}, so nobody could have seen a failure by then")
        }
        Some(dwell) if span(seen)? < dwell => format!(
            "the inspections up to {by} span {}, so they cannot show a failure that lasts {}",
            time(span(seen)?),
            time(dwell)
        ),
        _ => return Ok(()),
    };
    // The first inspection at which the question has an answer.
    let mut enough = None;
    for (i, at) in times.iter().enumerate() {
        if span(&times[..=i])? >= dwell.unwrap_or(Rational::ZERO) {
            enough = Some(*at);
            break;
        }
    }
    let (all, last) = (span(times)?, times[times.len() - 1]);
    let fix = match enough {
        Some(at) => format!(
            "Ask about the inspection at {} or later: `horizon_s={}`.",
            time(at),
            shown(at)
        ),
        None if all.is_zero() => format!(
            "It takes two inspections to see that a failure lasts, and there is one. Ask with `event=first` and `horizon_s={}`, and take the `dwell_s` line out.",
            shown(last)
        ),
        None => format!(
            "All inspections together span {}. Ask with `dwell_s={}` or less and `horizon_s={}`.",
            time(all),
            shown(all),
            shown(last)
        ),
    };
    Err(Refused::typed(UNDECLARED, what, fix))
}

/// The event in words, with what the inspections cannot show.
fn event_means(question: &CrossingQuestion<'_>) -> String {
    let by = time(question.horizon_s);
    let discrete = question.rule == InspectionRule::Discrete;
    match question.event {
        FailureEvent::First if discrete => {
            format!("The part had failed at one inspection or more, up to and including {by}.")
        }
        FailureEvent::First => {
            format!("The part had failed at some moment up to {by}, also between two inspections.")
        }
        FailureEvent::Terminal => match seen_last(question) {
            Some(last) if discrete => format!(
                "The part had failed at the last inspection before {by}, which was at {}.",
                time(last)
            ),
            _ if question.schedule.absorbing => format!("The part had failed by {by}."),
            _ => format!(
                "The part is in the failed state at {by}. It does not count if it had failed earlier and recovered."
            ),
        },
        FailureEvent::Persistent { dwell_s } if discrete => format!(
            "The part had failed at consecutive inspections that span at least {}, up to and including {by}.",
            time(dwell_s)
        ),
        FailureEvent::Persistent { dwell_s } => format!(
            "The part had failed for at least {} without a break, up to {by}.",
            time(dwell_s)
        ),
    }
}

/// The question in words, because the three events are easily mixed up. With the discrete rule it is about what the
/// inspections found, and a part can be worse than that.
fn asked(question: &CrossingQuestion<'_>) -> String {
    let by = time(question.horizon_s);
    let discrete = question.rule == InspectionRule::Discrete;
    let what = match question.event {
        FailureEvent::First if discrete => {
            format!("had failed at one inspection or more, up to {by}")
        }
        FailureEvent::First => format!("has failed at least once by {by}"),
        FailureEvent::Terminal if discrete && seen_last(question).is_some() => {
            format!("had failed at the last inspection before {by}")
        }
        FailureEvent::Terminal => format!("is failed at {by}"),
        FailureEvent::Persistent { dwell_s } if discrete => format!(
            "had failed at consecutive inspections that span at least {}, up to {by}",
            time(dwell_s)
        ),
        FailureEvent::Persistent { dwell_s } => {
            format!("has failed for at least {} by {by}", time(dwell_s))
        }
    };
    format!("How likely is it that a part {what}?")
}

/// What would narrow the bounds.
fn next(question: &CrossingQuestion<'_>, bounds: RationalInterval) -> Result<String, Refused> {
    if bounds.lo() == bounds.hi() {
        return Ok("Nothing is open: the document fixes this probability.".to_owned());
    }
    let horizon = question.horizon_s;
    if question.schedule.absorbing {
        // Only the continuous rule leaves this open: the state at one moment between two inspections.
        let moment = match question.event {
            FailureEvent::Persistent { dwell_s } => {
                horizon.checked_sub(dwell_s).map_err(rounding_helps)?
            }
            _ => horizon,
        };
        return Ok(format!(
            "An inspection at {} would settle it.",
            time(moment)
        ));
    }
    // At the start of the exposure, both of these ask about that one moment.
    let one_moment = question.event == FailureEvent::Terminal
        || question.event == FailureEvent::First && horizon.is_zero();
    let alone = if shows_anything(question).is_ok() {
        ", or ask with `rule=discrete` about the inspections alone"
    } else {
        ""
    };
    Ok(match (question.event, question.rule) {
        _ if one_moment => format!(
            "Nobody inspected the parts at {}. An inspection then would settle it.",
            time(horizon)
        ),
        (FailureEvent::Persistent { .. }, InspectionRule::Discrete) => "When inspection windows overlap, the bounds can count the same failure twice. To calculate a single probability, give each part's history using `law=weighted-inspections` and a `path` line for each history.".to_owned(),
        (_, InspectionRule::Discrete) => "The shares do not say whether the same parts had failed each time. Follow every part through all inspections and give the histories: `law=weighted-inspections` with a `path` line for each. Then the answer is one number.".to_owned(),
        (FailureEvent::Persistent { .. }, InspectionRule::Continuous) => format!(
            "A part can recover between two inspections without anybody seeing it, so these bounds do not use the shares. Watch the parts without a break{alone}."
        ),
        (_, InspectionRule::Continuous) => format!(
            "A part can fail and recover between two inspections without anybody seeing it. More inspections cannot settle that. Watch the parts without a break{alone}."
        ),
    })
}

/// The share that had failed at each inspection.
fn shares(question: &CrossingQuestion<'_>) -> Result<Vec<Rational>, Refused> {
    let paths = match &question.schedule.law {
        FailureLaw::Marginals(shares) => return Ok(shares.clone()),
        FailureLaw::WeightedInspections(paths) => paths,
    };
    let mut shares = vec![Rational::ZERO; question.schedule.times_s.len()];
    for path in paths {
        for (share, _) in shares.iter_mut().zip(&path.failed).filter(|(_, f)| **f) {
            *share = share.checked_add(path.weight).map_err(rounding_helps)?;
        }
    }
    Ok(shares)
}

fn limitations(question: &CrossingQuestion<'_>, bounds: RationalInterval) -> Vec<String> {
    let mut limits = vec![
        format!(
            "This is no service life. It holds for the parts and the exposure that the document names, up to {}.",
            time(question.schedule.maximum_horizon_s)
        ),
        AS_GIVEN.to_owned(),
        NOT_CHECKED.to_owned(),
    ];
    let discrete = question.rule == InspectionRule::Discrete;
    let lasts_unseen = question.event != FailureEvent::Terminal;
    if discrete && lasts_unseen && !question.schedule.absorbing {
        limits.push(UNSEEN.to_owned());
    }
    // All other bounds are the narrowest that the shares allow.
    let lasting = matches!(question.event, FailureEvent::Persistent { .. });
    if lasting && !question.schedule.absorbing && bounds.lo() != bounds.hi() {
        limits.push(WIDE.to_owned());
    }
    limits
}

/// The document, or a refusal that names the command for another kind of file.
fn document<'a>(file: &str, sources: &'a Sources) -> Result<&'a str, Refused> {
    let text = sources
        .text(file)
        .map_err(|why| unread(file, &why, "Check the path."))?;
    if text.len() > MAX_BYTES {
        return Err(Refused::resource(
            "FCHEM-WK-BUDGET",
            format!("{file} is larger than 1 MiB"),
            "Use a smaller file.",
        ));
    }
    for (line, kind, command) in [
        (
            "visit",
            "a schedule of tack tests",
            "Run `fchem tack panel` with it and its traces. That counts the specimens.",
        ),
        (
            "sample",
            "the trace of one tack test",
            "Run `fchem tack trace` with it.",
        ),
    ] {
        if value(text, line).is_some() {
            return Err(Refused::usage(format!("{file} is {kind}"), command));
        }
    }
    Ok(text)
}

pub(crate) fn input_path(args: &[String]) -> Option<&str> {
    match args {
        [file] if file == "-" || !file.starts_with('-') => Some(file),
        _ => None,
    }
}

/// How likely it is that a part has failed by the time asked about.
pub(crate) fn crossing(args: &[String], sources: &Sources) -> Outcome {
    if matches!(args, [only] if matches!(only.as_str(), "--help" | "-h")) {
        return Ok(help());
    }
    let Some(file) = input_path(args) else {
        let stray = args.iter().find(|word| word.starts_with("--"));
        return Err(Refused::usage(
            stray.map_or_else(
                || "this command reads one document and nothing else".to_owned(),
                |option| format!("unknown option {option}"),
            ),
            format!("Usage: {USAGE}. {START}"),
        ));
    };
    let text = document(file, sources)?;
    shape(file, text)?;
    let question = CrossingQuestion::read(text).map_err(|refusal| unreadable(file, refusal))?;
    check(&question).map_err(|refused| Refused {
        what: format!("{file}: {}", refused.what),
        ..refused
    })?;
    let schedule = &question.schedule;
    let bounds = schedule
        .probability(question.event, question.rule, question.horizon_s)
        .map_err(rounding_helps)?;
    let next = next(&question, bounds)?;
    if question.one_value && bounds.lo() != bounds.hi() {
        return Err(Refused::typed(
            UNDECLARED,
            format!(
                "{file}: `answer=point` asks for one number. The calculated bounds put it between {} and {}",
                shown(bounds.lo()),
                shown(bounds.hi())
            ),
            format!("Leave out `answer=point` to get these bounds. {next}"),
        ));
    }
    let inspections = schedule.times_s.iter().zip(shares(&question)?);
    let inspections: Vec<String> = inspections
        .map(|(at, share)| {
            format!(
                "{{\"time_s\":{},\"by_horizon\":{},\"failed\":{}}}",
                exact(*at),
                *at <= question.horizon_s,
                exact(share)
            )
        })
        .collect();
    let limitations = limitations(&question, bounds);
    let limitations: Vec<&str> = limitations.iter().map(String::as_str).collect();
    Ok(format!(
        "{{\"schema\":\"fchem.durability-crossing.v1\",\"question\":{},\"failure_probability\":{{\"lo\":{},\"hi\":{},\"exact\":[{},{}]}},\"event\":{},\"event_means\":{},\"next\":{},\"horizon_s\":{},\"dwell_s\":{},\"rule\":{},\"absorbing\":{},\"law\":{},\"inspections\":[{}],\"maximum_horizon_s\":{},\"population\":{},\"exposure_protocol\":{},\"endpoint_contract\":{},\"failure_definition\":{},\"law_source\":{},\"document\":{{\"file\":{},\"blake3\":{}}},\"limitations\":{}}}",
        json::string(&asked(&question)),
        down(bounds.lo())?,
        up(bounds.hi())?,
        exact(bounds.lo()),
        exact(bounds.hi()),
        json::string(question.event.name()),
        json::string(&event_means(&question)),
        json::string(&next),
        exact(question.horizon_s),
        match question.event {
            FailureEvent::Persistent { dwell_s } => exact(dwell_s),
            _ => "null".to_owned(),
        },
        json::string(match question.rule {
            InspectionRule::Discrete => "discrete",
            InspectionRule::Continuous => "continuous",
        }),
        schedule.absorbing,
        json::string(match schedule.law {
            FailureLaw::Marginals(_) => "marginals",
            FailureLaw::WeightedInspections(_) => "weighted-inspections",
        }),
        inspections.join(","),
        exact(schedule.maximum_horizon_s),
        json::string(question.population),
        json::string(question.exposure_protocol),
        json::string(question.endpoint_contract),
        json::string(question.failure_definition),
        json::string(question.law_source),
        json::string(file),
        json::string(&format!("b3:{}", document_hash(text).to_hex())),
        json::strings(&limitations),
    ))
}

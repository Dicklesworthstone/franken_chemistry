//! fc-bd-001-eun0w: somebody writes a schedule for `fchem tack panel` with nothing but the help, and makes mistakes.
//!
//! Every refusal has to name what is wrong, and its advice has to lead to an answer. The tests follow the advice.

mod common;
mod run;

use std::path::{Path, PathBuf};

use fchem_cli::json::{self, Value};
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const PLAN: &str = "panel.exposure";
const SHIPPED: [(&str, &str); 4] = [
    (
        PLAN,
        include_str!("../../fchem-durability/examples/inputs/tack-panel/panel.exposure"),
    ),
    (
        "a-wet.tack",
        include_str!("../../fchem-durability/examples/inputs/tack-panel/a-wet.tack"),
    ),
    (
        "a-dry.tack",
        include_str!("../../fchem-durability/examples/inputs/tack-panel/a-dry.tack"),
    ),
    (
        "b-wet.tack",
        include_str!("../../fchem-durability/examples/inputs/tack-panel/b-wet.tack"),
    ),
];
const NO_SCHEDULE: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const OVERFLOW: &str = "FCHEM-NUM-OVERFLOW";
const UNDEFINED: &str = "FCHEM-PROT-EXTRACT-UNDEFINED";
const ABSENT: &str = "FCHEM-ID-MISSING-AXIS";

/// A schedule and its traces: names and contents, the schedule first.
#[derive(Clone)]
struct Panel(Vec<(String, String)>);

impl Panel {
    fn shipped() -> Self {
        Self(SHIPPED.map(|(n, t)| (n.to_owned(), t.to_owned())).into())
    }

    fn swap(&mut self, name: &str, old: &str, new: &str) {
        let (_, text) = self.0.iter_mut().find(|(n, _)| n == name).unwrap();
        assert_eq!(text.matches(old).count(), 1, "{old:?} in {name}");
        *text = text.replace(old, new);
    }

    fn text(&self, name: &str) -> String {
        let file = self.0.iter().find(|(n, _)| n == name);
        file.unwrap().1.clone()
    }

    fn folder(case: &str) -> PathBuf {
        let folder: String = case
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("panel-{folder}"))
    }

    /// What `fchem tack trace` says about one of the files that `ask` has written.
    fn alone(case: &str, name: &str) -> Ran {
        let file = Self::folder(case).join(name);
        fchem(&["tack", "trace", file.to_str().unwrap()])
    }

    /// Everything that an answer to these files must not claim is checked in `tests/tack.rs`.
    fn ask(&self, case: &str) -> Ran {
        let dir = Self::folder(case);
        std::fs::create_dir_all(&dir).unwrap();
        let mut args = vec!["tack".to_owned(), "panel".to_owned()];
        for (name, text) in &self.0 {
            let path = dir.join(name);
            std::fs::write(&path, text).unwrap();
            args.push(path.to_str().unwrap().to_owned());
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let ran = fchem(&args);
        let texts: Vec<&str> = self.0.iter().map(|(_, text)| text.as_str()).collect();
        common::Line {
            bead: "fc-bd-001-eun0w",
            stage: "tack",
            detail: format!("\"case\":{},\"exit\":{}", json::string(case), ran.exit),
            inputs: format!(
                "{{\"documents\":\"b3:{}\",\"seed\":0}}",
                document_hash(texts.join("\n--\n")).to_hex()
            ),
            outcome: "PASS",
            refusal: ran.text("refusal.code"),
            git_rev: ran.text("git_rev"),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        for word in ["marginal", "failure path", "failure event"] {
            assert!(!ran.line.contains(word), "{case}: {}", ran.line);
        }
        ran
    }
}

fn count(ran: &Ran) -> [String; 2] {
    ["above.lo", "above.hi"].map(|path| match ran.payload().at(path) {
        Some(Value::Number(text)) => text.clone(),
        _ => panic!("no {path}: {}", ran.line),
    })
}

/// A mistake, what the refusal has to say, and what somebody does who follows its advice.
struct Slip {
    case: &'static str,
    file: &'static str,
    old: &'static str,
    new: String,
    /// In the reason, and in the advice.
    says: [&'static str; 2],
    /// Replaces `new`. The words of the advice are in it wherever the advice gives a line to write.
    cure: String,
    /// A trace that the advice says to leave out.
    without: Option<&'static str>,
    code: &'static str,
}

fn slip(
    case: &'static str,
    file: &'static str,
    [old, new, cure]: [&'static str; 3],
    says: [&'static str; 2],
) -> Slip {
    Slip {
        case,
        file,
        old,
        new: new.to_owned(),
        says,
        cure: cure.to_owned(),
        without: None,
        code: NO_SCHEDULE,
    }
}

/// Make each mistake, look at the refusal, follow the advice and get an answer.
fn follow(slips: Vec<Slip>) {
    let mut lines = Vec::new();
    for slip in slips {
        let case = slip.case;
        let mut panel = Panel::shipped();
        panel.swap(slip.file, slip.old, &slip.new);
        let ran = panel.ask(case);
        assert_eq!(
            (ran.exit, ran.code()),
            (2, slip.code),
            "{case}: {}",
            ran.line
        );
        let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
        let [reason, advice] = slip.says;
        assert!(what.contains(slip.file), "{case}: {what}");
        assert!(what.contains(reason), "{case}: {what}");
        assert!(fix.contains(advice), "{case}: {fix}");
        // The code of the schedule means that the trace itself is right.
        if slip.file != PLAN && slip.code != NO_SCHEDULE {
            let alone = Panel::alone(case, slip.file);
            assert_eq!((alone.exit, alone.code()), (2, slip.code), "{case}");
            for path in ["refusal.what", "refusal.fix"] {
                assert_eq!(alone.text(path), ran.text(path), "{case}");
            }
        }
        lines.push(ran.line.clone());
        let mut panel = Panel::shipped();
        panel.swap(slip.file, slip.old, &slip.cure);
        if let Some(name) = slip.without {
            panel.0.retain(|(n, _)| n != name);
        }
        let ran = panel.ask(&format!("{case} cured"));
        assert_eq!(ran.exit, 0, "{case}: {fix} led to {}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// The lines that a help shows, by their names: the text of a line goes up to two spaces.
fn shown(verb: &str) -> Vec<(String, String)> {
    let help = fchem(&["tack", verb, "--help"]);
    let layout = help.text("payload.command_help.input_format");
    let lines = layout.unwrap_or_else(|| panic!("{}", help.line)).lines();
    let lines = lines.filter_map(|line| {
        let typed = line.split("  ").next()?;
        let (name, _) = typed.split_once('=')?;
        let is_name = name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'2');
        (is_name && !name.is_empty()).then(|| (name.to_owned(), typed.trim_end().to_owned()))
    });
    lines.collect()
}

/// Three coatings of my own, each pulled off wet, half dry and dry, in units of 0.1 N at the peak. The force falls back to
/// zero after 2 mm, so 1 N on 1 cm² is 10 J/m². The gain of the help is 0.99 to 1.01.
const PULLED: [[u32; 3]; 3] = [[31, 22, 9], [8, 20, 30], [21, 5, 25]];
const INSPECTED: [(u32, &str); 3] = [(604_800, "wet"), (648_000, "half dry"), (691_200, "dry")];
const LIMIT: f64 = 20.0;

/// Whether an event happened to a specimen that was above the limit at these inspections.
fn happened(event: &str, above: [bool; 3], dwell_s: u32) -> bool {
    match event {
        "first" => above.contains(&true),
        "terminal" => above[2],
        _ => (0..3).any(|from| {
            (from..3).any(|to| {
                above[from..=to].iter().all(|state| *state)
                    && INSPECTED[to].0 - INSPECTED[from].0 >= dwell_s
            })
        }),
    }
}

/// The files are written from the lines that the two helps show. Only the names and the values of the test differ.
#[test]
fn the_help_is_enough_to_write_a_panel() {
    let (schedule, trace) = (shown("panel"), shown("trace"));
    let written = |lines: &[(String, String)], name: &str| {
        let line = lines.iter().find(|(n, _)| n == name);
        line.unwrap_or_else(|| panic!("the help has no {name}"))
            .1
            .clone()
    };
    let mut lines = Vec::new();
    for (event, dwell_s) in [
        ("first", 0),
        ("terminal", 0),
        ("persistent", 43_200),
        ("persistent", 86_400),
    ] {
        let mut plan = String::new();
        // The panel's help shows the lines of a trace behind those of the schedule.
        let end = schedule
            .iter()
            .position(|(name, _)| name == "missing")
            .unwrap();
        for (name, line) in &schedule[..=end] {
            match name.as_str() {
                "event" => plan += &format!("event={event}\n"),
                "dwell_s" if dwell_s == 0 => {}
                "dwell_s" => plan += &format!("dwell_s={dwell_s}\n"),
                "horizon_s" => plan += "horizon_s=691200\n",
                "checkpoint" | "specimen" | "visit" | "missing" => {}
                _ => plan += &format!("{line}\n"),
            }
        }
        for (at, name) in INSPECTED {
            plan += &format!("checkpoint={at}|{name}\n");
        }
        let mut panel = Panel(Vec::new());
        let mut expected = [0, 0];
        for (unit, peaks) in ["A", "B", "C"].into_iter().zip(PULLED) {
            plan += &format!("specimen={unit}\n");
            let (mut low, mut high) = ([false; 3], [true; 3]);
            for (i, (peak, (_, at))) in peaks.into_iter().zip(INSPECTED).enumerate() {
                if (unit, at) == ("C", "half dry") {
                    plan += &format!("missing={unit}|{at}|film peeled off\n");
                    continue;
                }
                let source = format!("pull {unit}{i}");
                plan += &format!("visit={unit}|{at}|place {i}|{source}\n");
                let mut text = String::new();
                for (name, line) in &trace {
                    text += &match name.as_str() {
                        "specimen" => format!("specimen={unit}\n"),
                        "checkpoint" => format!("checkpoint={at}\n"),
                        "trace_source" => format!("trace_source={source}\n"),
                        "probe_site" => format!("probe_site=place {i}\n"),
                        "sample" => format!(
                            "sample=0,0\nsample=0.001,{}.{}\nsample=0.002,0\n",
                            peak / 10,
                            peak % 10
                        ),
                        _ => format!("{line}\n"),
                    };
                }
                panel.0.push((format!("{unit}{i}.tack"), text));
                let work = f64::from(peak);
                (low[i], high[i]) = (0.99 * work > LIMIT, 1.01 * work > LIMIT);
            }
            for (count, above) in expected.iter_mut().zip([low, high]) {
                *count += u32::from(happened(event, above, dwell_s));
            }
        }
        panel.0.insert(0, (PLAN.to_owned(), plan));
        let ran = panel.ask(&format!("from the help {event} {dwell_s}"));
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(
            count(&ran),
            expected.map(|n| n.to_string()),
            "{event}: {}",
            ran.line
        );
        // Seconds are easy to mistake, so the answer also gives the days.
        let means = ran.text("payload.event_means").unwrap();
        assert!(means.contains("691200 s (8 days)"), "{means}");
        if dwell_s > 0 {
            let lasts = format!("span at least {dwell_s} s ({} hours)", dwell_s / 3600);
            assert!(means.contains(&lasts), "{means}");
        }
        lines.push(ran.line);
    }
    assert_valid(&lines);
    // The panel's help shows what its traces need besides, in the words of the other help.
    let end = schedule
        .iter()
        .position(|(name, _)| name == "missing")
        .unwrap();
    let besides: Vec<&str> = schedule[end + 1..]
        .iter()
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(
        besides,
        [
            "calibration_source",
            "baseline_offset_n",
            "force_gain",
            "separation_gain",
            "area_support_m2",
            "probe_site",
            "exposure_protocol"
        ]
    );
    for name in besides {
        assert_eq!(written(&schedule[end + 1..], name), written(&trace, name));
    }
    assert_eq!(
        written(&trace, "exposure_protocol"),
        written(&schedule, "exposure_protocol")
    );
}

#[test]
fn a_line_that_no_schedule_has_is_named() {
    let unit = "unit=J/m2\n";
    follow(vec![
        slip(
            "no equals sign",
            PLAN,
            [unit, "unit J/m2\n", unit],
            ["no equals sign on line 8, behind `unit`", "`name=value`"],
        ),
        slip(
            "probabilities",
            PLAN,
            [unit, "unit=J/m2\nprobabilities=0.1,0.1\n", unit],
            ["`probabilities` on line 9, ", "`fchem tack panel --help`"],
        ),
        slip(
            "a line of a trace",
            PLAN,
            [unit, "unit=J/m2\nsubstrate=glass\n", unit],
            ["`substrate` on line 9, ", "Put it into the trace"],
        ),
        slip(
            "a line twice",
            PLAN,
            [unit, "unit=J/m2\nunit=Pa\n", unit],
            ["`unit` on the lines 8 and 9", "Keep one of them"],
        ),
        slip(
            "a line twice, once empty",
            PLAN,
            [unit, "unit=\nunit=J/m2\n", unit],
            ["`unit` on the lines 8 and 9", "Keep one of them"],
        ),
        slip(
            "a mark that no editor shows",
            PLAN,
            [
                "# Synthetic two",
                "\u{feff}# Synthetic two",
                "# Synthetic two",
            ],
            ["begins with a byte order mark", "without a byte order mark"],
        ),
        slip(
            "a tab",
            PLAN,
            [
                "synthetic panel limit",
                "synthetic\tpanel limit",
                "synthetic panel limit",
            ],
            [
                "a tab or more than 1024 bytes in `threshold_source` on line 9",
                "without tabs",
            ],
        ),
        Slip {
            new: format!("threshold_source={}\n", "long ".repeat(300)),
            ..slip(
                "a long label",
                PLAN,
                [
                    "threshold_source=synthetic panel limit\n",
                    "",
                    "threshold_source=sheet 4\n",
                ],
                [
                    "more than 1024 bytes in `threshold_source` on line 9",
                    "in a few words",
                ],
            )
        },
    ]);
}

#[test]
fn absent_lines_are_all_named_with_an_example() {
    follow(vec![
        slip(
            "persistent without its time",
            PLAN,
            [
                "event=first",
                "event=persistent",
                "event=persistent\ndwell_s=86400",
            ],
            ["no line for `dwell_s`", "`dwell_s=86400`"],
        ),
        slip(
            "an empty line",
            PLAN,
            [
                "threshold_source=synthetic panel limit",
                "threshold_source=",
                "threshold_source=sheet 4",
            ],
            [
                "no value for `threshold_source` (line 9)",
                "`threshold_source=test plan 4`",
            ],
        ),
        slip(
            "an empty line that no schedule needs",
            PLAN,
            ["event=first", "event=first\ndwell_s=", "event=first"],
            ["no value for `dwell_s` (line 11)", "take that line out"],
        ),
    ]);
    // Without anything in it, all lines are named at once, except the two that not every schedule needs.
    let mut panel = Panel::shipped();
    panel.0[0].1 = "# nothing yet\n".to_owned();
    let ran = panel.ask("an empty schedule");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    let schedule = shown("panel");
    let end = schedule
        .iter()
        .position(|(name, _)| name == "missing")
        .unwrap();
    for (name, line) in &schedule[..=end] {
        let needed = !["dwell_s", "missing"].contains(&name.as_str());
        assert_eq!(
            what.contains(&format!("`{name}`")),
            needed,
            "{name}: {what}"
        );
        assert_eq!(fix.contains(&format!("`{line}`")), needed, "{line}: {fix}");
    }
    // One absent line, put back as the advice shows it, with the time of the last inspection.
    let mut panel = Panel::shipped();
    panel.swap(PLAN, "horizon_s=20\n", "");
    let ran = panel.ask("no horizon");
    assert_eq!((ran.exit, ran.code()), (2, NO_SCHEDULE), "{}", ran.line);
    assert!(
        ran.text("refusal.what")
            .unwrap()
            .contains("no line for `horizon_s`")
    );
    assert!(
        ran.text("refusal.fix")
            .unwrap()
            .contains("`horizon_s=604800` (the time of the last inspection")
    );
    panel.0[0].1 += "horizon_s=20\n";
    assert_eq!(panel.ask("no horizon cured").exit, 0);
}

#[test]
fn a_wrong_word_is_answered_with_the_right_ones() {
    follow(vec![
        slip(
            "event",
            PLAN,
            ["event=first", "event=ever", "event=first"],
            [
                "`event=ever` on line 10",
                "`event` is one of: first, terminal, persistent. ",
            ],
        ),
        slip(
            "origin",
            PLAN,
            [
                "origin=synthetic-control",
                "origin=made up",
                "origin=synthetic-control",
            ],
            [
                "`origin=made up` on line 5",
                "declared-measurement, synthetic-control",
            ],
        ),
        slip(
            "endpoint",
            PLAN,
            [
                "endpoint=probe_tack_work",
                "endpoint=work",
                "endpoint=probe_tack_work",
            ],
            [
                "`endpoint=work` on line 6",
                "probe_tack_work, probe_tack_max_stress",
            ],
        ),
        slip(
            "a time for an event without one",
            PLAN,
            [
                "event=first",
                "event=first\ndwell_s=10",
                "event=persistent\ndwell_s=10",
            ],
            ["`dwell_s=10` on line 11", "write `event=persistent`"],
        ),
        slip(
            "stress in the unit of work",
            PLAN,
            [
                "endpoint=probe_tack_work\nthreshold=20\nunit=J/m2",
                "endpoint=probe_tack_max_stress\nthreshold=20000\nunit=J/m2",
                "endpoint=probe_tack_max_stress\nthreshold=20000\nunit=Pa",
            ],
            ["`unit=J/m2` on line 8", "Write `unit=Pa`"],
        ),
        slip(
            "work in the unit of stress",
            PLAN,
            ["unit=J/m2", "unit=Pa", "unit=J/m2"],
            ["`probe_tack_work` is in J/m2", "Write `unit=J/m2`"],
        ),
    ]);
}

#[test]
fn a_number_with_a_unit_is_given_back_without_it() {
    let limit = |case, typed: &'static str, cure: &'static str, advice| {
        slip(
            case,
            PLAN,
            ["threshold=20\n", typed, cure],
            ["is not a plain number", advice],
        )
    };
    follow(vec![
        limit(
            "a unit",
            "threshold=20 J/m2\n",
            "threshold=20\n",
            "Write `threshold=20`.",
        ),
        limit(
            "another unit",
            "threshold=25 mJ/m²\n",
            "threshold=0.025\n",
            "Write `threshold=0.025`.",
        ),
        limit(
            "a comma",
            "threshold=20,5\n",
            "threshold=20.5\n",
            "Write `threshold=20.5`.",
        ),
        // A comma ahead of three digits can also separate thousands, and Pa is no unit of work.
        limit(
            "three digits",
            "threshold=20,500\n",
            "threshold=20.5\n",
            "The line looks like this: `threshold=20`",
        ),
        limit(
            "a unit of stress",
            "threshold=2 kPa\n",
            "threshold=20\n",
            "The line looks like this: `threshold=20`",
        ),
        limit(
            "an exponent",
            "threshold=2e1\n",
            "threshold=20\n",
            "The line looks like this: `threshold=20`",
        ),
        slip(
            "stress in kilopascals",
            PLAN,
            [
                "endpoint=probe_tack_work\nthreshold=20\nunit=J/m2",
                "endpoint=probe_tack_max_stress\nthreshold=25.5 kPa\nunit=Pa",
                "endpoint=probe_tack_max_stress\nthreshold=25500\nunit=Pa",
            ],
            ["`threshold=25.5 kPa` on line 7", "Write `threshold=25500`."],
        ),
        slip(
            "a limit below zero",
            PLAN,
            ["threshold=20\n", "threshold=-20\n", "threshold=20\n"],
            ["a limit is not below zero", "`threshold=20`"],
        ),
        Slip {
            code: OVERFLOW,
            ..slip(
                "too many digits",
                PLAN,
                [
                    "threshold=20\n",
                    "threshold=20.0000000000000000000000000000000000000000000001\n",
                    "threshold=20\n",
                ],
                ["`threshold=20.0000", "Round the number."],
            )
        },
    ]);
}

/// Somebody types every time in days or hours. Each refusal gives the line to write instead.
#[test]
fn times_with_a_unit_are_given_back_in_seconds() {
    let mut panel = Panel::shipped();
    for (old, new) in [
        ("checkpoint=10|wet", "checkpoint=1 week|wet"),
        ("checkpoint=20|dry", "checkpoint=7.5d|dry"),
        ("horizon_s=20", "horizon_s=180 h"),
        ("event=first", "event=persistent\ndwell_s=720 min"),
    ] {
        panel.swap(PLAN, old, new);
    }
    let mut written = Vec::new();
    let ran = loop {
        let ran = panel.ask("times with a unit");
        if ran.exit == 0 {
            break ran;
        }
        assert!(written.len() < 4, "{}", ran.line);
        let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
        let between = |text: &str, before: &str| {
            let (_, rest) = text.split_once(before).unwrap_or_else(|| panic!("{text}"));
            rest.split_once('`').unwrap().0.to_owned()
        };
        let (wrong, right) = (between(what, "has `"), between(fix, "Write `"));
        panel.swap(PLAN, &wrong, &right);
        written.push(right);
    };
    assert_eq!(
        written,
        [
            "checkpoint=604800|wet",
            "checkpoint=648000|dry",
            "dwell_s=43200",
            "horizon_s=648000"
        ]
    );
    let means = ran.text("payload.event_means").unwrap();
    assert!(means.contains("648000 s (180 hours)"), "{means}");
}

#[test]
fn times_must_fit_the_exposure_and_the_question() {
    follow(vec![
        slip(
            "the name first",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=wet|10",
                "checkpoint=10|wet",
            ],
            [
                "The name stands ahead of the time",
                "Write `checkpoint=10|wet`",
            ],
        ),
        // The name is a number, and the time has a unit. They are not in the wrong order.
        slip(
            "a number for a name",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=10 s|1",
                "checkpoint=10|wet",
            ],
            [
                "10 s is not a plain number",
                "If 10 s is the time, write `checkpoint=10|1`. If it is the name, write `checkpoint=1|10 s`.",
            ],
        ),
        slip(
            "the time as a name ahead of the time",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=10 s|10",
                "checkpoint=10|wet",
            ],
            [
                "The name stands ahead of the time",
                "Write `checkpoint=10|10 s`",
            ],
        ),
        slip(
            "an exponent ahead of a number",
            PLAN,
            ["checkpoint=10|wet", "checkpoint=1e1|1", "checkpoint=10|wet"],
            [
                "1e1 is not a plain number",
                "If 1e1 is the time, write the seconds as a plain number",
            ],
        ),
        slip(
            "thousands and a unit",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=1,000 s|1",
                "checkpoint=10|wet",
            ],
            [
                "1,000 s is not a plain number",
                "If 1,000 s is the time, write the seconds as a plain number",
            ],
        ),
        slip(
            "a unit that nobody knows",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=10 secs|1",
                "checkpoint=10|wet",
            ],
            [
                "10 secs is not a plain number",
                "write the seconds as a plain number: 7 days are 604800. If it is the name, write `checkpoint=1|10 secs`.",
            ],
        ),
        slip(
            "a number for a name behind thousands",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=1,000|1",
                "checkpoint=10|wet",
            ],
            [
                "1,000 is not a plain number",
                "If 1,000 is the time, write the seconds as a plain number",
            ],
        ),
        slip(
            "out of order",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=30|wet",
                "checkpoint=15|wet",
            ],
            [
                "`wet` at 30 s, and after it `dry` at 20 s",
                "in the order of time",
            ],
        ),
        slip(
            "two at one time",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=20|wet",
                "checkpoint=15|wet",
            ],
            [
                "`wet` at 20 s, and after it `dry` at 20 s",
                "at a later time than the one ahead of it",
            ],
        ),
        slip(
            "ahead of the exposure",
            PLAN,
            [
                "checkpoint=10|wet",
                "checkpoint=-10|wet",
                "checkpoint=0|wet",
            ],
            ["`wet` at -10 s, before the exposure began", "which is 0"],
        ),
        slip(
            "between two inspections",
            PLAN,
            ["horizon_s=20", "horizon_s=15", "horizon_s=10"],
            [
                "no inspection is at 15 s",
                "`horizon_s=10` (wet), `horizon_s=20` (dry)",
            ],
        ),
        slip(
            "a time of no length",
            PLAN,
            ["event=first", "event=persistent\ndwell_s=0", "event=first"],
            [
                "a stretch of time is longer than zero",
                "write `event=first` and take the `dwell_s` line out",
            ],
        ),
    ]);
}

/// Somebody types the horizon in days beside inspections in seconds, or has more inspections than a sentence can list.
#[test]
fn a_horizon_that_fits_in_days_is_recognised() {
    let mut panel = Panel::shipped();
    for (old, new) in [
        ("checkpoint=10|wet", "checkpoint=604800|wet"),
        ("checkpoint=20|dry", "checkpoint=1209600|dry"),
        ("horizon_s=20", "horizon_s=14"),
    ] {
        panel.swap(PLAN, old, new);
    }
    let ran = panel.ask("a horizon in days");
    let fix = ran.text("refusal.fix").unwrap();
    assert!(
        fix.starts_with("If 14 is in days, write `horizon_s=1209600` (dry). Write the time"),
        "{fix}"
    );
    panel.swap(PLAN, "horizon_s=14", "horizon_s=1209600");
    assert_eq!(panel.ask("a horizon in days cured").exit, 0);

    let mut panel = Panel::shipped();
    let more: String = (21..31)
        .map(|at| format!("checkpoint={at}|at {at}\n"))
        .collect();
    panel.0[0].1 += &more;
    panel.swap(PLAN, "horizon_s=20", "horizon_s=99");
    let ran = panel.ask("a horizon behind many inspections");
    let fix = ran.text("refusal.fix").unwrap();
    assert!(
        fix.contains("counts: `horizon_s=23` (at 23), `horizon_s=24` (at 24), "),
        "{fix}"
    );
    assert!(
        fix.ends_with("`horizon_s=30` (at 30). There are 4 more ahead of these."),
        "{fix}"
    );
}

/// Tabs beside the bars line the columns up. They belong to no name.
#[test]
fn columns_can_be_lined_up_with_tabs() {
    let mut panel = Panel::shipped();
    for (old, new) in [
        ("checkpoint=10|wet", "checkpoint=10\t|\twet"),
        (
            "visit=A|dry|right|A/dry",
            "visit=A\t|\tdry\t|\tright\t|\tA/dry",
        ),
        ("missing=B|dry|", "missing=B\t|\tdry\t|\t"),
    ] {
        panel.swap(PLAN, old, new);
    }
    let ran = panel.ask("columns with tabs");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
    panel.swap(PLAN, "checkpoint=10\t|\twet", "checkpoint=10|w\tet");
    let ran = panel.ask("a tab in a name");
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("a tab or more"), "{what}");
}

#[test]
fn names_and_visits_must_fit_each_other() {
    let gone = "missing=B|dry|post-drying acquisition unavailable\n";
    follow(vec![
        slip(
            "a part is missing",
            PLAN,
            [
                "visit=A|dry|right|A/dry",
                "visit=A|dry|A/dry",
                "visit=A|dry|right|A/dry",
            ],
            [
                "on line 17. It has 3 of the 4 parts",
                "`visit=A|wet|left|pull 1` (one line for each pull-off",
            ],
        ),
        slip(
            "a part is empty",
            PLAN,
            [
                "visit=A|dry|right|A/dry",
                "visit=A|dry||A/dry",
                "visit=A|dry|right|A/dry",
            ],
            ["on line 17. Part 3 is empty", "place on the specimen"],
        ),
        slip(
            "a specimen without a line",
            PLAN,
            ["specimen=B\n", "# B\n", "specimen=B\n"],
            [
                "`B` on line 18, and no `specimen` line has that name",
                "names A. Correct the name, or add a `specimen` line",
            ],
        ),
        slip(
            "an inspection with a typing error",
            PLAN,
            ["visit=B|wet|left", "visit=B|wett|left", "visit=B|wet|left"],
            [
                "`wett` on line 18, and no `checkpoint` line has that name",
                "names wet, dry.",
            ],
        ),
        slip(
            "a specimen without a name",
            PLAN,
            ["specimen=B\n", "specimen=\nspecimen=B\n", "specimen=B\n"],
            ["a specimen without a name on line 15", "`specimen=A`"],
        ),
        slip(
            "a specimen twice",
            PLAN,
            ["specimen=B\n", "specimen=B\nspecimen=A\n", "specimen=B\n"],
            [
                "the same specimen on the lines 14 and 16",
                "Keep one of them",
            ],
        ),
        slip(
            "an inspection twice",
            PLAN,
            [
                "checkpoint=20|dry\n",
                "checkpoint=20|dry\ncheckpoint=30|dry\n",
                "checkpoint=20|dry\n",
            ],
            [
                "inspections with the same name on the lines 13 and 14",
                "a name of its own",
            ],
        ),
        slip(
            "a visit without a word about it",
            PLAN,
            [gone, "# B dry\n", "missing=B|dry|REASON\n"],
            [
                "no line about specimen `B` at the inspection `dry`",
                "write `missing=B|dry|REASON`",
            ],
        ),
        slip(
            "a visit twice",
            PLAN,
            [
                "missing=B|dry",
                "missing=B|wet|broken\nmissing=B|dry",
                "missing=B|dry",
            ],
            [
                "the same specimen and inspection on the lines 18 and 19",
                "One of the lines says that there was no pull-off",
            ],
        ),
        slip(
            "a trace twice",
            PLAN,
            [
                "visit=A|dry|right|A/dry",
                "visit=A|dry|right|A/wet",
                "visit=A|dry|right|A/dry",
            ],
            [
                "the same trace on the lines 16 and 17",
                "a trace of its own",
            ],
        ),
        Slip {
            without: Some("a-dry.tack"),
            ..slip(
                "a place twice",
                PLAN,
                [
                    "visit=A|dry|right|A/dry",
                    "visit=A|dry|left|A/dry",
                    "missing=A|dry|second pull at one place",
                ],
                [
                    "the same specimen and the same place on the lines 16 and 17",
                    "leave its trace out and write `missing=A|dry|second pull at one place` instead of line 17",
                ],
            )
        },
        slip(
            "a pull-off that was made and was not",
            PLAN,
            [
                "visit=B|wet|left|B/wet",
                "missing=B|wet|broken\nvisit=B|wet|left|B/wet",
                "visit=B|wet|left|B/wet",
            ],
            [
                "the same specimen and inspection on the lines 18 and 19",
                "One of the lines says that there was no pull-off. Take out the line that is not true.",
            ],
        ),
        slip(
            "two reasons",
            PLAN,
            [
                "missing=B|dry|post-drying acquisition unavailable",
                "missing=B|dry|broken\nmissing=B|dry|late",
                "missing=B|dry|late",
            ],
            [
                "the same specimen and inspection on the lines 19 and 20",
                "Keep one of them.",
            ],
        ),
        slip(
            "a bar in a name",
            "b-wet.tack",
            [
                "trace_source=B/wet",
                "trace_source=B|wet",
                "trace_source=B/wet",
            ],
            [
                "`trace_source=B|wet`, and in a panel a name cannot have a bar",
                "Write the name without a bar",
            ],
        ),
        // The later pull-off is the one at the later inspection, wherever its line stands.
        Slip {
            without: Some("a-dry.tack"),
            ..slip(
                "a place twice, the later line first",
                PLAN,
                [
                    "visit=A|wet|left|A/wet\nvisit=A|dry|right|A/dry",
                    "visit=A|dry|left|A/dry\nvisit=A|wet|left|A/wet",
                    "missing=A|dry|second pull at one place\nvisit=A|wet|left|A/wet",
                ],
                [
                    "the same specimen and the same place on the lines 16 and 17",
                    "write `missing=A|dry|second pull at one place` instead of line 16",
                ],
            )
        },
    ]);
    // More visits than the library takes: 17 specimens at each of 256 inspections.
    let mut panel = Panel::shipped();
    let many: String = (30..284)
        .map(|at| format!("checkpoint={at}|at {at}\n"))
        .collect();
    let units: String = (0..15).map(|unit| format!("specimen={unit}\n")).collect();
    panel.0[0].1 += &(many + &units);
    let ran = panel.ask("too many");
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("17 specimens and 256 inspections"), "{what}");
    assert!(
        ran.text("refusal.fix")
            .unwrap()
            .contains("add up the counts")
    );
    panel.0[0].1 += "checkpoint=284|at 284\n";
    let ran = panel.ask("too many inspections");
    let fix = ran.text("refusal.fix").unwrap();
    assert!(
        fix.starts_with("Put fewer inspections into one panel"),
        "{fix}"
    );
    // A line to copy has the whole name, however long it is.
    let long = "coating of the second batch ".repeat(4);
    let mut panel = Panel::shipped();
    panel.0[0].1 += &format!("specimen={long}\nmissing={}|wet|late\n", long.trim());
    let ran = panel.ask("a long name");
    let fix = ran.text("refusal.fix").unwrap();
    let instead = format!("missing={}|dry|REASON", long.trim());
    assert!(fix.contains(&format!("write `{instead}`")), "{fix}");
    panel.0[0].1 += &instead;
    assert_eq!(panel.ask("a long name cured").exit, 0);
    let mut panel = Panel::shipped();
    for (_, text) in &mut panel.0 {
        for word in ["specimen=", "visit="] {
            *text = text.replace(&format!("{word}A"), &format!("{word}{}", long.trim()));
        }
    }
    panel.swap("a-dry.tack", "contact_time_s=2", "contact_time_s=3");
    let ran = panel.ask("a long name in another way");
    let fix = ran.text("refusal.fix").unwrap();
    let instead = format!("`missing={}|dry|measured in another way`", long.trim());
    assert!(fix.contains(&instead), "{fix}");
}

/// A second pull-off of one specimen at one inspection. There is a way out, whichever of the two lines goes first.
#[test]
fn a_second_pull_off_at_one_inspection_is_left_out() {
    let mut panel = Panel::shipped();
    let second = panel
        .text("a-wet.tack")
        .replace("A/wet", "A/wet 2")
        .replace("probe_site=left", "probe_site=middle");
    panel.0.push(("a-wet-2.tack".to_owned(), second));
    let line = "visit=A|wet|left|A/wet\n";
    panel.swap(PLAN, line, &format!("{line}visit=A|wet|middle|A/wet 2\n"));
    let ran = panel.ask("two pull-offs");
    let fix = ran.text("refusal.fix").unwrap();
    for says in [
        "one pull-off for each specimen and inspection. Keep one line, and leave the trace of the other one out",
        "Do not choose by the values",
    ] {
        assert!(fix.contains(says), "{fix}");
    }
    // Only the line is taken out, and the file is still there.
    panel.swap(PLAN, "visit=A|wet|middle|A/wet 2\n", "");
    let ran = panel.ask("two pull-offs and one line");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(
        what.contains("a-wet-2.tack has `trace_source=A/wet 2`"),
        "{what}"
    );
    assert!(
        fix.contains("If it is a second pull-off, leave the file out."),
        "{fix}"
    );
    panel.0.pop();
    let ran = panel.ask("two pull-offs cured");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
}

/// The slips of a schedule, made in a trace. A reading is never repeated.
#[test]
fn a_slip_in_a_trace_is_shown_with_its_line() {
    let trace = |case, code, [old, new, cure]: [&'static str; 3], says| Slip {
        code,
        ..slip(case, "b-wet.tack", [old, new, cure], says)
    };
    let warm = "temperature_k=298\n";
    let glass = "substrate=glass\n";
    let source = "calibration_source=synthetic shared force calibration\n";
    let gain = "force_gain=1,2\n";
    follow(vec![
        trace(
            "a trace with degrees",
            UNDEFINED,
            [warm, "temperature_k=25 °C\n", "temperature_k=298\n"],
            [
                "`temperature_k=25 °C` on line 19, which is not a plain number",
                "`temperature_k=298.15` (in kelvin; 25 °C is 298.15)",
            ],
        ),
        trace(
            "a trace without an equals sign",
            UNDEFINED,
            [glass, "substrate glass\n", glass],
            ["no equals sign on line 22", "Each line is `name=value`"],
        ),
        trace(
            "a trace with a note",
            UNDEFINED,
            [
                glass,
                "substrate=glass\noperator=me\n",
                "substrate=glass\n# operator=me\n",
            ],
            [
                "`operator` on line 23, which is not a line of a trace",
                "put a # in front of it",
            ],
        ),
        // A reading under another name must not be taken out.
        trace(
            "a trace with a large letter",
            UNDEFINED,
            ["sample=0.001,2\n", "Sample=0.001,2\n", "sample=0.001,2\n"],
            [
                "`Sample` on line 25, which is not a line of a trace",
                "If it is a reading, write `sample=0.002,2`",
            ],
        ),
        trace(
            "a trace with points",
            UNDEFINED,
            [
                "sample=0,0\nsample=0.001,2\nsample=0.002,0\n",
                "point=0,0\npoint=0.001,2\npoint=0.002,0\n",
                "sample=0,0\nsample=0.001,2\nsample=0.002,0\n",
            ],
            [
                "`point` on line 24, which is not a line of a trace",
                "If it is a reading, write `sample=0.002,2`",
            ],
        ),
        trace(
            "a trace with a tab",
            ABSENT,
            [glass, "substrate=glass\tplate\n", glass],
            [
                "a tab or more than 1024 bytes in `substrate` on line 22",
                "without tabs",
            ],
        ),
        trace(
            "a trace without a word about residue",
            ABSENT,
            ["residue=unknown\n", "residue=\n", "residue=unknown\n"],
            [
                "no value for `residue` (line 12)",
                "Write, for example, `residue=",
            ],
        ),
        trace(
            "a reading behind another line",
            UNDEFINED,
            [
                "contamination=clean\nsample=0,0\n",
                "contamination=clean sample=0,0\n",
                "contamination=clean\nsample=0,0\n",
            ],
            [
                "a `sample` behind something else on line 23",
                "Put it on a line of its own",
            ],
        ),
        trace(
            "a reading behind a comment",
            UNDEFINED,
            [
                "sample=0.001,2\n",
                "# the peak sample=0.001,2\n",
                "# the peak\nsample=0.001,2\n",
            ],
            [
                "a `sample` behind a comment on line 25",
                "Put it on a line of its own",
            ],
        ),
        trace(
            "a comment that looks like a reading",
            UNDEFINED,
            [
                "sample=0,0\n",
                "# as for sample 12,3\nsample=0,0\n",
                "# as for sample 12 3\nsample=0,0\n",
            ],
            [
                "a `sample` behind a comment on line 24",
                "If these two numbers are no reading, write them without the comma",
            ],
        ),
        trace(
            "a trace with a line of the schedule",
            UNDEFINED,
            [glass, "substrate=glass\nthreshold=20\n", glass],
            ["`threshold` on line 23", "It belongs to the schedule"],
        ),
        trace(
            "a trace with a line twice",
            UNDEFINED,
            [glass, "substrate=glass\nsubstrate=steel\n", glass],
            ["`substrate` on the lines 22 and 23", "Keep one of them"],
        ),
        trace(
            "a trace with another origin",
            UNDEFINED,
            [
                "origin=synthetic-control",
                "origin=measured",
                "origin=synthetic-control",
            ],
            ["`origin=measured` on line 2", "synthetic-control: made up"],
        ),
        trace(
            "a trace without two lines",
            ABSENT,
            [
                "probe_material=steel\nprobe_geometry=10 mm square flat punch\n",
                "",
                "probe_material=steel\nprobe_geometry=10 mm square flat punch\n",
            ],
            [
                "no line for `probe_material`, `probe_geometry`",
                "`probe_material=steel`, `probe_geometry=flat punch, 10 mm square` (shape and size)",
            ],
        ),
        trace(
            "a trace with a typing error",
            ABSENT,
            [glass, "substrat=glass\n", glass],
            [
                "no line for `substrate`, and `substrat` on line 22 is not a line of a trace",
                "`substrate=glass` (what is under the film)",
            ],
        ),
        trace(
            "a trace with an empty line",
            UNDEFINED,
            [warm, "temperature_k=\n", warm],
            [
                "no value for `temperature_k` (line 19)",
                "`temperature_k=298.15`",
            ],
        ),
        trace(
            "bounds without their source",
            UNDEFINED,
            [source, "", source],
            [
                "no line for `calibration_source`",
                "The five lines of a calibration go together",
            ],
        ),
        trace(
            "bounds without one of them",
            ABSENT,
            [gain, "", gain],
            [
                "no line for `force_gain`",
                "The five lines of a calibration go together",
            ],
        ),
        trace(
            "a place without its exposure",
            UNDEFINED,
            [
                "exposure_protocol=synthetic wet exposure followed by drying\n",
                "",
                "exposure_protocol=synthetic wet exposure followed by drying\n",
            ],
            [
                "no line for `exposure_protocol`",
                "`probe_site` and `exposure_protocol` go together",
            ],
        ),
        trace(
            "bounds the wrong way round",
            UNDEFINED,
            [gain, "force_gain=2,1\n", gain],
            [
                "`force_gain=2,1` on line 29, which is not a lower number, a comma and a higher number",
                "`force_gain=0.99,1.01`",
            ],
        ),
        trace(
            "a mark at the start of a trace",
            UNDEFINED,
            [
                "# Synthetic triangular",
                "\u{feff}# Synthetic triangular",
                "# Synthetic triangular",
            ],
            ["begins with a byte order mark", "without a byte order mark"],
        ),
    ]);
    // A reading must not come back, also if it stands where a name belongs.
    for (typed, reason) in [
        ("sample 0.0012345,2.3456\n", "no equals sign on line 25"),
        ("0.0012345=2.3456\n", "has something on line 25, which"),
        (
            "sample 0.0012345=2.3456\n",
            "has something on line 25, which",
        ),
        (
            "0.0012345=2.3456\n0.0012345=2.3456\n",
            "has something on line 25, which",
        ),
        (
            "surface=new sample = 0.0012345,2.3456\n",
            "a `sample` behind something else on line 25",
        ),
        (
            "surface=newsample=0.0012345,2.3456\n",
            "a `sample` behind something else on line 25",
        ),
        (
            "surface=new Sample 0.0012345 m,2.3456 N\n",
            "a `sample` behind something else on line 25",
        ),
        (
            "sample=0.001,2sample=0.0012345,2.3456\n",
            "a `sample` behind something else on line 25",
        ),
        (
            "surface=new sample 0.0012345, 2.3456\n",
            "a `sample` behind something else on line 25",
        ),
        (
            "# sample=0.001,2 sample=0.0012345,2.3456\n",
            "a `sample` behind a comment on line 25",
        ),
        (
            "\u{feff}sample=0.0012345,2.3456\n",
            "a `sample` behind something else on line 25",
        ),
    ] {
        let mut one = Panel::shipped();
        one.swap("b-wet.tack", "sample=0.001,2\n", typed);
        let ran = one.ask("a reading in a wrong line");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(reason), "{what}");
        for reading in ["0.0012345", "2.3456"] {
            assert!(!ran.line.contains(reading), "{}", ran.line);
        }
    }
    // Somebody names the raw record of a machine where the schedule belongs.
    for (raw, reason) in [
        ("0.0012345,2.3456\n", "no equals sign on line 1"),
        ("sample 0.0012345,2.3456\n", "no equals sign on line 1"),
        ("0.0012345=2.3456\n", "has something on line 1, which"),
        (
            "sample 0.0012345=2.3456\n",
            "has something on line 1, which",
        ),
        ("specimen=B sample=0.0012345,2.3456\n", "a `sample` behind"),
        (
            "specimen B 0.0012345 2.3456\n",
            "no equals sign on line 1, behind `specimen`",
        ),
        ("\u{feff}sample=0.0012345,2.3456\n", "a byte order mark"),
    ] {
        let mut one = Panel::shipped();
        one.0[0].1 = raw.to_owned();
        let ran = one.ask("a record for a schedule");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(reason), "{what}");
        for reading in ["0.0012345", "2.3456"] {
            assert!(!ran.line.contains(reading), "{}", ran.line);
        }
    }
}

/// A text can have the word and a number. Only a reading may not stand there.
#[test]
fn a_description_may_have_the_word_sample() {
    let mut panel = Panel::shipped();
    let source = "threshold_source=synthetic panel limit";
    panel.swap(
        PLAN,
        source,
        "# wet: sample=0.0005,9\nthreshold_source=mean of sample 3,4 and 7; pulls per sample=3, 5 specimens",
    );
    for name in ["a-wet.tack", "a-dry.tack", "b-wet.tack"] {
        panel.swap(
            name,
            "substrate=glass\n",
            "substrate=glass (Sample 12, 3 mm; sample=12, lot 4; per sample=3, 10 s apart), sample 10,5 mm wide\n",
        );
        // The descriptions end their lines too. A reading that was left out on purpose is no lost one.
        panel.swap(
            name,
            "contamination=clean\n",
            "contamination=clean, as sample 17,2024-12-03\n# sample=0.0005,9\n# # sample=0.0006,9\n",
        );
    }
    let ran = panel.ask("the word in a description");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
}

/// A certificate says by how much the readings are wrong: a zero of 0.01 to 0.03 N and a factor of 1.02 to 1.03. The
/// readings take the middle of each, as the advice says. The bounds of the work stay the ones of the certificate.
///
/// The corrected force is the factor times the reading above the zero. For a triangle of 2 N over 2 mm on 1 cm² and a zero
/// of z, the part above the zero is 2 - z high and (2 - z) mm wide, so the work is factor * 5 (2 - z)² J/m².
#[test]
fn a_certificate_beside_one_and_zero_can_be_used() {
    let bounds = |ran: &Ran| {
        let Some(Value::Array(visits)) = ran.payload().at("visits") else {
            panic!("{}", ran.line)
        };
        let wet = visits.iter().find(|visit| {
            let is = |path, name| visit.at(path).and_then(Value::as_str) == Some(name);
            is("specimen", "B") && is("checkpoint", "wet")
        });
        ["lo", "hi"].map(|end| match wet.and_then(|visit| visit.at(end)) {
            Some(Value::Number(text)) => text.parse::<f64>().unwrap(),
            _ => panic!("no {end}: {}", ran.line),
        })
    };
    let file = "b-wet.tack";
    let refused = |panel: &Panel, case: &str, what: &str, fix: &str| {
        for ran in [panel.ask(case), Panel::alone(case, file)] {
            assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
            let [reason, advice] =
                ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
            assert!(reason.contains(what), "{reason}");
            assert!(advice.contains(fix), "{advice}");
        }
    };
    let mut panel = Panel::shipped();
    panel.swap(file, "baseline_offset_n=0,0", "baseline_offset_n=0.01,0.03");
    panel.swap(file, "force_gain=1,2", "force_gain=1.02,1.03");
    refused(
        &panel,
        "a zero that is off",
        "`baseline_offset_n=0.01,0.03`, and 0 is not between them",
        "Subtract 0.02 from the force of every `sample` line, and write `baseline_offset_n=-0.01,0.01`. The first and the last sample then have to be at -0.01 N or below.",
    );
    panel.swap(
        file,
        "baseline_offset_n=0.01,0.03",
        "baseline_offset_n=-0.01,0.01",
    );
    let samples = "sample=0,0\nsample=0.001,2\nsample=0.002,0\n";
    // The last sentence of the advice. The factor is not looked at here.
    for (end, exit) in [("-0.01", 0), ("-0.009", 2)] {
        let mut ends = panel.clone();
        ends.swap(file, "force_gain=1.02,1.03", "force_gain=1,2");
        let level = format!("sample=0,{end}\nsample=0.001,1.98\nsample=0.002,{end}\n");
        ends.swap(file, samples, &level);
        let ran = ends.ask("the ends of a certificate");
        assert_eq!(ran.exit, exit, "{end}: {}", ran.line);
    }
    let level = "sample=0,-0.02\nsample=0.001,1.98\nsample=0.002,-0.02\n";
    panel.swap(file, samples, level);
    refused(
        &panel,
        "a factor that is off",
        "`force_gain=1.02,1.03`, and 1 is not between them",
        "`force_gain` is what a reading has to be multiplied by: 1.02 adds 2 % to it, and 0.98 takes 2 % off. If it can be off by 1 % either way, write `force_gain=0.99,1.01`. If your two numbers are such factors, multiply the force of every `sample` line and both numbers of `baseline_offset_n` by 1.025, and write `force_gain=0.995121,1.004879`.",
    );
    panel.swap(file, "force_gain=1.02,1.03", "force_gain=0.995121,1.004879");
    panel.swap(
        file,
        "baseline_offset_n=-0.01,0.01",
        "baseline_offset_n=-0.01025,0.01025",
    );
    panel.swap(
        file,
        level,
        "sample=0,-0.0205\nsample=0.001,2.0295\nsample=0.002,-0.0205\n",
    );
    let ran = panel.ask("a certificate that is used");
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let work = |factor: f64, zero: f64| factor * 5.0 * (2.0 - zero).powi(2);
    let right = [work(1.02, 0.03), work(1.03, 0.01)];
    let [lo, hi] = bounds(&ran);
    assert!(lo <= right[0] && right[0] - lo < 1e-4, "{lo} {right:?}");
    assert!(hi >= right[1] && hi - right[1] < 1e-4, "{hi} {right:?}");

    // Other ways to write a certificate. Nobody can tell 2 % to 3 % from a factor of 2 to 3.
    for (old, new, what, fix) in [
        (
            "force_gain=1,2",
            "force_gain=99,101",
            "`force_gain=99,101`, and 1 is not between them",
            "If it can be off by 1 % either way, write `force_gain=0.99,1.01`.",
        ),
        (
            "force_gain=1,2",
            "force_gain=2,3",
            "`force_gain=2,3`, and 1 is not between them",
            "1.02 adds 2 % to it, and 0.98 takes 2 % off. If it can be off by 1 % either way, write `force_gain=0.99,1.01`. If your two numbers are such factors, multiply the force of every `sample` line and both numbers of `baseline_offset_n` by 2.5, and write `force_gain=0.8,1.2`.",
        ),
        (
            "force_gain=1,2",
            "force_gain=-0.01,0.01",
            "`force_gain=-0.01,0.01`, and a factor is larger than 0",
            "is what a reading has to be multiplied by: 1.02 adds 2 % to it",
        ),
        (
            "force_gain=1,2",
            "force_gain=1000,1000",
            "`force_gain=1000,1000`, and 1 is not between them",
            "by 1000, and write `force_gain=1,1`.",
        ),
        (
            "separation_gain=1,1",
            "separation_gain=1.1,1.3",
            "`separation_gain=1.1,1.3`, and 1 is not between them",
            "multiply the separation of every `sample` line by 1.2, and write",
        ),
        (
            "baseline_offset_n=0,0",
            "baseline_offset_n=-0.03,-0.01",
            "`baseline_offset_n=-0.03,-0.01`, and 0 is not between them",
            "Add 0.02 to the force of every `sample` line, and write `baseline_offset_n=-0.01,0.01`.",
        ),
        (
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=1,1",
            "`area_support_m2=1,1`, and `original_area_m2=0.0001` is not between them",
            "Check both lines. `area_support_m2` is the smallest and the largest area that the contact can have, in m2: 1 cm2 is 0.0001. If `original_area_m2` is right and exact, write `area_support_m2=0.0001,0.0001`.",
        ),
        (
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0,0.0002",
            "`area_support_m2=0,0.0002`, and an area is larger than 0",
            "the smallest and the largest area that the contact can have",
        ),
    ] {
        let mut panel = Panel::shipped();
        panel.swap(file, old, new);
        refused(&panel, new, what, fix);
    }
}

#[test]
fn a_trace_that_differs_from_its_visit_is_shown_with_both_values() {
    let differs = |case, old: &'static str, new: &'static str, reason, advice| {
        slip(case, "a-dry.tack", [old, new, old], [reason, advice])
    };
    follow(vec![
        differs(
            "another name of the trace",
            "trace_source=A/dry",
            "trace_source=pull 2",
            "`trace_source=pull 2`, and line 17 of",
            "write the same name in both",
        ),
        differs(
            "another specimen",
            "specimen=A",
            "specimen=B",
            "`specimen=B`, and line 17 of",
            "Correct the one that is wrong",
        ),
        differs(
            "another inspection",
            "checkpoint=dry",
            "checkpoint=wet",
            "`checkpoint=wet`, and line 17 of",
            "Correct the one that is wrong",
        ),
        differs(
            "another place",
            "probe_site=right",
            "probe_site=middle",
            "`probe_site=middle`, and line 17 of",
            "Correct the one that is wrong",
        ),
        differs(
            "another origin",
            "origin=synthetic-control",
            "origin=declared-measurement",
            "`origin=declared-measurement`, and ",
            "synthetic-control if they are made up",
        ),
        differs(
            "another exposure",
            "exposure_protocol=synthetic wet exposure followed by drying",
            "exposure_protocol=wet, then dry",
            "`exposure_protocol=wet, then dry`, and ",
            "write it in the same words",
        ),
        differs(
            "another probe",
            "probe_material=steel",
            "probe_material=Steel",
            "`probe_material=Steel`, and ",
            "Correct the value if it is wrong",
        ),
    ]);
    // A real difference of the method: the visit counts as missing.
    let mut panel = Panel::shipped();
    panel.swap("b-wet.tack", "contact_time_s=2", "contact_time_s=3");
    let ran = panel.ask("another contact time");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(what.contains("`contact_time_s=3`, and "), "{what}");
    assert!(what.contains("a-wet.tack has `contact_time_s=2`"), "{what}");
    let instead = "missing=B|wet|measured in another way";
    assert!(
        fix.contains(&format!("`{instead}` instead of line 18")),
        "{fix}"
    );
    panel.swap(PLAN, "visit=B|wet|left|B/wet", instead);
    panel.0.retain(|(name, _)| name != "b-wet.tack");
    let ran = panel.ask("another contact time cured");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
    // If the first trace is the odd one, it is the one to leave out.
    let mut panel = Panel::shipped();
    panel.swap("a-wet.tack", "contact_time_s=2", "contact_time_s=3");
    let ran = panel.ask("the first contact time");
    let fix = ran.text("refusal.fix").unwrap();
    let instead = "missing=A|wet|measured in another way";
    assert!(
        fix.contains(&format!("a-wet.tack write `{instead}` instead of line 16")),
        "{fix}"
    );
    panel.swap(PLAN, "visit=A|wet|left|A/wet", instead);
    panel.0.retain(|(name, _)| name != "a-wet.tack");
    let ran = panel.ask("the first contact time cured");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["0", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
}

#[test]
fn every_planned_trace_must_come_and_no_other() {
    // A planned trace is not on the command line.
    let mut panel = Panel::shipped();
    panel.0.retain(|(name, _)| name != "a-dry.tack");
    let ran = panel.ask("a trace is absent");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(
        what.contains("specimen `A` at `dry` on line 17, and no file has its `trace_source=A/dry`"),
        "{what}"
    );
    assert!(
        fix.contains("write `missing=A|dry|REASON` instead of that line"),
        "{fix}"
    );
    panel.swap(PLAN, "visit=A|dry|right|A/dry", "missing=A|dry|REASON");
    let ran = panel.ask("a trace is absent cured");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );

    // B was pulled off dry after all: 0.5 N, which is 5 to 10 J/m².
    let mut panel = Panel::shipped();
    let late = panel.text("a-dry.tack");
    let late = late
        .replace("specimen=A", "specimen=B")
        .replace("A/dry", "B/dry");
    let late = late.replace("sample=0.001,1\n", "sample=0.001,0.5\n");
    panel.0.push(("b-dry.tack".to_owned(), late));
    let ran = panel.ask("a trace too many");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(
        what.contains("b-dry.tack is a pull-off of specimen `B` at `dry`, and line 19 of"),
        "{what}"
    );
    let instead = "visit=B|dry|right|B/dry";
    assert!(
        fix.contains(&format!("Write `{instead}` instead of that line")),
        "{fix}"
    );
    panel.swap(
        PLAN,
        "missing=B|dry|post-drying acquisition unavailable",
        instead,
    );
    let ran = panel.ask("a trace too many cured");
    assert_eq!(ran.exit, 0, "{}", ran.line);

    // A specimen that the schedule does not have.
    let other = panel
        .text("b-dry.tack")
        .replace("specimen=B", "specimen=C")
        .replace("B/dry", "C/dry");
    panel.0.push(("c-dry.tack".to_owned(), other));
    let ran = panel.ask("a specimen too many");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(what.contains("specimen `C` at `dry`, and "), "{what}");
    assert!(what.ends_with("has no line about it"), "{what}");
    assert!(
        fix.contains("the specimens A, B and the inspections wet, dry"),
        "{fix}"
    );
    panel.0.pop();

    // One file twice.
    let again = ("again.tack".to_owned(), panel.text("a-wet.tack"));
    panel.0.push(again);
    let ran = panel.ask("a trace given twice");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(what.contains("a-wet.tack and "), "{what}");
    assert!(
        what.contains("again.tack have the same `trace_source=A/wet`"),
        "{what}"
    );
    assert!(
        fix.starts_with("If this is one pull-off, name one file."),
        "{fix}"
    );
    panel.0.pop();
    assert_eq!(panel.ask("a trace given once").exit, 0);
}

#[test]
fn a_trace_without_its_bounds_or_its_place_gets_the_lines_to_add() {
    let bounds = "calibration_source=synthetic shared force calibration\nbaseline_offset_n=0,0\nforce_gain=1,2\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001";
    let mut panel = Panel::shipped();
    panel.swap("b-wet.tack", bounds, "");
    let ran = panel.ask("no bounds");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(
        what.contains("b-wet.tack has no bounds of the calibration"),
        "{what}"
    );
    // Every line that the advice shows, put into the trace.
    let shown = fix.split('`').skip(1).step_by(2).take(5);
    let shown: Vec<String> = shown.map(|line| format!("{line}\n")).collect();
    let (_, trace) = panel
        .0
        .iter_mut()
        .find(|(name, _)| name == "b-wet.tack")
        .unwrap();
    *trace += &format!("\n{}", shown.concat());
    let ran = panel.ask("no bounds cured");
    // 2 N give 20 J/m² and the gain of the advice is 0.99 to 1.01, so it stays open whether B was above 20.
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
    // The area of this trace is named, since the bounds must have it between them.
    assert!(
        fix.contains("write `area_support_m2=0.0001,0.0001`"),
        "{fix}"
    );

    let place = "exposure_protocol=synthetic wet exposure followed by drying\nprobe_site=right\n";
    let mut panel = Panel::shipped();
    for (name, text) in &mut panel.0 {
        assert_eq!(
            text.matches("origin=synthetic-control").count(),
            1,
            "{name}"
        );
        *text = text.replace("origin=synthetic-control", "origin=declared-measurement");
    }
    panel.swap("a-dry.tack", place, "");
    let ran = panel.ask("no place");
    let [what, fix] = ["refusal.what", "refusal.fix"].map(|path| ran.text(path).unwrap());
    assert!(
        what.contains("a-dry.tack does not say at which place"),
        "{what}"
    );
    assert!(fix.contains("if they are true"), "{fix}");
    let shown = fix.split('`').skip(1).step_by(2).take(2);
    let shown: Vec<String> = shown.map(|line| format!("{line}\n")).collect();
    let (_, trace) = panel
        .0
        .iter_mut()
        .find(|(name, _)| name == "a-dry.tack")
        .unwrap();
    *trace += &format!("\n{}", shown.concat());
    let ran = panel.ask("no place cured");
    assert_eq!(
        (ran.exit, count(&ran)),
        (0, ["1", "2"].map(str::to_owned)),
        "{}",
        ran.line
    );
}

/// "To start a panel of your own, copy these."
#[test]
fn the_guide_names_files_that_a_panel_takes() {
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let (_, section) = guide.split_once("\n### Read a tack test\n").unwrap();
    let section = section.split_once("\n### ").unwrap().0;
    let words = section.split_whitespace().collect::<Vec<_>>().join(" ");
    for says in [
        "For a panel of your own copy `tack-panel/panel.exposure`, and `tack-panel/a-wet.tack` for each pull-off.",
        "`fchem tack trace --help` and `fchem tack panel --help` explain the lines",
        "7 days are 604800",
        "Write `origin=declared-measurement` into the schedule and each trace, and the bounds of your own certificate into each trace",
    ] {
        assert!(words.contains(says), "{says}: {words}");
    }
}

#[test]
fn scientific_number_slips_and_extreme_factors_keep_line_and_positive_advice() {
    let file = "b-wet.tack";
    let mut said = Vec::new();
    for (case, old, new, what) in [
        (
            "reversed scientific area bounds",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=2e-4,1e-4",
            "`area_support_m2=2e-4,1e-4` on line 31, which is not a lower number, a comma and a higher number",
        ),
        (
            "out of range scientific exponent",
            "original_area_m2=1/10000",
            "original_area_m2=1e31",
            "`original_area_m2=1e31` on line 9, which is not a plain number",
        ),
        (
            "fraction with scientific exponent",
            "original_area_m2=1/10000",
            "original_area_m2=1/2e3",
            "`original_area_m2=1/2e3` on line 9, which is not a plain number",
        ),
    ] {
        let mut panel = Panel::shipped();
        panel.swap(file, old, new);
        for ran in [panel.ask(case), Panel::alone(case, file)] {
            assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{case}: {}", ran.line);
            let reason = ran.text("refusal.what").unwrap();
            assert!(reason.contains(what), "{case}: {reason}");
            said.push(ran.line);
        }
    }

    // Extreme off-centre gain whose lo/midpoint floors to 0 at six decimals must suggest a positive exact bound.
    let mut panel = Panel::shipped();
    panel.swap(file, "force_gain=1,2", "force_gain=0.0000001,0.5");
    for ran in [
        panel.ask("extreme off-centre gain"),
        Panel::alone("extreme off-centre gain", file),
    ] {
        assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
        let fix = ran.text("refusal.fix").unwrap();
        assert!(
            fix.contains("by 0.25000005, and write `force_gain=2/5000001,2`.")
                && !fix.contains("force_gain=0,"),
            "{fix}"
        );
        said.push(ran.line);
    }
    panel.swap(file, "force_gain=0.0000001,0.5", "force_gain=2/5000001,2");
    panel.swap(file, "sample=0.001,2", "sample=0.001,0.5000001");
    let cured = panel.ask("extreme off-centre gain cured");
    assert_eq!(cured.exit, 0, "{}", cured.line);
    said.push(cured.line);

    assert_valid(&said);
}

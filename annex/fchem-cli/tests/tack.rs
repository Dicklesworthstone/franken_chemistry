//! FW-82.02: `fchem tack trace` and `fchem tack panel` through the binary. Every trace is synthetic.
//!
//! The expected numbers were worked out by hand. A gives 30 to 60 J/m² wet and 10 to 20 dry, B 20 to 40 wet, the limit
//! is 20, and the dry visit of B is missing.

mod common;
mod run;

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fchem_cli::json::{self, Value};
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const SINGLE: &str = include_str!("../../fchem-durability/examples/inputs/withdrawal.tack");
const PANEL: &str =
    include_str!("../../fchem-durability/examples/inputs/tack-panel/panel.exposure");
const TRACES: [(&str, &str); 3] = [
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

const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";
const NO_SCHEDULE: &str = "FCHEM-DUR-PATH-LAW-UNDECLARED";
const UNDEFINED: &str = "FCHEM-PROT-EXTRACT-UNDEFINED";
const NO_LIMIT: &str = "FCHEM-GYM-THRESHOLD-UNSET";
const TOO_LARGE: &str = "FCHEM-WK-BUDGET";
const LIFETIME: &str = "data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req";

/// An empty directory of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tack-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn save(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// `text` with the one `old` replaced.
fn swap(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replace(old, new)
}

/// A schedule and its traces on disk.
struct Panel {
    dir: PathBuf,
    /// Contents by name, the schedule first.
    files: Vec<(&'static str, String)>,
}

impl Panel {
    fn new(name: &str) -> Self {
        let traces = TRACES.map(|(name, text)| (name, text.to_owned()));
        Self {
            dir: scratch(name),
            files: [("panel.exposure", PANEL.to_owned())]
                .into_iter()
                .chain(traces)
                .collect(),
        }
    }

    fn edit(mut self, name: &str, old: &str, new: &str) -> Self {
        let file = self.files.iter_mut().find(|(n, _)| *n == name).unwrap();
        file.1 = swap(&file.1, old, new);
        self
    }

    fn paths(&self) -> Vec<String> {
        let paths = self.files.iter();
        paths
            .map(|(name, text)| save(&self.dir, name, text))
            .collect()
    }

    fn ask(&self) -> Ran {
        let paths = self.paths();
        let paths = paths.iter().map(String::as_str);
        tack("panel", &paths.collect::<Vec<_>>())
    }

    /// What identifies the inputs in a log line.
    fn digest(&self) -> String {
        let texts: Vec<&str> = self.files.iter().map(|(_, text)| text.as_str()).collect();
        document_hash(texts.join("\n--\n")).to_hex()
    }
}

fn tack(verb: &str, args: &[&str]) -> Ran {
    fchem(&[&["tack", verb], args].concat())
}

/// One plan §56.0 log line, printed before its assertion.
fn check(case: &str, inputs: &str, expected: &str, actual: &str, ran: &Ran) {
    common::Line {
        bead: "FW-82.02",
        stage: "tack",
        detail: format!(
            "\"case\":{},\"expected\":{},\"actual\":{},\"exit\":{}",
            json::string(case),
            json::string(expected),
            json::string(actual),
            ran.exit
        ),
        inputs: format!("{{\"documents\":\"b3:{inputs}\",\"seed\":0}}"),
        outcome: if expected == actual { "PASS" } else { "FAIL" },
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
    assert_eq!(expected, actual, "{case}: {}", ran.line);
}

/// What no answer may claim, whatever its documents say.
fn claims_nothing_more(ran: &Ran) {
    let envelope = &ran.envelope;
    let none = Some(&Value::Null);
    assert_eq!(envelope.get("admitted"), Some(&Value::Bool(false)));
    assert_eq!(envelope.get("grants"), Some(&Value::Array(Vec::new())));
    assert_eq!(envelope.get("writes_to_chemdb"), Some(&Value::Bool(false)));
    if ran.exit == 0 {
        assert_eq!(ran.text("claim_class"), Some("NoClaim"));
        assert_eq!(envelope.at("passport.authority.admitted"), none);
        assert_eq!(ran.text("payload.product_verdict"), Some("Indeterminate"));
        assert!(ran.line.contains("ThresholdUnset{instrumental-tack-limit}"));
    } else {
        assert_eq!(ran.text("claim_class"), Some("Refused"));
        assert_eq!(envelope.get("passport"), none);
    }
}

fn list<'a>(ran: &'a Ran, path: &str) -> &'a [Value] {
    let found = ran.payload().at(path).and_then(Value::as_array);
    found.unwrap_or_else(|| panic!("no {path} in {}", ran.line))
}

/// The named fields of each record of a list, as `a b c; d e f`.
fn rows(ran: &Ran, path: &str, keys: &[&str]) -> String {
    let word = |item: &Value, key: &str| match item.get(key) {
        Some(Value::Text(text) | Value::Number(text)) => text.clone(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => "none".to_owned(),
    };
    let line = |item: &Value| {
        let words: Vec<String> = keys.iter().map(|key| word(item, key)).collect();
        words.join(" ")
    };
    let lines: Vec<String> = list(ran, path).iter().map(line).collect();
    lines.join("; ")
}

/// The lowest and highest count, then the visits that leave it open.
fn counted(ran: &Ran) -> String {
    let number = |path: &str| match ran.payload().at(path) {
        Some(Value::Number(text)) => text.clone(),
        _ => panic!("no {path} in {}", ran.line),
    };
    let open = rows(
        ran,
        "open",
        &["specimen", "checkpoint", "if_clear", "if_above"],
    );
    format!(
        "{} to {} of {} | {open}",
        number("above.lo"),
        number("above.hi"),
        number("planned_specimens")
    )
}

/// The payload without the names and digests of its files.
fn findings(ran: &Ran) -> Vec<(String, Value)> {
    let Value::Object(fields) = ran.payload() else {
        panic!("{}", ran.line);
    };
    let kept = fields.iter().filter(|(key, _)| key != "documents");
    kept.cloned().collect()
}

/// What a person sees in a terminal.
fn table(verb: &str, args: &[String]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["tack", verb])
        .args(args)
        .args(["--format", "table"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn one_trace_gives_its_peak_and_its_work() {
    let dir = scratch("trace");
    let file = save(&dir, "plain.tack", SINGLE);
    let plain = tack("trace", &[&file]);
    let values = |ran: &Ran| {
        let text = |path: &str| ran.text(path).unwrap_or("none").to_owned();
        format!(
            "{} Pa, {} J/m2",
            text("payload.exact.max_stress_pa"),
            text("payload.exact.work_j_m2")
        )
    };
    let digest = document_hash(SINGLE).to_hex();
    check(
        "one trace",
        &digest,
        "20000 Pa, 30 J/m2",
        &values(&plain),
        &plain,
    );
    claims_nothing_more(&plain);
    let payload = plain.payload();
    assert_eq!(payload.get("with_calibration"), Some(&Value::Null));
    assert_eq!(payload.at("exact.with_calibration"), Some(&Value::Null));
    assert!(plain.line.contains("states no calibration bounds"));
    assert_eq!(
        plain.text("payload.document.blake3"),
        Some(format!("b3:{digest}").as_str())
    );

    let text = format!(
        "{SINGLE}calibration_source=synthetic bounds\nbaseline_offset_n=-0.5,0.5\nforce_gain=0.9,1.1\nseparation_gain=0.8,1.2\narea_support_m2=0.00009,0.00011\n"
    );
    let file = save(&dir, "calibrated.tack", &text);
    let bounded = tack("trace", &[&file]);
    let digest = document_hash(&text).to_hex();
    check(
        "one trace with calibration bounds",
        &digest,
        "20000 Pa, 30 J/m2",
        &values(&bounded),
        &bounded,
    );
    for exact in [
        r#""max_stress_pa":["135000/11","275000/9"]"#,
        r#""work_j_m2":["243/22","275/4"]"#,
        // Rounded outward: 12272.7272727…, 30555.555…, 11.0454545… and exactly 68.75.
        r#""max_stress":{"lo":12272.727272,"hi":30555.555556,"unit":"Pa"}"#,
        r#""work":{"lo":11.045454,"hi":68.750000,"unit":"J/m2"}"#,
    ] {
        assert!(bounded.line.contains(exact), "{exact}: {}", bounded.line);
    }
    let shown = table("trace", &[file]);
    for part in [
        "11.045454 to 68.750000 J/m2",
        "not finger tack",
        "Indeterminate",
        "synthetic",
    ] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert_valid(&[plain.line, bounded.line]);
}

/// The example is 30 J/m². With its separations in millimetres it would be 30,000 J/m², and nothing would look wrong.
#[test]
fn a_trace_in_the_units_of_the_machine_is_refused() {
    let dir = scratch("units");
    let mut lines = Vec::new();
    let samples = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let film = "film_thickness_m=1/10000";
    let thin = swap(SINGLE, film, "film_thickness_m=1/100000");
    for (name, base, old, new, field) in [
        (
            "millimetres",
            SINGLE,
            samples,
            "sample=0,-2\nsample=2,2\nsample=5,-1\n",
            "sample=",
        ),
        // 0.05 mm, on a film of 0.01 mm.
        (
            "a short pull",
            &thin[..],
            samples,
            "sample=0,-2\nsample=0.02,2\nsample=0.05,-1\n",
            "sample=",
        ),
        (
            "millinewtons",
            SINGLE,
            samples,
            "sample=0,-2000\nsample=0.002,2000\nsample=0.005,-1000\n",
            "sample=",
        ),
        (
            "square millimetres",
            SINGLE,
            "original_area_m2=1/10000",
            "original_area_m2=100",
            "original_area_m2",
        ),
        (
            "micrometres",
            SINGLE,
            film,
            "film_thickness_m=100",
            "film_thickness_m",
        ),
        (
            "millimetres per second",
            SINGLE,
            "debond_rate_m_s=1/1000",
            "debond_rate_m_s=1",
            "debond_rate_m_s",
        ),
        (
            "degrees Celsius",
            SINGLE,
            "temperature_k=298",
            "temperature_k=25",
            "temperature_k",
        ),
    ] {
        let file = save(
            &dir,
            &format!("{}.tack", name.replace(' ', "-")),
            &swap(base, old, new),
        );
        let ran = tack("trace", &[&file]);
        assert_eq!(ran.exit, 2, "{name}: {}", ran.line);
        assert_eq!(
            ran.text("refusal.code"),
            Some("FCHEM-PROT-EXTRACT-UNDEFINED")
        );
        assert!(
            ran.text("refusal.what").unwrap().starts_with(&file),
            "{}",
            ran.line
        );
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains(field), "{name}: {}", ran.line);
        // It does not claim that the unit is wrong, and says what follows if it is right.
        assert!(
            fix.starts_with("Check the unit.") && fix.contains("no answer for it"),
            "{}",
            ran.line
        );
        assert!(
            ran.text("refusal.what")
                .unwrap()
                .ends_with("takes for a tack test"),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }
    // An f64 conversion would print the allowed boundary, 0.5 m/s, for this refused value.
    let speed = "50000000000000001/100000000000000000";
    let record = swap(
        SINGLE,
        "debond_rate_m_s=1/1000",
        &format!("debond_rate_m_s={speed}"),
    );
    let file = save(&dir, "above-limit.tack", &record);
    let ran = tack("trace", &[&file]);
    assert_eq!(ran.exit, 2, "{}", ran.line);
    assert!(
        ran.text("refusal.what").unwrap().contains(speed),
        "{}",
        ran.line
    );
    // On a film of 5 µm the probe goes on for 2,000 times the film, long after the release. That is an ordinary test, and so
    // is one at 260 °C.
    let film_5 = swap(SINGLE, film, "film_thickness_m=1/200000");
    let far = "sample=0,-2\nsample=0.002,2\nsample=0.01,-0.001\n";
    for (name, text) in [
        ("thin", swap(&film_5, samples, far)),
        (
            "hot",
            swap(SINGLE, "temperature_k=298", "temperature_k=533"),
        ),
    ] {
        let file = save(&dir, &format!("{name}.tack"), &text);
        let ran = tack("trace", &[&file]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        lines.push(ran.line);
    }
    // A long pull at the edge of the limits is an answer.
    let long = "sample=0,-2\nsample=0.002,2\nsample=0.1,-1\n";
    let file = save(&dir, "long.tack", &swap(SINGLE, samples, long));
    let ran = tack("trace", &[&file]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);
    // The traces of this panel agree with each other, and all three are in degrees Celsius.
    let mut panel = Panel::new("units-panel");
    for (name, _) in TRACES {
        panel = panel.edit(name, "temperature_k=298", "temperature_k=25");
    }
    let paths = panel.paths();
    let ran = tack(
        "panel",
        &paths.iter().map(|path| &path[..]).collect::<Vec<_>>(),
    );
    assert_eq!(ran.exit, 2, "{}", ran.line);
    assert!(
        ran.text("refusal.what").unwrap().starts_with(&paths[1]),
        "{}",
        ran.line
    );
    assert!(
        ran.text("refusal.fix").unwrap().contains("temperature_k"),
        "{}",
        ran.line
    );
    lines.push(ran.line);
    assert_valid(&lines);
}

/// Many machines write tension as negative. Read as it stands, a sticky coating would have no tack.
#[test]
fn a_trace_with_the_sign_turned_round_is_refused() {
    let dir = scratch("sign");
    let samples = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let ask = |name: &str, own: &str| {
        let file = save(&dir, &format!("{name}.tack"), &swap(SINGLE, samples, own));
        (tack("trace", &[&file]), file)
    };
    let mut lines = Vec::new();
    for (name, own) in [
        ("plain", "sample=0,0\nsample=0.002,-2\nsample=0.005,0\n"),
        // The load cell is not quite at rest, before and after.
        (
            "noisy",
            "sample=0,-0.01\nsample=0.002,-2\nsample=0.005,0.01\n",
        ),
        // It drifted before the pull.
        (
            "drifted",
            "sample=0,0\nsample=0.001,0.03\nsample=0.002,-2\nsample=0.005,0\n",
        ),
        ("low", "sample=0,-0.03\nsample=0.002,-2\nsample=0.005,0\n"),
        // The probe still presses at the first sample, with more than half of the later pull.
        (
            "pressed",
            "sample=0,1.5\nsample=0.001,0\nsample=0.002,-2\nsample=0.005,0\n",
        ),
    ] {
        let (ran, file) = ask(name, own);
        assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.starts_with(&file) && what.ends_with("where a pull belongs"),
            "{what}"
        );
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains("change the sign of every force"), "{fix}");
        assert!(fix.contains("correct the baseline"), "{fix}");
        lines.push(ran.line);
    }
    // Cut off at its start, inside the pull. Changing the sign would give a wrong answer of 1,500 Pa.
    let own = "sample=0,2\nsample=0.001,1\nsample=0.002,-0.15\nsample=0.005,0\n";
    let (ran, _) = ask("cropped", own);
    assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("omits a tensile onset"), "{what}");
    lines.push(ran.line);
    // A coating without tack: the probe starts pressed down and relaxes, or was set to zero before and shows only noise.
    for (name, own) in [
        ("relaxes", "sample=0,-2\nsample=0.002,-1\nsample=0.005,0\n"),
        // It starts pressed down, so a deeper push later says nothing about the sign.
        (
            "wavers",
            "sample=0,-1.31\nsample=0.002,-0.78\nsample=0.005,-2.72\n",
        ),
        ("noise", "sample=0,0\nsample=0.002,-0.01\nsample=0.005,0\n"),
        // With no contact pressure stated, 0.01 N on 1 cm² still counts as noise.
        (
            "unpressed",
            "sample=0,0\nsample=0.002,-0.01\nsample=0.005,0\n",
        ),
    ] {
        let text = swap(SINGLE, samples, own);
        let text = match name {
            "unpressed" => swap(&text, "contact_pressure_pa=10000", "contact_pressure_pa=0"),
            _ => text,
        };
        let ran = tack("trace", &[&save(&dir, &format!("{name}.tack"), &text)]);
        assert_eq!(ran.exit, 0, "{}", ran.line);
        assert_eq!(ran.text("payload.exact.max_stress_pa"), Some("0"));
        let limits = list(&ran, "limitations");
        let says = |limit: &Value| {
            limit
                .as_str()
                .unwrap()
                .starts_with("No sample shows tension")
        };
        assert!(limits.iter().any(says), "{}", ran.line);
        lines.push(ran.line);
    }
    // In a panel the count would have hidden it.
    let turned = "sample=0,0\nsample=0.001,-3\nsample=0.002,0\n";
    let panel = Panel::new("sign-panel").edit(
        "a-wet.tack",
        "sample=0,0\nsample=0.001,3\nsample=0.002,0\n",
        turned,
    );
    let ran = panel.ask();
    assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
    assert!(
        ran.text("refusal.what").unwrap().contains("a-wet.tack: "),
        "{}",
        ran.line
    );
    lines.push(ran.line);
    assert_valid(&lines);
}

/// Machines export up to 17 digits. Two hundred such samples no longer fit an exact calculation, and the advice works.
#[test]
fn a_trace_with_too_many_digits_is_told_to_round() {
    let dir = scratch("digits");
    let samples = |decimals: usize| -> String {
        let cut = |digits: String| digits[..decimals.min(digits.len())].to_owned();
        let line = |i: u128| {
            let pull = if i == 0 || i == 199 { 0 } else { i % 7 + 1 };
            let separation = cut(format!("{:021}", i * 17_320_508_075_688_773));
            let force = cut(format!("{:017}", pull * 14_142_135_623_730_951));
            format!("sample=0.{separation},0.{force}\n")
        };
        (0..200).map(line).collect()
    };
    let one = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let wet = "sample=0,0\nsample=0.001,3\nsample=0.002,0\n";
    let mut lines = Vec::new();
    for (decimals, exit) in [(21, 2), (8, 0)] {
        let text = swap(SINGLE, one, &samples(decimals));
        let file = save(&dir, &format!("{decimals}.tack"), &text);
        let panel = Panel::new(&format!("digits-{decimals}"));
        let panel = panel.edit("a-wet.tack", wet, &samples(decimals));
        for ran in [tack("trace", &[&file]), panel.ask()] {
            assert_eq!(ran.exit, exit, "{}", ran.line);
            if exit == 2 {
                assert_eq!(ran.code(), "FCHEM-NUM-OVERFLOW");
                let fix = ran.text("refusal.fix").unwrap();
                assert!(fix.contains("eight decimals"), "{fix}");
            }
            lines.push(ran.line);
        }
    }
    assert_valid(&lines);
}

/// Each zero crossing makes the exact work longer. When it no longer fits in one fraction, the answer shows bounds.
#[test]
fn a_noisy_tail_gives_bounds_of_the_work() {
    let forces = [
        "-0.05", "2", "-0.0041", "0.006", "-0.0043", "0.0064", "-0.0045", "0.0068", "-0.0059",
        "0.0072", "-0.0065", "0.0074", "-0.0075", "0.0076", "-0.0081", "0.0082", "-0.0041",
    ];
    let samples = (0..).zip(forces);
    let samples: String = samples
        .map(|(i, force)| format!("sample={i}/100000,{force}\n"))
        .collect();
    let text = swap(
        SINGLE,
        "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n",
        &samples,
    );
    let file = save(&scratch("noisy"), "noisy.tack", &text);
    let ran = tack("trace", &[&file]);
    let work = ran.payload().get("work").unwrap();
    let bound = |end: &str| {
        work.get(end)
            .map_or_else(|| "none".to_owned(), Value::to_json)
    };
    let actual = format!(
        "{} Pa, {} to {} J/m2",
        ran.text("payload.exact.max_stress_pa").unwrap_or("none"),
        bound("lo"),
        bound("hi")
    );
    // With Python's fractions the exact work is 0.200097905702 J/m².
    let expected = "20000 Pa, 0.200097 to 0.200098 J/m2";
    let digest = document_hash(&text).to_hex();
    check("a noisy tail", &digest, expected, &actual, &ran);
    claims_nothing_more(&ran);
    let exact = ran.payload().at("exact.work_j_m2");
    assert_eq!(exact, Some(&Value::Null));
    assert!(ran.line.contains("rounded outwards"), "{}", ran.line);
    assert_valid(&[ran.line]);
}

#[test]
fn a_panel_names_the_visit_that_leaves_the_count_open() {
    let mut lines = Vec::new();
    for (event, expected, events, says) in [
        (
            "event=first",
            "1 to 2 of 2 | B wet open yes; B dry open yes",
            "A yes; B open",
            "No single visit settles specimen B",
        ),
        (
            "event=terminal",
            "0 to 1 of 2 | B dry no yes",
            "A no; B open",
            "Specimen B at dry (20 s) settles the count either way",
        ),
        (
            "event=persistent\ndwell_s=10",
            "0 to 1 of 2 | B wet no open; B dry no open",
            "A no; B open",
            "No single visit settles specimen B",
        ),
    ] {
        let panel = Panel::new("events").edit("panel.exposure", "event=first", event);
        let ran = panel.ask();
        check(event, &panel.digest(), expected, &counted(&ran), &ran);
        claims_nothing_more(&ran);
        assert_eq!(rows(&ran, "specimens", &["specimen", "event"]), events);
        // The bounds of single visits are not put together into a history.
        let warns = "They are bounds and not the history of any specimen.";
        assert!(ran.line.contains(warns), "{}", ran.line);
        let next = ran.text("payload.next").unwrap();
        assert!(next.starts_with(says), "{next}");
        assert_eq!(
            rows(
                &ran,
                "visits",
                &["specimen", "checkpoint", "time_s", "counts", "state"]
            ),
            "A wet 10 true above; A dry 20 true not above; B wet 10 true open; B dry 20 true missing"
        );
        assert_eq!(
            rows(&ran, "visits", &["lo", "hi", "missing_because"]),
            "30.000000 60.000000 none; 10.000000 20.000000 none; 20.000000 40.000000 none; none none post-drying acquisition unavailable"
        );
        // A person sees the same count and the missing visit.
        let shown = table("panel", &panel.paths());
        for part in [
            "post-drying acquisition unavailable",
            "strictly above",
            next,
        ] {
            assert!(shown.contains(part), "{part}: {shown}");
        }
        lines.push(ran.line);
    }
    // One wording for each event: when it happened, what does not count, and what is not seen.
    for (line, says) in lines.iter().zip([
        "between two inspections is not known",
        "Earlier inspections do not count",
        "tested at the inspections only",
    ]) {
        assert!(line.contains(says), "{says}: {line}");
    }
    assert_valid(&lines);
}

#[test]
fn a_person_sees_the_stress_in_its_unit() {
    let panel = Panel::new("stress")
        .edit("panel.exposure", "probe_tack_work", "probe_tack_max_stress")
        .edit("panel.exposure", "threshold=20\n", "threshold=20000\n")
        .edit("panel.exposure", "unit=J/m2", "unit=Pa");
    let ran = panel.ask();
    // At 0.0001 m², A pulls with 3 to 6 N wet and with 1 to 2 N dry, and B with 2 to 4 N wet.
    check(
        "the stress of the example",
        &panel.digest(),
        "1 to 2 of 2 | B wet open yes; B dry open yes",
        &counted(&ran),
        &ran,
    );
    let bounds = rows(&ran, "visits", &["lo", "hi", "unit"]);
    assert_eq!(
        bounds,
        "30000.000000 60000.000000 Pa; 10000.000000 20000.000000 Pa; 20000.000000 40000.000000 Pa; none none Pa"
    );
    let shown = table("panel", &panel.paths());
    for part in ["20000", "60000", "Pa", "Indeterminate"] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert!(!shown.contains("J/m2"), "{shown}");
    assert_valid(&[ran.line]);
}

/// A trace can be restricted, so a refusal names the line and the field and quotes no value.
#[test]
fn a_refusal_quotes_no_sample() {
    let mut lines = Vec::new();
    for (case, old, new) in [
        (
            "not a number",
            "sample=0.002,2\n",
            "sample=0.002,7.7771777N\n",
        ),
        (
            "going back",
            "sample=0.005,-1\n",
            "sample=0.0017771777,-1\n",
        ),
        (
            "never released",
            "sample=0.005,-1\n",
            "sample=0.005,7.7771777\n",
        ),
    ] {
        let text = swap(SINGLE, old, new);
        let file = save(&scratch("quotes"), "secret.tack", &text);
        let ran = tack("trace", &[&file]);
        let digest = document_hash(&text).to_hex();
        check(case, &digest, UNDEFINED, ran.code(), &ran);
        assert!(!ran.line.contains("7771777"), "{case}: {}", ran.line);
        if case == "not a number" {
            assert!(
                ran.line.contains("line 23: tensile_force_n"),
                "{}",
                ran.line
            );
        }
        assert!(!table("trace", &[file]).contains("7771777"), "{case}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn each_missing_visit_keeps_its_own_reason() {
    let missing = "missing=B|dry|post-drying acquisition unavailable\n";
    // The schedule may list its visits in any order.
    let mut panel = Panel::new("missing")
        .edit("panel.exposure", missing, "")
        .edit(
            "panel.exposure",
            "visit=A|wet|left|A/wet\nvisit=A|dry|right|A/dry\n",
            &format!("{missing}missing=A|dry|film destroyed\nvisit=A|wet|left|A/wet\n"),
        );
    panel.files.retain(|(name, _)| *name != "a-dry.tack");
    let ran = panel.ask();
    let shown = rows(
        &ran,
        "visits",
        &["specimen", "checkpoint", "missing_because"],
    );
    let expected =
        "A wet none; A dry film destroyed; B wet none; B dry post-drying acquisition unavailable";
    check(
        "two missing visits",
        &panel.digest(),
        expected,
        &shown,
        &ran,
    );
    assert_eq!(
        counted(&ran),
        "1 to 2 of 2 | B wet open yes; B dry open yes"
    );
}

#[test]
fn a_value_at_the_limit_is_not_above_it() {
    // Without the doubtful gain, B gives exactly 20 J/m² and the limit is 20.
    let exact = |name| Panel::new(name).edit("b-wet.tack", "force_gain=1,2", "force_gain=1,1");
    let at = exact("at-limit").edit("panel.exposure", "horizon_s=20", "horizon_s=10");
    let ran = at.ask();
    check(
        "at the limit",
        &at.digest(),
        "1 to 1 of 2 | ",
        &counted(&ran),
        &ran,
    );
    let next = ran.text("payload.next").unwrap();
    assert!(next.starts_with("Nothing is open"), "{next}");
    let below = exact("below-limit")
        .edit("panel.exposure", "horizon_s=20", "horizon_s=10")
        .edit("panel.exposure", "threshold=20", "threshold=19.999999");
    let ran = below.ask();
    let expected = "2 to 2 of 2 | ";
    check(
        "just above",
        &below.digest(),
        expected,
        &counted(&ran),
        &ran,
    );
}

#[test]
fn the_order_of_the_traces_changes_nothing() {
    let panel = Panel::new("order");
    let paths = panel.paths();
    let first = panel.ask();
    let identity = |ran: &Ran| ran.text("passport.provenance").unwrap().to_owned();
    for order in [[1, 3, 2], [2, 1, 3], [2, 3, 1], [3, 1, 2], [3, 2, 1]] {
        let args: Vec<&str> = [0]
            .iter()
            .chain(&order)
            .map(|i| paths[*i].as_str())
            .collect();
        let ran = tack("panel", &args);
        let same = if ran.payload() == first.payload() {
            "the same answer"
        } else {
            "another answer"
        };
        let case = format!("order {order:?}");
        check(&case, &panel.digest(), "the same answer", same, &ran);
        assert_eq!(identity(&ran), identity(&first), "{order:?}");
    }
    // Another trace is another question, also when the counts stay the same.
    let other = Panel::new("order-other").edit("a-wet.tack", "sample=0.001,3", "sample=0.001,4");
    let ran = other.ask();
    assert_eq!(counted(&ran), counted(&first));
    assert_ne!(identity(&ran), identity(&first));
}

#[test]
fn a_number_can_be_written_in_several_ways() {
    let plain = Panel::new("numbers").ask();
    let same = Panel::new("numbers-same")
        .edit("panel.exposure", "threshold=20", "threshold=40/2")
        .edit("panel.exposure", "horizon_s=20", "horizon_s=20.0")
        .edit("a-dry.tack", "temperature_k=298", "temperature_k=596/2");
    let ran = same.ask();
    assert_eq!(findings(&ran), findings(&plain));
    let expected = counted(&plain);
    check(
        "other spellings",
        &same.digest(),
        &expected,
        &counted(&ran),
        &ran,
    );
}

#[test]
fn what_comes_after_the_horizon_counts_for_nothing_but_must_be_sound() {
    let short = |name| Panel::new(name).edit("panel.exposure", "horizon_s=20", "horizon_s=10");
    let before = short("horizon").ask();
    let expected = "1 to 2 of 2 | B wet no yes";
    assert_eq!(counted(&before), expected);
    let next = before.text("payload.next").unwrap();
    assert!(next.contains("settles the count either way"), "{next}");
    assert!(next.contains("the limit of 20 J/m2"), "{next}");
    let later = short("horizon-later").edit("a-dry.tack", "sample=0.001,1", "sample=0.001,9");
    let ran = later.ask();
    check(
        "a later reading",
        &later.digest(),
        expected,
        &counted(&ran),
        &ran,
    );
    let states = ["specimen", "checkpoint", "counts", "state"];
    assert_eq!(
        rows(&ran, "visits", &states),
        "A wet true above; A dry false above; B wet true open; B dry false missing"
    );
    let unsound = short("horizon-unsound").edit(
        "a-dry.tack",
        "contact_pressure_pa=10000",
        "contact_pressure_pa=20000",
    );
    let ran = unsound.ask();
    check(
        "a later trace with another method",
        &unsound.digest(),
        NO_SCHEDULE,
        ran.code(),
        &ran,
    );
}

#[test]
fn unsuitable_documents_are_refused_and_named() {
    let mut lines = Vec::new();
    let schedule = "panel.exposure";
    let measured = |name| {
        let mut panel = Panel::new(name);
        for (_, text) in &mut panel.files {
            *text = swap(
                text,
                "origin=synthetic-control",
                "origin=declared-measurement",
            );
        }
        panel
    };
    for (case, panel, code, says) in [
        (
            "an unknown origin",
            Panel::new("r1").edit("a-dry.tack", "origin=synthetic-control", "origin=simulated"),
            UNDEFINED,
            "a-dry.tack has `origin=simulated` on line",
        ),
        (
            "stress in the unit of work",
            Panel::new("r2").edit(schedule, "probe_tack_work", "probe_tack_max_stress"),
            NO_SCHEDULE,
            "`unit=J/m2` on line 8, and `probe_tack_max_stress` is in Pa",
        ),
        (
            "another method",
            Panel::new("r3").edit("b-wet.tack", "contact_time_s=2", "contact_time_s=3"),
            NO_SCHEDULE,
            "b-wet.tack has `contact_time_s=3`, and ",
        ),
        (
            "a visit without a word about it",
            Panel::new("r4").edit(schedule, "missing=B|dry|post-drying acquisition unavailable\n", ""),
            NO_SCHEDULE,
            "no line about specimen `B` at the inspection `dry`",
        ),
        (
            "a horizon without an inspection",
            Panel::new("r5").edit(schedule, "horizon_s=20", "horizon_s=30"),
            NO_SCHEDULE,
            "no inspection is at 30 s",
        ),
        (
            "a forecast in the schedule",
            Panel::new("r6").edit(schedule, "unit=J/m2", "unit=J/m2\nprobabilities=0.1,0.1"),
            NO_SCHEDULE,
            "has `probabilities` on line 9, which is not a line of a schedule",
        ),
        (
            "a schedule that admits itself",
            Panel::new("r7").edit(schedule, "unit=J/m2", "unit=J/m2\nadmitted=true"),
            NO_SCHEDULE,
            "has `admitted` on line 9, which is not a line of a schedule",
        ),
        (
            "a trace that admits itself",
            Panel::new("r8").edit("a-wet.tack", "residue=unknown", "residue=unknown\nadmitted=true"),
            UNDEFINED,
            "a-wet.tack has `admitted` on line",
        ),
        (
            "a trace without calibration",
            Panel::new("r9").edit(
                "b-wet.tack",
                "calibration_source=synthetic shared force calibration\nbaseline_offset_n=0,0\nforce_gain=1,2\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001",
                "",
            ),
            NO_SCHEDULE,
            "b-wet.tack has no bounds of the calibration",
        ),
        (
            "a measurement that does not say where it was made",
            measured("r10").edit(
                "a-dry.tack",
                "exposure_protocol=synthetic wet exposure followed by drying\nprobe_site=right\n",
                "",
            ),
            NO_SCHEDULE,
            "a-dry.tack does not say at which place of the specimen",
        ),
        (
            "a trace of another specimen in the place of a missing one",
            Panel::new("r11").edit("b-wet.tack", "specimen=B", "specimen=C"),
            NO_SCHEDULE,
            "b-wet.tack has `specimen=C`, and line 18 of ",
        ),
        (
            "a probability law in the place of a schedule",
            {
                let mut panel = Panel::new("r12");
                panel.files[0].1 = include_str!(
                    "../../fchem-durability/examples/inputs/tack-crossing.exposure"
                )
                .to_owned();
                panel
            },
            NO_SCHEDULE,
            "states a failure law with probabilities",
        ),
    ] {
        let ran = panel.ask();
        check(case, &panel.digest(), code, ran.code(), &ran);
        assert_eq!(ran.exit, 2, "{case}: {}", ran.line);
        let why = ran.text("refusal.what").unwrap();
        assert!(why.contains(says), "{case}: {why}");
        claims_nothing_more(&ran);
        lines.push(ran.line);
    }
    // The honest twin of the measurement above is answered.
    let ran = measured("honest").ask();
    assert_eq!(
        counted(&ran),
        "1 to 2 of 2 | B wet open yes; B dry open yes"
    );
    assert_eq!(ran.text("payload.origin"), Some("declared-measurement"));
    claims_nothing_more(&ran);
    lines.push(ran.line);
    assert_valid(&lines);
}

#[test]
fn wrong_arguments_are_usage_errors() {
    let panel = Panel::new("arguments");
    let paths = panel.paths();
    let [schedule, a, b, c] = [0, 1, 2, 3].map(|i| paths[i].as_str());
    for (verb, args) in [
        ("trace", &[][..]),
        ("trace", &[a, b]),
        ("trace", &[schedule]),
        ("trace", &["no-such-file.tack"]),
        ("trace", &[a, "--limit"]),
        ("panel", &[]),
        ("panel", &[schedule]),
        ("panel", &[a, schedule, b, c]),
        ("panel", &[schedule, a, b, "no-such-file.tack"]),
        ("panel", &[schedule, a, b, c, "--admit"]),
        ("panel", &["-", "-", b, c]),
    ] {
        let ran = tack(verb, args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{args:?}: {}", ran.line);
    }
}

#[test]
fn only_the_owner_sets_a_limit_and_the_lifetime_stays_refused() {
    let panel = Panel::new("product");
    let mut args = panel.paths();
    args.push("--product".to_owned());
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ran = tack("panel", &args);
    check(
        "a product verdict",
        &panel.digest(),
        NO_LIMIT,
        ran.code(),
        &ran,
    );
    let single = tack("trace", &[args[1], "--product"]);
    let lifetime = fchem(&["durability", "screen", LIFETIME]);
    for (ran, code, says) in [
        (&ran, NO_LIMIT, "OPEN-OWN-11"),
        (&single, NO_LIMIT, "PROT-TACK-01"),
        (&lifetime, "FCHEM-DUR-SERVICE-LIFE", "PROT-TACK-01"),
    ] {
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        assert!(ran.line.contains(says), "{says}: {}", ran.line);
        claims_nothing_more(ran);
    }
    assert_valid(&[ran.line, single.line, lifetime.line]);
}

#[test]
fn another_file_under_the_same_name_is_noticed() {
    let panel = Panel::new("replay");
    let mut args = vec!["tack".to_owned(), "panel".to_owned()];
    args.extend(panel.paths());
    let saved = panel.dir.join("saved.json").to_str().unwrap().to_owned();
    args.extend(["--out-receipt".to_owned(), saved.clone()]);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let first = fchem(&args);
    assert_eq!(first.exit, 0, "{}", first.line);
    let again = fchem(&["replay", &saved]);
    assert_eq!(again.exit, 0, "{}", again.line);
    assert_eq!(again.payload().get("same"), Some(&Value::Bool(true)));
    // The same number of bytes, and the same counts.
    let text = swap(TRACES[0].1, "sample=0.001,3", "sample=0.001,4");
    save(&panel.dir, "a-wet.tack", &text);
    let ran = fchem(&["replay", &saved]);
    let expected = "FCHEM-GYM-REPLAY-INCOMPLETE";
    check(
        "a substituted trace",
        &panel.digest(),
        expected,
        ran.code(),
        &ran,
    );
}

/// Run `fchem tack VERB ARGS` with `input` on standard input.
fn piped(verb: &str, args: &[&str], input: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["tack", verb])
        .args(args)
        .args(["--format", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let line = String::from_utf8(out.stdout).unwrap();
    Value::parse(line.trim_end()).unwrap()
}

#[test]
fn any_one_document_can_come_through_a_pipe() {
    let panel = Panel::new("pipe");
    let paths = panel.paths();
    let whole = panel.ask();
    for place in 0..paths.len() {
        let mut args: Vec<&str> = paths.iter().map(String::as_str).collect();
        args[place] = "-";
        let envelope = piped("panel", &args, &panel.files[place].1);
        let ran = Ran {
            exit: 0,
            line: String::new(),
            elapsed_ms: 0,
            envelope,
        };
        assert_eq!(findings(&ran), findings(&whole), "document {place}");
    }
    let envelope = piped("trace", &["-"], SINGLE);
    let work = envelope.at("payload.exact.work_j_m2");
    assert_eq!(work.and_then(Value::as_str), Some("30"));
}

#[test]
fn oversized_documents_are_refused_as_such() {
    let dir = scratch("size");
    let padded = |text: &str, bytes: usize| {
        let mut text = format!("{text}#");
        text.extend(std::iter::repeat_n('x', bytes - text.len()));
        text
    };
    let mib = 1 << 20;
    let full = save(&dir, "full.tack", &padded(SINGLE, mib));
    assert_eq!(tack("trace", &[&full]).exit, 0);
    let text = padded(SINGLE, mib + 1);
    let over = save(&dir, "over.tack", &text);
    let ran = tack("trace", &[&over]);
    let digest = document_hash(&text).to_hex();
    check("one byte over 1 MiB", &digest, TOO_LARGE, ran.code(), &ran);
    assert_eq!(ran.exit, 3);
    assert!(ran.line.contains("over.tack is larger than 1 MiB"));

    let schedule = save(&dir, "panel.exposure", PANEL);
    let texts: Vec<String> = (0..16)
        .map(|i| {
            let source = format!("trace_source=A/{i}");
            padded(&swap(TRACES[0].1, "trace_source=A/wet", &source), mib)
        })
        .collect();
    let digest = document_hash(texts.concat()).to_hex();
    let many: Vec<String> = (0..)
        .zip(&texts)
        .map(|(i, text)| save(&dir, &format!("{i}.tack"), text))
        .collect();
    let mut args = vec![schedule.as_str()];
    args.extend(many.iter().map(String::as_str));
    let ran = tack("panel", &args);
    check("over 16 MiB together", &digest, TOO_LARGE, ran.code(), &ran);
    assert_eq!(ran.exit, 3);
    assert!(ran.line.contains("16 MiB together"), "{}", ran.line);

    // The reader stops before it holds more than three files of the largest size, whatever the verb makes of them.
    let huge = padded("", 13 * mib);
    let digest = document_hash(&huge).to_hex();
    let many = [0, 1, 2, 3].map(|i| save(&dir, &format!("huge-{i}.tack"), &huge));
    let mut args = vec![schedule.as_str()];
    args.extend(many.iter().map(String::as_str));
    let ran = tack("panel", &args);
    check("over 48 MiB together", &digest, TOO_LARGE, ran.code(), &ran);
    assert!(ran.line.contains("48 MiB together"), "{}", ran.line);
}

#[test]
fn panel_refuses_nonpositive_area_and_film_thickness_with_file_and_extract_code() {
    for (label, old, new, field) in [
        (
            "zero-area",
            "original_area_m2=1/10000",
            "original_area_m2=0",
            "original_area_m2",
        ),
        (
            "negative-area",
            "original_area_m2=1/10000",
            "original_area_m2=-1/10000",
            "original_area_m2",
        ),
        (
            "zero-film",
            "film_thickness_m=1/10000",
            "film_thickness_m=0",
            "film_thickness_m",
        ),
        (
            "negative-film",
            "film_thickness_m=1/10000",
            "film_thickness_m=-1/10000",
            "film_thickness_m",
        ),
    ] {
        let panel = Panel::new(label).edit("a-wet.tack", old, new);
        let ran = panel.ask();
        assert_eq!(ran.exit, 2, "{label}: {}", ran.line);
        assert_eq!(
            ran.text("refusal.code"),
            Some(UNDEFINED),
            "{label}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("a-wet.tack"), "{label}: {what}");
        assert!(what.contains("must be positive"), "{label}: {what}");
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains(field), "{label}: {fix}");
        assert_valid(&[ran.line]);
    }
}

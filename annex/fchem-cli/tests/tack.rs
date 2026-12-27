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
    // Panel pull-length refusal adds free-tail cut advice only when the prefix before the tail is sound.
    let wet = "sample=0,0\nsample=0.001,3\nsample=0.002,0\n";
    let cut =
        "If the probe hung free from sample 3 on, that is noise: take out the samples behind it.";
    for (label, pull_rows, expects_cut) in [
        (
            "units-panel-tail-valid",
            "sample=0,0\nsample=0.001,3\nsample=0.002,0\nsample=0.006,0.4\nsample=0.007,0\n",
            true,
        ),
        (
            "units-panel-tail-no-onset",
            "sample=0,1\nsample=0.001,3\nsample=0.002,0\nsample=0.006,0.4\nsample=0.007,0\n",
            false,
        ),
        (
            "units-panel-tail-repeated-sep",
            "sample=0,0\nsample=0.001,3\nsample=0.001,0\nsample=0.006,0.4\nsample=0.007,0\n",
            false,
        ),
    ] {
        let mut panel = Panel::new(label);
        for (name, _) in TRACES {
            panel = panel.edit(name, film, "film_thickness_m=1/200000");
        }
        let paths = panel.edit("a-wet.tack", wet, pull_rows).paths();
        let ran = tack(
            "panel",
            &paths.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNDEFINED),
            "{label}: {}",
            ran.line
        );
        claims_nothing_more(&ran);
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.starts_with(&paths[1])
                && what.contains("m thick and still pulls at 0.006 m")
                && what.ends_with("takes for a tack test"),
            "{label}: {what}"
        );
        let fix = ran.text("refusal.fix").unwrap();
        assert!(
            fix.starts_with("Check the unit.") && fix.contains("sample="),
            "{label}: {fix}"
        );
        assert_eq!(fix.contains(cut), expects_cut, "{label}: {fix}");
        assert_eq!(
            fix.contains("If the probe hung free"),
            expects_cut,
            "{label}: {fix}"
        );
        lines.push(ran.line);
    }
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

/// Machine precision can force outward rounding even in a wholly tensile trace.
#[test]
fn a_long_trace_keeps_the_work_and_its_calibrated_range() {
    use fchem_elements::Rational;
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
    // Independent exact trapezoidal sums: Σ (x₂−x₁)(y₁+y₂) × 5000 for 1 cm².
    // The wet visit uses the same trace with one shared force gain in [1, 2].
    for (decimals, reference, peak, shown, visit) in [
        (
            21,
            "193264740705592759666682863654054047/10000000000000000000000000000000000",
            "98994949366116657/10000000000000",
            r#"{"lo":19.326474,"hi":19.326475,"unit":"J/m2"}"#,
            "A wet 19.326474 38.652949 open",
        ),
        (
            8,
            "38652931193481/2000000000000",
            "98994949/10000",
            r#"{"value":19.326465,"unit":"J/m2"}"#,
            "A wet 19.326465 38.652932 open",
        ),
    ] {
        let points = samples(decimals);
        let text = swap(SINGLE, one, &points);
        let file = save(&dir, &format!("{decimals}.tack"), &text);
        let trace = tack("trace", &[&file]);
        let panel = Panel::new(&format!("digits-{decimals}"))
            .edit("a-wet.tack", wet, &points)
            .ask();
        for ran in [&trace, &panel] {
            assert_eq!(ran.exit, 0, "{}", ran.line);
            claims_nothing_more(ran);
            assert_eq!(ran.line.contains("rounded outwards"), decimals == 21);
        }
        assert_eq!(trace.text("payload.exact.max_stress_pa"), Some(peak));
        let exact = if decimals == 21 {
            Value::Null
        } else {
            Value::Text(reference.to_owned())
        };
        assert_eq!(trace.payload().at("exact.work_j_m2"), Some(&exact));
        assert_eq!(
            trace.payload().get("work"),
            Some(&Value::parse(shown).unwrap())
        );
        let visits = rows(
            &panel,
            "visits",
            &["specimen", "checkpoint", "lo", "hi", "state"],
        );
        assert_eq!(visits.split("; ").next(), Some(visit));
        let end = |path| panel.text(path).unwrap().parse::<Rational>().unwrap();
        let lo = end("payload.visits.0.exact.0");
        let hi = end("payload.visits.0.exact.1");
        let work = reference.parse::<Rational>().unwrap();
        let twice = work.checked_mul(Rational::integer(2)).unwrap();
        assert!(lo <= work && hi >= twice);
        assert_eq!((lo, hi) == (work, twice), decimals == 8);
        lines.extend([trace.line, panel.line]);
    }
    assert_valid(&lines);
}

/// The second width has coprime endpoint denominators whose product exceeds i128.
#[test]
fn a_trace_with_too_many_digits_is_told_to_round() {
    let dir = scratch("long-width");
    let one = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let wet = "sample=0,0\nsample=0.001,3\nsample=0.002,0\n";
    let long = "sample=0,0\nsample=1000000000000000000/999999999999999999999,2\nsample=2000000000000000000/1000000000000000000001,0\n";
    let short = "sample=0,0\nsample=0.001,2\nsample=0.002,0\n";
    let mut lines = Vec::new();
    for (name, points) in [("original", long), ("rounded", short)] {
        let file = save(&dir, &format!("{name}.tack"), &swap(SINGLE, one, points));
        let panel = Panel::new(&format!("width-{name}")).edit("a-wet.tack", wet, points);
        let trace = tack("trace", &[&file]);
        let visits = panel.ask();
        for ran in [&trace, &visits] {
            claims_nothing_more(ran);
            if points == long {
                assert_eq!(
                    (ran.exit, ran.code()),
                    (2, "FCHEM-NUM-OVERFLOW"),
                    "{}",
                    ran.line
                );
                assert!(ran.text("refusal.fix").unwrap().contains("eight decimals"));
            } else {
                assert_eq!(ran.exit, 0, "{}", ran.line);
            }
        }
        if points == short {
            assert_eq!(trace.text("payload.exact.work_j_m2"), Some("20"));
            assert_eq!(visits.text("payload.visits.0.exact.0"), Some("20"));
            assert_eq!(visits.text("payload.visits.0.exact.1"), Some("40"));
        }
        lines.extend([trace.line, visits.line]);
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

/// fc-bd-001-4ngaf: a relative humidity in percent was refused only as an invalid field, and in a panel as method axes
/// that disagree.
#[test]
fn a_relative_humidity_in_percent_is_refused_and_named() {
    let dir = scratch("humidity");
    let mut lines = Vec::new();
    let half = "relative_humidity=1/2";
    let percent = "relative_humidity=50";
    let file = save(&dir, "percent.tack", &swap(SINGLE, half, percent));
    let ran = tack("trace", &[&file]);
    assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(what.contains("the relative humidity is 50"), "{what}");
    assert!(
        ran.text("refusal.fix").unwrap().contains("50 % is 0.5"),
        "{}",
        ran.line
    );
    lines.push(ran.line);
    for fraction in ["relative_humidity=0.5", "relative_humidity=1"] {
        let file = save(&dir, "fraction.tack", &swap(SINGLE, half, fraction));
        let ran = tack("trace", &[&file]);
        assert_eq!(ran.exit, 0, "{fraction}: {}", ran.line);
        lines.push(ran.line);
    }
    // One trace of a panel in percent, so that its method axes differ from the others, and then all of them.
    let one = Panel::new("humidity-one").edit("b-wet.tack", half, percent);
    let mut all = Panel::new("humidity-all");
    for (name, _) in TRACES {
        all = all.edit(name, half, percent);
    }
    for panel in [one, all] {
        let ran = panel.ask();
        assert_eq!((ran.exit, ran.code()), (2, UNDEFINED), "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.contains(".tack: the relative humidity is 50"),
            "{what}"
        );
        assert!(
            ran.text("refusal.fix").unwrap().contains("50 % is 0.5"),
            "{}",
            ran.line
        );
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// fc-bd-001-3a80p: calibrated area, travel, loaded pull and peak tensile stress obey the same SI caps as nominal
/// values across `tack trace`, independent `tack panel` and `--shared-force-gain`.
#[test]
fn calibrated_bounds_obey_the_supported_tack_ranges() {
    let dir = scratch("cal-bounds");
    let mut lines = Vec::new();
    let assert_out_of_range = |ran: &Ran, file: &str, field: &str, detail: &str| {
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNDEFINED),
            "{detail}: {}",
            ran.line
        );
        claims_nothing_more(ran);
        let what = ran.text("refusal.what").unwrap();
        assert!(
            what.starts_with(file)
                && what.contains(detail)
                && what.ends_with("takes for a tack test"),
            "{detail}: {what}"
        );
        let fix = ran.text("refusal.fix").unwrap();
        assert!(
            fix.starts_with("Check the unit.")
                && fix.contains(field)
                && fix.contains("no answer for it"),
            "{detail}: {fix}"
        );
    };
    let ask_panel = |panel: &Panel, shared: bool| {
        let paths = panel.paths();
        let ran = {
            let mut args: Vec<&str> = paths.iter().map(String::as_str).collect();
            if shared {
                args.push("--shared-force-gain");
            }
            tack("panel", &args)
        };
        (ran, paths)
    };
    let with_cal = |base: &str, offset: &str, force: &str, sep: &str, area: &str| {
        format!(
            "{base}calibration_source=synthetic bounds\nbaseline_offset_n={offset}\nforce_gain={force}\nseparation_gain={sep}\narea_support_m2={area}\n"
        )
    };

    // Original independent examples stay green in trace, independent panel and shared-force-gain modes.
    let single_file = save(&dir, "orig-single.tack", SINGLE);
    let single_ok = tack("trace", &[&single_file]);
    assert_eq!(single_ok.exit, 0, "{}", single_ok.line);
    assert_eq!(single_ok.text("payload.exact.max_stress_pa"), Some("20000"));
    assert_eq!(single_ok.text("payload.exact.work_j_m2"), Some("30"));
    claims_nothing_more(&single_ok);
    lines.push(single_ok.line);

    let orig_panel = Panel::new("cal-orig");
    let (indep_ok, _) = ask_panel(&orig_panel, false);
    assert_eq!(indep_ok.exit, 0, "{}", indep_ok.line);
    assert_eq!(
        counted(&indep_ok),
        "1 to 2 of 2 | B wet open yes; B dry open yes"
    );
    claims_nothing_more(&indep_ok);
    let (shared_ok, _) = ask_panel(&orig_panel, true);
    assert_eq!(shared_ok.exit, 0, "{}", shared_ok.line);
    assert!(shared_ok.payload().get("joint").is_some());
    claims_nothing_more(&shared_ok);
    lines.extend([indep_ok.line, shared_ok.line]);

    // Legitimate multi-axis calibration uncertainty stays accepted in trace and panel.
    let legit_panel = Panel::new("cal-legit")
        .edit(
            "a-wet.tack",
            "sample=0,0\nsample=0.001,3\nsample=0.002,0\n",
            "sample=0,-1\nsample=0.001,3\nsample=0.002,-1\n",
        )
        .edit(
            "a-wet.tack",
            "baseline_offset_n=0,0",
            "baseline_offset_n=-0.5,0.5",
        )
        .edit("a-wet.tack", "force_gain=1,2", "force_gain=0.9,1.1")
        .edit(
            "a-wet.tack",
            "separation_gain=1,1",
            "separation_gain=0.9,1.1",
        )
        .edit(
            "a-wet.tack",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0.00009,0.00011",
        );
    let (legit_ran, legit_paths) = ask_panel(&legit_panel, false);
    assert_eq!(legit_ran.exit, 0, "{}", legit_ran.line);
    claims_nothing_more(&legit_ran);
    let legit_trace = tack("trace", &[&legit_paths[1]]);
    assert_eq!(legit_trace.exit, 0, "{}", legit_trace.line);
    claims_nothing_more(&legit_trace);
    lines.extend([legit_ran.line, legit_trace.line]);

    // 1. Calibrated area: exact 0.01 m² cap passes; just beyond (including exact fraction) and 105 mm²-as-m² refuse.
    let area_at = Panel::new("cal-area-at").edit(
        "a-wet.tack",
        "area_support_m2=0.0001,0.0001",
        "area_support_m2=0.0001,0.01",
    );
    let (ran, paths) = ask_panel(&area_at, false);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    claims_nothing_more(&ran);
    let trace_at = tack("trace", &[&paths[1]]);
    assert_eq!(trace_at.exit, 0, "{}", trace_at.line);
    lines.extend([ran.line, trace_at.line]);

    let tiny_over_area = "10000000000000001/1000000000000000000";
    for (name, upper, detail) in [
        ("cal-area-tiny", tiny_over_area, tiny_over_area),
        ("cal-area-105", "105", "105 m²"),
    ] {
        let panel = Panel::new(name).edit(
            "a-wet.tack",
            "area_support_m2=0.0001,0.0001",
            &format!("area_support_m2=0.0001,{upper}"),
        );
        let (indep, paths) = ask_panel(&panel, false);
        assert_out_of_range(&indep, &paths[1], "area_support_m2", detail);
        let (shared, _) = ask_panel(&panel, true);
        assert_out_of_range(&shared, &paths[1], "area_support_m2", detail);
        let one = tack("trace", &[&paths[1]]);
        assert_out_of_range(&one, &paths[1], "area_support_m2", detail);
        lines.extend([indep.line, shared.line, one.line]);
    }

    // Post-horizon trace with out-of-range calibrated area is still refused.
    let post_horizon = Panel::new("cal-post-horizon")
        .edit("panel.exposure", "horizon_s=20", "horizon_s=10")
        .edit(
            "a-dry.tack",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0.0001,105",
        );
    let (ran, paths) = ask_panel(&post_horizon, false);
    assert_out_of_range(&ran, &paths[2], "area_support_m2", "105 m²");
    lines.push(ran.line);

    // 2. Calibrated travel: exact 0.1 m cap passes; just beyond refuses in trace and panel.
    let travel_at = save(
        &dir,
        "travel-at.tack",
        &with_cal(SINGLE, "0,0", "1,1", "1,20", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&travel_at]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    let travel_over = save(
        &dir,
        "travel-over.tack",
        &with_cal(SINGLE, "0,0", "1,1", "1,2001/100", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&travel_over]);
    assert_out_of_range(&ran, &travel_over, "separation_gain", "0.10005 m");
    lines.push(ran.line);

    let panel_travel_at = Panel::new("cal-travel-at").edit(
        "a-wet.tack",
        "separation_gain=1,1",
        "separation_gain=1,50",
    );
    let (ran, _) = ask_panel(&panel_travel_at, false);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    let panel_travel_over = Panel::new("cal-travel-over").edit(
        "a-wet.tack",
        "separation_gain=1,1",
        "separation_gain=1,5001/100",
    );
    for shared in [false, true] {
        let (ran, paths) = ask_panel(&panel_travel_over, shared);
        assert_out_of_range(&ran, &paths[1], "separation_gain", "0.10002 m");
        lines.push(ran.line);
    }

    // 3. Calibrated loaded pull: tested via separation_gain and via negative baseline_offset_n.lo.
    let thin = swap(
        SINGLE,
        "film_thickness_m=1/10000",
        "film_thickness_m=1/200000",
    );
    let pull_at = save(
        &dir,
        "pull-sep-at.tack",
        &with_cal(&thin, "0,0", "1,1", "1,5/2", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&pull_at]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    let pull_over = save(
        &dir,
        "pull-sep-over.tack",
        &with_cal(&thin, "0,0", "1,1", "1,2501/1000", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&pull_over]);
    assert_out_of_range(&ran, &pull_over, "separation_gain", "0.005002 m");
    lines.push(ran.line);

    // At 0.006 m (> 1000 * 5 µm = 0.005 m), sample force is -1/5 N while peak is 2 N.
    // Pulling condition 9*b <= 10*(-1/5) - 2 = -4 triggers at b <= -4/9; positive offset never widens pull.
    let offset_pull_base = swap(
        &thin,
        "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n",
        "sample=0,-2\nsample=0.002,2\nsample=0.006,-1/5\nsample=0.01,-2\n",
    );
    for (name, offset) in [
        ("pull-pos-offset.tack", "0,1/2"),
        ("pull-neg-just-in.tack", "-3991/9000,0"),
    ] {
        let file = save(
            &dir,
            name,
            &with_cal(&offset_pull_base, offset, "1,1", "1,1", "0.0001,0.0001"),
        );
        let ran = tack("trace", &[&file]);
        assert_eq!(ran.exit, 0, "{name}: {}", ran.line);
        lines.push(ran.line);
    }
    let pull_neg_over = save(
        &dir,
        "pull-neg-over.tack",
        &with_cal(&offset_pull_base, "-4/9,0", "1,1", "1,1", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&pull_neg_over]);
    assert_out_of_range(&ran, &pull_neg_over, "baseline_offset_n", "0.006 m");
    lines.push(ran.line);

    let mut panel_pull = Panel::new("cal-pull-panel");
    for (name, _) in TRACES {
        panel_pull = panel_pull.edit(
            name,
            "film_thickness_m=1/10000",
            "film_thickness_m=1/200000",
        );
    }
    let panel_pull_at = panel_pull.edit("a-wet.tack", "separation_gain=1,1", "separation_gain=1,5");
    let (ran, _) = ask_panel(&panel_pull_at, false);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    let mut panel_pull_over = Panel::new("cal-pull-panel-over");
    for (name, _) in TRACES {
        panel_pull_over = panel_pull_over.edit(
            name,
            "film_thickness_m=1/10000",
            "film_thickness_m=1/200000",
        );
    }
    let panel_pull_over = panel_pull_over.edit(
        "a-wet.tack",
        "separation_gain=1,1",
        "separation_gain=1,501/100",
    );
    for shared in [false, true] {
        let (ran, paths) = ask_panel(&panel_pull_over, shared);
        assert_out_of_range(&ran, &paths[1], "separation_gain", "0.00501 m");
        lines.push(ran.line);
    }

    // 4. Calibrated peak tensile stress: via force_gain (independent + shared), area_support_m2.lo, and offset sign.
    let mut gain_at = Panel::new("cal-gain-at");
    let mut gain_over = Panel::new("cal-gain-over");
    for (name, _) in TRACES {
        gain_at = gain_at.edit(name, "force_gain=1,2", "force_gain=1,1000/3");
        gain_over = gain_over.edit(name, "force_gain=1,2", "force_gain=1,1001/3");
    }
    let (ran_indep, _) = ask_panel(&gain_at, false);
    let (ran_shared, paths_at) = ask_panel(&gain_at, true);
    let ran_trace = tack("trace", &[&paths_at[1]]);
    for ran in [&ran_indep, &ran_shared, &ran_trace] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        claims_nothing_more(ran);
    }
    assert!(ran_shared.payload().get("joint").is_some());
    lines.extend([ran_indep.line, ran_shared.line, ran_trace.line]);

    let (ran_indep, paths_over) = ask_panel(&gain_over, false);
    let (ran_shared, _) = ask_panel(&gain_over, true);
    let ran_trace = tack("trace", &[&paths_over[1]]);
    for ran in [&ran_indep, &ran_shared, &ran_trace] {
        assert_out_of_range(ran, &paths_over[1], "force_gain", "10010000 Pa");
    }
    lines.extend([ran_indep.line, ran_shared.line, ran_trace.line]);

    // Lower area bound pushing stress to/past 10 MPa under event=terminal (control: A=no, above 0..1).
    let term_at = Panel::new("cal-area-lo-at")
        .edit("panel.exposure", "event=first", "event=terminal")
        .edit(
            "a-dry.tack",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=1/5000000,0.0001",
        );
    let (ran, _) = ask_panel(&term_at, false);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    let term_over = Panel::new("cal-area-lo-over")
        .edit("panel.exposure", "event=first", "event=terminal")
        .edit(
            "a-dry.tack",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=1/5000001,0.0001",
        );
    let (ran, paths) = ask_panel(&term_over, false);
    assert_out_of_range(&ran, &paths[2], "area_support_m2", "10000002 Pa");
    lines.push(ran.line);

    // Offset sign: positive baseline offset REDUCES tension and is never treated as tensile stress;
    // negative baseline offset increases tension and obeys the exact 10 MPa cap; pure compression stays 0 Pa.
    let pos_panel = Panel::new("cal-pos-offset").edit(
        "a-wet.tack",
        "baseline_offset_n=0,0",
        "baseline_offset_n=0,2000",
    );
    let (ran, paths) = ask_panel(&pos_panel, false);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(
        counted(&ran),
        "0 to 2 of 2 | A wet no yes; B wet open yes; B dry open yes"
    );
    let pos_trace = tack("trace", &[&paths[1]]);
    assert_eq!(pos_trace.exit, 0, "{}", pos_trace.line);
    assert_eq!(
        pos_trace.payload().at("exact.with_calibration.work_j_m2"),
        Some(&Value::parse(r#"["0","60"]"#).unwrap())
    );
    lines.extend([ran.line, pos_trace.line]);

    let samples = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let neg_at = save(
        &dir,
        "neg-offset-at.tack",
        &with_cal(
            &swap(
                SINGLE,
                samples,
                "sample=0,-997\nsample=0.001,3\nsample=0.002,-997\n",
            ),
            "-997,0",
            "1,1",
            "1,1",
            "0.0001,0.0001",
        ),
    );
    let ran = tack("trace", &[&neg_at]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(
        ran.payload().at("exact.with_calibration.max_stress_pa"),
        Some(&Value::parse(r#"["30000","10000000"]"#).unwrap())
    );
    lines.push(ran.line);

    let neg_over = save(
        &dir,
        "neg-offset-over.tack",
        &with_cal(
            &swap(
                SINGLE,
                samples,
                "sample=0,-998\nsample=0.001,3\nsample=0.002,-998\n",
            ),
            "-998,0",
            "1,1",
            "1,1",
            "0.0001,0.0001",
        ),
    );
    let ran = tack("trace", &[&neg_over]);
    assert_out_of_range(&ran, &neg_over, "baseline_offset_n", "10010000 Pa");
    lines.push(ran.line);

    // Pure compression stays zero tensile stress across the calibration box.
    let pure_comp = save(
        &dir,
        "pure-compression.tack",
        &with_cal(
            &swap(
                SINGLE,
                samples,
                "sample=0,-2000\nsample=0.001,-1500\nsample=0.002,-2000\n",
            ),
            "-1000,0",
            "1,1",
            "1,1",
            "0.0001,0.0001",
        ),
    );
    let ran = tack("trace", &[&pure_comp]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.exact.max_stress_pa"), Some("0"));
    assert_eq!(
        ran.payload().at("exact.with_calibration.max_stress_pa"),
        Some(&Value::parse(r#"["0","0"]"#).unwrap())
    );
    lines.push(ran.line);

    // Zero-crossing only at offset.lo: nominally compressive, tensile at offset.lo.
    let cross_base = swap(
        SINGLE,
        samples,
        "sample=0,-2000\nsample=0.001,-500\nsample=0.002,-2000\n",
    );
    let cross_at = save(
        &dir,
        "cross-at.tack",
        &with_cal(&cross_base, "-1500,0", "1,1", "1,1", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&cross_at]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("payload.exact.max_stress_pa"), Some("0"));
    assert_eq!(
        ran.payload().at("exact.with_calibration.max_stress_pa"),
        Some(&Value::parse(r#"["0","10000000"]"#).unwrap())
    );
    lines.push(ran.line);

    let cross_over = save(
        &dir,
        "cross-over.tack",
        &with_cal(&cross_base, "-1501,0", "1,1", "1,1", "0.0001,0.0001"),
    );
    let ran = tack("trace", &[&cross_over]);
    assert_out_of_range(&ran, &cross_over, "baseline_offset_n", "10010000 Pa");
    lines.push(ran.line);

    // 5. Existing invalid-calibration error precedence is preserved in both trace and panel.
    for (name, old, new, expected_reason) in [
        (
            "inv-area-zero",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0,105",
            "`area_support_m2=0,105`, and an area is larger than 0",
        ),
        (
            "inv-area-disjoint",
            "area_support_m2=0.0001,0.0001",
            "area_support_m2=0.0002,105",
            "`area_support_m2=0.0002,105`, and `original_area_m2=0.0001` is not between them",
        ),
        (
            "inv-force-gain",
            "force_gain=1,2",
            "force_gain=2,10000",
            "`force_gain=2,10000`, and 1 is not between them",
        ),
        (
            "inv-sep-gain",
            "separation_gain=1,1",
            "separation_gain=2,100",
            "`separation_gain=2,100`, and 1 is not between them",
        ),
        (
            "inv-offset-no-zero",
            "baseline_offset_n=0,0",
            "baseline_offset_n=1,2",
            "`baseline_offset_n=1,2`, and 0 is not between them",
        ),
        (
            "inv-offset-onset",
            "baseline_offset_n=0,0",
            "baseline_offset_n=-1000,0",
            "omits a tensile onset: the first sample is above the lowest baseline that `baseline_offset_n` allows",
        ),
    ] {
        let panel = Panel::new(name).edit("a-wet.tack", old, new);
        let (panel_ran, paths) = ask_panel(&panel, false);
        let trace_ran = tack("trace", &[&paths[1]]);
        for ran in [&panel_ran, &trace_ran] {
            assert_eq!(
                (ran.exit, ran.code()),
                (2, UNDEFINED),
                "{name}: {}",
                ran.line
            );
            claims_nothing_more(ran);
            let what = ran.text("refusal.what").unwrap();
            assert!(
                what.contains("a-wet.tack")
                    && what.contains(expected_reason)
                    && !what.contains("takes for a tack test"),
                "{name}: {what}"
            );
        }
        lines.extend([panel_ran.line, trace_ran.line]);
    }
    assert_valid(&lines);
}

/// fc-bd-001-hn4v5: outward rounding of calibrated work is disclosed on `tack trace` and work
/// `tack panel`, absent on honest calibrated inputs, and absent on peak-stress-only panels.
#[test]
fn calibrated_work_rounding_is_disclosed_on_trace_and_work_panel_only() {
    let dir = scratch("cal-work-rounding");
    let single_samples = "sample=0,-2\nsample=0.002,2\nsample=0.005,-1\n";
    let wet_samples = "sample=0,0\nsample=0.001,3\nsample=0.002,0\n";
    let offset_samples =
        "sample=0,-0.5\nsample=0.0000123,-0.000000000001\nsample=0.0000234,-0.512345678901\n";
    let honest_samples = "sample=0,-0.5\nsample=0.001,2\nsample=0.002,-0.5\n";
    let offset_cal = "calibration_source=synthetic offset bounds\nbaseline_offset_n=-0.5,0.5\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001\n";
    let trace_doc =
        |samples: &str| format!("{}{offset_cal}", swap(SINGLE, single_samples, samples));
    let rounded_disclosures = |ran: &Ran| {
        list(ran, "limitations")
            .iter()
            .filter(|limit| {
                limit
                    .as_str()
                    .is_some_and(|text| text.contains("rounded outwards"))
            })
            .count()
    };

    let mut lines = Vec::new();

    // 1. Offset-only rounding on `fchem tack trace`: nominal work is exact 0, calibrated work
    // rounds outwards at baseline_offset_n.lo and must emit the outward-rounding disclosure
    // without falsely claiming no tension across the calibration box or "so often" crossings.
    let offset_file = save(&dir, "offset-only.tack", &trace_doc(offset_samples));
    let trace_offset = tack("trace", &[&offset_file]);
    assert_eq!(trace_offset.exit, 0, "{}", trace_offset.line);
    claims_nothing_more(&trace_offset);
    assert_eq!(trace_offset.text("payload.exact.max_stress_pa"), Some("0"));
    assert_eq!(trace_offset.text("payload.exact.work_j_m2"), Some("0"));
    assert_eq!(
        trace_offset
            .payload()
            .at("exact.with_calibration.max_stress_pa"),
        Some(&Value::parse(r#"["0","499999999999/100000000"]"#).unwrap())
    );
    assert_eq!(
        trace_offset.text("payload.exact.with_calibration.work_j_m2.0"),
        Some("0")
    );
    assert!(
        trace_offset
            .text("payload.exact.with_calibration.work_j_m2.1")
            .is_some_and(|fraction| fraction.contains('/')),
        "{}",
        trace_offset.line
    );
    assert_eq!(
        trace_offset.payload().at("with_calibration.work"),
        Some(&Value::parse(r#"{"lo":0.000000,"hi":0.057832,"unit":"J/m2"}"#).unwrap())
    );
    assert_eq!(
        rounded_disclosures(&trace_offset),
        1,
        "{}",
        trace_offset.line
    );
    assert!(
        !trace_offset.line.contains("so often"),
        "{}",
        trace_offset.line
    );
    assert!(
        !trace_offset.line.contains("No sample shows tension")
            && !trace_offset
                .line
                .contains("so the peak and the work are zero"),
        "{}",
        trace_offset.line
    );
    assert!(
        list(&trace_offset, "limitations").iter().any(|limit| {
            limit.as_str().is_some_and(|text| {
                text.contains("nominal peak and work are zero")
                    && text.contains("baseline-offset bounds still allow positive tension")
            })
        }),
        "{}",
        trace_offset.line
    );
    lines.push(trace_offset.line);

    // 1b. Calibrated pure-compression control: both nominal and calibrated tension are zero, so
    // the zero-tension limitation still applies and no rounding disclosure is emitted.
    let zero_box_file = save(
        &dir,
        "zero-box.tack",
        &trace_doc("sample=0,-2\nsample=0.001,-1.5\nsample=0.002,-2\n"),
    );
    let trace_zero = tack("trace", &[&zero_box_file]);
    assert_eq!(trace_zero.exit, 0, "{}", trace_zero.line);
    claims_nothing_more(&trace_zero);
    assert_eq!(trace_zero.text("payload.exact.max_stress_pa"), Some("0"));
    assert_eq!(trace_zero.text("payload.exact.work_j_m2"), Some("0"));
    assert_eq!(
        trace_zero
            .payload()
            .at("exact.with_calibration.max_stress_pa"),
        Some(&Value::parse(r#"["0","0"]"#).unwrap())
    );
    assert_eq!(
        trace_zero.payload().at("exact.with_calibration.work_j_m2"),
        Some(&Value::parse(r#"["0","0"]"#).unwrap())
    );
    assert!(
        list(&trace_zero, "limitations").iter().any(|limit| {
            limit
                .as_str()
                .is_some_and(|text| text.starts_with("No sample shows tension"))
        }),
        "{}",
        trace_zero.line
    );
    assert_eq!(rounded_disclosures(&trace_zero), 0, "{}", trace_zero.line);
    lines.push(trace_zero.line);

    // 1c. Single-crossing uncalibrated rounding: one 12-decimal crossing rounds work outwards
    // without claiming many crossings.
    let single_crossing_file = save(
        &dir,
        "single-crossing.tack",
        &swap(
            SINGLE,
            single_samples,
            "sample=0,0\nsample=0.0000123,1.234567890123\nsample=0.0000234,-0.012345678901\n",
        ),
    );
    let trace_single = tack("trace", &[&single_crossing_file]);
    assert_eq!(trace_single.exit, 0, "{}", trace_single.line);
    claims_nothing_more(&trace_single);
    assert_eq!(
        trace_single.payload().at("exact.work_j_m2"),
        Some(&Value::Null)
    );
    assert_eq!(
        rounded_disclosures(&trace_single),
        1,
        "{}",
        trace_single.line
    );
    assert!(
        !trace_single.line.contains("so often"),
        "{}",
        trace_single.line
    );
    lines.push(trace_single.line);

    // 2. Offset-only rounding on `fchem tack panel` with `endpoint=probe_tack_work`: disclosed.
    let work_panel = Panel::new("cal-work-rounding-work")
        .edit("a-wet.tack", wet_samples, offset_samples)
        .edit(
            "a-wet.tack",
            "baseline_offset_n=0,0",
            "baseline_offset_n=-0.5,0.5",
        )
        .edit("a-wet.tack", "force_gain=1,2", "force_gain=1,1");
    let panel_work = work_panel.ask();
    assert_eq!(panel_work.exit, 0, "{}", panel_work.line);
    claims_nothing_more(&panel_work);
    assert_eq!(
        counted(&panel_work),
        "0 to 1 of 2 | B wet open yes; B dry open yes"
    );
    assert_eq!(
        rows(
            &panel_work,
            "visits",
            &["specimen", "checkpoint", "lo", "hi", "state"]
        )
        .split("; ")
        .next(),
        Some("A wet 0.000000 0.057832 not above")
    );
    assert_eq!(rounded_disclosures(&panel_work), 1, "{}", panel_work.line);
    assert!(!panel_work.line.contains("so often"), "{}", panel_work.line);
    lines.push(panel_work.line);

    // 3. Peak-only control: the same offset-only rounding trace under `probe_tack_max_stress`
    // does not report rounded work, so it must not emit the rounding disclosure.
    let peak_panel = Panel::new("cal-work-rounding-peak")
        .edit("panel.exposure", "probe_tack_work", "probe_tack_max_stress")
        .edit("panel.exposure", "threshold=20\n", "threshold=20000\n")
        .edit("panel.exposure", "unit=J/m2", "unit=Pa")
        .edit("a-wet.tack", wet_samples, offset_samples)
        .edit(
            "a-wet.tack",
            "baseline_offset_n=0,0",
            "baseline_offset_n=-0.5,0.5",
        )
        .edit("a-wet.tack", "force_gain=1,2", "force_gain=1,1");
    let panel_peak = peak_panel.ask();
    assert_eq!(panel_peak.exit, 0, "{}", panel_peak.line);
    claims_nothing_more(&panel_peak);
    assert_eq!(
        counted(&panel_peak),
        "0 to 1 of 2 | B wet open yes; B dry open yes"
    );
    assert_eq!(
        list(&panel_peak, "visits")[0].get("exact"),
        Some(&Value::parse(r#"["0","499999999999/100000000"]"#).unwrap())
    );
    assert_eq!(rounded_disclosures(&panel_peak), 0, "{}", panel_peak.line);
    lines.push(panel_peak.line);

    // 4. Honest control on `trace` and work `panel`: exact calibrated bounds emit no disclosure.
    let honest_file = save(&dir, "honest.tack", &trace_doc(honest_samples));
    let trace_honest = tack("trace", &[&honest_file]);
    assert_eq!(trace_honest.exit, 0, "{}", trace_honest.line);
    claims_nothing_more(&trace_honest);
    assert_eq!(trace_honest.text("payload.exact.work_j_m2"), Some("16"));
    assert_eq!(
        trace_honest
            .payload()
            .at("exact.with_calibration.work_j_m2"),
        Some(&Value::parse(r#"["9","25"]"#).unwrap())
    );
    assert_eq!(
        rounded_disclosures(&trace_honest),
        0,
        "{}",
        trace_honest.line
    );
    lines.push(trace_honest.line);

    let honest_panel = Panel::new("cal-work-rounding-honest")
        .edit("a-wet.tack", wet_samples, honest_samples)
        .edit(
            "a-wet.tack",
            "baseline_offset_n=0,0",
            "baseline_offset_n=-0.5,0.5",
        )
        .edit("a-wet.tack", "force_gain=1,2", "force_gain=1,1");
    let panel_honest = honest_panel.ask();
    assert_eq!(panel_honest.exit, 0, "{}", panel_honest.line);
    claims_nothing_more(&panel_honest);
    assert_eq!(
        counted(&panel_honest),
        "0 to 2 of 2 | A wet no yes; B wet open yes; B dry open yes"
    );
    assert_eq!(
        list(&panel_honest, "visits")[0].get("exact"),
        Some(&Value::parse(r#"["9","25"]"#).unwrap())
    );
    assert_eq!(
        rounded_disclosures(&panel_honest),
        0,
        "{}",
        panel_honest.line
    );
    lines.push(panel_honest.line);

    assert_valid(&lines);
}

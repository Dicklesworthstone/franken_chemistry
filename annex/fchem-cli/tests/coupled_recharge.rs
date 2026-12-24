//! `fchem meso coupled-recharge` through the binary. Every value here is made up.
//!
//! The expected numbers come from a separate integration in this file.
#![forbid(unsafe_code)]

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const HOUR: f64 = 3600.0;
const NIGHT: f64 = 25200.0;

fn verb() -> &'static Verb {
    let path = ["meso", "coupled-recharge"];
    VERBS.iter().find(|verb| verb.path == path).unwrap()
}

fn ask(args: &[&str]) -> Ran {
    fchem(&[verb().path, args].concat())
}

/// The documented example with the word `after` places behind the first `flag` replaced.
fn with<'a>(flag: &str, after: usize, word: &'a str) -> Vec<&'a str> {
    let mut args = verb().example.to_vec();
    let at = args.iter().position(|w| *w == flag).unwrap();
    args[at + after] = word;
    args
}

/// The pad of the example on something that warms up, for the same two stages.
fn on_a_receiver(joules_per_kelvin: &'static str) -> Vec<&'static str> {
    let example = verb().example;
    let place = |flag: &str| example.iter().position(|w| *w == flag).unwrap();
    let receiver = "2000 2000 illustrative x --bath-initial-temperature-k 295 295 illustrative x --bath-temperature-domain 285 299 --bath-assumption x --contact-stage hour 3600 3600 illustrative x 0.2 0.2 illustrative x --contact-stage night 25200 25200 illustrative x 0.2 0.2 illustrative x --population";
    let mut args = vec!["--bath-capacity-j-k"];
    args.extend(receiver.split(' '));
    args[1..3].fill(joules_per_kelvin);
    args.extend(&example[..place("--stage")]);
    args.extend(&example[place("--controls")..]);
    args
}

/// Temperature of the pad, temperature of its surroundings and crystallized share after `seconds`, by fourth-order steps of
/// half a second. The pad has 150 J/K and 2000 J to give off, loses 0.2 W/K, and its capsules solidify at exp(295 K − T) in
/// 600 s. Without a `receiver` the surroundings stay at 295 K.
fn separately(seconds: f64, receiver: Option<f64>) -> [f64; 3] {
    let slope = |[pad, around, depth]: [f64; 3]| {
        let rate = (295.0 - pad).exp() / 600.0;
        let flow = 0.2 * (around - pad);
        [
            (flow + 2000.0 * rate * (-depth).exp()) / 150.0,
            receiver.map_or(0.0, |capacity| -flow / capacity),
            rate,
        ]
    };
    let after = |state: [f64; 3], slope: [f64; 3], h: f64| -> [f64; 3] {
        std::array::from_fn(|i| state[i] + h * slope[i])
    };
    let mut state = [295.0, 295.0, 0.0];
    for _ in 0..(seconds * 2.0) as usize {
        let a = slope(state);
        let b = slope(after(state, a, 0.25));
        let c = slope(after(state, b, 0.25));
        let d = slope(after(state, c, 0.5));
        state = std::array::from_fn(|i| state[i] + (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]) / 12.0);
    }
    [state[0], state[1], 1.0 - (-state[2]).exp()]
}

fn number(record: &Value, path: &str) -> f64 {
    let Some(Value::Number(text)) = record.at(path) else {
        panic!("no number at {path}");
    };
    text.parse().unwrap()
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-98xe7",
        stage: "coupled-recharge",
        detail: format!("\"what\":{},\"exit\":{}", json::string(what), ran.exit),
        inputs: format!(
            "{{\"arguments\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected}"
    );
}

/// The words of a command line that quotes with ' only.
fn words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    for (at, part) in line.replace("\\\n", " ").split('\'').enumerate() {
        if at % 2 == 1 {
            words.push(part.to_owned());
        } else {
            words.extend(part.split_whitespace().map(str::to_owned));
        }
    }
    words
}

#[test]
fn the_pad_of_the_readme_recharges_as_a_separate_integration_says() {
    let ran = ask(verb().example);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let stages = ran.payload().get("stages").unwrap().as_array().unwrap();
    assert_eq!(stages.len(), 2);
    for (stage, seconds) in stages.iter().zip([HOUR, HOUR + NIGHT]) {
        let [pad, _, share] = separately(seconds, None);
        near(number(stage, "temperature_k"), pad, 3e-5);
        near(number(stage, "crystallized_energy_fraction"), share, 3e-6);
        let left = number(stage, "remaining_crystallization_energy_j");
        near(left, 2000.0 * (1.0 - share), 6e-3);
    }

    // The README shows this command, and its figures are those of this answer.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let start = "```bash\nfchem meso coupled-recharge ";
    let (_, text) = guide.split_once(start).unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    assert_eq!(words(command), verb().example);
    let first = &stages[0];
    let share = 100.0 * number(first, "crystallized_energy_fraction");
    let warmer = number(first, "temperature_k") - 295.0;
    let without_heat = 100.0 * (1.0 - (-HOUR / 600.0).exp());
    for figure in [
        format!("{share:.1}%"),
        format!("{warmer:.1} K warmer"),
        format!("{without_heat:.1}%"),
    ] {
        assert!(text.contains(&figure), "{figure}: {text}");
    }
    log(&ran, "example");
    assert_valid(&[ran.line]);
}

#[test]
fn surroundings_that_warm_up_slow_the_recharge_down() {
    let ran = ask(&on_a_receiver("2000"));
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let stages = ran.payload().at("coupled.stages").unwrap();
    let stages = stages.as_array().unwrap();
    assert_eq!(stages.len(), 2);
    for (stage, seconds) in stages.iter().zip([HOUR, HOUR + NIGHT]) {
        let [pad, around, share] = separately(seconds, Some(2000.0));
        near(number(stage, "specimen.temperature_k"), pad, 3e-5);
        near(number(stage, "bath_temperature_k"), around, 3e-5);
        let found = number(stage, "specimen.crystallized_energy_fraction");
        near(found, share, 3e-6);
        let [_, _, fixed] = separately(seconds, None);
        assert!(found < fixed);
    }
    log(&ran, "receiver");
    assert_valid(&[ran.line]);
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    let example = verb().example;
    let mut late = example.to_vec();
    late.push("--contact-stage");
    let stage = example.iter().position(|w| *w == "--stage").unwrap();
    let mut both = on_a_receiver("2000");
    both.extend(&example[stage..stage + 14]);
    // The two ends of a range count from the flag: `--stage` has its room temperatures at 6 and 7.
    let twice = |flag: &str, after: usize, word: &'static str| {
        let mut args = with(flag, after, word);
        let at = args.iter().position(|w| *w == flag).unwrap();
        args[at + after + 1] = word;
        args
    };
    let mut runs = Vec::new();
    for (args, code, what, fix) in [
        // Temperatures in °C, and a radius in µm.
        (
            twice("--initial-temperature-k", 1, "22"),
            OUTSIDE,
            "--initial-temperature-k: 22 K",
            "295.15 K",
        ),
        (
            twice("--stage", 6, "22"),
            OUTSIDE,
            "--stage: 22 K",
            "295.15 K",
        ),
        (
            twice("--class", 3, "5"),
            OUTSIDE,
            "a radius of 5 m",
            "5 µm is 0.000005 m",
        ),
        // The blanket lets out less than the capsules release just below the melting point.
        (
            twice("--stage", 10, "0.01"),
            OUTSIDE,
            "take up 0.0400 W",
            "",
        ),
        // The options of a receiver behind those of the pad, and a fixed temperature beside a receiver.
        (
            late,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "--contact-stage belongs to a receiver",
            "Begin with --bath-capacity-j-k",
        ),
        (
            both,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "cannot accept --stage",
            "",
        ),
    ] {
        let ran = ask(&args);
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        let said = |field: &str| ran.text(field).unwrap().to_owned();
        assert!(said("refusal.what").contains(what), "{}", ran.line);
        assert!(said("refusal.fix").contains(fix), "{}", ran.line);
        log(&ran, what);
        runs.push(ran.line);
    }
    // The help names the options of both forms.
    let help = ask(&["--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    let receiver = on_a_receiver("2000");
    for option in receiver.iter().chain(example) {
        let named = !option.starts_with("--") || help.line.contains(option);
        assert!(named, "{option}: {}", help.line);
    }
    log(&help, "help");
    runs.push(help.line);
    assert_valid(&runs);
}

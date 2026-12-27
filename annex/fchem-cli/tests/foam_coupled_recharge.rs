//! `fchem meso foam-coupled-recharge` through the binary. Every value here is made up.
//!
//! The masses are worked out in this file from the amounts in the recipe, and the night from a separate integration.
#![forbid(unsafe_code)]

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const OUTSIDE: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const HOUR: f64 = 3600.0;
const NIGHT: f64 = 25200.0;
const WEIGHED: &str = "docs/examples/recipe_coupled_weighing.toml";

fn verb() -> &'static Verb {
    let path = ["meso", "foam-coupled-recharge"];
    VERBS.iter().find(|verb| verb.path == path).unwrap()
}

fn ask(args: &[&str]) -> Ran {
    fchem(&[verb().path, args].concat())
}

fn place(flag: &str) -> usize {
    verb().example.iter().position(|w| *w == flag).unwrap()
}

/// The documented example with the word `after` places behind the first `flag` replaced.
fn with<'a>(flag: &str, after: usize, word: &'a str) -> Vec<&'a str> {
    let mut args = verb().example.to_vec();
    args[place(flag) + after] = word;
    args
}

/// The night of the example for a pad that was weighed. Eight feeds of 10 g each went in, and 50 g came out with all of the
/// capsules.
fn weighed(pad_g: &'static str) -> Vec<&'static str> {
    let example = verb().example;
    let mut args = example[..place("--foam")].to_vec();
    let point = place("--physical-point");
    let chosen = [
        "--balance-point",
        "1",
        "0",
        pad_g,
        "0.85",
        "200",
        "1.5",
        "x",
    ];
    args.splice(point..point + 6, chosen);
    for slot in "polyol_a polyol_b water deoa surfactant catalysts mpcm pmdi".split(' ') {
        args.extend(["--feed-reading", slot, "10"]);
    }
    args.extend(["--weighed-article", example[place("--recipe") + 1], WEIGHED]);
    args
}

struct Pad {
    grams: f64,
    core: f64,
}

/// 100 g of the recipe after 2.3 g of CO2 have left, with 0.85 g of core in each gram of capsules.
fn cast() -> Pad {
    let hydroxyl = (70.0 * 56.0 + 30.0 * 170.0) / 56105.0;
    let amine = 3.0 * 0.5 / 105.14;
    // In mol. One water takes two isocyanate groups. The file doses the isocyanate for index 90, at the labelled values.
    let isocyanate = 0.9 * (hydroxyl + amine + 2.0 * 1.8 / 18.015) * 4201.7 / 31.0;
    let batch = 70.0 + 30.0 + 1.8 + 0.5 + 1.0 + 0.3 + 15.0 + isocyanate;
    Pad {
        grams: 100.0 - 2.3,
        core: 0.85 * 15.0 * 100.0 / batch,
    }
}

impl Pad {
    /// Temperature and solid share after `seconds` in a room at 295 K, by fourth-order steps of half a second. Each gram of
    /// core gives off 200 J, each gram of pad takes 1.5 J/K, the pad loses 0.2 W/K, and its capsules solidify at
    /// exp(295 K − T) in 600 s.
    fn after(&self, seconds: f64) -> [f64; 2] {
        let slope = |[pad, depth]: [f64; 2]| {
            let rate = (295.0 - pad).exp() / 600.0;
            let gained = 0.2 * (295.0 - pad) + 200.0 * self.core * rate * (-depth).exp();
            [gained / (1.5 * self.grams), rate]
        };
        let moved = |state: [f64; 2], slope: [f64; 2], h: f64| -> [f64; 2] {
            std::array::from_fn(|i| state[i] + h * slope[i])
        };
        let mut state = [295.0, 0.0];
        for _ in 0..(seconds * 2.0) as usize {
            let a = slope(state);
            let b = slope(moved(state, a, 0.25));
            let c = slope(moved(state, b, 0.25));
            let d = slope(moved(state, c, 0.5));
            state =
                std::array::from_fn(|i| state[i] + (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]) / 12.0);
        }
        [state[0], 1.0 - (-state[1]).exp()]
    }

    /// Compare both stages of an answer with the night worked out here. `melting` is the heat of melting in J per gram of core.
    fn check(&self, record: &Value, melting: [f64; 2]) {
        let stages = record.at("coupled.stages").and_then(Value::as_array);
        let heat = record.get("stage_capacities").and_then(Value::as_array);
        let (stages, heat) = (stages.unwrap(), heat.unwrap());
        assert_eq!((stages.len(), heat.len()), (2, 2));
        for ((stage, heat), seconds) in stages.iter().zip(heat).zip([HOUR, HOUR + NIGHT]) {
            let [pad, solid] = self.after(seconds);
            near(number(stage, "temperature_k"), pad, 3e-5);
            near(number(stage, "crystallized_energy_fraction"), solid, 3e-6);
            for (end, joules) in ["lo", "hi"].into_iter().zip(melting) {
                let all = joules * self.core;
                let found =
                    |field: &str| number(heat, &format!("next_melt_capacity.{field}.{end}"));
                near(found("available_total"), all * solid, 4e-6 * all);
                let per_gram = all * solid / self.grams;
                near(
                    found("available_per_final_mass"),
                    per_gram,
                    4e-6 * all / self.grams,
                );
            }
        }
    }
}

fn number(record: &Value, path: &str) -> f64 {
    let Some(Value::Number(text)) = record.at(path) else {
        panic!("no number at {path}");
    };
    text.parse().unwrap()
}

/// A number that the record writes as a fraction.
fn fraction(record: &Value, path: &str) -> f64 {
    let text = record.at(path).and_then(Value::as_str);
    let text = text.unwrap_or_else(|| panic!("no fraction at {path}"));
    let (above, below) = text.split_once('/').unwrap_or((text, "1"));
    above.parse::<f64>().unwrap() / below.parse::<f64>().unwrap()
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected}"
    );
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-ie2lv",
        stage: "foam-coupled-recharge",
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
fn the_pad_of_the_readme_has_the_masses_and_the_night_worked_out_here() {
    let ran = ask(verb().example);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    let (record, pad) = (ran.payload(), cast());
    let grams = |field: &str| fraction(record, &format!("selected_realization.{field}"));
    near(grams("final_mass_g"), pad.grams, 1e-9);
    near(grams("core_mass_g"), pad.core, 1e-9);
    pad.check(record, [190.0, 210.0]);

    // The README shows this command, and its figures are those of this answer.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let start = "```bash\nfchem meso foam-coupled-recharge ";
    let (_, text) = guide.split_once(start).unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    let text = text.replace('\n', " ");
    assert_eq!(words(command), verb().example);
    let rows = |path: &str| record.at(path).and_then(Value::as_array).unwrap();
    let solid = number(&rows("coupled.stages")[0], "crystallized_energy_fraction");
    let heat = |at: usize| {
        let place = "next_melt_capacity.available_per_final_mass";
        ["lo", "hi"].map(|end| number(&rows("stage_capacities")[at], &format!("{place}.{end}")))
    };
    let ([least, most], [weak, strong]) = (heat(0), heat(1));
    for figure in [
        format!("weighs {:.1} g", grams("final_mass_g")),
        format!("{:.2} g of core", grams("core_mass_g")),
        format!("{:.1}% of the core", 100.0 * solid),
        format!("{least:.1} to {most:.1} J"),
        format!("{weak:.1} to {strong:.1} J"),
    ] {
        assert!(text.contains(&figure), "{figure}: {text}");
    }
    log(&ran, "example");
    assert_valid(&[ran.line]);
}

/// `meso foam` and `meso coupled-recharge`, with the totals carried over by hand, have to give the same two parts.
#[test]
fn the_answer_is_that_of_the_two_separate_commands() {
    let ran = ask(verb().example);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let record = ran.payload();
    let foam = fchem(&[&["meso", "foam"], &verb().example[place("--foam") + 1..]].concat());
    assert_eq!(foam.exit, 0, "{}", foam.line);
    assert_eq!(record.get("foam"), Some(foam.payload()));

    let total = |name: &str| {
        let place = format!("thermal_inventory.{name}.quantity.lo");
        record.at(&place).and_then(Value::as_str).unwrap()
    };
    let (joules, per_kelvin) = (total("crystallization_energy"), total("sensible_capacity"));
    let pad = cast();
    near(
        fraction(
            record,
            "thermal_inventory.crystallization_energy.quantity.lo",
        ),
        200.0 * pad.core,
        1e-7,
    );
    near(
        fraction(record, "thermal_inventory.sensible_capacity.quantity.lo"),
        1.5 * pad.grams,
        1e-9,
    );
    let mut args = vec!["meso", "coupled-recharge"];
    args.extend([
        "--crystallization-energy-j",
        joules,
        joules,
        "illustrative",
        "x",
    ]);
    args.extend([
        "--heat-capacity-j-k",
        per_kelvin,
        per_kelvin,
        "illustrative",
        "x",
    ]);
    args.extend(&verb().example[place("--initial-state")..place("--foam")]);
    let night = fchem(&args);
    assert_eq!(night.exit, 0, "{}", night.line);
    assert_eq!(record.at("coupled.stages"), night.payload().get("stages"));
    log(&night, "separate commands");
}

#[test]
fn a_weighed_pad_recharges_by_its_own_core() {
    let ran = ask(&weighed("50"));
    assert_eq!(ran.exit, 0, "{}", ran.line);
    // All 10 g of capsules are in the 50 g that were weighed. The scan in the record gives 180 to 200 J per gram of core.
    let pad = Pad {
        grams: 50.0,
        core: 8.5,
    };
    let grams = |field: &str| fraction(ran.payload(), &format!("selected_realization.{field}"));
    near(grams("article_mass_g"), pad.grams, 1e-9);
    near(grams("core_mass_g"), pad.core, 1e-9);
    pad.check(ran.payload(), [180.0, 200.0]);
    log(&ran, "weighed");
    assert_valid(&[ran.line]);
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    let example = verb().example;
    let other = format!("fchem:ingredient:{}", "ab".repeat(32));
    let mut runs = Vec::new();
    let mut per_kilogram = with("--specific-sensible-capacity", 1, "1400");
    per_kilogram[place("--specific-sensible-capacity") + 2] = "1600";
    let mut celsius = with("--initial-temperature-k", 1, "22");
    celsius[place("--initial-temperature-k") + 2] = "22";
    let mut microns = with("--class", 3, "5");
    microns[place("--class") + 4] = "5";
    let mut melting_twice = example.to_vec();
    melting_twice[place("--crystallization-dsc") + 8] = "melting";
    let mut totals = example.to_vec();
    totals.splice(
        0..0,
        ["--heat-capacity-j-k", "150", "150", "illustrative", "x"],
    );
    let mut other_share = weighed("50");
    let point = other_share.iter().position(|w| *w == "--balance-point");
    other_share[point.unwrap() + 4] = "0.95";
    for (args, exit, code, what, fix) in [
        (
            per_kilogram,
            2,
            OUTSIDE,
            "--specific-sensible-capacity: 1400 J/(g K)",
            "1400 J/(kg K) is 1.4 J/(g K)",
        ),
        (
            celsius,
            2,
            OUTSIDE,
            "--initial-temperature-k: 22 K",
            "22 °C is 295.15 K",
        ),
        (
            microns,
            2,
            OUTSIDE,
            "--class: a radius of 5 m",
            "5 µm is 0.000005 m",
        ),
        // The capsules of another recipe.
        (
            with("--population-binding", 2, &other),
            2,
            OUTSIDE,
            example[place("--population-binding") + 2],
            "use the id from the message",
        ),
        // Another ingredient of the recipe in the place of the capsules.
        (
            with("--population-binding", 1, "polyol_a"),
            2,
            OUTSIDE,
            "\"polyol_a\" holds no capsules in the recipe, but \"mpcm\" does",
            "Name the slot that holds the capsules",
        ),
        // One value after the other outside the range that the recipe or a scan leaves for it.
        (
            with("--physical-point", 1, "5"),
            2,
            OUTSIDE,
            "escaped CO2, 5 g, is outside its range, 1.9961 to 2.6758 g",
            "",
        ),
        (
            with("--physical-point", 2, "0.95"),
            2,
            OUTSIDE,
            "core share, 0.95, is outside its range, 0.8 to 0.9",
            "",
        ),
        (
            with("--physical-point", 3, "185"),
            2,
            OUTSIDE,
            "heat of crystallization, 185 J/g, is outside its range, 190 to 210 J/g",
            "",
        ),
        (
            with("--physical-point", 4, "2"),
            2,
            OUTSIDE,
            "specific heat, 2 J/(g K), is outside its range, 1.4 to 1.6 J/(g K)",
            "",
        ),
        (
            other_share,
            2,
            OUTSIDE,
            "core share, 0.95, is outside its range, 0.8 to 0.9",
            "",
        ),
        // The scan of melting in the place of the scan of freezing.
        (
            melting_twice,
            2,
            OUTSIDE,
            "separate melting and crystallization DSC branches",
            "",
        ),
        // Totals typed by hand beside those of the recipe.
        (
            totals,
            2,
            "FCHEM-ID-COMPOSITION-UNCLOSED",
            "the recipe derives total heat capacity",
            "",
        ),
        (
            with("--population-binding", 3, "2.5"),
            1,
            "FCHEM-IO-SCHEMA-INVALID",
            "the cycle of --population-binding must be a whole number",
            "",
        ),
        (
            with("--controls", 6, "1e6"),
            1,
            "FCHEM-IO-SCHEMA-INVALID",
            "MAX_WORK, must be a whole number such as 1000000",
            "",
        ),
    ] {
        let ran = ask(&args);
        assert_eq!((ran.exit, ran.code()), (exit, code), "{}", ran.line);
        let said = |field: &str| ran.text(field).unwrap().to_owned();
        assert!(said("refusal.what").contains(what), "{}", ran.line);
        assert!(said("refusal.fix").contains(fix), "{}", ran.line);
        log(&ran, what);
        runs.push(ran.line);
    }
    // The message rounds the ends of a range inwards, so both can be used.
    for grams in ["1.9961", "2.6758"] {
        let ran = ask(&with("--physical-point", 1, grams));
        assert_eq!(ran.exit, 0, "{}", ran.line);
        log(&ran, grams);
        runs.push(ran.line);
    }
    let help = ask(&["--help"]);
    assert_eq!(help.exit, 0, "{}", help.line);
    for option in example.iter().chain(&weighed("50")) {
        let named = !option.starts_with("--") || help.line.contains(option);
        assert!(named, "{option}: {}", help.line);
    }
    log(&help, "help");
    runs.push(help.line);
    assert_valid(&runs);
}

#[test]
fn a_crystallization_heat_in_joules_per_kilogram_is_refused_and_3000_is_answered() {
    let mut both_high = verb().example.to_vec();
    let dsc = place("--crystallization-dsc");
    both_high[dsc + 2] = "190000";
    both_high[dsc + 3] = "210000";

    let mut upper_only = verb().example.to_vec();
    upper_only[dsc + 2] = "200";
    upper_only[dsc + 3] = "210000";

    let mut at_limit = verb().example.to_vec();
    at_limit[dsc + 2] = "190";
    at_limit[dsc + 3] = "3000";

    let mut runs = Vec::new();
    for (label, args) in [
        ("crystallization-dsc 190000..210000", both_high),
        ("crystallization-dsc 200..210000", upper_only),
    ] {
        let ran = ask(&args);
        assert_eq!(ran.exit, 2, "{}", ran.line);
        assert_eq!(ran.code(), OUTSIDE, "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("--crystallization-dsc"), "{what}");
        assert!(what.contains("3000"), "{what}");
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains("210000 J/kg is 210 J/g"), "{fix}");
        log(&ran, label);
        runs.push(ran.line);
    }

    let ok = ask(&at_limit);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    log(&ok, "crystallization-dsc 3000");
    runs.push(ok.line);
    assert_valid(&runs);
}

#[test]
fn a_cool_night_at_290_k_reaches_full_capacity_next_morning() {
    let mut args = verb().example.to_vec();
    let stage_positions: Vec<usize> = args
        .iter()
        .enumerate()
        .filter_map(|(i, w)| (*w == "--stage").then_some(i))
        .collect();
    assert_eq!(stage_positions.len(), 2);
    for at in stage_positions {
        args[at + 6] = "290";
        args[at + 7] = "290";
        args[at + 10] = "1";
        args[at + 11] = "1";
    }
    let ran = ask(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let record = ran.payload();
    let stages = record
        .at("coupled.stages")
        .and_then(Value::as_array)
        .unwrap();
    let capacities = record
        .get("stage_capacities")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!((stages.len(), capacities.len()), (2, 2));
    let morning_stage = &stages[1];
    near(number(morning_stage, "temperature_k"), 290.0, 1e-6);
    near(
        number(morning_stage, "crystallized_energy_fraction"),
        1.0,
        1e-12,
    );
    let pad = cast();
    let morning_heat = &capacities[1];
    for (end, joules) in [("lo", 190.0), ("hi", 210.0)] {
        let full_total = joules * pad.core;
        near(
            number(
                morning_heat,
                &format!("next_melt_capacity.available_total.{end}"),
            ),
            full_total,
            1e-6 * full_total,
        );
        let full_per_g = full_total / pad.grams;
        near(
            number(
                morning_heat,
                &format!("next_melt_capacity.available_per_final_mass.{end}"),
            ),
            full_per_g,
            1e-6 * full_per_g,
        );
    }
    log(&ran, "cool night 290 K");
    assert_valid(&[ran.line]);
}

//! `fchem meso foam` through the binary. Every value here is made up.
//!
//! The expected numbers are worked out in this file, from the amounts and ranges in the recipe.
#![forbid(unsafe_code)]

mod common;
mod run;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const UNCLOSED: &str = "FCHEM-ID-COMPOSITION-UNCLOSED";

fn verb() -> &'static Verb {
    VERBS
        .iter()
        .find(|verb| verb.path == ["meso", "foam"])
        .unwrap()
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

/// The documented example without the `count` words from `flag` on.
fn without(flag: &str, count: usize) -> Vec<&'static str> {
    let mut args = verb().example.to_vec();
    args.drain(place(flag)..place(flag) + count);
    args
}

/// What one kilogram of ingredients gives, each from least to most.
struct Foam {
    gas_g: [f64; 2],
    foam_g: [f64; 2],
    core_share: [f64; 2],
    heat_j: [f64; 2],
    heat_j_per_g: [f64; 2],
}

/// The parts and the ranges are those of the example's recipe file, with `capsules` parts of capsules.
fn separately(capsules: f64) -> Foam {
    let hydroxyl = |a: f64, b: f64| (70.0 * a + 30.0 * b) / 56105.0;
    let amine = 3.0 * 0.5 / 105.14;
    // In mol. One water takes two isocyanate groups and gives one CO2.
    let water = 1.8 / 18.015;
    // The file doses the isocyanate for index 90, at the labelled values.
    let dose = 0.9 * (hydroxyl(56.0, 170.0) + amine + 2.0 * water) * 4201.7 / 31.0;
    let batch = 70.0 + 30.0 + 1.8 + 0.5 + 1.0 + 0.3 + capsules + dose;
    // The least gas: little isocyanate, and all the other groups react before the water. The most: the water comes first.
    let left = dose * 30.5 / 4201.7 - hydroxyl(58.0, 180.0) - amine;
    let all = dose * 31.5 / 4201.7;
    let gas = [left, all].map(|groups| 44.009 * water.min(groups / 2.0));
    let foam = [batch - gas[1], batch - gas[0]];
    let core = [0.8 * capsules, 0.9 * capsules];
    let core_share = [core[0] / foam[1], core[1] / foam[0]];
    let kilo = 1000.0 / batch;
    Foam {
        gas_g: gas.map(|g| kilo * g),
        foam_g: foam.map(|g| kilo * g),
        core_share,
        heat_j: [190.0 * kilo * core[0], 210.0 * kilo * core[1]],
        heat_j_per_g: [190.0 * core_share[0], 210.0 * core_share[1]],
    }
}

/// The two ends of a range, which the record writes as fractions.
fn range(record: &Value, path: &str) -> [f64; 2] {
    ["lo", "hi"].map(|end| {
        let text = record.at(&format!("{path}.{end}")).and_then(Value::as_str);
        let text = text.unwrap_or_else(|| panic!("no range at {path}"));
        let (above, below) = text.split_once('/').unwrap_or((text, "1"));
        above.parse::<f64>().unwrap() / below.parse::<f64>().unwrap()
    })
}

fn near(record: &Value, path: &str, expected: [f64; 2]) {
    for (found, expected) in range(record, path).into_iter().zip(expected) {
        assert!(
            (found - expected).abs() <= 1e-12 * expected.abs(),
            "{path}: {found} differs from {expected}"
        );
    }
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-4tzzp",
        stage: "foam",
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

/// The recipe of the example without its capsules, in a file of its own.
fn plain_recipe() -> String {
    let file = verb().example[place("--recipe") + 1];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(file)).unwrap();
    let (head, rest) = text.split_once("[subassembly.mpcm-core-shell]").unwrap();
    let (_, route) = rest.split_once("[route]").unwrap();
    let slots: Vec<&str> = head
        .lines()
        .filter(|line| !line.contains("name = \"mpcm\""))
        .collect();
    assert_eq!(slots.len() + 1, head.lines().count());
    let step = "\"disperse mpcm\", ";
    assert!(route.contains(step));
    let text = format!("{}\n[route]{}", slots.join("\n"), route.replace(step, ""));
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join(format!("foam-{}.toml", std::process::id()));
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn the_foam_of_the_readme_has_the_mass_and_the_heat_worked_out_here() {
    let ran = ask(verb().example);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    let expected = separately(15.0);
    let record = ran.payload();
    near(record, "gas.escaped_co2", expected.gas_g);
    near(record, "composition.marginals.final_mass", expected.foam_g);
    near(
        record,
        "composition.marginals.core_fraction",
        expected.core_share,
    );
    near(record, "latent_budget.total_batch", expected.heat_j);
    near(
        record,
        "latent_budget.per_final_mass",
        expected.heat_j_per_g,
    );

    // The README shows this command, and its figures are those of this answer.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let (_, text) = guide.split_once("```bash\nfchem meso foam ").unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    assert_eq!(words(command), verb().example);
    let [least, most] = range(record, "composition.marginals.final_mass");
    let [weak, strong] = range(record, "latent_budget.per_final_mass");
    for figure in [
        format!("{least:.0} to {most:.0} g"),
        format!("{weak:.1} to {strong:.1} J"),
    ] {
        assert!(text.contains(&figure), "{figure}: {text}");
    }
    log(&ran, "example");
    assert_valid(&[ran.line]);
}

#[test]
fn a_foam_without_capsules_has_a_mass_and_no_heat() {
    let file = plain_recipe();
    let recipe_at = place("--recipe") + 1;
    // Its route has one step less, so it foams in step 2.
    let mut args = verb().example.to_vec();
    args[recipe_at] = &file;
    args[place("--whole-batch-at-foam") + 1] = "2";
    let last = args.len() - 3;
    assert_eq!(args[last..last + 2], ["--exclude", "mpcm"]);
    args.truncate(last);
    let scanned = ask(&args);
    assert_eq!(scanned.exit, 2, "{}", scanned.line);
    assert_eq!(scanned.code(), UNCLOSED);
    let what = scanned.text("refusal.what").unwrap();
    assert!(what.contains("an identified capsule"), "{what}");

    let scan = place("--core-dsc");
    args.drain(scan..place("--bound-pu"));
    let ran = ask(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let expected = separately(0.0);
    near(ran.payload(), "gas.escaped_co2", expected.gas_g);
    near(
        ran.payload(),
        "composition.marginals.final_mass",
        expected.foam_g,
    );
    assert_eq!(ran.payload().at("latent_budget"), Some(&Value::Null));
    log(&ran, "no capsules");
    assert_valid(&[ran.line, scanned.line]);
}

#[test]
fn the_record_is_the_one_that_the_thermal_command_uses() {
    let ran = ask(verb().example);
    let recipe = fchem(&["formulate", "recipe", verb().example[place("--recipe") + 1]]);
    let mut args = vec!["meso", "foam-thermal", "--thermal-expect-formulation"];
    args.push(recipe.text("payload.formulation_id").unwrap());
    let body = "--article-point 25 0.85 --specimen x --bulk-k 0.05 0.05 illustrative x --bulk-rho 50 50 illustrative x --bulk-cp 1500 1500 illustrative x --bulk-temperature-domain 285 310 --foam";
    args.extend(body.split(' '));
    args.extend(verb().example);
    let thermal = fchem(&args);
    assert_eq!(thermal.exit, 0, "{}", thermal.line);
    assert_eq!(thermal.payload().at("foam"), Some(ran.payload()));
    log(&thermal, "inside meso foam-thermal");
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    let mut share = verb().example.to_vec();
    share.splice(
        place("--bound-pu")..place("--bound-pu"),
        ["--point", "25", "1.2"],
    );
    let mut lines = Vec::new();
    for (args, code, what, fix) in [
        (
            without("--whole-batch-at-foam", 3),
            "FCHEM-ID-MISSING-AXIS",
            "--whole-batch-at-foam",
            "--help",
        ),
        (
            with("--whole-batch-at-foam", 1, "2"),
            UNCLOSED,
            "names operation 2, but this route foams in operation 3",
            "",
        ),
        (share, UNCLOSED, "joint support", "from their stated bounds"),
        (
            with("--retained-co2-fraction", 2, "100"),
            UNCLOSED,
            "within [0, 1]",
            "fraction",
        ),
        (
            with("--core-dsc", 1, "J/g-capsule"),
            UNCLOSED,
            "per gram of core",
            "core mass basis",
        ),
        // The scan of another alkane.
        (
            with("--core-dsc", 13, "CCCCCCCCCCCCCCCC"),
            UNCLOSED,
            "a different ingredient than the capsule core",
            "",
        ),
    ] {
        let ran = ask(&args);
        assert_eq!(ran.exit, 2, "{}", ran.line);
        assert_eq!(ran.code(), code, "{}", ran.line);
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{what}: {said}");
        let advice = ran.text("refusal.fix").unwrap();
        assert!(advice.contains(fix), "{fix}: {advice}");
        log(&ran, what);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn a_melting_heat_in_joules_per_kilogram_is_refused_and_3000_is_answered() {
    let mut both_high = verb().example.to_vec();
    let dsc = place("--core-dsc");
    both_high[dsc + 2] = "190000";
    both_high[dsc + 3] = "210000";

    let mut upper_only = verb().example.to_vec();
    upper_only[dsc + 2] = "200";
    upper_only[dsc + 3] = "210000";

    let mut at_limit = verb().example.to_vec();
    at_limit[dsc + 2] = "3000";
    at_limit[dsc + 3] = "3000";

    let mut lines = Vec::new();
    for (label, args) in [
        ("core-dsc 190000..210000", both_high),
        ("core-dsc 200..210000", upper_only),
    ] {
        let ran = ask(&args);
        assert_eq!(ran.exit, 2, "{}", ran.line);
        assert_eq!(ran.code(), "FCHEM-RUNG-OUT-OF-DOMAIN", "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("--core-dsc"), "{what}");
        assert!(what.contains("3000"), "{what}");
        let fix = ran.text("refusal.fix").unwrap();
        assert!(fix.contains("210000 J/kg is 210 J/g"), "{fix}");
        log(&ran, label);
        lines.push(ran.line);
    }

    let ok = ask(&at_limit);
    assert_eq!(ok.exit, 0, "{}", ok.line);
    log(&ok, "core-dsc 3000");
    lines.push(ok.line);
    assert_valid(&lines);
}

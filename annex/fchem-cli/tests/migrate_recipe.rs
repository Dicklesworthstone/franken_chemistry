//! `fchem migrate recipe` through the binary. Every value here is made up.
//!
//! The expected numbers are worked out in this file, from the recipe and two closed forms.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::f64::consts::PI;

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const DOMAIN: &str = "FCHEM-RUNG-OUT-OF-DOMAIN";
const UNRESOLVED: &str = "FCHEM-RUNG-SOURCE-UNRESOLVED";
const BROKEN: [&str; 7] = [
    "--scission",
    "0.1",
    "0.1",
    "illustrative",
    "made up",
    "--scission-model",
    "uniform-independent-ab",
];

fn verb() -> &'static Verb {
    VERBS
        .iter()
        .find(|verb| verb.path == ["migrate", "recipe"])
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

/// The documented example with more words before the recipe.
fn before_the_recipe<'a>(more: &[&'a str]) -> Vec<&'a str> {
    let mut args = verb().example.to_vec();
    let at = place("--bound-pu");
    args.splice(at..at, more.iter().copied());
    args
}

/// The recipe file of the example with one more ingredient.
fn recipe_with(slot: &str, name: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let recipe = std::fs::read_to_string(root.join(verb().example[place("--recipe") + 1])).unwrap();
    let water = "  { name = \"water\"";
    assert_eq!(recipe.matches(water).count(), 1);
    let file = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}.toml", std::process::id()));
    std::fs::write(&file, recipe.replace(water, &format!("  {slot},\n{water}"))).unwrap();
    file.to_str().unwrap().to_owned()
}

const THINNER: &str =
    "{ name = \"thinner\", role = \"solvent\", smiles = \"CCCCOC(C)=O\", amount = \"50\" }";

/// The example with the thinner in its recipe `file`, the film basis `basis`, and `more` words before the recipe.
fn thinned<'a>(file: &'a str, basis: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    let mut args = before_the_recipe(more);
    args[place("--film-basis") + 1] = basis;
    let at = 1 + args.iter().position(|word| *word == "--recipe").unwrap();
    args[at] = file;
    args.extend(["--exclude", "thinner", "no groups"]);
    args
}

/// The share of each three-armed ingredient that no bond ties to the network. Both have the same number of groups, and a
/// share `bonded` of them holds. Behind a bond the piece ends with chance u = 1 - p + p u², which has the root (1 - p)/p.
fn loose(bonded: f64) -> f64 {
    ((1.0 - bonded) / bonded).powi(3)
}

/// The share that has left a film through one face, with the other face sealed.
fn left(d_m2_s: f64, thickness_m: f64, seconds: f64) -> f64 {
    let fourier = d_m2_s * seconds / (thickness_m * thickness_m);
    let still_in: f64 = (0..2000)
        .map(|n| f64::from(2 * n + 1).powi(2))
        .map(|odd| (-odd * PI * PI * fourier / 4.0).exp() / odd)
        .sum();
    1.0 - 8.0 / (PI * PI) * still_in
}

/// Least and most loose mass in the film of the example, in kg: the polyol and the isocyanate.
fn inside(bonded: [f64; 2]) -> [[f64; 2]; 2] {
    // One OH equivalent is 56105/330 g of the triol, and one NCO equivalent 4201.7/21.8 g of the trimer. Index 100.
    let trimer = 100.0 * 330.0 / 56105.0 * 4201.7 / 21.8;
    [100.0, trimer].map(|parts| {
        let mass = 0.3 * parts / (100.0 + trimer);
        [mass * loose(bonded[1]), mass * loose(bonded[0])]
    })
}

fn sum([polyol, isocyanate]: [[f64; 2]; 2]) -> [f64; 2] {
    [polyol[0] + isocyanate[0], polyol[1] + isocyanate[1]]
}

/// The two ends of a range. Exact values are texts, such as "3/640".
fn range(record: &Value, path: &str) -> [f64; 2] {
    ["lo", "hi"].map(|end| match record.at(&format!("{path}.{end}")) {
        Some(Value::Number(text)) => text.parse().unwrap(),
        Some(Value::Text(text)) => {
            let (over, under) = text.split_once('/').unwrap_or((text, "1"));
            over.parse::<f64>().unwrap() / under.parse::<f64>().unwrap()
        }
        other => panic!("no range at {path}: {other:?}"),
    })
}

/// Both ends must agree with the expected ones.
fn near(record: &Value, path: &str, expected: [f64; 2]) {
    let found = range(record, path);
    for (found, expected) in found.into_iter().zip(expected) {
        assert!(
            (found - expected).abs() <= 1e-9 * expected.abs(),
            "{path}: {found} differs from {expected}"
        );
    }
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-0t0h8",
        stage: "migrate-recipe",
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

/// Compare what is loose and what has left after `seconds` with the closed forms.
fn compare(ran: &Ran, bonded: [f64; 2], seconds: f64) {
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.text("claim_class"), Some("Estimated"));
    let loose = inside(bonded);
    let part = [1e-17, 1e-15].map(|d| left(d, 5e-5, seconds));
    let gone = loose.map(|[least, most]| [least * part[0], most * part[1]]);
    near(
        ran.payload(),
        "mobile_inventory.feasible_chemical_sol_mass",
        sum(loose),
    );
    let film = ran.payload().get("transport").unwrap();
    let species = film.get("species").unwrap().as_array().unwrap();
    assert_eq!(species.len(), 2);
    for row in species {
        let which = match row.get("id").and_then(Value::as_str) {
            Some("loose-polyol") => 0,
            Some("loose-isocyanate") => 1,
            other => panic!("{other:?}"),
        };
        near(row, "initial_mass", loose[which]);
        near(row, "fraction_transferred", part);
        near(row, "transferred_mass", gone[which]);
    }
    near(film, "transferred_mass", sum(gone));
    near(film, "accumulation_kg_m2", sum(gone).map(|kg| kg / 5.5));
    // 300 g on 5.5 m², 50 µm thick.
    near(ran.payload(), "film_density", [0.3 / (5.5 * 5e-5); 2]);
}

#[test]
fn the_coating_of_the_readme_lets_out_what_two_closed_forms_give() {
    let month = 2_592_000.0;
    let ran = ask(verb().example);
    compare(&ran, [0.8, 0.95], month);

    // Broken bonds: a tenth less holds, and the cure stays what it was.
    let broken = ask(&before_the_recipe(&BROKEN));
    compare(&broken, [0.8 * 0.9, 0.95 * 0.9], month);
    for ran in [&ran, &broken] {
        near(
            ran.payload(),
            "network.binding.conversion_a.quantity",
            [0.8, 0.95],
        );
    }

    // A day instead of a month.
    let day = ask(&with("--time-s", 1, "86400"));
    compare(&day, [0.8, 0.95], 86_400.0);

    // The README shows this command, and its figures are those of these answers.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let (_, text) = guide.split_once("```bash\nfchem migrate recipe ").unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    let (text, _) = text.split_once("\n### ").unwrap();
    assert_eq!(words(command), verb().example);
    let options = text.split('`').find(|part| part.starts_with("--scission "));
    assert_eq!(words(options.unwrap()), BROKEN);
    let share = range(ran.payload(), "mobile_inventory.feasible_chemical_sol_mass");
    let share = share.map(|kg| 100.0 * kg / 0.3);
    let film = |ran: &Ran| range(ran.payload(), "transport.accumulation_kg_m2").map(|kg| 1e3 * kg);
    let gone = ran.payload().at("transport.species").unwrap();
    let gone = range(&gone.as_array().unwrap()[0], "fraction_transferred").map(|part| 100.0 * part);
    let (whole, cut) = (film(&ran), film(&broken));
    for figure in [
        format!("{:.3} to {:.1}% of the film is loose", share[0], share[1]),
        format!("{:.0} to {:.0}% of that leaves", gone[0], gone[1]),
        format!(
            "{:.4} to\n{:.2} g from each square metre",
            whole[0], whole[1]
        ),
        format!("{:.3} to {:.1} g", cut[0], cut[1]),
        format!("`film_density`, here {:.0} kg/m³", 0.3 / (5.5 * 5e-5)),
    ] {
        assert!(text.contains(&figure), "{figure}: {text}");
    }
    log(&ran, "example");
    log(&broken, "broken bonds");
    log(&day, "one day");
    assert_valid(&[ran.line, broken.line, day.line]);
}

/// The film holds the whole batch, so an ingredient that takes no part in the reaction counts too.
#[test]
fn the_density_is_that_of_the_whole_batch() {
    let oil = "{ name = \"oil\", role = \"plasticizer\", smiles = \"CCCCOC(=O)CCCCC(=O)OCCCC\", amount = \"50\" }";
    let file = recipe_with(oil, "with-oil");
    let mut args = before_the_recipe(&["--immobile-remainder", "oil", "stays"]);
    let at = 1 + args.iter().position(|word| *word == "--recipe").unwrap();
    args[at] = &file;
    args.extend(["--exclude", "oil", "no groups"]);
    let ran = ask(&args);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    // Of 300 g, only this much reacts: 100 parts of polyol and the trimer for it, beside 50 parts of oil.
    let trimer = 100.0 * 330.0 / 56105.0 * 4201.7 / 21.8;
    let reacts = 300.0 * (100.0 + trimer) / (150.0 + trimer);
    near(
        ran.payload(),
        "physical_binding.participating_precursor_mass",
        [reacts; 2],
    );
    near(ran.payload(), "film_density", [0.3 / (5.5 * 5e-5); 2]);
    log(&ran, "with a plasticizer");
    assert_valid(&[ran.line]);
}

/// What evaporated is not in the film. The rest is the same coating as if its recipe had never had a solvent.
#[test]
fn a_solvent_that_has_evaporated_leaves_the_film() {
    let file = recipe_with(THINNER, "with-thinner");
    let gone = ["--evaporated", "thinner", "made up: dried for a week"];
    let dried = ask(&thinned(&file, "dried-batch", &gone));
    assert_eq!(dried.exit, 0, "{}", dried.line);
    // 300 g hold 100 parts of polyol, the trimer for it and 50 parts of thinner.
    let trimer = 100.0 * 330.0 / 56105.0 * 4201.7 / 21.8;
    let film = 0.3 * (100.0 + trimer) / (150.0 + trimer);
    let account = "physical_binding";
    near(
        dried.payload(),
        &format!("{account}.batch_mass"),
        [300.0; 2],
    );
    near(dried.payload(), &format!("{account}.film_mass"), [film; 2]);
    let kept = format!("{account}.retained_network_excluded_mass");
    near(dried.payload(), &kept, [0.0; 2]);
    let left = [300.0 - 1000.0 * film; 2];
    near(
        dried.payload(),
        &format!("{account}.evaporated.0.mass"),
        left,
    );
    near(dried.payload(), "film_density", [film / (5.5 * 5e-5); 2]);
    let said = |field: &str| dried.payload().at(&format!("{account}.{field}")).cloned();
    let text = |words: &str| Some(Value::Text(words.to_owned()));
    assert_eq!(said("film_basis"), text("dried-batch"));
    assert_eq!(said("evaporated.0.slot"), text("thinner"));
    assert_eq!(said("evaporated.0.source"), text(gone[2]));
    assert_eq!(said("excluded_slots"), Some(Value::Array(Vec::new())));

    // The example's own recipe, in a batch that weighs as much as this film.
    let Some(Value::Text(kg)) = said("film_mass.lo") else {
        panic!("{}", dried.line)
    };
    let (over, under) = kg.split_once('/').unwrap();
    let batch = format!("{over}000/{under}");
    let plain = ask(&with("--batch-g", 1, &batch));
    assert_eq!(plain.exit, 0, "{}", plain.line);
    for field in ["transport", "film_density", "mobile_inventory"] {
        assert!(plain.payload().at(field).is_some(), "{field}");
        assert_eq!(dried.payload().at(field), plain.payload().at(field));
    }
    assert_eq!(plain.payload().at("physical_binding.evaporated"), None);
    let basis = plain.payload().at("physical_binding.film_basis").cloned();
    assert_eq!(basis, text("retained-batch"));

    log(&dried, "a solvent that evaporated");
    log(&plain, "the same film without a solvent");
    assert_valid(&[dried.line, plain.line]);
}

/// Each of these contradicts itself, and the advice names what to write.
#[test]
fn a_film_that_is_both_dry_and_wet_is_refused() {
    let file = recipe_with(THINNER, "wet-or-dry");
    let gone = ["--evaporated", "thinner", "dried"];
    let stays = ["--immobile-remainder", "thinner", "stays"];
    let nothing = [
        "--excluded-bin",
        "thinner",
        "free",
        "0",
        "0",
        "1/1000000000000",
        "1/1000000000000",
        "illustrative",
        "made up",
    ];
    let support = [
        "--bin-support",
        "free",
        "290",
        "310",
        "0",
        "100",
        "cured",
        "made up",
    ];
    let assumption = [
        "--bin-assumption",
        "free",
        "moves as a whole molecule",
        "no longer reacts",
    ];
    let mut dry_example = with("--film-basis", 1, "dried-batch");
    let at = place("--bound-pu");
    dry_example.splice(at..at, ["--evaporated", "polyol", "dried"]);
    let mut lines = Vec::new();
    for (args, what, fix) in [
        (
            thinned(&file, "retained-batch", &[]),
            "retained mass in excluded slot \"thinner\" needs --immobile-remainder",
            "If all of it has evaporated: --evaporated thinner SOURCE, with dried-batch instead of retained-batch after --film-basis. If it is in the film and cannot move: --immobile-remainder thinner SOURCE.",
        ),
        (
            thinned(&file, "retained-batch", &gone),
            "keeps the whole batch in the film, but --evaporated names \"thinner\"",
            "If all of it has evaporated, write dried-batch after --film-basis. If it is in the film, take out --evaporated. If only a part of an ingredient has evaporated, do not name it with --evaporated: write into the recipe file only as much of it as is left,",
        ),
        (
            thinned(&file, "dried-batch", &stays),
            "--film-basis dried-batch does not say what has evaporated",
            "Add --evaporated SLOT SOURCE for each ingredient that has left completely. If none has, write retained-batch after --film-basis. If only a part of an ingredient has evaporated, do not name it with --evaporated: write into the recipe file only as much of it as is left,",
        ),
        (
            thinned(&file, "dried-batch", &[&gone[..], &stays].concat()),
            "\"thinner\" is declared both evaporated and part of the film",
            "of that bin, and its --immobile-remainder. If it is still in the film, take out --evaporated thinner, and write retained-batch after --film-basis.",
        ),
        (
            thinned(
                &file,
                "retained-batch",
                &["--immobile-remainder", "solvent", "stays"],
            ),
            "refers to slot \"solvent\" outside the network-excluded mass inventory",
            "Only an ingredient outside the network can be named here: \"thinner\".",
        ),
        (
            thinned(&file, "dried-batch", &["--evaporated", "solvent", "dried"]),
            "--evaporated names \"solvent\", but the recipe has no ingredient of that name",
            "Only an ingredient outside the network can evaporate here: \"thinner\".",
        ),
        (
            dry_example,
            "--evaporated names \"polyol\", which takes part in the network",
            "Take out --evaporated, and write retained-batch after --film-basis.",
        ),
        (
            thinned(&file, "dry", &gone),
            "--film-basis takes retained-batch or dried-batch, not \"dry\"",
            "If a solvent has evaporated completely, write dried-batch there, and add --evaporated SLOT SOURCE. If only a part of an ingredient has evaporated, do not name it with --evaporated: write into the recipe file only as much of it as is left,",
        ),
        (
            thinned(&file, "retained-batch", &nothing),
            "needs nonnegative grams with a positive upper bound",
            "If none of it can move, write --immobile-remainder thinner SOURCE instead of the bin. If all of it has evaporated, write --evaporated thinner SOURCE instead of the bin, and dried-batch after --film-basis.",
        ),
        (
            thinned(&file, "retained-batch", &[&stays[..], &support].concat()),
            "refers to an undeclared mobile bin: \"free\"",
            "Take out the --bin-support and --bin-assumption of free, or declare the bin",
        ),
        (
            thinned(&file, "retained-batch", &[&stays[..], &assumption].concat()),
            "refers to an undeclared mobile bin: \"free\"",
            "Take out the --bin-support and --bin-assumption of free, or declare the bin",
        ),
    ] {
        let ran = ask(&args);
        assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{what}: {said}");
        let advice = ran.text("refusal.fix").unwrap();
        assert!(advice.contains(fix), "{fix}: {advice}");
        log(&ran, what);
        lines.push(ran.line);
    }

    // A name with a space has quotes in the advice, so the line can be typed as it stands.
    let name = "Jo's thinner";
    let spaced = THINNER.replace("\"thinner\"", &format!("{name:?}"));
    let spaced = recipe_with(&spaced, "spaced");
    let mut args = thinned(&spaced, "retained-batch", &[]);
    for word in &mut args {
        if *word == "thinner" {
            *word = name;
        }
    }
    let ran = ask(&args);
    assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
    let advice = ran.text("refusal.fix").unwrap();
    for typed in ["--evaporated", "--immobile-remainder"] {
        let typed = format!(r"{typed} 'Jo'\''s thinner' SOURCE");
        assert!(advice.contains(&typed), "{typed}: {advice}");
    }
    lines.push(ran.line);

    // With a second solvent that has left, the film stays a dried batch, so the advice does not ask for another basis.
    let second = THINNER.replace("\"thinner\"", "\"second\"");
    let both = recipe_with(&format!("{THINNER},\n  {second}"), "two-solvents");
    let words = [&gone[..], &["--evaporated", "second", "dried"], &stays].concat();
    let mut args = thinned(&both, "dried-batch", &words);
    args.extend(["--exclude", "second", "no groups"]);
    let ran = ask(&args);
    assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
    let advice = ran.text("refusal.fix").unwrap();
    let fix = "take out --evaporated thinner. If only a part";
    assert!(advice.contains(fix), "{advice}");
    lines.push(ran.line);

    // Whoever follows the advice gets an answer. The dry film has one in the test above, and here the thinner has not left.
    let ran = ask(&thinned(&file, "retained-batch", &stays));
    assert_eq!(ran.exit, 0, "{}", ran.line);
    lines.push(ran.line);

    // Only a tenth of the thinner is left of a batch of 300 g. Its recipe gives parts, 50 of them thinner, so the smaller
    // batch has to be calculated, and the grams of the thinner are no round number.
    let rest = THINNER.replace("\"50\"", "\"5\"");
    let file = recipe_with(&rest, "nearly-dry");
    let trimer = 100.0 * 330.0 / 56105.0 * 4201.7 / 21.8;
    let evaporated = 300.0 * 45.0 / (150.0 + trimer);
    let batch = format!("{:.3}", 300.0 - evaporated);
    let with_bin = |lo: &str, hi: &str, more: &[&str]| {
        let mut bin = nothing;
        [bin[3], bin[4]] = [lo, hi];
        let words = [&bin[..], &support, &assumption, more].concat();
        let mut args = thinned(&file, "retained-batch", &words);
        let at = 1 + args.iter().position(|word| *word == "--batch-g").unwrap();
        args[at] = &batch;
        ask(&args)
    };
    let fix = |ran: &Ran, what: &str| {
        assert_eq!((ran.exit, ran.code()), (2, UNRESOLVED), "{}", ran.line);
        assert!(ran.text("refusal.what").unwrap().contains(what), "{what}");
        ran.text("refusal.fix").unwrap().to_owned()
    };
    let little = with_bin("0", "5", &[]);
    let advice = fix(&little, "retained mass in excluded slot \"thinner\"");
    let (_, said) = advice
        .split_once(" SOURCE for what cannot move, or write ")
        .unwrap();
    let (all, _) = said.split_once(" for both limits of the bin").unwrap();
    let much = with_bin("0", "300", &[]);
    let advice = fix(&much, "exceeds its retained physical recipe mass");
    let most = format!("The batch holds {all} g of it (a little more than ");
    assert!(advice.contains("Neither limit of its --excluded-bin can be more than that."));
    let (_, about) = advice.split_once(&most).unwrap();
    let (about, _) = about.split_once(" g, and a fraction can be typed").unwrap();
    let left = 300.0 * 5.0 / (150.0 + trimer);
    assert!(
        (about.parse::<f64>().unwrap() - left).abs() < 2e-3,
        "{left}: {advice}"
    );
    for ran in [with_bin("0", about, &stays), with_bin(all, all, &[])] {
        assert_eq!(ran.exit, 0, "{}", ran.line);
        let film = "physical_binding.film_mass";
        near(
            ran.payload(),
            film,
            [batch.parse::<f64>().unwrap() / 1e3; 2],
        );
        log(&ran, "a part of the solvent is still in the film");
        lines.push(ran.line);
    }
    lines.extend([little.line, much.line]);
    assert_valid(&lines);
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    // Every temperature in °C, so nothing contradicts anything else.
    let mut celsius = with("--temperature-k", 1, "27");
    for word in &mut celsius {
        *word = match *word {
            "290" => "17",
            "310" => "37",
            other => other,
        };
    }
    let second = verb()
        .example
        .iter()
        .rposition(|w| *w == "--network-bin")
        .unwrap();
    let mut one_ingredient = verb().example.to_vec();
    one_ingredient.drain(second..place("--bound-pu"));
    let mut lines = Vec::new();
    for (args, code, what, fix) in [
        // 50 µm read as 50 m, and 0.05 mm read as 0.05 m.
        (
            with("--thickness-m", 1, "50"),
            DOMAIN,
            "--batch-g, --area-m2 and --thickness-m do not fit together: 0.3 kg in 5.5 m² × 50 m",
            "50 µm is 0.00005 m",
        ),
        (
            with("--thickness-m", 1, "0.05"),
            DOMAIN,
            "would have 1.09 kg/m³",
            "0.05 mm is 0.00005 m",
        ),
        (
            celsius,
            DOMAIN,
            "--temperature-k: 27 K lies wholly below 150 K",
            "27 °C is 300.15 K",
        ),
        (
            with("--temperature-k", 1, "320"),
            DOMAIN,
            "320 K is outside the constant-D declaration, which covers 290 to 310 K",
            "",
        ),
        (
            with("--bin-support", 5, "1"),
            DOMAIN,
            "bin \"loose-polyol\": a concentration of 0 to about 7.98",
            "",
        ),
        (
            with("--conversion", 2, "95"),
            DOMAIN,
            "outside [0, 1]",
            "fraction",
        ),
        (
            one_ingredient,
            UNRESOLVED,
            "missing --network-bin for slot \"isocyanate\"",
            "",
        ),
        (
            with("--diffusion-semantics", 1, "self-tracer"),
            "FCHEM-RUNG-DIFFUSION-KIND",
            "Fick mutual",
            "",
        ),
        (
            with("--fixed-domain", 3, "1.2"),
            "FCHEM-RUNG-TRANSPORT-KINEMATICS",
            "exceeds the declared bound",
            "moving-domain",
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

    // A datasheet gives an average. The answer names it and says how to write it.
    for flag in ["--functionality", "--network-bin"] {
        let ran = ask(&with(flag, 2, "2.7"));
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        let said = ran.text("refusal.what").unwrap();
        assert!(
            said.ends_with("(0 to 64) must be a whole number, not \"2.7\""),
            "{said}"
        );
        // Only the first of the two has a form for mixtures.
        let mixture = ran
            .text("refusal.fix")
            .unwrap()
            .contains("--functionality-mixture");
        assert_eq!(mixture, flag == "--functionality", "{}", ran.line);
        log(&ran, "an average functionality");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

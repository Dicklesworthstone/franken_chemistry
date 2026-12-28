//! A mistake in a recipe file has one refusal code, whichever command reads the file (fc-bd-001-1onvi).
//!
//! The commands that take a recipe after `--bound-pu --recipe`, and those that take a weighed article, used to say
//! `FCHEM-ID-COMPOSITION-UNCLOSED` for a SMILES that cannot be read, with the true code twice in the text. A program
//! that branches on the code was told something else than by `fchem formulate recipe`.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::path::{Path, PathBuf};

use fchem_cli::json;
use fchem_cli::verbs::VERBS;
use run::{Ran, assert_valid, fchem};

const FOAM: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
const WEIGHED: &str =
    "crates/fchem-formulation/tests/data/weighings/illustrative-visco-pcm-b-paired.toml";

/// What the commands ask for before they open the recipe. ALL VALUES MADE UP.
const RISE: &str = "--water-reaction exhaust-limiting-reagent --loss-model co2-only --retained-co2-fraction 0 0 illustrative x --whole-batch-at-foam 3 x";
const PAD: &str = "--article-point 25 0.85 --specimen x --bulk-k 0.05 0.05 illustrative x --bulk-rho 50 50 illustrative x --bulk-cp 1500 1500 illustrative x --bulk-temperature-domain 285 310";
const NIGHT: &str = "--thermal-reduction core 290 300 0 30000 0.01 0.01 x --feedback-ratio 0.001 0.002 illustrative x --relaxation-ratio 0.001 0.002 illustrative x --class one 1 0.000005 0.000005 illustrative x x --growth-linear one 90 90 illustrative x 290 300 --stage night 60 60 illustrative x 296 296 illustrative x --hazard night one 0.000005 290 300 0.000001 0.000005 1/120 1/120 illustrative x 0 0 illustrative x 0 0 illustrative x";

/// The foam with `slip` in place of the SMILES of its crosslinker, in a file of its own.
fn recipe(name: &str, slip: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(FOAM)).unwrap();
    let right = "smiles = \"OCCNCCO\"";
    assert_eq!(text.matches(right).count(), 1);
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("recipe-codes-{name}.toml"));
    std::fs::write(&file, text.replace(right, slip)).unwrap();
    file.to_str().unwrap().to_owned()
}

/// Every command that reads a recipe, with `file` as its recipe and everything given that it asks for first.
fn commands(file: &str) -> Vec<(String, Vec<String>)> {
    let bound = "--bound-pu --recipe RECIPE --batch-g 1000 --residual-water-g 0 0 illustrative x";
    let formulation = format!("fchem:formulation:{}", "a".repeat(64));
    let capsules = format!("mpcm fchem:ingredient:{}", "b".repeat(64));
    let night = format!("meso foam-recharge | --population-binding {capsules} 2 x x {NIGHT}");
    let groups = "--functionality polyol_a=2";
    let mut all: Vec<(String, Vec<String>)> = [
        "formulate recipe | RECIPE".to_owned(),
        format!("formulate weighed | RECIPE {WEIGHED}"),
        format!("compare index | RECIPE {FOAM}"),
        format!("compare gel | RECIPE {FOAM} {groups}"),
        format!("compare sol | RECIPE {FOAM} {groups} --conversion 0.9,0.95"),
        format!("compare latent | RECIPE {FOAM} --core-heat mpcm=190,210"),
        format!("network | --conversion 0.9 0.95 illustrative x --select-nominals {bound}"),
        format!(
            "meso foam-thermal | --thermal-expect-formulation {formulation} {PAD} --foam {RISE} {bound}"
        ),
        format!("{night} --foam {RISE} {bound}"),
        format!("{night} --weighed-article RECIPE {WEIGHED}"),
    ]
    .iter()
    .map(|line| {
        let (verb, rest) = line.split_once(" | ").unwrap();
        let given = |word| if word == "RECIPE" { file } else { word };
        let words = verb.split(' ').chain(rest.split(' ').map(given));
        (verb.to_owned(), words.map(str::to_owned).collect())
    })
    .collect();
    // The other commands have an example with a recipe file.
    for verb in VERBS {
        if let Some(at) = verb.example.iter().position(|word| *word == "--recipe") {
            let mut words = [verb.path, verb.example].concat();
            words[verb.path.len() + at + 1] = file;
            let words = words.into_iter().map(str::to_owned).collect();
            all.push((verb.path.join(" "), words));
        }
    }
    all
}

fn ask(args: &[String]) -> Ran {
    fchem(&args.iter().map(String::as_str).collect::<Vec<_>>())
}

fn log(ran: &Ran, verb: &str) {
    common::Line {
        bead: "fc-bd-001-1onvi",
        stage: "recipe-codes",
        detail: format!("\"verb\":{},\"exit\":{}", json::string(verb), ran.exit),
        inputs: ran.text("inputs_blake3").map_or_else(
            || "{}".to_owned(),
            |digest| format!("{{\"arguments\":{}}}", json::string(digest)),
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        elapsed_ms: ran.elapsed_ms,
        git_rev: ran.text("git_rev"),
    }
    .print();
}

#[test]
fn a_broken_smiles_has_the_same_code_and_reason_in_every_command_that_reads_a_recipe() {
    let mut lines = Vec::new();
    for (name, slip, code, reason) in [
        (
            "unclosed",
            "smiles = \"OCC(NCCO\"",
            "FCHEM-IO-SMILES-SYNTAX",
            "slot \"deoa\" smiles: unclosed branch '(' (byte 3) in the text \"OCC(NCCO\"",
        ),
        (
            "five-bonds",
            "smiles = \"CC(C)(C)(C)C\"",
            "FCHEM-IO-SMILES-VALENCE",
            "in the text \"CC(C)(C)(C)C\"",
        ),
    ] {
        let file = recipe(name, slip);
        for (verb, args) in commands(&file) {
            let ran = ask(&args);
            assert_eq!((ran.exit, ran.code()), (2, code), "{verb}: {}", ran.line);
            let what = ran.text("refusal.what").unwrap();
            assert!(what.contains("slot \"deoa\" smiles: "), "{verb}: {what}");
            assert!(what.ends_with(reason), "{verb}: {what}");
            // The code has a field of its own.
            assert!(!what.contains("FCHEM-"), "{verb}: {what}");
            log(&ran, &verb);
            lines.push(ran.line);
        }
    }
    // Fourteen ways to give a recipe, each with both mistakes.
    assert_eq!(lines.len(), 28);
    // The published schema of each command lists the code.
    assert_valid(&lines);
}

/// The commands above reach the recipe with these words: a sound recipe is not refused for its structure.
#[test]
fn the_same_commands_accept_the_recipe_as_it_is() {
    let file = recipe("sound", "smiles = \"OCCNCCO\"");
    for (verb, args) in commands(&file) {
        let ran = ask(&args);
        assert!(!ran.code().starts_with("FCHEM-IO-SMILES"), "{}", ran.line);
        if verb == "formulate recipe" {
            assert!(
                ran.payload().get("formulation_id").is_some(),
                "{}",
                ran.line
            );
        }
        assert!(
            !ran.text("refusal.what").unwrap_or("").contains("smiles"),
            "{verb}: {}",
            ran.line
        );
        log(&ran, &verb);
    }
}

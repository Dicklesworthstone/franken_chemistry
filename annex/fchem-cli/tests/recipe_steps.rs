//! A process step or a licence tier that a recipe file spells in another way is refused with the words that are allowed. The
//! tests take these words out of the refusal itself and write recipes with them.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::path::Path;
use std::process::Command;

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem};

/// The words that begin a step in the reader of recipe files today.
const WORDS: [&str; 16] = [
    "mix",
    "premix",
    "disperse",
    "add",
    "blend",
    "apply",
    "cure",
    "flash",
    "condition",
    "post-cure",
    "postcure",
    "free-rise",
    "foam",
    "mould-rise",
    "cut",
    "crush",
];
const TIERS: [&str; 4] = ["T-OPEN", "T-SHAREALIKE", "T-FACTS", "T-QUARANTINE"];
const UNCLOSED: &str = "FCHEM-ID-COMPOSITION-UNCLOSED";

/// A foam in three ingredients with these process steps. ALL VALUES MADE UP.
fn recipe(steps: &[&str], tier: &str) -> String {
    let steps: Vec<String> = steps.iter().map(|step| format!("{step:?}")).collect();
    format!(
        r#"schema = "fchem.recipe.v1"
values = "illustrative"
entry_basis = "mass_g"
conversions = "PU-CONV-1"
target_index = {{ value = "95", count_water = true }}
slot = [
  {{ name = "polyol", role = "polyol", grade = "MADE-UP-TRIOL", spec = "blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519", spec_revision = "made-up", tier = "{tier}", oh_number = [54, 58], nominal = 56, amount = "100" }},
  {{ name = "water", role = "water", amount = "2" }},
  {{ name = "mdi", role = "isocyanate", grade = "MADE-UP-MDI", spec = "blake3:0cf8316dfd439527d814d912faf6d612ceb7ea522d12b9eb7864fb21b5cee519", spec_revision = "made-up", tier = "T-OPEN", nco_pct = [31, 32], nominal = 31.5, amount = "from_index" }},
]
[route]
ops = [{}]
"#,
        steps.join(", ")
    )
}

/// Write the recipe to a file of its own and give it to `fchem formulate recipe`.
fn formulate(name: &str, text: &str) -> Ran {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("recipe-steps-{name}.toml"));
    std::fs::write(&file, text).unwrap();
    fchem(&["formulate", "recipe", file.to_str().unwrap()])
}

fn record(stage: &str, seen: &str, ran: &Ran) {
    common::Line {
        bead: "fc-bd-001-dzcek",
        stage,
        detail: format!("\"seen\":{}", json::string(seen)),
        inputs: "{\"seed\":0}".to_owned(),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

/// The words that the advice names, and an example of a step for each. It has one sentence for the words that go on in the same
/// way: `WORD, WORD: what follows, such as EXAMPLE or EXAMPLE.`
fn advised(fix: &str) -> Vec<(String, Vec<String>)> {
    let mut steps = Vec::new();
    for sentence in fix.trim_end_matches('.').split(". ") {
        let Some((words, rest)) = sentence.split_once(": ") else {
            continue;
        };
        for word in words.split(", ") {
            let examples = rest.split_once("such as ").map_or_else(
                || vec![word.to_owned()],
                |(_, examples)| {
                    let with_this_word = |example: &str| {
                        let (_, follows) = example.split_once(' ').unwrap();
                        format!("{word} {follows}")
                    };
                    examples.split(" or ").map(with_this_word).collect()
                },
            );
            steps.push((word.to_owned(), examples));
        }
    }
    steps
}

#[test]
fn a_refused_step_names_the_words_it_can_begin_with() {
    let cases = [
        (
            "stir everything but the MDI",
            "\"stir\" is none of the words that a process step can begin with",
        ),
        (
            "premix everything but the MDI",
            "\"premix everything but the MDI\": what goes in has to be one word",
        ),
        (
            "free rise",
            "\"free\" is none of the words that a process step can begin with",
        ),
        ("cure 24 h 23 °C", "temperatures are in K"),
        ("cure 1 day 296 K", "\"day\" is not s, min, h or d"),
        ("cure 24h 296K", "needs `<duration> <unit> <temperature> K`"),
        ("cure 24 h 296 K 50 RH", "relative humidity is a fraction"),
        ("apply 0.06 mm wet", "needs a µm thickness"),
        ("foam 5 min", "takes no setpoints"),
        ("", "an empty route step"),
    ];
    let mut lines = Vec::new();
    for (at, (step, said)) in cases.into_iter().enumerate() {
        let ran = formulate(&format!("refused-{at}"), &recipe(&[step, "foam"], "T-OPEN"));
        assert_eq!(
            (ran.exit, ran.code()),
            (2, UNCLOSED),
            "{step}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        let fix = ran.text("refusal.fix").unwrap();
        assert!(what.contains(said), "{step}: {what}");
        // A section of the plan helps nobody who has only the program.
        assert!(!what.contains('§') && !fix.contains('§'), "{what} {fix}");
        let words: Vec<_> = advised(fix).into_iter().map(|(word, _)| word).collect();
        assert_eq!(words, WORDS, "{step}: {fix}");
        record("refused-step", step, &ran);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn every_step_of_the_advice_is_accepted() {
    let refused = formulate("advice", &recipe(&["stir", "foam"], "T-OPEN"));
    let steps = advised(refused.text("refusal.fix").unwrap());
    let mut lines = vec![refused.line];
    for (word, examples) in &steps {
        for (at, step) in examples.iter().enumerate() {
            let ran = formulate(&format!("{word}-{at}"), &recipe(&[step], "T-OPEN"));
            assert_eq!(ran.exit, 0, "{step}: {}", ran.line);
            let label = ran.payload().at("route.operations.0.label");
            assert_eq!(label.and_then(Value::as_str), Some(&word[..]));
            record("accepted-step", step, &ran);
            lines.push(ran.line);
        }
    }
    // Five words take what goes in, one takes a thickness, five take a time with and without a humidity, five take nothing.
    assert_eq!(lines.len(), 1 + 5 + 1 + 5 * 2 + 5);
    // The last sentence of the advice says that most commands need no process at all.
    let whole = recipe(&["foam"], "T-OPEN");
    let (without, _) = whole.split_once("[route]").unwrap();
    let ran = formulate("without", without);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    record("no-steps", "", &ran);
    lines.push(ran.line);
    assert_valid(&lines);
}

/// The guide shows capsules and a process to copy, and lists the words of a step.
#[test]
fn the_capsules_and_the_process_of_the_guide_are_accepted() {
    let guide = include_str!("../../README.md");
    let (_, section) = guide.split_once("### Write your own recipe\n").unwrap();
    let (section, _) = section.split_once("\n### ").unwrap();
    let (_, block) = section.split_once("```toml\n").unwrap();
    let (block, _) = block.split_once("```").unwrap();
    let whole = recipe(&["foam"], "T-OPEN");
    let (slots, _) = whole.split_once("]\n[route]").unwrap();
    let capsules = "  { name = \"pcm\", role = \"pcm_capsule\", subassembly = \"capsules\", amount = \"15\" },\n]\n";
    let ran = formulate("guide", &[slots, capsules, block].concat());
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let count = ran.payload().at("route.operation_count");
    assert_eq!(count, Some(&Value::Number("4".to_owned())));
    record("guide", "capsules and process", &ran);
    assert_valid(&[ran.line]);
    let (_, table) = section.split_once("| Step | ").unwrap();
    for word in WORDS {
        assert!(table.contains(&format!("`{word}`")), "{word}");
    }
    let help = fchem(&["formulate", "recipe", "--help"]);
    assert!(help.line.contains("Write your own recipe"), "{}", help.line);
}

/// A role and a field that the reader does not know.
#[test]
fn an_unknown_role_or_field_is_answered_with_the_known_ones() {
    let whole = recipe(&["foam"], "T-OPEN");
    let water = "name = \"water\", role = \"water\"";
    assert_eq!(whole.matches(water).count(), 1);
    let glue = "name = \"water\", role = \"glue\"";
    let role = formulate("role", &whole.replace(water, glue));
    assert_eq!((role.exit, role.code()), (2, UNCLOSED), "{}", role.line);
    let fix = role.text("refusal.fix").unwrap();
    let roles = "Use one of these roles: polyol, isocyanate, extender, ";
    assert!(
        fix.starts_with(roles) && fix.contains("pcm_capsule"),
        "{fix}"
    );
    record("refused-role", "glue", &role);
    let colour = format!("{water}, colour = \"blue\"");
    let field = formulate("field", &whole.replace(water, &colour));
    assert_eq!((field.exit, field.code()), (2, UNCLOSED), "{}", field.line);
    let fix = field.text("refusal.fix").unwrap();
    assert!(fix.contains("\"Write your own recipe\""), "{fix}");
    record("refused-field", "colour", &field);
    assert_valid(&[role.line, field.line]);
}

#[test]
fn other_commands_that_read_the_recipe_say_the_same() {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join("recipe-steps-others.toml");
    std::fs::write(&file, recipe(&["stir", "foam"], "T-OPEN")).unwrap();
    let file = file.to_str().unwrap();
    let compared = fchem(&["compare", "index", file, file]);
    let expected = formulate("others-again", &recipe(&["stir", "foam"], "T-OPEN"));
    assert_eq!((compared.exit, compared.code()), (2, UNCLOSED));
    assert_eq!(compared.text("refusal.fix"), expected.text("refusal.fix"));
    record("refused-step", "compare index", &compared);
    assert_valid(&[compared.line, expected.line]);
    // A draft is no envelope. It prints the refusal as one.
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["draft", "migrate", "recipe", file])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned();
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(
        said.contains("Begin each step with one of these words"),
        "{said}"
    );
}

#[test]
fn an_unknown_tier_is_answered_with_the_tiers() {
    let ran = formulate("tier", &recipe(&["foam"], "public"));
    assert_eq!((ran.exit, ran.code()), (2, UNCLOSED), "{}", ran.line);
    let what = ran.text("refusal.what").unwrap();
    assert!(
        what.contains("\"polyol\"") && what.contains("\"public\""),
        "{what}"
    );
    let fix = ran.text("refusal.fix").unwrap();
    let (named, _) = fix
        .strip_prefix("Use one of these tiers: ")
        .and_then(|rest| rest.split_once(". "))
        .unwrap_or_else(|| panic!("{fix}"));
    let tiers: Vec<_> = named.split(", ").collect();
    assert_eq!(tiers, TIERS);
    record("refused-tier", "public", &ran);
    let mut lines = vec![ran.line];
    for tier in TIERS {
        let ran = formulate(tier, &recipe(&["foam"], tier));
        assert_eq!(ran.exit, 0, "{tier}: {}", ran.line);
        record("accepted-tier", tier, &ran);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

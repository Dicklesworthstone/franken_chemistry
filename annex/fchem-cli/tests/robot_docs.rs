//! FW-76.04: every verb has a schema that its results fit, and `ROBOT_DOCS.md` shows what the examples print now.
//!
//! When the page is out of date the test writes the new one to Cargo's test directory and names the changed sections.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use fchem_cli::json::{self, Value};
use fchem_cli::robot::{self, PAGE};
use fchem_cli::verbs::{VERBS, Verb};
use fchem_elements::codec::document_hash;
use run::{assert_valid, fchem, validate};

const CONTRACT: &str = include_str!("../CONTRACT.md");

/// What the command prints without `--format json`: a table, a schema or a page. With the exit code.
fn prints(args: &[&str]) -> (String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    (text, out.status.code().unwrap())
}

/// The sections of a page, by heading. What comes before the first heading is under the empty name.
fn sections(page: &str) -> BTreeMap<&str, &str> {
    page.split("\n## ")
        .enumerate()
        .map(|(at, text)| match text.split_once('\n') {
            Some((heading, body)) if at > 0 => (heading, body),
            _ => ("", text),
        })
        .collect()
}

/// The headings whose sections differ, or that only one page has.
fn changed<'a>(committed: &'a str, fresh: &'a str) -> Vec<&'a str> {
    let (old, new) = (sections(committed), sections(fresh));
    let mut names: Vec<&str> = old.keys().chain(new.keys()).copied().collect();
    names.sort_unstable();
    names.dedup();
    names.retain(|name| old.get(name) != new.get(name));
    names
}

fn blake3(text: &str) -> String {
    format!("b3:{}", document_hash(text.as_bytes()).to_hex())
}

/// The page once quoted the commit of the build that wrote it, so the test below failed at every other commit.
#[test]
fn the_page_is_the_same_for_every_build() {
    let page = |commit: &str| {
        robot::page(|_: &Verb| {
            format!("saved_by.git_rev     {commit}x\nreplayed_by.git_rev  {commit}\nsame  yes\n")
        })
    };
    let (one, other) = (page("1d068e99-dirty"), page("unrecorded"));
    assert!(one.contains("\nreplayed_by.git_rev  (the commit of your fchem)\nsame  yes\n"));
    // The commit of a saved result belongs to that result and stays.
    assert!(one.contains("\nsaved_by.git_rev     1d068e99-dirtyx\n"));
    assert_eq!(one.replace("1d068e99-dirtyx", "unrecordedx"), other);
}

#[test]
fn the_page_is_current_and_every_example_fits_its_schema() {
    let mut lines = Vec::new();
    let fresh = robot::page(|verb: &Verb| {
        let args = [verb.path, verb.example].concat();
        let ran = fchem(&args);
        let (table, exit) = prints(&[&args[..], &["--format", "table"]].concat());
        assert_eq!(exit, ran.exit, "{args:?}: {table}");
        let refused = ran.text("refusal.code").map(str::to_owned);
        common::Line {
            bead: "FW-76.04",
            stage: "robot-docs",
            detail: format!(
                "\"verb\":{},\"exit\":{exit},\"codes\":{}",
                json::string(&verb.path.join(" ")),
                robot::codes(verb).len()
            ),
            inputs: format!(
                "{{\"result\":{},\"schema\":{},\"seed\":0}}",
                json::string(ran.text("inputs_blake3").unwrap()),
                json::string(&blake3(verb.schema)),
            ),
            outcome: "PASS",
            refusal: refused.as_deref(),
            git_rev: ran.text("git_rev").filter(|rev| rev.len() == 40),
            elapsed_ms: ran.elapsed_ms,
        }
        .print();
        lines.push(ran.line);
        table
    });
    assert_eq!(lines.len(), VERBS.len());
    assert_valid(&lines);
    if fresh != PAGE {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ROBOT_DOCS.md");
        std::fs::write(&path, &fresh).unwrap();
        panic!(
            "ROBOT_DOCS.md is out of date in {:?}. The new page is {}",
            changed(PAGE, &fresh),
            path.display()
        );
    }
    println!("ROBOT_DOCS.md {}", blake3(PAGE));
}

/// Planted defect: a verb without documentation, or with an old example.
#[test]
fn a_missing_or_an_old_section_is_named() {
    let all = sections(PAGE);
    for verb in VERBS {
        let heading = format!("`fchem {}`", verb.path.join(" "));
        let body = all.get(heading.as_str());
        let body = body.unwrap_or_else(|| panic!("no section {heading}"));
        let whole = format!("\n## {heading}\n{body}");
        assert_eq!(PAGE.matches(&whole).count(), 1, "{heading}");
        assert_eq!(changed(&PAGE.replace(&whole, ""), PAGE), [&heading]);
        let old = whole.replace("$ fchem", "$ fchem --quiet");
        assert_ne!(old, whole, "{heading} has no example");
        assert_eq!(changed(&PAGE.replace(&whole, &old), PAGE), [&heading]);
    }
    assert!(changed(PAGE, PAGE).is_empty());
}

/// Answers that no example shows: a null field, a form with fewer fields, and a code from a library further down.
#[test]
fn rarer_answers_fit_their_schemas() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rarer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let save = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };

    // Below the gel point nothing dangles, and there is no network to cut.
    let network = ["network", "--illustrative", "--conversion", "0.1"];
    let sol = fchem(&[&network[..], &["--point", "0.1", "--scission", "0.1"]].concat());
    let dangling = sol.payload().at("point.dangling_fraction");
    assert_eq!(dangling, Some(&Value::Null), "{}", sol.line);
    let reverse_gel = sol.text("payload.scission.reverse_gel.status");
    assert_eq!(reverse_gel, Some("absent"), "{}", sol.line);

    // A requirement that the durability rule has nothing against.
    let requirement = save(
        "after-cure.req",
        "(task TASK-X-01 (mode bounds-only) (source \"the film is tack-free after cure\") \
         (horizon (after-exposure cure)) \
         (requirement (atom a (<= (obs probe_tack_work :after cure) W_max))))",
    );
    let clear = fchem(&["durability", "screen", &requirement]);
    let screen = clear.text("payload.screen");
    assert_eq!(screen, Some("clear"), "{}", clear.line);

    // An unclosed branch in a recipe's SMILES. The code comes from the SMILES reader.
    let recipe = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let whole = std::fs::read_to_string(root.join(recipe)).unwrap();
    let broken = whole.replace("CCCCOC(C)=O", "CCCCOC(C=O");
    assert_ne!(broken, whole);
    let broken = save("broken.toml", &broken);
    let formulate = fchem(&["formulate", "recipe", &broken]);
    let compare = fchem(&["compare", "index", recipe, &broken]);
    for refused in [&formulate, &compare] {
        assert_eq!(refused.code(), "FCHEM-IO-SMILES-SYNTAX", "{}", refused.line);
    }

    // A weighing record without the optional tables, and a sample of two weighings.
    let foam = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
    let record = "docs/examples/recipe_foam_balance.toml";
    let whole = std::fs::read_to_string(root.join(record)).unwrap();
    let (feed, tables) = whole.split_once("[pu]\n").unwrap();
    assert!(tables.contains("[article]\n"));
    let feed = save("feed.toml", feed);
    let plain = fchem(&["formulate", "weighed", foam, &feed]);
    assert_eq!(plain.exit, 0, "{}", plain.line);
    assert!(plain.payload().get("pu").is_none(), "{}", plain.line);
    assert!(plain.payload().get("article").is_none(), "{}", plain.line);
    let one = "--count 2 --balance-point 1 0 foam --feed-reading polyol_a 70 --feed-reading polyol_b 30 \
               --feed-reading water 1.8 --feed-reading deoa 0.5 --feed-reading surfactant 1 \
               --feed-reading catalysts 0.3 --feed-reading mpcm 15 --feed-reading pmdi 46.4 \
               --article-reading 163";
    let weighed = [
        "formulate",
        "weighed",
        foam,
        record,
        "--empirical",
        "trials",
    ];
    let one: Vec<&str> = one.split_whitespace().collect();
    let counted = fchem(&[&weighed[..], &one].concat());
    let reports = counted.payload().at("sample.reports");
    let reports = reports.and_then(Value::as_array).map(<[Value]>::len);
    assert_eq!(reports, Some(1), "{}", counted.line);

    // `--help` after other arguments gives the help of the verb, never a result.
    let late: Vec<_> = [
        &["network", "--illustrative", "--help"][..],
        &["meso", "thermal", "conductivity", "--help"],
        &["meso", "foam-thermal", "--illustrative", "-h"],
        &["meso", "foam-recharge", "--illustrative", "--help"],
    ]
    .iter()
    .map(|args| fchem(args))
    .collect();
    for help in &late {
        let schema = help.text("payload.schema");
        assert_eq!(schema, Some("fchem.cli-verb-help.v1"), "{}", help.line);
    }
    assert_valid(&late.into_iter().map(|ran| ran.line).collect::<Vec<_>>());

    // An error too large for exact arithmetic.
    let most = i128::MAX.to_string();
    let touch = ["decide", "touch", "contact", "26.19", "113.4", "--errors"];
    let large = fchem(&[&touch[..], &[&most, "1"]].concat());
    assert_eq!(large.code(), "FCHEM-NUM-OVERFLOW", "{}", large.line);

    let all = [sol, clear, formulate, compare, plain, counted, large];
    assert_valid(&all.map(|ran| ran.line));
}

/// Eight commands took their help from the library and offered `-` for standard input, and `fchem` refused it.
#[test]
fn a_command_whose_help_offers_standard_input_reads_it() {
    let mut offers = 0;
    for verb in VERBS {
        let help = fchem(&[verb.path, &["--help"]].concat());
        assert_eq!(help.exit, 0, "{}", help.line);
        let said = help.line.replace("\"reads_stdin\"", "");
        // `FILE|-` offers it, and `--capsule-heat|--core-heat` does not.
        let dash = |line: &str| line.split("|-").skip(1).any(|rest| !rest.starts_with('-'));
        if said.contains("stdin") || said.contains("standard input") || dash(&said) {
            offers += 1;
            assert!(verb.stdin, "fchem {} refuses it", verb.path.join(" "));
        }
    }
    assert!(offers >= 8, "{offers}");
}

/// Planted defects: a payload that breaks the verb's schema, and a refusal with another verb's code.
#[test]
fn the_validator_rejects_what_a_schema_does_not_allow() {
    let balanced = fchem(&["formula", "balance", "C3H8", "O2", "--to", "CO2", "H2O"]);
    for field in ["reactants", "products"] {
        let listed = balanced.payload().get(field).and_then(Value::as_array);
        assert_eq!(listed.map(<[Value]>::len), Some(2), "{field}");
    }
    let balanced = balanced.line;
    let refused = fchem(&["formula", "parse", "Xx"]).line;
    assert_valid(&[balanced.clone(), refused.clone()]);
    let plant = |line: &str, from: &str, to: &str, tag: &str| {
        let planted = line.replacen(from, to, 1);
        assert_ne!(planted, line, "{from} is not in {line}");
        let said = validate(&[planted]).unwrap_err();
        assert!(said.contains(tag), "{to}: {said}");
    };
    // A renamed field, a field of the wrong type, and a verb that publishes no schema.
    plant(
        &balanced,
        "\"reactants\":",
        "\"reagents\":",
        "PAYLOAD-SHAPE",
    );
    plant(
        &balanced,
        "\"products\":[",
        "\"products\":7,\"more\":[",
        "PAYLOAD-SHAPE",
    );
    plant(&balanced, "\"balance\"]", "\"weigh\"]", "VERB-SCHEMA");
    // A catalogued code that this verb never returns.
    let code = "\"code\":\"FCHEM-ID-UNKNOWN-ELEMENT\"";
    plant(
        &refused,
        code,
        "\"code\":\"FCHEM-DUR-SERVICE-LIFE\"",
        "REFUSAL-CODE",
    );
}

/// The codes that are neither in the catalogue of §29.6 nor among the proposed ones that the contract lists.
fn unknown(codes: &[String]) -> Vec<&String> {
    let known = |code: &String| {
        fchem_cli::is_catalogued(code) || CONTRACT.contains(&format!("| `{code}` |"))
    };
    codes.iter().filter(|code| !known(code)).collect()
}

#[test]
fn every_verb_publishes_its_schema_its_codes_and_its_section() {
    // Planted defect: a code that nobody has listed.
    let codes = ["FCHEM-NUM-OVERFLOW", "FCHEM-ID-NO-SUCH-CODE"].map(str::to_owned);
    assert_eq!(unknown(&codes), [&codes[1]]);

    let listed = prints(&["--help-json"]).0;
    let listed = Value::parse(listed.trim_end()).unwrap();
    let listed = listed.get("verbs").unwrap().as_array().unwrap();
    for (verb, entry) in VERBS.iter().zip(listed) {
        let (printed, exit) = prints(&[&["--schema"], verb.path].concat());
        assert_eq!(exit, 0, "{printed}");
        let printed = Value::parse(printed.trim_end()).unwrap();
        let own = Value::parse(verb.schema).unwrap();
        assert_eq!(printed.at("allOf.1"), Some(&own));
        let envelope = Value::parse(fchem_cli::SCHEMA).unwrap();
        assert_eq!(printed.at("allOf.0"), Some(&envelope));
        // Each file is about the verb that names it.
        let command = Value::parse(&json::strings(verb.path)).unwrap();
        assert_eq!(own.at("properties.command.const"), Some(&command));

        let codes = robot::codes(verb);
        assert!(unknown(&codes).is_empty(), "{:?}: {codes:?}", verb.path);
        assert!(codes.contains(&"FCHEM-IO-SCHEMA-INVALID".to_owned()));
        let codes = Value::parse(&json::strings(&codes)).unwrap();
        assert_eq!(entry.get("refusal_codes"), Some(&codes));

        let (section, exit) = prints(&[&["robot-docs"], verb.path].concat());
        assert_eq!(exit, 0, "{section}");
        assert!(section.starts_with(&format!("## `fchem {}`\n", verb.path.join(" "))));
        assert_eq!(section.matches("\n## ").count(), 0, "{section}");
        assert!(PAGE.contains(section.trim_end()), "{section}");
    }
    assert_eq!(prints(&["robot-docs"]), (PAGE.to_owned(), 0));

    let mut refused = Vec::new();
    for args in [
        &["robot-docs", "sim"][..],
        &["robot-docs", "formula"],
        &["robot-docs", "network", "extra"],
        &["--schema", "nonsense"],
    ] {
        let ran = fchem(args);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{args:?}"
        );
        refused.push(ran.line);
    }
    assert_valid(&refused);
}

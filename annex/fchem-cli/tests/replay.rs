//! `fchem replay` runs the command of a saved answer again (FW-76.11).

mod common;
mod run;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::VERBS;
use fchem_elements::codec::document_hash;
use run::{Ran, assert_valid, fchem};

const BALANCE: [&str; 7] = ["formula", "balance", "C3H8", "O2", "--to", "CO2", "H2O"];
/// The command line of `BALANCE` in its answer, as `run::fchem` calls it.
const ARGV: &str =
    r#""argv":["fchem","formula","balance","C3H8","O2","--to","CO2","H2O","--format","json"]"#;
const RECIPE: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
const DIFFERS: &str = "FCHEM-GYM-REPLAY-DIFFERS";
const INCOMPLETE: &str = "FCHEM-GYM-REPLAY-INCOMPLETE";
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

/// An empty directory of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("replay-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

fn recipe_text() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(RECIPE)).unwrap()
}

/// `text` with the one `from` replaced.
fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from} in {text}");
    text.replace(from, to)
}

/// Each listed difference: where, the saved value and the value now.
fn differences(ran: &Ran) -> Vec<(&str, Option<&str>, Option<&str>)> {
    let items = ran.payload().get("differences").and_then(Value::as_array);
    let items = items.unwrap_or_else(|| panic!("{}", ran.line));
    items
        .iter()
        .map(|item| {
            let part = |key| item.get(key).and_then(Value::as_str);
            (part("path").unwrap(), part("saved"), part("now"))
        })
        .collect()
}

#[test]
fn every_documented_answer_is_given_again() {
    let dir = scratch("examples");
    let (mut lines, mut replayed) = (Vec::new(), 0);
    for verb in VERBS {
        if matches!(verb.path, ["replay"] | ["journey", _]) {
            continue;
        }
        let name = dir.join(format!("{}.json", verb.path.join("-")));
        let name = name.to_str().unwrap();
        let first = fchem(&[verb.path, verb.example, &["--out-receipt", name]].concat());
        let again = fchem(&["replay", name]);
        assert_eq!(again.exit, 0, "{:?}: {}", verb.path, again.line);
        let payload = again.payload();
        assert_eq!(payload.get("same"), Some(&Value::Bool(true)));
        assert_eq!(
            payload.get("description_changed"),
            Some(&Value::Array(Vec::new()))
        );
        assert_eq!(differences(&again), []);
        assert_eq!(
            payload.get("claim_class"),
            first.envelope.get("claim_class")
        );
        // The options for all commands are not repeated. One of them would save a file.
        let words = payload.get("command_line").and_then(Value::as_array);
        let words = words.unwrap().iter().map(|word| word.as_str().unwrap());
        let expected = ["fchem"].iter().chain(verb.path).chain(verb.example);
        assert!(words.eq(expected.copied()), "{}", again.line);
        assert_eq!(std::fs::read_to_string(name).unwrap(), first.line);
        common::Line {
            bead: "FW-76.11",
            stage: "replay",
            detail: format!(
                "\"verb\":{},\"differences\":0",
                json::string(&verb.path.join(" "))
            ),
            inputs: format!(
                "{{\"saved\":\"b3:{}\",\"seed\":0}}",
                document_hash(&first.line).to_hex()
            ),
            outcome: "PASS",
            refusal: None,
            git_rev: again.text("git_rev"),
            elapsed_ms: again.elapsed_ms,
        }
        .print();
        lines.push(again.line);
        replayed += 1;
    }
    assert_eq!(replayed, VERBS.len() - 2);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), replayed);
    assert_valid(&lines);
}

#[test]
fn each_changed_value_is_named() {
    let dir = scratch("changed");
    let honest = fchem(&BALANCE).line;
    let recipe = fchem(&["formulate", "recipe", RECIPE]);
    let grams = recipe.text("payload.slots.0.commanded_amount.value");
    let grams = grams.unwrap();
    let was = format!(r#""commanded_amount":{{"value":"{grams}""#);
    let more = format!(r#""commanded_amount":{{"value":"{grams}1""#);
    let (digit, right) = (format!("\"{grams}1\""), format!("\"{grams}\""));
    let schema = r#""payload":{"schema":"#;
    let cases = [
        (
            "class",
            changed(
                &honest,
                r#""claim_class":"NoClaim""#,
                r#""claim_class":"Estimated""#,
            ),
            "claim_class",
            Some(r#""Estimated""#),
            Some(r#""NoClaim""#),
        ),
        (
            "extra",
            changed(&honest, schema, r#""payload":{"yield":0.98,"schema":"#),
            "payload.yield",
            Some("0.98"),
            None,
        ),
        (
            "refusal",
            changed(&honest, r#""refusal":null"#, r#""refusal":{}"#),
            "refusal",
            Some("{}"),
            Some("null"),
        ),
        // What an answer may be used for is part of it.
        (
            "admitted",
            changed(&honest, r#"{"admitted":false,"#, r#"{"admitted":true,"#),
            "admitted",
            Some("true"),
            Some("false"),
        ),
        (
            "granted",
            // The passport in it has a list of the same name.
            changed(
                &honest,
                r#""grants":[],"inputs_blake3""#,
                r#""grants":["formulation"],"inputs_blake3""#,
            ),
            "grants",
            Some(r#"["formulation"]"#),
            Some("[]"),
        ),
        (
            "written",
            changed(
                &honest,
                r#""writes_to_chemdb":false"#,
                r#""writes_to_chemdb":true"#,
            ),
            "writes_to_chemdb",
            Some("true"),
            Some("false"),
        ),
        (
            "command",
            changed(
                &honest,
                r#""command":["formula","balance"]"#,
                r#""command":["formula","parse"]"#,
            ),
            "command.1",
            Some(r#""parse""#),
            Some(r#""balance""#),
        ),
        (
            "digit",
            recipe.line.replacen(&was, &more, 1),
            "payload.slots.0.commanded_amount.value",
            Some(digit.as_str()),
            Some(right.as_str()),
        ),
    ];
    let mut lines = Vec::new();
    for (name, text, path, saved, now) in &cases {
        let ran = fchem(&["replay", &write(&dir, &format!("{name}.json"), text)]);
        assert_eq!((ran.exit, ran.code()), (2, DIFFERS), "{name}: {}", ran.line);
        assert_eq!(differences(&ran), [(*path, *saved, *now)], "{name}");
        assert_eq!(ran.payload().get("same"), Some(&Value::Bool(false)));
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(path), "{what}");
        lines.push(ran.line);
    }

    // The saved answer lacks a field.
    let Some(Value::Object(fields)) = recipe.envelope.get("payload") else {
        panic!("{}", recipe.line)
    };
    let (key, value) = fields.last().unwrap();
    let last = format!(",{}:{}}},", json::string(key), value.to_json());
    let short = changed(&recipe.line, &last, "},");
    let ran = fchem(&["replay", &write(&dir, "short.json", &short)]);
    let path = format!("payload.{key}");
    let found = differences(&ran);
    assert_eq!(found.len(), 1, "{}", ran.line);
    assert_eq!((found[0].0, found[0].1), (path.as_str(), None));
    assert!(found[0].2.is_some());
    lines.push(ran.line);
    assert_valid(&lines);
}

/// The order of fields is not part of the answer, and neither are the words around it.
#[test]
fn the_same_answer_in_other_words_is_the_same() {
    let dir = scratch("words");
    let honest = fchem(&BALANCE).line;
    let moved = changed(&honest, r#"{"admitted":false,"#, "{");
    let end = r#","writes_to_chemdb":false}"#;
    let moved = changed(
        &moved,
        end,
        r#","writes_to_chemdb":false,"admitted":false}"#,
    );
    let explicits = r#""five_explicits":{"#;
    let worded = changed(&honest, explicits, r#""five_explicits":{"old":"words","#);
    let mut lines = Vec::new();
    for (name, text, described) in [("moved", moved, 0), ("worded", worded, 1)] {
        let ran = fchem(&["replay", &write(&dir, &format!("{name}.json"), &text)]);
        assert_eq!(ran.exit, 0, "{name}: {}", ran.line);
        let list = ran.payload().get("description_changed");
        let list = list.and_then(Value::as_array).unwrap();
        assert_eq!(list.len(), described, "{name}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn an_answer_whose_inputs_changed_is_not_compared() {
    let dir = scratch("inputs");
    let mine = write(&dir, "mine.toml", &recipe_text());
    let saved = dir.join("saved.json");
    let saved = saved.to_str().unwrap();
    let first = fchem(&["formulate", "recipe", &mine, "--out-receipt", saved]);
    assert_eq!(first.exit, 0, "{}", first.line);
    assert_eq!(fchem(&["replay", saved]).exit, 0);

    // A comment changes no number, but the answer was not computed from this file.
    write(&dir, "mine.toml", &format!("{}\n# a note\n", recipe_text()));
    let edited = fchem(&["replay", saved]);
    std::fs::rename(&mine, dir.join("elsewhere.toml")).unwrap();
    let missing = fchem(&["replay", saved]);
    // Another formula on the command line of the same answer.
    let ethane = changed(&fchem(&BALANCE).line, ARGV, &ARGV.replace("C3H8", "C2H6"));
    let other = fchem(&["replay", &write(&dir, "other.json", &ethane)]);
    assert!(edited.line.contains("mine.toml") && missing.line.contains("mine.toml"));
    let mut lines = Vec::new();
    for (ran, says) in [
        (edited, "A file has changed"),
        (missing, "which is not there"),
        (other, "digest of the command line"),
    ] {
        assert_eq!((ran.exit, ran.code()), (2, INCOMPLETE), "{}", ran.line);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(says), "{what}");
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

#[test]
fn what_cannot_be_replayed_is_refused() {
    let dir = scratch("refused");
    let honest = fchem(&BALANCE).line;
    let with = |words: &str| changed(&honest, ARGV, &format!("\"argv\":[{words}]"));

    // Standard input, from a real run.
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["formulate", "recipe", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    std::io::Write::write_all(&mut input, recipe_text().as_bytes()).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let piped = String::from_utf8(out.stdout).unwrap();

    let no_refusal = r#""refusal":null"#;
    let late = r#""refusal":{"what":"the run took longer than its limit of 1 s"}"#;
    let probe = r#""off-graph-probe:r002-tierb""#;
    let program = "no command line that starts with fchem";
    let envelope = "not an fchem envelope";
    let cases = [
        ("piped", piped, INCOMPLETE, "standard input"),
        (
            "late",
            changed(&honest, no_refusal, late),
            INCOMPLETE,
            "time limit",
        ),
        (
            "journey",
            with(r#""fchem","journey","run","J0-touch""#),
            INCOMPLETE,
            "the times of its stages",
        ),
        (
            "replay",
            with(r#""fchem","replay","x.json""#),
            USAGE,
            "itself the result of a replay",
        ),
        ("program", with(r#""other","formula""#), USAGE, program),
        ("numbers", with(r#""fchem",1"#), USAGE, program),
        ("verb", with(r#""fchem","brew""#), USAGE, "names no command"),
        (
            "option",
            with(r#""fchem","--seed","x""#),
            USAGE,
            "not a whole number",
        ),
        (
            "probe",
            changed(&honest, r#""annex:fchem""#, probe),
            USAGE,
            "off-graph-probe",
        ),
        (
            "double",
            changed(&honest, r#""payload":{"#, r#""payload":{"schema":1,"#),
            USAGE,
            envelope,
        ),
        (
            "schema",
            changed(&honest, r#""fchem.cli-envelope.v1""#, r#""other.v1""#),
            USAGE,
            envelope,
        ),
        ("text", "not JSON".to_owned(), USAGE, envelope),
    ];
    let mut lines = Vec::new();
    for (name, text, code, says) in &cases {
        let ran = fchem(&["replay", &write(&dir, &format!("{name}.json"), text)]);
        let exit = if *code == USAGE { 1 } else { 2 };
        assert_eq!(
            (ran.exit, ran.code()),
            (exit, *code),
            "{name}: {}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(says), "{name}: {what}");
        assert_eq!(ran.payload(), &Value::Null, "{name}");
        lines.push(ran.line);
    }
    for args in [
        &["replay"][..],
        &["replay", "a.json", "b.json"],
        &["replay", "no-such-file.json"],
    ] {
        let ran = fchem(args);
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

/// A file from someone else may name a path to write to. A replay must not create it.
#[test]
fn a_replay_writes_no_file() {
    let dir = scratch("writes");
    let target = dir.join("written.json");
    let option = format!(
        r#""H2O","--out-receipt",{},"--format""#,
        json::string(target.to_str().unwrap())
    );
    let argv = changed(ARGV, r#""H2O","--format""#, &option);
    let foreign = changed(&fchem(&BALANCE).line, ARGV, &argv);
    let ran = fchem(&["replay", &write(&dir, "foreign.json", &foreign)]);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert!(!target.exists());
}

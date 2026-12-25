//! `--args FILE` puts the words of a file into the command line, and the answer is that of the typed command.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{VERBS, Verb};
use run::{Ran, assert_valid, fchem};

const CASES: &str = "annex/fchem-cli/examples/cases";
const FILES: [(&str, [&str; 2]); 5] = [
    ("coating-in-use.args", ["migrate", "recipe-history"]),
    ("coating-sink.args", ["migrate", "recipe"]),
    ("foam-heat.args", ["meso", "foam"]),
    ("pad-overnight.args", ["meso", "foam-coupled-recharge"]),
    ("recharge-overnight.args", ["meso", "coupled-recharge"]),
];
const USAGE: &str = "FCHEM-IO-SCHEMA-INVALID";

fn verb(path: [&str; 2]) -> &'static Verb {
    VERBS.iter().find(|verb| verb.path == path).unwrap()
}

/// An empty directory of its own for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("args-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) -> String {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Everything in an answer but the time that it took.
fn record(ran: &Ran) -> Vec<&(String, Value)> {
    let Value::Object(fields) = &ran.envelope else {
        panic!("{}", ran.line)
    };
    let kept: Vec<_> = fields.iter().filter(|(k, _)| k != "budget_used").collect();
    assert_eq!(kept.len() + 1, fields.len());
    kept
}

fn log(ran: &Ran, file: &str) {
    common::Line {
        bead: "fc-bd-001-apqho",
        stage: "args-file",
        detail: format!("\"file\":{}", json::string(file)),
        inputs: format!(
            "{{\"command\":{},\"seed\":0}}",
            json::string(ran.text("inputs_blake3").unwrap())
        ),
        outcome: "PASS",
        refusal: ran.text("refusal.code"),
        git_rev: ran.text("git_rev"),
        elapsed_ms: ran.elapsed_ms,
    }
    .print();
}

#[test]
fn every_example_file_gives_the_record_of_its_command() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cases");
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    found.sort();
    assert_eq!(found, FILES.map(|(file, _)| file));

    let guide = include_str!("../../README.md");
    let mut lines = Vec::new();
    for (file, path) in FILES {
        // The tests of these commands compare their examples with the README of `annex/`.
        let typed = fchem(&[verb(path).path, verb(path).example].concat());
        let name = format!("{CASES}/{file}");
        let ran = fchem(&["--args", &name]);
        assert_eq!(ran.exit, 0, "{file}: {}", ran.line);
        assert_eq!(record(&ran), record(&typed), "{file}");
        // The README leads to the file, and the file says how to run it.
        assert!(guide.contains(&format!("(fchem-cli/examples/cases/{file})")));
        let text = std::fs::read_to_string(run_root().join(&name)).unwrap();
        assert!(text.contains(&format!("\n#   fchem --args {name}\n")));
        log(&ran, file);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

fn run_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn a_changed_value_in_the_file_changes_the_answer() {
    let dir = scratch("changed");
    let text = std::fs::read_to_string(run_root().join(CASES).join("foam-heat.args")).unwrap();
    assert_eq!(text.matches("--batch-g 1000\n").count(), 1);
    let half = write(
        &dir,
        "half.args",
        text.replace("--batch-g 1000\n", "--batch-g 500\n"),
    );
    let ran = fchem(&["--args", &half]);
    let mut typed = [verb(["meso", "foam"]).path, verb(["meso", "foam"]).example].concat();
    let whole = fchem(&typed);
    let at = typed.iter().position(|word| *word == "--batch-g").unwrap();
    typed[at + 1] = "500";
    assert_eq!(record(&ran), record(&fchem(&typed)));
    assert_ne!(ran.payload(), whole.payload());
}

#[test]
fn a_file_can_hold_a_part_and_a_saved_answer_does_not_need_it() {
    let dir = scratch("part");
    let typed = ["formula", "balance", "C3H8", "O2", "--to", "CO2", "H2O"];
    let burnt = write(&dir, "burnt.args", "C3H8 O2 # propane in air\n");
    let gives = write(&dir, "gives.args", "--to CO2 \\\n  'H2O'\n");
    let saved = dir.join("saved.json");
    let saved = saved.to_str().unwrap();
    let parts = ["formula", "balance", "--args", &burnt, "--args", &gives];
    assert_eq!(record(&fchem(&parts)), record(&fchem(&typed)));

    // With the program's name in front, as in both READMEs.
    for name in ["fchem", "\"$fchem_bin\""] {
        let copied = write(&dir, "copied.args", format!("{name} {}", typed.join(" ")));
        assert_eq!(record(&fchem(&["--args", &copied])), record(&fchem(&typed)));
    }

    let first = fchem(&[&parts[..], &["--out-receipt", saved]].concat());
    assert_eq!(first.exit, 0, "{}", first.line);
    // The files now ask something else.
    write(&dir, "burnt.args", "CH4 O2");
    std::fs::rename(&gives, dir.join("gone.args")).unwrap();
    let again = fchem(&["replay", saved]);
    assert_eq!(again.exit, 0, "{}", again.line);
    let argv = first.envelope.at("replay_handle.argv").unwrap();
    let argv = argv.as_array().unwrap();
    let argv: Vec<_> = argv.iter().map(|w| w.as_str().unwrap()).collect();
    assert_eq!(argv[1..=typed.len()], typed);
}

/// Options stand in groups with an empty line between them, and every group begins with a comment.
#[test]
fn every_group_of_options_has_a_comment() {
    for (file, _) in FILES {
        let text = std::fs::read_to_string(run_root().join(CASES).join(file)).unwrap();
        let groups: Vec<_> = text
            .split("\n\n")
            .filter(|group| group.lines().any(|line| line.starts_with("--")))
            .collect();
        assert!(groups.len() > 4, "{file}");
        for group in groups {
            let comment = group.trim_start().lines().next().unwrap();
            assert!(
                comment.starts_with("# ") && comment.len() > 20,
                "{file}: {group}"
            );
        }
    }
}

/// The comment of every example says which words tell where a number comes from. A wrong word makes the program list them.
#[test]
fn the_comments_name_the_words_that_the_program_takes() {
    let dir = scratch("kinds");
    let list = |text: &str| -> BTreeSet<String> {
        text.split([',', ' '])
            .filter(|word| !word.is_empty() && *word != "or")
            .map(str::to_owned)
            .collect()
    };
    for (file, _) in FILES {
        let text = std::fs::read_to_string(run_root().join(CASES).join(file)).unwrap();
        let wrong = write(&dir, file, text.replacen(" illustrative ", " guess ", 1));
        let ran = fchem(&["--args", &wrong]);
        let what = ran.text("refusal.what").unwrap();
        let taken = list(what.split_once("source kind must be ").unwrap().1);
        assert_eq!(taken.len(), 3, "{what}");
        let comment = text.replace("\n# ", " ");
        let (_, named) = comment.split_once("where the numbers come from (").unwrap();
        assert_eq!(list(named.split_once(')').unwrap().0), taken, "{file}");
    }
}

#[test]
fn a_file_that_does_not_hold_a_command_is_refused_by_name() {
    let dir = scratch("refused");
    let folder = dir.to_str().unwrap().to_owned();
    let missing = dir.join("missing.args").to_str().unwrap().to_owned();
    let mut asked = vec![
        (missing, "cannot read "),
        (folder, "it is not a regular file"),
        (
            write(&dir, "empty.args", "# nothing\n\n"),
            " holds no command",
        ),
        (write(&dir, "name.args", "fchem\n"), " holds no command"),
        (
            write(&dir, "latin.args", b"--source '20 \xb0C'"),
            " is not UTF-8 text",
        ),
        (
            write(
                &dir,
                "open.args",
                "meso foam\n--source 'made up\n--batch-g 100\n",
            ),
            ", line 2: the quote ' is not closed",
        ),
        (
            write(&dir, "word.args", "formula parse H2O\n\u{2013}json\n"),
            ", line 2: a word starts with \u{2013}",
        ),
        (
            write(&dir, "nested.args", "formula parse\n--args other.args\n"),
            ", line 2: a file for --args cannot name another one",
        ),
    ];
    let mut lines = Vec::new();
    for (file, says) in asked.drain(..) {
        let ran = fchem(&["--args", &file]);
        let what = ran.text("refusal.what").unwrap();
        assert_eq!((ran.exit, ran.code()), (1, USAGE), "{}", ran.line);
        assert!(what.contains(&file) && what.contains(says), "{what}");
        lines.push(ran.line);
    }
    // Nothing follows the option.
    let args = ["--json", "formula", "parse", "H2O", "--args"].map(str::to_owned);
    let reply = fchem_cli::run(&args, &mut std::io::empty(), false);
    assert!(reply.exit == 1 && reply.stdout.contains("--args needs a value"));
    lines.push(reply.stdout);
    assert_valid(&lines);
}

#[test]
fn after_two_hyphens_args_is_a_word_like_any_other() {
    let dir = scratch("literal");
    let ends = write(&dir, "ends.args", "--json formula parse --\n");
    let inside = write(&dir, "inside.args", "--json formula parse -- --args\n");
    let words: [&[&str]; 3] = [
        &["--json", "formula", "parse", "--", "--args"],
        &["--args", &ends, "--args"],
        &["--args", &inside],
    ];
    for words in words {
        let args: Vec<_> = words.iter().map(|word| (*word).to_owned()).collect();
        let reply = fchem_cli::run(&args, &mut std::io::empty(), false);
        // The verb gets it, and refuses it.
        let answer = Value::parse(reply.stdout.trim_end()).unwrap();
        let what = answer.at("refusal.what").and_then(Value::as_str);
        assert_eq!(what, Some("parse takes one formula"), "{words:?}");
        let argv = answer.at("replay_handle.argv").unwrap();
        let argv = argv.as_array().unwrap();
        let last = argv.last().and_then(Value::as_str);
        assert!(argv.len() == 6 && last == Some("--args"), "{words:?}");
    }
}

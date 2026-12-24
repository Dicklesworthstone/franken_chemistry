//! `fchem network gel-range` through the binary. Every value here is made up.
//!
//! The command solves for the extreme mixtures. This file tries a grid of mixtures instead and keeps those that fit.
#![forbid(unsafe_code)]

mod common;
mod run;

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem};

const EXAMPLE: &str = "annex/fchem-rung-network/examples/inputs/ambiguity-gel.input";
const UNRESOLVED: &str = "FCHEM-RUNG-SOURCE-UNRESOLVED";

/// A polyol that should be a triol, but holds some molecules with one or two groups. The datasheet gives 2.7 to 2.9 groups
/// per molecule. The partner is a triisocyanate at index 105.
const DATASHEET: &str = "\
schema | fchem.ambiguity-gel.input.v1
run | polyether at index 105
family | a | polyether triol | made up
architecture | a | network-precursor | made up
support | a | made up | nothing but these three kinds of molecule
population | a | monol | 1000 | 1 | made up
population | a | diol | 2000 | 2 | made up
population | a | triol | 3000 | 3 | made up
moment | a | datasheet | number-functionality | 2.7 | 2.9 | specification | made up
family | b | triisocyanate | made up
architecture | b | network-precursor | made up
support | b | made up | one kind of molecule
population | b | trimer | 504 | 3 | made up
group-ratio | 100/105 | specification | made up: index 105
family-product | independent-cartesian | made up | two separate drums
conversion | 0.53 | illustrative | made up
";

fn scratch(name: &str) -> String {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gel-range-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_str().unwrap().to_owned()
}

fn ask(name: &str, document: &str) -> Ran {
    let file = scratch(name);
    std::fs::write(&file, document).unwrap();
    fchem(&["network", "gel-range", "--input", &file])
}

/// Lowest and highest gel conversion over all mixtures of `kinds` (groups per molecule) in steps of half a percent whose
/// average lies in `average`. The gel point of an ideal network is where ratio × p² × (f_a - 1) × (f_b - 1) = 1, with the
/// functionality f of a randomly chosen group.
fn by_trial(kinds: [f64; 3], average: [f64; 2], ratio: f64, partner: f64) -> [f64; 2] {
    let mut found = [f64::INFINITY, 0.0_f64];
    for first in 0..=200_u32 {
        for second in 0..=200 - first {
            let parts = [first, second, 200 - first - second].map(|part| f64::from(part) / 200.0);
            let over = |power: i32| -> f64 {
                kinds
                    .iter()
                    .zip(parts)
                    .map(|(f, part)| part * f.powi(power))
                    .sum()
            };
            if over(1) < average[0] - 1e-9 || over(1) > average[1] + 1e-9 {
                continue;
            }
            let gel = (ratio * (over(2) / over(1) - 1.0) * (partner - 1.0))
                .recip()
                .sqrt();
            found = [found[0].min(gel), found[1].max(gel)];
        }
    }
    found
}

fn root(ran: &Ran) -> [f64; 2] {
    assert_eq!(ran.exit, 0, "{}", ran.line);
    let root = ran.payload().at("threshold.root").and_then(Value::as_array);
    let Some([Value::Number(lo), Value::Number(hi)]) = root else {
        panic!("no range: {}", ran.line)
    };
    [lo.parse().unwrap(), hi.parse().unwrap()]
}

fn near(ran: &Ran, expected: [f64; 2]) {
    let found = root(ran);
    for (found, expected) in found.into_iter().zip(expected) {
        assert!(
            (found - expected).abs() < 1e-9,
            "{found} differs from {expected}: {}",
            ran.line
        );
    }
}

fn log(ran: &Ran, what: &str) {
    common::Line {
        bead: "fc-bd-001-2zzqr",
        stage: "gel-range",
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

#[test]
fn the_range_is_that_of_every_mixture_with_the_declared_averages() {
    // Three groups on average: a pure triol, or as many diols as tetrols, or anything between.
    let ran = fchem(&["network", "gel-range", "--input", EXAMPLE]);
    let expected = by_trial([2.0, 3.0, 4.0], [3.0, 3.0], 1.0, 2.0);
    near(&ran, expected);
    // The conversion in the file, 0.7, lies between the two ends.
    assert_eq!(ran.text("payload.query.positive_gel"), Some("SomeMembers"));

    // The README shows this command, its figures and the line that settles the question.
    let guide = include_str!("../../README.md").replace("\r\n", "\n");
    let (_, text) = guide
        .split_once("```bash\nfchem network gel-range ")
        .unwrap();
    let (command, text) = text.split_once("\n```\n").unwrap();
    assert_eq!(command, format!("--input {EXAMPLE}"));
    let (text, _) = text.split_once("\n### ").unwrap();
    let [low, high] = expected.map(|gel| format!("{:.1}", 100.0 * gel));
    assert!(text.contains(&format!("{low} to {high}%")), "{text}");
    let line = text
        .split('`')
        .find(|part| part.starts_with("exclude | "))
        .unwrap();
    let whole = include_str!("../../fchem-rung-network/examples/inputs/ambiguity-gel.input");
    let settled = ask("settled.input", &format!("{whole}\n{line}\n"));
    near(&settled, [expected[1], expected[1]]);
    assert_eq!(settled.text("payload.query.positive_gel"), Some("NoMember"));

    let sheet = ask("datasheet.input", DATASHEET);
    let expected = by_trial([1.0, 2.0, 3.0], [2.7, 2.9], 100.0 / 105.0, 3.0);
    near(&sheet, expected);
    assert!(expected[0] < 0.53 && 0.53 < expected[1], "{expected:?}");
    assert_eq!(
        sheet.text("payload.query.positive_gel"),
        Some("SomeMembers")
    );
    // The isocyanate is in excess, so every group of the polyol can react.
    assert_eq!(sheet.text("payload.maximum_conversion_a"), Some("1"));

    // The same document on standard input.
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(["network", "gel-range", "--input", "-", "--format", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(DATASHEET.as_bytes()).unwrap();
    drop(input);
    let piped = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    let read = Value::parse(piped.trim_end()).unwrap();
    assert_eq!(read.get("payload"), Some(sheet.payload()));

    log(&ran, "example");
    log(&settled, "no tetrol");
    log(&sheet, "datasheet");
    assert_valid(&[ran.line, settled.line, sheet.line, piped]);
}

#[test]
fn a_slip_is_refused_with_what_to_do() {
    let mut lines = Vec::new();
    for (old, new, code, what) in [
        // Index 105 written as it stands on the sheet.
        (
            "group-ratio | 100/105",
            "group-ratio | 105",
            UNRESOLVED,
            "input line 14: a group ratio of 105 is outside 1/50 to 50; write an index of 105 as 1.05, or as 100/105",
        ),
        (
            "conversion | 0.53",
            "conversion | 53",
            UNRESOLVED,
            "input line 16: the exact A-group conversion must lie in [0,1]",
        ),
        // No mixture of these three kinds has more than three groups per molecule.
        (
            "| 2.7 | 2.9 |",
            "| 3.1 | 3.3 |",
            "FCHEM-IO-MWD-INVALID",
            "no number-fraction distribution",
        ),
        (
            "population | b | trimer | 504 | 3 |",
            "population | b | trimer | 504 | 3.4 |",
            UNRESOLVED,
            "input line 13: functionality and star arms require unsigned integers",
        ),
    ] {
        assert_eq!(DATASHEET.matches(old).count(), 1, "{old}");
        let ran = ask("slip.input", &DATASHEET.replace(old, new));
        assert_eq!((ran.exit, ran.code()), (2, code), "{}", ran.line);
        let said = ran.text("refusal.what").unwrap();
        assert!(said.contains(what), "{what}: {said}");
        assert!(ran.payload().at("threshold").is_none(), "{}", ran.line);
        log(&ran, what);
        lines.push(ran.line);
    }
    // Without a document there is no answer. The built-in case of the older program is not offered.
    for (args, what) in [
        (&[][..], "this command reads one document and nothing else"),
        (&["--conversion", "7/10"], "unknown option \"--conversion\""),
        (
            &["--input"],
            "this command reads one document and nothing else",
        ),
        (
            &["--input", EXAMPLE, "--exclude-tetrol"],
            "unknown option \"--exclude-tetrol\"",
        ),
    ] {
        let ran = fchem(&[&["network", "gel-range"], args].concat());
        assert_eq!(
            (ran.exit, ran.code(), ran.text("refusal.what")),
            (1, "FCHEM-IO-SCHEMA-INVALID", Some(what)),
            "{}",
            ran.line
        );
        assert!(ran.text("refusal.fix").unwrap().contains(EXAMPLE));
        log(&ran, what);
        lines.push(ran.line);
    }
    assert_valid(&lines);
}

//! FW-51.09: run the built `fchem` binary as a new user and as an agent would.
//!
//! Every envelope printed here goes through `docs/delivery/FW-51/validate_envelope_v1.py`, so the tests need `python3`.
//! Run with `--nocapture` to see one log line per process.
#![forbid(unsafe_code)]

mod common;

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{NOT_STAGED, VERBS, Verb};

const FIRST_SESSION: &str = include_str!("first_session.jsonl");
const FOAM_RECIPE: &str =
    "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// A new directory for one test's files, under Cargo's own test directory.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Ran {
    args: Vec<String>,
    exit: i32,
    stdout: String,
    stderr: String,
}

impl Ran {
    fn context(&self) -> String {
        format!(
            "fchem {:?} exited {}\nstdout: {}\nstderr: {}",
            self.args, self.exit, self.stdout, self.stderr
        )
    }

    /// The one JSON line this run printed.
    fn envelope(&self) -> Value {
        let line = self.stdout.strip_suffix('\n').unwrap_or("");
        assert!(
            !line.is_empty() && !line.contains('\n'),
            "{}",
            self.context()
        );
        Value::parse(line).unwrap_or_else(|e| panic!("{e}\n{}", self.context()))
    }

    fn code(&self) -> String {
        let envelope = self.envelope();
        envelope
            .at("refusal.code")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("no refusal code\n{}", self.context()))
            .to_owned()
    }
}

fn spawn(args: &[&str], stdin: Option<&[u8]>) -> Ran {
    let started = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_fchem"))
        .args(args)
        .current_dir(root())
        // A user's shell sets no thread limit; the binary must set its own.
        .env_remove("RAYON_NUM_THREADS")
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fchem");
    if let Some(bytes) = stdin {
        child.stdin.take().unwrap().write_all(bytes).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let ran = Ran {
        args: args.iter().map(|&a| a.to_owned()).collect(),
        exit: out.status.code().expect("fchem was killed by a signal"),
        stdout: String::from_utf8(out.stdout).expect("UTF-8 output"),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    };
    log(&ran, started.elapsed().as_millis());
    ran
}

fn fchem(args: &[&str]) -> Ran {
    spawn(args, None)
}

/// One plan §56.0 line for one process.
fn log(ran: &Ran, elapsed_ms: u128) {
    let envelope = Value::parse(ran.stdout.trim_end()).unwrap_or(Value::Null);
    let text = |path: &str| envelope.at(path).and_then(Value::as_str);
    // A table says "Refused: CODE (exit N)".
    let in_table = || ran.stdout.split_once("\nRefused: ")?.1.split(' ').next();
    let refusal = text("refusal.code").or_else(in_table);
    common::Line {
        bead: "FW-51.09",
        stage: "first-session",
        detail: format!(
            "\"argv\":{},\"exit\":{}",
            json::strings(&ran.args),
            ran.exit
        ),
        inputs: text("inputs_blake3").map_or_else(
            || "{}".to_owned(),
            |digest| format!("{{\"arguments\":{}}}", json::string(digest)),
        ),
        // The program answered, or said why not. The test itself judges which of the two was right.
        outcome: if ran.exit == 0 || refusal.is_some() {
            "PASS"
        } else {
            "FAIL"
        },
        refusal,
        git_rev: text("git_rev"),
        elapsed_ms,
    }
    .print();
}

/// What the published validator says about these envelopes.
fn validator(lines: &str) -> (bool, String) {
    let mut child = Command::new("python3")
        .args(["-I", "docs/delivery/FW-51/validate_envelope_v1.py", "-"])
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("these tests need python3");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(lines.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&said).into_owned(),
    )
}

fn assert_valid(runs: &[Ran]) {
    let lines: String = runs.iter().map(|r| r.stdout.as_str()).collect();
    let (ok, said) = validator(&lines);
    assert!(ok, "{said}");
    assert!(
        said.contains(&format!("PASS {} envelopes", runs.len())),
        "{said}"
    );
}

/// What a staged result may never say, beyond the schema.
fn overstates(envelope: &Value) -> Option<String> {
    let text = |path: &str| envelope.at(path).and_then(Value::as_str);
    if text("provenance") != Some("annex:fchem") {
        return Some(format!("provenance {:?}", text("provenance")));
    }
    if !matches!(
        text("claim_class"),
        Some("NoClaim" | "Estimated" | "Refused")
    ) {
        return Some(format!("claim class {:?}", text("claim_class")));
    }
    if envelope.get("admitted") != Some(&Value::Bool(false)) {
        return Some("admitted".to_owned());
    }
    None
}

fn command(verb: &Verb) -> Vec<&'static str> {
    [verb.path, verb.example].concat()
}

/// Numbers in a text, as written. `joiners` are the characters that do not end a word.
///
/// An `≈` value is a rounded copy of an exact fraction in the JSON, so it does not count.
fn numbers(text: &str, joiners: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || joiners.contains(c)))
        .filter(|word| {
            word.trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_digit())
        })
        .map(|word| word.trim_end_matches('.').to_owned())
        .collect()
}

/// The fields that differ between two runs of the same command, because they record the run and not the answer.
fn run_fields(verb: &Verb) -> &'static [&'static str] {
    match verb.path[0] {
        // Migrant records carry the time they were written.
        "migrate" => &["ts", "elapsed_ms"],
        // A journey also names its process and what each stage and attempt took. The last two are digests over those.
        "journey" => &[
            "ts",
            "elapsed_ms",
            "run",
            "wall_ms",
            "charged_ms",
            "elapsed_wall.value",
            "cpu_seconds.value",
            "cpu_seconds.estimated",
            "attempts.interval",
            "attempts.cpu_ticks",
            "attempts.overrun_ticks",
            "attempts.rss_peak_diag",
            "stage_record",
            "inputs.receipt",
        ],
        _ => &[],
    }
}

/// The value with `fields` blank, so two runs can be compared. A field is a key, or a key with the one above it.
fn without(fields: &[&str], value: &Value) -> Value {
    without_under("", fields, value)
}

fn without_under(above: &str, fields: &[&str], value: &Value) -> Value {
    match value {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| without_under(above, fields, item))
                .collect(),
        ),
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .map(|(key, value)| {
                    let path = format!("{above}.{key}");
                    let value = if fields.iter().any(|field| *field == key || *field == path) {
                        Value::Null
                    } else {
                        without_under(key, fields, value)
                    };
                    (key.clone(), value)
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

#[test]
fn every_documented_example_runs_and_prints_a_valid_envelope() {
    let seal = std::fs::read(root().join("data/chemdb/SEAL")).unwrap();
    let mut runs = Vec::new();
    for verb in VERBS {
        let args = command(verb);
        let ran = fchem(&args);
        let refuses = verb.path == ["durability", "screen"];
        assert_eq!(ran.exit, if refuses { 2 } else { 0 }, "{}", ran.context());
        let envelope = ran.envelope();
        assert_eq!(overstates(&envelope), None, "{}", ran.context());
        // `explain` quotes the catalogue, which uses the word.
        let quotes = verb.path == ["explain"];
        assert!(
            quotes || !ran.stdout.contains("Validated"),
            "{}",
            ran.context()
        );
        let class = envelope.at("claim_class").unwrap().as_str().unwrap();
        assert_eq!(
            class,
            if refuses {
                "Refused"
            } else {
                verb.class.as_str()
            }
        );
        assert!(ran.stderr.is_empty(), "{}", ran.context());

        // The same command twice is the same inputs and the same answer.
        let again = fchem(&args).envelope();
        for key in ["inputs_blake3", "payload", "refusal", "run_id"] {
            let (first, second) = (envelope.get(key).unwrap(), again.get(key).unwrap());
            let fields = run_fields(verb);
            assert_eq!(
                without(fields, first),
                without(fields, second),
                "{key}: {}",
                ran.context()
            );
        }

        for path in verb.shows {
            let shown = envelope.at(&format!("payload.{path}"));
            assert!(
                shown.is_some_and(|v| *v != Value::Null),
                "{path}: {}",
                ran.context()
            );
        }
        let table = fchem(&[&args[..], &["--format", "table"]].concat());
        println!("{}", table.stdout);
        assert_eq!(table.exit, ran.exit, "{}", table.context());
        assert!(
            quotes || !table.stdout.contains("Validated"),
            "{}",
            table.context()
        );
        assert!(table.stdout.contains("not admitted"), "{}", table.context());
        let in_json = numbers(&ran.stdout, "≈.+-/_");
        let extra: Vec<_> = numbers(&table.stdout, "≈.+-/_[]")
            .into_iter()
            .filter(|n| !in_json.contains(n) && *n != ran.exit.to_string())
            .collect();
        assert!(
            extra.is_empty(),
            "only in the table: {extra:?}\n{}",
            table.context()
        );
        runs.push(ran);
    }
    assert_valid(&runs);
    let after = std::fs::read(root().join("data/chemdb/SEAL")).unwrap();
    assert_eq!(seal, after, "data/chemdb/SEAL changed");
}

/// Whether an exact `a/b` rounds to the decimal a README prints.
fn rounds_to(exact: &str, printed: &str) -> bool {
    let (n, d) = exact.split_once('/').unwrap_or((exact, "1"));
    let (Ok(n), Ok(d), Ok(shown)) = (n.parse::<f64>(), d.parse::<f64>(), printed.parse::<f64>())
    else {
        return false;
    };
    let places = printed.split_once('.').map_or(0, |(_, tail)| tail.len());
    (n / d - shown).abs() <= 0.5 / 10_f64.powi(i32::try_from(places).unwrap()) + 1e-12
}

/// Check one transcript line. Returns what differed.
fn replay(step: &Value) -> Result<Ran, String> {
    let args: Vec<&str> = step
        .get("args")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    let ran = fchem(&args);
    let Some(Value::Number(exit)) = step.get("exit") else {
        panic!("a transcript line needs an exit code");
    };
    if ran.exit.to_string() != *exit {
        return Err(format!("expected exit {exit}: {}", ran.context()));
    }
    if let Some(Value::Object(expected)) = step.get("expect") {
        let envelope = ran.envelope();
        for (path, want) in expected {
            let got = envelope.at(path);
            if got != Some(want) {
                return Err(format!("{path}: expected {want:?}, got {got:?}"));
            }
        }
    }
    // Figures the README states, which are rounded.
    if let Some(Value::Object(figures)) = step.get("rounds") {
        let envelope = ran.envelope();
        for (path, want) in figures {
            let got = envelope.at(path).and_then(Value::as_str);
            if !got.is_some_and(|exact| rounds_to(exact, want.as_str().unwrap())) {
                return Err(format!("{path}: expected {want:?}, got {got:?}"));
            }
        }
    }
    for text in step
        .get("prints")
        .and_then(Value::as_array)
        .unwrap_or_default()
    {
        let text = text.as_str().unwrap();
        if !ran.stdout.contains(text) {
            return Err(format!("did not print {text:?}: {}", ran.context()));
        }
    }
    Ok(ran)
}

#[test]
fn the_first_session_matches_its_transcript() {
    let steps: Vec<Value> = FIRST_SESSION
        .lines()
        .map(|line| Value::parse(line).unwrap())
        .collect();
    assert_eq!(steps.len(), 6);
    let mut envelopes = Vec::new();
    for step in &steps {
        let ran = replay(step).unwrap_or_else(|e| panic!("{e}"));
        if ran.stdout.starts_with('{') {
            envelopes.push(ran);
        }
    }
    assert_eq!(envelopes.len(), 5);
    assert_valid(&envelopes);

    // Planted defects: a renamed verb, a changed number and a changed README figure must each fail the replay.
    for (from, to) in [
        ("\"balance\"", "\"rebalance\""),
        ("\"5\"", "\"6\""),
        ("\"4.397\"", "\"4.398\""),
    ] {
        let step = FIRST_SESSION.lines().find(|l| l.contains(from)).unwrap();
        let planted = step.replacen(from, to, 1);
        assert!(
            replay(&Value::parse(&planted).unwrap()).is_err(),
            "{planted}"
        );
    }
}

#[test]
fn a_tampered_envelope_is_caught() {
    let honest = fchem(&["formula", "parse", "H2O"]);
    assert_eq!(overstates(&honest.envelope()), None);
    for (from, to) in [
        ("\"admitted\":false", "\"admitted\":true"),
        ("\"annex:fchem\"", "\"workspace:fchem\""),
        (
            "\"claim_class\":\"NoClaim\"",
            "\"claim_class\":\"Validated\"",
        ),
    ] {
        let planted = honest.stdout.replacen(from, to, 1);
        assert_ne!(planted, honest.stdout, "{from}");
        assert!(
            overstates(&Value::parse(planted.trim_end()).unwrap()).is_some(),
            "{to}"
        );
    }
    let admitted = honest
        .stdout
        .replacen("\"admitted\":false", "\"admitted\":true", 1);
    let (ok, said) = validator(&admitted);
    assert!(!ok && said.contains("FCHEM-CLM-RAW-COLOR"), "{said}");
    let (ok, said) = validator("");
    assert!(!ok, "no envelopes must not pass: {said}");
}

#[test]
fn refusals_say_what_is_wrong_and_exit_by_kind() {
    let mut runs = Vec::new();
    let mut expect = |args: &[&str], exit: i32, code: &str, says: &str| {
        let ran = fchem(args);
        assert_eq!(ran.exit, exit, "{}", ran.context());
        assert_eq!(ran.code(), code, "{}", ran.context());
        assert!(
            ran.stdout.contains(says),
            "wanted {says:?}\n{}",
            ran.context()
        );
        assert_eq!(overstates(&ran.envelope()), None);
        runs.push(ran);
    };
    let usage = "FCHEM-IO-SCHEMA-INVALID";
    expect(
        &["formula", "reaction", "-1", "H2", "-1", "O2", "1", "H2O"],
        2,
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "\"payload\"",
    );
    let no_water = [
        "formulate",
        "pu",
        "--polyol",
        "diol",
        "70",
        "108",
        "116",
        "--nco",
        "21.5",
        "22.1",
        "--index",
        "105",
    ];
    let ran = fchem(&no_water);
    assert_eq!(ran.exit, 2, "{}", ran.context());
    assert!(ran.stdout.contains("water"), "{}", ran.context());

    expect(&[], 1, usage, "no verb given");
    expect(&["forumla"], 1, usage, "Did you mean `fchem formula parse`");
    expect(&["formula"], 1, usage, "`fchem formula balance`");
    expect(&["formula", "blance"], 1, usage, "is not a verb");
    expect(
        &["formulate", "recipe", "no/such/file.toml"],
        1,
        usage,
        "cannot read",
    );
    expect(
        &["formulate", "recipe", "crates"],
        1,
        usage,
        "not a regular file",
    );
    expect(
        &["migrate", "film", "--ledger", "-"],
        1,
        usage,
        "does not read standard input",
    );
    expect(
        &["formula", "parse", "H2O", "--format", "xml"],
        1,
        usage,
        "not json or table",
    );
    expect(
        &["formula", "parse", "H2O", "--seed", "-1"],
        1,
        usage,
        "whole number",
    );
    expect(
        &["formula", "parse", "H2O", "--format"],
        1,
        usage,
        "needs a value",
    );
    expect(
        &["formula", "parse", "H2O", "--budget-wall-s", "4000"],
        3,
        "FCHEM-GYM-EXCEEDS-MACHINE-LAW",
        "4000 s",
    );
    expect(
        &["explain", "FCHEM-DUR-SERVICE-LIVE"],
        1,
        usage,
        "FCHEM-DUR-SERVICE-LIFE",
    );
    for later in NOT_STAGED {
        expect(&[later.name], 1, usage, later.bead);
    }
    runs.push(ran);
    assert_valid(&runs);
}

#[test]
fn every_verb_refuses_an_unknown_flag_with_its_own_code() {
    let mut runs = Vec::new();
    for verb in VERBS {
        let ran = fchem(&[verb.path, &["--no-such-flag"]].concat());
        assert!(matches!(ran.exit, 1 | 2), "{}", ran.context());
        assert_ne!(ran.code(), "FCHEM-SUB-INTERNAL", "{}", ran.context());
        runs.push(ran);
        // A word that belongs to nothing is refused too, even when the rest is a complete command.
        let ran = fchem(&[verb.path, &["stray"], verb.example].concat());
        assert!(matches!(ran.exit, 1 | 2), "{}", ran.context());
        runs.push(ran);
    }
    // The film command prints its records first and refuses last.
    let transport = VERBS
        .iter()
        .find(|v| v.path[1..] == ["film"])
        .unwrap()
        .example[3];
    let wrong_ledger = fchem(&[
        "migrate",
        "film",
        "--ledger",
        transport,
        "--transport",
        transport,
    ]);
    assert_eq!(wrong_ledger.exit, 2, "{}", wrong_ledger.context());
    assert_ne!(
        wrong_ledger.code(),
        "FCHEM-SUB-INTERNAL",
        "{}",
        wrong_ledger.context()
    );
    runs.push(wrong_ledger);
    assert_valid(&runs);
}

#[test]
fn help_and_schema_print_plainly() {
    let help = fchem(&["--help"]);
    assert_eq!(help.exit, 0);
    for verb in VERBS {
        assert!(help.stdout.contains(verb.summary), "{}", verb.summary);
    }
    let listed = fchem(&["--help-json"]);
    let record = Value::parse(listed.stdout.trim_end()).unwrap();
    assert_eq!(
        record.get("verbs").unwrap().as_array().unwrap().len(),
        VERBS.len()
    );
    assert_eq!(fchem(&["--help", "--json"]).stdout, listed.stdout);
    let schema = fchem(&["--schema"]);
    let file = root().join("docs/delivery/FW-51/fchem_envelope_v1.schema.json");
    assert_eq!(schema.stdout, std::fs::read_to_string(file).unwrap());
    assert!(
        fchem(&["meso", "--help"])
            .stdout
            .contains("fchem meso phase-stability")
    );

    let mut runs = Vec::new();
    for verb in VERBS {
        let ran = fchem(&[verb.path, &["--help"]].concat());
        assert_eq!(ran.exit, 0, "{}", ran.context());
        let usage = ran
            .envelope()
            .at("payload.usage")
            .unwrap()
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(usage, verb.usage);
        runs.push(ran);
    }
    assert_valid(&runs);
}

#[test]
fn a_receipt_is_saved_once_and_can_be_explained() {
    let dir = scratch("receipt");
    let path = dir.join("refusal.json");
    let name = path.to_str().unwrap();
    let requirement = VERBS
        .iter()
        .find(|v| v.path[0] == "durability")
        .unwrap()
        .example[0];
    let args = ["durability", "screen", requirement, "--out-receipt", name];
    let ran = fchem(&args);
    assert_eq!(ran.exit, 2, "{}", ran.context());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ran.stdout);

    // A second run must not replace it.
    let second = fchem(&args);
    assert_eq!(second.exit, 1, "{}", second.context());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ran.stdout);
    let files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(files, ["refusal.json"], "a partial file was left behind");

    // A table on the screen still saves JSON.
    let table = dir.join("table.json");
    let shown = fchem(&[
        "formula",
        "parse",
        "H2O",
        "--format",
        "table",
        "--out-receipt",
        table.to_str().unwrap(),
    ]);
    assert!(shown.stdout.starts_with("fchem formula parse"));
    assert!(
        std::fs::read_to_string(&table)
            .unwrap()
            .starts_with("{\"admitted\":false")
    );

    let explained = fchem(&["explain", name]);
    assert_eq!(explained.exit, 0, "{}", explained.context());
    assert!(explained.stdout.contains("FCHEM-DUR-SERVICE-LIFE"));
    let answered = fchem(&["explain", table.to_str().unwrap()]);
    assert!(
        answered.stdout.contains("\"refused\":false"),
        "{}",
        answered.context()
    );
    assert_valid(&[explained, answered]);
}

#[test]
fn a_file_counts_by_content_wherever_it_comes_from() {
    let text = std::fs::read(root().join(FOAM_RECIPE)).unwrap();
    let copy = scratch("content").join("copy.toml");
    std::fs::write(&copy, &text).unwrap();
    let from_file = fchem(&["formulate", "recipe", FOAM_RECIPE]);
    let from_copy = fchem(&["formulate", "recipe", copy.to_str().unwrap()]);
    let from_stdin = spawn(&["formulate", "recipe", "-"], Some(&text));
    let digest = |ran: &Ran| ran.envelope().at("inputs_blake3").cloned();
    assert_eq!(from_stdin.exit, 0, "{}", from_stdin.context());
    assert_eq!(digest(&from_file), digest(&from_copy));
    assert_eq!(digest(&from_file), digest(&from_stdin));

    let changed = [&text[..], b"\n# a comment\n"].concat();
    let from_changed = spawn(&["formulate", "recipe", "-"], Some(&changed));
    assert_ne!(digest(&from_file), digest(&from_changed));

    let not_text = spawn(&["formulate", "recipe", "-"], Some(b"\xff\xfe"));
    assert_eq!(not_text.exit, 1, "{}", not_text.context());
    let too_long = spawn(
        &["formulate", "recipe", "-"],
        Some(&vec![b'#'; (16 << 20) + 1]),
    );
    assert_eq!(too_long.exit, 1, "{}", too_long.context());
}

/// A code outside §29.6 is a proposal: the contract must list it, and its area must be one the plan allows.
#[test]
fn the_contract_lists_every_code_the_catalogue_lacks() {
    const AREAS: [&str; 11] = [
        "CLM", "ID", "DUR", "RUNG", "GYM", "PROT", "IO", "WK", "NUM", "SUB", "DATA",
    ];
    let crate_dir = root().join("annex/fchem-cli");
    let read = |path: &Path| std::fs::read_to_string(path).unwrap();
    let mut source = String::new();
    for dir in ["src", "src/compare"] {
        for entry in std::fs::read_dir(crate_dir.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "rs") {
                source += &read(&path);
            }
        }
    }
    // Codes that this crate writes itself, and codes that a verb publishes because a library it calls has them.
    let published: Vec<String> = VERBS.iter().flat_map(fchem_cli::robot::codes).collect();
    let coined: BTreeSet<&str> = source
        .split('"')
        .filter(|text| text.starts_with("FCHEM-") && !text.contains(' ') && !text.ends_with('-'))
        .chain(published.iter().map(String::as_str))
        .collect();
    let coined: BTreeSet<&str> = coined
        .into_iter()
        .filter(|code| !fchem_cli::is_catalogued(code))
        .collect();
    for code in &coined {
        assert!(AREAS.contains(&code.split('-').nth(1).unwrap()), "{code}");
    }
    let contract = read(&crate_dir.join("CONTRACT.md"));
    let listed: BTreeSet<&str> = contract
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once("` |"))
        .map(|(code, _)| code)
        .filter(|code| code.starts_with("FCHEM-"))
        .collect();
    assert_eq!(coined, listed);
}

#[test]
fn a_late_result_is_refused_and_a_crash_is_reported() {
    let done = || Ok("{}".to_owned());
    let limit = Duration::from_millis(50);
    assert!(fchem_cli::bounded(Duration::from_secs(60), "on time", done).is_ok());
    let late = fchem_cli::bounded(limit, "late", || {
        std::thread::sleep(4 * limit);
        done()
    });
    let refused = late.expect_err("a result after the limit must be refused");
    assert_eq!(
        (refused.exit, refused.code.as_str()),
        (3, "FCHEM-WK-BUDGET")
    );
    let crashed = fchem_cli::bounded(limit, "crash", || panic!("planted"));
    assert_eq!(crashed.expect_err("a crash is not a result").exit, 1);
}

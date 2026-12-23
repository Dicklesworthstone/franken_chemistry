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
use fchem_vv::harness::log::b3;
use fchem_vv::journey::receipt::{JourneyReceipt, Json};

const FIRST_SESSION: &str = include_str!("first_session.jsonl");
const FOAM_RECIPE: &str =
    "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";

#[test]
fn section_56_names_a_base_commit_only_for_a_complete_build_revision() {
    let base = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(common::log_revision(base), base);
    assert_eq!(common::log_revision(&format!("{base}-dirty")), base);
    for bad in [
        "unrecorded".to_owned(),
        String::new(),
        base[..39].to_owned(),
        base.to_uppercase(),
        format!("{base}-dirty-dirty"),
        format!("{base}0-dirty"),
        format!("{base}\n"),
    ] {
        assert_eq!(common::log_revision(&bad), "unrecorded", "{bad:?}");
    }
}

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
    elapsed_ms: u128,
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
        elapsed_ms: started.elapsed().as_millis(),
    };
    log("FW-51.09", "first-session", &ran);
    ran
}

fn fchem(args: &[&str]) -> Ran {
    spawn(args, None)
}

/// One plan §56.0 line for one process.
fn log(bead: &str, stage: &str, ran: &Ran) {
    let envelope = Value::parse(ran.stdout.trim_end()).unwrap_or(Value::Null);
    let text = |path: &str| envelope.at(path).and_then(Value::as_str);
    // A table says "Refused: CODE (exit N)".
    let in_table = || ran.stdout.split_once("\nRefused: ")?.1.split(' ').next();
    let refusal = text("refusal.code").or_else(in_table);
    common::Line {
        bead,
        stage,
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
        elapsed_ms: ran.elapsed_ms,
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
/// An `≈` value is a rounded copy of a number in the JSON, so it does not count.
fn numbers(text: &str, joiners: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || joiners.contains(c)))
        .filter(|word| {
            word.trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_digit())
        })
        .map(|word| word.trim_end_matches('.').to_owned())
        .collect()
}

/// Only host observations and digests that include them vary for the same inputs.
/// Paths start at the payload. An array visits each record without consuming a key.
fn run_fields(verb: &Verb) -> &'static [&'static str] {
    match verb.path[0] {
        "migrate" => &["ts", "elapsed_ms", "records.ts", "records.elapsed_ms"],
        "journey" => &[
            "log.ts",
            "log.elapsed_ms",
            "log.run",
            "log.inputs.stage_record",
            "log.inputs.receipt",
            "receipt.budget_used.wall_ms",
            "receipt.stages.charged_ms",
            "receipt.resources.attempts.interval",
            "receipt.resources.attempts.cpu_ticks",
            "receipt.resources.attempts.rss_peak_diag",
            "receipt.resources.charges.elapsed_wall.value",
            "receipt.resources.charges.cpu_seconds.value",
            "receipt.resources.charges.cpu_seconds.estimated",
        ],
        _ => &[],
    }
}

fn blank(value: &mut Value, path: &str) {
    match value {
        Value::Array(items) => {
            for item in items {
                blank(item, path);
            }
        }
        Value::Object(entries) => {
            let (key, rest) = path.split_once('.').unwrap_or((path, ""));
            if let Some((_, field)) = entries.iter_mut().find(|(k, _)| k.as_str() == key) {
                if !rest.is_empty() {
                    blank(field, rest);
                } else if matches!(field, Value::Number(_)) {
                    // Keep null distinct from an observed zero, including optional RSS.
                    *field = Value::Number("0".into());
                } else if !matches!(field, Value::Null) {
                    *field = Value::Text(String::new());
                }
            }
        }
        _ => {}
    }
}

fn without(fields: &[&str], value: &Value) -> Value {
    let mut answer = value.clone();
    for path in fields {
        blank(&mut answer, path);
    }
    answer
}

/// Convert the receipt alone. The CLI reader preserves number text and refuses duplicate keys.
fn receipt_json(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Number(s) => Json::Int(s.parse().expect("unsigned receipt integer")),
        Value::Text(s) => Json::Str(s.clone()),
        Value::Array(items) => Json::Arr(items.iter().map(receipt_json).collect()),
        Value::Object(entries) => Json::Obj(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), receipt_json(v)))
                .collect(),
        ),
    }
}

fn check_journey(payload: &Value) {
    let raw = receipt_json(payload.get("receipt").unwrap()).render();
    let receipt = JourneyReceipt::parse(&raw).unwrap();
    receipt.check_resources().unwrap();
    // The receipt reader reconciles the elapsed union. CPU, in contrast,
    // is additive even for attempts sharing an outward-rounded clock tick.
    let resources = payload.at("receipt.resources").unwrap();
    let attempts = resources.get("attempts").and_then(Value::as_array).unwrap();
    let count = |record: &Value, key: &str| {
        let Value::Number(value) = record.at(key).unwrap() else {
            panic!("missing integer {key}")
        };
        value.parse::<u64>().unwrap()
    };
    let mut total = 0_u64;
    let mut estimated = 0_u64;
    for attempt in attempts {
        assert_eq!(attempt.get("overrun_ticks"), Some(&Value::Null));
        let ticks = count(attempt, "cpu_ticks");
        total = total.checked_add(ticks).unwrap();
        let Value::Bool(is_estimate) = attempt.get("cpu_estimated").unwrap() else {
            panic!("missing CPU basis")
        };
        let duration = count(attempt, "interval.1")
            .checked_sub(count(attempt, "interval.0"))
            .unwrap();
        if *is_estimate {
            assert_eq!(
                ticks,
                duration.checked_mul(count(attempt, "cores")).unwrap()
            );
            estimated = estimated.checked_add(ticks).unwrap();
        }
    }
    assert_eq!(count(resources, "charges.cpu_seconds.value"), total);
    assert_eq!(count(resources, "charges.cpu_seconds.estimated"), estimated);
    assert_eq!(
        count(resources, "charges.campaign_budget.value"),
        u64::try_from(attempts.len()).unwrap()
    );
    let Value::Array(lines) = payload.get("log").unwrap() else {
        panic!("missing journey log")
    };
    let digest = b3(raw.as_bytes());
    let spec = format!("b3:{}", receipt.spec_hash);
    let stages: Vec<_> = receipt
        .stages
        .iter()
        .map(|record| (record.name.as_str(), b3(format!("{record:?}").as_bytes())))
        .collect();
    assert!(
        log_matches(lines, &spec, &stages, &digest),
        "journey log disagrees with receipt"
    );
}

// Check the location of every digest before excluding it from repeat comparison.
// Otherwise an omitted line or a digest moved to an unrelated line can go unnoticed.
fn log_matches(lines: &[Value], spec: &str, stages: &[(&str, String)], receipt: &str) -> bool {
    let [start, middle @ .., end] = lines else {
        return false;
    };
    let matches = |line: &Value,
                   name: &str,
                   spec_hash: Option<&str>,
                   record: Option<&str>,
                   final_hash: Option<&str>| {
        let input = |path: &str, expected: Option<&str>| match expected {
            Some(s) => line.at(path).and_then(Value::as_str) == Some(s),
            None => line.at(path).is_none(),
        };
        line.get("stage").and_then(Value::as_str) == Some(name)
            && input("inputs.spec_hash", spec_hash)
            && input("inputs.stage_record", record)
            && input("inputs.receipt", final_hash)
    };
    matches(start, "spec-hash", Some(spec), None, None)
        && matches(end, "receipt", Some(spec), None, Some(receipt))
        && middle.len() == 3 * stages.len()
        && middle
            .as_chunks::<3>()
            .0
            .iter()
            .zip(stages)
            .all(|(lines, (name, hash))| {
                matches(&lines[0], name, Some(spec), Some(hash), None)
                    && matches(&lines[1], &format!("reach/{name}"), None, Some(hash), None)
                    && matches(
                        &lines[2],
                        &format!("no-stub/{name}"),
                        None,
                        Some(hash),
                        None,
                    )
            })
}

#[test]
fn every_journey_log_digest_is_bound_to_its_stage() {
    let raw = [
        r#"{"stage":"spec-hash","inputs":{"spec_hash":"s"}}"#,
        r#"{"stage":"mix","inputs":{"spec_hash":"s","stage_record":"r"}}"#,
        r#"{"stage":"reach/mix","inputs":{"stage_record":"r"}}"#,
        r#"{"stage":"no-stub/mix","inputs":{"stage_record":"r"}}"#,
        r#"{"stage":"receipt","inputs":{"spec_hash":"s","receipt":"d"}}"#,
    ];
    let valid = |lines: &[Value]| log_matches(lines, "s", &[("mix", "r".to_owned())], "d");
    let mut lines = raw.map(|text| Value::parse(text).unwrap());
    assert!(valid(&lines));
    assert!(!valid(&lines[1..]));
    for (index, key) in [
        (0, "s"),
        (1, "s"),
        (1, "r"),
        (2, "r"),
        (3, "r"),
        (4, "s"),
        (4, "d"),
    ] {
        let mut changed = lines.clone();
        let bad = raw[index].replace(&format!(r#""{key}""#), r#""wrong""#);
        changed[index] = Value::parse(&bad).unwrap();
        assert!(!valid(&changed), "line {index} accepted a changed digest");
    }
    lines.swap(2, 3);
    assert!(!valid(&lines));
}

#[test]
fn only_checked_observations_vary_in_journey_repeats() {
    let verb = VERBS.iter().find(|v| v.path == ["journey", "run"]).unwrap();
    let fields = run_fields(verb);
    let original = r#"{"value":55,"wall_ms":12,"receipt":{"resources":{"charges":{"elapsed_wall":{"value":6,"cap":120}},"attempts":[{"cpu_ticks":3,"rss_peak_diag":18,"interval":[0,6],"cores":2}]}}}"#;
    let compare = |s: &str| without(fields, &Value::parse(s).unwrap());
    let first = compare(original);
    assert_eq!(
        first,
        compare(
            &original
                .replace(":6,", ":8,")
                .replace("[0,6]", "[1,9]")
                .replace(":18,", ":29,")
                .replace(":3,", ":2,")
        )
    );
    for (old, new) in [
        (":55", ":54"),
        (":12,", ":13,"),
        (":120", ":140"),
        (":18,", ":null,"),
        (":2}", ":1}"),
    ] {
        assert_ne!(first, compare(&original.replace(old, new)), "{old}");
    }
}

const FILM_HISTORY: &str =
    "annex/fchem-durability/examples/inputs/hydrolysis-film-history.transport";

/// Runs of the verb of an example that have a value for the fields that its table names and the example leaves out.
fn further(verb: &Verb) -> Vec<Ran> {
    let ask = |name: &str, text: String| {
        let file = scratch("further").join(name);
        std::fs::write(&file, text).unwrap();
        fchem(&[verb.path, &[file.to_str().unwrap()]].concat())
    };
    let example = || std::fs::read_to_string(root().join(verb.example[0])).unwrap();
    match verb.path {
        ["decide", "touch", "joint"] => {
            let whole = example();
            // Nobody measured the heat of the new lot.
            let (head, rest) = whole.split_once("[evidence.new-fusion]").unwrap();
            let (_, rest) = rest.split_once("[evidence.new-supercooling]").unwrap();
            let needs = format!("{head}[evidence.new-supercooling]{rest}");
            // Two readings of its supercooling, and the first one leaves the answer open.
            let rival = "role = \"rival\"";
            assert_eq!(whole.matches(rival).count(), 1);
            let mut two = whole.replace(rival, &format!("{rival}\nstructure = \"alcohol:12\""));
            for (name, cold) in [("colder", "3.4"), ("same", "2")] {
                two += &format!(
                    "\n[alternative.{name}]\nsource = \"test\"\nvalues = [{{ evidence = \"new-supercooling\", value = \"{cold}\", unit = \"K\" }}]\n"
                );
            }
            let runs = vec![ask("needs.toml", needs), ask("alternatives.toml", two)];
            assert_eq!(runs[0].code(), "FCHEM-RUNG-SOURCE-UNRESOLVED");
            assert_eq!([runs[0].exit, runs[1].exit], [2, 0]);
            runs
        }
        ["tack", "trace"] => {
            let bounds = "calibration_source=test\nbaseline_offset_n=0,0\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001\n";
            let ran = ask("calibrated.tack", example() + bounds);
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["migrate", "film"] => {
            let mut args = command(verb);
            *args.last_mut().unwrap() = FILM_HISTORY;
            let ran = fchem(&args);
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        _ => Vec::new(),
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
        if verb.path == ["journey", "run"] {
            for response in [&envelope, &again] {
                check_journey(response.get("payload").unwrap());
            }
        }
        for key in ["inputs_blake3", "payload", "refusal", "run_id"] {
            let (first, second) = (envelope.get(key).unwrap(), again.get(key).unwrap());
            let fields = if key == "payload" {
                run_fields(verb)
            } else {
                &[]
            };
            assert_eq!(
                without(fields, first),
                without(fields, second),
                "{key}: {}",
                ran.context()
            );
        }

        let more = further(verb);
        let answers: Vec<Value> = more.iter().map(Ran::envelope).collect();
        for path in verb.shows {
            let (path, columns) = path.split_once('[').unwrap_or((*path, ""));
            let place = format!("payload.{path}");
            let shown: Vec<&Value> = std::iter::once(&envelope)
                .chain(&answers)
                .filter_map(|answer| answer.at(&place))
                .filter(|v| **v != Value::Null)
                .collect();
            assert!(!shown.is_empty(), "{path}: {}", ran.context());
            // A misspelt column would read "not given" in every line.
            for column in columns.trim_end_matches(']').split(", ") {
                let found = |record: &Value| record.at(column).is_some_and(|v| *v != Value::Null);
                let mut records = shown.iter().filter_map(|v| v.as_array()).flatten();
                assert!(column.is_empty() || records.any(found), "{path}[{column}]");
            }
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
        // Whatever a table leaves out, it names.
        if let Some(Value::Object(fields)) = envelope.get("payload") {
            let named = table.stdout.lines().find_map(|line| {
                Some(line.split_once("has more detail, also on: ")?.1.split(", "))
            });
            let named: Vec<&str> = named.into_iter().flatten().collect();
            let starts = |line: &str, key: &str| {
                line.strip_prefix(key)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[', ' ']))
            };
            for (key, value) in fields {
                let marks = ["schema", "ok", "colour", "color", "grants", "authority"];
                assert!(
                    *value == Value::Null
                        || marks.contains(&key.as_str())
                        || table.stdout.lines().any(|line| starts(line, key))
                        || named.contains(&key.as_str()),
                    "{key} is missing: {}",
                    table.context()
                );
            }
        }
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
        // The JSON has every digit. A table is for reading.
        let digits = |word: &str| word.chars().filter(char::is_ascii_digit).count();
        let long: Vec<&str> = table
            .stdout
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|word| word.contains('.') && word.parse::<f64>().is_ok())
            .filter(|word| digits(word.trim_start_matches(['-', '0', '.'])) > 9)
            .collect();
        assert!(long.is_empty(), "{long:?}\n{}", table.context());
        runs.push(ran);
        runs.extend(more);
    }
    assert_valid(&runs);
    for ran in &runs {
        log("FW-51.08", "staged-cli", ran);
    }
    let after = std::fs::read(root().join("data/chemdb/SEAL")).unwrap();
    assert_eq!(seal, after, "data/chemdb/SEAL changed");
}

/// The lines of the table under `name`, each as its cells.
fn table_at<'a>(out: &'a str, name: &str) -> Vec<Vec<&'a str>> {
    out.lines()
        .skip_while(|line| *line != name)
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .map(|line| {
            let cells = line.split("  ").map(str::trim);
            cells.filter(|cell| !cell.is_empty()).collect()
        })
        .collect()
}

/// fc-bd-001-m1tby: the table named the film and what is above it now, and not what replaced and drained liquid took along.
#[test]
fn the_table_of_a_film_history_accounts_for_every_mole() {
    let film = VERBS
        .iter()
        .find(|v| v.path == ["migrate", "film"])
        .unwrap();
    // The seconds of each file, and the moles that it puts in: its `mobile` rows and the liquid it adds later.
    for (file, seconds, water) in [
        ("history", "12600", 3e-4),
        ("refill", "12600", 3.1e-4),
        ("phases", "300", 9e-4),
    ] {
        let transport = FILM_HISTORY.replace("film-history", &format!("film-{file}"));
        let mut args = command(film);
        *args.last_mut().unwrap() = &transport;
        let ran = fchem(&[&args[..], &["--format", "table"]].concat());
        assert_eq!(ran.exit, 0, "{}", ran.context());
        let elapsed = ["records.last.payload.elapsed_s", seconds];
        let mut lines = ran.stdout.lines().map(str::split_whitespace);
        assert!(lines.any(|words| words.eq(elapsed)), "{}", ran.context());
        assert!(!ran.stdout.contains("not given"), "{}", ran.context());

        let table = table_at(&ran.stdout, "records.last.payload.species");
        let (names, rows) = table.split_first().unwrap();
        let put_in = [
            ("acid", 1.5e-4),
            ("alcohol", 2e-4),
            ("ester", 8e-4),
            ("water", water),
        ];
        assert_eq!(rows.len(), put_in.len(), "{}", ran.context());
        for (row, (id, moles)) in rows.iter().zip(put_in) {
            assert_eq!(row[0], id);
            let amounts = names.iter().zip(row).filter(|(n, _)| n.ends_with("_mol"));
            let found: f64 = amounts
                .flat_map(|(_, cell)| cell.split(", "))
                .map(|amount| amount.trim_start_matches('≈').parse::<f64>().unwrap())
                .sum();
            // A table prints six digits.
            assert!(
                (found - moles).abs() < 2e-5 * moles,
                "{file}: {found} of {moles} mol {id}\n{}",
                ran.stdout
            );
        }
        // The acid that an earlier wipe took is not part of these amounts.
        let earlier = table_at(&ran.stdout, "records.last-1.payload.retained");
        assert_eq!(earlier[1][..2], ["acid", "wipe"], "{}", ran.context());
    }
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
    // Check the simple, unquoted guide commands against what these tests actually run.
    let guide = include_str!("../../README.md")
        .replace("\r\n", "\n")
        .replace("\\\n", " ");
    let (_, example) = guide.split_once("### First session\n\n```bash\n").unwrap();
    let (example, _) = example.split_once("\n```").unwrap();
    let commands = example.lines().collect::<Vec<_>>();
    assert_eq!(commands.len(), steps.len());
    let mut envelopes = Vec::new();
    for (step, line) in steps.iter().zip(commands) {
        let ran = replay(step).unwrap_or_else(|e| panic!("{e}"));
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some("fchem"));
        assert!(words.eq(ran.args.iter().map(String::as_str)), "{line}");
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

/// Two answers whose main point is in a field that the documented example does not have.
#[test]
fn a_weighed_batch_shows_its_gas_balance_and_its_conflict_in_a_table() {
    let step = FIRST_SESSION
        .lines()
        .find(|l| l.contains("--balance-point"))
        .unwrap();
    let step = Value::parse(step).unwrap();
    let mut args: Vec<&str> = step
        .get("args")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    args.extend(["--format", "table"]);
    let table = fchem(&args);
    assert_eq!(table.exit, 0, "{}", table.context());
    // The figures of the README: 3.387 to 4.397 g generated, at least 1.387 g retained.
    let row = |name: &str| {
        let line = table.stdout.lines().find(|l| l.contains(name));
        line.unwrap_or_else(|| panic!("no {name}: {}", table.context()))
    };
    let made = row("if_limiting_reagent_exhausted.generated_co2");
    assert!(made.contains("≈3.38") && made.contains("≈4.39"), "{made}");
    assert!(row("minimum_retained_co2_g").contains("≈1.38"));
    assert!(row("retained_fraction_if_only_co2").contains("≈0.409"));

    // One milligram of water more, and no single calibration fits all six readings, although each alone could fit.
    let weighed = VERBS
        .iter()
        .find(|v| v.path == ["formulate", "weighed"])
        .unwrap();
    let record = std::fs::read_to_string(root().join(weighed.example[1])).unwrap();
    let shifted = record.replace(r#"water = "0.06""#, r#"water = "0.061""#);
    assert_ne!(shifted, record);
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("shifted-{}.toml", std::process::id()));
    std::fs::write(&path, shifted).unwrap();
    let table = fchem(&[
        "formulate",
        "weighed",
        weighed.example[0],
        path.to_str().unwrap(),
        "--check-command",
        "--format",
        "table",
    ]);
    assert_eq!(table.exit, 0, "{}", table.context());
    for shown in [
        "incompatible",
        "command_match.conflict.kind",
        "crossing",
        "catalyst, water",
    ] {
        assert!(table.stdout.contains(shown), "{shown}: {}", table.context());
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
    let refused = (too_long.exit, too_long.code());
    assert_eq!(refused, (3, "FCHEM-WK-BUDGET".to_owned()));
}

/// The digest of the inputs, computed here from its definition: a letter, a length and the bytes for each part.
#[test]
fn the_digest_of_the_inputs_can_be_computed_from_the_files() {
    let part = |kind: u8, bytes: &[u8]| {
        let length = u64::try_from(bytes.len()).unwrap().to_le_bytes();
        [&[kind][..], &length, bytes].concat()
    };
    let read = |path: &str| std::fs::read(root().join(path)).unwrap();
    let find = |path: &[&str]| VERBS.iter().find(|v| v.path == path).unwrap();
    let (tack, joint) = (
        find(&["tack", "trace"]),
        find(&["decide", "touch", "joint"]),
    );
    for (args, parts) in [
        (command(tack), vec![part(b'f', &read(tack.example[0]))]),
        (
            [&command(joint)[..], &["--product"]].concat(),
            vec![
                part(b'f', &read(joint.example[0])),
                part(b'a', b"--product"),
            ],
        ),
    ] {
        let mut whole = part(b's', b"fchem.cli-inputs.v1");
        let verb = if args[0] == "tack" { tack } else { joint };
        for word in verb.path {
            whole.extend(part(b'v', word.as_bytes()));
        }
        whole.extend(parts.concat());
        let ran = fchem(&args);
        let envelope = ran.envelope();
        let said = envelope.at("inputs_blake3").and_then(Value::as_str);
        assert_eq!(said, Some(b3(&whole).as_str()), "{}", ran.context());
    }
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
    let none = Duration::ZERO;
    assert!(fchem_cli::bounded(Duration::from_secs(60), none, "on time", done).is_ok());
    let late = fchem_cli::bounded(limit, none, "late", || {
        std::thread::sleep(4 * limit);
        done()
    });
    let refused = late.expect_err("a result after the limit must be refused");
    assert_eq!(
        (refused.exit, refused.code.as_str()),
        (3, "FCHEM-WK-BUDGET")
    );
    // Reading the inputs took the whole limit, so the command does not start.
    let started = fchem_cli::bounded(limit, limit, "spent", || panic!("it started"));
    assert_eq!(started.expect_err("nothing is left"), refused);
    let crashed = fchem_cli::bounded(limit, none, "crash", || panic!("planted"));
    assert_eq!(crashed.expect_err("a crash is not a result").exit, 1);
}

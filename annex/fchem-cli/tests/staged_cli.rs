//! FW-51.09: run the built `fchem` binary as a new user and as an agent would.
//!
//! Every envelope printed here goes through `docs/delivery/FW-51/validate_envelope_v1.py`, so the tests need `python3`.
//! Run with `--nocapture` to see one log line per process.
#![forbid(unsafe_code)]

mod common;

use std::collections::{BTreeSet, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use fchem_cli::json::{self, Value};
use fchem_cli::verbs::{NOT_STAGED, VERBS, Verb};
use fchem_elements::Rational;
use fchem_vv::harness::log::b3;
use fchem_vv::journey::receipt::{JourneyReceipt, Json};

const FIRST_SESSION: &str = include_str!("first_session.jsonl");
const SLABSTOCK: &str = "annex/fchem-cli/examples/inputs/slabstock";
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
    // The validator stops at the first error. Drain its diagnostic even
    // when it closes stdin before the rest of a long transcript is sent.
    let mut input = child.stdin.take().unwrap();
    let (sent, out) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || input.write_all(lines.as_bytes()));
        let out = child.wait_with_output().unwrap();
        (writer.join().unwrap(), out)
    });
    let said = [out.stdout, out.stderr].concat();
    let message = String::from_utf8_lossy(&said);
    match sent {
        Ok(()) => (out.status.success(), message.into_owned()),
        Err(error) => (false, format!("{message}\nSending transcript: {error}")),
    }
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

/// fc-bd-001-fy12f. A short decimal may be the exact spelling of a JSON fraction.
/// Only whole string values qualify. A fraction mentioned in a note does not.
fn collect_fractions(value: &Value, found: &mut HashSet<Rational>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_fractions(item, found);
            }
        }
        Value::Object(fields) => {
            for (_, value) in fields {
                collect_fractions(value, found);
            }
        }
        Value::Text(text) if text.contains('/') => {
            if let Ok(q) = text.parse::<Rational>() {
                found.insert(q);
            }
        }
        _ => {}
    }
}

fn extra_numbers(table: &str, json: &str, envelope: &Value, exit: i32) -> Vec<String> {
    let mut fractions = HashSet::new();
    collect_fractions(envelope, &mut fractions);
    let mut literal = numbers(json, "≈.+-/_");
    literal.insert(exit.to_string());
    numbers(table, "≈.+-/_[]")
        .into_iter()
        .filter(|n| !literal.contains(n))
        .filter(|n| n.contains('/') || !n.parse::<Rational>().is_ok_and(|q| fractions.contains(&q)))
        .collect()
}

#[test]
fn only_exact_decimal_equivalents_of_json_fractions_are_allowed() {
    let json = r#"{"bounds":["1/100","-1/400","11/2000","4/2"],"note":"example 1/8"}"#;
    let doc = Value::parse(json).unwrap();
    let extra = |row| extra_numbers(row, json, &doc, 0);
    assert!(extra("0.01 -0.0025 0.0055 2").is_empty());
    assert_eq!(extra("0.01 0.02"), ["0.02"]);
    // The extra digit disappears if this is compared with 0.01 as an f64.
    assert_eq!(extra("0.0100000000000000001"), ["0.0100000000000000001"]);
    assert_eq!(extra("0.125"), ["0.125"]);
    assert_eq!(extra("2/200"), ["2/200"]);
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
        ["screen", "fusion" | "liquidus"] => {
            // Only the cell spectrum has volumes. Exercise the optional
            // mixture reports and the binary interaction on their own inputs.
            let run = |file: &str, options: &[&str]| {
                let path = format!("annex/fchem-cli/examples/inputs/{file}.json");
                let args = [verb.path, &[path.as_str()], &verb.example[1..], options].concat();
                let ran = fchem(&args);
                assert_eq!(ran.exit, 0, "{}", ran.context());
                ran
            };
            if verb.path == ["screen", "fusion"] {
                return vec![run("levels", &[])];
            }
            vec![
                run("level-mixture", &[]),
                run("regular-liquid", &[]),
                run(
                    "partial-melt",
                    &[
                        "--solidus",
                        "--fractions",
                        "--batch-g",
                        "100",
                        "--heat-from",
                        "210K",
                    ],
                ),
            ]
        }
        ["polymer", "solution"] => {
            // The stable example has no trial. Change only the chain distribution to
            // exercise the split witness at the same Mn, Mw and solvent conditions.
            let mut args = command(verb);
            args[verb.path.len()] = "annex/fchem-cli/examples/inputs/longer-tail.gpc";
            let split = fchem(&args);
            assert_eq!(split.exit, 0, "{}", split.context());
            assert_eq!(
                split
                    .envelope()
                    .at("payload.verdict")
                    .and_then(Value::as_str),
                Some("splits"),
                "{}",
                split.context()
            );
            let phases = fchem(&[&args[..], &["--phases"]].concat());
            assert_eq!(phases.exit, 0, "{}", phases.context());
            let table = fchem(&[&args[..], &["--phases", "--format", "table"]].concat());
            assert_eq!(table.exit, 0, "{}", table.context());
            for field in [
                "in_poor",
                "in_rich",
                "sent_to_rich",
                "rich_share",
                "energy_decrease",
            ] {
                assert!(table.stdout.contains(field), "{field}: {}", table.context());
            }
            let range = args.iter().position(|word| *word == "--chi").unwrap() + 1;
            args[range] = "2..2.25";
            args.extend(["--locate-limit", "0.001"]);
            let limit = fchem(&args);
            assert_eq!(limit.exit, 0, "{}", limit.context());
            assert_eq!(
                limit
                    .envelope()
                    .at("payload.verdict")
                    .and_then(Value::as_str),
                Some("bracketed")
            );
            let table = fchem(&[&args[..], &["--format", "table"]].concat());
            assert_eq!(table.exit, 0, "{}", table.context());
            for field in [
                "bracketed",
                "stable_through_chi",
                "splits_from_chi",
                "requested_width",
                "trial_volume",
                "spinodal_chi",
            ] {
                assert!(table.stdout.contains(field), "{field}: {}", table.context());
            }
            vec![split, limit, phases]
        }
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
        ["formulate", "recipe"] => {
            // The same recipe with the grams of a batch.
            let ran = fchem(&[verb.path, verb.example, &["--batch-g", "160.2"]].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["meso", "touch"] => {
            let scan = "--thickness-mm 20 --conductivity 0.04 --density 100 --heat-capacity 1.5 --start 25.85 --skin 27.85 --resistance 0.03 --source synthetic --instantaneous-scan docs/examples/pcm-retention.toml --cycle 50 --scan-gain 1 --scan-mass-mg 8 --seconds 60";
            let args: Vec<_> = scan.split_ascii_whitespace().collect();
            let ran = fchem(&[verb.path, &args].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            let pair = "--thickness-mm 1 --conductivity 0.04 --density 100 --heat-capacity 1.5 --start 20.85 --skin 36.85 --resistance 0.03 --source synthetic --pcm-share 0.3 --ideal-pair 0.8 --first A 150 320 200 --second B 150 295 200 --seconds 1";
            let args: Vec<_> = pair.split_ascii_whitespace().collect();
            let compared = fchem(&[verb.path, &args].concat());
            assert_eq!(compared.exit, 0, "{}", compared.context());
            vec![ran, compared]
        }
        ["durability", "retention"] => {
            let mut results = Vec::new();
            for flags in [
                &["--through-k", "301"][..],
                &["--between-k", "300", "302"],
                &["--between-k", "300", "302", "--offset-k", "-1", "1"],
            ] {
                let ran = fchem(&[verb.path, verb.example, flags].concat());
                assert_eq!(ran.exit, 0, "{}", ran.context());
                results.push(ran);
            }
            results
        }
        ["tack", "trace"] => {
            let bounds = "calibration_source=test\nbaseline_offset_n=0,0\nforce_gain=1,1\nseparation_gain=1,1\narea_support_m2=0.0001,0.0001\n";
            let ran = ask("calibrated.tack", example() + bounds);
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["meso", "foam"] => {
            // One composition out of the range of the example.
            let at = verb
                .example
                .iter()
                .position(|w| *w == "--bound-pu")
                .unwrap();
            let (head, tail) = verb.example.split_at(at);
            let ran = fchem(&[verb.path, head, &["--point", "25", "0.85"], tail].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["meso", "coupled-recharge"] => {
            // The same pad on something with a heat capacity of its own.
            let named = |word: &str| verb.example.iter().position(|w| *w == word).unwrap();
            let (stages, controls) = (named("--stage"), named("--controls"));
            let receiver = "--bath-capacity-j-k 2000 2000 illustrative x --bath-initial-temperature-k 295 295 illustrative x --bath-temperature-domain 285 299 --bath-assumption x --contact-stage hour 3600 3600 illustrative x 0.2 0.2 illustrative x --population";
            let receiver: Vec<&str> = receiver.split(' ').collect();
            let population = [&verb.example[..stages], &verb.example[controls..]].concat();
            let ran = fchem(&[verb.path, &receiver, &population].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["meso", "foam-coupled-recharge"] => {
            // The same pad on something with a heat capacity of its own, a pad that was weighed, and three of them.
            let example = verb.example;
            let named = |word: &str| example.iter().position(|w| *w == word).unwrap();
            let (night, foam) = (named("--melting-share"), named("--foam"));
            let (stages, controls) = (named("--stage"), named("--controls"));
            let receiver = "--bath-capacity-j-k 2000 2000 illustrative x --bath-initial-temperature-k 295 295 illustrative x --bath-temperature-domain 285 299 --bath-assumption x --contact-stage hour 3600 3600 illustrative x 0.2 0.2 illustrative x";
            let receiver: Vec<&str> = receiver.split(' ').collect();
            let head = [verb.path, &example[..named("--physical-point")]].concat();
            let slots = "polyol_a polyol_b water deoa surfactant catalysts mpcm pmdi";
            let pad = |source, core_share| {
                let mut words = vec!["--balance-point", "1", "0", "50", core_share, "200", "1.5"];
                words.push(source);
                words.extend(slots.split(' ').flat_map(|s| ["--feed-reading", s, "10"]));
                words
            };
            let (one, two) = (pad("one", "0.85"), pad("two", "0.9"));
            let counted = [
                &["--empirical", "x", "--count", "1"][..],
                &one,
                &["--count", "2"],
                &two,
            ];
            let recipe = example[named("--recipe") + 1];
            let files = [
                "--weighed-article",
                recipe,
                "docs/examples/recipe_coupled_weighing.toml",
            ];
            let night = &example[night..foam];
            let on_a_receiver = [&example[..stages], &receiver, &example[controls..]].concat();
            [
                [verb.path, &on_a_receiver].concat(),
                [&head[..], &one, night, &files].concat(),
                [&head[..], &counted.concat(), night, &files].concat(),
            ]
            .map(|args| {
                let ran = fchem(&args);
                assert_eq!(ran.exit, 0, "{}", ran.context());
                ran
            })
            .into()
        }
        ["tack", "panel"] => {
            let ran = fchem(&[verb.path, verb.example, &["--shared-force-gain"]].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["polymer", "mwd"] => {
            // Reinterpret the two equal amounts as weights to exercise the optional comparison.
            let other = scratch("further").join("by-weight.gpc");
            let weights = example().replacen("number\n", "weight\n", 1);
            std::fs::write(&other, weights).unwrap();
            let against = ["--against", other.to_str().unwrap()];
            let ran = fchem(&[verb.path, verb.example, &against].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["network", "formed"] => {
            // The same recipe without a user limit must retain the gel and sol ranges.
            let mut args = command(verb);
            let sol = args.iter().position(|word| *word == "--sol-max").unwrap();
            args.truncate(sol);
            let bounds = fchem(&args);
            assert_eq!(bounds.exit, 0, "{}", bounds.context());
            let payload = bounds.envelope();
            assert_eq!(
                payload.at("payload.verdict").and_then(Value::as_str),
                Some("bounds_only")
            );
            assert_eq!(payload.at("payload.sol_max"), Some(&Value::Null));
            vec![bounds]
        }
        ["network", "gel-range"] => {
            // Family b may be only single-ended: then some of the mixtures never gel.
            let whole = std::fs::read_to_string(root().join(verb.example[1])).unwrap();
            let file = scratch("further").join("capped.input");
            std::fs::write(&file, whole + "population | b | cap | 1000 | 1 | made up\n").unwrap();
            let ran = fchem(&[verb.path, &["--input", file.to_str().unwrap()]].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["migrate", "ledger"] => vec![ledger_with_questions("json")],
        ["migrate", "recipe"] => {
            // The same coating with a tenth of its bonds broken.
            let broken =
                "--scission 0.1 0.1 illustrative x --scission-model uniform-independent-ab";
            let broken: Vec<&str> = broken.split(' ').collect();
            // And with a solvent that has evaporated.
            let named = |word: &str| verb.example.iter().position(|w| *w == word).unwrap();
            let recipe = root().join(verb.example[named("--recipe") + 1]);
            let recipe = std::fs::read_to_string(recipe).unwrap();
            let water = "  { name = \"water\"";
            assert_eq!(recipe.matches(water).count(), 1);
            let thinner = "  { name = \"thinner\", role = \"solvent\", smiles = \"CCCCOC(C)=O\", amount = \"50\" },\n";
            let file = scratch("further").join("thinned.toml");
            std::fs::write(&file, recipe.replace(water, &format!("{thinner}{water}"))).unwrap();
            let mut dried = verb.example.to_vec();
            dried[named("--film-basis") + 1] = "dried-batch";
            dried[named("--recipe") + 1] = file.to_str().unwrap();
            let gone = ["--evaporated", "thinner", "x"];
            let dried = [verb.path, &gone, &dried, &["--exclude", "thinner", "x"]].concat();
            [[verb.path, &broken, verb.example].concat(), dried]
                .map(|args| {
                    let ran = fchem(&args);
                    assert_eq!(ran.exit, 0, "{}", ran.context());
                    ran
                })
                .into()
        }
        ["migrate", "recipe-history"] => {
            // The film under its foil only.
            let end = verb.example.iter().position(|w| *w == "--history").unwrap();
            let ran = fchem(&[verb.path, &verb.example[..end]].concat());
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
        ["meso", "foam-thermal"] => {
            // A contact time of zero is refused for the ideal contact alone. Only then are its code and reason shown.
            let ran = fchem(&[verb.path, &["--illustrative", "--time", "0"]].concat());
            assert_eq!(ran.exit, 0, "{}", ran.context());
            vec![ran]
        }
        ["formulate", "limits"] => {
            let lowest = fchem(&[verb.path, verb.example, &["--lowest", "cost_per_g"]].concat());
            assert_eq!(lowest.exit, 0, "{}", lowest.context());
            let tight = example().replace("max = \"5.5\"", "max = \"4\"");
            assert_ne!(tight, example());
            let infeasible = ask("limits-infeasible.toml", tight);
            assert_eq!(infeasible.exit, 0, "{}", infeasible.context());
            vec![lowest, infeasible]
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
            let (root, section) = match path.split_once(".*.") {
                Some((list, nested)) => (list, Some(nested)),
                None => (path, None),
            };
            let place = format!("payload.{root}");
            let shown: Vec<&Value> = std::iter::once(&envelope)
                .chain(&answers)
                .filter_map(|answer| answer.at(&place))
                .filter(|v| **v != Value::Null)
                .collect();
            assert!(!shown.is_empty(), "{path}: {}", ran.context());
            // A misspelt column would read "not given" in every line.
            let columns = columns.trim_end_matches(']');
            let first = columns.split(", ").next().unwrap();
            for column in columns.split(", ") {
                let found = |record: &Value| record.at(column).is_some_and(|v| *v != Value::Null);
                // In a repeated section, only payloads with the first requested field
                // produce a row. Every selected name needs a real example there.
                let mut records = shown
                    .iter()
                    .filter_map(|v| v.as_array())
                    .flatten()
                    .filter_map(|record| match section {
                        Some(nested) => record.at(nested).filter(|v| v.at(first).is_some()),
                        None => Some(record),
                    });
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
        let extra = extra_numbers(&table.stdout, &ran.stdout, &envelope, ran.exit);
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

#[test]
fn migrate_film_uncertainty_label_matches_initial_and_continuation_2n_coverage() {
    let film = VERBS
        .iter()
        .find(|v| v.path == ["migrate", "film"])
        .unwrap();
    let expected_clause = "a 2N Richardson spatial grid-error estimate and fixed-domain kinematic floor on the initial segment record only (continuing history advances are not 2N-checked)";

    // 1. Single initial exposure: 2N Richardson runs and emits per-species estimates.
    let first_args = command(film);
    let first_json = fchem(&first_args);
    assert_eq!(first_json.exit, 0, "{}", first_json.context());
    let first_env = first_json.envelope();
    let first_unc = first_env
        .at("five_explicits.uncertainty")
        .and_then(Value::as_str)
        .unwrap();
    assert!(first_unc.contains(expected_clause), "{first_unc}");
    assert_eq!(
        first_env
            .at("payload.records.last.schema")
            .and_then(Value::as_str),
        Some("fchem.migrant-film.v1")
    );
    assert!(
        first_env
            .at("payload.records.last.payload.fixed_domain.relative_error_floor")
            .is_some()
    );
    assert_eq!(
        first_env.at("payload.records.last.payload.grid_resolved"),
        Some(&Value::Bool(true))
    );
    let first_species = first_env
        .at("payload.records.last.payload.species")
        .and_then(Value::as_array)
        .unwrap();
    assert!(!first_species.is_empty());
    for row in first_species {
        assert_eq!(
            row.at("grid_error_estimate.method").and_then(Value::as_str),
            Some("richardson-2n")
        );
    }
    let first_table = fchem(&[&first_args[..], &["--format", "table"]].concat());
    assert_eq!(first_table.exit, 0, "{}", first_table.context());
    assert!(
        first_table.stdout.contains(expected_clause),
        "{}",
        first_table.stdout
    );
    assert!(
        first_table
            .stdout
            .contains("grid_error_estimate.top_error_mol"),
        "{}",
        first_table.stdout
    );

    // 2. Continuing history: initial segment (last-1) has 2N; continuing advances (last) do not.
    let mut hist_args = command(film);
    *hist_args.last_mut().unwrap() = FILM_HISTORY;
    let hist_json = fchem(&hist_args);
    assert_eq!(hist_json.exit, 0, "{}", hist_json.context());
    let hist_env = hist_json.envelope();
    let hist_unc = hist_env
        .at("five_explicits.uncertainty")
        .and_then(Value::as_str)
        .unwrap();
    assert!(hist_unc.contains(expected_clause), "{hist_unc}");
    assert_eq!(
        hist_env
            .at("payload.records.last-1.schema")
            .and_then(Value::as_str),
        Some("fchem.migrant-film.v1")
    );
    assert_eq!(
        hist_env
            .at("payload.records.last.schema")
            .and_then(Value::as_str),
        Some("fchem.migrant-film-history.v1")
    );
    assert!(
        hist_env
            .at("payload.records.last-1.payload.fixed_domain.relative_error_floor")
            .is_some()
    );
    assert_eq!(
        hist_env.at("payload.records.last.payload.fixed_domain"),
        None
    );
    assert_eq!(
        hist_env.at("payload.records.last.payload.grid_resolved"),
        Some(&Value::Bool(false))
    );
    let hist_species = hist_env
        .at("payload.records.last.payload.species")
        .and_then(Value::as_array)
        .unwrap();
    assert!(!hist_species.is_empty());
    for row in hist_species {
        assert_eq!(row.get("grid_error_estimate"), None);
    }
    let hist_table = fchem(&[&hist_args[..], &["--format", "table"]].concat());
    assert_eq!(hist_table.exit, 0, "{}", hist_table.context());
    assert!(
        hist_table.stdout.contains(expected_clause),
        "{}",
        hist_table.stdout
    );
    assert!(
        hist_table
            .stdout
            .contains("records.last.payload.grid_resolved"),
        "{}",
        hist_table.stdout
    );
    assert!(
        hist_table
            .stdout
            .contains("2 history advances had no 2N Richardson"),
        "{}",
        hist_table.stdout
    );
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
fn ledger_with_questions(format: &str) -> Ran {
    let ledger = include_str!("../../fchem-durability/examples/inputs/network-plateau.ledger");
    let mut input = String::new();
    for line in ledger.lines() {
        if let Some(question) = line.strip_prefix("plateau | ") {
            let (id, _) = question.split_once(" | ").unwrap();
            input.push_str(&format!(
                "extent-limit | stock-{id} | declared-urethane-cleavage\n"
            ));
        }
        input.push_str(line);
        input.push('\n');
    }
    let ran = spawn(
        &["migrate", "ledger", "--input", "-", "--format", format],
        Some(input.as_bytes()),
    );
    assert_eq!(ran.exit, 0, "{}", ran.context());
    ran
}

/// fc-bd-001-9pcfe. Queries are interleaved with physical steps. They never advance the ledger.
#[test]
fn ledger_queries_stay_with_their_answers_and_both_limiting_reactants() {
    let json = ledger_with_questions("json");
    let table = ledger_with_questions("table");
    let sections: Vec<_> = table.stdout.split("\nrecords[").skip(1).collect();
    assert_eq!(sections.len(), 6, "{}", table.context());
    for (step, id, card, limit, affine, phantom) in [
        (
            0,
            "before-cleavage",
            "original",
            "3",
            "≈7483016",
            "≈2494339",
        ),
        (
            1,
            "after-quarter-cleavage",
            "quarter-cleaved",
            "2.25",
            "≈2217190",
            "≈739063",
        ),
        (2, "at-reverse-gel", "reverse-gel", "1.5", "0", "0"),
    ] {
        let extent = sections[2 * step];
        let plateau = sections[2 * step + 1];
        let check = |section: &str, key: &str, expected: &str| {
            let row = section.lines().find_map(|s| s.strip_prefix(key));
            assert_eq!(row.map(str::trim), Some(expected), "{key} in {section}");
        };
        for part in [extent, plateau] {
            check(part, "after_steps", &step.to_string());
            check(part, "applied", "no");
        }
        check(extent, "query", &format!("stock-{id}"));
        check(extent, "mechanism", "declared-urethane-cleavage");
        check(extent, "maximum_mol", limit);
        for pair in ["intact-urethane network:film", "water bulk"] {
            assert!(
                extent
                    .lines()
                    .any(|line| line.split_whitespace().eq(pair.split_whitespace())),
                "{extent}"
            );
        }
        check(plateau, "query", id);
        check(plateau, "card", card);
        check(plateau, "report.permanent_shear_pa.affine", affine);
        check(plateau, "report.permanent_shear_pa.phantom", phantom);
        assert!(plateau.contains("spread is not a physical uncertainty bound"));
    }
    assert!(table.stdout.contains("records.last.payload.balances"));
    let extra = extra_numbers(&table.stdout, &json.stdout, &json.envelope(), json.exit);
    assert!(extra.is_empty(), "{extra:?} in {}", table.context());
    assert_valid(&[json]);
}

#[test]
fn ledger_terminating_fractions_print_exactly() {
    let table = fchem(&[
        "migrate",
        "ledger",
        "--input",
        "annex/fchem-durability/examples/inputs/hydrolysis.ledger",
        "--format",
        "table",
    ]);
    assert_eq!(table.exit, 0, "{}", table.context());
    for amount in ["0.0008 mol", "0.0003 mol", "0.00015 mol", "-0.00005 mol"] {
        assert!(
            table.stdout.contains(amount),
            "missing {amount}: {}",
            table.context()
        );
    }
    assert!(!table.stdout.contains('≈'), "{}", table.context());
    assert!(!table.stdout.contains("after_steps"), "{}", table.context());
}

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

/// fc-bd-001-i6tkw: the libraries word a refusal for programmers. Somebody with a recipe file needs the name of the option.
/// Following the advice must lead past each refusal.
#[test]
fn refusals_about_a_recipe_name_the_option_that_helps() {
    let example = |path: [&str; 2]| VERBS.iter().find(|v| v.path == path).unwrap().example;
    let refused = |args: &[&str]| {
        let ran = fchem(args);
        assert_eq!(ran.exit, 2, "{}", ran.context());
        let envelope = ran.envelope();
        let said = |path: &str| {
            envelope
                .at(path)
                .and_then(Value::as_str)
                .unwrap()
                .to_owned()
        };
        let (code, what) = (said("refusal.code"), said("refusal.what"));
        assert!(!what.contains(&code), "the code twice: {what}");
        (code, what, said("refusal.fix"))
    };
    let mut args = [&["migrate", "recipe"][..], example(["migrate", "recipe"])].concat();
    let place = |args: &[&str], option: &str| args.iter().position(|arg| *arg == option).unwrap();

    // Water that came in with an ingredient, as a range.
    let mut wet = args.clone();
    let at = place(&wet, "--residual-water-g");
    wet.splice(at + 1..at + 3, ["0.01", "0.02"]);
    for (names, option) in [
        (
            "`--residual-water SLOT GRAMS`, before `--bound-pu`",
            &["--residual-water", "polyol", "0.015"][..],
        ),
        (
            "`--water-network bifunctional-linker`, before `--bound-pu`",
            &["--water-network", "bifunctional-linker"][..],
        ),
    ] {
        let (_, what, fix) = refused(&wet);
        assert!(fix.contains(names), "{fix}");
        let at = place(&wet, "--bound-pu");
        wet.splice(at..at, option.iter().copied());
        let (_, then, _) = refused(&wet);
        assert_ne!(then, what);
    }

    // A recipe in grams has its own batch size, and two ingredients that take no part.
    const GRAMS: &str = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let at = place(&args, "--recipe");
    args[at + 1] = GRAMS;
    let (_, what, fix) = refused(&args);
    assert!(what.starts_with("the mass_g recipe commands"), "{what}");
    assert!(fix.contains("or leave out `--batch-g`"), "{fix}");
    let at = place(&args, "--batch-g");
    args.drain(at..at + 2);
    let (_, what, fix) = refused(&args);
    assert!(what.contains("\"catalyst\" has no PU accounting"), "{what}");
    assert!(
        fix.contains("`--exclude SLOT REASON`, after `--bound-pu`"),
        "{fix}"
    );
    for slot in ["catalyst", "solvent"] {
        args.extend(["--exclude", slot, "takes no part"]);
    }
    let (_, then, _) = refused(&args);
    assert!(!then.contains("no PU accounting"), "{then}");

    // More digits than the exact calculation can hold.
    let recipe = std::fs::read_to_string(root().join(GRAMS)).unwrap();
    let long = recipe
        .replace("\"70\"", "\"70.123456789012345678901234567\"")
        .replace("\"10\"", "\"9.876543210987654321098765432\"");
    assert_ne!(long, recipe);
    let path = scratch("long-recipe").join("recipe.toml");
    std::fs::write(&path, long).unwrap();
    let (code, _, fix) = refused(&["formulate", "recipe", path.to_str().unwrap()]);
    assert_eq!(code, "FCHEM-NUM-OVERFLOW");
    assert!(
        fix.starts_with("Give the numbers fewer digits.") && fix.contains("`from_index`"),
        "{fix}"
    );
    assert_eq!(fchem(&["formulate", "recipe", GRAMS]).exit, 0);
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
    let long = admitted + &honest.stdout.repeat(512);
    let (ok, said) = validator(&long);
    assert!(!ok && said.contains("FAIL line 1:"), "{said}");
    assert!(said.contains("FCHEM-CLM-RAW-COLOR"), "{said}");
    let (ok, said) = validator("");
    assert!(!ok, "no envelopes must not pass: {said}");
}

/// The table of both commands shows the density of the film, so that a wrong area or thickness is noticed.
#[test]
fn the_table_shows_the_density_of_the_film() {
    for path in [&["migrate", "recipe"], &["migrate", "recipe-history"]] {
        let verb = VERBS.iter().find(|verb| verb.path == path).unwrap();
        let args = [verb.path, verb.example].concat();
        let shown = |args: &[&str]| {
            let table = fchem(&[args, &["--format", "table"]].concat());
            assert_eq!(table.exit, 0, "{}", table.context());
            let line = table
                .stdout
                .lines()
                .find(|line| line.contains("film_density"));
            let line = line.unwrap_or_else(|| panic!("{}", table.context()));
            line.split_whitespace()
                .skip(1)
                .collect::<Vec<_>>()
                .join(" ")
        };
        // 300 g on 5.5 m², 50 µm thick. Then half as thick.
        assert_eq!(shown(&args), "≈1090.91 kg/m^3");
        let place = 1 + args
            .iter()
            .position(|word| *word == "--thickness-m")
            .unwrap();
        let mut thinner = args.clone();
        assert_eq!(thinner[place], "0.00005");
        thinner[place] = "0.000025";
        assert_eq!(shown(&thinner), "≈2181.82 kg/m^3");
    }
}

/// `--functionality` for an ingredient that takes none. Each refusal names it and says why, and its advice helps.
#[test]
fn a_functionality_that_is_left_over_is_named() {
    let recipe = std::fs::read_to_string(
        root().join("annex/fchem-cli/examples/inputs/slabstock/recipe.toml"),
    )
    .unwrap();
    let water = "  { name = \"water\"";
    assert_eq!(recipe.matches(water).count(), 1);
    let oil = "  { name = \"oil\", role = \"plasticizer\", smiles = \"CCCCOC(=O)CCCCC(=O)OCCCC\", amount = \"1\" },\n";
    let recipe = recipe.replace(water, &format!("{oil}{water}"));
    let ask = |more: &[&str]| {
        let mut args = vec![
            "network",
            "--conversion",
            "0.8",
            "0.95",
            "illustrative",
            "x",
        ];
        for (name, groups) in [("polyol", "3"), ("diethanolamine", "3"), ("tdi", "2")] {
            args.extend(["--functionality", name, groups, "x"]);
        }
        for name in more {
            args.extend(["--functionality", *name, "2", "x"]);
        }
        args.extend([
            "--select-nominals",
            "--water-network",
            "bifunctional-linker",
        ]);
        args.extend([
            "--bound-pu",
            "--recipe",
            "-",
            "--exclude",
            "oil",
            "no groups",
        ]);
        args.extend(["--residual-water-g", "0", "0", "illustrative", "x"]);
        spawn(&args, Some(recipe.as_bytes()))
    };
    let reasons = [
        (
            "water",
            "\"water\" is water, whose groups the network model of water already counts",
        ),
        ("oil", "\"oil\" is excluded from the reaction"),
        ("poliol", "the recipe has no ingredient \"poliol\""),
    ];
    let mut runs = Vec::new();
    for (name, reason) in reasons {
        let wrong = ask(&[name]);
        assert_eq!(wrong.exit, 2, "{}", wrong.context());
        let refusal = wrong.envelope();
        let text = |path: &str| refusal.at(path).and_then(Value::as_str).unwrap();
        assert_eq!(
            text("refusal.what"),
            format!("a functionality is given for an ingredient that takes none: {reason}")
        );
        assert_eq!(
            text("refusal.fix"),
            format!(
                "Leave it out for \"{name}\". In this batch it belongs to \"diethanolamine\", \"polyol\", \"tdi\"."
            )
        );
        log("fc-bd-001-492x8", name, &wrong);
        runs.push(wrong);
    }
    // With the advice taken, the refusal is gone.
    let right = ask(&[]);
    assert_eq!(right.exit, 0, "{}", right.context());
    runs.push(right);

    // The recipe of this example has the amount 0 of water, and nobody chose a model of water.
    let coating = VERBS.iter().find(|verb| verb.path == ["migrate", "recipe"]);
    let coating = coating.unwrap();
    let ask = |name, groups| {
        let more = ["--functionality", name, groups, "x"];
        fchem(&[coating.path, &more, coating.example].concat())
    };
    let dry = ask("water", "2");
    assert_eq!(dry.exit, 2, "{}", dry.context());
    let what = dry.envelope();
    let what = what.at("refusal.what").and_then(Value::as_str).unwrap();
    assert_eq!(
        what,
        "a functionality is given for an ingredient that takes none: \"water\" is water, and this batch has none"
    );
    runs.push(dry);

    // A misspelt name instead of the right one.
    let at = 1 + coating
        .example
        .iter()
        .position(|word| *word == "polyol")
        .unwrap();
    assert_eq!(
        coating.example[at - 2..=at],
        ["--functionality", "polyol", "3"]
    );
    let mut slip = coating.example.to_vec();
    slip[at - 1] = "poliol";
    let slip = fchem(&[coating.path, &slip].concat());
    assert_eq!(slip.exit, 2, "{}", slip.context());
    let what = slip.envelope();
    let what = what.at("refusal.what").and_then(Value::as_str).unwrap();
    assert_eq!(
        what,
        "reactive slot \"polyol\" has no functionality distribution, and one is given for \"poliol\", which the recipe does not have"
    );
    runs.push(slip);
    assert_valid(&runs);
}

/// fc-bd-001-l1neh: what somebody types who sees fchem for the first time.
#[test]
fn a_first_guess_leads_somewhere() {
    let ok = |args: &[&str]| {
        let ran = fchem(args);
        assert_eq!(ran.exit, 0, "{}", ran.context());
        ran
    };
    // Which program is this? The answer agrees with what a result says about its own program.
    let result = ok(&["formula", "parse", "H2O"]);
    let envelope = result.envelope();
    let said = |path: &str| envelope.at(path).and_then(Value::as_str).unwrap();
    let (commit, compiler) = (said("git_rev"), said("replay_handle.toolchain"));
    let expected = format!(
        "fchem {} (staged build)\ncommit {commit}\ncompiler {compiler}\n",
        env!("CARGO_PKG_VERSION")
    );
    for word in ["--version", "-V", "version"] {
        assert_eq!(ok(&[word]).stdout, expected);
        assert_eq!(ok(&["help", word]).stdout, expected);
        let line = ok(&[word, "--format", "json"]).stdout;
        let object = Value::parse(line.trim_end()).unwrap();
        let field = |key: &str| object.get(key).and_then(Value::as_str);
        assert_eq!(field("schema"), Some("fchem.cli-version.v1"));
        assert_eq!(field("version"), Some(env!("CARGO_PKG_VERSION")));
        assert_eq!(field("git_rev"), Some(commit));
        assert_eq!(field("toolchain"), Some(compiler));
    }
    // `help` in front asks for the same as `--help` at the end.
    let general = ok(&["--help"]).stdout;
    assert!(general.contains("\n  --version "), "{general}");
    assert_eq!(ok(&["help", "--help"]).stdout, general);
    let robot = ok(&["help", "robot-docs"]).stdout;
    assert!(robot.starts_with("fchem robot-docs [VERB]\n"), "{robot}");
    let mut runs = vec![result];
    for verb in VERBS {
        let before = ok(&[&["help"], verb.path].concat());
        let option = ok(&[&["--help"], verb.path].concat()).envelope();
        assert_eq!(option.at("payload"), before.envelope().at("payload"));
        let after = ok(&[verb.path, &["--help"]].concat());
        let (one, two) = (before.envelope(), after.envelope());
        assert_eq!(one.at("payload"), two.at("payload"), "{:?}", verb.path);
        assert!(one.at("payload.usage").is_some(), "{:?}", verb.path);
        runs.push(before);
        let group = verb.path[0];
        if verb.path.len() > 1 && group != "network" {
            assert_eq!(ok(&["help", group]).stdout, ok(&[group, "--help"]).stdout);
        }
    }
    assert_valid(&runs);
    // The commands with the word in their name, and no others. Then slips of the keyboard and words of the summaries.
    let mut refused = Vec::new();
    for (typed, meant) in [
        ("gel", &["compare gel", "network gel-range"][..]),
        (
            "recipe",
            &[
                "formulate recipe",
                "meso melt-recipes",
                "migrate recipe",
                "migrate recipe-history",
            ],
        ),
        (
            "foam",
            &[
                "meso foam",
                "meso foam-thermal",
                "meso foam-coupled-recharge",
                "meso foam-recharge",
            ],
        ),
        ("weigh", &["formulate weighed"]),
        ("foma", &["meso foam"]),
        (
            "sreen",
            &[
                "durability screen",
                "screen fusion",
                "screen liquidus",
                "screen melting",
                "screen virial",
            ],
        ),
        // From the summaries.
        ("isocyanate", &["formulate pu"]),
        ("Probe", &["tack trace"]),
        ("gle", &[]),
        ("density", &[]),
    ] {
        let ran = fchem(&[typed]);
        assert_eq!(ran.exit, 1, "{}", ran.context());
        let envelope = ran.envelope();
        let fix = envelope.at("refusal.fix").and_then(Value::as_str).unwrap();
        let offered: BTreeSet<&str> = fix
            .split('`')
            .filter_map(|part| part.strip_prefix("fchem "))
            .collect();
        if typed == "foma" {
            assert!(offered.contains(meant[0]), "{typed}: {fix}");
        } else {
            assert_eq!(offered, meant.iter().copied().collect(), "{typed}: {fix}");
        }
        assert_eq!(
            meant.is_empty(),
            fix == "Run fchem --help for the verbs.",
            "{fix}"
        );
        log("fc-bd-001-l1neh", typed, &ran);
        refused.push(ran);
    }
    assert_valid(&refused);
    let table = fchem(&["gel", "--format", "table"]);
    assert!(
        table.stdout.starts_with("fchem\nRefused | "),
        "{}",
        table.context()
    );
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
    // fc-bd-001-ftm27: NCO:OH 1.05 typed as the index used to dose a hundredth of the isocyanate, with exit 0.
    expect(
        &[
            "formulate",
            "pu",
            "--polyol",
            "diol",
            "70",
            "108",
            "116",
            "--polyol",
            "triol",
            "10",
            "320",
            "340",
            "--water",
            "0.06",
            "--nco",
            "21.5",
            "22.1",
            "--index",
            "1.05",
        ],
        2,
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "NCO:OH 1.05 is index 105",
    );
    // fc-bd-001-caadp: an NCO mass fraction typed as mass percent used to dose a hundred times the isocyanate.
    expect(
        &[
            "formulate",
            "pu",
            "--polyol",
            "diol",
            "70",
            "108",
            "116",
            "--polyol",
            "triol",
            "10",
            "320",
            "340",
            "--water",
            "0.06",
            "--nco",
            "0.215",
            "0.221",
            "--index",
            "105",
        ],
        2,
        "FCHEM-ID-COMPOSITION-UNCLOSED",
        "0.218 is 21.8",
    );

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
        &["compare", "index", "-", "-"],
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

/// Nobody can guess the identity of a recipe or its exact total, so the answer to a record without them gives both.
#[test]
fn a_record_of_ones_own_batch_is_told_what_it_needs() {
    let folder = "annex/fchem-cli/examples/inputs/slabstock";
    let (recipe, path) = (
        format!("{folder}/recipe.toml"),
        format!("{folder}/weighed.toml"),
    );
    let record = std::fs::read_to_string(root().join(&path)).unwrap();
    let ran = fchem(&["formulate", "weighed", &recipe, &path, "--check-command"]);
    assert_eq!(ran.exit, 0, "{}", ran.context());
    // The index at every corner of the readings, the balance and the two datasheets.
    let index = (0..32).map(|corner: u32| {
        let pick = |bit: u32, lo: f64, hi: f64| if corner >> bit & 1 == 0 { lo } else { hi };
        let grams = |shown: f64| shown * pick(0, 0.999, 1.001) + pick(1, -0.02, 0.02);
        // More polyol with a higher OH number and less TDI with less NCO go together, and the other way round.
        let polyol = grams(pick(2, 99.95, 100.05)) * pick(2, 54.5, 57.5) / 56_106.0;
        let active = polyol + grams(0.51) / 35.045 + grams(3.52) * 2.0 / 18.015;
        let nco = grams(pick(3, 45.5, 45.6)) * pick(3, 0.482, 0.484) / 42.017;
        100.0 * nco / active
    });
    let (lo, hi) = index.fold((f64::MAX, f64::MIN), |(lo, hi), i| (lo.min(i), hi.max(i)));
    let envelope = ran.envelope();
    let end = |name: &str| {
        let exact = envelope.at(&format!("payload.pu.achieved_index.{name}"));
        let (n, d) = exact
            .and_then(Value::as_str)
            .unwrap()
            .split_once('/')
            .unwrap();
        n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap()
    };
    assert!((end("lo") - lo).abs() < 0.01, "{} and {lo}", end("lo"));
    assert!((end("hi") - hi).abs() < 0.01, "{} and {hi}", end("hi"));
    assert_eq!(
        envelope
            .at("payload.command_match.status")
            .and_then(Value::as_str),
        Some("incompatible")
    );
    let ran_index = envelope.at("payload.pu.achieved_index.lo").cloned();
    let guide = include_str!("../../README.md");
    let section = guide.split("### Check what you weighed").nth(1).unwrap();
    let section = section.split("\n### ").next().unwrap();
    let printed = format!(
        "between {:.1} and {:.1}",
        (lo * 10.0).floor() / 10.0,
        (hi * 10.0).ceil() / 10.0
    );
    assert!(
        section.contains(&path) && section.contains(&printed),
        "{printed}"
    );

    let mut runs = vec![ran];
    let line = |name: &str| record.lines().find(|l| l.starts_with(name)).unwrap();
    let (id, total) = (line("formulation_id"), line("programmed_total_g"));
    let mut fix = |old: &str, new: &str| {
        assert_eq!(record.matches(old).count(), 1, "{old}");
        let text = record.replace(old, new);
        let ran = spawn(
            &["formulate", "weighed", &recipe, "-"],
            Some(text.as_bytes()),
        );
        assert_eq!(ran.exit, 2, "{}", ran.context());
        let fix = ran
            .envelope()
            .at("refusal.fix")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned();
        runs.push(ran);
        fix
    };
    let both = fix(&format!("{id}\n{total}\n"), "");
    assert!(
        both.contains(&format!(
            "needs {id} and {total}, above its first [table]. If the recipe was changed"
        )),
        "{both}"
    );
    // The grams added up by hand.
    let hand = fix(total, "programmed_total_g = \"149.91\"");
    assert!(
        hand.contains(&format!("needs {total}, above")) && !hand.contains(id),
        "{hand}"
    );
    let other = fix(id, "formulation_id = \"batch 1\"");
    assert!(
        other.contains(&format!("needs {id}, above")) && !other.contains(total),
        "{other}"
    );
    // An identity that lost its last digit is no identity.
    let cut = fix(id, &format!("{}\"", &id[..id.len() - 2]));
    assert!(cut.contains(&format!("needs {id}, above")), "{cut}");
    let slip = fix("tdi = [", "tdl = [");
    assert!(
        slip.contains("No reading for [\"tdi\"]") && slip.contains("no ingredient [\"tdl\"]"),
        "{slip}"
    );
    // The recipe file was changed after the batch was weighed. The answer does not offer the identity of the new version.
    let ours = std::fs::read_to_string(root().join(&recipe)).unwrap();
    let edit = |old: &str, new: &str| {
        assert_eq!(ours.matches(old).count(), 1, "{old}");
        spawn(
            &["formulate", "weighed", "-", &path],
            Some(ours.replace(old, new).as_bytes()),
        )
    };
    let more_water = edit("\"0.5\"", "\"0.6\"");
    let refusal = more_water.envelope();
    let told = refusal.at("refusal.fix").and_then(Value::as_str).unwrap();
    assert_eq!(more_water.exit, 2, "{}", more_water.context());
    assert!(
        told.starts_with("The record belongs to another recipe") && !told.contains(" needs "),
        "{told}"
    );
    assert_eq!(told.matches("fchem:formulation:").count(), 2, "{told}");
    assert!(!told.contains("programmed_total_g"), "{told}");
    // The identity does not cover the ranges of the datasheets, and the README says so.
    let wider = edit("[48.2, 48.4]", "[47, 49]");
    assert_eq!(wider.exit, 0, "{}", wider.context());
    assert_ne!(
        wider.envelope().at("payload.pu.achieved_index.lo"),
        ran_index.as_ref()
    );
    assert!(section.contains("not to the ranges"), "{section}");
    assert_valid(&[more_water, wider]);
    // A value that is no number is named with its field, wherever it stands.
    for (old, new, named) in [
        ("water = \"3.52\"", "water = \"3,52\"", "\"3,52\" for water"),
        (
            "[\"0.999\", \"1.001\"]",
            "[\"0.999\", \"1.001x\"]",
            "\"1.001x\" for scale",
        ),
    ] {
        assert_eq!(record.matches(old).count(), 1, "{old}");
        let text = record.replace(old, new);
        let ran = spawn(
            &["formulate", "weighed", &recipe, "-"],
            Some(text.as_bytes()),
        );
        let refusal = ran.envelope();
        let what = refusal.at("refusal.what").and_then(Value::as_str);
        assert_eq!(
            what,
            Some(&format!("the weighing record has no number here: {named}")[..]),
            "{}",
            ran.context()
        );
        assert_eq!(ran.exit, 2, "{}", ran.context());
        assert_valid(&[ran]);
    }
    // A recipe in parts per hundred has no total of its own.
    let parts = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
    let whole =
        std::fs::read_to_string(root().join("docs/examples/recipe_foam_balance.toml")).unwrap();
    let cut: Vec<&str> = whole
        .lines()
        .filter(|l| !l.starts_with("programmed_total_g"))
        .collect();
    assert_eq!(cut.len() + 1, whole.lines().count());
    let ran = spawn(
        &["formulate", "weighed", parts, "-"],
        Some(cut.join("\n").as_bytes()),
    );
    assert!(
        ran.stdout.contains("size of the batch as planned"),
        "{}",
        ran.context()
    );
    assert!(
        !ran.stdout.contains("the weighing record needs"),
        "{}",
        ran.context()
    );
    assert_valid(&[ran]);
    // What is right is not brought up.
    let scale = fix("scale = [\"0.999\"", "scale = [\"zero\"");
    assert!(
        !scale.contains("needs") && !scale.contains("No reading"),
        "{scale}"
    );
    assert_valid(&runs);
}

/// fc-bd-001-i7g3r: the sentence used to say 139578614699519/931068600063 g and 801/5 g.
#[test]
fn a_batch_of_the_wrong_size_is_told_both_sizes_as_decimals() {
    let folder = "annex/fchem-cli/examples/inputs/slabstock";
    let recipe = format!("{folder}/recipe.toml");
    let record = std::fs::read_to_string(root().join(format!("{folder}/weighed.toml"))).unwrap();
    let total = record
        .lines()
        .find(|l| l.starts_with("programmed_total_g"))
        .unwrap();
    let ask = |line: &str, more: &[&str]| {
        let args = [&["formulate", "weighed", &recipe, "-"], more].concat();
        spawn(&args, Some(record.replace(total, line).as_bytes()))
    };
    let wrong = ask("programmed_total_g = \"160.2\"", &[]);
    assert_eq!(wrong.exit, 2, "{}", wrong.context());
    let refusal = wrong.envelope();
    let text = |path: &str| refusal.at(path).and_then(Value::as_str).unwrap();
    let what = "the mass_g recipe commands ≈149.912 g, but the binding requests 160.2 g";
    assert_eq!(text("refusal.what"), what);
    let table = ask("programmed_total_g = \"160.2\"", &["--format", "table"]);
    assert!(table.stdout.contains(what), "{}", table.context());
    // The advice is there to be copied, so it keeps the exact number. With that the refusal is gone.
    let fix = text("refusal.fix");
    let (_, line) = fix.split_once(" needs ").unwrap();
    let (line, _) = line.split_once(", above its first").unwrap();
    assert_eq!(line, total);
    let right = ask(line, &[]);
    assert_eq!(right.exit, 0, "{}", right.context());
    log("fc-bd-001-i7g3r", "wrong-batch-size", &wrong);
    assert_valid(&[wrong, right]);
}

/// The recipe that the README offers for copying: its datasheets, its dose against a calculation by hand, and whether the
/// fields and roles of the text are those of the reader.
#[test]
fn the_recipe_to_copy_works_and_is_described() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/inputs/slabstock");
    let path = "annex/fchem-cli/examples/inputs/slabstock/recipe.toml";
    let recipe = std::fs::read_to_string(folder.join("recipe.toml")).unwrap();
    for sheet in ["polyol-oh56.txt", "tdi-80.txt"] {
        let digest = b3(&std::fs::read(folder.join(sheet)).unwrap());
        let digest = digest.trim_start_matches("b3:");
        let line = format!("\"blake3:{digest}\",   # b3sum {sheet}");
        assert!(recipe.contains(&line), "{line}");
    }
    let ran = fchem(&["formulate", "recipe", path]);
    assert_eq!(ran.exit, 0, "{}", ran.context());
    let envelope = ran.envelope();
    let slots = envelope.at("payload.slots").and_then(Value::as_array);
    let tdi = slots
        .unwrap()
        .iter()
        .find(|slot| slot.get("name").and_then(Value::as_str) == Some("tdi"));
    let grams = tdi.unwrap().at("commanded_amount.value");
    let (n, d) = grams
        .and_then(Value::as_str)
        .unwrap()
        .split_once('/')
        .unwrap();
    let grams = n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap();
    let active_hydrogen = 100.0 * 56.0 / 56_106.0 + 0.5 / 35.045 + 2.0 * 3.5 / 18.015;
    let by_hand = active_hydrogen * 1.05 * 42.017 / 0.483;
    assert!((grams - by_hand).abs() < 0.005, "{grams} and {by_hand}");

    let guide = include_str!("../../README.md");
    let section = guide.split("### Write your own recipe").nth(1).unwrap();
    let section = section.split("\n### ").next().unwrap();
    assert!(section.contains(path) && section.contains(&format!("{by_hand:.2} g of TDI")));
    let mut runs = vec![ran];
    let changed = |old: &str, new: &str| {
        assert_eq!(recipe.matches(old).count(), 1, "{old}");
        spawn(
            &["formulate", "recipe", "-"],
            Some(recipe.replace(old, new).as_bytes()),
        )
    };
    let water = "{ name = \"water\",";
    // The table of the fields. `tests/recipe_steps.rs` checks the table of the process steps.
    let (_, table) = section.split_once("| Field |").unwrap();
    let fields: Vec<&str> = table
        .lines()
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .collect();
    assert_eq!(fields.len(), 18, "{fields:?}");
    for field in fields {
        let ran = changed(water, &format!("{{ {field} = 0, name = \"water\","));
        assert!(!ran.stdout.contains("unknown key"), "{}", ran.context());
        runs.push(ran);
    }
    let ran = changed(water, "{ colour = 0, name = \"water\",");
    assert!(
        ran.stdout.contains("unknown key") && ran.stdout.contains("Write your own recipe"),
        "{}",
        ran.context()
    );
    runs.push(ran);
    let ran = changed("role = \"water\"", "role = \"blowing agent\"");
    for role in fchem_formulation::Role::ALL.map(fchem_formulation::Role::name) {
        assert!(section.contains(&format!("`{role}`")), "{role}");
        assert!(ran.stdout.contains(role), "{role}: {}", ran.context());
    }
    runs.push(ran);
    assert_valid(&runs);
}

/// The balance of Fe2+ and Ce4+ is 1 to 1. Read as Fe2 and Ce4 with charge +1, it is 3 to 3 and gives 2 and 4, which looks
/// like an answer.
#[test]
fn an_ion_with_two_readings_is_refused_with_both() {
    let mut runs = Vec::new();
    for (word, first, second) in [
        ("Ca2+", "Ca+2", "Ca2+1"),
        ("O2-", "O-2", "O2-1"),
        ("SO42-", "SO4-2", "SO42-1"),
        ("Hg22+", "Hg2+2", "Hg22+1"),
        ("Fe(CN)63-", "Fe(CN)6-3", "Fe(CN)63-1"),
        ("[Cu(NH3)4]2+", "[Cu(NH3)4]+2", "[Cu(NH3)4]2+1"),
        ("[Fe(CN)6]3-", "[Fe(CN)6]-3", "[Fe(CN)6]3-1"),
        ("[Fe(CN)6]4-", "[Fe(CN)6]-4", "[Fe(CN)6]4-1"),
        ("SO42-·2NH4+", "SO4-2", "SO42-1"),
        ("SO4-2·2Na2+", "Na+2", "Na2+1"),
        // Each of these is the name of two ions.
        ("FeCl2+", "FeCl+2", "FeCl2+1"),
        ("Fe(OH)2+", "Fe(OH)+2", "Fe(OH)2+1"),
        ("TiO2+", "TiO+2", "TiO2+1"),
        // The counts give these away: 31 oxygen atoms, and more hydrogen than eight carbon atoms hold.
        ("NO31-", "NO3-1", "NO31-1"),
        ("Bi3-", "Bi-3", "Bi3-1"),
        ("Sn4-", "Sn-4", "Sn4-1"),
        // In the order of a catalogue the metal comes last.
        ("C30H24N6Ru2+", "C30H24N6Ru+2", "C30H24N6Ru2+1"),
        ("Cl6Pt2-", "Cl6Pt-2", "Cl6Pt2-1"),
        ("C8H82-", "C8H8-2", "C8H82-1"),
    ] {
        let asked = fchem(&["formula", "parse", word]);
        assert_eq!(
            (asked.exit, &asked.code()[..]),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            asked.context()
        );
        let refusal = asked.envelope();
        let fix = refusal.at("refusal.fix").and_then(Value::as_str).unwrap();
        assert!(
            fix.contains(&format!(
                "Write {first} for the first, or {second} for the second."
            )),
            "{fix}"
        );
        // Both ways to write it are read, and they differ.
        let read = [first, second].map(|written| {
            let ran = fchem(&["formula", "parse", written]);
            assert_eq!(ran.exit, 0, "{}", ran.context());
            let payload = ran.envelope();
            let canonical = payload.at("payload.canonical").and_then(Value::as_str);
            let canonical = canonical.unwrap().to_owned();
            runs.push(ran);
            canonical
        });
        assert_ne!(read[0], read[1], "{word}");
        runs.push(asked);
    }
    for clear in [
        "Na+",
        "K4[Fe(CN)6]",
        "NO3-",
        "NH4+",
        "H3O+",
        "HCO3-",
        "Al(OH)4-",
        "C6H12+",
        "C60-",
        "C2H3O2-",
        "C19H42N+",
        // Only one reading of these is an ion that exists.
        "I3-",
        "[2]H2+",
        "Br3-",
        "H2+",
        "H3+",
        "N2+",
        "C10H22+",
        "C16H34+",
        "BH4-",
        "C10H8-",
        "CF3SO3-",
        "PbNO3+",
        "AlO2-",
        "SF3+",
        "PCl4+",
        "CaNO3+",
        "Ag(NH3)2+",
        "H43O21+",
        // A count that is as large as counts can be.
        "C170141183460469231731687303715884105727H2-",
    ] {
        let ran = fchem(&["formula", "parse", clear]);
        assert_eq!(ran.exit, 0, "{}", ran.context());
        runs.push(ran);
    }
    let asked = fchem(&["formula", "balance", "Fe2+", "Ce4+", "--to", "Fe3+", "Ce3+"]);
    assert_eq!(asked.exit, 2, "{}", asked.context());
    let checked = fchem(&[
        "formula", "reaction", "-1", "Ca2+", "-1", "CO3-2", "1", "CaCO3",
    ]);
    assert_eq!(checked.exit, 2, "{}", checked.context());
    let answered = fchem(&["formula", "balance", "Fe+2", "Ce+4", "--to", "Fe+3", "Ce+3"]);
    assert_eq!(
        answered.stdout.matches("\"coefficient\":\"1\"").count(),
        4,
        "{}",
        answered.context()
    );
    runs.extend([asked, checked, answered]);
    assert_valid(&runs);
}

/// Every number of every documented example, written as people also write numbers. The answer must name the word, so that
/// nobody has to look for it among sixty others.
#[test]
fn a_number_that_cannot_be_read_is_named() {
    let is_number = |word: &str| {
        let digits = word.trim_start_matches('-');
        digits.starts_with(|c: char| c.is_ascii_digit())
            && digits
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '/')
    };
    let mut runs = Vec::new();
    let mut verbs = BTreeSet::new();
    for verb in VERBS {
        let example = command(verb);
        for at in (verb.path.len()..example.len()).filter(|&at| is_number(example[at])) {
            let comma = if example[at].contains('.') {
                example[at].replace('.', ",")
            } else {
                format!("{},5", example[at])
            };
            for wrong in [comma, format!("{}g", example[at])] {
                let mut args = example.clone();
                args[at] = &wrong;
                let ran = fchem(&args);
                let refusal = ran.envelope();
                let what = refusal.at("refusal.what").and_then(Value::as_str);
                assert_eq!(
                    (ran.exit, &ran.code()[..]),
                    (1, "FCHEM-IO-SCHEMA-INVALID"),
                    "{}",
                    ran.context()
                );
                assert!(
                    what.is_some_and(|what| what.contains(&format!("{wrong:?}"))),
                    "{}",
                    ran.context()
                );
                verbs.insert(verb.path.join(" "));
                runs.push(ran);
            }
        }
    }
    assert!(verbs.len() >= 9, "{verbs:?}");
    // A name may start with a digit as well. It is not blamed for the number.
    let two = fchem(&[
        "formulate",
        "pu",
        "--polyol",
        "2,4-diol",
        "100",
        "54.5",
        "57.5",
        "--water",
        "0",
        "--nco",
        "33,4",
        "34",
        "--index",
        "105",
    ]);
    assert_eq!(
        two.envelope().at("refusal.what").and_then(Value::as_str),
        Some("cannot read this as a number: \"33,4\" after --nco"),
        "{}",
        two.context()
    );
    // The name alone is no fault, and a number that was read keeps the refusal of its value.
    let named = fchem(&[
        "formulate",
        "pu",
        "--polyol",
        "2,4-diol",
        "100",
        "54.5",
        "57.5",
        "--water",
        "0",
        "--nco",
        "33",
        "34",
        "--index",
        "105",
    ]);
    assert_eq!(named.exit, 0, "{}", named.context());
    let negative = fchem(&[
        "formulate",
        "pu",
        "--polyol",
        "2,4-diol",
        "-100",
        "54.5",
        "57.5",
        "--water",
        "0",
        "--nco",
        "33",
        "34",
        "--index",
        "105",
    ]);
    assert_eq!(negative.exit, 2, "{}", negative.context());
    runs.extend([two, named, negative]);
    // A word that does not even look like a number, beside a source that starts like one.
    let blend = [
        "meso",
        "phase-stability",
        "--segments",
        "100",
        "100",
        "--chi",
    ];
    let rest = ["--feed", "1/2", "1/2", "--source", "2024-03 DSC run"];
    for wrong in ["~0.05", "\u{2212}0.05", "none", "1/0", "1/2/3"] {
        let ran = fchem(&[&blend[..], &[wrong], &rest].concat());
        assert_eq!(
            ran.envelope().at("refusal.what").and_then(Value::as_str),
            Some(&format!("cannot read this as a number: {wrong:?} after --chi")[..]),
            "{}",
            ran.context()
        );
        assert_eq!(ran.exit, 1, "{}", ran.context());
        runs.push(ran);
    }
    // The number is in the file. No word of the command line is to blame.
    let record = format!("{SLABSTOCK}/weighed.toml");
    let text = std::fs::read_to_string(root().join(&record)).unwrap();
    let point = [
        "--balance-point",
        "1",
        "0",
        "2 balances",
        "--feed-reading",
        "tdi",
        "45.5",
    ];
    let recipe = format!("{SLABSTOCK}/recipe.toml");
    let in_file = spawn(
        &[&["formulate", "weighed", &recipe, "-"][..], &point].concat(),
        Some(text.replace("\"3.52\"", "\"3,52\"").as_bytes()),
    );
    assert!(
        in_file
            .stdout
            .contains("the weighing record has no number here"),
        "{}",
        in_file.context()
    );
    runs.push(in_file);
    // So is a formula, between others that can be read.
    for (args, word) in [
        (&["balance", "H2", "2O2", "--to", "H2O"][..], "2O2"),
        (&["balance", "2", "H2", "O2", "--to", "H2O"], "2"),
        (&["balance", "H2", "O2", "--to", "2", "H2O"], "2"),
        (&["balance", "13CH4", "O2", "--to", "CO2", "H2O"], "13CH4"),
        (&["balance", "H2", "O2", "--to", "H2O(l)"], "H2O(l)"),
        (&["reaction", "-2", "H2", "-1", "o2", "2", "H2O"], "o2"),
        (&["parse", "C6H5-CH3"], "C6H5-CH3"),
    ] {
        let ran = fchem(&[&["formula"], args].concat());
        assert_eq!(
            (ran.exit, &ran.code()[..]),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            ran.context()
        );
        let start = format!("{word:?}: formula byte ");
        let refusal = ran.envelope();
        let what = refusal.at("refusal.what").and_then(Value::as_str);
        assert!(
            what.is_some_and(|what| what.starts_with(&start)),
            "{}",
            ran.context()
        );
        let digit = word.starts_with(|c: char| c.is_ascii_digit());
        for advice in ["Leave the coefficients out", "as in [13]CH4"] {
            assert_eq!(ran.stdout.contains(advice), digit, "{}", ran.context());
        }
        runs.push(ran);
    }
    assert_valid(&runs);
}

/// Both used to get advice that did not fit: how to write a number, and the name of a file as an unknown option.
#[test]
fn a_backward_range_and_a_third_recipe_are_named() {
    let foam = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
    let coat = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let mut runs = Vec::new();
    for (line, range, option, right) in [
        (
            format!("compare latent {foam} {foam} --core-heat mpcm=245,215"),
            "mpcm=245,215",
            "--core-heat",
            "mpcm=215,245",
        ),
        (
            format!("compare sol {coat} {coat} --conversion 0.95,0.9"),
            "0.95,0.9",
            "--conversion",
            "0.9,0.95",
        ),
        (
            "meso phase-stability --segments 1 1 --chi 0.5..0.3 --feed 1/2 1/2 --source x"
                .to_owned(),
            "0.5..0.3",
            "--chi",
            "0.3..0.5",
        ),
    ] {
        let ran = fchem(&line.split(' ').collect::<Vec<_>>());
        let code = "FCHEM-IO-SCHEMA-INVALID";
        assert_eq!((ran.exit, &ran.code()[..]), (1, code), "{}", ran.context());
        let refusal = ran.envelope();
        assert_eq!(
            refusal.at("refusal.what").and_then(Value::as_str),
            Some(&format!("the range {range:?} after {option} has its lower end last")[..]),
            "{}",
            ran.context()
        );
        let fix = refusal.at("refusal.fix").and_then(Value::as_str);
        let start = format!("Write the lower end first: {right}.");
        assert!(
            fix.is_some_and(|fix| fix.starts_with(&start)),
            "{}",
            ran.context()
        );
        runs.push(ran);
    }
    let ran = fchem(&["compare", "index", foam, foam, coat]);
    assert_eq!(ran.exit, 1, "{}", ran.context());
    assert_eq!(
        ran.envelope().at("refusal.what").and_then(Value::as_str),
        Some(
            &format!("{coat:?} is one word too many: compare takes two recipe files, then options")
                [..]
        ),
        "{}",
        ran.context()
    );
    runs.push(ran);
    assert_valid(&runs);
}

#[test]
fn a_mistyped_command_line_is_a_usage_error_for_every_verb() {
    let usage = "FCHEM-IO-SCHEMA-INVALID";
    let mut runs = Vec::new();
    for verb in VERBS {
        for args in [
            [verb.path, &["--no-such-flag"]].concat(),
            [&command(verb)[..], &["--no-such-flag"]].concat(),
        ] {
            let ran = fchem(&args);
            assert_eq!((ran.exit, &ran.code()[..]), (1, usage), "{}", ran.context());
            runs.push(ran);
        }
        // A word that belongs to nothing is refused too, even when the rest is a complete command. Two verbs read it as a
        // formula, one as a structure.
        let ran = fchem(&[verb.path, &["stray"], verb.example].concat());
        let (exit, code) = match verb.path {
            ["formula", "balance" | "reaction"] => (2, "FCHEM-ID-FORMULA-SYNTAX"),
            ["screen", "melting"] => (2, "FCHEM-IO-SMILES-SYNTAX"),
            _ => (1, usage),
        };
        assert_eq!(
            (ran.exit, &ran.code()[..]),
            (exit, code),
            "{}",
            ran.context()
        );
        runs.push(ran);
    }
    // The answer names what is wrong and shows how to write it. It does not blame the recipe.
    let recipe = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    for (args, what) in [
        (
            vec!["network", recipe],
            format!("{recipe:?} stands where --illustrative should"),
        ),
        (
            vec!["meso", "thermal", "cellulr"],
            "\"cellulr\" stands where conductivity|properties|contact|cellular should".to_owned(),
        ),
        (
            vec!["network", "--ilustrative"],
            "unknown option \"--ilustrative\"".to_owned(),
        ),
        // The beginning of `--point-conversion`.
        (
            vec!["network", "--point", "1/2"],
            "unknown option \"--point\"".to_owned(),
        ),
    ] {
        let ran = fchem(&args);
        assert_eq!(
            ran.envelope().at("refusal.what").and_then(Value::as_str),
            Some(&what[..]),
            "{}",
            ran.context()
        );
        let usage = format!("Usage: fchem {} ", args[0]);
        assert!(ran.stdout.contains(&usage), "{}", ran.context());
        runs.push(ran);
    }
    // Every option here is known, so a refusal keeps its own code.
    for (args, code) in [
        (
            vec!["network", "--point-conversion", "1/2"],
            "FCHEM-ID-MISSING-AXIS",
        ),
        (
            vec![
                "meso",
                "phase-stability",
                "--segments",
                "1",
                "--max-boxes",
                "5",
            ],
            "FCHEM-RUNG-OUT-OF-DOMAIN",
        ),
    ] {
        let ran = fchem(&args);
        assert_eq!((ran.exit, &ran.code()[..]), (2, code), "{}", ran.context());
        runs.push(ran);
    }
    // So are the options that only an illustrative form has. The refusal is about the value.
    for args in [
        &["network", "--illustrative", "--point", "2"][..],
        &[
            "network",
            "--illustrative",
            "--isocyanate-functionality",
            "5",
        ],
        &[
            "meso",
            "foam-thermal",
            "--illustrative",
            "--retained-co2",
            "0.5",
            "1.5",
        ],
        &[
            "meso",
            "foam-recharge",
            "--illustrative",
            "--retained-co2",
            "0.5",
            "1.5",
        ],
    ] {
        let ran = fchem(args);
        assert_eq!(ran.exit, 2, "{}", ran.context());
        assert!(!ran.stdout.contains("unknown option"), "{}", ran.context());
        runs.push(ran);
    }
    // An option of the ordinary form is unknown to the illustrative one.
    let ordinary = fchem(&["network", "--illustrative", "--point-conversion", "1/2"]);
    assert_eq!(
        ordinary
            .envelope()
            .at("refusal.what")
            .and_then(Value::as_str),
        Some("unknown option \"--point-conversion\""),
        "{}",
        ordinary.context()
    );
    runs.push(ordinary);
    // The first session with one refused value.
    let visco = "crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml";
    let foam = "docs/examples/recipe_foam_balance.toml";
    let point = [
        "--balance-point",
        "1",
        "0",
        "foam",
        "--feed-reading",
        "water",
        "2.8",
    ];
    let refused = fchem(&[&["formulate", "weighed", visco, foam][..], &point].concat());
    assert_eq!(refused.exit, 2, "{}", refused.context());
    assert!(
        !refused.stdout.contains("unknown option"),
        "{}",
        refused.context()
    );
    runs.push(refused);
    // The help of `formulate weighed` names every option that its two readers take, and each one counts as known.
    let help = fchem(&["formulate", "weighed", "--help"]);
    let flags = help.envelope();
    let flags = flags
        .at("payload.command_help.flags")
        .and_then(Value::as_array)
        .unwrap();
    let flags: Vec<&str> = flags.iter().filter_map(Value::as_str).collect();
    let mut options = BTreeSet::new();
    for reader in ["command.rs", "point.rs"] {
        let folder = "crates/fchem-formulation/examples/recipe/weighed";
        let code = std::fs::read_to_string(root().join(folder).join(reader)).unwrap();
        for quoted in code.split('"').filter(|text| text.starts_with("--")) {
            // With digits, because of `--check-co2`.
            if quoted[2..]
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                options.insert(quoted.to_owned());
            }
        }
    }
    assert_eq!(options.len(), 11, "{options:?}");
    let (recipe, record) = (
        format!("{SLABSTOCK}/recipe.toml"),
        format!("{SLABSTOCK}/weighed.toml"),
    );
    for option in &options {
        assert!(
            flags
                .iter()
                .any(|flag| flag.split(' ').next() == Some(option)),
            "{option} is not in {flags:?}"
        );
        let ran = fchem(&["formulate", "weighed", &recipe, &record, option]);
        assert!(!ran.stdout.contains("unknown option"), "{}", ran.context());
        runs.push(ran);
    }
    runs.push(help);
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

/// Every text in `value`, at any depth.
fn all_texts<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::Text(text) => out.push(text),
        Value::Array(items) => items.iter().for_each(|item| all_texts(item, out)),
        Value::Object(fields) => fields.iter().for_each(|(_, value)| all_texts(value, out)),
        _ => {}
    }
}

/// The texts that stand in a list.
fn listed_texts<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::Array(items) => {
            for item in items {
                match item.as_str() {
                    Some(text) => out.push(text),
                    None => listed_texts(item, out),
                }
            }
        }
        Value::Object(fields) => fields
            .iter()
            .for_each(|(_, value)| listed_texts(value, out)),
        _ => {}
    }
}

/// What the help of a verb says about its arguments: all but the usage line, the summary and the example.
fn explanations(envelope: &Value) -> Vec<&str> {
    let mut texts = Vec::new();
    for part in ["arguments", "command_help", "illustrative_help"] {
        all_texts(envelope.at(&format!("payload.{part}")).unwrap(), &mut texts);
    }
    texts
}

/// A terminal gets the help as a table. It has every text of every list in the JSON, each option on a line of its own, the
/// layout of an input file, and an example to copy.
#[test]
fn the_help_at_a_terminal_lists_every_option() {
    let (mut options, mut layouts) = (0, 0);
    for verb in VERBS {
        let json = fchem(&[verb.path, &["--help"]].concat());
        let table = fchem(&[verb.path, &["--help", "--format", "table"]].concat());
        assert_eq!(table.exit, 0, "{}", table.context());
        let shown: Vec<&str> = table.stdout.lines().collect();
        let envelope = json.envelope();
        for text in explanations(&envelope) {
            if text.contains('\n') {
                layouts += 1;
                for line in text.lines().filter(|line| !line.trim().is_empty()) {
                    assert!(
                        shown.contains(&line),
                        "{line:?} is missing: {}",
                        table.context()
                    );
                }
            }
        }
        let mut listed = Vec::new();
        for part in ["arguments", "command_help", "illustrative_help"] {
            listed_texts(
                envelope.at(&format!("payload.{part}")).unwrap(),
                &mut listed,
            );
        }
        for text in listed {
            let option = text.starts_with("--");
            options += usize::from(option);
            let alone = format!("  - {text}");
            assert!(
                shown.contains(&alone.as_str()) || !option && table.stdout.contains(text),
                "{text} is missing: {}",
                table.context()
            );
        }
        let example = format!("  fchem {}", verb.path.join(" "));
        assert!(
            shown
                .iter()
                .any(|line| line.starts_with("example ") && line.contains(&example)),
            "{}",
            table.context()
        );
    }
    assert!(
        options > 400,
        "only {options} options in the help of all verbs"
    );
    // Seven verbs. Durability screen shows both a runnable example and the full grammar.
    assert_eq!(layouts, 8, "multiline input layouts");
}

/// The options in `text`.
fn options_in(text: &str) -> BTreeSet<&str> {
    let is_part = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    text.split(|c: char| !is_part(c))
        .filter(|word| word.len() > 2 && word.starts_with("--"))
        .collect()
}

/// Two commands printed the help of the library's example programs. It said to run `cargo`, and one of them described
/// twelve options that the command refuses.
#[test]
fn the_help_of_a_verb_is_about_this_program() {
    let mut closed = 0;
    for verb in VERBS {
        let ran = fchem(&[verb.path, &["--help"]].concat());
        assert_eq!(ran.exit, 0, "{}", ran.context());
        let envelope = ran.envelope();
        // One program was named without `cargo`, in the usage line of its library.
        for text in explanations(&envelope) {
            let mut words = text.split(' ');
            let (first, second) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
            assert!(
                !(first.contains('_') && second.starts_with("--")),
                "{first:?} is no program of the user: {}",
                ran.context()
            );
        }
        for part in ["arguments", "command_help", "illustrative_help"] {
            let said = envelope.at(&format!("payload.{part}")).unwrap().to_json();
            for foreign in ["cargo ", "--example", "target/"] {
                assert!(!said.contains(foreign), "{foreign:?} in {}", ran.context());
            }
            // `...` and `[options]` say that the usage line does not name every option.
            if verb.usage.contains("...") || verb.usage.contains("[options]") {
                continue;
            }
            closed += 1;
            let unknown: Vec<_> = options_in(&said)
                .difference(&options_in(verb.usage))
                .copied()
                .collect();
            assert!(unknown.is_empty(), "{unknown:?} in {}", ran.context());
        }
    }
    assert!(closed >= 45, "only {closed} help records checked");

    // The options that the old help described belong to another verb, and the refusal names it.
    let recipe = "crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml";
    let refused = fchem(&["formulate", "recipe", recipe, "--check-co2"]);
    assert_eq!(refused.exit, 1, "{}", refused.context());
    let fix = refused.envelope().at("refusal.fix").unwrap().to_json();
    assert!(fix.contains("fchem formulate weighed"), "{fix}");
}

/// The help of 23 commands left out options that their own usage line or example names. `fchem decide touch contact` asked
/// for `--errors K J_G`, and nothing said errors of what.
#[test]
fn every_option_of_a_verb_is_explained() {
    for verb in VERBS {
        let ran = fchem(&[verb.path, &["--help"]].concat());
        let envelope = ran.envelope();
        // A line of `arguments` explains what stands before its bracket. What it only mentions needs a line of its own.
        let (mut lines, mut own) = (Vec::new(), Vec::new());
        all_texts(envelope.at("payload.arguments").unwrap(), &mut lines);
        for part in ["command_help", "illustrative_help"] {
            all_texts(envelope.at(&format!("payload.{part}")).unwrap(), &mut own);
        }
        let own = own.join(" ");
        let head = |line: &&str| line.split(" (").next().unwrap().to_owned();
        let heads: Vec<String> = lines.iter().map(head).collect();
        let said = format!("{} {own}", heads.join(" "));
        let example = verb.example.join(" ");
        let mut asked = options_in(verb.usage);
        asked.extend(options_in(&example));
        let silent: Vec<_> = asked.difference(&options_in(&said)).copied().collect();
        assert!(silent.is_empty(), "{silent:?} in {}", ran.context());

        // What the user fills in without an option before it.
        let given = verb.usage.split(' ').skip(1 + verb.path.len());
        let given = given.take_while(|word| !word.trim_start_matches('[').starts_with("--"));
        for word in given.flat_map(|word| word.split(['|', '[', ']'])) {
            let word = word.trim_end_matches("...");
            let explained = own.split([' ', '|']).any(|said| said == word)
                || heads.iter().any(|head| {
                    !head.starts_with("--") && head.split(' ').any(|said| said == word)
                });
            assert!(
                explained || !word.contains(|c: char| c.is_ascii_uppercase()),
                "{word:?} is not explained: {}",
                ran.context()
            );
        }

        // The words in capitals are what the user fills in. A command with a help record of its own may call them otherwise.
        if *envelope.at("payload.command_help").unwrap() != Value::Null {
            continue;
        }
        let is_part = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
        let words = |text: &str| -> BTreeSet<String> {
            text.split(|c: char| !is_part(c))
                .filter(|word| word.len() > 1 && word.starts_with(|c: char| c.is_ascii_uppercase()))
                .map(str::to_owned)
                .collect()
        };
        let silent: Vec<_> = words(verb.usage)
            .difference(&words(&said))
            .cloned()
            .collect();
        assert!(silent.is_empty(), "{silent:?} in {}", ran.context());
    }

    let contact = fchem(&["decide", "touch", "contact", "--help"]).envelope();
    let arguments = contact.at("payload.arguments").unwrap().to_json();
    assert!(
        arguments.contains("--errors K J_G (required; error of that temperature in K, then of that heat of fusion in J/g, each as a half-width."),
        "{arguments}"
    );
    // The model behind both touch commands knows one foam. This is its share of phase-change material.
    let scenario =
        std::fs::read_to_string(root().join("docs/delivery/FW-73/scenario.toml")).unwrap();
    assert!(scenario.contains("\npcm_mass_fraction = { value = 0.10,"));
    let recharge = fchem(&["decide", "touch", "recharge", "--help"]).envelope();
    for help in [&contact, &recharge] {
        let arguments = help.at("payload.arguments").unwrap().to_json();
        assert!(
            arguments.contains("one assumed foam with 10 % by mass of phase-change material"),
            "{arguments}"
        );
    }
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
    assert_eq!(fchem(&["--json", "--help"]).stdout, listed.stdout);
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
fn properties_copied_in_the_unit_of_the_data_sheet_are_refused() {
    let example = |path: &[&str]| command(VERBS.iter().find(|verb| verb.path == path).unwrap());
    let put = |args: &mut Vec<&'static str>, flag: &str, value: &'static str| {
        let at = args.iter().position(|word| *word == flag).unwrap();
        args[at + 1..at + 3].fill(value);
    };
    let tg = |uncured, cured| {
        let mut args = example(&["network", "cure-tg"]);
        put(&mut args, "--uncured-tg-k", uncured);
        put(&mut args, "--fully-cured-tg-k", cured);
        args
    };
    let skin = |cp| {
        let mut args = vec!["meso", "thermal", "properties"];
        for (flag, value) in [("--k", "0.37"), ("--rho", "1100"), ("--cp", cp)] {
            args.extend([flag, value, value, "illustrative", "skin"]);
        }
        args.extend(["--temperature-domain", "300", "310"]);
        args
    };
    let mut runs = Vec::new();
    for (args, what, fix) in [
        (tg("350", "250"), "fully cured resin", "swapped"),
        (tg("25", "120"), "--uncured-tg-k: ", "25 °C is 298.15 K"),
        (skin("3.5"), "--cp: ", "3.5 J/(g K) is 3500 J/(kg K)"),
    ] {
        let ran = fchem(&args);
        assert_eq!(
            (ran.exit, &ran.code()[..]),
            (2, "FCHEM-RUNG-OUT-OF-DOMAIN"),
            "{}",
            ran.context()
        );
        let refusal = ran.envelope();
        for (field, text) in [("refusal.what", what), ("refusal.fix", fix)] {
            let said = refusal.at(field).and_then(Value::as_str).unwrap();
            assert!(said.contains(text), "{}", ran.context());
        }
        runs.push(ran);
    }
    for args in [tg("250", "350"), skin("3500")] {
        let ran = fchem(&args);
        assert_eq!(ran.exit, 0, "{}", ran.context());
        runs.push(ran);
    }
    assert_valid(&runs);
}

/// A code typed without its prefix or in small letters is found. An empty word, as from an unset variable, is none.
#[test]
fn a_code_in_another_spelling_is_told_the_right_one() {
    let mut runs = Vec::new();
    for (typed, code) in [
        ("fchem-id-missing-axis", "FCHEM-ID-MISSING-AXIS"),
        ("FCHEM_ID_MISSING_AXIS", "FCHEM-ID-MISSING-AXIS"),
        ("ID-MISSING-AXIS", "FCHEM-ID-MISSING-AXIS"),
        // An older name of the code.
        ("fchem-ref-101", "FCHEM-PROT-NO-PHYSICS"),
    ] {
        let ran = fchem(&["explain", typed]);
        assert_eq!(ran.exit, 0, "{typed:?}: {}", ran.context());
        let answer = ran.envelope();
        let found = answer.at("payload.code").and_then(Value::as_str);
        assert_eq!(found, Some(code), "{typed:?}");
        runs.push(ran);
    }
    for (typed, advice) in [
        ("MISSING-AXIS", "are FCHEM-ID-MISSING-AXIS"),
        ("", "Codes look like FCHEM-"),
        (" ", "Codes look like FCHEM-"),
        ("formula parse", "Codes look like FCHEM-"),
        // The prefix alone is close to no code.
        ("fchem", "Codes look like FCHEM-"),
        ("FCHEM_", "Codes look like FCHEM-"),
    ] {
        let ran = fchem(&["explain", typed]);
        assert_eq!(ran.exit, 1, "{typed:?}: {}", ran.context());
        let refusal = ran.envelope();
        let fix = refusal.at("refusal.fix").and_then(Value::as_str).unwrap();
        assert!(fix.contains(advice), "{typed:?}: {fix}");
        runs.push(ran);
    }
    assert_valid(&runs);
}

/// People and programs try `--json` first.
#[test]
fn json_can_be_asked_for_in_one_word() {
    let parse = ["formula", "parse", "H2O"];
    let answer = |options: &[&str]| {
        let ran = fchem(&[&parse[..], options].concat());
        assert_eq!(ran.exit, 0, "{}", ran.context());
        ran.envelope().at("payload").unwrap().clone()
    };
    let plain = answer(&[]);
    assert_eq!(answer(&["--json"]), plain);
    assert_eq!(answer(&["--format", "table", "--json"]), plain);
    let front = fchem(&["--json", "formula", "parse", "H2O"]);
    assert_eq!(front.envelope().at("payload"), Some(&plain));
    // A refusal before any verb ran comes in the form that was asked for.
    let refused = fchem(&["no-such-verb", "--format", "table", "--json"]);
    assert_eq!(refused.exit, 1, "{}", refused.context());
    assert_eq!(
        refused.envelope().at("claim_class").unwrap().as_str(),
        Some("Refused")
    );
    // After `--` it belongs to the verb.
    assert_eq!(fchem(&["formula", "parse", "H2O", "--", "--json"]).exit, 1);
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
        (command(joint), vec![part(b'f', &read(joint.example[0]))]),
        // A product request stops at OPEN-OWN-11 before touching any record.
        // The path remains a literal argument. Claiming the bytes would be false provenance.
        (
            [&command(joint)[..], &["--product"]].concat(),
            vec![
                part(b'a', joint.example[0].as_bytes()),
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
        if args.contains(&"--product") {
            assert_eq!(ran.code(), "FCHEM-GYM-THRESHOLD-UNSET", "{}", ran.context());
        } else {
            assert_eq!(ran.exit, 0, "{}", ran.context());
        }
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
    for dir in ["src", "src/compare", "src/limits"] {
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

/// fc-bd-001-d2258: a range typed high end first is a fault of the command line. It names the option and the order, and
/// an earlier pair whose first number is larger but which is no range is not blamed.
#[test]
fn a_range_with_its_ends_swapped_names_the_option() {
    let refusal = |ran: &Ran, what: &str, fix: &str| {
        assert_eq!(
            (ran.exit, &ran.code()[..]),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.context()
        );
        let envelope = ran.envelope();
        assert_eq!(
            envelope.at("refusal.what").and_then(Value::as_str),
            Some(what),
            "{}",
            ran.context()
        );
        let given = envelope.at("refusal.fix").and_then(Value::as_str);
        assert!(
            given.is_some_and(|given| given.starts_with(fix)),
            "{}",
            ran.context()
        );
    };
    let thermal = [
        "meso",
        "foam-thermal",
        "--illustrative",
        "--article-point",
        "4",
        "0.85",
    ];
    let swapped = fchem(&[&thermal[..], &["--bulk-k", "0.04", "0.03"]].concat());
    refusal(
        &swapped,
        "the range \"0.04 0.03\" after --bulk-k has its lower end last",
        "Write the lower end first: 0.03 0.04.",
    );
    let ordered = fchem(&[&thermal[..], &["--bulk-k", "0.03", "0.04"]].concat());
    assert_eq!(ordered.exit, 0, "{}", ordered.context());
    let other = fchem(&[
        "meso",
        "thermal",
        "properties",
        "--k",
        "0.4",
        "0.3",
        "--rho",
        "1100",
        "--cp",
        "3500",
        "--temperature-domain",
        "280",
        "320",
    ]);
    refusal(
        &other,
        "the range \"0.4 0.3\" after --k has its lower end last",
        "Write the lower end first: 0.3 0.4.",
    );
    // A range in a file cannot be pointed at from the command line.
    let inputs = root().join("annex/fchem-durability/examples/inputs");
    let transport = std::fs::read_to_string(inputs.join("hydrolysis-film.transport")).unwrap();
    let ester = "| 1/100000000000000 | 300 | 300 | 0 | 100 | illustrative | synthetic ester";
    assert_eq!(transport.matches(ester).count(), 1);
    let file = scratch("swapped").join("hydrolysis-film.transport");
    std::fs::write(
        &file,
        transport.replace(ester, &ester.replace("300 | 300", "310 | 300")),
    )
    .unwrap();
    let ledger = inputs.join("hydrolysis.ledger");
    let film = fchem(&[
        "migrate",
        "film",
        "--ledger",
        ledger.to_str().unwrap(),
        "--transport",
        file.to_str().unwrap(),
    ]);
    refusal(
        &film,
        "a range in an input file has its lower end above its upper end",
        "Write every range with its lower end first.",
    );
    assert_valid(&[swapped, ordered, other, film]);
}

/// fc-bd-001-f14n7: a contact time that is not positive refuses the ideal contact, and the table says so where the
/// contact would have been.
#[test]
fn a_refused_ideal_contact_is_shown_in_the_table() {
    let table = |time: &[&str]| {
        let args = [
            &["meso", "foam-thermal", "--illustrative", "--time"],
            time,
            &["--format", "table"],
        ]
        .concat();
        let ran = fchem(&args);
        assert_eq!(ran.exit, 0, "{}", ran.context());
        ran
    };
    for time in [&["0"][..], &["0", "60"]] {
        let ran = table(time);
        for shown in [
            "ideal_contact.code",
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "contact time in seconds must have strictly positive bounds",
        ] {
            assert!(ran.stdout.contains(shown), "{shown}\n{}", ran.context());
        }
    }
    let answered = table(&["1"]);
    assert!(
        answered
            .stdout
            .contains("ideal_contact.diagnostic.contact.contact_temperature"),
        "{}",
        answered.context()
    );
    assert!(
        !answered.stdout.contains("ideal_contact.code"),
        "{}",
        answered.context()
    );
}

/// fc-bd-001-3oxn9: a heat that could not be read inside SLOT=LO,HI was refused without its part, its word or its option.
#[test]
fn a_number_that_cannot_be_read_inside_a_slot_range_is_named() {
    let known = "data/journeys/j-a-01-touch/recipes/known-answer.toml";
    let latent = |core: &str, capsule: &str| {
        let heats = ["--core-heat", core, "--capsule-heat", capsule];
        fchem(&[&["compare", "latent", FOAM_RECIPE, known][..], &heats[..]].concat())
    };
    for (core, capsule, said) in [
        (
            "mpcm=215,245",
            "pcm=190,21O",
            "cannot read this as a number: \"21O\" in \"pcm=190,21O\" after --capsule-heat",
        ),
        (
            "B:mpcm=215J/g,245",
            "pcm=190,210",
            "cannot read this as a number: \"215J/g\" in \"B:mpcm=215J/g,245\" after --core-heat",
        ),
        (
            "mpcm=215J/g,245J/g",
            "pcm=190,210",
            "cannot read this as a number: \"215J/g\" and \"245J/g\" in \"mpcm=215J/g,245J/g\" after --core-heat",
        ),
    ] {
        let ran = latent(core, capsule);
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(ran.exit, 1, "{}", ran.context());
        assert_eq!(
            text("refusal.code"),
            "FCHEM-IO-SCHEMA-INVALID",
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.what"), said, "{}", ran.context());
    }
    let read = latent("mpcm=215,245", "pcm=190,210");
    assert_eq!(read.exit, 0, "{}", read.context());
}

/// fc-bd-001-o01jp: the fixes of `formula balance` named --balance, --reaction and verify_reaction, which fchem lacks.
#[test]
fn formula_refusals_name_the_commands_of_fchem() {
    let cases: [(&[&str], &str); 2] = [
        (
            &["formula", "balance", "C", "O2", "--to", "CO", "CO2"],
            "FCHEM-ID-COMPOSITION-UNCLOSED",
        ),
        (
            &["formula", "balance", "C3H8", "O2", "CO2", "H2O"],
            "FCHEM-ID-FORMULA-SYNTAX",
        ),
    ];
    for (args, code) in cases {
        let ran = fchem(args);
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (2, code),
            "{}",
            ran.context()
        );
        let said = format!("{} {}", text("refusal.what"), text("refusal.fix"));
        for absent in ["--balance", "--reaction", "verify_reaction"] {
            assert!(!said.contains(absent), "{absent}: {said}");
        }
        assert!(said.contains("`fchem formula reaction`"), "{said}");
    }
}

/// fc-bd-001-04plo: `fchem network` reads its own options before --bound-pu and the recipe binding after it. An option of
/// its own after it was "missing", --recipe before it an "unknown network option", and a --conversion with one value read
/// --bound-pu as a number.
#[test]
fn a_network_option_on_the_wrong_side_of_bound_pu_is_named() {
    let recipe = format!("{SLABSTOCK}/recipe.toml");
    let conversion = [
        "--conversion",
        "0.8",
        "0.95",
        "illustrative",
        "test support",
    ];
    let network = [
        "--functionality",
        "polyol",
        "3",
        "illustrative triol",
        "--functionality",
        "diethanolamine",
        "3",
        "illustrative",
        "--functionality",
        "tdi",
        "2",
        "illustrative",
        "--select-nominals",
        "--water-network",
        "bifunctional-linker",
    ];
    let binding = [
        "--recipe",
        &recipe,
        "--residual-water-g",
        "0",
        "0",
        "illustrative",
        "dry",
    ];
    let run = |parts: &[&[&str]]| fchem(&[&["network"][..], &parts.concat()].concat());
    let read = run(&[&conversion, &network, &["--bound-pu"], &binding]);
    assert_eq!(read.exit, 0, "{}", read.context());
    let cases: [(&[&[&str]], &str, &str); 3] = [
        (
            &[&network, &["--bound-pu"], &binding, &conversion],
            "--conversion is given after --bound-pu, where only the recipe binding is read",
            "Put --conversion and its values before --bound-pu.",
        ),
        (
            &[&conversion, &network, &binding],
            "--recipe is an option of the recipe binding, which is read after --bound-pu",
            "Write --bound-pu before --recipe.",
        ),
        (
            &[
                &["--conversion", "0.9"],
                &network,
                &["--bound-pu"],
                &binding,
            ],
            "--conversion has too few values: \"--functionality\" stands where it reads a number",
            "Write it as --conversion LOW HIGH KIND SOURCE.",
        ),
    ];
    for (parts, what, fix) in cases {
        let ran = run(parts);
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.what"), what, "{}", ran.context());
        assert!(text("refusal.fix").starts_with(fix), "{}", ran.context());
        assert!(
            text("refusal.fix").contains("--bound-pu --recipe FILE"),
            "{}",
            ran.context()
        );
    }
}

/// fc-bd-001-04plo: `fchem migrate recipe` answered a binding option before `--bound-pu` as an unknown option.
#[test]
fn a_binding_option_before_bound_pu_is_named_in_migrate_recipe() {
    let verb = VERBS
        .iter()
        .find(|v| v.path == ["migrate", "recipe"])
        .unwrap();
    let split = verb
        .example
        .iter()
        .position(|w| *w == "--bound-pu")
        .unwrap();
    let (own, binding) = verb.example.split_at(split);
    let batch = binding.iter().position(|w| *w == "--batch-g").unwrap();
    let cases: [(Vec<&str>, &str); 2] = [
        (
            [
                own,
                &binding[batch..batch + 2],
                &binding[..batch],
                &binding[batch + 2..],
            ]
            .concat(),
            "--batch-g",
        ),
        (
            [own, &["--exclude", "polyol", "test support"], binding].concat(),
            "--exclude",
        ),
    ];
    for (args, option) in cases {
        let ran = fchem(&[verb.path, &args[..]].concat());
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.context()
        );
        assert_eq!(
            text("refusal.what"),
            format!("{option} is an option of the recipe binding, which is read after --bound-pu"),
            "{}",
            ran.context()
        );
        let fix = text("refusal.fix");
        assert!(
            fix.starts_with(&format!("Write --bound-pu before {option}.")),
            "{}",
            ran.context()
        );
        assert!(
            fix.contains("--bound-pu --recipe FILE"),
            "{}",
            ran.context()
        );
    }
}

/// fc-bd-001-43cug: an equation written as on paper was refused without naming the arrow or plus sign that is not read,
/// by `fchem formula balance` as a broken formula and by `fchem formula reaction` as a number it cannot read. The refusal
/// names the sign, and every command it shows is answered. A `+` that is a charge stays in its formula.
#[test]
fn an_equation_written_as_on_paper_is_named_and_the_command_shown() {
    let balance = "is not read: `fchem formula balance` takes the reactants, then --to, then the products, each formula as one word";
    let reaction = "is not read: `fchem formula reaction` takes a signed coefficient before each formula, negative for what is used up";
    let water = "fchem formula balance H2 O2 --to H2O";
    let checked = "fchem formula reaction -2 H2 -1 O2 2 H2O";
    let own = format!(
        "Write `{water}`. It finds the coefficients itself. To check your own, write `{checked}`."
    );
    let cases: [(&[&str], &str, String); 13] = [
        (
            &["balance", "H2", "+", "O2", "--to", "H2O"],
            "+",
            format!("Write `{water}`."),
        ),
        (
            &["balance", "H2", "O2", "->", "H2O"],
            "->",
            format!("Write `{water}`."),
        ),
        (&["balance", "H2+O2=H2O"], "=", format!("Write `{water}`.")),
        (
            &["balance", "H2 + O2 → H2O"],
            "→",
            format!("Write `{water}`."),
        ),
        (
            &["balance", "H2", "O2", "to", "H2O"],
            "to",
            format!("Write `{water}`."),
        ),
        // Of signs in separate words the first is named; a coefficient may stand alone or before its formula.
        (&["balance", "2H2", "+", "O2", "->", "2", "H2O"], "+", own),
        (
            &["balance", "H+", "+", "OH-", "-->", "H2O"],
            "+",
            "Write `fchem formula balance H+ OH- --to H2O`.".to_owned(),
        ),
        (
            &["balance", "MnO4-", "Fe+2", "H+", "=", "Mn+2", "Fe+3", "H2O"],
            "=",
            "Write `fchem formula balance MnO4- Fe+2 H+ --to Mn+2 Fe+3 H2O`.".to_owned(),
        ),
        // A `+` before another `+` or at the end of a word is a charge, and a bracket is quoted for the shell.
        (
            &["balance", "NH3+H+=NH4+"],
            "=",
            "Write `fchem formula balance NH3 H+ --to NH4+`.".to_owned(),
        ),
        (
            &["balance", "Ca(OH)2 + 2HCl -> CaCl2 + 2H2O"],
            "->",
            "Write `fchem formula balance 'Ca(OH)2' HCl --to CaCl2 H2O`. It finds the coefficients itself. To check \
             your own, write `fchem formula reaction -1 'Ca(OH)2' -2 HCl 1 CaCl2 2 H2O`."
                .to_owned(),
        ),
        (
            &["reaction", "2H2", "+", "O2", "->", "2H2O"],
            "+",
            format!("Write `{checked}`."),
        ),
        (
            &["reaction", "2 H2 O2 = 2 H2O"],
            "=",
            format!("Write `{checked}`."),
        ),
        (
            &["reaction", "H2", "+", "O2", "->", "H2O"],
            "+",
            format!("To have the coefficients found, write `{water}`."),
        ),
    ];
    for (args, said, fix) in cases {
        let ran = fchem(&[&["formula"][..], args].concat());
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            ran.context()
        );
        let reads = if args[0] == "balance" {
            balance
        } else {
            reaction
        };
        assert_eq!(
            text("refusal.what"),
            format!("{said:?} {reads}"),
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.fix"), fix, "{}", ran.context());
        for shown in fix.split('`').skip(1).step_by(2) {
            // As a shell reads it: without the quotes.
            let words: Vec<&str> = shown
                .split(' ')
                .skip(1)
                .map(|word| word.trim_matches('\''))
                .collect();
            let read = fchem(&words);
            assert_eq!(read.exit, 0, "{shown}: {}", read.context());
        }
    }
    // Two arrows, a word that cannot be read, a coefficient with no formula after it, or an arrow that may take the
    // charge of the formula before it keep the reader's own refusal.
    for args in [
        &["balance", "H2", "->", "H2O", "->", "O2"][..],
        &["balance", "H+", "+", "OH-->H2O"],
        &["balance", "H2", "+", "o2", "->", "H2O"],
        &["reaction", "2", "H2", "+", "O2", "->", "H2O", "2"],
    ] {
        let ran = fchem(&[&["formula"][..], args].concat());
        let envelope = ran.envelope();
        let what = envelope.at("refusal.what").and_then(Value::as_str);
        assert!(
            what.is_some_and(|what| !what.contains("is not read")),
            "{}",
            ran.context()
        );
    }
}

/// fc-bd-001-7m36z: a state label was refused as a broken group, and the dot of a hydrate typed as `.` or `*` as a missing
/// dot, with advice that said neither. The refusal keeps the reader's position, and the command it shows is read.
#[test]
fn a_state_label_or_a_typed_hydrate_dot_is_named_and_the_command_shown() {
    let dot = "fchem writes the dot of a hydrate or adduct as · (U+00B7), not as";
    for (args, what, shown) in [
        (
            &["formula", "balance", "H2(g)", "O2(g)", "--to", "H2O(l)"][..],
            "\"H2(g)\": formula byte 3: (g) is a state label, which fchem does not read".to_owned(),
            "fchem formula balance H2 O2 --to H2O",
        ),
        (
            &[
                "formula",
                "balance",
                "NaCl(aq)",
                "AgNO3(aq)",
                "--to",
                "AgCl(s)",
                "NaNO3(aq)",
            ],
            "\"NaCl(aq)\": formula byte 5: (aq) is a state label, which fchem does not read"
                .to_owned(),
            "fchem formula balance NaCl AgNO3 --to AgCl NaNO3",
        ),
        (
            &["formula", "parse", "H2O(l)"],
            "\"H2O(l)\": formula byte 4: (l) is a state label, which fchem does not read"
                .to_owned(),
            "fchem formula parse H2O",
        ),
        (
            &["formula", "parse", "CuSO4.5H2O"],
            format!("\"CuSO4.5H2O\": formula byte 5: {dot} \".\""),
            "fchem formula parse 'CuSO4·5H2O'",
        ),
        (
            &["formula", "parse", "CuSO4*5H2O"],
            format!("\"CuSO4*5H2O\": formula byte 5: {dot} \"*\""),
            "fchem formula parse 'CuSO4·5H2O'",
        ),
    ] {
        let ran = fchem(args);
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.what"), what, "{}", ran.context());
        assert_eq!(
            text("refusal.fix"),
            format!("Write `{shown}`."),
            "{}",
            ran.context()
        );
        // As a shell reads it: without the quotes.
        let words: Vec<&str> = shown
            .split(' ')
            .skip(1)
            .map(|word| word.trim_matches('\''))
            .collect();
        let read = fchem(&words);
        assert_eq!(read.exit, 0, "{}", read.context());
    }
    // A word with a state label and something else wrong gets only its own formula.
    let ran = fchem(&["formula", "balance", "H2(g)", "O2", "--to", "h2o"]);
    let envelope = ran.envelope();
    let fix = envelope.at("refusal.fix").and_then(Value::as_str);
    assert_eq!(fix, Some("Write H2 for H2(g)."), "{}", ran.context());
}

/// fc-bd-001-7m36z, as found in a review on 26 Dec: a full stop between two digits was always taken for the dot of a
/// hydrate, so `Cu1.8S` was answered with `fchem formula parse Cu1·8S`, which is one Cu and eight S. Such a full stop may
/// be a decimal point. Only a number of waters after it makes it the dot of a hydrate. Otherwise the refusal says that
/// counts are whole numbers, shows the formula multiplied up, and shows the adduct only as the other reading. Every
/// formula it shows is read.
#[test]
fn a_count_with_a_decimal_point_is_not_taken_for_the_dot_of_an_adduct() {
    let either = |number: &str, whole: &str, adduct: &str| {
        format!(
            "If {number} is a count, multiply the whole formula up: write {whole}. If the full stop is the dot of an adduct, write {adduct}."
        )
    };
    let cases = [
        ("Cu1.8S", "1.8", either("1.8", "Cu9S5", "Cu1·8S")),
        ("Fe1.1Se", "1.1", either("1.1", "Fe11Se10", "Fe1·1Se")),
        (
            "Y1.5Ba2Cu3O7",
            "1.5",
            either("1.5", "Y3Ba4Cu6O14", "Y1·5Ba2Cu3O7"),
        ),
        (
            "CaCl2.2NH3",
            "2.2",
            either("2.2", "Ca5Cl11N5H15", "CaCl2·2NH3"),
        ),
        // A count of 0 cannot be read, so only one reading is left.
        (
            "La1.85Sr0.15CuO4",
            "1.85",
            "Multiply the whole formula up until every count is whole: write La37Sr3Cu20O80."
                .to_owned(),
        ),
    ];
    for (word, number, fix) in cases {
        let ran = fchem(&["formula", "parse", word]);
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            ran.context()
        );
        let at = word.find('.').unwrap_or_default();
        assert_eq!(
            text("refusal.what"),
            format!(
                "{word:?}: formula byte {at}: {number} is not read: counts are whole numbers, and fchem writes the dot of an adduct as · (U+00B7)"
            ),
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.fix"), fix, "{}", ran.context());
        for shown in fix.split("write ").skip(1) {
            let formula = shown.split(['.', ' ']).next().unwrap_or_default();
            let read = fchem(&["formula", "parse", formula]);
            assert_eq!(read.exit, 0, "{formula}: {}", read.context());
        }
    }
    // The same word in fchem formula balance gets the same answer, and no command.
    let ran = fchem(&["formula", "balance", "Cu1.8S", "O2", "--to", "Cu2O", "SO2"]);
    let envelope = ran.envelope();
    let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
    assert!(
        text("refusal.what").starts_with("\"Cu1.8S\": formula byte 3: 1.8 is not read"),
        "{}",
        ran.context()
    );
    assert_eq!(
        text("refusal.fix"),
        either("1.8", "Cu9S5", "Cu1·8S"),
        "{}",
        ran.context()
    );
    // A number of waters after the full stop, or a letter, leaves no doubt: that is the dot of a hydrate.
    for (word, dotted) in [("Na2CO3.10H2O", "Na2CO3·10H2O"), ("CaCl2.H2O", "CaCl2·H2O")] {
        let ran = fchem(&["formula", "parse", word]);
        let envelope = ran.envelope();
        let fix = envelope.at("refusal.fix").and_then(Value::as_str);
        let shown = format!("Write `fchem formula parse '{dotted}'`.");
        assert_eq!(fix, Some(shown.as_str()), "{}", ran.context());
        assert_eq!(fchem(&["formula", "parse", dotted]).exit, 0, "{dotted}");
    }
}

/// fc-bd-001-43cug, as found in a review on 26 Dec: an equation with a fraction or a decimal as coefficient, or with
/// state labels, was not read as an equation, so the user got the old refusal about --to, and with state labels two
/// refusals in a row. Each command shown is answered. A count with a decimal point is not taken for a coefficient.
#[test]
fn an_equation_with_fractions_or_state_labels_is_read_as_on_paper() {
    let balance = "is not read: `fchem formula balance` takes the reactants, then --to, then the products, each formula as one word";
    let reaction = "is not read: `fchem formula reaction` takes a signed coefficient before each formula, negative for what is used up";
    let water = "fchem formula balance H2 O2 --to H2O";
    let half = "fchem formula reaction -1 H2 -1/2 O2 1 H2O";
    let state = "(g) is a state label, which fchem does not read.";
    let cases: [(&[&str], &str, String); 7] = [
        (
            &["balance", "H2 + 1/2 O2 -> H2O"],
            "->",
            format!(
                "Write `{water}`. It finds the coefficients itself. To check your own, write `{half}`."
            ),
        ),
        (
            &["reaction", "H2", "+", "0.5", "O2", "=", "H2O"],
            "+",
            "Write `fchem formula reaction -1 H2 -0.5 O2 1 H2O`.".to_owned(),
        ),
        (
            &["reaction", "H2 + 1/2O2 -> H2O"],
            "->",
            format!("Write `{half}`."),
        ),
        (
            &["balance", "H2(g)", "+", "O2(g)", "=", "H2O(l)"],
            "+",
            format!("Write `{water}`. {state}"),
        ),
        (
            &["balance", "H2(g)+O2(g)=H2O(l)"],
            "=",
            format!("Write `{water}`. {state}"),
        ),
        (
            &["reaction", "2H2(g) + O2(g) = 2H2O(l)"],
            "=",
            format!("Write `fchem formula reaction -2 H2 -1 O2 2 H2O`. {state}"),
        ),
        (
            &["balance", "CuSO4.5H2O -> CuSO4 + 5 H2O"],
            "->",
            "Write `fchem formula balance 'CuSO4·5H2O' --to CuSO4 H2O`. fchem writes the dot of a hydrate or adduct \
             as · (U+00B7), not as \".\". It finds the coefficients itself. To check your own, write `fchem formula \
             reaction -1 'CuSO4·5H2O' 1 CuSO4 5 H2O`."
                .to_owned(),
        ),
    ];
    for (args, said, fix) in cases {
        let ran = fchem(&[&["formula"][..], args].concat());
        let envelope = ran.envelope();
        let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
        assert_eq!(
            (ran.exit, text("refusal.code")),
            (2, "FCHEM-ID-FORMULA-SYNTAX"),
            "{}",
            ran.context()
        );
        let reads = if args[0] == "balance" {
            balance
        } else {
            reaction
        };
        assert_eq!(
            text("refusal.what"),
            format!("{said:?} {reads}"),
            "{}",
            ran.context()
        );
        assert_eq!(text("refusal.fix"), fix, "{}", ran.context());
        for shown in fix.split('`').skip(1).step_by(2) {
            // As a shell reads it: without the quotes.
            let words: Vec<&str> = shown
                .split(' ')
                .skip(1)
                .map(|word| word.trim_matches('\''))
                .collect();
            let read = fchem(&words);
            assert_eq!(read.exit, 0, "{shown}: {}", read.context());
        }
    }
    // A count with a decimal point is neither a coefficient nor the dot of a hydrate, and no command is shown for it.
    let ran = fchem(&[
        "formula", "balance", "Cu1.8S", "+", "O2", "=", "Cu2O", "+", "SO2",
    ]);
    let envelope = ran.envelope();
    let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
    assert!(
        text("refusal.what").contains("1.8 is not read: counts are whole numbers"),
        "{}",
        ran.context()
    );
    assert!(
        !text("refusal.fix").contains("Write `"),
        "{}",
        ran.context()
    );
}

/// fc-bd-001-wy9xw: a half-reaction was refused at formula byte 0, without saying that an electron is not a species.
#[test]
fn a_half_reaction_says_that_electrons_are_not_balanced() {
    let half = fchem(&[
        "formula", "balance", "Cr2O7-2", "H+", "e-", "--to", "Cr+3", "H2O",
    ]);
    let envelope = half.envelope();
    let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
    assert_eq!(
        (half.exit, text("refusal.code")),
        (2, "FCHEM-ID-FORMULA-SYNTAX"),
        "{}",
        half.context()
    );
    assert_eq!(
        text("refusal.what"),
        "e- is an electron, which fchem does not balance as a species",
        "{}",
        half.context()
    );
    let whole = ["Cr2O7-2", "Fe+2", "H+", "--to", "Cr+3", "Fe+3", "H2O"];
    let example = format!("`fchem formula balance {}`", whole.join(" "));
    assert!(text("refusal.fix").contains(&example), "{}", half.context());
    let balanced = fchem(&[&["formula", "balance"][..], &whole[..]].concat());
    assert_eq!(balanced.exit, 0, "{}", balanced.context());
    let envelope = balanced.envelope();
    let coefficients: Vec<&str> = ["payload.reactants", "payload.products"]
        .iter()
        .flat_map(|side| match envelope.at(side) {
            Some(Value::Array(items)) => items.iter().collect(),
            _ => Vec::new(),
        })
        .filter_map(|item| item.get("coefficient").and_then(Value::as_str))
        .collect();
    assert_eq!(
        coefficients,
        ["1", "6", "14", "2", "6", "7"],
        "{}",
        balanced.context()
    );
    // A word that only begins with e keeps the reader's own refusal.
    let other = fchem(&["formula", "balance", "e2", "O2", "--to", "H2O"]);
    let envelope = other.envelope();
    let text = |key: &str| envelope.at(key).and_then(Value::as_str).unwrap_or_default();
    assert_eq!(other.exit, 2, "{}", other.context());
    assert!(
        text("refusal.what").starts_with("\"e2\": formula byte 0:"),
        "{}",
        other.context()
    );
}

/// A word such as `phase_stability` before an option: the usage of a library's own program, which fchem does not have.
fn library_program(text: &str) -> Option<&str> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(2).find_map(|pair| {
        let name = pair[0].trim_start_matches('`');
        let program =
            name.contains('_') && name.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        (program && pair[1].starts_with("--")).then_some(pair[0])
    })
}

/// fc-bd-001-9j8cw: a missing or repeated option of `fchem meso phase-stability` was told to run
/// `phase_stability --segments N1 N2 ...`.
#[test]
fn a_refusal_shows_the_usage_of_fchem_and_not_of_a_library() {
    let blend = [
        "meso",
        "phase-stability",
        "--segments",
        "100",
        "100",
        "--chi",
        "0.05",
        "--feed",
        "1/2",
        "1/2",
    ];
    let usage = "`fchem meso phase-stability --help` lists every option. Usage: fchem meso phase-stability --segments N1 N2 [N3] --chi CHI12 [CHI13 CHI23] --feed PHI1 PHI2 [PHI3] --source TEXT [--max-boxes COUNT]";
    for (more, what) in [
        (&[][..], "--source is missing"),
        (
            &["--source", "a", "--source", "b"][..],
            "--source is given twice",
        ),
    ] {
        let ran = fchem(&[&blend[..], more].concat());
        let envelope = ran.envelope();
        let text = |key: &str| {
            envelope
                .at(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(
            (
                ran.exit,
                text("refusal.code"),
                text("refusal.what"),
                text("refusal.fix")
            ),
            (
                2,
                "FCHEM-RUNG-OUT-OF-DOMAIN".to_owned(),
                what.to_owned(),
                usage.to_owned()
            ),
            "{}",
            ran.context()
        );
    }
    // Every verb with nothing after it.
    for verb in VERBS {
        let ran = fchem(verb.path);
        let envelope = ran.envelope();
        for key in ["refusal.what", "refusal.fix"] {
            let text = envelope.at(key).and_then(Value::as_str).unwrap_or_default();
            assert_eq!(
                library_program(text),
                None,
                "{key}: {text}\n{}",
                ran.context()
            );
        }
    }
}

//! FW-76.05: `fchem journey run` against the transcripts that `cargo xtask journey run` recorded, and what it does when
//! a journey goes wrong.

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use fchem_cli::json::{self, Value};
use run::{Ran, assert_valid, fchem, validate};

/// Journey, folder and profile: every run that M0 has.
const RUNS: [(&str, &str, Option<&str>); 4] = [
    ("J-A-01", "j-a-01-touch", Some("known-answer")),
    ("J-A-01", "j-a-01-touch", Some("real-anchor")),
    ("J-B-01", "j-b-01-network", None),
    ("J-B-02", "j-b-02-coating-refusal", None),
];

const ALWAYS_REFUSES: &str = "allowed = { M0 = [\"Refused(FCHEM-DUR-SERVICE-LIFE)\"]";
const MUST_EVALUATE: &str = "allowed = { M0 = [\"Evaluated\"]";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to.join(name));
        } else {
            // `fs::copy` would keep the permissions, and an export can be read-only.
            std::fs::write(to.join(name), std::fs::read(entry.path()).unwrap()).unwrap();
        }
    }
}

/// A new root with what a journey reads. The transcripts are empty, as they were when `xtask` recorded them.
fn new_root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("journey-{}-{name}", std::process::id()));
    for part in [
        "data/chemdb",
        "data/chemreg",
        "data/inferred",
        "data/journeys",
    ] {
        copy(&repository().join(part), &root.join(part));
    }
    let claims = "fchem-claims.json";
    std::fs::write(
        root.join(claims),
        std::fs::read(repository().join(claims)).unwrap(),
    )
    .unwrap();
    for (_, dir, _) in RUNS {
        std::fs::write(transcript(&root, dir), "").unwrap();
    }
    root
}

fn transcript(root: &Path, dir: &str) -> PathBuf {
    root.join("data/journeys")
        .join(dir)
        .join("transcript.jsonl")
}

fn coating(root: &Path) -> PathBuf {
    root.join("data/journeys/j-b-02-coating-refusal/journey.toml")
}

fn journey(root: &Path, id: &str, profile: Option<&str>) -> Ran {
    let root = root.to_str().unwrap();
    let mut args = vec!["journey", "run", id, "--root", root];
    args.extend(profile.iter().flat_map(|profile| ["--profile", *profile]));
    fchem(&args)
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{}: {from}", path.display());
    std::fs::write(path, text.replace(from, to)).unwrap();
}

/// What a rerun reproduces of one log line. Times, the run, the revision and the bead differ by design.
fn stable(line: &Value) -> Vec<(&'static str, Value)> {
    const FIELDS: [&str; 15] = [
        "journey",
        "stage",
        "crate",
        "outcome",
        "refusal",
        "colour",
        "grants",
        "policy",
        "profile",
        "verdict",
        "journey_id",
        "attempts",
        "consumed",
        "counted",
        "inputs.spec_hash",
    ];
    FIELDS
        .into_iter()
        .filter_map(|key| Some((key, line.at(key)?.clone())))
        .collect()
}

/// The committed lines of one run. A transcript holds its profiles one after the other.
fn recorded(dir: &str, profile: Option<&str>) -> Vec<Vec<(&'static str, Value)>> {
    let text = std::fs::read_to_string(transcript(&repository(), dir)).unwrap();
    let mut runs: Vec<(Option<String>, Vec<_>)> = Vec::new();
    for line in text.lines() {
        let line = Value::parse(line).unwrap();
        if line.get("stage").and_then(Value::as_str) == Some("spec-hash") {
            let profile = line.get("profile").and_then(Value::as_str);
            runs.push((profile.map(str::to_owned), Vec::new()));
        }
        runs.last_mut().unwrap().1.push(stable(&line));
    }
    let mut matching = runs.into_iter().filter(|(p, _)| p.as_deref() == profile);
    let (_, lines) = matching.next().expect("a recorded run");
    assert!(matching.next().is_none(), "{dir}: {profile:?} twice");
    lines
}

fn logged(ran: &Ran) -> Vec<Vec<(&'static str, Value)>> {
    let lines = ran.payload().get("log").and_then(Value::as_array);
    lines.unwrap_or_default().iter().map(stable).collect()
}

fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut left = vec![root.to_owned()];
    while let Some(dir) = left.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                left.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap();
                found.insert(path, bytes);
            }
        }
    }
    found
}

#[test]
fn every_run_repeats_the_recorded_transcript_and_writes_nothing() {
    let root = new_root("transcripts");
    let before = files(&root);
    let (mut lines, mut failures) = (Vec::new(), Vec::new());
    for (id, dir, profile) in RUNS {
        let ran = journey(&root, id, profile);
        let expected = recorded(dir, profile);
        let same = ran.exit == 0 && logged(&ran) == expected;
        let digest = json::string(ran.text("inputs_blake3").unwrap());
        let stages = ran.payload().get("stages").and_then(Value::as_array);
        for stage in stages.unwrap_or_default() {
            let text = |key: &str| stage.get(key).and_then(Value::as_str);
            common::Line {
                bead: "FW-76.05",
                stage: "journey",
                detail: format!(
                    "\"journey\":{},\"profile\":{},\"stage\":{},\"ended\":{},\"run_repeats_transcript\":{same}",
                    json::string(id),
                    json::optional(profile),
                    json::optional(text("name")),
                    json::optional(text("outcome")),
                ),
                inputs: format!("{{\"arguments\":{digest}}}"),
                outcome: if same { "PASS" } else { "FAIL" },
                refusal: text("refusal"),
                git_rev: ran.text("git_rev"),
                elapsed_ms: ran.elapsed_ms,
            }
            .print();
        }
        if !same {
            failures.push(format!("{id} {profile:?}: {}", ran.line));
        }
        lines.push(ran.line);
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert_valid(&lines);
    assert!(files(&root) == before, "a run changed its root");
}

/// Each evaluated stage has a passport with the colour that its own record states. The others have none.
#[test]
fn stage_passports_follow_the_stage_records() {
    let root = new_root("passports");
    let mut seen = Vec::new();
    for (id, _, profile) in RUNS {
        let ran = journey(&root, id, profile);
        assert_eq!(ran.text("passport.authority.declared"), None, "{id}");
        let recorded = ran.payload().at("receipt.stages");
        let recorded = recorded.and_then(Value::as_array).unwrap();
        let stages = ran.payload().get("stages");
        let stages = stages.and_then(Value::as_array).unwrap();
        assert_eq!(recorded.len(), stages.len());
        for (stage, record) in stages.iter().zip(recorded) {
            let name = stage.get("name").and_then(Value::as_str).unwrap();
            assert_eq!(record.get("name").and_then(Value::as_str), Some(name));
            let passport = stage.get("passport").unwrap();
            if stage.get("outcome").and_then(Value::as_str) != Some("Evaluated") {
                assert_eq!(*passport, Value::Null, "{id} {name}");
                continue;
            }
            assert_eq!(passport.at("authority.admitted"), Some(&Value::Null));
            let declared = passport.at("authority.declared").and_then(Value::as_str);
            let colour = record.get("claim_colour").and_then(Value::as_str);
            assert_eq!(declared, colour, "{id} {name}");
            let form = passport.get("form").and_then(Value::as_str);
            let [declared, form] = [declared, form].map(|word| word.unwrap_or("-"));
            seen.push(format!("{id} {name} {declared} {form}"));
        }
    }
    let expected = [
        "J-A-01 identity - -",
        "J-A-01 recipe Verified Absolute",
        "J-A-01 latent_budget Estimated Prior",
        "J-B-01 identity - -",
        "J-B-01 stoichiometry Verified Absolute",
        "J-B-02 requirement_parse - -",
        "J-B-02 measurement_plan - -",
    ];
    assert_eq!(seen, expected);

    // The published validator looks at stage passports too.
    let ran = journey(&root, "J-B-01", None);
    let (before, stages) = ran.line.split_once(",\"stages\":[").unwrap();
    for (from, to, tag) in [
        (
            "\"admitted\":null",
            format!("\"admitted\":\"b3:{}\"", "0".repeat(64)),
            "PASSPORT-ADMITTED",
        ),
        (
            "\"outcome\":\"Evaluated\"",
            "\"outcome\":\"Absent\"".to_owned(),
            "PASSPORT-STAGE",
        ),
    ] {
        assert!(stages.contains(from), "{from}");
        let planted = format!("{before},\"stages\":[{}", stages.replacen(from, &to, 1));
        let said = validate(&[planted]).unwrap_err();
        assert!(said.contains(tag), "{said}");
    }
}

#[test]
fn a_red_journey_is_refused_with_its_record() {
    // The journey no longer allows the refusal that the stage always gives. That refusal is then the reason.
    let root = new_root("red-refusal");
    edit(&coating(&root), ALWAYS_REFUSES, MUST_EVALUATE);
    let refused = journey(&root, "J-B-02", None);
    assert_eq!(
        (refused.exit, refused.code()),
        (2, "FCHEM-DUR-SERVICE-LIFE")
    );

    // Another stage goes red. The same refusal is allowed here, so it must not be given as the reason.
    let root = new_root("red-other");
    let text = std::fs::read_to_string(coating(&root)).unwrap();
    let (head, plan) = text.split_once("name = \"measurement_plan\"").unwrap();
    let changed = plan.replacen("M0 = [\"Evaluated\"]", "M0 = [\"Indeterminate\"]", 1);
    assert_ne!(changed, plan);
    let text = format!("{head}name = \"measurement_plan\"{changed}");
    std::fs::write(coating(&root), text).unwrap();
    let other = journey(&root, "J-B-02", None);
    assert_eq!((other.exit, other.code()), (2, "FCHEM-GYM-JOURNEY-RED"));
    let proposed = other.envelope.at("refusal.proposed");
    assert_eq!(proposed, Some(&Value::Bool(true)));
    let why = other.text("refusal.what").unwrap();
    assert!(why.contains("measurement_plan"), "{why}");

    for ran in [&refused, &other] {
        assert_eq!(ran.text("payload.verdict"), Some("red"));
        assert_eq!(ran.envelope.get("passport"), Some(&Value::Null));
    }
    assert_valid(&[refused.line, other.line]);
}

/// The last clean receipt is the baseline. A receipt that is not clean cannot be one.
#[test]
fn the_ledger_is_read_as_xtask_reads_it() {
    let receipt = |ran: &Ran| {
        let (_, rest) = ran.line.split_once(",\"receipt\":").unwrap();
        let (receipt, _) = rest.split_once(",\"ratchet\":").unwrap();
        receipt.to_owned()
    };
    let store = |root: &Path, id: &str, receipt: String| {
        let folder = root.join("ledger/journeys").join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("baseline.json"), receipt).unwrap();
    };
    let root = new_root("baseline");
    let first = journey(&root, "J-B-01", None);
    let none = first.payload().at("ratchet.baseline");
    assert_eq!(none, Some(&Value::Null));
    store(&root, "J-B-01", receipt(&first));
    let second = journey(&root, "J-B-01", None);
    assert_eq!(second.exit, 0, "{}", second.line);
    let spec = first.text("payload.receipt.spec_hash");
    assert!(spec.is_some());
    assert_eq!(second.text("payload.ratchet.baseline.spec_hash"), spec);

    let root = new_root("red-baseline");
    edit(&coating(&root), ALWAYS_REFUSES, MUST_EVALUATE);
    store(&root, "J-B-02", receipt(&journey(&root, "J-B-02", None)));
    let refused = journey(&root, "J-B-02", None);
    let unusable = |ran: Ran, why: &str| {
        let expected = (1, "FCHEM-IO-SCHEMA-INVALID");
        assert_eq!((ran.exit, ran.code()), expected);
        for word in ["baseline.json", why] {
            assert!(ran.line.contains(word), "{word}: {}", ran.line);
        }
    };
    unusable(refused, "clean run");

    let root = new_root("odd-baselines");
    store(&root, "J-B-02", receipt(&first));
    unusable(journey(&root, "J-B-02", None), "another journey");
    let folder = root.join("ledger/journeys/J-B-01");
    std::fs::create_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink("nowhere", folder.join("baseline.json")).unwrap();
    unusable(journey(&root, "J-B-01", None), "cannot read");
    // The broken baseline of one journey does not stop another, and an unlisted one is still called that.
    std::fs::remove_dir_all(root.join("ledger/journeys/J-B-02")).unwrap();
    let ran = journey(&root, "J-B-02", None);
    assert_eq!(ran.exit, 0, "{}", ran.line);
    assert_eq!(ran.payload().at("ratchet.baseline"), none);
    let ran = journey(&root, "J-Z-99", None);
    assert!(ran.line.contains("lists no journey"), "{}", ran.line);
    // Nor can a whole folder that is a link pass for a journey without a baseline.
    std::os::unix::fs::symlink("nowhere", root.join("ledger/journeys/J-B-02")).unwrap();
    let ran = journey(&root, "J-B-02", None);
    assert_eq!((ran.exit, ran.code()), (1, "FCHEM-IO-SCHEMA-INVALID"));
    assert!(ran.line.contains("symbolic link"), "{}", ran.line);
}

#[test]
fn a_wrong_question_names_the_right_ones() {
    let root = new_root("usage");
    let expect = |ran: Ran, words: &[&str]| {
        assert_eq!((ran.exit, ran.code()), (1, "FCHEM-IO-SCHEMA-INVALID"));
        for word in words {
            assert!(ran.line.contains(word), "{word}: {}", ran.line);
        }
    };
    expect(
        journey(&root, "J-Z-99", None),
        &["J-A-01", "J0-touch", "J-B-01", "J0-network", "J-B-02"],
    );
    // A folder that the index does not list is not a journey, whatever its own file says.
    let network = root.join("data/journeys/j-b-01-network");
    let unlisted = root.join("data/journeys/j-z-99-unlisted");
    copy(&network, &unlisted);
    edit(&unlisted.join("journey.toml"), "\"J-B-01\"", "\"J-Z-99\"");
    for name in ["J-Z-99", "j-z-99-unlisted", "j-b-01-network"] {
        expect(journey(&root, name, None), &["lists no journey", "J-B-01"]);
    }
    let profiles = ["--profile known-answer", "--profile real-anchor"];
    expect(journey(&root, "J0-touch", None), &profiles);
    expect(journey(&root, "J-A-01", Some("other")), &profiles);
    expect(
        journey(&root, "J-B-01", Some("x")),
        &["Leave out --profile"],
    );
    expect(
        journey(&root.join("nowhere"), "J-B-01", None),
        &["--root DIR"],
    );
    expect(fchem(&["journey", "run"]), &["name a journey"]);
}

#[test]
fn provenance_covers_what_decides_the_run_and_nothing_else() {
    let root = new_root("provenance");
    let on = |host: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_fchem"))
            .args(["journey", "run", "J-B-01", "--format", "json", "--root"])
            .arg(&root)
            .env("FCHEM_JOURNEY_HOST", host)
            .current_dir(repository())
            .output()
            .unwrap();
        let line = String::from_utf8(out.stdout).unwrap();
        let envelope = Value::parse(line.trim_end()).unwrap();
        let provenance = envelope.at("passport.provenance").and_then(Value::as_str);
        provenance.unwrap_or_else(|| panic!("{line}")).to_owned()
    };
    let ask = || on("one");
    let first = ask();
    assert_eq!(ask(), first);
    assert_ne!(on("another"), first);

    // The runner skips hidden files, and the ledger's other receipts are not read.
    std::fs::write(root.join("data/journeys/j-b-01-network/.DS_Store"), "x").unwrap();
    let ledger = root.join("ledger/journeys/J-B-01");
    std::fs::create_dir_all(&ledger).unwrap();
    let with_folder = ask();
    std::fs::write(ledger.join("0000.json"), "{}").unwrap();
    assert_eq!(ask(), with_folder);
    std::fs::remove_dir_all(root.join("ledger")).unwrap();
    assert_eq!(ask(), first);

    // A baseline is read.
    let receipt = journey(&root, "J-B-01", None);
    let (_, receipt) = receipt.line.split_once(",\"receipt\":").unwrap();
    let (receipt, _) = receipt.split_once(",\"ratchet\":").unwrap();
    std::fs::create_dir_all(&ledger).unwrap();
    std::fs::write(ledger.join("baseline.json"), receipt).unwrap();
    assert_ne!(ask(), with_folder);
    std::fs::remove_dir_all(root.join("ledger")).unwrap();

    let recipe = root.join("data/journeys/j-b-01-network/recipe.toml");
    let text = std::fs::read_to_string(&recipe).unwrap();
    std::fs::write(&recipe, format!("{text}# a comment\n")).unwrap();
    assert_ne!(ask(), first);
}

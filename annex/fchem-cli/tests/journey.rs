//! FW-76.05: `fchem journey run` against the transcripts that `cargo xtask journey run` recorded, and what it does when
//! a journey goes wrong.

mod common;
mod run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use fchem_cli::json::{self, Value};
use fchem_vv::journey::invalidation::{Derivation, EventKind, EventRegister, InvalidationEvent};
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
    // The refusal says in words what is wrong. It printed `J-B-01 has the profiles []`, a list as Rust writes it.
    let what = |ran: Ran| ran.text("refusal.what").unwrap_or_default().to_owned();
    assert_eq!(
        what(journey(&root, "J-A-01", Some("other"))),
        "J-A-01 has no profile other: its profiles are known-answer and real-anchor"
    );
    assert_eq!(
        what(journey(&root, "J-B-01", Some("x"))),
        "J-B-01 has no profiles, so --profile x does not fit it"
    );
    assert_eq!(
        what(journey(&root, "J-A-01", None)),
        "J-A-01 runs with one of its profiles: known-answer and real-anchor"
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

#[test]
fn malformed_ledger_paths_are_refused_without_blocking_other_journeys() {
    let receipt = |ran: &Ran| {
        let (_, rest) = ran.line.split_once(",\"receipt\":").unwrap();
        let (receipt, _) = rest.split_once(",\"ratchet\":").unwrap();
        receipt.to_owned()
    };
    let store = |root: &Path, id: &str, profile: Option<&str>, text: &str| {
        let folder = root.join("ledger/journeys").join(id);
        std::fs::create_dir_all(&folder).unwrap();
        let file = profile.map_or_else(
            || "baseline.json".to_owned(),
            |p| format!("baseline.{p}.json"),
        );
        std::fs::write(folder.join(file), text).unwrap();
    };
    let refused_before_verdict = |ran: &Ran, words: &[&str]| {
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        assert_eq!(
            ran.envelope.get("claim_class"),
            Some(&Value::Text("Refused".to_owned())),
            "{}",
            ran.line
        );
        assert_eq!(
            ran.envelope.get("payload"),
            Some(&Value::Null),
            "{}",
            ran.line
        );
        let what = ran.text("refusal.what").unwrap();
        for &word in words {
            assert!(what.contains(word), "{word}: {what}");
        }
    };
    let mut envelopes = Vec::new();

    // Positive controls: absent ledger, clean baseline, and a registered revocation event.
    let root = new_root("ledger-invalidation");
    let first = journey(&root, "J-B-01", None);
    assert_eq!(first.exit, 0, "{}", first.line);
    assert_eq!(first.payload().at("ratchet.baseline"), Some(&Value::Null));
    assert_eq!(
        first.payload().at("ratchet.events"),
        Some(&Value::Array(Vec::new()))
    );
    let first_receipt = receipt(&first);
    let kver_receipt = first
        .payload()
        .at("receipt.stages")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|stage| stage.get("name").and_then(Value::as_str) == Some("stoichiometry"))
        .and_then(|stage| stage.get("produced"))
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .find(|item| item.get("key").and_then(Value::as_str) == Some("kver_receipt"))
        .and_then(|item| item.get("value"))
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    store(&root, "J-B-01", None, &first_receipt);
    let with_baseline = journey(&root, "J-B-01", None);
    assert_eq!(with_baseline.exit, 0, "{}", with_baseline.line);
    assert_eq!(
        with_baseline.text("payload.ratchet.baseline.spec_hash"),
        first.text("payload.receipt.spec_hash")
    );
    let event = InvalidationEvent {
        version: 1,
        kind: EventKind::Revocation,
        target: kver_receipt,
        superseded: None,
        author: "alice".to_owned(),
        reviewer: "bob".to_owned(),
        rationale: "revoked in CLI ledger positive control".to_owned(),
        derives: Derivation::Refuse("FCHEM-CLM-NO-ADMISSION".to_owned()),
    };
    let events_dir = root.join("ledger/invalidations");
    std::fs::create_dir_all(&events_dir).unwrap();
    std::fs::write(
        events_dir.join(EventRegister::file_name(&event)),
        event.encode(),
    )
    .unwrap();
    let revoked = journey(&root, "J-B-01", None);
    assert_eq!(revoked.exit, 0, "{}", revoked.line);
    assert_eq!(
        revoked.payload().at("ratchet.events"),
        Some(&Value::Array(vec![Value::Text(event.id())]))
    );
    assert_eq!(
        revoked.payload().at("ratchet.rejected"),
        Some(&Value::Array(Vec::new()))
    );
    assert_eq!(
        revoked.payload().at("ratchet.withdrawn"),
        Some(&Value::Array(vec![Value::Text("stoichiometry".to_owned())]))
    );
    assert_eq!(
        revoked.payload().at("ratchet.integrity"),
        Some(&Value::Array(Vec::new()))
    );
    assert_eq!(revoked.text("payload.stages.1.name"), Some("stoichiometry"));
    assert_eq!(revoked.text("payload.stages.1.outcome"), Some("Refused"));
    assert_eq!(
        revoked.text("payload.stages.1.refusal"),
        Some("FCHEM-CLM-NO-ADMISSION")
    );
    let other = journey(&root, "J-B-02", None);
    assert_eq!(other.exit, 0, "{}", other.line);
    assert_eq!(
        other.payload().at("ratchet.events"),
        Some(&Value::Array(vec![Value::Text(event.id())]))
    );
    assert_eq!(
        other.payload().at("ratchet.withdrawn"),
        Some(&Value::Array(Vec::new()))
    );
    envelopes.extend([first.line, with_baseline.line, revoked.line, other.line]);

    // 1. Regular file in place of the `ledger` ancestor.
    let root = new_root("ledger-file");
    std::fs::write(root.join("ledger"), "not a directory").unwrap();
    let ran = journey(&root, "J-B-01", None);
    refused_before_verdict(&ran, &["cannot read", "ledger", "not a directory"]);
    envelopes.push(ran.line);

    // Dangling link in place of the `ledger` ancestor.
    #[cfg(unix)]
    {
        let root = new_root("ledger-dangling-link");
        std::os::unix::fs::symlink("nowhere", root.join("ledger")).unwrap();
        let ran = journey(&root, "J-B-01", None);
        refused_before_verdict(&ran, &["cannot read", "ledger"]);
        envelopes.push(ran.line);
    }

    // 2. Regular file in place of `ledger/invalidations`.
    let root = new_root("invalidations-file");
    std::fs::create_dir_all(root.join("ledger")).unwrap();
    std::fs::write(root.join("ledger/invalidations"), event.encode()).unwrap();
    let ran = journey(&root, "J-B-01", None);
    refused_before_verdict(
        &ran,
        &["cannot read", "ledger/invalidations", "not a directory"],
    );
    envelopes.push(ran.line);

    // Directory in place of a `.event` file under `ledger/invalidations`.
    let root = new_root("invalidation-entry-dir");
    std::fs::create_dir_all(root.join("ledger/invalidations/bad.event")).unwrap();
    let ran = journey(&root, "J-B-01", None);
    refused_before_verdict(&ran, &["cannot read", "bad.event", "not a regular file"]);
    envelopes.push(ran.line);

    // 3. Regular file in place of `ledger/journeys`.
    let root = new_root("journeys-file");
    std::fs::create_dir_all(root.join("ledger")).unwrap();
    std::fs::write(root.join("ledger/journeys"), "not a directory").unwrap();
    let ran = journey(&root, "J-B-01", None);
    refused_before_verdict(&ran, &["cannot read", "ledger/journeys", "not a directory"]);
    envelopes.push(ran.line);

    // 4. Regular file in place of one journey's baseline directory keeps other journeys usable.
    let root = new_root("journey-dir-file");
    std::fs::create_dir_all(root.join("ledger/journeys")).unwrap();
    let collided = root.join("ledger/journeys/J-B-01");
    std::fs::write(&collided, "not a directory").unwrap();
    for asked in ["J-B-01", "J0-network"] {
        let ran = journey(&root, asked, None);
        refused_before_verdict(
            &ran,
            &["cannot read", "ledger/journeys/J-B-01", "not a directory"],
        );
        envelopes.push(ran.line);
    }
    let clean_other = journey(&root, "J-B-02", None);
    assert_eq!(clean_other.exit, 0, "{}", clean_other.line);
    assert_eq!(
        clean_other.payload().at("ratchet.baseline"),
        Some(&Value::Null)
    );
    let other_receipt = receipt(&clean_other);
    store(&root, "J-B-02", None, &other_receipt);
    let other_with_base = journey(&root, "J-B-02", None);
    assert_eq!(other_with_base.exit, 0, "{}", other_with_base.line);
    assert_eq!(
        other_with_base.text("payload.ratchet.baseline.spec_hash"),
        clean_other.text("payload.receipt.spec_hash")
    );
    let prov = other_with_base
        .text("passport.provenance")
        .unwrap()
        .to_owned();
    // Neither an unrelated run receipt nor bytes inside the colliding sibling file alter J-B-02's digest.
    std::fs::write(root.join("ledger/journeys/J-B-02/0000.json"), "{}").unwrap();
    std::fs::write(&collided, "different colliding bytes").unwrap();
    let other_again = journey(&root, "J-B-02", None);
    assert_eq!(other_again.exit, 0, "{}", other_again.line);
    assert_eq!(other_again.text("passport.provenance"), Some(prov.as_str()));
    let unlisted = journey(&root, "J-Z-99", None);
    refused_before_verdict(&unlisted, &["lists no journey"]);
    envelopes.extend([
        clean_other.line,
        other_with_base.line,
        other_again.line,
        unlisted.line,
    ]);

    // 5. Invalid baseline shapes (directory, malformed JSON, live symlink) refuse only their journey/profile.
    let root = new_root("baseline-shapes");
    std::fs::create_dir_all(root.join("ledger/journeys/J-B-01/baseline.json")).unwrap();
    let dir_baseline = journey(&root, "J-B-01", None);
    refused_before_verdict(
        &dir_baseline,
        &["cannot read", "baseline.json", "not a regular file"],
    );
    let jb02_ok = journey(&root, "J-B-02", None);
    assert_eq!(jb02_ok.exit, 0, "{}", jb02_ok.line);
    store(&root, "J-B-02", None, "{}");
    let bad_json = journey(&root, "J-B-02", None);
    refused_before_verdict(&bad_json, &["cannot read", "baseline.json"]);
    let ja01_known = journey(&root, "J-A-01", Some("known-answer"));
    assert_eq!(ja01_known.exit, 0, "{}", ja01_known.line);
    envelopes.extend([
        dir_baseline.line,
        jb02_ok.line,
        bad_json.line,
        ja01_known.line.clone(),
    ]);

    #[cfg(unix)]
    {
        let target = root.join("linked-baseline.json");
        std::fs::write(&target, receipt(&ja01_known)).unwrap();
        let ja01_dir = root.join("ledger/journeys/J-A-01");
        std::fs::create_dir_all(&ja01_dir).unwrap();
        std::os::unix::fs::symlink(&target, ja01_dir.join("baseline.known-answer.json")).unwrap();
        let sym = journey(&root, "J-A-01", Some("known-answer"));
        refused_before_verdict(
            &sym,
            &["cannot read", "baseline.known-answer.json", "symbolic link"],
        );
        let ja01_anchor = journey(&root, "J-A-01", Some("real-anchor"));
        assert_eq!(ja01_anchor.exit, 0, "{}", ja01_anchor.line);
        envelopes.extend([sym.line, ja01_anchor.line]);
    }

    assert_valid(&envelopes);
}

#[test]
fn a_journey_names_tasks_and_stages_even_when_work_starts_later() {
    let root = new_root("structure");
    let manifest = root.join("data/journeys/j-b-01-network/journey.toml");
    let original = std::fs::read_to_string(&manifest).unwrap();
    let (head, _) = original.split_once("[[stages]]").unwrap();
    let (_, future) = original.rsplit_once("[[stages]]").unwrap();
    let mut envelopes = Vec::new();
    let run = |text: &str| {
        std::fs::write(&manifest, text).unwrap();
        journey(&root, "J0-network", None)
    };
    let control = run(&original);
    assert_eq!(
        (control.exit, control.text("payload.verdict")),
        (0, Some("green"))
    );
    envelopes.push(control.line);

    let tasks = r#"tasks = ["TASK-J-B-01-01"]"#;
    let phase = r#"first_phase = "M0""#;
    for (field, broken) in [
        ("[[stages]]", head.to_owned()),
        ("tasks", original.replace(tasks, "")),
        ("tasks", original.replace(tasks, "tasks = []")),
        ("tasks", original.replace(tasks, r#"tasks = [" "]"#)),
        ("tasks", original.replace(tasks, r#"tasks = ["A", "A"]"#)),
        (
            "tasks/missing.req",
            original.replace(tasks, r#"tasks = ["missing"]"#),
        ),
        (
            "first_phase",
            original.replacen(phase, r#"first_phase = "M7""#, 1),
        ),
        (
            "first_phase",
            original.replacen(phase, "first_phase = 0", 1),
        ),
        (
            "name",
            original.replace(r#"name = "identity""#, r#"name = """#),
        ),
        (
            "owner_crate",
            original.replace(r#"owner_crate = "fchem-gym""#, r#"owner_crate = " ""#),
        ),
    ] {
        assert_ne!(broken, original, "{field}");
        let ran = run(&broken);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(field), "{what}");
        envelopes.push(ran.line);
    }

    // The root phase is optional. The only stage here has its own phase and owner.
    let future_only = format!("{}[[stages]]{future}", head.replace(phase, ""));
    let ran = run(&future_only);
    assert_eq!(
        (ran.exit, ran.text("payload.verdict")),
        (0, Some("neither")),
        "{}",
        ran.line
    );
    assert_eq!(
        ran.text("payload.receipt.stages.0.outcome.kind"),
        Some("Absent")
    );
    assert_eq!(
        ran.text("payload.receipt.stages.0.outcome.crate_name"),
        Some("fchem-gym")
    );
    envelopes.push(ran.line);
    assert_valid(&envelopes);
}

#[test]
fn a_task_file_must_identify_the_declared_task() {
    let root = new_root("task-file");
    let path = root.join("data/journeys/j-b-01-network/tasks/TASK-J-B-01-01.req");
    let original = std::fs::read_to_string(&path).unwrap();
    let header = "(task TASK-J-B-01-01";
    assert!(original.contains(header));
    let mut envelopes = Vec::new();
    for text in [
        "   ".to_owned(),
        "; (task TASK-J-B-01-01\n".to_owned(),
        original.replace(header, "(task TASK-J-B-01-02"),
        original.replace(header, "(task TASK-J-B-01-010"),
        original.replace(header, "(other TASK-J-B-01-01"),
    ] {
        std::fs::write(&path, text).unwrap();
        let ran = journey(&root, "J-B-01", None);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{}",
            ran.line
        );
        assert_eq!(ran.payload(), &Value::Null);
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("tasks/TASK-J-B-01-01.req"), "{what}");
        envelopes.push(ran.line);
    }
    let spaced = original.replace(header, "( ; comment\n task ; another\n TASK-J-B-01-01");
    std::fs::write(path, spaced).unwrap();
    let ran = journey(&root, "J-B-01", None);
    assert_eq!((ran.exit, ran.text("payload.verdict")), (0, Some("green")));
    envelopes.push(ran.line);
    assert_valid(&envelopes);
}

#[test]
fn contradictory_budget_declarations_are_refused() {
    let network_toml = |root: &Path| root.join("data/journeys/j-b-01-network/journey.toml");
    let mut envelopes = Vec::new();

    // Authentic control: untouched J-B-01 runs cleanly with retries_charged = true.
    let control = journey(&new_root("budget-control"), "J-B-01", None);
    assert_eq!(control.exit, 0, "{}", control.line);
    assert_eq!(control.text("payload.verdict"), Some("green"));
    assert_eq!(
        control.payload().at("receipt.budget_used.retries_charged"),
        Some(&Value::Bool(true))
    );
    let (_, rest) = control.line.split_once(",\"receipt\":").unwrap();
    let (clean_receipt, _) = rest.split_once(",\"ratchet\":").unwrap();
    let clean_receipt = clean_receipt.to_owned();
    envelopes.push(control.line);

    // Boundary control: per_run == journey_total on all three dimensions stays accepted.
    let equal_root = new_root("budget-equal");
    let equal_toml = network_toml(&equal_root);
    edit(&equal_toml, "per_run_wall_s = 30", "per_run_wall_s = 120");
    edit(
        &equal_toml,
        "per_run_rss_mib = 1024",
        "per_run_rss_mib = 2048",
    );
    edit(&equal_toml, "per_run_cores = 1", "per_run_cores = 2");
    let equal = journey(&equal_root, "J-B-01", None);
    assert_eq!(equal.exit, 0, "{}", equal.line);
    assert_eq!(equal.text("payload.verdict"), Some("green"));
    envelopes.push(equal.line);

    // Mutated budget declarations: uncharged retries, per_run > journey_total on each dimension,
    // plus existing JourneySpec nonzero and RULE 1.1 enforcement.
    for (name, from, to, expected_word) in [
        (
            "retries-false",
            "retries_charged = true",
            "retries_charged = false",
            "retries_charged",
        ),
        (
            "wall-over-total",
            "per_run_wall_s = 30",
            "per_run_wall_s = 121",
            "per_run_wall_s",
        ),
        (
            "rss-over-total",
            "per_run_rss_mib = 1024",
            "per_run_rss_mib = 2049",
            "per_run_rss_mib",
        ),
        (
            "cores-over-total",
            "per_run_cores = 1",
            "per_run_cores = 3",
            "per_run_cores",
        ),
        (
            "zero-wall",
            "per_run_wall_s = 30",
            "per_run_wall_s = 0",
            "per_run_wall_s",
        ),
        (
            "over-rule-1-1",
            "journey_total_cores = 2",
            "journey_total_cores = 9",
            "RULE 1.1",
        ),
    ] {
        let root = new_root(&format!("budget-{name}"));
        edit(&network_toml(&root), from, to);
        let ran = journey(&root, "J-B-01", None);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{name}: {}",
            ran.line
        );
        assert_eq!(
            ran.envelope.get("claim_class"),
            Some(&Value::Text("Refused".to_owned())),
            "{name}"
        );
        assert_eq!(ran.envelope.get("payload"), Some(&Value::Null), "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains(expected_word), "{name}: {what}");
        envelopes.push(ran.line);
    }

    // A stored baseline receipt declaring retries_charged = false is refused as unclean.
    let base_root = new_root("budget-baseline-false");
    let ledger_dir = base_root.join("ledger/journeys/J-B-01");
    std::fs::create_dir_all(&ledger_dir).unwrap();
    let bad_baseline =
        clean_receipt.replacen("\"retries_charged\":true", "\"retries_charged\":false", 1);
    assert_ne!(bad_baseline, clean_receipt);
    std::fs::write(ledger_dir.join("baseline.json"), bad_baseline).unwrap();
    let base_ran = journey(&base_root, "J-B-01", None);
    assert_eq!(
        (base_ran.exit, base_ran.code()),
        (1, "FCHEM-IO-SCHEMA-INVALID"),
        "{}",
        base_ran.line
    );
    assert_eq!(base_ran.envelope.get("payload"), Some(&Value::Null));
    let what = base_ran.text("refusal.what").unwrap();
    assert!(what.contains("clean run"), "{what}");
    envelopes.push(base_ran.line);

    assert_valid(&envelopes);
}

#[test]
fn inv_wedge_06_nulls_and_foils_controls_are_enforced() {
    let dir = |root: &Path| root.join("data/journeys/j-b-01-network");
    let mut envelopes = Vec::new();

    let ok = journey(&new_root("wedge06-control"), "J-B-01", None);
    assert_eq!((ok.exit, ok.text("payload.verdict")), (0, Some("green")));
    envelopes.push(ok.line);

    // All-Indeterminate stages pass INV-WEDGE-06 without nulls/foils, then fail at execution.
    let indet_root = new_root("wedge06-indet");
    let indet_toml = dir(&indet_root).join("journey.toml");
    let indet_text = std::fs::read_to_string(&indet_toml)
        .unwrap()
        .replace("[\"NULL-0\", \"NULL-R\"]", "[]")
        .replace("foils = \"foils.toml\"\n", "")
        .replace("\"Refused(FCHEM-RUNG-OFF-PLATEAU)\", ", "")
        .replace("\"Indeterminate\", ", "")
        .replace("\"Evaluated\"", "\"Indeterminate\"");
    assert!(!indet_text.contains("\"Evaluated\"") && !indet_text.contains("\"Refused("));
    std::fs::write(&indet_toml, indet_text).unwrap();
    let indet = journey(&indet_root, "J-B-01", None);
    assert_eq!((indet.exit, indet.code()), (2, "FCHEM-GYM-JOURNEY-RED"));
    assert_eq!(indet.text("payload.verdict"), Some("red"));
    assert!(
        indet
            .text("refusal.what")
            .unwrap()
            .contains("Evaluated is outside the allowed set"),
        "{}",
        indet.line
    );
    envelopes.push(indet.line);

    let empty_foils = "schema_version = \"fchem.journey-foils.v1\"\njourney_id = \"J-B-01\"\n";
    for (name, file, from, to) in [
        (
            "empty-nulls",
            "journey.toml",
            "[\"NULL-0\", \"NULL-R\"]",
            "[]",
        ),
        (
            "missing-foils",
            "journey.toml",
            "foils = \"foils.toml\"\n",
            "",
        ),
        (
            "dangling-foils",
            "journey.toml",
            "foils = \"foils.toml\"",
            "foils = \"missing.toml\"",
        ),
        (
            "unmatched-null",
            "journey.toml",
            "\"NULL-R\"",
            "\"NULL-99\"",
        ),
        ("empty-foil-records", "foils.toml", "", empty_foils),
        ("repeated-ref", "journey.toml", "\"NULL-R\"", "\"NULL-0\""),
        (
            "wrong-foil-schema",
            "foils.toml",
            "fchem.journey-foils.v1",
            "fchem.journey-nulls.v1",
        ),
        (
            "wrong-null-schema",
            "nulls.toml",
            "fchem.journey-nulls.v1",
            "fchem.journey-nulls.v2",
        ),
        (
            "no-null-records",
            "nulls.toml",
            "",
            "schema_version = \"fchem.journey-nulls.v1\"\njourney_id = \"J-B-01\"\n",
        ),
        (
            "wrong-journey-foils",
            "foils.toml",
            "journey_id = \"J-B-01\"",
            "journey_id = \"J-A-01\"",
        ),
    ] {
        let root = new_root(&format!("wedge06-{name}"));
        let path = dir(&root).join(file);
        if from.is_empty() {
            std::fs::write(&path, to).unwrap();
        } else {
            edit(&path, from, to);
        }
        let ran = journey(&root, "J-B-01", None);
        assert_eq!(
            (ran.exit, ran.code()),
            (1, "FCHEM-IO-SCHEMA-INVALID"),
            "{name}: {}",
            ran.line
        );
        assert_eq!(ran.envelope.get("payload"), Some(&Value::Null), "{name}");
        let what = ran.text("refusal.what").unwrap();
        assert!(what.contains("INV-WEDGE-06"), "{name}: {what}");
        envelopes.push(ran.line);
    }
    assert_valid(&envelopes);
}

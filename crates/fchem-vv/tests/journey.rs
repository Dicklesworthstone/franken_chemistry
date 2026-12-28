//! BD-064.01–BD-064.06: journey types and outcome rules, `spec_hash` and receipts, reachability, the no-stub check
//! and the runner's rules (host class, cumulative budget, cancellation, the claims-row rule). One §56.0 JSON line per
//! case; the random arms log their seed (§56.0 rule 3; `FCHEM_SEED` overrides the default).
//!
//! What green does NOT prove: the stage adapters model a product path (they exercise real public operations so the
//! runner is tested end to end), that a stage stayed inside its memory or core caps (the envelope is cooperative at
//! M0), or that an exit cited a fresh receipt (INV-WEDGE-04 is the exit-record beads' check).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use fchem_runtime::Envelope;
use fchem_vv::harness::log::{LogLine, b3};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::invalidation::{Derivation, EventKind, EventRegister, InvalidationEvent};
use fchem_vv::journey::reach::{self, Consumed, Destination, StageTrace};
use fchem_vv::journey::receipt::{JourneyReceipt, Json};
use fchem_vv::journey::runner::{
    self, Attempt, Execution, HOST_UNQUALIFIED, HostClass, Library, RunConfig, StageContext,
    StageImpl, StageReport, Value,
};
use fchem_vv::journey::spec::{JourneyBudget, JourneySpec};
use fchem_vv::journey::{
    AllowedOutcome, Coverage, IntegrityStatus, Invalidation, JourneyStage, JourneyVerdict, Phase,
    RunOutcome, StageOutcome, StageVerdict, journey_verdict, judge_stage, no_stub, stages,
};
use support::{Log, Rng, base_seed, case_seed, seed_input};

const C1: &str = "FCHEM-DATA-ROLE-DESTINATION";
const C2: &str = "FCHEM-SUB-HOST-UNQUALIFIED";
const RANDOM_CASES: u64 = 200;

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../xtask/tests/fixtures/journeys/j-z-01-fixture")
}

fn stage(
    name: &str,
    owner: &str,
    inputs: &[&str],
    produces: &[&str],
    allowed: &[AllowedOutcome],
) -> JourneyStage {
    JourneyStage {
        name: name.into(),
        owner_crate: owner.into(),
        first_phase: Phase::M0,
        inputs: inputs.iter().map(|s| (*s).to_owned()).collect(),
        produces: produces.iter().map(|s| (*s).to_owned()).collect(),
        allowed: BTreeMap::from([(Phase::M0, allowed.to_vec())]),
        profile_refusals: BTreeMap::new(),
        known_answer: None,
    }
}

fn envelope(wall: Duration) -> Envelope {
    Envelope {
        mem_bytes: 1 << 30,
        cores: 1,
        wall,
    }
}

fn spec(stages: Vec<JourneyStage>, per_run: Duration, total: Duration) -> JourneySpec {
    JourneySpec {
        id: "J-Z-99".into(),
        flagship: "J-Z".into(),
        spec_hash: fs_blake3::hash_bytes(b"synthetic journey"),
        stages,
        tasks: Vec::new(),
        nulls: vec!["NULL-0".into()],
        foils: None,
        budget: JourneyBudget {
            per_run: envelope(per_run),
            journey_total: envelope(total),
            retries_charged: true,
        },
        cadence: "EveryMerge".into(),
        profiles: Vec::new(),
    }
}

fn config(host: HostClass) -> RunConfig {
    RunConfig {
        phase: Phase::M0,
        host,
        max_attempts: 3,
        claims_rows: BTreeSet::new(),
        invalidations: Vec::new(),
        events: fchem_vv::journey::invalidation::EventRegister::new(),
        git_rev: "unrecorded".into(),
        toolchain: "unrecorded".into(),
        crates_linked: BTreeSet::new(),
        profile: None,
        corpus: None,
        rights: None,
    }
}

fn input_bundle() -> Bundle {
    Bundle::from_files(BTreeMap::from([("in.txt".to_owned(), b"input".to_vec())])).expect("bundle")
}

fn evaluated(key: &str, krate: &str) -> StageReport {
    StageReport {
        outcome: StageOutcome::Evaluated,
        produced: vec![(key.into(), Value::Text("v".into()))],
        consumed: vec![Consumed {
            krate: krate.into(),
            operation: format!("{krate}::op"),
            into: Destination::Quantity(key.into()),
        }],
        spans: Vec::new(),
        colour: None,
        policy: None,
    }
}

struct Fixed(Execution, StageReport);

impl StageImpl for Fixed {
    fn execution(&self) -> Execution {
        self.0
    }
    fn run(&self, _ctx: &mut StageContext<'_>) -> Attempt {
        Attempt::Done(self.1.clone())
    }
}

struct Flaky {
    fails: u32,
    seen: AtomicU32,
    nap: Duration,
}

impl StageImpl for Flaky {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }
    fn run(&self, _ctx: &mut StageContext<'_>) -> Attempt {
        let n = self.seen.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(self.nap);
        if n < self.fails {
            Attempt::Transient(format!("attempt {n} lost its input"))
        } else {
            Attempt::Done(evaluated("x", "fchem-claim"))
        }
    }
}

struct Spinner;

impl StageImpl for Spinner {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }
    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        // Safety cap: 10 s of spinning means the deadline was never observed.
        for _ in 0..5_000 {
            if ctx.checkpoint.checkpoint().is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        Attempt::Done(evaluated("x", "fchem-claim"))
    }
}

fn outcomes() -> Vec<StageOutcome> {
    vec![
        StageOutcome::Evaluated,
        StageOutcome::Refused {
            code: C1.into(),
            decides: "role".into(),
        },
        StageOutcome::Refused {
            code: C2.into(),
            decides: "host".into(),
        },
        StageOutcome::Indeterminate {
            flipping: vec!["x".into()],
        },
        StageOutcome::Absent {
            crate_name: "fchem-arena".into(),
        },
        StageOutcome::Failed {
            error: "boom".into(),
        },
    ]
}

fn allowables() -> Vec<AllowedOutcome> {
    vec![
        AllowedOutcome::Evaluated,
        AllowedOutcome::Refused(C1.into()),
        AllowedOutcome::Refused(C2.into()),
        AllowedOutcome::Indeterminate,
    ]
}

fn case_line(bead: &str, stage: String, case: &str, ok: bool, t: Instant) -> LogLine {
    LogLine::check(bead, stage, t)
        .input("case", b3(case.as_bytes()))
        .outcome(if ok { "PASS" } else { "FAIL" })
}

#[test]
fn bd064_01_each_outcome_maps_to_green_red_or_neither() {
    let mut log = Log::new("bd064_01_outcomes.jsonl");
    let st = stage(
        "s",
        "fchem-packs",
        &[],
        &[],
        &[
            AllowedOutcome::Evaluated,
            AllowedOutcome::Refused(C1.into()),
        ],
    );
    let expected = ["green", "green", "red", "red", "neither", "red"];
    for (o, want) in outcomes().iter().zip(expected) {
        let t = Instant::now();
        let got = judge_stage(&st, Phase::M0, o, &[]);
        let ok = got.label() == want;
        assert!(
            ok,
            "outcome/{}: expected {want}, observed {got:?}",
            o.label()
        );
        log.push(case_line(
            "BD-064.01",
            format!("outcome/{}", o.label()),
            &format!("{o:?}"),
            ok,
            t,
        ));
    }
    // A registered invalidation event derives a refusal the file does not list (INV-WEDGE-03).
    let t = Instant::now();
    let inv = Invalidation {
        stage: "s".into(),
        event: "INV-EVT-1".into(),
        derives: AllowedOutcome::Refused(C2.into()),
        downgrade: None,
    };
    let derived = outcomes()[2].clone();
    assert_eq!(
        judge_stage(&st, Phase::M0, &derived, std::slice::from_ref(&inv)),
        StageVerdict::Green
    );
    let unsupported = Invalidation {
        derives: AllowedOutcome::Indeterminate,
        ..inv.clone()
    };
    assert!(matches!(
        judge_stage(&st, Phase::M0, &outcomes()[3], &[unsupported]),
        StageVerdict::Red(_)
    ));
    let other = Invalidation {
        stage: "other".into(),
        ..inv
    };
    assert!(matches!(
        judge_stage(&st, Phase::M0, &derived, &[other]),
        StageVerdict::Red(_)
    ));
    log.push(case_line(
        "BD-064.01",
        "outcome/invalidation-derived".into(),
        "inv",
        true,
        t,
    ));
    // Before first_phase a stage is Absent; at it, it runs.
    let t = Instant::now();
    let later = JourneyStage {
        first_phase: Phase::M1,
        ..st.clone()
    };
    assert_eq!(
        later.absent_at(Phase::M0),
        Some(StageOutcome::Absent {
            crate_name: "fchem-packs".into()
        })
    );
    assert_eq!(later.absent_at(Phase::M1), None);
    log.push(case_line(
        "BD-064.01",
        "outcome/absent-before-first-phase".into(),
        "absent",
        true,
        t,
    ));
    // Integrity Fail and a cancelled run are red; a coverage gap is not.
    let t = Instant::now();
    let green = vec![("s".to_owned(), StageVerdict::Green)];
    assert_eq!(
        journey_verdict(&green, &IntegrityStatus::Pass, &RunOutcome::Completed),
        JourneyVerdict::Green
    );
    assert!(matches!(
        journey_verdict(
            &green,
            &IntegrityStatus::Fail(vec!["x".into()]),
            &RunOutcome::Completed
        ),
        JourneyVerdict::Red(_)
    ));
    assert!(matches!(
        journey_verdict(
            &green,
            &IntegrityStatus::Pass,
            &RunOutcome::Cancelled("deadline".into())
        ),
        JourneyVerdict::Red(_)
    ));
    let only_absent = vec![("s".to_owned(), StageVerdict::Neither)];
    assert_eq!(
        journey_verdict(&only_absent, &IntegrityStatus::Pass, &RunOutcome::Completed),
        JourneyVerdict::Neither
    );
    let (mut receipt, _) = runner::run(
        &spec(
            vec![stage(
                "s",
                "t",
                &["in.txt"],
                &["x"],
                &[AllowedOutcome::Evaluated],
            )],
            Duration::from_secs(5),
            Duration::from_secs(10),
        ),
        &input_bundle(),
        &{
            let mut lib = Library::default();
            lib.register(
                "t",
                "s",
                Box::new(Fixed(Execution::InProcess, evaluated("x", "fchem-claim"))),
            );
            lib
        },
        &config(HostClass::MacosDev),
    );
    assert_eq!(receipt.verdict(), JourneyVerdict::Green);
    receipt.coverage = Coverage::Gap(vec!["later".into()]);
    assert_eq!(
        receipt.verdict(),
        JourneyVerdict::Green,
        "a coverage gap is never red"
    );
    receipt.integrity = IntegrityStatus::Fail(vec!["undeclared key".into()]);
    assert!(matches!(receipt.verdict(), JourneyVerdict::Red(_)));
    log.push(case_line(
        "BD-064.01",
        "outcome/integrity-and-coverage".into(),
        "integrity",
        true,
        t,
    ));
    log.finish();
}

#[test]
fn bd064_01_adding_an_allowed_outcome_never_turns_a_green_stage_red() {
    let mut log = Log::new("bd064_01_lattice.jsonl");
    let t = Instant::now();
    let all = allowables();
    let mut checked = 0u32;
    for mask in 0u32..(1 << all.len()) {
        let set: Vec<AllowedOutcome> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| mask >> i & 1 == 1)
            .map(|(_, a)| a.clone())
            .collect();
        let st = stage("s", "c", &[], &[], &set);
        for o in outcomes() {
            let before = judge_stage(&st, Phase::M0, &o, &[]);
            for extra in &all {
                let mut wider = set.clone();
                wider.push(extra.clone());
                let after = judge_stage(&stage("s", "c", &[], &[], &wider), Phase::M0, &o, &[]);
                assert!(
                    !(before == StageVerdict::Green && after != StageVerdict::Green),
                    "{o:?}: green under {set:?} but {after:?} after adding {extra:?}"
                );
                assert_eq!(
                    before == StageVerdict::Neither,
                    after == StageVerdict::Neither
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 16 * 6 * 4);
    log.push(
        case_line(
            "BD-064.01",
            "outcome/lattice-monotone".into(),
            "lattice 16x6x4",
            true,
            t,
        )
        .extra("cases", checked.to_string()),
    );
    log.finish();
}

fn random_tree(rng: &mut Rng) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let n = rng.inclusive(1, 12);
    while (files.len() as u64) < n {
        let depth = rng.inclusive(1, 3);
        let path: Vec<String> = (0..depth)
            .map(|_| {
                let len = rng.inclusive(1, 6);
                (0..len)
                    .map(|_| char::from(b'a' + u8::try_from(rng.below(26)).expect("26 < 256")))
                    .collect()
            })
            .collect();
        let path = path.join("/");
        // A file cannot also be a directory prefix of another file.
        if files.keys().any(|k: &String| {
            k.starts_with(&format!("{path}/")) || path.starts_with(&format!("{k}/"))
        }) {
            continue;
        }
        let len = usize::try_from(rng.below(64)).expect("small");
        files.insert(
            path,
            (0..len)
                .map(|_| u8::try_from(rng.below(256)).expect("byte"))
                .collect(),
        );
    }
    files
}

fn write_tree(root: &Path, files: &BTreeMap<String, Vec<u8>>, rng: &mut Rng) {
    let mut order: Vec<&String> = files.keys().collect();
    rng.shuffle(&mut order);
    for path in order {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
        std::fs::write(full, &files[path]).expect("write");
    }
}

#[test]
fn bd064_02_a_one_byte_edit_changes_spec_hash_and_the_encoding_is_strict() {
    let mut log = Log::new("bd064_02_spec_hash.jsonl");
    let bundle = Bundle::from_dir(&fixture_dir()).expect("fixture journey dir");
    let base = bundle.spec_hash();
    for (path, bytes) in bundle.files() {
        let t = Instant::now();
        let mut files = bundle.files().clone();
        let mut edited = bytes.clone();
        if edited.is_empty() {
            edited.push(b'x');
        } else {
            let mid = edited.len() / 2;
            edited[mid] ^= 1;
        }
        files.insert(path.clone(), edited);
        let changed = Bundle::from_files(files).expect("edited").spec_hash();
        assert_ne!(
            changed, base,
            "a one-byte edit to {path} left spec_hash unchanged"
        );
        log.push(
            LogLine::check("BD-064.02", format!("spec-hash/one-byte-edit/{path}"), t)
                .input("spec_hash", format!("b3:{}", base.to_hex()))
                .input("edited", format!("b3:{}", changed.to_hex())),
        );
    }
    let t = Instant::now();
    assert_eq!(Bundle::decode(&bundle.encode()).expect("decode"), bundle);
    assert_eq!(Bundle::from_hex(&bundle.to_hex()).expect("hex"), bundle);
    let mut bad_tag = bundle.encode();
    bad_tag[8] ^= 1;
    let mut trailing = bundle.encode();
    trailing.push(0);
    for (what, bytes) in [("tag", bad_tag), ("trailing", trailing)] {
        assert!(
            Bundle::decode(&bytes).is_err(),
            "decoded a bundle with a bad {what}"
        );
    }
    for path in ["../x", ".hidden", "a//b", "a/./b", "/abs"] {
        let files = BTreeMap::from([(path.to_owned(), b"x".to_vec())]);
        assert!(Bundle::from_files(files).is_err(), "accepted path {path:?}");
    }
    assert!(Bundle::from_hex("ABCD").is_err(), "upper-case hex accepted");
    log.push(
        LogLine::check("BD-064.02", "spec-hash/strict-encoding", t)
            .input("spec_hash", format!("b3:{}", base.to_hex())),
    );
    #[cfg(unix)]
    {
        let t = Instant::now();
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("bd064-symlink-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("mkdir");
        std::fs::write(dir.join("journey.toml"), b"x").expect("write");
        let link = dir.join("link.toml");
        if !link.exists() {
            std::os::unix::fs::symlink(dir.join("journey.toml"), &link).expect("symlink");
        }
        assert!(
            Bundle::from_dir(&dir).is_err(),
            "a symbolic link was hashed"
        );
        log.push(
            LogLine::check("BD-064.02", "spec-hash/symlink-refused", t)
                .input("dir", b3(dir.to_string_lossy().as_bytes())),
        );
    }
    log.finish();
}

#[test]
fn bd064_02_permuting_the_listing_never_changes_spec_hash() {
    let mut log = Log::new("bd064_02_listing.jsonl");
    let base = base_seed();
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd064-trees-{}", std::process::id()));
    for i in 0..RANDOM_CASES {
        let seed = case_seed(base, i);
        let t = Instant::now();
        let mut rng = Rng::new(seed);
        let files = random_tree(&mut rng);
        let mut shuffled: Vec<(String, Vec<u8>)> = files.clone().into_iter().collect();
        rng.shuffle(&mut shuffled);
        let reordered = Bundle::from_files(shuffled.into_iter().collect()).expect("tree");
        let hash = Bundle::from_files(files.clone()).expect("tree").spec_hash();
        assert_eq!(reordered.spec_hash(), hash, "seed {seed}: tree {files:?}");
        if i < 20 {
            let a = root.join(format!("{i}-a"));
            let b = root.join(format!("{i}-b"));
            write_tree(&a, &files, &mut rng);
            write_tree(&b, &files, &mut rng);
            let from_a = Bundle::from_dir(&a).expect("dir a").spec_hash();
            let from_b = Bundle::from_dir(&b).expect("dir b").spec_hash();
            assert!(
                from_a == hash && from_b == hash,
                "seed {seed}: on-disk order changed spec_hash; tree {files:?}"
            );
        }
        log.push(
            LogLine::check("BD-064.02", format!("spec-hash/listing-order/{i}"), t)
                .input("seed", seed_input(seed))
                .input("spec_hash", format!("b3:{}", hash.to_hex())),
        );
    }
    log.finish();
}

#[test]
fn bd064_01_the_runner_resolves_tasks_controls_and_retry_limits_in_the_bundle() {
    let mut log = Log::new("bd064_01_declarations.jsonl");
    let original = Bundle::from_dir(&fixture_dir()).expect("fixture");
    let captured = Bundle::decode(&original.encode()).unwrap();
    let control = JourneySpec::from_bundle(&captured).unwrap();
    assert_eq!(control.spec_hash, original.spec_hash());
    let journey = "journey.toml";
    let nulls = "nulls.toml";
    let foils = "foils.toml";
    let req = "tasks/TASK-J-Z-01-01.req";
    for (case, file, from, to, reason) in [
        (
            "fail-retry",
            journey,
            "retries_charged = true",
            "retries_charged = false",
            "retries_charged",
        ),
        (
            "fail-wall",
            journey,
            "per_run_wall_s = 60",
            "per_run_wall_s = 301",
            "per_run_wall_s",
        ),
        (
            "fail-memory",
            journey,
            "per_run_rss_mib = 1024",
            "per_run_rss_mib = 2049",
            "per_run_rss_mib",
        ),
        (
            "fail-cores",
            journey,
            "per_run_cores = 1",
            "per_run_cores = 3",
            "per_run_cores",
        ),
        (
            "fail-phase",
            journey,
            r#"first_phase = "M0""#,
            r#"first_phase = "M7""#,
            "first_phase",
        ),
        (
            "fail-owner",
            journey,
            r#"owner_crate = "fchem-arena""#,
            r#"owner_crate = " ""#,
            "owner_crate",
        ),
        ("fail-task", journey, r#"["TASK-J-Z-01-01"]"#, "[]", "tasks"),
        (
            "dangling",
            journey,
            "TASK-J-Z-01-01",
            "TASK-J-Z-01-02",
            "tasks/TASK-J-Z-01-02.req",
        ),
        (
            "displaced",
            req,
            "(task TASK-J-Z-01-01",
            "(task TASK-J-Z-01-02",
            req,
        ),
        ("fail-null", journey, r#"["NULL-0"]"#, "[]", "INV-WEDGE-06"),
        (
            "dangling-null",
            journey,
            "NULL-0",
            "NULL-missing",
            "INV-WEDGE-06",
        ),
        (
            "duplicate-null",
            journey,
            r#"["NULL-0"]"#,
            r#"["NULL-0","NULL-0"]"#,
            "INV-WEDGE-06",
        ),
        (
            "fail-foil",
            journey,
            "foils.toml",
            "missing.toml",
            "INV-WEDGE-06",
        ),
        (
            "fail-null-schema",
            nulls,
            "journey-nulls.v1",
            "journey-nulls.v2",
            "INV-WEDGE-06",
        ),
        (
            "fail-foil-schema",
            foils,
            "journey-foils.v1",
            "journey-nulls.v1",
            "INV-WEDGE-06",
        ),
        (
            "wrong-journey",
            foils,
            r#"journey_id = "J-Z-01""#,
            r#"journey_id = "J-Z-02""#,
            "INV-WEDGE-06",
        ),
        (
            "wrong-table",
            nulls,
            "[[null_arm]]",
            "[[foil]]",
            "INV-WEDGE-06",
        ),
    ] {
        let t = Instant::now();
        let mut files = captured.files().clone();
        let text = std::str::from_utf8(&files[file]).unwrap();
        let edited = text.replacen(from, to, 1);
        assert_ne!(text, edited, "{case}");
        files.insert(file.into(), edited.into_bytes());
        let bundle = Bundle::from_files(files).unwrap();
        let err = JourneySpec::from_bundle(&bundle).unwrap_err();
        assert!(err.0.contains(reason), "{case}: {err}");
        log.push(case_line(
            "BD-064.01",
            format!("bundle/{case}"),
            &bundle.to_hex(),
            true,
            t,
        ));
    }

    let t = Instant::now();
    let mut files = captured.files().clone();
    let text = std::str::from_utf8(&files[journey]).unwrap();
    let (head, _) = text.split_once("[[stages]]").unwrap();
    let header = head
        .replace("foils = \"foils.toml\"\n", "")
        .replace(r#"["NULL-0"]"#, "[]");
    files.insert(journey.into(), header.clone().into_bytes());
    let absent = Bundle::from_files(files.clone()).unwrap();
    assert!(
        JourneySpec::from_bundle(&absent)
            .unwrap_err()
            .0
            .contains("[[stages]]")
    );
    let indeterminate = format!(
        "{header}\n[[stages]]\nname = \"future\"\nowner_crate = \"fchem-arena\"\nfirst_phase = \"M1\"\nallowed = {{ M1 = [\"Indeterminate\"] }}\n"
    );
    files.insert(journey.into(), indeterminate.clone().into_bytes());
    let permitted = Bundle::from_files(files.clone()).unwrap();
    let parsed = JourneySpec::from_bundle(&permitted).unwrap();
    assert!(parsed.nulls.is_empty() && parsed.foils.is_none());
    let with_profile = indeterminate
        .replace("aliases = []", "aliases = []\nprofiles = [\"scope\"]")
        + "profile_refusals = { scope = { M1 = [\"Refused(FCHEM-DATA-ROLE-DESTINATION)\"] } }\n";
    files.insert(journey.into(), with_profile.into_bytes());
    let refused = Bundle::from_files(files).unwrap();
    let err = JourneySpec::from_bundle(&refused).unwrap_err();
    assert!(err.0.contains("INV-WEDGE-06"), "{err}");
    log.push(case_line(
        "BD-064.01",
        "bundle/profile".into(),
        &refused.to_hex(),
        true,
        t,
    ));
    log.finish();
}

fn fixture_receipt() -> JourneyReceipt {
    let bundle = Bundle::from_dir(&fixture_dir()).expect("fixture");
    let spec = JourneySpec::from_bundle(&bundle).expect("fixture journey.toml");
    runner::run(
        &spec,
        &bundle,
        &stages::library(),
        &config(HostClass::MacosDev),
    )
    .0
}

#[test]
fn bd064_02_receipts_round_trip_byte_identical_under_ledger_journeys() {
    let mut log = Log::new("bd064_02_receipt.jsonl");
    let t = Instant::now();
    let receipt = fixture_receipt();
    let text = receipt.render();
    assert_eq!(Json::parse(&text).expect("canonical json").render(), text);
    let back = JourneyReceipt::parse(&text).expect("receipt reads back");
    assert_eq!(back, receipt);
    assert_eq!(back.render(), text, "round trip is not byte-identical");
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bd064-ledger-{}", std::process::id()));
    let path = receipt.write(&root).expect("write receipt");
    assert!(
        path.starts_with(root.join("ledger/journeys/J-Z-01")),
        "{}",
        path.display()
    );
    assert_eq!(std::fs::read_to_string(&path).expect("read"), text);
    log.push(
        LogLine::check("BD-064.02", "receipt/round-trip", t)
            .journey("J-Z-01", "fchem-vv")
            .outcome("Evaluated")
            .input("spec_hash", format!("b3:{}", receipt.spec_hash))
            .input("receipt", b3(text.as_bytes())),
    );
    let t = Instant::now();
    for bad in [
        "{\"a\":1,\"a\":2}",
        "[1.5]",
        "[01]",
        "[-1]",
        "{} x",
        "\"\u{1}\"",
        "{\"a\":1,}",
    ] {
        assert!(Json::parse(bad).is_err(), "accepted {bad:?}");
    }
    let lying = text.replacen(
        "\"colour\":\"green\",\"reasons\":[]}",
        "\"colour\":\"red\",\"reasons\":[]}",
        1,
    );
    assert_ne!(lying, text, "the fixture verdict is green");
    assert!(
        JourneyReceipt::parse(&lying).is_err(),
        "a stored verdict that disagrees was accepted"
    );
    log.push(
        LogLine::check("BD-064.02", "receipt/strict-reader", t)
            .input("receipt", b3(text.as_bytes())),
    );
    log.finish();
}

fn trace(
    stage: &str,
    declared: &[&str],
    produced: &[&str],
    refusal: Option<&str>,
    consumed: Vec<Consumed>,
) -> StageTrace {
    StageTrace {
        stage: stage.into(),
        declared: declared.iter().map(|s| (*s).to_owned()).collect(),
        produced: produced.iter().map(|s| (*s).to_owned()).collect(),
        refusal: refusal.map(str::to_owned),
        consumed,
        spans: Vec::new(),
    }
}

fn consumed(krate: &str, into: Destination) -> Consumed {
    Consumed {
        krate: krate.into(),
        operation: format!("{krate}::op"),
        into,
    }
}

#[test]
fn bd064_04_only_consumed_public_operation_outputs_count() {
    let mut log = Log::new("bd064_04_reach.jsonl");
    let t = Instant::now();
    let mut spanned = trace(
        "a",
        &["k"],
        &["k"],
        None,
        vec![consumed("fchem-claim", Destination::Quantity("k".into()))],
    );
    spanned.spans = vec!["fchem-admit".into()];
    let undeclared = trace(
        "b",
        &["k2"],
        &["other"],
        None,
        vec![consumed(
            "fchem-specimen",
            Destination::Quantity("other".into()),
        )],
    );
    let wrong_code = trace(
        "c",
        &[],
        &[],
        Some(C1),
        vec![consumed(
            "fchem-formulation",
            Destination::Refusal(C2.into()),
        )],
    );
    let refused = trace(
        "d",
        &[],
        &[],
        Some(C1),
        vec![consumed("fchem-packs", Destination::Refusal(C1.into()))],
    );
    let got = reach::crates_exercised(&[spanned, undeclared, wrong_code, refused]);
    let want: BTreeSet<String> = ["fchem-claim", "fchem-packs"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        got, want,
        "span-only, undeclared-key and wrong-code crates must not count"
    );
    let receipt = fixture_receipt();
    assert_eq!(
        receipt.crates_exercised, want,
        "the fixture exercises claim and packs only"
    );
    log.push(
        LogLine::check("BD-064.04", "reach/unit", t)
            .input("case", b3(format!("{got:?}").as_bytes()))
            .extra("journey_id", "\"J-Z-01\"".into()),
    );
    log.finish();
}

#[test]
fn bd064_04_spans_and_links_never_change_crates_exercised() {
    let mut log = Log::new("bd064_04_property.jsonl");
    let base = base_seed();
    let crates = [
        "fchem-formulation",
        "fchem-specimen",
        "fchem-claim",
        "fchem-admit",
        "fchem-packs",
        "fchem-runtime",
    ];
    let keys = ["k0", "k1", "k2", "k3"];
    for i in 0..RANDOM_CASES {
        let seed = case_seed(base, i);
        let t = Instant::now();
        let mut rng = Rng::new(seed);
        let pick = |rng: &mut Rng, items: &[&'static str]| {
            items[usize::try_from(rng.below(items.len() as u64)).expect("idx")]
        };
        let mut traces = Vec::new();
        for s in 0..rng.inclusive(1, 5) {
            let declared: Vec<&str> = keys.iter().copied().filter(|_| rng.below(2) == 0).collect();
            let produced: Vec<&str> = keys.iter().copied().filter(|_| rng.below(2) == 0).collect();
            let refusal = (rng.below(3) == 0).then_some(C1);
            let consumed_list = (0..rng.below(4))
                .map(|_| {
                    let krate = pick(&mut rng, &crates);
                    let into = if rng.below(2) == 0 {
                        Destination::Quantity(pick(&mut rng, &keys).into())
                    } else {
                        Destination::Refusal(if rng.below(2) == 0 { C1 } else { C2 }.into())
                    };
                    consumed(krate, into)
                })
                .collect();
            traces.push(trace(
                &format!("s{s}"),
                &declared,
                &produced,
                refusal,
                consumed_list,
            ));
        }
        let got = reach::crates_exercised(&traces);
        let oracle: BTreeSet<String> = traces
            .iter()
            .flat_map(|tr| {
                tr.consumed.iter().filter_map(move |c| {
                    let ok = match &c.into {
                        Destination::Quantity(k) => {
                            tr.declared.contains(k) && tr.produced.contains(k)
                        }
                        Destination::Refusal(code) => tr.refusal.as_ref() == Some(code),
                    };
                    ok.then(|| c.krate.clone())
                })
            })
            .collect();
        assert_eq!(got, oracle, "seed {seed}: graph {traces:?}");
        let mut noisy = traces.clone();
        for tr in &mut noisy {
            tr.spans = crates.iter().map(|c| (*c).to_owned()).collect();
        }
        assert_eq!(
            reach::crates_exercised(&noisy),
            got,
            "seed {seed}: spans changed the set"
        );
        log.push(
            LogLine::check("BD-064.04", format!("reach/property/{i}"), t)
                .input("seed", seed_input(seed))
                .extra("exercised", got.len().to_string()),
        );
    }
    log.finish();
}

#[test]
fn bd064_05_a_stage_that_returns_only_its_inputs_fails() {
    let mut log = Log::new("bd064_05_no_stub.jsonl");
    let t = Instant::now();
    let inputs = vec!["a".to_owned(), "b".to_owned()];
    assert!(no_stub::check("stub", &inputs, &["a".to_owned()]).is_err());
    assert!(no_stub::check("empty", &inputs, &[]).is_err());
    assert!(no_stub::check("new", &inputs, &["a".to_owned(), "c".to_owned()]).is_ok());
    assert!(no_stub::check("refused", &inputs, &no_stub::observables(&[], Some(C1))).is_ok());
    log.push(
        LogLine::check("BD-064.05", "no-stub/unit", t)
            .input("case", b3(b"stub, empty, new, refused")),
    );
    let base = base_seed();
    for i in 0..RANDOM_CASES {
        let seed = case_seed(base, i);
        let t = Instant::now();
        let mut rng = Rng::new(seed);
        let inputs: Vec<String> = (0..rng.inclusive(0, 4)).map(|k| format!("in{k}")).collect();
        let mut produced: Vec<String> = inputs
            .iter()
            .filter(|_| rng.below(2) == 0)
            .cloned()
            .collect();
        produced.push(format!("new{}", rng.below(1000)));
        assert!(
            no_stub::check("s", &inputs, &produced).is_ok(),
            "seed {seed}: {inputs:?} / {produced:?}"
        );
        produced.push(format!("more{}", rng.below(1000)));
        assert!(
            no_stub::check("s", &inputs, &produced).is_ok(),
            "seed {seed}: adding a produced quantity failed a passing stage: {inputs:?} / {produced:?}"
        );
        log.push(
            LogLine::check("BD-064.05", format!("no-stub/property/{i}"), t)
                .input("seed", seed_input(seed)),
        );
    }
    log.finish();
}

fn one_stage_run(
    imp: Box<dyn StageImpl>,
    allowed: &[AllowedOutcome],
    cfg: &RunConfig,
    per_run: Duration,
) -> JourneyReceipt {
    let mut lib = Library::default();
    lib.register("fchem-claim", "s", imp);
    let sp = spec(
        vec![
            stage("s", "fchem-claim", &["in.txt"], &["x"], allowed),
            stage(
                "after",
                "fchem-claim",
                &["in.txt"],
                &["y"],
                &[AllowedOutcome::Evaluated],
            ),
        ],
        per_run,
        Duration::from_secs(30),
    );
    runner::run(&sp, &input_bundle(), &lib, cfg).0
}

#[test]
fn denial_evidence_is_allowed_but_a_refusal_cannot_carry_a_claim() {
    let policy = format!("b3:{}", "a".repeat(64));
    for (colour, grant) in [
        (None, None),
        (Some("Estimated".to_owned()), None),
        (None, Some(policy.clone())),
    ] {
        let clean = colour.is_none() && grant.is_none();
        let stage = StageReport {
            outcome: StageOutcome::Refused {
                code: C1.into(),
                decides: "check the destination".into(),
            },
            produced: vec![("x".into(), Value::Text(policy.clone()))],
            consumed: Vec::new(),
            spans: Vec::new(),
            colour,
            policy: grant,
        };
        let receipt = one_stage_run(
            Box::new(Fixed(Execution::InProcess, stage)),
            &[AllowedOutcome::Refused(C1.into())],
            &config(HostClass::MacosDev),
            Duration::from_secs(5),
        );
        let record = &receipt.stages[0];
        assert_eq!(record.produced[0].value.as_ref(), Some(&policy));
        if clean {
            assert_eq!(record.verdict, StageVerdict::Green);
        } else {
            assert!(
                matches!(&record.verdict, StageVerdict::Red(why) if why.contains("without an evaluation"))
            );
        }
    }
}

/// The object at `path` in a receipt's `resources` (a number selects an array item).
fn at<'a>(mut j: &'a mut Json, path: &[&str]) -> &'a mut BTreeMap<String, Json> {
    for key in path {
        j = match j {
            Json::Obj(m) => m.get_mut(*key).expect("key"),
            Json::Arr(a) => &mut a[key.parse::<usize>().expect("index")],
            other => panic!("`{key}` in {other:?}"),
        };
    }
    match j {
        Json::Obj(m) => m,
        other => panic!("not an object: {other:?}"),
    }
}

/// BD-075.07, check 3: the receipt holds the run's `ResourceContract`, a charge in each currency and every attempt on
/// one lineage. A receipt that lacks one of them, or that states another figure, is refused and the field is named.
#[test]
fn bd075_07_a_receipt_accounts_for_its_contract_every_currency_and_every_attempt() {
    let mut log = Log::new("bd075_07_resources.jsonl");
    let t = Instant::now();
    let flaky = |fails| {
        Box::new(Flaky {
            fails,
            seen: AtomicU32::new(0),
            nap: Duration::from_millis(5),
        })
    };
    let ok = [AllowedOutcome::Evaluated];
    let cfg = config(HostClass::MacosDev);
    let r = one_stage_run(flaky(2), &ok, &cfg, Duration::from_secs(5));
    assert_eq!(r.check_resources(), Ok(()));
    assert_eq!(JourneyReceipt::parse(&r.render()).as_ref(), Ok(&r));
    let mut resources = r.resources.clone().expect("resources");
    // Two transient failures and the attempt that succeeded, all on the lineage the spec hash names. Before
    // BD-075.07 each attempt was a new lineage, so each would have been a first attempt.
    let attempts: Vec<(Json, Json)> = ["0", "1", "2"]
        .iter()
        .map(|i| {
            let a = at(&mut resources, &["attempts", i]);
            (a["kind"].clone(), a["outcome"].clone())
        })
        .collect();
    let word = |s: &str| Json::Str(s.into());
    assert_eq!(
        attempts,
        [
            (word("first"), word("failed")),
            (word("retry"), word("failed")),
            (word("retry"), word("completed")),
        ]
    );
    let lineage = &at(&mut resources, &["contract"])["lineage"];
    assert_eq!(*lineage, word(&format!("b3:{}", r.spec_hash)));
    let units = &at(&mut resources, &["charges", "campaign_budget"])["value"];
    assert_eq!(*units, Json::Int(3), "each attempt costs one unit");

    type Plant = Box<dyn Fn(&mut JourneyReceipt)>;
    let edit = |f: fn(&mut Json)| -> Plant {
        Box::new(move |r| f(r.resources.as_mut().expect("resources")))
    };
    let mut plants: Vec<(String, Plant)> = vec![
        (
            "no ResourceContract".into(),
            Box::new(|r| r.resources = None),
        ),
        (
            "missing `contract`".into(),
            edit(|j| drop(at(j, &[]).remove("contract"))),
        ),
        (
            "not the run's spec_hash".into(),
            edit(|j| {
                at(j, &["contract"]).insert("lineage".into(), Json::Str("b3:00".into()));
            }),
        ),
        (
            "made 3 attempts and 2 are charged".into(),
            edit(|j| match at(j, &[]).get_mut("attempts") {
                Some(Json::Arr(a)) => drop(a.pop()),
                other => panic!("{other:?}"),
            }),
        ),
        (
            "attempt 2 of stage `s` is charged as `first`".into(),
            edit(|j| {
                at(j, &["attempts", "1"]).insert("kind".into(), Json::Str("first".into()));
            }),
        ),
        (
            "retried after a completed attempt".into(),
            edit(|j| {
                at(j, &["attempts", "0"]).insert("outcome".into(), Json::Str("completed".into()));
            }),
        ),
        (
            "elapsed wall charged 1 ticks".into(),
            edit(|j| {
                at(j, &["charges", "elapsed_wall"]).insert("value".into(), Json::Int(1));
            }),
        ),
        (
            "`budget_used` says".into(),
            Box::new(|r| r.budget_used.wall_ms += 1),
        ),
    ];
    for currency in fchem_runtime::Currency::ALL {
        plants.push((
            format!("charge `{}`: missing", currency.name()),
            Box::new(move |r| {
                let j = r.resources.as_mut().expect("resources");
                at(j, &["charges"]).remove(currency.name());
            }),
        ));
    }
    for (named, plant) in &plants {
        let mut bad = r.clone();
        plant(&mut bad);
        let why = bad.check_resources().expect_err(named);
        assert!(
            why.contains(named.as_str()),
            "wanted `{named}`, got `{why}`"
        );
        // The reader refuses it too. An older receipt has no `resources` at all, and that one still reads back.
        let back = JourneyReceipt::parse(&bad.render());
        match bad.resources {
            Some(_) => assert_eq!(back, Err(why)),
            None => assert_eq!(back.as_ref(), Ok(&bad)),
        }
    }
    // A cancelled attempt and a refused stage are charged too.
    let r = one_stage_run(Box::new(Spinner), &ok, &cfg, Duration::from_millis(50));
    assert_eq!(r.check_resources(), Ok(()));
    let mut resources = r.resources.clone().expect("resources");
    let a = at(&mut resources, &["attempts", "0"]);
    assert_eq!(a["outcome"], word("cancelled"));
    log.push(
        LogLine::check("BD-075.07", "g-wedge-00/interop/3/planted", t)
            .input("receipt", b3(r.render().as_bytes()))
            .extra("planted", plants.len().to_string()),
    );
    log.finish();
}

#[test]
fn bd064_06_direct_host_construction_cannot_assert_a_hard_boundary() {
    let mut log = Log::new("bd064_06_direct_host.jsonl");
    for name in ["", "macos-dev", "unlisted-host"] {
        let host = HostClass::Qualified(name.to_owned());
        let parsed = HostClass::parse(&format!("qualified:{name}"));
        assert_eq!(host.label(), parsed.label());
        assert!(host.label().starts_with("unqualified:"));
        for execution in [
            Execution::Worker,
            Execution::ChildProcess,
            Execution::InProcess,
        ] {
            let t = Instant::now();
            let receipt = one_stage_run(
                Box::new(Fixed(execution, evaluated("x", "fchem-claim"))),
                &[AllowedOutcome::Evaluated],
                &config(host.clone()),
                Duration::from_secs(5),
            );
            assert_eq!(receipt.host, parsed.label());
            assert!(receipt.execution.contains("in-process stages only"));
            let stage = &receipt.stages[0];
            if execution == Execution::InProcess {
                assert_eq!(stage.attempts, 1);
                assert_eq!(stage.outcome, StageOutcome::Evaluated);
            } else {
                assert_eq!(stage.attempts, 0);
                assert!(stage.produced.is_empty());
                assert_eq!(stage.outcome.refusal(), Some(HOST_UNQUALIFIED));
            }
            log.push(
                LogLine::check("BD-064.06", "s", t)
                    .journey("J-Z-99", "fchem-claim")
                    .outcome(stage.outcome.label())
                    .refusal(stage.outcome.refusal())
                    .input("host", b3(receipt.host.as_bytes()))
                    .input("execution", b3(stage.execution.as_bytes())),
            );
        }
    }
    log.finish();
}

#[test]
fn bd064_06_runner_rules_host_budget_cancel_and_claims_rows() {
    let mut log = Log::new("bd064_06_runner.jsonl");
    let ok = [AllowedOutcome::Evaluated];
    // Host class: a worker stage on macos-dev and on an unqualified host refuses FCHEM-SUB-HOST-UNQUALIFIED.
    for host in [
        HostClass::MacosDev,
        HostClass::parse("qualified:any-class"),
        HostClass::parse(""),
    ] {
        let t = Instant::now();
        assert!(
            !matches!(host, HostClass::Qualified(_)),
            "no host class is qualified at M0"
        );
        let r = one_stage_run(
            Box::new(Fixed(Execution::Worker, evaluated("x", "fchem-claim"))),
            &ok,
            &config(host.clone()),
            Duration::from_secs(5),
        );
        let s = &r.stages[0];
        assert_eq!(s.outcome.refusal(), Some(HOST_UNQUALIFIED), "{host:?}");
        assert!(matches!(s.verdict, StageVerdict::Red(_)));
        assert!(r.execution.contains("in-process stages only"));
        log.push(
            LogLine::check("BD-064.06", "s", t)
                .journey("J-Z-99", "fchem-claim")
                .outcome("Refused")
                .refusal(Some(HOST_UNQUALIFIED))
                .input("host", b3(host.label().as_bytes())),
        );
    }
    // Retries are charged cumulatively.
    let t = Instant::now();
    let nap = Duration::from_millis(20);
    let r = one_stage_run(
        Box::new(Flaky {
            fails: 2,
            seen: AtomicU32::new(0),
            nap,
        }),
        &ok,
        &config(HostClass::MacosDev),
        Duration::from_secs(5),
    );
    let s = &r.stages[0];
    assert_eq!(
        (s.attempts, s.verdict.clone()),
        (3, StageVerdict::Green),
        "{s:?}"
    );
    assert!(
        s.charged_ms >= 60,
        "three 20 ms attempts charged {} ms",
        s.charged_ms
    );
    assert!(r.budget_used.attempts >= 3 && r.budget_used.wall_ms >= s.charged_ms);
    log.push(
        LogLine::check("BD-064.06", "s", t)
            .journey("J-Z-99", "fchem-claim")
            .outcome("Evaluated")
            .input("case", b3(b"flaky x3"))
            .extra("attempts", s.attempts.to_string())
            .extra("charged_ms", s.charged_ms.to_string()),
    );
    // A cancelled run drains, writes its receipt and is red.
    let t = Instant::now();
    let r = one_stage_run(
        Box::new(Spinner),
        &ok,
        &config(HostClass::MacosDev),
        Duration::from_millis(100),
    );
    assert!(
        matches!(r.run_outcome, RunOutcome::Cancelled(_)),
        "{:?}",
        r.run_outcome
    );
    assert!(
        matches!(r.stages[1].outcome, StageOutcome::Failed { .. }),
        "later stages are not run"
    );
    assert!(matches!(r.verdict(), JourneyVerdict::Red(_)));
    assert_eq!(
        JourneyReceipt::parse(&r.render()).expect("cancelled receipt reads back"),
        r
    );
    log.push(
        LogLine::check("BD-064.06", "s", t)
            .journey("J-Z-99", "fchem-claim")
            .outcome("Failed")
            .input("receipt", b3(r.render().as_bytes())),
    );
    // Cancellation does not turn a stage before its first phase into a failed one: it stays `Absent` (neither, a
    // coverage gap), so the ceiling check finds nothing to say about it.
    let t = Instant::now();
    let mut lib = Library::default();
    lib.register("fchem-claim", "s", Box::new(Spinner));
    let mut later = stage("later", "fchem-claim", &["in.txt"], &["z"], &ok);
    later.first_phase = Phase::M1;
    later.allowed = BTreeMap::from([(Phase::M1, ok.to_vec())]);
    let sp = spec(
        vec![
            stage("s", "fchem-claim", &["in.txt"], &["x"], &ok),
            stage("after", "fchem-claim", &["in.txt"], &["y"], &ok),
            later,
        ],
        Duration::from_millis(100),
        Duration::from_secs(30),
    );
    let r = runner::run(&sp, &input_bundle(), &lib, &config(HostClass::MacosDev)).0;
    assert!(matches!(r.run_outcome, RunOutcome::Cancelled(_)));
    assert!(matches!(r.stages[1].outcome, StageOutcome::Failed { .. }));
    assert!(
        matches!(r.stages[2].outcome, StageOutcome::Absent { .. })
            && r.stages[2].verdict == StageVerdict::Neither,
        "{:?}",
        r.stages[2]
    );
    assert_eq!(r.coverage, Coverage::Gap(vec!["later".into()]));
    assert!(
        fchem_vv::journey::ceiling::check(&sp, &r).is_empty(),
        "{:?}",
        fchem_vv::journey::ceiling::check(&sp, &r)
    );
    log.push(
        LogLine::check("BD-064.06", "s", t)
            .journey("J-Z-99", "fchem-claim")
            .outcome("Absent")
            .input("receipt", b3(r.render().as_bytes())),
    );
    // A number with no fchem-claims.json row is withheld and the stage is red; with a row it prints.
    let number = |row: Option<&str>| StageReport {
        outcome: StageOutcome::Evaluated,
        produced: vec![(
            "x".into(),
            Value::Number {
                text: "0.5".into(),
                claims_row: row.map(str::to_owned),
            },
        )],
        consumed: Vec::new(),
        spans: Vec::new(),
        colour: None,
        policy: None,
    };
    for (row, registered) in [
        (None, false),
        (Some("family/image/qoi"), false),
        (Some("family/image/qoi"), true),
    ] {
        let t = Instant::now();
        let mut cfg = config(HostClass::MacosDev);
        if registered {
            cfg.claims_rows.insert("family/image/qoi".into());
        }
        let r = one_stage_run(
            Box::new(Fixed(Execution::InProcess, number(row))),
            &ok,
            &cfg,
            Duration::from_secs(5),
        );
        let s = &r.stages[0];
        assert_eq!(
            s.produced[0].value.is_some(),
            registered,
            "{row:?} registered={registered}"
        );
        assert_eq!(r.properties.contains_key("x"), registered);
        assert_eq!(
            matches!(s.verdict, StageVerdict::Red(_)),
            !registered,
            "{:?}",
            s.verdict
        );
        log.push(
            LogLine::check("BD-064.06", "s", t)
                .journey("J-Z-99", "fchem-claim")
                .outcome("Evaluated")
                .input("case", b3(format!("{row:?}/{registered}").as_bytes()))
                .extra("printed", registered.to_string()),
        );
    }
    // No implementation, and an undeclared produced key, are red.
    let t = Instant::now();
    let sp = spec(
        vec![stage("s", "fchem-admit", &["in.txt"], &["x"], &ok)],
        Duration::from_secs(5),
        Duration::from_secs(10),
    );
    let r = runner::run(
        &sp,
        &input_bundle(),
        &Library::default(),
        &config(HostClass::MacosDev),
    )
    .0;
    assert!(matches!(r.stages[0].outcome, StageOutcome::Failed { .. }));
    let r = one_stage_run(
        Box::new(Fixed(
            Execution::InProcess,
            evaluated("undeclared", "fchem-claim"),
        )),
        &ok,
        &config(HostClass::MacosDev),
        Duration::from_secs(5),
    );
    assert!(
        matches!(r.integrity, IntegrityStatus::Fail(_))
            && matches!(r.verdict(), JourneyVerdict::Red(_))
    );
    log.push(
        LogLine::check("BD-064.06", "s", t)
            .journey("J-Z-99", "fchem-admit")
            .outcome("Failed")
            .input("case", b3(b"no implementation; undeclared key")),
    );
    log.finish();
}

#[test]
fn withdrawn_consumer_cites_only_producers_event_and_falls_back_when_uncited() {
    let code = "FCHEM-CLM-NO-ADMISSION";
    let mut events = EventRegister::new();
    let offer = |register: &mut EventRegister, rationale: &str| {
        let event = InvalidationEvent {
            version: 1,
            kind: EventKind::Revocation,
            target: b3(b"input"),
            superseded: None,
            author: "card-maintainer".into(),
            reviewer: "admission-reviewer".into(),
            rationale: rationale.into(),
            derives: Derivation::Refuse(code.into()),
        };
        register.offer(&event.encode()).expect("registered event")
    };
    let event_a = offer(&mut events, "first revocation");
    let event_b = offer(&mut events, "second revocation");
    assert_ne!(event_a, event_b);

    let inv = |stage_name: &str, event: &str| Invalidation {
        stage: stage_name.into(),
        event: event.into(),
        derives: AllowedOutcome::Refused(code.into()),
        downgrade: None,
    };
    let mut cfg = config(HostClass::MacosDev);
    cfg.events = events;
    // Place event A ahead of event B while both derive the same refusal code for the producer.
    cfg.invalidations = vec![
        inv("producer", &event_a),
        inv("producer", &event_b),
        inv("consumer", &event_a),
        inv("consumer", &event_b),
    ];

    let ok = [AllowedOutcome::Evaluated];
    let sp = spec(
        vec![
            stage("producer", "fchem-claim", &["in.txt"], &["x"], &ok),
            stage("consumer", "fchem-claim", &["x"], &["y"], &ok),
        ],
        Duration::from_secs(5),
        Duration::from_secs(10),
    );
    let run_with = |decides: String| {
        let mut lib = Library::default();
        lib.register(
            "fchem-claim",
            "producer",
            Box::new(Fixed(
                Execution::InProcess,
                StageReport {
                    outcome: StageOutcome::Refused {
                        code: code.into(),
                        decides,
                    },
                    produced: Vec::new(),
                    consumed: Vec::new(),
                    spans: Vec::new(),
                    colour: None,
                    policy: None,
                },
            )),
        );
        lib.register(
            "fchem-claim",
            "consumer",
            Box::new(Fixed(Execution::InProcess, evaluated("y", "fchem-claim"))),
        );
        runner::run(&sp, &input_bundle(), &lib, &cfg).0
    };

    // Producer explicitly cites event B only: consumer must not run and must cite B, not A.
    let cited = run_with(format!(
        "withdrawn under registered invalidation event {event_b}"
    ));
    let consumer = &cited.stages[1];
    assert_eq!(consumer.name, "consumer");
    assert_eq!(consumer.attempts, 0);
    assert!(consumer.produced.is_empty());
    match &consumer.outcome {
        StageOutcome::Refused { code: got, decides } => {
            assert_eq!(got, code);
            assert!(
                decides.contains("withdrawn with its load-bearing input")
                    && decides.contains(&event_b)
                    && !decides.contains(&event_a),
                "expected consumer to cite only {event_b}, not {event_a}: {decides}"
            );
        }
        other => panic!("expected Refused({code}), observed {other:?}"),
    }

    // Control: producer omits event citation -> ordinary refusal fallback without any event id.
    let uncited = run_with("evidence changed".into());
    let fallback = &uncited.stages[1];
    assert_eq!(fallback.name, "consumer");
    assert_eq!(fallback.attempts, 0);
    assert!(fallback.produced.is_empty());
    match &fallback.outcome {
        StageOutcome::Refused { code: got, decides } => {
            assert_eq!(got, code);
            assert!(
                decides.starts_with("not run: ")
                    && decides.contains("stage `producer`")
                    && !decides.contains(&event_a)
                    && !decides.contains(&event_b),
                "expected ordinary refusal fallback without fabricated event: {decides}"
            );
        }
        other => panic!("expected Refused({code}), observed {other:?}"),
    }
}

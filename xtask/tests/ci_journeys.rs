//! BD-068.01: the journeys step of `cargo xtask ci` (plan §37.0, §37.3, §47.5; D-002; INV-WEDGE-03).
//!
//! The registered arms of the `journeys` check (`xtask::ci::registry`): receipts the step must call red (integrity
//! `fail`, a cancelled run, a `Failed` stage, an outcome outside the allowed set, a red stage or journey verdict, a
//! refusal with no registered event behind it while integrity fails) and receipts it must not (an `Absent` stage, an
//! allowed refusal, a refusal a registered event derives while integrity passes). The lane tests run the step through
//! `run_lane` on this repository's journeys tree with a planted `/bin/sh` stand-in for `xtask journey run`: a red receipt
//! fails the lane naming the journey and the stage; a receipt that is not red passes it. Every log line passes
//! `check-log`'s reader.
//!
//! Green does NOT prove that a real journey run is green (BD-027.07 runs `cargo xtask ci` on a real candidate), or
//! anything about a formulation.

mod ci_support;

use std::collections::BTreeMap;

use ci_support::{assert_report_lines, fake_cargo, lane, receipt_json, repo_root, scratch, script};
use xtask::ci::journeys::{classify, every_merge};
use xtask::ci::lanes::Lane;
use xtask::ci::registry::{Kind, REGISTRY};
use xtask::ci::run::run_lane;
use xtask::journey::schema::{
    AllowedOutcome, Cadence, JourneyBudget, JourneySpec, JourneyStage, Phase,
};
use xtask::json::parse_json;

const OFF_PLATEAU: &str = "FCHEM-RUNG-OFF-PLATEAU";
const NO_ADMISSION: &str = "FCHEM-CLM-NO-ADMISSION";
const EVENT: &str =
    "fchem:invalidation:0000000000000000000000000000000000000000000000000000000000000000";

fn stage(name: &str, first: Phase, allowed: Vec<AllowedOutcome>) -> JourneyStage {
    JourneyStage {
        name: name.into(),
        owner_crate: "fchem-vv".into(),
        first_phase: first,
        inputs: Vec::new(),
        produces: Vec::new(),
        allowed: BTreeMap::from([(first, allowed)]),
        known_answer: None,
    }
}

fn spec() -> JourneySpec {
    JourneySpec {
        schema_version: "1".into(),
        id: "J-Z-09".into(),
        aliases: Vec::new(),
        flagship: "fixture".into(),
        first_phase: Some(Phase::M0),
        owning_gate: None,
        cadence: Cadence::EveryMerge,
        tasks: Vec::new(),
        nulls: Vec::new(),
        foils: None,
        budget: JourneyBudget {
            per_run_wall_s: 600,
            per_run_rss_mib: 1024,
            per_run_cores: 1,
            journey_total_wall_s: 1200,
            journey_total_rss_mib: 1024,
            journey_total_cores: 1,
            retries_charged: true,
        },
        stages: vec![
            stage("recipe", Phase::M0, vec![AllowedOutcome::Evaluated]),
            stage(
                "coat",
                Phase::M0,
                vec![AllowedOutcome::Refused(OFF_PLATEAU.into())],
            ),
            stage("arena", Phase::M1, vec![AllowedOutcome::Evaluated]),
        ],
        profiles: Vec::new(),
    }
}

const EVALUATED: &str = "{\"kind\":\"Evaluated\"}";
const GREEN: &str = "{\"colour\":\"green\",\"reason\":null}";
const NEITHER: &str = "{\"colour\":\"neither\",\"reason\":null}";
const ABSENT: &str = "{\"kind\":\"Absent\",\"crate_name\":\"fchem-arena\"}";

fn refused(code: &str) -> String {
    format!("{{\"kind\":\"Refused\",\"code\":\"{code}\",\"decides\":\"planted\"}}")
}

fn derived(stage: &str, event: &str, code: &str) -> String {
    format!(
        "{{\"stage\":\"{stage}\",\"event\":\"{event}\",\"derives\":\"Refused({code})\",\"downgrade\":null}}"
    )
}

fn reds(receipt: &str) -> Vec<String> {
    classify(&parse_json(receipt).expect("receipt JSON"), &spec())
}

fn honest_stages() -> Vec<(&'static str, String, &'static str)> {
    vec![
        ("recipe", EVALUATED.into(), GREEN),
        ("coat", refused(OFF_PLATEAU), GREEN),
        ("arena", ABSENT.into(), NEITHER),
    ]
}

fn receipt(
    integrity: &str,
    run: &str,
    colour: &str,
    stages: &[(&str, String, &str)],
    invalidations: &str,
) -> String {
    let stages: Vec<(&str, &str, &str)> = stages
        .iter()
        .map(|(n, o, v)| (*n, o.as_str(), *v))
        .collect();
    receipt_json("J-Z-09", integrity, run, colour, &stages, invalidations)
}

#[test]
fn red_receipts_are_red() {
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "integrity fail",
            receipt("fail", "completed", "red", &honest_stages(), ""),
            "integrity fail",
        ),
        (
            "cancelled",
            receipt("pass", "cancelled", "red", &honest_stages(), ""),
            "run cancelled",
        ),
        (
            "failed stage",
            receipt(
                "pass",
                "completed",
                "red",
                &[(
                    "recipe",
                    "{\"kind\":\"Failed\",\"error\":\"planted\"}".into(),
                    GREEN,
                )],
                "",
            ),
            "stage recipe: Failed",
        ),
        (
            "outside the allowed set",
            receipt(
                "pass",
                "completed",
                "green",
                &[("recipe", refused(OFF_PLATEAU), GREEN)],
                "",
            ),
            "stage recipe: outcome Refused(FCHEM-RUNG-OFF-PLATEAU) is outside",
        ),
        (
            "an evaluated stage whose file allows only a refusal",
            receipt(
                "pass",
                "completed",
                "green",
                &[("coat", EVALUATED.into(), GREEN)],
                "",
            ),
            "stage coat: outcome Evaluated is outside",
        ),
        (
            "a red stage verdict",
            receipt(
                "pass",
                "completed",
                "red",
                &[(
                    "recipe",
                    EVALUATED.into(),
                    "{\"colour\":\"red\",\"reason\":\"regression (INV-WEDGE-03)\"}",
                )],
                "",
            ),
            "stage recipe: verdict red (regression",
        ),
        (
            "only the journey verdict red",
            receipt("pass", "completed", "red", &honest_stages(), ""),
            "verdict is red",
        ),
        (
            "no stage",
            receipt("pass", "completed", "green", &[], ""),
            "records no stage",
        ),
    ];
    for (what, r, want) in cases {
        let red = reds(&r);
        assert!(
            red.iter()
                .any(|x| x.contains(want) && x.starts_with("J-Z-09")),
            "{what}: expected `{want}` in {red:?}"
        );
    }
}

#[test]
fn a_refusal_without_its_event_and_with_integrity_fail_is_red() {
    // The stage still refuses with the code an event would derive, but no event is recorded and integrity fails.
    let stages = [("recipe", refused(NO_ADMISSION), GREEN)];
    let red = reds(&receipt(
        "fail",
        "completed",
        "red",
        &stages,
        &derived("recipe", "", NO_ADMISSION),
    ));
    assert!(red.iter().any(|r| r.contains("integrity fail")), "{red:?}");
    assert!(red.iter().any(|r| r.contains("stage recipe: outcome Refused(FCHEM-CLM-NO-ADMISSION) is outside")), "{red:?}");
    // A registered event behind it, but integrity fails (a stage still emits the former grant): red too.
    let red = reds(&receipt(
        "fail",
        "completed",
        "red",
        &stages,
        &derived("recipe", EVENT, NO_ADMISSION),
    ));
    assert!(
        red.iter()
            .any(|r| r.contains("stage recipe: outcome Refused")),
        "{red:?}"
    );
    // The event derives a different code: red.
    let red = reds(&receipt(
        "pass",
        "completed",
        "green",
        &stages,
        &derived("recipe", EVENT, OFF_PLATEAU),
    ));
    assert!(
        red.iter()
            .any(|r| r.contains("stage recipe: outcome Refused")),
        "{red:?}"
    );
}

#[test]
fn absent_and_allowed_refusals_are_not_red() {
    assert_eq!(
        reds(&receipt("pass", "completed", "green", &honest_stages(), "")),
        Vec::<String>::new()
    );
    let only_absent = [("arena", ABSENT.to_owned(), NEITHER)];
    assert_eq!(
        reds(&receipt("pass", "completed", "neither", &only_absent, "")),
        Vec::<String>::new()
    );
}

#[test]
fn a_derived_refusal_with_its_event_and_integrity_pass_is_not_red() {
    // INV-WEDGE-03: a required withdrawal is never a regression.
    let stages = [
        ("recipe", refused(NO_ADMISSION), GREEN),
        ("coat", refused(OFF_PLATEAU), GREEN),
    ];
    let r = receipt(
        "pass",
        "completed",
        "green",
        &stages,
        &derived("recipe", EVENT, NO_ADMISSION),
    );
    assert_eq!(reds(&r), Vec::<String>::new());
}

#[test]
fn every_merge_journeys_are_the_index_journeys_once_per_profile() {
    let root = repo_root();
    let schedule = xtask::schedule::Schedule::parse(
        &std::fs::read_to_string(root.join("registries/schedule.toml")).expect("schedule"),
    )
    .expect("schedule parses");
    let runs = every_merge(&root.join("data/journeys"), &schedule).expect("the journeys tree");
    let labels: Vec<String> = runs
        .iter()
        .map(xtask::ci::journeys::Scheduled::label)
        .collect();
    assert_eq!(
        labels,
        [
            "J-A-01/known-answer",
            "J-A-01/real-anchor",
            "J-B-01",
            "J-B-02"
        ]
    );
}

fn journeys_entry() -> xtask::ci::registry::Entry {
    *REGISTRY
        .iter()
        .find(|e| e.kind == Kind::Journeys)
        .expect("the journeys entry")
}

/// A stand-in for `xtask journey run` that prints the summary `journey run --json` prints for `receipt` and exits
/// `code`.
fn fake_journey_run(
    dir: &std::path::Path,
    receipt_text: &str,
    ok: bool,
    code: i32,
) -> std::path::PathBuf {
    let receipt = dir.join("receipt.json");
    std::fs::write(&receipt, receipt_text).expect("receipt");
    let summary = format!(
        "{{\"ok\":{ok},\"journey\":\"J-Z-09\",\"colour\":\"{}\",\"reasons\":[],\"receipt\":\"{}\"}}",
        if ok { "neither" } else { "red" },
        receipt.display()
    );
    script(dir, "xtask", &format!("echo '{summary}'\nexit {code}"))
}

#[test]
fn a_red_journey_fails_ci_naming_the_journey_and_the_stage() {
    let dir = scratch("red-journey");
    let entry = journeys_entry();
    let red = receipt_json(
        "J-B-01",
        "pass",
        "completed",
        "red",
        &[(
            "identity",
            "{\"kind\":\"Failed\",\"error\":\"planted\"}",
            GREEN,
        )],
        "",
    );
    let xtask = fake_journey_run(&dir, &red, false, 1);
    let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
    let cfg = lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &xtask,
        &cargo,
        &dir.join("no-sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1, "{:?}", report.judged);
    assert_eq!(
        report.failed().into_iter().collect::<Vec<_>>(),
        ["journeys"]
    );
    let j = &report.judged[0];
    assert!(
        j.result.stderr.contains("J-B-01 stage identity: Failed"),
        "{}",
        j.result.stderr
    );
    assert!(
        j.result
            .stderr
            .contains("red or not run: J-A-01/known-answer, J-A-01/real-anchor, J-B-01, J-B-02")
    );
    assert_eq!(report.journeys.len(), 4);
    assert_report_lines(&report);
    let lane_line = report.lines.last().expect("lane line");
    assert!(
        lane_line.contains("\"failed\":[\"journeys\"]")
            && lane_line.contains("\"outcome\":\"FAIL\""),
        "{lane_line}"
    );
}

#[test]
fn a_journey_run_that_reports_no_receipt_or_cannot_run_fails_ci() {
    let dir = scratch("no-receipt");
    let entry = journeys_entry();
    let xtask = script(
        &dir,
        "xtask",
        "echo 'error: the journeys target did not run' >&2\nexit 2",
    );
    let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
    let cfg = lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &xtask,
        &cargo,
        &dir.join("no-sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    assert!(
        report.judged[0]
            .result
            .stderr
            .contains("journey run could not run (exit Some(2))")
    );
}

#[test]
fn a_journey_run_that_times_out_or_cannot_start_fails_ci_naming_the_cause() {
    let dir = scratch("journey-timeout");
    let entry = journeys_entry();
    let sleeper = script(&dir, "xtask", "sleep 60");
    let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
    let mut cfg = lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &sleeper,
        &cargo,
        &dir.join("no-sbh"),
    );
    cfg.lane_timeout = std::time::Duration::from_secs(2);
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 1);
    let err = &report.judged[0].result.stderr;
    assert!(
        err.contains("J-A-01/known-answer: not run: timed out"),
        "{err}"
    );
    assert!(err.contains("not run before the deadline"), "{err}");
    assert_report_lines(&report);

    let missing = run_lane(&lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &dir.join("no-such-xtask"),
        &cargo,
        &dir.join("no-sbh"),
    ));
    assert_eq!(missing.exit, 1);
    let err = &missing.judged[0].result.stderr;
    assert!(err.contains("J-B-02: not run: cannot start"), "{err}");
    assert_report_lines(&missing);
}

#[test]
fn journeys_whose_receipts_are_not_red_pass_the_step() {
    let dir = scratch("honest-journey");
    let entry = journeys_entry();
    let honest = receipt_json(
        "J-B-01",
        "pass",
        "completed",
        "neither",
        &[("identity", ABSENT, NEITHER)],
        "",
    );
    let xtask = fake_journey_run(&dir, &honest, true, 0);
    let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
    let cfg = lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &xtask,
        &cargo,
        &dir.join("no-sbh"),
    );
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 0, "{:?}", report.judged);
    assert_eq!(report.journeys.len(), 4);
    assert_report_lines(&report);
}

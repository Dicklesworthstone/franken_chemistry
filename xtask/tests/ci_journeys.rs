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
        owner_crate: if name == "arena" {
            "fchem-arena"
        } else {
            "fchem-vv"
        }
        .into(),
        first_phase: first,
        inputs: Vec::new(),
        produces: Vec::new(),
        allowed: BTreeMap::from([(first, allowed)]),
        profile_refusals: BTreeMap::new(),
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

fn withdrawn(code: &str, event: &str) -> String {
    format!(
        "{{\"kind\":\"Refused\",\"code\":\"{code}\",\"decides\":\"withdrawn by registered invalidation event {event}\"}}"
    )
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

/// BD-027.12: a refusal allowed for one profile is red for another, for a receipt that names none, at another phase and
/// with another code.
#[test]
fn a_profile_refusal_is_red_outside_its_profile_phase_and_code() {
    let mut spec = spec();
    spec.profiles = vec!["real".into(), "synthetic".into()];
    spec.stages[0].profile_refusals = BTreeMap::from([(
        "real".into(),
        BTreeMap::from([(
            Phase::M0,
            vec![AllowedOutcome::Refused(NO_ADMISSION.into())],
        )]),
    )]);
    let reds = |profile: &str, phase: &str, code: &str| {
        let stages = [("recipe", refused(code), GREEN)];
        let text = receipt("pass", "completed", "green", &stages, "")
            .replace("\"profile\":null", &format!("\"profile\":{profile}"))
            .replace("\"M0\"", &format!("\"{phase}\""));
        classify(&parse_json(&text).expect("receipt JSON"), &spec)
    };
    assert_eq!(reds("\"real\"", "M0", NO_ADMISSION), Vec::<String>::new());
    for (profile, phase, code) in [
        ("\"synthetic\"", "M0", NO_ADMISSION),
        ("null", "M0", NO_ADMISSION),
        ("\"real\"", "M1", NO_ADMISSION),
        ("\"real\"", "M0", OFF_PLATEAU),
    ] {
        let red = reds(profile, phase, code);
        assert!(
            red.iter()
                .any(|r| r.contains("stage recipe: outcome Refused")),
            "{profile} {phase} {code}: {red:?}"
        );
    }
}

#[test]
fn a_neutral_absence_must_match_the_phase_and_owner() {
    for (stage, outcome, verdict) in [
        ("recipe", ABSENT, NEITHER),
        ("arena", EVALUATED, GREEN),
        ("arena", ABSENT, GREEN),
        (
            "arena",
            r#"{"kind":"Absent","crate_name":"fchem-vv"}"#,
            NEITHER,
        ),
    ] {
        let r = receipt(
            "pass",
            "completed",
            "neither",
            &[(stage, outcome.into(), verdict)],
            "",
        );
        assert!(
            reds(&r)
                .iter()
                .any(|reason| reason.contains(stage) && reason.contains("Absent"))
        );
    }
    let all_absent = [
        ("recipe", ABSENT, NEITHER),
        ("coat", ABSENT, NEITHER),
        ("arena", ABSENT, NEITHER),
    ];
    let r = receipt_json("J-Z-09", "pass", "completed", "neither", &all_absent, "");
    assert_eq!(reds(&r).len(), 2);
    assert_eq!(reds(&r.replace("\"M0\"", "\"M1\"")).len(), 3);
}

#[test]
fn a_derived_refusal_with_its_event_and_integrity_pass_is_not_red() {
    // INV-WEDGE-03: a required withdrawal is never a regression.
    let stages = [
        ("recipe", withdrawn(NO_ADMISSION, EVENT), GREEN),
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
fn a_derived_refusal_requires_matching_event_attribution_even_on_allowed_stages() {
    let other = format!("fchem:invalidation:{}", "1".repeat(64));
    let one_inv = derived("recipe", EVENT, NO_ADMISSION);
    let no_decides = format!("{{\"kind\":\"Refused\",\"code\":\"{NO_ADMISSION}\"}}");
    for (what, outcome) in [
        ("missing event text", refused(NO_ADMISSION)),
        ("absent decides field", no_decides),
        ("wrong event", withdrawn(NO_ADMISSION, &other)),
    ] {
        let stages = [("recipe", outcome, GREEN)];
        let red = reds(&receipt("pass", "completed", "green", &stages, &one_inv));
        assert!(
            red.iter()
                .any(|w| w.contains("stage recipe") && w.contains("required withdrawal")),
            "{what}: {red:?}"
        );
    }

    let two_invs = format!(
        "{},{}",
        derived("recipe", EVENT, NO_ADMISSION),
        derived("recipe", &other, OFF_PLATEAU)
    );
    for (what, outcome) in [
        ("first pair", withdrawn(NO_ADMISSION, EVENT)),
        ("second pair", withdrawn(OFF_PLATEAU, &other)),
    ] {
        let stages = [("recipe", outcome, GREEN)];
        assert_eq!(
            reds(&receipt("pass", "completed", "green", &stages, &two_invs)),
            Vec::<String>::new(),
            "{what}"
        );
    }
    for (what, outcome) in [
        (
            "first code with second event",
            withdrawn(NO_ADMISSION, &other),
        ),
        (
            "second code with first event",
            withdrawn(OFF_PLATEAU, EVENT),
        ),
    ] {
        let stages = [("recipe", outcome, GREEN)];
        let red = reds(&receipt("pass", "completed", "green", &stages, &two_invs));
        assert!(
            red.iter()
                .any(|w| w.contains("stage recipe") && w.contains("required withdrawal")),
            "{what}: {red:?}"
        );
    }

    let coat_inv = derived("coat", EVENT, OFF_PLATEAU);
    let coat_attributed = [("coat", withdrawn(OFF_PLATEAU, EVENT), GREEN)];
    assert_eq!(
        reds(&receipt(
            "pass",
            "completed",
            "green",
            &coat_attributed,
            &coat_inv
        )),
        Vec::<String>::new()
    );
    let coat_unattributed = [("coat", refused(OFF_PLATEAU), GREEN)];
    let red = reds(&receipt(
        "pass",
        "completed",
        "green",
        &coat_unattributed,
        &coat_inv,
    ));
    assert!(
        red.iter()
            .any(|w| w.contains("stage coat") && w.contains("required withdrawal")),
        "coat without attribution: {red:?}"
    );
}

#[test]
fn a_derived_downgrade_requires_estimated_colour_and_never_widens_refusal_stages() {
    let inv = |stage: &str, event: &str, target: &str| {
        format!(
            "{{\"stage\":\"{stage}\",\"event\":\"{event}\",\"derives\":\"Evaluated\",\"downgrade\":{target}}}"
        )
    };
    let render = |stages: &[(&str, String, &str)], stage: &str, colour: Option<&str>, i: &str| {
        let r = receipt("pass", "completed", "green", stages, i);
        match colour {
            Some(c) => r.replacen(
                &format!("{{\"name\":\"{stage}\","),
                &format!("{{\"name\":\"{stage}\",\"claim_colour\":\"{c}\","),
                1,
            ),
            None => r,
        }
    };
    let stages = honest_stages();
    let valid = inv("recipe", EVENT, "\"Estimated\"");
    let clean = render(&stages, "recipe", Some("Estimated"), &valid);
    assert_eq!(reds(&clean), Vec::<String>::new());

    for (what, colour, i) in [
        ("verified", Some("Verified"), valid.clone()),
        ("missing colour", None, valid),
        (
            "empty downgrade",
            Some("Estimated"),
            inv("recipe", EVENT, "\"\""),
        ),
        (
            "non-string downgrade",
            Some("Estimated"),
            inv("recipe", EVENT, "1"),
        ),
        (
            "missing event",
            Some("Estimated"),
            inv("recipe", "", "\"Estimated\""),
        ),
    ] {
        let red = reds(&render(&stages, "recipe", colour, &i));
        assert!(
            red.iter().any(|w| w.contains("stage recipe")),
            "{what}: {red:?}"
        );
    }

    let mut coat = honest_stages();
    coat[1].1 = EVALUATED.into();
    let coat_inv = inv("coat", EVENT, "\"Estimated\"");
    let red = reds(&render(&coat, "coat", Some("Estimated"), &coat_inv));
    assert!(
        red.iter().any(|w| w.contains("stage coat")),
        "coat: {red:?}"
    );
}

#[test]
fn a_mixed_refusal_and_downgrade_on_one_stage_requires_withdrawal_in_either_order() {
    let other = format!("fchem:invalidation:{}", "1".repeat(64));
    let refuse = derived("recipe", EVENT, NO_ADMISSION);
    let downgrade = format!(
        "{{\"stage\":\"recipe\",\"event\":\"{other}\",\"derives\":\"Evaluated\",\"downgrade\":\"Estimated\"}}"
    );
    let render = |outcome: String, colour: Option<&str>, invs: &str| {
        let mut stages = honest_stages();
        stages[0].1 = outcome;
        let r = receipt("pass", "completed", "green", &stages, invs);
        match colour {
            Some(c) => r.replacen(
                "{\"name\":\"recipe\",",
                &format!("{{\"name\":\"recipe\",\"claim_colour\":\"{c}\","),
                1,
            ),
            None => r,
        }
    };
    for (order, invs) in [
        ("refuse-first", format!("{refuse},{downgrade}")),
        ("downgrade-first", format!("{downgrade},{refuse}")),
    ] {
        let clean = render(withdrawn(NO_ADMISSION, EVENT), None, &invs);
        assert_eq!(reds(&clean), Vec::<String>::new(), "{order}");

        for (what, outcome, colour) in [
            ("evaluated estimated", EVALUATED.into(), Some("Estimated")),
            (
                "retained verified",
                withdrawn(NO_ADMISSION, EVENT),
                Some("Verified"),
            ),
            (
                "retained estimated",
                withdrawn(NO_ADMISSION, EVENT),
                Some("Estimated"),
            ),
        ] {
            let red = reds(&render(outcome, colour, &invs));
            assert!(
                red.iter()
                    .any(|w| w.contains("stage recipe") && w.contains("required withdrawal")),
                "{order} / {what}: {red:?}"
            );
        }
    }
}

#[test]
fn an_allowed_refusal_outside_withdrawal_cannot_carry_a_claim_colour_or_policy() {
    let clean = receipt("pass", "completed", "green", &honest_stages(), "");
    assert_eq!(reds(&clean), Vec::<String>::new());

    let explicit_null = clean.replacen(
        "{\"name\":\"coat\",",
        "{\"name\":\"coat\",\"claim_colour\":null,\"admission_policy\":null,",
        1,
    );
    assert_ne!(explicit_null, clean);
    assert_eq!(reds(&explicit_null), Vec::<String>::new());

    let policy = format!("b3:{}", "a".repeat(64));
    for (what, extra) in [
        (
            "verified colour",
            "\"claim_colour\":\"Verified\"".to_owned(),
        ),
        (
            "estimated colour",
            "\"claim_colour\":\"Estimated\"".to_owned(),
        ),
        (
            "admission policy",
            format!("\"admission_policy\":\"{policy}\""),
        ),
    ] {
        let planted = clean.replacen(
            "{\"name\":\"coat\",",
            &format!("{{\"name\":\"coat\",{extra},"),
            1,
        );
        assert_ne!(planted, clean, "{what}");
        let red = reds(&planted);
        assert!(
            red.iter().any(|w| w.contains("stage coat")),
            "{what}: {red:?}"
        );
    }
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

/// BD-027.15: the merge runs are a set of journeys, not a reading order. Every order of the index's blocks schedules the
/// same runs with the same bundle digests; an index that drops a journey or lists one twice is refused by name, so no
/// step runs three journeys or one of them twice.
#[test]
fn reordering_the_index_keeps_the_merge_runs_and_a_dropped_or_doubled_journey_is_refused() {
    fn copy(from: &std::path::Path, to: &std::path::Path) {
        std::fs::create_dir_all(to).expect("directory");
        for entry in std::fs::read_dir(from).expect("journeys tree") {
            let entry = entry.expect("entry");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("file type").is_dir() {
                copy(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).expect("copy");
            }
        }
    }
    let root = repo_root();
    let schedule = xtask::schedule::Schedule::parse(
        &std::fs::read_to_string(root.join("registries/schedule.toml")).expect("schedule"),
    )
    .expect("schedule parses");
    let dir = scratch("index-order").join("journeys");
    copy(&root.join("data/journeys"), &dir);
    let index = std::fs::read_to_string(dir.join("INDEX.toml")).expect("index");
    let mut blocks = index.split("\n[[journey]]\n");
    let head = blocks.next().expect("the index's head").to_owned();
    let blocks: Vec<&str> = blocks.collect();
    assert_eq!(blocks.len(), 3, "J-A-01, J-B-01 and J-B-02");
    let runs = |order: &[usize]| {
        let text = order.iter().fold(head.clone(), |text, &i| {
            text + "\n[[journey]]\n" + blocks[i]
        });
        std::fs::write(dir.join("INDEX.toml"), text + "\n").expect("planted index");
        let mut runs: Vec<(String, String)> = every_merge(&dir, &schedule)?
            .iter()
            .map(|run| (run.label(), run.spec_hash.clone()))
            .collect();
        runs.sort();
        Ok::<_, String>(runs)
    };
    let honest = runs(&[0, 1, 2]).expect("the index as written");
    assert_eq!(honest.len(), 4);
    for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        assert_eq!(runs(&order).as_ref(), Ok(&honest), "{order:?}");
    }
    for (order, named) in [
        (&[0, 1][..], "j-b-02-coating-refusal"),
        (&[1, 2][..], "j-a-01-touch"),
        (&[0, 1, 2, 1][..], "duplicate journey id `J-B-01`"),
    ] {
        let why = runs(order).expect_err("a dropped or doubled journey");
        assert!(why.contains(named), "{order:?}: {why}");
    }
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
fn one_coating_receipt_cannot_stand_in_for_all_four_profiles() {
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
    let mut cfg = lane(
        Lane::Merge,
        &repo_root(),
        &dir,
        &[entry],
        &xtask,
        &cargo,
        &dir.join("no-sbh"),
    );
    cfg.git_rev = Some("a".repeat(40));
    let report = run_lane(&cfg);
    assert!(report.journeys.iter().all(|run| {
        run.reasons
            .iter()
            .any(|s| s.contains("journey, profile or bundle"))
    }));
    assert_eq!(report.exit, 1, "{:?}", report.judged);
    assert_eq!(report.journeys.len(), 4);
    assert_report_lines(&report);
}

/// What the second scheduled run (J-A-01/real-anchor) gets wrong; the other three are honest.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plant {
    Nothing,
    /// A well-formed receipt and log for another version of the journey's files.
    StaleInputs,
    /// A well-formed receipt and log for the other profile.
    OtherProfile,
    /// The first run's receipt, reported again.
    Duplicate,
    /// A log without its closing receipt line.
    NoTrailer,
    /// The summary and receipt disagree about a required invalidation.
    LostInvalidation,
    /// A balanced summary reporting an extra file absent from the candidate.
    InventedRejection,
    /// rch refused, so nothing ran.
    BuildPathRefused,
}

/// A stand-in for `xtask journey run` that writes consistent receipts and logs for the four scheduled runs, apart from
/// `plant`. Returns it with the log paths.
fn four_runs(
    dir: &std::path::Path,
    rev: &str,
    plant: Plant,
) -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
    use xtask::journey::{
        b3::digest,
        run_log::{RunLine, git_rev},
    };
    use xtask::json::format_json_string as quote;

    let root = repo_root();
    let schedule = xtask::schedule::Schedule::parse(
        &std::fs::read_to_string(root.join("registries/schedule.toml")).unwrap(),
    )
    .unwrap();
    let runs = every_merge(&root.join("data/journeys"), &schedule).unwrap();
    let mut script_body = String::from("for last do : ; done\ncase \"$3/$last\" in\n");
    let mut logs = Vec::new();
    let mut summaries: Vec<String> = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let plant = if index == 1 { plant } else { Plant::Nothing };
        let mut run = run.clone();
        let scheduled = run.profile.clone();
        match plant {
            Plant::StaleInputs => run.spec_hash = "0".repeat(64),
            Plant::OtherProfile => run.profile = runs[0].profile.clone(),
            _ => {}
        }
        let run = &run;
        let profile = run.profile.as_deref().map_or_else(|| "null".into(), quote);
        let line = |name: &str| RunLine::check("BD-027.14", name, std::time::Instant::now());
        let mut records = vec![
            line("spec-hash")
                .journey(&run.id, "fchem-vv")
                .outcome("Evaluated")
                .input("spec_hash", format!("b3:{}", run.spec_hash))
                .extra("profile", profile.clone()),
        ];
        let mut stages = Vec::new();
        for s in &run.spec.stages {
            let (kind, code, outcome, colour) = if s.first_phase > Phase::M0 {
                let absent = format!(
                    r#"{{"kind":"Absent","crate_name":{}}}"#,
                    quote(&s.owner_crate)
                );
                ("Absent", None, absent, "neither")
            } else {
                match &s.allowed[&Phase::M0][0] {
                    AllowedOutcome::Evaluated => ("Evaluated", None, EVALUATED.into(), "green"),
                    AllowedOutcome::Refused(c) => {
                        ("Refused", Some(c.as_str()), refused(c), "green")
                    }
                    AllowedOutcome::Indeterminate => (
                        "Indeterminate",
                        None,
                        r#"{"kind":"Indeterminate","flipping":[]}"#.into(),
                        "green",
                    ),
                }
            };
            let (attempts, stub) = if kind == "Absent" {
                ("0", "Unavailable")
            } else {
                ("1", "PASS")
            };
            let stage = format!(
                r#"{{"name":{},"owner_crate":{},"attempts":{attempts},"consumed":[],"outcome":{outcome},"verdict":{{"colour":"{colour}","reason":null}}}}"#,
                quote(&s.name),
                quote(&s.owner_crate)
            );
            let record = digest(stage.as_bytes());
            stages.push(stage);
            records.push(
                line(&s.name)
                    .journey(&run.id, &s.owner_crate)
                    .outcome(kind)
                    .refusal(code)
                    .input("spec_hash", format!("b3:{}", run.spec_hash))
                    .input("stage_record", record.clone())
                    .extra("attempts", attempts.into())
                    .extra("verdict", quote(colour)),
            );
            let check = |prefix: &str| {
                line(&format!("{prefix}/{}", s.name))
                    .input("stage_record", record.clone())
                    .extra("journey_id", quote(&run.id))
            };
            records.push(
                check("reach")
                    .extra("consumed", "0".into())
                    .extra("counted", "0".into()),
            );
            records.push(check("no-stub").outcome(stub));
        }
        let receipt = receipt_json(&run.id, "pass", "completed", "green", &[], "")
            .replace(
                "\"stages\":[]",
                &format!("\"crates_exercised\":[],\"stages\":[{}]", stages.join(",")),
            )
            .replace(
                "\"profile\":null",
                &format!(
                    r#""profile":{profile},"git_rev":"{rev}","spec_hash":"{}""#,
                    run.spec_hash
                ),
            );
        let target = dir.join("ledger/journeys").join(&run.id);
        std::fs::create_dir_all(&target).unwrap();
        let path = target.join(format!(
            "{}.json",
            scheduled.as_deref().unwrap_or("fixture")
        ));
        let log_path = path.with_extension("jsonl");
        records.push(
            line("receipt")
                .journey(&run.id, "fchem-vv")
                .outcome("Evaluated")
                .input("spec_hash", format!("b3:{}", run.spec_hash))
                .input("receipt", digest(receipt.as_bytes()))
                .extra("verdict", quote("green"))
                .extra("profile", profile.clone()),
        );
        if plant == Plant::NoTrailer {
            records.pop();
        }
        let log = records
            .into_iter()
            .map(|r| r.render().unwrap().replace(&git_rev(), rev))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        std::fs::write(&path, &receipt).unwrap();
        std::fs::write(&log_path, &log).unwrap();
        let (sent, ratchet) = if plant == Plant::LostInvalidation {
            // A real stage vanished from the receipt's invalidations. All counts, digests,
            // stages and the receipt trailer still agree.
            let stage = quote(&run.spec.stages[0].name);
            (
                1,
                format!(
                    r#"{{"baseline":null,"events":["{EVENT}"],"rejected":[],"derived":[{{"event":"{EVENT}","derives":"Downgrade(Estimated)","roots":[{stage}],"closure":[{stage}]}}]}}"#
                ),
            )
        } else if plant == Plant::InventedRejection {
            (
                1,
                r#"{"baseline":null,"events":[],"rejected":[{"file":"missing.event","why":"format"}],"derived":[]}"#.to_owned(),
            )
        } else {
            (
                0,
                r#"{"baseline":null,"events":[],"rejected":[],"derived":[]}"#.to_owned(),
            )
        };
        let summary = format!(
            r#"{{"ok":true,"journey":"{}","profile":{profile},"spec_hash":"{}","receipt":"{}","log":"{}","lines":{},"receipt_digest":"{}","log_digest":"{}","baseline_updated":false,"ratchet":{ratchet},"events_sent":{sent},"result":{receipt}}}"#,
            run.id,
            run.spec_hash,
            path.display(),
            log_path.display(),
            log.lines().count(),
            digest(receipt.as_bytes()),
            digest(log.as_bytes())
        );
        summaries.push(summary);
        let answer = match plant {
            Plant::Duplicate => format!("printf '%s\\n' '{}'", summaries[0]),
            Plant::BuildPathRefused => {
                "echo '[RCH] remote required; refusing local fallback (planted)' >&2; exit 102"
                    .into()
            }
            _ => format!("printf '%s\\n' '{}'", summaries[index]),
        };
        script_body.push_str(&format!(
            "{}/{}) {answer} ;;\n",
            run.id,
            scheduled.as_deref().unwrap_or("*")
        ));
        logs.push(log_path);
    }
    script_body.push_str("*) exit 2 ;;\nesac");
    (script(dir, "xtask", &script_body), logs)
}

/// BD-027.15: one bad run turns the step red and is the only one named; the three honest runs beside it cannot cover
/// for it.
#[test]
fn one_stale_mislabelled_duplicated_or_cut_off_run_fails_the_step_alone() {
    let entry = journeys_entry();
    for (plant, exit, says) in [
        (Plant::StaleInputs, 1, "journey, profile or bundle differs"),
        (Plant::OtherProfile, 1, "journey, profile or bundle differs"),
        (Plant::Duplicate, 1, "journey, profile or bundle differs"),
        (Plant::NoTrailer, 1, "missing receipt log line"),
        (Plant::LostInvalidation, 1, "missing invalidation"),
        (Plant::InventedRejection, 1, "exact invalidation files"),
        (Plant::BuildPathRefused, 3, "could not run (exit Some(102))"),
    ] {
        let dir = scratch(&format!("plant-{plant:?}"));
        let rev = "a".repeat(40);
        let (xtask, _) = four_runs(&dir, &rev, plant);
        let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
        let mut cfg = lane(
            Lane::Merge,
            &repo_root(),
            &dir,
            &[entry],
            &xtask,
            &cargo,
            &dir.join("no-sbh"),
        );
        cfg.git_rev = Some(rev);
        let report = run_lane(&cfg);
        assert_eq!(report.exit, exit, "{plant:?}: {:?}", report.judged);
        let red: Vec<String> = report
            .journeys
            .iter()
            .filter(|j| !j.reasons.is_empty())
            .map(|j| j.scheduled.label())
            .collect();
        assert_eq!(red, ["J-A-01/real-anchor"], "{plant:?}");
        let reasons = &report.journeys[1].reasons;
        assert!(
            reasons.iter().any(|r| r.contains(says)),
            "{plant:?}: {reasons:?}"
        );
        assert_report_lines(&report);
    }
}

#[test]
fn journeys_whose_receipts_are_not_red_pass_the_step() {
    let dir = scratch("four-journeys");
    let root = repo_root();
    let rev = "a".repeat(40);
    let (xtask, logs) = four_runs(&dir, &rev, Plant::Nothing);
    let entry = journeys_entry();
    let cargo = fake_cargo(&dir, "cargo", &ci_support::all_ok(&[entry]), 0);
    let mut cfg = lane(
        Lane::Merge,
        &root,
        &dir,
        &[entry],
        &xtask,
        &cargo,
        &dir.join("no-sbh"),
    );
    cfg.git_rev = Some(rev);
    let report = run_lane(&cfg);
    assert_eq!(report.exit, 0, "{:?}", report.judged);
    assert_eq!(report.journeys.len(), 4);
    assert_report_lines(&report);

    cfg.git_rev = None;
    assert_eq!(run_lane(&cfg).exit, 1);
    cfg.git_rev = Some("b".repeat(40));
    assert_eq!(run_lane(&cfg).exit, 1);
    cfg.git_rev = Some("a".repeat(40));
    cfg.phase = "M1".into();
    assert_eq!(run_lane(&cfg).exit, 1);
    cfg.phase = "M0".into();
    std::fs::write(&logs[1], "altered\n").unwrap();
    let changed = run_lane(&cfg);
    assert_eq!(changed.exit, 1);
    assert!(
        changed.journeys[1]
            .reasons
            .iter()
            .any(|r| r.contains("log count or digest"))
    );
    assert_eq!(
        changed
            .journeys
            .iter()
            .filter(|j| j.reasons.is_empty())
            .count(),
        3
    );
}

//! BD-068.07 unit and property tests for the outcome ratchet and the event register. Each test writes §56.0 lines
//! (bead `BD-068.07`, stage `ratchet/...`, crate `fchem-vv`) to `<temp>/fchem-vv-ratchet/` and fails with the case's
//! stage, the expected and observed outcome and its inputs. Green does NOT prove anything about a formulation, or
//! that an event's recorded author or reviewer wrote it (OPEN-OWN-100).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use super::super::bundle::Bundle;
use super::super::invalidation::{
    Attribution, EVENT_ID_PREFIX, EVENT_SCHEMA, EventRegister, EventRejection,
};
use super::super::receipt::{
    BudgetUsed, ContextEntry, EvaluationCoverage, JourneyReceipt, StageRecord,
};
use super::super::{
    AllowedOutcome, Coverage, IntegrityStatus, JourneyStage, Phase, RunOutcome, StageOutcome,
    StageVerdict, judge_stage,
};
use super::{ContextBasis, StageGraph, apply, contexts, derive, invalidations, judge};
use crate::harness::log::{LogLine, b3, emit, json_str};

const BEAD: &str = "BD-068.07";
const NO_ADMISSION: &str = "FCHEM-CLM-NO-ADMISSION";
const RECEIPT: &str =
    "fchem:admission-receipt:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const GRAPHS: u64 = 1_000;

fn log(file: &str, lines: &[String]) {
    let dir = std::env::temp_dir().join("fchem-vv-ratchet");
    std::fs::create_dir_all(&dir).expect("log directory");
    emit(Some(&dir), file, lines).expect("emit");
}

fn line(stage: &str, ok: bool, inputs: &[(&str, String)], started: Instant) -> String {
    let mut l = LogLine::check(BEAD, stage, started).outcome(if ok { "PASS" } else { "FAIL" });
    for (name, value) in inputs {
        l = l.input(name, value.clone());
    }
    l.render().expect("line renders")
}

fn stage(name: &str, inputs: &[&str], produces: &[&str], first: Phase) -> JourneyStage {
    JourneyStage {
        name: name.into(),
        owner_crate: format!("fchem-{name}"),
        first_phase: first,
        inputs: inputs.iter().map(|s| (*s).to_owned()).collect(),
        produces: produces.iter().map(|s| (*s).to_owned()).collect(),
        allowed: BTreeMap::from([
            (Phase::M0, vec![AllowedOutcome::Evaluated]),
            (Phase::M1, vec![AllowedOutcome::Evaluated]),
        ]),
        profile_refusals: BTreeMap::new(),
        known_answer: None,
    }
}

/// `a` (reads `in.txt`, mints the receipt) -> `b` -> `d` (M1, `Absent`); `c` reads `other.txt` only.
fn chain() -> Vec<JourneyStage> {
    vec![
        stage("a", &["in.txt"], &["x", "rcpt"], Phase::M0),
        stage("b", &["x"], &["y"], Phase::M0),
        stage("c", &["other.txt"], &["z"], Phase::M0),
        stage("d", &["y", "z"], &["w"], Phase::M1),
    ]
}

fn bundle(other: &[u8]) -> Bundle {
    Bundle::from_files(BTreeMap::from([
        ("in.txt".to_owned(), b"input".to_vec()),
        ("other.txt".to_owned(), other.to_vec()),
    ]))
    .expect("bundle")
}

fn record(
    stages: &[JourneyStage],
    name: &str,
    outcome: StageOutcome,
    colour: Option<&str>,
    produced: &[(&str, &str)],
) -> StageRecord {
    let spec = stages.iter().find(|s| s.name == name).expect("stage");
    let attempts = u64::from(!matches!(outcome, StageOutcome::Absent { .. }));
    StageRecord {
        name: name.into(),
        owner_crate: spec.owner_crate.clone(),
        execution: "in-process".into(),
        verdict: judge_stage(spec, Phase::M0, &outcome, &[]),
        outcome,
        produced: produced
            .iter()
            .map(|(k, v)| super::super::receipt::Produced {
                key: (*k).into(),
                kind: "id".into(),
                value: Some((*v).into()),
                claims_row: None,
            })
            .collect(),
        consumed: Vec::new(),
        spans: Vec::new(),
        attempts,
        charged_ms: 0,
        claim_colour: colour.map(str::to_owned),
        admission_policy: None,
    }
}

fn refused(event: &str) -> StageOutcome {
    StageOutcome::Refused {
        code: NO_ADMISSION.into(),
        decides: format!("withdrawn by registered invalidation event {event}"),
    }
}

fn absent(name: &str) -> StageOutcome {
    StageOutcome::Absent {
        crate_name: format!("fchem-{name}"),
    }
}

/// The baseline run of [`chain`]: `a` `Verified`, `b` and `c` `Estimated`, `d` `Absent`.
fn baseline(stages: &[JourneyStage]) -> Vec<StageRecord> {
    vec![
        record(
            stages,
            "a",
            StageOutcome::Evaluated,
            Some("Verified"),
            &[("x", "1/3"), ("rcpt", RECEIPT)],
        ),
        record(
            stages,
            "b",
            StageOutcome::Evaluated,
            Some("Estimated"),
            &[("y", "2")],
        ),
        record(
            stages,
            "c",
            StageOutcome::Evaluated,
            Some("Estimated"),
            &[("z", "3")],
        ),
        record(stages, "d", absent("d"), None, &[]),
    ]
}

fn receipt(records: Vec<StageRecord>) -> JourneyReceipt {
    JourneyReceipt {
        journey: "J-Z-99".into(),
        profile: Some("known-answer".into()),
        spec_hash: "0".repeat(64),
        git_rev: "unrecorded".into(),
        toolchain: "unrecorded".into(),
        phase: "M0".into(),
        host: "macos-dev".into(),
        execution: "in-process stages only".into(),
        stages: records,
        crates_linked: BTreeSet::new(),
        crates_exercised: BTreeSet::new(),
        properties: BTreeMap::new(),
        budget_used: BudgetUsed {
            wall_ms: 0,
            attempts: 3,
            retries_charged: true,
            total_wall_s: 60,
        },
        resources: None,
        verdicts: Vec::new(),
        null_margins: Vec::new(),
        passport: None,
        contexts: Vec::new(),
        invalidations: Vec::new(),
        integrity: IntegrityStatus::Pass,
        coverage: Coverage::Gap(vec!["d".into()]),
        replay: Vec::new(),
        run_outcome: RunOutcome::Completed,
    }
}

fn basis() -> ContextBasis {
    ContextBasis::with_contracts(BTreeMap::from([("fchem-a".to_owned(), b3(b"contract a"))]))
}

/// A canonical event record.
fn event_text(
    target: &str,
    author: &str,
    reviewer: &str,
    rationale: &str,
    derives: &str,
) -> String {
    format!(
        "{EVENT_SCHEMA}\nversion\t1\nkind\trevocation\ntarget\t{target}\nsuperseded\t{}\nauthor\t{author}\n\
         reviewer\t{reviewer}\nrationale\t{rationale}\nderives\t{derives}\n",
        b3(b"superseded card")
    )
}

fn revocation() -> String {
    event_text(
        RECEIPT,
        "card-maintainer",
        "admission-reviewer",
        "the ingredient card behind this receipt was superseded",
        &format!("Refused({NO_ADMISSION})"),
    )
}

/// The baseline receipt with the ratchet applied (no events).
fn applied_baseline(stages: &[JourneyStage], b: &Bundle) -> JourneyReceipt {
    let mut base = receipt(baseline(stages));
    let report = apply(stages, b, None, &mut base, &EventRegister::new(), &basis());
    assert!(report.derived.is_empty() && report.integrity.is_empty());
    assert_eq!(base.contexts.len(), stages.len());
    base
}

/// Unit (INV-WEDGE-03): under an unchanged context, a stage that evaluated and now refuses (no event) is a regression
/// and red; the same refusal under a changed context (its input file changed) is not a ratchet regression.
#[test]
fn a_refusal_under_an_unchanged_context_is_a_regression() {
    let t = Instant::now();
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let mut now = receipt(baseline(&stages));
    now.stages[1] = record(&stages, "b", refused("none"), None, &[]);
    now.stages[2] = record(&stages, "c", refused("none"), None, &[]);
    let report = apply(
        &stages,
        &b,
        Some(&base),
        &mut now,
        &EventRegister::new(),
        &basis(),
    );
    let regressed: Vec<bool> = ["b", "c"]
        .iter()
        .map(|s| {
            report
                .regressions
                .iter()
                .any(|r| r.contains(&format!("stage `{s}`")))
        })
        .collect();
    let b_red =
        matches!(&now.stages[1].verdict, StageVerdict::Red(why) if why.contains("regression"));
    let mut failures = Vec::new();
    if regressed != [true, true] || !b_red || now.verdict().label() != "red" {
        failures.push(format!(
            "stage ratchet/regression: expected b and c to regress (red), observed regressions {:?}, b verdict {:?}",
            report.regressions, now.stages[1].verdict
        ));
    }
    // A changed input file changes `c`'s context: its refusal is then judged by the allowed set, not the ratchet.
    let changed = bundle(b"other, superseded");
    let mut now2 = receipt(baseline(&stages));
    now2.stages[2] = record(&stages, "c", refused("none"), None, &[]);
    let report2 = apply(
        &stages,
        &changed,
        Some(&base),
        &mut now2,
        &EventRegister::new(),
        &basis(),
    );
    if !report2.regressions.is_empty() || now2.contexts[2] == base.contexts[2] {
        failures.push(format!(
            "stage ratchet/regression/changed-context: expected no regression under a changed context, observed {:?}",
            report2.regressions
        ));
    }
    let l = line(
        "ratchet/regression",
        failures.is_empty(),
        &[
            ("baseline", b3(base.render().as_bytes())),
            ("run", b3(now.render().as_bytes())),
        ],
        t,
    );
    log("bd068_07_regression.jsonl", &[l]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Unit (INV-WEDGE-03): a registered revocation derives the refusal of every stage in its closure (`a`, `b` and the
/// M1 `d`, never `c`); integrity passes only when every scheduled affected stage withdraws as derived and fails while
/// any still emits the former grant or refuses without naming the event; a required withdrawal is never a
/// regression; coverage counts evaluating stages and falls by exactly the withdrawn ones. Writes the sample receipt.
#[test]
fn a_registered_event_derives_its_closure_and_integrity_needs_every_withdrawal() {
    let t = Instant::now();
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let mut register = EventRegister::new();
    let id = register.offer(&revocation()).expect("accepted");
    let derived = derive(&stages, &b, &base.stages, &register);
    let mut failures = Vec::new();
    let closure: BTreeSet<String> = ["a", "b", "d"].iter().map(|s| (*s).to_owned()).collect();
    if derived.len() != 1
        || derived[0].closure != closure
        || derived[0].roots != BTreeSet::from(["a".to_owned()])
    {
        failures.push(format!(
            "stage ratchet/closure: expected roots {{a}} closure {closure:?}, observed {derived:?}"
        ));
    }
    let invs = invalidations(&stages, &derived);
    if invs.len() != 3
        || invs
            .iter()
            .any(|i| i.derives != AllowedOutcome::Refused(NO_ADMISSION.into()))
    {
        failures.push(format!(
            "stage ratchet/invalidations: expected three Refused({NO_ADMISSION}), observed {invs:?}"
        ));
    }
    // The runner judges each stage with the derived invalidations (it is handed them, as in BD-068.08).
    let honest =
        |a: StageOutcome, a_colour: Option<&str>, b_out: StageOutcome, b_colour: Option<&str>| {
            let mut r = receipt(vec![
                record(&stages, "a", a, a_colour, &[]),
                record(&stages, "b", b_out, b_colour, &[]),
                record(
                    &stages,
                    "c",
                    StageOutcome::Evaluated,
                    Some("Estimated"),
                    &[("z", "3")],
                ),
                record(&stages, "d", absent("d"), None, &[]),
            ]);
            for (rec, spec) in r.stages.iter_mut().zip(&stages) {
                rec.verdict = judge_stage(spec, Phase::M0, &rec.outcome, &invs);
            }
            r
        };
    let mut now = honest(refused(&id), None, refused(&id), None);
    now.invalidations = invs.clone();
    let report = apply(&stages, &b, Some(&base), &mut now, &register, &basis());
    let ok = now.integrity == IntegrityStatus::Pass
        && report.regressions.is_empty()
        && report.withdrawn == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && report.lost == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && report.coverage_before.map(|c| (c.scheduled, c.evaluated)) == Some((3, 3))
        && (
            report.coverage_after.scheduled,
            report.coverage_after.evaluated,
        ) == (3, 1)
        && now.contexts[0] != base.contexts[0]
        && now.contexts[2] == base.contexts[2]
        && now.invalidations == invs
        && now.verdict().label() == "green";
    if !ok {
        failures.push(format!(
            "stage ratchet/honest: expected integrity Pass, withdrawn {{a, b}}, coverage 3/3 -> 1/3, observed \
             {:?}, {report:?}",
            now.integrity
        ));
    }
    let sample = now.render();
    if JourneyReceipt::parse(&sample).as_ref() != Ok(&now) {
        failures.push("stage ratchet/sample-receipt: the receipt does not round-trip".into());
    }
    let dir = std::env::temp_dir().join("fchem-vv-ratchet");
    std::fs::create_dir_all(&dir).expect("log directory");
    std::fs::write(dir.join("bd068_07_sample_receipt.json"), &sample).expect("sample receipt");
    // Planted: `a` still emits the former `Verified` grant; `b` refuses without naming the event.
    let cases = [
        (
            "stale-grant",
            honest(
                StageOutcome::Evaluated,
                Some("Verified"),
                refused(&id),
                None,
            ),
            "still emits the former grant `Verified`",
        ),
        (
            "unnamed-event",
            honest(refused(&id), None, refused("another event"), None),
            "did not withdraw as derived",
        ),
        (
            "evaluated-consumer",
            honest(
                refused(&id),
                None,
                StageOutcome::Evaluated,
                Some("Estimated"),
            ),
            "stage `b`",
        ),
    ];
    let mut lines = vec![line(
        "ratchet/honest",
        ok,
        &[("receipt", b3(sample.as_bytes()))],
        t,
    )];
    for (name, mut planted, want) in cases {
        planted.invalidations = invs.clone();
        let _ = apply(&stages, &b, Some(&base), &mut planted, &register, &basis());
        let failed = matches!(&planted.integrity, IntegrityStatus::Fail(r) if r.iter().any(|x| x.contains(want)));
        if !failed || planted.verdict().label() != "red" {
            failures.push(format!(
                "stage ratchet/planted/{name}: expected integrity Fail ({want}) and a red journey, observed {:?}",
                planted.integrity
            ));
        }
        lines.push(line(
            &format!("ratchet/planted/{name}"),
            failed,
            &[("receipt", b3(planted.render().as_bytes()))],
            t,
        ));
    }
    log("bd068_07_closure_integrity.jsonl", &lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Unit (INV-WEDGE-03): a registered refusal whose stage still carries its former `Verified` colour fails integrity
/// and turns the journey red, whereas the identical withdrawal with no colour passes integrity and stays green.
#[test]
fn a_registered_refusal_carrying_verified_colour_fails_integrity() {
    let t = Instant::now();
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let mut register = EventRegister::new();
    let id = register.offer(&revocation()).expect("accepted");
    let derived = derive(&stages, &b, &base.stages, &register);
    let invs = invalidations(&stages, &derived);
    let run = |a_colour: Option<&str>, policy: Option<String>| {
        let mut r = receipt(vec![
            record(&stages, "a", refused(&id), a_colour, &[]),
            record(&stages, "b", refused(&id), None, &[]),
            record(
                &stages,
                "c",
                StageOutcome::Evaluated,
                Some("Estimated"),
                &[("z", "3")],
            ),
            record(&stages, "d", absent("d"), None, &[]),
        ]);
        r.stages[0].admission_policy = policy;
        for (rec, spec) in r.stages.iter_mut().zip(&stages) {
            rec.verdict = judge_stage(spec, Phase::M0, &rec.outcome, &invs);
        }
        r.invalidations = invs.clone();
        let report = apply(&stages, &b, Some(&base), &mut r, &register, &basis());
        (r, report)
    };
    let pair = |c: EvaluationCoverage| (c.scheduled, c.evaluated);
    let (clean, clean_report) = run(None, None);
    let (coloured, coloured_report) = run(Some("Verified"), None);
    let (stale_policy, policy_report) = run(None, Some(b3(b"former policy")));
    assert_eq!(stale_policy.verdict().label(), "red");
    assert!(matches!(stale_policy.integrity, IntegrityStatus::Fail(_)));
    assert!(!policy_report.withdrawn.contains("a"));
    let mut failures = Vec::new();
    let clean_ok = clean.integrity == IntegrityStatus::Pass
        && clean.verdict().label() == "green"
        && clean.stages[0].claim_colour.is_none()
        && clean_report.integrity.is_empty()
        && clean_report.regressions.is_empty()
        && clean_report.withdrawn == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && clean_report.lost == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && clean_report.coverage_before.map(pair) == Some((3, 3))
        && pair(clean_report.coverage_after) == (3, 1)
        && pair(clean.evaluation_coverage()) == (3, 1);
    if !clean_ok {
        failures.push(format!(
            "stage ratchet/refusal-colour/clean: expected Pass/green with no colour and coverage 3/3 -> 1/3, \
             observed {:?} {} colour {:?} {clean_report:?}",
            clean.integrity,
            clean.verdict().label(),
            clean.stages[0].claim_colour
        ));
    }
    let refusal_detail = format!("Refused({NO_ADMISSION}) with colour Verified");
    let coloured_integrity = matches!(
        &coloured.integrity,
        IntegrityStatus::Fail(reasons)
            if reasons.len() == 1
                && reasons[0].contains("stage `a`")
                && reasons[0].contains("still emits the former grant `Verified`")
                && reasons[0].contains(&refusal_detail)
    );
    let coloured_fails = coloured.stages[0].outcome == clean.stages[0].outcome
        && coloured.stages[0].claim_colour.as_deref() == Some("Verified")
        && coloured_integrity
        && coloured.verdict().label() == "red"
        && coloured_report.integrity.len() == 1
        && coloured_report.regressions.is_empty()
        && coloured_report.withdrawn == BTreeSet::from(["b".to_owned()])
        && coloured_report.lost == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && coloured_report.coverage_before.map(pair) == Some((3, 3))
        && pair(coloured_report.coverage_after) == (3, 1)
        && pair(coloured.evaluation_coverage()) == (3, 1);
    if !coloured_fails {
        failures.push(format!(
            "stage ratchet/refusal-colour/verified: expected integrity Fail (former Verified grant) and red \
             journey with same refusal outcome and coverage 3/3 -> 1/3, observed {:?} {} colour {:?} \
             {coloured_report:?}",
            coloured.integrity,
            coloured.verdict().label(),
            coloured.stages[0].claim_colour
        ));
    }
    let lines = vec![
        line(
            "ratchet/refusal-colour/clean",
            clean_ok,
            &[("receipt", b3(clean.render().as_bytes()))],
            t,
        ),
        line(
            "ratchet/refusal-colour/verified",
            coloured_fails,
            &[("receipt", b3(coloured.render().as_bytes()))],
            t,
        ),
    ];
    log("bd068_07_refusal_colour.jsonl", &lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Unit (§47.3; §30.8): a free-text "evidence changed" label and records missing (or blanking) the author, the
/// reviewer or the rationale are each rejected, as are a self-review, a `signature` field, an unknown or repeated
/// field and a non-canonical record. Each leaves the register empty, derives nothing, and a runner refusal offered
/// under it stays a regression (the ratchet in force). The same record with all three is accepted and derives its
/// closure.
#[test]
fn free_text_and_unattributed_events_are_rejected_and_the_ratchet_stays_in_force() {
    let t = Instant::now();
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let full = revocation();
    let drop = |field: &str| {
        full.lines()
            .filter(|l| !l.starts_with(&format!("{field}\t")))
            .map(|l| format!("{l}\n"))
            .collect::<String>()
    };
    let blank = |field: &str| {
        full.lines()
            .map(|l| {
                if l.starts_with(&format!("{field}\t")) {
                    format!("{field}\t \n")
                } else {
                    format!("{l}\n")
                }
            })
            .collect::<String>()
    };
    let cases: Vec<(&str, String, EventRejection)> = vec![
        (
            "free-text",
            "evidence changed".into(),
            EventRejection::FreeText("evidence changed".into()),
        ),
        (
            "no-author",
            drop("author"),
            EventRejection::Missing("author"),
        ),
        (
            "no-reviewer",
            drop("reviewer"),
            EventRejection::Missing("reviewer"),
        ),
        (
            "no-rationale",
            drop("rationale"),
            EventRejection::Missing("rationale"),
        ),
        (
            "blank-author",
            blank("author"),
            EventRejection::Missing("author"),
        ),
        (
            "blank-reviewer",
            blank("reviewer"),
            EventRejection::Missing("reviewer"),
        ),
        (
            "blank-rationale",
            blank("rationale"),
            EventRejection::Missing("rationale"),
        ),
        (
            "self-review",
            event_text(
                RECEIPT,
                "card-maintainer",
                "card-maintainer",
                "r",
                &format!("Refused({NO_ADMISSION})"),
            ),
            EventRejection::SelfReviewed,
        ),
        (
            "signature",
            format!("{full}signature\tdeadbeef\n"),
            EventRejection::SignatureOffered,
        ),
        (
            "unknown-field",
            format!("{full}note\tx\n"),
            EventRejection::UnknownField("note".into()),
        ),
        (
            "repeated-field",
            format!("{full}author\tother\n"),
            EventRejection::RepeatedField("author".into()),
        ),
        (
            "not-canonical",
            full.replacen("version\t1\nkind", "kind", 1).replacen(
                "\nderives",
                "\nversion\t1\nderives",
                1,
            ),
            EventRejection::NotCanonical,
        ),
    ];
    let mut failures = Vec::new();
    let mut lines = Vec::new();
    for (name, text, want) in &cases {
        let mut register = EventRegister::new();
        let got = register.offer(text);
        // A runner that withdraws `a` under the rejected record's label: the ratchet must stay in force.
        let mut now = receipt(baseline(&stages));
        now.stages[0] = record(&stages, "a", refused("evidence changed"), None, &[]);
        now.invalidations = vec![super::super::Invalidation {
            stage: "a".into(),
            event: "evidence changed".into(),
            derives: AllowedOutcome::Refused(NO_ADMISSION.into()),
            downgrade: None,
        }];
        now.stages[0].verdict = judge_stage(
            &stages[0],
            Phase::M0,
            &now.stages[0].outcome,
            &now.invalidations,
        );
        let report = apply(&stages, &b, Some(&base), &mut now, &register, &basis());
        let ok = got.as_ref() == Err(want)
            && register.is_empty()
            && report.derived.is_empty()
            && report.rejected.len() == 1
            && report.regressions.iter().any(|r| r.contains("stage `a`"))
            && now.invalidations.is_empty()
            && now.verdict().label() == "red";
        if !ok {
            failures.push(format!(
                "stage ratchet/event/{name}: expected rejection {want:?}, ratchet in force and the journey red; \
                 observed {got:?}, {report:?}; inputs {text:?}"
            ));
        }
        lines.push(
            LogLine::check(BEAD, format!("ratchet/event/{name}"), t)
                .outcome(if ok { "PASS" } else { "FAIL" })
                .input("record", b3(text.as_bytes()))
                .extra(
                    "rejection",
                    json_str(&got.err().map(|e| e.to_string()).unwrap_or_default()),
                )
                .render()
                .expect("line"),
        );
    }
    let mut register = EventRegister::new();
    let accepted = register.offer(&full);
    let derived = derive(&stages, &b, &base.stages, &register);
    let ok = accepted.is_ok() && derived.len() == 1 && derived[0].closure.len() == 3;
    if !ok {
        failures.push(format!("stage ratchet/event/attributed: expected acceptance and a closure, observed {accepted:?} {derived:?}"));
    }
    lines.push(line(
        "ratchet/event/attributed",
        ok,
        &[("record", b3(full.as_bytes()))],
        t,
    ));
    log("bd068_07_event_records.jsonl", &lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Unit (§47.3; OPEN-OWN-100): an accepted record reads back as a recorded attribution only: no API reports it as
/// authenticated or yields a verified signer. Its id is its content address, the register is idempotent and only
/// grows, and a register directory refuses a file not named by its record's address.
#[test]
fn an_accepted_event_is_a_recorded_attribution_never_an_authenticated_signature() {
    let t = Instant::now();
    let full = revocation();
    let mut register = EventRegister::new();
    let id = register.offer(&full).expect("accepted");
    let again = register.offer(&full).expect("accepted again");
    let event = register.get(&id).expect("registered").clone();
    let who: Attribution = event.attribution();
    let mut failures = Vec::new();
    let checks = [
        ("not-authenticated", !Attribution::AUTHENTICATED),
        (
            "reading",
            who.reading().contains("not an authenticated signature"),
        ),
        ("author", who.author == "card-maintainer"),
        ("reviewer", who.reviewer == "admission-reviewer"),
        (
            "rationale",
            who.rationale == "the ingredient card behind this receipt was superseded",
        ),
        (
            "content-address",
            id == format!(
                "{EVENT_ID_PREFIX}{}",
                fs_blake3::hash_bytes(full.as_bytes()).to_hex()
            ),
        ),
        ("idempotent", again == id && register.len() == 1),
        ("encode", event.encode() == full),
        ("revoking", register.revoking(RECEIPT).count() == 1),
    ];
    for (name, ok) in checks {
        if !ok {
            failures.push(format!(
                "stage ratchet/attribution/{name}: expected true, observed false; inputs {full:?}"
            ));
        }
    }
    let other = full.replace("was superseded", "was withdrawn");
    let other_id = register.offer(&other).expect("accepted");
    if other_id == id || register.len() != 2 {
        failures.push(
            "stage ratchet/attribution/new-record: a changed rationale must be a new record".into(),
        );
    }
    let dir =
        std::env::temp_dir().join(format!("fchem-vv-ratchet-register-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("register directory");
    std::fs::write(dir.join(EventRegister::file_name(&event)), &full).expect("event file");
    std::fs::write(dir.join(format!("{}.event", "0".repeat(64))), &other).expect("misnamed file");
    std::fs::write(
        dir.join(format!("{}.event", "1".repeat(64))),
        "evidence changed",
    )
    .expect("free text");
    let (loaded, rejected) = EventRegister::load_dir(&dir).expect("load");
    if loaded.len() != 1 || !loaded.contains(&id) || rejected.len() != 2 {
        failures.push(format!("stage ratchet/attribution/load-dir: expected one event and two rejections, observed {loaded:?} {rejected:?}"));
    }
    let l = line(
        "ratchet/attribution",
        failures.is_empty(),
        &[("record", b3(full.as_bytes()))],
        t,
    );
    log("bd068_07_attribution.jsonl", &[l]);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Unit (both ways): an event deriving a downgrade passes integrity when the stage downgrades as derived (still
/// evaluating, now `Estimated`) and fails while it still emits the former `Verified` grant.
#[test]
fn a_derived_downgrade_passes_integrity_only_when_the_grant_is_lowered() {
    let t = Instant::now();
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let mut register = EventRegister::new();
    let text = event_text(
        RECEIPT,
        "card-maintainer",
        "admission-reviewer",
        "scope narrowed",
        "Downgrade(Estimated)",
    );
    let id = register.offer(&text).expect("accepted");
    let run = |a_colour: &str| {
        let mut now = receipt(baseline(&stages));
        now.stages[0].claim_colour = Some(a_colour.into());
        let report = apply(&stages, &b, Some(&base), &mut now, &register, &basis());
        (now, report)
    };
    let pair = |c: EvaluationCoverage| (c.scheduled, c.evaluated);
    let (lowered, lowered_report) = run("Estimated");
    let (stale, stale_report) = run("Verified");
    let mut failures = Vec::new();
    let downgrade_invs = |r: &JourneyReceipt| {
        r.invalidations.len() == 3
            && r.invalidations.iter().all(|i| {
                i.event == id
                    && i.derives == AllowedOutcome::Evaluated
                    && i.downgrade.as_deref() == Some("Estimated")
            })
    };
    let lowered_ok = lowered.integrity == IntegrityStatus::Pass
        && lowered.verdict().label() == "green"
        && lowered.stages[0].claim_colour.as_deref() == Some("Estimated")
        && lowered.stages[1].claim_colour.as_deref() == Some("Estimated")
        && downgrade_invs(&lowered)
        && lowered_report.integrity.is_empty()
        && lowered_report.regressions.is_empty()
        && lowered_report.withdrawn == BTreeSet::from(["a".to_owned(), "b".to_owned()])
        && lowered_report.lost.is_empty()
        && lowered_report.coverage_before.map(pair) == Some((3, 3))
        && pair(lowered_report.coverage_after) == (3, 3)
        && pair(lowered.evaluation_coverage()) == (3, 3);
    let stale_integrity = matches!(
        &stale.integrity,
        IntegrityStatus::Fail(r)
            if r.len() == 1
                && r[0].contains("stage `a`")
                && r[0].contains("still emits the former grant `Verified`")
                && r[0].contains("after a derived downgrade to Estimated")
    );
    let stale_fails = stale_integrity
        && stale.verdict().label() == "red"
        && stale.stages[0].claim_colour.as_deref() == Some("Verified")
        && stale.stages[1].claim_colour.as_deref() == Some("Estimated")
        && downgrade_invs(&stale)
        && stale_report.integrity.len() == 1
        && stale_report.regressions.is_empty()
        && stale_report.withdrawn == BTreeSet::from(["b".to_owned()])
        && stale_report.lost.is_empty()
        && stale_report.coverage_before.map(pair) == Some((3, 3))
        && pair(stale_report.coverage_after) == (3, 3)
        && pair(stale.evaluation_coverage()) == (3, 3);
    if !lowered_ok {
        failures.push(format!(
            "stage ratchet/downgrade/honest: expected Pass/green Estimated with coverage 3/3 -> 3/3, \
             observed {:?} {} colour {:?} {lowered_report:?}",
            lowered.integrity,
            lowered.verdict().label(),
            lowered.stages[0].claim_colour
        ));
    }
    if !stale_fails {
        failures.push(format!(
            "stage ratchet/downgrade/planted: expected Fail/red Verified with coverage 3/3 -> 3/3, \
             observed {:?} {} colour {:?} {stale_report:?}",
            stale.integrity,
            stale.verdict().label(),
            stale.stages[0].claim_colour
        ));
    }
    let lines = vec![
        line(
            "ratchet/downgrade/honest",
            lowered_ok,
            &[("receipt", b3(lowered.render().as_bytes()))],
            t,
        ),
        line(
            "ratchet/downgrade/planted",
            stale_fails,
            &[("receipt", b3(stale.render().as_bytes()))],
            t,
        ),
    ];
    log("bd068_07_downgrade.jsonl", &lines);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

/// The independent oracle: Warshall's transitive closure over the adjacency matrix built from the stages' keys.
fn oracle_closure(stages: &[JourneyStage], roots: &BTreeSet<usize>) -> BTreeSet<usize> {
    let n = stages.len();
    let mut reach = vec![vec![false; n]; n];
    for (i, consumer) in stages.iter().enumerate() {
        for (j, producer) in stages.iter().enumerate() {
            if i != j
                && consumer
                    .inputs
                    .iter()
                    .any(|k| producer.produces.contains(k))
            {
                reach[j][i] = true;
            }
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if reach[i][k] && reach[k][j] {
                    reach[i][j] = true;
                }
            }
        }
    }
    (0..n)
        .filter(|j| roots.contains(j) || roots.iter().any(|r| reach[*r][*j]))
        .collect()
}

/// Property (§56.0 rule 3): over `GRAPHS` random stage graphs and events from a logged master seed, the derived set is
/// exactly the event's dependency closure (against an independent transitive-closure oracle), and integrity passes
/// iff every scheduled stage in it withdraws or downgrades as derived; no stage outside it regresses.
#[test]
fn the_derived_set_is_the_closure_and_integrity_tracks_every_withdrawal() {
    let t = Instant::now();
    let master = std::env::var("FCHEM_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x0bd0_6807_0000_0001_u64);
    let files: Vec<(String, Vec<u8>)> = (0..4)
        .map(|i| (format!("f{i}.txt"), format!("file {i}").into_bytes()))
        .collect();
    let b = Bundle::from_files(files.iter().cloned().collect()).expect("bundle");
    let mut failures = Vec::new();
    let mut nonempty = 0u64;
    let mut integrity_failed = 0u64;
    for case in 0..GRAPHS {
        let seed = master ^ case.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut rng = SplitMix(seed);
        let n = 2 + usize::try_from(rng.below(9)).unwrap_or(0);
        let mut stages = Vec::new();
        for i in 0..n {
            let mut inputs: Vec<String> = (0..i)
                .filter(|_| rng.chance(30))
                .map(|j| format!("k{j}"))
                .collect();
            if rng.chance(40) {
                inputs.push(format!("f{}.txt", rng.below(4)));
            }
            let mut s = stage(
                &format!("s{i}"),
                &[],
                &[],
                if rng.chance(15) { Phase::M1 } else { Phase::M0 },
            );
            s.inputs = inputs;
            s.produces = vec![format!("k{i}")];
            stages.push(s);
        }
        let base_records: Vec<StageRecord> = stages
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if s.first_phase > Phase::M0 {
                    record(&stages, &s.name, absent(&s.name), None, &[])
                } else {
                    let colour = if rng.chance(30) {
                        "Verified"
                    } else {
                        "Estimated"
                    };
                    let (k, v) = (format!("k{i}"), format!("v{i}"));
                    record(
                        &stages,
                        &s.name,
                        StageOutcome::Evaluated,
                        Some(colour),
                        &[(k.as_str(), v.as_str())],
                    )
                }
            })
            .collect();
        let target = if rng.chance(60) {
            format!("v{}", rng.below(n as u64))
        } else {
            let f = &files[usize::try_from(rng.below(4)).unwrap_or(0)];
            format!("b3:{}", fs_blake3::hash_bytes(&f.1).to_hex())
        };
        let downgrade = rng.chance(40);
        let derives = if downgrade {
            "Downgrade(Estimated)".to_owned()
        } else {
            format!("Refused({NO_ADMISSION})")
        };
        let text = event_text(
            &target,
            "author-role",
            "reviewer-role",
            "generated",
            &derives,
        );
        let mut register = EventRegister::new();
        let id = register
            .offer(&text)
            .expect("generated record is canonical");
        let roots: BTreeSet<usize> = (0..n)
            .filter(|i| {
                base_records[*i]
                    .produced
                    .iter()
                    .any(|p| p.value.as_deref() == Some(target.as_str()))
                    || stages[*i]
                        .inputs
                        .iter()
                        .filter_map(|k| b.file(k))
                        .any(|bytes| {
                            format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex()) == target
                        })
            })
            .collect();
        let want: BTreeSet<String> = oracle_closure(&stages, &roots)
            .into_iter()
            .map(|i| format!("s{i}"))
            .collect();
        let derived = derive(&stages, &b, &base_records, &register);
        let got: BTreeSet<String> = derived
            .first()
            .map(|d| d.closure.clone())
            .unwrap_or_default();
        let graph = format!(
            "{:?}",
            stages
                .iter()
                .map(|s| (s.name.as_str(), &s.inputs, s.first_phase))
                .collect::<Vec<_>>()
        );
        if got != want || derived.len() != usize::from(!want.is_empty()) {
            failures.push(format!(
                "case {case} seed {seed}: closure expected {want:?}, observed {got:?}; graph {graph}; event {text:?}"
            ));
            continue;
        }
        if !want.is_empty() {
            nonempty += 1;
        }
        // Each scheduled closure stage withdraws (or downgrades) as derived, or not; the rest stay as they were.
        let mut current = base_records.clone();
        let mut all_as_derived = true;
        for r in &mut current {
            if !want.contains(&r.name) || matches!(r.outcome, StageOutcome::Absent { .. }) {
                continue;
            }
            let complies = rng.chance(70);
            all_as_derived &= complies;
            let spec = stages.iter().find(|s| s.name == r.name).expect("stage");
            *r = match (complies, downgrade) {
                (true, false) => record(&stages, &r.name, refused(&id), None, &[]),
                (true, true) => record(
                    &stages,
                    &r.name,
                    StageOutcome::Evaluated,
                    Some("Estimated"),
                    &[],
                ),
                (false, _) if rng.chance(50) => record(
                    &stages,
                    &r.name,
                    StageOutcome::Evaluated,
                    Some("Verified"),
                    &[],
                ),
                (false, _) => record(
                    &stages,
                    &r.name,
                    StageOutcome::Failed {
                        error: "planted".into(),
                    },
                    None,
                    &[],
                ),
            };
            r.verdict = judge_stage(
                spec,
                Phase::M0,
                &r.outcome,
                &invalidations(&stages, &derived),
            );
        }
        let none = BTreeMap::<String, String>::new();
        let plain = ContextBasis {
            contracts: none,
            admission_policy: b3(b"policy"),
        };
        let base_ctx: Vec<ContextEntry> =
            contexts("J-Z-99", &stages, &b, None, Phase::M0, &[], &plain);
        let now_ctx = contexts("J-Z-99", &stages, &b, None, Phase::M0, &derived, &plain);
        let report = judge(
            &stages,
            Phase::M0,
            Some((base_records.as_slice(), base_ctx.as_slice())),
            &mut current,
            &now_ctx,
            &derived,
            &[],
        );
        if report.integrity.is_empty() != all_as_derived || !report.regressions.is_empty() {
            failures.push(format!(
                "case {case} seed {seed}: integrity expected {} observed {:?}; regressions {:?}; graph {graph}; \
                 event {text:?}",
                if all_as_derived { "Pass" } else { "Fail" },
                report.integrity,
                report.regressions
            ));
        }
        if !report.integrity.is_empty() {
            integrity_failed += 1;
        }
        // The context of exactly the closure's stages changes with the event.
        for (before, after) in base_ctx.iter().zip(&now_ctx) {
            if (before.context != after.context) != want.contains(&before.stage) {
                failures.push(format!(
                    "case {case} seed {seed}: context of {} changed={} but closure membership={}; graph {graph}",
                    before.stage,
                    before.context != after.context,
                    want.contains(&before.stage)
                ));
            }
        }
    }
    let l = LogLine::check(BEAD, "ratchet/property/closure", t)
        .outcome(if failures.is_empty() { "PASS" } else { "FAIL" })
        .input("seed", format!("seed:{master}"))
        .extra("graphs", GRAPHS.to_string())
        .extra("nonempty_closures", nonempty.to_string())
        .extra("integrity_failures", integrity_failed.to_string())
        .extra("failures", failures.len().to_string())
        .render()
        .expect("line");
    log("bd068_07_property.jsonl", &[l]);
    assert!(
        nonempty > GRAPHS / 4 && integrity_failed > 0 && integrity_failed < nonempty,
        "the generator covers both outcomes ({nonempty} closures, {integrity_failed} integrity failures)"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The graph's closure on [`chain`] by hand: `a -> b -> d`, `c -> d`.
#[test]
fn the_stage_graph_follows_produced_keys() {
    let t = Instant::now();
    let g = StageGraph::from_stages(&chain());
    let of = |roots: &[&str]| g.closure(&roots.iter().map(|s| (*s).to_owned()).collect());
    let set = |names: &[&str]| {
        names
            .iter()
            .map(|s| (*s).to_owned())
            .collect::<BTreeSet<_>>()
    };
    let ok = of(&["a"]) == set(&["a", "b", "d"])
        && of(&["c"]) == set(&["c", "d"])
        && of(&["d"]) == set(&["d"])
        && of(&["nope"]).is_empty()
        && g.order() == ["a", "b", "c", "d"];
    log(
        "bd068_07_graph.jsonl",
        &[line(
            "ratchet/graph",
            ok,
            &[("graph", b3(format!("{g:?}").as_bytes()))],
            t,
        )],
    );
    assert!(ok, "stage ratchet/graph: closures over a -> b -> d, c -> d");
}

#[test]
fn a_downgrade_cannot_authorize_a_refusal_only_stage_to_evaluate() {
    let mut stages = chain();
    stages[0].allowed.insert(
        Phase::M0,
        vec![AllowedOutcome::Refused(NO_ADMISSION.into())],
    );
    let mut register = EventRegister::new();
    let event = event_text(
        RECEIPT,
        "maintainer",
        "reviewer",
        "scope narrowed",
        "Downgrade(Estimated)",
    );
    register.offer(&event).expect("registered");
    let effects = derive(&stages, &bundle(b"other"), &baseline(&stages), &register);
    let changes = invalidations(&stages, &effects);
    assert_eq!(changes.len(), 3);
    let evaluate =
        |stage: &JourneyStage| judge_stage(stage, Phase::M0, &StageOutcome::Evaluated, &changes);
    assert!(matches!(evaluate(&stages[0]), StageVerdict::Red(_)));
    assert_eq!(evaluate(&stages[1]), StageVerdict::Green);
}

#[test]
fn judge_rejects_omitted_scheduled_stage_while_spec_removal_stays_clean() {
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let prior = Some((base.stages.as_slice(), base.contexts.as_slice()));

    // A scheduled stage also cannot disappear behind a fabricated Absent
    // row. A pre-phase stage must still name its real owner.
    for (index, name) in [(2, "c"), (3, "c")] {
        let mut hidden = baseline(&stages);
        hidden[index] = record(&stages, &hidden[index].name, absent(name), None, &[]);
        let report = judge(
            &stages,
            Phase::M0,
            prior,
            &mut hidden,
            &base.contexts,
            &[],
            &[],
        );
        assert!(!report.integrity.is_empty(), "{report:?}");
    }

    let mut dropped = baseline(&stages);
    assert_eq!(dropped.remove(2).name, "c");
    let mut evolved = dropped.clone();
    let mut dropped_ctx = base.contexts.clone();
    assert_eq!(dropped_ctx.remove(2).stage, "c");
    let missing = judge(
        &stages,
        Phase::M0,
        prior,
        &mut dropped,
        &dropped_ctx,
        &[],
        &[],
    );
    assert!(!missing.integrity.is_empty(), "{missing:?}");

    let mut evolved_stages = stages;
    assert_eq!(evolved_stages.remove(2).name, "c");
    evolved_stages[2].inputs.retain(|key| key != "z");
    let evolved_ctx = contexts(
        &base.journey,
        &evolved_stages,
        &b,
        base.profile.as_deref(),
        Phase::M0,
        &[],
        &basis(),
    );
    let clean = judge(
        &evolved_stages,
        Phase::M0,
        prior,
        &mut evolved,
        &evolved_ctx,
        &[],
        &[],
    );
    assert!(
        clean.integrity.is_empty() && clean.regressions.is_empty(),
        "{clean:?}"
    );
}

#[test]
fn duplicate_keys_cannot_hide_a_previously_evaluated_stage() {
    let mut stages = chain();
    stages[2]
        .allowed
        .entry(Phase::M0)
        .or_default()
        .push(AllowedOutcome::Refused(NO_ADMISSION.into()));
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let refusal = record(&stages, "c", refused("none"), None, &[]);
    assert_eq!(refusal.verdict, StageVerdict::Green);
    let mut shadow = base.clone();
    shadow.stages.insert(0, refusal.clone());
    let mut duplicate_context = base.clone();
    let mut earlier = base.contexts[2].clone();
    earlier.context = base.contexts[0].context.clone();
    duplicate_context.contexts.insert(0, earlier);
    for bad in [&shadow, &duplicate_context] {
        assert!(
            JourneyReceipt::parse(&bad.render())
                .unwrap_err()
                .contains("duplicate")
        );
        let mut now = receipt(baseline(&stages));
        now.stages[2] = refusal.clone();
        let report = apply(
            &stages,
            &b,
            Some(bad),
            &mut now,
            &EventRegister::new(),
            &basis(),
        );
        assert!(report.integrity.iter().any(|why| why.contains("duplicate")));
        assert_eq!(now.verdict().label(), "red");
    }

    let mut refused = base.clone();
    refused.stages[2] = refusal;
    assert_eq!(JourneyReceipt::parse(&refused.render()).unwrap(), refused);
    refused.stages[2].claim_colour = Some("Verified".into());
    assert!(JourneyReceipt::parse(&refused.render()).is_err());
    let mut missing = base;
    missing.stages[3].outcome = absent("c");
    assert!(JourneyReceipt::parse(&missing.render()).is_err());
}

#[test]
fn absent_stage_cannot_record_an_attempt_product_or_admission() {
    let stages = chain();
    let base = applied_baseline(&stages, &bundle(b"other"));
    assert_eq!(JourneyReceipt::parse(&base.render()).unwrap(), base);
    let mut planted = base.clone();
    planted.stages[3].attempts = 1;
    assert!(JourneyReceipt::parse(&planted.render()).is_err());

    let mut planted = base.clone();
    planted.stages[3].produced = base.stages[0].produced.clone();
    assert!(JourneyReceipt::parse(&planted.render()).is_err());

    let mut planted = base;
    planted.stages[3].claim_colour = Some("Verified".into());
    assert!(JourneyReceipt::parse(&planted.render()).is_err());
}

/// Derivation before execution can only see the predecessor. The final
/// receipt must also account for a revoked ID first produced in this run.
#[test]
fn a_clean_baseline_does_not_hide_a_newly_emitted_revoked_id() {
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let target = format!("fchem:admission-receipt:{}", "b".repeat(64));
    let mut register = EventRegister::new();
    let id = register
        .offer(&revocation().replace(RECEIPT, &target))
        .expect("accepted");
    assert!(derive(&stages, &b, &base.stages, &register).is_empty());

    for kind in ["text", "id"] {
        let mut now = receipt(baseline(&stages));
        let product = now.stages[0]
            .produced
            .iter_mut()
            .find(|p| p.key == "rcpt")
            .unwrap();
        product.kind = kind.to_owned();
        product.value = Some(target.clone());
        let report = apply(&stages, &b, Some(&base), &mut now, &register, &basis());
        if kind == "text" {
            assert!(report.derived.is_empty());
            assert!(matches!(now.integrity, IntegrityStatus::Pass));
            continue;
        }
        assert_eq!(report.derived.len(), 1);
        assert_eq!(report.derived[0].event, id);
        assert_eq!(report.derived[0].roots, BTreeSet::from(["a".to_owned()]));
        assert_eq!(now.invalidations.len(), 3);
        assert!(report.integrity.iter().any(|s| s.contains("stage `a`")));
        assert!(matches!(now.integrity, IntegrityStatus::Fail(_)));
    }
}

/// One event hitting baseline producer `a` and newly emitted `c` merges into a
/// single root union with one shared-consumer `d` invalidation, credits honest
/// withdrawals on `a`/`b`, and turns the journey red on retained `c`.
#[test]
fn one_event_across_baseline_and_current_roots_unions_closure_without_duplicates() {
    let stages = chain();
    let b = bundle(b"other");
    let base = applied_baseline(&stages, &b);
    let mut register = EventRegister::new();
    let id = register.offer(&revocation()).expect("accepted");

    let prior = derive(&stages, &b, &base.stages, &register);
    let pre_invs = invalidations(&stages, &prior);
    assert_eq!(prior.len(), 1);
    assert_eq!(prior[0].roots, BTreeSet::from(["a".to_owned()]));
    assert_eq!(pre_invs.len(), 3);

    let mut now = receipt(vec![
        record(&stages, "a", refused(&id), None, &[]),
        record(&stages, "b", refused(&id), None, &[]),
        record(
            &stages,
            "c",
            StageOutcome::Evaluated,
            Some("Estimated"),
            &[("z", RECEIPT)],
        ),
        record(&stages, "d", absent("d"), None, &[]),
    ]);
    for (rec, spec) in now.stages.iter_mut().zip(&stages) {
        rec.verdict = judge_stage(spec, Phase::M0, &rec.outcome, &pre_invs);
    }
    now.invalidations = pre_invs;

    let report = apply(&stages, &b, Some(&base), &mut now, &register, &basis());
    let all_stages: BTreeSet<String> = ["a", "b", "c", "d"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(report.derived.len(), 1);
    assert_eq!(report.derived[0].event, id);
    assert_eq!(
        report.derived[0].roots,
        BTreeSet::from(["a".to_owned(), "c".to_owned()])
    );
    assert_eq!(report.derived[0].closure, all_stages);
    assert_eq!(
        now.invalidations
            .iter()
            .map(|i| i.stage.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "c", "d"]
    );
    assert!(now.invalidations.iter().all(|i| {
        i.event == id
            && i.derives == AllowedOutcome::Refused(NO_ADMISSION.into())
            && i.downgrade.is_none()
    }));
    assert!(report.rejected.is_empty());
    assert!(report.regressions.is_empty());
    assert_eq!(
        report.withdrawn,
        BTreeSet::from(["a".to_owned(), "b".to_owned()])
    );
    assert_eq!(report.integrity.len(), 1);
    assert!(report.integrity[0].contains("stage `c`") && report.integrity[0].contains(&id));
    assert!(matches!(now.integrity, IntegrityStatus::Fail(_)));
    assert_eq!(now.verdict().label(), "red");
    assert_eq!(JourneyReceipt::parse(&now.render()).as_ref(), Ok(&now));
}

/// A receipt id in a label or number field carries no identity.
#[test]
fn derive_ignores_non_id_produced_outputs_matching_the_event_target() {
    let stages = chain();
    let b = bundle(b"other");
    let mut register = EventRegister::new();
    let id = register.offer(&revocation()).expect("accepted");

    for kind in ["text", "number"] {
        let mut records = baseline(&stages);
        let rcpt = records[0].produced.iter_mut().find(|p| p.key == "rcpt");
        rcpt.expect("rcpt output").kind = kind.into();
        assert!(
            derive(&stages, &b, &records, &register).is_empty(),
            "{kind}"
        );
    }

    let id_baseline = baseline(&stages);
    let derived = derive(&stages, &b, &id_baseline, &register);
    assert_eq!(derived.len(), 1);
    assert_eq!(derived[0].event, id);
    assert_eq!(derived[0].roots, BTreeSet::from(["a".to_owned()]));
}

/// When both a refusal and a downgrade hit a scheduled stage, withdrawal wins in either derivation order,
/// while clean withdrawal still passes when a stage (or the run) lacks a former grant.
#[test]
fn refusal_and_downgrade_closures_require_withdrawal_in_either_order() {
    let stages = chain();
    let b = bundle(b"other");
    let mut base = applied_baseline(&stages, &b);
    base.stages[1].claim_colour = None;

    let mut register = EventRegister::new();
    let refusal = register.offer(&revocation()).expect("refusal");
    register
        .offer(&event_text(
            RECEIPT,
            "card-maintainer",
            "admission-reviewer",
            "scope narrowed",
            "Downgrade(Estimated)",
        ))
        .expect("downgrade");

    let mut derived = derive(&stages, &b, &base.stages, &register);
    assert_eq!(derived.len(), 2);
    // Vary the order presented to the judge, independently of event id ordering.
    for _ in 0..2 {
        derived.reverse();
        let invs = invalidations(&stages, &derived);
        assert_eq!(invs.len(), 6); // a, b and the pre-phase d for each event
        for prior in [
            Some((base.stages.as_slice(), base.contexts.as_slice())),
            None,
        ] {
            let check = |a, b| {
                let mut now = baseline(&stages);
                now[0] = a;
                now[1] = b;
                for (rec, spec) in now.iter_mut().zip(&stages) {
                    rec.verdict = judge_stage(spec, Phase::M0, &rec.outcome, &invs);
                }
                judge(
                    &stages,
                    Phase::M0,
                    prior,
                    &mut now,
                    &base.contexts,
                    &derived,
                    &invs,
                )
            };
            let withdraw = |stage| record(&stages, stage, refused(&refusal), None, &[]);
            let evaluate =
                |stage, colour| record(&stages, stage, StageOutcome::Evaluated, colour, &[]);
            let clean = check(withdraw("a"), withdraw("b"));
            assert!(clean.integrity.is_empty() && clean.regressions.is_empty());
            assert_eq!(
                clean.withdrawn,
                BTreeSet::from(["a".to_owned(), "b".to_owned()])
            );

            let estimated = check(
                evaluate("a", Some("Estimated")),
                evaluate("b", Some("Estimated")),
            );
            assert_eq!(estimated.integrity.len(), 2);
            assert!(
                estimated
                    .integrity
                    .iter()
                    .all(|reason| reason.contains(&refusal))
            );
            assert!(estimated.withdrawn.is_empty());

            let missing = check(withdraw("a"), evaluate("b", None));
            assert_eq!(missing.integrity.len(), 1);
            assert!(missing.integrity[0].contains("stage `b`"));
            assert!(missing.integrity[0].contains(&refusal));
            assert_eq!(missing.withdrawn, BTreeSet::from(["a".to_owned()]));
        }
    }
}

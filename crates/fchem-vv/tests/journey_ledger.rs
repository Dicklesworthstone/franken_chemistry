//! BD-068.01: the ledger path a requested journey run takes (`fchem_vv::journey::ledger`; plan §37.0, §37.2
//! INV-WEDGE-03, §47.3), over the BD-068.08 revocation fixture (`J-A-01`, profile `known-answer`).
//!
//! | Planted (each must hold) | Honest (must pass) |
//! |---|---|
//! | a free-text record and a misnamed record in the ledger are rejected, reported and derive nothing | the registered revocation sent as a ledger file, with run 1 as the baseline: exactly `recipe` and `latent_budget` refuse `FCHEM-CLM-NO-ADMISSION`, integrity passes |
//! | a runner withdrawing `recipe` under only rejected records: a regression, journey red | no ledger: every stage gets a context, no invalidation, integrity passes, and every stage record and the verdict are those of the run without the ledger path |
//! | a baseline of another profile, or an event file name with a path: refused | |
//!
//! In each run the ratchet is applied before the lines are built: the `receipt` line's digest is the digest of the
//! receipt as returned. Each test writes one §56.0 line (bead `BD-068.01`, journey `J-A-01`). Green does NOT prove an
//! event's attribution (OPEN-OWN-100), that xtask keeps the right baseline (xtask's `journey run` tests), or anything
//! about the formulation.

#[path = "support/revocation.rs"]
mod revocation;
mod support;

use std::time::Instant;

use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::bundle::{Bundle, hex};
use fchem_vv::journey::entry::{self, Request, workspace_corpus};
use fchem_vv::journey::invalidation::{EventRegister, EventRejection};
use fchem_vv::journey::ledger::{self, LedgerInputs, Ratcheted};
use fchem_vv::journey::reach::{Consumed, Destination};
use fchem_vv::journey::receipt::StageRecord;
use fchem_vv::journey::runner::{
    Attempt, Execution, Library, RunConfig, StageContext, StageImpl, StageReport,
};
use fchem_vv::journey::{IntegrityStatus, JourneyVerdict, StageOutcome, StageVerdict, stages};
use revocation::{Fixture, NO_ADMISSION, PROFILE, fixture, stage};
use support::Log;

const BEAD: &str = "BD-068.01";

fn request(fx: &Fixture, profile: &str) -> Request {
    Request {
        bundle: Bundle::from_files(fx.files.clone()).expect("bundle"),
        id: Some("J-A-01".into()),
        config: RunConfig {
            phase: fchem_vv::journey::Phase::M0,
            host: entry::local_host(),
            max_attempts: 1,
            claims_rows: support::claims_rows(),
            invalidations: Vec::new(),
            events: EventRegister::new(),
            git_rev: fchem_vv::harness::log::git_rev(),
            toolchain: "unrecorded".into(),
            crates_linked: [
                "fchem-admit",
                "fchem-claim",
                "fchem-formulation",
                "fchem-packs",
                "fchem-runtime",
                "fchem-specimen",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            profile: Some(profile.to_owned()),
            corpus: Some(workspace_corpus()),
            rights: None,
        },
        bead: Some(BEAD.into()),
    }
}

/// The `FCHEM_JOURNEY_EVENTS` value for `files`.
fn events_var(files: &[(&str, &[u8])]) -> String {
    files
        .iter()
        .map(|(name, bytes)| format!("{}:{}", hex(name.as_bytes()), hex(bytes)))
        .collect::<Vec<_>>()
        .join(",")
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("scratch");
    d
}

/// The `receipt` line names the digest of the receipt as returned: the ratchet ran before the lines were built.
fn receipt_line_matches(r: &Ratcheted) -> bool {
    let digest = b3(r.executed.receipt.render().as_bytes());
    r.executed.lines.iter().any(|l| {
        l.contains("\"stage\":\"receipt\"") && l.contains(&format!("\"receipt\":\"{digest}\""))
    })
}

fn log_line(arm: &str, r: &Ratcheted, ok: bool, t: Instant) -> LogLine {
    let now = &r.executed.receipt;
    let recipe = stage(now, "recipe");
    LogLine::check(BEAD, format!("ledger/{arm}"), t)
        .journey(&now.journey, "fchem-vv")
        .outcome(recipe.outcome.label())
        .refusal(recipe.outcome.refusal())
        .input("receipt", b3(now.render().as_bytes()))
        .input("ratchet", b3(ledger::summary_json(r).as_bytes()))
        .extra(
            "result",
            json_str(if ok { "as-expected" } else { "unexpected" }),
        )
        .extra("journey_verdict", json_str(now.verdict().label()))
}

/// A planted recipe stage that withdraws its output with no registered event behind it.
struct Withdraws;

impl StageImpl for Withdraws {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, _ctx: &mut StageContext<'_>) -> Attempt {
        Attempt::Done(StageReport {
            outcome: StageOutcome::Refused {
                code: NO_ADMISSION.into(),
                decides: "withdrawn: evidence changed".into(),
            },
            produced: Vec::new(),
            consumed: vec![Consumed {
                krate: "fchem-admit".into(),
                operation: "planted: a withdrawal no registered event derives".into(),
                into: Destination::Refusal(NO_ADMISSION.into()),
            }],
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}

fn withdrawing_library() -> Library {
    let mut lib = stages::library();
    lib.register("fchem-formulation", "recipe", Box::new(Withdraws));
    lib
}

#[test]
fn a_rejected_event_record_is_reported_and_derives_nothing() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_01_rejected");
    let record = fx.event.encode();
    let misnamed = format!("{}.event", "0".repeat(64));
    let events = events_var(&[
        ("free-text.event", b"evidence changed"),
        (&misnamed, record.as_bytes()),
    ]);
    let baseline = hex(fx.baseline.render().as_bytes());
    let inputs = ledger::inputs_from(
        Some(events.as_str()),
        Some(baseline.as_str()),
        &scratch("bd068_01_rejected"),
    )
    .expect("ledger inputs");
    let kinds: Vec<&EventRejection> = inputs.rejected.iter().map(|(_, why)| why).collect();
    assert!(
        inputs.register.is_empty(),
        "no record is registered: {:?}",
        inputs.rejected
    );
    assert!(
        matches!(
            kinds.as_slice(),
            [EventRejection::MisnamedFile(_), EventRejection::FreeText(_)]
        ),
        "{kinds:?}"
    );
    // A runner withdrawing `recipe` under only rejected records: nothing derives it, so it is a regression.
    let r =
        ledger::execute(&request(&fx, PROFILE), &withdrawing_library(), &inputs).expect("the run");
    let now = &r.executed.receipt;
    let summary = ledger::summary_json(&r);
    let ok = r.report.derived.is_empty()
        && now.invalidations.is_empty()
        && r.rejected.len() == 2
        && summary.contains("\"file\":\"free-text.event\"")
        && r.report
            .regressions
            .iter()
            .any(|x| x.contains("stage `recipe`"))
        && matches!(stage(now, "recipe").verdict, StageVerdict::Red(_))
        && matches!(now.verdict(), JourneyVerdict::Red(_))
        && receipt_line_matches(&r);
    let mut log = Log::new("bd068_01_rejected.jsonl");
    log.push(log_line("planted/rejected-records", &r, ok, t));
    log.finish();
    assert!(
        ok,
        "expected the records rejected, nothing derived and the journey red: {summary}\n{:?}",
        now.verdict()
    );
}

#[test]
fn the_registered_revocation_through_the_ledger_withdraws_two_stages_and_integrity_passes() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_01_honest");
    let record = fx.event.encode();
    let name = EventRegister::file_name(&fx.event);
    let events = events_var(&[(&name, record.as_bytes())]);
    let baseline = hex(fx.baseline.render().as_bytes());
    let inputs = ledger::inputs_from(
        Some(events.as_str()),
        Some(baseline.as_str()),
        &scratch("bd068_01_honest"),
    )
    .expect("ledger inputs");
    assert!(
        inputs.rejected.is_empty() && inputs.register.contains(&fx.event_id),
        "{:?}",
        inputs.rejected
    );
    let r = ledger::execute(&request(&fx, PROFILE), &stages::library(), &inputs).expect("the run");
    let now = &r.executed.receipt;
    let mut failures = fx.honest_failures(now, &r.report);
    if now.invalidations != fx.derived_invalidations() {
        failures.push(format!("invalidations {:?}", now.invalidations));
    }
    if now.integrity != IntegrityStatus::Pass {
        failures.push(format!("integrity {:?}", now.integrity));
    }
    if !receipt_line_matches(&r) {
        failures.push("the receipt line does not name the ratcheted receipt".into());
    }
    let summary = ledger::summary_json(&r);
    if !summary.contains(&fx.event_id)
        || !summary.contains("\"withdrawn\":[\"latent_budget\",\"recipe\"]")
    {
        failures.push(format!("summary {summary}"));
    }
    let mut log = Log::new("bd068_01_honest.jsonl");
    log.push(log_line(
        "honest/registered-revocation",
        &r,
        failures.is_empty(),
        t,
    ));
    log.finish();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn with_no_ledger_every_stage_gets_a_context_and_nothing_is_invalidated() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_01_empty");
    let inputs = LedgerInputs::default();
    let r = ledger::execute(&request(&fx, PROFILE), &stages::library(), &inputs).expect("the run");
    // The same run without the ledger path: with no ledger, the ratchet adds contexts and changes no outcome and no
    // verdict (the fixture's own verdict is whatever the claims registry makes it; this test does not judge it).
    let plain = entry::execute(&request(&fx, PROFILE), &stages::library()).expect("the plain run");
    let now = &r.executed.receipt;
    // A stage's typed result (its wall time `charged_ms` differs run to run).
    let typed = |s: &[StageRecord]| -> Vec<_> {
        s.iter()
            .map(|x| {
                (
                    x.name.clone(),
                    x.outcome.clone(),
                    x.verdict.clone(),
                    x.claim_colour.clone(),
                    x.admission_policy.clone(),
                )
            })
            .collect()
    };
    let checks = [
        (
            "a context per stage",
            now.contexts.len() == now.stages.len(),
        ),
        ("no invalidation", now.invalidations.is_empty()),
        ("integrity pass", now.integrity == IntegrityStatus::Pass),
        ("no regression", r.report.regressions.is_empty()),
        (
            "every stage as without the ledger path",
            typed(&now.stages) == typed(&plain.receipt.stages),
        ),
        (
            "the verdict as without the ledger path",
            now.verdict() == plain.receipt.verdict(),
        ),
        (
            "an empty-ledger summary",
            ledger::summary_json(&r)
                .starts_with("{\"events\":[],\"rejected\":[],\"baseline\":null"),
        ),
        (
            "the receipt line names the ratcheted receipt",
            receipt_line_matches(&r),
        ),
    ];
    let failed: Vec<&str> = checks
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(n, _)| *n)
        .collect();
    let ok = failed.is_empty();
    let mut log = Log::new("bd068_01_empty.jsonl");
    log.push(log_line("honest/no-ledger", &r, ok, t));
    log.finish();
    assert!(
        ok,
        "{failed:?}; summary {}; {:?}",
        ledger::summary_json(&r),
        r.report
    );
}

#[test]
fn a_baseline_of_another_profile_or_a_path_in_an_event_name_is_refused() {
    let fx = fixture(BEAD, "bd068_01_refused");
    let inputs = LedgerInputs {
        baseline: Some(fx.baseline.clone()),
        ..LedgerInputs::default()
    };
    let err =
        ledger::execute(&request(&fx, "real-anchor"), &stages::library(), &inputs).unwrap_err();
    assert!(
        err.contains("the baseline receipt is journey `J-A-01` profile Some(\"known-answer\")"),
        "{err}"
    );
    for name in ["../x.event", "sub/x.event", ".hidden.event", "x.txt"] {
        assert!(
            ledger::decode_events(&events_var(&[(name, b"x")])).is_err(),
            "{name}"
        );
    }
    assert!(ledger::inputs_from(None, Some("zz"), &scratch("bd068_01_badhex")).is_err());
    assert!(
        ledger::inputs_from(
            None,
            Some(hex(b"not a receipt").as_str()),
            &scratch("bd068_01_badjson")
        )
        .is_err()
    );
}

#[test]
fn decode_events_refuses_duplicate_case_colliding_and_nul_event_names() {
    let lower = format!("{}.event", "a".repeat(64));
    let upper = format!("{}.event", "A".repeat(64));
    let renamed = format!("{}.event", "0".repeat(64));
    assert!(
        ledger::decode_events(&events_var(&[(&lower, b"valid"), (&lower, b"valid")])).is_err(),
        "exact duplicate with same bytes"
    );
    assert!(
        ledger::decode_events(&events_var(&[
            (&lower, b"valid"),
            (&lower, b"evidence changed"),
        ]))
        .is_err(),
        "exact duplicate with different bytes"
    );
    assert!(
        ledger::decode_events(&events_var(&[
            (&upper, b"evidence changed"),
            (&lower, b"valid"),
        ]))
        .is_err(),
        "ASCII case-colliding names"
    );
    assert!(
        ledger::decode_events(&events_var(&[("bad\0.event", b"x")])).is_err(),
        "NUL byte in event filename"
    );

    let allowed: [(&str, &[u8]); 3] = [
        (&lower, b"valid"),
        (&renamed, b"valid"),
        ("free-text.event", b"evidence changed"),
    ];
    let decoded = ledger::decode_events(&events_var(&allowed))
        .expect("distinct canonical, renamed, and free-text names decode");
    assert_eq!(decoded.len(), allowed.len());
    for ((name, bytes), (want_name, want_bytes)) in decoded.iter().zip(allowed) {
        assert_eq!((name.as_str(), bytes.as_slice()), (want_name, want_bytes));
    }
}

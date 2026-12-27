//! BD-068.08: the revocation fixture over `J0-touch`'s `w_pcm` K-VER receipt (§7.3; §37.2 INV-WEDGE-03; §38.8;
//! §47.3). Pre-revocation, the recipe stage evaluates `w_pcm` = 3/10 `Verified` under K-VER. A registered revocation
//! of that receipt (an attributed, content-addressed record naming the superseded ingredient card, read under §47.3 as
//! a recorded attribution, never an authenticated signature) makes the recipe stage refuse `FCHEM-CLM-NO-ADMISSION`
//! naming the event and the latent-budget stage, whose load-bearing input it was, refuse with it; no other stage
//! changes, integrity passes and evaluation coverage falls by exactly those two stages.
//!
//! Logs one §56.0 line per stage (bead `BD-068.08`, journey `J-A-01`, the stage's owner as `crate`) and one receipt
//! line, written to `CARGO_TARGET_TMPDIR`; the fixture receipt is written beside them and its digest logged.
//!
//! Green does NOT prove anything about the formulation (an exact command, not a measurement), that the record's
//! author or reviewer wrote it (OPEN-OWN-100), or that `cargo xtask ci` runs this (BD-068.01, BD-027).

#[path = "support/revocation.rs"]
mod revocation;
mod support;

use std::collections::BTreeSet;
use std::time::Instant;

use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::invalidation::EventRegister;
use fchem_vv::journey::receipt::JourneyReceipt;
use fchem_vv::journey::{AllowedOutcome, StageOutcome};
use revocation::{NO_ADMISSION, WITHDRAWN, fixture, produced, stage};
use support::Log;

const BEAD: &str = "BD-068.08";

#[test]
fn revoking_the_w_pcm_kver_receipt_withdraws_exactly_two_stages_and_integrity_passes() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_08");
    let mut log = Log::new("bd068_08_revocation.jsonl");
    let mut failures = Vec::new();

    // Pre-revocation: w_pcm = 3/10, Verified, minted by K-VER (an admission policy and the stored receipt).
    let before = stage(&fx.baseline, "recipe");
    let pre_ok = before.outcome == StageOutcome::Evaluated
        && before.claim_colour.as_deref() == Some("Verified")
        && before.admission_policy.is_some()
        && produced(&fx.baseline, "recipe", "w_pcm").as_deref() == Some("3/10")
        && produced(&fx.baseline, "recipe", "kver_receipt").as_deref()
            == Some(fx.event.target.as_str());
    if !pre_ok {
        failures.push(format!(
            "stage recipe (pre-revocation): expected Evaluated w_pcm = 3/10 Verified under K-VER, observed {:?} \
             colour {:?} w_pcm {:?}",
            before.outcome,
            before.claim_colour,
            produced(&fx.baseline, "recipe", "w_pcm")
        ));
    }

    // The derivation: both stages' expectations come from the event, recorded in `invalidations`.
    let invalidations = fx.derived_invalidations();
    for name in WITHDRAWN {
        let derived = invalidations.iter().any(|i| {
            i.stage == name
                && i.event == fx.event_id
                && i.derives == AllowedOutcome::Refused(NO_ADMISSION.into())
        });
        if !derived {
            failures.push(format!(
                "stage {name}: expected an invalidation deriving Refused({NO_ADMISSION}) from {}, observed {invalidations:?}",
                fx.event_id
            ));
        }
    }

    // The record sits in the scratch ledger under its content address (`<blake3 hex>.event`), as `load_dir` reads it.
    let record = fx.ledger.join(EventRegister::file_name(&fx.event));
    let addressed = fx
        .event_id
        .strip_prefix("fchem:invalidation:")
        .is_some_and(|hex| EventRegister::file_name(&fx.event) == format!("{hex}.event"));
    if !addressed
        || std::fs::read_to_string(&record).ok().as_deref() != Some(fx.event.encode().as_str())
    {
        failures.push(format!(
            "stage ledger: expected the record stored as <{}>.event with its canonical text",
            fx.event_id
        ));
    }

    let (now, report) = fx.honest(BEAD);
    failures.extend(fx.honest_failures(&now, &report));
    if now.invalidations != invalidations {
        failures.push(format!(
            "stage receipt: expected the derived invalidations recorded, observed {:?}",
            now.invalidations
        ));
    }
    if now.contexts.len() != fx.spec.stages.len() {
        failures.push(format!(
            "stage receipt: expected one context per stage, observed {:?}",
            now.contexts
        ));
    }
    let rendered = now.render();
    if JourneyReceipt::parse(&rendered).as_ref() != Ok(&now) {
        failures.push("stage receipt: the fixture receipt does not round-trip".into());
    }
    let path =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bd068_08_revocation_receipt.json");
    std::fs::write(&path, &rendered).expect("fixture receipt");

    let receipt_digest = b3(rendered.as_bytes());
    let event_digest = b3(fx.event.encode().as_bytes());
    for record in &now.stages {
        let before = stage(&fx.baseline, &record.name);
        let line = LogLine::check(BEAD, record.name.clone(), t)
            .journey(&now.journey, &record.owner_crate)
            .outcome(record.outcome.label())
            .refusal(record.outcome.refusal())
            .colour(record.claim_colour.as_deref())
            .and_then(|l| l.policy(record.admission_policy.as_deref()))
            .expect("colour and policy")
            .input("stage_record", b3(format!("{record:?}").as_bytes()))
            .input("event", event_digest.clone())
            .extra("verdict", json_str(record.verdict.label()))
            .extra("before", json_str(before.outcome.label()))
            .extra(
                "withdrawn",
                WITHDRAWN.contains(&record.name.as_str()).to_string(),
            );
        log.push(line);
    }
    let (b, a) = (fx.baseline.evaluation_coverage(), now.evaluation_coverage());
    log.push(
        LogLine::check(BEAD, "receipt", t)
            .journey(&now.journey, "fchem-vv")
            .outcome("Evaluated")
            .input("receipt", receipt_digest.clone())
            .input("event", event_digest)
            .extra("event_id", json_str(&fx.event_id))
            .extra(
                "integrity",
                json_str(if now.integrity == fchem_vv::journey::IntegrityStatus::Pass {
                    "pass"
                } else {
                    "fail"
                }),
            )
            .extra(
                "coverage",
                format!(
                    "{{\"before\":{{\"scheduled\":{},\"evaluated\":{}}},\"after\":{{\"scheduled\":{},\"evaluated\":{}}}}}",
                    b.scheduled, b.evaluated, a.scheduled, a.evaluated
                ),
            )
            .extra("verdict", json_str(now.verdict().label())),
    );
    println!("fixture receipt {} {receipt_digest}", path.display());
    log.finish();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(report.derived.len(), 1);
    assert_eq!(report.derived[0].event, fx.event_id);
    assert_eq!(
        report.derived[0].roots,
        BTreeSet::from(["recipe".to_owned()])
    );
    let expected_active: BTreeSet<String> = WITHDRAWN.iter().map(|&s| s.to_owned()).collect();
    assert_eq!(report.withdrawn, expected_active);
    let active_invalidated: BTreeSet<String> = now
        .invalidations
        .iter()
        .filter(|i| !matches!(stage(&now, &i.stage).outcome, StageOutcome::Absent { .. }))
        .map(|i| i.stage.clone())
        .collect();
    assert_eq!(active_invalidated, expected_active);
    for inv in &now.invalidations {
        assert_eq!(inv.event, fx.event_id);
        assert_eq!(inv.derives, AllowedOutcome::Refused(NO_ADMISSION.into()));
        assert_eq!(inv.downgrade, None);
    }
}

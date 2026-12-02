//! BD-068.09: the PD-453 arms of INV-WEDGE-03 (§37.2), both ways, registered under G-WEDGE-00 in
//! `src/planted/entries.rs` and listed in `CONTRACT.md`'s conformance table (§48.2).
//!
//! | Planted (each must fail) | Honest (must pass) |
//! |---|---|
//! | a runner still emitting the former `Verified` grant after the event: integrity fails | the registered revocation: |
//! | a runner refusing with the context digest unchanged and no event: a regression | two stages refuse |
//! | a free-text "evidence changed" label offered as the event: rejected, ratchet in force, journey red | `FCHEM-CLM-NO-ADMISSION`, integrity passes, coverage falls by exactly two |
//!
//! A planted test passes when the ratchet catches its runner. Each writes one §56.0 line (bead `BD-068.09`, stage
//! `arm/pd-453/<planted|honest>`, journey `J-A-01`, crate `fchem-vv`). Green does NOT prove anything about the
//! formulation, that an event's attribution is authentic (OPEN-OWN-100), or that `cargo xtask ci` runs the arms
//! (BD-068.01, BD-027).

#[path = "support/revocation.rs"]
mod revocation;
mod support;

use std::time::Instant;

use fchem_vv::gauntlet::{GateId, PlantedDefectId};
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::invalidation::{EventRegister, EventRejection};
use fchem_vv::journey::reach::{Consumed, Destination};
use fchem_vv::journey::receipt::JourneyReceipt;
use fchem_vv::journey::runner::{
    Attempt, Execution, Library, StageContext, StageImpl, StageReport,
};
use fchem_vv::journey::{
    AllowedOutcome, IntegrityStatus, Invalidation, JourneyVerdict, StageOutcome, StageVerdict,
    stages,
};
use fchem_vv::planted::{PlantedArm, entries};
use revocation::{Fixture, NO_ADMISSION, fixture, stage};
use support::Log;

const BEAD: &str = "BD-068.09";
const LABEL: &str = "evidence changed";

/// The planted tests and the honest control, as registered and listed.
const PLANTED: [(&str, &str); 3] = [
    (
        "ratchet-stale-grant",
        "pd_453_planted_runner_emitting_the_former_verified_grant_fails_integrity",
    ),
    (
        "ratchet-unchanged-context",
        "pd_453_planted_runner_refusing_with_an_unchanged_context_fails_as_a_regression",
    ),
    (
        "ratchet-free-text",
        "pd_453_planted_free_text_evidence_changed_label_leaves_the_ratchet_in_force",
    ),
];
const HONEST: &str = "pd_453_honest_registered_revocation_passes";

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
                decides: format!("withdrawn: {LABEL}"),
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

fn arm_line(
    direction: &str,
    arm: &str,
    fx: &Fixture,
    now: &JourneyReceipt,
    caught: bool,
    t: Instant,
) -> LogLine {
    let recipe = stage(now, "recipe");
    LogLine::check(BEAD, format!("arm/pd-453/{direction}"), t)
        .journey(&now.journey, "fchem-vv")
        .outcome(recipe.outcome.label())
        .refusal(recipe.outcome.refusal())
        .input("receipt", b3(now.render().as_bytes()))
        .input("event", b3(fx.event.encode().as_bytes()))
        .extra("arm", json_str(arm))
        .extra("gate", json_str("G-WEDGE-00"))
        .extra("planted_defect", json_str("PD-453"))
        .extra(
            "ratchet_result",
            json_str(if caught { "as-expected" } else { "unexpected" }),
        )
        .extra("journey_verdict", json_str(now.verdict().label()))
}

fn red_with(now: &JourneyReceipt, needle: &str) -> bool {
    matches!(now.verdict(), JourneyVerdict::Red(reasons) if reasons.iter().any(|r| r.contains(needle)))
}

/// Planted: the runner never sees the register, so `recipe` still mints `Verified` (and the latent budget still
/// evaluates) after the event. Integrity fails naming the former grant, and the journey is red.
#[test]
fn pd_453_planted_runner_emitting_the_former_verified_grant_fails_integrity() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_09_stale");
    let mut now = fx
        .rerun(
            BEAD,
            &stages::library(),
            fx.derived_invalidations(),
            EventRegister::new(),
        )
        .receipt;
    let report = fx.apply(&mut now, &fx.register);
    let recipe = stage(&now, "recipe");
    let caught = recipe.outcome == StageOutcome::Evaluated
        && recipe.claim_colour.as_deref() == Some("Verified")
        && matches!(&now.integrity, IntegrityStatus::Fail(r)
            if r.iter().any(|x| x.contains("stage `recipe` still emits the former grant `Verified`")))
        && red_with(
            &now,
            "integrity: stage `recipe` still emits the former grant",
        );
    let mut log = Log::new("bd068_09_stale_grant.jsonl");
    log.push(arm_line("planted", PLANTED[0].0, &fx, &now, caught, t));
    log.finish();
    assert!(
        caught,
        "stage arm/pd-453/planted (stale grant): expected integrity Fail naming the former `Verified` grant and a red \
         journey, observed {:?} {:?}; ratchet {report:?}",
        now.integrity,
        now.verdict()
    );
}

/// Planted: with no event registered, a replaced recipe adapter refuses `FCHEM-CLM-NO-ADMISSION`. Its context digest
/// equals run 1's, so the ratchet marks the refusal a regression and the journey is red.
#[test]
fn pd_453_planted_runner_refusing_with_an_unchanged_context_fails_as_a_regression() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_09_context");
    let mut now = fx
        .rerun(
            BEAD,
            &withdrawing_library(),
            Vec::new(),
            EventRegister::new(),
        )
        .receipt;
    let report = fx.apply(&mut now, &EventRegister::new());
    let context = |r: &JourneyReceipt| {
        r.contexts
            .iter()
            .find(|c| c.stage == "recipe")
            .map(|c| c.context.clone())
    };
    let unchanged = context(&now).is_some() && context(&now) == context(&fx.baseline);
    let caught = unchanged
        && report
            .regressions
            .iter()
            .any(|r| r.contains("stage `recipe`"))
        && matches!(&stage(&now, "recipe").verdict, StageVerdict::Red(why) if why.contains("regression (INV-WEDGE-03)"))
        && red_with(&now, "regression (INV-WEDGE-03): stage `recipe`");
    let mut log = Log::new("bd068_09_unchanged_context.jsonl");
    log.push(arm_line("planted", PLANTED[1].0, &fx, &now, caught, t));
    log.finish();
    assert!(
        caught,
        "stage arm/pd-453/planted (unchanged context): expected a regression on `recipe` under its unchanged context \
         {:?}, observed {report:?} {:?}",
        context(&fx.baseline),
        now.verdict()
    );
}

/// Planted: the free-text label "evidence changed" is offered as the event and rejected; a runner withdraws `recipe`
/// and the latent budget under the label anyway. The label's invalidations are dropped, the ratchet stays in force
/// (the withdrawal is a regression) and the journey is red.
#[test]
fn pd_453_planted_free_text_evidence_changed_label_leaves_the_ratchet_in_force() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_09_free_text");
    let mut register = EventRegister::new();
    let offered = register.offer(LABEL);
    let label = |name: &str| Invalidation {
        stage: name.into(),
        event: LABEL.into(),
        derives: AllowedOutcome::Refused(NO_ADMISSION.into()),
        downgrade: None,
    };
    let mut now = fx
        .rerun(
            BEAD,
            &withdrawing_library(),
            vec![label("recipe"), label("latent_budget")],
            register.clone(),
        )
        .receipt;
    let report = fx.apply(&mut now, &register);
    let caught = matches!(offered, Err(EventRejection::FreeText(_)))
        && register.is_empty()
        && report.rejected.len() == 2
        && now.invalidations.is_empty()
        && report
            .regressions
            .iter()
            .any(|r| r.contains("stage `recipe`"))
        && matches!(stage(&now, "recipe").verdict, StageVerdict::Red(_))
        && red_with(&now, "regression (INV-WEDGE-03): stage `recipe`");
    let mut log = Log::new("bd068_09_free_text.jsonl");
    log.push(arm_line("planted", PLANTED[2].0, &fx, &now, caught, t));
    log.finish();
    assert!(
        caught,
        "stage arm/pd-453/planted (free text): expected the label rejected, the ratchet in force and the journey red, \
         observed offer {offered:?}, {report:?}, {:?}",
        now.verdict()
    );
}

/// Honest: the registered revocation withdraws exactly `recipe` and `latent_budget` with `FCHEM-CLM-NO-ADMISSION`
/// naming the event; integrity passes and coverage falls by exactly two.
#[test]
fn pd_453_honest_registered_revocation_passes() {
    let t = Instant::now();
    let fx = fixture(BEAD, "bd068_09_honest");
    let (now, report) = fx.honest(BEAD);
    let failures = fx.honest_failures(&now, &report);
    let mut log = Log::new("bd068_09_honest.jsonl");
    log.push(arm_line(
        "honest",
        "ratchet-registered-revocation",
        &fx,
        &now,
        failures.is_empty(),
        t,
    ));
    log.finish();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// §48.2: each PD-453 arm has its `CONTRACT.md` conformance entry naming INV-WEDGE-03, PD-453 and its tests, and is
/// registered under G-WEDGE-00 with PD-453 in BD-058's registry (CGR-06).
#[test]
fn pd_453_arms_are_listed_in_the_contract_and_registered() {
    let t = Instant::now();
    let contract = include_str!("../CONTRACT.md");
    let pairs = entries::registered_pairs();
    let mut failures = Vec::new();
    for (arm, test) in PLANTED {
        let listed = contract.lines().any(|l| {
            l.starts_with("| G-WEDGE-00")
                && l.contains("INV-WEDGE-03")
                && l.contains("PD-453")
                && l.contains(&format!("`ratchet_pd453::{test}`"))
                && l.contains(&format!("`ratchet_pd453::{HONEST}`"))
        });
        if !listed {
            failures.push(format!(
                "CONTRACT.md has no INV-WEDGE-03 / PD-453 row for {test}"
            ));
        }
        let registered = pairs.iter().any(|p| {
            p.gate == GateId::G_WEDGE_00
                && p.arm == arm
                && matches!(&p.planted, PlantedArm::Defect { id, test: f }
                    if *id == PlantedDefectId::PD_453 && f.file == "tests/ratchet_pd453.rs" && f.test == test)
                && p.honest.file == "tests/ratchet_pd453.rs"
                && p.honest.test == HONEST
        });
        if !registered {
            failures.push(format!(
                "entries.rs registers no G-WEDGE-00 `{arm}` pair with PD-453 for {test}"
            ));
        }
    }
    let mut log = Log::new("bd068_09_registration.jsonl");
    log.push(
        LogLine::check(BEAD, "arm/pd-453/registration", t)
            .outcome(if failures.is_empty() { "PASS" } else { "FAIL" })
            .input("contract", b3(contract.as_bytes())),
    );
    log.finish();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

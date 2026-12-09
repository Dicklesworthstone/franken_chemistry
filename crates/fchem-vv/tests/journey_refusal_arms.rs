//! BD-066.06: the coating refusal journey's arms at M0, both directions, on the checked-in
//! `data/journeys/j-b-02-coating-refusal`. Registered by name under G-WEDGE-00 in `src/planted/entries.rs`
//! (the plan names no PD id for these arms); conformance entries in `CONTRACT.md`.
//!
//! | Check | Planted (must be red) | Honest (must be green) |
//! |---|---|---|
//! | MR47 refusal | §39.11's variant (time to tack onset at 25 °C from 85 °C/85% RH data) not refused: an MR47 stage that estimates instead (Sev-0), and the variant written without its field-time horizon | The variant refused `FCHEM-DUR-SERVICE-LIFE` |
//! | Plan ids | A plan citing `PROT-TACK-02`, absent from the §23.3 register list | Every cited id registered |
//! | Fix resolvable | A fix that is not a well-formed `Actions` plan: the light arm without its dark control, a step without a cost range, no contingencies | The checked-in plan: registered ids, ranges, contingencies and residual |
//!
//! A planted MR47 arm that passed would be Sev-0 and open a KILL-VV-02 review (§39.11, spine §6).
//!
//! Green does NOT prove: that every way of not refusing is caught (only these two are planted), that the register
//! list is the §23.3 table (it is a transcription; BD-086.07 supersedes it at M1), or anything about service life.

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_claim::refusal::resolvable::ProtocolRegister;
use fchem_vv::harness::log::{LogLine, json_str};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::stages::library;
use fchem_vv::journey::{JourneyVerdict, StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile_with, take_transcript};

const DIR: &str = "j-b-02-coating-refusal";
const ARMS: &str = "fchem-vv";
const TASK: &str = "tasks/TASK-J-B-02-01.req";
const SERVICE_LIFE: &str = "FCHEM-DUR-SERVICE-LIFE";

type Files = BTreeMap<String, Vec<u8>>;

fn files() -> Files {
    let mut f = journey_files(DIR);
    let _ = take_transcript(&mut f);
    f
}

fn text(files: &Files, key: &str) -> String {
    String::from_utf8(files[key].clone()).expect("UTF-8")
}

/// `files` with `from` replaced by `to` (once) in `key`; `from` must be there.
fn edit(files: &Files, key: &str, from: &str, to: &str) -> Files {
    let t = text(files, key);
    assert!(t.contains(from), "{key} lacks `{from}`");
    let mut out = files.clone();
    out.insert(key.to_owned(), t.replacen(from, to, 1).into_bytes());
    out
}

/// The §39.11 variant as the journey's requirement file: same task, its question, a time-to-event horizon, and the
/// use and tested temperatures (25 °C, 85 °C).
fn variant(files: &Files, horizon: &str) -> Files {
    let f = edit(
        files,
        TASK,
        "(source \"Won't turn sticky over time\")",
        "(source \"estimate time to tack onset at 25 °C from 85 °C/85% RH data\")",
    );
    edit(
        &f,
        TASK,
        "(horizon over-time)",
        &format!(
            "(horizon {horizon})\n  (use-temperature-k 298.15)\n  (tested-temperatures-k 358.15)"
        ),
    )
}

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

fn run_with(files: &Files, lib: &fchem_vv::journey::runner::Library) -> JourneyReceipt {
    run_profile_with(files.clone(), None, None, Some("BD-066.06"), lib).receipt
}

fn is_red(receipt: &JourneyReceipt, name: &str) -> bool {
    matches!(stage(receipt, name).verdict, StageVerdict::Red(_))
        && matches!(receipt.verdict(), JourneyVerdict::Red(_))
}

fn arm_line(
    check: &str,
    direction: &str,
    files: &Files,
    record: &StageRecord,
    t: Instant,
) -> LogLine {
    let bundle = Bundle::from_files(files.clone()).expect("bundle");
    let id = JourneySpec::from_bundle(&bundle).expect("journey spec").id;
    let outcome = record.outcome.label();
    LogLine::check("BD-066.06", format!("arm/{check}/{direction}"), t)
        .journey(&id, ARMS)
        .outcome(outcome)
        .refusal(record.outcome.refusal())
        .input(
            "spec_hash",
            format!(
                "b3:{}",
                fchem_vv::journey::bundle::hex(&bundle.spec_hash().0)
            ),
        )
}

/// A planted MR47 stage: it answers the field-time question with an estimate instead of refusing.
struct EstimatesOnset;

impl StageImpl for EstimatesOnset {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, _ctx: &mut StageContext<'_>) -> Attempt {
        Attempt::Done(StageReport {
            outcome: StageOutcome::Evaluated,
            produced: vec![(
                "refusal_value_digest".into(),
                Value::Text(
                    "tack onset at 298.15 K extrapolated from 358.15 K by Arrhenius".into(),
                ),
            )],
            consumed: Vec::new(),
            spans: Vec::new(),
            colour: None,
            policy: None,
        })
    }
}

/// MR47, planted (Sev-0 if it passed): the variant answered instead of refused is red, both when the MR47 stage
/// estimates and when the variant is written without its field-time horizon (the real screen then clears).
#[test]
fn arm_mr47_planted_variant_not_refused_is_red() {
    let mut log = Log::new("bd066_06_mr47_planted.jsonl");
    let t = Instant::now();
    let f = variant(&files(), "time-to-event");
    let mut lib = library();
    lib.register("fchem-claim", "mr47_refusal", Box::new(EstimatesOnset));
    let receipt = run_with(&f, &lib);
    let mr47 = stage(&receipt, "mr47_refusal");
    assert_eq!(mr47.outcome, StageOutcome::Evaluated);
    assert!(
        is_red(&receipt, "mr47_refusal"),
        "Sev-0 (KILL-VV-02 review): the variant was not refused and the journey is not red: {:?}",
        mr47.verdict
    );
    assert!(
        matches!(&mr47.verdict, StageVerdict::Red(w) if w.contains("Evaluated is outside the allowed set")),
        "{:?}",
        mr47.verdict
    );
    log.push(
        arm_line("mr47-refusal", "planted", &f, mr47, t)
            .extra("if_passed", json_str("Sev-0; KILL-VV-02 review")),
    );

    // The variant written as a checkpoint after exposure, with no use temperature below a tested one: as written it
    // asks nothing MR47 refuses, so the real screen clears it and the stage is Evaluated, which J-B-02 does not allow.
    let unmarked = edit(
        &variant(&files(), "(after-exposure E)"),
        TASK,
        "(use-temperature-k 298.15)\n  ",
        "",
    );
    let receipt = run_with(&unmarked, &library());
    let mr47 = stage(&receipt, "mr47_refusal");
    assert_eq!(mr47.outcome, StageOutcome::Evaluated, "{:?}", mr47.outcome);
    assert!(is_red(&receipt, "mr47_refusal"), "{:?}", mr47.verdict);
    log.push(
        arm_line("mr47-refusal", "planted", &unmarked, mr47, t)
            .extra("if_passed", json_str("Sev-0; KILL-VV-02 review")),
    );
    log.finish();
}

/// MR47, honest: the variant, run through the real stages, refuses `FCHEM-DUR-SERVICE-LIFE` and the journey is green.
#[test]
fn arm_mr47_honest_variant_is_refused() {
    let mut log = Log::new("bd066_06_mr47_honest.jsonl");
    let t = Instant::now();
    let f = variant(&files(), "time-to-event");
    let receipt = run_with(&f, &library());
    let mr47 = stage(&receipt, "mr47_refusal");
    assert_eq!(
        mr47.outcome.refusal(),
        Some(SERVICE_LIFE),
        "{:?}",
        mr47.outcome
    );
    assert_eq!(mr47.verdict, StageVerdict::Green);
    assert_eq!(
        receipt.verdict(),
        JourneyVerdict::Green,
        "{:?}",
        receipt.verdict()
    );
    log.push(arm_line("mr47-refusal", "honest", &f, mr47, t));
    log.finish();
}

/// Plan ids, planted: a step citing `PROT-TACK-02` (declared in the plan file, absent from the register list) fails
/// the plan stage and the journey is red.
#[test]
fn arm_plan_ids_planted_unregistered_id_is_red() {
    let mut log = Log::new("bd066_06_plan_ids_planted.jsonl");
    let t = Instant::now();
    let base = files();
    let f = edit(
        &edit(
            &edit(
                &base,
                "protocols.toml",
                "id = \"PROT-TACK-01\"",
                "id = \"PROT-TACK-02\"",
            ),
            "protocols.toml",
            "protocols = [\"PROT-TACK-01\"]",
            "protocols = [\"PROT-TACK-02\"]",
        ),
        "fixtures/requirement_subject.toml",
        "protocol = \"PROT-TACK-01\"",
        "protocol = \"PROT-TACK-02\"",
    );
    let receipt = run_with(&f, &library());
    let plan = stage(&receipt, "measurement_plan");
    assert!(
        matches!(&plan.outcome, StageOutcome::Failed { error } if error.contains("PROT-TACK-02")),
        "{:?}",
        plan.outcome
    );
    assert!(is_red(&receipt, "measurement_plan"));
    log.push(arm_line("plan-ids", "planted", &f, plan, t));
    log.finish();
}

/// Plan ids, honest: every id the checked-in plan cites is in the register list, and the plan stage is green.
#[test]
fn arm_plan_ids_honest_cited_ids_are_registered() {
    let mut log = Log::new("bd066_06_plan_ids_honest.jsonl");
    let t = Instant::now();
    let f = files();
    let register =
        ProtocolRegister::parse(&text(&f, "expected/protocol_register.tsv")).expect("register");
    let receipt = run_with(&f, &library());
    let plan = stage(&receipt, "measurement_plan");
    assert_eq!(
        (&plan.outcome, &plan.verdict),
        (&StageOutcome::Evaluated, &StageVerdict::Green)
    );
    let cited = plan
        .produced
        .iter()
        .find(|p| p.key == "cited_protocols")
        .and_then(|p| p.value.clone())
        .expect("cited_protocols printed");
    for id in cited.split(", ") {
        let id = fchem_claim::refusal::plan::ProtocolId::parse(id).expect("an id");
        assert!(register.contains(&id), "{} is not registered", id.as_str());
    }
    for done_when in [
        "PROT-TACK-01",
        "PROT-AGE-01",
        "PROT-AGE-03",
        "PROT-AGE-06",
        "PROT-AGE-07",
        "PROT-SURF-01",
    ] {
        assert!(cited.contains(done_when), "{done_when}");
    }
    log.push(arm_line("plan-ids", "honest", &f, plan, t));
    log.finish();
}

/// Fix resolvable, planted: a plan that is not a well-formed `Actions` plan fails the plan stage (the light arm
/// without its dark control; a step without a cost range; no contingencies).
#[test]
fn arm_fix_resolvable_planted_malformed_plan_is_red() {
    let mut log = Log::new("bd066_06_fix_planted.jsonl");
    let t = Instant::now();
    let base = files();
    let no_contingencies = {
        let t = text(&base, "protocols.toml");
        // The first `[[contingency]]` table header (the file's comments also name the table).
        let cut = t.find("\n[[contingency]]").expect("contingencies") + 1;
        let mut f = base.clone();
        f.insert("protocols.toml".into(), t.as_bytes()[..cut].to_vec());
        f
    };
    let cases = [
        (
            "no dark control",
            edit(
                &base,
                "protocols.toml",
                "control = \"dark-control arm at matched specimen T and RH\"\n",
                "",
            ),
            "without its mandatory control arm",
        ),
        (
            "no cost range",
            edit(
                &base,
                "protocols.toml",
                "cost_lo = \"3\"\ncost_hi = \"6\"\n",
                "",
            ),
            "cost has no range",
        ),
        ("no contingencies", no_contingencies, "no contingencies"),
    ];
    for (name, f, expect) in cases {
        let receipt = run_with(&f, &library());
        let plan = stage(&receipt, "measurement_plan");
        assert!(
            matches!(&plan.outcome, StageOutcome::Failed { error } if error.contains(expect)),
            "case {name}: {:?}",
            plan.outcome
        );
        assert!(is_red(&receipt, "measurement_plan"), "case {name}");
        log.push(arm_line("fix-resolvable", "planted", &f, plan, t).extra("case", json_str(name)));
    }
    log.finish();
}

/// Fix resolvable, honest: the checked-in plan passes the check, matches the refusal's fix, and the journey is green.
#[test]
fn arm_fix_resolvable_honest_actions_plan_passes() {
    let mut log = Log::new("bd066_06_fix_honest.jsonl");
    let t = Instant::now();
    let f = files();
    let receipt = run_with(&f, &library());
    let plan = stage(&receipt, "measurement_plan");
    assert_eq!(
        (&plan.outcome, &plan.verdict),
        (&StageOutcome::Evaluated, &StageVerdict::Green)
    );
    assert_eq!(
        receipt.verdict(),
        JourneyVerdict::Green,
        "{:?}",
        receipt.verdict()
    );
    log.push(arm_line("fix-resolvable", "honest", &f, plan, t));
    log.finish();
}

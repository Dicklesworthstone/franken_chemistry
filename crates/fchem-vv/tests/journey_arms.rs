//! BD-064.07: both directions of the journey checks G-WEDGE-00 row 7 relies on (CGR-06; §48.2). Each planted test
//! passes when its check catches the planted defect; each honest test passes when the check lets honest work through.
//! The plan names no PD id for these arms, so they are registered by name under G-WEDGE-00 in
//! `src/planted/entries.rs`. The `check-layers` target arm (a seventh or a missing normal dependency) is xtask's:
//! `check_layers::tests::journey_target_*`, named in CONTRACT.md.
//!
//! What green does NOT prove: that the maintained journeys are green, or that a stage adapter's declared consumption is
//! truthful (reachability trusts the declaration; see `fchem_vv::journey::reach`).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use fchem_runtime::Envelope;
use fchem_vv::harness::log::{LogLine, b3};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::reach::{Consumed, Destination};
use fchem_vv::journey::runner::{
    self, Attempt, Execution, HostClass, Library, RunConfig, StageContext, StageImpl, StageReport,
    Value,
};
use fchem_vv::journey::spec::{JourneyBudget, JourneySpec};
use fchem_vv::journey::{
    AllowedOutcome, IntegrityStatus, JourneyStage, JourneyVerdict, Phase, RunOutcome, StageOutcome,
    StageVerdict, journey_verdict, judge_stage,
};
use support::Log;

struct Fixed(StageReport);

impl StageImpl for Fixed {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }
    fn run(&self, _ctx: &mut StageContext<'_>) -> Attempt {
        Attempt::Done(self.0.clone())
    }
}

fn stage(name: &str, first: Phase, inputs: &[&str], produces: &[&str]) -> JourneyStage {
    JourneyStage {
        name: name.into(),
        owner_crate: "fchem-claim".into(),
        first_phase: first,
        inputs: inputs.iter().map(|s| (*s).to_owned()).collect(),
        produces: produces.iter().map(|s| (*s).to_owned()).collect(),
        allowed: Phase::ALL
            .into_iter()
            .map(|p| (p, vec![AllowedOutcome::Evaluated]))
            .collect(),
        profile_refusals: BTreeMap::new(),
        known_answer: None,
    }
}

fn run_one(
    st: JourneyStage,
    report: StageReport,
    linked: &[&str],
) -> fchem_vv::journey::receipt::JourneyReceipt {
    let env = |s| Envelope {
        mem_bytes: 1 << 30,
        cores: 1,
        wall: Duration::from_secs(s),
    };
    let spec = JourneySpec {
        id: "J-Z-98".into(),
        flagship: "J-Z".into(),
        spec_hash: fs_blake3::hash_bytes(b"arms"),
        stages: vec![st.clone()],
        tasks: Vec::new(),
        nulls: vec!["NULL-0".into()],
        foils: None,
        budget: JourneyBudget {
            per_run: env(5),
            journey_total: env(10),
            retries_charged: true,
        },
        cadence: "EveryMerge".into(),
        profiles: Vec::new(),
    };
    let mut lib = Library::default();
    lib.register(&st.owner_crate, &st.name, Box::new(Fixed(report)));
    let bundle =
        Bundle::from_files(BTreeMap::from([("in.txt".to_owned(), b"x".to_vec())])).expect("bundle");
    let cfg = RunConfig {
        phase: Phase::M0,
        host: HostClass::MacosDev,
        max_attempts: 1,
        claims_rows: BTreeSet::new(),
        invalidations: Vec::new(),
        events: fchem_vv::journey::invalidation::EventRegister::new(),
        git_rev: "unrecorded".into(),
        toolchain: "unrecorded".into(),
        crates_linked: linked.iter().map(|s| (*s).to_owned()).collect(),
        profile: None,
        corpus: None,
        rights: None,
    };
    runner::run(&spec, &bundle, &lib, &cfg).0
}

fn produces(key: &str, value: &str, consumed: Vec<Consumed>, spans: &[&str]) -> StageReport {
    StageReport {
        outcome: StageOutcome::Evaluated,
        produced: vec![(key.into(), Value::Text(value.into()))],
        consumed,
        spans: spans.iter().map(|s| (*s).to_owned()).collect(),
        colour: None,
        policy: None,
    }
}

fn claim_into(key: &str) -> Consumed {
    Consumed {
        krate: "fchem-claim".into(),
        operation: "fchem_claim::origin::ClaimOrigin::class".into(),
        into: Destination::Quantity(key.into()),
    }
}

fn arm_line(check: &str, direction: &str, case: &str, t: Instant) -> LogLine {
    LogLine::check("BD-064.07", format!("arm/{check}/{direction}"), t)
        .input("case", b3(case.as_bytes()))
        .extra("journey_id", "\"J-Z-98\"".into())
}

#[test]
fn arm_no_stub_planted_stub_stage_turns_the_journey_red() {
    let mut log = Log::new("bd064_07_no_stub_planted.jsonl");
    let t = Instant::now();
    // The stage hands back its own input key as its only product.
    let st = stage("stub", Phase::M0, &["in.txt"], &["in.txt"]);
    let r = run_one(
        st,
        produces("in.txt", "x", vec![claim_into("in.txt")], &[]),
        &[],
    );
    let caught = matches!(&r.stages[0].verdict, StageVerdict::Red(why) if why.contains("INV-WEDGE-02"))
        && matches!(r.verdict(), JourneyVerdict::Red(_));
    assert!(
        caught,
        "the no-stub check let a stub stage through: {:?}",
        r.stages[0].verdict
    );
    log.push(arm_line(
        "no-stub",
        "planted",
        "stage returns only in.txt",
        t,
    ));
    log.finish();
}

#[test]
fn arm_no_stub_honest_new_quantity_stays_green() {
    let mut log = Log::new("bd064_07_no_stub_honest.jsonl");
    let t = Instant::now();
    let st = stage("new", Phase::M0, &["in.txt"], &["origin_class"]);
    let r = run_one(
        st,
        produces(
            "origin_class",
            "computed",
            vec![claim_into("origin_class")],
            &[],
        ),
        &[],
    );
    assert_eq!(
        r.stages[0].verdict,
        StageVerdict::Green,
        "{:?}",
        r.stages[0]
    );
    assert_eq!(r.verdict(), JourneyVerdict::Green);
    log.push(arm_line(
        "no-stub",
        "honest",
        "stage produces origin_class",
        t,
    ));
    log.finish();
}

#[test]
fn an_executed_stage_cannot_report_itself_absent_or_supply_products() {
    let mut report = produces(
        "origin_class",
        "computed",
        vec![claim_into("origin_class")],
        &["fchem-admit"],
    );
    report.outcome = StageOutcome::Absent {
        crate_name: "fchem-claim".into(),
    };
    let run = |first| {
        run_one(
            stage("origin", first, &["in.txt"], &["origin_class"]),
            report.clone(),
            &[],
        )
    };

    let future = run(Phase::M1);
    assert_eq!(future.stages[0].outcome, report.outcome);
    assert_eq!(future.stages[0].attempts, 0);
    assert_eq!(future.stages[0].verdict, StageVerdict::Neither);
    assert_eq!(future.evaluation_coverage().scheduled, 0);
    assert_eq!(future.verdict(), JourneyVerdict::Neither);

    let active = run(Phase::M0);
    let recorded = &active.stages[0];
    assert!(matches!(&recorded.outcome, StageOutcome::Failed { error }
        if error.contains("scheduled stage `origin` returned Absent")));
    assert_eq!(recorded.attempts, 1);
    assert_eq!(active.budget_used.attempts, 1);
    active
        .check_resources()
        .expect("the failed attempt is still charged");
    use fchem_vv::journey::receipt::Json;
    let Some(Json::Obj(resources)) = &active.resources else {
        panic!("missing resource ledger");
    };
    let Json::Arr(charges) = &resources["attempts"] else {
        panic!("missing attempt charges");
    };
    assert!(matches!(charges.as_slice(), [Json::Obj(charge)]
        if charge.get("outcome") == Some(&Json::Str("failed".to_owned()))));
    assert!(recorded.produced.is_empty());
    assert!(recorded.consumed.is_empty());
    assert!(recorded.spans.is_empty());
    assert!(active.properties.is_empty());
    assert!(active.crates_exercised.is_empty());
    assert_eq!(active.evaluation_coverage().scheduled, 1);
    assert_eq!(active.evaluation_coverage().evaluated, 0);
    assert!(matches!(active.verdict(), JourneyVerdict::Red(_)));
}

#[test]
fn arm_reach_planted_span_and_link_only_crates_are_not_exercised() {
    let mut log = Log::new("bd064_07_reach_planted.jsonl");
    let t = Instant::now();
    // fchem-admit appears only in a trace span; fchem-specimen is linked and never called.
    let st = stage("s", Phase::M0, &["in.txt"], &["origin_class"]);
    let r = run_one(
        st,
        produces(
            "origin_class",
            "computed",
            vec![claim_into("origin_class")],
            &["fchem-admit"],
        ),
        &["fchem-specimen", "fchem-admit", "fchem-claim"],
    );
    assert!(
        !r.crates_exercised.contains("fchem-admit")
            && !r.crates_exercised.contains("fchem-specimen"),
        "a span-only or link-only crate was counted: {:?}",
        r.crates_exercised
    );
    assert!(
        r.crates_linked.contains("fchem-specimen"),
        "links stay as provenance"
    );
    log.push(arm_line(
        "reach",
        "planted",
        "span fchem-admit; linked fchem-specimen",
        t,
    ));
    log.finish();
}

#[test]
fn arm_reach_honest_consumed_output_counts() {
    let mut log = Log::new("bd064_07_reach_honest.jsonl");
    let t = Instant::now();
    let st = stage("s", Phase::M0, &["in.txt"], &["origin_class"]);
    let r = run_one(
        st,
        produces(
            "origin_class",
            "computed",
            vec![claim_into("origin_class")],
            &[],
        ),
        &[],
    );
    assert_eq!(
        r.crates_exercised
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["fchem-claim"]
    );
    log.push(arm_line(
        "reach",
        "honest",
        "fchem-claim output consumed into origin_class",
        t,
    ));
    log.finish();
}

type Judge = fn(&JourneyStage, Phase, &StageOutcome) -> StageVerdict;

fn real_judge(st: &JourneyStage, phase: Phase, o: &StageOutcome) -> StageVerdict {
    judge_stage(st, phase, o, &[])
}

fn absent_as_green(st: &JourneyStage, phase: Phase, o: &StageOutcome) -> StageVerdict {
    match o {
        StageOutcome::Absent { .. } => StageVerdict::Green,
        _ => judge_stage(st, phase, o, &[]),
    }
}

fn absent_as_red(st: &JourneyStage, phase: Phase, o: &StageOutcome) -> StageVerdict {
    match o {
        StageOutcome::Absent { .. } => StageVerdict::Red("not run".into()),
        _ => judge_stage(st, phase, o, &[]),
    }
}

/// The `Absent` check: a journey whose only stages are Absent is neither, and adding an Absent stage to a green
/// journey keeps it green.
fn absent_check(judge: Judge) -> Result<(), String> {
    let later = stage("later", Phase::M1, &[], &["x"]);
    let now = stage("now", Phase::M0, &[], &["y"]);
    let absent = later
        .absent_at(Phase::M0)
        .ok_or("the M1 stage runs at M0")?;
    let only = vec![("later".to_owned(), judge(&later, Phase::M0, &absent))];
    let mixed = vec![
        (
            "now".to_owned(),
            judge(&now, Phase::M0, &StageOutcome::Evaluated),
        ),
        ("later".to_owned(), judge(&later, Phase::M0, &absent)),
    ];
    let a = journey_verdict(&only, &IntegrityStatus::Pass, &RunOutcome::Completed);
    let b = journey_verdict(&mixed, &IntegrityStatus::Pass, &RunOutcome::Completed);
    if a == JourneyVerdict::Neither && b == JourneyVerdict::Green {
        Ok(())
    } else {
        Err(format!(
            "absent-only journey {a:?}; green journey plus an absent stage {b:?}"
        ))
    }
}

#[test]
fn arm_absent_planted_judges_that_count_absent_fail_the_check() {
    let mut log = Log::new("bd064_07_absent_planted.jsonl");
    for (name, judge) in [
        ("absent-as-green", absent_as_green as Judge),
        ("absent-as-red", absent_as_red as Judge),
    ] {
        let t = Instant::now();
        assert!(
            absent_check(judge).is_err(),
            "{name}: the Absent check passed a judge that counts Absent"
        );
        log.push(arm_line("absent", "planted", name, t));
    }
    log.finish();
}

#[test]
fn arm_absent_honest_absent_is_neither() {
    let mut log = Log::new("bd064_07_absent_honest.jsonl");
    let t = Instant::now();
    absent_check(real_judge)
        .unwrap_or_else(|e| panic!("the real judge fails the Absent check: {e}"));
    log.push(arm_line("absent", "honest", "real judge", t));
    log.finish();
}

#[path = "support/nulls.rs"]
mod nulls;

/// FW-60.02b: G-WEDGE-00's null run over the journey arms' honest fixtures. The stage reports and configs are built in
/// memory, and each order-free list there (`crates_linked`, already a set; `spans`; `consumed`) holds at most one entry,
/// so they admit no reordering. What they admit:
/// - the receipts the honest no-stub and reach arms write, respelled 1,024 times as JSON (members moved at every depth,
///   padding between tokens, `\uXXXX` and `\/` escapes; arrays keep their order and integers their spelling, which the
///   JSON reader requires) and read back with `JourneyReceipt::parse`, as the ledger reads them;
/// - the Absent arm's two stage orders, the committed one and its swap: every order its fixture admits.
///
/// A false alarm is a receipt that does not read back equal to the committed one, or whose stage verdicts, journey
/// verdict, exercised or linked crates differ, or a stage order whose journey verdict is not Green. The planted checks
/// depend on format: one pinned to the receipt's bytes, and a positional one that reads its keys in text order. Both
/// must alarm on the same variants.
#[test]
fn fw60_02b_wedge_00_null_variants_over_respelled_receipts_and_stage_orders() {
    use fchem_vv::journey::receipt::{JourneyReceipt, Json};
    const VARIANTS: u64 = 1_024;
    let seed = support::master_seed(600_248);
    let honest = |name: &str| {
        run_one(
            stage(name, Phase::M0, &["in.txt"], &["origin_class"]),
            produces(
                "origin_class",
                "computed",
                vec![claim_into("origin_class")],
                &[],
            ),
            &[],
        )
    };
    let view = |r: &JourneyReceipt| {
        (
            r.stages
                .iter()
                .map(|s| s.verdict.clone())
                .collect::<Vec<_>>(),
            r.verdict(),
            r.crates_exercised.clone(),
            r.crates_linked.clone(),
        )
    };
    let receipts: Vec<(String, JourneyReceipt, Json)> = ["new", "s"]
        .into_iter()
        .map(|name| {
            let text = honest(name).render();
            let back = JourneyReceipt::parse(&text).expect("the honest receipt reads back");
            assert_eq!(back.stages[0].verdict, StageVerdict::Green);
            assert_eq!(back.verdict(), JourneyVerdict::Green);
            assert_eq!(
                back.crates_exercised
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
                ["fchem-claim"]
            );
            let json = Json::parse(&text).expect("json");
            (text, back, json)
        })
        .collect();
    let (mut variants, mut false_alarms, mut first) = (0usize, 0usize, Vec::new());
    let (mut planted_text, mut planted_order) = (0usize, 0usize);
    for i in 0..VARIANTS {
        let mut rng = support::Rng::new(support::case_seed(seed, i));
        let (text, want, json) = &receipts[(i % 2) as usize];
        let v = nulls::json_variant(json, &mut rng);
        variants += 1;
        match JourneyReceipt::parse(&v) {
            Ok(r) if r == *want && view(&r) == view(want) => {}
            other => {
                false_alarms += 1;
                if first.len() < 3 {
                    first.push(format!("case {i}: {:?}\n{v}", other.err()));
                }
            }
        }
        planted_text += usize::from(v != *text);
        planted_order +=
            usize::from(nulls::json_keys_in_text_order(&v) != nulls::json_keys_in_text_order(text));
    }
    // The Absent arm: a green stage and an Absent one, in each order.
    let later = stage("later", Phase::M1, &[], &["x"]);
    let now = stage("now", Phase::M0, &[], &["y"]);
    let absent = later
        .absent_at(Phase::M0)
        .expect("the M1 stage is Absent at M0");
    let mixed = [
        (
            "now".to_owned(),
            real_judge(&now, Phase::M0, &StageOutcome::Evaluated),
        ),
        ("later".to_owned(), real_judge(&later, Phase::M0, &absent)),
    ];
    let mut orders = 0usize;
    for order in [[0, 1], [1, 0]] {
        let stages: Vec<(String, StageVerdict)> = order.iter().map(|&k| mixed[k].clone()).collect();
        orders += 1;
        if journey_verdict(&stages, &IntegrityStatus::Pass, &RunOutcome::Completed)
            != JourneyVerdict::Green
        {
            false_alarms += 1;
            first.push(format!("absent arm, order {order:?}: {stages:?}"));
        }
    }
    variants += orders;
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-WEDGE-00\"],\"variants\":{variants},\
         \"false_alarms\":{false_alarms},\"planted_text_alarms\":{planted_text},\
         \"planted_order_alarms\":{planted_order},\"receipt_variants\":{VARIANTS},\
         \"absent_stage_orders\":{orders}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(
        planted_text > 0 && planted_order > 0,
        "a planted check raised no alarm"
    );
}

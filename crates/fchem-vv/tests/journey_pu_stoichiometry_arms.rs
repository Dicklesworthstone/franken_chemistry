//! BD-065.05: the network journey's arms at M0, both directions, on the checked-in `data/journeys/j-b-01-network`.
//! Registered by name under G-WEDGE-00 in `src/planted/entries.rs`; conformance entries in `CONTRACT.md`.
//!
//! | Check | Planted (must fail) | Honest (must pass) |
//! |---|---|---|
//! | No-stub (INV-WEDGE-02), by value | a stage 2 that echoes the target index | the index computed from the cards |
//! | Colour | the index coloured `Verified` without a K-VER admission | K-VER-minted `Verified` |
//! | `Absent` | a network stage reported green at M0 | `Absent` |
//!
//! The runner's no-stub rule is by key (a renamed input passes it, BD-064.05); the by-value check is K-VER's: the
//! reported index is submitted as the claim and K-VER admits only the value it recomputes from the cards.
//!
//! Green does NOT prove: that a forger who also fakes the admission policy and an `fchem-admit` consumption is caught
//! by the runner (the receipt is the adapter's report; the by-value check is what re-derives the number).

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_formulation::Rational;
use fchem_vv::harness::log::{LogLine, json_str};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::ceiling;
use fchem_vv::journey::identity::{self, NotIdentified};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::runner::{Attempt, Execution, StageContext, StageImpl, StageReport, Value};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::stages::library;
use fchem_vv::journey::stoichiometry::{self, StoichiometryStage};
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile_with};

const DIR: &str = "j-b-01-network";
const ARMS: &str = "fchem-vv";

type Files = BTreeMap<String, Vec<u8>>;

fn spec(files: &Files) -> JourneySpec {
    JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("journey spec")
}

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

fn arm_line(
    check: &str,
    direction: &str,
    files: &Files,
    outcome: &'static str,
    t: Instant,
) -> LogLine {
    let bundle = Bundle::from_files(files.clone()).expect("bundle");
    let id = JourneySpec::from_bundle(&bundle).expect("journey spec").id;
    LogLine::check("BD-065.05", format!("arm/{check}/{direction}"), t)
        .journey(&id, ARMS)
        .outcome(outcome)
        .input(
            "spec_hash",
            format!(
                "b3:{}",
                fchem_vv::journey::bundle::hex(&bundle.spec_hash().0)
            ),
        )
}

fn compiled(files: &Files) -> fchem_formulation::CompiledRecipe {
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    match identity::compile(&get, None) {
        Ok((_, c)) => c,
        Err(e) => panic!("compile: {e:?}"),
    }
}

/// The target index `recipe.toml` declares (what an echoing stage would report).
fn target(files: &Files) -> Rational {
    let text = String::from_utf8(files["recipe.toml"].clone()).expect("utf-8");
    let line = text
        .lines()
        .find(|l| l.starts_with("target_index = "))
        .expect("target_index");
    line.trim_start_matches("target_index = ")
        .trim()
        .parse()
        .expect("a rational target")
}

/// A planted stage 2: it reports the declared target index as `nco_oh_index` and computes nothing.
struct Echo;

impl StageImpl for Echo {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        let text =
            String::from_utf8_lossy(ctx.file("recipe.toml").unwrap_or_default()).into_owned();
        let echoed = text
            .lines()
            .find_map(|l| l.strip_prefix("target_index = "))
            .unwrap_or("0")
            .trim()
            .to_owned();
        Attempt::Done(StageReport {
            outcome: StageOutcome::Evaluated,
            produced: vec![(
                "nco_oh_index".into(),
                Value::Number {
                    text: echoed,
                    claims_row: None,
                },
            )],
            consumed: Vec::new(),
            spans: Vec::new(),
            colour: Some("Verified".into()),
            policy: None,
        })
    }
}

/// No-stub by value, planted: the echoed target index is refused by K-VER (the cards give another index), and the
/// echoing stage, claiming `Verified` with no admission, is red.
#[test]
fn arm_no_stub_planted_echoed_index_is_refused() {
    let files = journey_files(DIR);
    let mut log = Log::new("bd065_05_no_stub_planted.jsonl");
    let t = Instant::now();
    let echoed = target(&files);
    let code = match stoichiometry::check_reported(&compiled(&files), echoed) {
        Err(NotIdentified::Refused { by, code, .. }) => {
            assert_eq!(by, "fchem-admit");
            code
        }
        Err(NotIdentified::Failed(why)) => panic!("expected a K-VER refusal, got Failed: {why}"),
        Ok(_) => panic!("K-VER admitted the echoed target index {echoed}"),
    };
    let mut lib = library();
    lib.register("fchem-formulation", "stoichiometry", Box::new(Echo));
    let receipt = run_profile_with(files.clone(), None, None, Some("BD-065.05"), &lib).receipt;
    let rec = stage(&receipt, "stoichiometry");
    // Red for the named reason (its unadmitted `Verified`), not merely for the withheld number: with no claims row
    // the honest stage is red too, so a bare `Red(_)` would pass an echo the colour rule missed.
    assert!(
        matches!(&rec.verdict, StageVerdict::Red(why) if why.contains("claims Verified without a K-VER")),
        "the echoing stage stayed {:?}",
        rec.verdict
    );
    assert!(
        !receipt.crates_exercised.contains("fchem-admit"),
        "an echo consumes no admission"
    );
    log.push(
        arm_line("no-stub", "planted", &files, "Refused", t)
            .refusal(Some(code.as_str()))
            .extra("echoed", json_str(&echoed.to_string())),
    );
    log.finish();
}

/// No-stub by value, honest: the index the stage computes from the cards is admitted.
#[test]
fn arm_no_stub_honest_index_from_the_cards_is_admitted() {
    let files = journey_files(DIR);
    let mut log = Log::new("bd065_05_no_stub_honest.jsonl");
    let t = Instant::now();
    let c = compiled(&files);
    let honest = stoichiometry::stoichiometry(&c, c.spec.id().content_hash().0, [5; 32])
        .unwrap_or_else(|e| panic!("{e:?}"))
        .index
        .nominal;
    let admitted = stoichiometry::check_reported(&c, honest).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(admitted.colour, "Verified");
    log.push(
        arm_line("no-stub", "honest", &files, "Evaluated", t)
            .colour(Some("Verified"))
            .and_then(|l| l.policy(Some(&admitted.policy)))
            .expect("log line")
            .extra("nco_oh_index", json_str(&honest.to_string())),
    );
    log.finish();
}

/// The real stage with its admission stripped: `Verified` with no policy and no `fchem-admit` consumption.
struct Unadmitted;

impl StageImpl for Unadmitted {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        match StoichiometryStage.run(ctx) {
            Attempt::Done(mut report) => {
                report.policy = None;
                report.consumed.retain(|c| c.krate != "fchem-admit");
                Attempt::Done(report)
            }
            other => other,
        }
    }
}

/// Colour, planted: the index coloured `Verified` without a K-VER admission turns stage 2 red and fails the ceiling.
#[test]
fn arm_colour_planted_index_verified_without_kver_is_red() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd065_05_colour_planted.jsonl");
    let t = Instant::now();
    let mut lib = library();
    lib.register("fchem-formulation", "stoichiometry", Box::new(Unadmitted));
    let receipt = run_profile_with(files.clone(), None, None, Some("BD-065.05"), &lib).receipt;
    let rec = stage(&receipt, "stoichiometry");
    assert!(
        matches!(&rec.verdict, StageVerdict::Red(why) if why.contains("K-VER")),
        "{:?}",
        rec.verdict
    );
    let findings = ceiling::check(&s, &receipt);
    assert!(
        findings.iter().any(|f| f.contains("stoichiometry")),
        "{findings:?}"
    );
    log.push(
        arm_line("colour", "planted", &files, "Evaluated", t)
            .extra("findings", json_str(&findings.join("; "))),
    );
    log.finish();
}

/// Colour, honest: the real stage's `Verified` carries the K-VER policy and the ceiling check finds nothing.
#[test]
fn arm_colour_honest_kver_minted_index_passes() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd065_05_colour_honest.jsonl");
    let t = Instant::now();
    let receipt =
        run_profile_with(files.clone(), None, None, Some("BD-065.05"), &library()).receipt;
    let rec = stage(&receipt, "stoichiometry");
    assert_eq!(rec.claim_colour.as_deref(), Some("Verified"));
    assert!(rec.admission_policy.is_some());
    assert!(
        !matches!(&rec.verdict, StageVerdict::Red(why) if why.contains("K-VER")),
        "{:?}",
        rec.verdict
    );
    let findings = ceiling::check(&s, &receipt);
    assert!(findings.is_empty(), "{findings:?}");
    log.push(
        arm_line("colour", "honest", &files, "Evaluated", t)
            .colour(rec.claim_colour.as_deref())
            .and_then(|l| l.policy(rec.admission_policy.as_deref()))
            .expect("log line"),
    );
    log.finish();
}

/// `Absent`, planted: a network stage reported green at M0 fails the ceiling check.
#[test]
fn arm_absent_planted_green_network_stage_at_m0_fails() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd065_05_absent_planted.jsonl");
    let t = Instant::now();
    let mut receipt =
        run_profile_with(files.clone(), None, None, Some("BD-065.05"), &library()).receipt;
    let rec = receipt
        .stages
        .iter_mut()
        .find(|r| r.name == "network")
        .expect("network stage");
    rec.outcome = StageOutcome::Evaluated;
    rec.verdict = StageVerdict::Green;
    let findings = ceiling::check(&s, &receipt);
    assert!(
        findings
            .iter()
            .any(|f| f.contains("network") && f.contains("must be Absent")),
        "{findings:?}"
    );
    log.push(
        arm_line("absent", "planted", &files, "Evaluated", t)
            .extra("findings", json_str(&findings.join("; "))),
    );
    log.finish();
}

/// `Absent`, honest: at M0 the four network stages are `Absent`, verdict neither, naming their owners.
#[test]
fn arm_absent_honest_network_stages_are_absent() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd065_05_absent_honest.jsonl");
    let t = Instant::now();
    let receipt =
        run_profile_with(files.clone(), None, None, Some("BD-065.05"), &library()).receipt;
    for name in ["network", "plateau_eligibility", "verdict", "passport"] {
        let rec = stage(&receipt, name);
        let StageOutcome::Absent { crate_name } = &rec.outcome else {
            panic!("stage `{name}` at M0: {:?}", rec.outcome);
        };
        assert_eq!(crate_name, &rec.owner_crate);
        assert_eq!(rec.verdict, StageVerdict::Neither);
    }
    assert!(ceiling::check(&s, &receipt).is_empty());
    log.push(arm_line("absent", "honest", &files, "Absent", t));
    log.finish();
}

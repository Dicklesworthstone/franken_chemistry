//! BD-067.07: the ceiling arms of the capsule-recipe journey at M0, both directions (§37.5; §38.8), on the checked-in
//! `data/journeys/j-a-01-touch`. Registered by name under G-WEDGE-00 in `src/planted/entries.rs`; conformance entries
//! in `CONTRACT.md`.
//!
//! | Check | Planted (must fail) | Honest (must pass) |
//! |---|---|---|
//! | Colour | `w_pcm` `Verified` without a K-VER admission; the latent budget `Verified` | K-VER-minted `w_pcm`; budget `Estimated` |
//! | Weakest wins | the real-anchor budget reported as `Prior` despite `unstated` rows | `NoClaim` naming the pack |
//! | `Absent` | a worker stage reported green at M0 | `Absent` |
//!
//! Green does NOT prove: that a forger who also fakes the admission policy and an `fchem-admit` consumption is caught
//! (the adapter's report is trusted for provenance; K-VER's own tests cover admission), or that the real-anchor pack
//! resolves under the seal (unsealed until BD-056; its card is composed here with a labelled stand-in digest).

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_formulation::Rational;
use fchem_vv::harness::log::{LogLine, b3, json_str};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::cards::{self, Resolved, Source};
use fchem_vv::journey::ceiling;
use fchem_vv::journey::identity;
use fchem_vv::journey::latent::{self, LatentBudget};
use fchem_vv::journey::receipt::{JourneyReceipt, StageRecord};
use fchem_vv::journey::recipe::Recipe;
use fchem_vv::journey::runner::{Attempt, Execution, StageContext, StageImpl};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::stages::library;
use fchem_vv::journey::{StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile, run_profile_with};

const DIR: &str = "j-a-01-touch";
const FSRI_PACK: &str = "fchem-matrix-fsri-memory-foam-pad-2022";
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
        .unwrap_or_else(|| panic!("receipt has no stage `{name}`"))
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
    LogLine::check("BD-067.07", format!("arm/{check}/{direction}"), t)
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

/// A planted adapter: the real one, with its colour and policy replaced and, optionally, its `fchem-admit`
/// consumption dropped.
struct Forged {
    real: Box<dyn StageImpl>,
    colour: &'static str,
    policy: Option<&'static str>,
    drop_admit: bool,
}

impl StageImpl for Forged {
    fn execution(&self) -> Execution {
        Execution::InProcess
    }

    fn run(&self, ctx: &mut StageContext<'_>) -> Attempt {
        match self.real.run(ctx) {
            Attempt::Done(mut report) => {
                report.colour = Some(self.colour.into());
                report.policy = self.policy.map(str::to_owned);
                if self.drop_admit {
                    report.consumed.retain(|c| c.krate != "fchem-admit");
                }
                Attempt::Done(report)
            }
            other => other,
        }
    }
}

const FORGED_POLICY: &str = "b3:0000000000000000000000000000000000000000000000000000000000000000";

fn red_with(record: &StageRecord, needle: &str) -> bool {
    matches!(&record.verdict, StageVerdict::Red(why) if why.contains(needle))
}

/// Colour, planted: `w_pcm` coloured `Verified` with no K-VER admission; the latent budget coloured `Verified` or
/// `Validated(<regime>)`, with and without a forged policy (only an `fchem-admit` admission mints either); and `w_pcm`
/// coloured `Validated` over its real admission (nothing mints `Validated` at M0: G-WEDGE-00, §37.5). Each turns its
/// stage red for its own named reason, and a receipt edited the same way fails the ceiling check.
#[test]
fn arm_colour_planted_verified_without_kver_is_red() {
    let files = journey_files(DIR);
    let mut log = Log::new("bd067_07_colour_planted.jsonl");
    let cases: [(&str, &str, Forged, &str); 6] = [
        (
            "recipe",
            "w_pcm Verified, no admission",
            Forged {
                real: Box::new(Recipe),
                colour: "Verified",
                policy: None,
                drop_admit: true,
            },
            "claims Verified without a K-VER admission policy fingerprint",
        ),
        (
            "latent_budget",
            "budget Verified, no policy",
            Forged {
                real: Box::new(LatentBudget),
                colour: "Verified",
                policy: None,
                drop_admit: false,
            },
            "claims Verified without a K-VER admission policy fingerprint",
        ),
        (
            "latent_budget",
            "budget Verified, forged policy",
            Forged {
                real: Box::new(LatentBudget),
                colour: "Verified",
                policy: Some(FORGED_POLICY),
                drop_admit: false,
            },
            "claims Verified but consumed no fchem-admit output",
        ),
        (
            "latent_budget",
            "budget Validated, no policy",
            Forged {
                real: Box::new(LatentBudget),
                colour: "Validated(touch-panel)",
                policy: None,
                drop_admit: false,
            },
            "claims Validated(touch-panel) without an fchem-admit admission policy fingerprint",
        ),
        (
            "latent_budget",
            "budget Validated, forged policy",
            Forged {
                real: Box::new(LatentBudget),
                colour: "Validated(touch-panel)",
                policy: Some(FORGED_POLICY),
                drop_admit: false,
            },
            "claims Validated(touch-panel) but consumed no fchem-admit output",
        ),
        (
            "recipe",
            "w_pcm Validated, admitted",
            // A well-formed policy and the recipe stage's real fchem-admit consumption: only the M0 ceiling refuses it.
            Forged {
                real: Box::new(Recipe),
                colour: "Validated(touch-panel)",
                policy: Some(FORGED_POLICY),
                drop_admit: false,
            },
            "claims Validated(touch-panel) at M0, above the G-WEDGE-00 ceiling",
        ),
    ];
    for (name, case, forged, why) in cases {
        let t = Instant::now();
        let colour = forged.colour;
        let owner = spec(&files)
            .stages
            .iter()
            .find(|s| s.name == name)
            .expect("stage")
            .owner_crate
            .clone();
        let mut lib = library();
        lib.register(&owner, name, Box::new(forged));
        let receipt = run_profile_with(
            files.clone(),
            Some("known-answer"),
            None,
            Some("BD-067.07"),
            &lib,
        )
        .receipt;
        let rec = stage(&receipt, name);
        assert!(
            red_with(rec, why),
            "{case}: a {colour} colour stayed {:?}",
            rec.verdict
        );
        assert!(
            !ceiling::check(&spec(&files), &receipt).is_empty(),
            "{case}: the ceiling check passed it"
        );
        log.push(
            arm_line("colour", "planted", &files, "Evaluated", t)
                .extra("case", json_str(case))
                .extra("caught", "true".into()),
        );
    }
    // The same defect written into an honest receipt (no adapter involved).
    let t = Instant::now();
    let mut receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    let rec = receipt
        .stages
        .iter_mut()
        .find(|s| s.name == "latent_budget")
        .expect("latent");
    rec.claim_colour = Some("Verified".into());
    let findings = ceiling::check(&spec(&files), &receipt);
    assert!(
        findings.iter().any(|f| f.contains("latent_budget")),
        "{findings:?}"
    );
    log.push(
        arm_line("colour", "planted", &files, "Evaluated", t)
            .extra("case", json_str("receipt edited: budget Verified"))
            .extra("findings", json_str(&findings.join("; "))),
    );
    // `Validated` written over the K-VER-admitted recipe record: policy and fchem-admit consumption are present, but
    // no admission mints `Validated` at M0, so the M0 ceiling refuses it.
    let t = Instant::now();
    let mut receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    let rec = receipt
        .stages
        .iter_mut()
        .find(|s| s.name == "recipe")
        .expect("recipe");
    assert!(
        rec.admission_policy.is_some(),
        "the honest recipe record is admitted"
    );
    rec.claim_colour = Some("Validated(touch-panel)".into());
    let findings = ceiling::check(&spec(&files), &receipt);
    assert!(
        findings
            .iter()
            .any(|f| f.contains("recipe") && f.contains("above the G-WEDGE-00 ceiling")),
        "{findings:?}"
    );
    log.push(
        arm_line("colour", "planted", &files, "Evaluated", t)
            .extra("case", json_str("receipt edited: w_pcm Validated at M0"))
            .extra("findings", json_str(&findings.join("; "))),
    );
    // Siblings on an edited receipt: `Verified` rendered with its bounds and no policy (fail-closed on a malformed
    // admission colour), a well-placed but upper-case fingerprint (`check-log` accepts only `b3:<64-lower-hex>`), and
    // a colour outside §56.0's set. Each is a finding of its own named rule.
    let upper = format!("b3:{}", "A".repeat(64));
    for (case, colour, policy, needle) in [
        (
            "receipt edited: w_pcm Verified with its bounds, no policy",
            "Verified { lo: 0.3, hi: 0.3 }",
            None,
            "without a K-VER admission policy fingerprint",
        ),
        (
            "receipt edited: w_pcm Verified, upper-case fingerprint",
            "Verified",
            Some(upper.as_str()),
            "without a K-VER admission policy fingerprint",
        ),
        (
            "receipt edited: w_pcm colour outside §56.0",
            "verified",
            None,
            "not a §56.0 colour",
        ),
    ] {
        let t = Instant::now();
        let mut receipt =
            run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
        let rec = receipt
            .stages
            .iter_mut()
            .find(|s| s.name == "recipe")
            .expect("recipe");
        rec.claim_colour = Some(colour.into());
        rec.admission_policy = policy.map(str::to_owned);
        let findings = ceiling::check(&spec(&files), &receipt);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("stage `recipe`") && f.contains(needle)),
            "{case}: {findings:?}"
        );
        log.push(
            arm_line("colour", "planted", &files, "Evaluated", t)
                .extra("case", json_str(case))
                .extra("findings", json_str(&findings.join("; "))),
        );
    }
    // The runner applies the same rule to a stage report: a `Verified` rendered with its bounds, no admission, is red
    // (run directly: `entry::execute` refuses to log such a colour at all).
    let t = Instant::now();
    let mut lib = library();
    lib.register(
        "fchem-formulation",
        "recipe",
        Box::new(Forged {
            real: Box::new(Recipe),
            colour: "Verified { lo: 0.3, hi: 0.3 }",
            policy: None,
            drop_admit: true,
        }),
    );
    let receipt = run_direct(&files, "known-answer", &lib);
    let rec = stage(&receipt, "recipe");
    assert!(
        red_with(rec, "without a K-VER admission policy fingerprint")
            && red_with(rec, "not a §56.0 colour"),
        "a Verified rendered with its bounds stayed {:?}",
        rec.verdict
    );
    log.push(
        arm_line("colour", "planted", &files, "Evaluated", t)
            .extra(
                "case",
                json_str("runner: w_pcm Verified with its bounds, no admission"),
            )
            .extra("caught", "true".into()),
    );
    log.finish();
}

/// One profile through `runner::run` itself (no logging), at M0 on this host with the workspace claims rows.
fn run_direct(
    files: &Files,
    profile: &str,
    lib: &fchem_vv::journey::runner::Library,
) -> JourneyReceipt {
    use fchem_vv::journey::runner::{self, RunConfig};
    let bundle = Bundle::from_files(files.clone()).expect("bundle");
    let cfg = RunConfig {
        phase: fchem_vv::journey::Phase::M0,
        host: fchem_vv::journey::entry::local_host(),
        max_attempts: 1,
        claims_rows: support::claims_rows(),
        invalidations: Vec::new(),
        events: fchem_vv::journey::invalidation::EventRegister::new(),
        git_rev: "unrecorded".into(),
        toolchain: "unrecorded".into(),
        crates_linked: std::collections::BTreeSet::new(),
        profile: Some(profile.to_owned()),
        corpus: None,
        rights: None,
    };
    runner::run(&spec(files), &bundle, lib, &cfg).0
}

/// Colour, honest: `w_pcm` is `Verified` with the K-VER policy and green; the budget is `Estimated`; the ceiling
/// check finds nothing.
#[test]
fn arm_colour_honest_kver_minted_w_pcm_and_estimated_budget_pass() {
    let files = journey_files(DIR);
    let mut log = Log::new("bd067_07_colour_honest.jsonl");
    let t = Instant::now();
    let receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    let r = stage(&receipt, "recipe");
    assert_eq!(r.verdict, StageVerdict::Green, "{:?}", r.verdict);
    assert_eq!(r.claim_colour.as_deref(), Some("Verified"));
    assert!(
        r.admission_policy
            .as_deref()
            .is_some_and(|p| p.starts_with("b3:"))
    );
    let l = stage(&receipt, "latent_budget");
    assert_eq!(l.claim_colour.as_deref(), Some("Estimated"));
    assert_eq!(l.admission_policy, None);
    let findings = ceiling::check(&spec(&files), &receipt);
    assert!(findings.is_empty(), "{findings:?}");
    log.push(
        arm_line("colour", "honest", &files, "Evaluated", t)
            .colour(r.claim_colour.as_deref())
            .and_then(|x| x.policy(r.admission_policy.as_deref()))
            .expect("log line"),
    );
    log.finish();
}

fn real_anchor_cards(files: &Files) -> (Resolved, Resolved) {
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let listed = cards::profile_cards(
        get("ingredients.toml").expect("ingredients"),
        "real-anchor",
        &get,
    )
    .expect("real-anchor cards");
    let resolved: Vec<Resolved> = listed
        .iter()
        .map(|(card, bytes)| match &card.source {
            Source::Fixture(_) => cards::resolve(card, *bytes, None).expect("fixture card"),
            // Stand-in: the pack is unsealed until BD-056.
            Source::Corpus(pack) => Resolved {
                card: card.clone(),
                digest: b3(format!("stand-in for unsealed pack {pack}").as_bytes()),
                under: "data/chemdb seal",
                documents: Vec::new(),
            },
        })
        .collect();
    let pick = |role: &str| {
        resolved
            .iter()
            .find(|r| r.card.role == role)
            .expect("card")
            .clone()
    };
    (pick("pcm_capsule"), pick("matrix"))
}

fn three_tenths() -> Rational {
    "3/10".parse().expect("3/10")
}

/// Weakest wins, planted: a `Prior` budget (the known-answer one) reported for the real-anchor cards, and a
/// `NoClaim` that does not name the pack, both fail the check.
#[test]
fn arm_weakest_wins_planted_prior_despite_unstated_rows_fails() {
    let files = journey_files(DIR);
    let get = |p: &str| files.get(p).map(Vec::as_slice);
    let mut log = Log::new("bd067_07_weakest_planted.jsonl");
    let (pcm, fsri) = real_anchor_cards(&files);
    let Ok(known) = identity::identify(&get, "known-answer", None) else {
        panic!("known-answer does not identify");
    };
    let pick = |role: &str| {
        known
            .cards
            .iter()
            .find(|r| r.card.role == role)
            .expect("card")
    };
    let prior = latent::budget(three_tenths(), pick("pcm_capsule"), pick("matrix"), [2; 32])
        .expect("budget");
    assert!(!prior.is_no_claim());

    let t = Instant::now();
    let err = latent::weakest_wins(&pcm, &fsri, &prior)
        .expect_err("a Prior over unstated rows must fail");
    assert!(
        err.contains("despite unstated rows") && err.contains(FSRI_PACK),
        "{err}"
    );
    log.push(
        arm_line("weakest-wins", "planted", &files, "Evaluated", t)
            .input(&fsri.card.id, fsri.digest.clone())
            .extra(
                "case",
                json_str("Prior reported over the real-anchor cards"),
            )
            .extra("error", json_str(&err)),
    );

    let t = Instant::now();
    let mut silent = latent::budget(three_tenths(), &pcm, &fsri, [2; 32]).expect("budget");
    assert!(silent.is_no_claim());
    silent.flipping.clear();
    let err = latent::weakest_wins(&pcm, &fsri, &silent)
        .expect_err("a NoClaim that names no pack must fail");
    assert!(
        err.contains("the budget names flipping unknowns []") && err.contains(FSRI_PACK),
        "{err}"
    );
    log.push(
        arm_line("weakest-wins", "planted", &files, "Evaluated", t)
            .input(&fsri.card.id, fsri.digest.clone())
            .extra("case", json_str("NoClaim not naming the pack"))
            .extra("error", json_str(&err)),
    );
    log.finish();
}

/// Weakest wins, honest: the real-anchor budget is `NoClaim` naming the pack; the known-answer one is `Prior`.
#[test]
fn arm_weakest_wins_honest_no_claim_names_the_pack() {
    let files = journey_files(DIR);
    let mut log = Log::new("bd067_07_weakest_honest.jsonl");
    let t = Instant::now();
    let (pcm, fsri) = real_anchor_cards(&files);
    let b = latent::budget(three_tenths(), &pcm, &fsri, [2; 32]).expect("budget");
    latent::weakest_wins(&pcm, &fsri, &b).expect("honest real-anchor budget");
    assert!(
        b.is_no_claim() && b.flipping.iter().any(|f| f.contains(FSRI_PACK)),
        "{:?}",
        b.flipping
    );
    let receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    let l = stage(&receipt, "latent_budget");
    assert_eq!(
        l.outcome,
        StageOutcome::Evaluated,
        "the stage's own weakest-wins check passes the Prior"
    );
    log.push(
        arm_line("weakest-wins", "honest", &files, "Evaluated", t)
            .input(&fsri.card.id, fsri.digest.clone())
            .colour(Some("Estimated"))
            .expect("log line")
            .extra("flipping", json_str(&b.flipping.join("; "))),
    );
    log.finish();
}

const M1_STAGES: [&str; 7] = [
    "worker_request",
    "worker_eval",
    "initial_touch",
    "sustained_absorption",
    "null_arms",
    "verdicts",
    "passport",
];

/// `Absent`, planted: a worker stage reported green at M0 fails the ceiling check; an adapter registered for it is
/// never run at M0.
#[test]
fn arm_absent_planted_green_worker_stage_at_m0_fails() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd067_07_absent_planted.jsonl");
    let t = Instant::now();
    let mut receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    let rec = receipt
        .stages
        .iter_mut()
        .find(|r| r.name == "worker_request")
        .expect("worker_request");
    rec.outcome = StageOutcome::Evaluated;
    rec.verdict = StageVerdict::Green;
    let findings = ceiling::check(&s, &receipt);
    assert!(
        findings
            .iter()
            .any(|f| f.contains("worker_request") && f.contains("must be Absent")),
        "{findings:?}"
    );
    log.push(
        arm_line("absent", "planted", &files, "Evaluated", t)
            .extra(
                "case",
                json_str("receipt edited: worker_request Evaluated, green, at M0"),
            )
            .extra("findings", json_str(&findings.join("; "))),
    );

    // Still `Absent` and neither, but showing a run: an attempt and a consumed worker output, or a claimed colour.
    for (case, edit) in [
        (
            "receipt edited: worker_eval Absent with an attempt and a consumed output",
            (|r: &mut StageRecord| {
                r.attempts = 1;
                r.consumed.push(fchem_vv::journey::reach::Consumed {
                    krate: "fchem-fsim-worker".into(),
                    operation: "fchem_fsim_worker::evaluate".into(),
                    into: fchem_vv::journey::reach::Destination::Quantity(
                        "protocol_trace_touch".into(),
                    ),
                });
            }) as fn(&mut StageRecord),
        ),
        (
            "receipt edited: worker_eval Absent claiming Estimated",
            (|r: &mut StageRecord| r.claim_colour = Some("Estimated".into()))
                as fn(&mut StageRecord),
        ),
    ] {
        let t = Instant::now();
        let mut receipt =
            run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
        let rec = receipt
            .stages
            .iter_mut()
            .find(|r| r.name == "worker_eval")
            .expect("worker_eval");
        assert!(
            matches!(rec.outcome, StageOutcome::Absent { .. })
                && rec.verdict == StageVerdict::Neither
        );
        edit(rec);
        let findings = ceiling::check(&s, &receipt);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("worker_eval") && f.contains("must be Absent")),
            "{case}: {findings:?}"
        );
        log.push(
            arm_line("absent", "planted", &files, "Evaluated", t)
                .extra("case", json_str(case))
                .extra("findings", json_str(&findings.join("; "))),
        );
    }

    // An adapter for the worker stage (one that would report green) is not run before the stage's first phase.
    let t = Instant::now();
    let owner = s
        .stages
        .iter()
        .find(|x| x.name == "worker_request")
        .expect("stage")
        .owner_crate
        .clone();
    let mut lib = library();
    lib.register(&owner, "worker_request", Box::new(LatentBudget));
    let receipt = run_profile_with(
        files.clone(),
        Some("known-answer"),
        None,
        Some("BD-067.07"),
        &lib,
    )
    .receipt;
    let rec = stage(&receipt, "worker_request");
    assert!(
        matches!(rec.outcome, StageOutcome::Absent { .. }),
        "{:?}",
        rec.outcome
    );
    assert_eq!(rec.verdict, StageVerdict::Neither);
    log.push(arm_line("absent", "planted", &files, "Absent", t).extra(
        "case",
        json_str("adapter registered for worker_request at M0"),
    ));
    log.finish();
}

/// `Absent`, honest: at M0 every stage from the worker request on is `Absent` with verdict neither, naming its owner.
#[test]
fn arm_absent_honest_worker_stages_are_absent() {
    let files = journey_files(DIR);
    let s = spec(&files);
    let mut log = Log::new("bd067_07_absent_honest.jsonl");
    let t = Instant::now();
    let receipt = run_profile(files.clone(), "known-answer", None, Some("BD-067.07")).receipt;
    for name in M1_STAGES {
        let rec = stage(&receipt, name);
        let StageOutcome::Absent { crate_name } = &rec.outcome else {
            panic!(
                "stage `{name}` at M0: expected Absent, got {:?}",
                rec.outcome
            );
        };
        assert_eq!(crate_name, &rec.owner_crate);
        assert_eq!(rec.verdict, StageVerdict::Neither);
    }
    assert!(ceiling::check(&s, &receipt).is_empty());
    log.push(arm_line("absent", "honest", &files, "Absent", t));
    log.finish();
}

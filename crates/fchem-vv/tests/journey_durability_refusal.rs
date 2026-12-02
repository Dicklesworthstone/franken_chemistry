//! BD-066.07 (and the journey halves of .03/.04): the coating refusal journey end to end on the checked-in
//! `data/journeys/j-b-02-coating-refusal`, through the journeys target's adapter library, and the checked-in
//! `transcript.jsonl` against a fresh run. The journey id is read from the journey's spec.
//!
//! Asserted: the parse stage `Evaluated`; the MR47 stage `Refused(FCHEM-DUR-SERVICE-LIFE)`, with `fchem-admit`'s K-OBS
//! and K-PROMO denials consumed into it and the policy fingerprint they were decided under produced as `denial_policy`
//! (the line's `policy` stays null: §56.0 carries one only beside an admitted colour); the measurement-plan stage
//! `Evaluated` with the §39.8 ids from `protocols.toml`, the dark control and the owner inputs, matching the refusal's
//! fix; DUR0 and the passport `Absent`; no stage with a colour or a grant; `crates_exercised` naming `fchem-claim` and
//! `fchem-admit`; the journey green.
//!
//! Green does NOT prove anything about service life: a green J-B-02 says only that the question was refused with a
//! well-formed plan citing registered protocol ids. It does not prove the cited cards would decide the question, the
//! illustrative costs, or that the receipt was written to a ledger (`cargo xtask journey run` writes it; the
//! receipt is produced in process here). The runner's own ceilings judge the stages.

mod support;

use std::collections::BTreeMap;
use std::time::Instant;

use fchem_vv::harness::log::{LogLine, b3};
use fchem_vv::journey::bundle::Bundle;
use fchem_vv::journey::durability_refusal::plan_declaration;
use fchem_vv::journey::reach::Destination;
use fchem_vv::journey::receipt::{JourneyReceipt, Json, StageRecord};
use fchem_vv::journey::spec::JourneySpec;
use fchem_vv::journey::stages::library;
use fchem_vv::journey::{JourneyVerdict, StageOutcome, StageVerdict};
use support::{Log, journey_files, run_profile_with, take_transcript};

const DIR: &str = "j-b-02-coating-refusal";
const SERVICE_LIFE: &str = "FCHEM-DUR-SERVICE-LIFE";

type Files = BTreeMap<String, Vec<u8>>;

fn journey_id(files: &Files) -> String {
    JourneySpec::from_bundle(&Bundle::from_files(files.clone()).expect("bundle"))
        .expect("journey spec")
        .id
}

fn stage<'a>(receipt: &'a JourneyReceipt, name: &str) -> &'a StageRecord {
    receipt
        .stages
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no stage `{name}`"))
}

fn run(files: &Files, bead: &str) -> fchem_vv::journey::entry::Executed {
    run_profile_with(files.clone(), None, None, Some(bead), &library())
}

fn produced<'a>(record: &'a StageRecord, key: &str) -> &'a str {
    record
        .produced
        .iter()
        .find(|p| p.key == key)
        .and_then(|p| p.value.as_deref())
        .unwrap_or_else(|| panic!("stage `{}` printed no `{key}`", record.name))
}

/// The whole journey at M0: the stated outcomes, the denial provenance, reachability and a green verdict.
#[test]
fn the_question_is_refused_with_a_resolvable_plan_and_dur0_absent() {
    let mut files = journey_files(DIR);
    let _ = take_transcript(&mut files);
    let id = journey_id(&files);
    let mut log = Log::new("bd066_07_run.jsonl");
    let t = Instant::now();
    let executed = run(&files, "BD-066.07");
    let receipt = &executed.receipt;
    let names: Vec<&str> = receipt.stages.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "requirement_parse",
            "mr47_refusal",
            "dur0_screen",
            "measurement_plan",
            "passport"
        ]
    );

    let parse = stage(receipt, "requirement_parse");
    assert_eq!(
        (&parse.outcome, &parse.verdict),
        (&StageOutcome::Evaluated, &StageVerdict::Green),
        "stage requirement_parse: expected Evaluated, green"
    );
    assert_eq!(produced(parse, "requirement_horizon"), "over-time");
    assert!(
        produced(parse, "parsed_requirement").contains("(source \"Won't turn sticky over time\")")
    );

    let mr47 = stage(receipt, "mr47_refusal");
    match &mr47.outcome {
        StageOutcome::Refused { code, decides } => {
            assert_eq!(code, SERVICE_LIFE, "stage mr47_refusal: the refusal code");
            assert!(decides.starts_with("MR47 (E007)"), "{decides}");
        }
        other => panic!("stage mr47_refusal: expected Refused({SERVICE_LIFE}), observed {other:?}"),
    }
    assert_eq!(mr47.verdict, StageVerdict::Green, "{:?}", mr47.verdict);
    assert_eq!(
        mr47.claim_colour, None,
        "no positive (or any) colour on the refusal"
    );
    assert_eq!(
        mr47.admission_policy, None,
        "a denial mints no colour, so the stage reports no policy"
    );
    let denial_policy = produced(mr47, "denial_policy");
    assert!(
        denial_policy.starts_with("b3:") && denial_policy.len() == 67,
        "{denial_policy}"
    );
    assert_eq!(
        produced(mr47, "admission_denial"),
        "K-OBS FCHEM-CLM-SYNTHETIC-PROVENANCE; K-PROMO FCHEM-CLM-SYNTHETIC-PROVENANCE"
    );
    let denial_into_refusal = mr47
        .consumed
        .iter()
        .any(|c| c.krate == "fchem-admit" && c.into == Destination::Refusal(SERVICE_LIFE.into()));
    assert!(
        denial_into_refusal,
        "fchem-admit's denial is consumed into the refusal: {:?}",
        mr47.consumed
    );

    for (name, owner) in [
        ("dur0_screen", "fchem-durability"),
        ("passport", "fchem-gym"),
    ] {
        let s = stage(receipt, name);
        assert_eq!(
            (&s.outcome, &s.verdict),
            (
                &StageOutcome::Absent {
                    crate_name: owner.into()
                },
                &StageVerdict::Neither
            ),
            "stage {name}: expected Absent (neither green nor red) at M0"
        );
    }

    let plan = stage(receipt, "measurement_plan");
    assert_eq!(
        (&plan.outcome, &plan.verdict),
        (&StageOutcome::Evaluated, &StageVerdict::Green),
        "stage measurement_plan: expected Evaluated, green"
    );
    assert_eq!(
        produced(plan, "cited_protocols"),
        "PROT-AGE-05, PROT-DMA-01, PROT-AGE-01, PROT-AGE-03, PROT-AGE-06, PROT-SURF-01, PROT-AGE-07, PROT-SOL-01, \
         PROT-TACK-01"
    );
    assert_eq!(
        produced(plan, "evidence_action_plan_digest"),
        produced(mr47, "refusal_fix_digest"),
        "the assembled plan is the refusal's fix"
    );
    let residual = produced(plan, "plan_residual");
    assert!(residual.starts_with("MR47"), "{residual}");
    assert!(
        residual.ends_with("OPEN-OWN-11; OPEN-OWN-11; OPEN-OWN-10"),
        "{residual}"
    );

    for s in &receipt.stages {
        assert_eq!(
            s.claim_colour, None,
            "stage {}: no colour at M0 on this journey",
            s.name
        );
    }
    for krate in ["fchem-claim", "fchem-admit"] {
        assert!(
            receipt.crates_exercised.contains(krate),
            "crates_exercised lacks {krate}: {:?}",
            receipt.crates_exercised
        );
    }
    assert_eq!(
        receipt.verdict(),
        JourneyVerdict::Green,
        "{:?}",
        receipt.verdict()
    );

    // The §56.0 lines the runner wrote: colour null, grants [], policy null.
    for l in &executed.lines {
        let Ok(Json::Obj(f)) = Json::parse(l) else {
            panic!("not a JSON line: {l}");
        };
        assert_eq!(f.get("colour"), Some(&Json::Null), "{l}");
        assert_eq!(f.get("grants"), Some(&Json::Arr(Vec::new())), "{l}");
        let stage_name = match f.get("stage") {
            Some(Json::Str(s)) => s.clone(),
            _ => String::new(),
        };
        if stage_name == "mr47_refusal" {
            assert_eq!(f.get("policy"), Some(&Json::Null), "{l}");
            assert_eq!(
                f.get("refusal"),
                Some(&Json::Str(SERVICE_LIFE.into())),
                "{l}"
            );
        } else if [
            "requirement_parse",
            "dur0_screen",
            "measurement_plan",
            "passport",
        ]
        .contains(&stage_name.as_str())
        {
            assert_eq!(f.get("policy"), Some(&Json::Null), "{l}");
        }
    }
    log.push(
        LogLine::check("BD-066.07", "mr47_refusal", t)
            .journey(&id, "fchem-claim")
            .outcome("Refused")
            .refusal(Some(SERVICE_LIFE))
            .input("spec_hash", format!("b3:{}", receipt.spec_hash))
            .input("denial_policy", denial_policy.to_owned()),
    );
    log.push(
        LogLine::check("BD-066.07", "measurement_plan", t)
            .journey(&id, "fchem-claim")
            .outcome("Evaluated")
            .input("spec_hash", format!("b3:{}", receipt.spec_hash))
            .input(
                "plan",
                produced(plan, "evidence_action_plan_digest").to_owned(),
            ),
    );
    log.finish();
}

/// The plan file declares the §39.8 plan: nine protocols, six steps in §39.8's order, the dark and dry controls on
/// their citations, every step with a range, and contingencies.
#[test]
fn the_plan_file_declares_the_section_39_8_plan() {
    let files = journey_files(DIR);
    let id = journey_id(&files);
    let mut log = Log::new("bd066_04_plan_file.jsonl");
    let t = Instant::now();
    let text = String::from_utf8(files["protocols.toml"].clone()).expect("UTF-8");
    let d = plan_declaration(&text).expect("the plan file reads");
    assert_eq!(d.steps.len(), 6);
    let firsts: Vec<&str> = d.steps.iter().map(|s| s.protocols[0].id.as_str()).collect();
    assert_eq!(
        firsts,
        [
            "PROT-AGE-05",
            "PROT-AGE-01",
            "PROT-SURF-01",
            "PROT-SOL-01",
            "PROT-DMA-01",
            "PROT-TACK-01"
        ]
    );
    let control = |id: &str| {
        d.steps
            .iter()
            .flat_map(|s| &s.protocols)
            .find(|c| c.id.as_str() == id)
            .and_then(|c| c.control.clone())
    };
    assert_eq!(
        control("PROT-AGE-06").as_deref(),
        Some("dark-control arm at matched specimen T and RH")
    );
    assert_eq!(control("PROT-AGE-05").as_deref(), Some("dry-control arm"));
    assert!(d.steps.iter().all(|s| s.cost.range.is_some()));
    assert!(!d.contingencies.is_empty());
    // A step citing a protocol the file does not declare, a second schema, and an unknown key are refused.
    for (from, to) in [
        (
            "protocols = [\"PROT-TACK-01\"]",
            "protocols = [\"PROT-TACK-02\"]",
        ),
        ("fchem.journey-protocols.v2", "fchem.journey-protocols.v1"),
        ("cost_hi = \"8\"", "cost_hi = \"8\"\ncost_max = \"9\""),
        ("cost_expected = \"6\"", "cost_expected = \"six\""),
    ] {
        assert!(text.contains(from), "{from}");
        assert!(
            plan_declaration(&text.replacen(from, to, 1)).is_err(),
            "{from} -> {to}"
        );
    }
    log.push(
        LogLine::check("BD-066.04", "plan", t)
            .journey(&id, "fchem-vv")
            .outcome("Evaluated")
            .input("protocols", b3(text.as_bytes()))
            .input("register", b3(&files["expected/protocol_register.tsv"])),
    );
    log.finish();
}

const STABLE: [&str; 9] = [
    "bead", "journey", "stage", "crate", "outcome", "refusal", "colour", "grants", "policy",
];

fn project(line: &str) -> String {
    let Ok(Json::Obj(fields)) = Json::parse(line) else {
        panic!("not a JSON object line: {line}");
    };
    let mut kept: BTreeMap<String, Json> = STABLE
        .iter()
        .map(|k| {
            (
                (*k).to_owned(),
                fields.get(*k).cloned().unwrap_or(Json::Null),
            )
        })
        .collect();
    for extra in [
        "profile",
        "verdict",
        "journey_id",
        "attempts",
        "consumed",
        "counted",
    ] {
        if let Some(v) = fields.get(extra) {
            kept.insert(extra.to_owned(), v.clone());
        }
    }
    if let Some(Json::Obj(inputs)) = fields.get("inputs")
        && let Some(h) = inputs.get("spec_hash")
    {
        kept.insert("inputs.spec_hash".into(), h.clone());
    }
    Json::Obj(kept).render()
}

/// BD-066.07: the checked-in transcript (the §56.0 lines of `cargo xtask journey run J-B-02 --bead BD-066.07`)
/// matches a fresh run on the fields a rerun reproduces; drift fails. The run is over the directory with
/// `transcript.jsonl` empty, the state the transcript was generated from (`support::take_transcript`).
#[test]
fn the_transcript_matches_a_fresh_run() {
    let mut files = journey_files(DIR);
    let text = take_transcript(&mut files);
    let executed = run(&files, "BD-066.07");
    let fresh: Vec<String> = executed.lines.iter().map(|l| project(l)).collect();
    let recorded: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(project)
        .collect();
    assert!(!recorded.is_empty(), "transcript.jsonl is empty");
    for (i, (want, got)) in recorded.iter().zip(&fresh).enumerate() {
        assert_eq!(
            got,
            want,
            "transcript line {} drifts from the run (observed, then recorded)",
            i + 1
        );
    }
    assert_eq!(recorded.len(), fresh.len());
}

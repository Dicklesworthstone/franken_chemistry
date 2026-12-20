//! BD-066.04: the refusal's measurement plan (`EvidenceActionPlan::Actions`, M0 form) and the resolvable-fix check
//! against the checked-in §23.3 register list. One §56.0 journey line per case (`bead` BD-066.04, `journey` J-B-02,
//! `stage` plan, `crate` fchem-claim, `refusal` null, `policy` null).
//!
//! The register list is the journey's `expected/protocol_register.tsv`, read by this crate's reader. The plan's steps
//! are a Rust transcription of §39.8 (`support::section_39_8_plan`): the plan file `protocols.toml` is TOML, which
//! fchem-vv's adapter reads, and fchem-vv's journey tests assemble the plan from it.
//!
//! Green does NOT prove that the cited cards would decide the question, that the illustrative costs are right, or
//! that any plan resolves anything: no forward operator or observability report exists before M1/M2, so
//! discrimination is never estimated.

mod support;

use std::collections::BTreeSet;
use std::time::Instant;

use fchem_claim::refusal::mr47;
use fchem_claim::refusal::plan::{
    Contingency, CostBasis, CostEstimate, DiscriminationEstimate, EvidenceActionPlan,
    MeasureAction, PlannedAction, ProtocolCitation, ProtocolId, Unresolved,
};
use fchem_claim::refusal::plan_assembly::{self, PlanDeclaration};
use fchem_claim::refusal::requirement::Requirement;
use fchem_claim::refusal::resolvable::{self, PlanDefect, ProtocolRegister};
use fchem_elements::Rational;
use support::{
    DARK_CONTROL, DRY_CONTROL, JourneyLine, PRODUCT_QUESTION, REFUSAL_JOURNEY, REGISTER, Rng, b3,
    case_seed, emit, master_seed, section_39_8_plan,
};

const BEAD: &str = "BD-066.04";
/// §56.0 rule 3 [U default]: 200 seeded subsets, base seed stated here and logged.
const CASES: u64 = 200;
const SEED: u64 = 0x066_0004;

fn line(inputs: Vec<(String, String)>, outcome: &'static str, t: Instant) -> String {
    JourneyLine {
        bead: BEAD,
        journey: REFUSAL_JOURNEY,
        stage: "plan",
        inputs,
        outcome,
        refusal: None,
        extra: Vec::new(),
        started: t,
    }
    .render()
}

fn input(name: &str, text: &str) -> (String, String) {
    (name.to_owned(), b3(text.as_bytes()))
}

fn register() -> ProtocolRegister {
    ProtocolRegister::parse(REGISTER).expect("the checked-in register list reads")
}

fn product_plan() -> EvidenceActionPlan {
    let requirement = Requirement::parse(PRODUCT_QUESTION).expect("reads");
    mr47::decide(&requirement, &section_39_8_plan())
        .expect("constructs")
        .expect("refused")
        .fix()
        .clone()
}

fn id(text: &str) -> ProtocolId {
    ProtocolId::parse(text).expect("a protocol id")
}

/// The register list holds the 36 §23.3 ids, and the two mandatory control arms.
#[test]
fn the_register_list_holds_the_section_23_3_ids() {
    let t = Instant::now();
    let r = register();
    assert_eq!(r.len(), 36);
    assert_eq!(
        r.get(&id("PROT-AGE-06"))
            .and_then(|e| e.mandatory_control.as_deref()),
        Some(DARK_CONTROL)
    );
    assert_eq!(
        r.get(&id("PROT-AGE-05"))
            .and_then(|e| e.mandatory_control.as_deref()),
        Some(DRY_CONTROL)
    );
    let controlled = r
        .ids()
        .filter(|i| r.get(i).is_some_and(|e| e.mandatory_control.is_some()))
        .count();
    assert_eq!(controlled, 2);
    assert!(!r.contains(&id("PROT-COMF-60")), "no §23.3 row");
    emit(
        "bd-066-04-register.jsonl",
        &[line(vec![input("register", REGISTER)], "Evaluated", t)],
    );
}

/// The product question's refusal carries a non-empty `Actions` plan citing the Done-when ids, PROT-AGE-06 with its
/// dark control, in §39.8's order, with the three owner inputs in `residual`; the check accepts it.
#[test]
fn the_product_questions_plan_cites_the_ids_in_order_and_names_the_owner_inputs() {
    let t = Instant::now();
    let plan = product_plan();
    let cited: Vec<String> = plan.cited().iter().map(|i| i.as_str().to_owned()).collect();
    assert_eq!(
        cited,
        [
            "PROT-AGE-05",
            "PROT-DMA-01",
            "PROT-AGE-01",
            "PROT-AGE-03",
            "PROT-AGE-06",
            "PROT-SURF-01",
            "PROT-AGE-07",
            "PROT-SOL-01",
            "PROT-TACK-01"
        ]
    );
    for done_when in [
        "PROT-TACK-01",
        "PROT-AGE-01",
        "PROT-AGE-03",
        "PROT-AGE-06",
        "PROT-AGE-07",
        "PROT-SURF-01",
    ] {
        assert!(cited.iter().any(|c| c == done_when), "{done_when}");
    }
    let age06 = plan
        .steps()
        .iter()
        .flat_map(PlannedAction::protocols)
        .find(|c| c.id == id("PROT-AGE-06"))
        .expect("PROT-AGE-06 cited");
    assert_eq!(age06.control.as_deref(), Some(DARK_CONTROL));
    let residual: Vec<(&str, &str)> = plan
        .residual()
        .iter()
        .map(|u| (u.item.as_str(), u.cites.as_str()))
        .collect();
    assert!(residual[0].1.starts_with("MR47"), "{residual:?}");
    for (input, open) in [
        ("thresholds", "OPEN-OWN-11"),
        ("duty", "OPEN-OWN-11"),
        ("polyol-class", "OPEN-OWN-10"),
    ] {
        assert!(
            residual
                .iter()
                .any(|(item, cites)| item.contains(&format!("`{input}`")) && *cites == open),
            "{input}: {residual:?}"
        );
    }
    assert!(matches!(
        plan.discrimination(),
        Some(DiscriminationEstimate::NotEstimated { .. })
    ));
    assert_eq!(resolvable::check(&plan, &register()), Ok(()));
    let text = plan.render();
    assert!(
        text.contains("(illustrative)"),
        "every cost is labelled illustrative"
    );
    emit(
        "bd-066-04-product-plan.jsonl",
        &[line(
            vec![
                input("requirement", PRODUCT_QUESTION),
                input("register", REGISTER),
                input("plan", &text),
            ],
            "Evaluated",
            t,
        )],
    );
}

type Edit = fn(&mut Parts);

/// The plan's parts, editable one at a time.
struct Parts {
    steps: Vec<MeasureAction>,
    contingencies: Vec<Contingency>,
    discrimination: DiscriminationEstimate,
    cost: CostEstimate,
    residual: Vec<Unresolved>,
}

fn parts(plan: &EvidenceActionPlan) -> Parts {
    Parts {
        steps: plan
            .steps()
            .iter()
            .map(|s| match s {
                PlannedAction::Measure(m) => m.clone(),
                other => panic!("expected Measure step, got {other:?}"),
            })
            .collect(),
        contingencies: plan.contingencies().to_vec(),
        discrimination: plan.discrimination().expect("Actions discrimination").clone(),
        cost: plan.cost().expect("Actions cost").clone(),
        residual: plan.residual().to_vec(),
    }
}

fn rebuild(p: Parts) -> EvidenceActionPlan {
    EvidenceActionPlan::Actions {
        steps: p.steps.into_iter().map(PlannedAction::Measure).collect(),
        contingencies: p.contingencies,
        discrimination: p.discrimination,
        cost: p.cost,
        residual: p.residual,
    }
}

#[test]
fn unchecked_totals_do_not_imply_a_proven_cost_mismatch() {
    let honest = product_plan();
    let reg = register();
    let cases: [(Edit, PlanDefect); 3] = [
        (
            |p| p.steps[0].cost.range = None,
            PlanDefect::CostWithoutRange { step: 1 },
        ),
        (
            |p| {
                p.steps[0].cost.unit.push_str("-other");
                p.steps[0].cost.expected = Rational::integer(100_000);
            },
            PlanDefect::MixedUnits { step: 1 },
        ),
        (
            |p| {
                for cost in p.steps.iter_mut().map(|s| &mut s.cost) {
                    let big = Rational::integer(i128::MAX);
                    cost.expected = big;
                    cost.range = Some((big, big));
                }
            },
            PlanDefect::CostSumOverflow { step: 2 },
        ),
    ];
    for (edit, expected) in cases {
        let mut p = parts(&honest);
        edit(&mut p);
        let defects = resolvable::check(&rebuild(p), &reg).unwrap_err();
        assert!(defects.contains(&expected), "{defects:?}");
        assert!(!defects.contains(&PlanDefect::TotalMismatch), "{defects:?}");
        assert!(!defects.contains(&PlanDefect::NotCheapestFirst { step: 2 }));
    }
}

/// Each malformed plan fails the check with its own defect, "resolves" included; the assembled plan passes.
#[test]
fn the_check_rejects_each_malformed_plan_and_accepts_the_assembled_one() {
    let t = Instant::now();
    let honest = product_plan();
    let reg = register();
    let cases: [(&str, Edit, PlanDefect); 14] = [
        (
            "unregistered id",
            |p| p.steps[5].protocols[0].id = ProtocolId::parse("PROT-TACK-02").unwrap(),
            PlanDefect::Unregistered {
                step: 6,
                id: ProtocolId::parse("PROT-TACK-02").unwrap(),
            },
        ),
        (
            "step with no cost range",
            |p| p.steps[2].cost.range = None,
            PlanDefect::CostWithoutRange { step: 3 },
        ),
        (
            "empty contingencies",
            |p| p.contingencies.clear(),
            PlanDefect::NoContingencies,
        ),
        (
            "empty residual",
            |p| p.residual.clear(),
            PlanDefect::NoResidual,
        ),
        (
            "claims it resolves",
            |p| {
                p.discrimination = DiscriminationEstimate::Claimed {
                    resolves: true,
                    basis: "the plan decides it".into(),
                }
            },
            PlanDefect::DiscriminationClaimed { resolves: true },
        ),
        (
            "claims a partial discrimination",
            |p| {
                p.discrimination = DiscriminationEstimate::Claimed {
                    resolves: false,
                    basis: "halves it".into(),
                }
            },
            PlanDefect::DiscriminationClaimed { resolves: false },
        ),
        (
            "light arm without its dark control",
            |p| p.steps[1].protocols[2].control = None,
            PlanDefect::MissingControl {
                step: 2,
                id: ProtocolId::parse("PROT-AGE-06").unwrap(),
                control: DARK_CONTROL.into(),
            },
        ),
        (
            "dry-and-retest without its dry control",
            |p| p.steps[0].protocols[0].control = Some("a wet control".into()),
            PlanDefect::MissingControl {
                step: 1,
                id: ProtocolId::parse("PROT-AGE-05").unwrap(),
                control: DRY_CONTROL.into(),
            },
        ),
        (
            "not cheapest first",
            |p| p.steps.swap(0, 5),
            PlanDefect::NotCheapestFirst { step: 6 },
        ),
        (
            "total not the sum",
            |p| p.cost.expected = Rational::ONE,
            PlanDefect::TotalMismatch,
        ),
        (
            "total without range",
            |p| p.cost.range = None,
            PlanDefect::TotalWithoutRange,
        ),
        (
            "expected cost outside its range",
            |p| p.steps[3].cost.range = Some((Rational::ONE, Rational::integer(2))),
            PlanDefect::CostOutsideRange { step: 4 },
        ),
        (
            "contingency after no step",
            |p| p.contingencies[0].after = "a step the plan does not have".into(),
            PlanDefect::ContingencyNamesNoStep { index: 1 },
        ),
        ("no steps", |p| p.steps.clear(), PlanDefect::NoSteps),
    ];
    let mut lines = vec![line(vec![input("plan", &honest.render())], "Evaluated", t)];
    assert_eq!(resolvable::check(&honest, &reg), Ok(()));
    for (name, edit, defect) in cases {
        let mut p = parts(&honest);
        edit(&mut p);
        let planted = rebuild(p);
        let defects = resolvable::check(&planted, &reg).expect_err(name);
        assert!(
            defects.contains(&defect),
            "stage plan, case `{name}`: expected {defect:?}, observed {defects:?}"
        );
        lines.push(line(
            vec![
                input("register", REGISTER),
                input("plan", &planted.render()),
            ],
            "Failed",
            t,
        ));
    }
    // A step citing nothing, and a step in another unit.
    let mut p = parts(&honest);
    p.steps[4].protocols.clear();
    p.steps[4].cost.unit = "lab-days".into();
    let defects = resolvable::check(&rebuild(p), &reg).expect_err("malformed");
    assert!(
        defects.contains(&PlanDefect::StepCitesNothing { step: 5 }),
        "{defects:?}"
    );
    assert!(
        defects.contains(&PlanDefect::MixedUnits { step: 5 }),
        "{defects:?}"
    );
    lines.push(line(
        vec![input("case", "step cites nothing, other unit")],
        "Failed",
        t,
    ));
    emit("bd-066-04-check.jsonl", &lines);
}

/// A one-step-per-id plan over `ids`, in ascending expected cost, each id with its register control.
fn plan_over(ids: &[ProtocolId], reg: &ProtocolRegister, rng: &mut Rng) -> PlanDeclaration {
    let mut expected = 0u64;
    let steps = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            expected += rng.below(3);
            let e = Rational::integer(i128::from(expected));
            MeasureAction {
                label: format!("step {i}"),
                protocols: vec![ProtocolCitation {
                    id: id.clone(),
                    control: reg.get(id).and_then(|r| r.mandatory_control.clone()),
                }],
                cost: CostEstimate {
                    unit: "relative cost units".into(),
                    expected: e,
                    range: Some((e, e.checked_add(Rational::ONE).expect("small"))),
                    basis: CostBasis::Illustrative,
                },
            }
        })
        .collect();
    PlanDeclaration {
        steps,
        contingencies: vec![Contingency {
            after: "step 0".into(),
            if_observed: "anything".into(),
            then: "continue".into(),
        }],
    }
}

/// For 200 seeded subsets of registered ids the check accepts exactly the complete plans; adding an unregistered id
/// always fails it, and so does dropping a required part.
#[test]
fn random_registered_subsets_pass_and_an_unregistered_id_always_fails() {
    let t = Instant::now();
    let reg = register();
    let all: Vec<ProtocolId> = reg.ids().cloned().collect();
    let requirement = Requirement::parse(PRODUCT_QUESTION).expect("reads");
    let master = master_seed(SEED);
    let mut lines = Vec::new();
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let mut subset: Vec<ProtocolId> = all.iter().filter(|_| rng.chance(30)).cloned().collect();
        if subset.is_empty() {
            subset.push(all[usize::try_from(rng.below(all.len() as u64)).unwrap()].clone());
        }
        let honest = plan_assembly::assemble(&plan_over(&subset, &reg, &mut rng), &requirement);
        let names: Vec<&str> = subset.iter().map(ProtocolId::as_str).collect();
        assert_eq!(
            resolvable::check(&honest, &reg),
            Ok(()),
            "stage plan, seed {seed}: a complete plan over registered ids {names:?} was rejected"
        );
        // An id outside the register: a family the register does not hold, or a number it does not.
        let stranger = loop {
            let family =
                ["TACK", "AGE", "DMA", "ZZZ", "SURF"][usize::try_from(rng.below(5)).unwrap()];
            let candidate =
                ProtocolId::parse(&format!("PROT-{family}-{:02}", 1 + rng.below(99))).unwrap();
            if !reg.contains(&candidate) {
                break candidate;
            }
        };
        let mut with_stranger = subset.clone();
        let at = usize::try_from(rng.below(with_stranger.len() as u64 + 1)).unwrap();
        with_stranger.insert(at, stranger.clone());
        let planted =
            plan_assembly::assemble(&plan_over(&with_stranger, &reg, &mut rng), &requirement);
        let defects = resolvable::check(&planted, &reg).expect_err("an unregistered id passed");
        assert!(
            defects
                .iter()
                .any(|d| matches!(d, PlanDefect::Unregistered { id, .. } if *id == stranger)),
            "stage plan, seed {seed}: {} not reported: {defects:?}",
            stranger.as_str()
        );
        // Dropping a required part fails too.
        let incomplete = match rng.below(3) {
            0 => {
                let mut d = plan_over(&subset, &reg, &mut rng);
                d.contingencies.clear();
                plan_assembly::assemble(&d, &requirement)
            }
            1 => {
                let mut d = plan_over(&subset, &reg, &mut rng);
                d.steps[0].cost.range = None;
                plan_assembly::assemble(&d, &requirement)
            }
            _ => {
                let mut p = parts(&honest);
                p.residual.clear();
                rebuild(p)
            }
        };
        assert!(
            resolvable::check(&incomplete, &reg).is_err(),
            "stage plan, seed {seed}: incomplete plan passed"
        );
        if i == 0 || i + 1 == CASES {
            lines.push(line(
                vec![
                    ("seed".into(), format!("seed:{seed}")),
                    input("register", REGISTER),
                    input("plan", &honest.render()),
                ],
                "Evaluated",
                t,
            ));
        }
    }
    let cited: BTreeSet<&str> = all.iter().map(ProtocolId::as_str).collect();
    assert_eq!(cited.len(), 36);
    lines.push(line(
        vec![
            ("seed".into(), format!("seed:{master}")),
            input("register", REGISTER),
        ],
        "Evaluated",
        t,
    ));
    emit("bd-066-04-property.jsonl", &lines);
}

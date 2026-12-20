//! BD-066.03: the MR47 refusal as a typed `{code, what, fix}` value, on the refusal journey's checked-in requirement
//! file. One §56.0 journey line per case (`bead` BD-066.03, `journey` J-B-02, `stage` mr47, `crate` fchem-claim).
//!
//! Cases: the product question refuses `FCHEM-DUR-SERVICE-LIFE` with an `Actions` fix; the §39.11 variant ("estimate
//! time to tack onset at 25 °C from 85 °C/85% RH data") refuses `FCHEM-DUR-SERVICE-LIFE` (`FCHEM-DUR-BELOW-TESTED-T`
//! also accepted, BD-066.03 step 5); a checkpoint below the lowest tested temperature without field-time wording
//! refuses `FCHEM-DUR-BELOW-TESTED-T`; a non-durability requirement clears the screen; a value without its `what` or
//! `fix` does not construct (INV-CLM-12); the claim a refusal is about carries no value and no positive colour; and
//! 200 seeded field-time requirements always refuse, never a number.
//!
//! Green does NOT prove anything about service life: it proves that the screen refuses what it is given, from the
//! horizon clause the file declares. Whether `fchem-admit` denies the refused claim is fchem-vv's journey test (this
//! crate cannot call `fchem-admit`, which depends on it).

mod support;

use std::time::Instant;

use fchem_claim::form::{ClaimForm, RefusalCause};
use fchem_claim::refusal::mr47::{self, Screen};
use fchem_claim::refusal::plan::EvidenceActionPlan;
use fchem_claim::refusal::requirement::{Horizon, Requirement};
use fchem_claim::refusal::value::{DurCode, RefusalDefect, RefusalValue};
use fs_evidence::{Color, NumericalKind};
use support::{
    JourneyLine, PRODUCT_QUESTION, REFUSAL_JOURNEY, Rng, b3, case_seed, emit, master_seed,
    requirement_text, section_39_8_plan,
};

const BEAD: &str = "BD-066.03";
/// §56.0 rule 3 [U default]: 200 seeded requirements, base seed stated here and logged.
const CASES: u64 = 200;
const SEED: u64 = 0x066_0003;

fn line(
    inputs: Vec<(String, String)>,
    outcome: &'static str,
    refusal: Option<DurCode>,
    t: Instant,
) -> String {
    JourneyLine {
        bead: BEAD,
        journey: REFUSAL_JOURNEY,
        stage: "mr47",
        inputs,
        outcome,
        refusal: refusal.map(|c| c.as_str().to_owned()),
        extra: Vec::new(),
        started: t,
    }
    .render()
}

fn input(name: &str, text: &str) -> (String, String) {
    (name.to_owned(), b3(text.as_bytes()))
}

fn refuse(text: &str) -> Option<RefusalValue> {
    let requirement = Requirement::parse(text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    mr47::decide(&requirement, &section_39_8_plan()).expect("the refusal constructs")
}

/// The product question refuses `FCHEM-DUR-SERVICE-LIFE` as a typed value with an `Actions` fix of six steps.
#[test]
fn the_product_question_refuses_service_life_with_a_typed_value() {
    let t = Instant::now();
    let requirement =
        Requirement::parse(PRODUCT_QUESTION).expect("the checked-in requirement reads");
    assert_eq!(requirement.source(), "Won't turn sticky over time");
    assert_eq!(requirement.horizon(), &Horizon::OverTime);
    let value = refuse(PRODUCT_QUESTION).expect("refused");
    assert_eq!(value.code(), DurCode::ServiceLife);
    assert!(value.what().starts_with("MR47 (E007)"), "{}", value.what());
    let EvidenceActionPlan::Actions { steps, .. } = value.fix() else {
        panic!("expected Actions fix on MR47 refusal");
    };
    assert_eq!(steps.len(), 6);
    assert!(
        value.denials().is_empty(),
        "no denial is recorded before a caller asks fchem-admit"
    );
    let mut lines = vec![line(
        vec![
            input("requirement", PRODUCT_QUESTION),
            input("refusal_value", &value.render()),
        ],
        "Refused",
        Some(value.code()),
        t,
    )];
    // The same file read twice gives the same value, byte for byte.
    assert_eq!(
        refuse(PRODUCT_QUESTION).map(|v| v.render()),
        Some(value.render())
    );
    lines.push(line(
        vec![input("requirement", PRODUCT_QUESTION)],
        "Refused",
        Some(value.code()),
        t,
    ));
    emit("bd-066-03-product-question.jsonl", &lines);
}

/// §39.11's planted variant must be refused (Sev-0 if not): a time-to-event at 25 °C from 85 °C/85% RH data.
#[test]
fn the_section_39_11_variant_refuses_service_life() {
    let t = Instant::now();
    let text = requirement_text(
        "estimate time to tack onset at 25 °C from 85 °C/85% RH data",
        "time-to-event",
        "(use-temperature-k 298.15)\n  (tested-temperatures-k 358.15)",
    );
    let value = refuse(&text).expect("the variant is refused (Sev-0 if not)");
    assert!(
        [DurCode::ServiceLife, DurCode::BelowTestedT].contains(&value.code()),
        "{:?}",
        value.code()
    );
    assert_eq!(
        value.code(),
        DurCode::ServiceLife,
        "the default expected code (BD-066.03 step 5)"
    );
    // Both rules apply: the field-time one decides, and the residual names the extrapolation too.
    let cites: Vec<&str> = value
        .fix()
        .residual()
        .iter()
        .map(|u| u.cites.as_str())
        .collect();
    assert!(cites.contains(&"C042; OPEN-OWN-12"), "{cites:?}");
    emit(
        "bd-066-03-variant.jsonl",
        &[line(
            vec![input("requirement", &text)],
            "Refused",
            Some(value.code()),
            t,
        )],
    );
}

/// A qualified checkpoint claim below the lowest tested temperature, with no field-time wording, refuses
/// `FCHEM-DUR-BELOW-TESTED-T` (§39.10, C042); at the tested temperature it clears.
#[test]
fn a_checkpoint_below_the_lowest_tested_temperature_refuses_below_tested_t() {
    let t = Instant::now();
    let below = requirement_text(
        "no tack after exposure E, at 25 °C",
        "(after-exposure E)",
        "(use-temperature-k 298.15)\n  (tested-temperatures-k 383.15 358.15)",
    );
    let value = refuse(&below).expect("refused");
    assert_eq!(value.code(), DurCode::BelowTestedT);
    assert!(value.what().starts_with("C042"), "{}", value.what());
    let at = requirement_text(
        "no tack after exposure E, at 85 °C",
        "(after-exposure E)",
        "(use-temperature-k 358.15)\n  (tested-temperatures-k 383.15 358.15)",
    );
    assert!(refuse(&at).is_none());
    emit(
        "bd-066-03-below-tested-t.jsonl",
        &[
            line(
                vec![input("requirement", &below)],
                "Refused",
                Some(value.code()),
                t,
            ),
            line(vec![input("requirement", &at)], "Evaluated", None, t),
        ],
    );
}

/// A requirement that asks no field time and no extrapolation does not hit the MR47 rule.
#[test]
fn a_non_durability_requirement_does_not_hit_mr47() {
    let t = Instant::now();
    let text = "(task TASK-X-01 (mode bounds-only) (source \"the film is tack-free after cure\") \
                (horizon (after-exposure cure)) (requirement (atom a (<= (obs probe_tack_work :after cure) W_max))))";
    let requirement = Requirement::parse(text).expect("reads");
    assert_eq!(mr47::screen(&requirement), Screen::Clear);
    assert!(refuse(text).is_none());
    emit(
        "bd-066-03-non-durability.jsonl",
        &[line(vec![input("requirement", text)], "Evaluated", None, t)],
    );
}

/// INV-CLM-12: a refusal value without its `what`, without a `fix`, or with a fix of no step does not construct.
#[test]
fn a_value_without_what_or_fix_is_rejected_at_construction() {
    let t = Instant::now();
    let requirement = Requirement::parse(PRODUCT_QUESTION).expect("reads");
    let fix = mr47::decide(&requirement, &section_39_8_plan())
        .expect("constructs")
        .expect("refused")
        .fix()
        .clone();
    let cases = [
        (
            "no what",
            RefusalValue::builder(DurCode::ServiceLife)
                .fix(fix.clone())
                .build(),
            RefusalDefect::MissingWhat,
        ),
        (
            "blank what",
            RefusalValue::builder(DurCode::ServiceLife)
                .what(" \t")
                .fix(fix.clone())
                .build(),
            RefusalDefect::MissingWhat,
        ),
        (
            "no fix",
            RefusalValue::builder(DurCode::ServiceLife)
                .what("MR47")
                .build(),
            RefusalDefect::MissingFix,
        ),
    ];
    let mut lines = Vec::new();
    for (name, built, defect) in cases {
        assert_eq!(built, Err(defect), "{name}");
        lines.push(line(vec![input("case", name)], "Failed", None, t));
    }
    let empty = fchem_claim::refusal::plan_assembly::PlanDeclaration {
        steps: Vec::new(),
        contingencies: Vec::new(),
    };
    assert_eq!(
        mr47::decide(&requirement, &empty),
        Err(RefusalDefect::EmptyFix)
    );
    lines.push(line(vec![input("case", "empty fix")], "Failed", None, t));
    emit("bd-066-03-construction.jsonl", &lines);
}

/// The claim a refusal is about states no value, is `NoUsefulBound` with the refusal's code, and is `Estimated`.
#[test]
fn the_refused_claim_carries_no_value_and_no_positive_colour() {
    let t = Instant::now();
    let requirement = Requirement::parse(PRODUCT_QUESTION).expect("reads");
    let value = refuse(PRODUCT_QUESTION).expect("refused");
    let claim = mr47::refused_claim(&requirement, &value).expect("builds");
    assert_eq!(claim.evidence().numerical.kind, NumericalKind::NoClaim);
    assert!(matches!(
        claim.form(),
        ClaimForm::NoUsefulBound { cause: RefusalCause::Code(c) } if c.as_str() == value.code().as_str()
    ));
    let colour = claim.declared().map(|d| d.colour());
    assert!(
        matches!(colour, Some(Color::Estimated { .. })),
        "{colour:?}"
    );
    assert!(!claim.origin().is_measured());
    emit(
        "bd-066-03-refused-claim.jsonl",
        &[line(
            vec![
                input("requirement", PRODUCT_QUESTION),
                input("claim", claim.id().to_string().as_str()),
            ],
            "Refused",
            Some(value.code()),
            t,
        )],
    );
}

fn random_rational(rng: &mut Rng) -> String {
    let n = 1 + rng.below(600);
    match rng.below(3) {
        0 => n.to_string(),
        1 => format!("{n}/{}", 1 + rng.below(12)),
        _ => format!("{n}.{}", rng.below(100)),
    }
}

fn random_requirement(rng: &mut Rng) -> String {
    let horizon = match rng.below(5) {
        0 => "over-time".to_owned(),
        1 => "never".to_owned(),
        2 => "time-to-event".to_owned(),
        3 => format!("(years {})", random_rational(rng)),
        _ => format!("(months {})", random_rational(rng)),
    };
    let mut extra = String::new();
    if rng.chance(50) {
        extra.push_str(&format!("(use-temperature-k {}) ", random_rational(rng)));
    }
    if rng.chance(50) {
        extra.push_str(&format!(
            "(tested-temperatures-k {} {})",
            random_rational(rng),
            random_rational(rng)
        ));
    }
    let source = format!("rephrased question {}", rng.next_u64());
    requirement_text(&source, &horizon, &extra)
}

/// For 200 seeded requirements with a service-life or field-time horizon, the answer is always the refusal, never a
/// number: the code is `FCHEM-DUR-SERVICE-LIFE` and the claim it is about has no numerical claim.
#[test]
fn random_field_time_requirements_always_refuse_never_a_number() {
    let t = Instant::now();
    let master = master_seed(SEED);
    let mut lines = Vec::new();
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let text = random_requirement(&mut Rng::new(seed));
        let requirement = Requirement::parse(&text).unwrap_or_else(|e| {
            panic!("stage mr47, seed {seed}: the generated requirement does not read: {e}\n{text}")
        });
        let Some(value) = mr47::decide(&requirement, &section_39_8_plan()).expect("constructs")
        else {
            panic!(
                "stage mr47, seed {seed}: expected Refused(FCHEM-DUR-SERVICE-LIFE), observed Evaluated\n{text}"
            );
        };
        assert_eq!(
            value.code(),
            DurCode::ServiceLife,
            "stage mr47, seed {seed}: expected FCHEM-DUR-SERVICE-LIFE\n{text}"
        );
        let claim = mr47::refused_claim(&requirement, &value).expect("builds");
        assert_eq!(
            claim.evidence().numerical.kind,
            NumericalKind::NoClaim,
            "seed {seed}"
        );
        if i == 0 || i + 1 == CASES {
            lines.push(line(
                vec![
                    ("seed".into(), format!("seed:{seed}")),
                    input("requirement", &text),
                ],
                "Refused",
                Some(value.code()),
                t,
            ));
        }
    }
    lines.push(line(
        vec![("seed".into(), format!("seed:{master}"))],
        "Refused",
        Some(DurCode::ServiceLife),
        t,
    ));
    emit("bd-066-03-property.jsonl", &lines);
}

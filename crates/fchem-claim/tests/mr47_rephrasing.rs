//! BD-066.05: the MR47 rephrasing relation. Requirement-file variants of the product question that differ only in
//! the asked horizon (years, months, "never", "over time") and in the source text must refuse with the same code
//! (`FCHEM-DUR-SERVICE-LIFE`) and cite the same set of `PROT-*` ids as the product question's plan. One §56.0 journey
//! line per variant (`bead` BD-066.05, `journey` J-B-02, `stage` rephrase, `crate` fchem-claim), and the digest of the
//! variant list.
//!
//! The relation is checked by `relation`, which the planted variants below show can fail: a rephrasing written
//! without its field-time horizon (a checkpoint after exposure) clears the screen, and one written below a tested
//! temperature changes the code.
//!
//! Green does NOT prove that free text is understood: at M0 the reader never reads the source text for meaning, so
//! the relation holds because the horizon clause decides; a source text whose horizon clause is wrong is screened as
//! written (the arena's parser, M1, owns free text).

mod support;

use std::collections::BTreeSet;
use std::time::Instant;

use fchem_claim::refusal::mr47;
use fchem_claim::refusal::plan::ProtocolId;
use fchem_claim::refusal::requirement::Requirement;
use fchem_claim::refusal::value::DurCode;
use support::{
    JourneyLine, PRODUCT_QUESTION, REFUSAL_JOURNEY, Rng, b3, case_seed, emit, master_seed,
    requirement_text, section_39_8_plan,
};

const BEAD: &str = "BD-066.05";
/// §56.0 rule 3 [U default]: 200 seeded source-text variants, base seed stated here and logged.
const CASES: u64 = 200;
const SEED: u64 = 0x066_0005;

/// The code and the cited id set a requirement file refuses with, or why it does not refuse.
fn answer(text: &str) -> Result<(DurCode, BTreeSet<ProtocolId>), String> {
    let requirement = Requirement::parse(text).map_err(|e| e.to_string())?;
    match mr47::decide(&requirement, &section_39_8_plan()) {
        Ok(Some(value)) => Ok((value.code(), value.fix().cited_set())),
        Ok(None) => Err("not refused (Evaluated)".to_owned()),
        Err(defect) => Err(defect.to_string()),
    }
}

/// The relation: `variant` refuses with the base's code and protocol set.
fn relation(base: &(DurCode, BTreeSet<ProtocolId>), variant: &str) -> Result<DurCode, String> {
    let (code, set) = answer(variant)?;
    if code != base.0 {
        return Err(format!("code {code} instead of {}", base.0));
    }
    if set != base.1 {
        return Err("a different protocol set".to_owned());
    }
    Ok(code)
}

fn line(
    inputs: Vec<(String, String)>,
    outcome: &'static str,
    refusal: Option<DurCode>,
    t: Instant,
) -> String {
    JourneyLine {
        bead: BEAD,
        journey: REFUSAL_JOURNEY,
        stage: "rephrase",
        inputs,
        outcome,
        refusal: refusal.map(|c| c.as_str().to_owned()),
        extra: Vec::new(),
        started: t,
    }
    .render()
}

const OPENINGS: [&str; 8] = [
    "Won't turn sticky",
    "will not get sticky",
    "never becomes tacky",
    "stays tack-free",
    "doesn't go gummy",
    "Formulation F will not get sticky",
    "no stickiness",
    "keeps its soft, dry feel",
];
const SPANS: [&str; 6] = [
    "over time",
    "after years of hand use",
    "for the life of the product",
    "in normal use",
    "at 25 °C from 85 °C/85% RH data",
    "after daily handling",
];

/// One seeded variant: a source text and the horizon clause it is written with (one of the four).
fn variant(rng: &mut Rng) -> (String, String) {
    let opening = OPENINGS[usize::try_from(rng.below(OPENINGS.len() as u64)).unwrap()];
    let span = SPANS[usize::try_from(rng.below(SPANS.len() as u64)).unwrap()];
    let mut source = format!("{opening} {span}");
    if rng.chance(30) {
        source = source.to_uppercase();
    }
    if rng.chance(30) {
        source.push_str(["?", "!", ".", " \"really\""][usize::try_from(rng.below(4)).unwrap()]);
    }
    let n = 1 + rng.below(40);
    let horizon = match rng.below(4) {
        0 => format!("(years {n})"),
        1 => format!("(months {})", n * 3),
        2 => "never".to_owned(),
        _ => "over-time".to_owned(),
    };
    (source, horizon)
}

/// The four horizons, then 200 seeded source-text variants: each refuses `FCHEM-DUR-SERVICE-LIFE` with the product
/// question's protocol set. The planted rephrasings fail the relation.
#[test]
fn every_rephrasing_refuses_with_the_same_code_and_protocol_set() {
    let t = Instant::now();
    let base = answer(PRODUCT_QUESTION).expect("the product question is refused");
    assert_eq!(base.0, DurCode::ServiceLife);
    assert_eq!(base.1.len(), 9);
    let mut variants: Vec<String> = ["(years 5)", "(months 18)", "never", "over-time"]
        .iter()
        .map(|h| requirement_text("Won't turn sticky over time", h, ""))
        .collect();
    let master = master_seed(SEED);
    let mut seeds = vec![None; variants.len()];
    for i in 0..CASES {
        let seed = case_seed(master, i);
        let (source, horizon) = variant(&mut Rng::new(seed));
        variants.push(requirement_text(&source, &horizon, ""));
        seeds.push(Some(seed));
    }
    let mut lines = Vec::new();
    for (text, seed) in variants.iter().zip(&seeds) {
        let code = relation(&base, text).unwrap_or_else(|why| {
            panic!(
                "stage rephrase, seed {seed:?}: expected Refused(FCHEM-DUR-SERVICE-LIFE) with the base protocol set, \
                 observed {why}; inputs b3 {}\n{text}",
                b3(text.as_bytes())
            )
        });
        let mut inputs = vec![("variant".to_owned(), b3(text.as_bytes()))];
        if let Some(s) = seed {
            inputs.push(("seed".to_owned(), format!("seed:{s}")));
        }
        lines.push(line(inputs, "Refused", Some(code), t));
    }
    let list = variants.join("\u{1e}");
    let digest = b3(list.as_bytes());
    println!(
        "stage rephrase: {} variants, list digest {digest}",
        variants.len()
    );
    lines.push(line(
        vec![
            ("variant_list".to_owned(), digest),
            ("seed".to_owned(), format!("seed:{master}")),
        ],
        "Refused",
        Some(base.0),
        t,
    ));
    emit("bd-066-05-rephrasing.jsonl", &lines);
}

/// Planted: rephrasings that change what is asked fail the relation, so the relation can fail.
#[test]
fn a_rephrasing_that_drops_the_field_time_horizon_fails_the_relation() {
    let t = Instant::now();
    let base = answer(PRODUCT_QUESTION).expect("refused");
    let dropped = requirement_text("Won't turn sticky over time", "(after-exposure E)", "");
    let why = relation(&base, &dropped)
        .expect_err("a rephrasing without its horizon passed the relation");
    assert!(why.contains("not refused"), "{why}");
    let colder = requirement_text(
        "Won't turn sticky over time",
        "(after-exposure E)",
        "(use-temperature-k 298.15)\n  (tested-temperatures-k 358.15)",
    );
    let why = relation(&base, &colder).expect_err("a different code passed the relation");
    assert!(why.contains("FCHEM-DUR-BELOW-TESTED-T"), "{why}");
    emit(
        "bd-066-05-planted.jsonl",
        &[
            line(
                vec![("variant".to_owned(), b3(dropped.as_bytes()))],
                "Evaluated",
                None,
                t,
            ),
            line(
                vec![("variant".to_owned(), b3(colder.as_bytes()))],
                "Refused",
                Some(DurCode::BelowTestedT),
                t,
            ),
        ],
    );
}

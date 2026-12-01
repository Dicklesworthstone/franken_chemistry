//! BD-034.06, G-VV-CG0-01 arm: PD-13 (the urethane step missing one H) must refuse with the element named; the
//! balanced urethane step must certify. Both arms run on every test run (neither is ignored).
//!
//! Green does NOT prove: PD-14 (Mn as an integer; BD-038's arm) or PD-15 (a dropped product; CG0-02, BD-153), and it
//! writes no `gate_evidence` record (the `fchem-claims.json` registry is not in this crate's scope).

mod support;

use fchem_elements::{Rational, RefusalCode};
use fchem_formula::Formula;
use fchem_formula::conservation::verify_reaction;
use std::time::Instant;

fn terms(spec: &[(&str, i128)]) -> Vec<(Formula, Rational)> {
    spec.iter()
        .map(|(text, n)| (Formula::parse(text).unwrap(), Rational::integer(*n)))
        .collect()
}

const HONEST: &[(&str, i128)] = &[("C2H3NO", -1), ("CH4O", -1), ("C3H7NO2", 1)];
/// PD-13: the product written with one H fewer.
const PLANTED: &[(&str, i128)] = &[("C2H3NO", -1), ("CH4O", -1), ("C3H6NO2", 1)];

fn render(spec: &[(&str, i128)]) -> String {
    spec.iter()
        .map(|(t, n)| format!("{n} {t}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn cg0_01_honest_balanced_urethane_step_certifies() {
    let started = Instant::now();
    let verdict = verify_reaction(&terms(HONEST));
    let line = support::LogLine {
        bead: "BD-034.06",
        journey: None,
        stage: "G-VV-CG0-01/urethane/honest",
        inputs: support::input_of(&render(HONEST)),
        outcome: support::json_str(if verdict.is_ok() {
            "certified"
        } else {
            "refused"
        }),
        refusal: verdict.as_ref().err().map(|r| r.code.as_str()),
        started,
    };
    support::emit("bd-034.06-cg0-01-honest.jsonl", &[line.render()]);
    assert!(verdict.is_ok(), "honest control refused: {verdict:?}");
}

#[test]
fn cg0_01_planted_pd13_missing_hydrogen_refuses_naming_h() {
    let started = Instant::now();
    let verdict = verify_reaction(&terms(PLANTED));
    let detected = matches!(
        &verdict,
        Err(refusal) if refusal.code == RefusalCode::CompositionUnclosed
            && refusal.reason.starts_with("element H does not balance")
    );
    let line = support::LogLine {
        bead: "BD-034.06",
        journey: None,
        stage: "G-VV-CG0-01/urethane/planted",
        inputs: support::input_of(&render(PLANTED)),
        outcome: support::json_str(if detected {
            "detected"
        } else {
            "plant not detected"
        }),
        refusal: verdict.as_ref().err().map(|r| r.code.as_str()),
        started,
    };
    support::emit("bd-034.06-cg0-01-planted.jsonl", &[line.render()]);
    assert!(detected, "plant not detected: {verdict:?}");
}

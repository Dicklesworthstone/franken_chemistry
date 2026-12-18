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

/// FW-60.02c: G-VV-CG0-01's null run (the reaction arm). It uses 256 seeded balanced reactions R1·a + R2·b → P, where
/// P is written `(R1)a(R2)b`, so P balances by construction. Each reaction is written four more ways, and every way
/// must certify with the base's certificate:
/// - each formula respelled with its groups in another order;
/// - P's two groups swapped;
/// - the terms in another order;
/// - every coefficient scaled by one positive rational.
///
/// The certificate is LCM-scaled and canonically ordered, so none of these changes it. A false alarm is a refusal or a
/// changed certificate. The planted input is the same reaction with R2's coefficient raised by one, which must refuse
/// on every variant.
#[test]
fn fw60_02c_cg0_01_null_variants_over_seeded_balanced_reactions() {
    const BASES: u64 = 256;
    const WAYS: u64 = 4;
    let options = support::GenOptions {
        isotopes: false,
        charges: false,
        hydrates: false,
        max_depth: 2,
    };
    let seed = support::master_seed(600_221);
    let mut rng = support::Rng::new(seed);
    let (mut variants, mut false_alarms, mut planted, mut first) =
        (0usize, 0usize, 0usize, Vec::new());
    let scales = [(1, 1), (2, 1), (3, 1), (1, 2), (2, 3), (7, 5)];
    for base in 0..BASES {
        let r1 = support::GenFormula::generate(&mut rng, &options);
        let r2 = support::GenFormula::generate(&mut rng, &options);
        let (a, b) = (rng.range(1, 3), rng.range(1, 3));
        let reaction = |rng: &mut support::Rng,
                        respell: bool,
                        swap: bool,
                        (p, q): (i128, i128),
                        extra: i128| {
            let spell = |f: &support::GenFormula, rng: &mut support::Rng| {
                if respell {
                    f.render_shuffled(rng)
                } else {
                    f.render()
                }
            };
            let (s1, s2) = (spell(&r1, rng), spell(&r2, rng));
            let product = if swap {
                format!("({s2}){b}({s1}){a}")
            } else {
                format!("({s1}){a}({s2}){b}")
            };
            let k = Rational::new(p, q).unwrap();
            let scaled = |n: i128| Rational::integer(n).checked_mul(k).unwrap();
            vec![
                (Formula::parse(&s1).unwrap(), scaled(-a)),
                (Formula::parse(&s2).unwrap(), scaled(-(b + extra))),
                (Formula::parse(&product).unwrap(), scaled(1)),
            ]
        };
        let honest = verify_reaction(&reaction(&mut rng, false, false, (1, 1), 0));
        let Ok(certificate) = honest else {
            false_alarms += 1;
            first.push(format!("base {base}: {honest:?}"));
            continue;
        };
        for way in 0..WAYS {
            let scale = scales[rng.below(scales.len() as u64) as usize];
            let mut terms = reaction(
                &mut rng,
                way != 2,
                way == 1 || way == 3,
                if way == 3 { scale } else { (1, 1) },
                0,
            );
            if way == 2 {
                rng.shuffle(&mut terms);
            }
            variants += 1;
            match verify_reaction(&terms) {
                Ok(c) if c == certificate => {}
                other => {
                    false_alarms += 1;
                    if first.len() < 5 {
                        first.push(format!("base {base} way {way}: {other:?}"));
                    }
                }
            }
            let unbalanced = reaction(&mut rng, way != 2, false, (1, 1), 1);
            planted += usize::from(verify_reaction(&unbalanced).is_err());
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG0-01\"],\"arm\":\"formula-reactions\",\"bases\":{BASES},\
         \"variants\":{variants},\"false_alarms\":{false_alarms},\"planted_unbalanced_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert_eq!(
        planted as u64,
        BASES * WAYS,
        "an unbalanced reaction certified"
    );
}

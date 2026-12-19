//! BD-038.08, G-VV-CG0-12 (statistical inputs): PD-21 (Đ < 1) must refuse `FCHEM-IO-MWD-INVALID`; a valid MWD
//! artefact must pass. Both arms run on every test run (neither is ignored).
//!
//! Green does NOT prove the other CG0-12 inputs owned elsewhere, and it writes no `gate_evidence` record (the
//! `fchem-claims.json` registry does not exist yet; BD-038.08 leaves that item unmet).

mod support;

use fchem_elements::RationalInterval;
use fchem_polymer::{
    CalibrationBasis, Code, Dispersity, GpcTrace, MolarMass, Moments, Mwd, MwdBasis, MwdForm,
    ParametricFamily, Refusal,
};
use std::time::Instant;
use support::{Log, q};

fn schulz_zimm(moments: Moments) -> Result<Mwd, Refusal> {
    Mwd::new(
        MwdBasis::Number,
        MwdForm::Parametric {
            family: ParametricFamily::SchulzZimm,
            moments,
        },
    )
}

fn interval(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

#[test]
fn cg0_12_planted_pd21_dispersity_below_one_refuses() {
    let mut log = Log::new("bd038_08_cg0_12_planted.jsonl", "BD-038.08");
    let plants: Vec<(&str, Result<Mwd, Refusal>)> = vec![
        (
            "dispersity-9/10",
            schulz_zimm(Moments::MnDispersity {
                mn: MolarMass::exact(q("2000")),
                dispersity: Dispersity::exact(q("9/10")),
            }),
        ),
        (
            // The whole enclosure lies below 1.
            "dispersity-interval-below-one",
            schulz_zimm(Moments::MnDispersity {
                mn: MolarMass::exact(q("2000")),
                dispersity: Dispersity::interval(interval("4/5", "99/100")),
            }),
        ),
        (
            // Đ = Mw/Mn = 1800/2000 < 1, stated through the moments.
            "mw-below-mn",
            schulz_zimm(Moments::MnMw {
                mn: MolarMass::exact(q("2000")),
                mw: MolarMass::exact(q("1800")),
            }),
        ),
    ];
    for (name, result) in &plants {
        let started = Instant::now();
        let detected = matches!(result, Err(r) if r.code == Code::MwdInvalid);
        log.case(
            &format!("G-VV-CG0-12/planted/{name}"),
            name,
            detected,
            result.as_ref().err().map(|r| r.code.as_str()),
            &format!(
                "expected FCHEM-IO-MWD-INVALID; observed {:?}",
                result.as_ref().err().map(|r| &r.reason)
            ),
            started,
        );
        assert!(detected, "PD-21 {name} not detected: {result:?}");
    }
    log.emit();
}

#[test]
fn cg0_12_honest_valid_mwd_artefact_passes() {
    let mut log = Log::new("bd038_08_cg0_12_honest.jsonl", "BD-038.08");
    let controls: Vec<(&str, Result<Mwd, Refusal>)> = vec![
        (
            "flory-schulz-exact",
            Mwd::new(
                MwdBasis::Number,
                MwdForm::Parametric {
                    family: ParametricFamily::FlorySchulz,
                    moments: Moments::MnMw {
                        mn: MolarMass::exact(q("2000")),
                        mw: MolarMass::exact(q("3900")),
                    },
                },
            ),
        ),
        (
            "interval-moments",
            schulz_zimm(Moments::MnMw {
                mn: MolarMass::interval(interval("1950", "2050")),
                mw: MolarMass::interval(interval("2100", "2300")),
            }),
        ),
        (
            "weight-gpc-trace",
            Mwd::new(
                MwdBasis::Weight,
                MwdForm::Tabulated {
                    trace: GpcTrace::new([
                        (q("2000"), q("1")),
                        (q("3000"), q("2")),
                        (q("4000"), q("1")),
                    ])
                    .unwrap(),
                    calibration: CalibrationBasis::Conventional("polystyrene".to_owned()),
                },
            ),
        ),
    ];
    for (name, result) in &controls {
        let started = Instant::now();
        let passed = result.as_ref().is_ok_and(|m| {
            m.dispersity().lo() >= fchem_elements::Rational::ONE && m.mn().lo() > q("0")
        });
        log.case(
            &format!("G-VV-CG0-12/honest/{name}"),
            name,
            passed,
            result.as_ref().err().map(|r| r.code.as_str()),
            "expected the artefact to pass with Mw >= Mn > 0 and Đ >= 1",
            started,
        );
        assert!(passed, "honest control {name} refused: {result:?}");
    }
    log.emit();
}

/// FW-60.02d: CG0-12's null run. Each of 1,024 seeded distributions is written three ways, each a pair of equivalent
/// artefacts that must both pass with the same Mn, Mw and Đ:
/// - Mn with Đ against Mn with Mw = Đ·Mn, including Đ = 1, the PD-21 boundary, in one case in eight;
/// - exact moments against their point intervals;
/// - a GPC trace in weight amounts against the same trace in number amounts n_i = c·w_i/M_i, scaled by a seeded c.
///
/// A false alarm is a refusal or a changed moment. The planted check compares the stored forms instead of the
/// moments, so it must raise alarms on the same pairs.
#[test]
fn fw60_02d_cg0_12_null_variants_over_seeded_distributions() {
    const CASES: usize = 1_024;
    // Slice masses are 10·k for divisors k of 5040, so the exact sums stay far inside i128.
    let divisors: Vec<usize> = (1..=5040).filter(|k| 5040 % k == 0).collect();
    let seed = support::master_seed(600_212);
    let mut rng = support::Rng::new(seed);
    let r = |n: usize, d: usize| fchem_elements::Rational::new(n as i128, d as i128).unwrap();
    let (mut pairs, mut false_alarms, mut planted, mut boundary) = (0usize, 0usize, 0usize, 0usize);
    let mut first = Vec::new();
    for case in 0..CASES {
        let family = if rng.below(2) == 0 {
            ParametricFamily::FlorySchulz
        } else {
            ParametricFamily::SchulzZimm
        };
        let mn = r(500 + rng.below(99_500), 1 + rng.below(9));
        let j = if case % 8 == 0 { 0 } else { rng.below(301) };
        boundary += usize::from(j == 0);
        let d = r(100 + j, 100);
        let mw = mn.checked_mul(d).unwrap();
        let para =
            |moments: Moments| Mwd::new(MwdBasis::Number, MwdForm::Parametric { family, moments });
        let point = |x| MolarMass::interval(RationalInterval::new(x, x).unwrap());
        let mut picked: Vec<usize> = (0..3 + rng.below(13))
            .map(|_| divisors[rng.below(divisors.len())])
            .collect();
        picked.sort_unstable();
        picked.dedup();
        let masses: Vec<_> = picked.iter().map(|k| r(10 * k, 1)).collect();
        let mut weights: Vec<_> = masses.iter().map(|_| r(rng.below(1000), 1)).collect();
        weights[masses.len() / 2] = r(1 + rng.below(1000), 1);
        let c = r(1 + rng.below(1000), 1 + rng.below(1000));
        let numbers: Vec<_> = masses
            .iter()
            .zip(&weights)
            .map(|(m, w)| c.checked_mul(*w).unwrap().checked_div(*m).unwrap())
            .collect();
        let traced = |basis, amounts: &[fchem_elements::Rational]| {
            Mwd::new(
                basis,
                MwdForm::Tabulated {
                    trace: GpcTrace::new(masses.iter().copied().zip(amounts.iter().copied()))?,
                    calibration: CalibrationBasis::Conventional("polystyrene".to_owned()),
                },
            )
        };
        let candidates = [
            (
                para(Moments::MnDispersity {
                    mn: MolarMass::exact(mn),
                    dispersity: Dispersity::exact(d),
                }),
                para(Moments::MnMw {
                    mn: MolarMass::exact(mn),
                    mw: MolarMass::exact(mw),
                }),
            ),
            (
                para(Moments::MnMw {
                    mn: MolarMass::exact(mn),
                    mw: MolarMass::exact(mw),
                }),
                para(Moments::MnMw {
                    mn: point(mn),
                    mw: point(mw),
                }),
            ),
            (
                traced(MwdBasis::Weight, &weights),
                traced(MwdBasis::Number, &numbers),
            ),
        ];
        for (a, b) in candidates {
            pairs += 1;
            match (&a, &b) {
                (Ok(x), Ok(y))
                    if x.mn() == y.mn() && x.mw() == y.mw() && x.dispersity() == y.dispersity() =>
                {
                    planted += usize::from(x.form() != y.form());
                }
                _ => {
                    false_alarms += 1;
                    if first.len() < 5 {
                        first.push(format!("case {case}: {a:?} against {b:?}"));
                    }
                }
            }
        }
    }
    println!(
        "FW60NULL {{\"seed\":{seed},\"gates\":[\"G-VV-CG0-12\"],\"cases\":{CASES},\"variants\":{pairs},\
         \"false_alarms\":{false_alarms},\"dispersity_one_cases\":{boundary},\"planted_form_alarms\":{planted}}}"
    );
    assert_eq!(false_alarms, 0, "seed {seed}: {first:#?}");
    assert!(planted > 0, "the planted form check raised no alarm");
}

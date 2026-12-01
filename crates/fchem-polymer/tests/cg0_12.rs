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

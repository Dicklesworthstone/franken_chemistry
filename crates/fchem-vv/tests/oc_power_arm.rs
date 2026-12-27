//! FW-68.04: the operating-characteristic code that no test reached.
//!
//! Every record in `registries/oc/` declares a detection-power arm (`planted_seeds`, `power`,
//! `accept_min_planted_detections`) and prints two figures, `false_rejection` and `detection`. Until now the only
//! driver a test ran was `run_cutoff_envelope`; `run_power_envelope`, `exact_honest_acceptance_prob`,
//! `exact_power_acceptance_prob` and `ExactRatio::ge_prob` had no caller. This file:
//! 1. binds each record's printed figures to the exact binomial tails, and checks those tails against a
//!    separately written `f64` recurrence that shares no code with `binomial.rs`;
//! 2. drives the power arm through `run_power_envelope` with fixed outcome lists on both sides of its cutoff;
//! 3. checks `ExactRatio`'s two comparisons are complementary.
//!
//! Each check has a planted negative that must fail. No-claim: agreement shows the printed figures are the exact
//! tails of the stated binomials; whether a gate's trials are independent Bernoulli draws is the record's own
//! `dependence` statement, which this file does not test.

#![forbid(unsafe_code)]

use std::path::PathBuf;

use fchem_vv::gauntlet::binomial::{ExactProb, exact_pmf};
use fchem_vv::gauntlet::oc_envelope::{EnvelopeRunContext, OcEnvelopeDriver, OcError, OcSpec, SealedSeeds};

fn records() -> Vec<(String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/oc");
    let mut out: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("registries/oc exists")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).expect("read")))
        .collect();
    out.sort();
    out
}

/// `P[Binomial(n, p) <= c]` by the pmf recurrence `pmf(k+1) = pmf(k) (n-k)/(k+1) p/(1-p)`, written for this test.
fn independent_le_tail(n: u32, p: f64, c: u32) -> f64 {
    if p == 0.0 {
        return 1.0;
    }
    let mut pmf = (1.0 - p).powi(n as i32);
    let mut sum = 0.0;
    for k in 0..=c.min(n) {
        sum += pmf;
        pmf *= f64::from(n - k) / f64::from(k + 1) * p / (1.0 - p);
    }
    sum.min(1.0)
}

/// A printed figure with six decimals matches an exact value when it is that value rounded.
fn printed_matches(printed: f64, exact: f64) -> bool {
    (printed - exact).abs() <= 5e-7 + 1e-12
}

struct Figures {
    false_rejection: f64,
    detection: Option<f64>,
    power_acceptance: Option<f64>,
}

/// Recompute a record's figures exactly, check them against the independent recurrence, and return them.
fn figures(spec: &OcSpec) -> Result<Figures, String> {
    let n = spec.seeds;
    let c = spec.accept_max_honest_failures;
    let fr = 1.0 - OcEnvelopeDriver::exact_honest_acceptance_prob(n, spec.null_rate, c);
    let fr_ind = 1.0 - independent_le_tail(n, spec.null_rate.to_f64(), c);
    if (fr - fr_ind).abs() > 1e-9 {
        return Err(format!("{}: exact {fr} vs independent {fr_ind}", spec.gate));
    }
    if !printed_matches(spec.false_rejection.to_f64(), fr) {
        return Err(format!("{}: printed false_rejection {} but P[X > {c}] = {fr}", spec.gate, spec.false_rejection.to_f64()));
    }
    if fr > spec.max_false_rejection.to_f64() {
        return Err(format!("{}: false rejection {fr} exceeds its bound", spec.gate));
    }
    let detection = match (spec.alternative_rate, spec.detection) {
        (Some(alt), Some(printed)) => {
            let d = 1.0 - OcEnvelopeDriver::exact_honest_acceptance_prob(n, alt, c);
            let d_ind = 1.0 - independent_le_tail(n, alt.to_f64(), c);
            if (d - d_ind).abs() > 1e-9 || !printed_matches(printed.to_f64(), d) {
                return Err(format!("{}: printed detection {} but P[X > {c}] at the alternative = {d}", spec.gate, printed.to_f64()));
            }
            if let Some(min) = spec.min_detection
                && d < min.to_f64()
            {
                return Err(format!("{}: detection {d} under its minimum", spec.gate));
            }
            Some(d)
        }
        _ => None,
    };
    let power_acceptance = match (spec.planted_seeds, spec.power, spec.accept_min_planted_detections) {
        (Some(m), Some(power), Some(k)) => {
            let a = OcEnvelopeDriver::exact_power_acceptance_prob(m, power, k);
            let a_ind = 1.0 - independent_le_tail(m, power.to_f64(), k - 1);
            if (a - a_ind).abs() > 1e-9 {
                return Err(format!("{}: power acceptance {a} vs independent {a_ind}", spec.gate));
            }
            if 1.0 - a > spec.max_false_rejection.to_f64() {
                return Err(format!("{}: planted arm misses with probability {} > bound", spec.gate, 1.0 - a));
            }
            Some(a)
        }
        _ => None,
    };
    Ok(Figures { false_rejection: fr, detection, power_acceptance })
}

#[test]
fn fw_68_04_every_registered_oc_record_prints_its_exact_tails() {
    let all = records();
    assert_eq!(all.len(), 11, "registries/oc holds eleven records today");
    let mut power_arms = 0;
    for (name, raw) in &all {
        let spec = OcSpec::parse(raw).unwrap_or_else(|e| panic!("{name}: {e}"));
        let f = figures(&spec).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(f.false_rejection > 0.0 && f.false_rejection < 1.0);
        assert!(f.detection.is_some(), "{name}: every record declares a detection figure");
        if let Some(a) = f.power_acceptance {
            power_arms += 1;
            assert!(a > 0.99, "{name}: power acceptance {a}");
        }
    }
    assert_eq!(power_arms, 11, "every record declares a detection-power arm");
    // The figures used across ten records, recomputed here to more places than they are printed.
    let one = OcSpec::parse(&all.iter().find(|(n, _)| n == "g_clm_07.toml").unwrap().1).unwrap();
    let f = figures(&one).unwrap();
    assert!((f.false_rejection - 0.005_208_044_254).abs() < 1e-11);
    assert!((f.detection.unwrap() - 0.998_856_211_866).abs() < 1e-11);
    assert!((f.power_acceptance.unwrap() - 0.990_491_688_053).abs() < 1e-11);
}

#[test]
fn fw_68_04_a_misprinted_figure_or_a_loose_bound_is_caught() {
    let (_, raw) = records().into_iter().find(|(n, _)| n == "g_clm_07.toml").unwrap();
    // Planted negatives: each edit must make `figures` refuse the record.
    for (from, to) in [
        ("false_rejection = 0.005208", "false_rejection = 0.005218"),
        ("detection = 0.998856", "detection = 0.998866"),
        ("accept_min_planted_detections = 170", "accept_min_planted_detections = 176"),
    ] {
        assert!(raw.contains(from), "fixture line {from}");
        let edited = raw.replace(from, to);
        match OcSpec::parse(&edited) {
            Err(_) => {} // the parser's own validation caught it first
            Ok(spec) => assert!(figures(&spec).is_err(), "planted edit {to} was not caught"),
        }
    }
    // The independent recurrence itself is live: it disagrees with a wrong cutoff.
    let p = ExactProb::parse("0.01").unwrap();
    let exact = OcEnvelopeDriver::exact_honest_acceptance_prob(500, p, 11);
    assert!((exact - independent_le_tail(500, 0.01, 11)).abs() < 1e-12);
    assert!((exact - independent_le_tail(500, 0.01, 10)).abs() > 1e-4);
}

#[test]
fn fw_68_04_the_power_arm_driver_accepts_exactly_at_its_cutoff() {
    let (path, raw) = records().into_iter().find(|(n, _)| n == "g_clm_07.toml").unwrap();
    let spec = OcSpec::parse(&raw).unwrap();
    let ctx = EnvelopeRunContext {
        spec: &spec,
        revision: "0123456789abcdef0123456789abcdef01234567",
        oc_record_path: &path,
        oc_record_bytes: raw.as_bytes(),
    };
    let honest = SealedSeeds::derive(b"fw-68-04-root", "honest", spec.seeds);
    let planted = SealedSeeds::derive(b"fw-68-04-root", "planted", spec.planted_seeds.unwrap());
    let min = spec.accept_min_planted_detections.unwrap();
    let run = |honest_failures: u32, detections: u32| {
        let (mut i, mut j) = (0_u32, 0_u32);
        OcEnvelopeDriver::run_power_envelope(
            ctx,
            &honest,
            |_| {
                i += 1;
                i > honest_failures
            },
            &planted,
            |_| {
                j += 1;
                j <= detections
            },
        )
        .expect("power envelope runs")
    };
    let (ok, h, p) = run(spec.accept_max_honest_failures, min);
    assert!(ok.honest_accepted && ok.planted_detected && ok.overall_accepted);
    assert_eq!((ok.honest_failures, ok.planted_failures, ok.planted_cutoff), (spec.accept_max_honest_failures, min, min));
    assert_eq!((h.len() as u32, p.len() as u32), (spec.seeds, spec.planted_seeds.unwrap()));
    assert_eq!(p.iter().filter(|o| !o.passed).count() as u32, min);
    // One detection short, or one honest failure too many, must each fail the run.
    let (short, _, _) = run(spec.accept_max_honest_failures, min - 1);
    assert!(!short.planted_detected && !short.overall_accepted && short.honest_accepted);
    let (noisy, _, _) = run(spec.accept_max_honest_failures + 1, min);
    assert!(!noisy.honest_accepted && !noisy.overall_accepted && noisy.planted_detected);
    // Seeds are sealed before the arms run: outcomes never change them.
    let (_, h2, p2) = run(0, 0);
    assert!(h.iter().zip(&h2).all(|(a, b)| a.seed == b.seed) && p.iter().zip(&p2).all(|(a, b)| a.seed == b.seed));
    // A record without the arm's minimum is refused by name.
    let bare = OcSpec::parse(&raw.replace("accept_min_planted_detections = 170\n", "")).unwrap();
    let bare_ctx = EnvelopeRunContext { spec: &bare, ..ctx };
    let Err(err) = OcEnvelopeDriver::run_power_envelope(bare_ctx, &honest, |_| true, &planted, |_| true) else {
        panic!("a record without accept_min_planted_detections ran");
    };
    assert!(matches!(err, OcError::MissingParameter { parameter: "accept_min_planted_detections", .. }), "{err:?}");
}

#[test]
fn fw_68_04_exact_ratio_comparisons_are_complementary() {
    let probs = ["0/1", "1/7", "0.01", "0.05", "0.5", "0.9", "1/1"].map(|s| ExactProb::parse(s).unwrap());
    let mut ties = 0;
    for &p in &probs {
        for k in 0..=12 {
            let r = exact_pmf(12, ExactProb::parse("1/3").unwrap(), k);
            let (ge, le) = (r.ge_prob(p), r.le_prob(p));
            assert!(ge || le, "neither >= nor <= for pmf({k}) against {p:?}");
            if ge && le {
                ties += 1;
                assert!((r.to_f64() - p.to_f64()).abs() < 1e-15);
            } else {
                assert_eq!(ge, r.to_f64() > p.to_f64(), "pmf({k}) against {p:?}");
            }
        }
    }
    // Every pmf of Binomial(12, 1/3) is C(12,k) 2^(12-k) / 3^12, whose reduced denominator is a power of 3, so none
    // equals a listed probability: a tie would be a bug in one of the two comparisons.
    assert_eq!(ties, 0);
}

#[test]
fn oc_envelope_rejects_seed_count_mismatches_and_vacuous_power_cutoffs() {
    let (path, raw) = records()
        .into_iter()
        .find(|(n, _)| n == "g_clm_07.toml")
        .unwrap();
    let spec = OcSpec::parse(&raw).unwrap();
    let ctx = EnvelopeRunContext {
        spec: &spec,
        revision: "0123456789abcdef0123456789abcdef01234567",
        oc_record_path: &path,
        oc_record_bytes: raw.as_bytes(),
    };
    let honest_ok = SealedSeeds::derive(b"seed-check-root", "honest", spec.seeds);
    let planted_cutoff_ok = SealedSeeds::derive(b"seed-check-root", "planted-cutoff", spec.seeds);
    let planted_power_ok = SealedSeeds::derive(
        b"seed-check-root",
        "planted-power",
        spec.planted_seeds.unwrap(),
    );

    // Positive controls: matching seed counts run cleanly.
    OcEnvelopeDriver::run_cutoff_envelope(ctx, &honest_ok, |_| true, &planted_cutoff_ok, |_| false)
        .expect("matching cutoff seed counts must run");
    OcEnvelopeDriver::run_power_envelope(ctx, &honest_ok, |_| true, &planted_power_ok, |_| true)
        .expect("matching power seed counts must run");

    // 1. run_cutoff_envelope must reject wrong planted_seeds counts (empty or inflated).
    for bad_n in [0_u32, spec.seeds - 1, spec.seeds + 100] {
        let bad_planted = SealedSeeds::derive(b"seed-check-root", "bad-planted", bad_n);
        let err = OcEnvelopeDriver::run_cutoff_envelope(
            ctx,
            &honest_ok,
            |_| true,
            &bad_planted,
            |_| false,
        )
        .expect_err(&format!(
            "run_cutoff_envelope must reject planted_seeds len {bad_n}"
        ));
        assert!(
            matches!(err, OcError::BinomialBoundViolated { .. }),
            "bad_n={bad_n}: {err:?}"
        );
    }

    // 2. run_power_envelope must reject wrong honest_seeds counts, wrong planted_seeds counts,
    //    and missing spec.planted_seeds.
    for bad_h in [0_u32, 1, spec.seeds - 1, spec.seeds + 1] {
        let short_honest = SealedSeeds::derive(b"seed-check-root", "bad-honest", bad_h);
        let err = OcEnvelopeDriver::run_power_envelope(
            ctx,
            &short_honest,
            |_| true,
            &planted_power_ok,
            |_| true,
        )
        .expect_err(&format!(
            "run_power_envelope must reject honest_seeds len {bad_h}"
        ));
        assert!(
            matches!(err, OcError::BinomialBoundViolated { .. }),
            "bad_h={bad_h}: {err:?}"
        );
    }
    let p_expected = spec.planted_seeds.unwrap();
    for bad_p in [0_u32, p_expected - 1, p_expected + 100] {
        let bad_planted = SealedSeeds::derive(b"seed-check-root", "bad-power-planted", bad_p);
        let err =
            OcEnvelopeDriver::run_power_envelope(ctx, &honest_ok, |_| true, &bad_planted, |_| true)
                .expect_err(&format!(
                    "run_power_envelope must reject planted_seeds len {bad_p}"
                ));
        assert!(
            matches!(err, OcError::BinomialBoundViolated { .. }),
            "bad_p={bad_p}: {err:?}"
        );
    }
    let mut no_planted_seeds = spec.clone();
    no_planted_seeds.planted_seeds = None;
    let err = OcEnvelopeDriver::run_power_envelope(
        EnvelopeRunContext {
            spec: &no_planted_seeds,
            ..ctx
        },
        &honest_ok,
        |_| true,
        &planted_power_ok,
        |_| true,
    )
    .expect_err("run_power_envelope must refuse when spec.planted_seeds is absent");
    assert!(
        matches!(
            err,
            OcError::MissingParameter {
                parameter: "planted_seeds",
                ..
            }
        ),
        "{err:?}"
    );

    // 3. OcSpec::validate must reject vacuous accept_min_planted_detections=0, planted_seeds < 2,
    //    and accept_min_planted_detections > planted_seeds.
    let mut zero_det = spec.clone();
    zero_det.accept_min_planted_detections = Some(0);
    assert!(
        matches!(
            zero_det.validate(None),
            Err(OcError::BinomialBoundViolated { .. })
        ),
        "vacuous accept_min_planted_detections=0 must fail validate()"
    );
    for bad_ps in [0_u32, 1] {
        let mut tiny_ps = spec.clone();
        tiny_ps.planted_seeds = Some(bad_ps);
        tiny_ps.accept_min_planted_detections = Some(0);
        assert!(
            matches!(
                tiny_ps.validate(None),
                Err(OcError::MissingParameter {
                    parameter: "planted_seeds",
                    ..
                })
            ),
            "planted_seeds={bad_ps} must fail validate()"
        );
    }
    let mut over_det = spec.clone();
    over_det.accept_min_planted_detections = Some(p_expected + 1);
    assert!(
        matches!(
            over_det.validate(None),
            Err(OcError::BinomialBoundViolated { .. })
        ),
        "accept_min_planted_detections > planted_seeds must fail validate()"
    );
}

//! BD-038.02: MWD validation (CG0-12). Accepted: number and weight basis, parametric forms and a tabulated GPC trace
//! with calibration basis, exact and interval moments. Refused `FCHEM-IO-MWD-INVALID`: Đ < 1, Mn ≤ 0, Mw < Mn,
//! missing basis, and a moments-only input record (INV-ID-91). The compile-fail half (no constructor from moments
//! alone) is the doctest in `src/mwd.rs`.
//!
//! Green does NOT prove any fixture value is a real material's MWD, nor that a parametric family fits a sample: the
//! family is recorded as a named assumption, never checked against data.

mod support;

use fchem_elements::{Rational, RationalInterval};
use fchem_polymer::{
    CalibrationBasis, Code, Dispersity, FCHEM_IO_MWD_INVALID, GpcTrace, MolarMass, Moments, Mwd,
    MwdBasis, MwdForm, MwdRecord, ParametricFamily, Refusal,
};
use std::time::Instant;
use support::{Log, q};

fn parametric(basis: MwdBasis, family: ParametricFamily, moments: Moments) -> Result<Mwd, Refusal> {
    Mwd::new(basis, MwdForm::Parametric { family, moments })
}

fn exact(text: &str) -> MolarMass {
    MolarMass::exact(q(text))
}

fn between(lo: &str, hi: &str) -> RationalInterval {
    RationalInterval::new(q(lo), q(hi)).unwrap()
}

fn trace(points: &[(&str, &str)]) -> GpcTrace {
    GpcTrace::new(points.iter().map(|(m, a)| (q(m), q(a)))).unwrap()
}

#[test]
fn valid_artefacts_are_accepted_with_exact_moments() {
    let mut log = Log::new("bd038_02_mwd_accept.jsonl", "BD-038.02");
    let polystyrene = || CalibrationBasis::Conventional("polystyrene".to_owned());
    // Weight-basis trace: w = 1/4, 1/2, 1/4 at 2000, 3000, 4000 g/mol.
    // Mn = 1 / (1/8000 + 1/6000 + 1/16000) = 48000/17; Mw = 500 + 1500 + 1000 = 3000.
    let weight_trace = Mwd::new(
        MwdBasis::Weight,
        MwdForm::Tabulated {
            trace: trace(&[("2000", "1"), ("3000", "2"), ("4000", "1")]),
            calibration: polystyrene(),
        },
    )
    .unwrap();
    assert_eq!(weight_trace.mn(), RationalInterval::point(q("48000/17")));
    assert_eq!(weight_trace.mw(), RationalInterval::point(q("3000")));
    assert_eq!(
        weight_trace.dispersity(),
        RationalInterval::point(q("17/16"))
    );
    // Number-basis trace: n = 1, 1 at 1000, 3000: Mn = 2000; Mw = (1e6 + 9e6) / 4000 = 2500 (§13.4 DERIVATION).
    let number_trace = Mwd::new(
        MwdBasis::Number,
        MwdForm::Tabulated {
            trace: trace(&[("1000", "1"), ("3000", "1")]),
            calibration: CalibrationBasis::Absolute("MALS".to_owned()),
        },
    )
    .unwrap();
    assert_eq!(number_trace.mn(), RationalInterval::point(q("2000")));
    assert_eq!(number_trace.mw(), RationalInterval::point(q("2500")));
    // §13.4's three-point mixture (500, 2500, 4000 g/mol at number fractions 2/7, 2/3, 1/21) shares those moments.
    let three_point = Mwd::new(
        MwdBasis::Number,
        MwdForm::Tabulated {
            trace: trace(&[("500", "2/7"), ("2500", "2/3"), ("4000", "1/21")]),
            calibration: CalibrationBasis::Absolute("MALS".to_owned()),
        },
    )
    .unwrap();
    assert_eq!(
        (three_point.mn(), three_point.mw()),
        (number_trace.mn(), number_trace.mw())
    );
    assert_ne!(
        three_point, number_trace,
        "equal moments are not one distribution"
    );

    let flory = parametric(
        MwdBasis::Number,
        ParametricFamily::FlorySchulz,
        Moments::MnMw {
            mn: exact("2000"),
            mw: exact("3900"),
        },
    )
    .unwrap();
    assert_eq!(flory.dispersity(), RationalInterval::point(q("39/20")));
    let by_dispersity = parametric(
        MwdBasis::Weight,
        ParametricFamily::SchulzZimm,
        Moments::MnDispersity {
            mn: exact("1500"),
            dispersity: Dispersity::exact(q("11/10")),
        },
    )
    .unwrap();
    assert_eq!(by_dispersity.mw(), RationalInterval::point(q("1650")));
    // Interval moments: Mw = [1900, 2300] overlaps Mn = [1950, 2050]; Đ's enclosure is cut at 1.
    let interval = parametric(
        MwdBasis::Number,
        ParametricFamily::SchulzZimm,
        Moments::MnMw {
            mn: MolarMass::interval(between("1950", "2050")),
            mw: MolarMass::interval(between("1900", "2300")),
        },
    )
    .unwrap();
    assert_eq!(interval.dispersity().lo(), Rational::ONE);
    assert_eq!(
        interval.dispersity().hi(),
        q("2300").checked_div(q("1950")).unwrap()
    );
    // Đ = 1 exactly is valid (Mw = Mn).
    let monodisperse = parametric(
        MwdBasis::Number,
        ParametricFamily::SchulzZimm,
        Moments::MnMw {
            mn: exact("1000"),
            mw: exact("1000"),
        },
    )
    .unwrap();

    for (name, mwd) in [
        ("weight-trace", &weight_trace),
        ("number-trace", &number_trace),
        ("three-point-trace", &three_point),
        ("flory-schulz-mn-mw", &flory),
        ("schulz-zimm-mn-dispersity", &by_dispersity),
        ("interval-moments", &interval),
        ("dispersity-one", &monodisperse),
    ] {
        let started = Instant::now();
        let ok = mwd.mn().lo() > Rational::ZERO
            && mwd.mw().hi() >= mwd.mn().lo()
            && mwd.dispersity().lo() >= Rational::ONE;
        log.case(
            &format!("polymer/mwd/{name}"),
            &format!("{mwd:?}"),
            ok,
            None,
            &format!(
                "expected accepted; Mn {} Mw {} Đ {}",
                mwd.mn(),
                mwd.mw(),
                mwd.dispersity()
            ),
            started,
        );
        assert!(ok, "{name}");
    }
    log.emit();
}

#[test]
fn invalid_artefacts_refuse_mwd_invalid() {
    let mut log = Log::new("bd038_02_mwd_refuse.jsonl", "BD-038.02");
    let sz = ParametricFamily::SchulzZimm;
    let cases: Vec<(&str, Result<Mwd, Refusal>, &str)> = vec![
        (
            "dispersity-below-one",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnDispersity {
                    mn: exact("2000"),
                    dispersity: Dispersity::exact(q("9/10")),
                },
            ),
            "Đ < 1",
        ),
        (
            "mn-zero",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnMw {
                    mn: exact("0"),
                    mw: exact("1000"),
                },
            ),
            "Mn ≤ 0",
        ),
        (
            "mn-negative-interval",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnMw {
                    mn: MolarMass::interval(between("-10", "100")),
                    mw: exact("1000"),
                },
            ),
            "Mn ≤ 0",
        ),
        (
            "mw-below-mn",
            parametric(
                MwdBasis::Weight,
                sz,
                Moments::MnMw {
                    mn: exact("2000"),
                    mw: exact("1999"),
                },
            ),
            "Mw < Mn",
        ),
        (
            "missing-calibration-basis",
            Mwd::new(
                MwdBasis::Weight,
                MwdForm::Tabulated {
                    trace: trace(&[("1000", "1")]),
                    calibration: CalibrationBasis::Conventional("  ".to_owned()),
                },
            ),
            "missing basis",
        ),
        (
            "record-missing-basis",
            MwdRecord {
                family: Some(sz),
                mn: Some(exact("2000")),
                mw: Some(exact("2200")),
                ..MwdRecord::default()
            }
            .into_mwd(),
            "missing basis",
        ),
        (
            "record-moments-only",
            MwdRecord {
                basis: Some(MwdBasis::Number),
                mn: Some(exact("2000")),
                mw: Some(exact("2200")),
                ..MwdRecord::default()
            }
            .into_mwd(),
            "MWD from moments only",
        ),
        (
            "record-trace-without-calibration",
            MwdRecord {
                basis: Some(MwdBasis::Weight),
                trace: Some(vec![(q("1000"), q("1"))]),
                ..MwdRecord::default()
            }
            .into_mwd(),
            "missing basis",
        ),
        (
            "record-stated-mn-disagrees-with-trace",
            MwdRecord {
                basis: Some(MwdBasis::Number),
                trace: Some(vec![(q("1000"), q("1")), (q("3000"), q("1"))]),
                calibration: Some(CalibrationBasis::Absolute("MALS".to_owned())),
                mn: Some(exact("2100")),
                ..MwdRecord::default()
            }
            .into_mwd(),
            "does not enclose",
        ),
        (
            "trace-negative-amount",
            GpcTrace::new([(q("1000"), q("-1"))]).map(|_| unreachable!()),
            "negative amount",
        ),
    ];
    for (name, result, reason) in cases {
        let started = Instant::now();
        let observed = result.as_ref().err().map(|r| (r.code, r.reason.clone()));
        let ok = matches!(&observed, Some((Code::MwdInvalid, text)) if text.contains(reason));
        log.case(
            &format!("polymer/mwd/refuse-{name}"),
            name,
            ok,
            observed.as_ref().map(|(code, _)| code.as_str()),
            &format!("expected {FCHEM_IO_MWD_INVALID} ({reason}); observed {observed:?}"),
            started,
        );
        assert!(
            ok,
            "{name}: expected {FCHEM_IO_MWD_INVALID} ({reason}), observed {observed:?}"
        );
    }
    log.emit();
}

#[test]
fn records_build_the_same_artefact_as_the_typed_api() {
    let record = MwdRecord {
        basis: Some(MwdBasis::Number),
        family: Some(ParametricFamily::FlorySchulz),
        mn: Some(exact("2000")),
        mw: Some(exact("3900")),
        ..MwdRecord::default()
    };
    let typed = parametric(
        MwdBasis::Number,
        ParametricFamily::FlorySchulz,
        Moments::MnMw {
            mn: exact("2000"),
            mw: exact("3900"),
        },
    )
    .unwrap();
    assert_eq!(record.into_mwd().unwrap(), typed);
}

#[test]
fn a_parametric_family_is_always_a_named_assumption() {
    let flory = parametric(
        MwdBasis::Number,
        ParametricFamily::FlorySchulz,
        Moments::MnMw {
            mn: exact("2000"),
            mw: exact("3900"),
        },
    )
    .unwrap();
    assert_eq!(
        flory.named_assumption().as_deref(),
        Some("mwd-parametric-family=flory-schulz")
    );
    let measured = Mwd::new(
        MwdBasis::Weight,
        MwdForm::Tabulated {
            trace: trace(&[("1000", "1"), ("2000", "1")]),
            calibration: CalibrationBasis::Universal(
                "PS standards, stated Mark-Houwink K and a".to_owned(),
            ),
        },
    )
    .unwrap();
    assert_eq!(measured.named_assumption(), None);
}

#[test]
fn trace_overflow_refuses_with_the_exact_arithmetic_code() {
    let huge = Rational::integer(i128::MAX / 2);
    let refusal = Mwd::new(
        MwdBasis::Number,
        MwdForm::Tabulated {
            trace: GpcTrace::new([
                (huge, huge),
                (huge.checked_add(Rational::ONE).unwrap(), huge),
            ])
            .unwrap(),
            calibration: CalibrationBasis::Absolute("MALS".to_owned()),
        },
    )
    .unwrap_err();
    assert_eq!(refusal.code.as_str(), "FCHEM-NUM-OVERFLOW");
}

#[test]
fn sub_10_g_per_mol_kda_slips_refuse_while_10_g_mol_passes() {
    let sz = ParametricFamily::SchulzZimm;
    let ps = || CalibrationBasis::Conventional("polystyrene".to_owned());

    // Exact 10 g/mol boundary passes across GpcTrace, Mwd (parametric + tabulated), and MwdRecord.
    let min_trace = GpcTrace::new([(q("10"), q("1")), (q("20"), q("1"))]).unwrap();
    let min_tab = Mwd::new(
        MwdBasis::Number,
        MwdForm::Tabulated {
            trace: min_trace,
            calibration: ps(),
        },
    )
    .unwrap();
    assert_eq!(min_tab.mn(), RationalInterval::point(q("15")));
    assert!(
        parametric(
            MwdBasis::Number,
            sz,
            Moments::MnMw {
                mn: exact("10"),
                mw: exact("10"),
            },
        )
        .is_ok()
    );
    assert!(
        parametric(
            MwdBasis::Weight,
            sz,
            Moments::MnDispersity {
                mn: exact("10"),
                dispersity: Dispersity::exact(Rational::ONE),
            },
        )
        .is_ok()
    );
    assert!(
        MwdRecord {
            basis: Some(MwdBasis::Number),
            trace: Some(vec![(q("10"), q("1")), (q("20"), q("1"))]),
            calibration: Some(ps()),
            ..MwdRecord::default()
        }
        .into_mwd()
        .is_ok()
    );

    // kDa-for-g/mol slips (< 10 g/mol) refuse with FCHEM-IO-MWD-INVALID naming g/mol vs kDa.
    let refusals: Vec<(&str, Refusal)> = vec![
        (
            "trace-0.1-0.2",
            GpcTrace::new([(q("1/10"), q("1")), (q("2/10"), q("1"))]).unwrap_err(),
        ),
        (
            "trace-1.5-2.5",
            GpcTrace::new([(q("3/2"), q("1")), (q("5/2"), q("1"))]).unwrap_err(),
        ),
        (
            "trace-9.999",
            GpcTrace::new([(q("9999/1000"), q("1")), (q("20"), q("1"))]).unwrap_err(),
        ),
        (
            "parametric-mn-mw-kda",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnMw {
                    mn: exact("2"),
                    mw: exact("4"),
                },
            )
            .unwrap_err(),
        ),
        (
            "parametric-mn-dispersity-kda",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnDispersity {
                    mn: exact("3/2"),
                    dispersity: Dispersity::exact(q("2")),
                },
            )
            .unwrap_err(),
        ),
        (
            "parametric-mn-interval-below-10",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnMw {
                    mn: MolarMass::interval(between("2", "20")),
                    mw: exact("25"),
                },
            )
            .unwrap_err(),
        ),
        (
            "parametric-mw-interval-below-10",
            parametric(
                MwdBasis::Number,
                sz,
                Moments::MnMw {
                    mn: MolarMass::interval(between("10", "12")),
                    mw: MolarMass::interval(between("5", "15")),
                },
            )
            .unwrap_err(),
        ),
        (
            "record-tabulated-kda",
            MwdRecord {
                basis: Some(MwdBasis::Number),
                trace: Some(vec![(q("3/2"), q("1")), (q("5/2"), q("1"))]),
                calibration: Some(ps()),
                ..MwdRecord::default()
            }
            .into_mwd()
            .unwrap_err(),
        ),
        (
            "record-parametric-kda",
            MwdRecord {
                basis: Some(MwdBasis::Weight),
                family: Some(ParametricFamily::FlorySchulz),
                mn: Some(exact("2")),
                mw: Some(exact("4")),
                ..MwdRecord::default()
            }
            .into_mwd()
            .unwrap_err(),
        ),
    ];
    for (name, refusal) in refusals {
        assert_eq!(refusal.code, Code::MwdInvalid, "{name}: {refusal:?}");
        assert!(
            refusal.reason.contains("10 g/mol") && refusal.reason.contains("kDa"),
            "{name}: reason missing g/mol vs kDa guidance: {}",
            refusal.reason
        );
        assert!(
            refusal
                .next_actions
                .first()
                .is_some_and(|a| a.contains("g/mol") && a.contains("2000 g/mol")),
            "{name}: repair missing g/mol conversion guidance: {:?}",
            refusal.next_actions
        );
    }
}

#[test]
fn mn_dispersity_preserves_stated_dispersity_and_tabulated_record_checks_stated_dispersity() {
    // Regression: MnDispersity with an interval Mn must preserve the stated dispersity enclosure
    // instead of blowing it up through mw / mn interval dependency.
    let exact_d = parametric(
        MwdBasis::Number,
        ParametricFamily::FlorySchulz,
        Moments::MnDispersity {
            mn: MolarMass::interval(between("1000", "2000")),
            dispersity: Dispersity::exact(q("2")),
        },
    )
    .expect("valid interval Mn + exact dispersity");
    assert_eq!(exact_d.mw(), between("2000", "4000"));
    assert_eq!(exact_d.dispersity(), RationalInterval::point(q("2")));

    let interval_d = parametric(
        MwdBasis::Weight,
        ParametricFamily::SchulzZimm,
        Moments::MnDispersity {
            mn: MolarMass::interval(between("1950", "2050")),
            dispersity: Dispersity::interval(between("3/2", "8/5")),
        },
    )
    .expect("valid interval Mn + interval dispersity");
    assert_eq!(interval_d.dispersity(), between("3/2", "8/5"));

    let clipped_d = parametric(
        MwdBasis::Number,
        ParametricFamily::SchulzZimm,
        Moments::MnDispersity {
            mn: MolarMass::interval(between("1000", "2000")),
            dispersity: Dispersity::interval(between("4/5", "3/2")),
        },
    )
    .expect("dispersity interval crossing 1 clamps cleanly at 1");
    assert_eq!(clipped_d.dispersity(), between("1", "3/2"));

    // Regression: MwdRecord with a tabulated trace (exact Đ = 2500 / 2000 = 5/4) must refuse
    // contradictory or below-1 stated dispersity instead of ignoring self.dispersity.
    let trace_points = vec![(q("1000"), q("1")), (q("3000"), q("1"))];
    let cal = CalibrationBasis::Absolute("MALS".to_owned());

    let err_pd21 = MwdRecord {
        basis: Some(MwdBasis::Number),
        trace: Some(trace_points.clone()),
        calibration: Some(cal.clone()),
        dispersity: Some(Dispersity::exact(q("1/2"))),
        ..MwdRecord::default()
    }
    .into_mwd()
    .expect_err("tabulated record with stated Đ < 1 must refuse");
    assert_eq!(err_pd21.code, Code::MwdInvalid);

    let err_mismatch = MwdRecord {
        basis: Some(MwdBasis::Number),
        trace: Some(trace_points.clone()),
        calibration: Some(cal.clone()),
        dispersity: Some(Dispersity::exact(q("2"))),
        ..MwdRecord::default()
    }
    .into_mwd()
    .expect_err("tabulated record with stated Đ contradicting trace must refuse");
    assert_eq!(err_mismatch.code, Code::MwdInvalid);
    assert!(
        err_mismatch.reason.contains("does not enclose"),
        "unexpected reason: {}",
        err_mismatch.reason
    );

    let ok_enclosing = MwdRecord {
        basis: Some(MwdBasis::Number),
        trace: Some(trace_points),
        calibration: Some(cal),
        dispersity: Some(Dispersity::interval(between("1", "3/2"))),
        ..MwdRecord::default()
    }
    .into_mwd()
    .expect("enclosing stated dispersity on tabulated record passes");
    assert_eq!(ok_enclosing.dispersity(), RationalInterval::point(q("5/4")));
}

/// fc-bd-001-m2dtu: a Đ stated next to a GPC trace was dropped unchecked, and a stated Đ with an interval Mn was
/// widened by dividing Mw = Mn·Đ by Mn again (exact Đ 2 became [1, 4] for Mn [1000, 2000]).
#[test]
fn a_stated_dispersity_is_checked_against_a_trace_and_kept_as_stated() {
    // Number-basis trace n = 1, 1 at 1000, 3000 g/mol: Mn = 2000, Mw = 2500, Đ = 5/4.
    let record = |dispersity: Dispersity| MwdRecord {
        basis: Some(MwdBasis::Number),
        trace: Some(vec![(q("1000"), q("1")), (q("3000"), q("1"))]),
        calibration: Some(CalibrationBasis::Absolute("MALS".to_owned())),
        dispersity: Some(dispersity),
        ..MwdRecord::default()
    };
    let refused = [
        (
            "contradicts-the-trace",
            Dispersity::exact(q("2")),
            "stated Đ 2 does not enclose the trace's Đ 5/4",
        ),
        (
            "interval-misses-the-trace",
            Dispersity::interval(between("13/10", "2")),
            "does not enclose the trace's Đ 5/4",
        ),
        (
            "below-one",
            Dispersity::exact(q("1/2")),
            "below 1 (Đ < 1, PD-21)",
        ),
        (
            "interval-below-one",
            Dispersity::interval(between("1/2", "9/10")),
            "below 1 (Đ < 1, PD-21)",
        ),
    ];
    for (name, stated, reason) in refused {
        let refusal = record(stated).into_mwd().unwrap_err();
        assert_eq!(refusal.code, Code::MwdInvalid, "{name}: {refusal:?}");
        assert!(
            refusal.reason.contains(reason),
            "{name}: expected {reason:?}, observed {:?}",
            refusal.reason
        );
    }
    // Positive controls: a stated Đ that encloses the trace's 5/4 is accepted, and Đ is the trace's.
    for stated in [
        Dispersity::exact(q("5/4")),
        Dispersity::interval(between("6/5", "13/10")),
    ] {
        let mwd = record(stated).into_mwd().unwrap();
        assert_eq!(mwd.dispersity(), RationalInterval::point(q("5/4")));
    }

    let schulz_zimm = |mn: MolarMass, dispersity: Dispersity| {
        parametric(
            MwdBasis::Number,
            ParametricFamily::SchulzZimm,
            Moments::MnDispersity { mn, dispersity },
        )
        .unwrap()
    };
    let wide_mn = MolarMass::interval(between("1000", "2000"));
    // Đ is the stated one and Mw = Mn·Đ.
    let exact_d = schulz_zimm(wide_mn, Dispersity::exact(q("2")));
    assert_eq!(exact_d.dispersity(), RationalInterval::point(q("2")));
    assert_eq!(exact_d.mw(), between("2000", "4000"));
    let interval_d = schulz_zimm(wide_mn, Dispersity::interval(between("3/2", "9/5")));
    assert_eq!(interval_d.dispersity(), between("3/2", "9/5"));
    assert_eq!(interval_d.mw(), between("1500", "3600"));
    // A stated enclosure reaching below 1 is still cut at 1 (PD-21).
    let cut = schulz_zimm(wide_mn, Dispersity::interval(between("9/10", "6/5")));
    assert_eq!(cut.dispersity(), between("1", "6/5"));
    assert_eq!(cut.mw(), between("1000", "2400"));
    // With an exact Mn nothing changes.
    let exact_mn = schulz_zimm(exact("1500"), Dispersity::interval(between("3/2", "9/5")));
    assert_eq!(exact_mn.dispersity(), between("3/2", "9/5"));
    assert_eq!(exact_mn.mw(), between("2250", "2700"));
}

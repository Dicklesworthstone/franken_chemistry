use fchem_durability::{
    MAX_TACK_SAMPLES, ProbeTackMethod, ProbeTackTrace, Rational, RefusalCode, TackCalibration,
    TackTraceOrigin, WithdrawalSample,
};
use fchem_elements::RationalInterval;

fn q(value: &str) -> Rational {
    value.parse().unwrap()
}

fn exactly(value: &str) -> RationalInterval {
    RationalInterval::point(q(value))
}

fn trace(points: &[(&str, &str)]) -> ProbeTackTrace {
    ProbeTackTrace {
        method: ProbeTackMethod {
            probe_material: "steel".into(),
            probe_geometry: "flat punch, 10 mm square".into(),
            probe_surface_finish: "polished".into(),
            contact_time_s: q("2"),
            contact_pressure_pa: q("10000"),
            debond_rate_m_s: q("1/1000"),
            temperature_k: q("298"),
            relative_humidity: q("1/2"),
            film_thickness_m: q("1/10000"),
            substrate: "glass".into(),
            contamination: "clean".into(),
        },
        origin: TackTraceOrigin::SyntheticControl,
        specimen: "control coupon".into(),
        checkpoint: "after dry conditioning".into(),
        trace_source: "analytic control".into(),
        baseline_source: "zero in generator".into(),
        original_area_m2: q("1/10000"),
        area_source: "declared square punch footprint".into(),
        failure_mode: "unknown".into(),
        residue: "unknown".into(),
        samples: points
            .iter()
            .map(|(x, y)| WithdrawalSample {
                separation_m: q(x),
                tensile_force_n: q(y),
            })
            .collect(),
    }
}

#[test]
fn integrates_only_tension_between_interpolated_crossings() {
    // Linear crossings at 1 mm and 4 mm. Triangle: 2 N × 0.003 m / 2.
    let input = trace(&[("0", "-2"), ("0.002", "2"), ("0.005", "-1")]);
    let out = input.reduce().unwrap();
    assert_eq!(out.max_stress_pa, q("20000"));
    assert_eq!(out.work_j_m2, exactly("30"));
    assert_eq!(out.trace.origin, TackTraceOrigin::SyntheticControl);
    assert_eq!(out.trace.method.contamination, "clean");
}

#[test]
fn refinement_translation_and_multiple_lobes_preserve_area() {
    let a = trace(&[("0", "0"), ("1", "3"), ("2", "0"), ("3", "2"), ("4", "0")]);
    let b = trace(&[
        ("10", "0"),
        ("10.5", "1.5"),
        ("11", "3"),
        ("12", "0"),
        ("13", "2"),
        ("14", "0"),
    ]);
    assert_eq!(a.reduce().unwrap().work_j_m2, exactly("50000"));
    assert_eq!(a.reduce().unwrap().work_j_m2, b.reduce().unwrap().work_j_m2);
    let mut doubled = a.clone();
    doubled.original_area_m2 = doubled.original_area_m2.checked_mul(q("2")).unwrap();
    let out = doubled.reduce().unwrap();
    assert_eq!(out.work_j_m2, exactly("25000"));
    assert_eq!(out.max_stress_pa, q("15000"));
}

#[test]
fn compression_has_zero_sampled_tack_and_truncation_refuses() {
    let baseline = trace(&[("0", "-100"), ("1", "-1"), ("2", "0")]);
    let out = baseline.reduce().unwrap();
    assert_eq!(
        (out.max_stress_pa, out.work_j_m2),
        (Rational::ZERO, exactly("0"))
    );
    for points in [
        [("0", "1"), ("1", "0")],
        [("0", "0"), ("1", "1")],
        [("0", "0"), ("0", "0")],
        [("1", "0"), ("0", "0")],
    ] {
        assert_eq!(
            trace(&points).reduce().unwrap_err().code,
            RefusalCode::ExtractUndefined
        );
    }
}

#[test]
fn invalid_method_area_and_missing_context_refuse() {
    let mut input = trace(&[("0", "0"), ("1", "0")]);
    input.method.relative_humidity = q("101/100");
    assert_eq!(input.reduce().unwrap_err().code, RefusalCode::MissingAxis);
    input.method.relative_humidity = Rational::ONE;
    input.original_area_m2 = Rational::ZERO;
    assert_eq!(
        input.reduce().unwrap_err().code,
        RefusalCode::ExtractUndefined
    );
    input.original_area_m2 = Rational::ONE;
    input.checkpoint.clear();
    assert_eq!(input.reduce().unwrap_err().code, RefusalCode::MissingAxis);
}

#[test]
fn shared_calibration_moves_both_zero_crossings_before_gain_and_area_scaling() {
    let interval = |a, b| RationalInterval::new(q(a), q(b)).unwrap();
    let input = trace(&[("0", "-2"), ("0.002", "2"), ("0.005", "-1")]);
    let mut cal = TackCalibration {
        baseline_offset_n: interval("-0.5", "0.5"),
        force_gain: interval("0.9", "1.1"),
        separation_gain: interval("0.8", "1.2"),
        original_area_m2: interval("0.00009", "0.00011"),
        source: "synthetic calibration box".into(),
    };
    // Slopes are +2 and -1 N/mm: raw tensile work = 0.75 * peak² N mm.
    let result = input.reduce_with_calibration(&cal).unwrap();
    assert_eq!(result.max_stress_pa, interval("135000/11", "275000/9"));
    assert_eq!(result.work_j_m2, interval("243/22", "275/4"));
    let nominal = result.nominal.work_j_m2;
    assert!(result.work_j_m2.contains(nominal.lo()) && result.work_j_m2.contains(nominal.hi()));
    cal.baseline_offset_n = interval("-2", "0");
    assert_eq!(
        input.reduce_with_calibration(&cal).unwrap_err().code,
        RefusalCode::ExtractUndefined
    );
    cal.baseline_offset_n = interval("0", "0");
    cal.force_gain = interval("0", "1");
    assert!(input.reduce_with_calibration(&cal).is_err());
}

mod inspected_panel {
    use super::*;
    use fchem_durability::TackCalibration;
    use fchem_durability::crossing::FailureEvent;
    use fchem_durability::tack_panel::{
        Checkpoint, SpecimenVisits, TackEndpoint, TackPanel, TackVisit,
    };
    use fchem_elements::RationalInterval;

    fn withdrawal(specimen: &str, checkpoint: &str, peak: &str) -> ProbeTackTrace {
        let mut t = trace(&[("0", "0"), ("0.001", peak), ("0.002", "0")]);
        t.specimen = specimen.into();
        t.checkpoint = checkpoint.into();
        t.trace_source = format!("{specimen}/{checkpoint}");
        t
    }

    fn calibration() -> TackCalibration {
        TackCalibration {
            baseline_offset_n: RationalInterval::point(q("0")),
            force_gain: RationalInterval::new(q("1"), q("2")).unwrap(),
            separation_gain: RationalInterval::point(q("1")),
            original_area_m2: RationalInterval::point(q("1/10000")),
            source: "shared synthetic load cell support".into(),
        }
    }

    fn visit<'a>(
        site: &'a str,
        trace: &'a ProbeTackTrace,
        cal: &'a TackCalibration,
    ) -> TackVisit<'a> {
        TackVisit::Withdrawal {
            site,
            trace,
            calibration: cal,
        }
    }

    fn panel<'a>(specimens: Vec<SpecimenVisits<'a>>) -> TackPanel<'a> {
        TackPanel {
            exposure_protocol: "wet then dry, same measurement method",
            site_sampling_premise: "distinct matched untouched sites representative at each checkpoint",
            threshold_source: "authored test limit",
            origin: TackTraceOrigin::SyntheticControl,
            threshold: q("20"),
            endpoint: TackEndpoint::WorkPerArea,
            checkpoints: vec![
                Checkpoint {
                    label: "wet",
                    time_s: q("10"),
                },
                Checkpoint {
                    label: "dry",
                    time_s: q("20"),
                },
            ],
            specimens,
        }
    }

    #[test]
    fn calibrated_crossing_uses_inspection_history_and_every_rostered_specimen() {
        let a = withdrawal("A", "wet", "3"); // 30–60 J/m², definitely over 20
        let b = withdrawal("A", "dry", "1"); // 10–20; equality is allowed
        let c = withdrawal("B", "wet", "2"); // 20–40, unresolved
        let cal = calibration();
        let mut p = panel(vec![
            SpecimenVisits {
                specimen: "A",
                visits: vec![visit("left", &a, &cal), visit("right", &b, &cal)],
            },
            SpecimenVisits {
                specimen: "B",
                visits: vec![
                    visit("left", &c, &cal),
                    TackVisit::Missing {
                        reason: "withdrawal unavailable",
                    },
                ],
            },
        ]);
        let first = p.evaluate(FailureEvent::First, q("20")).unwrap();
        assert_eq!((first.certain_count, first.possible_count), (1, 2));
        assert_eq!(
            first.fraction,
            RationalInterval::new(q("1/2"), q("1")).unwrap()
        );
        for event in [
            FailureEvent::Terminal,
            FailureEvent::Persistent { dwell_s: q("10") },
        ] {
            let result = p.evaluate(event, q("20")).unwrap();
            assert_eq!((result.certain_count, result.possible_count), (0, 1));
            assert!(!result.specimens[0].possible);
        }
        assert!(p.evaluate(FailureEvent::First, q("15")).is_err());
        p.endpoint = TackEndpoint::PeakStressPa;
        p.threshold = q("20000");
        let terminal = p.evaluate(FailureEvent::Terminal, q("10")).unwrap();
        assert_eq!((terminal.certain_count, terminal.possible_count), (1, 2));
    }

    #[test]
    fn refuses_reused_or_unmatched_acquisitions_and_undeclared_missing_visits() {
        let a = withdrawal("A", "wet", "2");
        let b = withdrawal("A", "dry", "2");
        let cal = calibration();
        let check = |other: &ProbeTackTrace, site: &str| {
            let p = panel(vec![SpecimenVisits {
                specimen: "A",
                visits: vec![visit("left", &a, &cal), visit(site, other, &cal)],
            }]);
            p.evaluate(FailureEvent::First, q("20")).is_err()
        };
        assert!(check(&b, "left"));
        let mut other = b.clone();
        other.trace_source = a.trace_source.clone();
        assert!(check(&other, "right"));
        other = b.clone();
        other.method.relative_humidity = q("3/4");
        assert!(check(&other, "right"));
        other = b.clone();
        other.origin = TackTraceOrigin::DeclaredMeasurement;
        assert!(check(&other, "right"));
        other = b.clone();
        other.specimen = "replacement coupon".into();
        assert!(check(&other, "right"));
        let incomplete = panel(vec![SpecimenVisits {
            specimen: "A",
            visits: vec![visit("left", &a, &cal)],
        }]);
        assert!(incomplete.evaluate(FailureEvent::First, q("20")).is_err());
    }
}

/// Every zero crossing adds a denominator of its own, so the exact work of a noisy tail soon needs more digits than one
/// fraction holds. The answer then has bounds, and they hold the exact value.
#[test]
fn a_noisy_tail_gives_tight_bounds_and_no_refusal() {
    let forces = [
        "-0.05", "2", "-0.0041", "0.006", "-0.0043", "0.0064", "-0.0045", "0.0068", "-0.0059",
        "0.0072", "-0.0065", "0.0074", "-0.0075", "0.0076", "-0.0081", "0.0082", "-0.0041",
    ];
    let separations: Vec<String> = (0..forces.len()).map(|i| format!("{i}/100000")).collect();
    let points: Vec<(&str, &str)> = separations.iter().map(String::as_str).zip(forces).collect();
    let noisy = trace(&points);
    let out = noisy.reduce().unwrap();
    assert_eq!(out.max_stress_pa, q("20000"));
    // The exact work has a denominator of 43 digits. With Python's fractions it is 0.200097905702 J/m².
    let work = out.work_j_m2;
    assert!(work.lo() < work.hi());
    assert!(work.lo() > q("0.200097905") && work.hi() < q("0.200097906"));

    // The same trace with a calibration that changes nothing, and with a force scale up to 10 % off.
    let calibration = |force_gain| TackCalibration {
        source: "synthetic bounds".into(),
        baseline_offset_n: exactly("0"),
        force_gain,
        separation_gain: exactly("1"),
        original_area_m2: exactly("1/10000"),
    };
    // The reduction refers to its calibration, so that has a name of its own.
    let unchanged = calibration(exactly("1"));
    let same = noisy.reduce_with_calibration(&unchanged).unwrap();
    assert_eq!(same.work_j_m2, work);
    let scaled = calibration(RationalInterval::new(q("0.9"), q("1.1")).unwrap());
    let wide = noisy.reduce_with_calibration(&scaled).unwrap();
    let times = |value: Rational, by: &str| value.checked_mul(q(by)).unwrap();
    assert_eq!(wide.work_j_m2.lo(), times(work.lo(), "0.9"));
    assert_eq!(wide.work_j_m2.hi(), times(work.hi(), "1.1"));
}

/// Values with twelve decimals make one single piece of work longer than half a fraction.
#[test]
fn many_decimals_give_bounds_and_no_refusal() {
    for (first, second, low, high) in [
        (
            "0.0000123",
            "0.0000234",
            "0.143766041977058",
            "0.143766041977059",
        ),
        (
            "0.000012345679",
            "0.000023456781",
            "0.144115863450502",
            "0.144115863450503",
        ),
    ] {
        let points = [
            ("0", "0"),
            (first, "1.234567890123"),
            (second, "-0.012345678901"),
        ];
        let work = trace(&points).reduce().unwrap().work_j_m2;
        // With Python's fractions the exact values lie between `low` and `high`. The bounds hold them, and two roundings
        // of 2^-53 N m at each end over 1e-4 m² widen them by less than 1e-11 J/m².
        assert!(work.lo() < q(low) && work.hi() > q(high), "{work:?}");
        let width = work.hi().checked_sub(work.lo()).unwrap();
        assert!(width < q("0.00000000001"), "{work:?}");
    }
}

/// As many samples as a trace may have, with a zero crossing at every step.
#[test]
fn the_longest_noisy_trace_stays_tight() {
    let mut seed = 0x0051_8204_u64;
    let mut noise = || {
        // A 64-bit LCG with Knuth's constants. The high bits are the good ones.
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i128::from(1 + (seed >> 33) % 9_999)
    };
    let mut long = trace(&[("0", "0"), ("1", "0")]);
    let part = |up, down| Rational::new(up, down).unwrap();
    long.samples = (0..MAX_TACK_SAMPLES as i128)
        .map(|i| WithdrawalSample {
            separation_m: part(i, 1_000_000),
            tensile_force_n: part(if i % 2 == 0 { -noise() } else { noise() }, 1_000_000),
        })
        .collect();
    long.samples.last_mut().unwrap().tensile_force_n = Rational::ZERO;
    let float = |value: Rational| value.numerator() as f64 / value.denominator() as f64;
    let expected: f64 = long
        .samples
        .windows(2)
        .map(|pair| {
            let (a, b) = (
                float(pair[0].tensile_force_n),
                float(pair[1].tensile_force_n),
            );
            let (top, bottom) = (a.max(b), a.min(b));
            if top <= 0.0 {
                0.0
            } else {
                top * top / (2.0 * (top - bottom)) * 1e-6
            }
        })
        .sum::<f64>()
        / 1e-4;
    let work = long.reduce().unwrap().work_j_m2;
    let (lo, hi) = (float(work.lo()), float(work.hi()));
    assert!(hi - lo < 1e-6, "{lo} to {hi}");
    assert!((lo - expected).abs() < 1e-6 * expected && (hi - expected).abs() < 1e-6 * expected);
}

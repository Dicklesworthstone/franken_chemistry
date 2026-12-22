use fchem_durability::{
    ProbeTackMethod, ProbeTackTrace, Rational, RefusalCode, TackTraceOrigin, WithdrawalSample,
};

fn q(value: &str) -> Rational {
    value.parse().unwrap()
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
    assert_eq!(out.work_j_m2, q("30"));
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
    assert_eq!(a.reduce().unwrap().work_j_m2, q("50000"));
    assert_eq!(a.reduce().unwrap().work_j_m2, b.reduce().unwrap().work_j_m2);
    let mut doubled = a.clone();
    doubled.original_area_m2 = doubled.original_area_m2.checked_mul(q("2")).unwrap();
    let out = doubled.reduce().unwrap();
    assert_eq!(out.work_j_m2, q("25000"));
    assert_eq!(out.max_stress_pa, q("15000"));
}

#[test]
fn compression_has_zero_sampled_tack_and_truncation_refuses() {
    let baseline = trace(&[("0", "-100"), ("1", "-1"), ("2", "0")]);
    let out = baseline.reduce().unwrap();
    assert_eq!(
        (out.max_stress_pa, out.work_j_m2),
        (Rational::ZERO, Rational::ZERO)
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
    use fchem_durability::TackCalibration;
    use fchem_elements::RationalInterval;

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
    assert!(result.work_j_m2.contains(result.nominal.work_j_m2));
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

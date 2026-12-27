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
fn single_unrepresentable_triangle_rounds_on_the_work_grid_in_either_direction() {
    // One width is 10^-12 m. Its nonzero tensile piece has reduced
    // denominator 400000000000020000000000000000000000000 (> i128::MAX).
    // Each width contributes w * h^2 / (2 * (h + 1)), h = 1 + 10^-13.
    // The floors in units of 2^-53 N m are 2251799813685 and 2251.
    let raw_lo = Rational::new(2251799815936, 1 << 53).unwrap();
    let raw_hi = Rational::new(2251799815938, 1 << 53).unwrap();
    let scale = Rational::integer(10000);
    let expected = RationalInterval::new(
        raw_lo.checked_mul(scale).unwrap(),
        raw_hi.checked_mul(scale).unwrap(),
    )
    .unwrap();
    let calibration = TackCalibration {
        source: "synthetic scale control".into(),
        baseline_offset_n: exactly("0"),
        force_gain: RationalInterval::new(q("1"), q("2")).unwrap(),
        separation_gain: exactly("1"),
        original_area_m2: exactly("1/10000"),
    };
    for peak_at in ["0.001", "0.000000000001"] {
        let input = trace(&[
            ("0", "-1"),
            (peak_at, "1.0000000000001"),
            ("0.001000000001", "-1"),
        ]);
        let result = input.reduce_with_calibration(&calibration).unwrap();
        assert!(result.work_rounded);
        assert_eq!(result.nominal.work_j_m2, expected);
        assert_eq!(result.work_j_m2.lo(), expected.lo());
        assert_eq!(
            result.work_j_m2.hi(),
            expected.hi().checked_mul(Rational::integer(2)).unwrap()
        );
        assert_eq!(result.nominal.max_stress_pa, q("10000000000001/1000000000"));
        assert_eq!(result.max_stress_pa.hi(), q("10000000000001/500000000"));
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

/// fc-bd-001-1wdbh. The areas are triangles with crossings at thirds and halves of a step.
#[test]
fn work_after_the_first_return_is_told_apart_and_not_left_out() {
    let points = [
        ("0", "-1"),
        ("1", "2"),
        ("2", "-1"),
        ("3", "1"),
        ("4", "-1"),
    ];
    let input = trace(&points);
    let tail = input.free_tail(None).unwrap().unwrap();
    assert_eq!(tail.back_at_sample, 3);
    assert_eq!(tail.work_j_m2, exactly("5000"));
    assert_eq!(tail.highest_j_m2, q("5000"));
    // As much lies below zero as above, so nothing is left and the trace can be cut right there.
    assert_eq!((tail.pull_j_m2, tail.pull_ends_at_sample), (q("0"), 3));
    assert_eq!(input.reduce().unwrap().work_j_m2, exactly("55000/3"));
    // Cut there, the rest of the work is what is left.
    let cut = trace(&points[..3]);
    assert_eq!(cut.free_tail(None).unwrap(), None);
    assert_eq!(cut.reduce().unwrap().work_j_m2, exactly("40000/3"));
    // A free probe that never shows tension again adds nothing, and compression is no return after a pull.
    let quiet = trace(&[("0", "-1"), ("1", "2"), ("2", "0"), ("3", "-1"), ("4", "0")]);
    assert_eq!(quiet.free_tail(None).unwrap(), None);
    // A lobe ahead of the peak belongs to the pull, and one behind it does not cancel.
    let ahead = trace(&[("0", "0"), ("1", "1"), ("2", "0"), ("3", "2"), ("4", "0")]);
    assert_eq!(ahead.free_tail(None).unwrap(), None);
    let behind = trace(&[("0", "0"), ("1", "2"), ("2", "0"), ("3", "1"), ("4", "0")]);
    let tail = behind.free_tail(None).unwrap().unwrap();
    assert_eq!(tail.work_j_m2, exactly("10000"));
    assert_eq!((tail.pull_j_m2, tail.pull_ends_at_sample), (q("10000"), 5));
    // Afterwards the zero drifts down by as much as the film had pulled. That does not hide the pull.
    let drift = trace(&[
        ("0", "0"),
        ("1", "2"),
        ("2", "0"),
        ("3", "1"),
        ("4", "0"),
        ("6", "-1"),
    ]);
    let tail = drift.free_tail(None).unwrap().unwrap();
    assert_eq!((tail.pull_j_m2, tail.pull_ends_at_sample), (q("10000"), 5));
    // A trace that ends above zero is not complete, even if the force was back twice before.
    assert_eq!(trace(&points[..4]).free_tail(None).unwrap(), None);
    let mut open = points.to_vec();
    open.push(("5", "1"));
    assert_eq!(trace(&open).free_tail(None).unwrap(), None);
}

#[test]
fn with_a_calibration_the_tail_begins_at_the_lowest_baseline() {
    let bounds = TackCalibration {
        baseline_offset_n: RationalInterval::new(q("-1"), q("0")).unwrap(),
        force_gain: RationalInterval::new(q("1"), q("2")).unwrap(),
        separation_gain: exactly("1"),
        original_area_m2: exactly("1/10000"),
        source: "analytic control".into(),
    };
    let points = [
        ("0", "-1"),
        ("1", "2"),
        ("2", "-1/2"),
        ("3", "-1"),
        ("4", "1"),
        ("5", "-1"),
        ("6", "-1/2"),
    ];
    // Sample 3 is below zero, but not below -1 N. The trace can only end at samples 4 and 6.
    let refusal = trace(&points).reduce_with_calibration(&bounds).unwrap_err();
    assert_eq!(refusal.code, RefusalCode::ExtractUndefined);
    let says = "at sample 4 for the first time and at sample 6 for the last time";
    assert!(refusal.reason.contains(says), "{}", refusal.reason);
    let input = trace(&points[..6]);
    let mut incomplete = input.clone();
    incomplete.samples[0].tensile_force_n = q("0");
    assert!(incomplete.reduce().is_ok());
    assert!(incomplete.reduce_with_calibration(&bounds).is_err());
    assert_eq!(incomplete.free_tail(Some(&bounds)).unwrap(), None);
    let tail = input.free_tail(Some(&bounds)).unwrap().unwrap();
    assert_eq!(tail.back_at_sample, 4);
    // Two triangles of 1 N by half a metre. Raised by 1 N they are one of 2 N by 2 m, and the gain doubles it.
    assert_eq!(tail.work_j_m2, exactly("5000"));
    assert_eq!(tail.highest_j_m2, q("40000"));
    assert_eq!((tail.pull_j_m2, tail.pull_ends_at_sample), (q("0"), 4));
    let cut = trace(&points[..4]);
    assert!(cut.reduce_with_calibration(&bounds).is_ok());
    assert_eq!(cut.free_tail(Some(&bounds)).unwrap(), None);
    // If no force is at or below zero, narrower bounds do not help.
    for high in [
        &[("0", "1"), ("1", "3"), ("2", "1")][..],
        &[("0", "-1"), ("1", "3"), ("2", "1")],
    ] {
        let refusal = trace(high).reduce_with_calibration(&bounds).unwrap_err();
        let advice = &refusal.next_actions[0];
        assert!(
            advice.contains("subtract the force of the free probe"),
            "{advice}"
        );
        assert!(!advice.contains("narrow"), "{advice}");
    }
    // The start has to be below it too.
    let refusal = trace(&[("0", "0"), ("1", "2"), ("2", "-1")])
        .reduce_with_calibration(&bounds)
        .unwrap_err();
    assert!(
        refusal.reason.contains("omits a tensile onset"),
        "{}",
        refusal.reason
    );
    assert!(
        refusal.next_actions[0].contains("narrow `baseline_offset_n`"),
        "{:?}",
        refusal.next_actions
    );
}

#[test]
fn each_open_end_says_where_the_trace_can_be_cut() {
    for (points, says, advises) in [
        (
            // Back at samples 3 and 5, and above zero at the end.
            &[
                ("0", "0"),
                ("1", "2"),
                ("2", "0"),
                ("3", "1"),
                ("4", "0"),
                ("5", "1"),
            ][..],
            "the last of 6 samples is above the baseline. The force had come back to it at sample 3 for the first time and at sample 5 for the last time",
            "take out the samples behind sample 5. The answer then says how much of the work was added behind sample 3",
        ),
        (
            &[("0", "0"), ("1", "2"), ("2", "0"), ("3", "1")],
            "had come back to it at sample 3",
            "take out the samples behind sample 3. If the film still pulled",
        ),
        (
            &[("0", "0"), ("1", "2"), ("2", "1")],
            "No sample behind the peak is at or below it",
            "Record until the probe hangs free",
        ),
        (
            // The first such sample is named, so nothing of the pull is taken out that need not be.
            &[
                ("0", "1"),
                ("1", "0"),
                ("2", "1"),
                ("3", "0"),
                ("4", "2"),
                ("5", "0"),
            ],
            "omits a tensile onset: the first sample is above the baseline, and sample 2 ahead of the peak is not",
            "had not begun before sample 2",
        ),
        (
            &[("0", "1"), ("1", "2"), ("2", "1")],
            "no sample ahead of the peak is at or below it",
            "subtract the force of the free probe from every sample",
        ),
        (
            &[("0", "1"), ("1", "2"), ("2", "0")],
            "no sample ahead of the peak is at or below it",
            "still pressed on, with a force below zero.",
        ),
    ] {
        let refusal = trace(points).reduce().unwrap_err();
        assert_eq!(refusal.code, RefusalCode::ExtractUndefined);
        assert!(refusal.reason.contains(says), "{}", refusal.reason);
        assert!(
            refusal.next_actions[0].contains(advises),
            "{:?}",
            refusal.next_actions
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
    fn calibrated_work_scales_outwards_only_when_the_exact_endpoint_does_not_fit() {
        let mut t = withdrawal("A", "wet", "1");
        t.samples = trace(&[("0", "-50"), ("0.02", "50.000001"), ("0.04", "-100")]).samples;
        let gains = RationalInterval::new(q("0.99999997"), q("1.00000003")).unwrap();
        let cal = TackCalibration {
            force_gain: gains,
            separation_gain: gains,
            ..calibration()
        };
        let result = t.reduce_with_calibration(&cal).unwrap();
        // Sum of the two tensile triangles times 10⁴. The nominal result fits exactly.
        assert_eq!(
            result.nominal.work_j_m2,
            exactly("312500015000000225000001/75000001250000005000")
        );
        // Fraction oracle: the two gain products exceed i128. Round the raw work
        // down/up in N m, then multiply by the two corresponding gains and 10⁴.
        assert!(result.work_rounded);
        assert_eq!(
            result.work_j_m2,
            RationalInterval::new(
                q("9382498954723547383838965906159/2251799813685248000000000000"),
                q("7506000064498793603728252724929/1801439850948198400000000000"),
            )
            .unwrap()
        );
        assert_eq!(
            result.max_stress_pa,
            RationalInterval::new(q("499999.9949999997"), q("500000.0250000003")).unwrap()
        );
        let one_sided = RationalInterval::new(q("1"), gains.hi()).unwrap();
        let half = TackCalibration {
            force_gain: one_sided,
            separation_gain: one_sided,
            ..calibration()
        };
        let half_result = t.reduce_with_calibration(&half).unwrap();
        assert!(half_result.work_rounded);
        assert_eq!(half_result.work_j_m2.lo(), result.nominal.work_j_m2.lo());
        assert_eq!(half_result.work_j_m2.hi(), result.work_j_m2.hi());

        let mut p = panel(vec![SpecimenVisits {
            specimen: "A",
            visits: vec![
                visit("left", &t, &cal),
                TackVisit::Missing {
                    reason: "no second withdrawal",
                },
            ],
        }]);
        p.threshold = q("4166.667");
        let work = p.evaluate(FailureEvent::First, q("10")).unwrap();
        assert!(work.work_rounded);
        assert_eq!((work.certain_count, work.possible_count), (0, 1));
        p.endpoint = TackEndpoint::PeakStressPa;
        p.threshold = q("490000");
        let stress = p.evaluate(FailureEvent::First, q("10")).unwrap();
        assert!(!stress.work_rounded);
        assert_eq!((stress.certain_count, stress.possible_count), (1, 1));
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
        assert!(!first.work_rounded);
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

/// fc-bd-001-hn4v5: calibrated work rounding at baseline-offset bounds is tracked independently of
/// whether nominal work rounded.
#[test]
fn calibrated_work_rounding_is_tracked_at_offset_bounds() {
    let offset_box = |lo: &str, hi: &str| TackCalibration {
        source: "synthetic offset bounds".into(),
        baseline_offset_n: RationalInterval::new(q(lo), q(hi)).unwrap(),
        force_gain: exactly("1"),
        separation_gain: exactly("1"),
        original_area_m2: exactly("1/10000"),
    };
    let symmetric = offset_box("-0.5", "0.5");

    // 1. Offset-only rounding at baseline_offset_n.lo: nominal and upper-offset work are exact 0,
    // while shifting by -0.5 N creates a long denominator crossing that rounds work_high outwards.
    let offset_only = trace(&[
        ("0", "-0.5"),
        ("0.0000123", "-0.000000000001"),
        ("0.0000234", "-0.512345678901"),
    ]);
    let out = offset_only.reduce_with_calibration(&symmetric).unwrap();
    assert_eq!(out.nominal.work_j_m2, exactly("0"));
    assert_eq!(out.work_j_m2.lo(), Rational::ZERO);
    assert!(out.work_rounded);
    assert!(
        out.work_j_m2.hi() > q("0.057831325") && out.work_j_m2.hi() < q("0.057831326"),
        "{:?}",
        out.work_j_m2
    );
    assert_eq!(
        out.max_stress_pa,
        RationalInterval::new(Rational::ZERO, q("499999999999/100000000")).unwrap()
    );

    // 2. Offset-only rounding at baseline_offset_n.hi: nominal and lower-offset work are exact,
    // while shifting by +0.5 N introduces long-denominator crossings that round work_low outwards.
    let upper_only = trace(&[
        ("0", "0"),
        ("0.0000123", "0.999999999999"),
        ("0.0000234", "0.487654321099"),
        ("0.0000345", "0"),
    ]);
    let upper_cal = offset_box("0", "0.5");
    let upper = upper_only.reduce_with_calibration(&upper_cal).unwrap();
    assert_eq!(upper.nominal.work_j_m2.lo(), upper.nominal.work_j_m2.hi());
    assert!(upper.work_rounded);
    assert_eq!(upper.work_j_m2.hi(), upper.nominal.work_j_m2.hi());
    assert!(upper.work_j_m2.lo() < upper.work_j_m2.hi());

    // 3. Honest control: calibrated bounds are exact with the same offset box.
    let honest = trace(&[("0", "-0.5"), ("0.001", "2"), ("0.002", "-0.5")]);
    let clean = honest.reduce_with_calibration(&symmetric).unwrap();
    assert_eq!(clean.nominal.work_j_m2, exactly("16"));
    assert_eq!(
        clean.work_j_m2,
        RationalInterval::new(q("9"), q("25")).unwrap()
    );
    assert_eq!(
        clean.max_stress_pa,
        RationalInterval::new(q("15000"), q("25000")).unwrap()
    );
    assert!(!clean.work_rounded);

    // 4. Nominal-only rounding control: noisy oscillations cross 0 N so nominal rounds, while
    // neither -0.5 N nor +0.5 N crosses the oscillating tail and both calibrated bounds stay exact.
    let forces = [
        "-0.5", "2", "-0.0041", "0.006", "-0.0043", "0.0064", "-0.0045", "0.0068", "-0.0059",
        "0.0072", "-0.0065", "0.0074", "-0.0075", "0.0076", "-0.0081", "0.0082", "-0.5",
    ];
    let separations: Vec<String> = (0..forces.len()).map(|i| format!("{i}/100000")).collect();
    let points: Vec<(&str, &str)> = separations.iter().map(String::as_str).zip(forces).collect();
    let noisy = trace(&points);
    let nominal_only = noisy.reduce_with_calibration(&symmetric).unwrap();
    assert!(nominal_only.nominal.work_j_m2.lo() < nominal_only.nominal.work_j_m2.hi());
    assert!(!nominal_only.work_rounded);
}

#[test]
fn positive_end_samples_never_advise_narrowing_baseline_offset() {
    let bounds = TackCalibration {
        baseline_offset_n: RationalInterval::new(q("-1"), q("0")).unwrap(),
        force_gain: exactly("1"),
        separation_gain: exactly("1"),
        original_area_m2: exactly("1/10000"),
        source: "synthetic offset bounds".into(),
    };

    // First sample strictly above 0 cannot be fixed by narrowing `baseline_offset_n` (which contains 0).
    let pos_start = trace(&[("0", "1"), ("1", "2"), ("2", "-1")])
        .reduce_with_calibration(&bounds)
        .unwrap_err();
    assert_eq!(pos_start.code, RefusalCode::ExtractUndefined);
    assert!(pos_start.reason.contains("omits a tensile onset"));
    assert!(
        !pos_start.next_actions[0].contains("narrow"),
        "{:?}",
        pos_start.next_actions
    );

    // Honest control: starting at 0 can be fixed by narrowing `baseline_offset_n`.
    let zero_start = trace(&[("0", "0"), ("1", "2"), ("2", "-1")])
        .reduce_with_calibration(&bounds)
        .unwrap_err();
    assert!(
        zero_start.next_actions[0].contains("narrow `baseline_offset_n`"),
        "{:?}",
        zero_start.next_actions
    );

    // Last sample strictly above 0 after an earlier dip to 0 cannot be fixed by narrowing `baseline_offset_n` alone.
    let pos_end = trace(&[("0", "-1"), ("1", "2"), ("2", "0"), ("3", "1")])
        .reduce_with_calibration(&bounds)
        .unwrap_err();
    assert_eq!(pos_end.code, RefusalCode::ExtractUndefined);
    assert!(pos_end.reason.contains("omits a return to baseline"));
    assert!(
        !pos_end.next_actions[0].contains("narrow"),
        "{:?}",
        pos_end.next_actions
    );

    // Honest control: ending at 0 can be fixed by narrowing `baseline_offset_n`.
    let zero_end = trace(&[("0", "-1"), ("1", "2"), ("2", "0")])
        .reduce_with_calibration(&bounds)
        .unwrap_err();
    assert!(
        zero_end.next_actions[0].contains("narrow `baseline_offset_n`"),
        "{:?}",
        zero_end.next_actions
    );
}

#[test]
fn free_tail_rejects_incomplete_onset_and_non_increasing_prefix() {
    let no_onset = trace(&[("0", "1"), ("1", "2"), ("2", "0"), ("3", "1"), ("4", "0")]);
    assert_eq!(
        no_onset.reduce().unwrap_err().code,
        RefusalCode::ExtractUndefined
    );
    assert_eq!(no_onset.free_tail(None).unwrap(), None);

    let non_increasing = trace(&[("1", "0"), ("1", "2"), ("2", "0"), ("3", "1"), ("4", "0")]);
    assert_eq!(
        non_increasing.reduce().unwrap_err().code,
        RefusalCode::ExtractUndefined
    );
    assert_eq!(
        non_increasing.free_tail(None).unwrap_err().code,
        RefusalCode::ExtractUndefined
    );

    let complete = trace(&[("0", "0"), ("1", "2"), ("2", "0"), ("3", "1"), ("4", "0")]);
    assert!(complete.reduce().is_ok());
    let tail = complete.free_tail(None).unwrap().unwrap();
    assert_eq!((tail.back_at_sample, tail.work_j_m2), (3, exactly("10000")));

    // No free-tail report from a short valid suffix of a trace above the sample cap.
    let mut overlong = complete;
    overlong.samples = (0..=MAX_TACK_SAMPLES)
        .map(|i| WithdrawalSample {
            separation_m: Rational::new(i as i128, 1).unwrap(),
            tensile_force_n: match MAX_TACK_SAMPLES - i {
                3 => q("2"),
                1 => q("1"),
                _ => Rational::ZERO,
            },
        })
        .collect();
    assert_eq!(
        overlong.free_tail(None).unwrap_err().code,
        RefusalCode::ExtractUndefined
    );
}

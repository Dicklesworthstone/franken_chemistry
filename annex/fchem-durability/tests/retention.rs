//! Tests on synthetic whole-coupon melting traces. No measured records are created.
#![forbid(unsafe_code)]

use fchem_durability::retention::{
    Band, GainMode, Ramp, analyze, analyze_between, analyze_through,
};
use fchem_elements::{Rational as R, RationalInterval as I};

const RECORD: &str = include_str!("../../../docs/examples/pcm-retention.toml");

fn bounds(a: &str, b: &str) -> I {
    I::new(a.parse().unwrap(), b.parse().unwrap()).unwrap()
}

fn change(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replace(from, to)
}

fn ratio(text: &str) -> I {
    analyze(text).unwrap().observations[1].retention
}

fn at_k(text: &str, limit: &str) -> Ramp {
    analyze_through(text, limit.parse().unwrap()).unwrap().1
}

const SHIFTED: &str = include_str!("../../../docs/delivery/FW-82/return-scan.toml");

fn band(text: &str, start: &str, end: &str) -> Band {
    analyze_between(text, start.parse().unwrap(), end.parse().unwrap())
        .unwrap()
        .1
}

#[test]
fn a_warm_start_changes_the_direction_of_the_comparison() {
    let (series, b) = analyze_between(SHIFTED, R::integer(301), R::integer(303)).unwrap();
    assert_eq!(series.observations[1].retention, bounds("4/5", "4/5"));
    let (a, r) = (&b.cycles[0], &b.cycles[1]);
    assert_eq!(b.duration_s, R::integer(20));
    assert_eq!(a.response.indicated_mj, bounds("25", "25"));
    assert_eq!(a.retention, Some(I::point(R::ONE)));
    assert_eq!(a.change_j_per_g_original, I::point(R::ZERO));
    assert_eq!(r.response.indicated_mj, bounds("60", "60"));
    assert_eq!(r.response.fraction_of_scan, Some(bounds("3/4", "3/4")));
    assert_eq!(r.response.fraction_of_initial_full, bounds("3/5", "3/5"));
    assert_eq!(r.retention, Some(bounds("12/5", "12/5")));
    assert_eq!(r.change_j_per_g_original, bounds("3.465", "3.535"));
    let independent = band(&change(SHIFTED, "\"shared\"", "\"per_scan\""), "301", "303");
    let r = &independent.cycles[1];
    assert_eq!(r.change_j_per_g_original, bounds("3.415", "3.585"));
    assert_eq!(r.retention, Some(bounds("1188/505", "404/165")));
    assert_eq!(independent.cycles[0].retention, Some(I::point(R::ONE)));
    assert_eq!(
        independent.cycles[0].change_j_per_g_original,
        I::point(R::ZERO)
    );
}

#[test]
fn split_both_ends_within_and_across_linear_segments() {
    let flipped = change(RECORD, "endotherm-positive", "exotherm-positive")
        .replace(r#""20", "7""#, r#""20", "-3""#)
        .replace(r#""20", "6""#, r#""20", "-2""#);
    for text in [RECORD, &flipped] {
        let b = band(text, "299.5", "300");
        assert_eq!(b.duration_s, R::integer(5));
        assert_eq!(b.cycles[0].response.in_window_mj, "9.375".parse().unwrap());
        assert_eq!(b.cycles[1].response.in_window_mj, "7.5".parse().unwrap());
        let b = band(text, "601/2", "603/2");
        assert_eq!(b.cycles[0].response.in_window_mj, "43.75".parse().unwrap());
        assert_eq!(b.cycles[1].response.in_window_mj, R::integer(35));
        assert_eq!(b.cycles[1].retention, Some(bounds("4/5", "4/5")));
    }
    let b = band(SHIFTED, "300.5", "301.5");
    assert_eq!(b.cycles[0].response.indicated_mj, bounds("12.5", "12.5"));
    assert_eq!(b.cycles[1].response.indicated_mj, bounds("10", "10"));
    // The loss uses one uncertain original weighing, not two masses.
    let weighed = change(RECORD, r#"["10", "10"]"#, r#"["9", "11"]"#);
    let b = band(&weighed, "301", "303");
    assert_eq!(
        b.cycles[1].change_j_per_g_original,
        bounds("-101/90", "-0.9")
    );
    assert_eq!(b.cycles[1].retention, Some(bounds("4/5", "4/5")));
}

#[test]
fn neither_omitted_tail_belongs_between_recorded_temperatures() {
    let both = change(
        RECORD,
        r#"indicated_mj = ["0", "0"]"#,
        r#"indicated_mj = ["2", "20"]"#,
    );
    let b = band(&both, "299", "303");
    assert_eq!(b.cycles[0].response.indicated_mj, bounds("100", "100"));
    let r = &b.cycles[1];
    assert_eq!(r.response.indicated_mj, bounds("80", "80"));
    assert_eq!(r.response.fraction_of_scan, Some(bounds("4/5", "40/41")));
    assert_eq!(r.response.fraction_of_initial_full, bounds("2/3", "40/51"));
    assert_eq!(r.retention, Some(bounds("4/5", "4/5")));
    let last = change(RECORD, r#"["40", "2", "2"]"#, r#"["40", "3", "2"]"#);
    let after = change(
        &last,
        "method = \"bounded\"\nindicated_mj = [\"0\", \"0\"]",
        "method = \"first-order-return\"\ntau_s = [\"4\", \"6\"]",
    );
    let b = band(&after, "301", "303");
    assert_eq!(b.cycles[0].response.indicated_mj, bounds("60", "60"));
    assert_eq!(b.cycles[1].response.indicated_mj, bounds("50", "50"));
    assert_eq!(b.cycles[1].retention, Some(bounds("5/6", "5/6")));
    assert_eq!(
        b.cycles[1].response.fraction_of_scan,
        Some(bounds("50/96", "50/94"))
    );
}

#[test]
fn no_signal_in_the_initial_band_preserves_the_signed_difference() {
    let late = change(
        RECORD,
        r#"["20", "7", "2"]"#,
        r#"["10", "12", "2"], ["20", "2", "2"]"#,
    );
    let b = band(&late, "301", "303");
    assert_eq!(
        b.cycles[0].response.fraction_of_scan,
        Some(I::point(R::ZERO))
    );
    assert!(b.cycles.iter().all(|c| c.retention.is_none()));
    assert_eq!(b.cycles[1].change_j_per_g_original, bounds("3.96", "4.04"));
    let none = change(RECORD, r#""20", "6""#, r#""20", "2""#);
    let b = band(&none, "301", "303");
    assert_eq!(b.cycles[1].retention, Some(I::point(R::ZERO)));
    assert_eq!(b.cycles[1].response.fraction_of_scan, None);
}

#[test]
fn band_requires_two_in_window_endpoints_and_a_valid_whole_signal() {
    for (lo, hi) in [(301, 301), (302, 301), (298, 300), (300, 304)] {
        let e = analyze_between(RECORD, R::integer(lo), R::integer(hi)).unwrap_err();
        assert_eq!(e.code, "FCHEM-PROT-EXTRACT-UNDEFINED");
    }
    for input in [
        change(
            RECORD,
            r#"window_correction_mj = ["0", "0"]"#,
            r#"window_correction_mj = ["-1", "1"]"#,
        ),
        change(RECORD, r#"["40", "2", "2"]"#, r#"["40", "1", "2"]"#),
    ] {
        let e = analyze_between(&input, R::integer(299), R::integer(300)).unwrap_err();
        assert_eq!(e.code, "FCHEM-PROT-EXTRACT-UNDEFINED");
        assert!(e.reason.contains("scans.0"));
    }
}

#[test]
fn partial_ramps_split_the_segment_and_cancel_only_the_common_gain() {
    for (cut, time, first, later, fraction, initial) in [
        ("299", 0, "0", "0", "0", "0"),
        ("300", 10, "12.5", "10", "1/8", "1/10"),
        ("301", 20, "50", "40", "1/2", "2/5"),
        ("302", 30, "87.5", "70", "7/8", "7/10"),
        ("303", 40, "100", "80", "1", "4/5"),
    ] {
        let r = at_k(RECORD, cut);
        assert_eq!(r.elapsed_s, R::integer(time));
        let (a, b) = (&r.cycles[0], &r.cycles[1]);
        assert_eq!(a.in_window_mj, first.parse().unwrap());
        assert_eq!(b.indicated_mj, bounds(later, later));
        assert_eq!(a.fraction_of_scan, Some(a.fraction_of_initial_full));
        assert_eq!(b.fraction_of_scan, Some(bounds(fraction, fraction)));
        assert_eq!(b.fraction_of_initial_full, bounds(initial, initial));
    }
    let separate = change(RECORD, "\"shared\"", "\"per_scan\"");
    let r = at_k(&separate, "301");
    let b = &r.cycles[1];
    assert_eq!(b.total_mj, bounds("39.6", "40.4"));
    assert_eq!(b.j_per_g_original, bounds("3.96", "4.04"));
    assert_eq!(b.fraction_of_scan, Some(bounds("1/2", "1/2")));
    assert_eq!(b.fraction_of_initial_full, bounds("198/505", "202/495"));
    let zero = at_k(&change(RECORD, r#""20", "6""#, r#""20", "2""#), "300");
    assert_eq!(zero.cycles[1].fraction_of_scan, None);
    assert_eq!(zero.cycles[1].fraction_of_initial_full, I::point(R::ZERO));
}

#[test]
fn peaks_move_without_losing_total_heat() {
    let early = change(
        RECORD,
        r#"["20", "7", "2"]"#,
        r#"["10", "8.25", "2"], ["20", "4.5", "2"], ["30", "3.25", "2"]"#,
    );
    let shifted = change(
        &early,
        r#"["20", "6", "2"]"#,
        r#"["10", "3.25", "2"], ["20", "4.5", "2"], ["30", "8.25", "2"]"#,
    );
    let (series, ramp) = analyze_through(&shifted, R::integer(301)).unwrap();
    assert_eq!(series.observations[1].retention, bounds("1", "1"));
    assert_eq!(ramp.cycles[0].in_window_mj, R::integer(75));
    assert_eq!(ramp.cycles[1].in_window_mj, R::integer(25));
    assert_eq!(
        ramp.cycles[1].fraction_of_initial_full,
        bounds("1/4", "1/4")
    );
}

#[test]
fn unknown_head_and_trailing_instrument_response_are_different() {
    let both = change(
        RECORD,
        r#"indicated_mj = ["0", "0"]"#,
        r#"indicated_mj = ["2", "20"]"#,
    );
    let r = at_k(&both, "301");
    // The possible head (0..T) and full denominator (A+T) share the same T.
    let a = &r.cycles[0];
    assert_eq!(a.indicated_mj, bounds("50", "70"));
    assert_eq!(a.fraction_of_scan, Some(bounds("5/12", "7/12")));
    assert_eq!(a.fraction_of_initial_full, bounds("5/12", "7/12"));
    assert_eq!(r.cycles[1].fraction_of_scan, Some(bounds("2/5", "3/5")));
    assert_eq!(r.cycles[1].fraction_of_initial_full, bounds("1/3", "10/17"));
    assert_eq!(at_k(&both, "299").cycles[0].indicated_mj, bounds("0", "20"));
    let last = change(RECORD, r#"["40", "2", "2"]"#, r#"["40", "3", "2"]"#);
    let after = change(
        &last,
        "method = \"bounded\"\nindicated_mj = [\"0\", \"0\"]",
        "method = \"first-order-return\"\ntau_s = [\"4\", \"6\"]",
    );
    let r = at_k(&after, "301");
    // A = 110, B = 50. Omitted area is after the last reading.
    assert_eq!(r.cycles[0].indicated_mj, bounds("50", "50"));
    assert_eq!(r.cycles[0].fraction_of_scan, Some(bounds("25/58", "25/57")));
    assert_eq!(
        at_k(&after, "303").cycles[0].fraction_of_scan,
        Some(bounds("55/58", "55/57"))
    );
}

#[test]
fn no_local_claim_from_a_global_area_correction_or_negative_power() {
    for input in [
        change(
            RECORD,
            r#"window_correction_mj = ["0", "0"]"#,
            r#"window_correction_mj = ["-1", "1"]"#,
        ),
        change(RECORD, r#"["40", "2", "2"]"#, r#"["40", "1", "2"]"#),
    ] {
        assert!(analyze(&input).is_ok());
        let error = analyze_through(&input, R::integer(300)).unwrap_err();
        assert_eq!(error.code, "FCHEM-PROT-EXTRACT-UNDEFINED");
        assert!(error.reason.contains("scans.0"));
        assert!(!error.next_actions.is_empty());
    }
    for t in ["298.999", "303.0001"] {
        let error = analyze_through(RECORD, t.parse().unwrap()).unwrap_err();
        assert_eq!(error.code, "FCHEM-PROT-EXTRACT-UNDEFINED");
    }
}

#[test]
fn a_lighter_coupon_can_lose_capacity_at_unchanged_joules_per_remaining_gram() {
    let report = analyze(RECORD).unwrap();
    assert_eq!(report.program.gain_mode, GainMode::Shared);
    assert_eq!(report.observations.len(), 2);
    let (a, b) = (&report.observations[0], &report.observations[1]);
    assert_eq!(a.retention, I::point(R::ONE));
    assert_eq!(b.retention, bounds("4/5", "4/5"));
    assert_eq!(b.scan.cycle_index, 50);
    assert_eq!(a.total_mj, bounds("99", "101"));
    assert_eq!(b.total_mj, bounds("79.2", "80.8"));
    assert_eq!(b.heat.full_j_per_g, bounds("7.92", "8.08"));
    let remaining = b.scan.remaining_mass_mg.unwrap();
    assert_eq!(remaining, bounds("8", "8"));
    assert_eq!(
        b.total_mj.checked_div(remaining).unwrap(),
        a.heat.full_j_per_g
    );
    for m in ["8", "9.999", "6.5", "10.5"] {
        assert_eq!(
            ratio(&change(
                RECORD,
                r#"["8", "8"]"#,
                &format!(r#"["{m}", "{m}"]"#)
            )),
            b.retention
        );
    }
    let uncertain = change(RECORD, r#"["10", "10"]"#, r#"["9", "11"]"#);
    assert_eq!(ratio(&uncertain), b.retention);
    let separate = change(&uncertain, "\"shared\"", "\"per_scan\"");
    assert_eq!(ratio(&separate), bounds("396/505", "404/495"));
    assert_eq!(
        analyze(&separate).unwrap().observations[0].retention,
        I::point(R::ONE)
    );
}

#[test]
fn orientation_rescaling_and_scans_above_the_reference_or_at_zero() {
    let peak = |first: &str, second: &str| {
        let a = change(RECORD, r#""20", "7""#, &format!(r#""20", "{first}""#));
        change(&a, r#""20", "6""#, &format!(r#""20", "{second}""#))
    };
    assert_eq!(ratio(&peak("17", "14")), ratio(RECORD));
    assert_eq!(ratio(&peak("7", "2")), I::point(R::ZERO));
    assert_eq!(ratio(&peak("7", "9.5")), bounds("1.5", "1.5"));
    let reversed = peak("-3", "-2");
    assert!(analyze(&reversed).is_err());
    let reversed = change(&reversed, "endotherm-positive", "exotherm-positive");
    assert_eq!(ratio(&reversed), ratio(RECORD));
    let zero = analyze(&peak("2", "6")).unwrap_err();
    assert_eq!(zero.code, "FCHEM-PROT-EXTRACT-UNDEFINED");
    let near = RECORD.replacen(
        r#"window_correction_mj = ["0", "0"]"#,
        r#"window_correction_mj = ["-100", "0"]"#,
        1,
    );
    assert_eq!(analyze(&near).unwrap_err().code, zero.code);
    assert_eq!(
        ratio(&change(RECORD, "\"thermal\"", "\"mechanical\"")),
        ratio(RECORD)
    );
}

#[test]
fn opposite_excursions_and_a_terminal_response_are_retained_in_the_area() {
    let trace = change(
        RECORD,
        r#"["20", "6", "2"], ["40", "2", "2"]"#,
        r#"["10", "1", "2"], ["25", "7", "2"], ["40", "3", "2"]"#,
    );
    // Signed area -5 + 30 + 45 = 70 mJ. With a terminal residual 1 +/- 0.1 mW
    // and a 4 to 6 second time constant, the tail adds 3.6 to 6.6 mJ.
    let (prefix, _) = trace.split_once("[scans.50.tail]").unwrap();
    let mut tail = prefix.to_owned();
    tail.push_str(
        r#"[scans.50.tail]
method = "first-order-return"
tau_s = ["4", "6"]
terminal_correction_mw = ["-0.1", "0.1"]
source = "synthetic response"
"#,
    );
    let report = analyze(&tail).unwrap();
    let row = &report.observations[1];
    assert_eq!(row.heat.trapezoid_mj, R::integer(70));
    assert_eq!(row.heat.full_indicated_mj, bounds("73.6", "76.6"));
    assert_eq!(row.retention, bounds("0.736", "0.766"));
    let no_tail = analyze(prefix).unwrap_err();
    assert_eq!(no_tail.code, "FCHEM-PROT-TAIL-UNBOUNDED");
    assert!(no_tail.reason.contains("scans.50"));
    assert!(analyze(&change(&tail, "-0.1", "-1.2")).is_err());
}

#[test]
fn ordering_is_numeric_with_one_acquisition_per_index() {
    let (_, last) = RECORD.split_once("[scans.50]").unwrap();
    let extra = format!("{RECORD}\n[scans.100]{}", last.replace("50", "100"));
    let later = analyze(&extra).unwrap();
    assert_eq!(
        later
            .observations
            .iter()
            .map(|row| row.scan.cycle_index)
            .collect::<Vec<_>>(),
        [0, 50, 100]
    );
    assert_eq!(later.observations[2].retention, ratio(RECORD));
    assert!(analyze(&change(&extra, "after-100", "after-50")).is_err());
    assert!(analyze(&change(&extra, "scans.100", "scans.050")).is_err());
    assert!(analyze(&change(&extra, "scans.100", "scans.50")).is_err());
    assert!(analyze(&change(&extra, "scans.100", "scans.-1")).is_err());
}

#[test]
fn distinct_calibrations_and_signed_window_limits_use_every_adverse_endpoint() {
    // Deliberately asymmetric area errors and heat omitted at both ends. Compute
    // expected bounds by evaluating every corner in mJ with small integers.
    let (head, second) = RECORD.split_once("[scans.50]").unwrap();
    let h = change(
        head,
        "window_correction_mj = [\"0\", \"0\"]",
        "window_correction_mj = [\"-3\", \"2\"]",
    );
    let h = change(
        &h,
        "indicated_mj = [\"0\", \"0\"]",
        "indicated_mj = [\"3\", \"8\"]",
    );
    for case in 0_i128..96 {
        let gain = 95 + case % 11;
        let plus = 1 + case % 7;
        let minus = 2 + case % 13;
        let after = change(
            second,
            "window_correction_mj = [\"0\", \"0\"]",
            &format!("window_correction_mj = [\"-{minus}\", \"{plus}\"]"),
        );
        let after = change(
            &after,
            "indicated_mj = [\"0\", \"0\"]",
            "indicated_mj = [\"1\", \"3\"]",
        );
        let mut text = format!("{h}[scans.50]{after}");
        let shared = ratio(&text);
        assert_eq!(shared.lo(), R::new(81 - minus, 110).unwrap());
        assert_eq!(shared.hi(), R::new(83 + plus, 100).unwrap());
        text = text.replacen(
            r#"["0.99", "1.01"]"#,
            &format!(r#"["{gain}/100", "{}/100"]"#, gain + 3),
            1,
        );
        assert_eq!(
            analyze(&text).unwrap_err().code,
            "FCHEM-CLM-UNSTATED-UNCERTAINTY"
        );
        let result = ratio(&change(&text, "\"shared\"", "\"per_scan\""));
        let mut all = Vec::new();
        for blank0 in [-3, 2] {
            for tail0 in [3, 8] {
                for g0 in [gain, gain + 3] {
                    for blank in [-minus, plus] {
                        for tail in [1, 3] {
                            for g in [99, 101] {
                                all.push(
                                    R::new((80 + blank + tail) * g, (100 + blank0 + tail0) * g0)
                                        .unwrap(),
                                );
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(&result.lo(), all.iter().min().unwrap());
        assert_eq!(&result.hi(), all.iter().max().unwrap());
    }
}

#[test]
fn no_assumed_basis_baseline_overlap_or_field_equivalence() {
    for (key, expected) in [
        ("mass_basis", "FCHEM-ID-MISSING-AXIS"),
        ("sample", "FCHEM-ID-MISSING-AXIS"),
        ("cycle_descriptor", "FCHEM-ID-MISSING-AXIS"),
        ("original_mass_mg", "FCHEM-PROT-MASS-MISSING"),
        ("baseline_method", "FCHEM-PROT-BASELINE-UNSTATED"),
        ("scan_rate_k_min", "FCHEM-ID-MISSING-AXIS"),
        ("history", "FCHEM-ID-MISSING-AXIS"),
        ("gain_mode", "FCHEM-ID-MISSING-AXIS"),
        ("window_correction_mj", "FCHEM-ID-MISSING-AXIS"),
    ] {
        let src = RECORD
            .lines()
            .filter(|s| !s.starts_with(key))
            .collect::<Vec<_>>()
            .join("\n");
        let refused = analyze(&src).unwrap_err();
        assert_eq!(refused.code, expected, "{key}");
        assert!(!refused.next_actions.is_empty());
    }
    for (from, to, code) in [
        ("\"original\"", "\"current\"", "FCHEM-ID-MISSING-AXIS"),
        ("whole-composite", "core", "FCHEM-ID-MISSING-AXIS"),
        ("scans.0", "scans.1", "FCHEM-ID-MISSING-AXIS"),
        ("isolated-melt", "overlap", "FCHEM-PROT-OVERLAP"),
        (
            "[scans.0]",
            "field_time = 500\n[scans.0]",
            "FCHEM-DUR-SERVICE-LIFE",
        ),
        (
            "[scans.0]",
            "unrecognized = 500\n[scans.0]",
            "FCHEM-IO-SCHEMA-INVALID",
        ),
        ("synthetic\"", "computed\"", "FCHEM-IO-SCHEMA-INVALID"),
        (
            "\"299\", \"303\"",
            "\"299\", \"304\"",
            "FCHEM-PROT-EXTRACT-UNDEFINED",
        ),
    ] {
        assert_eq!(
            analyze(&change(RECORD, from, to)).unwrap_err().code,
            code,
            "{from}"
        );
    }
    for (from, to) in [
        ("[\"10\", \"10\"]", "[\"0.009\", \"0.01\"]"),
        ("[\"0.99\", \"1.01\"]", "[\"0\", \"1\"]"),
        ("\"20\", \"6\"", "\"0\", \"6\""),
        ("bounded", "unbounded"),
        ("\"2\", \"2\"", "\"2\""),
        ("endotherm-positive", "guess"),
        ("after-50", "before"),
    ] {
        assert!(analyze(&change(RECORD, from, to)).is_err(), "{from}");
    }
}

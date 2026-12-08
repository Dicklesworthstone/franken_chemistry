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
            .map(|(x, y)| WithdrawalSample { separation_m: q(x), tensile_force_n: q(y) })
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
        ("10", "0"), ("10.5", "1.5"), ("11", "3"), ("12", "0"),
        ("13", "2"), ("14", "0"),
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
    assert_eq!((out.max_stress_pa, out.work_j_m2), (Rational::ZERO, Rational::ZERO));
    for points in [
        [("0", "1"), ("1", "0")],
        [("0", "0"), ("1", "1")],
        [("0", "0"), ("0", "0")],
        [("1", "0"), ("0", "0")],
    ] {
        assert_eq!(trace(&points).reduce().unwrap_err().code, RefusalCode::ExtractUndefined);
    }
}

#[test]
fn invalid_method_area_and_missing_context_refuse() {
    let mut input = trace(&[("0", "0"), ("1", "0")]);
    input.method.relative_humidity = q("101/100");
    assert_eq!(input.reduce().unwrap_err().code, RefusalCode::MissingAxis);
    input.method.relative_humidity = Rational::ONE;
    input.original_area_m2 = Rational::ZERO;
    assert_eq!(input.reduce().unwrap_err().code, RefusalCode::ExtractUndefined);
    input.original_area_m2 = Rational::ONE;
    input.checkpoint.clear();
    assert_eq!(input.reduce().unwrap_err().code, RefusalCode::MissingAxis);
}

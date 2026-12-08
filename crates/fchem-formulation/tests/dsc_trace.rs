use fchem_formulation::basis::pcm_budget::trace::{CoreDscTrace, DscSample, DscTail, HeatFlowSign};
use fchem_formulation::{DscBranch, FormulationCode, Rational as R, RationalInterval as I};

fn interval(lo: i128, hi: i128) -> I {
    I::new(R::integer(lo), R::integer(hi)).unwrap()
}

fn sample(time: i128, signal: i128, baseline: i128) -> DscSample {
    DscSample { time_s: R::integer(time), indicated_mw: R::integer(signal), baseline_mw: R::integer(baseline) }
}

fn trace() -> CoreDscTrace {
    CoreDscTrace {
        sign: HeatFlowSign::EndothermPositive,
        samples: vec![sample(0, 1, 1), sample(10, 16, 2), sample(20, 7, 3)],
        sample_mass_mg: interval(1, 1), correction_gain: interval(1, 1),
        window_correction_mj: interval(0, 0), reduction_source: "synthetic scan and baseline".into(),
        tail: Some(DscTail::FirstOrderReturn { tau_s: interval(5, 10), source: "equilibrated, event ended".into() }),
    }
}

#[test]
fn oriented_signal_window_and_response_tail_have_distinct_budgets() {
    let mut scan = trace();
    let heat = scan.integrate(DscBranch::Melting).unwrap();
    assert_eq!(heat.trapezoid_mj, R::integer(160));
    assert_eq!(heat.window_j_per_g, interval(160, 160));
    assert_eq!(heat.omitted_j_per_g, interval(20, 40));
    assert_eq!(heat.full_j_per_g, interval(180, 200));
    scan.sample_mass_mg = interval(1, 2);
    scan.correction_gain = interval(1, 3);
    scan.window_correction_mj = interval(-2, 4);
    assert_eq!(scan.integrate(DscBranch::Melting).unwrap().full_j_per_g, interval(89, 612));
    scan.sign = HeatFlowSign::ExothermPositive;
    assert_eq!(scan.integrate(DscBranch::Crystallization).unwrap().full_j_per_g, interval(89, 612));
    assert!(scan.integrate(DscBranch::Melting).is_err());
}

#[test]
fn a_negative_window_is_summed_before_applying_the_common_gain() {
    let mut scan = trace();
    scan.samples = vec![sample(0, 10, 13), sample(2, 11, 12)];
    scan.tail = Some(DscTail::Bounded { indicated_mj: interval(6, 8), source: "two omitted sides".into() });
    scan.correction_gain = interval(1, 3);
    let heat = scan.integrate(DscBranch::Melting).unwrap();
    assert_eq!(heat.window_j_per_g, interval(-12, -4));
    assert_eq!(heat.omitted_j_per_g, interval(6, 24));
    assert_eq!(heat.full_j_per_g, interval(2, 12));
}

#[test]
fn absent_or_incompatible_tail_cannot_be_reported_as_a_full_transition() {
    let mut scan = trace();
    scan.tail = None;
    assert_eq!(scan.integrate(DscBranch::Melting).unwrap_err().code, FormulationCode::DscTailUnbounded);
    let mut scan = trace();
    scan.samples[0].indicated_mw = R::integer(2);
    assert!(scan.integrate(DscBranch::Melting).is_err());
    scan = trace();
    scan.samples[1].time_s = scan.samples[0].time_s;
    assert!(scan.integrate(DscBranch::Melting).is_err());
    scan = trace();
    scan.sample_mass_mg = interval(0, 1);
    assert!(scan.integrate(DscBranch::Melting).is_err());
}

#[test]
fn inserting_interpolated_samples_preserves_the_branch_integral() {
    for height in 1..=31 {
        let mut scan = trace();
        scan.samples = vec![sample(7, 0, 0), sample(11, height * 2, 0), sample(21, 0, 0)];
        scan.tail = Some(DscTail::Bounded { indicated_mj: interval(0, 0), source: "synthetic compact pulse".into() });
        let expected = interval(height * 14, height * 14);
        assert_eq!(scan.integrate(DscBranch::Melting).unwrap().full_j_per_g, expected);
        scan.samples.insert(2, sample(16, height, 0));
        assert_eq!(scan.integrate(DscBranch::Melting).unwrap().full_j_per_g, expected);
    }
}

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

#[test]
fn paired_melting_scans_cancel_one_specimen_mass_and_gain_and_preserve_above_one() {
    use fchem_formulation::basis::pcm_budget::repeat::{RestProtocol, paired_melt_recovery};
    use fchem_formulation::{CoreDscCard, DscMassBasis, DscScan, IngredientRef, LicenseTier, SpecRevisionRef};
    let core = IngredientRef::Molecule(fchem_molgraph::read_smiles("CCCC").unwrap().id().unwrap());
    let scan = |height, cycle, mass| {
        let mut t = trace();
        t.correction_gain = interval(1, 2);
        t.sample_mass_mg = mass;
        t.samples = vec![sample(0, 0, 0), sample(1, height, 0), sample(2, 0, 0)];
        t.tail = Some(DscTail::Bounded { indicated_mj: interval(0, 0), source: "compact synthetic peak".into() });
        let id = SpecRevisionRef::new(fs_blake3::hash_bytes(b"both cycles in the same document"),
            "r1", LicenseTier::OpenRedistributable).unwrap();
        CoreDscCard::from_trace(core.clone(), id, "synthetic acquisition", DscMassBasis::Core,
            DscScan { branch: DscBranch::Melting, cycle_index: cycle, scan_rate_k_per_min: R::integer(5),
                thermal_history: format!("cycle {cycle}") }, t).unwrap()
    };
    let rest = RestProtocol { duration_s: R::integer(1200), temperature_k: interval(288, 292),
        matching_source: "same sealed synthetic pan and gain".into(),
        conditioning_source: "synthetic full reference and controlled rest".into() };
    let reference = scan(4, 1, interval(1, 3));
    let repeat = scan(3, 2, interval(1, 3));
    assert_eq!(paired_melt_recovery(&reference, &repeat, &rest).unwrap().ratio,
        I::point("3/4".parse().unwrap()));
    let elevated = scan(5, 3, interval(1, 3));
    assert_eq!(paired_melt_recovery(&reference, &elevated, &rest).unwrap().ratio,
        I::point("5/4".parse().unwrap()));
    assert!(paired_melt_recovery(&repeat, &reference, &rest).is_err());
    assert!(paired_melt_recovery(&reference, &scan(3, 2, interval(1, 2)), &rest).is_err());
    assert!(paired_melt_recovery(&scan(0, 1, interval(1, 3)), &repeat, &rest).is_err());
}

#[test]
fn terminal_power_uncertainty_reaches_the_tail_separately_from_window_area() {
    let mut scan = trace();
    scan.tail = Some(DscTail::FirstOrderReturnWithEndpointError {
        tau_s: interval(10, 10), terminal_correction_mw: interval(-1, 1),
        source: "synthetic last-reading baseline budget".into(),
    });
    let heat = scan.integrate(DscBranch::Melting).unwrap();
    assert_eq!(heat.window_j_per_g, interval(160, 160));
    assert_eq!(heat.omitted_j_per_g, interval(30, 50));
    assert_eq!(heat.full_j_per_g, interval(190, 210));
    scan.tail = Some(DscTail::FirstOrderReturnWithEndpointError {
        tau_s: interval(10, 10), terminal_correction_mw: interval(-5, 1),
        source: "terminal residual can have the wrong sign".into(),
    });
    assert!(scan.integrate(DscBranch::Melting).is_err());
}

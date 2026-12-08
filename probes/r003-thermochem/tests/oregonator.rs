#![forbid(unsafe_code)]

#[path = "../examples/support/condensed_runner.rs"]
mod condensed_runner;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;
#[path = "../examples/support/oregonator.rs"]
mod oregonator;

use condensed_runner::StiffMethod;
use oregonator::*;

#[test]
fn fixed_points_and_routh_hurwitz_match_the_declared_three_variable_model() {
    for (f, stable) in [(0.3, true), (1.0, false), (3.0, true)] {
        let spec = OregonatorSpec::default_for_f(f);
        assert_eq!(spec.epsilon, 0.01);
        assert_eq!(spec.epsilon_prime, 0.0001);
        assert_eq!(spec.q, 0.0008);
        for derivative in spec.derivative(&spec.steady_state()) {
            assert!(
                derivative.abs() < 1e-10,
                "fixed point residual {derivative:e} for f={f}"
            );
        }
        assert_eq!(linear_stability(&spec).stable, stable, "f={f}");
    }
}

#[test]
fn actual_bdf_radau_trajectories_show_five_stable_cycles_and_period_agreement() {
    let comparison = compare(&OregonatorSpec::default_for_f(1.0), || false).unwrap();
    assert!(comparison.relative_period_difference.unwrap() <= 0.005);
    for report in [&comparison.bdf, &comparison.radau] {
        assert_eq!(report.diagnostics.regime, "sustained-oscillation-observed");
        assert!(report.diagnostics.stable_cycle_count >= 5);
        assert!(report.diagnostics.period_tau.unwrap() > 0.0);
        assert_eq!(report.integration.samples.len(), report.spec.samples);
        assert_eq!(
            report.integration.samples.last().unwrap().time,
            report.spec.end_tau
        );
        assert!(report.integration.stats.owner_njev > 0);
        assert!(
            report
                .integration
                .samples
                .iter()
                .all(|p| p.state.iter().all(|v| v.is_finite() && *v >= 0.0))
        );
    }
    let output = mini_json::parse_json(&comparison.to_json()).unwrap();
    assert_eq!(
        output.get("schema").and_then(mini_json::JsonValue::as_str),
        Some("fchem.oregonator-comparison.v1")
    );
}

#[test]
fn both_outer_parameter_cases_approach_steady_states_without_invented_periods() {
    for f in [0.3, 3.0] {
        let comparison = compare(&OregonatorSpec::default_for_f(f), || false).unwrap();
        assert_eq!(comparison.relative_period_difference, None);
        for report in [&comparison.bdf, &comparison.radau] {
            assert_eq!(
                report.diagnostics.regime, "steady-state-approach-observed",
                "f={f}"
            );
            assert_eq!(report.diagnostics.period_tau, None);
            assert_eq!(report.diagnostics.stable_cycle_count, 0);
        }
    }
}

#[test]
fn short_observations_are_not_limit_cycle_claims() {
    let mut short = OregonatorSpec::default();
    short.end_tau = 0.01;
    short.samples = 11;
    let report = run(&short, StiffMethod::Radau, || false).unwrap();
    assert_eq!(report.diagnostics.period_tau, None);
    assert_ne!(report.diagnostics.regime, "sustained-oscillation-observed");
    let error = compare(&short, || false).unwrap_err();
    assert_eq!(error.code, "FCHEM-NUM-CROSS-SOLVER");
}

#[test]
fn cancellation_and_bad_parameters_never_become_regime_observations() {
    let error = run(&OregonatorSpec::default(), StiffMethod::Bdf, || true).unwrap_err();
    assert_eq!(error.code, "FCHEM-WK-CANCELLED");
    let mut invalid = OregonatorSpec::default();
    invalid.epsilon_prime = 0.0;
    assert_eq!(
        run(&invalid, StiffMethod::Bdf, || false).unwrap_err().code,
        "FCHEM-IO-INVALID-SPEC"
    );
    invalid = OregonatorSpec::default();
    invalid.initial = Some([-1.0, 0.0, 0.0]);
    assert!(invalid.validate().is_err());
}

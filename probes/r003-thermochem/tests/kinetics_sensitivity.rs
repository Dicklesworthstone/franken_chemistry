#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../examples/support/kinetics_sensitivity.rs"]
mod kinetics_sensitivity;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use kinetics_sensitivity::{
    EvaluationFailure, MAX_EVALUATIONS, Observation, SensitivityControl, SensitivityStatus, analyze,
};

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn analytic_power_responses_recover_signed_normalized_sensitivities() {
    let powers = [-5.0_f64, -1.0, 0.0, 0.5, 1.0, 2.0, 8.0];
    let reactions = (0..powers.len())
        .map(|index| format!("r{index}"))
        .collect::<Vec<_>>();
    let baseline = 17.0;
    let report = analyze(
        &reactions,
        Observation::Value(baseline),
        SensitivityControl::default(),
        |index, multiplier| {
            Ok(Observation::Value(
                baseline * multiplier.powf(powers[index]),
            ))
        },
    )
    .unwrap();
    assert_eq!(report.kind, "local_parametric_sensitivity");
    assert_eq!(report.evaluations, 4 * reactions.len());
    for (row, power) in report.rows.iter().zip(powers) {
        assert_eq!(row.status, SensitivityStatus::Converged);
        close(row.sensitivity.unwrap(), power, 0.002);
        assert!(row.relative_change.unwrap() <= 0.05);
    }
    assert_eq!(report.ranking[0], 6);
    assert_eq!(report.ranking[1], 0);
}

#[test]
fn cubic_oracle_retains_both_finite_difference_steps() {
    let report = analyze(
        &ids(&["cubic"]),
        Observation::Value(3.0),
        SensitivityControl::default(),
        |_, factor| Ok(Observation::Value(3.0 * factor.powi(3))),
    )
    .unwrap();
    let row = &report.rows[0];
    close(row.coarse.unwrap(), 3.0 + 0.01_f64.powi(2), 1e-12);
    close(row.fine.unwrap(), 3.0 + 0.005_f64.powi(2), 1e-12);
    assert_eq!(row.sensitivity, row.fine);
}

#[test]
fn changing_quantity_units_does_not_change_the_dimensionless_sensitivity() {
    for scale in [1e-200, 1.0, 1e200] {
        let report = analyze(
            &ids(&["units"]),
            Observation::Value(scale),
            SensitivityControl::default(),
            |_, factor| Ok(Observation::Value(scale / factor)),
        )
        .unwrap();
        assert_eq!(report.rows[0].status, SensitivityStatus::Converged);
        close(
            report.rows[0].sensitivity.unwrap(),
            -1.0 / (1.0 - 0.005_f64.powi(2)),
            1e-11,
        );
    }
}

#[test]
fn every_run_uses_the_original_mechanism_and_selection_index() {
    let mut calls = Vec::new();
    let report = analyze(
        &ids(&["selected-b", "selected-a"]),
        Observation::Value(1.0),
        SensitivityControl::default(),
        |index, factor| {
            calls.push((index, factor));
            Ok(Observation::Value(factor))
        },
    )
    .unwrap();
    assert_eq!(
        calls,
        vec![
            (0, 1.01),
            (0, 0.99),
            (0, 1.005),
            (0, 0.995),
            (1, 1.01),
            (1, 0.99),
            (1, 1.005),
            (1, 0.995),
        ]
    );
    assert_eq!(report.rows[0].reaction_id, "selected-b");
    assert_eq!(report.rows[1].reaction_index, 1);
    assert_eq!(report.ranking, vec![1, 0]);
}

#[test]
fn constant_quantity_has_zero_sensitivity_and_deterministic_ties() {
    let report = analyze(
        &ids(&["z", "a", "m"]),
        Observation::Value(17.0),
        SensitivityControl::default(),
        |_, _| Ok(Observation::Value(17.0)),
    )
    .unwrap();
    assert_eq!(report.ranking, vec![1, 2, 0]);
    for row in &report.rows {
        assert_eq!(row.status, SensitivityStatus::Converged);
        assert_eq!(row.sensitivity, Some(0.0));
        assert_eq!(row.relative_change, Some(0.0));
    }
    assert_eq!(report.rows[1].rank, Some(1));
}

#[test]
fn finite_step_instability_is_not_mislabeled_as_an_ignition_cliff() {
    let report = analyze(
        &ids(&["cusp"]),
        Observation::Value(1.0),
        SensitivityControl::default(),
        |_, factor| {
            let delta = factor - 1.0;
            Ok(Observation::Value(
                1.0 + delta.signum() * delta.abs().sqrt(),
            ))
        },
    )
    .unwrap();
    let row = &report.rows[0];
    assert_eq!(row.status, SensitivityStatus::StepSizeUnstable);
    assert!(row.coarse.is_some() && row.fine.is_some());
    assert!(row.relative_change.unwrap() > 0.05);
    assert!(row.sensitivity.is_none() && row.rank.is_none());
    assert!(report.ranking.is_empty());
}

#[test]
fn successful_ignition_and_censored_runs_explicitly_report_a_cliff() {
    let report = analyze(
        &ids(&["threshold"]),
        Observation::NotIgnited,
        SensitivityControl::default(),
        |_, factor| {
            Ok(if factor > 1.0 {
                Observation::Value(0.1)
            } else {
                Observation::NotIgnited
            })
        },
    )
    .unwrap();
    let row = &report.rows[0];
    assert_eq!(row.status, SensitivityStatus::CliffDiscontinuity);
    assert_eq!(row.status.as_str(), "CLIFF_DISCONTINUITY");
    assert!(row.sensitivity.is_none());
    assert!(row.coarse.is_none() && row.fine.is_none());
    assert_eq!(row.perturbations.len(), 4);
}

#[test]
fn all_successfully_censored_runs_report_no_ignition() {
    let report = analyze(
        &ids(&["slow"]),
        Observation::NotIgnited,
        SensitivityControl::default(),
        |_, _| Ok(Observation::NotIgnited),
    )
    .unwrap();
    assert_eq!(report.rows[0].status, SensitivityStatus::NoIgnition);
    assert!(report.rows[0].sensitivity.is_none());
    assert_eq!(report.evaluations, 4);
}

#[test]
fn solver_failure_takes_precedence_over_an_apparent_ignition_switch() {
    let report = analyze(
        &ids(&["failed"]),
        Observation::Value(0.2),
        SensitivityControl::default(),
        |_, factor| {
            if factor > 1.009 {
                Err(EvaluationFailure::new(
                    "solver-failure",
                    "Newton iteration failed",
                ))
            } else if factor < 1.0 {
                Ok(Observation::NotIgnited)
            } else {
                Ok(Observation::Value(0.1))
            }
        },
    )
    .unwrap();
    let row = &report.rows[0];
    assert_eq!(row.status, SensitivityStatus::EvaluationFailed);
    assert_eq!(
        row.perturbations[0].result.as_ref().unwrap_err().message,
        "Newton iteration failed"
    );
    assert!(report.ranking.is_empty());
}

#[test]
fn a_zero_baseline_does_not_invent_an_epsilon_denominator_or_launch_runs() {
    let report = analyze(
        &ids(&["zero"]),
        Observation::Value(0.0),
        SensitivityControl::default(),
        |_, _| panic!("zero Q must not launch a perturbation"),
    )
    .unwrap();
    assert_eq!(report.evaluations, 0);
    assert_eq!(report.rows[0].status, SensitivityStatus::ZeroObservable);
    assert!(report.rows[0].sensitivity.is_none());
    assert!(report.rows[0].perturbations.is_empty());
}

#[test]
fn a_zero_perturbed_endpoint_withholds_logarithmic_sensitivity() {
    let report = analyze(
        &ids(&["vanishes"]),
        Observation::Value(1.0),
        SensitivityControl::default(),
        |_, factor| Ok(Observation::Value(if factor < 1.0 { 0.0 } else { 1.0 })),
    )
    .unwrap();
    assert_eq!(report.rows[0].status, SensitivityStatus::ZeroObservable);
    assert!(report.rows[0].sensitivity.is_none());
}

#[test]
fn invalid_callback_values_are_failed_evaluations_not_cliffs() {
    for value in [f64::NAN, f64::INFINITY, -0.1] {
        let report = analyze(
            &ids(&["invalid"]),
            Observation::Value(1.0),
            SensitivityControl::default(),
            |_, _| Ok(Observation::Value(value)),
        )
        .unwrap();
        let row = &report.rows[0];
        assert_eq!(row.status, SensitivityStatus::EvaluationFailed);
        assert!(row.perturbations.iter().all(|run| run.result.is_err()));
        assert!(row.sensitivity.is_none());
    }
}

#[test]
fn unrepresentable_normalized_derivative_does_not_escape_as_infinity() {
    let report = analyze(
        &ids(&["scale"]),
        Observation::Value(f64::MIN_POSITIVE),
        SensitivityControl::default(),
        |_, factor| {
            Ok(Observation::Value(if factor > 1.0 {
                f64::MAX
            } else {
                f64::MIN_POSITIVE
            }))
        },
    )
    .unwrap();
    let row = &report.rows[0];
    assert_eq!(row.status, SensitivityStatus::NumericalResolution);
    assert!(row.sensitivity.is_none() && row.coarse.is_none() && row.fine.is_none());
}

#[test]
fn confidence_interval_request_refuses_before_any_evaluation() {
    let control = SensitivityControl {
        as_confidence_interval: true,
        ..Default::default()
    };
    let error = analyze(&ids(&["a"]), Observation::Value(1.0), control, |_, _| {
        panic!("a confidence-interval request must not launch a run")
    })
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL");
}

#[test]
fn resource_and_input_preflight_refuses_before_dispatch() {
    let reactions = ids(&["a", "b"]);
    let error = analyze(
        &reactions,
        Observation::Value(1.0),
        SensitivityControl {
            max_evaluations: 7,
            ..Default::default()
        },
        |_, _| panic!("the entire run budget is checked before dispatch"),
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-GYM-EXCEEDS-MACHINE-LAW");
    for control in [
        SensitivityControl {
            max_evaluations: 0,
            ..Default::default()
        },
        SensitivityControl {
            max_evaluations: MAX_EVALUATIONS + 1,
            ..Default::default()
        },
        SensitivityControl {
            max_wall_s: 0.0,
            ..Default::default()
        },
        SensitivityControl {
            max_wall_s: f64::NAN,
            ..Default::default()
        },
        SensitivityControl {
            max_wall_s: 3600.1,
            ..Default::default()
        },
    ] {
        assert!(
            analyze(&reactions, Observation::Value(1.0), control, |_, _| panic!(
                "invalid budget dispatched a run"
            ))
            .is_err()
        );
    }
    for selection in [
        Vec::new(),
        ids(&["a", "a"]),
        ids(&[""]),
        ids(&["a\nb"]),
        vec!["x".repeat(513)],
        (0..513).map(|i| i.to_string()).collect(),
    ] {
        assert!(
            analyze(
                &selection,
                Observation::Value(1.0),
                SensitivityControl::default(),
                |_, _| panic!("invalid selection dispatched a run")
            )
            .is_err()
        );
    }
    for baseline in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(
            analyze(
                &reactions,
                Observation::Value(baseline),
                SensitivityControl::default(),
                |_, _| panic!("invalid baseline dispatched a run")
            )
            .is_err()
        );
    }
}

#[test]
fn slow_callback_is_charged_to_the_shared_analysis_wall_budget() {
    let mut calls = 0;
    let error = analyze(
        &ids(&["slow"]),
        Observation::Value(1.0),
        SensitivityControl {
            max_wall_s: 0.001,
            ..Default::default()
        },
        |_, _| {
            calls += 1;
            std::thread::sleep(std::time::Duration::from_millis(3));
            Ok(Observation::Value(1.0))
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-GYM-EXCEEDS-MACHINE-LAW");
    assert!(calls <= 1);
}

#[test]
fn json_preserves_errors_and_escaped_identity_without_nonfinite_numbers() {
    let name = "reaction \"quoted\" \\ lambda-λ";
    let message = "solver\nfailed \"here\" \u{0001} λ";
    let mut report = analyze(
        &ids(&[name]),
        Observation::Value(1.0),
        SensitivityControl::default(),
        |_, _| Err(EvaluationFailure::new("upstream-code", message)),
    )
    .unwrap();
    let parsed = mini_json::parse_json(&report.to_json()).unwrap();
    assert_eq!(
        parsed.get("kind").unwrap().as_str(),
        Some("local_parametric_sensitivity")
    );
    assert_eq!(
        parsed.get("statistical_uncertainty").unwrap().as_bool(),
        Some(false)
    );
    let row = &parsed.get("rows").unwrap().as_arr().unwrap()[0];
    assert_eq!(row.get("reaction_id").unwrap().as_str(), Some(name));
    assert_eq!(
        row.get("status").unwrap().as_str(),
        Some("evaluation_failed")
    );
    assert!(matches!(
        row.get("sensitivity"),
        Some(mini_json::JsonValue::Null)
    ));
    let run = &row.get("perturbations").unwrap().as_arr().unwrap()[0];
    assert_eq!(
        run.get("result")
            .unwrap()
            .get("error")
            .unwrap()
            .get("message")
            .unwrap()
            .as_str(),
        Some(message)
    );

    // Public reports are constructible. Defensive serialization still must not
    // create JSON NaN/Infinity tokens if a caller mutates a diagnostic.
    report.elapsed_s = f64::INFINITY;
    let parsed = mini_json::parse_json(&report.to_json()).unwrap();
    assert!(matches!(
        parsed.get("elapsed_s"),
        Some(mini_json::JsonValue::Null)
    ));
}

#[test]
fn json_retains_both_steps_and_undefined_values_as_null() {
    let good = analyze(
        &ids(&["linear"]),
        Observation::Value(1e200),
        SensitivityControl::default(),
        |_, factor| Ok(Observation::Value(1e200 * factor)),
    )
    .unwrap();
    let parsed = mini_json::parse_json(&good.to_json()).unwrap();
    let row = &parsed.get("rows").unwrap().as_arr().unwrap()[0];
    close(
        row.get("sensitivity").unwrap().as_f64().unwrap(),
        1.0,
        1e-11,
    );
    assert!(row.get("coarse").unwrap().as_f64().unwrap().is_finite());
    assert!(row.get("fine").unwrap().as_f64().unwrap().is_finite());
    assert_eq!(row.get("rank").unwrap().as_f64(), Some(1.0));

    let zero = analyze(
        &ids(&["zero"]),
        Observation::Value(0.0),
        SensitivityControl::default(),
        |_, _| unreachable!(),
    )
    .unwrap();
    let parsed = mini_json::parse_json(&zero.to_json()).unwrap();
    let row = &parsed.get("rows").unwrap().as_arr().unwrap()[0];
    for key in ["sensitivity", "coarse", "fine", "relative_change", "rank"] {
        assert!(
            matches!(row.get(key), Some(mini_json::JsonValue::Null)),
            "{key}"
        );
    }
    assert_eq!(row.get("status").unwrap().as_str(), Some("zero_observable"));
}

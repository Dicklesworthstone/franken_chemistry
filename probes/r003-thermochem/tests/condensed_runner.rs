#![forbid(unsafe_code)]

#[path = "../examples/support/condensed_runner.rs"]
mod condensed_runner;
#[path = "../examples/support/mini_json.rs"]
mod mini_json;

use condensed_runner::*;
use std::cell::Cell;

fn controls(method: StiffMethod) -> IntegrationControls {
    IntegrationControls {
        method,
        end_time: 1.0,
        samples: 101,
        rtol: 1e-8,
        atol: vec![1e-11],
        max_step: 0.1,
        max_accepted_steps: 10_000,
        max_rhs_evaluations: 100_000,
        max_wall_seconds: 5.0,
    }
}

#[test]
fn both_owner_solvers_resolve_stiff_manufactured_solution_on_one_history() {
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let mut config = controls(method);
        config.samples = 1001;
        config.atol = vec![1e-11, 1e-11];
        let result = integrate(
            &[1.0, 1.0],
            &config,
            |t, y| Ok(vec![-1000.0 * (y[0] - t.cos()) - t.sin(), -2.0 * y[1]]),
            |_, _| Ok(()),
            &[],
            |_, _| Ok(vec![]),
            || false,
        )
        .unwrap();
        assert_eq!(result.samples.len(), 1001);
        assert!(
            result.stats.accepted_steps < result.samples.len(),
            "retained dense history"
        );
        assert!(result.stats.rhs_evaluations >= result.stats.owner_nfev);
        assert!(result.stats.owner_njev > 0);
        assert_eq!(result.samples.first().unwrap().time, 0.0);
        assert_eq!(result.samples.last().unwrap().time, 1.0);
        for point in &result.samples {
            assert!(
                (point.state[0] - point.time.cos()).abs() < 2e-6,
                "{method:?} at {}",
                point.time
            );
            assert!((point.state[1] - (-2.0 * point.time).exp()).abs() < 2e-6);
        }
    }
}

#[test]
fn dense_event_crossing_is_localized_without_restarting_the_solver() {
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let config = controls(method);
        let result = integrate(
            &[0.0],
            &config,
            |_, _| Ok(vec![1.0]),
            |_, _| Ok(()),
            &[
                EventDirection::Rising,
                EventDirection::Falling,
                EventDirection::Either,
            ],
            |_, y| Ok(vec![y[0] - 0.371_234_567, y[0] - 0.5, y[0]]),
            || false,
        )
        .unwrap();
        assert_eq!(
            result.events.len(),
            1,
            "direction filters and initial zeros"
        );
        assert_eq!(result.events[0].event_index, 0);
        assert!((result.events[0].time - 0.371_234_567).abs() <= 2e-9);
    }
}

#[test]
fn evaluation_cap_stops_inside_owner_initialization_and_jacobian_callbacks() {
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let mut config = controls(method);
        config.max_rhs_evaluations = 2;
        let calls = Cell::new(0);
        let error = integrate(
            &[1.0],
            &config,
            |_, y| {
                calls.set(calls.get() + 1);
                Ok(vec![-y[0]])
            },
            |_, _| Ok(()),
            &[],
            |_, _| Ok(vec![]),
            || false,
        )
        .unwrap_err();
        assert_eq!(error.code, "FCHEM-WK-BUDGET");
        assert_eq!(calls.get(), 2, "no derivative is fabricated after the cap");
    }
}

#[test]
fn cancellation_inside_callbacks_is_typed_and_immediate() {
    for method in [StiffMethod::Bdf, StiffMethod::Radau] {
        let calls = Cell::new(0);
        let error = integrate(
            &[1.0],
            &controls(method),
            |_, y| {
                calls.set(calls.get() + 1);
                Ok(vec![-y[0]])
            },
            |_, _| Ok(()),
            &[],
            |_, _| Ok(vec![]),
            || calls.get() >= 3,
        )
        .unwrap_err();
        assert_eq!(error.code, "FCHEM-WK-CANCELLED");
        assert_eq!(calls.get(), 3);
    }
}

#[test]
fn model_errors_keep_their_code_inside_newton_callbacks() {
    let calls = Cell::new(0);
    let error = integrate(
        &[1.0],
        &controls(StiffMethod::Bdf),
        |_, y| {
            calls.set(calls.get() + 1);
            if calls.get() == 4 {
                Err(IntegrationError {
                    code: "FCHEM-CLM-OUT-OF-REGIME",
                    what: "test domain".into(),
                    fix: "change test domain",
                })
            } else {
                Ok(vec![-y[0]])
            }
        },
        |_, _| Ok(()),
        &[],
        |_, _| Ok(vec![]),
        || false,
    )
    .unwrap_err();
    assert_eq!(calls.get(), 4);
    assert_eq!(error.code, "FCHEM-CLM-OUT-OF-REGIME");
}

#[test]
fn unrelated_programmer_panics_are_not_misreported_as_numerical_failures() {
    let panic = std::panic::catch_unwind(|| {
        integrate(
            &[1.0],
            &controls(StiffMethod::Bdf),
            |_, _| panic!("unrelated test panic"),
            |_, _| Ok(()),
            &[],
            |_, _| Ok(vec![]),
            || false,
        )
    })
    .expect_err("the adapter must resume unrelated panics");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"unrelated test panic"));
}

#[test]
fn nonfinite_derivatives_and_invalid_controls_fail_closed() {
    let error = integrate(
        &[1.0],
        &controls(StiffMethod::Bdf),
        |_, _| Ok(vec![f64::NAN]),
        |_, _| Ok(()),
        &[],
        |_, _| Ok(vec![]),
        || false,
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-NUM-NONFINITE");
    let mut config = controls(StiffMethod::Bdf);
    config.samples = MAX_SAMPLES + 1;
    let error = integrate(
        &[1.0],
        &config,
        |_, _| panic!("must validate before evaluating"),
        |_, _| Ok(()),
        &[],
        |_, _| Ok(vec![]),
        || false,
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-IO-INVALID-SPEC");
}

#[test]
fn accepted_step_and_wall_limits_are_distinct_from_physical_completion() {
    let mut config = controls(StiffMethod::Radau);
    config.max_accepted_steps = 1;
    let error = integrate(
        &[1.0],
        &config,
        |_, y| Ok(vec![-y[0]]),
        |_, _| Ok(()),
        &[],
        |_, _| Ok(vec![]),
        || false,
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-WK-BUDGET");
    assert!(error.what.contains("accepted-step"));
    config.max_wall_seconds = 1e-100;
    let error = integrate(
        &[1.0],
        &config,
        |_, _| panic!("expired before rhs"),
        |_, _| Ok(()),
        &[],
        |_, _| Ok(vec![]),
        || false,
    )
    .unwrap_err();
    assert_eq!(error.code, "FCHEM-WK-BUDGET");
    assert!(error.what.contains("wall-time"));
}

#[test]
fn numerical_identity_binds_owner_and_event_protocol() {
    let json = mini_json::parse_json(&controls(StiffMethod::Bdf).canonical_json()).unwrap();
    assert_eq!(
        json.get("owner_revision")
            .and_then(mini_json::JsonValue::as_str),
        Some(FRANKENSCIPY_REV)
    );
    assert_eq!(
        json.get("maximum_recorded_events")
            .and_then(mini_json::JsonValue::as_f64),
        Some(4096.0)
    );
}

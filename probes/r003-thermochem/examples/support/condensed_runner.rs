//! Bounded, off-graph adapter for the pinned fsci-integrate stiff solvers.
//!
//! Numerical stepping, Newton iterations, Jacobians and dense polynomials belong
//! to fsci-integrate. This adapter owns job limits, sampling and nonterminal
//! event observation. A single solver retains its history for the entire run.
#![forbid(unsafe_code)]

use fsci_integrate::{
    BdfSolver, BdfSolverConfig, OdeSolverState, RadauSolver, RadauSolverConfig, StepFailure,
    ToleranceValue,
};
use fsci_runtime::RuntimeMode;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::time::Instant;

pub const MAX_SAMPLES: usize = 20_001;
pub const FRANKENSCIPY_REV: &str = "44c93c16bd84d52537acf47c56c698d46f344635";
pub const MAX_DIMENSION: usize = 32;
pub const MAX_RECORDED_EVENTS: usize = 4096;
pub const EVENT_ABSOLUTE_TIME_TOLERANCE: f64 = 1e-10;

pub fn event_time_tolerance(time: f64) -> f64 {
    EVENT_ABSOLUTE_TIME_TOLERANCE + 64.0 * f64::EPSILON * time.abs()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StiffMethod {
    Bdf,
    Radau,
}

impl StiffMethod {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bdf => "BDF",
            Self::Radau => "Radau",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegrationControls {
    pub method: StiffMethod,
    /// Model time: seconds for cure, dimensionless tau for the Oregonator.
    pub end_time: f64,
    /// Uniform dense-output samples, including both endpoints.
    pub samples: usize,
    pub rtol: f64,
    pub atol: Vec<f64>,
    pub max_step: f64,
    pub max_accepted_steps: usize,
    /// Counts every actual callback, including finite-difference Jacobians.
    pub max_rhs_evaluations: usize,
    pub max_wall_seconds: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegrationError {
    pub code: &'static str,
    pub what: String,
    pub fix: &'static str,
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} {}", self.code, self.what, self.fix)
    }
}

impl std::error::Error for IntegrationError {}

fn invalid(what: impl Into<String>) -> IntegrationError {
    IntegrationError {
        code: "FCHEM-IO-INVALID-SPEC",
        what: what.into(),
        fix: "Use finite, positive integration controls within the declared bounded domain.",
    }
}

fn numerical(what: impl Into<String>) -> IntegrationError {
    IntegrationError {
        code: "FCHEM-NUM-SOLVER-FAILURE",
        what: what.into(),
        fix: "Inspect the model domain and repeat with a smaller maximum step or another stiff solver.",
    }
}

fn budget_error(what: impl Into<String>) -> IntegrationError {
    IntegrationError {
        code: "FCHEM-WK-BUDGET",
        what: what.into(),
        fix: "Shorten the requested trajectory or reduce its resolution within the job budget.",
    }
}

impl IntegrationControls {
    pub fn canonical_json(&self) -> String {
        let atol = self
            .atol
            .iter()
            .map(|value| format!("{value:.17e}"))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            concat!(
                "{{\"method\":\"{}\",\"end_time\":{:.17e},\"samples\":{},\"rtol\":{:.17e},\"atol\":[{}],",
                "\"max_step\":{:.17e},\"max_accepted_steps\":{},\"max_rhs_evaluations\":{},\"max_wall_seconds\":{:.17e},",
                "\"owner\":\"fsci-integrate\",\"owner_revision\":\"{}\",\"runtime_mode\":\"Hardened\",",
                "\"bdf_max_order\":5,\"first_step\":\"owner-selected\",",
                "\"maximum_recorded_events\":4096,\"event_absolute_time_tolerance\":1e-10,",
                "\"event_relative_epsilon_multiplier\":64,\"sampling\":\"retained-owner-dense-output\"}}"
            ),
            self.method.name(),
            self.end_time,
            self.samples,
            self.rtol,
            atol,
            self.max_step,
            self.max_accepted_steps,
            self.max_rhs_evaluations,
            self.max_wall_seconds,
            FRANKENSCIPY_REV
        )
    }

    pub fn validate(&self, dimension: usize) -> Result<(), IntegrationError> {
        if dimension == 0 || dimension > MAX_DIMENSION {
            return Err(invalid("State dimension must lie in 1..=32."));
        }
        if !self.end_time.is_finite() || self.end_time <= 0.0 {
            return Err(invalid("End time must be finite and positive."));
        }
        if !(3..=MAX_SAMPLES).contains(&self.samples) {
            return Err(invalid("Sample count must lie in 3..=20001."));
        }
        if !self.rtol.is_finite() || !(1e-12..=1e-3).contains(&self.rtol) {
            return Err(invalid("Relative tolerance must lie in 1e-12..=1e-3."));
        }
        if self.atol.len() != dimension || self.atol.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err(invalid(
                "Supply one finite positive absolute tolerance per state variable.",
            ));
        }
        if !self.max_step.is_finite() || self.max_step <= 0.0 {
            return Err(invalid("Maximum step must be finite and positive."));
        }
        if !(1..=1_000_000).contains(&self.max_accepted_steps)
            || !(1..=5_000_000).contains(&self.max_rhs_evaluations)
            || !self.max_wall_seconds.is_finite()
            || !(f64::MIN_POSITIVE..=3600.0).contains(&self.max_wall_seconds)
        {
            return Err(invalid(
                "Step, evaluation and wall-time budgets exceed the bounded runner limits.",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub time: f64,
    pub state: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventDirection {
    Rising,
    Falling,
    Either,
}

impl EventDirection {
    fn crossed(self, previous: f64, current: f64) -> bool {
        let rising = previous < 0.0 && current >= 0.0;
        let falling = previous > 0.0 && current <= 0.0;
        match self {
            Self::Rising => rising,
            Self::Falling => falling,
            Self::Either => rising || falling,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocatedEvent {
    pub event_index: usize,
    pub time: f64,
    pub state: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegrationStats {
    pub accepted_steps: usize,
    pub rhs_evaluations: usize,
    pub owner_nfev: usize,
    pub owner_njev: usize,
    pub owner_nlu: usize,
    pub elapsed_seconds: f64,
    pub maximum_accepted_step: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntegrationResult {
    pub samples: Vec<Sample>,
    pub events: Vec<LocatedEvent>,
    pub stats: IntegrationStats,
}

struct Budget<'a, C> {
    controls: &'a IntegrationControls,
    start: Instant,
    cancelled: RefCell<C>,
    rhs_evaluations: Cell<usize>,
}

impl<C: FnMut() -> bool> Budget<'_, C> {
    fn check(&self) -> Result<(), IntegrationError> {
        if (self.cancelled.borrow_mut())() {
            return Err(IntegrationError {
                code: "FCHEM-WK-CANCELLED",
                what: "The condensed-phase integration was cancelled.".into(),
                fix: "Start a new bounded run when the requested job is ready to continue.",
            });
        }
        if self.start.elapsed().as_secs_f64() >= self.controls.max_wall_seconds {
            return Err(budget_error(
                "The condensed-phase integration reached its wall-time limit.",
            ));
        }
        Ok(())
    }

    fn before_rhs(&self) -> Result<(), IntegrationError> {
        self.check()?;
        let evaluations = self.rhs_evaluations.get();
        if evaluations >= self.controls.max_rhs_evaluations {
            return Err(budget_error(
                "The condensed-phase integration reached its RHS-evaluation limit.",
            ));
        }
        self.rhs_evaluations.set(evaluations + 1);
        Ok(())
    }
}

// The upstream callback cannot return Result. Unwinding this private token lets
// a cancelled/failed callback leave a Newton solve immediately, without giving
// the solver fabricated derivatives. resume_unwind bypasses the panic hook.
// Only our token is caught; unrelated panics retain their normal semantics.
struct CallbackAbort(IntegrationError);

fn callback_abort(error: IntegrationError) -> ! {
    resume_unwind(Box::new(CallbackAbort(error)))
}

enum Stepper {
    Bdf(BdfSolver),
    Radau(RadauSolver),
}

impl Stepper {
    fn new<F: FnMut(f64, &[f64]) -> Vec<f64>>(
        rhs: &mut F,
        initial: &[f64],
        controls: &IntegrationControls,
    ) -> Result<Self, IntegrationError> {
        match controls.method {
            StiffMethod::Bdf => BdfSolver::new(
                rhs,
                BdfSolverConfig {
                    t0: 0.0,
                    y0: initial,
                    t_bound: controls.end_time,
                    rtol: controls.rtol,
                    atol: ToleranceValue::Vector(controls.atol.clone()),
                    max_step: controls.max_step,
                    first_step: None,
                    mode: RuntimeMode::Hardened,
                    max_order: 5,
                },
            )
            .map(Self::Bdf),
            StiffMethod::Radau => RadauSolver::new(
                rhs,
                RadauSolverConfig {
                    t0: 0.0,
                    y0: initial,
                    t_bound: controls.end_time,
                    rtol: controls.rtol,
                    atol: ToleranceValue::Vector(controls.atol.clone()),
                    max_step: controls.max_step,
                    first_step: None,
                    mode: RuntimeMode::Hardened,
                },
            )
            .map(Self::Radau),
        }
        .map_err(|err| numerical(format!("Stiff solver initialization failed: {err:?}.")))
    }

    fn time(&self) -> f64 {
        match self {
            Self::Bdf(s) => s.t(),
            Self::Radau(s) => s.t(),
        }
    }

    fn state(&self) -> &[f64] {
        match self {
            Self::Bdf(s) => s.y(),
            Self::Radau(s) => s.y(),
        }
    }

    fn status(&self) -> OdeSolverState {
        match self {
            Self::Bdf(s) => s.state(),
            Self::Radau(s) => s.state(),
        }
    }

    fn dense(&self, time: f64) -> Result<Vec<f64>, IntegrationError> {
        let (previous, state) = match self {
            Self::Bdf(s) => (s.t_old(), s.dense_output_at(time)),
            Self::Radau(s) => (s.t_old(), s.dense_output_at(time)),
        };
        if previous.is_none_or(|left| time < left) || time > self.time() {
            return Err(numerical(
                "Dense output was requested outside the current accepted step.",
            ));
        }
        state.ok_or_else(|| {
            numerical("The stiff solver did not supply dense output for an accepted step.")
        })
    }

    fn step<F: FnMut(f64, &[f64]) -> Vec<f64>>(&mut self, rhs: &mut F) -> Result<(), StepFailure> {
        match self {
            Self::Bdf(s) => s.step_with(rhs).map(|_| ()),
            Self::Radau(s) => s.step_with(rhs).map(|_| ()),
        }
    }

    fn counters(&self) -> (usize, usize, usize) {
        match self {
            Self::Bdf(s) => (s.nfev(), s.njev(), s.nlu()),
            Self::Radau(s) => (s.nfev(), s.njev(), s.nlu()),
        }
    }
}

fn validate_finite(state: &[f64], dimension: usize) -> Result<(), IntegrationError> {
    if state.len() != dimension || state.iter().any(|v| !v.is_finite()) {
        return Err(IntegrationError {
            code: "FCHEM-NUM-NONFINITE",
            what: "The model or solver produced a non-finite or incorrectly sized state vector."
                .into(),
            fix: "Check the input state and rate-law domain; this trajectory is not a physical result.",
        });
    }
    Ok(())
}

fn checked_events<E>(
    events: &mut E,
    time: f64,
    state: &[f64],
    count: usize,
) -> Result<Vec<f64>, IntegrationError>
where
    E: FnMut(f64, &[f64]) -> Result<Vec<f64>, IntegrationError>,
{
    let values = events(time, state)?;
    if values.len() != count || values.iter().any(|v| !v.is_finite()) {
        return Err(numerical(
            "An event callback returned a non-finite or incorrectly sized event vector.",
        ));
    }
    Ok(values)
}

/// Integrate a small condensed-phase system with a single retained owner solver.
///
/// All events are nonterminal, with direction filters and dense-output bisection.
/// A zero at the initial state is not a crossing. At most one zero per event per
/// accepted step can be found: callers must resolve fast features with max_step
/// and independently check refinement. Event-time tolerance is root localization
/// precision, not an error bound on the numerical trajectory.
#[allow(clippy::too_many_arguments)]
pub fn integrate<F, V, E, C>(
    initial: &[f64],
    controls: &IntegrationControls,
    mut rhs: F,
    mut validate_state: V,
    event_directions: &[EventDirection],
    mut event_values: E,
    cancelled: C,
) -> Result<IntegrationResult, IntegrationError>
where
    F: FnMut(f64, &[f64]) -> Result<Vec<f64>, IntegrationError>,
    V: FnMut(f64, &[f64]) -> Result<(), IntegrationError>,
    E: FnMut(f64, &[f64]) -> Result<Vec<f64>, IntegrationError>,
    C: FnMut() -> bool,
{
    if cfg!(panic = "abort") {
        return Err(IntegrationError {
            code: "FCHEM-WK-UNSUPPORTED",
            what: "This bounded callback adapter requires an unwind-enabled Rust build.".into(),
            fix: "Build with panic=unwind so typed cancellation can leave owner Newton/Jacobian callbacks.",
        });
    }
    controls.validate(initial.len())?;
    validate_finite(initial, initial.len())?;
    if event_directions.len() > 16 {
        return Err(invalid(
            "At most sixteen nonterminal event functions are supported.",
        ));
    }
    let budget = Budget {
        controls,
        start: Instant::now(),
        cancelled: RefCell::new(cancelled),
        rhs_evaluations: Cell::new(0),
    };
    budget.check()?;
    validate_state(0.0, initial)?;
    let mut previous_events =
        checked_events(&mut event_values, 0.0, initial, event_directions.len())?;
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut checked_rhs = |time: f64, state: &[f64]| -> Vec<f64> {
            let derivative = budget
                .before_rhs()
                .and_then(|_| validate_finite(state, initial.len()))
                .and_then(|_| rhs(time, state))
                .and_then(|derivative| {
                    validate_finite(&derivative, initial.len())?;
                    Ok(derivative)
                });
            match derivative {
                Ok(value) => value,
                Err(error) => callback_abort(error),
            }
        };
        let mut solver = Stepper::new(&mut checked_rhs, initial, controls)?;
        let mut samples = Vec::with_capacity(controls.samples);
        samples.push(Sample {
            time: 0.0,
            state: initial.to_vec(),
        });
        let mut events = Vec::new();
        let mut accepted_steps = 0;
        let mut maximum_accepted_step: f64 = 0.0;
        while solver.status() == OdeSolverState::Running {
            budget.check()?;
            if accepted_steps >= controls.max_accepted_steps {
                return Err(budget_error(
                    "The condensed-phase integration reached its accepted-step limit.",
                ));
            }
            let previous_time = solver.time();
            solver.step(&mut checked_rhs).map_err(|err| {
                numerical(format!(
                    "{} stopped at t={previous_time:e}: {err:?}.",
                    controls.method.name()
                ))
            })?;
            let time = solver.time();
            if !time.is_finite() || time <= previous_time || time > controls.end_time {
                return Err(numerical(
                    "The stiff solver failed to advance within the requested interval.",
                ));
            }
            accepted_steps += 1;
            maximum_accepted_step = maximum_accepted_step.max(time - previous_time);
            validate_finite(solver.state(), initial.len())?;
            validate_state(time, solver.state())?;
            let current_events = checked_events(
                &mut event_values,
                time,
                solver.state(),
                event_directions.len(),
            )?;
            for (index, direction) in event_directions.iter().enumerate() {
                if !direction.crossed(previous_events[index], current_events[index]) {
                    continue;
                }
                if events.len() >= MAX_RECORDED_EVENTS {
                    return Err(budget_error(
                        "The condensed-phase integration reached its recorded-event limit.",
                    ));
                }
                let mut left = previous_time;
                let mut right = time;
                let mut left_value = previous_events[index];
                let root = if current_events[index] == 0.0 {
                    time
                } else {
                    for _ in 0..64 {
                        budget.check()?;
                        if right - left <= event_time_tolerance((left + right) * 0.5) {
                            break;
                        }
                        let midpoint = left + (right - left) * 0.5;
                        let state = solver.dense(midpoint)?;
                        validate_finite(&state, initial.len())?;
                        validate_state(midpoint, &state)?;
                        let value = checked_events(
                            &mut event_values,
                            midpoint,
                            &state,
                            event_directions.len(),
                        )?[index];
                        if value == 0.0 {
                            left = midpoint;
                            right = midpoint;
                            break;
                        }
                        if value.is_sign_positive() == left_value.is_sign_positive() {
                            left = midpoint;
                            left_value = value;
                        } else {
                            right = midpoint;
                        }
                    }
                    left + (right - left) * 0.5
                };
                let state = solver.dense(root)?;
                validate_finite(&state, initial.len())?;
                validate_state(root, &state)?;
                events.push(LocatedEvent {
                    event_index: index,
                    time: root,
                    state,
                });
            }
            previous_events = current_events;
            while samples.len() < controls.samples {
                budget.check()?;
                let index = samples.len();
                let sample_time = if index + 1 == controls.samples {
                    controls.end_time
                } else {
                    controls.end_time * (index as f64 / (controls.samples - 1) as f64)
                };
                if sample_time > time {
                    break;
                }
                let state = solver.dense(sample_time)?;
                validate_finite(&state, initial.len())?;
                validate_state(sample_time, &state)?;
                samples.push(Sample {
                    time: sample_time,
                    state,
                });
            }
        }
        budget.check()?;
        if solver.status() != OdeSolverState::Finished
            || solver.time() != controls.end_time
            || samples.len() != controls.samples
        {
            return Err(numerical(
                "The solver did not complete every requested sample; no regime classification is available.",
            ));
        }
        let (owner_nfev, owner_njev, owner_nlu) = solver.counters();
        Ok(IntegrationResult {
            samples,
            events,
            stats: IntegrationStats {
                accepted_steps,
                rhs_evaluations: budget.rhs_evaluations.get(),
                owner_nfev,
                owner_njev,
                owner_nlu,
                elapsed_seconds: budget.start.elapsed().as_secs_f64(),
                maximum_accepted_step,
            },
        })
    }));
    match result {
        Ok(result) => result,
        Err(payload) => match payload.downcast::<CallbackAbort>() {
            Ok(abort) => Err(abort.0),
            Err(payload) => resume_unwind(payload),
        },
    }
}

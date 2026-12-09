//! Three-variable, dimensionless Oregonator demonstration (FW-52.07).
//!
//! This is an off-graph Estimated model. Its nondimensional parameters are an
//! explicit caller-authored toy mechanism, not a calibrated chemical recipe.
//! BDF/Radau and dense polynomials come from the pinned fsci-integrate owner.
#![forbid(unsafe_code)]

use crate::condensed_runner::{
    EventDirection, FRANKENSCIPY_REV, IntegrationControls, IntegrationError, IntegrationResult,
    StiffMethod, event_time_tolerance, integrate,
};
use std::time::Instant;

pub const MAX_WALL_SECONDS: f64 = 20.0;
pub const MAX_RHS_EVALUATIONS: usize = 1_000_000;
pub const MAX_ACCEPTED_STEPS: usize = 100_000;
const STABLE_CYCLE_RELATIVE_SPREAD: f64 = 0.005;

#[derive(Clone, Debug, PartialEq)]
pub struct OregonatorSpec {
    pub f: f64,
    pub epsilon: f64,
    pub epsilon_prime: f64,
    pub q: f64,
    pub end_tau: f64,
    pub samples: usize,
    pub rtol: f64,
    pub atol: f64,
    pub max_step_tau: f64,
    /// None deterministically perturbs x by 1% from the positive fixed point.
    pub initial: Option<[f64; 3]>,
}

impl Default for OregonatorSpec {
    fn default() -> Self {
        Self {
            f: 1.0,
            epsilon: 0.01,
            epsilon_prime: 0.0001,
            q: 0.0008,
            end_tau: 100.0,
            samples: 2001,
            rtol: 1e-7,
            atol: 1e-10,
            max_step_tau: 0.05,
            initial: None,
        }
    }
}

fn invalid(what: impl Into<String>) -> IntegrationError {
    IntegrationError {
        code: "FCHEM-IO-INVALID-SPEC",
        what: what.into(),
        fix: "Supply finite Oregonator parameters and positive bounded integration controls.",
    }
}

impl OregonatorSpec {
    pub fn default_for_f(f: f64) -> Self {
        Self {
            f,
            ..Self::default()
        }
    }

    pub fn controls(&self, method: StiffMethod) -> IntegrationControls {
        IntegrationControls {
            method,
            end_time: self.end_tau,
            samples: self.samples,
            rtol: self.rtol,
            atol: vec![self.atol; 3],
            max_step: self.max_step_tau,
            max_accepted_steps: MAX_ACCEPTED_STEPS,
            max_rhs_evaluations: MAX_RHS_EVALUATIONS,
            max_wall_seconds: MAX_WALL_SECONDS,
        }
    }

    pub fn validate(&self) -> Result<(), IntegrationError> {
        for (name, value, minimum, maximum) in [
            ("f", self.f, 0.01, 10.0),
            ("epsilon", self.epsilon, 1e-6, 1.0),
            ("epsilon_prime", self.epsilon_prime, 1e-8, 1.0),
            ("q", self.q, 1e-8, 0.1),
        ] {
            if !value.is_finite() || value < minimum || value > maximum {
                return Err(invalid(format!(
                    "{name} must lie in {minimum:e}..={maximum:e}."
                )));
            }
        }
        if self.end_tau > 1000.0 {
            return Err(invalid("Dimensionless end_tau must not exceed 1000."));
        }
        if let Some(initial) = self.initial {
            if initial
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0 || *value > 1e4)
            {
                return Err(invalid(
                    "Initial x, y and z must be finite and lie in 0..=10000.",
                ));
            }
        }
        self.controls(StiffMethod::Bdf).validate(3)
    }

    pub fn canonical_json(&self) -> String {
        let initial = self
            .initial
            .map_or_else(|| "null".into(), |y| vector_json(&y));
        format!(
            concat!(
                "{{\"model\":\"oregonator-3v\",\"protocol\":\"dense-events-v1\",\"owner_revision\":\"{}\",",
                "\"f\":{:.17e},\"epsilon\":{:.17e},\"epsilon_prime\":{:.17e},\"q\":{:.17e},",
                "\"end_tau\":{:.17e},\"samples\":{},\"rtol\":{:.17e},\"atol\":{:.17e},",
                "\"max_step_tau\":{:.17e},\"initial\":{},",
                "\"default_initial_rule\":\"positive-equilibrium-x-times-1.01\",",
                "\"max_wall_seconds\":2e1,\"max_rhs_evaluations\":1000000,\"max_accepted_steps\":100000,",
                "\"maximum_recorded_events\":4096,\"event_direction\":\"falling-dx-dtau\",",
                "\"event_absolute_tau_tolerance\":1e-10,\"event_relative_epsilon_multiplier\":64,",
                "\"minimum_stable_cycles\":5,\"stable_cycle_relative_spread\":5e-3}}"
            ),
            FRANKENSCIPY_REV,
            self.f,
            self.epsilon,
            self.epsilon_prime,
            self.q,
            self.end_tau,
            self.samples,
            self.rtol,
            self.atol,
            self.max_step_tau,
            initial
        )
    }

    /// Positive nonzero equilibrium, evaluated without subtractive cancellation.
    pub fn steady_state(&self) -> [f64; 3] {
        let b = self.f + self.q - 1.0;
        let c = self.q * (1.0 + self.f);
        let discriminant = (b * b + 4.0 * c).sqrt();
        let x = if b >= 0.0 {
            2.0 * c / (discriminant + b)
        } else {
            0.5 * (discriminant - b)
        };
        [x, self.f * x / (self.q + x), x]
    }

    pub fn initial_state(&self) -> [f64; 3] {
        self.initial.unwrap_or_else(|| {
            let mut initial = self.steady_state();
            initial[0] *= 1.01;
            initial
        })
    }

    pub fn derivative(&self, y: &[f64]) -> [f64; 3] {
        let (x, y, z) = (y[0], y[1], y[2]);
        [
            (self.q * y - x * y + x * (1.0 - x)) / self.epsilon,
            (-self.q * y - x * y + self.f * z) / self.epsilon_prime,
            x - z,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinearStability {
    /// Coefficients of lambda^3 + a1 lambda^2 + a2 lambda + a3.
    pub a1: f64,
    pub a2: f64,
    pub a3: f64,
    pub hurwitz_margin: f64,
    pub stable: bool,
}

pub fn linear_stability(spec: &OregonatorSpec) -> LinearStability {
    let [x, y, _] = spec.steady_state();
    let a = (1.0 - 2.0 * x - y) / spec.epsilon;
    let b = (spec.q - x) / spec.epsilon;
    let c = -y / spec.epsilon_prime;
    let d = -(spec.q + x) / spec.epsilon_prime;
    let e = spec.f / spec.epsilon_prime;
    let a1 = 1.0 - a - d;
    let a2 = a * d - b * c - a - d;
    let a3 = a * d - b * (c + e);
    let hurwitz_margin = a1 * a2 - a3;
    LinearStability {
        a1,
        a2,
        a3,
        hurwitz_margin,
        stable: a1 > 0.0 && a2 > 0.0 && a3 > 0.0 && hurwitz_margin > 0.0,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OscillationDiagnostics {
    /// Observations on a finite numerical trajectory, not a bifurcation proof.
    pub regime: &'static str,
    pub peak_times_tau: Vec<f64>,
    pub stable_cycle_count: usize,
    pub period_tau: Option<f64>,
    pub relative_period_spread: Option<f64>,
    pub relative_peak_spread: Option<f64>,
    pub tail_x_amplitude: f64,
    pub tail_scaled_rhs_max: f64,
    pub steady_state_distance: f64,
    pub linearized_stable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OregonatorReport {
    pub spec: OregonatorSpec,
    pub method: StiffMethod,
    pub initial: [f64; 3],
    pub steady_state: [f64; 3],
    pub integration: IntegrationResult,
    /// Actual remaining controls for this solve; comparisons share one budget.
    pub effective_controls: IntegrationControls,
    pub diagnostics: OscillationDiagnostics,
    pub linear_stability: LinearStability,
}

fn spread(values: &[f64]) -> f64 {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (max - min) / mean.abs().max(1e-30)
}

fn diagnose(spec: &OregonatorSpec, result: &IntegrationResult) -> OscillationDiagnostics {
    let fixed = spec.steady_state();
    let tail = result
        .samples
        .iter()
        .filter(|sample| sample.time >= 0.75 * spec.end_tau);
    let mut tail_x_min = f64::INFINITY;
    let mut tail_x_max = f64::NEG_INFINITY;
    let mut tail_scaled_rhs_max: f64 = 0.0;
    for sample in tail {
        tail_x_min = tail_x_min.min(sample.state[0]);
        tail_x_max = tail_x_max.max(sample.state[0]);
        for (derivative, value) in spec.derivative(&sample.state).iter().zip(&sample.state) {
            tail_scaled_rhs_max = tail_scaled_rhs_max.max(derivative.abs() / (1.0 + value.abs()));
        }
    }
    let last = &result
        .samples
        .last()
        .expect("completed trajectory has endpoints")
        .state;
    let steady_state_distance = last
        .iter()
        .zip(fixed)
        .map(|(value, target)| (value - target).abs() / (1.0 + target.abs()))
        .fold(0.0, f64::max);
    let tail_x_amplitude = tail_x_max - tail_x_min;
    let peaks: Vec<_> = result
        .events
        .iter()
        .filter(|event| event.event_index == 0 && event.time >= 0.25 * spec.end_tau)
        .collect();
    let peak_times_tau: Vec<_> = peaks.iter().map(|event| event.time).collect();
    let intervals: Vec<_> = peak_times_tau
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .collect();
    let mut stable_cycle_count = 0;
    let mut period_tau = None;
    let mut relative_period_spread = None;
    let mut relative_peak_spread = None;
    // A suffix check prevents a decaying transient from passing merely because
    // its early extrema happened to have nearly equal spacing.
    if intervals.len() >= 5 && tail_x_amplitude > 1e-4 * (1.0 + fixed[0]) {
        for count in 5..=intervals.len() {
            let periods = &intervals[intervals.len() - count..];
            let heights: Vec<_> = peaks[peaks.len() - count - 1..]
                .iter()
                .map(|p| p.state[0])
                .collect();
            let period_spread = spread(periods);
            let peak_spread = spread(&heights);
            if period_spread > STABLE_CYCLE_RELATIVE_SPREAD
                || peak_spread > STABLE_CYCLE_RELATIVE_SPREAD
            {
                break;
            }
            stable_cycle_count = count;
            period_tau = Some(periods.iter().sum::<f64>() / count as f64);
            relative_period_spread = Some(period_spread);
            relative_peak_spread = Some(peak_spread);
        }
    }
    let linearized_stable = linear_stability(spec).stable;
    let regime = if stable_cycle_count >= 5 {
        "sustained-oscillation-observed"
    } else if tail_x_amplitude <= 1e-5 * (1.0 + fixed[0])
        && tail_scaled_rhs_max <= 1e-5
        && steady_state_distance <= 1e-4
    {
        "steady-state-approach-observed"
    } else {
        "unresolved-finite-trajectory"
    };
    OscillationDiagnostics {
        regime,
        peak_times_tau,
        stable_cycle_count,
        period_tau,
        relative_period_spread,
        relative_peak_spread,
        tail_x_amplitude,
        tail_scaled_rhs_max,
        steady_state_distance,
        linearized_stable,
    }
}

pub fn run<C: FnMut() -> bool>(
    spec: &OregonatorSpec,
    method: StiffMethod,
    cancelled: C,
) -> Result<OregonatorReport, IntegrationError> {
    run_with_controls(spec, &spec.controls(method), cancelled)
}

#[derive(Clone, Debug, PartialEq)]
pub struct OregonatorComparison {
    pub bdf: OregonatorReport,
    pub radau: OregonatorReport,
    pub relative_period_difference: Option<f64>,
    pub normalized_endpoint_difference: f64,
    pub elapsed_seconds: f64,
}

/// Two independent numerical trajectories sharing one wall/cancel/evaluation/
/// step allowance. Agreement is a numerical consistency check, not validation.
pub fn compare<C: FnMut() -> bool>(
    spec: &OregonatorSpec,
    mut cancelled: C,
) -> Result<OregonatorComparison, IntegrationError> {
    let start = Instant::now();
    let bdf = run(spec, StiffMethod::Bdf, &mut cancelled)?;
    let spent_evaluations = bdf.integration.stats.rhs_evaluations;
    let spent_steps = bdf.integration.stats.accepted_steps;
    if spent_evaluations >= MAX_RHS_EVALUATIONS || spent_steps >= MAX_ACCEPTED_STEPS {
        return Err(IntegrationError {
            code: "FCHEM-WK-BUDGET",
            what: "The BDF trajectory exhausted the shared comparison budget.".into(),
            fix: "Shorten the comparison interval or reduce the numerical work within the declared limits.",
        });
    }
    // The remaining work caps are enforced inside every Radau RHS callback.
    // run_with_controls retains the same scientific model and samples as run.
    let mut controls = spec.controls(StiffMethod::Radau);
    controls.max_rhs_evaluations -= spent_evaluations;
    controls.max_accepted_steps -= spent_steps;
    controls.max_wall_seconds -= start.elapsed().as_secs_f64();
    if controls.max_wall_seconds <= 0.0 {
        return Err(IntegrationError {
            code: "FCHEM-WK-BUDGET",
            what: "The shared cross-solver wall budget is exhausted.".into(),
            fix: "Shorten the requested interval and repeat within the declared job budget.",
        });
    }
    let radau = run_with_controls(spec, &controls, &mut cancelled)?;
    let left = &bdf.integration.samples.last().unwrap().state;
    let right = &radau.integration.samples.last().unwrap().state;
    let normalized_endpoint_difference = left
        .iter()
        .zip(right)
        .map(|(a, b)| (a - b).abs() / (1.0 + a.abs().max(b.abs())))
        .fold(0.0, f64::max);
    let relative_period_difference =
        match (bdf.diagnostics.period_tau, radau.diagnostics.period_tau) {
            (Some(a), Some(b)) => {
                let difference = (a - b).abs() / a.abs().max(b.abs());
                if difference > 0.005 {
                    return Err(comparison_error(
                        "BDF/Radau periods differ by more than 0.5%.",
                    ));
                }
                Some(difference)
            }
            (None, None)
                if bdf.diagnostics.regime == "steady-state-approach-observed"
                    && radau.diagnostics.regime == "steady-state-approach-observed" =>
            {
                if normalized_endpoint_difference > (20.0 * spec.atol + 20.0 * spec.rtol).max(1e-8)
                {
                    return Err(comparison_error(
                        "BDF/Radau steady endpoints exceed the declared tolerance comparison.",
                    ));
                }
                None
            }
            _ => {
                return Err(comparison_error(
                    "The trajectories do not agree on a resolved finite-trajectory regime.",
                ));
            }
        };
    Ok(OregonatorComparison {
        bdf,
        radau,
        relative_period_difference,
        normalized_endpoint_difference,
        elapsed_seconds: start.elapsed().as_secs_f64(),
    })
}

fn comparison_error(what: impl Into<String>) -> IntegrationError {
    IntegrationError {
        code: "FCHEM-NUM-CROSS-SOLVER",
        what: what.into(),
        fix: "Inspect both numerical methods with a longer observation interval or tighter tolerances; regime remains unresolved.",
    }
}

fn run_with_controls<C: FnMut() -> bool>(
    spec: &OregonatorSpec,
    controls: &IntegrationControls,
    cancelled: C,
) -> Result<OregonatorReport, IntegrationError> {
    // Kept private so public callers cannot silently change the canonical job
    // limits. Only comparison passes its remaining resource allowance here.
    spec.validate()?;
    let initial = spec.initial_state();
    let integration = integrate(
        &initial,
        controls,
        |_time, state| Ok(spec.derivative(state).to_vec()),
        |time, state| {
            if state.iter().any(|value| *value < 0.0 || *value > 1e6) {
                return Err(IntegrationError {
                    code: "FCHEM-CLM-OUT-OF-REGIME",
                    what: format!(
                        "Oregonator left its finite nonnegative state domain at tau={time:e}."
                    ),
                    fix: "Reduce the maximum step or tighten tolerances; no state clipping is performed.",
                });
            }
            Ok(())
        },
        &[EventDirection::Falling],
        |_time, state| Ok(vec![spec.derivative(state)[0]]),
        cancelled,
    )?;
    let diagnostics = diagnose(spec, &integration);
    Ok(OregonatorReport {
        spec: spec.clone(),
        method: controls.method,
        initial,
        steady_state: spec.steady_state(),
        integration,
        diagnostics,
        effective_controls: controls.clone(),
        linear_stability: linear_stability(spec),
    })
}

fn vector_json(values: &[f64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("{value:.17e}"))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn optional_number(value: Option<f64>) -> String {
    value.map_or_else(|| "null".into(), |value| format!("{value:.17e}"))
}

impl OregonatorReport {
    pub fn to_json(&self) -> String {
        let d = &self.diagnostics;
        let s = &self.integration.stats;
        let l = &self.linear_stability;
        let history = self
            .integration
            .samples
            .iter()
            .map(|p| {
                format!(
                    "{{\"tau\":{:.17e},\"x\":{:.17e},\"y\":{:.17e},\"z\":{:.17e}}}",
                    p.time, p.state[0], p.state[1], p.state[2]
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            concat!(
                "{{\"schema\":\"fchem.oregonator.v1\",\"claim_tier\":\"Estimated\",\"admitted\":false,\"grants\":[],",
                "\"spec\":{},\"method\":\"{}\",\"effective_controls\":{},\"time_coordinate\":\"dimensionless-tau\",",
                "\"initial_xyz\":{},\"positive_steady_state_xyz\":{},",
                "\"equations\":[\"epsilon*x'=q*y-x*y+x*(1-x)\",\"epsilon_prime*y'=-q*y-x*y+f*z\",\"z'=x-z\"],",
                "\"diagnostics\":{{\"regime\":\"{}\",\"stable_cycle_count\":{},\"period_tau\":{},",
                "\"relative_period_spread\":{},\"relative_peak_spread\":{},\"peak_times_tau\":{},",
                "\"tail_x_amplitude\":{:.17e},\"tail_scaled_rhs_max\":{:.17e},\"steady_state_distance\":{:.17e},",
                "\"linearized_stable\":{},\"event_time_localization_tolerance_tau\":{:.17e}}},",
                "\"linear_stability\":{{\"a1\":{:.17e},\"a2\":{:.17e},\"a3\":{:.17e},\"hurwitz_margin\":{:.17e},\"stable\":{}}},",
                "\"integration\":{{\"accepted_steps\":{},\"rhs_evaluations\":{},\"owner_nfev\":{},\"owner_njev\":{},\"owner_nlu\":{},",
                "\"elapsed_seconds\":{:.17e},\"maximum_accepted_step_tau\":{:.17e}}},",
                "\"trajectory\":{{\"sample_count\":{},\"samples\":[{}]}},",
                "\"limitations\":[\"Finite trajectories and local linear stability do not prove a Hopf bifurcation or a global limit cycle.\",",
                "\"Event localization tolerance is not trajectory accuracy; more than one crossing inside an accepted step can be missed.\",",
                "\"This nondimensional toy model supplies no measured evidence, calibrated chemical concentrations, or excitation threshold.\"]}}"
            ),
            self.spec.canonical_json(),
            self.method.name(),
            self.effective_controls.canonical_json(),
            vector_json(&self.initial),
            vector_json(&self.steady_state),
            d.regime,
            d.stable_cycle_count,
            optional_number(d.period_tau),
            optional_number(d.relative_period_spread),
            optional_number(d.relative_peak_spread),
            vector_json(&d.peak_times_tau),
            d.tail_x_amplitude,
            d.tail_scaled_rhs_max,
            d.steady_state_distance,
            d.linearized_stable,
            event_time_tolerance(self.spec.end_tau),
            l.a1,
            l.a2,
            l.a3,
            l.hurwitz_margin,
            l.stable,
            s.accepted_steps,
            s.rhs_evaluations,
            s.owner_nfev,
            s.owner_njev,
            s.owner_nlu,
            s.elapsed_seconds,
            s.maximum_accepted_step,
            self.integration.samples.len(),
            history
        )
    }
}

impl OregonatorComparison {
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{\"schema\":\"fchem.oregonator-comparison.v1\",\"claim_tier\":\"Estimated\",\"admitted\":false,\"grants\":[],",
                "\"numerical_consistency_only\":true,\"relative_period_difference\":{},\"period_relative_tolerance\":5e-3,",
                "\"normalized_endpoint_difference\":{:.17e},\"elapsed_seconds\":{:.17e},\"bdf\":{},\"radau\":{}}}"
            ),
            optional_number(self.relative_period_difference),
            self.normalized_endpoint_difference,
            self.elapsed_seconds,
            self.bdf.to_json(),
            self.radau.to_json()
        )
    }
}

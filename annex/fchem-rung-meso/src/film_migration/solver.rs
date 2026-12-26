//! Conservative numerical evolution of a nonreacting, finite chain of amounts.
//!
//! This is the numerical layer of the conditional film model. A directed edge
//! exchanges amounts between adjacent nodes; reservoirs are nodes, including an
//! absorbing endpoint whose reverse rate is zero. The generator has zero column
//! sums. It does not supply diffusion semantics, physical sources, partition
//! coefficients, a stable-phase premise, or endpoint admission.
//! The shared core is unit-neutral. Public kg and mol wrappers keep their amounts,
//! absolute tolerances, transfers and reports on one explicitly selected basis;
//! no molecular-weight conversion or second integration algorithm is involved.
//!
//! Crank--Nicolson is solved with a tridiagonal elimination. Each attempted
//! advance compares one full step with two half steps and accepts the latter.
//! Negative right-hand sides or states, excessive estimated local error, and
//! mass/transfer-ledger defects cause bounded step rejection. Nothing is clipped,
//! renormalized, or Richardson-extrapolated. The reported local-error sum is an
//! estimate of temporal discretization error, not a rigorous numerical enclosure
//! and not a bound on spatial or physical model error.

use fchem_elements::{Refusal, RefusalCode, Result};

const MAX_NODES: usize = 258;
const MAX_REFINED_NODES: usize = 514;
const MAX_ATTEMPTS: u32 = 100_000;
const MAX_MASS_BALANCE_TOLERANCE: f64 = 1.0e-12;

/// What helps if the balance does not close. The solver has tried shorter steps before it says so.
pub(crate) const BALANCE_ADVICE: &str = "Raise the balance tolerance if it is below 1e-12. If that is not enough, use fewer cells or a shorter time.";

/// Actionable advice when the attempt budget is exhausted (`fc-bd-001-lvzvy`).
pub(crate) fn attempt_budget_advice(budget_cap: u32) -> String {
    if budget_cap < MAX_ATTEMPTS {
        format!(
            "Use fewer cells, a shorter time, or more tries (up to a {MAX_ATTEMPTS}-attempt budget; this run allowed {budget_cap})."
        )
    } else {
        format!(
            "Use fewer cells or a shorter time; the attempt budget is already at its maximum of {MAX_ATTEMPTS}."
        )
    }
}

pub(crate) fn with_attempt_budget_advice(mut error: Refusal, budget_cap: u32) -> Refusal {
    if error.reason.contains("exhausted")
        && (error.reason.contains("attempts")
            || error.reason.contains("work budget")
            || error.reason.contains("attempt budget"))
    {
        error.next_actions = vec![attempt_budget_advice(budget_cap)];
    }
    error
}

fn refusal(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::NetworkDomain,
        reason,
        "Supply finite nonnegative chain rates and amounts, a bounded time-control budget, and resolvable numerical scales. Reduce the initial/maximum or minimum step as appropriate, or increase the explicitly bounded attempt budget; negative states and mass defects are never repaired by clipping or renormalization.",
    )
}

/// Constant adjacent-node exchange rates in s^-1.
///
/// Edge j has `forward[j]` for j -> j+1 and `reverse[j]` for j+1 -> j.
/// The two arrays have equal length; an empty pair describes one isolated node.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainRates {
    forward_s_inv: Vec<f64>,
    reverse_s_inv: Vec<f64>,
}

impl ChainRates {
    pub fn new(forward: Vec<f64>, reverse: Vec<f64>) -> Result<Self> {
        Self::build(forward, reverse, MAX_NODES)
    }

    pub(super) fn new_refined(forward: Vec<f64>, reverse: Vec<f64>) -> Result<Self> {
        Self::build(forward, reverse, MAX_REFINED_NODES)
    }

    fn build(forward: Vec<f64>, reverse: Vec<f64>, max_nodes: usize) -> Result<Self> {
        if forward.len() != reverse.len() || forward.len() >= max_nodes {
            return Err(refusal(format!(
                "a finite chain requires equal rate-array lengths and 1 to {max_nodes} nodes"
            )));
        }
        if forward
            .iter()
            .chain(&reverse)
            .any(|rate| !rate.is_finite() || *rate < 0.0)
        {
            return Err(refusal(
                "chain rates must be finite and nonnegative; no negative diffusivity or transfer rate is regularized",
            ));
        }
        for node in 0..=forward.len() {
            let left = if node > 0 { reverse[node - 1] } else { 0.0 };
            let right = forward.get(node).copied().unwrap_or(0.0);
            if !(left + right).is_finite() {
                return Err(refusal(format!(
                    "the total departure rate at chain node {node} exceeds the finite numerical domain"
                )));
            }
        }
        Ok(Self {
            forward_s_inv: forward,
            reverse_s_inv: reverse,
        })
    }

    pub fn forward_s_inv(&self) -> &[f64] {
        &self.forward_s_inv
    }
    pub fn reverse_s_inv(&self) -> &[f64] {
        &self.reverse_s_inv
    }
    pub fn node_count(&self) -> usize {
        self.forward_s_inv.len() + 1
    }
}

/// Explicit adaptive time-stepping controls, without a claim of certified error.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeControl {
    initial_step_s: f64,
    max_step_s: f64,
    min_step_s: f64,
    relative_tolerance: f64,
    absolute_tolerance: f64,
    balance_relative_tolerance: f64,
    max_attempts: u32,
}

impl TimeControl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        initial_step_s: f64,
        max_step_s: f64,
        min_step_s: f64,
        relative_tolerance: f64,
        absolute_tolerance: f64,
        balance_relative_tolerance: f64,
        max_attempts: u32,
    ) -> Result<Self> {
        if [
            initial_step_s,
            max_step_s,
            min_step_s,
            relative_tolerance,
            absolute_tolerance,
            balance_relative_tolerance,
        ]
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
            || min_step_s > initial_step_s
            || initial_step_s > max_step_s
            || relative_tolerance > 1.0
            || balance_relative_tolerance > MAX_MASS_BALANCE_TOLERANCE
            || max_attempts == 0
            || max_attempts > MAX_ATTEMPTS
        {
            return Err(refusal(
                "time controls require finite positive values, min_step <= initial_step <= max_step, relative_tolerance <= 1, balance_relative_tolerance <= 1e-12, and 1..=100000 attempts",
            ));
        }
        Ok(Self {
            initial_step_s,
            max_step_s,
            min_step_s,
            relative_tolerance,
            absolute_tolerance,
            balance_relative_tolerance,
            max_attempts,
        })
    }

    pub fn initial_step_s(&self) -> f64 {
        self.initial_step_s
    }
    pub fn max_step_s(&self) -> f64 {
        self.max_step_s
    }
    pub fn min_step_s(&self) -> f64 {
        self.min_step_s
    }
    pub fn relative_tolerance(&self) -> f64 {
        self.relative_tolerance
    }
    pub fn absolute_tolerance_kg(&self) -> f64 {
        self.absolute_tolerance
    }
    pub fn mass_balance_relative_tolerance(&self) -> f64 {
        self.balance_relative_tolerance
    }
    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }
}

/// Approximate chain evolution with the numerical and transfer audits retained.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainEvolution {
    initial_amount: Vec<f64>,
    final_amount: Vec<f64>,
    edge_transfers: Vec<f64>,
    elapsed_s: f64,
    accepted_steps: u32,
    attempted_steps: u32,
    positivity_rejections: u32,
    bounds_rejections: u32,
    error_rejections: u32,
    mass_balance_rejections: u32,
    max_balance_relative_error: f64,
    max_node_balance_relative_error: f64,
    accumulated_local_error_estimate: f64,
    maximum_accepted_step_s: f64,
}

impl ChainEvolution {
    pub fn initial_mass_kg(&self) -> &[f64] {
        &self.initial_amount
    }
    pub fn final_mass_kg(&self) -> &[f64] {
        &self.final_amount
    }
    /// Signed cumulative mass transfer on each edge, positive from j to j+1.
    pub fn edge_transfers_kg(&self) -> &[f64] {
        &self.edge_transfers
    }
    pub fn elapsed_s(&self) -> f64 {
        self.elapsed_s
    }
    /// Accepted advances; each consists of the two accepted CN half steps.
    pub fn accepted_steps(&self) -> u32 {
        self.accepted_steps
    }
    pub fn attempted_steps(&self) -> u32 {
        self.attempted_steps
    }
    pub fn positivity_rejections(&self) -> u32 {
        self.positivity_rejections
    }
    pub fn bounds_rejections(&self) -> u32 {
        self.bounds_rejections
    }
    /// Includes nonfinite trial arithmetic, which is retried at a smaller step.
    pub fn error_rejections(&self) -> u32 {
        self.error_rejections
    }
    pub fn mass_balance_rejections(&self) -> u32 {
        self.mass_balance_rejections
    }
    pub fn rejected_steps(&self) -> u32 {
        self.positivity_rejections
            + self.bounds_rejections
            + self.error_rejections
            + self.mass_balance_rejections
    }
    /// Worst total-mass residual among the states audited in accepted advances.
    pub fn max_mass_balance_relative_error(&self) -> f64 {
        self.max_balance_relative_error
    }
    /// Worst node/edge-ledger residual, divided by the initial total mass.
    pub fn max_node_balance_relative_error(&self) -> f64 {
        self.max_node_balance_relative_error
    }
    /// Sum of accepted-step L1 differences / 3 from CN step doubling.
    ///
    /// This is a local temporal error estimate, not a rigorous total-error bound.
    pub fn accumulated_local_error_estimate_kg(&self) -> f64 {
        self.accumulated_local_error_estimate
    }
    pub fn maximum_accepted_step_s(&self) -> f64 {
        self.maximum_accepted_step_s
    }
}

/// Time controls for molar transport. The absolute tolerance is in mol.
/// The private numeric settings are shared with the kg wrapper; no public
/// mass-labelled control or result is exposed by this molar API.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarTimeControl {
    numeric: TimeControl,
}

impl MolarTimeControl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        initial_step_s: f64,
        max_step_s: f64,
        min_step_s: f64,
        relative_tolerance: f64,
        absolute_tolerance_mol: f64,
        amount_balance_relative_tolerance: f64,
        max_attempts: u32,
    ) -> Result<Self> {
        Ok(Self {
            numeric: TimeControl::new(
                initial_step_s,
                max_step_s,
                min_step_s,
                relative_tolerance,
                absolute_tolerance_mol,
                amount_balance_relative_tolerance,
                max_attempts,
            )?,
        })
    }

    pub fn initial_step_s(&self) -> f64 {
        self.numeric.initial_step_s
    }
    pub fn max_step_s(&self) -> f64 {
        self.numeric.max_step_s
    }
    pub fn min_step_s(&self) -> f64 {
        self.numeric.min_step_s
    }
    pub fn relative_tolerance(&self) -> f64 {
        self.numeric.relative_tolerance
    }
    pub fn absolute_tolerance_mol(&self) -> f64 {
        self.numeric.absolute_tolerance
    }
    pub fn amount_balance_relative_tolerance(&self) -> f64 {
        self.numeric.balance_relative_tolerance
    }
    pub fn max_attempts(&self) -> u32 {
        self.numeric.max_attempts
    }

    pub(crate) fn with_attempts(&self, attempts: u32) -> Result<Self> {
        Self::new(
            self.initial_step_s(),
            self.max_step_s(),
            self.min_step_s(),
            self.relative_tolerance(),
            self.absolute_tolerance_mol(),
            self.amount_balance_relative_tolerance(),
            attempts,
        )
    }

    /// For the run on twice as many cells that only checks the answer. More cells
    /// need smaller first steps and more tries, and the user chose both limits
    /// for the answer.
    pub(super) fn for_comparison(&self) -> Result<Self> {
        Self::new(
            self.initial_step_s(),
            self.max_step_s(),
            self.min_step_s().min(1.0e-12),
            self.relative_tolerance(),
            self.absolute_tolerance_mol(),
            self.amount_balance_relative_tolerance(),
            MAX_ATTEMPTS,
        )
    }
}

/// Numerical chain amounts and transfers in mol, with the same conservative
/// integration and rejection audit as the existing kg entry point.
#[derive(Clone, Debug, PartialEq)]
pub struct MolarChainEvolution {
    numeric: ChainEvolution,
}

impl MolarChainEvolution {
    pub fn initial_amount_mol(&self) -> &[f64] {
        &self.numeric.initial_amount
    }
    pub fn final_amount_mol(&self) -> &[f64] {
        &self.numeric.final_amount
    }
    pub fn edge_transfers_mol(&self) -> &[f64] {
        &self.numeric.edge_transfers
    }
    pub fn elapsed_s(&self) -> f64 {
        self.numeric.elapsed_s
    }
    pub fn accepted_steps(&self) -> u32 {
        self.numeric.accepted_steps
    }
    pub fn attempted_steps(&self) -> u32 {
        self.numeric.attempted_steps
    }
    pub fn positivity_rejections(&self) -> u32 {
        self.numeric.positivity_rejections
    }
    pub fn bounds_rejections(&self) -> u32 {
        self.numeric.bounds_rejections
    }
    pub fn error_rejections(&self) -> u32 {
        self.numeric.error_rejections
    }
    pub fn amount_balance_rejections(&self) -> u32 {
        self.numeric.mass_balance_rejections
    }
    pub fn max_amount_balance_relative_error(&self) -> f64 {
        self.numeric.max_balance_relative_error
    }
    pub fn max_node_balance_relative_error(&self) -> f64 {
        self.numeric.max_node_balance_relative_error
    }
    pub fn accumulated_local_error_estimate_mol(&self) -> f64 {
        self.numeric.accumulated_local_error_estimate
    }
    pub fn maximum_accepted_step_s(&self) -> f64 {
        self.numeric.maximum_accepted_step_s
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    pub(crate) fn add(&mut self, value: f64) {
        let sum = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - sum) + value
        } else {
            (value - sum) + self.sum
        };
        self.sum = sum;
    }

    pub(crate) fn value(self) -> f64 {
        self.sum + self.correction
    }
}

pub(crate) fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut result = CompensatedSum::default();
    for value in values {
        result.add(value);
    }
    result.value()
}

#[derive(Clone, Copy, Debug)]
enum Rejection {
    Positivity,
    UpperBound,
    NonFinite,
    ErrorEstimate,
    MassBalance,
}

impl Rejection {
    fn reason(self) -> &'static str {
        match self {
            Self::Positivity => "a negative CN right-hand side or mass",
            Self::UpperBound => "a declared per-node upper mass bound",
            Self::NonFinite => "nonfinite or unresolved CN arithmetic",
            Self::ErrorEstimate => "the declared local temporal-error tolerance",
            Self::MassBalance => "the declared total-mass or node-transfer balance tolerance",
        }
    }
}

struct Step {
    mass_kg: Vec<f64>,
    edge_transfers: Vec<f64>,
}

/// Solve (I - dt Q/2)m_new = (I + dt Q/2)m_old. Each edge supplies
/// one signed RHS transfer and the same signed old/new trapezoidal ledger flow.
///
/// In a nearly even chain with fast exchange each flow is a small difference of
/// two large products, and every step repeats its rounding error. One refinement
/// solves the same equations for what the nodes are short of, so that masses and
/// flows close to the rounding of the masses and not of those products.
fn cn_step(rates: &ChainRates, old: &[f64], step_s: f64) -> std::result::Result<Step, Rejection> {
    let half_step = step_s * 0.5;
    if half_step <= 0.0 || !half_step.is_finite() {
        return Err(Rejection::NonFinite);
    }
    let n = rates.node_count();
    let mut forward = Vec::with_capacity(n - 1);
    let mut reverse = Vec::with_capacity(n - 1);
    let mut old_transfers = Vec::with_capacity(n - 1);
    let mut diagonal = vec![1.0; n];
    let mut rhs = old.to_vec();
    for edge in 0..n - 1 {
        let f = half_step * rates.forward_s_inv[edge];
        let r = half_step * rates.reverse_s_inv[edge];
        let transfer = f * old[edge] - r * old[edge + 1];
        if !f.is_finite() || !r.is_finite() || !transfer.is_finite() {
            return Err(Rejection::NonFinite);
        }
        forward.push(f);
        reverse.push(r);
        old_transfers.push(transfer);
        diagonal[edge] += f;
        diagonal[edge + 1] += r;
        rhs[edge] -= transfer;
        rhs[edge + 1] += transfer;
    }
    if diagonal.iter().chain(&rhs).any(|x| !x.is_finite()) {
        return Err(Rejection::NonFinite);
    }
    if rhs.iter().any(|x| *x < 0.0) {
        return Err(Rejection::Positivity);
    }
    // The left matrix is a nonsingular M-matrix. Its tridiagonal pivots are
    // positive; all RHS operations in elimination/back substitution add
    // nonnegative contributions when the trial RHS passed the positivity check.
    let mut factors = vec![0.0; n];
    for node in 1..n {
        factors[node] = forward[node - 1] / diagonal[node - 1];
        diagonal[node] -= factors[node] * reverse[node - 1];
        if !diagonal[node].is_finite() || diagonal[node] <= 0.0 {
            return Err(Rejection::NonFinite);
        }
    }
    let solve = |mut right: Vec<f64>| {
        for node in 1..n {
            right[node] += factors[node] * right[node - 1];
        }
        right[n - 1] /= diagonal[n - 1];
        for node in (0..n - 1).rev() {
            right[node] = (right[node] + reverse[node] * right[node + 1]) / diagonal[node];
        }
        right
    };
    let check = |mass: &[f64]| {
        if mass.iter().any(|x| !x.is_finite()) {
            return Err(Rejection::NonFinite);
        }
        if mass.iter().any(|x| *x < 0.0) {
            return Err(Rejection::Positivity);
        }
        Ok(())
    };
    let mut mass = solve(rhs);
    check(&mass)?;
    let mut edge_transfers = Vec::with_capacity(n - 1);
    for edge in 0..n - 1 {
        let transfer =
            old_transfers[edge] + forward[edge] * mass[edge] - reverse[edge] * mass[edge + 1];
        if !transfer.is_finite() {
            return Err(Rejection::NonFinite);
        }
        edge_transfers.push(transfer);
    }
    let shortfall = (0..n).map(|node| {
        let incoming = if node > 0 {
            edge_transfers[node - 1]
        } else {
            0.0
        };
        let outgoing = edge_transfers.get(node).copied().unwrap_or(0.0);
        sum([old[node], -mass[node], incoming, -outgoing])
    });
    let correction = solve(shortfall.collect());
    for (amount, more) in mass.iter_mut().zip(&correction) {
        *amount += more;
    }
    check(&mass)?;
    for (edge, transfer) in edge_transfers.iter_mut().enumerate() {
        *transfer += forward[edge] * correction[edge] - reverse[edge] * correction[edge + 1];
    }
    Ok(Step {
        mass_kg: mass,
        edge_transfers,
    })
}

/// Solve `(I - dt Q) m_new = m_old` (L-stable, unconditionally positive Backward Euler)
/// with one conservative iterative refinement pass so masses and edge transfers close
/// to the rounding of the masses. Used as a positivity-preserving damping fallback when
/// Crank--Nicolson hits a negative right-hand side on a depleting stiff chain (`fc-bd-001-lvzvy`).
fn be_step(rates: &ChainRates, old: &[f64], step_s: f64) -> std::result::Result<Step, Rejection> {
    if step_s <= 0.0 || !step_s.is_finite() {
        return Err(Rejection::NonFinite);
    }
    let n = rates.node_count();
    let mut forward = Vec::with_capacity(n - 1);
    let mut reverse = Vec::with_capacity(n - 1);
    let mut diagonal = vec![1.0; n];
    for edge in 0..n - 1 {
        let f = step_s * rates.forward_s_inv[edge];
        let r = step_s * rates.reverse_s_inv[edge];
        if !f.is_finite() || !r.is_finite() {
            return Err(Rejection::NonFinite);
        }
        forward.push(f);
        reverse.push(r);
        diagonal[edge] += f;
        diagonal[edge + 1] += r;
    }
    if diagonal.iter().any(|x| !x.is_finite()) {
        return Err(Rejection::NonFinite);
    }
    let mut factors = vec![0.0; n];
    for node in 1..n {
        factors[node] = forward[node - 1] / diagonal[node - 1];
        diagonal[node] -= factors[node] * reverse[node - 1];
        if !diagonal[node].is_finite() || diagonal[node] <= 0.0 {
            return Err(Rejection::NonFinite);
        }
    }
    let solve = |mut right: Vec<f64>| {
        for node in 1..n {
            right[node] += factors[node] * right[node - 1];
        }
        right[n - 1] /= diagonal[n - 1];
        for node in (0..n - 1).rev() {
            right[node] = (right[node] + reverse[node] * right[node + 1]) / diagonal[node];
        }
        right
    };
    let check = |mass: &[f64]| {
        if mass.iter().any(|x| !x.is_finite()) {
            return Err(Rejection::NonFinite);
        }
        if mass.iter().any(|x| *x < 0.0) {
            return Err(Rejection::Positivity);
        }
        Ok(())
    };
    let mut mass = solve(old.to_vec());
    check(&mass)?;
    let mut edge_transfers = Vec::with_capacity(n - 1);
    for edge in 0..n - 1 {
        let transfer = forward[edge] * mass[edge] - reverse[edge] * mass[edge + 1];
        if !transfer.is_finite() {
            return Err(Rejection::NonFinite);
        }
        edge_transfers.push(transfer);
    }
    let shortfall = (0..n).map(|node| {
        let incoming = if node > 0 {
            edge_transfers[node - 1]
        } else {
            0.0
        };
        let outgoing = edge_transfers.get(node).copied().unwrap_or(0.0);
        sum([old[node], -mass[node], incoming, -outgoing])
    });
    let correction = solve(shortfall.collect());
    for (amount, more) in mass.iter_mut().zip(&correction) {
        *amount += more;
    }
    check(&mass)?;
    for (edge, transfer) in edge_transfers.iter_mut().enumerate() {
        *transfer += forward[edge] * correction[edge] - reverse[edge] * correction[edge + 1];
        if !transfer.is_finite() {
            return Err(Rejection::NonFinite);
        }
    }
    Ok(Step {
        mass_kg: mass,
        edge_transfers,
    })
}

struct Trial {
    full: Step,
    first_half: Step,
    second_half: Step,
}

fn trial(
    rates: &ChainRates,
    old: &[f64],
    step_s: f64,
    upper_amount: Option<&[f64]>,
) -> std::result::Result<Trial, Rejection> {
    let full = cn_step(rates, old, step_s)?;
    check_upper_bounds(&full.mass_kg, upper_amount)?;
    let first_half = cn_step(rates, old, step_s * 0.5)?;
    check_upper_bounds(&first_half.mass_kg, upper_amount)?;
    let second_half = cn_step(rates, &first_half.mass_kg, step_s * 0.5)?;
    check_upper_bounds(&second_half.mass_kg, upper_amount)?;
    Ok(Trial {
        full,
        first_half,
        second_half,
    })
}

fn trial_be(
    rates: &ChainRates,
    old: &[f64],
    step_s: f64,
    upper_amount: Option<&[f64]>,
) -> std::result::Result<Trial, Rejection> {
    let full = be_step(rates, old, step_s)?;
    check_upper_bounds(&full.mass_kg, upper_amount)?;
    let first_half = be_step(rates, old, step_s * 0.5)?;
    check_upper_bounds(&first_half.mass_kg, upper_amount)?;
    let second_half = be_step(rates, &first_half.mass_kg, step_s * 0.5)?;
    check_upper_bounds(&second_half.mass_kg, upper_amount)?;
    Ok(Trial {
        full,
        first_half,
        second_half,
    })
}

struct EvaluatedTrial {
    final_amount: Vec<f64>,
    transfers: Vec<CompensatedSum>,
    error_ratio: f64,
    local_error: f64,
    max_mass_residual: f64,
    max_node_residual: f64,
}

#[allow(clippy::too_many_arguments)]
fn evaluate_trial(
    rates: &ChainRates,
    initial_amount: &[f64],
    initial_total: f64,
    current_amount: &[f64],
    transfers: &[CompensatedSum],
    candidate: Trial,
    error_divisor: f64,
    control: &TimeControl,
) -> Result<std::result::Result<EvaluatedTrial, Rejection>> {
    let mut error_ratio: f64 = 0.0;
    let mut local_error = CompensatedSum::default();
    for node in 0..rates.node_count() {
        let estimate = (candidate.second_half.mass_kg[node] - candidate.full.mass_kg[node]).abs()
            / error_divisor;
        let scale = current_amount[node].max(candidate.second_half.mass_kg[node]);
        let tolerance = control.absolute_tolerance + control.relative_tolerance * scale;
        if !estimate.is_finite() || !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(refusal(
                "the requested local-error scale exceeds the finite numerical domain",
            ));
        }
        error_ratio = error_ratio.max(estimate / tolerance);
        local_error.add(estimate);
    }
    if !local_error.value().is_finite() {
        return Err(refusal(
            "the local temporal-error estimate exceeds the finite numerical domain",
        ));
    }
    if error_ratio > 1.0 {
        return Ok(Err(Rejection::ErrorEstimate));
    }
    let mut max_mass_residual: f64 = 0.0;
    for mass in [
        &candidate.full.mass_kg,
        &candidate.first_half.mass_kg,
        &candidate.second_half.mass_kg,
    ] {
        let residual = mass_residual(mass, initial_total);
        if !residual.is_finite() {
            max_mass_residual = f64::INFINITY;
            break;
        }
        max_mass_residual = max_mass_residual.max(residual);
    }
    let mut next_transfers = transfers.to_vec();
    for (total, value) in next_transfers
        .iter_mut()
        .zip(&candidate.first_half.edge_transfers)
    {
        total.add(*value);
    }
    let first_node_residual = node_residual(
        &candidate.first_half.mass_kg,
        initial_amount,
        &next_transfers,
        initial_total,
    );
    for (total, value) in next_transfers
        .iter_mut()
        .zip(&candidate.second_half.edge_transfers)
    {
        total.add(*value);
    }
    let max_node_residual = first_node_residual.max(node_residual(
        &candidate.second_half.mass_kg,
        initial_amount,
        &next_transfers,
        initial_total,
    ));
    if max_mass_residual > control.balance_relative_tolerance
        || max_node_residual > control.balance_relative_tolerance
    {
        return Ok(Err(Rejection::MassBalance));
    }
    Ok(Ok(EvaluatedTrial {
        final_amount: candidate.second_half.mass_kg,
        transfers: next_transfers,
        error_ratio,
        local_error: local_error.value(),
        max_mass_residual,
        max_node_residual,
    }))
}

fn check_upper_bounds(
    mass: &[f64],
    upper_amount: Option<&[f64]>,
) -> std::result::Result<(), Rejection> {
    if upper_amount.is_some_and(|bounds| mass.iter().zip(bounds).any(|(m, bound)| m > bound)) {
        return Err(Rejection::UpperBound);
    }
    Ok(())
}

fn mass_residual(mass: &[f64], initial_total: f64) -> f64 {
    (sum(mass.iter().copied()) - initial_total).abs() / initial_total
}

fn node_residual(mass: &[f64], initial: &[f64], flows: &[CompensatedSum], total: f64) -> f64 {
    let mut maximum: f64 = 0.0;
    for node in 0..mass.len() {
        let incoming = if node > 0 {
            flows[node - 1].value() / total
        } else {
            0.0
        };
        let outgoing = flows.get(node).copied().unwrap_or_default().value() / total;
        let residual = sum([
            mass[node] / total,
            -initial[node] / total,
            -incoming,
            outgoing,
        ])
        .abs();
        if !residual.is_finite() {
            return f64::INFINITY;
        }
        maximum = maximum.max(residual);
    }
    maximum
}

fn smaller_step(
    result: &mut ChainEvolution,
    step: f64,
    control: &TimeControl,
    rejection: Rejection,
) -> Result<f64> {
    match rejection {
        Rejection::Positivity => result.positivity_rejections += 1,
        Rejection::UpperBound => result.bounds_rejections += 1,
        Rejection::NonFinite | Rejection::ErrorEstimate => result.error_rejections += 1,
        Rejection::MassBalance => result.mass_balance_rejections += 1,
    }
    let smaller = step * 0.5;
    if smaller < control.min_step_s
        || smaller <= 0.0
        || result.elapsed_s + smaller <= result.elapsed_s
    {
        let mut refused = refusal(format!(
            "chain integration cannot reduce step {step:e} s after {} at elapsed time {:e} s; the declared minimum step is {:e} s",
            rejection.reason(),
            result.elapsed_s,
            control.min_step_s
        ));
        if matches!(rejection, Rejection::MassBalance) {
            refused.next_actions = vec![BALANCE_ADVICE.to_owned()];
        }
        return Err(refused);
    }
    Ok(smaller)
}

/// Evolve a closed amount ledger with constant directed adjacent-node rates.
///
/// The initial amounts and duration must be finite and nonnegative. An absorbing
/// receiver is still part of the closed ledger. The error controller uses the
/// maximum componentwise ratio `abs(two_half - full) / 3 / (atol + rtol*scale)`,
/// with `scale=max(old, two_half)`. Accepted states are the two-half result.
///
/// A final remainder smaller than `min_step_s` may be attempted to reach the
/// requested endpoint, but a failed trial is never subdivided below that limit.
/// Nonnegative RHS checks ensure positivity of that trial; they do not claim a
/// monotone update for every possible initial state at the same large timestep.
pub fn integrate(
    rates: &ChainRates,
    initial_amount: &[f64],
    duration_s: f64,
    control: &TimeControl,
) -> Result<ChainEvolution> {
    integrate_inner(rates, initial_amount, duration_s, control, None)
}

/// Integrate while also enforcing declared per-node upper mass bounds.
///
/// Every full and half-step trial state is checked. An overshoot is rejected and
/// retried at a smaller step; bounds are not imposed by truncating states. This
/// lets the physical wrapper check concentration applicability throughout the
/// numerical trajectory, including large timesteps near equilibrium. Bounds
/// here are floating-point applicability checks, not interval enclosures.
pub fn integrate_with_upper_bounds(
    rates: &ChainRates,
    initial_amount: &[f64],
    duration_s: f64,
    control: &TimeControl,
    upper_amount: &[f64],
) -> Result<ChainEvolution> {
    integrate_bounded(rates, initial_amount, duration_s, control, upper_amount)
}

/// Evolve molar amounts with explicit molar applicability bounds. Every trial
/// uses the same positivity, local-error and conservative-transfer checks.
pub fn integrate_molar_with_upper_bounds(
    rates: &ChainRates,
    initial_amount_mol: &[f64],
    duration_s: f64,
    control: &MolarTimeControl,
    upper_amount_mol: &[f64],
) -> Result<MolarChainEvolution> {
    integrate_bounded(
        rates,
        initial_amount_mol,
        duration_s,
        &control.numeric,
        upper_amount_mol,
    )
    .map(|numeric| MolarChainEvolution { numeric })
}

fn integrate_bounded(
    rates: &ChainRates,
    initial_amount: &[f64],
    duration_s: f64,
    control: &TimeControl,
    upper_amount: &[f64],
) -> Result<ChainEvolution> {
    if upper_amount.len() != rates.node_count()
        || upper_amount.iter().any(|x| !x.is_finite() || *x < 0.0)
        || initial_amount
            .iter()
            .zip(upper_amount)
            .any(|(mass, bound)| mass > bound)
    {
        return Err(refusal(
            "per-node upper amount bounds must be finite, nonnegative, match the chain, and contain every initial amount",
        ));
    }
    integrate_inner(
        rates,
        initial_amount,
        duration_s,
        control,
        Some(upper_amount),
    )
}

// Shared amount-unit-neutral core. Public wrappers select kg or mol for every
// amount, absolute tolerance, upper bound and returned transfer together.
fn integrate_inner(
    rates: &ChainRates,
    initial_amount: &[f64],
    duration_s: f64,
    control: &TimeControl,
    upper_amount: Option<&[f64]>,
) -> Result<ChainEvolution> {
    if initial_amount.len() != rates.node_count()
        || initial_amount.iter().any(|x| !x.is_finite() || *x < 0.0)
        || !duration_s.is_finite()
        || duration_s < 0.0
    {
        return Err(refusal(
            "chain integration requires one finite nonnegative amount per node and a finite nonnegative duration",
        ));
    }
    let initial_total = sum(initial_amount.iter().copied());
    if !initial_total.is_finite() {
        return Err(refusal(
            "the initial total mass exceeds the finite numerical domain",
        ));
    }
    let mut result = ChainEvolution {
        initial_amount: initial_amount.to_vec(),
        final_amount: initial_amount.to_vec(),
        edge_transfers: vec![0.0; rates.node_count() - 1],
        elapsed_s: 0.0,
        accepted_steps: 0,
        attempted_steps: 0,
        positivity_rejections: 0,
        bounds_rejections: 0,
        error_rejections: 0,
        mass_balance_rejections: 0,
        max_balance_relative_error: 0.0,
        max_node_balance_relative_error: 0.0,
        accumulated_local_error_estimate: 0.0,
        maximum_accepted_step_s: 0.0,
    };
    if duration_s == 0.0
        || initial_total == 0.0
        || rates
            .forward_s_inv
            .iter()
            .chain(&rates.reverse_s_inv)
            .all(|rate| *rate == 0.0)
    {
        result.elapsed_s = duration_s;
        return Ok(result);
    }
    let mut transfers = vec![CompensatedSum::default(); rates.node_count() - 1];
    let mut local_error_sum = CompensatedSum::default();
    let mut next_step = control.initial_step_s;
    while result.elapsed_s < duration_s {
        if result.attempted_steps >= control.max_attempts {
            let mut refused = refusal(format!(
                "chain integration exhausted {} attempts at {:e} of {duration_s:e} s ({} accepted, {} rejected)",
                control.max_attempts,
                result.elapsed_s,
                result.accepted_steps,
                result.rejected_steps()
            ));
            refused.next_actions = vec![attempt_budget_advice(control.max_attempts)];
            return Err(refused);
        }
        let remaining = duration_s - result.elapsed_s;
        let step = next_step.min(control.max_step_s).min(remaining);
        if step <= 0.0 || result.elapsed_s + step <= result.elapsed_s {
            return Err(refusal(
                "the requested time increment cannot advance the finite-precision clock",
            ));
        }
        result.attempted_steps += 1;
        let evaluated = match trial(rates, &result.final_amount, step, upper_amount) {
            Ok(candidate) => evaluate_trial(
                rates,
                initial_amount,
                initial_total,
                &result.final_amount,
                &transfers,
                candidate,
                3.0,
                control,
            )?,
            Err(Rejection::Positivity) if step * 0.5 >= control.min_step_s => {
                // Fall back to L-stable two-half-step Backward Euler (order 1, divisor 1.0)
                // when CN hits a negative RHS on a depleting stiff chain; accept only if it
                // passes the same upper-bound, local-error, and mass/node-balance gates.
                match trial_be(rates, &result.final_amount, step, upper_amount) {
                    Ok(candidate) => match evaluate_trial(
                        rates,
                        initial_amount,
                        initial_total,
                        &result.final_amount,
                        &transfers,
                        candidate,
                        1.0,
                        control,
                    )? {
                        Ok(accepted) => Ok(accepted),
                        Err(_) => Err(Rejection::Positivity),
                    },
                    Err(_) => Err(Rejection::Positivity),
                }
            }
            Err(rejection) => Err(rejection),
        };
        let accepted = match evaluated {
            Ok(accepted) => accepted,
            Err(rejection) => {
                next_step = smaller_step(&mut result, step, control, rejection)?;
                continue;
            }
        };
        local_error_sum.add(accepted.local_error);
        if !local_error_sum.value().is_finite() {
            return Err(refusal(
                "the accumulated local temporal-error estimate exceeds the finite numerical domain",
            ));
        }
        transfers = accepted.transfers;
        result.final_amount = accepted.final_amount;
        result.accepted_steps += 1;
        result.maximum_accepted_step_s = result.maximum_accepted_step_s.max(step);
        result.max_balance_relative_error = result
            .max_balance_relative_error
            .max(accepted.max_mass_residual);
        result.max_node_balance_relative_error = result
            .max_node_balance_relative_error
            .max(accepted.max_node_residual);
        // A final subtraction is exact when the clock is close to the endpoint;
        // bind the accepted final remainder to that declared finite endpoint.
        result.elapsed_s = if step == remaining {
            duration_s
        } else {
            result.elapsed_s + step
        };
        // Halving on rejection and at most doubling after a small estimate avoid
        // platform-dependent powers in the adaptive controller.
        next_step = if accepted.error_ratio < 0.125 {
            if step >= control.max_step_s * 0.5 {
                control.max_step_s
            } else {
                step * 2.0
            }
        } else {
            step
        };
    }
    result.edge_transfers = transfers.into_iter().map(CompensatedSum::value).collect();
    result.accumulated_local_error_estimate = local_error_sum.value();
    Ok(result)
}

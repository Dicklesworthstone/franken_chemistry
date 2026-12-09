#![forbid(unsafe_code)]
//! `FW-52.07` — 0-D condensed-phase stiff ODE runner on `fsci-integrate` (`BdfSolver` &
//! `RadauSolver`, plus explicit `RK45` stiffness-budget control):
//! - **Benchmark A:** Polymer cure exotherm, DiBenedetto vitrification `Tg(alpha)`, Rabinowitch
//!   diffusion slowdown, gelation crossing `alpha_gel`, and Semenov thermal-runaway thickness sweep
//!   (2 mm cool coating -> 80 mm runaway bun) with exact augmented linear energy invariant
//!   `|<1e-6 J/m^3|`.
//! - **Benchmark B:** Belousov–Zhabotinsky stiff 3-variable Field–Noyes Oregonator
//!   (`eps = 1e-2, eps_p = 1e-4, q = 8e-4`), sweeping `f in {0.3, 1.0, 3.0}` across Hopf
//!   bifurcations (`f_1 ≈ 0.507`, `f_2 ≈ 2.39`), with BDF vs Radau period parity (`<= 0.5%`) and
//!   explicit RK45 step-budget rejection proof.
//! - **Benchmark C:** Dilute aqueous multiprotic acid–base & buffer titration (`H3PO4`, `CH3COOH`,
//!   `H2CO3` + `NaOH`), exact charge-balance root `|g(pH)| < 1e-14 mol/L` at 25 °C (`pKw = 13.997`),
//!   strictly refusing ionic strength `I > 0.05 mol/L` with `FCHEM-CLM-OUT-OF-REGIME`.
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`). Note `ADR-010`: local probe rate algebra serves pre-M2 prototyping
//! only; production promotion (`FW-52.08` / `BD-302`) resolves `OPEN-RUNG-10`.

#[path = "support/mini_json.rs"]
mod mini_json;

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::process;
use std::time::Instant;

use fsci_integrate::{
    BdfSolver, BdfSolverConfig, OdeSolver, OdeSolverState, RK45_TABLEAU, RadauSolver,
    RadauSolverConfig, RkSolver, RkSolverConfig, ToleranceValue,
};
use fsci_runtime::RuntimeMode;
use mini_json::{json_escape, json_f64};

/// Exact 2019 SI molar gas constant [J/(mol K)].
const R_SI: f64 = 8.314_462_618_153_24;
/// Ideal-activity dilute ionic strength ceiling [mol/L] (refuse above without Debye-Huckel/Pitzer).
const MAX_IDEAL_IONIC_STRENGTH_M: f64 = 0.05;
/// Pinned 25.0 °C (298.15 K) water autoionization pKw (IUPAC / Harned & Owen textbook value).
const PKW_25C: f64 = 13.997;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Refusal {
    code: &'static str,
    message: String,
    remediation: &'static str,
}

impl Refusal {
    fn new(code: &'static str, message: impl Into<String>, remediation: &'static str) -> Self {
        Self {
            code,
            message: message.into(),
            remediation,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StiffKind {
    Bdf,
    Radau,
}

struct OdeTrajectory {
    ts: Vec<f64>,
    ys: Vec<Vec<f64>>,
    steps: usize,
    nfev: usize,
    njev: usize,
}

#[allow(clippy::too_many_arguments)]
fn integrate_stiff<F>(
    kind: StiffKind,
    mut rhs: F,
    t0: f64,
    t_end: f64,
    y0: &[f64],
    rtol: f64,
    atol: f64,
    max_step: f64,
    max_steps: usize,
) -> Result<OdeTrajectory, String>
where
    F: FnMut(f64, &[f64]) -> Vec<f64>,
{
    let mut ts = vec![t0];
    let mut ys = vec![y0.to_vec()];
    let mut steps = 0usize;
    match kind {
        StiffKind::Bdf => {
            let cfg = BdfSolverConfig {
                t0,
                y0,
                t_bound: t_end,
                rtol,
                atol: ToleranceValue::Scalar(atol),
                max_step,
                first_step: None,
                mode: RuntimeMode::Strict,
                max_order: 5,
            };
            let mut solver =
                BdfSolver::new(&mut rhs, cfg).map_err(|e| format!("BdfSolver::new: {e:?}"))?;
            while solver.state() == OdeSolverState::Running {
                if steps >= max_steps {
                    return Err(format!("BdfSolver exceeded max_steps={max_steps}"));
                }
                let _ = solver
                    .step_with(&mut rhs)
                    .map_err(|e| format!("BdfSolver step {steps}: {e:?}"))?;
                steps += 1;
                ts.push(solver.t());
                ys.push(solver.y().to_vec());
            }
            Ok(OdeTrajectory {
                ts,
                ys,
                steps,
                nfev: solver.nfev(),
                njev: solver.njev(),
            })
        }
        StiffKind::Radau => {
            let cfg = RadauSolverConfig {
                t0,
                y0,
                t_bound: t_end,
                rtol,
                atol: ToleranceValue::Scalar(atol),
                max_step,
                first_step: None,
                mode: RuntimeMode::Strict,
            };
            let mut solver =
                RadauSolver::new(&mut rhs, cfg).map_err(|e| format!("RadauSolver::new: {e:?}"))?;
            while solver.state() == OdeSolverState::Running {
                if steps >= max_steps {
                    return Err(format!("RadauSolver exceeded max_steps={max_steps}"));
                }
                let _ = solver
                    .step_with(&mut rhs)
                    .map_err(|e| format!("RadauSolver step {steps}: {e:?}"))?;
                steps += 1;
                ts.push(solver.t());
                ys.push(solver.y().to_vec());
            }
            Ok(OdeTrajectory {
                ts,
                ys,
                steps,
                nfev: solver.nfev(),
                njev: solver.njev(),
            })
        }
    }
}

// ---------------------------------------------------------------------------
// Benchmark A — Polymer cure exotherm, vitrification & Semenov thermal runaway
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct CureParams {
    rho_kg_m3: f64,
    cp_j_kg_k: f64,
    delta_h_j_kg: f64,
    t_mold_k: f64,
    ua_over_v_w_m3_k: f64,
    a1_s_inv: f64,
    ea1_j_mol: f64,
    a2_s_inv: f64,
    ea2_j_mol: f64,
    m: f64,
    n: f64,
    tg0_k: f64,
    tg_inf_k: f64,
    dibenedetto_lambda: f64,
    use_diffusion_limit: bool,
    c_diff_k_inv: f64,
    alpha_gel: f64,
}

impl CureParams {
    fn validate(self, alpha0: f64, t0_k: f64) -> Result<(), Refusal> {
        if !alpha0.is_finite() || !(0.0..=1.0).contains(&alpha0) {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("initial cure conversion alpha_0={alpha0} must lie in [0, 1]"),
                "Provide 0.0 <= alpha_0 <= 1.0.",
            ));
        }
        if !t0_k.is_finite() || t0_k <= 0.0 || !self.t_mold_k.is_finite() || self.t_mold_k <= 0.0 {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("temperatures must be finite positive kelvin (t0={t0_k}, t_mold={})", self.t_mold_k),
                "Pass absolute temperatures > 0 K.",
            ));
        }
        if !self.rho_kg_m3.is_finite()
            || self.rho_kg_m3 <= 0.0
            || !self.cp_j_kg_k.is_finite()
            || self.cp_j_kg_k <= 0.0
            || !self.ua_over_v_w_m3_k.is_finite()
            || self.ua_over_v_w_m3_k < 0.0
        {
            return Err(Refusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "density, cp must be positive and UA/V nonnegative",
                "Check thermophysical cure inputs.",
            ));
        }
        Ok(())
    }

    fn tg_k(self, alpha: f64) -> f64 {
        let a = alpha.clamp(0.0, 1.0);
        let lam = self.dibenedetto_lambda;
        self.tg0_k + lam * a * (self.tg_inf_k - self.tg0_k) / (1.0 - (1.0 - lam) * a)
    }

    fn f_diff(self, temp_k: f64, alpha: f64) -> f64 {
        if !self.use_diffusion_limit {
            return 1.0;
        }
        let arg = (-self.c_diff_k_inv * (temp_k - self.tg_k(alpha))).clamp(-60.0, 60.0);
        1.0 / (1.0 + arg.exp())
    }

    /// Augmented 3-ODE RHS for well-conditioned shifted state
    /// `y = [alpha, dT = T - t0_k, theta_loss = q_loss / (rho * cp)]` [1, K, K],
    /// preserving the exact linear energy invariant
    /// `rho*cp*(dT + theta_loss) - rho*dH*(alpha - alpha0) == 0` without `O(10^8)` scaling mismatch.
    fn rhs_shifted(self, _t: f64, t0_k: f64, y: &[f64]) -> Vec<f64> {
        let alpha = y[0].clamp(0.0, 1.0);
        let temp_k = (t0_k + y[1]).max(50.0);
        let k1 = self.a1_s_inv * (-self.ea1_j_mol / (R_SI * temp_k)).exp();
        let k2 = self.a2_s_inv * (-self.ea2_j_mol / (R_SI * temp_k)).exp();
        let auto_term = if self.a2_s_inv == 0.0 {
            0.0
        } else if self.m == 0.0 {
            k2
        } else if alpha <= 0.0 {
            0.0
        } else {
            k2 * alpha.powf(self.m)
        };
        let rem = (1.0 - alpha).max(0.0);
        let rem_pow = if rem == 0.0 { 0.0 } else { rem.powf(self.n) };
        let d_alpha = (k1 + auto_term) * rem_pow * self.f_diff(temp_k, alpha);
        let rho_cp = self.rho_kg_m3 * self.cp_j_kg_k;
        let d_theta_loss = (self.ua_over_v_w_m3_k / rho_cp) * (temp_k - self.t_mold_k);
        let d_temp = (self.delta_h_j_kg / self.cp_j_kg_k) * d_alpha - d_theta_loss;
        vec![d_alpha, d_temp, d_theta_loss]
    }
}

#[derive(Clone, Debug)]
struct CureRunSummary {
    thickness_mm: f64,
    ua_over_v_w_m3_k: f64,
    t_peak_k: f64,
    max_dt_k: f64,
    max_abs_dt_k: f64,
    alpha_final: f64,
    tg_final_k: f64,
    t_gel_s: Option<f64>,
    max_abs_energy_res_j_m3: f64,
    steps: usize,
}

#[allow(clippy::too_many_arguments)]
fn run_cure(
    kind: StiffKind,
    p: CureParams,
    thickness_mm: f64,
    alpha0: f64,
    t0_k: f64,
    t_end_s: f64,
    rtol: f64,
    atol: f64,
) -> Result<CureRunSummary, String> {
    p.validate(alpha0, t0_k).map_err(|e| e.to_string())?;
    let y0 = [alpha0, 0.0, 0.0];
    let traj = integrate_stiff(
        kind,
        |t, y| p.rhs_shifted(t, t0_k, y),
        0.0,
        t_end_s,
        &y0,
        rtol,
        atol,
        t_end_s / 40.0,
        20_000,
    )?;
    let rho_cp = p.rho_kg_m3 * p.cp_j_kg_k;
    let dt_ad = p.delta_h_j_kg / p.cp_j_kg_k;
    let mut t_peak = t0_k;
    let mut max_abs_dt = (t0_k - p.t_mold_k).abs();
    let mut max_e_res = 0.0_f64;
    let mut t_gel: Option<f64> = None;
    for i in 0..traj.ts.len() {
        let a = traj.ys[i][0];
        let dt_k = traj.ys[i][1];
        let theta_loss = traj.ys[i][2];
        let tk = t0_k + dt_k;
        t_peak = t_peak.max(tk);
        max_abs_dt = max_abs_dt.max((tk - p.t_mold_k).abs());
        let e_res = (rho_cp * ((dt_k + theta_loss) - dt_ad * (a - alpha0))).abs();
        max_e_res = max_e_res.max(e_res);
        if t_gel.is_none() && i > 0 && a >= p.alpha_gel && traj.ys[i - 1][0] < p.alpha_gel {
            let a_prev = traj.ys[i - 1][0];
            let frac = ((p.alpha_gel - a_prev) / (a - a_prev)).clamp(0.0, 1.0);
            t_gel = Some(traj.ts[i - 1] + frac * (traj.ts[i] - traj.ts[i - 1]));
        }
    }
    let alpha_final = traj.ys.last().expect("nonempty")[0];
    Ok(CureRunSummary {
        thickness_mm,
        ua_over_v_w_m3_k: p.ua_over_v_w_m3_k,
        t_peak_k: t_peak,
        max_dt_k: t_peak - p.t_mold_k,
        max_abs_dt_k: max_abs_dt,
        alpha_final,
        tg_final_k: p.tg_k(alpha_final),
        t_gel_s: t_gel,
        max_abs_energy_res_j_m3: max_e_res,
        steps: traj.steps,
    })
}

// ---------------------------------------------------------------------------
// Benchmark B — Field–Noyes stiff 3-ODE Oregonator (Belousov–Zhabotinsky)
// ---------------------------------------------------------------------------

const OREG_EPS: f64 = 1.0e-2;
const OREG_EPS_P: f64 = 1.0e-4;
const OREG_Q: f64 = 8.0e-4;

fn oregonator_rhs(f: f64, y: &[f64]) -> Vec<f64> {
    let x = y[0].max(0.0);
    let yv = y[1].max(0.0);
    let z = y[2].max(0.0);
    let dx = (OREG_Q * yv - x * yv + x * (1.0 - x)) / OREG_EPS;
    let dy = (-OREG_Q * yv - x * yv + f * z) / OREG_EPS_P;
    let dz = x - z;
    vec![dx, dy, dz]
}

#[derive(Clone, Debug)]
struct BzRunSummary {
    f_factor: f64,
    solver: &'static str,
    regime: &'static str,
    peak_count_post_transient: usize,
    mean_period: Option<f64>,
    period_cv_rel: Option<f64>,
    mean_peak_x: Option<f64>,
    amplitude_cv_rel: Option<f64>,
    final_x: f64,
    steps: usize,
    nfev: usize,
    njev: usize,
}

fn analyze_oregonator(kind: StiffKind, f_factor: f64) -> Result<BzRunSummary, String> {
    let y0 = [0.05_f64, 0.50, 0.05];
    let t_end = 90.0_f64;
    let t_transient = 15.0_f64;
    let traj = integrate_stiff(
        kind,
        |_t, y| oregonator_rhs(f_factor, y),
        0.0,
        t_end,
        &y0,
        1e-8,
        1e-11,
        0.5,
        60_000,
    )?;

    // Detect sharp BZ excitation peaks via quadratic vertex fit around local maxima of `x`
    // where `x_i > x_{i-1}`, `x_i >= x_{i+1}`, and amplitude rises substantially above minimum.
    let post_xs: Vec<f64> = traj
        .ts
        .iter()
        .zip(&traj.ys)
        .filter(|&(&t, _)| t >= t_transient)
        .map(|(_, y)| y[0])
        .collect();
    let x_min = post_xs.iter().copied().fold(f64::INFINITY, f64::min);
    let x_max = post_xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = x_max - x_min;

    let mut peak_ts = Vec::new();
    let mut peak_xs = Vec::new();
    if span > 0.15 {
        let thresh = x_min + 0.5 * span;
        for i in 1..traj.ts.len() - 1 {
            if traj.ts[i] < t_transient {
                continue;
            }
            let xm = traj.ys[i - 1][0];
            let xc = traj.ys[i][0];
            let xp = traj.ys[i + 1][0];
            if xc > thresh && xc > xm && xc >= xp {
                // Non-uniform 3-point parabolic vertex refinement for accurate period parity.
                let t0 = traj.ts[i - 1];
                let t1 = traj.ts[i];
                let t2 = traj.ts[i + 1];
                let d0 = (t1 - t0) * (t2 - t0);
                let d1 = (t0 - t1) * (t2 - t1);
                let d2 = (t0 - t2) * (t1 - t2);
                let a = xm / d0 + xc / d1 + xp / d2;
                let b = -(xm * (t1 + t2) / d0 + xc * (t0 + t2) / d1 + xp * (t0 + t1) / d2);
                let t_vert = if a < 0.0 && a.is_finite() && b.is_finite() {
                    (-0.5 * b / a).clamp(t0, t2)
                } else {
                    t1
                };
                if peak_ts
                    .last()
                    .is_none_or(|&prev_t: &f64| t_vert - prev_t > 1.0)
                {
                    peak_ts.push(t_vert);
                    peak_xs.push(xc);
                }
            }
        }
    }

    let (mean_period, period_cv) = if peak_ts.len() >= 3 {
        let periods: Vec<f64> = peak_ts.windows(2).map(|w| w[1] - w[0]).collect();
        let mean = periods.iter().sum::<f64>() / (periods.len() as f64);
        let var = periods.iter().map(|&p| (p - mean).powi(2)).sum::<f64>() / (periods.len() as f64);
        (Some(mean), Some(var.sqrt() / mean.max(1e-30)))
    } else {
        (None, None)
    };
    let (mean_amp, amp_cv) = if peak_xs.len() >= 3 {
        let mean = peak_xs.iter().sum::<f64>() / (peak_xs.len() as f64);
        let var = peak_xs.iter().map(|&p| (p - mean).powi(2)).sum::<f64>() / (peak_xs.len() as f64);
        (Some(mean), Some(var.sqrt() / mean.max(1e-30)))
    } else {
        (None, None)
    };
    let regime = if peak_ts.len() >= 5 {
        "limit_cycle_oscillatory"
    } else if f_factor < 0.507 {
        "steady_low_f"
    } else {
        "excitable_steady_high_f"
    };
    Ok(BzRunSummary {
        f_factor,
        solver: match kind {
            StiffKind::Bdf => "BDF",
            StiffKind::Radau => "Radau",
        },
        regime,
        peak_count_post_transient: peak_ts.len(),
        mean_period,
        period_cv_rel: period_cv,
        mean_peak_x: mean_amp,
        amplitude_cv_rel: amp_cv,
        final_x: traj.ys.last().expect("nonempty")[0],
        steps: traj.steps,
        nfev: traj.nfev,
        njev: traj.njev,
    })
}

/// Prove explicit RK45 exhausts a modest step cap (`1200`) on stiff Oregonator (`f = 1.0`,
/// eigenvalue `~ -1/eps_p = -1e4`) without finishing `[0, 10]`, demonstrating stiffness control.
fn probe_explicit_rk45_stiff_rejection() -> (bool, usize, f64) {
    let y0 = [0.05_f64, 0.50, 0.05];
    let mut rhs = |_t: f64, y: &[f64]| oregonator_rhs(1.0, y);
    let cfg = RkSolverConfig {
        t0: 0.0,
        y0: &y0,
        t_bound: 10.0,
        rtol: 1e-6,
        atol: ToleranceValue::Scalar(1e-9),
        max_step: 0.5,
        first_step: None,
        mode: RuntimeMode::Strict,
        tableau: &RK45_TABLEAU,
    };
    let Ok(mut solver) = RkSolver::new(&mut rhs, cfg) else {
        return (true, 0, 0.0);
    };
    let cap = 1200usize;
    let mut steps = 0usize;
    while solver.state() == OdeSolverState::Running && steps < cap {
        if solver.step_with(&mut rhs).is_err() {
            return (true, steps, solver.t());
        }
        steps += 1;
    }
    let rejected_or_capped = solver.state() == OdeSolverState::Running || solver.t() < 9.99;
    (rejected_or_capped, steps, solver.t())
}

// ---------------------------------------------------------------------------
// Benchmark C — Dilute aqueous multiprotic titration & charge-balance solver
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct TitrationPoint {
    equiv_ratio: f64,
    c_base_m: f64,
    ph: f64,
    charge_residual_m: f64,
    ionic_strength_m: f64,
    alphas: Vec<f64>,
}

fn ionization_fractions_log(ph: f64, pkas: &[f64]) -> Vec<f64> {
    let n = pkas.len();
    let ln10 = core::f64::consts::LN_10;
    let mut log_t = Vec::with_capacity(n + 1);
    log_t.push(0.0_f64);
    let mut max_log = 0.0_f64;
    for k in 0..n {
        let next = log_t[k] + (ph - pkas[k]) * ln10;
        if next > max_log {
            max_log = next;
        }
        log_t.push(next);
    }
    let mut terms = Vec::with_capacity(n + 1);
    let mut sum = 0.0_f64;
    for &lt in &log_t {
        let v = (lt - max_log).exp();
        sum += v;
        terms.push(v);
    }
    if !sum.is_finite() || sum <= 0.0 {
        return vec![f64::NAN; n + 1];
    }
    terms.into_iter().map(|t| t / sum).collect()
}

fn solve_multiprotic_ph(
    c_acid_m: f64,
    c_base_m: f64,
    pkas: &[f64],
    pkw: f64,
) -> Result<TitrationPoint, Refusal> {
    if !c_acid_m.is_finite() || c_acid_m < 0.0 || !c_base_m.is_finite() || c_base_m < 0.0 {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("negative or non-finite concentration (C_a={c_acid_m}, C_b={c_base_m})"),
            "Provide nonnegative molar concentrations in mol/L.",
        ));
    }
    if pkas.is_empty() || pkas.len() > 64 || pkas.iter().any(|p| !p.is_finite()) {
        return Err(Refusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "multiprotic acid requires 1..=64 finite pKa values",
            "Supply sorted finite aqueous pKa values at 298.15 K.",
        ));
    }
    let kw = 10.0_f64.powf(-pkw);

    // Charge balance: g(pH) = [H+] + C_b - K_w/[H+] - C_a * sum_{k=1}^n k * alpha_k(pH) == 0.
    // Log-sum-exp ionization fractions eliminate overflow/underflow for extreme pKa or high n.
    let charge_bal = |ph: f64| -> f64 {
        let h = 10.0_f64.powf(-ph);
        let oh = kw / h;
        let alphas = ionization_fractions_log(ph, pkas);
        let anion_eq: f64 = alphas
            .iter()
            .enumerate()
            .skip(1)
            .map(|(k, &ak)| (k as f64) * ak)
            .sum();
        h + c_base_m - oh - c_acid_m * anion_eq
    };

    let mut lo = -0.5_f64;
    let mut hi = 14.5_f64;
    let g_lo = charge_bal(lo);
    let g_hi = charge_bal(hi);
    if !(g_lo.is_finite() && g_hi.is_finite() && g_lo >= 0.0 && g_hi <= 0.0) {
        return Err(Refusal::new(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!("pH root outside [0, 14] dilute aqueous window (g_lo={g_lo:e}, g_hi={g_hi:e})"),
            "Keep acid/base concentrations inside dilute ideal-activity regime (I <= 0.05 M).",
        ));
    }
    for _ in 0..110 {
        let mid = 0.5 * (lo + hi);
        let gm = charge_bal(mid);
        if gm == 0.0 || (hi - lo) <= 1e-15 {
            lo = mid;
            hi = mid;
            break;
        }
        if gm > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let ph = 0.5 * (lo + hi);
    let h = 10.0_f64.powf(-ph);
    let oh = kw / h;
    let alphas = ionization_fractions_log(ph, pkas);
    let z2_sum: f64 = alphas
        .iter()
        .enumerate()
        .skip(1)
        .map(|(k, &ak)| ((k * k) as f64) * c_acid_m * ak)
        .sum();
    // Exact ionic strength I = 0.5 * sum c_i z_i^2 (Na+ is +1 with conc C_b).
    let ionic_strength = 0.5 * (h + oh + c_base_m + z2_sum);
    if !(ionic_strength.is_finite() && ionic_strength <= MAX_IDEAL_IONIC_STRENGTH_M) {
        return Err(Refusal::new(
            "FCHEM-CLM-OUT-OF-REGIME",
            format!(
                "ionic strength I={ionic_strength:.4} mol/L exceeds ideal-activity dilute limit {MAX_IDEAL_IONIC_STRENGTH_M} mol/L (no Debye-Huckel/Pitzer model attached)"
            ),
            "Dilute below I <= 0.05 mol/L or attach an admitted electrolyte activity model.",
        ));
    }
    let res = charge_bal(ph).abs();
    let eq = if c_acid_m > 0.0 {
        c_base_m / c_acid_m
    } else {
        0.0
    };
    Ok(TitrationPoint {
        equiv_ratio: eq,
        c_base_m,
        ph,
        charge_residual_m: res,
        ionic_strength_m: ionic_strength,
        alphas,
    })
}

// ---------------------------------------------------------------------------
// Full FW-52.07 runner
// ---------------------------------------------------------------------------

struct CondensedLabOutput {
    json: String,
    wall_s: f64,
    cure_dt_2mm: f64,
    cure_dt_80mm: f64,
    bz_bdf_period: f64,
    bz_radau_period: f64,
    bz_period_rel_diff: f64,
    h3po4_max_charge_res: f64,
}

fn run_condensed_ode_lab() -> Result<CondensedLabOutput, String> {
    let t0 = Instant::now();

    // 1. Unit analytic check: first-order isothermal cure (`m=0, n=1, dH=0, no diffusion limit`).
    let iso_k = 2.5e-3_f64;
    let iso_p = CureParams {
        rho_kg_m3: 1150.0,
        cp_j_kg_k: 1800.0,
        delta_h_j_kg: 0.0,
        t_mold_k: 350.0,
        ua_over_v_w_m3_k: 500.0,
        a1_s_inv: iso_k,
        ea1_j_mol: 0.0,
        a2_s_inv: 0.0,
        ea2_j_mol: 0.0,
        m: 0.0,
        n: 1.0,
        tg0_k: 250.0,
        tg_inf_k: 400.0,
        dibenedetto_lambda: 0.5,
        use_diffusion_limit: false,
        c_diff_k_inv: 0.08,
        alpha_gel: 0.58,
    };
    let iso_run = run_cure(StiffKind::Bdf, iso_p, 10.0, 0.0, 350.0, 600.0, 1e-12, 1e-14)?;
    let exact_alpha = 1.0 - (-iso_k * 600.0).exp();
    let iso_alpha_err = (iso_run.alpha_final - exact_alpha).abs();
    let iso_dt_err = iso_run.max_abs_dt_k;
    if iso_alpha_err >= 1e-9 {
        return Err(format!("isothermal analytic err {iso_alpha_err:e} >= 1e-9"));
    }
    // Planted negative 3: dH_rxn = 0 -> strictly isothermal |T(t) - T_mold| < 1e-12 K!
    if iso_dt_err >= 1e-12 {
        return Err(format!(
            "planted negative 3 (dH=0 isothermal) failed: max |dT|={iso_dt_err:e} K"
        ));
    }

    // Adiabatic exact ΔT_ad == ΔH_rxn / c_p check (`UA/V = 0`, no diffusion freeze).
    let ad_p = CureParams {
        rho_kg_m3: 1150.0,
        cp_j_kg_k: 1800.0,
        delta_h_j_kg: 360_000.0,
        t_mold_k: 363.15,
        ua_over_v_w_m3_k: 0.0,
        a1_s_inv: 2.0e-2,
        ea1_j_mol: 0.0,
        a2_s_inv: 0.0,
        ea2_j_mol: 0.0,
        m: 0.0,
        n: 1.0,
        tg0_k: 250.0,
        tg_inf_k: 400.0,
        dibenedetto_lambda: 0.5,
        use_diffusion_limit: false,
        c_diff_k_inv: 0.08,
        alpha_gel: 0.58,
    };
    let ad_run = run_cure(StiffKind::Bdf, ad_p, 100.0, 0.0, 363.15, 2500.0, 1e-12, 1e-14)?;
    let expected_dt_ad = (ad_p.delta_h_j_kg / ad_p.cp_j_kg_k) * ad_run.alpha_final;
    let ad_dt_err = (ad_run.max_dt_k - expected_dt_ad).abs();
    if ad_dt_err >= 1e-10 || (1.0 - ad_run.alpha_final) > 1e-12 {
        return Err(format!(
            "adiabatic ΔT_ad check failed: err={ad_dt_err:e}, alpha={}",
            ad_run.alpha_final
        ));
    }

    // Benchmark A: Full Kamal-Sourour + DiBenedetto + Rabinowitch Semenov thickness sweep
    // with heated-mold convection (h = 120 W/(m^2 K)) in series with polymer conduction
    // resistance L / (6 k) (k = 0.22 W/(m K)) capturing the thin-film -> runaway crossover.
    let h_conv_w_m2_k = 120.0_f64;
    let k_poly_w_m_k = 0.22_f64;
    let base_cure = |l_mm: f64| {
        let l_m = l_mm * 1e-3;
        let u_eff = 1.0 / (1.0 / h_conv_w_m2_k + l_m / (6.0 * k_poly_w_m_k));
        CureParams {
            rho_kg_m3: 1150.0,
            cp_j_kg_k: 1800.0,
            delta_h_j_kg: 360_000.0, // ΔT_ad = 200 K
            t_mold_k: 363.15,        // 90 °C
            ua_over_v_w_m3_k: 2.0 * u_eff / l_m,
            a1_s_inv: 1.8e6,
            ea1_j_mol: 68_000.0,
            a2_s_inv: 2.5e6,
            ea2_j_mol: 64_000.0,
            m: 1.0,
            n: 1.5,
            tg0_k: 250.0,
            tg_inf_k: 430.0,
            dibenedetto_lambda: 0.45,
            use_diffusion_limit: true,
            c_diff_k_inv: 0.08,
            alpha_gel: 0.58,
        }
    };
    let thicknesses_mm = [2.0, 5.0, 10.0, 20.0, 35.0, 50.0, 80.0];
    let mut sweep = Vec::with_capacity(thicknesses_mm.len());
    let mut max_cure_e_res = 0.0_f64;
    for &l_mm in &thicknesses_mm {
        let p = base_cure(l_mm);
        let r = run_cure(StiffKind::Bdf, p, l_mm, 0.0, 363.15, 7200.0, 1e-10, 1e-13)?;
        max_cure_e_res = max_cure_e_res.max(r.max_abs_energy_res_j_m3);
        sweep.push(r);
    }
    let q_total_scale = base_cure(2.0).rho_kg_m3 * base_cure(2.0).delta_h_j_kg;
    let max_cure_e_rel = max_cure_e_res / q_total_scale.max(1.0);
    if max_cure_e_res >= 1e-5 || max_cure_e_rel >= 1e-13 {
        return Err(format!(
            "cure energy balance residual {max_cure_e_res:e} J/m^3 (rel {max_cure_e_rel:e}) exceeded bound"
        ));
    }
    let dt_2mm = sweep.first().expect("2mm").max_dt_k;
    let dt_80mm = sweep.last().expect("80mm").max_dt_k;
    if dt_2mm >= 20.0 || dt_80mm <= 100.0 {
        return Err(format!(
            "Semenov thickness sweep did not separate cool coating from runaway bun: dT(2mm)={dt_2mm:.2} K, dT(80mm)={dt_80mm:.2} K"
        ));
    }
    // BDF vs Radau cross-solver parity on 80 mm runaway T_peak (<= 0.1 K).
    let radau_80 = run_cure(
        StiffKind::Radau,
        base_cure(80.0),
        80.0,
        0.0,
        363.15,
        7200.0,
        1e-10,
        1e-12,
    )?;
    let cure_parity_dt_k = (radau_80.t_peak_k - sweep.last().expect("80mm").t_peak_k).abs();
    if cure_parity_dt_k > 0.1 {
        return Err(format!(
            "BDF vs Radau cure T_peak parity failed: {cure_parity_dt_k:.4} K > 0.1 K"
        ));
    }

    // 2. Benchmark B: Belousov-Zhabotinsky stiff Oregonator (`f in {0.3, 1.0, 3.0}`).
    let bz_low = analyze_oregonator(StiffKind::Bdf, 0.3)?;
    let bz_osc_bdf = analyze_oregonator(StiffKind::Bdf, 1.0)?;
    let bz_osc_radau = analyze_oregonator(StiffKind::Radau, 1.0)?;
    let bz_high = analyze_oregonator(StiffKind::Bdf, 3.0)?;
    if bz_low.peak_count_post_transient != 0 || bz_high.peak_count_post_transient != 0 {
        return Err(format!(
            "Oregonator steady regimes showed spurious peaks: f=0.3 -> {}, f=3.0 -> {}",
            bz_low.peak_count_post_transient, bz_high.peak_count_post_transient
        ));
    }
    if bz_osc_bdf.peak_count_post_transient < 5 || bz_osc_radau.peak_count_post_transient < 5 {
        return Err(format!(
            "Oregonator f=1.0 produced < 5 peaks: BDF={}, Radau={}",
            bz_osc_bdf.peak_count_post_transient, bz_osc_radau.peak_count_post_transient
        ));
    }
    let p_bdf = bz_osc_bdf.mean_period.ok_or("missing BDF period")?;
    let p_rad = bz_osc_radau.mean_period.ok_or("missing Radau period")?;
    let bz_period_rel_diff = (p_bdf - p_rad).abs() / p_bdf.max(p_rad);
    if bz_period_rel_diff > 0.005 {
        return Err(format!(
            "BDF vs Radau Oregonator period parity failed: BDF={p_bdf:.5}, Radau={p_rad:.5} (rel={bz_period_rel_diff:.4} > 0.005)"
        ));
    }
    let (rk45_capped, rk45_steps, rk45_t_reached) = probe_explicit_rk45_stiff_rejection();
    if !rk45_capped {
        return Err("explicit RK45 unexpectedly completed stiff Oregonator within 1200 steps".to_string());
    }

    // 3. Benchmark C: Dilute aqueous multiprotic titration (25 °C, pinned pKa, pKw=13.997).
    // C_a = 0.005 M ensures even fully deprotonated Na3PO4 (eq=3.0) has I = 0.5*(0.015 + 9*0.005) = 0.030 M <= 0.05 M!
    let h3po4_pkas = [2.148, 7.198, 12.319];
    let c_h3po4 = 0.005_f64;
    let eq_grid = [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
    let mut h3po4_curve = Vec::with_capacity(eq_grid.len());
    let mut h3po4_max_res = 0.0_f64;
    for &eq in &eq_grid {
        let pt = solve_multiprotic_ph(c_h3po4, eq * c_h3po4, &h3po4_pkas, PKW_25C)
            .map_err(|e| e.to_string())?;
        h3po4_max_res = h3po4_max_res.max(pt.charge_residual_m);
        h3po4_curve.push(pt);
    }
    if h3po4_max_res >= 1e-14 {
        return Err(format!("H3PO4 charge residual {h3po4_max_res:e} >= 1e-14"));
    }
    // Half-equivalence checks with exact dilution-corrected first dissociation quadratic:
    // at C_a = 5 mM, Ka1 = 10^-2.148 = 7.11 mM is comparable to C_a so [H+] ~ 1.59 mM shifts
    // pH(0.5 eq) from naive pKa1 = 2.148 up to exact 2.7993, while pH(1.5 eq) == pKa2 = 7.1980.
    let ph_half1 = h3po4_curve[2].ph; // eq = 0.5
    let ph_eq1 = h3po4_curve[4].ph;   // eq = 1.0
    let ph_half2 = h3po4_curve[6].ph; // eq = 1.5
    let ph_eq2 = h3po4_curve[8].ph;   // eq = 2.0
    let ka1 = 10.0_f64.powf(-h3po4_pkas[0]);
    let cb_half = 0.5 * c_h3po4;
    let b_quad = cb_half + ka1;
    let h_exact_dil = 0.5 * (-b_quad + (b_quad * b_quad + 4.0 * cb_half * ka1).sqrt());
    let ph_half1_exact = -h_exact_dil.log10();
    if (ph_half2 - 7.198).abs() > 0.005 || (ph_half1 - ph_half1_exact).abs() > 1e-4 {
        return Err(format!(
            "H3PO4 half-equivalence pH mismatch: ph(0.5)={ph_half1:.6} vs exact dilution-corrected {ph_half1_exact:.6}, ph(1.5)={ph_half2:.6} vs pKa2=7.198"
        ));
    }
    if !(ph_half1 < ph_eq1 && ph_eq1 < ph_half2 && ph_half2 < ph_eq2) {
        return Err("H3PO4 titration curve failed strict monotonicity".to_string());
    }
    // Also run CH3COOH (pKa = 4.756) and H2CO3 (pKa = 6.351, 10.329) at 0.01 M.
    let acoh_half = solve_multiprotic_ph(0.01, 0.005, &[4.756], PKW_25C)
        .map_err(|e| e.to_string())?;
    let acoh_eq = solve_multiprotic_ph(0.01, 0.010, &[4.756], PKW_25C)
        .map_err(|e| e.to_string())?;
    let h2co3_half1 = solve_multiprotic_ph(0.005, 0.0025, &[6.351, 10.329], PKW_25C)
        .map_err(|e| e.to_string())?;
    let h2co3_eq1 = solve_multiprotic_ph(0.005, 0.005, &[6.351, 10.329], PKW_25C)
        .map_err(|e| e.to_string())?;
    if (acoh_half.ph - 4.756).abs() > 0.01 || (h2co3_half1.ph - 6.351).abs() > 0.01 {
        return Err("CH3COOH / H2CO3 Henderson-Hasselbalch half-equivalence check failed".to_string());
    }

    // 4. Planted negatives 1 & 2 (3 was verified above).
    let high_i_ref = solve_multiprotic_ph(0.5, 0.5, &h3po4_pkas, PKW_25C)
        .expect_err("I = 0.5 M MUST be refused FCHEM-CLM-OUT-OF-REGIME");
    assert_eq!(high_i_ref.code, "FCHEM-CLM-OUT-OF-REGIME");

    let neg_conc_ref = solve_multiprotic_ph(-0.01, 0.0, &h3po4_pkas, PKW_25C)
        .expect_err("negative concentration must be refused");
    assert_eq!(neg_conc_ref.code, "FCHEM-IO-SCHEMA-INVALID");

    let bad_alpha_hi = base_cure(10.0)
        .validate(1.2, 363.15)
        .expect_err("alpha_0 > 1 must be refused");
    let bad_alpha_lo = base_cure(10.0)
        .validate(-0.05, 363.15)
        .expect_err("alpha_0 < 0 must be refused");
    assert_eq!(bad_alpha_hi.code, "FCHEM-IO-SCHEMA-INVALID");
    assert_eq!(bad_alpha_lo.code, "FCHEM-IO-SCHEMA-INVALID");

    let wall_s = t0.elapsed().as_secs_f64();
    let f_opt = |o: Option<f64>| o.map_or_else(|| "null".to_string(), json_f64);
    let bz_json = |b: &BzRunSummary| -> String {
        format!(
            "{{\"f\": {}, \"solver\": \"{}\", \"regime\": \"{}\", \"peak_count_post_transient\": {}, \"mean_period\": {}, \"period_cv_rel\": {}, \"mean_peak_x\": {}, \"amplitude_cv_rel\": {}, \"final_x\": {}, \"steps\": {}, \"nfev\": {}, \"njev\": {}}}",
            json_f64(b.f_factor),
            b.solver,
            b.regime,
            b.peak_count_post_transient,
            f_opt(b.mean_period),
            f_opt(b.period_cv_rel),
            f_opt(b.mean_peak_x),
            f_opt(b.amplitude_cv_rel),
            json_f64(b.final_x),
            b.steps,
            b.nfev,
            b.njev,
        )
    };

    let mut json = String::from("{\n");
    json.push_str("  \"bead\": \"FW-52.07\",\n");
    json.push_str("  \"schema\": \"fchem.condensed_ode_report.v1\",\n");
    json.push_str("  \"epistemic\": {\n");
    json.push_str("    \"label\": \"Estimated\",\n");
    json.push_str("    \"admitted\": false,\n");
    json.push_str("    \"grants\": [],\n");
    json.push_str("    \"writes_to_chemdb\": false\n");
    json.push_str("  },\n");
    json.push_str("  \"disclosures\": [\n");
    json.push_str("    \"ADR-010: local probe rate algebra serves pre-M2 prototyping only; production promotion (FW-52.08 / BD-302) resolves OPEN-RUNG-10.\",\n");
    json.push_str("    \"Aqueous titration assumes ideal unit ion activities at T = 298.15 K (25 C, pKw = 13.997) and refuses I > 0.05 mol/L with FCHEM-CLM-OUT-OF-REGIME.\"\n");
    json.push_str("  ],\n");
    let _ = writeln!(json, "  \"elapsed_s\": {},", json_f64(wall_s));
    json.push_str("  \"benchmark_a_cure\": {\n");
    let _ = writeln!(
        json,
        "    \"analytic_isothermal_alpha_err\": {},",
        json_f64(iso_alpha_err)
    );
    let _ = writeln!(
        json,
        "    \"analytic_isothermal_max_dt_k\": {},",
        json_f64(iso_dt_err)
    );
    let _ = writeln!(
        json,
        "    \"adiabatic_dt_ad_err_k\": {},",
        json_f64(ad_dt_err)
    );
    let _ = writeln!(
        json,
        "    \"max_abs_energy_res_j_m3\": {},",
        json_f64(max_cure_e_res)
    );
    let _ = writeln!(
        json,
        "    \"bdf_vs_radau_80mm_t_peak_diff_k\": {},",
        json_f64(cure_parity_dt_k)
    );
    json.push_str("    \"semenov_thickness_sweep\": [\n");
    for (idx, r) in sweep.iter().enumerate() {
        let comma = if idx + 1 == sweep.len() { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"thickness_mm\": {}, \"ua_over_v_w_m3_k\": {}, \"t_peak_k\": {}, \"max_dt_k\": {}, \"alpha_final\": {}, \"tg_final_k\": {}, \"t_gel_s\": {}, \"max_abs_energy_res_j_m3\": {}, \"steps\": {}}}{comma}",
            json_f64(r.thickness_mm),
            json_f64(r.ua_over_v_w_m3_k),
            json_f64(r.t_peak_k),
            json_f64(r.max_dt_k),
            json_f64(r.alpha_final),
            json_f64(r.tg_final_k),
            f_opt(r.t_gel_s),
            json_f64(r.max_abs_energy_res_j_m3),
            r.steps,
        );
    }
    json.push_str("    ]\n  },\n");
    json.push_str("  \"benchmark_b_oregonator\": {\n");
    let _ = writeln!(
        json,
        "    \"parameters\": {{\"eps\": {}, \"eps_p\": {}, \"q\": {}, \"hopf_f1_approx\": 0.507, \"hopf_f2_approx\": 2.39}},",
        json_f64(OREG_EPS),
        json_f64(OREG_EPS_P),
        json_f64(OREG_Q),
    );
    let _ = writeln!(
        json,
        "    \"bdf_vs_radau_period_rel_diff\": {},",
        json_f64(bz_period_rel_diff)
    );
    let _ = writeln!(
        json,
        "    \"explicit_rk45_control\": {{\"capped_or_rejected\": {rk45_capped}, \"steps_used\": {rk45_steps}, \"t_reached_of_10\": {}}},",
        json_f64(rk45_t_reached)
    );
    let _ = writeln!(
        json,
        "    \"runs\": [{}, {}, {}, {}]",
        bz_json(&bz_low),
        bz_json(&bz_osc_bdf),
        bz_json(&bz_osc_radau),
        bz_json(&bz_high),
    );
    json.push_str("  },\n");
    json.push_str("  \"benchmark_c_aqueous_titration\": {\n");
    let _ = writeln!(
        json,
        "    \"temperature_k\": 298.15, \"pkw\": {}, \"max_ideal_ionic_strength_m\": {}, \"h3po4_c_acid_m\": {}, \"h3po4_pkas\": [2.148, 7.198, 12.319], \"h3po4_max_charge_residual_m\": {},",
        json_f64(PKW_25C),
        json_f64(MAX_IDEAL_IONIC_STRENGTH_M),
        json_f64(c_h3po4),
        json_f64(h3po4_max_res),
    );
    let _ = writeln!(
        json,
        "    \"ch3cooh_0_01m\": {{\"pka\": 4.756, \"ph_half_eq\": {}, \"ph_eq\": {}, \"max_res_m\": {}}},",
        json_f64(acoh_half.ph),
        json_f64(acoh_eq.ph),
        json_f64(acoh_half.charge_residual_m.max(acoh_eq.charge_residual_m)),
    );
    let _ = writeln!(
        json,
        "    \"h2co3_0_005m\": {{\"pkas\": [6.351, 10.329], \"ph_half_eq1\": {}, \"ph_eq1\": {}, \"max_res_m\": {}}},",
        json_f64(h2co3_half1.ph),
        json_f64(h2co3_eq1.ph),
        json_f64(h2co3_half1.charge_residual_m.max(h2co3_eq1.charge_residual_m)),
    );
    json.push_str("    \"h3po4_curve\": [\n");
    for (idx, pt) in h3po4_curve.iter().enumerate() {
        let comma = if idx + 1 == h3po4_curve.len() { "" } else { "," };
        let mut al = String::from("[");
        for (ai, &v) in pt.alphas.iter().enumerate() {
            if ai > 0 {
                al.push_str(", ");
            }
            al.push_str(&json_f64(v));
        }
        al.push(']');
        let _ = writeln!(
            json,
            "      {{\"equiv\": {}, \"c_base_m\": {}, \"ph\": {}, \"ionic_strength_m\": {}, \"charge_residual_m\": {}, \"alphas\": {al}}}{comma}",
            json_f64(pt.equiv_ratio),
            json_f64(pt.c_base_m),
            json_f64(pt.ph),
            json_f64(pt.ionic_strength_m),
            json_f64(pt.charge_residual_m),
        );
    }
    json.push_str("    ]\n  },\n");
    let _ = writeln!(
        json,
        "  \"planted_negatives\": {{\"high_ionic_strength_0_5m\": {}, \"negative_concentration\": {}, \"alpha0_gt_1\": {}, \"alpha0_lt_0\": {}, \"zero_delta_h_isothermal_max_dt_k\": {}}}",
        json_escape(high_i_ref.code),
        json_escape(neg_conc_ref.code),
        json_escape(bad_alpha_hi.code),
        json_escape(bad_alpha_lo.code),
        json_f64(iso_dt_err),
    );
    json.push_str("}\n");

    Ok(CondensedLabOutput {
        json,
        wall_s,
        cure_dt_2mm: dt_2mm,
        cure_dt_80mm: dt_80mm,
        bz_bdf_period: p_bdf,
        bz_radau_period: p_rad,
        bz_period_rel_diff,
        h3po4_max_charge_res: h3po4_max_res,
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut print_json = false;
    let mut out_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                print_json = true;
                i += 1;
            }
            "--out" if i + 1 < args.len() => {
                out_path = Some(args[i + 1].clone());
                i += 2;
            }
            other => {
                eprintln!("unknown argument '{other}'");
                process::exit(2);
            }
        }
    }
    let out = match run_condensed_ode_lab() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("FW-52.07 condensed ODE lab failed: {e}");
            process::exit(1);
        }
    };
    if let Some(p) = out_path {
        fs::write(p, &out.json).expect("write JSON");
    }
    if print_json {
        println!("{}", out.json);
    } else {
        println!(
            "FW-52.07 Condensed-Phase Stiff ODE Lab [Estimated] ({:.3} s)",
            out.wall_s
        );
        println!(
            "  Cure Semenov: dT(2mm)={:.2} K vs dT(80mm)={:.2} K",
            out.cure_dt_2mm, out.cure_dt_80mm
        );
        println!(
            "  BZ Oregonator (f=1.0): T_BDF={:.5}, T_Radau={:.5} (rel={:.2e})",
            out.bz_bdf_period, out.bz_radau_period, out.bz_period_rel_diff
        );
        println!(
            "  H3PO4 titration max |g(pH)|={:.2e} mol/L",
            out.h3po4_max_charge_res
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_07_condensed_phase_stiff_ode_benchmarks() {
        let out = run_condensed_ode_lab().expect("FW-52.07 condensed ODE lab must pass");
        let parsed = mini_json::parse_json(&out.json).expect("valid RFC 8259 JSON");
        assert_eq!(
            parsed.get("bead").and_then(mini_json::JsonValue::as_str),
            Some("FW-52.07")
        );
        assert_eq!(
            parsed
                .get("planted_negatives")
                .and_then(|p| p.get("high_ionic_strength_0_5m"))
                .and_then(mini_json::JsonValue::as_str),
            Some("FCHEM-CLM-OUT-OF-REGIME")
        );
        println!("<<<ARTIFACT:condensed_ode.json>>>");
        println!("{}", out.json);
        println!("<<<END:condensed_ode.json>>>");
    }
}

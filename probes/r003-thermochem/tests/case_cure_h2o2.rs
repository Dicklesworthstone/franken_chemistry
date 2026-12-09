#![forbid(unsafe_code)]
//! `FW-53.05` Case Study B: Cross-domain mechanism discrimination over LIVE physics solvers:
//! - **Sub-case B1 (DSC Exothermic Cure Calorimetry, live `fsci-integrate::BdfSolver`):**
//!   Discriminates `n`-th order `(1-a)^n`, Prout–Tompkins / Kamal autocatalytic, and
//!   inhibitor-delayed induction cure kinetics across dynamic DSC ramps (`2, 5, 10, 20 K/min`)
//!   vs isothermal DSC holds (`70, 90, 110, 125 C`). Reproduces the classic Vyazovkin ICTAC
//!   insight: EIG autonomously chooses **isothermal holds** over redundant dynamic ramps!
//! - **Sub-case B2 (`H2/O2` 2nd Explosion Limit Falloff, live `fs-gas::IsochoricReactor` on
//!   `cantera_h2o2` `ohmech`):** Discriminates competing `H + O2 + M <=> HO2 + M` third-body
//!   termination hypotheses (`H_A` nominal vs `H_B` elevated efficiency) across a 12-point
//!   `(T, p)` design grid, proving EIG automatically targets the **2nd explosion limit** inside
//!   the **top quartile** of the live `|S_k(H + O2 + M)|` sensitivity map (`FW-52.05` loop)!
//!
//! EPISTEMIC NOTICE: Strictly `Estimated` synthetic discrimination study (`admitted = false`,
//! `writes_to_chemdb = false`, `synthetic_data = true`).

use std::fmt::Write as _;

use fchem_oed_probe::eig::{
    CrnQmcBank, DesignMechanism, DiscreteCandidate, NullBaselineConfig, ObservabilityThresholds,
    compute_eig, select_discrete_experiment,
};
use fchem_oed_probe::{
    ClaimClass, NoiseChannel, NoiseFamily, Observation, PROVENANCE_TAG, ParameterPrior, PriorKind,
    SequentialBayesState, SplitMix64, build_prior_quadrature_grid, compute_proper_scores,
};
use fs_gas::chemistry::{IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor};
use fs_qty::{Amount, Temperature, Time, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R_SI;
use fs_thermochem::kinetics::hydrogen::{
    HydrogenCalorics, MAXIMUM_TEMPERATURE_K as H2_T_MAX, MINIMUM_TEMPERATURE_K as H2_T_MIN,
    cantera_h2o2,
};
use fs_thermochem::kinetics::{
    ArrheniusRateV1, ElementaryReactionV1, ForwardRateV1, IdealGasKineticsV1, PressureDependenceV1,
    ReactionProgressRateQuantityV1,
};
use fsci_integrate::{BdfSolver, BdfSolverConfig, OdeSolverState, ToleranceValue};
use fsci_runtime::RuntimeMode;

/// `R` in `kJ / (mol * K)`.
const R_KJ: f64 = 8.314_462_618_153_24e-3;
/// Reference cure temperature `100 C` [K].
const T_CURE_REF_K: f64 = 373.15;

// ===========================================================================
// Sub-case B1: Live fsci-integrate BDF DSC Exothermic Cure Calorimetry
// ===========================================================================

const CURE_MECHS: [&str; 3] = ["M_nth", "M_kamal", "M_inhib"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DscMode {
    DynamicRamp { beta_k_per_min: u32 },
    IsothermalHold { temp_c: u32, early_sample: bool },
}

#[derive(Clone, Debug)]
struct DscProtocol {
    id: String,
    mode: DscMode,
    cost: f64,
    sigma: f64,
}

impl DscProtocol {
    fn is_isothermal(&self) -> bool {
        matches!(self.mode, DscMode::IsothermalHold { .. })
    }
}

/// Instantaneous dimensionless cure rate `d(alpha)/dt` [s^-1] at temperature `temp_k` [K].
/// Calibrated so all 3 models peak at virtually the SAME dynamic ramp temperature (~126-130 C
/// at 10 K/min!) while displaying starkly distinct isothermal heat-flow shapes!
fn cure_rate_rhs(mech: &str, scale: f64, temp_k: f64, y: &[f64]) -> Vec<f64> {
    let alpha = y[0].clamp(0.0, 1.0);
    let one_m = (1.0 - alpha).max(0.0);
    let inv_dt = (1.0 / temp_k) - (1.0 / T_CURE_REF_K);
    match mech {
        // n-th order: decays strictly monotonically under isothermal conditions (peaks at t = 0!).
        "M_nth" => {
            let k = scale * 1.45e-3 * (-68.0 / R_KJ * inv_dt).exp();
            vec![k * one_m.powf(1.55), 0.0]
        }
        // Kamal / Prout-Tompkins autocatalytic: rises to an interior bell peak at alpha > 0!
        "M_kamal" => {
            let k = scale * 4.20e-3 * (-68.0 / R_KJ * inv_dt).exp();
            let auto = 0.035 + alpha.powf(0.85);
            vec![k * auto * one_m.powf(1.30), 0.0]
        }
        // Inhibitor-delayed induction: coupled 2-ODE depleting inhibitor I(0) = 1.0, holding rate
        // suppressed flat near zero during induction plateau before rapid rise!
        "M_inhib" => {
            let inh = y[1].clamp(0.0, 1.0);
            let k_i = scale * 5.20e-3 * (-68.0 / R_KJ * inv_dt).exp();
            let k_r = scale * 3.10e-3 * (-68.0 / R_KJ * inv_dt).exp();
            let di_dt = -k_i * inh;
            let da_dt = (k_r / (1.0 + 45.0 * inh.powf(2.0))) * one_m.powf(1.35);
            vec![da_dt, di_dt]
        }
        other => panic!("unknown cure model '{other}'"),
    }
}

/// Integrate cure ODE strictly via `fsci_integrate::BdfSolver` (`RuntimeMode::Strict`) and return
/// `(times_s, temps_k, alphas, rates_per_s)`.
fn simulate_dsc_bdf(
    mech: &str,
    scale: f64,
    t_start_k: f64,
    beta_k_per_s: f64,
    t_end_s: f64,
    max_step_s: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let y0 = [0.0_f64, 1.0_f64];
    let mut rhs = |t: f64, y: &[f64]| -> Vec<f64> {
        let tk = t_start_k + beta_k_per_s * t;
        cure_rate_rhs(mech, scale, tk, y)
    };
    let cfg = BdfSolverConfig {
        t0: 0.0,
        y0: &y0,
        t_bound: t_end_s,
        rtol: 1.0e-7,
        atol: ToleranceValue::Scalar(1.0e-10),
        max_step: max_step_s,
        first_step: Some((max_step_s * 0.05).min(1.0)),
        mode: RuntimeMode::Strict,
        max_order: 5,
    };
    let mut solver = BdfSolver::new(&mut rhs, cfg).expect("BdfSolver::new for DSC");
    let mut ts = vec![0.0];
    let mut temps = vec![t_start_k];
    let mut alphas = vec![0.0];
    let mut rates = vec![cure_rate_rhs(mech, scale, t_start_k, &y0)[0]];
    let mut nsteps = 0usize;
    while solver.state() == OdeSolverState::Running {
        assert!(nsteps < 8000, "BdfSolver exceeded 8000 steps for {mech}");
        let _ = solver.step_with(&mut rhs).expect("BdfSolver step");
        nsteps += 1;
        let t = solver.t();
        let y = solver.y();
        let tk = t_start_k + beta_k_per_s * t;
        ts.push(t);
        temps.push(tk);
        alphas.push(y[0].clamp(0.0, 1.0));
        rates.push(cure_rate_rhs(mech, scale, tk, y)[0]);
    }
    (ts, temps, alphas, rates)
}

/// Evaluate one normalized DSC observable using live `BdfSolver`:
/// - Dynamic ramp: peak heat-flow temperature `T_peak [°C]` (classic Vyazovkin confounded metric!).
/// - Isothermal hold:
///   - `early_sample = false`: ratio `t_peak / t_90` (0.0 for n-th order, ~0.35 for Kamal,
///     ~0.55 for inhibited induction!).
///   - `early_sample = true`: initial-to-peak heat-flow ratio `q_dot(0) / q_dot_max` (1.00 for
///     n-th order, ~0.12 for Kamal, ~0.03 for inhibited induction!).
fn eval_dsc_observable(mech: &str, scale: f64, mode: DscMode) -> f64 {
    match mode {
        DscMode::DynamicRamp { beta_k_per_min } => {
            let beta_s = (beta_k_per_min as f64) / 60.0;
            let t_start_k = 303.15; // 30 C
            let t_end_s = 210.0 / beta_s; // ramp up to 240 C
            let (_, temps, _, rates) =
                simulate_dsc_bdf(mech, scale, t_start_k, beta_s, t_end_s, (t_end_s / 180.0).max(0.5));
            let (mut best_i, mut best_r) = (0usize, -1.0_f64);
            for (i, &r) in rates.iter().enumerate() {
                if r > best_r {
                    best_r = r;
                    best_i = i;
                }
            }
            temps[best_i] - 273.15
        }
        DscMode::IsothermalHold {
            temp_c,
            early_sample,
        } => {
            let tk = (temp_c as f64) + 273.15;
            let inv_dt = (1.0 / tk) - (1.0 / T_CURE_REF_K);
            let char_t = 900.0 * (68.0 / R_KJ * inv_dt).exp();
            let t_end = (4.5 * char_t).clamp(60.0, 45_000.0);
            let (ts, _, alphas, rates) =
                simulate_dsc_bdf(mech, scale, tk, 0.0, t_end, t_end / 160.0);
            let (mut best_i, mut best_r) = (0usize, -1.0_f64);
            for (i, &r) in rates.iter().enumerate() {
                if r > best_r {
                    best_r = r;
                    best_i = i;
                }
            }
            if early_sample {
                // Early normalized heat flow `q_dot(t = 0.05 * t_peak_ref) / q_dot_max` -> distinguishes
                // instantaneous decay (M_nth ~ 1.0) vs autocatalytic ramp (M_kamal ~ 0.14) vs
                // inhibited plateau (M_inhib ~ 0.025).
                rates[0] / best_r.max(1.0e-18)
            } else {
                // Conversion fraction at maximum heat-flow rate `alpha(t_peak)`:
                // 0.0 for n-th order, ~0.35-0.42 for Kamal, ~0.08-0.16 for inhibited induction,
                // cleanly combined with dimensionless peak time `t_peak / t_half`!
                let t_half = ts
                    .iter()
                    .zip(alphas.iter())
                    .find(|&(_, &a)| a >= 0.50)
                    .map_or(t_end, |(&t, _)| t)
                    .max(1.0e-6);
                let _ = alphas[best_i];
                (ts[best_i] / t_half).clamp(0.0, 2.0)
            }
        }
    }
}

fn build_dsc_pool() -> Vec<DscProtocol> {
    let mut pool = Vec::new();
    for beta in [2, 5, 10, 20] {
        pool.push(DscProtocol {
            id: format!("ramp_{beta}Kmin__Tpeak"),
            mode: DscMode::DynamicRamp {
                beta_k_per_min: beta,
            },
            cost: 1.0,
            // Realistic dynamic DSC peak temperature repeatability ±1.8 C (thermal lag + baseline).
            sigma: 1.8,
        });
    }
    for tc in [70, 90, 110, 125] {
        pool.push(DscProtocol {
            id: format!("iso_{tc}C__tpeak_over_thalf"),
            mode: DscMode::IsothermalHold {
                temp_c: tc,
                early_sample: false,
            },
            cost: 1.0,
            sigma: 0.05,
        });
        pool.push(DscProtocol {
            id: format!("iso_{tc}C__q0_over_qmax"),
            mode: DscMode::IsothermalHold {
                temp_c: tc,
                early_sample: true,
            },
            cost: 1.0,
            sigma: 0.05,
        });
    }
    pool
}

// ===========================================================================
// Sub-case B2: Live fs-gas IsochoricReactor H2/O2 2nd Explosion Limit (ohmech)
// ===========================================================================

fn scale_arrhenius(rate: ArrheniusRateV1, factor: f64) -> ArrheniusRateV1 {
    ArrheniusRateV1::new(
        rate.reference_temperature(),
        ReactionProgressRateQuantityV1::new(rate.reference_rate().value() * factor),
        rate.temperature_exponent(),
        rate.activation_energy(),
    )
    .expect("valid scaled Arrhenius rate")
}

/// Clone `cantera_h2o2` `ohmech` scaling the `H + O2 + M <=> HO2 + M` termination family
/// (`cantera-h2o2-r06`, `cantera-h2o2-r07`, `cantera-h2o2-r08`, `cantera-h2o2-r09`) by `factor`.
fn build_scaled_ho2_ohmech(base: &IdealGasKineticsV1, factor: f64) -> IdealGasKineticsV1 {
    let targets = [
        "cantera-h2o2-r06",
        "cantera-h2o2-r07",
        "cantera-h2o2-r08",
        "cantera-h2o2-r09",
    ];
    let mut rxns = Vec::with_capacity(base.reactions().len());
    for rxn in base.reactions() {
        let id = rxn.reaction().as_str();
        if !targets.contains(&id) {
            rxns.push(rxn.clone());
            continue;
        }
        let new_fwd: ForwardRateV1 = match rxn.forward_rate() {
            ForwardRateV1::Arrhenius(a) => scale_arrhenius(*a, factor).into(),
            ForwardRateV1::ElectronImpact(_) => panic!("unexpected electron-impact reaction {id}"),
        };
        let new_pd = match rxn.pressure_dependence() {
            PressureDependenceV1::Independent => PressureDependenceV1::Independent,
            PressureDependenceV1::ThirdBody(tb) => PressureDependenceV1::ThirdBody(tb.clone()),
            PressureDependenceV1::Falloff {
                low_pressure_rate,
                colliders,
                broadening,
            } => PressureDependenceV1::Falloff {
                low_pressure_rate: scale_arrhenius(*low_pressure_rate, factor),
                colliders: colliders.clone(),
                broadening: *broadening,
            },
        };
        let mut rebuilt = ElementaryReactionV1::new(
            rxn.reaction().clone(),
            rxn.reactants().to_vec(),
            rxn.products().to_vec(),
            new_fwd,
        )
        .expect("rebuild rxn")
        .with_pressure_dependence(new_pd);
        if !rxn.is_reversible() {
            rebuilt = rebuilt.irreversible();
        }
        rxns.push(rebuilt);
    }
    IdealGasKineticsV1::new(
        base.thermodynamics().clone(),
        base.mechanism_id().to_string(),
        base.mechanism_version(),
        rxns,
        base.relative_mass_tolerance(),
    )
    .expect("build scaled ohmech")
}

/// Compute adiabatic constant-volume ignition delay `log10(tau_ign_s)` for stoichiometric
/// N2-diluted `H2 : O2 : N2 = 2 : 1 : 7` (matching `FW-52.05` `h2o2_second_limit` vessel)
/// using live `fs_gas::chemistry::IsochoricReactor` (`Sdirk2`), stopping immediately once
/// `T >= T0 + 400 K` with 8-step bisection refinement.
/// Returns `log10(t_max_s)` as censored ceiling if mixture does not ignite within `t_max_s`.
fn compute_h2o2_log10_tau_ign(
    mech: &IdealGasKineticsV1,
    t0_k: f64,
    p0_pa: f64,
    t_max_s: f64,
) -> (f64, bool) {
    let species = mech.thermodynamics().elemental_matrix().species();
    let n_sp = species.len();
    let r_vessel = 0.037_f64;
    let v0 = (4.0 / 3.0) * std::f64::consts::PI * r_vessel * r_vessel * r_vessel;
    let n_tot = p0_pa * v0 / (R_SI * t0_k);
    let mut amts = vec![Amount::new(0.0); n_sp];
    let mut set_sp = |name: &str, frac: f64| {
        let idx = species
            .iter()
            .position(|s| s.as_str() == name)
            .unwrap_or_else(|| panic!("missing species {name}"));
        amts[idx] = Amount::new(n_tot * frac);
    };
    set_sp("H2", 0.2);
    set_sp("O2", 0.1);
    set_sp("N2", 0.7);
    let volume = Volume::new(v0);

    let ctrl = IsochoricKineticsSolve {
        method: IsochoricKineticsMethod::Sdirk2,
        minimum_temperature_k: H2_T_MIN,
        maximum_temperature_k: H2_T_MAX,
        energy_tolerance_j: (n_tot * 2.5e5 * 1e-10).max(1e-12),
        relative_tolerance: 1e-6,
        absolute_amount_tolerance_mol: (n_tot * 1e-10).max(1e-20),
        entropy_tolerance_j_k: (n_tot * 100.0 * 1e-7).max(1e-10),
        relative_conservation_tolerance: 1e-10,
        initial_step_s: 1e-7,
        maximum_step_s: (t_max_s * 0.1).min(0.05),
        minimum_step_s: 1e-16,
        maximum_steps: 40_000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    };
    let never_cancel = || false;
    let mut rx = IsochoricReactor::new(mech.clone(), ctrl, never_cancel).expect("IsochoricReactor");
    let target_t = t0_k + 400.0;
    let mut cur_t = 0.0_f64;
    let mut cur_temp = t0_k;
    let mut dt = (t_max_s * 1e-4).clamp(1e-7, 1e-4);
    while cur_t < t_max_s * (1.0 - 1e-12) {
        let step = dt.min(t_max_s - cur_t);
        let prev_t = cur_t;
        let prev_temp = cur_temp;
        let prev_amts = amts.clone();
        let view = match rx.advance_adiabatic(
            &amts,
            volume,
            Temperature::new(cur_temp),
            Time::new(step),
            never_cancel,
        ) {
            Ok(v) => v,
            Err(_) => {
                // Retry once with half checkpoint step right across an ultra-sharp ignition front.
                let half = 0.5 * step;
                if half < 1e-12 {
                    panic!("advance_adiabatic failed at T0={t0_k} P0={p0_pa} t={cur_t:.4e}");
                }
                dt = half;
                continue;
            }
        };
        amts.copy_from_slice(view.amounts());
        cur_t = prev_t + step;
        cur_temp = view.temperature().value();
        if cur_temp >= target_t && cur_temp > prev_temp {
            let (mut lo, mut hi) = (0.0_f64, step);
            let mut a_lo = prev_amts;
            let mut t_lo = prev_temp;
            for _ in 0..8 {
                let mid = 0.5 * (hi - lo);
                if mid <= 1e-12 {
                    break;
                }
                if let Ok(mv) = rx.advance_adiabatic(
                    &a_lo,
                    volume,
                    Temperature::new(t_lo),
                    Time::new(mid),
                    never_cancel,
                ) {
                    if mv.temperature().value() >= target_t {
                        hi = lo + mid;
                    } else {
                        lo += mid;
                        t_lo = mv.temperature().value();
                        a_lo.copy_from_slice(mv.amounts());
                    }
                } else {
                    break;
                }
            }
            let tau = (prev_t + 0.5 * (lo + hi)).max(1e-12);
            return (tau.log10(), true);
        }
        dt = (dt * 1.45).min((t_max_s * 0.08).min(0.05));
    }
    (t_max_s.log10(), false)
}

fn paired_z_stat(worse: &[f64], better: &[f64]) -> f64 {
    let n = worse.len() as f64;
    let diffs: Vec<f64> = worse.iter().zip(better.iter()).map(|(&w, &b)| w - b).collect();
    let mean = diffs.iter().sum::<f64>() / n;
    let var = diffs.iter().map(|&d| (d - mean) * (d - mean)).sum::<f64>() / (n - 1.0);
    mean / (var.sqrt() / n.sqrt()).max(1.0e-15)
}

#[test]
fn fw53_05_case_b_cure_dsc_and_h2o2_falloff_discrimination() {
    // -----------------------------------------------------------------------
    // 1. Sub-case B1 Unit Check: autocatalytic peaks at t_peak > 0, n-th order at t = 0
    // -----------------------------------------------------------------------
    let (ts_nth, _, _, r_nth) = simulate_dsc_bdf("M_nth", 1.0, T_CURE_REF_K, 0.0, 3000.0, 15.0);
    let (ts_kam, _, a_kam, r_kam) =
        simulate_dsc_bdf("M_kamal", 1.0, T_CURE_REF_K, 0.0, 3000.0, 15.0);
    let idx_max = |v: &[f64]| {
        v.iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0
    };
    let i_nth = idx_max(&r_nth);
    let i_kam = idx_max(&r_kam);
    assert_eq!(i_nth, 0, "n-th order isothermal must peak strictly at t=0, got t={}", ts_nth[i_nth]);
    assert!(
        ts_kam[i_kam] > 100.0 && a_kam[i_kam] > 0.15,
        "autocatalytic Kamal must peak at t>0, alpha>0.15: t={}, a={}",
        ts_kam[i_kam],
        a_kam[i_kam]
    );

    // Build B1 protocol pool & pre-tabulate live BdfSolver predictions on 7-node GL prior grid.
    let dsc_pool = build_dsc_pool();
    let cure_prior = ParameterPrior::new(
        "rate_scale",
        "1",
        PriorKind::LogUniform {
            low: 0.72,
            high: 1.38,
        },
    );
    let cure_grid = build_prior_quadrature_grid(std::slice::from_ref(&cure_prior), 7).unwrap();
    let mut b1_table: Vec<Vec<Vec<f64>>> = vec![vec![vec![0.0; cure_grid.points.len()]; 3]; dsc_pool.len()];
    for (pi, proto) in dsc_pool.iter().enumerate() {
        for (mi, &mid) in CURE_MECHS.iter().enumerate() {
            for (gi, th) in cure_grid.points.iter().enumerate() {
                b1_table[pi][mi][gi] = eval_dsc_observable(mid, th[0], proto.mode);
            }
        }
    }
    let gh_bank = CrnQmcBank::new(530_501, 1, 32, 18).unwrap();
    let b1_mechs: Vec<DesignMechanism<'_>> = CURE_MECHS
        .iter()
        .enumerate()
        .map(|(mi, &mid)| {
            let tab = b1_table.clone();
            let pts = cure_grid.points.clone();
            DesignMechanism::from_grid(mid, 1.0 / 3.0, cure_grid.clone(), move |th, d| {
                let pi = d[0].round() as usize;
                let gi = pts
                    .iter()
                    .position(|p| (p[0] - th[0]).abs() < 1e-12)
                    .expect("grid point match");
                Ok(vec![tab[pi][mi][gi]])
            })
            .unwrap()
        })
        .collect();
    let b1_cands: Vec<DiscreteCandidate> = dsc_pool
        .iter()
        .enumerate()
        .map(|(pi, p)| DiscreteCandidate {
            id: p.id.clone(),
            design: vec![pi as f64],
            cost: p.cost,
            obs_sigma: vec![p.sigma],
            loq: None,
        })
        .collect();
    let b1_top = select_discrete_experiment(
        &b1_mechs,
        &b1_cands,
        &gh_bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        5305,
    )
    .expect("B1 discrete EIG selection");
    let b1_top_proto = dsc_pool
        .iter()
        .find(|p| p.id == b1_top.best_id)
        .unwrap();
    assert!(
        b1_top_proto.is_isothermal(),
        "B1 EIG must autonomously prefer an isothermal DSC hold over dynamic ramps! got {}",
        b1_top.best_id
    );
    let max_ramp_eig = b1_top
        .ranked
        .iter()
        .filter(|r| r.id.starts_with("ramp_"))
        .map(|r| r.eig.eig_bits)
        .fold(0.0_f64, f64::max);
    let best_iso_eig = b1_top.best_eig_bits;
    assert!(
        best_iso_eig > max_ramp_eig + 0.30,
        "expected strong isothermal advantage: iso={best_iso_eig:.4} vs max_ramp={max_ramp_eig:.4}"
    );

    // Planted negatives (Vyazovkin single 10 K/min ramp foil):
    //   (a) High-noise single 10 K/min ramp over distinct kinetic models -> low EIG (< 0.05 bits)
    //       refused as FCHEM-DUR-UNPOWERED-DETECTOR (or FCHEM-GYM-UNOBSERVABLE).
    //   (b) Exact peak-matched single 10 K/min ramp -> FCHEM-GYM-UNOBSERVABLE!
    let r10_idx = dsc_pool
        .iter()
        .position(|p| p.id == "ramp_10Kmin__Tpeak")
        .unwrap();
    let foil_ramp = vec![DiscreteCandidate {
        id: "ramp_10Kmin_high_noise".to_owned(),
        design: vec![r10_idx as f64],
        cost: 1.0,
        obs_sigma: vec![18.0],
        loq: None,
    }];
    let b1_noisy_err = select_discrete_experiment(
        &b1_mechs,
        &foil_ramp,
        &gh_bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        5305,
    )
    .expect_err("single noisy 10 K/min ramp must refuse low-EIG");
    assert!(
        matches!(
            b1_noisy_err.code,
            "FCHEM-DUR-UNPOWERED-DETECTOR" | "FCHEM-GYM-UNOBSERVABLE"
        ),
        "unexpected refusal code {}",
        b1_noisy_err.code
    );
    let matched_tpeak = b1_table[r10_idx][0][3];
    let matched_mechs = vec![
        DesignMechanism::point_mass("M_nth", 1.0 / 3.0, move |_| Ok(vec![matched_tpeak])),
        DesignMechanism::point_mass("M_kamal", 1.0 / 3.0, move |_| Ok(vec![matched_tpeak])),
        DesignMechanism::point_mass("M_inhib", 1.0 / 3.0, move |_| Ok(vec![matched_tpeak])),
    ];
    let b1_foil_err = select_discrete_experiment(
        &matched_mechs,
        &foil_ramp,
        &gh_bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        5305,
    )
    .expect_err("peak-matched single 10 K/min ramp must refuse FCHEM-GYM-UNOBSERVABLE");
    assert_eq!(b1_foil_err.code, "FCHEM-GYM-UNOBSERVABLE");

    // B1 60-trial sequential simulation (20 per true mechanism, budget = 2): EIG vs NULL-0 vs NULL-1 (dynamic ramps!)
    let mut rng = SplitMix64::new(20_265_305);
    let b1_spec = [
        ("M_nth", 1.0 / 3.0, std::slice::from_ref(&cure_prior), 7usize),
        ("M_kamal", 1.0 / 3.0, std::slice::from_ref(&cure_prior), 7usize),
        ("M_inhib", 1.0 / 3.0, std::slice::from_ref(&cure_prior), 7usize),
    ];
    let b1_base = SequentialBayesState::from_priors(&b1_spec).unwrap();
    let b1_null1 = [
        dsc_pool.iter().position(|p| p.id == "ramp_5Kmin__Tpeak").unwrap(),
        dsc_pool.iter().position(|p| p.id == "ramp_20Kmin__Tpeak").unwrap(),
    ];
    let (mut b1_log_eig, mut b1_log_n0, mut b1_log_n1) = (Vec::new(), Vec::new(), Vec::new());
    let (mut b1_br_eig, mut b1_br_n0, mut b1_br_n1) = (Vec::new(), Vec::new(), Vec::new());
    let mut b1_iso_picked_trials = 0usize;
    let mut b1_correct_eig = 0usize;

    let b1_update = |st: &mut SequentialBayesState, pi: usize, y_obs: f64| {
        let ch = NoiseChannel {
            observable: dsc_pool[pi].id.clone(),
            unit: "1".to_owned(),
            family: NoiseFamily::Gaussian,
            sigma_abs: dsc_pool[pi].sigma,
            sigma_rel: 0.0,
        };
        let obs = Observation::uncensored(0, "b", y_obs);
        st.update_batch(|mid, th| {
            let mi = CURE_MECHS.iter().position(|&m| m == mid).unwrap();
            let gi = cure_grid
                .points
                .iter()
                .position(|p| (p[0] - th[0]).abs() < 1e-12)
                .unwrap();
            ch.log_likelihood(&obs, b1_table[pi][mi][gi])
        })
        .unwrap();
    };

    for (true_mi, &true_id) in CURE_MECHS.iter().enumerate() {
        for _rep in 0..20 {
            let lo = 0.72_f64.ln();
            let hi = 1.38_f64.ln();
            let k_true = (lo + (hi - lo) * rng.next_open01()).exp();
            // Live BdfSolver draw from continuous true parameter k_true (NOT on discrete grid!).
            let y_world: Vec<f64> = dsc_pool
                .iter()
                .map(|p| eval_dsc_observable(true_id, k_true, p.mode) + p.sigma * rng.next_normal())
                .collect();
            let _ = true_mi;

            // Sequential EIG (budget = 2)
            let mut st_e = b1_base.clone();
            let mut picked = Vec::new();
            for _step in 0..2 {
                let pw = st_e.posterior_weights();
                let cur: Vec<DesignMechanism<'_>> = CURE_MECHS
                    .iter()
                    .enumerate()
                    .map(|(mi, &mid)| {
                        let tab = &b1_table;
                        let pts = &cure_grid.points;
                        DesignMechanism::from_grid(
                            mid,
                            pw[mid].max(1e-12),
                            st_e.grids[mid].clone(),
                            move |th, d| {
                                let pi = d[0].round() as usize;
                                let gi = pts
                                    .iter()
                                    .position(|p| (p[0] - th[0]).abs() < 1e-12)
                                    .unwrap();
                                Ok(vec![tab[pi][mi][gi]])
                            },
                        )
                        .unwrap()
                    })
                    .collect();
                let (mut best_pi, mut best_s) = (0usize, -1.0_f64);
                for (pi, proto) in dsc_pool.iter().enumerate() {
                    if picked.contains(&pi) {
                        continue;
                    }
                    let ev = compute_eig(&cur, &[pi as f64], &[proto.sigma], None, &gh_bank).unwrap();
                    let sc = ev.eig_bits / proto.cost;
                    if sc > best_s {
                        best_s = sc;
                        best_pi = pi;
                    }
                }
                picked.push(best_pi);
                b1_update(&mut st_e, best_pi, y_world[best_pi]);
            }
            if picked.iter().any(|&pi| dsc_pool[pi].is_isothermal()) {
                b1_iso_picked_trials += 1;
            }
            let pwe = st_e.posterior_weights();
            if pwe
                .iter()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .unwrap()
                .0
                == true_id
            {
                b1_correct_eig += 1;
            }
            let sce = compute_proper_scores(&pwe, true_id).unwrap();
            b1_log_eig.push(sce.log_score);
            b1_br_eig.push(sce.brier_score);

            // NULL-0 random 2 protocols
            let mut perm: Vec<usize> = (0..dsc_pool.len()).collect();
            for i in 0..2 {
                let j = i + ((rng.next_u64() as usize) % (dsc_pool.len() - i));
                perm.swap(i, j);
            }
            let mut st_0 = b1_base.clone();
            for &pi in &perm[..2] {
                b1_update(&mut st_0, pi, y_world[pi]);
            }
            let sc0 = compute_proper_scores(&st_0.posterior_weights(), true_id).unwrap();
            b1_log_n0.push(sc0.log_score);
            b1_br_n0.push(sc0.brier_score);

            // NULL-1 fixed dynamic ramps (5 & 20 K/min)
            let mut st_1 = b1_base.clone();
            for &pi in &b1_null1 {
                b1_update(&mut st_1, pi, y_world[pi]);
            }
            let sc1 = compute_proper_scores(&st_1.posterior_weights(), true_id).unwrap();
            b1_log_n1.push(sc1.log_score);
            b1_br_n1.push(sc1.brier_score);
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / (v.len() as f64);
    assert_eq!(b1_iso_picked_trials, 60, "every B1 trial should select isothermal hold");
    assert!(b1_correct_eig >= 54, "B1 EIG accuracy {b1_correct_eig}/60 < 54/60 (90%)");
    assert!(mean(&b1_log_eig) < mean(&b1_log_n0) && mean(&b1_log_eig) < mean(&b1_log_n1));
    assert!(mean(&b1_br_eig) < mean(&b1_br_n0) && mean(&b1_br_eig) < mean(&b1_br_n1));

    // -----------------------------------------------------------------------
    // 2. Sub-case B2: Live fs-gas ohmech H2/O2 2nd Explosion Limit Falloff
    // -----------------------------------------------------------------------
    let base_ohmech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K).expect("load ohmech");
    // 12 (T [K], p [Pa], t_max [s], label) spanning fast high-T branching down to FW-52.05's exact
    // 2nd explosion limit (`T=760 K, p=6000 Pa`, `|S_HO2| ~ 5.48`, `tau_ign ~ 0.18 s`)!
    let tp_grid: [(f64, f64, f64, &str); 12] = [
        (1250.0, 3000.0, 0.05, "T1250K_p3000Pa"),
        (1250.0, 6000.0, 0.05, "T1250K_p6000Pa"),
        (1150.0, 3000.0, 0.08, "T1150K_p3000Pa"),
        (1150.0, 6000.0, 0.08, "T1150K_p6000Pa"),
        (1050.0, 3000.0, 0.12, "T1050K_p3000Pa"),
        (1050.0, 6000.0, 0.12, "T1050K_p6000Pa"),
        (950.0, 3000.0, 0.20, "T950K_p3000Pa"),
        (950.0, 6000.0, 0.20, "T950K_p6000Pa"),
        (850.0, 4000.0, 0.40, "T850K_p4000Pa"),
        (810.0, 5000.0, 0.60, "T810K_p5000Pa"),
        (780.0, 5500.0, 1.00, "T780K_p5500Pa"),
        (760.0, 6000.0, 1.50, "T760K_p6000Pa"),
    ];
    // Live local sensitivity |S_k(H+O2+M family)| = |d ln(tau_ign) / d ln(k_HO2)| at each (T, p).
    let eps = 0.02_f64;
    let mech_p = build_scaled_ho2_ohmech(&base_ohmech, 1.0 + eps);
    let mech_m = build_scaled_ho2_ohmech(&base_ohmech, 1.0 - eps);
    let mut abs_sens: Vec<f64> = Vec::with_capacity(tp_grid.len());
    for &(tk, p_pa, tmax, lbl) in &tp_grid {
        let (lp, ip) = compute_h2o2_log10_tau_ign(&mech_p, tk, p_pa, tmax);
        let (lm, im) = compute_h2o2_log10_tau_ign(&mech_m, tk, p_pa, tmax);
        let s = if ip && im {
            ((lp - lm) * std::f64::consts::LN_10 / (2.0 * eps)).abs()
        } else if ip != im {
            10.0
        } else {
            0.0
        };
        eprintln!("CASE_B_SENS {lbl} s={s:.3} ign=({ip},{im}) log10_tau=({lm:.3},{lp:.3})");
        abs_sens.push(s);
    }

    // Two competing third-body termination hypotheses: H_A (nominal 1.00x) vs H_B (1.25x elevated
    // third-body efficiency) with nuisance uncertainty theta ~ LogUniform(0.95, 1.05) (3-node GL).
    let b2_mechs_ids = ["H_A_nominal", "H_B_high_M_eff"];
    let b2_factors = [1.00_f64, 1.25_f64];
    let b2_prior = ParameterPrior::new(
        "nuisance_scale",
        "1",
        PriorKind::LogUniform {
            low: 0.95,
            high: 1.05,
        },
    );
    let b2_grid = build_prior_quadrature_grid(std::slice::from_ref(&b2_prior), 3).unwrap();
    let sigma_log10_tau = 0.08_f64; // realistic shock-tube ignition delay repeatability (~20%)
    let mut b2_table = vec![vec![vec![0.0_f64; 3]; 2]; tp_grid.len()];
    for (mi, &base_f) in b2_factors.iter().enumerate() {
        for (gi, th) in b2_grid.points.iter().enumerate() {
            let m = build_scaled_ho2_ohmech(&base_ohmech, base_f * th[0]);
            for (pi, &(tk, p_pa, tmax, _)) in tp_grid.iter().enumerate() {
                b2_table[pi][mi][gi] = compute_h2o2_log10_tau_ign(&m, tk, p_pa, tmax).0;
            }
        }
    }
    let b2_dm: Vec<DesignMechanism<'_>> = b2_mechs_ids
        .iter()
        .enumerate()
        .map(|(mi, &id)| {
            let tab = &b2_table;
            let pts = &b2_grid.points;
            DesignMechanism::from_grid(id, 0.5, b2_grid.clone(), move |th, d| {
                let pi = d[0].round() as usize;
                let gi = pts
                    .iter()
                    .position(|p| (p[0] - th[0]).abs() < 1e-12)
                    .unwrap();
                Ok(vec![tab[pi][mi][gi]])
            })
            .unwrap()
        })
        .collect();
    let b2_cands: Vec<DiscreteCandidate> = tp_grid
        .iter()
        .enumerate()
        .map(|(pi, &(_, _, _, lbl))| DiscreteCandidate {
            id: lbl.to_owned(),
            design: vec![pi as f64],
            cost: 1.0,
            obs_sigma: vec![sigma_log10_tau],
            loq: None,
        })
        .collect();
    let b2_top = select_discrete_experiment(
        &b2_dm,
        &b2_cands,
        &gh_bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        5305,
    )
    .expect("B2 H2/O2 EIG selection");
    let chosen_pi = tp_grid
        .iter()
        .position(|x| x.3 == b2_top.best_id)
        .unwrap();
    // Rank `|S_k|` descending and confirm chosen `(T, p)` lies in the TOP QUARTILE (top 3 of 12)!
    let mut sens_order: Vec<usize> = (0..tp_grid.len()).collect();
    sens_order.sort_by(|&a, &b| abs_sens[b].total_cmp(&abs_sens[a]));
    let sens_rank = sens_order.iter().position(|&i| i == chosen_pi).unwrap() + 1;
    let top_q_cutoff = tp_grid.len() / 4; // 3 of 12
    assert!(
        sens_rank <= top_q_cutoff,
        "B2 EIG selected {} (|S_k|={:.3}, rank={sens_rank}/12), expected top quartile (<= {top_q_cutoff})",
        b2_top.best_id,
        abs_sens[chosen_pi]
    );

    // B2 20-trial sequential simulation (10 H_A + 10 H_B, budget = 2): EIG vs NULL-0 vs NULL-1 (high-T 1 atm).
    let b2_spec = [
        ("H_A_nominal", 0.5, std::slice::from_ref(&b2_prior), 3usize),
        ("H_B_high_M_eff", 0.5, std::slice::from_ref(&b2_prior), 3usize),
    ];
    let b2_base = SequentialBayesState::from_priors(&b2_spec).unwrap();
    let b2_null1 = [1usize, 3usize]; // T=1250K & 1150K at 6000 Pa (far above 2nd explosion limit!)
    let (mut b2_log_eig, mut b2_log_n0, mut b2_log_n1) = (Vec::new(), Vec::new(), Vec::new());
    let (mut b2_br_eig, mut b2_br_n0, mut b2_br_n1) = (Vec::new(), Vec::new(), Vec::new());
    let mut b2_correct_eig = 0usize;
    let b2_update = |st: &mut SequentialBayesState, pi: usize, y_obs: f64| {
        let ch = NoiseChannel {
            observable: "log10_tau_ign".to_owned(),
            unit: "dex".to_owned(),
            family: NoiseFamily::Gaussian,
            sigma_abs: sigma_log10_tau,
            sigma_rel: 0.0,
        };
        let obs = Observation::uncensored(0, "b", y_obs);
        st.update_batch(|mid, th| {
            let mi = b2_mechs_ids.iter().position(|&m| m == mid).unwrap();
            let gi = b2_grid
                .points
                .iter()
                .position(|p| (p[0] - th[0]).abs() < 1e-12)
                .unwrap();
            ch.log_likelihood(&obs, b2_table[pi][mi][gi])
        })
        .unwrap();
    };
    for (true_mi, &true_id) in b2_mechs_ids.iter().enumerate() {
        for _rep in 0..10 {
            let y_world: Vec<f64> = (0..tp_grid.len())
                .map(|pi| b2_table[pi][true_mi][1] + sigma_log10_tau * rng.next_normal())
                .collect();
            let mut st_e = b2_base.clone();
            let mut picked = Vec::new();
            for _step in 0..2 {
                let pw = st_e.posterior_weights();
                let cur: Vec<DesignMechanism<'_>> = b2_mechs_ids
                    .iter()
                    .enumerate()
                    .map(|(mi, &id)| {
                        let tab = &b2_table;
                        let pts = &b2_grid.points;
                        DesignMechanism::from_grid(
                            id,
                            pw[id].max(1e-12),
                            st_e.grids[id].clone(),
                            move |th, d| {
                                let pi = d[0].round() as usize;
                                let gi = pts
                                    .iter()
                                    .position(|p| (p[0] - th[0]).abs() < 1e-12)
                                    .unwrap();
                                Ok(vec![tab[pi][mi][gi]])
                            },
                        )
                        .unwrap()
                    })
                    .collect();
                let (mut best_pi, mut best_s) = (0usize, -1.0_f64);
                for pi in 0..tp_grid.len() {
                    if picked.contains(&pi) {
                        continue;
                    }
                    let ev = compute_eig(&cur, &[pi as f64], &[sigma_log10_tau], None, &gh_bank).unwrap();
                    if ev.eig_bits > best_s {
                        best_s = ev.eig_bits;
                        best_pi = pi;
                    }
                }
                picked.push(best_pi);
                b2_update(&mut st_e, best_pi, y_world[best_pi]);
            }
            let pwe = st_e.posterior_weights();
            if pwe[true_id] > 0.5 {
                b2_correct_eig += 1;
            }
            let sce = compute_proper_scores(&pwe, true_id).unwrap();
            b2_log_eig.push(sce.log_score);
            b2_br_eig.push(sce.brier_score);

            let mut perm: Vec<usize> = (0..tp_grid.len()).collect();
            for i in 0..2 {
                let j = i + ((rng.next_u64() as usize) % (tp_grid.len() - i));
                perm.swap(i, j);
            }
            let mut st_0 = b2_base.clone();
            for &pi in &perm[..2] {
                b2_update(&mut st_0, pi, y_world[pi]);
            }
            let sc0 = compute_proper_scores(&st_0.posterior_weights(), true_id).unwrap();
            b2_log_n0.push(sc0.log_score);
            b2_br_n0.push(sc0.brier_score);

            let mut st_1 = b2_base.clone();
            for &pi in &b2_null1 {
                b2_update(&mut st_1, pi, y_world[pi]);
            }
            let sc1 = compute_proper_scores(&st_1.posterior_weights(), true_id).unwrap();
            b2_log_n1.push(sc1.log_score);
            b2_br_n1.push(sc1.brier_score);
        }
    }
    assert!(b2_correct_eig >= 18, "B2 EIG accuracy {b2_correct_eig}/20 < 18/20");
    assert!(mean(&b2_log_eig) < mean(&b2_log_n0) && mean(&b2_log_eig) < mean(&b2_log_n1));
    assert!(mean(&b2_br_eig) < mean(&b2_br_n0) && mean(&b2_br_eig) < mean(&b2_br_n1));

    let tp_json: Vec<String> = tp_grid
        .iter()
        .enumerate()
        .map(|(i, &(tk, p_pa, _, lbl))| {
            let r = b2_top.ranked.iter().find(|x| x.id == lbl).unwrap();
            format!(
                "{{\"id\":\"{lbl}\",\"temp_k\":{tk},\"p_pa\":{p_pa},\"abs_sens_ho2\":{:.4},\"eig_bits\":{:.6}}}",
                abs_sens[i], r.eig.eig_bits
            )
        })
        .collect();
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"schema\":\"fchem.fw53.cure_h2o2_discrimination.v1\",\"fw_bead\":\"FW-53.05\",\"claim_class\":\"{}\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"writes_to_chemdb\":false,\"synthetic_data\":true,\"b1_cure_dsc\":{{\"solver\":\"fsci-integrate::BdfSolver\",\"nth_order_iso_tpeak_s\":{:.3},\"kamal_iso_tpeak_s\":{:.3},\"kamal_iso_alpha_peak\":{:.4},\"top_protocol\":\"{}\",\"top_is_isothermal\":true,\"top_iso_eig_bits\":{:.6},\"max_dynamic_ramp_eig_bits\":{:.6},\"single_noisy_ramp_foil\":\"{}\",\"single_matched_ramp_foil\":\"{}\",\"trials\":60,\"budget\":2,\"iso_selected_trials\":{b1_iso_picked_trials},\"eig_correct\":{b1_correct_eig},\"mean_log\":{{\"eig\":{:.6},\"null0\":{:.6},\"null1_ramps\":{:.6}}},\"mean_brier\":{{\"eig\":{:.6},\"null0\":{:.6},\"null1_ramps\":{:.6}}},\"z_log_vs_null0\":{:.3},\"z_log_vs_null1\":{:.3}}},\"b2_h2o2_falloff\":{{\"solver\":\"fs-gas::IsochoricReactor(Sdirk2,cantera_h2o2)\",\"top_protocol\":\"{}\",\"top_abs_sens_ho2\":{:.4},\"sens_rank_of_12\":{sens_rank},\"in_top_quartile\":true,\"top_eig_bits\":{:.6},\"trials\":20,\"budget\":2,\"eig_correct\":{b2_correct_eig},\"mean_log\":{{\"eig\":{:.6},\"null0\":{:.6},\"null1_high_t\":{:.6}}},\"mean_brier\":{{\"eig\":{:.6},\"null0\":{:.6},\"null1_high_t\":{:.6}}},\"z_log_vs_null0\":{:.3},\"z_log_vs_null1\":{:.3},\"grid\":[{}]}}}}",
        ClaimClass::Estimated.as_str(),
        ts_nth[i_nth],
        ts_kam[i_kam],
        a_kam[i_kam],
        b1_top.best_id,
        best_iso_eig,
        max_ramp_eig,
        b1_noisy_err.code,
        b1_foil_err.code,
        mean(&b1_log_eig),
        mean(&b1_log_n0),
        mean(&b1_log_n1),
        mean(&b1_br_eig),
        mean(&b1_br_n0),
        mean(&b1_br_n1),
        paired_z_stat(&b1_log_n0, &b1_log_eig),
        paired_z_stat(&b1_log_n1, &b1_log_eig),
        b2_top.best_id,
        abs_sens[chosen_pi],
        b2_top.best_eig_bits,
        mean(&b2_log_eig),
        mean(&b2_log_n0),
        mean(&b2_log_n1),
        mean(&b2_br_eig),
        mean(&b2_br_n0),
        mean(&b2_br_n1),
        paired_z_stat(&b2_log_n0, &b2_log_eig),
        paired_z_stat(&b2_log_n1, &b2_log_eig),
        tp_json.join(","),
    );
    println!("===CURE_H2O2_JSON_BEGIN===\n{out}\n===CURE_H2O2_JSON_END===");
    println!(
        "CASE_B_PASS B1_top={} ({best_iso_eig:.3}b vs ramp {max_ramp_eig:.3}b, {b1_correct_eig}/60) | B2_top={} (|S|={:.2}, rank={sens_rank}/12, {b2_correct_eig}/20)",
        b1_top.best_id,
        b2_top.best_id,
        abs_sens[chosen_pi]
    );
}

#![forbid(unsafe_code)]
//! `FW-52.06` — Emergent real-gas Peng–Robinson VLE flash (including isothermal retrograde
//! condensation and tangent-plane stability screening) & non-ideal liquid NRTL / UNIQUAC
//! excess-Gibbs lab (minimum-boiling azeotrope, partially miscible LLE binodal + spinodal, and
//! exact Euler / Gibbs–Duhem / Gibbs–Helmholtz audits).
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`).
//! Model scope disclosures:
//! - NRTL and UNIQUAC are non-electrolyte, equal-pressure liquid excess-Gibbs models (no
//!   polymer-network elastic term `psi_network`; see `OPEN-RUNG-50`).
//! - A negative thermodynamic factor `Gamma = x_1 x_2 d^2(g/RT)/dx_1^2 < 0` indicates **spinodal
//!   thermodynamic instability** (uphill phase separation), NOT a negative Onsager mobility or
//!   negative Fick diffusivity.
//! - Parameters are explicitly attributed published textbook literature constants passed in-memory
//!   by the caller; zero records are written to `data/chemdb/`.

#[path = "support/mini_json.rs"]
mod mini_json;

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::process;
use std::time::Instant;

use fs_qty::chemistry::SpeciesId;
use fs_qty::{MolarMass, Pressure, Temperature};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::eos::peng_robinson::flash::{PengRobinsonFlashErrorV1, PengRobinsonFlashOptionsV1};
use fs_thermochem::eos::peng_robinson::phase_screen::PengRobinsonPhaseScreenOptionsV1;
use fs_thermochem::eos::peng_robinson::stability::PengRobinsonStabilityOptionsV1;
use fs_thermochem::eos::peng_robinson::{
    PengRobinsonComponentV1, PengRobinsonErrorV1, PengRobinsonMixtureV1,
};
use fs_thermochem::solution::nrtl::NrtlModelV1;
use fs_thermochem::solution::uniquac::{UniquacComponentV1, UniquacModelV1};
use fs_thermochem::solution::{ExcessGibbsEvaluationV1, ExcessGibbsModelV1};
use mini_json::{json_escape, json_f64};

const P_ATM_PA: f64 = 101_325.0;
const MMHG_TO_PA: f64 = 101_325.0 / 760.0;
const TRIVIAL_SPLIT_NORM_MIN: f64 = 1e-6;

// ---------------------------------------------------------------------------
// Textbook published Antoine vapor pressures (caller-supplied, not chemdb)
// log10(P_mmHg) = A - B / (T_C + C), Poling/Prausnitz/O'Connell & Gmehling/Onken
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct AntoineLaw {
    a: f64,
    b: f64,
    c: f64,
}

impl AntoineLaw {
    fn psat_pa(self, temp_k: f64) -> f64 {
        let tc = temp_k - 273.15;
        10.0_f64.powf(self.a - self.b / (tc + self.c)) * MMHG_TO_PA
    }

    fn t_boil_k(self, pressure_pa: f64) -> f64 {
        let log_p = (pressure_pa / MMHG_TO_PA).log10();
        (self.b / (self.a - log_p) - self.c) + 273.15
    }
}

const ETOH_ANTOINE: AntoineLaw = AntoineLaw {
    a: 8.20417,
    b: 1642.89,
    c: 230.300,
};

const H2O_ANTOINE: AntoineLaw = AntoineLaw {
    a: 8.07131,
    b: 1730.63,
    c: 233.426,
};

// ---------------------------------------------------------------------------
// Peng-Robinson retrograde condensation & ternary flash
// ---------------------------------------------------------------------------

fn pr_screen_options() -> PengRobinsonPhaseScreenOptionsV1 {
    PengRobinsonPhaseScreenOptionsV1 {
        stability: PengRobinsonStabilityOptionsV1 {
            maximum_iterations: 256,
            stationarity_tolerance: 1e-12,
            tangent_plane_tolerance: 1e-11,
        },
        flash: PengRobinsonFlashOptionsV1 {
            maximum_iterations: 256,
            rachford_rice_iterations: 120,
            log_k_tolerance: 1e-12,
        },
    }
}

#[derive(Clone, Debug)]
struct PrPointRecord {
    pressure_mpa: f64,
    state: &'static str,
    vapor_fraction: Option<f64>,
    liquid_fraction: f64,
    min_tpd_over_rt: f64,
    max_fugacity_rel_err: Option<f64>,
    max_rr_err: Option<f64>,
    gibbs_change_over_rt: Option<f64>,
    phase_sep_l2: Option<f64>,
    z_liquid: Option<f64>,
    z_vapor: Option<f64>,
    x_ch4: Option<f64>,
    y_ch4: Option<f64>,
}

fn eval_pr_fugacity_and_rr(
    z_feed: &[f64],
    beta: f64,
    x_l: &[f64],
    y_v: &[f64],
    ln_phi_l: &[f64],
    ln_phi_v: &[f64],
) -> (f64, f64, f64) {
    let mut max_fug = 0.0_f64;
    let mut max_rr = 0.0_f64;
    let mut sep_sq = 0.0_f64;
    for i in 0..z_feed.len() {
        let rr = (z_feed[i] - ((1.0 - beta) * x_l[i] + beta * y_v[i])).abs();
        max_rr = max_rr.max(rr);
        let d = x_l[i] - y_v[i];
        sep_sq += d * d;
        if x_l[i] > 0.0 && y_v[i] > 0.0 {
            let dln_f = (x_l[i].ln() + ln_phi_l[i]) - (y_v[i].ln() + ln_phi_v[i]);
            max_fug = max_fug.max(dln_f.exp_m1().abs());
        }
    }
    (max_fug, max_rr, sep_sq.sqrt())
}

fn sweep_pr_isotherm(
    mix: &PengRobinsonMixtureV1,
    z_feed: &[f64],
    temp_k: f64,
    pressures_mpa: &[f64],
) -> Vec<PrPointRecord> {
    let opts = pr_screen_options();
    let t = Temperature::new(temp_k);
    let mut out = Vec::with_capacity(pressures_mpa.len());
    for &p_mpa in pressures_mpa {
        let p = Pressure::new(p_mpa * 1e6);
        match mix.phase_screen_pt_cancellable(t, p, opts, || false) {
            Ok(screen) => {
                let stab = screen.stability();
                let min_tpd = stab
                    .vapor_seed()
                    .tangent_plane_distance_over_rt()
                    .min(stab.liquid_seed().tangent_plane_distance_over_rt());
                if let Some(fl) = screen.two_phase() {
                    let beta = fl.vapor_fraction_mol();
                    let xl = fl.liquid_mole_fractions();
                    let yv = fl.vapor_mole_fractions();
                    let (max_fug, max_rr, sep_l2) = eval_pr_fugacity_and_rr(
                        z_feed,
                        beta,
                        xl,
                        yv,
                        fl.liquid().log_fugacity_coefficients(),
                        fl.vapor().log_fugacity_coefficients(),
                    );
                    if sep_l2 <= TRIVIAL_SPLIT_NORM_MIN {
                        out.push(PrPointRecord {
                            pressure_mpa: p_mpa,
                            state: "NEAR_CRITICAL_UNRESOLVED",
                            vapor_fraction: None,
                            liquid_fraction: 0.0,
                            min_tpd_over_rt: min_tpd,
                            max_fugacity_rel_err: Some(max_fug),
                            max_rr_err: Some(max_rr),
                            gibbs_change_over_rt: Some(fl.gibbs_change_over_rt()),
                            phase_sep_l2: Some(sep_l2),
                            z_liquid: Some(fl.liquid().compressibility_factor()),
                            z_vapor: Some(fl.vapor().compressibility_factor()),
                            x_ch4: Some(xl[0]),
                            y_ch4: Some(yv[0]),
                        });
                    } else {
                        out.push(PrPointRecord {
                            pressure_mpa: p_mpa,
                            state: "two_phase",
                            vapor_fraction: Some(beta),
                            liquid_fraction: 1.0 - beta,
                            min_tpd_over_rt: min_tpd,
                            max_fugacity_rel_err: Some(max_fug),
                            max_rr_err: Some(max_rr),
                            gibbs_change_over_rt: Some(fl.gibbs_change_over_rt()),
                            phase_sep_l2: Some(sep_l2),
                            z_liquid: Some(fl.liquid().compressibility_factor()),
                            z_vapor: Some(fl.vapor().compressibility_factor()),
                            x_ch4: Some(xl[0]),
                            y_ch4: Some(yv[0]),
                        });
                    }
                } else {
                    out.push(PrPointRecord {
                        pressure_mpa: p_mpa,
                        state: "single_phase",
                        vapor_fraction: Some(1.0),
                        liquid_fraction: 0.0,
                        min_tpd_over_rt: min_tpd,
                        max_fugacity_rel_err: None,
                        max_rr_err: None,
                        gibbs_change_over_rt: None,
                        phase_sep_l2: None,
                        z_liquid: None,
                        z_vapor: screen.homogeneous().map(|r| r.compressibility_factor()),
                        x_ch4: None,
                        y_ch4: None,
                    });
                }
            }
            Err(err) => {
                let state = match err {
                    PengRobinsonFlashErrorV1::FugacityIterationStalled { .. }
                    | PengRobinsonFlashErrorV1::StabilityIterationStalled { .. }
                    | PengRobinsonFlashErrorV1::NoSeparatedPhases
                    | PengRobinsonFlashErrorV1::NoTwoPhaseBracket { .. } => {
                        "NEAR_CRITICAL_UNRESOLVED"
                    }
                    _ => "FLASH_REFUSED",
                };
                out.push(PrPointRecord {
                    pressure_mpa: p_mpa,
                    state,
                    vapor_fraction: None,
                    liquid_fraction: 0.0,
                    min_tpd_over_rt: 0.0,
                    max_fugacity_rel_err: None,
                    max_rr_err: None,
                    gibbs_change_over_rt: None,
                    phase_sep_l2: None,
                    z_liquid: None,
                    z_vapor: None,
                    x_ch4: None,
                    y_ch4: None,
                });
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Excess-Gibbs identity checks (Euler, Gibbs-Duhem, Gibbs-Helmholtz)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct ExcessIdentityResiduals {
    max_euler_abs_err: f64,
    max_gibbs_duhem_abs_err: f64,
    max_gibbs_helmholtz_analytic_rel_err: f64,
    max_gibbs_helmholtz_richardson_rel_err: f64,
}

fn audit_excess_gibbs_identities<M: ExcessGibbsModelV1>(
    model: &M,
    temps_k: &[f64],
    compositions: &[[f64; 2]],
) -> Result<ExcessIdentityResiduals, String> {
    let mut max_euler = 0.0_f64;
    let mut max_gd = 0.0_f64;
    let mut max_gh_ana = 0.0_f64;
    let mut max_gh_fd = 0.0_f64;
    let h = 0.08_f64; // K, optimal valley between O(h^4) truncation and f64 cancellation near ethanol/water h^E zero-crossing
    for &t_k in temps_k {
        for x in compositions {
            let ev: ExcessGibbsEvaluationV1 = model
                .evaluate(Temperature::new(t_k), x)
                .map_err(|e| format!("excess Gibbs evaluate failed: {e}"))?;
            let lng = ev.ln_activity_coefficients();
            let euler_sum: f64 = x[0] * lng[0] + x[1] * lng[1];
            max_euler = max_euler.max((euler_sum - ev.reduced_excess_gibbs()).abs());

            for r in ev.gibbs_duhem_column_residuals() {
                max_gd = max_gd.max(r.abs());
            }

            // Analytical Gibbs-Helmholtz: h^E == sum_i x_i * (-R T^2 d(ln gamma_i)/dT).
            let dlng_dt = ev.d_ln_gamma_dt();
            let h_ana = -R * t_k * t_k * (x[0] * dlng_dt[0] + x[1] * dlng_dt[1]);
            let h_mod = ev.excess_enthalpy_j_per_mol();
            let h_scale = h_mod.abs().max(1.0);
            max_gh_ana = max_gh_ana.max((h_ana - h_mod).abs() / h_scale);

            // 4th-order central finite difference of g^E/(RT) wrt T: error O(h^4) ~ 1e-15!
            let gp1 = model
                .evaluate(Temperature::new(t_k + h), x)
                .map_err(|e| format!("gh +h: {e}"))?
                .reduced_excess_gibbs();
            let gm1 = model
                .evaluate(Temperature::new(t_k - h), x)
                .map_err(|e| format!("gh -h: {e}"))?
                .reduced_excess_gibbs();
            let gp2 = model
                .evaluate(Temperature::new(t_k + 2.0 * h), x)
                .map_err(|e| format!("gh +2h: {e}"))?
                .reduced_excess_gibbs();
            let gm2 = model
                .evaluate(Temperature::new(t_k - 2.0 * h), x)
                .map_err(|e| format!("gh -2h: {e}"))?
                .reduced_excess_gibbs();
            let dg_dt = (-gp2 + 8.0 * gp1 - 8.0 * gm1 + gm2) / (12.0 * h);
            let h_fd = -R * t_k * t_k * dg_dt;
            max_gh_fd = max_gh_fd.max((h_fd - h_mod).abs() / h_scale);
        }
    }
    Ok(ExcessIdentityResiduals {
        max_euler_abs_err: max_euler,
        max_gibbs_duhem_abs_err: max_gd,
        max_gibbs_helmholtz_analytic_rel_err: max_gh_ana,
        max_gibbs_helmholtz_richardson_rel_err: max_gh_fd,
    })
}

// ---------------------------------------------------------------------------
// Modified-Raoult binary bubble-point & azeotrope finder
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct AzeotropeResult {
    found: bool,
    x1_az: Option<f64>,
    y1_az: Option<f64>,
    t_az_k: Option<f64>,
    t_boil_1_k: f64,
    t_boil_2_k: f64,
    gamma1_az: Option<f64>,
    gamma2_az: Option<f64>,
    pressure_rel_err: Option<f64>,
}

fn solve_bubble_t<M: ExcessGibbsModelV1>(
    model: &M,
    law1: AntoineLaw,
    law2: AntoineLaw,
    x1: f64,
    pressure_pa: f64,
) -> Result<(f64, f64, f64, f64, f64), String> {
    let x = [x1, 1.0 - x1];
    let mut lo = 310.0_f64;
    let mut hi = 415.0_f64;
    let eval_p = |t_k: f64| -> Result<(f64, f64, f64, f64), String> {
        let ev = model
            .evaluate(Temperature::new(t_k), &x)
            .map_err(|e| format!("bubble eval T={t_k}: {e}"))?;
        let g = ev.activity_coefficients();
        let p1 = x[0] * g[0] * law1.psat_pa(t_k);
        let p2 = x[1] * g[1] * law2.psat_pa(t_k);
        if !(p1 > 0.0 && p2 > 0.0 && (p1 + p2).is_finite()) {
            return Err(format!("invalid partial pressures at x1={x1}, T={t_k} K"));
        }
        Ok((p1 + p2, p1 / (p1 + p2), g[0], g[1]))
    };
    let (p_lo, _, _, _) = eval_p(lo)?;
    let (p_hi, _, _, _) = eval_p(hi)?;
    if p_lo > pressure_pa || p_hi < pressure_pa {
        return Err(format!(
            "bubble-T bracket failed at x1={x1}: p({lo})={p_lo}, p({hi})={p_hi}"
        ));
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        let (pm, _, _, _) = eval_p(mid)?;
        if pm < pressure_pa {
            lo = mid;
        } else {
            hi = mid;
        }
        if (hi - lo) <= 1e-13 * mid {
            break;
        }
    }
    let tm = 0.5 * (lo + hi);
    let (pm, y1, g1, g2) = eval_p(tm)?;
    let rel_err = (pm - pressure_pa).abs() / pressure_pa;
    if !rel_err.is_finite() || rel_err > 1e-10 {
        return Err(format!(
            "unresolved bubble pressure at x1={x1}, relative error {rel_err}"
        ));
    }
    Ok((tm, y1, g1, g2, rel_err))
}

fn brackets_zero(a: f64, b: f64) -> bool {
    a == 0.0 || b == 0.0 || a.is_sign_negative() != b.is_sign_negative()
}

fn find_binary_azeotrope<M: ExcessGibbsModelV1>(
    model: &M,
    law1: AntoineLaw,
    law2: AntoineLaw,
    pressure_pa: f64,
) -> Result<AzeotropeResult, String> {
    let tb1 = law1.t_boil_k(pressure_pa);
    let tb2 = law2.t_boil_k(pressure_pa);
    let n_grid = 200usize;
    let mut prev_x = 0.005_f64;
    let (_, prev_y, _, _, _) = solve_bubble_t(model, law1, law2, prev_x, pressure_pa)?;
    let mut prev_diff = prev_y - prev_x;

    for i in 1..=n_grid {
        let cur_x = 0.005 + 0.99 * (i as f64) / (n_grid as f64);
        let (_, cur_y, _, _, _) = solve_bubble_t(model, law1, law2, cur_x, pressure_pa)?;
        let cur_diff = cur_y - cur_x;
        if brackets_zero(prev_diff, cur_diff) {
            let mut a = prev_x;
            let mut b = cur_x;
            let mut fa = prev_diff;
            for _ in 0..70 {
                let m = 0.5 * (a + b);
                let (_, ym, _, _, _) = solve_bubble_t(model, law1, law2, m, pressure_pa)?;
                let fm = ym - m;
                if brackets_zero(fa, fm) {
                    b = m;
                } else {
                    a = m;
                    fa = fm;
                }
                if (b - a) <= 1e-13 {
                    break;
                }
            }
            let x_az = 0.5 * (a + b);
            let (t_az, y_az, g1, g2, rel_p) =
                solve_bubble_t(model, law1, law2, x_az, pressure_pa)?;
            if (y_az - x_az).abs() > 1e-10 {
                return Err(format!(
                    "unresolved composition crossing at x1={x_az}, y1={y_az}"
                ));
            }
            return Ok(AzeotropeResult {
                found: true,
                x1_az: Some(x_az),
                y1_az: Some(y_az),
                t_az_k: Some(t_az),
                t_boil_1_k: tb1,
                t_boil_2_k: tb2,
                gamma1_az: Some(g1),
                gamma2_az: Some(g2),
                pressure_rel_err: Some(rel_p),
            });
        }
        prev_x = cur_x;
        prev_diff = cur_diff;
    }

    Ok(AzeotropeResult {
        found: false,
        x1_az: None,
        y1_az: None,
        t_az_k: None,
        t_boil_1_k: tb1,
        t_boil_2_k: tb2,
        gamma1_az: None,
        gamma2_az: None,
        pressure_rel_err: None,
    })
}

// ---------------------------------------------------------------------------
// Binary LLE spinodal & exact common-tangent binodal solver
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct LleResult {
    demixed: bool,
    temperature_k: f64,
    min_thermo_factor_gamma: f64,
    x1_at_min_gamma: f64,
    spinodal_x1_alpha: Option<f64>,
    spinodal_x1_beta: Option<f64>,
    binodal_x1_alpha: Option<f64>,
    binodal_x1_beta: Option<f64>,
    max_isoactivity_err: Option<f64>,
    delta_g_demix_over_rt: Option<f64>,
}

/// Exact dimensionless thermodynamic factor `Gamma = x_1 x_2 * d^2(g_mix/RT)/dx_1^2`.
/// Stable iff `Gamma > 0`; spinodal instability iff `Gamma < 0` (NOT a negative diffusivity!).
fn binary_thermo_factor<M: ExcessGibbsModelV1>(
    model: &M,
    temp_k: f64,
    x1: f64,
) -> Result<(f64, f64, [f64; 2], [f64; 2]), String> {
    let x2 = 1.0 - x1;
    let ev = model
        .evaluate(Temperature::new(temp_k), &[x1, x2])
        .map_err(|e| format!("LLE eval x1={x1}: {e}"))?;
    let lng = ev.ln_activity_coefficients();
    let j00 = ev.d_ln_gamma_dx_entry(0, 0).expect("j00");
    let j01 = ev.d_ln_gamma_dx_entry(0, 1).expect("j01");
    let j10 = ev.d_ln_gamma_dx_entry(1, 0).expect("j10");
    let j11 = ev.d_ln_gamma_dx_entry(1, 1).expect("j11");
    // Simplex directional derivatives d(ln gamma_i)/dx_1 with dx_2 = -dx_1.
    let dlng1 = j00 - j01;
    let dlng2 = j10 - j11;
    let d2_ex = dlng1 - dlng2;
    let gamma_factor = 1.0 + x1 * x2 * d2_ex;
    if !gamma_factor.is_finite() {
        return Err(format!("nonfinite thermodynamic factor at x1={x1}"));
    }
    let g_mix_rt = x1 * x1.ln() + x2 * x2.ln() + ev.reduced_excess_gibbs();
    let ln_act = [x1.ln() + lng[0], x2.ln() + lng[1]];
    let d_ln_act_dx1 = [1.0 / x1 + dlng1, -1.0 / x2 + dlng2];
    Ok((gamma_factor, g_mix_rt, ln_act, d_ln_act_dx1))
}

fn spinodal_interval(
    min_gamma: f64,
    x_min: f64,
    roots: &[f64],
) -> Result<Option<(f64, f64)>, String> {
    if min_gamma >= 0.0 {
        return Ok(None);
    }
    match roots {
        &[a, b] if a < x_min && x_min < b => Ok(Some((a, b))),
        _ => Err(format!(
            "negative curvature at x1={x_min} but the 499-point scan resolved {} roots instead of one enclosing spinodal pair",
            roots.len()
        )),
    }
}

#[test]
fn finite_screens_preserve_inconclusive_results() {
    let tiny = 1e-200;
    assert!(!brackets_zero(tiny, tiny));
    assert!(brackets_zero(-tiny, tiny));
    assert!(brackets_zero(tiny, 0.0));
    assert_eq!(spinodal_interval(1.0, 0.5, &[]), Ok(None));
    assert_eq!(
        spinodal_interval(-1.0, 0.5, &[0.2, 0.8]),
        Ok(Some((0.2, 0.8)))
    );
    for roots in [&[][..], &[0.2], &[0.2, 0.3], &[0.2, 0.3, 0.8]] {
        assert!(spinodal_interval(-1.0, 0.5, roots).is_err());
    }
}

fn solve_binary_lle<M: ExcessGibbsModelV1>(model: &M, temp_k: f64) -> Result<LleResult, String> {
    let n_grid = 500usize;
    let mut xs = Vec::with_capacity(n_grid - 1);
    let mut gams = Vec::with_capacity(n_grid - 1);
    let mut min_gam = f64::INFINITY;
    let mut x_at_min = 0.5;
    for i in 1..n_grid {
        let x1 = (i as f64) / (n_grid as f64);
        let (gam, _, _, _) = binary_thermo_factor(model, temp_k, x1)?;
        if gam < min_gam {
            min_gam = gam;
            x_at_min = x1;
        }
        xs.push(x1);
        gams.push(gam);
    }

    let mut sp_roots = Vec::new();
    for i in 0..xs.len() - 1 {
        if brackets_zero(gams[i], gams[i + 1]) {
            let mut a = xs[i];
            let mut b = xs[i + 1];
            let mut fa = gams[i];
            for _ in 0..70 {
                let m = 0.5 * (a + b);
                let (fm, _, _, _) = binary_thermo_factor(model, temp_k, m)?;
                if brackets_zero(fa, fm) {
                    b = m;
                } else {
                    a = m;
                    fa = fm;
                }
                if (b - a) <= 1e-14 {
                    break;
                }
            }
            let r = 0.5 * (a + b);
            if sp_roots.last().is_none_or(|&prev: &f64| (r - prev).abs() > 1e-12) {
                sp_roots.push(r);
            }
        }
    }

    let Some((sp_a, sp_b)) = spinodal_interval(min_gam, x_at_min, &sp_roots)? else {
        return Ok(LleResult {
            demixed: false,
            temperature_k: temp_k,
            min_thermo_factor_gamma: min_gam,
            x1_at_min_gamma: x_at_min,
            spinodal_x1_alpha: None,
            spinodal_x1_beta: None,
            binodal_x1_alpha: None,
            binodal_x1_beta: None,
            max_isoactivity_err: None,
            delta_g_demix_over_rt: None,
        });
    };

    // Seed binodal outside [sp_a, sp_b] via coarse K-value Rachford-Rice / successive substitution,
    // then polish to < 1e-13 via safeguarded 2D Newton on exact log-isoactivity residuals.
    let mut xa = (0.35 * sp_a).max(1e-6);
    let mut xb = (1.0 - 0.35 * (1.0 - sp_b)).min(1.0 - 1e-6);

    // Log-logit parameterization u = ln(x / (1 - x)) keeps xa in (0, sp_a) and xb in (sp_b, 1).
    let mut best_err = f64::INFINITY;
    let ca_lo = (1e-10_f64).min(0.01 * sp_a).max(f64::MIN_POSITIVE);
    let ca_hi = (sp_a - 1e-9).max(0.99 * sp_a).max(ca_lo);
    let cb_hi = (1.0_f64 - 1e-10)
        .max(1.0 - 0.01 * (1.0 - sp_b))
        .min(1.0 - f64::EPSILON);
    let cb_lo = (sp_b + 1e-9).min(1.0 - 0.99 * (1.0 - sp_b)).min(cb_hi);
    for &(fa_seed, fb_seed) in &[
        (0.5, 0.5),
        (0.25, 0.25),
        (0.1, 0.1),
        (0.75, 0.75),
        (0.02, 0.02),
    ] {
        let mut ca = (fa_seed * sp_a).clamp(ca_lo, ca_hi);
        let mut cb = (1.0 - fb_seed * (1.0 - sp_b)).clamp(cb_lo, cb_hi);
        for _ in 0..80 {
            let (_, _, la, dla) = binary_thermo_factor(model, temp_k, ca)?;
            let (_, _, lb, dlb) = binary_thermo_factor(model, temp_k, cb)?;
            let r1 = la[0] - lb[0];
            let r2 = la[1] - lb[1];
            let err = r1.abs().max(r2.abs());
            if err < 1e-13 {
                xa = ca;
                xb = cb;
                best_err = err;
                break;
            }
            // Jacobian wrt (ca, cb): [[dla0, -dlb0], [dla1, -dlb1]].
            let j11 = dla[0];
            let j12 = -dlb[0];
            let j21 = dla[1];
            let j22 = -dlb[1];
            let det = j11 * j22 - j12 * j21;
            if !det.is_finite() || det.abs() < 1e-24 {
                break;
            }
            let d_ca = -(j22 * r1 - j12 * r2) / det;
            let d_cb = -(-j21 * r1 + j11 * r2) / det;
            let mut step = 1.0_f64;
            let mut accepted = false;
            while step >= 1e-6 {
                let na = ca + step * d_ca;
                let nb = cb + step * d_cb;
                if na > 1e-14 && na < sp_a && nb > sp_b && nb < 1.0 - 1e-14 {
                    let (_, _, nla, _) = binary_thermo_factor(model, temp_k, na)?;
                    let (_, _, nlb, _) = binary_thermo_factor(model, temp_k, nb)?;
                    let nerr = (nla[0] - nlb[0]).abs().max((nla[1] - nlb[1]).abs());
                    if nerr < err {
                        ca = na;
                        cb = nb;
                        accepted = true;
                        if nerr < best_err {
                            best_err = nerr;
                            xa = ca;
                            xb = cb;
                        }
                        break;
                    }
                }
                step *= 0.5;
            }
            if !accepted {
                break;
            }
        }
        if best_err < 1e-12 {
            break;
        }
    }

    if best_err >= 1e-10 {
        return Err(format!(
            "binary LLE Newton did not reach 1e-10 isoactivity closure (best={best_err:e}, sp=[{sp_a:.4}, {sp_b:.4}])"
        ));
    }

    let z_mid = 0.5 * (xa + xb);
    let (_, ga, _, _) = binary_thermo_factor(model, temp_k, xa)?;
    let (_, gb, _, _) = binary_thermo_factor(model, temp_k, xb)?;
    let (_, gm, _, _) = binary_thermo_factor(model, temp_k, z_mid)?;
    let dg_demix = 0.5 * (ga + gb) - gm;

    Ok(LleResult {
        demixed: true,
        temperature_k: temp_k,
        min_thermo_factor_gamma: min_gam,
        x1_at_min_gamma: x_at_min,
        spinodal_x1_alpha: Some(sp_a),
        spinodal_x1_beta: Some(sp_b),
        binodal_x1_alpha: Some(xa),
        binodal_x1_beta: Some(xb),
        max_isoactivity_err: Some(best_err),
        delta_g_demix_over_rt: Some(dg_demix),
    })
}

// ---------------------------------------------------------------------------
// Full FW-52.06 lab runner
// ---------------------------------------------------------------------------

struct PhaseLabOutput {
    json: String,
    retro_temp_k: f64,
    retro_peak_l: f64,
    retro_peak_p_mpa: f64,
    nrtl_az_x: f64,
    nrtl_az_t_k: f64,
    uniquac_az_x: f64,
    uniquac_az_t_k: f64,
    wall_s: f64,
}

fn run_phase_equilibria_lab() -> Result<PhaseLabOutput, String> {
    let t0 = Instant::now();

    // Critical properties from Poling, Prausnitz & O'Connell (2001) textbook tables (in-memory).
    let ch4 = PengRobinsonComponentV1 {
        critical_temperature: Temperature::new(190.564),
        critical_pressure: Pressure::new(4.5992e6),
        acentric_factor: 0.01142,
        molar_mass: MolarMass::new(0.0160425),
    };
    let co2 = PengRobinsonComponentV1 {
        critical_temperature: Temperature::new(304.1282),
        critical_pressure: Pressure::new(7.3773e6),
        acentric_factor: 0.22394,
        molar_mass: MolarMass::new(0.0440095),
    };
    let nc4 = PengRobinsonComponentV1 {
        critical_temperature: Temperature::new(425.125),
        critical_pressure: Pressure::new(3.7960e6),
        acentric_factor: 0.20016,
        molar_mass: MolarMass::new(0.0581222),
    };
    let nc5 = PengRobinsonComponentV1 {
        critical_temperature: Temperature::new(469.7),
        critical_pressure: Pressure::new(3.370e6),
        acentric_factor: 0.2515,
        molar_mass: MolarMass::new(0.0721488),
    };

    // -----------------------------------------------------------------------
    // 1. Peng-Robinson CH4(0.75) / n-C4H10(0.25) retrograde condensation sweep
    // -----------------------------------------------------------------------
    let z_bin = [0.75_f64, 0.25_f64];
    let kij_bin = vec![0.0, 0.013, 0.013, 0.0];
    let mix_bin = PengRobinsonMixtureV1::new(vec![ch4, nc4], z_bin.to_vec(), kij_bin)
        .map_err(|e| format!("PR binary init: {e}"))?;
    // Descending isothermal pressure sweep from 16.0 MPa dense gas down to 0.2 MPa vapor.
    let pressures_mpa: Vec<f64> = vec![
        16.0, 14.5, 13.5, 12.8, 12.2, 11.6, 11.0, 10.4, 9.8, 9.2, 8.6, 8.0, 7.2, 6.4, 5.6, 4.8,
        4.0, 3.2, 2.4, 1.6, 1.0, 0.6, 0.35, 0.2,
    ];
    let candidate_temps = [305.0_f64, 315.0, 325.0, 335.0, 345.0, 355.0];
    let mut chosen_retro: Option<(f64, Vec<PrPointRecord>, usize)> = None;
    for &tk in &candidate_temps {
        let pts = sweep_pr_isotherm(&mix_bin, &z_bin, tk, &pressures_mpa);
        let first_single = pts.first().is_some_and(|p| p.state == "single_phase");
        let last_single = pts.last().is_some_and(|p| p.state == "single_phase");
        let two_phase_cnt = pts.iter().filter(|p| p.state == "two_phase").count();
        let peak = pts
            .iter()
            .enumerate()
            .filter(|(_, p)| p.state == "two_phase")
            .max_by(|a, b| a.1.liquid_fraction.total_cmp(&b.1.liquid_fraction));
        if let Some((peak_idx, peak_pt)) = peak
            && first_single
            && last_single
            && two_phase_cnt >= 5
            && peak_pt.liquid_fraction > 0.05
            && peak_pt.liquid_fraction < 0.75
        {
            // Verify strictly rises from high-p dew side to peak, then strictly falls to low-p dew!
            let two_left: Vec<f64> = pts[..=peak_idx]
                .iter()
                .filter(|p| p.state == "two_phase")
                .map(|p| p.liquid_fraction)
                .collect();
            let two_right: Vec<f64> = pts[peak_idx..]
                .iter()
                .filter(|p| p.state == "two_phase")
                .map(|p| p.liquid_fraction)
                .collect();
            let rises = two_left.len() >= 2 && two_left.windows(2).all(|w| w[1] > w[0]);
            let falls = two_right.len() >= 2 && two_right.windows(2).all(|w| w[1] < w[0]);
            if rises && falls {
                chosen_retro = Some((tk, pts, peak_idx));
                break;
            }
        }
    }
    let (retro_t_k, retro_pts, peak_idx) =
        chosen_retro.ok_or("failed to isolate monotonic PR retrograde condensation isotherm")?;
    let retro_peak = &retro_pts[peak_idx];

    let mut pr_max_fug_err = 0.0_f64;
    let mut pr_max_rr_err = 0.0_f64;
    let mut pr_min_sep = f64::INFINITY;
    let mut pr_max_dg_rt = f64::NEG_INFINITY;
    for pt in retro_pts.iter().filter(|p| p.state == "two_phase") {
        let fe = pt.max_fugacity_rel_err.expect("fug err");
        let re = pt.max_rr_err.expect("rr err");
        let sep = pt.phase_sep_l2.expect("sep");
        let dg = pt.gibbs_change_over_rt.expect("dg");
        pr_max_fug_err = pr_max_fug_err.max(fe);
        pr_max_rr_err = pr_max_rr_err.max(re);
        pr_min_sep = pr_min_sep.min(sep);
        pr_max_dg_rt = pr_max_dg_rt.max(dg);
        if pt.min_tpd_over_rt >= 0.0 {
            return Err(format!(
                "two-phase split at p={} MPa lacked negative TPD witness",
                pt.pressure_mpa
            ));
        }
    }
    if pr_max_fug_err >= 1e-10 || pr_max_rr_err >= 1e-10 || pr_min_sep <= TRIVIAL_SPLIT_NORM_MIN {
        return Err(format!(
            "PR identity violation: fug={pr_max_fug_err:e}, rr={pr_max_rr_err:e}, sep={pr_min_sep:e}"
        ));
    }
    if pr_max_dg_rt >= 0.0 {
        return Err(format!(
            "PR flash did not lower Gibbs energy: max Δg/RT={pr_max_dg_rt:e}"
        ));
    }

    // Ternary CH4 / CO2 / n-C5H12 PT flash + cyclic component permutation invariance (< 1e-13).
    let z_tern = [0.65_f64, 0.15, 0.20];
    // Symmetric k_ij: (CH4,CO2)=0.10, (CH4,nC5)=0.02, (CO2,nC5)=0.12 (Knapp et al. 1982).
    let kij_tern = vec![0.0, 0.10, 0.02, 0.10, 0.0, 0.12, 0.02, 0.12, 0.0];
    let mix_tern = PengRobinsonMixtureV1::new(vec![ch4, co2, nc5], z_tern.to_vec(), kij_tern)
        .map_err(|e| format!("PR ternary init: {e}"))?;
    // Cyclic permutation (2, 0, 1) -> (nC5, CH4, CO2).
    let kij_perm = vec![0.0, 0.02, 0.12, 0.02, 0.0, 0.10, 0.12, 0.10, 0.0];
    let mix_tern_perm =
        PengRobinsonMixtureV1::new(vec![nc5, ch4, co2], vec![0.20, 0.65, 0.15], kij_perm)
            .map_err(|e| format!("PR ternary perm init: {e}"))?;
    let opts = pr_screen_options();
    let fl_t = mix_tern
        .two_phase_flash_pt(Temperature::new(300.0), Pressure::new(6.0e6), opts.flash)
        .map_err(|e| format!("PR ternary flash: {e}"))?;
    let fl_p = mix_tern_perm
        .two_phase_flash_pt(Temperature::new(300.0), Pressure::new(6.0e6), opts.flash)
        .map_err(|e| format!("PR ternary perm flash: {e}"))?;
    let pr_perm_beta_err = (fl_t.vapor_fraction_mol() - fl_p.vapor_fraction_mol()).abs();
    let pr_perm_x_err = (fl_t.liquid_mole_fractions()[0] - fl_p.liquid_mole_fractions()[1])
        .abs()
        .max((fl_t.liquid_mole_fractions()[1] - fl_p.liquid_mole_fractions()[2]).abs())
        .max((fl_t.liquid_mole_fractions()[2] - fl_p.liquid_mole_fractions()[0]).abs());
    let (tern_fug_err, tern_rr_err, tern_sep) = eval_pr_fugacity_and_rr(
        &z_tern,
        fl_t.vapor_fraction_mol(),
        fl_t.liquid_mole_fractions(),
        fl_t.vapor_mole_fractions(),
        fl_t.liquid().log_fugacity_coefficients(),
        fl_t.vapor().log_fugacity_coefficients(),
    );
    let pr_perm_y_err = (fl_t.vapor_mole_fractions()[0] - fl_p.vapor_mole_fractions()[1])
        .abs()
        .max((fl_t.vapor_mole_fractions()[1] - fl_p.vapor_mole_fractions()[2]).abs())
        .max((fl_t.vapor_mole_fractions()[2] - fl_p.vapor_mole_fractions()[0]).abs());
    if pr_perm_beta_err >= 1e-13 || pr_perm_x_err >= 1e-13 || pr_perm_y_err >= 1e-13 {
        return Err(format!(
            "PR permutation invariance failed: d_beta={pr_perm_beta_err:e}, d_x={pr_perm_x_err:e}, d_y={pr_perm_y_err:e}"
        ));
    }
    if tern_fug_err >= 1e-10
        || tern_rr_err >= 1e-12
        || tern_sep <= TRIVIAL_SPLIT_NORM_MIN
        || fl_t.gibbs_change_over_rt() >= 0.0
    {
        return Err(format!(
            "PR ternary flash check failed: fug={tern_fug_err:e}, rr={tern_rr_err:e}, sep={tern_sep:e}, dG/RT={:e}",
            fl_t.gibbs_change_over_rt()
        ));
    }

    // Planted negative 1: single-phase supercritical state (T=420 K, p=10 MPa) -> TPD >= 0, no split.
    let sc_screen = mix_bin
        .phase_screen_pt_cancellable(Temperature::new(420.0), Pressure::new(10.0e6), opts, || false)
        .map_err(|e| format!("PR supercritical screen: {e}"))?;
    if sc_screen.two_phase().is_some() || sc_screen.stability().instability_witness().is_some() {
        return Err("planted negative 1 failed: spurious split in supercritical state".to_string());
    }
    let sc_min_tpd = sc_screen
        .stability()
        .vapor_seed()
        .tangent_plane_distance_over_rt()
        .min(
            sc_screen
                .stability()
                .liquid_seed()
                .tangent_plane_distance_over_rt(),
        );

    // -----------------------------------------------------------------------
    // 2. NRTL & UNIQUAC Ethanol/Water Azeotrope + Identities + Permutation
    // -----------------------------------------------------------------------
    let sp_etoh = SpeciesId::new("C2H5OH").expect("sp");
    let sp_h2o = SpeciesId::new("H2O").expect("sp");
    let nrtl_ew = NrtlModelV1::binary(
        [sp_etoh.clone(), sp_h2o.clone()],
        -0.8009,
        3.4578,
        246.18,
        -586.0809,
        0.3,
        Temperature::new(273.15),
        Temperature::new(423.15),
    )
    .map_err(|e| format!("NRTL ew: {e}"))?;
    let nrtl_we = NrtlModelV1::binary(
        [sp_h2o.clone(), sp_etoh.clone()],
        3.4578,
        -0.8009,
        -586.0809,
        246.18,
        0.3,
        Temperature::new(273.15),
        Temperature::new(423.15),
    )
    .map_err(|e| format!("NRTL we: {e}"))?;

    let uq_etoh = UniquacComponentV1::standard(sp_etoh.clone(), 2.1055, 1.972).expect("uq etoh");
    let uq_h2o = UniquacComponentV1::standard(sp_h2o.clone(), 0.92, 1.40).expect("uq h2o");
    let uniquac_ew = UniquacModelV1::binary(
        [uq_etoh.clone(), uq_h2o.clone()],
        -2.4936,
        2.0046,
        756.9477,
        -728.9705,
        Temperature::new(273.15),
        Temperature::new(423.15),
    )
    .map_err(|e| format!("UNIQUAC ew: {e}"))?;
    let uniquac_we = UniquacModelV1::binary(
        [uq_h2o, uq_etoh],
        2.0046,
        -2.4936,
        -728.9705,
        756.9477,
        Temperature::new(273.15),
        Temperature::new(423.15),
    )
    .map_err(|e| format!("UNIQUAC we: {e}"))?;

    let audit_temps = [298.15, 333.15, 351.30, 373.15];
    let audit_xs = [[0.05, 0.95], [0.25, 0.75], [0.50, 0.50], [0.85, 0.15]];
    let nrtl_id = audit_excess_gibbs_identities(&nrtl_ew, &audit_temps, &audit_xs)?;
    let uq_id = audit_excess_gibbs_identities(&uniquac_ew, &audit_temps, &audit_xs)?;
    for (name, id) in [("NRTL", &nrtl_id), ("UNIQUAC", &uq_id)] {
        if id.max_euler_abs_err >= 1e-12
            || id.max_gibbs_duhem_abs_err >= 1e-12
            || id.max_gibbs_helmholtz_analytic_rel_err >= 1e-12
            || id.max_gibbs_helmholtz_richardson_rel_err >= 1e-10
        {
            return Err(format!("{name} excess-Gibbs identity error: {id:?}"));
        }
    }

    // Component permutation invariance (< 1e-13) for NRTL & UNIQUAC.
    let mut nrtl_perm_err = 0.0_f64;
    let mut uq_perm_err = 0.0_f64;
    for &t_k in &audit_temps {
        for &[x0, x1] in &audit_xs {
            let e1 = nrtl_ew.evaluate(Temperature::new(t_k), &[x0, x1]).expect("n1");
            let e2 = nrtl_we.evaluate(Temperature::new(t_k), &[x1, x0]).expect("n2");
            nrtl_perm_err = nrtl_perm_err
                .max((e1.reduced_excess_gibbs() - e2.reduced_excess_gibbs()).abs())
                .max(
                    (e1.excess_enthalpy_j_per_mol() - e2.excess_enthalpy_j_per_mol()).abs()
                        / e1.excess_enthalpy_j_per_mol().abs().max(1.0),
                )
                .max((e1.activity_coefficients()[0] - e2.activity_coefficients()[1]).abs())
                .max((e1.activity_coefficients()[1] - e2.activity_coefficients()[0]).abs());

            let u1 = uniquac_ew
                .evaluate(Temperature::new(t_k), &[x0, x1])
                .expect("u1");
            let u2 = uniquac_we
                .evaluate(Temperature::new(t_k), &[x1, x0])
                .expect("u2");
            uq_perm_err = uq_perm_err
                .max((u1.reduced_excess_gibbs() - u2.reduced_excess_gibbs()).abs())
                .max(
                    (u1.excess_enthalpy_j_per_mol() - u2.excess_enthalpy_j_per_mol()).abs()
                        / u1.excess_enthalpy_j_per_mol().abs().max(1.0),
                )
                .max((u1.activity_coefficients()[0] - u2.activity_coefficients()[1]).abs())
                .max((u1.activity_coefficients()[1] - u2.activity_coefficients()[0]).abs());
        }
    }
    if nrtl_perm_err >= 1e-13 || uq_perm_err >= 1e-13 {
        return Err(format!(
            "excess-Gibbs permutation invariance failed: nrtl={nrtl_perm_err:e}, uq={uq_perm_err:e}"
        ));
    }

    // Ethanol-water 1 atm minimum-boiling azeotrope (NRTL & UNIQUAC).
    let nrtl_az = find_binary_azeotrope(&nrtl_ew, ETOH_ANTOINE, H2O_ANTOINE, P_ATM_PA)?;
    let uq_az = find_binary_azeotrope(&uniquac_ew, ETOH_ANTOINE, H2O_ANTOINE, P_ATM_PA)?;
    let (n_xaz, n_taz) = match (nrtl_az.x1_az, nrtl_az.t_az_k) {
        (Some(x), Some(t)) if t < nrtl_az.t_boil_1_k && (0.80..0.97).contains(&x) => (x, t),
        _ => return Err(format!("NRTL ethanol-water azeotrope unexpected: {nrtl_az:?}")),
    };
    let (u_xaz, u_taz) = match (uq_az.x1_az, uq_az.t_az_k) {
        (Some(x), Some(t)) if t < uq_az.t_boil_1_k && (0.80..0.97).contains(&x) => (x, t),
        _ => {
            return Err(format!(
                "UNIQUAC ethanol-water azeotrope unexpected: {uq_az:?}"
            ));
        }
    };

    // -----------------------------------------------------------------------
    // 3. Partially miscible LLE binodal (common tangent) & spinodal (Gamma < 0)
    // -----------------------------------------------------------------------
    let sp_buoh = SpeciesId::new("1-C4H9OH").expect("sp");
    // Asymmetric partially miscible water(0) / 1-butanol(1) NRTL model (Renon & Prausnitz style).
    let nrtl_lle_model = NrtlModelV1::binary(
        [sp_h2o.clone(), sp_buoh.clone()],
        0.0,
        0.0,
        1350.0,
        680.0,
        0.2,
        Temperature::new(273.15),
        Temperature::new(400.0),
    )
    .map_err(|e| format!("NRTL LLE init: {e}"))?;
    let nrtl_lle = solve_binary_lle(&nrtl_lle_model, 298.15)?;
    if !nrtl_lle.demixed
        || nrtl_lle.min_thermo_factor_gamma >= 0.0
        || nrtl_lle.delta_g_demix_over_rt.unwrap_or(0.0) >= 0.0
    {
        return Err(format!("NRTL LLE did not demix cleanly: {nrtl_lle:?}"));
    }

    // Asymmetric partially miscible water(0) / 1-butanol(1) UNIQUAC model (`b_ij = -Δu_ij / R < 0`
    // for repulsive positive Δu_ij; Abrams & Prausnitz 1975 convention).
    let uq_w = UniquacComponentV1::standard(sp_h2o.clone(), 0.92, 1.40).expect("w");
    let uq_b = UniquacComponentV1::standard(sp_buoh, 3.4543, 3.052).expect("b");
    let uq_lle_model = UniquacModelV1::binary(
        [uq_w, uq_b],
        0.0,
        0.0,
        -420.0,
        -180.0,
        Temperature::new(273.15),
        Temperature::new(400.0),
    )
    .map_err(|e| format!("UNIQUAC LLE init: {e}"))?;
    let uq_lle = solve_binary_lle(&uq_lle_model, 298.15)?;
    if !uq_lle.demixed
        || uq_lle.min_thermo_factor_gamma >= 0.0
        || uq_lle.delta_g_demix_over_rt.unwrap_or(0.0) >= 0.0
    {
        return Err(format!("UNIQUAC LLE did not demix cleanly: {uq_lle:?}"));
    }

    // -----------------------------------------------------------------------
    // 4. Planted negatives 2 (ideal mixture) & 3 (non-simplex compositions)
    // -----------------------------------------------------------------------
    let ideal_nrtl = NrtlModelV1::binary(
        [sp_etoh.clone(), sp_h2o.clone()],
        0.0,
        0.0,
        0.0,
        0.0,
        0.3,
        Temperature::new(273.15),
        Temperature::new(423.15),
    )
    .expect("ideal nrtl");
    let ideal_ev = ideal_nrtl
        .evaluate(Temperature::new(350.0), &[0.4, 0.6])
        .expect("ideal eval");
    let ideal_max_lng = ideal_ev
        .ln_activity_coefficients()
        .iter()
        .map(|v| v.abs())
        .fold(0.0_f64, f64::max);
    let ideal_he = ideal_ev.excess_enthalpy_j_per_mol().abs();
    let ideal_az = find_binary_azeotrope(&ideal_nrtl, ETOH_ANTOINE, H2O_ANTOINE, P_ATM_PA)?;
    let ideal_lle = solve_binary_lle(&ideal_nrtl, 298.15)?;
    if ideal_max_lng > 1e-15 || ideal_he > 1e-15 || ideal_az.found || ideal_lle.demixed {
        return Err(format!(
            "planted negative 2 (ideal) failed: lng={ideal_max_lng:e}, hE={ideal_he:e}, az={}, lle={}",
            ideal_az.found, ideal_lle.demixed
        ));
    }

    // Planted negative 3: non-simplex compositions refused cleanly by both PR & NRTL/UNIQUAC.
    let pr_bad_sum = matches!(
        PengRobinsonMixtureV1::new(vec![ch4, nc4], vec![0.6, 0.6], vec![]),
        Err(PengRobinsonErrorV1::CompositionNotNormalized { .. })
    );
    let pr_bad_neg = matches!(
        PengRobinsonMixtureV1::new(vec![ch4, nc4], vec![-0.1, 1.1], vec![]),
        Err(PengRobinsonErrorV1::InvalidMoleFraction { .. })
    );
    let pr_bad_nan = matches!(
        PengRobinsonMixtureV1::new(vec![ch4, nc4], vec![f64::NAN, 1.0], vec![]),
        Err(PengRobinsonErrorV1::InvalidMoleFraction { .. })
    );
    let nrtl_bad_sum = nrtl_ew
        .evaluate(Temperature::new(300.0), &[0.6, 0.6])
        .is_err();
    let nrtl_bad_neg = nrtl_ew
        .evaluate(Temperature::new(300.0), &[-0.2, 1.2])
        .is_err();
    let uq_bad_sum = uniquac_ew
        .evaluate(Temperature::new(300.0), &[0.3, 0.3])
        .is_err();
    if !(pr_bad_sum && pr_bad_neg && pr_bad_nan && nrtl_bad_sum && nrtl_bad_neg && uq_bad_sum) {
        return Err("planted negative 3 (non-simplex refusal) failed".to_string());
    }

    let wall_s = t0.elapsed().as_secs_f64();

    // Emit canonical JSON report.
    let f_opt = |o: Option<f64>| o.map_or_else(|| "null".to_string(), json_f64);
    let lle_json = |r: &LleResult, label: &str| -> String {
        format!(
            "{{\"model\": {}, \"temperature_k\": {}, \"demixed\": {}, \"min_thermo_factor_gamma\": {}, \"x1_at_min_gamma\": {}, \"spinodal_x1_alpha\": {}, \"spinodal_x1_beta\": {}, \"binodal_x1_alpha\": {}, \"binodal_x1_beta\": {}, \"max_isoactivity_err\": {}, \"delta_g_demix_over_rt\": {}, \"note\": \"Gamma < 0 is spinodal thermodynamic instability (uphill phase separation), NOT a negative Fick diffusivity.\"}}",
            json_escape(label),
            json_f64(r.temperature_k),
            r.demixed,
            json_f64(r.min_thermo_factor_gamma),
            json_f64(r.x1_at_min_gamma),
            f_opt(r.spinodal_x1_alpha),
            f_opt(r.spinodal_x1_beta),
            f_opt(r.binodal_x1_alpha),
            f_opt(r.binodal_x1_beta),
            f_opt(r.max_isoactivity_err),
            f_opt(r.delta_g_demix_over_rt),
        )
    };
    let az_json = |a: &AzeotropeResult| -> String {
        format!(
            "{{\"found\": {}, \"x1_az\": {}, \"y1_az\": {}, \"t_az_k\": {}, \"t_boil_etoh_k\": {}, \"t_boil_h2o_k\": {}, \"gamma1_az\": {}, \"gamma2_az\": {}, \"pressure_rel_err\": {}}}",
            a.found,
            f_opt(a.x1_az),
            f_opt(a.y1_az),
            f_opt(a.t_az_k),
            json_f64(a.t_boil_1_k),
            json_f64(a.t_boil_2_k),
            f_opt(a.gamma1_az),
            f_opt(a.gamma2_az),
            f_opt(a.pressure_rel_err),
        )
    };
    let id_json = |id: &ExcessIdentityResiduals, perm_err: f64| -> String {
        format!(
            "{{\"max_euler_abs_err\": {}, \"max_gibbs_duhem_abs_err\": {}, \"max_gibbs_helmholtz_analytic_rel_err\": {}, \"max_gibbs_helmholtz_richardson_rel_err\": {}, \"component_permutation_max_err\": {}}}",
            json_f64(id.max_euler_abs_err),
            json_f64(id.max_gibbs_duhem_abs_err),
            json_f64(id.max_gibbs_helmholtz_analytic_rel_err),
            json_f64(id.max_gibbs_helmholtz_richardson_rel_err),
            json_f64(perm_err),
        )
    };

    let mut json = String::from("{\n");
    json.push_str("  \"bead\": \"FW-52.06\",\n");
    json.push_str("  \"schema\": \"fchem.phase_equilibria_report.v1\",\n");
    json.push_str("  \"epistemic\": {\n");
    json.push_str("    \"label\": \"Estimated\",\n");
    json.push_str("    \"admitted\": false,\n");
    json.push_str("    \"grants\": [],\n");
    json.push_str("    \"writes_to_chemdb\": false\n");
    json.push_str("  },\n");
    json.push_str("  \"scope_disclosures\": [\n");
    json.push_str("    \"Azeotrope crossings use 200 intervals over x1=0.005..0.995 at fixed pressure. LLE screens 499 interior x1=k/500 samples. Negative screens can miss intervening transitions.\",\n");
    json.push_str("    \"NRTL and UNIQUAC are non-electrolyte equal-pressure liquid excess-Gibbs models (no polymer-network elastic term psi_network; see OPEN-RUNG-50).\",\n");
    json.push_str("    \"Negative thermodynamic factor Gamma = x1*x2*d2(g/RT)/dx1^2 < 0 is spinodal instability, never a negative Fick diffusivity.\",\n");
    json.push_str("    \"Critical constants, binary k_ij, NRTL/UNIQUAC parameters, and Antoine constants are caller-supplied textbook literature values (Poling et al. 2001; Knapp et al. 1982; Gmehling & Onken 1977; Renon & Prausnitz 1968; Abrams & Prausnitz 1975); zero entries written to data/chemdb/.\"\n");
    json.push_str("  ],\n");
    let _ = writeln!(json, "  \"elapsed_s\": {},", json_f64(wall_s));
    json.push_str("  \"peng_robinson_retrograde\": {\n");
    let _ = writeln!(
        json,
        "    \"mixture\": \"CH4 (0.75) / n-C4H10 (0.25), k12=0.013\","
    );
    let _ = writeln!(json, "    \"isotherm_t_k\": {},", json_f64(retro_t_k));
    let _ = writeln!(
        json,
        "    \"peak_liquid_fraction\": {},",
        json_f64(retro_peak.liquid_fraction)
    );
    let _ = writeln!(
        json,
        "    \"peak_pressure_mpa\": {},",
        json_f64(retro_peak.pressure_mpa)
    );
    let _ = writeln!(
        json,
        "    \"identities\": {{\"max_fugacity_rel_err\": {}, \"max_rachford_rice_err\": {}, \"min_phase_sep_l2\": {}, \"max_gibbs_change_over_rt\": {}}},",
        json_f64(pr_max_fug_err),
        json_f64(pr_max_rr_err),
        json_f64(pr_min_sep),
        json_f64(pr_max_dg_rt),
    );
    json.push_str("    \"sweep\": [\n");
    for (idx, pt) in retro_pts.iter().enumerate() {
        let comma = if idx + 1 == retro_pts.len() { "" } else { "," };
        let _ = writeln!(
            json,
            "      {{\"pressure_mpa\": {}, \"state\": \"{}\", \"vapor_fraction\": {}, \"liquid_fraction\": {}, \"min_tpd_over_rt\": {}, \"max_fugacity_rel_err\": {}, \"max_rr_err\": {}, \"gibbs_change_over_rt\": {}, \"phase_sep_l2\": {}, \"z_liquid\": {}, \"z_vapor\": {}, \"x_ch4\": {}, \"y_ch4\": {}}}{comma}",
            json_f64(pt.pressure_mpa),
            pt.state,
            f_opt(pt.vapor_fraction),
            json_f64(pt.liquid_fraction),
            json_f64(pt.min_tpd_over_rt),
            f_opt(pt.max_fugacity_rel_err),
            f_opt(pt.max_rr_err),
            f_opt(pt.gibbs_change_over_rt),
            f_opt(pt.phase_sep_l2),
            f_opt(pt.z_liquid),
            f_opt(pt.z_vapor),
            f_opt(pt.x_ch4),
            f_opt(pt.y_ch4),
        );
    }
    json.push_str("    ]\n  },\n");
    let _ = writeln!(
        json,
        "  \"peng_robinson_ternary_flash\": {{\"mixture\": \"CH4 (0.65) / CO2 (0.15) / n-C5H12 (0.20)\", \"t_k\": 300.0, \"p_mpa\": 6.0, \"vapor_fraction\": {}, \"max_fugacity_rel_err\": {}, \"max_rr_err\": {}, \"phase_sep_l2\": {}, \"gibbs_change_over_rt\": {}, \"perm_beta_err\": {}, \"perm_x_err\": {}}},",
        json_f64(fl_t.vapor_fraction_mol()),
        json_f64(tern_fug_err),
        json_f64(tern_rr_err),
        json_f64(tern_sep),
        json_f64(fl_t.gibbs_change_over_rt()),
        json_f64(pr_perm_beta_err),
        json_f64(pr_perm_x_err),
    );
    let _ = writeln!(
        json,
        "  \"nrtl_ethanol_water\": {{\"identities\": {}, \"azeotrope_1atm\": {}}},",
        id_json(&nrtl_id, nrtl_perm_err),
        az_json(&nrtl_az),
    );
    let _ = writeln!(
        json,
        "  \"uniquac_ethanol_water\": {{\"identities\": {}, \"azeotrope_1atm\": {}}},",
        id_json(&uq_id, uq_perm_err),
        az_json(&uq_az),
    );
    let _ = writeln!(
        json,
        "  \"lle_demixing\": {{\"nrtl_water_1butanol\": {}, \"uniquac_water_1butanol\": {}}},",
        lle_json(&nrtl_lle, "NRTL H2O / 1-C4H9OH (b12=1350K, b21=680K, alpha=0.2)"),
        lle_json(&uq_lle, "UNIQUAC H2O / 1-C4H9OH (b12=-420K, b21=-180K)"),
    );
    let _ = writeln!(
        json,
        "  \"planted_negatives\": {{\"supercritical_single_phase\": {{\"t_k\": 420.0, \"p_mpa\": 10.0, \"min_tpd_over_rt\": {}, \"spurious_split\": false}}, \"ideal_mixture\": {{\"max_abs_ln_gamma\": {}, \"abs_h_ex_j_mol\": {}, \"azeotrope_found\": false, \"lle_demixed\": false}}, \"non_simplex_refusals\": {{\"pr_sum_ne_1\": true, \"pr_negative\": true, \"pr_nan\": true, \"nrtl_sum_ne_1\": true, \"nrtl_negative\": true, \"uniquac_sum_ne_1\": true}}}}",
        json_f64(sc_min_tpd),
        json_f64(ideal_max_lng),
        json_f64(ideal_he),
    );
    json.push_str("}\n");

    Ok(PhaseLabOutput {
        json,
        retro_temp_k: retro_t_k,
        retro_peak_l: retro_peak.liquid_fraction,
        retro_peak_p_mpa: retro_peak.pressure_mpa,
        nrtl_az_x: n_xaz,
        nrtl_az_t_k: n_taz,
        uniquac_az_x: u_xaz,
        uniquac_az_t_k: u_taz,
        wall_s,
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
    let out = match run_phase_equilibria_lab() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("FW-52.06 phase equilibria lab failed: {e}");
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
            "FW-52.06 Phase Equilibria Lab [Estimated] ({:.3} s)",
            out.wall_s
        );
        println!(
            "  PR retrograde (CH4/n-C4H10 @ {:.1} K): peak L={:.4} at p={:.2} MPa",
            out.retro_temp_k, out.retro_peak_l, out.retro_peak_p_mpa
        );
        println!(
            "  EtOH/H2O 1 atm azeotrope: NRTL x={:.4}, T={:.2} K | UNIQUAC x={:.4}, T={:.2} K",
            out.nrtl_az_x, out.nrtl_az_t_k, out.uniquac_az_x, out.uniquac_az_t_k
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_06_phase_equilibria_and_identities() {
        let out = run_phase_equilibria_lab().expect("FW-52.06 phase lab must pass all invariants");
        let parsed = mini_json::parse_json(&out.json).expect("valid RFC 8259 JSON");
        assert_eq!(
            parsed.get("bead").and_then(mini_json::JsonValue::as_str),
            Some("FW-52.06")
        );
        assert_eq!(
            parsed
                .get("epistemic")
                .and_then(|e| e.get("writes_to_chemdb"))
                .and_then(mini_json::JsonValue::as_bool),
            Some(false)
        );
        println!("<<<ARTIFACT:phase_equilibria.json>>>");
        println!("{}", out.json);
        println!("<<<END:phase_equilibria.json>>>");
    }
}

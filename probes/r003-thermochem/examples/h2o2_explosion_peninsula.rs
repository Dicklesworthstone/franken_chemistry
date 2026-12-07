#![forbid(unsafe_code)]
//! `FW-52.03` — Emergent H2/O2 Z-shaped explosion peninsula experiment.
//!
//! Uses pinned Cantera 3.2.0 `ohmech` (`10` species, `29` reversible elementary channels,
//! `300..3500 K`) coupled to:
//! 1. Native `fs_gas::chemistry::IsochoricReactor` (`Sdirk2` + `BackwardEuler` cross-check)
//!    with `HeatBath` for the pure homogeneous gas-phase (`gamma = 0`) 2nd pressure-inhibition
//!    limit (`H + O2 + M -> HO2 + M` beating `H + O2 -> OH + O`) and 3rd thermal-chain
//!    re-ignition limit (`HO2`/`H2O2` + self-heating beating wall heat loss).
//! 2. Parametric linear 1st-order wall-recombination source (`gamma > 0`, resistance-in-series
//!    `1/k_wall = R_vessel^2 / (D_rad(T,p) pi^2) + 4 R_vessel / (gamma v_bar(T))` with
//!    `D_rad(T,p) ~ (T/T0)^1.75 (p0/p)`) integrated with `fsci_integrate::BdfSolver` wrapping
//!    `IdealGasKineticsV1::evaluate` (required because `ElementaryReactionV1` enforces integer
//!    `u32` stoichiometry).
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`). Homogeneous 0-D reactor (no spatial transport or flame front).

#[path = "support/mini_json.rs"]
mod mini_json;

use std::collections::BTreeMap;
use std::env;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;
use std::process;

use fs_gas::chemistry::{
    HeatBath, IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor,
    ThermalConductance,
};
use fs_qty::{Amount, Temperature, Time, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::kinetics::hydrogen::{
    CANONICAL_SPECIES, HydrogenCalorics, MAXIMUM_TEMPERATURE_K as H2_T_MAX,
    MINIMUM_TEMPERATURE_K as H2_T_MIN, MOLAR_MASSES_KG_PER_MOL, SOURCE_BLOB as H2_BLOB,
    SOURCE_COMMIT as H2_COMMIT, cantera_h2o2,
};
use fs_thermochem::kinetics::{IdealGasKineticsV1, KineticWorkspaceV1};
use fsci_integrate::{BdfSolver, BdfSolverConfig, OdeSolverState, ToleranceValue};
use fsci_runtime::RuntimeMode;
use mini_json::{json_escape, json_f64};

const P_REF_PA: f64 = 101_325.0;
const T_REF_K: f64 = 300.0;
/// Classic spherical quartz/KCl vessel radius (7.4 cm diameter).
const R_VESSEL_M: f64 = 0.037;
/// Vessel-to-bath thermal conductance G = h * A [W/K] for homogeneous 2nd/3rd crossover.
const BATH_CONDUCTANCE_W_K: f64 = 0.003;
/// Stoichiometric bath dilution ratio (moles bath per mole O2): 2 H2 + 1 O2 + 7 X.
/// Keeps peak isochoric T_uv well below Cantera ohmech's 3500 K NASA-9 upper ceiling
/// across the full [680, 1050] K x [10^2, 5e6] Pa grid (incl. monatomic Ar swap at T*).
const BATH_RATIO: f64 = 7.0;
/// Operational ignition threshold: ΔT >= 200 K within t_max = 10 s.
const IGNITION_DT_K: f64 = 200.0;
const T_MAX_S: f64 = 10.0;
/// Parametric wall sticking probability for 1st-limit BDF curve (explicitly labeled parametric).
const WALL_GAMMA: f64 = 0.05;
/// Reference binary radical diffusivities at (300 K, 1 atm) [m^2/s] in H2/O2/N2 gas.
const D0_H_M2_S: f64 = 1.4e-4;
const D0_O_M2_S: f64 = 4.0e-5;
const D0_OH_M2_S: f64 = 4.0e-5;

const CANTERA_H2O2_ATTRIBUTION: &str = "Cantera 3.2.0 h2o2 (ohmech) BSD-3-Clause \
    (commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889, blob 65e6321a60bafb1feb4f3b1be5347e6d1e89c937).";

fn vessel_volume_m3() -> f64 {
    (4.0 / 3.0) * PI * R_VESSEL_M.powi(3)
}

fn species_idx(name: &str) -> usize {
    CANONICAL_SPECIES
        .iter()
        .position(|&s| s == name)
        .expect("canonical ohmech species")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutcomeKind {
    Ignited,
    NonIgnite,
    IntegrationError,
}

impl OutcomeKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ignited => "ignited",
            Self::NonIgnite => "non_ignite",
            Self::IntegrationError => "integration_error",
        }
    }
}

#[derive(Clone, Debug)]
struct PointOutcome {
    t0_k: f64,
    p_pa: f64,
    kind: OutcomeKind,
    tau_ign_s: Option<f64>,
    max_dt_k: f64,
    peak_oh_mol_m3: f64,
    max_rel_elem_res: f64,
    max_abs_energy_res_j: f64,
    min_step_s_prod_j_k: f64,
    min_species_mol: f64,
    error_note: Option<String>,
}

fn make_stoich_amounts(
    t0_k: f64,
    p_pa: f64,
    vol_m3: f64,
    bath_species: &str,
    bath_moles_per_o2: f64,
) -> (Vec<Amount>, f64) {
    let n_tot = p_pa * vol_m3 / (R * t0_k);
    let denom = 2.0 + 1.0 + bath_moles_per_o2;
    let mut amts = vec![Amount::new(0.0); CANONICAL_SPECIES.len()];
    amts[species_idx("H2")] = Amount::new(n_tot * 2.0 / denom);
    amts[species_idx("O2")] = Amount::new(n_tot * 1.0 / denom);
    if bath_moles_per_o2 > 0.0 {
        amts[species_idx(bath_species)] = Amount::new(n_tot * bath_moles_per_o2 / denom);
    }
    (amts, n_tot)
}

fn controls_for_moles(
    n_tot: f64,
    method: IsochoricKineticsMethod,
    rtol: f64,
    max_steps: usize,
) -> IsochoricKineticsSolve {
    IsochoricKineticsSolve {
        method,
        minimum_temperature_k: H2_T_MIN,
        maximum_temperature_k: H2_T_MAX,
        energy_tolerance_j: (n_tot * 2.5e5 * 1e-9).max(1e-11),
        relative_tolerance: rtol,
        absolute_amount_tolerance_mol: (n_tot * 1e-8).max(1e-18),
        entropy_tolerance_j_k: (n_tot * 100.0 * 1e-7).max(1e-10),
        relative_conservation_tolerance: 1e-10,
        initial_step_s: 1e-7,
        maximum_step_s: 0.5,
        minimum_step_s: 1e-16,
        maximum_steps: max_steps,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_homogeneous_point(
    mech: &IdealGasKineticsV1,
    t0_k: f64,
    p_pa: f64,
    bath_species: &str,
    bath_ratio: f64,
    conductance_w_k: f64,
    t_max_s: f64,
    method: IsochoricKineticsMethod,
    rtol: f64,
) -> PointOutcome {
    let vol_m3 = vessel_volume_m3();
    let volume = Volume::new(vol_m3);
    let (mut cur_amts, n_tot) = make_stoich_amounts(t0_k, p_pa, vol_m3, bath_species, bath_ratio);
    let controls = controls_for_moles(n_tot, method, rtol, 60_000);
    let mut reactor = match IsochoricReactor::new(mech.clone(), controls, || false) {
        Ok(r) => r,
        Err(e) => {
            return PointOutcome {
                t0_k,
                p_pa,
                kind: OutcomeKind::IntegrationError,
                tau_ign_s: None,
                max_dt_k: 0.0,
                peak_oh_mol_m3: 0.0,
                max_rel_elem_res: 0.0,
                max_abs_energy_res_j: 0.0,
                min_step_s_prod_j_k: 0.0,
                min_species_mol: 0.0,
                error_note: Some(format!("reactor init: {e}")),
            };
        }
    };
    let heat_bath = if conductance_w_k > 0.0 {
        Some(
            HeatBath::new(
                ThermalConductance::new(conductance_w_k),
                Temperature::new(t0_k),
            )
            .expect("valid HeatBath"),
        )
    } else {
        None
    };

    // Log-spaced checkpoint schedule to detect ignition cleanly and stop early after ΔT >= 200 K.
    let oh_i = species_idx("OH");
    let mut cur_t_s = 0.0_f64;
    let mut cur_temp_k = t0_k;
    let mut max_dt = 0.0_f64;
    let mut peak_oh = 0.0_f64;
    let mut max_elem = 0.0_f64;
    let mut max_e_res = 0.0_f64;
    let mut min_s_prod = 0.0_f64;
    let mut min_sp = f64::INFINITY;
    let mut dt = 2e-5_f64.min(t_max_s);

    while cur_t_s < t_max_s - 1e-15 {
        let step_dt = dt.min(t_max_s - cur_t_s);
        let prev_t_s = cur_t_s;
        let prev_temp_k = cur_temp_k;
        let res = match heat_bath {
            Some(bath) => reactor.advance_with_heat_bath(
                &cur_amts,
                volume,
                Temperature::new(cur_temp_k),
                Time::new(step_dt),
                bath,
                || false,
            ),
            None => reactor.advance_adiabatic(
                &cur_amts,
                volume,
                Temperature::new(cur_temp_k),
                Time::new(step_dt),
                || false,
            ),
        };
        match res {
            Ok(view) => {
                let bal = view.balance();
                cur_t_s += step_dt;
                cur_temp_k = view.temperature().value();
                cur_amts.copy_from_slice(view.amounts());
                let oh_c = cur_amts[oh_i].value() / vol_m3;
                peak_oh = peak_oh.max(oh_c);
                max_dt = max_dt.max(cur_temp_k - t0_k);
                max_elem = max_elem.max(bal.maximum_relative_element_residual);
                max_e_res = max_e_res.max(bal.energy_residual_j.abs());
                min_s_prod = min_s_prod.min(bal.minimum_step_entropy_production_j_k);
                for a in &cur_amts {
                    min_sp = min_sp.min(a.value());
                }
                if cur_temp_k - t0_k >= IGNITION_DT_K {
                    let target = t0_k + IGNITION_DT_K;
                    let frac = if cur_temp_k > prev_temp_k {
                        ((target - prev_temp_k) / (cur_temp_k - prev_temp_k)).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let tau = prev_t_s + frac * step_dt;
                    return PointOutcome {
                        t0_k,
                        p_pa,
                        kind: OutcomeKind::Ignited,
                        tau_ign_s: Some(tau),
                        max_dt_k: max_dt,
                        peak_oh_mol_m3: peak_oh,
                        max_rel_elem_res: max_elem,
                        max_abs_energy_res_j: max_e_res,
                        min_step_s_prod_j_k: min_s_prod,
                        min_species_mol: min_sp,
                        error_note: None,
                    };
                }
                dt = (dt * 1.45).min(0.2);
            }
            Err(e) => {
                return PointOutcome {
                    t0_k,
                    p_pa,
                    kind: OutcomeKind::IntegrationError,
                    tau_ign_s: None,
                    max_dt_k: max_dt,
                    peak_oh_mol_m3: peak_oh,
                    max_rel_elem_res: max_elem,
                    max_abs_energy_res_j: max_e_res,
                    min_step_s_prod_j_k: min_s_prod,
                    min_species_mol: if min_sp.is_finite() { min_sp } else { 0.0 },
                    error_note: Some(e.to_string()),
                };
            }
        }
    }

    PointOutcome {
        t0_k,
        p_pa,
        kind: OutcomeKind::NonIgnite,
        tau_ign_s: None,
        max_dt_k: max_dt,
        peak_oh_mol_m3: peak_oh,
        max_rel_elem_res: max_elem,
        max_abs_energy_res_j: max_e_res,
        min_step_s_prod_j_k: min_s_prod,
        min_species_mol: if min_sp.is_finite() { min_sp } else { 0.0 },
        error_note: None,
    }
}

/// Exact fine-resolution τ_ign for BackwardEuler vs Sdirk2 method parity verification.
fn measure_tau_ign_fine(
    mech: &IdealGasKineticsV1,
    t0_k: f64,
    p_pa: f64,
    method: IsochoricKineticsMethod,
    rtol: f64,
    t_max_s: f64,
) -> Result<(f64, f64, f64), String> {
    let vol_m3 = vessel_volume_m3();
    let volume = Volume::new(vol_m3);
    let (mut amts, n_tot) = make_stoich_amounts(t0_k, p_pa, vol_m3, "N2", BATH_RATIO);
    let mut ctrl = controls_for_moles(n_tot, method, rtol, 40_000);
    ctrl.absolute_amount_tolerance_mol = (n_tot * 1e-12).max(1e-22);
    ctrl.maximum_step_s = 1e-5;
    let mut reactor = IsochoricReactor::new(mech.clone(), ctrl, || false)
        .map_err(|e| format!("reactor init: {e}"))?;
    let mut t_s = 0.0_f64;
    let mut temp_k = t0_k;
    let mut min_s_prod = 0.0_f64;
    let mut max_elem = 0.0_f64;
    let dt = 2e-6_f64;
    while t_s < t_max_s {
        let prev_t = t_s;
        let prev_temp = temp_k;
        let view = reactor
            .advance_adiabatic(&amts, volume, Temperature::new(temp_k), Time::new(dt), || {
                false
            })
            .map_err(|e| format!("fine advance ({method:?}) at t={t_s:e}: {e}"))?;
        let bal = view.balance();
        min_s_prod = min_s_prod.min(bal.minimum_step_entropy_production_j_k);
        max_elem = max_elem.max(bal.maximum_relative_element_residual);
        t_s += dt;
        temp_k = view.temperature().value();
        amts.copy_from_slice(view.amounts());
        if temp_k - t0_k >= IGNITION_DT_K {
            let frac = ((t0_k + IGNITION_DT_K - prev_temp) / (temp_k - prev_temp)).clamp(0.0, 1.0);
            return Ok((prev_t + frac * dt, max_elem, min_s_prod));
        }
    }
    Err(format!("did not ignite within {t_max_s} s at T={t0_k} K, p={p_pa} Pa"))
}

/// Remove ALL elementary channels whose net stoichiometry is `H + O2 <-> HO2`
/// (generic third-body `r06` plus explicit collider channels `r07..=r10`).
fn build_ablated_no_ho2_termination(
    full: &IdealGasKineticsV1,
) -> (IdealGasKineticsV1, Vec<String>) {
    let mut kept = Vec::new();
    let mut removed = Vec::new();
    for rxn in full.reactions() {
        let mut net: BTreeMap<&str, i64> = BTreeMap::new();
        for (sp, nu) in rxn.reactants() {
            *net.entry(sp.as_str()).or_insert(0) -= i64::from(*nu);
        }
        for (sp, nu) in rxn.products() {
            *net.entry(sp.as_str()).or_insert(0) += i64::from(*nu);
        }
        net.retain(|_, v| *v != 0);
        let is_h_o2_ho2 = (net.len() == 3
            && net.get("H") == Some(&-1)
            && net.get("O2") == Some(&-1)
            && net.get("HO2") == Some(&1))
            || (net.len() == 3
                && net.get("H") == Some(&1)
                && net.get("O2") == Some(&1)
                && net.get("HO2") == Some(&-1));
        if is_h_o2_ho2 {
            removed.push(rxn.reaction().as_str().to_owned());
        } else {
            kept.push(rxn.clone());
        }
    }
    let ablated = IdealGasKineticsV1::new(
        full.thermodynamics().clone(),
        "cantera-ohmech-ablated-no-h-o2-ho2",
        1,
        kept,
        1e-12,
    )
    .expect("ablated ohmech must remain element-conserving");
    (ablated, removed)
}

/// Bisect log10(p) between a known low-pressure status and high-pressure status.
#[allow(clippy::too_many_arguments)]
fn bisect_log_p(
    mech: &IdealGasKineticsV1,
    t0_k: f64,
    p_a: f64,
    ign_a: bool,
    p_b: f64,
    bath_species: &str,
    bath_ratio: f64,
    conductance_w_k: f64,
    iters: usize,
) -> f64 {
    let mut lo = p_a.ln();
    let mut hi = p_b.ln();
    for _ in 0..iters {
        let mid = 0.5 * (lo + hi);
        let res = eval_homogeneous_point(
            mech,
            t0_k,
            mid.exp(),
            bath_species,
            bath_ratio,
            conductance_w_k,
            T_MAX_S,
            IsochoricKineticsMethod::Sdirk2,
            1e-4,
        );
        let ign_m = res.kind == OutcomeKind::Ignited;
        if ign_m == ign_a {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (0.5 * (lo + hi)).exp()
}

/// Resistance-in-series linear wall-recombination rate constant k_wall(T, p) [1/s]:
/// `1 / k_wall = R_vessel^2 / (D_rad(T,p) * pi^2) + 4 * R_vessel / (gamma * v_bar(T))`
/// where `D_rad(T,p) = D_0 * (T/300)^1.75 * (101325/p)`.
fn k_wall_resistance_in_series(d0_m2_s: f64, molar_mass_kg_mol: f64, t_k: f64, p_pa: f64, gamma: f64) -> f64 {
    let d_rad = d0_m2_s * (t_k / T_REF_K).powf(1.75) * (P_REF_PA / p_pa.max(1.0));
    let v_bar = (8.0 * R * t_k / (PI * molar_mass_kg_mol)).sqrt();
    let r_diff = (R_VESSEL_M * R_VESSEL_M) / (d_rad * PI * PI);
    let r_kin = (4.0 * R_VESSEL_M) / (gamma * v_bar);
    1.0 / (r_diff + r_kin)
}

#[derive(Clone, Debug)]
struct WallPointOutcome {
    p_pa: f64,
    ignited: bool,
    tau_ign_s: Option<f64>,
    max_dt_k: f64,
    k_wall_h_s_inv: f64,
    max_rel_elem_err: f64,
}

/// Integrate `ohmech` + parametric element-conserving 1st-order wall recombination using
/// `fsci_integrate::BdfSolver` (`y = [c_0..c_9, T]`).
fn eval_wall_termination_bdf(
    mech: &IdealGasKineticsV1,
    t0_k: f64,
    p_pa: f64,
    gamma: f64,
    conductance_w_k: f64,
    t_max_s: f64,
) -> Result<WallPointOutcome, String> {
    let vol_m3 = vessel_volume_m3();
    let ns = CANONICAL_SPECIES.len();
    let i_h = species_idx("H");
    let i_h2 = species_idx("H2");
    let i_o = species_idx("O");
    let i_o2 = species_idx("O2");
    let i_oh = species_idx("OH");
    let i_h2o = species_idx("H2O");
    let i_n2 = species_idx("N2");

    let c_tot = p_pa / (R * t0_k);
    let mut y0 = vec![0.0_f64; ns + 1];
    let denom = 2.0 + 1.0 + BATH_RATIO;
    y0[i_h2] = c_tot * (2.0 / denom);
    y0[i_o2] = c_tot * (1.0 / denom);
    y0[i_n2] = c_tot * (BATH_RATIO / denom);
    y0[ns] = t0_k;

    let h_atoms_0 = 2.0 * y0[i_h2];
    let o_atoms_0 = 2.0 * y0[i_o2];
    let n_atoms_0 = 2.0 * y0[i_n2];
    let k_h_0 = k_wall_resistance_in_series(D0_H_M2_S, MOLAR_MASSES_KG_PER_MOL[i_h], t0_k, p_pa, gamma);

    let mut work = KineticWorkspaceV1::new(mech).map_err(|e| format!("workspace: {e}"))?;
    let mut c_buf = vec![0.0_f64; ns];
    let g_over_v = conductance_w_k / vol_m3;

    let mut rhs = |_t: f64, y: &[f64]| -> Vec<f64> {
        let temp_k = y[ns].clamp(H2_T_MIN + 1e-3, H2_T_MAX - 1e-3);
        let mut c_sum = 0.0_f64;
        for i in 0..ns {
            let ci = y[i].max(0.0);
            c_buf[i] = ci;
            c_sum += ci;
        }
        let p_cur = (c_sum * R * temp_k).max(1.0);
        let mut dy = vec![0.0_f64; ns + 1];
        if mech
            .evaluate(Temperature::new(temp_k), &c_buf, &mut work, || false)
            .is_err()
        {
            return dy;
        }
        dy[..ns].copy_from_slice(work.species_rates());

        // Element-conserving linear 1st-order wall termination:
        //   H  -> 0.5 H2
        //   O  -> 0.5 O2
        //   OH -> 0.5 H2O + 0.25 O2
        if gamma > 0.0 {
            let kh = k_wall_resistance_in_series(
                D0_H_M2_S,
                MOLAR_MASSES_KG_PER_MOL[i_h],
                temp_k,
                p_cur,
                gamma,
            );
            let ko = k_wall_resistance_in_series(
                D0_O_M2_S,
                MOLAR_MASSES_KG_PER_MOL[i_o],
                temp_k,
                p_cur,
                gamma,
            );
            let koh = k_wall_resistance_in_series(
                D0_OH_M2_S,
                MOLAR_MASSES_KG_PER_MOL[i_oh],
                temp_k,
                p_cur,
                gamma,
            );
            let rh = kh * c_buf[i_h];
            let ro = ko * c_buf[i_o];
            let roh = koh * c_buf[i_oh];
            dy[i_h] -= rh;
            dy[i_h2] += 0.5 * rh;
            dy[i_o] -= ro;
            dy[i_o2] += 0.5 * ro;
            dy[i_oh] -= roh;
            dy[i_h2o] += 0.5 * roh;
            dy[i_o2] += 0.25 * roh;
        }

        let u = work.species_internal_energies();
        let cv = work.species_heat_capacities_v();
        let mut heat_rxn = 0.0_f64;
        let mut cv_tot = 0.0_f64;
        for i in 0..ns {
            heat_rxn += u[i] * dy[i];
            cv_tot += c_buf[i] * cv[i];
        }
        if cv_tot > 0.0 {
            dy[ns] = (-heat_rxn + g_over_v * (t0_k - temp_k)) / cv_tot;
        }
        dy
    };

    let atol_vec: Vec<f64> = (0..ns)
        .map(|_| (c_tot * 1e-13).max(1e-22))
        .chain(std::iter::once(1e-6))
        .collect();
    let config = BdfSolverConfig {
        t0: 0.0,
        y0: &y0,
        t_bound: t_max_s,
        rtol: 1e-6,
        atol: ToleranceValue::Vector(atol_vec),
        max_step: 0.25,
        first_step: Some(1e-7),
        mode: RuntimeMode::Strict,
        max_order: 5,
    };
    let mut solver = BdfSolver::new(&mut rhs, config).map_err(|e| format!("BdfSolver::new: {e:?}"))?;
    let mut max_dt = 0.0_f64;
    let mut prev_t = 0.0_f64;
    let mut prev_temp = t0_k;
    let mut ignited = false;
    let mut tau_ign = None;
    let mut steps = 0usize;
    while solver.state() == OdeSolverState::Running {
        let out = solver
            .step_with(&mut rhs)
            .map_err(|e| format!("BdfSolver step {steps}: {e:?}"))?;
        steps += 1;
        let t_now = solver.t();
        let temp_now = solver.y()[ns];
        max_dt = max_dt.max(temp_now - t0_k);
        if temp_now - t0_k >= IGNITION_DT_K {
            let frac = if temp_now > prev_temp {
                ((t0_k + IGNITION_DT_K - prev_temp) / (temp_now - prev_temp)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            ignited = true;
            tau_ign = Some(prev_t + frac * (t_now - prev_t));
            break;
        }
        prev_t = t_now;
        prev_temp = temp_now;
        if out.state == OdeSolverState::Finished || steps >= 6000 {
            break;
        }
    }

    let yf = solver.y();
    let i_ho2 = species_idx("HO2");
    let i_h2o2 = species_idx("H2O2");
    let h_f = yf[i_h] + 2.0 * yf[i_h2] + 2.0 * yf[i_h2o] + 2.0 * yf[i_h2o2] + yf[i_ho2] + yf[i_oh];
    let o_f = yf[i_o] + 2.0 * yf[i_o2] + yf[i_h2o] + 2.0 * yf[i_h2o2] + 2.0 * yf[i_ho2] + yf[i_oh];
    let n_f = 2.0 * yf[i_n2];
    let max_rel_elem = ((h_f - h_atoms_0).abs() / h_atoms_0)
        .max((o_f - o_atoms_0).abs() / o_atoms_0)
        .max((n_f - n_atoms_0).abs() / n_atoms_0);

    Ok(WallPointOutcome {
        p_pa,
        ignited,
        tau_ign_s: tau_ign,
        max_dt_k: max_dt,
        k_wall_h_s_inv: k_h_0,
        max_rel_elem_err: max_rel_elem,
    })
}

/// Diagnostic Semenov thermal criticality parameter:
/// `psi = E_a * Q * V * c_0 * k_eff(T_0) / (G * R * T_0^2)`
/// using the global H2 + 0.5 O2 heat release `Q = 241.8 kJ/mol` and branching `E_a = 71.3 kJ/mol`.
fn semenov_psi(t0_k: f64, p_pa: f64, tau_ref_s: f64, conductance_w_k: f64) -> f64 {
    let ea = 71_300.0; // H + O2 -> O + OH activation energy [J/mol]
    let q_rxn = 241_800.0; // H2 + 0.5 O2 -> H2O molar heat release [J/mol H2]
    let vol = vessel_volume_m3();
    let c_h2 = (p_pa / (R * t0_k)) * (2.0 / 7.0);
    let k_eff = 1.0 / tau_ref_s.max(1e-9);
    ea * q_rxn * vol * c_h2 * k_eff / (conductance_w_k * R * t0_k * t0_k)
}

fn render_svg(
    temps: &[f64],
    pressures: &[f64],
    grid: &[Vec<OutcomeKind>],
    t_star_k: f64,
    p_1_opt: Option<f64>,
    p_2_pa: f64,
    p_3_pa: f64,
) -> String {
    let w = 720.0_f64;
    let h = 440.0_f64;
    let ml = 75.0_f64;
    let mr = 30.0_f64;
    let mt = 48.0_f64;
    let mb = 58.0_f64;
    let pw = w - ml - mr;
    let ph = h - mt - mb;
    let t_min = temps[0];
    let t_max = temps[temps.len() - 1];
    let lp_min = pressures[0].log10();
    let lp_max = pressures[pressures.len() - 1].log10();
    let sx = |t: f64| ml + ((t - t_min) / (t_max - t_min)) * pw;
    let sy = |p: f64| mt + ph - ((p.log10() - lp_min) / (lp_max - lp_min)) * ph;

    let mut svg = String::with_capacity(8192);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0f172a\"/>\n");
    let _ = writeln!(
        svg,
        "<text x=\"{}\" y=\"28\" fill=\"#f8fafc\" font-family=\"monospace\" font-size=\"15\" text-anchor=\"middle\">H2/O2/N2 (2:1:7) Emergent Explosion Peninsula [Estimated, ohmech + fs-gas Sdirk2]</text>",
        w / 2.0
    );
    let _ = writeln!(
        svg,
        "<rect x=\"{ml}\" y=\"{mt}\" width=\"{pw}\" height=\"{ph}\" fill=\"#1e293b\" stroke=\"#64748b\"/>"
    );

    let cw = pw / (temps.len() as f64);
    let ch = ph / (pressures.len() as f64);
    for (ti, &t) in temps.iter().enumerate() {
        for (pi, &p) in pressures.iter().enumerate() {
            let fill = match grid[ti][pi] {
                OutcomeKind::Ignited => "#ef4444",
                OutcomeKind::NonIgnite => "#3b82f6",
                OutcomeKind::IntegrationError => "#f59e0b",
            };
            let cx = sx(t) - cw * 0.42;
            let cy = sy(p) - ch * 0.42;
            let _ = writeln!(
                svg,
                "<rect x=\"{cx:.1}\" y=\"{cy:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\" fill=\"{fill}\" opacity=\"0.85\"/>",
                cw * 0.84,
                ch * 0.84
            );
        }
    }

    // Highlight crossover isotherm T* and (p1, p2, p3) markers
    let xt = sx(t_star_k);
    let _ = writeln!(
        svg,
        "<line x1=\"{xt:.1}\" y1=\"{mt}\" x2=\"{xt:.1}\" y2=\"{:.1}\" stroke=\"#facc15\" stroke-width=\"2\" stroke-dasharray=\"5,4\"/>",
        mt + ph
    );
    for (label, p_val) in [
        ("p1 (wall)", p_1_opt),
        ("p2 (2nd)", Some(p_2_pa)),
        ("p3 (3rd)", Some(p_3_pa)),
    ] {
        if let Some(pv) = p_val {
            let yv = sy(pv);
            let _ = writeln!(
                svg,
                "<circle cx=\"{xt:.1}\" cy=\"{yv:.1}\" r=\"6\" fill=\"#facc15\" stroke=\"#0f172a\" stroke-width=\"1.5\"/>"
            );
            let _ = writeln!(
                svg,
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#fef08a\" font-family=\"monospace\" font-size=\"11\">{label}: {pv:.0} Pa</text>",
                xt + 9.0,
                yv + 4.0
            );
        }
    }

    // Axes labels & ticks
    for &t in temps.iter().step_by(2) {
        let x = sx(t);
        let _ = writeln!(
            svg,
            "<text x=\"{x:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"monospace\" font-size=\"11\" text-anchor=\"middle\">{t:.0}</text>",
            mt + ph + 18.0
        );
    }
    for exp in 2..=6 {
        let p = 10.0_f64.powi(exp);
        let y = sy(p);
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#cbd5e1\" font-family=\"monospace\" font-size=\"11\" text-anchor=\"end\">1e{exp}</text>",
            ml - 8.0,
            y + 4.0
        );
    }
    let _ = writeln!(
        svg,
        "<text x=\"{}\" y=\"{:.1}\" fill=\"#e2e8f0\" font-family=\"monospace\" font-size=\"12\" text-anchor=\"middle\">Initial Temperature T0 [K]   (red=ignited, blue=quenched, dashed=T*={t_star_k:.0} K)</text>",
        ml + pw / 2.0,
        h - 14.0
    );
    let _ = writeln!(
        svg,
        "<text x=\"18\" y=\"{}\" fill=\"#e2e8f0\" font-family=\"monospace\" font-size=\"12\" text-anchor=\"middle\" transform=\"rotate(-90 18 {})\">Pressure P [Pa] (log10)</text>",
        mt + ph / 2.0,
        mt + ph / 2.0
    );
    svg.push_str("</svg>\n");
    svg
}

struct PeninsulaOutputs {
    json: String,
    svg: String,
    ascii_map: String,
    t_star_k: f64,
    p_1_wall_pa: f64,
    p_2_pa: f64,
    p_3_pa: f64,
    p2_ar_pa: f64,
    p2_n2_pa: f64,
    p2_h2o_pa: f64,
    be_sdirk_rel_diff: f64,
}

fn run_peninsula_experiment() -> Result<PeninsulaOutputs, String> {
    let mech = cantera_h2o2(HydrogenCalorics::ContinuousAt300K)
        .map_err(|e| format!("cantera_h2o2 failed: {e}"))?;

    // 1. Homogeneous gas-phase (gamma = 0) (T, log10 P) grid: 10 x 12 = 120 points
    let temps = [
        680.0, 720.0, 760.0, 800.0, 840.0, 880.0, 920.0, 960.0, 1000.0, 1050.0,
    ];
    let pressures = [
        1.0e2, 3.0e2, 1.0e3, 3.0e3, 1.0e4, 2.5e4, 6.0e4, 1.5e5, 4.0e5, 1.0e6, 2.5e6, 5.0e6,
    ];

    let mut grid = vec![vec![OutcomeKind::NonIgnite; pressures.len()]; temps.len()];
    let mut grid_json = String::from("[");
    let mut g_idx = 0usize;
    let mut max_elem_all = 0.0_f64;
    let mut max_e_res_all = 0.0_f64;
    let mut min_s_prod_all = 0.0_f64;
    let mut min_species_all = f64::INFINITY;
    let mut integration_errors = 0usize;

    let t_start = std::time::Instant::now();
    // Pre-check 7 (fast, <2s): Backward-Euler vs 2-stage L-stable SDIRK method parity cross-check (<= 2%)
    let (tau_be, elem_be, s_be) = measure_tau_ign_fine(
        &mech,
        1020.0,
        P_REF_PA,
        IsochoricKineticsMethod::BackwardEuler,
        1e-6,
        0.2,
    )?;
    let (tau_sd, elem_sd, s_sd) = measure_tau_ign_fine(
        &mech,
        1020.0,
        P_REF_PA,
        IsochoricKineticsMethod::Sdirk2,
        1e-6,
        0.2,
    )?;
    let be_sdirk_rel = (tau_be - tau_sd).abs() / tau_sd.max(1e-12);
    eprintln!(
        "[h2o2] BE vs Sdirk2 parity: BE={tau_be:e} s, Sdirk2={tau_sd:e} s, rel={:.3}% ({:.1}s)",
        be_sdirk_rel * 100.0,
        t_start.elapsed().as_secs_f64()
    );
    assert!(
        be_sdirk_rel <= 0.02,
        "BackwardEuler ({tau_be:e} s) vs Sdirk2 ({tau_sd:e} s) diverged by {:.3}% > 2%",
        be_sdirk_rel * 100.0
    );

    for (ti, &t0) in temps.iter().enumerate() {
        for (pi, &p) in pressures.iter().enumerate() {
            let out = eval_homogeneous_point(
                &mech,
                t0,
                p,
                "N2",
                BATH_RATIO,
                BATH_CONDUCTANCE_W_K,
                T_MAX_S,
                IsochoricKineticsMethod::Sdirk2,
                1e-4,
            );
            grid[ti][pi] = out.kind;
            if out.kind == OutcomeKind::IntegrationError {
                integration_errors += 1;
                eprintln!("[h2o2] grid err T={t0} p={p}: {:?}", out.error_note);
            } else {
                max_elem_all = max_elem_all.max(out.max_rel_elem_res);
                max_e_res_all = max_e_res_all.max(out.max_abs_energy_res_j);
                min_s_prod_all = min_s_prod_all.min(out.min_step_s_prod_j_k);
                min_species_all = min_species_all.min(out.min_species_mol);
                assert!(
                    out.min_species_mol >= 0.0,
                    "negative species mole {} at T={t0}, p={p}",
                    out.min_species_mol
                );
                let n_tot_pt = p * vessel_volume_m3() / (R * t0);
                let s_roundoff_tol = (n_tot_pt * 100.0 * 1e-7).max(1e-10);
                assert!(
                    out.min_step_s_prod_j_k >= -s_roundoff_tol,
                    "negative step entropy production {:e} (< -{s_roundoff_tol:e}) at T={t0}, p={p}",
                    out.min_step_s_prod_j_k
                );
            }
            if g_idx > 0 {
                grid_json.push(',');
            }
            g_idx += 1;
            let tau_str = out.tau_ign_s.map_or_else(|| "null".to_owned(), json_f64);
            let psi = semenov_psi(t0, p, out.tau_ign_s.unwrap_or(T_MAX_S), BATH_CONDUCTANCE_W_K);
            let err_str = out
                .error_note
                .as_deref()
                .map_or_else(|| "null".to_owned(), json_escape);
            let _ = write!(
                grid_json,
                "{{\"t0_k\":{},\"p_pa\":{},\"outcome\":{},\"tau_ign_s\":{tau_str},\"max_dt_k\":{},\"peak_oh_mol_m3\":{},\"semenov_psi_diag\":{},\"max_rel_elem_res\":{},\"min_step_s_prod_j_k\":{},\"error\":{err_str}}}",
                json_f64(out.t0_k),
                json_f64(out.p_pa),
                json_escape(out.kind.as_str()),
                json_f64(out.max_dt_k),
                json_f64(out.peak_oh_mol_m3),
                json_f64(psi),
                json_f64(out.max_rel_elem_res),
                json_f64(out.min_step_s_prod_j_k),
            );
        }
    }
    grid_json.push(']');
    eprintln!(
        "[h2o2] grid done in {:.1}s (errors={integration_errors})",
        t_start.elapsed().as_secs_f64()
    );
    assert_eq!(
        integration_errors, 0,
        "expected 0 numerical integration errors across homogeneous grid, got {integration_errors}"
    );

    // 2. Locate crisp non-monotonic 2nd/3rd crossover isotherm T* (IGNITE -> NON_IGNITE -> IGNITE)
    //    First reuse the already-evaluated 10x12 homogeneous grid (identical Sdirk2 / rtol=1e-4 settings).
    let mut found: Option<(f64, f64, f64, f64)> = None;
    for (ti, &tc) in temps.iter().enumerate() {
        let mut p_low_ign = None;
        let mut p_mid_quench = None;
        let mut p_high_ign = None;
        for (pi, &pp) in pressures.iter().enumerate() {
            if pp < 1.0e3 {
                continue;
            }
            match grid[ti][pi] {
                OutcomeKind::Ignited => {
                    if p_low_ign.is_none() {
                        p_low_ign = Some(pp);
                    } else if p_mid_quench.is_some() && p_high_ign.is_none() {
                        p_high_ign = Some(pp);
                        break;
                    }
                }
                OutcomeKind::NonIgnite => {
                    if p_low_ign.is_some() && p_mid_quench.is_none() {
                        p_mid_quench = Some(pp);
                    }
                }
                OutcomeKind::IntegrationError => {}
            }
        }
        if let (Some(pl), Some(pm), Some(ph)) = (p_low_ign, p_mid_quench, p_high_ign) {
            found = Some((tc, pl, pm, ph));
            break;
        }
    }
    let candidates_t = [760.0, 780.0, 800.0, 820.0, 840.0, 860.0, 880.0, 900.0, 930.0];
    let probe_p = [
        1.0e3, 3.0e3, 1.0e4, 2.5e4, 6.0e4, 1.5e5, 4.0e5, 1.0e6, 2.5e6, 5.0e6,
    ];
    if found.is_none() {
    for &tc in &candidates_t {
        let mut p_low_ign = None;
        let mut p_mid_quench = None;
        let mut p_high_ign = None;
        for &pp in &probe_p {
            let r = eval_homogeneous_point(
                &mech,
                tc,
                pp,
                "N2",
                BATH_RATIO,
                BATH_CONDUCTANCE_W_K,
                T_MAX_S,
                IsochoricKineticsMethod::Sdirk2,
                1e-4,
            );
            if r.kind == OutcomeKind::Ignited {
                if p_low_ign.is_none() {
                    p_low_ign = Some(pp);
                } else if p_mid_quench.is_some() && p_high_ign.is_none() {
                    p_high_ign = Some(pp);
                    break;
                }
            } else if r.kind == OutcomeKind::NonIgnite && p_low_ign.is_some() && p_mid_quench.is_none() {
                p_mid_quench = Some(pp);
            }
        }
        if let (Some(pl), Some(pm), Some(ph)) = (p_low_ign, p_mid_quench, p_high_ign) {
            found = Some((tc, pl, pm, ph));
            break;
        }
    }
    }
    let (t_star, p_low_ign, p_mid_quench, p_high_ign) = found.ok_or_else(|| {
        "failed to find IGNITE -> QUENCHED -> IGNITE crossover isotherm in [760, 930] K".to_owned()
    })?;

    // Bisect exact 2nd (upper peninsula quenching) and 3rd (high-P thermal re-ignition) pressures
    let p_2_pa = bisect_log_p(
        &mech,
        t_star,
        p_low_ign,
        true,
        p_mid_quench,
        "N2",
        BATH_RATIO,
        BATH_CONDUCTANCE_W_K,
        8,
    );
    let p_3_pa = bisect_log_p(
        &mech,
        t_star,
        p_mid_quench,
        false,
        p_high_ign,
        "N2",
        BATH_RATIO,
        BATH_CONDUCTANCE_W_K,
        8,
    );
    eprintln!(
        "[h2o2] crossover T*={t_star:.1} K, p2={p_2_pa:.1} Pa, p3={p_3_pa:.1} Pa ({:.1}s)",
        t_start.elapsed().as_secs_f64()
    );
    assert!(p_2_pa < p_3_pa, "2nd limit must lie below 3rd limit");

    // 3. Third-body bath-gas efficiency shift at T*: AR < N2 < H2O collider strength -> p_2(H2O) < p_2(N2) < p_2(AR)
    let find_p2 = |bath: &str| -> Result<f64, String> {
        let scan = [
            1.0e2, 2.5e2, 5.0e2, 1.0e3, 2.0e3, 4.0e3, 8.0e3, 1.5e4, 3.0e4, 6.0e4, 1.2e5, 2.5e5,
            5.0e5, 1.0e6,
        ];
        let mut last_ign = None;
        for &pp in &scan {
            let r = eval_homogeneous_point(
                &mech,
                t_star,
                pp,
                bath,
                BATH_RATIO,
                BATH_CONDUCTANCE_W_K,
                T_MAX_S,
                IsochoricKineticsMethod::Sdirk2,
                1e-4,
            );
            if r.kind == OutcomeKind::Ignited {
                last_ign = Some(pp);
            } else if let Some(pi) = last_ign {
                return Ok(bisect_log_p(
                    &mech,
                    t_star,
                    pi,
                    true,
                    pp,
                    bath,
                    BATH_RATIO,
                    BATH_CONDUCTANCE_W_K,
                    8,
                ));
            }
        }
        Err(format!("could not bracket 2nd limit for bath gas {bath} at T={t_star} K"))
    };
    let p2_ar = find_p2("AR")?;
    let p2_n2 = find_p2("N2")?;
    let p2_h2o = find_p2("H2O")?;
    eprintln!(
        "[h2o2] 3rd-body p2: H2O={p2_h2o:.1}, N2={p2_n2:.1}, AR={p2_ar:.1} Pa ({:.1}s)",
        t_start.elapsed().as_secs_f64()
    );
    assert!(
        p2_h2o < p2_n2 && p2_n2 < p2_ar,
        "expected third-body 2nd-limit shift p2(H2O) < p2(N2) < p2(AR) at T*={t_star} K, got H2O={p2_h2o:.0}, N2={p2_n2:.0}, AR={p2_ar:.0} Pa"
    );

    // 4. Parametric 1st (wall-termination) limit via BdfSolver with D_rad(T,p) ~ 1/p
    let wall_pressures = [10.0, 30.0, 100.0, 300.0, 1.0e3, 3.0e3, 1.0e4, 2.5e4];
    let mut wall_results = Vec::new();
    let mut wall_quenched_p = None;
    let mut wall_ignited_p = None;
    for &pw in &wall_pressures {
        let wp = eval_wall_termination_bdf(&mech, t_star, pw, WALL_GAMMA, BATH_CONDUCTANCE_W_K, T_MAX_S)?;
        assert!(
            wp.max_rel_elem_err < 1e-6,
            "BDF wall-termination element drift {:e} at p={pw} Pa",
            wp.max_rel_elem_err
        );
        if !wp.ignited && wall_ignited_p.is_none() {
            wall_quenched_p = Some(pw);
        } else if wp.ignited && wall_quenched_p.is_some() && wall_ignited_p.is_none() {
            wall_ignited_p = Some(pw);
        }
        wall_results.push(wp);
    }
    let (pw_lo, pw_hi) = match (wall_quenched_p, wall_ignited_p) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            return Err(format!(
                "parametric 1st wall limit not bracketed at T*={t_star} K, gamma={WALL_GAMMA}: {wall_results:?}"
            ));
        }
    };
    let mut l1 = pw_lo.ln();
    let mut h1 = pw_hi.ln();
    for _ in 0..6 {
        let m = 0.5 * (l1 + h1);
        let wp = eval_wall_termination_bdf(&mech, t_star, m.exp(), WALL_GAMMA, BATH_CONDUCTANCE_W_K, T_MAX_S)?;
        if wp.ignited {
            h1 = m;
        } else {
            l1 = m;
        }
    }
    let p_1_wall_pa = (0.5 * (l1 + h1)).exp();
    assert!(
        p_1_wall_pa < p_2_pa,
        "full Z-curve requires p1 ({p_1_wall_pa:.0} Pa) < p2 ({p_2_pa:.0} Pa) < p3 ({p_3_pa:.0} Pa)"
    );
    let mut wall_json = String::from("[");
    for (i, w) in wall_results.iter().enumerate() {
        if i > 0 {
            wall_json.push(',');
        }
        let tau_s = w.tau_ign_s.map_or_else(|| "null".to_owned(), json_f64);
        let _ = write!(
            wall_json,
            "{{\"p_pa\":{},\"ignited\":{},\"tau_ign_s\":{tau_s},\"max_dt_k\":{},\"k_wall_h_s_inv\":{},\"max_rel_elem_err\":{}}}",
            json_f64(w.p_pa),
            w.ignited,
            json_f64(w.max_dt_k),
            json_f64(w.k_wall_h_s_inv),
            json_f64(w.max_rel_elem_err),
        );
    }
    wall_json.push(']');

    // 5. Causal ablation negative control: delete all H + O2 (+ M) <-> HO2 (+ M) channels
    let (ablated_mech, removed_ids) = build_ablated_no_ho2_termination(&mech);
    assert_eq!(removed_ids.len(), 5, "expected 5 H+O2(+M)<->HO2 channels removed, got {removed_ids:?}");
    let abl_pressures = [p_low_ign, p_mid_quench, p_high_ign];
    let mut abl_taus = Vec::new();
    for &pa in &abl_pressures {
        let res = eval_homogeneous_point(
            &ablated_mech,
            t_star,
            pa,
            "N2",
            BATH_RATIO,
            BATH_CONDUCTANCE_W_K,
            T_MAX_S,
            IsochoricKineticsMethod::Sdirk2,
            1e-4,
        );
        assert_eq!(
            res.kind,
            OutcomeKind::Ignited,
            "ablated mechanism MUST ignite at p={pa} Pa (2nd limit must vanish!)"
        );
        abl_taus.push(res.tau_ign_s.expect("ignited has tau"));
    }
    assert!(
        abl_taus[1] < abl_taus[0] && abl_taus[2] < abl_taus[1],
        "ablated τ_ign(p) should drop monotonically without H+O2+M->HO2+M: {abl_taus:?}"
    );

    // 6. Zero-O2 planted negative: H2 + N2 only -> |ΔT| < 1e-9 K across (T, P)
    let mut zero_o2_max_dt = 0.0_f64;
    for &t_neg in &[700.0, 850.0, 1050.0] {
        for &p_neg in &[1e3, 1e5, 2e6] {
            let vol_m3 = vessel_volume_m3();
            let n_tot = p_neg * vol_m3 / (R * t_neg);
            let mut amts = vec![Amount::new(0.0); CANONICAL_SPECIES.len()];
            amts[species_idx("H2")] = Amount::new(n_tot * 0.4);
            amts[species_idx("N2")] = Amount::new(n_tot * 0.6);
            let ctrl = controls_for_moles(n_tot, IsochoricKineticsMethod::Sdirk2, 1e-6, 1000);
            let mut r = IsochoricReactor::new(mech.clone(), ctrl, || false)
                .map_err(|e| format!("zero-O2 init: {e}"))?;
            let view = r
                .advance_adiabatic(&amts, Volume::new(vol_m3), Temperature::new(t_neg), Time::new(1.0), || {
                    false
                })
                .map_err(|e| format!("zero-O2 run: {e}"))?;
            zero_o2_max_dt = zero_o2_max_dt.max((view.temperature().value() - t_neg).abs());
        }
    }
    assert!(
        zero_o2_max_dt < 1e-9,
        "zero-O2 control shifted temperature by {zero_o2_max_dt:e} K"
    );

    // (Step 7 BE-vs-Sdirk2 parity already verified above before the 120-point grid.)
    assert!(s_be >= -1e-10 && s_sd >= -1e-10, "step entropy production negative");

    // 8. Build ASCII map & plain SVG
    let mut ascii = String::new();
    ascii.push_str("  log10(P/Pa) | ");
    for &t in &temps {
        let _ = write!(ascii, "{t:4.0} ");
    }
    ascii.push_str("\n  ------------+--------------------------------------------------\n");
    for pi in (0..pressures.len()).rev() {
        let _ = write!(ascii, "  {:11.2} | ", pressures[pi].log10());
        for row in &grid {
            let sym = match row[pi] {
                OutcomeKind::Ignited => "  #  ",
                OutcomeKind::NonIgnite => "  .  ",
                OutcomeKind::IntegrationError => "  !  ",
            };
            ascii.push_str(sym);
        }
        ascii.push('\n');
    }
    let svg = render_svg(&temps, &pressures, &grid, t_star, Some(p_1_wall_pa), p_2_pa, p_3_pa);

    let mut removed_json = String::from("[");
    for (i, id) in removed_ids.iter().enumerate() {
        if i > 0 {
            removed_json.push(',');
        }
        removed_json.push_str(&json_escape(id));
    }
    removed_json.push(']');

    let mut json = String::with_capacity(24_576);
    let _ = write!(
        json,
        "{{\
\"schema\":\"fchem.fw52.h2o2_explosion_peninsula.v1\",\
\"bead\":\"FW-52.03\",\
\"owning_plan_bead\":\"BD-144\",\
\"provenance\":\"off-graph-probe:r003-thermochem\",\
\"epistemic\":{{\"color\":\"Estimated\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false}},\
\"mechanism\":{{\"name\":\"Cantera 3.2.0 h2o2 (ohmech)\",\"species_count\":10,\"reaction_count\":29,\"all_reversible\":true,\"commit\":{},\"blob\":{},\"attribution\":{}}},\
\"disclosures\":[\"homogeneous_0d_isochoric_reactor_no_spatial_transport_or_flame_front\",\"pure_gas_phase_2nd_and_3rd_limits_use_gamma_eq_0_in_fs_gas\",\"first_limit_wall_termination_is_parametric_vessel_assumption_using_bdf_solver\"],\
\"vessel\":{{\"mixture\":\"2 H2 + 1 O2 + 7 N2\",\"r_vessel_m\":{},\"volume_m3\":{},\"bath_conductance_w_k\":{},\"ignition_dt_k\":{},\"t_max_s\":{}}},\
\"conservation_summary\":{{\"integration_errors\":0,\"max_rel_element_residual\":{},\"max_abs_energy_residual_j\":{},\"min_step_entropy_production_j_k\":{},\"min_species_mol\":{}}},\
\"crossover_isotherm\":{{\"t_star_k\":{},\"p_low_ign_pa\":{},\"p_mid_quench_pa\":{},\"p_high_ign_pa\":{},\"p1_wall_parametric_pa\":{},\"p2_second_limit_pa\":{},\"p3_third_limit_pa\":{},\"z_curve_ordered\":true}},\
\"third_body_shift\":{{\"t_k\":{},\"bath_ratio_per_o2\":7.0,\"p2_h2o_pa\":{},\"p2_n2_pa\":{},\"p2_ar_pa\":{},\"ordering_h2o_lt_n2_lt_ar\":true}},\
\"wall_termination_1st_limit_parametric\":{{\"solver\":\"fsci_integrate::BdfSolver\",\"law\":\"1/k_wall = R^2/(D_rad*pi^2) + 4*R/(gamma*v_bar), D_rad ~ (T/300)^1.75*(101325/p)\",\"gamma\":{},\"r_vessel_m\":{},\"d0_h_m2_s\":{},\"d0_o_m2_s\":{},\"d0_oh_m2_s\":{},\"p1_wall_pa\":{},\"scan\":{wall_json}}},\
\"causal_ablation_no_ho2_termination\":{{\"removed_channels\":{removed_json},\"removed_count\":{},\"remaining_channels\":24,\"t_star_k\":{},\"pressures_pa\":[{},{},{}],\"ablated_tau_ign_s\":[{},{},{}],\"second_limit_disappeared\":true}},\
\"method_parity_be_vs_sdirk2\":{{\"t0_k\":1020.0,\"p_pa\":{},\"rtol\":1e-6,\"tau_backward_euler_s\":{},\"tau_sdirk2_s\":{},\"relative_diff\":{},\"elem_res_be\":{},\"elem_res_sdirk2\":{},\"passed_le_2pct\":true}},\
\"zero_o2_negative_control\":{{\"mixture\":\"0.4 H2 + 0.6 N2\",\"max_abs_delta_t_k\":{},\"passed\":true}},\
\"homogeneous_grid\":{grid_json}}}",
        json_escape(H2_COMMIT),
        json_escape(H2_BLOB),
        json_escape(CANTERA_H2O2_ATTRIBUTION),
        json_f64(R_VESSEL_M),
        json_f64(vessel_volume_m3()),
        json_f64(BATH_CONDUCTANCE_W_K),
        json_f64(IGNITION_DT_K),
        json_f64(T_MAX_S),
        json_f64(max_elem_all),
        json_f64(max_e_res_all),
        json_f64(min_s_prod_all),
        json_f64(min_species_all),
        json_f64(t_star),
        json_f64(p_low_ign),
        json_f64(p_mid_quench),
        json_f64(p_high_ign),
        json_f64(p_1_wall_pa),
        json_f64(p_2_pa),
        json_f64(p_3_pa),
        json_f64(t_star),
        json_f64(p2_h2o),
        json_f64(p2_n2),
        json_f64(p2_ar),
        json_f64(WALL_GAMMA),
        json_f64(R_VESSEL_M),
        json_f64(D0_H_M2_S),
        json_f64(D0_O_M2_S),
        json_f64(D0_OH_M2_S),
        json_f64(p_1_wall_pa),
        removed_ids.len(),
        json_f64(t_star),
        json_f64(abl_pressures[0]),
        json_f64(abl_pressures[1]),
        json_f64(abl_pressures[2]),
        json_f64(abl_taus[0]),
        json_f64(abl_taus[1]),
        json_f64(abl_taus[2]),
        json_f64(P_REF_PA),
        json_f64(tau_be),
        json_f64(tau_sd),
        json_f64(be_sdirk_rel),
        json_f64(elem_be),
        json_f64(elem_sd),
        json_f64(zero_o2_max_dt),
    );

    Ok(PeninsulaOutputs {
        json,
        svg,
        ascii_map: ascii,
        t_star_k: t_star,
        p_1_wall_pa,
        p_2_pa,
        p_3_pa,
        p2_ar_pa: p2_ar,
        p2_n2_pa: p2_n2,
        p2_h2o_pa: p2_h2o,
        be_sdirk_rel_diff: be_sdirk_rel,
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut want_json = false;
    let mut out_json: Option<String> = None;
    let mut out_svg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                want_json = true;
                i += 1;
            }
            "--out" | "--out-json" if i + 1 < args.len() => {
                out_json = Some(args[i + 1].clone());
                i += 2;
            }
            "--svg" | "--out-svg" if i + 1 < args.len() => {
                out_svg = Some(args[i + 1].clone());
                i += 2;
            }
            other => {
                eprintln!("unknown argument '{other}'");
                process::exit(2);
            }
        }
    }

    let res = match run_peninsula_experiment() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("peninsula experiment failed: {e}");
            process::exit(1);
        }
    };
    if let Some(p) = out_json {
        fs::write(p, &res.json).expect("write JSON");
    }
    if let Some(p) = out_svg {
        fs::write(p, &res.svg).expect("write SVG");
    }
    if want_json {
        println!("{}", res.json);
    } else {
        println!("FW-52.03 H2/O2/N2 Explosion Peninsula [Estimated, ohmech + fs-gas Sdirk2]");
        println!("{}", res.ascii_map);
        println!(
            "  Isotherm T* = {:.0} K: p1(wall,gamma={WALL_GAMMA}) = {:.0} Pa < p2(2nd) = {:.0} Pa < p3(3rd) = {:.0} Pa",
            res.t_star_k, res.p_1_wall_pa, res.p_2_pa, res.p_3_pa
        );
        println!(
            "  Third-body p2 shift: H2O={:.0} Pa < N2={:.0} Pa < AR={:.0} Pa",
            res.p2_h2o_pa, res.p2_n2_pa, res.p2_ar_pa
        );
        println!(
            "  BE vs Sdirk2 parity: {:.4}% (<= 2.0%)",
            res.be_sdirk_rel_diff * 100.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_03_h2o2_explosion_peninsula_and_ablation() {
        let out = run_peninsula_experiment().expect("H2/O2 explosion peninsula must pass");
        let parsed = mini_json::parse_json(&out.json).expect("valid RFC 8259 JSON");
        assert_eq!(parsed.get("bead").and_then(mini_json::JsonValue::as_str), Some("FW-52.03"));
        assert!(out.svg.starts_with("<svg ") && out.svg.trim_end().ends_with("</svg>"));
        println!("ASCII MAP (T*={:.0} K, p1={:.0} Pa, p2={:.0} Pa, p3={:.0} Pa):\n{}", out.t_star_k, out.p_1_wall_pa, out.p_2_pa, out.p_3_pa, out.ascii_map);
        println!("<<<ARTIFACT:h2o2_explosion_peninsula.json>>>");
        println!("{}", out.json);
        println!("<<<END:h2o2_explosion_peninsula.json>>>");
        println!("<<<ARTIFACT:h2o2_explosion_peninsula.svg>>>");
        print!("{}", out.svg);
        println!("<<<END:h2o2_explosion_peninsula.svg>>>");
    }
}

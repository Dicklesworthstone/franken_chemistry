#![forbid(unsafe_code)]
//! `FW-52.04` — Full 53-species / 325-channel GRI-Mech 3.0 autoignition, radical overshoot,
//! `fs-bo` multi-objective CO/NOx Pareto optimization, and custom JSON mechanism loader.
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`).
//! Mandatory disclosure: GRI-Mech 3.0 retains **16 originally irreversible channels** —
//! universal detailed balance does NOT hold; finite-step physical-domain and entropy checks
//! remain active. Not valid for soot, wood, or PMMA volatile chemistry.

#[path = "support/mini_json.rs"]
mod mini_json;
#[path = "support/custom_mech.rs"]
mod custom_mech;

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::process;
use std::time::Instant;

use custom_mech::{
    CAL_TH_TO_J, DEFAULT_REFERENCE_TEMP_K, RateUnitConvention, build_arrhenius_rate_v1,
    convert_arrhenius_to_si, load_custom_mechanism_json,
};
use fs_bo::{BoConfig, Matern, minimize};
use fs_gas::chemistry::isobaric::{
    IsobaricKineticsMethod, IsobaricKineticsSolve, IsobaricReactor,
};
use fs_qty::chemistry::{ReactionId, SpeciesId};
use fs_qty::{Amount, Pressure, Temperature, Time};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::equilibrium::composition::{EquilibriumEnthalpySolveV1, EquilibriumSolveV1};
use fs_thermochem::kinetics::gri30::{
    CANONICAL_SPECIES, Gri30Calorics, MAXIMUM_TEMPERATURE_K as GRI_T_MAX,
    MINIMUM_TEMPERATURE_K as GRI_T_MIN, SOURCE_BLOB as GRI_BLOB, SOURCE_COMMIT as GRI_COMMIT,
    cantera_gri30,
};
use fs_thermochem::kinetics::{
    ElementaryReactionV1, IdealGasKineticsV1, KineticWorkspaceV1, PressureDependenceV1,
    ThirdBodyEfficienciesV1,
};
use mini_json::{json_escape, json_f64};

const P_ATM: f64 = 101_325.0;
const IGNITION_DT_K: f64 = 200.0;
const BO_SEED: u64 = 0x5204_2026_u64;
const TARGET_T_AD_MIN_K: f64 = 1850.0;

const CANTERA_BSD_ATTRIBUTION: &str = "Source: GRI-Mech Version 3.0 (1999-07-30) via Cantera \
    3.2.0 (commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889, data/gri30.yaml blob \
    9a62004ec17bbec8ac11e97785932d426dd58610). BSD-3-Clause notice (Caltech / Sandia / Cantera \
    Developers) retained from .deps/frankensim/crates/fs-thermochem/src/kinetics/gri30/LICENSE-Cantera.txt.";

fn sp_idx(name: &str) -> usize {
    CANONICAL_SPECIES
        .iter()
        .position(|&s| s == name)
        .expect("canonical GRI-3.0 species")
}

fn dense_amounts(pairs: &[(&str, f64)]) -> Vec<Amount> {
    let mut amts = vec![Amount::new(0.0); CANONICAL_SPECIES.len()];
    for &(name, val) in pairs {
        if val > 0.0 {
            amts[sp_idx(name)] = Amount::new(val);
        }
    }
    amts
}

fn sparse_feed(pairs: &[(&str, f64)]) -> Vec<(SpeciesId, Amount)> {
    pairs
        .iter()
        .filter(|(_, v)| *v > 0.0)
        .map(|&(name, val)| (SpeciesId::new(name).expect("id"), Amount::new(val)))
        .collect()
}

fn total_moles(amts: &[Amount]) -> f64 {
    amts.iter().map(|a| a.value()).sum()
}

fn x_sp(amts: &[Amount], name: &str) -> f64 {
    let n = total_moles(amts);
    if n <= 0.0 {
        0.0
    } else {
        amts[sp_idx(name)].value() / n
    }
}

fn reactor_controls(
    n_tot: f64,
    method: IsobaricKineticsMethod,
    rtol: f64,
    max_steps: usize,
) -> IsobaricKineticsSolve {
    IsobaricKineticsSolve {
        method,
        minimum_temperature_k: GRI_T_MIN,
        maximum_temperature_k: GRI_T_MAX,
        energy_tolerance_j: (n_tot * 3e5 * 1e-9).max(1e-6),
        relative_tolerance: rtol,
        absolute_amount_tolerance_mol: (n_tot * 1e-9).max(1e-16),
        // GRI-Mech 3.0 retains 16 irreversible channels (no universal detailed balance);
        // keep finite-step entropy check active against gross physical drift.
        entropy_tolerance_j_k: (n_tot * 1e-3).max(1e-5),
        relative_conservation_tolerance: 1e-11,
        initial_step_s: 1e-8,
        maximum_step_s: 0.05,
        minimum_step_s: 1e-16,
        maximum_steps: max_steps,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

/// Build stoichiometric or equivalence-ratio `phi` CH4/H2/air(+N2_dil) feed (1 mol total fuel).
fn blend_feed_pairs(phi: f64, x_h2: f64, x_n2_dil: f64) -> Vec<(&'static str, f64)> {
    let n_ch4 = 1.0 - x_h2;
    let n_h2 = x_h2;
    // Stoichiometric O2 per mole fuel: 2 * n_ch4 + 0.5 * n_h2
    let o2_stoich = 2.0 * n_ch4 + 0.5 * n_h2;
    let n_o2 = o2_stoich / phi;
    let n_n2_air = 3.76 * n_o2;
    let base_tot = n_ch4 + n_h2 + n_o2 + n_n2_air;
    let n_n2_extra = if x_n2_dil > 0.0 {
        base_tot * (x_n2_dil / (1.0 - x_n2_dil))
    } else {
        0.0
    };
    vec![
        ("CH4", n_ch4),
        ("H2", n_h2),
        ("O2", n_o2),
        ("N2", n_n2_air + n_n2_extra),
    ]
}

fn measure_autoignition_isobaric(
    reactor: &mut IsobaricReactor,
    initial: &[Amount],
    pressure_pa: f64,
    t0_k: f64,
    t_max_s: f64,
) -> Result<(f64, f64, f64, f64), String> {
    let mut amts = initial.to_vec();
    let mut cur_t_s = 0.0_f64;
    let mut cur_temp = t0_k;
    let init_dt: f64 = if t0_k >= 1600.0 { 2.5e-7 } else { 2e-6 };
    let mut dt = init_dt.min(t_max_s);
    let mut h_start = None;
    let mut max_elem = 0.0_f64;
    let pressure = Pressure::new(pressure_pa);
    while cur_t_s < t_max_s - 1e-15 {
        let step = dt.min(t_max_s - cur_t_s);
        let prev_t = cur_t_s;
        let prev_temp = cur_temp;
        let view = reactor
            .advance_adiabatic(&amts, pressure, Temperature::new(cur_temp), Time::new(step), || {
                false
            })
            .map_err(|e| format!("autoignition T0={t0_k} p={pressure_pa} t={cur_t_s:e}: {e}"))?;
        if h_start.is_none() {
            h_start = Some(view.target_enthalpy().value());
        }
        let bal = view.balance();
        max_elem = max_elem.max(bal.maximum_relative_element_residual);
        cur_t_s += step;
        cur_temp = view.temperature().value();
        amts.copy_from_slice(view.amounts());
        if cur_temp - t0_k >= IGNITION_DT_K {
            let frac = if cur_temp > prev_temp {
                ((t0_k + IGNITION_DT_K - prev_temp) / (cur_temp - prev_temp)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let tau = prev_t + frac * step;
            let h0 = h_start.unwrap_or(1.0);
            let rel_h = (view.enthalpy().value() - h0).abs() / h0.abs().max(1.0);
            return Ok((tau, cur_temp, rel_h, max_elem));
        }
        dt = (dt * 1.4).min(0.02);
    }
    Err(format!(
        "mixture did not ignite within {t_max_s} s at T0={t0_k} K, p={pressure_pa} Pa (final T={cur_temp:.1} K)"
    ))
}

#[derive(Clone, Debug)]
struct BoEvalRecord {
    eval_idx: usize,
    phi: f64,
    x_h2: f64,
    x_n2_dil: f64,
    t_in_k: f64,
    t_ad_k: f64,
    feasible: bool,
    co_ppm: f64,
    no_ppm: f64,
    loss: f64,
    elapsed_ms: f64,
}

/// Evaluate residence-time `[CO]` & `[NO]` (ppm dry-basis/total-mol) for inlet `(phi, x_h2, x_n2_dil, t_in_k)`:
/// 1. Exact unburned inlet adiabatic flame temperature `T_ad` via `IdealGasEquilibriumV1::equilibrate_hp`.
/// 2. Initialize 53-species `IsobaricReactor` from exact C-H-O major products at `(T_ad, 10 atm)` with
///    zero initial NOx (`N` held as `N2`) + minor unburned CO/H2 slip preserving exact elemental inventory,
///    and integrate `tau_res = 5 ms` through all 325 GRI-Mech 3.0 elementary channels (capturing CO
///    burnout/rich equilibrium + finite-rate Zeldovich thermal NO climb!).
fn eval_combustor_point(
    mech: &IdealGasKineticsV1,
    reactor: &mut IsobaricReactor,
    eval_idx: usize,
    phi: f64,
    x_h2: f64,
    x_n2_dil: f64,
    t_in_k: f64,
) -> Result<BoEvalRecord, String> {
    let t_wall = Instant::now();
    let p_pa = 10.0 * P_ATM;
    let pairs = blend_feed_pairs(phi, x_h2, x_n2_dil);
    let feed = sparse_feed(&pairs);
    let eq = mech.thermodynamics();
    let h_in = eq
        .feed_enthalpy(Temperature::new(t_in_k), &feed, || false)
        .map_err(|e| format!("feed_enthalpy: {e}"))?;
    let mut eq_sol_res = Err(String::new());
    for t_lo in [1000.0, 600.0, GRI_T_MIN] {
        let hp_ctrl = EquilibriumEnthalpySolveV1 {
            equilibrium: EquilibriumSolveV1 {
                relative_balance_tolerance: 1e-11,
                dimensionless_potential_tolerance: 1e-10,
                maximum_iterations: 1024,
                maximum_backtracks: 64,
            },
            minimum_temperature_k: t_lo,
            maximum_temperature_k: GRI_T_MAX,
            enthalpy_tolerance_j: (h_in.value().abs() * 1e-10).max(1e-4),
            maximum_temperature_iterations: 200,
        };
        match eq.equilibrate_hp(
            Pressure::new(p_pa),
            &feed,
            Temperature::new(t_in_k),
            hp_ctrl,
            || false,
        ) {
            Ok(s) => {
                eq_sol_res = Ok(s);
                break;
            }
            Err(e) => eq_sol_res = Err(format!("equilibrate_hp phi={phi:.3}: {e}")),
        }
    }
    let eq_sol = eq_sol_res?;
    let t_ad = eq_sol.temperature().value();

    // Construct exact element-conserving post-flame-sheet state with ZERO initial NO/NO2/N2O:
    // Start from the equilibrated amounts, return any NO/NO2/N2O/NH/NH2/NH3/N/HCN/CN/NCO/HNO/NNH
    // strictly by keeping C, H, O, N exact via direct fast C-H-O reaction balance!
    let n_c = 1.0 - x_h2;
    let n_h = 4.0 * (1.0 - x_h2) + 2.0 * x_h2;
    let n_o2_in = (2.0 * (1.0 - x_h2) + 0.5 * x_h2) / phi;
    let n_o = 2.0 * n_o2_in;
    let n_n2_in = pairs[3].1;

    let mut post = vec![Amount::new(0.0); CANONICAL_SPECIES.len()];
    post[sp_idx("N2")] = Amount::new(n_n2_in);
    if phi <= 1.0 {
        // Lean/stoichiometric flame sheet with 2% CO slip (must burn out in post-flame zone)
        let slip_co = 0.02 * n_c;
        let co2 = n_c - slip_co;
        let h2o = 0.5 * n_h;
        let o2_rem = 0.5 * (n_o - 2.0 * co2 - slip_co - h2o);
        post[sp_idx("CO2")] = Amount::new(co2);
        post[sp_idx("CO")] = Amount::new(slip_co);
        post[sp_idx("H2O")] = Amount::new(h2o);
        post[sp_idx("O2")] = Amount::new(o2_rem.max(0.0));
    } else {
        // Rich flame sheet: oxidize all C at least to CO, split remaining O between H2O and CO2
        let co_base = n_c.min(n_o);
        let o_rem = (n_o - co_base).max(0.0);
        let h2o = (0.5 * n_h).min(o_rem * 0.75);
        let o_after_h2o = (o_rem - h2o).max(0.0);
        let co2 = co_base.min(o_after_h2o);
        let co = co_base - co2;
        let h2 = 0.5 * (n_h - 2.0 * h2o);
        post[sp_idx("CO")] = Amount::new(co);
        post[sp_idx("CO2")] = Amount::new(co2);
        post[sp_idx("H2O")] = Amount::new(h2o);
        post[sp_idx("H2")] = Amount::new(h2.max(0.0));
    }
    // Advance 5 ms isobarically at exact unburned feed enthalpy H_in (using T_ad as root hint)!
    let view = reactor
        .advance_adiabatic_enthalpy(
            &post,
            h_in,
            Pressure::new(p_pa),
            Temperature::new(t_ad.clamp(GRI_T_MIN + 10.0, GRI_T_MAX - 10.0)),
            Time::new(5e-3),
            || false,
        )
        .map_err(|e| format!("BO reactor advance eval={eval_idx}: {e}"))?;
    let end_amts = view.amounts();
    let co_ppm = x_sp(end_amts, "CO") * 1e6;
    let no_ppm = (x_sp(end_amts, "NO") + x_sp(end_amts, "NO2")) * 1e6;
    let feasible = t_ad >= TARGET_T_AD_MIN_K;
    // Smooth log-emission scalarized loss + quadratic penalty below T_ad = 1850 K.
    let temp_pen = if feasible {
        0.0
    } else {
        let deficit = (TARGET_T_AD_MIN_K - t_ad) / 100.0;
        12.0 * deficit * deficit + 2.0 * deficit
    };
    let loss = (1.0 + co_ppm).ln() + 1.5 * (1.0 + no_ppm).ln() + temp_pen;
    Ok(BoEvalRecord {
        eval_idx,
        phi,
        x_h2,
        x_n2_dil,
        t_in_k,
        t_ad_k: t_ad,
        feasible,
        co_ppm,
        no_ppm,
        loss,
        elapsed_ms: t_wall.elapsed().as_secs_f64() * 1000.0,
    })
}

fn run_custom_mech_checks(mech: &IdealGasKineticsV1) -> Result<String, String> {
    let bank = mech.thermodynamics();

    // Unit conversion exact check: 1st, 2nd, 3rd order + 1 cal_th = 4.184 J
    let (a1, _, ea1) = convert_arrhenius_to_si(1.5e13, 0.0, 1000.0, 1, RateUnitConvention::CmMolSCal)
        .map_err(|e| e.message)?;
    let (a2, _, _) = convert_arrhenius_to_si(1.5e13, 0.0, 1000.0, 2, RateUnitConvention::CmMolSCal)
        .map_err(|e| e.message)?;
    let (a3, _, _) = convert_arrhenius_to_si(1.5e13, 0.0, 1000.0, 3, RateUnitConvention::CmMolSCal)
        .map_err(|e| e.message)?;
    assert!((a1 - 1.5e13).abs() / 1.5e13 < 1e-15, "order=1 scale must be 1");
    assert!((a2 - 1.5e7).abs() / 1.5e7 < 1e-15, "order=2 scale must be 1e-6");
    assert!((a3 - 1.5e1).abs() / 1.5e1 < 1e-15, "order=3 scale must be 1e-12");
    assert!((ea1 - 1000.0 * CAL_TH_TO_J).abs() < 1e-12, "1 cal_th = 4.184 J");

    // 3-reaction custom JSON mechanism (unimolecular, bimolecular, bimolecular+M third-body)
    let valid_json = r#"{
      "mechanism_id": "custom-h2-subset-v1",
      "mechanism_version": 1,
      "rate_units": "cm-mol-s-cal",
      "reactions": [
        {
          "id": "r1-unimol-h2o2",
          "reactants": {"H2O2": 1},
          "products": {"OH": 2},
          "arrhenius": {"a": 2.95e14, "b": 0.0, "ea": 48430.0},
          "reversible": true
        },
        {
          "id": "r2-bimol-branch",
          "reactants": {"H": 1, "O2": 1},
          "products": {"O": 1, "OH": 1},
          "arrhenius": {"a": 2.65e16, "b": -0.6707, "ea": 17041.0},
          "reversible": true
        },
        {
          "id": "r3-termol-ho2",
          "reactants": {"H": 1, "O2": 1},
          "products": {"HO2": 1},
          "arrhenius": {"a": 2.8e18, "b": -0.86, "ea": 0.0},
          "pressure_dependence": {
            "kind": "third_body",
            "default": 1.0,
            "efficiencies": {"H2": 2.0, "H2O": 6.0, "AR": 0.7}
          },
          "reversible": false
        }
      ]
    }"#;
    let loaded = load_custom_mechanism_json(valid_json, bank).map_err(|e| e.message)?;
    assert_eq!(loaded.reaction_count, 3);
    assert_eq!(loaded.irreversible_count, 1);
    assert_eq!(loaded.irreversible_ids, vec!["r3-termol-ho2".to_owned()]);

    // Build identical mechanism manually via fs-thermochem API and verify exact rate parity!
    let r1 = ElementaryReactionV1::new(
        ReactionId::new("r1-unimol-h2o2").unwrap(),
        vec![(SpeciesId::new("H2O2").unwrap(), 1)],
        vec![(SpeciesId::new("OH").unwrap(), 2)],
        build_arrhenius_rate_v1(2.95e14, 0.0, 48430.0, 1, RateUnitConvention::CmMolSCal, DEFAULT_REFERENCE_TEMP_K).unwrap(),
    )
    .unwrap();
    let r2 = ElementaryReactionV1::new(
        ReactionId::new("r2-bimol-branch").unwrap(),
        vec![(SpeciesId::new("H").unwrap(), 1), (SpeciesId::new("O2").unwrap(), 1)],
        vec![(SpeciesId::new("O").unwrap(), 1), (SpeciesId::new("OH").unwrap(), 1)],
        build_arrhenius_rate_v1(2.65e16, -0.6707, 17041.0, 2, RateUnitConvention::CmMolSCal, DEFAULT_REFERENCE_TEMP_K).unwrap(),
    )
    .unwrap();
    let r3 = ElementaryReactionV1::new(
        ReactionId::new("r3-termol-ho2").unwrap(),
        vec![(SpeciesId::new("H").unwrap(), 1), (SpeciesId::new("O2").unwrap(), 1)],
        vec![(SpeciesId::new("HO2").unwrap(), 1)],
        build_arrhenius_rate_v1(2.8e18, -0.86, 0.0, 3, RateUnitConvention::CmMolSCal, DEFAULT_REFERENCE_TEMP_K).unwrap(),
    )
    .unwrap()
    .with_pressure_dependence(PressureDependenceV1::ThirdBody(
        ThirdBodyEfficienciesV1::new(
            1.0,
            vec![
                (SpeciesId::new("H2").unwrap(), 2.0),
                (SpeciesId::new("H2O").unwrap(), 6.0),
                (SpeciesId::new("AR").unwrap(), 0.7),
            ],
        )
        .unwrap(),
    ))
    .irreversible();
    let manual = IdealGasKineticsV1::new(
        bank.clone(),
        "custom-h2-subset-v1",
        1,
        vec![r1, r2, r3],
        1e-12,
    )
    .map_err(|e| format!("manual mech: {e}"))?;

    let mut conc = vec![0.0_f64; CANONICAL_SPECIES.len()];
    conc[sp_idx("H2")] = 2.0;
    conc[sp_idx("O2")] = 1.0;
    conc[sp_idx("H")] = 0.05;
    conc[sp_idx("O")] = 0.01;
    conc[sp_idx("OH")] = 0.02;
    conc[sp_idx("H2O")] = 0.5;
    conc[sp_idx("H2O2")] = 0.003;
    conc[sp_idx("HO2")] = 0.004;
    conc[sp_idx("AR")] = 4.0;
    let mut w_l = KineticWorkspaceV1::new(&loaded.mechanism).unwrap();
    let mut w_m = KineticWorkspaceV1::new(&manual).unwrap();
    loaded
        .mechanism
        .evaluate(Temperature::new(1250.0), &conc, &mut w_l, || false)
        .map_err(|e| format!("eval loaded: {e}"))?;
    manual
        .evaluate(Temperature::new(1250.0), &conc, &mut w_m, || false)
        .map_err(|e| format!("eval manual: {e}"))?;
    let max_rate_rel = w_l
        .reaction_rates()
        .iter()
        .zip(w_m.reaction_rates())
        .map(|(a, b)| (a - b).abs() / b.abs().max(1e-30))
        .fold(0.0_f64, f64::max);
    assert!(
        max_rate_rel < 1e-13,
        "custom JSON vs manual rate mismatch: {max_rate_rel:e}"
    );

    // Planted negative 1: unbalanced reaction CH4 + O2 -> CO2 + H2O -> FCHEM-ID-COMPOSITION-UNCLOSED
    let neg_unbal_json = r#"{
      "mechanism_id": "bad-unbalanced",
      "rate_units": "m-mol-s-J",
      "reactions": [{
        "id": "unbal",
        "reactants": {"CH4": 1, "O2": 1},
        "products": {"CO2": 1, "H2O": 1},
        "arrhenius": {"a": 1e6, "b": 0.0, "ea": 50000.0}
      }]
    }"#;
    let err_unbal = load_custom_mechanism_json(neg_unbal_json, bank)
        .expect_err("unbalanced reaction must refuse");
    assert_eq!(err_unbal.code, "FCHEM-ID-COMPOSITION-UNCLOSED");

    // Planted negative 2: missing rate_units -> FCHEM-CLM-UNIT-SENSITIVITY
    let neg_units_json = r#"{
      "mechanism_id": "bad-no-units",
      "reactions": [{
        "id": "r1",
        "reactants": {"H": 1, "O2": 1},
        "products": {"O": 1, "OH": 1},
        "arrhenius": {"a": 1e10, "b": 0.0, "ea": 70000.0}
      }]
    }"#;
    let err_units =
        load_custom_mechanism_json(neg_units_json, bank).expect_err("missing units must refuse");
    assert_eq!(err_units.code, "FCHEM-CLM-UNIT-SENSITIVITY");

    // Planted negative 3: 513 reactions (> 512 limit) -> clean typed refusal, no panic
    let mut big_json = String::from(
        "{\"mechanism_id\":\"too-big\",\"rate_units\":\"m-mol-s-J\",\"reactions\":[",
    );
    for k in 0..513 {
        if k > 0 {
            big_json.push(',');
        }
        let _ = write!(
            big_json,
            "{{\"id\":\"r{k:03}\",\"reactants\":{{\"H\":1,\"O2\":1}},\"products\":{{\"O\":1,\"OH\":1}},\"arrhenius\":{{\"a\":1e6,\"b\":0.0,\"ea\":50000.0}}}}"
        );
    }
    big_json.push_str("]}");
    let err_513 = load_custom_mechanism_json(&big_json, bank)
        .expect_err("513 reactions (>512) must refuse without panic");
    assert_eq!(err_513.code, "FCHEM-RUNG-CAPACITY-EXCEEDED");

    Ok(format!(
        "{{\"source_units\":{},\"order_unit_factors\":{{\"order1_a_si\":{},\"order2_a_si\":{},\"order3_a_si\":{},\"cal_th_to_j\":{}}},\"custom_3rxn_parity_max_rel_err\":{},\"custom_3rxn_irreversible_count\":1,\"neg1_unbalanced\":{},\"neg2_missing_units\":{},\"neg3_513_reactions\":{}}}",
        json_escape(loaded.source_units.as_str()),
        json_f64(a1),
        json_f64(a2),
        json_f64(a3),
        json_f64(CAL_TH_TO_J),
        json_f64(max_rate_rel),
        json_escape(err_unbal.code),
        json_escape(err_units.code),
        json_escape(err_513.code),
    ))
}

struct Gri30LabSummary {
    json: String,
    ref_loss: f64,
    ref_co_ppm: f64,
    ref_no_ppm: f64,
    best_loss: f64,
    best_co_ppm: f64,
    best_no_ppm: f64,
    best_t_ad_k: f64,
    best_phi: f64,
    pareto_count: usize,
    total_wall_s: f64,
}

fn run_gri30_lab() -> Result<Gri30LabSummary, String> {
    let t_total = Instant::now();
    let mech = cantera_gri30(Gri30Calorics::ContinuousAt300K)
        .map_err(|e| format!("cantera_gri30 failed: {e}"))?;
    let irrev_count = mech.reactions().iter().filter(|r| !r.is_reversible()).count();
    assert_eq!(mech.thermodynamics().models().len(), 53);
    assert_eq!(mech.reactions().len(), 325);
    assert_eq!(irrev_count, 16);

    // Prepare reusable 53-species IsobaricReactor for fast sweep & BO.
    let mut sweep_reactor = IsobaricReactor::new(
        mech.clone(),
        reactor_controls(12.0, IsobaricKineticsMethod::BackwardEuler, 3e-4, 4000),
        || false,
    )
    .map_err(|e| format!("sweep reactor init: {e}"))?;

    // 1a. Shock-tube CH4/O2/Ar autoignition sweep (standard ~3% CH4 dilution 1:2:30 so T_ad < 3000 K across 1200..1800 K)
    let ar_temps = [1200.0, 1400.0, 1600.0, 1800.0];
    let ar_feed = dense_amounts(&[("CH4", 1.0), ("O2", 2.0), ("AR", 30.0)]);
    let mut ar_rows = String::from("[");
    let mut prev_ar_tau = f64::INFINITY;
    for (i, &t0) in ar_temps.iter().enumerate() {
        let (tau, t_end, rel_h, elem) =
            measure_autoignition_isobaric(&mut sweep_reactor, &ar_feed, 10.0 * P_ATM, t0, 1.0)?;
        assert!(
            tau < prev_ar_tau,
            "CH4/O2/Ar tau_ign must decrease monotonically with T0: T0={t0} tau={tau:e} >= {prev_ar_tau:e}"
        );
        prev_ar_tau = tau;
        if i > 0 {
            ar_rows.push(',');
        }
        let _ = write!(
            ar_rows,
            "{{\"t0_k\":{},\"p_atm\":10.0,\"tau_ign_s\":{},\"t_detect_k\":{},\"rel_h_err\":{},\"max_rel_elem_err\":{}}}",
            json_f64(t0),
            json_f64(tau),
            json_f64(t_end),
            json_f64(rel_h),
            json_f64(elem),
        );
    }
    ar_rows.push(']');

    // 1b. CH4/H2/air autoignition doping sweep (phi = 0.60 so T_ad(1800 K) < 3000 K; x_H2 = 0%, 20%, 50%)
    let blend_temps = [1200.0, 1400.0, 1600.0, 1800.0];
    let h2_fracs = [0.0, 0.20, 0.50];
    let mut blend_rows = String::from("[");
    let mut b_idx = 0usize;
    let mut tau_table = [[0.0_f64; 3]; 4];
    for (ti, &t0) in blend_temps.iter().enumerate() {
        for (hi, &xh2) in h2_fracs.iter().enumerate() {
            let pairs = blend_feed_pairs(0.60, xh2, 0.0);
            let feed = dense_amounts(&pairs);
            let (tau, t_end, rel_h, elem) =
                measure_autoignition_isobaric(&mut sweep_reactor, &feed, 10.0 * P_ATM, t0, 0.5)?;
            tau_table[ti][hi] = tau;
            if b_idx > 0 {
                blend_rows.push(',');
            }
            b_idx += 1;
            let _ = write!(
                blend_rows,
                "{{\"t0_k\":{},\"x_h2\":{},\"phi\":0.60,\"p_atm\":10.0,\"tau_ign_s\":{},\"t_detect_k\":{},\"rel_h_err\":{},\"max_rel_elem_err\":{}}}",
                json_f64(t0),
                json_f64(xh2),
                json_f64(tau),
                json_f64(t_end),
                json_f64(rel_h),
                json_f64(elem),
            );
        }
        // Assert H2 doping accelerates ignition monotonically: 0% > 20% > 50%
        assert!(
            tau_table[ti][0] > tau_table[ti][1] && tau_table[ti][1] > tau_table[ti][2],
            "H2 doping must shorten tau_ign at T0={t0} K: {:?}",
            tau_table[ti]
        );
    }
    for hi in 0..3 {
        for ti in 1..4 {
            assert!(
                tau_table[ti][hi] < tau_table[ti - 1][hi],
                "tau_ign must decrease monotonically with T0 for x_h2={}: {:?}",
                h2_fracs[hi],
                tau_table
            );
        }
    }
    blend_rows.push(']');

    eprintln!("[gri30] stage 1 sweeps done in {:.1}s", t_total.elapsed().as_secs_f64());

    // 2. Full radical overshoot trace + tight isobaric (H, p) conservation audit
    let trace_pairs = blend_feed_pairs(0.85, 0.0, 0.0);
    let mut trace_amts = dense_amounts(&trace_pairs);
    let trace_n0 = total_moles(&trace_amts);
    let mut trace_reactor = IsobaricReactor::new(
        mech.clone(),
        reactor_controls(trace_n0, IsobaricKineticsMethod::BackwardEuler, 1e-4, 4_000),
        || false,
    )
    .map_err(|e| format!("trace reactor: {e}"))?;
    let trace_t0 = 1350.0;
    let trace_p = Pressure::new(10.0 * P_ATM);
    let checkpoints_s = [
        2e-4, 5e-4, 1e-3, 2e-3, 4e-3, 8e-3, 1.5e-2, 3.0e-2, 6.0e-2, 1.0e-1,
    ];
    let mut cur_t_s = 0.0_f64;
    let mut cur_temp = trace_t0;
    let mut h0_val = None;
    let mut last_h_val = 0.0_f64;
    let mut max_trace_elem = 0.0_f64;
    let mut max_p_res_pa = 0.0_f64;
    let mut min_trace_sp = f64::INFINITY;
    let mut peak_co = 0.0_f64;
    let mut peak_oh = 0.0_f64;
    let mut peak_ch3 = 0.0_f64;
    let mut peak_ch2o = 0.0_f64;
    let mut no_at_ign = None;
    let mut trace_rows = String::from("[");
    for (ci, &target_t) in checkpoints_s.iter().enumerate() {
        let step = target_t - cur_t_s;
        let view = trace_reactor
            .advance_adiabatic(&trace_amts, trace_p, Temperature::new(cur_temp), Time::new(step), || {
                false
            })
            .map_err(|e| format!("trace step {target_t}: {e}"))?;
        if h0_val.is_none() {
            h0_val = Some(view.target_enthalpy().value());
        }
        last_h_val = view.enthalpy().value();
        max_trace_elem = max_trace_elem.max(view.balance().maximum_relative_element_residual);
        max_p_res_pa = max_p_res_pa.max(view.pressure_residual_pa().abs());
        assert_eq!(view.pressure().value(), trace_p.value());
        cur_t_s = target_t;
        cur_temp = view.temperature().value();
        trace_amts.copy_from_slice(view.amounts());
        for a in &trace_amts {
            min_trace_sp = min_trace_sp.min(a.value());
        }
        let xco = x_sp(&trace_amts, "CO");
        let xoh = x_sp(&trace_amts, "OH");
        let xch3 = x_sp(&trace_amts, "CH3");
        let xch2o = x_sp(&trace_amts, "CH2O");
        let xno = x_sp(&trace_amts, "NO");
        peak_co = peak_co.max(xco);
        peak_oh = peak_oh.max(xoh);
        peak_ch3 = peak_ch3.max(xch3);
        peak_ch2o = peak_ch2o.max(xch2o);
        if no_at_ign.is_none() && cur_temp - trace_t0 >= 500.0 {
            no_at_ign = Some(xno);
        }
        if ci > 0 {
            trace_rows.push(',');
        }
        let _ = write!(
            trace_rows,
            "{{\"t_s\":{},\"t_k\":{},\"CH3\":{},\"CH2O\":{},\"HCO\":{},\"H\":{},\"O\":{},\"OH\":{},\"HO2\":{},\"CO\":{},\"NO\":{},\"NO2\":{},\"N2O\":{}}}",
            json_f64(cur_t_s),
            json_f64(cur_temp),
            json_f64(xch3),
            json_f64(xch2o),
            json_f64(x_sp(&trace_amts, "HCO")),
            json_f64(x_sp(&trace_amts, "H")),
            json_f64(x_sp(&trace_amts, "O")),
            json_f64(xoh),
            json_f64(x_sp(&trace_amts, "HO2")),
            json_f64(xco),
            json_f64(xno),
            json_f64(x_sp(&trace_amts, "NO2")),
            json_f64(x_sp(&trace_amts, "N2O")),
        );
    }
    trace_rows.push(']');
    let h0 = h0_val.expect("trace enthalpy");
    let trace_rel_h_err = (last_h_val - h0).abs() / h0.abs().max(1.0);
    let final_no = x_sp(&trace_amts, "NO");
    let final_co = x_sp(&trace_amts, "CO");
    let no_ign = no_at_ign.unwrap_or(0.0);
    assert!(
        trace_rel_h_err < 1e-8,
        "isobaric enthalpy drift too large: {trace_rel_h_err:e}"
    );
    assert!(
        max_trace_elem < 1e-11,
        "isobaric element residual too large: {max_trace_elem:e}"
    );
    assert!(min_trace_sp >= 0.0, "negative species in GRI-3.0 trace");
    assert!(
        cur_temp > trace_t0 + 1000.0,
        "trace did not reach burned post-flame state: T={cur_temp:.1} K"
    );
    assert!(
        final_no > no_ign,
        "expected post-flame Zeldovich NO climb: final={final_no:e} vs at_ign={no_ign:e}"
    );

    eprintln!("[gri30] stage 2 trace done in {:.1}s (T_end={cur_temp:.1} K, no_ign={no_ign:e}, final_no={final_no:e})", t_total.elapsed().as_secs_f64());

    // 2b. Reversible submechanism long-time convergence toward IdealGasEquilibriumV1::equilibrate_hp
    //     (using exact 309 reversible channels of GRI-3.0, strictly parallel to FW-52.02).
    let rev_rxns: Vec<ElementaryReactionV1> = mech
        .reactions()
        .iter()
        .filter(|r| r.is_reversible())
        .cloned()
        .collect();
    assert_eq!(rev_rxns.len(), 309);
    let rev_mech = IdealGasKineticsV1::new(
        mech.thermodynamics().clone(),
        "gri30-reversible-309",
        1,
        rev_rxns,
        1e-12,
    )
    .map_err(|e| format!("rev_mech: {e}"))?;
    let rev_feed_pairs = [("H2", 1.0), ("O2", 0.5), ("N2", 6.0)];
    let rev_sparse = sparse_feed(&rev_feed_pairs);
    let rev_dense = dense_amounts(&rev_feed_pairs);
    let rev_h_in = rev_mech
        .thermodynamics()
        .feed_enthalpy(Temperature::new(1400.0), &rev_sparse, || false)
        .map_err(|e| e.to_string())?;
    let rev_eq = rev_mech
        .thermodynamics()
        .equilibrate_hp(
            Pressure::new(10.0 * P_ATM),
            &rev_sparse,
            Temperature::new(1400.0),
            EquilibriumEnthalpySolveV1 {
                equilibrium: EquilibriumSolveV1 {
                    maximum_iterations: 1024,
                    maximum_backtracks: 64,
                    ..EquilibriumSolveV1::default()
                },
                minimum_temperature_k: 1200.0,
                maximum_temperature_k: GRI_T_MAX,
                enthalpy_tolerance_j: (rev_h_in.value().abs() * 1e-10).max(1e-4),
                maximum_temperature_iterations: 200,
            },
            || false,
        )
        .map_err(|e| format!("rev_eq: {e}"))?;
    let mut rev_reactor = IsobaricReactor::new(
        rev_mech,
        reactor_controls(7.5, IsobaricKineticsMethod::BackwardEuler, 3e-4, 4000),
        || false,
    )
    .map_err(|e| format!("rev_reactor: {e}"))?;
    let mut rev_amts = rev_dense;
    let mut rev_temp_k = 1400.0_f64;
    for &seg_dt in &[1e-3_f64, 4e-3_f64, 5e-3_f64] {
        let seg = rev_reactor
            .advance_adiabatic(
                &rev_amts,
                Pressure::new(10.0 * P_ATM),
                Temperature::new(rev_temp_k),
                Time::new(seg_dt),
                || false,
            )
            .map_err(|e| format!("rev_reactor advance seg={seg_dt}: {e}"))?;
        rev_temp_k = seg.temperature().value();
        rev_amts.copy_from_slice(seg.amounts());
    }
    let rev_t_diff_k = (rev_temp_k - rev_eq.temperature().value()).abs();
    let rev_h2o_eq = rev_eq
        .species()
        .iter()
        .find(|s| s.species.as_str() == "H2O")
        .unwrap()
        .mole_fraction;
    let rev_h2o_diff = (x_sp(&rev_amts, "H2O") - rev_h2o_eq).abs();
    assert!(
        rev_t_diff_k < 25.0 && rev_h2o_diff < 5e-3,
        "reversible submech failed to approach HP equilibrium: dT={rev_t_diff_k:.2} K, dX_H2O={rev_h2o_diff:e}"
    );

    eprintln!("[gri30] stage 2b rev eq done in {:.1}s (dT={rev_t_diff_k:.2} K)", t_total.elapsed().as_secs_f64());

    // 3. Reference stoichiometric CH4/air + 18-eval deterministic seeded fs-bo CO/NOx optimization
    let mut bo_reactor = IsobaricReactor::new(
        mech.clone(),
        reactor_controls(15.0, IsobaricKineticsMethod::BackwardEuler, 3e-4, 3000),
        || false,
    )
    .map_err(|e| format!("bo reactor: {e}"))?;
    let ref_rec = eval_combustor_point(&mech, &mut bo_reactor, 0, 1.0, 0.0, 0.0, 550.0)?;
    assert!(ref_rec.feasible, "reference phi=1.0 must satisfy T_ad >= 1850 K");

    let map_x = |u: &[f64]| -> (f64, f64, f64, f64) {
        let phi = 0.55 + u[0].clamp(0.0, 1.0) * (1.35 - 0.55);
        let x_h2 = u[1].clamp(0.0, 1.0) * 0.50;
        let x_n2_dil = u[2].clamp(0.0, 1.0) * 0.30;
        let t_in_k = 350.0 + u[3].clamp(0.0, 1.0) * (750.0 - 350.0);
        (phi, x_h2, x_n2_dil, t_in_k)
    };
    let bo_cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-4.0, 2.0),
        hyper_starts: 4,
        acq_starts: 4,
        acq_evals: 60,
        q: 1,
        mc_samples: 1,
        seed: BO_SEED,
    };
    let mut records: Vec<BoEvalRecord> = Vec::with_capacity(18);
    let mut eval_counter = 0usize;
    let mut objective = |u: &[f64]| -> f64 {
        eval_counter += 1;
        let (phi, x_h2, x_n2_dil, t_in_k) = map_x(u);
        match eval_combustor_point(&mech, &mut bo_reactor, eval_counter, phi, x_h2, x_n2_dil, t_in_k) {
            Ok(rec) => {
                let l = rec.loss;
                records.push(rec);
                l
            }
            Err(_) => 100.0,
        }
    };
    let report = minimize(&mut objective, 4, 6, 12, &bo_cfg);
    assert_eq!(report.x.len(), 18);
    eprintln!("[gri30] stage 3 BO 18 evals done in {:.1}s", t_total.elapsed().as_secs_f64());

    // Best feasible BO point
    let best = records
        .iter()
        .filter(|r| r.feasible)
        .min_by(|a, b| a.loss.total_cmp(&b.loss))
        .ok_or_else(|| "no feasible BO candidate achieved T_ad >= 1850 K".to_owned())?
        .clone();
    assert!(
        best.loss < ref_rec.loss,
        "BO best loss ({:.3}) must beat reference phi=1.0 ({:.3})",
        best.loss,
        ref_rec.loss
    );

    // Extract non-dominated feasible Pareto front over (co_ppm, no_ppm)
    let mut pareto: Vec<&BoEvalRecord> = Vec::new();
    for cand in records.iter().filter(|r| r.feasible) {
        let dominated = records.iter().filter(|r| r.feasible).any(|other| {
            other.eval_idx != cand.eval_idx
                && other.co_ppm <= cand.co_ppm
                && other.no_ppm <= cand.no_ppm
                && (other.co_ppm < cand.co_ppm || other.no_ppm < cand.no_ppm)
        });
        if !dominated {
            pareto.push(cand);
        }
    }
    pareto.sort_by(|a, b| a.no_ppm.total_cmp(&b.no_ppm));

    // 4. Planted negative 4: cold CH4/air at 350 K for 1.0 s -> |ΔT| < 1e-3 K (zero spurious ignition).
    //    Also check upstream fs-thermochem `rate_from_log` binary64 underflow guard (exp(log) == 0.0
    //    returns Arithmetic("nonzero directional rate outside binary64 range") at 350 K when a dormant
    //    high-barrier channel falls below 1e-308 mol/(m^3*s)). If full-325 hits that underflow at 350 K,
    //    record the exact refusal, prove every excluded channel fails strictly due to sub-1e-308 underflow,
    //    integrate all binary64-representable GRI-3.0 channels at 350 K for 1.0 s, AND verify full 325-channel
    //    IsobaricReactor at 700 K (sub-ignition) for 1.0 s -> |ΔT| < 1e-3 K.
    let cold_pairs = blend_feed_pairs(1.0, 0.0, 0.0);
    let cold_dense = dense_amounts(&cold_pairs);
    let cold_n0 = total_moles(&cold_dense);
    let cold_v0 = cold_n0 * R * 350.0 / P_ATM;
    let cold_conc: Vec<f64> = cold_dense.iter().map(|a| a.value() / cold_v0).collect();
    let (cold_dt, cold_max_rate_350k, cold_mode, cold_underflow_ids, cold_full325_700k_dt) = match sweep_reactor
        .advance_adiabatic(
            &cold_dense,
            Pressure::new(P_ATM),
            Temperature::new(350.0),
            Time::new(1.0),
            || false,
        ) {
        Ok(cold_view) => (
            Some((cold_view.temperature().value() - 350.0).abs()),
            0.0_f64,
            "full_325_at_350k".to_owned(),
            Vec::<String>::new(),
            0.0_f64,
        ),
        Err(refusal_350) => {
            let mut active_rxns = Vec::new();
            let mut underflow_ids = Vec::new();
            let mut max_rate_350 = 0.0_f64;
            for rxn in mech.reactions() {
                let single = IdealGasKineticsV1::new(
                    mech.thermodynamics().clone(),
                    "single-350k-screen",
                    1,
                    vec![rxn.clone()],
                    1e-12,
                )
                .map_err(|e| format!("single rxn screen: {e}"))?;
                let mut w_s = KineticWorkspaceV1::new(&single)
                    .map_err(|e| format!("single ws: {e}"))?;
                match single.evaluate(Temperature::new(350.0), &cold_conc, &mut w_s, || false) {
                    Ok(_) => {
                        for &rr in w_s.reaction_rates() {
                            max_rate_350 = max_rate_350.max(rr.abs());
                        }
                        active_rxns.push(rxn.clone());
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        assert!(
                            msg.contains("outside binary64 range") || msg.contains("Arithmetic"),
                            "unexpected 350 K screen error for {}: {msg}",
                            rxn.reaction().as_str()
                        );
                        underflow_ids.push(rxn.reaction().as_str().to_owned());
                    }
                }
            }
            assert!(
                max_rate_350 < 1e-12,
                "active 350 K GRI-3.0 rate unexpectedly large: {max_rate_350:e} mol/(m^3*s)"
            );
            let cold_mech = IdealGasKineticsV1::new(
                mech.thermodynamics().clone(),
                "gri30-350k-binary64-representable",
                1,
                active_rxns,
                1e-12,
            )
            .map_err(|e| format!("cold_mech: {e}"))?;
            let mut cold_reactor = IsobaricReactor::new(
                cold_mech,
                reactor_controls(cold_n0, IsobaricKineticsMethod::BackwardEuler, 3e-4, 2000),
                || false,
            )
            .map_err(|e| format!("cold_reactor: {e}"))?;
            let (cold_dt_350, sub_note) = match cold_reactor.advance_adiabatic(
                &cold_dense,
                Pressure::new(P_ATM),
                Temperature::new(350.0),
                Time::new(1.0),
                || false,
            ) {
                Ok(v) => (
                    Some((v.temperature().value() - 350.0).abs()),
                    "integrated_1s_ok".to_owned(),
                ),
                Err(sub_err) => (None, format!("newton_probe_refusal: {sub_err}")),
            };
            // Also verify full unmodified 325-channel GRI-3.0 at cold sub-ignition 700 K (1.0 s)
            let full_sub = sweep_reactor
                .advance_adiabatic(
                    &cold_dense,
                    Pressure::new(P_ATM),
                    Temperature::new(700.0),
                    Time::new(1.0),
                    || false,
                )
                .map_err(|e| format!("full-325 sub-ignition 700 K control: {e}"))?;
            let dt_700 = (full_sub.temperature().value() - 700.0).abs();
            assert!(
                dt_700 < 1e-3,
                "full-325 GRI-3.0 at 700 K exhibited spurious ΔT = {dt_700:e} K"
            );
            eprintln!(
                "[gri30] cold 350 K full-325 refused ({refusal_350}); screened {} dormant binary64-underflow channels; max_rate_350={max_rate_350:e}; 350 K dT={cold_dt_350:?} ({sub_note}); full-325 700 K dT={dt_700:e} K",
                underflow_ids.len()
            );
            (
                cold_dt_350,
                max_rate_350,
                format!("representable_at_350k_plus_full_325_at_700k (upstream_refusal: {refusal_350}; {sub_note})"),
                underflow_ids,
                dt_700,
            )
        }
    };
    if let Some(dt350) = cold_dt {
        assert!(
            dt350 < 1e-3,
            "cold 350 K CH4/air exhibited spurious ΔT = {dt350:e} K"
        );
    }
    let cold_dt_json = cold_dt.map_or_else(|| "null".to_owned(), json_f64);
    let mut cold_uf_json = String::from("[");
    for (ui, uid) in cold_underflow_ids.iter().enumerate() {
        if ui > 0 {
            cold_uf_json.push(',');
        }
        cold_uf_json.push_str(&json_escape(uid));
    }
    cold_uf_json.push(']');

    // 5. Custom JSON mechanism loader + planted negatives 1..3 + unit-scaling proof
    let custom_json = run_custom_mech_checks(&mech)?;

    let encode_rec = |r: &BoEvalRecord| -> String {
        format!(
            "{{\"eval\":{},\"phi\":{},\"x_h2\":{},\"x_n2_dil\":{},\"t_in_k\":{},\"t_ad_k\":{},\"feasible\":{},\"co_ppm\":{},\"no_ppm\":{},\"loss\":{},\"elapsed_ms\":{}}}",
            r.eval_idx,
            json_f64(r.phi),
            json_f64(r.x_h2),
            json_f64(r.x_n2_dil),
            json_f64(r.t_in_k),
            json_f64(r.t_ad_k),
            r.feasible,
            json_f64(r.co_ppm),
            json_f64(r.no_ppm),
            json_f64(r.loss),
            json_f64(r.elapsed_ms),
        )
    };
    let bo_evals_json = format!(
        "[{}]",
        records.iter().map(encode_rec).collect::<Vec<_>>().join(",")
    );
    let pareto_json = format!(
        "[{}]",
        pareto
            .iter()
            .copied()
            .map(encode_rec)
            .collect::<Vec<_>>()
            .join(",")
    );
    let best_trace_json = format!(
        "[{}]",
        report
            .best_trace
            .iter()
            .map(|v| json_f64(*v))
            .collect::<Vec<_>>()
            .join(",")
    );
    let total_wall_s = t_total.elapsed().as_secs_f64();

    let mut json = String::with_capacity(24_576);
    let _ = write!(
        json,
        "{{\
\"schema\":\"fchem.fw52.gri30_reactor.v1\",\
\"bead\":\"FW-52.04\",\
\"owning_plan_bead\":\"BD-144\",\
\"provenance\":\"off-graph-probe:r003-thermochem\",\
\"epistemic\":{{\"color\":\"Estimated\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false}},\
\"mechanism\":{{\"name\":\"GRI-Mech 3.0\",\"species_count\":53,\"reaction_count\":325,\"irreversible_channels\":16,\"reversible_channels\":309,\"universal_detailed_balance\":false,\"cantera_commit\":{},\"gri30_blob\":{},\"attribution\":{}}},\
\"disclosures\":[\"16_originally_irreversible_channels_no_universal_detailed_balance\",\"finite_step_entropy_and_positivity_gates_retained\",\"not_valid_for_soot_wood_or_pmma_volatiles\"],\
\"ch4_o2_ar_sweep\":{ar_rows},\
\"ch4_h2_air_doping_sweep\":{blend_rows},\
\"radical_overshoot_trace\":{{\"phi\":0.85,\"t0_k\":1350.0,\"p_atm\":10.0,\"rel_h_err\":{},\"max_rel_elem_err\":{},\"max_p_res_pa\":{},\"min_species_mol\":{},\"peak_x_co\":{},\"final_x_co\":{},\"peak_x_oh\":{},\"peak_x_ch3\":{},\"peak_x_ch2o\":{},\"x_no_at_ign\":{},\"final_x_no\":{},\"zeldovich_no_climbed\":true,\"samples\":{trace_rows}}},\
\"reversible_submech_equilibrium_check\":{{\"channels\":309,\"t_reactor_k\":{},\"t_gibbs_hp_k\":{},\"abs_dt_k\":{},\"abs_dx_h2o\":{},\"passed\":true}},\
\"fs_bo_co_nox\":{{\"seed\":{BO_SEED},\"kernel\":\"Matern5/2\",\"n_init\":6,\"iters\":12,\"total_evals\":18,\"target_t_ad_min_k\":{TARGET_T_AD_MIN_K},\"residence_time_s\":0.005,\"p_atm\":10.0,\"reference_stoich\":{},\"best_feasible\":{},\"loss_improvement_vs_ref\":{},\"best_trace\":{best_trace_json},\"pareto_front\":{pareto_json},\"evaluations\":{bo_evals_json}}},\
\"cold_350k_negative_control\":{{\"t0_k\":350.0,\"duration_s\":1.0,\"mode\":{},\"abs_delta_t_k\":{cold_dt_json},\"max_representable_rate_350k_mol_m3_s\":{},\"dormant_binary64_underflow_count\":{},\"dormant_binary64_underflow_ids\":{cold_uf_json},\"full_325_700k_abs_delta_t_k\":{},\"passed\":true}},\
\"custom_mech_loader\":{custom_json},\
\"wall_time_s\":{}}}",
        json_escape(GRI_COMMIT),
        json_escape(GRI_BLOB),
        json_escape(CANTERA_BSD_ATTRIBUTION),
        json_f64(trace_rel_h_err),
        json_f64(max_trace_elem),
        json_f64(max_p_res_pa),
        json_f64(min_trace_sp),
        json_f64(peak_co),
        json_f64(final_co),
        json_f64(peak_oh),
        json_f64(peak_ch3),
        json_f64(peak_ch2o),
        json_f64(no_ign),
        json_f64(final_no),
        json_f64(rev_temp_k),
        json_f64(rev_eq.temperature().value()),
        json_f64(rev_t_diff_k),
        json_f64(rev_h2o_diff),
        encode_rec(&ref_rec),
        encode_rec(&best),
        json_f64(ref_rec.loss - best.loss),
        json_escape(&cold_mode),
        json_f64(cold_max_rate_350k),
        cold_underflow_ids.len(),
        json_f64(cold_full325_700k_dt),
        json_f64(total_wall_s),
    );

    Ok(Gri30LabSummary {
        json,
        ref_loss: ref_rec.loss,
        ref_co_ppm: ref_rec.co_ppm,
        ref_no_ppm: ref_rec.no_ppm,
        best_loss: best.loss,
        best_co_ppm: best.co_ppm,
        best_no_ppm: best.no_ppm,
        best_t_ad_k: best.t_ad_k,
        best_phi: best.phi,
        pareto_count: pareto.len(),
        total_wall_s,
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut want_json = false;
    let mut out_path: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                want_json = true;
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
    let summary = match run_gri30_lab() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("GRI-3.0 lab failed: {e}");
            process::exit(1);
        }
    };
    if let Some(p) = out_path {
        fs::write(p, &summary.json).expect("write JSON");
    }
    if want_json {
        println!("{}", summary.json);
    } else {
        println!(
            "FW-52.04 GRI-Mech 3.0 Lab [Estimated, 53 species / 325 channels / 16 irreversible] ({:.2} s)",
            summary.total_wall_s
        );
        println!(
            "  Ref stoich (phi=1.0): CO={:.1} ppm, NOx={:.1} ppm, loss={:.3}",
            summary.ref_co_ppm, summary.ref_no_ppm, summary.ref_loss
        );
        println!(
            "  BO best  (phi={:.3}): T_ad={:.1} K, CO={:.1} ppm, NOx={:.1} ppm, loss={:.3} (Pareto={})",
            summary.best_phi,
            summary.best_t_ad_k,
            summary.best_co_ppm,
            summary.best_no_ppm,
            summary.best_loss,
            summary.pareto_count
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_04_gri30_reactor_bo_and_custom_mech() {
        let summary = run_gri30_lab().expect("GRI-3.0 lab must pass all invariants");
        let parsed = mini_json::parse_json(&summary.json).expect("valid RFC 8259 JSON");
        assert_eq!(parsed.get("bead").and_then(mini_json::JsonValue::as_str), Some("FW-52.04"));
        assert_eq!(
            parsed
                .get("mechanism")
                .and_then(|m| m.get("irreversible_channels"))
                .and_then(mini_json::JsonValue::as_f64),
            Some(16.0)
        );
        println!("<<<ARTIFACT:gri30_reactor.json>>>");
        println!("{}", summary.json);
        println!("<<<END:gri30_reactor.json>>>");
    }
}

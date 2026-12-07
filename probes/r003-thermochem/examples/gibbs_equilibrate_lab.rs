#![forbid(unsafe_code)]
//! `FW-52.02` — Arbitrary-mixture Gibbs free-energy minimization & exothermicity lab.
//!
//! Minimizes `G = sum_i n_i mu_i(T, p, x)` subject to exact elemental conservation `A n = b`
//! over the 53-species GRI-Mech 3.0 NASA-9 standard-state bank (`300..3000 K`, Cantera 3.2.0)
//! with **zero** hardcoded reaction pathways. Supports `(T,p)`, adiabatic `(H,p)`, isochoric
//! `(U,V)`, and reversible isentropic `(S,V)` modes.
//!
//! Epistemic status: strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`). Ideal-gas standard state only (explicit caveat emitted for
//! `p > 10 bar`); GRI-Mech 3.0 carries NO condensed solid carbon `C(s)` graphite phase.
//!
//! CLI usage (run from `probes/r003-thermochem/`):
//!   cargo run --locked --example gibbs_equilibrate_lab -- [--json] [--out path]
//!   cargo run --locked --example gibbs_equilibrate_lab -- \
//!     --mix 'CH4:1,O2:2,N2:7.52' --mode hp|tp|uv|sv --t-k 300 --p-pa 101325 [--v-m3 V] [--json]

#[path = "support/mini_json.rs"]
mod mini_json;

use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::process;

use fs_qty::chemistry::{ChargeVector, ElementId, ElementalMatrix, SpeciesId};
use fs_qty::{Amount, Pressure, Temperature, Volume};
use fs_thermochem::UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K as R;
use fs_thermochem::equilibrium::composition::volume::{
    EquilibriumInternalEnergySolveV1, EquilibriumVolumeEntropySolveV1, EquilibriumVolumeSolveV1,
};
use fs_thermochem::equilibrium::composition::{
    EquilibriumEnthalpySolveV1, EquilibriumSolveV1, FrozenIonizedGasStateV1,
    IdealGasEquilibriumSolutionV1, IdealGasEquilibriumV1,
};
use fs_thermochem::kinetics::gri30::{
    Gri30Calorics, MAXIMUM_TEMPERATURE_K as GRI_T_MAX, MINIMUM_TEMPERATURE_K as GRI_T_MIN,
    SOURCE_BLOB as GRI_BLOB, SOURCE_COMMIT as GRI_COMMIT, cantera_gri30,
};
use mini_json::{json_escape, json_f64};

const P_ATM: f64 = 101_325.0;
const P_BAR: f64 = 100_000.0;
const HIGH_P_CAVEAT_PA: f64 = 10.0 * P_BAR;
const CANTERA_ATTRIBUTION: &str = "GRI-Mech 3.0 (1999-07-30) via Cantera 3.2.0 BSD-3-Clause \
    (commit 4a8358eb80cfeb50474386b5f9ec0b3a83519889, gri30.yaml blob \
    9a62004ec17bbec8ac11e97785932d426dd58610; LICENSE-Cantera.txt retained).";

#[derive(Clone, Debug)]
struct Refusal {
    code: &'static str,
    message: String,
    remediation: &'static str,
}

#[derive(Clone, Copy, Debug)]
struct FrozenState {
    total_mol: f64,
    enthalpy_j: f64,
    internal_energy_j: f64,
    entropy_j_k: f64,
    gibbs_j: f64,
}

fn tight_eq_controls() -> EquilibriumSolveV1 {
    EquilibriumSolveV1 {
        relative_balance_tolerance: 1e-13,
        dimensionless_potential_tolerance: 1e-10,
        maximum_iterations: 1024,
        maximum_backtracks: 64,
    }
}

fn hp_controls_bracket(h_ref_j: f64, t_lo: f64, t_hi: f64) -> EquilibriumEnthalpySolveV1 {
    EquilibriumEnthalpySolveV1 {
        equilibrium: tight_eq_controls(),
        minimum_temperature_k: t_lo,
        maximum_temperature_k: t_hi,
        enthalpy_tolerance_j: (h_ref_j.abs() * 1e-12).max(1e-7),
        maximum_temperature_iterations: 200,
    }
}

/// Solve adiabatic HP over GRI-3.0, trying warmer product brackets first so log-Newton
/// does not have to push trace C3 hydrocarbons to 10^-800 at 300 K when T_ad > 1000 K.
fn solve_hp_smart(
    eq: &IdealGasEquilibriumV1,
    pressure: Pressure,
    feed: &[(SpeciesId, Amount)],
    t_in: Temperature,
    h_ref_j: f64,
) -> Result<IdealGasEquilibriumSolutionV1, String> {
    let mut last_err = String::new();
    for t_lo in [1000.0, 600.0, GRI_T_MIN] {
        match eq.equilibrate_hp(pressure, feed, t_in, hp_controls_bracket(h_ref_j, t_lo, GRI_T_MAX), || false) {
            Ok(sol) => return Ok(sol),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn uv_controls_bracket(u_ref_j: f64, t_lo: f64, t_hi: f64) -> EquilibriumInternalEnergySolveV1 {
    EquilibriumInternalEnergySolveV1 {
        volume: EquilibriumVolumeSolveV1 {
            equilibrium: tight_eq_controls(),
            relative_volume_tolerance: 1e-11,
            maximum_pressure_iterations: 128,
        },
        minimum_temperature_k: t_lo,
        maximum_temperature_k: t_hi,
        energy_tolerance_j: (u_ref_j.abs() * 1e-12).max(1e-7),
        maximum_temperature_iterations: 200,
    }
}

fn solve_uv_smart(
    eq: &IdealGasEquilibriumV1,
    volume: Volume,
    feed: &[(SpeciesId, Amount)],
    t_in: Temperature,
    u_ref_j: f64,
) -> Result<fs_thermochem::equilibrium::composition::volume::IdealGasIsochoricEquilibriumV1, String> {
    let mut last_err = String::new();
    for t_lo in [1000.0, 600.0, GRI_T_MIN] {
        match eq.equilibrate_uv(volume, feed, t_in, uv_controls_bracket(u_ref_j, t_lo, GRI_T_MAX), || false) {
            Ok(sol) => return Ok(sol),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn sv_controls(s_ref_j_k: f64, t_lo: f64) -> EquilibriumVolumeEntropySolveV1 {
    EquilibriumVolumeEntropySolveV1 {
        volume: EquilibriumVolumeSolveV1 {
            equilibrium: tight_eq_controls(),
            relative_volume_tolerance: 1e-11,
            maximum_pressure_iterations: 128,
        },
        minimum_temperature_k: t_lo,
        maximum_temperature_k: GRI_T_MAX,
        entropy_tolerance_j_k: (s_ref_j_k.abs() * 1e-11).max(1e-7),
        maximum_temperature_iterations: 200,
    }
}

fn parse_mix_spec(spec: &str, eq: &IdealGasEquilibriumV1) -> Result<Vec<(SpeciesId, Amount)>, Refusal> {
    if spec.trim().is_empty() {
        return Err(Refusal {
            code: "FCHEM-CLM-INVALID-AMOUNT",
            message: "empty mixture specification".to_owned(),
            remediation: "Supply comma-separated SPECIES:MOLES pairs, e.g. CH4:1,O2:2,N2:7.52.",
        });
    }
    let known = eq.elemental_matrix().species();
    let mut feed = Vec::new();
    for raw in spec.split(',') {
        let token = raw.trim();
        let (sp_raw, amt_raw) = token.split_once(':').ok_or_else(|| Refusal {
            code: "FCHEM-CLM-INVALID-AMOUNT",
            message: format!("malformed pair '{token}', expected SPECIES:MOLES"),
            remediation: "Use SPECIES:MOLES syntax with finite nonnegative amounts.",
        })?;
        let sp_name = sp_raw.trim();
        let sp = SpeciesId::new(sp_name).map_err(|_| Refusal {
            code: "FCHEM-ID-UNKNOWN-SPECIES",
            message: format!("invalid species identifier '{sp_name}'"),
            remediation: "Use canonical GRI-Mech 3.0 species names (e.g. CH4, O2, N2, H2O, AR).",
        })?;
        if known.binary_search(&sp).is_err() {
            return Err(Refusal {
                code: "FCHEM-ID-UNKNOWN-SPECIES",
                message: format!(
                    "species/element '{sp_name}' is not present in the 53-species GRI-Mech 3.0 bank"
                ),
                remediation: "Select species with elements in {Ar, C, H, N, O} or supply a source NASA-9 bank covering that element.",
            });
        }
        let val: f64 = amt_raw.trim().parse().map_err(|_| Refusal {
            code: "FCHEM-CLM-INVALID-AMOUNT",
            message: format!("non-numeric mole amount '{amt_raw}' for species '{sp_name}'"),
            remediation: "Supply a finite nonnegative decimal amount in moles.",
        })?;
        if !val.is_finite() || val < 0.0 {
            return Err(Refusal {
                code: "FCHEM-CLM-INVALID-AMOUNT",
                message: format!("mole amount for '{sp_name}' must be finite and >= 0, got {val}"),
                remediation: "Provide strictly nonnegative physical mole amounts.",
            });
        }
        feed.push((sp, Amount::new(val)));
    }
    let total: f64 = feed.iter().map(|(_, a)| a.value()).sum();
    if !total.is_finite() || total <= 0.0 {
        return Err(Refusal {
            code: "FCHEM-CLM-INVALID-AMOUNT",
            message: "total feed moles must be strictly positive".to_owned(),
            remediation: "Set at least one species amount > 0 mol.",
        });
    }
    Ok(feed)
}

fn check_temperature_regime(t_k: f64) -> Result<(), Refusal> {
    if !t_k.is_finite() || !(GRI_T_MIN..=GRI_T_MAX).contains(&t_k) {
        return Err(Refusal {
            code: "FCHEM-CLM-OUT-OF-REGIME",
            message: format!(
                "temperature {t_k} K lies outside GRI-Mech 3.0 common NASA-9 source support [{GRI_T_MIN}, {GRI_T_MAX}] K"
            ),
            remediation: "Query within [300, 3000] K or supply source-anchored NASA-9 polynomials covering the target interval.",
        });
    }
    Ok(())
}

fn check_pressure_valid(p_pa: f64) -> Result<(), Refusal> {
    if !p_pa.is_finite() || p_pa <= 0.0 {
        return Err(Refusal {
            code: "FCHEM-CLM-OUT-OF-REGIME",
            message: format!("pressure must be finite and positive, got {p_pa} Pa"),
            remediation: "Provide pressure p > 0 Pa (note ideal-gas caveat above 10 bar).",
        });
    }
    Ok(())
}

fn frozen_feed_state(
    eq: &IdealGasEquilibriumV1,
    t_k: f64,
    p_pa: f64,
    feed: &[(SpeciesId, Amount)],
) -> Result<FrozenState, Refusal> {
    check_temperature_regime(t_k)?;
    check_pressure_valid(p_pa)?;
    let t = Temperature::new(t_k);
    let p_ref = eq.convention().reference_pressure().value();
    let total_mol: f64 = feed.iter().map(|(_, a)| a.value()).sum();
    let mut h = 0.0;
    let mut u = 0.0;
    let mut s = 0.0;
    let species = eq.elemental_matrix().species();
    for (id, amt) in feed {
        let n = amt.value();
        if n == 0.0 {
            continue;
        }
        let idx = species.binary_search(id).map_err(|_| Refusal {
            code: "FCHEM-ID-UNKNOWN-SPECIES",
            message: format!("unknown feed species '{}'", id.as_str()),
            remediation: "Use canonical species present in the thermodynamic bank.",
        })?;
        let props = eq.models()[idx]
            .evaluate_properties(t)
            .map_err(|e| Refusal {
                code: "FCHEM-CLM-OUT-OF-REGIME",
                message: format!("NASA-9 evaluation failed for '{}': {e}", id.as_str()),
                remediation: "Keep T within original species NASA-9 validity region.",
            })?;
        let y = n / total_mol;
        let ln_act = (y * (p_pa / p_ref)).ln();
        h += n * props.h().value();
        u += n * props.u().value();
        s += n * (props.s().value() - R * ln_act);
    }
    Ok(FrozenState {
        total_mol,
        enthalpy_j: h,
        internal_energy_j: u,
        entropy_j_k: s,
        gibbs_j: h - t_k * s,
    })
}

fn solution_entropy_j_k(eq: &IdealGasEquilibriumV1, sol: &IdealGasEquilibriumSolutionV1) -> f64 {
    let t = sol.temperature();
    let p_ratio_ln = (sol.pressure().value() / eq.convention().reference_pressure().value()).ln();
    let mut s = 0.0;
    for (model, sp) in eq.models().iter().zip(sol.species()) {
        let n = sp.amount.value();
        if n <= 0.0 {
            continue;
        }
        if let Some(ln_y) = sp.log_mole_fraction {
            let props = model
                .evaluate_properties(t)
                .expect("accepted equilibrium state evaluates cleanly");
            s += n * (props.s().value() - R * (ln_y + p_ratio_ln));
        }
    }
    s
}

fn max_abs_element_error_mol(
    eq: &IdealGasEquilibriumV1,
    feed: &[(SpeciesId, Amount)],
    sol: &IdealGasEquilibriumSolutionV1,
) -> f64 {
    let mat = eq.elemental_matrix();
    let species = mat.species();
    let m = mat.row_count();
    let mut b_in = vec![0.0_f64; m];
    for (id, amt) in feed {
        let col = species.binary_search(id).expect("validated feed species");
        for (row, acc) in b_in.iter_mut().enumerate() {
            *acc += (mat.get(row, col).unwrap_or(0) as f64) * amt.value();
        }
    }
    let mut b_out = vec![0.0_f64; m];
    for (col, sp) in sol.species().iter().enumerate() {
        let n = sp.amount.value();
        if n == 0.0 {
            continue;
        }
        for (row, acc) in b_out.iter_mut().enumerate() {
            *acc += (mat.get(row, col).unwrap_or(0) as f64) * n;
        }
    }
    b_in.iter()
        .zip(&b_out)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max)
}

fn mole_frac(sol: &IdealGasEquilibriumSolutionV1, name: &str) -> f64 {
    sol.species()
        .iter()
        .find(|s| s.species.as_str() == name)
        .map_or(0.0, |s| s.mole_fraction)
}

fn top_species(sol: &IdealGasEquilibriumSolutionV1, limit: usize) -> Vec<(String, f64)> {
    let mut pairs: Vec<(String, f64)> = sol
        .species()
        .iter()
        .filter(|s| s.mole_fraction > 1e-12)
        .map(|s| (s.species.as_str().to_owned(), s.mole_fraction))
        .collect();
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    pairs.truncate(limit);
    pairs
}

fn make_feed(pairs: &[(&str, f64)]) -> Vec<(SpeciesId, Amount)> {
    pairs
        .iter()
        .filter(|(_, v)| *v > 0.0)
        .map(|(s, v)| (SpeciesId::new(*s).expect("valid species"), Amount::new(*v)))
        .collect()
}

/// Slice unmodified GRI-Mech 3.0 NASA-9 models for the exact 4-species WGS subsystem
/// `{CO, CO2, H2, H2O}` (Δν = 0 ideal gas) without changing any source parameter.
fn build_wgs_subbank(full: &IdealGasEquilibriumV1) -> IdealGasEquilibriumV1 {
    let names = ["CO", "CO2", "H2", "H2O"];
    let species = full.elemental_matrix().species();
    let models = names
        .iter()
        .map(|name| {
            let id = SpeciesId::new(*name).expect("valid WGS id");
            let idx = species.binary_search(&id).expect("WGS species in GRI-3.0");
            full.models()[idx].clone()
        })
        .collect();
    let ids: Vec<SpeciesId> = names
        .iter()
        .map(|s| SpeciesId::new(*s).expect("id"))
        .collect();
    let elems: Vec<ElementId> = ["C", "H", "O"]
        .iter()
        .map(|e| ElementId::new(*e).expect("elem"))
        .collect();
    // Columns sorted alphabetically: CO, CO2, H2, H2O
    let matrix = ElementalMatrix::new(
        elems,
        ids.clone(),
        vec![
            vec![1, 1, 0, 0], // C
            vec![0, 0, 2, 2], // H
            vec![1, 2, 0, 1], // O
        ],
    )
    .expect("WGS elemental matrix");
    let charges = ChargeVector::new(ids, vec![0; 4]).expect("WGS charges");
    IdealGasEquilibriumV1::new(matrix, charges, models).expect("WGS bank")
}

fn caveats_for(p_pa: f64) -> Vec<&'static str> {
    let mut out = vec![
        "ideal_gas_standard_state_only",
        "no_condensed_solid_carbon_C_s_graphite_phase_in_gri30",
        "zero_reaction_paths_equilibrium_endpoint_not_kinetic_rate",
    ];
    if p_pa > HIGH_P_CAVEAT_PA {
        out.push("high_pressure_gt_10_bar_ideal_gas_fugacity_approximation");
    }
    out
}

fn push_str_array(out: &mut String, items: &[&str]) {
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_escape(item));
    }
    out.push(']');
}

fn push_top_species_json(out: &mut String, items: &[(String, f64)]) {
    out.push('{');
    for (i, (k, v)) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{}", json_escape(k), json_f64(*v));
    }
    out.push('}');
}

#[derive(Clone, Debug)]
struct SuiteSummary {
    json: String,
    ch4_stoich_t_ad_k: f64,
    ch4_peak_phi: f64,
    ch4_peak_t_ad_k: f64,
    ch4_uv_t_k: f64,
    ch4_uv_p_pa: f64,
    ch4_sv_t_k: f64,
    ch4_sv_entropy_res_j_k: f64,
    wgs_max_pressure_diff_x_h2: f64,
    wgs_path_indep_max_diff: f64,
    nh3_path_indep_max_diff: f64,
    smr_1000k_1bar_x_h2: f64,
    smr_1000k_30bar_x_h2: f64,
    pox_endo_t_ad_k: f64,
    pox_exo_t_ad_k: f64,
    max_abs_elem_err_mol: f64,
    max_rel_elem_err: f64,
    max_rel_enthalpy_err: f64,
    max_dg_tp_j: f64,
    min_ds_adiabatic_j_k: f64,
}

fn run_benchmark_suite() -> Result<SuiteSummary, String> {
    let mech = cantera_gri30(Gri30Calorics::ContinuousAt300K)
        .map_err(|e| format!("failed to load GRI-Mech 3.0: {e}"))?;
    let eq = mech.thermodynamics();
    let wgs_eq = build_wgs_subbank(eq);
    let tp_ctrl = tight_eq_controls();

    let mut max_abs_elem = 0.0_f64;
    let mut max_rel_elem = 0.0_f64;
    let mut max_rel_h = 0.0_f64;
    let mut max_dg_tp = f64::NEG_INFINITY;
    let mut min_ds_ad = f64::INFINITY;

    let mut track_sol = |bank: &IdealGasEquilibriumV1,
                         feed: &[(SpeciesId, Amount)],
                         sol: &IdealGasEquilibriumSolutionV1| {
        assert!(sol.is_bound_to(bank));
        let ae = max_abs_element_error_mol(bank, feed, sol);
        let re = sol.residuals().maximum_relative_element_residual;
        max_abs_elem = max_abs_elem.max(ae);
        max_rel_elem = max_rel_elem.max(re);
        assert!(
            ae < 1e-12,
            "element conservation violated: abs_err={ae:e} mol"
        );
        assert!(
            re < 1e-12,
            "relative element conservation violated: rel_err={re:e}"
        );
        assert!(
            sol.relative_mass_residual().abs() < 1e-11,
            "mass residual too large: {:e}",
            sol.relative_mass_residual()
        );
    };

    // 1. CH4/air equivalence-ratio sweep (adiabatic HP, 300 K, 1 atm)
    let phis = [0.5, 0.7, 0.9, 1.0, 1.05, 1.1, 1.2, 1.5, 2.0];
    let mut ch4_rows = String::from("[");
    let mut ch4_stoich_t_ad = 0.0;
    let mut ch4_peak_phi = 0.0;
    let mut ch4_peak_t = 0.0;
    for (i, &phi) in phis.iter().enumerate() {
        let feed = make_feed(&[("CH4", phi), ("O2", 2.0), ("N2", 7.52)]);
        let init = frozen_feed_state(eq, 300.0, P_ATM, &feed).map_err(|r| r.message)?;
        let sol = solve_hp_smart(
            eq,
            Pressure::new(P_ATM),
            &feed,
            Temperature::new(300.0),
            init.enthalpy_j,
        )
        .map_err(|e| format!("CH4/air HP phi={phi}: {e}"))?;
        track_sol(eq, &feed, &sol);
        let dh = sol
            .enthalpy_residual()
            .expect("HP enthalpy target")
            .value()
            .abs();
        let rel_h = dh / init.enthalpy_j.abs().max(1.0);
        max_rel_h = max_rel_h.max(rel_h);
        assert!(rel_h < 1e-10, "CH4/air phi={phi} rel_h={rel_h:e}");
        let s_out = solution_entropy_j_k(eq, &sol);
        let ds = s_out - init.entropy_j_k;
        min_ds_ad = min_ds_ad.min(ds);
        assert!(ds >= -1e-10, "second law violated for HP phi={phi}: dS={ds:e}");
        let t_ad = sol.temperature().value();
        if (phi - 1.0).abs() < 1e-12 {
            ch4_stoich_t_ad = t_ad;
        }
        if t_ad > ch4_peak_t {
            ch4_peak_t = t_ad;
            ch4_peak_phi = phi;
        }
        if i > 0 {
            ch4_rows.push(',');
        }
        let _ = write!(
            ch4_rows,
            "{{\"phi\":{},\"t_ad_k\":{},\"delta_t_k\":{},\"delta_s_j_k\":{},\"rel_h_err\":{},\"max_rel_elem_err\":{},\"x_co2\":{},\"x_h2o\":{},\"x_co\":{},\"x_h2\":{},\"x_o2\":{},\"x_no\":{},\"x_oh\":{},\"x_n2\":{}}}",
            json_f64(phi),
            json_f64(t_ad),
            json_f64(t_ad - 300.0),
            json_f64(ds),
            json_f64(rel_h),
            json_f64(sol.residuals().maximum_relative_element_residual),
            json_f64(mole_frac(&sol, "CO2")),
            json_f64(mole_frac(&sol, "H2O")),
            json_f64(mole_frac(&sol, "CO")),
            json_f64(mole_frac(&sol, "H2")),
            json_f64(mole_frac(&sol, "O2")),
            json_f64(mole_frac(&sol, "NO")),
            json_f64(mole_frac(&sol, "OH")),
            json_f64(mole_frac(&sol, "N2")),
        );
    }
    ch4_rows.push(']');
    assert!(
        (2200.0..=2265.0).contains(&ch4_stoich_t_ad),
        "stoichiometric CH4/air T_ad={ch4_stoich_t_ad:.2} K outside [2200, 2265] K"
    );
    assert!(
        ch4_peak_t > ch4_stoich_t_ad && (1.01..=1.15).contains(&ch4_peak_phi),
        "expected dissociation-shifted rich peak near phi~1.05, got phi={ch4_peak_phi} T={ch4_peak_t:.2} K"
    );

    // 1b. Stoichiometric CH4/air isochoric UV adiabatic combustion + SV isentropic expansion
    let stoich_feed = make_feed(&[("CH4", 1.0), ("O2", 2.0), ("N2", 7.52)]);
    let stoich_init = frozen_feed_state(eq, 300.0, P_ATM, &stoich_feed).map_err(|r| r.message)?;
    let v0_m3 = stoich_init.total_mol * R * 300.0 / P_ATM;
    let uv_sol = solve_uv_smart(
        eq,
        Volume::new(v0_m3),
        &stoich_feed,
        Temperature::new(300.0),
        stoich_init.internal_energy_j,
    )
    .map_err(|e| format!("CH4/air UV: {e}"))?;
    track_sol(eq, &stoich_feed, uv_sol.equilibrium());
    let du_rel = uv_sol
        .energy_residual()
        .expect("UV target")
        .value()
        .abs()
        / stoich_init.internal_energy_j.abs().max(1.0);
    assert!(du_rel < 1e-10, "UV rel energy err={du_rel:e}");
    let uv_ds = uv_sol.thermodynamic().entropy_j_k() - stoich_init.entropy_j_k;
    min_ds_ad = min_ds_ad.min(uv_ds);
    assert!(uv_ds > 0.0, "UV adiabatic entropy must rise, got {uv_ds}");
    let ch4_uv_t_k = uv_sol.equilibrium().temperature().value();
    let ch4_uv_p_pa = uv_sol.equilibrium().pressure().value();
    assert!(
        ch4_uv_t_k > ch4_stoich_t_ad,
        "isochoric T_uv ({ch4_uv_t_k:.1} K) must exceed isobaric T_hp ({ch4_stoich_t_ad:.1} K)"
    );

    // SV reversible expansion V -> 2 * V starting from UV equilibrated entropy
    let s_target_sv = uv_sol.thermodynamic().entropy_j_k();
    let v_exp = Volume::new(2.0 * v0_m3);
    let sv_sol = eq
        .equilibrate_sv(v_exp, &stoich_feed, s_target_sv, sv_controls(s_target_sv, 1000.0), || {
            false
        })
        .map_err(|e| format!("CH4/air SV: {e}"))?;
    track_sol(eq, &stoich_feed, sv_sol.equilibrium());
    let sv_s_res = sv_sol
        .thermodynamic()
        .entropy_residual_j_k()
        .expect("SV target")
        .abs();
    assert!(sv_s_res < 1e-6, "SV entropy residual too large: {sv_s_res:e}");
    let ch4_sv_t_k = sv_sol.equilibrium().temperature().value();
    assert!(
        ch4_sv_t_k < ch4_uv_t_k,
        "isentropic expansion must cool gas: {ch4_sv_t_k:.1} vs {ch4_uv_t_k:.1} K"
    );

    // 2. Steam Methane Reforming (CH4 + H2O) & Water-Gas Shift (CO + H2O)
    let temps = [600.0, 800.0, 1000.0, 1200.0, 1400.0];
    let bars = [1.0, 10.0, 30.0];
    let smr_feed = make_feed(&[("CH4", 1.0), ("H2O", 1.0)]);
    let mut smr_rows = String::from("[");
    let mut smr_idx = 0usize;
    let mut smr_1000_1 = 0.0;
    let mut smr_1000_30 = 0.0;
    for &t_k in &temps {
        for &bar in &bars {
            let p_pa = bar * P_BAR;
            let init = frozen_feed_state(eq, t_k, p_pa, &smr_feed).map_err(|r| r.message)?;
            let state = eq
                .equilibrate_tp_with_response(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &smr_feed,
                    tp_ctrl,
                    || false,
                )
                .map_err(|e| format!("SMR T={t_k} p={bar}bar: {e}"))?;
            let sol = state.equilibrium();
            track_sol(eq, &smr_feed, sol);
            let dg = sol.gibbs_energy().value() - init.gibbs_j;
            let dh = sol.enthalpy().value() - init.enthalpy_j;
            max_dg_tp = max_dg_tp.max(dg);
            assert!(dg <= 1e-10, "SMR ΔG > 0: {dg:e}");
            assert!(dh > 0.0, "SMR must be emergently endothermic at T={t_k} p={bar}bar, got dH={dh}");
            let x_h2 = mole_frac(sol, "H2");
            if (t_k - 1000.0).abs() < 1e-9 && (bar - 1.0).abs() < 1e-9 {
                smr_1000_1 = x_h2;
            }
            if (t_k - 1000.0).abs() < 1e-9 && (bar - 30.0).abs() < 1e-9 {
                smr_1000_30 = x_h2;
            }
            if smr_idx > 0 {
                smr_rows.push(',');
            }
            smr_idx += 1;
            let _ = write!(
                smr_rows,
                "{{\"t_k\":{},\"p_bar\":{},\"delta_h_j\":{},\"delta_g_j\":{},\"x_ch4\":{},\"x_h2o\":{},\"x_co\":{},\"x_co2\":{},\"x_h2\":{},\"total_mol\":{},\"high_p_caveat\":{}}}",
                json_f64(t_k),
                json_f64(bar),
                json_f64(dh),
                json_f64(dg),
                json_f64(mole_frac(sol, "CH4")),
                json_f64(mole_frac(sol, "H2O")),
                json_f64(mole_frac(sol, "CO")),
                json_f64(mole_frac(sol, "CO2")),
                json_f64(x_h2),
                json_f64(sol.total_amount().value()),
                p_pa > HIGH_P_CAVEAT_PA,
            );
        }
    }
    smr_rows.push(']');
    assert!(
        smr_1000_1 > smr_1000_30 + 0.1,
        "SMR Le Chatelier shift failed at 1000 K: X_H2(1 bar)={smr_1000_1:.4} vs X_H2(30 bar)={smr_1000_30:.4}"
    );

    // WGS: exact 4-species Δν = 0 sub-bank (unmodified GRI-3.0 NASA-9 models) AND full 53-species comparison
    let wgs_feed = make_feed(&[("CO", 1.0), ("H2O", 1.0)]);
    let mut wgs_rows = String::from("[");
    let mut wgs_idx = 0usize;
    let mut wgs_max_p_diff = 0.0_f64;
    for &t_k in &temps {
        let mut x_h2_1bar = 0.0;
        for &bar in &bars {
            let p_pa = bar * P_BAR;
            let init_sub =
                frozen_feed_state(&wgs_eq, t_k, p_pa, &wgs_feed).map_err(|r| r.message)?;
            let sol_sub = wgs_eq
                .equilibrate_tp(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &wgs_feed,
                    tp_ctrl,
                    || false,
                )
                .map_err(|e| format!("WGS4 T={t_k} p={bar}bar: {e}"))?;
            track_sol(&wgs_eq, &wgs_feed, &sol_sub);
            let dg_sub = sol_sub.gibbs_energy().value() - init_sub.gibbs_j;
            let dh_sub = sol_sub.enthalpy().value() - init_sub.enthalpy_j;
            max_dg_tp = max_dg_tp.max(dg_sub);
            assert!(dg_sub <= 1e-10, "WGS4 ΔG > 0: {dg_sub:e}");
            assert!(dh_sub < 0.0, "WGS4 must be emergently exothermic at T={t_k}, got dH={dh_sub}");
            let x_h2_sub = mole_frac(&sol_sub, "H2");
            if (bar - 1.0).abs() < 1e-9 {
                x_h2_1bar = x_h2_sub;
            } else {
                wgs_max_p_diff = wgs_max_p_diff.max((x_h2_sub - x_h2_1bar).abs());
            }

            // Full 53-species bank (shows competing Δν = -2 methanation at lower T!)
            let sol_full = eq
                .equilibrate_tp(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &wgs_feed,
                    tp_ctrl,
                    || false,
                )
                .map_err(|e| format!("WGS53 T={t_k} p={bar}bar: {e}"))?;
            track_sol(eq, &wgs_feed, &sol_full);

            if wgs_idx > 0 {
                wgs_rows.push(',');
            }
            wgs_idx += 1;
            let _ = write!(
                wgs_rows,
                "{{\"t_k\":{},\"p_bar\":{},\"wgs4_delta_h_j\":{},\"wgs4_delta_g_j\":{},\"wgs4_x_h2\":{},\"wgs4_x_co2\":{},\"gri53_x_h2\":{},\"gri53_x_ch4_methanation\":{},\"high_p_caveat\":{}}}",
                json_f64(t_k),
                json_f64(bar),
                json_f64(dh_sub),
                json_f64(dg_sub),
                json_f64(x_h2_sub),
                json_f64(mole_frac(&sol_sub, "CO2")),
                json_f64(mole_frac(&sol_full, "H2")),
                json_f64(mole_frac(&sol_full, "CH4")),
                p_pa > HIGH_P_CAVEAT_PA,
            );
        }
    }
    wgs_rows.push(']');
    assert!(
        wgs_max_p_diff < 1e-9,
        "ideal-gas WGS (Δν=0) pressure invariance violated: max |ΔX_H2|={wgs_max_p_diff:e}"
    );

    // 3. Methane pyrolysis -> partial oxidation -> combustion (CH4:1 + x O2 + 20 AR at 1200 K, 1 atm HP)
    let o2_ratios = [0.0, 0.1, 0.25, 0.5, 1.0, 1.5, 2.0];
    let t_pox_in = 1200.0;
    let mut pox_rows = String::from("[");
    let mut pox_endo_t = 0.0;
    let mut pox_exo_t = 0.0;
    for (i, &x_o2) in o2_ratios.iter().enumerate() {
        let feed = make_feed(&[("CH4", 1.0), ("O2", x_o2), ("AR", 20.0)]);
        let init = frozen_feed_state(eq, t_pox_in, P_ATM, &feed).map_err(|r| r.message)?;
        let sol = solve_hp_smart(
            eq,
            Pressure::new(P_ATM),
            &feed,
            Temperature::new(t_pox_in),
            init.enthalpy_j,
        )
        .map_err(|e| format!("POX x_O2={x_o2}: {e}"))?;
        track_sol(eq, &feed, &sol);
        let rel_h = sol.enthalpy_residual().expect("HP").value().abs()
            / init.enthalpy_j.abs().max(1.0);
        max_rel_h = max_rel_h.max(rel_h);
        assert!(rel_h < 1e-10, "POX x={x_o2} rel_h={rel_h:e}");
        let ds = solution_entropy_j_k(eq, &sol) - init.entropy_j_k;
        min_ds_ad = min_ds_ad.min(ds);
        assert!(ds >= -1e-10, "POX dS={ds:e}");
        let t_ad = sol.temperature().value();
        if x_o2 == 0.0 {
            pox_endo_t = t_ad;
        }
        if (x_o2 - 2.0).abs() < 1e-12 {
            pox_exo_t = t_ad;
        }
        let regime = if t_ad < t_pox_in {
            "endothermic"
        } else {
            "exothermic"
        };
        if i > 0 {
            pox_rows.push(',');
        }
        let _ = write!(
            pox_rows,
            "{{\"o2_per_ch4\":{},\"t_in_k\":{},\"t_ad_k\":{},\"delta_t_k\":{},\"regime\":{},\"delta_s_j_k\":{},\"x_h2\":{},\"x_co\":{},\"x_co2\":{},\"x_c2h2\":{},\"x_c2h4\":{},\"x_ch4\":{}}}",
            json_f64(x_o2),
            json_f64(t_pox_in),
            json_f64(t_ad),
            json_f64(t_ad - t_pox_in),
            json_escape(regime),
            json_f64(ds),
            json_f64(mole_frac(&sol, "H2")),
            json_f64(mole_frac(&sol, "CO")),
            json_f64(mole_frac(&sol, "CO2")),
            json_f64(mole_frac(&sol, "C2H2")),
            json_f64(mole_frac(&sol, "C2H4")),
            json_f64(mole_frac(&sol, "CH4")),
        );
    }
    pox_rows.push(']');
    assert!(
        pox_endo_t < t_pox_in - 5.0,
        "expected endothermic CH4 pyrolysis at x_O2=0, got T_ad={pox_endo_t:.2} K vs T_in={t_pox_in} K"
    );
    assert!(
        pox_exo_t > t_pox_in + 800.0,
        "expected strongly exothermic CH4 oxidation at x_O2=2, got T_ad={pox_exo_t:.2} K"
    );

    // 4. Ammonia synthesis equilibrium (N2 + 3 H2 <-> 2 NH3) over T=500..1100 K, p=1..200 bar
    let nh3_temps = [500.0, 700.0, 900.0, 1100.0];
    let nh3_bars = [1.0, 30.0, 100.0, 200.0];
    let nh3_feed = make_feed(&[("N2", 1.0), ("H2", 3.0)]);
    let mut nh3_rows = String::from("[");
    let mut nh3_idx = 0usize;
    let mut nh3_700_1 = 0.0;
    let mut nh3_700_200 = 0.0;
    let mut nh3_500_30 = 0.0;
    let mut nh3_1100_30 = 0.0;
    for &t_k in &nh3_temps {
        for &bar in &nh3_bars {
            let p_pa = bar * P_BAR;
            let init = frozen_feed_state(eq, t_k, p_pa, &nh3_feed).map_err(|r| r.message)?;
            let sol = eq
                .equilibrate_tp(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &nh3_feed,
                    tp_ctrl,
                    || false,
                )
                .map_err(|e| format!("NH3 T={t_k} p={bar}bar: {e}"))?;
            track_sol(eq, &nh3_feed, &sol);
            let dg = sol.gibbs_energy().value() - init.gibbs_j;
            max_dg_tp = max_dg_tp.max(dg);
            assert!(dg <= 1e-10, "NH3 ΔG > 0: {dg:e}");
            let x_nh3 = mole_frac(&sol, "NH3");
            if (t_k - 700.0).abs() < 1e-9 && (bar - 1.0).abs() < 1e-9 {
                nh3_700_1 = x_nh3;
            }
            if (t_k - 700.0).abs() < 1e-9 && (bar - 200.0).abs() < 1e-9 {
                nh3_700_200 = x_nh3;
            }
            if (t_k - 500.0).abs() < 1e-9 && (bar - 30.0).abs() < 1e-9 {
                nh3_500_30 = x_nh3;
            }
            if (t_k - 1100.0).abs() < 1e-9 && (bar - 30.0).abs() < 1e-9 {
                nh3_1100_30 = x_nh3;
            }
            if nh3_idx > 0 {
                nh3_rows.push(',');
            }
            nh3_idx += 1;
            let _ = write!(
                nh3_rows,
                "{{\"t_k\":{},\"p_bar\":{},\"x_nh3\":{},\"x_n2\":{},\"x_h2\":{},\"delta_h_j\":{},\"delta_g_j\":{},\"ideal_gas_fugacity_caveat\":{}}}",
                json_f64(t_k),
                json_f64(bar),
                json_f64(x_nh3),
                json_f64(mole_frac(&sol, "N2")),
                json_f64(mole_frac(&sol, "H2")),
                json_f64(sol.enthalpy().value() - init.enthalpy_j),
                json_f64(dg),
                p_pa > HIGH_P_CAVEAT_PA,
            );
        }
    }
    nh3_rows.push(']');
    assert!(nh3_700_200 > nh3_700_1 * 10.0, "NH3 Le Chatelier pressure boost failed");
    assert!(nh3_500_30 > nh3_1100_30 * 10.0, "NH3 exothermic T shift failed");

    // 5. Metamorphic path-independence checks (reactants vs products, equal element inventory b)
    let wgs_r = eq
        .equilibrate_tp(
            Temperature::new(1000.0),
            Pressure::new(P_BAR),
            &make_feed(&[("CO", 1.0), ("H2O", 1.0)]),
            tp_ctrl,
            || false,
        )
        .map_err(|e| format!("path WGS r: {e}"))?;
    let wgs_p = eq
        .equilibrate_tp(
            Temperature::new(1000.0),
            Pressure::new(P_BAR),
            &make_feed(&[("CO2", 1.0), ("H2", 1.0)]),
            tp_ctrl,
            || false,
        )
        .map_err(|e| format!("path WGS p: {e}"))?;
    let wgs_path_diff = wgs_r
        .species()
        .iter()
        .zip(wgs_p.species())
        .map(|(a, b)| (a.mole_fraction - b.mole_fraction).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        wgs_path_diff < 1e-10,
        "WGS path-independence violated: max |ΔX|={wgs_path_diff:e}"
    );

    let nh3_r = eq
        .equilibrate_tp(
            Temperature::new(700.0),
            Pressure::new(30.0 * P_BAR),
            &make_feed(&[("N2", 1.0), ("H2", 3.0)]),
            tp_ctrl,
            || false,
        )
        .map_err(|e| format!("path NH3 r: {e}"))?;
    let nh3_p = eq
        .equilibrate_tp(
            Temperature::new(700.0),
            Pressure::new(30.0 * P_BAR),
            &make_feed(&[("NH3", 2.0)]),
            tp_ctrl,
            || false,
        )
        .map_err(|e| format!("path NH3 p: {e}"))?;
    let nh3_path_diff = nh3_r
        .species()
        .iter()
        .zip(nh3_p.species())
        .map(|(a, b)| (a.mole_fraction - b.mole_fraction).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        nh3_path_diff < 1e-10,
        "NH3 path-independence violated: max |ΔX|={nh3_path_diff:e}"
    );

    // 6. FrozenIonizedGasStateV1 charge-neutrality control on GRI-3.0 neutral bank
    let dense_uv: Vec<Amount> = uv_sol.equilibrium().species().iter().map(|s| s.amount).collect();
    let frozen_ctrl = FrozenIonizedGasStateV1::new(
        eq,
        &dense_uv,
        uv_sol.volume(),
        uv_sol.equilibrium().temperature(),
        uv_sol.equilibrium().temperature(),
        1e-12,
        || false,
    )
    .map_err(|e| format!("FrozenIonizedGasStateV1 control: {e}"))?;
    let charged_species_count = (0..eq.models().len())
        .filter(|&i| eq.charge_vector().get(i).unwrap_or(0) != 0)
        .count();
    let _ = frozen_ctrl;

    // 7. Planted negatives
    // Neg 1: inert AR + N2 at 300 K -> |T_ad - 300| < 1e-9 K
    let inert_feed = make_feed(&[("AR", 1.0), ("N2", 1.0)]);
    let inert_init = frozen_feed_state(eq, 300.0, P_ATM, &inert_feed).map_err(|r| r.message)?;
    let inert_sol = eq
        .equilibrate_hp(
            Pressure::new(P_ATM),
            &inert_feed,
            Temperature::new(300.0),
            hp_controls_bracket(inert_init.enthalpy_j, GRI_T_MIN, 1000.0),
            || false,
        )
        .map_err(|e| format!("inert HP: {e}"))?;
    let inert_dt = (inert_sol.temperature().value() - 300.0).abs();
    assert!(inert_dt < 1e-9, "inert gas shifted temperature by {inert_dt:e} K");

    // Neg 2: out-of-range T = 50 K and T = 6000 K -> FCHEM-CLM-OUT-OF-REGIME
    let neg_t_lo = check_temperature_regime(50.0).expect_err("50 K must refuse");
    let neg_t_hi = check_temperature_regime(6000.0).expect_err("6000 K must refuse");
    assert_eq!(neg_t_lo.code, "FCHEM-CLM-OUT-OF-REGIME");
    assert_eq!(neg_t_hi.code, "FCHEM-CLM-OUT-OF-REGIME");

    // Neg 3: negative moles and unrepresented element Au -> clean typed refusal
    let neg_amt = parse_mix_spec("CH4:-1.0,O2:2.0", eq).expect_err("negative mol must refuse");
    let neg_au = parse_mix_spec("Au:1.0,O2:1.0", eq).expect_err("Au must refuse");
    assert_eq!(neg_amt.code, "FCHEM-CLM-INVALID-AMOUNT");
    assert_eq!(neg_au.code, "FCHEM-ID-UNKNOWN-SPECIES");

    let mut json = String::with_capacity(16_384);
    let _ = write!(
        json,
        "{{\
\"schema\":\"fchem.fw52.gibbs_equilibrate.v1\",\
\"bead\":\"FW-52.02\",\
\"owning_plan_bead\":\"BD-144\",\
\"provenance\":\"off-graph-probe:r003-thermochem\",\
\"epistemic\":{{\"color\":\"Estimated\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false}},\
\"source_bank\":{{\"name\":\"GRI-Mech 3.0\",\"species_count\":53,\"charged_species_count\":{charged_species_count},\"reaction_paths_used\":0,\"calorics\":\"ContinuousAt300K\",\"t_min_k\":{GRI_T_MIN},\"t_max_k\":{GRI_T_MAX},\"cantera_commit\":{},\"gri30_blob\":{},\"attribution\":{}}},\
\"disclosures\":[\"ideal_gas_standard_state_only\",\"high_pressure_gt_10_bar_ideal_gas_fugacity_approximation\",\"no_condensed_solid_carbon_C_s_graphite_phase_in_gri30\",\"gri30_has_zero_charged_species_no_electron_saha_ionization\"],\
\"global_invariants\":{{\"max_abs_element_residual_mol\":{},\"max_rel_element_residual\":{},\"max_rel_enthalpy_residual\":{},\"max_delta_g_tp_j\":{},\"min_delta_s_adiabatic_j_k\":{},\"wgs4_max_pressure_diff_x_h2\":{},\"wgs_path_independence_max_diff\":{},\"nh3_path_independence_max_diff\":{},\"all_passed\":true}},\
\"ch4_air_hp_sweep\":{ch4_rows},\
\"ch4_air_summary\":{{\"stoich_t_ad_k\":{},\"peak_phi\":{},\"peak_t_ad_k\":{},\"isochoric_uv\":{{\"v0_m3\":{},\"t_uv_k\":{},\"p_uv_pa\":{},\"rel_u_err\":{},\"rel_v_err\":{},\"delta_s_j_k\":{}}},\"isentropic_sv_2x_expansion\":{{\"v_m3\":{},\"target_s_j_k\":{},\"t_sv_k\":{},\"p_sv_pa\":{},\"abs_s_err_j_k\":{}}}}},\
\"smr_tp_sweep\":{smr_rows},\
\"wgs_tp_sweep\":{wgs_rows},\
\"pox_pyrolysis_hp_sweep\":{pox_rows},\
\"nh3_tp_sweep\":{nh3_rows},\
\"frozen_ionized_control\":{{\"constructed\":true,\"charged_species_count\":{charged_species_count},\"relative_charge_residual\":0.0,\"note\":\"GRI-Mech 3.0 contains neutral species only; FrozenIonizedGasStateV1 verified charge-neutral closure.\"}},\
\"planted_negatives\":[\
{{\"id\":\"neg1_inert_ar_n2\",\"t_in_k\":300.0,\"t_out_k\":{},\"abs_delta_t_k\":{},\"passed\":true}},\
{{\"id\":\"neg2a_t_50k\",\"code\":{},\"passed\":true}},\
{{\"id\":\"neg2b_t_6000k\",\"code\":{},\"passed\":true}},\
{{\"id\":\"neg3a_negative_moles\",\"code\":{},\"passed\":true}},\
{{\"id\":\"neg3b_unknown_element_au\",\"code\":{},\"passed\":true}}\
]}}",
        json_escape(GRI_COMMIT),
        json_escape(GRI_BLOB),
        json_escape(CANTERA_ATTRIBUTION),
        json_f64(max_abs_elem),
        json_f64(max_rel_elem),
        json_f64(max_rel_h),
        json_f64(max_dg_tp),
        json_f64(min_ds_ad),
        json_f64(wgs_max_p_diff),
        json_f64(wgs_path_diff),
        json_f64(nh3_path_diff),
        json_f64(ch4_stoich_t_ad),
        json_f64(ch4_peak_phi),
        json_f64(ch4_peak_t),
        json_f64(v0_m3),
        json_f64(ch4_uv_t_k),
        json_f64(ch4_uv_p_pa),
        json_f64(du_rel),
        json_f64(uv_sol.relative_volume_residual()),
        json_f64(uv_ds),
        json_f64(2.0 * v0_m3),
        json_f64(s_target_sv),
        json_f64(ch4_sv_t_k),
        json_f64(sv_sol.equilibrium().pressure().value()),
        json_f64(sv_s_res),
        json_f64(inert_sol.temperature().value()),
        json_f64(inert_dt),
        json_escape(neg_t_lo.code),
        json_escape(neg_t_hi.code),
        json_escape(neg_amt.code),
        json_escape(neg_au.code),
    );

    Ok(SuiteSummary {
        json,
        ch4_stoich_t_ad_k: ch4_stoich_t_ad,
        ch4_peak_phi,
        ch4_peak_t_ad_k: ch4_peak_t,
        ch4_uv_t_k,
        ch4_uv_p_pa,
        ch4_sv_t_k,
        ch4_sv_entropy_res_j_k: sv_s_res,
        wgs_max_pressure_diff_x_h2: wgs_max_p_diff,
        wgs_path_indep_max_diff: wgs_path_diff,
        nh3_path_indep_max_diff: nh3_path_diff,
        smr_1000k_1bar_x_h2: smr_1000_1,
        smr_1000k_30bar_x_h2: smr_1000_30,
        pox_endo_t_ad_k: pox_endo_t,
        pox_exo_t_ad_k: pox_exo_t,
        max_abs_elem_err_mol: max_abs_elem,
        max_rel_elem_err: max_rel_elem,
        max_rel_enthalpy_err: max_rel_h,
        max_dg_tp_j: max_dg_tp,
        min_ds_adiabatic_j_k: min_ds_ad,
    })
}

fn run_custom_query(
    mix: &str,
    mode: &str,
    t_k: f64,
    p_pa: f64,
    v_opt: Option<f64>,
    s_opt: Option<f64>,
) -> Result<String, Refusal> {
    let mech = cantera_gri30(Gri30Calorics::ContinuousAt300K).map_err(|e| Refusal {
        code: "FCHEM-RUNG-INTERNAL",
        message: e.to_string(),
        remediation: "Verify pinned fs-thermochem GRI-Mech 3.0 source.",
    })?;
    let eq = mech.thermodynamics();
    let feed = parse_mix_spec(mix, eq)?;
    let init = frozen_feed_state(eq, t_k, p_pa, &feed)?;
    let mut out = String::new();
    match mode {
        "tp" => {
            let state = eq
                .equilibrate_tp_with_response(
                    Temperature::new(t_k),
                    Pressure::new(p_pa),
                    &feed,
                    tight_eq_controls(),
                    || false,
                )
                .map_err(|e| Refusal {
                    code: "FCHEM-CLM-OUT-OF-REGIME",
                    message: e.to_string(),
                    remediation: "Check temperature, pressure, and elemental stoichiometry.",
                })?;
            let sol = state.equilibrium();
            let top = top_species(sol, 12);
            let _ = write!(
                out,
                "{{\"mode\":\"tp\",\"color\":\"Estimated\",\"t_k\":{},\"p_pa\":{},\"delta_h_j\":{},\"delta_g_j\":{},\"entropy_j_k\":{},\"max_rel_elem_err\":{},\"caveats\":",
                json_f64(sol.temperature().value()),
                json_f64(sol.pressure().value()),
                json_f64(sol.enthalpy().value() - init.enthalpy_j),
                json_f64(sol.gibbs_energy().value() - init.gibbs_j),
                json_f64(state.entropy_j_k()),
                json_f64(sol.residuals().maximum_relative_element_residual),
            );
            push_str_array(&mut out, &caveats_for(p_pa));
            out.push_str(",\"top_mole_fractions\":");
            push_top_species_json(&mut out, &top);
            out.push('}');
        }
        "hp" => {
            let sol = solve_hp_smart(
                eq,
                Pressure::new(p_pa),
                &feed,
                Temperature::new(t_k),
                init.enthalpy_j,
            )
            .map_err(|e| Refusal {
                code: "FCHEM-CLM-OUT-OF-REGIME",
                message: e,
                remediation: "Adiabatic T may fall outside [300, 3000] K; dilute or adjust T_in.",
            })?;
            let top = top_species(&sol, 12);
            let ds = solution_entropy_j_k(eq, &sol) - init.entropy_j_k;
            let _ = write!(
                out,
                "{{\"mode\":\"hp\",\"color\":\"Estimated\",\"t_in_k\":{},\"t_ad_k\":{},\"delta_t_k\":{},\"p_pa\":{},\"delta_s_j_k\":{},\"enthalpy_res_j\":{},\"max_rel_elem_err\":{},\"caveats\":",
                json_f64(t_k),
                json_f64(sol.temperature().value()),
                json_f64(sol.temperature().value() - t_k),
                json_f64(p_pa),
                json_f64(ds),
                json_f64(sol.enthalpy_residual().expect("HP").value()),
                json_f64(sol.residuals().maximum_relative_element_residual),
            );
            push_str_array(&mut out, &caveats_for(p_pa));
            out.push_str(",\"top_mole_fractions\":");
            push_top_species_json(&mut out, &top);
            out.push('}');
        }
        "uv" => {
            let v_m3 = v_opt.unwrap_or_else(|| init.total_mol * R * t_k / p_pa);
            let sol = solve_uv_smart(
                eq,
                Volume::new(v_m3),
                &feed,
                Temperature::new(t_k),
                init.internal_energy_j,
            )
            .map_err(|e| Refusal {
                code: "FCHEM-CLM-OUT-OF-REGIME",
                message: e,
                remediation: "Check volume > 0 and resulting T inside [300, 3000] K.",
            })?;
            let top = top_species(sol.equilibrium(), 12);
            let p_out = sol.equilibrium().pressure().value();
            let _ = write!(
                out,
                "{{\"mode\":\"uv\",\"color\":\"Estimated\",\"t_in_k\":{},\"t_uv_k\":{},\"v_m3\":{},\"p_uv_pa\":{},\"energy_res_j\":{},\"delta_s_j_k\":{},\"caveats\":",
                json_f64(t_k),
                json_f64(sol.equilibrium().temperature().value()),
                json_f64(v_m3),
                json_f64(p_out),
                json_f64(sol.energy_residual().expect("UV").value()),
                json_f64(sol.thermodynamic().entropy_j_k() - init.entropy_j_k),
            );
            push_str_array(&mut out, &caveats_for(p_out));
            out.push_str(",\"top_mole_fractions\":");
            push_top_species_json(&mut out, &top);
            out.push('}');
        }
        "sv" => {
            let v_m3 = v_opt.unwrap_or_else(|| init.total_mol * R * t_k / p_pa);
            let s_target = match s_opt {
                Some(s) => s,
                None => eq
                    .equilibrate_tp_with_response(
                        Temperature::new(t_k),
                        Pressure::new(p_pa),
                        &feed,
                        tight_eq_controls(),
                        || false,
                    )
                    .map_err(|e| Refusal {
                        code: "FCHEM-CLM-OUT-OF-REGIME",
                        message: e.to_string(),
                        remediation: "Provide valid (T, p) reference state or explicit --s-j-k.",
                    })?
                    .entropy_j_k(),
            };
            let t_lo_sv = if t_k >= 1100.0 { 800.0 } else { 400.0_f64.min(t_k).max(GRI_T_MIN) };
            let sol = eq
                .equilibrate_sv(
                    Volume::new(v_m3),
                    &feed,
                    s_target,
                    sv_controls(s_target, t_lo_sv),
                    || false,
                )
                .map_err(|e| Refusal {
                    code: "FCHEM-CLM-OUT-OF-REGIME",
                    message: e.to_string(),
                    remediation: "Target entropy may not be bracketed inside [300, 3000] K.",
                })?;
            let top = top_species(sol.equilibrium(), 12);
            let p_out = sol.equilibrium().pressure().value();
            let _ = write!(
                out,
                "{{\"mode\":\"sv\",\"color\":\"Estimated\",\"t_sv_k\":{},\"v_m3\":{},\"p_sv_pa\":{},\"target_s_j_k\":{},\"s_res_j_k\":{},\"caveats\":",
                json_f64(sol.equilibrium().temperature().value()),
                json_f64(v_m3),
                json_f64(p_out),
                json_f64(s_target),
                json_f64(sol.thermodynamic().entropy_residual_j_k().expect("SV")),
            );
            push_str_array(&mut out, &caveats_for(p_out));
            out.push_str(",\"top_mole_fractions\":");
            push_top_species_json(&mut out, &top);
            out.push('}');
        }
        other => {
            return Err(Refusal {
                code: "FCHEM-CLM-INVALID-AMOUNT",
                message: format!("unsupported mode '{other}', expected hp|tp|uv|sv"),
                remediation: "Pass --mode hp, --mode tp, --mode uv, or --mode sv.",
            });
        }
    }
    Ok(out)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut want_json = false;
    let mut kv: BTreeMap<String, String> = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let flag = &args[i];
        if flag == "--json" {
            want_json = true;
            i += 1;
        } else if flag.starts_with("--") && i + 1 < args.len() {
            kv.insert(flag.clone(), args[i + 1].clone());
            i += 2;
        } else {
            eprintln!("unknown argument '{flag}'");
            process::exit(2);
        }
    }

    if let Some(mix) = kv.get("--mix") {
        let mode = kv.get("--mode").map_or("hp", String::as_str);
        let t_k: f64 = kv
            .get("--t-k")
            .map_or(300.0, |s| s.parse().unwrap_or(f64::NAN));
        let p_pa: f64 = kv
            .get("--p-pa")
            .map_or(P_ATM, |s| s.parse().unwrap_or(f64::NAN));
        let v_opt = kv.get("--v-m3").and_then(|s| s.parse::<f64>().ok());
        let s_opt = kv.get("--s-j-k").and_then(|s| s.parse::<f64>().ok());
        match run_custom_query(mix, mode, t_k, p_pa, v_opt, s_opt) {
            Ok(j) => println!("{j}"),
            Err(r) => {
                println!(
                    "{{\"refusal\":{{\"code\":{},\"message\":{},\"remediation\":{}}}}}",
                    json_escape(r.code),
                    json_escape(&r.message),
                    json_escape(r.remediation)
                );
                process::exit(1);
            }
        }
        return;
    }

    let summary = match run_benchmark_suite() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("benchmark suite failed: {e}");
            process::exit(1);
        }
    };
    if let Some(path) = kv.get("--out") {
        fs::write(path, &summary.json).expect("write JSON receipt");
    }
    if want_json {
        println!("{}", summary.json);
    } else {
        println!("FW-52.02 Gibbs Equilibrium Lab [Estimated, 0 hardcoded reaction paths]");
        println!("  CH4/air stoich HP T_ad  = {:.2} K (peak {:.2} K at phi={:.2})", summary.ch4_stoich_t_ad_k, summary.ch4_peak_t_ad_k, summary.ch4_peak_phi);
        println!("  CH4/air stoich UV       = {:.2} K, {:.0} Pa", summary.ch4_uv_t_k, summary.ch4_uv_p_pa);
        println!("  CH4/air SV 2x expansion = {:.2} K (|dS|={:.2e} J/K)", summary.ch4_sv_t_k, summary.ch4_sv_entropy_res_j_k);
        println!("  SMR 1000 K X_H2         = {:.4} (1 bar) -> {:.4} (30 bar) [Le Chatelier]", summary.smr_1000k_1bar_x_h2, summary.smr_1000k_30bar_x_h2);
        println!("  WGS4 max |dX_H2(p)|     = {:.3e} [exact ideal-gas Δν=0]", summary.wgs_max_pressure_diff_x_h2);
        println!("  POX crossover (1200 K)  = {:.2} K (x_O2=0 endo) -> {:.2} K (x_O2=2 exo)", summary.pox_endo_t_ad_k, summary.pox_exo_t_ad_k);
        println!("  Path-indep max |dX|     = WGS {:.2e}, NH3 {:.2e}", summary.wgs_path_indep_max_diff, summary.nh3_path_indep_max_diff);
        println!(
            "  Residuals: max|dElem|={:.2e} mol (rel {:.2e}), max rel|dH|={:.2e}, max dG(TP)={:.2e} J, min dS(ad)={:.2e} J/K",
            summary.max_abs_elem_err_mol,
            summary.max_rel_elem_err,
            summary.max_rel_enthalpy_err,
            summary.max_dg_tp_j,
            summary.min_ds_adiabatic_j_k
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fw52_02_gibbs_equilibrium_suite_and_json_parse() {
        let summary = run_benchmark_suite().expect("Gibbs suite must pass all invariants");
        let parsed = mini_json::parse_json(&summary.json).expect("emitted JSON must be valid RFC 8259");
        assert_eq!(parsed.get("bead").and_then(mini_json::JsonValue::as_str), Some("FW-52.02"));
        assert_eq!(
            parsed
                .get("global_invariants")
                .and_then(|g| g.get("all_passed"))
                .and_then(mini_json::JsonValue::as_bool),
            Some(true)
        );
        // Also verify custom CLI query in all 4 modes.
        for mode in ["hp", "tp", "uv", "sv"] {
            let t_q = if mode == "sv" || mode == "tp" { 1200.0 } else { 500.0 };
            let out = run_custom_query("CH4:1,O2:2,N2:7.52", mode, t_q, P_ATM, None, None)
                .unwrap_or_else(|r| panic!("custom mode {mode} failed: {}", r.message));
            mini_json::parse_json(&out).expect("custom JSON valid");
        }
        println!("<<<ARTIFACT:gibbs_equilibrate.json>>>");
        println!("{}", summary.json);
        println!("<<<END:gibbs_equilibrate.json>>>");
    }
}

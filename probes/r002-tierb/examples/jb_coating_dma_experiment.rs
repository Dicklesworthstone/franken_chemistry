//! Flagship J-B virtual chemistry experiment: Soft-touch crosslinked polyurethane coating
//! thermoviscoelastic DMA, certified Fractional-Zener → Prony NNLS lowering, WLF time-temperature
//! superposition, exact strain-ramp dissipation ledger, and Dahlquist tack screening on real
//! FrankenSim Tier-B physics (`probes/r002-tierb`).
//!
//! Physics stack (real upstream FrankenSim crates, zero mocks):
//! - `fs-material::visco::{FractionalZener, lower_to_prony, ViscoError}`: forward-mode AD exact
//!   modulus gradients (`fs-ad`) + Lawson–Hanson NNLS lowering to positive passive Prony series
//!   with 512-point supremum error certificate and out-of-band refusal (`FS-MAT-VISCO-OUT-OF-BAND`).
//! - `fs-material::visco::temperature::{TemperatureShift, TemperatureShiftModel}`: WLF shift
//!   (`WilliamsLandelFerry`) with strict pole protection and out-of-support refusal.
//! - `fs-material::thermovisco::{ThermoMaxwell, ThermalKnot, Limits, HistoryIntegration}`:
//!   uniaxial fingertip indentation/hold/unload cycle using `HistoryIntegration::ExactStrainRamp`
//!   (zero algorithmic dissipation, exact discrete free-energy closure).
//! - `fs-bo::minimize`: deterministic Matérn-5/2 GP + Sobol QMC + EI optimizing `(ν_e, Tα, α_fz)`
//!   for soft-touch tactile comfort with a `>= 2×` Dahlquist tack margin under hypothetical 50%
//!   crosslink-density loss.
//!
//! Verified CC-BY-4.0 literature anchor (NOT written to `data/chemdb/`):
//! - `10.3390/polym13081255` (`PMC8069015`, Crossref BLAKE3
//!   `3c254df805d392acb9b7da8afcbc4a561da480b25de48fc838aeb356e8cb4428`): neat bio-based thermoset
//!   polyurethanes `L1, L2, T1, T2, D1, D2` (verbatim Table 2–4: DSC `Tg`, DMA `Tα`, glassy
//!   `E'(Tα − 50 °C)`, rubbery `E'(Tα + 50 °C)`, `ν`, THF swelling `SI%`, gel content `GC%`,
//!   Shore A ± SD).
//!
//! EPISTEMIC STATUS: Strictly `Estimated` (`admitted: false`, `grants: []`). Any multi-year
//! "won't turn sticky over service life" question returns the typed refusal `FCHEM-DUR-SERVICE-LIFE`
//! per `J-B-02` (`§39`, `§29.6`); a Dahlquist modulus screen is NOT a durability admission.
//! Run ONLY from inside `probes/r002-tierb/` so Cargo loads `.cargo/config.toml`.

#![forbid(unsafe_code)]

use std::f64::consts::TAU;

use fs_bo::{BoConfig, Matern, minimize};
use fs_material::thermovisco::{HistoryIntegration, Limits, ThermalKnot, ThermoMaxwell};
use fs_material::visco::temperature::{TemperatureShift, TemperatureShiftModel};
use fs_material::visco::{FractionalZener, ViscoError, lower_to_prony};

const C0: f64 = 273.15;
/// Exact 2019 SI molar gas constant R [J/(mol·K)].
const R_GAS_J_MOL_K: f64 = 8.314_462_618_153_24;
/// Parametric WLF constants anchored at `T_ref = Tα` (explicitly NOT fitted to multi-freq mastercurves).
const WLF_C1_PARAM: f64 = 12.0;
const WLF_C2_K_PARAM: f64 = 55.0;
/// Dahlquist tack criterion: `G' < 0.3 MPa` at ~1 Hz ↔ `E' = 3 G' < 0.9 MPa` (incompressible rubber).
const DAHLQUIST_E_PA: f64 = 9.0e5;

#[derive(Clone, Copy)]
struct PuCoatingSpec {
    id: &'static str,
    tg_dsc_c: f64,
    t_alpha_c: f64,
    e_glass_pa: f64,
    e_rubber_pa: f64,
    nu_tab_mol_m3: Option<f64>,
    si_thf_pct: f64,
    gc_pct: f64,
    shore_a: f64,
    shore_a_sd: f64,
    t_gel_min: f64,
    notes: &'static str,
}

/// Verbatim Table 2, Table 3 & Table 4 values from `10.3390/polym13081255` (`PMC8069015`, CC-BY-4.0).
const POLYM13081255_PU: &[PuCoatingSpec] = &[
    PuCoatingSpec {
        id: "L1",
        tg_dsc_c: -27.0,
        t_alpha_c: -14.0,
        e_glass_pa: 9.3e8,
        e_rubber_pa: 1.7e6,
        nu_tab_mol_m3: Some(221.0),
        si_thf_pct: 353.0,
        gc_pct: 94.0,
        shore_a: 38.0,
        shore_a_sd: 0.2,
        t_gel_min: 142.0,
        notes: "LDI-based bio-PU; soft elastomer (Shore A 38.0)",
    },
    PuCoatingSpec {
        id: "L2",
        tg_dsc_c: -12.0,
        t_alpha_c: 7.0,
        e_glass_pa: 2.2e9,
        e_rubber_pa: 2.0e6,
        nu_tab_mol_m3: Some(243.0),
        si_thf_pct: 266.0,
        gc_pct: 96.0,
        shore_a: 57.1,
        shore_a_sd: 3.0,
        t_gel_min: 425.0,
        notes: "LDI-based bio-PU; higher Tα (+7 °C), Shore A 57.1",
    },
    PuCoatingSpec {
        id: "T1",
        tg_dsc_c: -38.0,
        t_alpha_c: -30.0,
        e_glass_pa: 1.3e9,
        e_rubber_pa: 1.4e6,
        nu_tab_mol_m3: Some(192.0),
        si_thf_pct: 403.0,
        gc_pct: 92.0,
        shore_a: 49.4,
        shore_a_sd: 0.4,
        t_gel_min: 333.0,
        notes: "Tolonate X FLO 100 bio-PU; flexible low-Tg network",
    },
    PuCoatingSpec {
        id: "T2",
        tg_dsc_c: -41.0,
        t_alpha_c: -23.0,
        e_glass_pa: 1.4e9,
        e_rubber_pa: 1.2e6,
        nu_tab_mol_m3: Some(160.0),
        si_thf_pct: 420.0,
        gc_pct: 94.0,
        shore_a: 41.2,
        shore_a_sd: 1.0,
        t_gel_min: 84.0,
        notes: "Tolonate X FLO 100 bio-PU; lowest rubbery E' (1.2 MPa) — closest to Dahlquist tack",
    },
    PuCoatingSpec {
        id: "D1",
        tg_dsc_c: -32.0,
        t_alpha_c: -17.0,
        e_glass_pa: 8.6e8,
        e_rubber_pa: 2.1e7,
        nu_tab_mol_m3: None, // n.d. in Table 3!
        si_thf_pct: 275.0,
        gc_pct: 75.0,
        shore_a: 57.3,
        shore_a_sd: 1.0,
        t_gel_min: 107.0,
        notes: "Desmodur eco N 7300; anomalous E'=21 MPa vs GC=75%/SI=275% (paper marks ν n.d.)",
    },
    PuCoatingSpec {
        id: "D2",
        tg_dsc_c: 21.0,
        t_alpha_c: 33.0,
        e_glass_pa: 1.1e9,
        e_rubber_pa: 6.3e6,
        nu_tab_mol_m3: Some(710.0),
        si_thf_pct: 107.0,
        gc_pct: 98.0,
        shore_a: 85.2,
        shore_a_sd: 1.2,
        t_gel_min: 35.0,
        notes: "Desmodur eco N 7300; highest crosslink density (710 mol/m³), Tα=+33 °C right at skin touch",
    },
];

/// Build a FractionalZener calibrated at `T_ref = Tα` where `tan δ` peaks near `1 Hz` (`ω_ref = 2π`).
/// For FractionalZener `E* = E0 + (E∞ − E0) (iωτ)^α / (1 + (iωτ)^α)`, `tan δ` peaks at
/// `ω_peak * τ = (E0 / E∞)^(1 / (2 α))`, so setting `τ = (E0 / E∞)^(1 / (2 α)) / ω_ref`
/// places the exact `tan δ` peak right at `1 Hz` (`T = Tα`)!
fn make_fz_at_t_alpha(e_rubber_pa: f64, e_glass_pa: f64, alpha: f64) -> Result<FractionalZener, String> {
    let omega_ref = TAU * 1.0; // 1 Hz standard DMA temperature-sweep frequency
    let tau = (e_rubber_pa / e_glass_pa).powf(1.0 / (2.0 * alpha)) / omega_ref;
    FractionalZener::new(e_rubber_pa, e_glass_pa, alpha, tau)
        .map_err(|e| format!("FractionalZener::new: {e}"))
}

fn make_wlf(t_alpha_c: f64, t_max_c: f64) -> Result<TemperatureShift, String> {
    let t_ref_k = t_alpha_c + C0;
    // Stay >= 30 K above the WLF pole `T_ref - C2` (so a_T <= 10^10, strictly representable).
    let t_lo_k = (t_ref_k - 25.0).max(180.0);
    let t_hi_k = (t_max_c + C0).max(t_ref_k + 25.0);
    TemperatureShift::new(
        TemperatureShiftModel::WilliamsLandelFerry {
            c1: WLF_C1_PARAM,
            c2_k: WLF_C2_K_PARAM,
        },
        t_ref_k,
        [t_lo_k, t_hi_k],
    )
    .map_err(|e| format!("TemperatureShift::new: {e}"))
}

struct RampAudit {
    peak_stress_kpa: f64,
    relaxed_stress_kpa: f64,
    relaxation_drop_pct: f64,
    work_in_j_m3: f64,
    dissipated_j_m3: f64,
    max_num_diss_j_m3: f64,
    max_residual_j_m3: f64,
}

/// Run a uniaxial fingertip indentation-hold-unload history (`0 -> 2%` in 1s, hold 10s, `2% -> 0` in 1s)
/// using `ThermoMaxwell` + `HistoryIntegration::ExactStrainRamp` + attached WLF `TemperatureShift`.
fn run_fingertip_ramp(
    e_inf_pa: f64,
    branches: Vec<(f64, f64)>,
    shift: TemperatureShift,
    t_test_k: f64,
) -> Result<RampAudit, String> {
    let [lo_k, hi_k] = shift.validity_k();
    let knots = vec![
        ThermalKnot {
            temperature_k: lo_k,
            modulus_scale: 1.0,
            relaxation_scale: 1.0,
            free_strain: 0.0,
        },
        ThermalKnot {
            temperature_k: hi_k,
            modulus_scale: 1.0,
            relaxation_scale: 1.0,
            free_strain: 0.0,
        },
    ];
    let law = ThermoMaxwell::new(
        e_inf_pa,
        branches,
        knots,
        Limits {
            max_strain: 0.05,
            max_strain_rate_s: 1.0,
        },
    )
    .map_err(|e| format!("ThermoMaxwell::new: {e}"))?
    .with_history_integration(HistoryIntegration::ExactStrainRamp)
    .with_temperature_shift(shift)
    .map_err(|e| format!("with_temperature_shift: {e}"))?;

    let mut pt = law.birth(t_test_k, 0.0).map_err(|e| format!("birth: {e}"))?;
    let mut work_in = 0.0;
    let mut diss = 0.0;
    let mut max_num = 0.0_f64;
    let mut max_res = 0.0_f64;
    let tol = 1e-3; // J/m^3 tight allowance on MPa-scale stresses

    // Ramp up: 0 -> 0.02 strain in 10 substeps (total 1.0 s)
    let mut peak_stress = 0.0;
    for k in 1..=10 {
        let eps = 0.02 * (k as f64 / 10.0);
        let st = pt
            .advance(t_test_k, eps, 0.1, tol)
            .map_err(|e| format!("load step {k}: {e}"))?;
        work_in += st.energy.mechanical_work;
        diss += st.energy.dissipated;
        max_num = max_num.max(st.energy.numerical_dissipation.abs());
        max_res = max_res.max(st.energy.residual.abs());
        peak_stress = st.stress_pa;
        pt = st.point;
    }
    // Hold at 0.02 strain for 10.0 s in 20 substeps
    let mut relaxed_stress = peak_stress;
    for k in 1..=20 {
        let st = pt
            .advance(t_test_k, 0.02, 0.5, tol)
            .map_err(|e| format!("hold step {k}: {e}"))?;
        diss += st.energy.dissipated;
        max_num = max_num.max(st.energy.numerical_dissipation.abs());
        max_res = max_res.max(st.energy.residual.abs());
        relaxed_stress = st.stress_pa;
        pt = st.point;
    }
    // Unload: 0.02 -> 0.00 in 10 substeps (total 1.0 s)
    for k in 1..=10 {
        let eps = 0.02 * (1.0 - k as f64 / 10.0);
        let st = pt
            .advance(t_test_k, eps, 0.1, tol)
            .map_err(|e| format!("unload step {k}: {e}"))?;
        diss += st.energy.dissipated;
        max_num = max_num.max(st.energy.numerical_dissipation.abs());
        max_res = max_res.max(st.energy.residual.abs());
        pt = st.point;
    }
    let drop_pct = if peak_stress > 0.0 {
        100.0 * (peak_stress - relaxed_stress) / peak_stress
    } else {
        0.0
    };
    Ok(RampAudit {
        peak_stress_kpa: peak_stress / 1000.0,
        relaxed_stress_kpa: relaxed_stress / 1000.0,
        relaxation_drop_pct: drop_pct,
        work_in_j_m3: work_in,
        dissipated_j_m3: diss,
        max_num_diss_j_m3: max_num,
        max_residual_j_m3: max_res,
    })
}

struct JbBoEval {
    loss: f64,
    nu_mol_m3: f64,
    t_alpha_c: f64,
    alpha_fz: f64,
    ep_32_mpa: f64,
    tan_d_32: f64,
    tack_margin_ratio: f64,
}

fn eval_jb_bo(u: &[f64]) -> Result<JbBoEval, String> {
    let nu_mol_m3 = 120.0 + u[0] * (1200.0 - 120.0);
    let t_alpha_c = -25.0 + u[1] * (25.0 - (-25.0));
    let alpha_fz = 0.28 + u[2] * (0.68 - 0.28);
    let e_glass_pa = 1.3e9; // median of PMC8069015 Table 3 bio-PU series

    // Affine rubbery plateau at T_ref + 50 K: E0 = 3 * nu * R * (Tα + 50 K).
    let e_rubber_pa = 3.0 * nu_mol_m3 * R_GAS_J_MOL_K * (t_alpha_c + 50.0 + C0);
    let fz = make_fz_at_t_alpha(e_rubber_pa, e_glass_pa, alpha_fz)?;
    let wlf = make_wlf(t_alpha_c, 65.0)?;

    // Fingertip touch fresh: 1 Hz at 32 °C.
    let a_32 = wlf.evaluate(32.0 + C0).map_err(|e| format!("{e}"))?.factor();
    let (ep_32, epp_32) = fz.modulus(TAU * 1.0 * a_32);
    let tan_d_32 = epp_32 / ep_32;

    // Hypothetical 50% crosslink scission + -8 K plasticization shift, tested warm at 40 °C, 1 Hz.
    let e_rub_aged = 0.50 * e_rubber_pa;
    let fz_aged = make_fz_at_t_alpha(e_rub_aged, e_glass_pa, alpha_fz)?;
    let wlf_aged = make_wlf(t_alpha_c - 8.0, 65.0)?;
    let a_40 = wlf_aged
        .evaluate(40.0 + C0)
        .map_err(|e| format!("{e}"))?
        .factor();
    let (ep_aged_40, _) = fz_aged.modulus(TAU * 1.0 * a_40);

    // Target soft-touch window: E'(1 Hz, 32 °C) ≈ 3.5 MPa (Shore A ~55–60 feel),
    // target damping tan δ ≈ 0.30 (plush velvet feel without gummy drag),
    // tack safety margin: aged E'(1 Hz, 40 °C) >= 2.0 * Dahlquist (1.8 MPa).
    let log_e_err = (ep_32 / 3.5e6).ln().powi(2);
    let damp_err = ((tan_d_32 - 0.30) / 0.15).powi(2);
    let tack_margin_ratio = ep_aged_40 / DAHLQUIST_E_PA;
    let tack_pen = 12.0 * (2.0 - tack_margin_ratio).max(0.0).powi(2);
    // Avoid glassy harsh feel at cold room touch (18 °C, 1 Hz) > 45 MPa.
    let a_18 = wlf
        .evaluate((18.0 + C0).max(wlf.validity_k()[0]))
        .map_err(|e| format!("{e}"))?
        .factor();
    let (ep_18, _) = fz.modulus(TAU * 1.0 * a_18);
    let cold_pen = 2.0 * (ep_18 / 45.0e6).ln().max(0.0).powi(2);

    let loss = 2.5 * log_e_err + 0.8 * damp_err + tack_pen + cold_pen;
    Ok(JbBoEval {
        loss,
        nu_mol_m3,
        t_alpha_c,
        alpha_fz,
        ep_32_mpa: ep_32 / 1e6,
        tan_d_32,
        tack_margin_ratio,
    })
}

fn main() -> Result<(), String> {
    let want_json = std::env::args().any(|a| a == "--json");

    // 1. Affine rubber-elasticity cross-check against verbatim 10.3390/polym13081255 Table 3.
    let mut rubber_checks = Vec::new();
    for s in POLYM13081255_PU {
        let t_plat_k = s.t_alpha_c + 50.0 + C0;
        let nu_calc = s.e_rubber_pa / (3.0 * R_GAS_J_MOL_K * t_plat_k);
        let rel_pct = s.nu_tab_mol_m3.map(|nt| 100.0 * (nu_calc - nt) / nt);
        let anomaly = s.nu_tab_mol_m3.is_none() || (nu_calc > 1500.0 && s.gc_pct < 85.0);
        if let Some(rp) = rel_pct {
            assert!(
                rp.abs() < 1.0,
                "{} affine rubber elasticity diverged from Table 3: {rp:+.2}%",
                s.id
            );
        }
        rubber_checks.push((s, t_plat_k, nu_calc, rel_pct, anomaly));
    }
    assert!(
        rubber_checks[4].4,
        "D1 must be flagged as non-affine rubber-elasticity anomaly (paper ν = n.d.)"
    );

    // 2. Certified FractionalZener -> Prony NNLS lowering + AD gradient + negative controls.
    let alpha_default = 0.45;
    let mut prony_rows = Vec::new();
    let mut out_of_band_refused = false;
    let mut wlf_support_refused = false;

    // Negative control: WLF pole inside validity band MUST refuse!
    let wlf_pole_refused = TemperatureShift::new(
        TemperatureShiftModel::WilliamsLandelFerry {
            c1: WLF_C1_PARAM,
            c2_k: WLF_C2_K_PARAM,
        },
        300.0,
        [240.0, 340.0], // pole is 300 - 55 = 245 K > 240 K!
    )
    .is_err();
    assert!(wlf_pole_refused, "WLF pole inside support must fail");

    for s in POLYM13081255_PU {
        let fz = make_fz_at_t_alpha(s.e_rubber_pa, s.e_glass_pa, alpha_default)?;
        // Verify exact tan δ peak lands at 1 Hz (ω = 2π) by checking neighbors.
        let eta_peak = fz.loss_factor(TAU * 1.0);
        assert!(
            eta_peak >= fz.loss_factor(TAU * 0.5) && eta_peak >= fz.loss_factor(TAU * 2.0),
            "{} tan δ peak not centered at 1 Hz",
            s.id
        );
        // Forward-mode AD gradient check at 1 Hz.
        let ((ep_ad, g_ep), _) = fz.modulus_gradients(TAU * 1.0);
        assert!(ep_ad.is_finite() && g_ep[0] > 0.0 && g_ep[1] > 0.0);

        let lowered = lower_to_prony(&fz, 0.05, 50.0, 18, 0.08)
            .map_err(|e| format!("lower_to_prony({}): {e}", s.id))?;
        if s.id == "L1" {
            out_of_band_refused = matches!(
                lowered.modulus_checked(TAU * 500.0),
                Err(ViscoError::OutOfBand { .. })
            );
            assert!(out_of_band_refused, "expected FS-MAT-VISCO-OUT-OF-BAND");
        }
        let wlf = make_wlf(s.t_alpha_c, 60.0)?;
        if s.id == "D2" {
            wlf_support_refused = wlf.evaluate(250.0).is_err();
            assert!(wlf_support_refused, "expected WLF out-of-support refusal");
        }

        // Evaluate shifted modulus at 1 Hz fingertip touch (32 °C) and warm electronics case (45 °C).
        let a_32 = wlf.evaluate(32.0 + C0).map_err(|e| format!("{e}"))?.factor();
        let a_45 = wlf.evaluate(45.0 + C0).map_err(|e| format!("{e}"))?.factor();
        let (ep_32, epp_32) = fz.modulus(TAU * 1.0 * a_32);
        let (ep_45, epp_45) = fz.modulus(TAU * 1.0 * a_45);

        // Run exact exponential strain-ramp indentation-hold-unload at 32 °C via ThermoMaxwell!
        let ramp = run_fingertip_ramp(
            lowered.model.e_inf,
            lowered.model.terms.clone(),
            wlf,
            32.0 + C0,
        )?;
        assert_eq!(
            ramp.max_num_diss_j_m3, 0.0,
            "{} ExactStrainRamp had nonzero numerical dissipation!",
            s.id
        );
        assert!(
            ramp.max_residual_j_m3 < 1e-3,
            "{} ThermoMaxwell energy residual too large: {:e}",
            s.id,
            ramp.max_residual_j_m3
        );
        prony_rows.push((
            s,
            lowered.model.terms.len(),
            lowered.sup_rel_err,
            ep_32 / 1e6,
            epp_32 / ep_32,
            ep_45 / 1e6,
            epp_45 / ep_45,
            ramp,
            g_ep[0],
        ));
    }

    // 3. Hypothetical hydrolytic/thermal network-scission sweep & Dahlquist tack screen (T=32 °C, 1 Hz).
    //    Strictly an Estimated indicator — NOT a multi-year service-life claim!
    let mut tack_rows = Vec::new();
    for s in [
        &POLYM13081255_PU[0], // L1
        &POLYM13081255_PU[1], // L2
        &POLYM13081255_PU[3], // T2 (softest rubbery plateau, 1.2 MPa)
        &POLYM13081255_PU[5], // D2 (stiffest neat affine network, 6.3 MPa)
    ] {
        for &f_net in &[1.00_f64, 0.70, 0.50, 0.30, 0.15] {
            // Simple linear plasticization proxy: -10 K * (1 - f_net) (strictly Estimated).
            let t_a_eff = s.t_alpha_c - 10.0 * (1.0 - f_net);
            let e_rub_eff = f_net * s.e_rubber_pa;
            let fz = make_fz_at_t_alpha(e_rub_eff, s.e_glass_pa, alpha_default)?;
            let wlf = make_wlf(t_a_eff, 60.0)?;
            let a_32 = wlf.evaluate(32.0 + C0).map_err(|e| format!("{e}"))?.factor();
            let (ep_32, epp_32) = fz.modulus(TAU * 1.0 * a_32);
            let ratio = ep_32 / DAHLQUIST_E_PA;
            let flag = if ratio < 1.0 {
                "TACK-RISK(G'<0.3MPa)"
            } else if ratio < 2.0 {
                "MARGINAL(<2x)"
            } else {
                "CLEAR(>=2x)"
            };
            tack_rows.push((s.id, f_net, t_a_eff, ep_32 / 1e6, epp_32 / ep_32, ratio, flag));
        }
    }

    // 4. Closed-loop Bayesian Optimization (fs-bo Matérn-5/2 + Sobol + EI, 20 live evaluations).
    let bo_cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-2.5, 2.0),
        hyper_starts: 3,
        acq_starts: 5,
        acq_evals: 50,
        q: 1,
        mc_samples: 1,
        seed: 2026_1208,
    };
    let mut bo_err: Option<String> = None;
    let bo_rep = minimize(
        &mut |u| match eval_jb_bo(u) {
            Ok(ev) => ev.loss,
            Err(e) => {
                bo_err = Some(e);
                1e6
            }
        },
        3,
        8,
        12,
        &bo_cfg,
    );
    if let Some(e) = bo_err {
        return Err(format!("J-B BO error: {e}"));
    }
    let (best_idx, &best_loss) = bo_rep
        .y
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .ok_or_else(|| "empty J-B BO trace".to_string())?;
    let best_ev = eval_jb_bo(&bo_rep.x[best_idx])?;
    let (best_nu, best_ta, best_afz, best_ep32, best_tand32, best_margin) = (
        best_ev.nu_mol_m3,
        best_ev.t_alpha_c,
        best_ev.alpha_fz,
        best_ev.ep_32_mpa,
        best_ev.tan_d_32,
        best_ev.tack_margin_ratio,
    );
    // Compare against L2 (nu=243, Tα=7 °C, alpha=0.45):
    let l2_u = [
        (243.0 - 120.0) / (1200.0 - 120.0),
        (7.0 - (-25.0)) / 50.0,
        (0.45 - 0.28) / (0.68 - 0.28),
    ];
    let l2_ev = eval_jb_bo(&l2_u)?;
    let (l2_loss, l2_ep32, l2_tand32, l2_margin) = (
        l2_ev.loss,
        l2_ev.ep_32_mpa,
        l2_ev.tan_d_32,
        l2_ev.tack_margin_ratio,
    );

    if want_json {
        println!("{{");
        println!("  \"schema\": \"fchem.r002-tierb.jb-coating-dma.v1\",");
        println!("  \"claim_class\": \"Estimated\",");
        println!("  \"admitted\": false,");
        println!("  \"grants\": [],");
        println!("  \"writes_to_chemdb\": false,");
        println!("  \"service_life_query_refusal\": \"FCHEM-DUR-SERVICE-LIFE\",");
        println!("  \"source\": {{\"doi\": \"10.3390/polym13081255\", \"pmcid\": \"PMC8069015\", \"license\": \"CC-BY-4.0\", \"crossref_b3\": \"3c254df805d392acb9b7da8afcbc4a561da480b25de48fc838aeb356e8cb4428\"}},");
        println!("  \"negative_controls\": {{\"out_of_band_refused\": {out_of_band_refused}, \"wlf_pole_refused\": {wlf_pole_refused}, \"wlf_support_refused\": {wlf_support_refused}}},");
        println!("  \"rubber_elasticity_check\": [");
        for (i, (s, tk, nuc, rp, anom)) in rubber_checks.iter().enumerate() {
            let comma = if i + 1 < rubber_checks.len() { "," } else { "" };
            println!(
                "    {{\"id\": \"{}\", \"tg_dsc_c\": {:.1}, \"t_alpha_c\": {:.1}, \"t_plateau_k\": {:.2}, \"e_rubber_mpa\": {:.3}, \"nu_calc_mol_m3\": {:.2}, \"nu_tab_mol_m3\": {}, \"rel_err_pct\": {}, \"si_thf_pct\": {:.0}, \"gc_pct\": {:.0}, \"shore_a\": {:.1}, \"shore_a_sd\": {:.1}, \"t_gel_min\": {:.0}, \"anomaly_flagged\": {anom}, \"notes\": \"{}\"}}{comma}",
                s.id, s.tg_dsc_c, s.t_alpha_c, tk, s.e_rubber_pa / 1e6, nuc,
                s.nu_tab_mol_m3.map_or_else(|| "null".to_string(), |v| format!("{v:.1}")),
                rp.map_or_else(|| "null".to_string(), |v| format!("{v:.3}")),
                s.si_thf_pct, s.gc_pct, s.shore_a, s.shore_a_sd, s.t_gel_min, s.notes
            );
        }
        println!("  ],");
        println!("  \"prony_wlf_thermomaxwell\": [");
        for (i, (s, nt, err, ep32, td32, ep45, td45, r, dep_de0)) in prony_rows.iter().enumerate() {
            let comma = if i + 1 < prony_rows.len() { "," } else { "" };
            println!(
                "    {{\"id\": \"{}\", \"prony_terms\": {nt}, \"sup_rel_err\": {err:.5}, \"ep_32c_mpa\": {ep32:.3}, \"tan_d_32c\": {td32:.4}, \"ep_45c_mpa\": {ep45:.3}, \"tan_d_45c\": {td45:.4}, \"ad_dep_de0_at_1hz\": {dep_de0:.4}, \"ramp_peak_kpa\": {:.2}, \"ramp_relaxed_kpa\": {:.2}, \"ramp_drop_pct\": {:.2}, \"work_in_j_m3\": {:.4}, \"dissipated_j_m3\": {:.4}, \"max_num_diss_j_m3\": {:.1e}, \"max_residual_j_m3\": {:.3e}}}{comma}",
                s.id, r.peak_stress_kpa, r.relaxed_stress_kpa, r.relaxation_drop_pct,
                r.work_in_j_m3, r.dissipated_j_m3, r.max_num_diss_j_m3, r.max_residual_j_m3
            );
        }
        println!("  ],");
        println!("  \"dahlquist_scission_screen\": [");
        for (i, (id, f_net, ta, ep, td, ratio, flag)) in tack_rows.iter().enumerate() {
            let comma = if i + 1 < tack_rows.len() { "," } else { "" };
            println!(
                "    {{\"id\": \"{id}\", \"f_net\": {f_net:.2}, \"t_alpha_eff_c\": {ta:.1}, \"ep_32c_mpa\": {ep:.3}, \"tan_d_32c\": {td:.4}, \"dahlquist_ratio\": {ratio:.2}, \"screen\": \"{flag}\"}}{comma}"
            );
        }
        println!("  ],");
        println!("  \"bayesian_opt_soft_touch\": {{");
        println!("    \"evals\": {}, \"seed\": {}, \"best_eval_idx\": {},", bo_rep.y.len(), bo_cfg.seed, best_idx);
        println!("    \"ref_l2\": {{\"loss\": {l2_loss:.4}, \"ep_32c_mpa\": {l2_ep32:.3}, \"tan_d_32c\": {l2_tand32:.4}, \"aged50_dahlquist_ratio\": {l2_margin:.2}}},");
        println!("    \"best_candidate\": {{\"loss\": {best_loss:.4}, \"nu_mol_m3\": {best_nu:.1}, \"t_alpha_c\": {best_ta:.2}, \"alpha_fz\": {best_afz:.3}, \"ep_32c_mpa\": {best_ep32:.3}, \"tan_d_32c\": {best_tand32:.4}, \"aged50_dahlquist_ratio\": {best_margin:.2}}}");
        println!("  }}");
        println!("}}");
        return Ok(());
    }

    println!("================================================================================");
    println!("FRANKEN_CHEMISTRY x FRANKEN_SIM — J-B SOFT-TOUCH COATING DMA & PRONY-WLF LAB");
    println!("Claim class: ESTIMATED | Admitted: false | Grants: [] | chemdb writes: 0");
    println!("Multi-year stickiness service-life question -> TYPED REFUSAL: FCHEM-DUR-SERVICE-LIFE");
    println!("Source: 10.3390/polym13081255 (PMC8069015, CC-BY-4.0, Crossref b3:3c254df8...)");
    println!("================================================================================\n");

    println!("1. Affine Rubber-Elasticity Self-Consistency Check (ν = E'(Tα+50°C) / (3 R T))");
    println!("   {:<4} {:>5} {:>5} {:>8} {:>8} {:>8} {:>7} {:>5} {:>4} {:>10}",
        "ID", "Tg", "Tα", "E'r(MPa)", "ν_calc", "ν_tab", "Err%", "SI%", "GC%", "Status");
    for (s, _, nuc, rp, anom) in &rubber_checks {
        let nt = s.nu_tab_mol_m3.map_or_else(|| "n.d.".to_string(), |v| format!("{v:.0}"));
        let er = rp.map_or_else(|| "n.d.".to_string(), |v| format!("{v:+.2}%"));
        let st = if *anom { "ANOMALY" } else { "OK" };
        println!("   {:<4} {:>5.0} {:>5.0} {:>8.2} {:>8.1} {:>8} {:>7} {:>5.0} {:>4.0} {:>10}",
            s.id, s.tg_dsc_c, s.t_alpha_c, s.e_rubber_pa / 1e6, nuc, nt, er, s.si_thf_pct, s.gc_pct, st);
    }

    println!("\n2. Certified FractionalZener -> Prony NNLS Lowering + WLF + ThermoMaxwell Exact Ramp (32°C, 2% strain)");
    println!("   Negative controls: OutOfBand refused={out_of_band_refused} | WLF pole refused={wlf_pole_refused} | WLF support refused={wlf_support_refused}");
    println!("   {:<4} {:>4} {:>8} {:>8} {:>6} {:>8} {:>8} {:>6} {:>9} {:>9}",
        "ID", "N_p", "supErr", "E'32MPa", "tanδ32", "σpk(kPa)", "σ10(kPa)", "Drop%", "NumDiss", "|res|");
    for (s, nt, err, ep32, td32, _, _, r, _) in &prony_rows {
        println!("   {:<4} {:>4} {:>8.4} {:>8.2} {:>6.3} {:>8.1} {:>8.1} {:>5.1}% {:>9.1e} {:>9.2e}",
            s.id, nt, err, ep32, td32, r.peak_stress_kpa, r.relaxed_stress_kpa,
            r.relaxation_drop_pct, r.max_num_diss_j_m3, r.max_residual_j_m3);
    }

    println!("\n3. Hypothetical Network-Scission Dahlquist Tack Screen (1 Hz, 32°C; E'_Dahlquist = 0.90 MPa)");
    println!("   {:<4} {:>5} {:>7} {:>8} {:>7} {:>7}  Indicator (NOT service life)", "ID", "f_net", "Tα_eff", "E'(MPa)", "tanδ", "E'/E_D");
    for (id, f_net, ta, ep, td, ratio, flag) in &tack_rows {
        println!("   {:<4} {:>5.2} {:>6.1}° {:>8.3} {:>7.3} {:>6.2}x  {flag}", id, f_net, ta, ep, td, ratio);
    }

    println!("\n4. Closed-Loop Soft-Touch BO (fs-bo Matérn-5/2, 20 evals; target E'32≈3.5 MPa, tanδ≈0.30, aged-50% >= 2x Dahlquist)");
    println!("   Ref L2 (ν=243, Tα=7°C) : loss={l2_loss:>6.3} | E'32={l2_ep32:>5.2} MPa | tanδ={l2_tand32:.3} | aged50 E'/E_D={l2_margin:.2}x");
    println!("   BO opt (#{best_idx:>2})          : loss={best_loss:>6.3} | E'32={best_ep32:>5.2} MPa | tanδ={best_tand32:.3} | aged50 E'/E_D={best_margin:.2}x | ν={best_nu:.0} mol/m³, Tα={best_ta:+.1}°C, α={best_afz:.3}");
    println!("\n   Caveat: All values are ESTIMATED. Parametric WLF (C1=12, C2=55 K) & α=0.45 are NOT multi-freq mastercurve fits.");
    println!("   Service-life durability question refuses FCHEM-DUR-SERVICE-LIFE (§39, J-B-02). Zero chemdb writes.");
    Ok(())
}

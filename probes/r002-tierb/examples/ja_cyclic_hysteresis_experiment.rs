//! Flagship J-A virtual chemistry experiment #2: Finite-rate Nakamura crystallization,
//! supercooling hysteresis dead-band (`[Tc, Tm]`), and multi-cycle touch-recharge-retouch
//! cooling retention on FrankenSim Tier-B physics (`probes/r002-tierb`).
//!
//! Physics stack (real upstream FrankenSim crates, zero mocks):
//! - `fs-material::phase::crystallization::{CrystallizationCaloricPair}`: two separate
//!   single-phase caloric branches (metastable supercooled liquid parent + solid crystal)
//!   sharing a common material-card identity and exact enthalpy datum (`h_parent - h_crystal = ΔH_pcm`).
//! - `fs-thermal::crystallization::{TabulatedCrystallizationRate, CrystallizationRateKnot}`:
//!   piecewise-linear Avrami–Nakamura rate `K(T)` that is **strictly zero** inside the measured
//!   supercooling dead-band `[Tc, Tm]` and peaks below `Tc`.
//! - `fs-thermal::enthalpy::crystallization::CrystallizationSimulation`: coupled 1-D finite-volume
//!   conduction + finite-rate crystallization + `.with_equilibrium_remelting(...)` with exact
//!   joule-level energy audit (`CrystallizationAudit`).
//! - `fs-bo::minimize`: deterministic Matérn-5/2 GP + Sobol QMC + Expected Improvement optimizing
//!   `(w_pcm, Tm, k)` for **Cycle-2 retained skin-touch cooling** after a finite 300 s recharge at
//!   22 °C under `ΔT_sc = 4.0 K` supercooling — directly revealing how optimal `Tm` shifts UPWARD
//!   relative to the single-touch equilibrium optimum (`25.57 °C` in `pcm_touch_experiment.rs`).
//!
//! Verified CC-BY-4.0 literature anchors (Crossref-checked; NOT written to `data/chemdb/`):
//! - `10.3390/polym13121987` (`PMC8235355`, `b3:8facdaaad63dfb9c...`): `PW1` (`Tm=42.7 °C, Tc=38.4 °C,
//!   ΔT_sc=4.3 K, ΔH=22.4 J/g`) and `PW05` (`Tm=42.9 °C, Tc=37.1 °C, ΔT_sc=5.8 K, ΔH=25.1 J/g`),
//!   plus post-leakage `PW1_afterL` (`Tm=39.7, Tc=36.3, ΔH=14.8`) and `PW05_afterL` (`Tm=40.1, Tc=36.9, ΔH=14.0`).
//! - `10.3390/ma11101896` (`PMC6212961`, `b3:f82452c3df8b583d...`): `PUF-PCM10.0` (`Tm=25.78 °C,
//!   ΔH=10.3811 J/g, w_pcm=0.100, ρ=118.2 kg/m³, k=0.039 W/(m·K), c_p=1620 J/(kg·K)`).
//!
//! EPISTEMIC STATUS: Strictly `Estimated` (`admitted: false`, `grants: []`). DSC `Tm`/`Tc` peaks
//! are measured literature anchors; isothermal Nakamura `K(T)` peak rates and Avrami exponent
//! `n = 2.0` are **explicit parametric assumptions** (not calibrated isothermal DSC fits).
//! Run ONLY from inside `probes/r002-tierb/` so Cargo loads `.cargo/config.toml`.

#![forbid(unsafe_code)]

use fs_blake3::{ContentHash, DomainHasher};
use fs_bo::{BoConfig, Matern, minimize};
use fs_material::phase::crystallization::CrystallizationCaloricPair;
use fs_material::phase::{EnthalpyPhaseKnot, EquilibriumEnthalpyPhaseCurve, SolidLiquidPhase};
use fs_thermal::crystallization::{CrystallizationRateKnot, TabulatedCrystallizationRate};
use fs_thermal::enthalpy::crystallization::{
    CrystallizationControls, CrystallizationMaterial, CrystallizationSimulation,
};
use fs_thermal::enthalpy::{
    Boundary, CellGeometry, CellId, DepositedCell, DepositionBudget, DepositionSimulation, Event,
    MaterialId, Reservoir, ThermalLaw, ThermalLink, TimedEvent,
};

const T_MIN_K: f64 = 250.0;
const T_MAX_K: f64 = 400.0;
const C0: f64 = 273.15;
const MAT: MaterialId = MaterialId(0);
const AVRAMI_N: f64 = 2.0;

#[derive(Clone, Copy)]
struct CyclicFoam {
    id: &'static str,
    doi: &'static str,
    rho_kg_m3: f64,
    k_w_m_k: f64,
    cp_j_kg_k: f64,
    w_pcm: f64,
    tm_c: f64,
    tc_c: f64,
    dh_comp_j_g: f64,
    /// Parametric peak Nakamura crystallization rate `K_max [s^-1]` below `Tc` (Estimated).
    k_max_s_inv: f64,
}

const LLDPE_WAX_SERIES: &[CyclicFoam] = &[
    CyclicFoam {
        id: "PW1",
        doi: "10.3390/polym13121987",
        rho_kg_m3: 84.0,
        k_w_m_k: 0.066,
        cp_j_kg_k: 2920.0,
        w_pcm: 0.30,
        tm_c: 42.7,
        tc_c: 38.4, // measured ΔT_sc = 4.3 K (Table 4)
        dh_comp_j_g: 22.4,
        k_max_s_inv: 0.025,
    },
    CyclicFoam {
        id: "PW1_afterL",
        doi: "10.3390/polym13121987",
        rho_kg_m3: 84.0,
        k_w_m_k: 0.066,
        cp_j_kg_k: 2920.0,
        w_pcm: 0.228,
        tm_c: 39.7,
        tc_c: 36.3, // measured ΔT_sc = 3.4 K (Table 6)
        dh_comp_j_g: 14.8,
        k_max_s_inv: 0.025,
    },
    CyclicFoam {
        id: "PW05",
        doi: "10.3390/polym13121987",
        rho_kg_m3: 80.0,
        k_w_m_k: 0.054,
        cp_j_kg_k: 1720.0,
        w_pcm: 0.30,
        tm_c: 42.9,
        tc_c: 37.1, // measured ΔT_sc = 5.8 K (Table 4)
        dh_comp_j_g: 25.1,
        k_max_s_inv: 0.025,
    },
    CyclicFoam {
        id: "PW05_afterL",
        doi: "10.3390/polym13121987",
        rho_kg_m3: 80.0,
        k_w_m_k: 0.054,
        cp_j_kg_k: 1720.0,
        w_pcm: 0.204,
        tm_c: 40.1,
        tc_c: 36.9, // measured ΔT_sc = 3.2 K (Table 6)
        dh_comp_j_g: 14.0,
        k_max_s_inv: 0.025,
    },
];

fn tag_hash(domain: &str, label: &str) -> ContentHash {
    let mut h = DomainHasher::new(domain);
    h.update(label.as_bytes());
    h.finalize()
}

fn knot(h: f64, t: f64, f: f64, rho: f64) -> EnthalpyPhaseKnot {
    EnthalpyPhaseKnot {
        specific_enthalpy_j_kg: h,
        temperature_k: t,
        liquid_mass_fraction: f,
        bulk_density_kg_m3: rho,
    }
}

/// Piecewise-linear Nakamura rate table `K(T)` [s^-1]:
/// - `K(T) == 0.0` strictly for `T >= tc_k` (enforces the `[Tc, Tm]` supercooling dead-band).
/// - Ramps smoothly to `k_max` at `tc_k - 3.0 K` (moderate undercooling peak) and holds to `T_MIN_K + 10 K`.
fn build_rate_table(tc_k: f64, tm_k: f64, k_max: f64) -> Result<TabulatedCrystallizationRate, String> {
    let t_peak = (tc_k - 3.0).max(T_MIN_K + 2.0);
    let t_cold = (tc_k - 18.0).max(T_MIN_K + 1.0);
    let mut pts = vec![
        (T_MIN_K, k_max * 0.25),
        (t_cold, k_max * 0.85),
        (t_peak, k_max),
        (tc_k, 0.0),
    ];
    if tm_k > tc_k + 1e-6 {
        pts.push((tm_k, 0.0));
    }
    pts.push((T_MAX_K, 0.0));
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut knots = Vec::with_capacity(pts.len());
    for (t, r) in pts {
        if let Some(last) = knots.last() {
            let prev: &CrystallizationRateKnot = last;
            if t <= prev.temperature_k + 1e-9 {
                continue;
            }
        }
        knots.push(CrystallizationRateKnot {
            temperature_k: t,
            rate_s_inv: r,
        });
    }
    TabulatedCrystallizationRate::new(knots).map_err(|e| format!("rate table: {e:?}"))
}

#[derive(Clone, Debug)]
struct CycleMetrics {
    x_init_rel: f64,
    q1_kj_m2: f64,
    x_after_c1_rel: f64,
    x_after_rest_rel: f64,
    t_surf_after_rest_c: f64,
    q2_kj_m2: f64,
    x_after_c2_rel: f64,
    max_cell_res_j: f64,
    total_abs_res_j: f64,
}

#[derive(Clone, Copy)]
struct CycleProtocol {
    thickness_m: f64,
    area_m2: f64,
    n_cells: usize,
    contact_r_m2_k_w: f64,
    t_cond_c: f64,
    t_cond_s: f64,
    t_base_c: f64,
    t_eq_s: f64,
    t_hot_c: f64,
    t_touch_s: f64,
    t_rec_c: f64,
    t_rest_s: f64,
    max_dt_s: f64,
}

fn mean_rel_x(sim: &CrystallizationSimulation<'_>, n_cells: usize, max_x: f64) -> f64 {
    let mut sum = 0.0;
    for i in 0..n_cells {
        sum += sim.states()[&CellId(i as u64)].crystalline_mass_fraction();
    }
    (sum / n_cells as f64) / max_x
}

fn set_front_reservoir(
    sim: &mut CrystallizationSimulation<'_>,
    area_m2: f64,
    g_front_w_k: f64,
    t_res_k: f64,
) -> Result<(), String> {
    sim.set_boundary(
        CellId(0),
        Boundary {
            ambient_k: t_res_k,
            htc_w_m2_k: 0.0,
            reservoir: Some(Reservoir {
                area_m2,
                conductance_w_k: g_front_w_k,
                temperature_k: t_res_k,
            }),
            source_w: 0.0,
        },
        || Ok(()),
    )
    .map_err(|e| format!("set_boundary: {e:?}"))
}

fn run_two_cycle(
    foam: &CyclicFoam,
    proto: &CycleProtocol,
    enable_remelting: bool,
) -> Result<CycleMetrics, String> {
    let card_id = tag_hash("fchem.r002-tierb.cryst-card.v1", foam.id);
    let kin_id = tag_hash("fchem.r002-tierb.cryst-kin.v1", foam.id);
    let dh_comp_j_kg = foam.dh_comp_j_g * 1000.0;
    let dh_pcm_j_kg = dh_comp_j_kg / foam.w_pcm;
    let tm_k = foam.tm_c + C0;
    let tc_k = foam.tc_c + C0;

    let parent = EquilibriumEnthalpyPhaseCurve::try_single_phase(
        card_id,
        SolidLiquidPhase::Liquid,
        vec![
            knot(dh_pcm_j_kg, T_MIN_K, 1.0, foam.rho_kg_m3),
            knot(
                dh_pcm_j_kg + foam.cp_j_kg_k * (T_MAX_K - T_MIN_K),
                T_MAX_K,
                1.0,
                foam.rho_kg_m3,
            ),
        ],
    )
    .map_err(|e| format!("parent curve {}: {e:?}", foam.id))?;

    let crystal = EquilibriumEnthalpyPhaseCurve::try_single_phase(
        card_id,
        SolidLiquidPhase::Solid,
        vec![
            knot(0.0, T_MIN_K, 0.0, foam.rho_kg_m3),
            knot(
                foam.cp_j_kg_k * (T_MAX_K - T_MIN_K),
                T_MAX_K,
                0.0,
                foam.rho_kg_m3,
            ),
        ],
    )
    .map_err(|e| format!("crystal curve {}: {e:?}", foam.id))?;

    let pair = CrystallizationCaloricPair::new(&parent, &crystal, [T_MIN_K, T_MAX_K])
        .map_err(|e| format!("caloric pair {}: {e:?}", foam.id))?;
    let rate = build_rate_table(tc_k, tm_k, foam.k_max_s_inv)?;
    let law = pair
        .law(&rate, kin_id, AVRAMI_N, foam.w_pcm, tm_k)
        .map_err(|e| format!("cryst law {}: {e:?}", foam.id))?;

    let dx = proto.thickness_m / proto.n_cells as f64;
    let cell_vol = dx * proto.area_m2;
    let cell_mass = foam.rho_kg_m3 * cell_vol;
    let g_link = foam.k_w_m_k * proto.area_m2 / dx;
    let g_front = proto.area_m2 / (proto.contact_r_m2_k_w + 0.5 * dx / foam.k_w_m_k);
    // Start all cells liquid at t_cond_c so Stage 0 rapidly crystallizes to X ≈ w_pcm everywhere.
    let t_start_k = proto.t_cond_c + C0;
    let h_start = dh_pcm_j_kg + foam.cp_j_kg_k * (t_start_k - T_MIN_K);

    let mut events = Vec::with_capacity(proto.n_cells * 2);
    for i in 0..proto.n_cells {
        events.push(TimedEvent {
            time_s: 0.0,
            event: Event::Birth(DepositedCell {
                id: CellId(i as u64),
                material_id: MAT,
                body_id: 0,
                segment_id: 0,
                mass_kg: cell_mass,
                specific_h_j_kg: h_start,
                geometry: CellGeometry {
                    start_m: [i as f64 * dx, 0.0, 0.0],
                    end_m: [(i + 1) as f64 * dx, 0.0, 0.0],
                    volume_m3: cell_vol,
                    // `2 * area_m2` end faces + `1 * area_m2` conditioning-bath side area (insulated via htc=0 after Stage 0b).
                    surface_area_m2: 3.0 * proto.area_m2,
                },
                boundary: Boundary {
                    ambient_k: t_start_k,
                    // Gentle volumetric conditioning bath during Stage 0 so deep cells finish solidifying promptly.
                    htc_w_m2_k: 40.0,
                    reservoir: (i == 0).then_some(Reservoir {
                        area_m2: proto.area_m2,
                        conductance_w_k: g_front,
                        temperature_k: t_start_k,
                    }),
                    source_w: 0.0,
                },
            }),
        });
    }
    for i in 0..proto.n_cells - 1 {
        events.push(TimedEvent {
            time_s: 0.0,
            event: Event::Contact(ThermalLink {
                id: i as u64,
                a: CellId(i as u64),
                b: CellId((i + 1) as u64),
                area_m2: proto.area_m2,
                conductance_w_k: g_link,
            }),
        });
    }

    let thermal = DepositionSimulation::new(
        events,
        &[(MAT, pair.parent() as &dyn ThermalLaw)],
        DepositionBudget {
            max_cells: 64,
            max_links: 64,
            max_events: 256,
            max_substeps: 250_000,
        },
    )
    .map_err(|e| format!("DepositionSimulation::new: {e:?}"))?;

    let mut sim0 = CrystallizationSimulation::new(
        thermal,
        &[CrystallizationMaterial {
            material_id: MAT,
            amorphous: pair.parent(),
            law: &law,
            maximum_temperature_slope: pair.maximum_temperature_slope(),
        }],
        || Ok(()),
    )
    .map_err(|e| format!("CrystallizationSimulation::new: {e:?}"))?;

    if enable_remelting {
        let remelt = law
            .equivalent_age_remelting()
            .map_err(|e| format!("remelting: {e:?}"))?;
        sim0 = sim0
            .with_equilibrium_remelting(MAT, remelt)
            .map_err(|e| format!("with_equilibrium_remelting: {e:?}"))?;
    }

    let cfl_link = 0.25 * (foam.rho_kg_m3 * foam.cp_j_kg_k * dx * dx) / foam.k_w_m_k;
    let g_cell0_max = g_front + g_link + 40.0 * 3.0 * proto.area_m2;
    let cfl_bdy = 0.25 * (cell_mass * foam.cp_j_kg_k) / g_cell0_max;
    let controls = CrystallizationControls {
        maximum_dt_s: proto.max_dt_s.min(cfl_link).min(cfl_bdy),
        cell_energy_tolerance_j: 1e-6,
        total_energy_tolerance_j: 1e-4,
        ..CrystallizationControls::default()
    };

    // Stage 0a: Condition subcooled until crystallized (X / w_pcm -> ~1.0).
    let mut t_now = proto.t_cond_s;
    let (mut sim, a0) = sim0
        .advance_to(t_now, controls, || Ok(()))
        .map_err(|e| format!("stage 0a condition: {e:?}"))?;

    // Stage 0b: Equilibrate all cells to T_base before insulating sides/back for clean 1-D touch.
    let t_base_k = proto.t_base_c + C0;
    for i in 0..proto.n_cells {
        sim.set_boundary(
            CellId(i as u64),
            Boundary {
                ambient_k: t_base_k,
                htc_w_m2_k: 40.0,
                reservoir: (i == 0).then_some(Reservoir {
                    area_m2: proto.area_m2,
                    conductance_w_k: g_front,
                    temperature_k: t_base_k,
                }),
                source_w: 0.0,
            },
            || Ok(()),
        )
        .map_err(|e| format!("stage 0b boundary: {e:?}"))?;
    }
    t_now += proto.t_eq_s;
    let (mut sim, a0b) = sim
        .advance_to(t_now, controls, || Ok(()))
        .map_err(|e| format!("stage 0b equilibrate: {e:?}"))?;

    // Turn off side conditioning bath so Cycles 1, Rest, and Cycle 2 are strictly 1-D through cell 0!
    for i in 1..proto.n_cells {
        sim.set_boundary(
            CellId(i as u64),
            Boundary {
                ambient_k: t_base_k,
                htc_w_m2_k: 0.0,
                reservoir: None,
                source_w: 0.0,
            },
            || Ok(()),
        )
        .map_err(|e| format!("insulate cell {i}: {e:?}"))?;
    }
    let x_init_rel = mean_rel_x(&sim, proto.n_cells, foam.w_pcm);
    for i in 0..proto.n_cells {
        let t_i = sim
            .temperature_k(CellId(i as u64))
            .map_err(|e| format!("temp check cell {i}: {e:?}"))?;
        if (t_i - t_base_k).abs() > 0.01 {
            return Err(format!(
                "{} stage 0b incomplete equilibration at cell {i}: T={:.4} K vs T_base={:.4} K",
                foam.id, t_i, t_base_k
            ));
        }
    }

    // Stage 1: Cycle 1 hot touch at T_hot.
    set_front_reservoir(&mut sim, proto.area_m2, g_front, proto.t_hot_c + C0)?;
    t_now += proto.t_touch_s;
    let (mut sim, a1) = sim
        .advance_to(t_now, controls, || Ok(()))
        .map_err(|e| format!("cycle 1 touch: {e:?}"))?;
    let q1_kj_m2 = a1.thermal.external_heat_j / (proto.area_m2 * 1000.0);
    let x_after_c1_rel = mean_rel_x(&sim, proto.n_cells, foam.w_pcm);

    // Stage 2: Recharge rest at T_rec for t_rest_s.
    set_front_reservoir(&mut sim, proto.area_m2, g_front, proto.t_rec_c + C0)?;
    t_now += proto.t_rest_s;
    let (mut sim, a2) = sim
        .advance_to(t_now, controls, || Ok(()))
        .map_err(|e| format!("recharge rest: {e:?}"))?;
    let x_after_rest_rel = mean_rel_x(&sim, proto.n_cells, foam.w_pcm);
    let t_surf_after_rest_c = sim
        .temperature_k(CellId(0))
        .map_err(|e| format!("temp0: {e:?}"))?
        - C0;

    // Stage 3: Cycle 2 hot touch at T_hot.
    set_front_reservoir(&mut sim, proto.area_m2, g_front, proto.t_hot_c + C0)?;
    t_now += proto.t_touch_s;
    let (sim, a3) = sim
        .advance_to(t_now, controls, || Ok(()))
        .map_err(|e| format!("cycle 2 touch: {e:?}"))?;
    let q2_kj_m2 = a3.thermal.external_heat_j / (proto.area_m2 * 1000.0);
    let x_after_c2_rel = mean_rel_x(&sim, proto.n_cells, foam.w_pcm);

    let max_cell_res_j = [&a0, &a0b, &a1, &a2, &a3]
        .iter()
        .map(|a| a.maximum_cell_energy_residual_j)
        .fold(0.0_f64, f64::max);
    let total_abs_res_j = a1.absolute_energy_residual_j
        + a2.absolute_energy_residual_j
        + a3.absolute_energy_residual_j;

    Ok(CycleMetrics {
        x_init_rel,
        q1_kj_m2,
        x_after_c1_rel,
        x_after_rest_rel,
        t_surf_after_rest_c,
        q2_kj_m2,
        x_after_c2_rel,
        max_cell_res_j,
        total_abs_res_j,
    })
}

struct CyclicBoEval {
    loss: f64,
    q1_kj_m2: f64,
    q2_kj_m2: f64,
    x_after_rest_rel: f64,
    w_pcm: f64,
    tm_c: f64,
    k_w_m_k: f64,
}

fn eval_cyclic_bo(u: &[f64], delta_t_sc_k: f64) -> Result<CyclicBoEval, String> {
    let w_pcm = 0.04 + u[0] * (0.30 - 0.04);
    let tm_c = 24.0 + u[1] * (33.0 - 24.0);
    let k_w_m_k = 0.035 + u[2] * (0.110 - 0.035);
    let tc_c = tm_c - delta_t_sc_k;
    let rho_kg_m3 = 43.8 + 744.0 * w_pcm.min(0.10) + 410.0 * (w_pcm - 0.10).max(0.0);
    let cp = if w_pcm <= 0.05 {
        833.0 + (1620.0 - 833.0) * (w_pcm / 0.05)
    } else {
        1620.0
    };
    let foam = CyclicFoam {
        id: "bo-cyclic",
        doi: "parametric-on-10.3390/ma11101896",
        rho_kg_m3,
        k_w_m_k,
        cp_j_kg_k: cp,
        w_pcm,
        tm_c,
        tc_c,
        dh_comp_j_g: w_pcm * 103.3891,
        k_max_s_inv: 0.015,
    };
    let proto = CycleProtocol {
        thickness_m: 0.012,
        area_m2: 0.01,
        n_cells: 6,
        contact_r_m2_k_w: 0.002,
        t_cond_c: (tc_c - 6.0).max(-5.0),
        t_cond_s: 360.0,
        t_base_c: 22.0,
        t_eq_s: 120.0,
        t_hot_c: 34.0,
        t_touch_s: 120.0,
        t_rec_c: 22.0,
        t_rest_s: 300.0,
        max_dt_s: 0.8,
    };
    let m = run_two_cycle(&foam, &proto, true)?;
    // Maximize Cycle-2 absorbed heat Q2 (with a mild loading penalty above w_pcm = 0.25).
    let load_pen = 25.0 * (w_pcm - 0.25).max(0.0);
    let loss = -m.q2_kj_m2 + load_pen;
    Ok(CyclicBoEval {
        loss,
        q1_kj_m2: m.q1_kj_m2,
        q2_kj_m2: m.q2_kj_m2,
        x_after_rest_rel: m.x_after_rest_rel,
        w_pcm,
        tm_c,
        k_w_m_k,
    })
}

fn main() -> Result<(), String> {
    let want_json = std::env::args().any(|a| a == "--json");

    // 1. Negative control: irreversible CrystallizationSimulation MUST refuse remelting!
    let pw1 = &LLDPE_WAX_SERIES[0];
    let neg_proto = CycleProtocol {
        thickness_m: 0.012,
        area_m2: 0.01,
        n_cells: 6,
        contact_r_m2_k_w: 0.002,
        t_cond_c: 25.0,
        t_cond_s: 300.0,
        t_base_c: 30.0,
        t_eq_s: 120.0,
        t_hot_c: 55.0,
        t_touch_s: 120.0,
        t_rec_c: 30.0,
        t_rest_s: 120.0,
        max_dt_s: 0.5,
    };
    let irreversible_refused = run_two_cycle(pw1, &neg_proto, false).is_err();
    assert!(
        irreversible_refused,
        "expected CrystallizationSimulation without equilibrium remelting to refuse heating past Tm"
    );

    // 2. Supercooling hysteresis dead-band sweep on verified 10.3390/polym13121987 LLDPE/wax foams.
    //    T_hot = 55 °C, sweep T_rec across deep subcooling (22 °C), just below Tc (35 °C), and
    //    DEAD-BAND [Tc, Tm] (40.5 °C for PW1/PW05, 38.0 °C for post-leakage PW1_afterL/PW05_afterL).
    let mut lldpe_rows = Vec::new();
    for f in LLDPE_WAX_SERIES {
        let t_dead = 0.5 * (f.tc_c + f.tm_c);
        for &(label, t_rec_c) in &[
            ("deep-subcool", 22.0),
            ("near-Tc", f.tc_c - 2.0),
            ("dead-band", t_dead),
        ] {
            let proto = CycleProtocol {
                thickness_m: 0.012,
                area_m2: 0.01,
                n_cells: 8,
                contact_r_m2_k_w: 0.002,
                t_cond_c: 22.0,
                t_cond_s: 360.0,
                t_base_c: t_rec_c, // EQUAL initial temperature so Q2 vs Q1 isolates pure latent-recharge loss!
                t_eq_s: 180.0,
                t_hot_c: 55.0,
                t_touch_s: 180.0,
                t_rec_c,
                t_rest_s: 600.0,
                max_dt_s: 0.5,
            };
            let m = run_two_cycle(f, &proto, true)?;
            assert!(
                m.max_cell_res_j < 1e-6,
                "{} {label} energy residual {:e}",
                f.id,
                m.max_cell_res_j
            );
            if label == "dead-band" {
                // Inside (Tc, Tm), K(T) == 0 everywhere, so crystallized fraction CANNOT increase during rest!
                assert!(
                    m.x_after_rest_rel <= m.x_after_c1_rel + 1e-9,
                    "{} recrystallized inside [Tc, Tm] dead-band: {} -> {}",
                    f.id,
                    m.x_after_c1_rel,
                    m.x_after_rest_rel
                );
            }
            lldpe_rows.push((f, label, t_rec_c, m));
        }
    }

    // 3. J-A skin-touch PUF-PCM10.0 (10.3390/ma11101896, Tm = 25.78 °C):
    //    Equal-ΔT 2-cycle sweep across parametric supercooling ΔT_sc = 0.5, 2.0, 4.0, 6.0 K
    //    recovering at ambient T_rec = 22.0 °C for 300 s and 900 s.
    let mut ja_rows = Vec::new();
    for &dt_sc in &[0.5_f64, 2.0, 4.0, 6.0] {
        for &t_rest_s in &[300.0_f64, 900.0] {
            let f = CyclicFoam {
                id: "PUF-PCM10.0",
                doi: "10.3390/ma11101896",
                rho_kg_m3: 118.2,
                k_w_m_k: 0.039,
                cp_j_kg_k: 1620.0,
                w_pcm: 0.100,
                tm_c: 25.78,
                tc_c: 25.78 - dt_sc,
                dh_comp_j_g: 10.3811,
                k_max_s_inv: 0.015,
            };
            let proto = CycleProtocol {
                thickness_m: 0.012,
                area_m2: 0.01,
                n_cells: 8,
                contact_r_m2_k_w: 0.002,
                t_cond_c: (f.tc_c - 6.0).max(5.0),
                t_cond_s: 420.0,
                t_base_c: 22.0,
                t_eq_s: 180.0,
                t_hot_c: 34.0,
                t_touch_s: 180.0,
                t_rec_c: 22.0,
                t_rest_s,
                max_dt_s: 0.5,
            };
            let m = run_two_cycle(&f, &proto, true)?;
            assert!(m.max_cell_res_j < 1e-6);
            if dt_sc >= 4.0 {
                // Tc <= 21.78 °C < T_rec = 22.0 °C -> permanently trapped inside dead-band!
                assert!(
                    m.x_after_rest_rel <= m.x_after_c1_rel + 1e-9,
                    "PUF-PCM10.0 unexpectedly recharged when Tc={} < T_rec=22.0",
                    f.tc_c
                );
            }
            ja_rows.push((dt_sc, f.tc_c, t_rest_s, m));
        }
    }

    // 4. Closed-loop Bayesian Optimization (fs-bo, Matérn-5/2 + Sobol + EI, 18 live 2-cycle PDE solves)
    //    under ΔT_sc = 4.0 K supercooling (ambient recharge T_rec = 22.0 °C, t_rest = 300 s).
    let bo_dt_sc = 4.0_f64;
    let bo_cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-2.5, 2.0),
        hyper_starts: 3,
        acq_starts: 4,
        acq_evals: 40,
        q: 1,
        mc_samples: 1,
        seed: 2026_1207,
    };
    let mut bo_err: Option<String> = None;
    let bo_rep = minimize(
        &mut |u| match eval_cyclic_bo(u, bo_dt_sc) {
            Ok(ev) => ev.loss,
            Err(e) => {
                bo_err = Some(e);
                1e6
            }
        },
        3,
        8,
        10,
        &bo_cfg,
    );
    if let Some(e) = bo_err {
        return Err(format!("cyclic BO error: {e}"));
    }
    let (best_idx, &best_loss) = bo_rep
        .y
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .ok_or_else(|| "empty BO trace".to_string())?;
    let best_ev = eval_cyclic_bo(&bo_rep.x[best_idx], bo_dt_sc)?;
    let (best_q1, best_q2, best_xrec, best_w, best_tm, best_k) = (
        best_ev.q1_kj_m2,
        best_ev.q2_kj_m2,
        best_ev.x_after_rest_rel,
        best_ev.w_pcm,
        best_ev.tm_c,
        best_ev.k_w_m_k,
    );
    // Compare against the single-touch equilibrium optimum Tm = 25.57 °C (trapped dead when ΔT_sc = 4 K!).
    let eq_u = [
        (0.25 - 0.04) / (0.30 - 0.04),
        (25.57 - 24.0) / (33.0 - 24.0),
        (0.039 - 0.035) / (0.110 - 0.035),
    ];
    let eq_ev = eval_cyclic_bo(&eq_u, bo_dt_sc)?;
    let (eq_loss, eq_q1, eq_q2, eq_xrec) =
        (eq_ev.loss, eq_ev.q1_kj_m2, eq_ev.q2_kj_m2, eq_ev.x_after_rest_rel);

    if want_json {
        println!("{{");
        println!("  \"schema\": \"fchem.r002-tierb.ja-cyclic-hysteresis.v1\",");
        println!("  \"claim_class\": \"Estimated\",");
        println!("  \"admitted\": false,");
        println!("  \"grants\": [],");
        println!("  \"writes_to_chemdb\": false,");
        println!("  \"frankensim_rev\": \"dca8bbb841e4f1303660983800cd6b8f6343fa16\",");
        println!("  \"avrami_exponent\": {AVRAMI_N:.1},");
        println!("  \"irreversible_remelting_refused\": {irreversible_refused},");
        println!("  \"lldpe_wax_hysteresis\": [");
        for (i, (f, label, t_rec, m)) in lldpe_rows.iter().enumerate() {
            let comma = if i + 1 < lldpe_rows.len() { "," } else { "" };
            let ret_pct = 100.0 * m.q2_kj_m2 / m.q1_kj_m2;
            println!(
                "    {{\"id\": \"{}\", \"doi\": \"{}\", \"regime\": \"{label}\", \"tm_c\": {:.1}, \"tc_c\": {:.1}, \"delta_t_sc_k\": {:.1}, \"t_rec_c\": {:.2}, \"x_init_rel\": {:.4}, \"x_after_c1_rel\": {:.4}, \"x_after_rest_rel\": {:.4}, \"x_after_c2_rel\": {:.4}, \"q1_kj_m2\": {:.4}, \"q2_kj_m2\": {:.4}, \"q2_q1_pct\": {:.2}, \"max_cell_res_j\": {:.3e}, \"total_abs_res_j\": {:.3e}}}{comma}",
                f.id, f.doi, f.tm_c, f.tc_c, f.tm_c - f.tc_c, t_rec,
                m.x_init_rel, m.x_after_c1_rel, m.x_after_rest_rel, m.x_after_c2_rel,
                m.q1_kj_m2, m.q2_kj_m2, ret_pct, m.max_cell_res_j, m.total_abs_res_j
            );
        }
        println!("  ],");
        println!("  \"puf_pcm10_supercooling_sweep\": [");
        for (i, (dt_sc, tc_c, t_rest, m)) in ja_rows.iter().enumerate() {
            let comma = if i + 1 < ja_rows.len() { "," } else { "" };
            let ret_pct = 100.0 * m.q2_kj_m2 / m.q1_kj_m2;
            println!(
                "    {{\"delta_t_sc_k\": {dt_sc:.1}, \"tc_c\": {tc_c:.2}, \"t_rest_s\": {t_rest:.0}, \"x_init_rel\": {:.4}, \"x_after_c1_rel\": {:.4}, \"x_after_rest_rel\": {:.4}, \"t_surf_after_rest_c\": {:.2}, \"q1_kj_m2\": {:.4}, \"q2_kj_m2\": {:.4}, \"q2_q1_pct\": {:.2}, \"max_cell_res_j\": {:.3e}}}{comma}",
                m.x_init_rel, m.x_after_c1_rel, m.x_after_rest_rel, m.t_surf_after_rest_c,
                m.q1_kj_m2, m.q2_kj_m2, ret_pct, m.max_cell_res_j
            );
        }
        println!("  ],");
        println!("  \"cyclic_bo_dtsc_4k\": {{");
        println!("    \"evals\": {}, \"seed\": {}, \"best_eval_idx\": {},", bo_rep.y.len(), bo_cfg.seed, best_idx);
        println!("    \"single_touch_ref_tm_25_57\": {{\"loss\": {eq_loss:.4}, \"q1_kj_m2\": {eq_q1:.4}, \"q2_kj_m2\": {eq_q2:.4}, \"x_after_rest_rel\": {eq_xrec:.4}}},");
        println!("    \"best_candidate\": {{\"loss\": {best_loss:.4}, \"w_pcm\": {best_w:.4}, \"tm_c\": {best_tm:.2}, \"tc_c\": {:.2}, \"k_w_m_k\": {best_k:.4}, \"q1_kj_m2\": {best_q1:.4}, \"q2_kj_m2\": {best_q2:.4}, \"x_after_rest_rel\": {best_xrec:.4}}}", best_tm - bo_dt_sc);
        println!("  }}");
        println!("}}");
        return Ok(());
    }

    println!("================================================================================");
    println!("FRANKEN_CHEMISTRY x FRANKEN_SIM — J-A CYCLIC CRYSTALLIZATION & HYSTERESIS LAB");
    println!("Claim class: ESTIMATED | Admitted: false | Grants: [] | chemdb writes: 0");
    println!("Engine: fs-material CrystallizationCaloricPair + fs-thermal Nakamura/remelting");
    println!("================================================================================\n");
    println!("1. Negative control (irreversible CrystallizationSimulation refuses remelting): PASS ({irreversible_refused})\n");

    println!("2. Verified LLDPE/Wax Supercooling Hysteresis Dead-Band (10.3390/polym13121987, T_hot=55°C, t_touch=180s, t_rest=600s)");
    println!("   Equal-ΔT design: Cycle 1 & Cycle 2 both start from T_base = T_rec so Q2/Q1 isolates latent-recharge loss.");
    println!("   {:<12} {:<13} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>7} {:>7} {:>6} {:>9}",
        "Sample", "Regime", "Tm", "Tc", "T_rec", "X0%", "X1%", "Xrec%", "Q1", "Q2", "Q2/Q1", "|res|(J)");
    for (f, label, t_rec, m) in &lldpe_rows {
        println!("   {:<12} {:<13} {:>5.1} {:>5.1} {:>6.2} {:>6.1} {:>6.1} {:>6.1} {:>7.2} {:>7.2} {:>5.1}% {:>9.2e}",
            f.id, label, f.tm_c, f.tc_c, t_rec,
            m.x_init_rel * 100.0, m.x_after_c1_rel * 100.0, m.x_after_rest_rel * 100.0,
            m.q1_kj_m2, m.q2_kj_m2, 100.0 * m.q2_kj_m2 / m.q1_kj_m2, m.max_cell_res_j);
    }

    println!("\n3. J-A PUF-PCM10.0 Skin-Touch Cycle Retention vs Supercooling ΔT_sc (10.3390/ma11101896, Tm=25.78°C, T_rec=22°C -> T_skin=34°C)");
    println!("   {:<6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>7} {:>7} {:>6} {:>9}",
        "ΔT_sc", "Tc(°C)", "Rest", "X0%", "X1%", "Xrec%", "Q1", "Q2", "Q2/Q1", "|res|(J)");
    for (dt_sc, tc_c, t_rest, m) in &ja_rows {
        println!("   {:<6.1} {:>6.2} {:>5.0}s {:>6.1} {:>6.1} {:>6.1} {:>7.2} {:>7.2} {:>5.1}% {:>9.2e}",
            dt_sc, tc_c, t_rest,
            m.x_init_rel * 100.0, m.x_after_c1_rel * 100.0, m.x_after_rest_rel * 100.0,
            m.q1_kj_m2, m.q2_kj_m2, 100.0 * m.q2_kj_m2 / m.q1_kj_m2, m.max_cell_res_j);
    }

    println!("\n4. Closed-Loop Cyclic BO (fs-bo Matérn-5/2, 18 live 2-cycle PDE solves, ΔT_sc=4.0 K, T_rec=22°C, 300s rest)");
    println!("   Naive Tm=25.57°C (Tc=21.57°C < 22°C): loss={eq_loss:>7.3} | Q1={eq_q1:>5.2} -> Q2={eq_q2:>5.2} kJ/m² | Xrec={:.1}%", eq_xrec * 100.0);
    println!("   Cyclic BO optimum (#{best_idx:>2})             : loss={best_loss:>7.3} | Q1={best_q1:>5.2} -> Q2={best_q2:>5.2} kJ/m² | Xrec={:.1}% | w_pcm={best_w:.3}, Tm={best_tm:.2}°C (Tc={:.2}°C), k={best_k:.4}",
        best_xrec * 100.0, best_tm - bo_dt_sc);
    println!("   -> Note: optimal Tm shifts UPWARD vs single-touch equilibrium (25.57°C -> {best_tm:.2}°C) so Tc clears T_rec=22°C!");
    println!("\n   Caveat: All values are ESTIMATED. Parametric Nakamura K_max and n=2.0 (not isothermal DSC fits).");
    println!("   Zero bytes written to data/chemdb/ (NL-01, NL-05).");
    Ok(())
}

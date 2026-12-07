//! Tier-B substrate & physics smoke tests for `probes/r002-tierb` (`BD-008` / `G-WK-00`).
//!
//! Exercises all three wired FrankenSim Tier-B engines + exact `fchem-elements::Rational`:
//! 1. Sharp-plateau `PcmComposite` (`dT/dH == 0.0`) + exact rational latent budget.
//! 2. Finite-rate `CrystallizationCaloricPair` + `CrystallizationSimulation` dead-band & remelting refusal.
//! 3. `FractionalZener` → `lower_to_prony` NNLS + WLF `TemperatureShift` + `ThermoMaxwell` exact ramp.
//! 4. `fs_bo::minimize` bitwise deterministic replay.
//!
//! Run from inside `probes/r002-tierb/` so Cargo loads `.cargo/config.toml` (`FRANKENSIM_DEPGRAPH_SALT`).

#![forbid(unsafe_code)]

use std::f64::consts::TAU;

use fchem_elements::Rational;
use fs_blake3::ContentHash;
use fs_bo::{BoConfig, Matern, minimize};
use fs_material::phase::composite::PcmComposite;
use fs_material::phase::crystallization::CrystallizationCaloricPair;
use fs_material::phase::{EnthalpyPhaseKnot, EquilibriumEnthalpyPhaseCurve, SolidLiquidPhase};
use fs_material::thermovisco::{HistoryIntegration, Limits, ThermalKnot, ThermoMaxwell};
use fs_material::visco::temperature::{TemperatureShift, TemperatureShiftModel};
use fs_material::visco::{FractionalZener, ViscoError, lower_to_prony};
use fs_thermal::crystallization::{CrystallizationRateKnot, TabulatedCrystallizationRate};
use fs_thermal::enthalpy::crystallization::{
    CrystallizationControls, CrystallizationMaterial, CrystallizationSimulation,
};
use fs_thermal::enthalpy::{
    Boundary, CellGeometry, CellId, DepositedCell, DepositionBudget, DepositionSimulation, Event,
    MaterialId, ThermalLaw, TimedEvent,
};

#[test]
fn pcm_composite_sharp_latent_plateau_and_rational_budget_agree() {
    let rho = 91.9_f64;
    let cp = 1620.0_f64;
    let tm_k = 273.15 + 25.34;
    let w_pcm = 0.051_f64;
    let dh_pcm = 103_389.1_f64; // 10.3390/ma11101896 Table 2 pure Micronal DS 5008 X [J/kg]

    let matrix = EquilibriumEnthalpyPhaseCurve::try_single_phase(
        ContentHash([0x11; 32]),
        SolidLiquidPhase::Solid,
        vec![
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: 0.0,
                temperature_k: 250.0,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: rho,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: cp * 150.0,
                temperature_k: 400.0,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: rho,
            },
        ],
    )
    .expect("matrix");

    let h_sol = cp * (tm_k - 250.0);
    let h_liq = h_sol + dh_pcm;
    let pcm = EquilibriumEnthalpyPhaseCurve::try_new(
        ContentHash([0x22; 32]),
        vec![
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: 0.0,
                temperature_k: 250.0,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: rho,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: h_sol,
                temperature_k: tm_k,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: rho,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: h_liq,
                temperature_k: tm_k,
                liquid_mass_fraction: 1.0,
                bulk_density_kg_m3: rho,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: h_liq + cp * (400.0 - tm_k),
                temperature_k: 400.0,
                liquid_mass_fraction: 1.0,
                bulk_density_kg_m3: rho,
            },
        ],
    )
    .expect("pcm");

    let comp = PcmComposite::try_new(&matrix, &pcm, w_pcm, 0.0).expect("composite");
    let h_mid = h_sol + 0.5 * w_pcm * dh_pcm;
    let resp = comp.response_at_specific_enthalpy(h_mid).expect("midpoint");
    assert!((resp.state.temperature_k - tm_k).abs() < 1e-12);
    assert_eq!(resp.temperature_slope_kg_k_j, 0.0);
    assert!((resp.state.pcm.liquid_mass_fraction - 0.5).abs() < 1e-12);
    assert!((resp.state.liquid_mass_fraction - 0.5 * w_pcm).abs() < 1e-12);
    assert!((comp.temperature_k(h_mid).unwrap() - tm_k).abs() < 1e-12);

    // Exact rational check via fchem-elements confirms 51/1000 * 103.3891 == 5.2728441 J/g.
    let w_rat: Rational = "51/1000".parse().unwrap();
    let dh_rat: Rational = "103.3891".parse().unwrap();
    let expected: Rational = "5.2728441".parse().unwrap();
    assert_eq!(w_rat.checked_mul(dh_rat).unwrap(), expected);
}

#[test]
fn crystallization_dead_band_blocks_growth_and_irreversible_refuses_remelt() {
    let card = ContentHash([0x33; 32]);
    let kin = ContentHash([0x44; 32]);
    let cp = 2000.0;
    let dh = 100_000.0;
    let tc_k = 311.55; // 38.4 °C (PW1 Tc)
    let tm_k = 315.85; // 42.7 °C (PW1 Tm)
    let parent = EquilibriumEnthalpyPhaseCurve::try_single_phase(
        card,
        SolidLiquidPhase::Liquid,
        vec![
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: dh,
                temperature_k: 260.0,
                liquid_mass_fraction: 1.0,
                bulk_density_kg_m3: 84.0,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: dh + cp * 120.0,
                temperature_k: 380.0,
                liquid_mass_fraction: 1.0,
                bulk_density_kg_m3: 84.0,
            },
        ],
    )
    .expect("parent");
    let crystal = EquilibriumEnthalpyPhaseCurve::try_single_phase(
        card,
        SolidLiquidPhase::Solid,
        vec![
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: 0.0,
                temperature_k: 260.0,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: 84.0,
            },
            EnthalpyPhaseKnot {
                specific_enthalpy_j_kg: cp * 120.0,
                temperature_k: 380.0,
                liquid_mass_fraction: 0.0,
                bulk_density_kg_m3: 84.0,
            },
        ],
    )
    .expect("crystal");
    let pair = CrystallizationCaloricPair::new(&parent, &crystal, [260.0, 380.0]).expect("pair");
    let rate = TabulatedCrystallizationRate::new(vec![
        CrystallizationRateKnot { temperature_k: 260.0, rate_s_inv: 0.05 },
        CrystallizationRateKnot { temperature_k: tc_k - 2.0, rate_s_inv: 0.05 },
        CrystallizationRateKnot { temperature_k: tc_k, rate_s_inv: 0.0 },
        CrystallizationRateKnot { temperature_k: 380.0, rate_s_inv: 0.0 },
    ])
    .expect("rate");
    let law = pair.law(&rate, kin, 2.0, 0.30, tm_k).expect("law");

    // Held inside (Tc, Tm) dead-band at 313.5 K -> zero crystal growth!
    let mk_sim = |t_init_k: f64| {
        let th = DepositionSimulation::new(
            vec![TimedEvent {
                time_s: 0.0,
                event: Event::Birth(DepositedCell {
                    id: CellId(0),
                    material_id: MaterialId(0),
                    body_id: 0,
                    segment_id: 0,
                    mass_kg: 0.01,
                    specific_h_j_kg: dh + cp * (t_init_k - 260.0),
                    geometry: CellGeometry {
                        start_m: [0.0; 3],
                        end_m: [0.01, 0.0, 0.0],
                        volume_m3: 0.01 / 84.0,
                        surface_area_m2: 0.01,
                    },
                    boundary: Boundary {
                        ambient_k: t_init_k,
                        htc_w_m2_k: 0.0,
                        reservoir: None,
                        source_w: 0.0,
                    },
                }),
            }],
            &[(MaterialId(0), pair.parent() as &dyn ThermalLaw)],
            DepositionBudget {
                max_cells: 4,
                max_links: 4,
                max_events: 8,
                max_substeps: 10_000,
            },
        )
        .unwrap();
        CrystallizationSimulation::new(
            th,
            &[CrystallizationMaterial {
                material_id: MaterialId(0),
                amorphous: pair.parent(),
                law: &law,
                maximum_temperature_slope: pair.maximum_temperature_slope(),
            }],
            || Ok(()),
        )
        .unwrap()
    };

    let ctrl = CrystallizationControls {
        maximum_dt_s: 0.5,
        ..CrystallizationControls::default()
    };
    let (dead, _) = mk_sim(313.5).advance_to(30.0, ctrl, || Ok(())).unwrap();
    assert_eq!(dead.states()[&CellId(0)].crystalline_mass_fraction(), 0.0);

    // Below Tc (295 K): crystallizes, then heating without equilibrium remelting refuses!
    let (mut sub, _) = mk_sim(295.0).advance_to(25.0, ctrl, || Ok(())).unwrap();
    assert!(sub.states()[&CellId(0)].crystalline_mass_fraction() > 0.10);
    sub.set_boundary(
        CellId(0),
        Boundary {
            ambient_k: 295.0,
            htc_w_m2_k: 0.0,
            reservoir: None,
            source_w: 200.0,
        },
        || Ok(()),
    )
    .unwrap();
    assert!(sub.advance_to(40.0, ctrl, || Ok(())).is_err());
}

#[test]
fn prony_lowering_wlf_shift_and_thermomaxwell_exact_ramp_close_energy() {
    let fz = FractionalZener::new(2.0e6, 2.2e9, 0.45, 5.0e-5).expect("fz");
    let lowered = lower_to_prony(&fz, 0.05, 50.0, 18, 0.08).expect("lower");
    assert!(lowered.sup_rel_err <= 0.08);
    assert!(matches!(
        lowered.modulus_checked(TAU * 500.0),
        Err(ViscoError::OutOfBand { .. })
    ));

    let wlf = TemperatureShift::new(
        TemperatureShiftModel::WilliamsLandelFerry {
            c1: 12.0,
            c2_k: 55.0,
        },
        280.15,
        [255.15, 333.15],
    )
    .expect("wlf");
    assert!((wlf.evaluate(280.15).unwrap().factor() - 1.0).abs() < 1e-15);
    assert!(wlf.evaluate(240.0).is_err());

    let tm = ThermoMaxwell::new(
        lowered.model.e_inf,
        lowered.model.terms,
        vec![
            ThermalKnot {
                temperature_k: 255.15,
                modulus_scale: 1.0,
                relaxation_scale: 1.0,
                free_strain: 0.0,
            },
            ThermalKnot {
                temperature_k: 333.15,
                modulus_scale: 1.0,
                relaxation_scale: 1.0,
                free_strain: 0.0,
            },
        ],
        Limits {
            max_strain: 0.05,
            max_strain_rate_s: 1.0,
        },
    )
    .unwrap()
    .with_history_integration(HistoryIntegration::ExactStrainRamp)
    .with_temperature_shift(wlf)
    .unwrap();

    let pt0 = tm.birth(305.15, 0.0).unwrap();
    let step = pt0.advance(305.15, 0.01, 0.5, 1e-3).unwrap();
    assert_eq!(step.energy.numerical_dissipation, 0.0);
    assert!(step.energy.dissipated >= 0.0);
    assert!(step.energy.residual.abs() < 1e-6);
}

#[test]
fn fs_bo_replays_bitwise_deterministically() {
    let cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-2.0, 2.0),
        hyper_starts: 2,
        acq_starts: 2,
        acq_evals: 20,
        q: 1,
        mc_samples: 1,
        seed: 42,
    };
    let obj = |x: &[f64]| (x[0] - 0.37).powi(2) + (x[1] - 0.63).powi(2);
    let r1 = minimize(&mut |x| obj(x), 2, 4, 3, &cfg);
    let r2 = minimize(&mut |x| obj(x), 2, 4, 3, &cfg);
    assert_eq!(r1.x, r2.x);
    assert_eq!(r1.y, r2.y);
    assert_eq!(r1.best_trace, r2.best_trace);
    assert!(r1.best_trace.last().unwrap() <= &r1.best_trace[0]);
}

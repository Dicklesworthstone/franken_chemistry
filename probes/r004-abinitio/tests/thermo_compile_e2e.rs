#![forbid(unsafe_code)]
//! `FW-54.09` — Signature end-to-end pure-Rust *ab initio* RRHO/quasi-RRHO -> NASA-9 +
//! Eyring TST Arrhenius -> live `fs-thermochem` + `fs-gas::IsochoricReactor` verification.
//!
//! Covers:
//! 1. Unit & planted-negative checks: automated `SO(3)` rotational symmetry number `σ`
//!    (`H2..C6H6` + `HD` isotopologue), monatomic `2.5 R` + `F(²P)` fine-structure multiplet,
//!    `1 bar` vs `1 atm` exact `R ln(1.01325)` offset, thermodynamic `dH/dT == C_p == T dS/dT`
//!    consistency for PureRRHO & Grimme (2012) quasi-RRHO, `ν = 0.5 cm^-1` and `1e-300 cm^-1`
//!    quasi-RRHO finiteness vs PureRRHO blow-up, homonuclear reference `ΔH_f°(298) ≈ 0` on
//!    `H2/O2/N2/F2/Cl2`, arbitrary atomic offset cancellation `< 1e-12`, 2-region `NASA-9` `C¹`
//!    seam `< 1e-10` with `c_v > 0`, `NL-01` refusal (`FCHEM-CLM-RUN-DERIVED-ANCHOR` + real
//!    `fchem_packs::lint::check_role_class` -> `FCHEM-DATA-ROLE-DESTINATION`), Wigner `u >= 2`
//!    validity warning, and schema/input validation refusals.
//! 2. Live 5-reaction SMILES -> 3-D (`embed_smiles`) -> KS-DFT (`r004-abinitio`) -> TS (`P-RFO` /
//!    `CI-NEB`) -> Eckart Hessian -> RRHO/Grimme -> `Nasa9StandardStateModelV1` + `ArrheniusRateV1`
//!    -> live `fs_gas::chemistry::IsochoricReactor` (`Sdirk2`) & `IdealGasEquilibriumV1`:
//!    - (1) `HCN <=> HNC` (blind `IDPP + CI-NEB + P-RFO` from SMILES, long-time adiabatic reactor
//!      matching `exp(-ΔG°/RT)` and `IdealGasEquilibriumV1` to `< 1e-6` with `ΔS_total > 0`),
//!    - (2) `H2 + F <=> H + HF` (`UKS-PBE0/def2-SVP`),
//!    - (3) `F- + CH3Cl <=> CH3F + Cl-` (`6-31+G*` cart, `PBE` & `PBE0` side-by-side + charged
//!      adiabatic reactor + `Na+` electroneutral equilibrium),
//!    - (4) `HCOOH` competing dehydration (`CO + H2O`) vs dehydrogenation (`CO2 + H2`) selectivity
//!      sweep across `T ∈ {700, 900, 1100, 1400} K`,
//!    - (5) `H2 + CO2 <=> H2O + CO` (emergent 2-step RWGS via `HCOOH` intermediate, honest MAE vs
//!      pinned `gri30::cantera_gri30`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use fchem_claim::origin::OriginClass;
use fchem_packs::lint::check_role_class;
use fchem_packs::pack::PackRole;
use fs_gas::chemistry::{IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor};
use fs_qty::{Amount, Pressure, Temperature, Time, Volume};
use fs_thermochem::equilibrium::composition::{EquilibriumSolveV1, IdealGasEquilibriumV1};
use fs_thermochem::kinetics::gri30::{Gri30Calorics, cantera_gri30};
use fs_thermochem::kinetics::{ElementaryReactionV1, IdealGasKineticsV1};
use fs_thermochem::{
    ChargeVector, ElementId, ElementalMatrix, ReactionId, SpeciesId,
    UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K,
};
use r004_abinitio::basis::{BasisName, build_molecular_basis};
use r004_abinitio::dft::{
    DftConfig, GridPreset, XcFunctional, build_molecular_grid, run_dft_with_uks_guess,
};
use r004_abinitio::geom3d::{EmbedConfig, Geometry3d, LengthUnit, embed_smiles};
use r004_abinitio::grad::{
    AtomIsotope, OptConfig, QmEngineSpec, QuantumMethodSpec, analyze_harmonic_hessian,
    compute_cartesian_hessian_fd, compute_dft_gradient_with_d3, optimize_geometry_qm,
    resolve_isotope_masses_da,
};
use r004_abinitio::integrals::{EriEngine, compute_1e_integrals};
use r004_abinitio::scf::ScfError;
use r004_abinitio::neb::{
    CiNebConfig, IdppConfig, PrfoConfig, generate_idpp_band, qm_eval_fn, refine_ts_prfo_nd,
    run_ci_neb_nd,
};
use r004_abinitio::thermo_compile::{
    CompileSpeciesOpts, CompiledNasa9Species, CompiledTstRate, QuasiRrhoMode, RrhoSpeciesInput,
    STANDARD_PRESSURE_1ATM_PA, STANDARD_PRESSURE_1BAR_PA, STANDARD_TEMP_298K, TstFitOpts,
    codata_atomic_ref, compile_eyring_tst_rate, compile_species_nasa9, curtiss_dhf_298_kj_mol,
    detect_rotational_symmetry_number, elemental_counts, eval_eyring_tst_si, eval_rrho_point,
};
use r004_abinitio::units::{HARTREE_TO_KJ_MOL, R_GAS};
use r004_abinitio::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

fn dft_spec(
    basis: BasisName,
    ang: AngularConvention,
    func: XcFunctional,
    (charge, spin_2s): (i32, u32),
    preset: GridPreset,
    n_threads: usize,
    beta_window_eh: f64,
) -> QmEngineSpec {
    let mut cfg = if spin_2s > 0 {
        let mut u = DftConfig::uks(func, charge, spin_2s);
        u.uks_beta_hole_window_eh = beta_window_eh;
        u
    } else {
        DftConfig::rks(func, charge)
    }
    .with_grid_preset(preset);
    cfg.conv_energy_eh = if spin_2s > 0 { 1.0e-11 } else { 1.0e-12 };
    cfg.conv_diis_rms = if spin_2s > 0 { 1.0e-8 } else { 1.0e-10 };
    cfg.max_iter = 180;
    cfg.n_threads = n_threads;
    let mut spec = QmEngineSpec::new(basis, QuantumMethodSpec::Dft(cfg));
    spec.angular_override = Some(ang);
    spec
}

fn masses_for_z(zs: &[u8]) -> Vec<f64> {
    let isos: Vec<AtomIsotope> = zs.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    resolve_isotope_masses_da(&isos)
        .expect("pinned AME2020 masses")
        .into_iter()
        .map(|m| m.mass_da)
        .collect()
}

fn opt_and_rrho(
    label: &str,
    geom: &Geometry3d,
    spec: &QmEngineSpec,
    electronic_levels: Option<Vec<(u32, f64)>>,
) -> RrhoSpeciesInput {
    let zs = &geom.atomic_numbers;
    let isos: Vec<AtomIsotope> = zs.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let resolved = resolve_isotope_masses_da(&isos).expect("masses");
    let masses: Vec<f64> = resolved.iter().map(|m| m.mass_da).collect();
    if zs.len() == 1 {
        let (e, _) = qm_eval_fn(zs, &geom.coords_bohr, spec)
            .unwrap_or_else(|err| panic!("single-point atom '{label}' failed: {err}"));
        return RrhoSpeciesInput {
            label: label.to_owned(),
            atomic_numbers: zs.clone(),
            masses_da: masses,
            coords_bohr: geom.coords_bohr.clone(),
            charge: geom.charge,
            spin_2s: geom.spin_2s,
            e_elec_eh: e,
            frequencies_cm_inv: Vec::new(),
            sigma_rot: 1,
            electronic_levels,
        };
    }
    let opt_cfg = OptConfig {
        max_steps: 60,
        max_grad_tol: 4.0e-5,
        rms_grad_tol: 2.0e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: true,
        ..OptConfig::default()
    };
    let atoms: Vec<(u8, [f64; 3])> = zs
        .iter()
        .copied()
        .zip(geom.coords_bohr.iter().copied())
        .collect();
    let opt = optimize_geometry_qm(&atoms, spec, &opt_cfg)
        .unwrap_or_else(|err| panic!("opt minimum '{label}' failed: {err}"));
    let hess = compute_cartesian_hessian_fd(&opt.final_coords_bohr, 5.0e-3, |c| {
        Ok(qm_eval_fn(zs, c, spec)?.1)
    })
    .unwrap_or_else(|err| panic!("hessian minimum '{label}' failed: {err}"));
    let harm = analyze_harmonic_hessian(&opt.final_coords_bohr, &resolved, &hess, -50.0)
        .unwrap_or_else(|err| panic!("harmonic minimum '{label}' failed: {err}"));
    assert_eq!(
        harm.n_imaginary, 0,
        "minimum '{label}' has unexpected imaginary mode(s): {:?}",
        harm.frequencies_cm_inv
    );
    let sigma = detect_rotational_symmetry_number(zs, &masses, &opt.final_coords_bohr, 0.02)
        .expect("symmetry number");
    eprintln!(
        "E2E_OPT_DONE label={label} E={:.8} sigma={sigma} n_freq={}",
        opt.final_energy_eh,
        harm.frequencies_cm_inv.len()
    );
    RrhoSpeciesInput {
        label: label.to_owned(),
        atomic_numbers: zs.clone(),
        masses_da: masses,
        coords_bohr: opt.final_coords_bohr,
        charge: geom.charge,
        spin_2s: geom.spin_2s,
        e_elec_eh: opt.final_energy_eh,
        frequencies_cm_inv: harm.frequencies_cm_inv,
        sigma_rot: sigma,
        electronic_levels,
    }
}

fn refine_ts_and_rrho(
    label: &str,
    zs: &[u8],
    init_coords: &[[f64; 3]],
    init_tangent: Option<&[f64]>,
    (charge, spin_2s): (i32, u32),
    spec: &QmEngineSpec,
    max_steps: usize,
) -> (RrhoSpeciesInput, f64, f64) {
    let flat: Vec<f64> = init_coords.iter().flat_map(|c| *c).collect();
    struct DensityPair {
        pa: Vec<f64>,
        pb: Vec<f64>,
    }
    struct WarmGrad {
        e: f64,
        g: Vec<[f64; 3]>,
        dens: DensityPair,
    }
    let eval_warm_opt = |c: &[[f64; 3]],
                         cfg: &DftConfig,
                         guess: Option<&DensityPair>|
     -> Result<WarmGrad, ScfError> {
        let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(c.iter().copied()).collect();
        let basis = build_molecular_basis(spec.basis, spec.angular_override, &atoms).map_err(|e| {
            ScfError {
                code: e.code,
                message: e.message,
                remediation: e.remediation,
            }
        })?;
        let one_e = compute_1e_integrals(&basis, &atoms, cfg.dipole_origin_bohr)?;
        let eri = EriEngine::build(&basis, cfg.eri_config)?;
        let grid =
            build_molecular_grid(&atoms, cfg.grid_preset, cfg.radial_scheme, cfg.grid_prune_tol)?;
        let dft = match guess {
            Some(g) => run_dft_with_uks_guess(
                &basis,
                &atoms,
                &one_e,
                &eri,
                &grid,
                cfg,
                Some((&g.pa, &g.pb)),
            )
            .or_else(|_| run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, cfg, None))?,
            None => run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, cfg, None)?,
        };
        let gr = compute_dft_gradient_with_d3(
            &basis,
            &atoms,
            &one_e,
            &grid,
            &dft,
            cfg,
            spec.custom_d3bj_table.as_ref(),
            &spec.grad_options,
        )?;
        Ok(WarmGrad {
            e: dft.total_energy_eh,
            g: gr.total,
            dens: DensityPair {
                pa: dft.p_alpha,
                pb: dft.p_beta,
            },
        })
    };
    let uks_cache: std::cell::RefCell<Option<DensityPair>> = std::cell::RefCell::new(None);
    let prfo = refine_ts_prfo_nd(
        &flat,
        init_tangent,
        &PrfoConfig {
            grad_tol: 8.0e-5,
            rms_tol: 4.0e-5,
            max_steps,
            trust_radius: 0.14,
            hess_refresh_every: if spin_2s > 0 { 5 } else { 8 },
            ..PrfoConfig::default()
        },
        |x| {
            let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
            if spin_2s > 0
                && let QuantumMethodSpec::Dft(cfg) = spec.method
            {
                let res = {
                    let guard = uks_cache.borrow();
                    eval_warm_opt(&cs, &cfg, guard.as_ref())?
                };
                *uks_cache.borrow_mut() = Some(res.dens);
                return Ok((res.e, res.g.iter().flat_map(|v| *v).collect()));
            }
            let (e, g) = qm_eval_fn(zs, &cs, spec)?;
            Ok((e, g.iter().flat_map(|v| *v).collect()))
        },
    )
    .unwrap_or_else(|err| panic!("P-RFO TS '{label}' failed: {err}"));
    assert!(
        prfo.converged,
        "TS '{label}' P-RFO did not converge: max|g|={:.3e}",
        prfo.max_abs_grad
    );
    let ts_coords: Vec<[f64; 3]> = prfo.coords.as_chunks::<3>().0.to_vec();
    let isos: Vec<AtomIsotope> = zs.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let resolved = resolve_isotope_masses_da(&isos).expect("masses");
    let masses: Vec<f64> = resolved.iter().map(|m| m.mass_da).collect();
    let hess = if spin_2s > 0
        && let QuantumMethodSpec::Dft(cfg) = spec.method
    {
        let ts_ref = eval_warm_opt(&ts_coords, &cfg, None)
            .unwrap_or_else(|err| panic!("TS ref density '{label}' failed: {err}"));
        compute_cartesian_hessian_fd(&ts_coords, 5.0e-3, |c| {
            Ok(eval_warm_opt(c, &cfg, Some(&ts_ref.dens))?.g)
        })
    } else {
        compute_cartesian_hessian_fd(&ts_coords, 5.0e-3, |c| Ok(qm_eval_fn(zs, c, spec)?.1))
    }
    .unwrap_or_else(|err| panic!("hessian TS '{label}' failed: {err}"));
    let harm = analyze_harmonic_hessian(&ts_coords, &resolved, &hess, -50.0)
        .unwrap_or_else(|err| panic!("harmonic TS '{label}' failed: {err}"));
    assert_eq!(
        harm.n_imaginary, 1,
        "TS '{label}' must have exact 1 imag mode, got {} ({:?})",
        harm.n_imaginary, harm.frequencies_cm_inv
    );
    let imag = harm.frequencies_cm_inv[0];
    assert!(imag < -50.0, "TS '{label}' imag too shallow: {imag}");
    eprintln!(
        "E2E_TS_DONE label={label} steps={} E={:.8} imag={imag:.2} gmax={:.2e}",
        prfo.iterations, prfo.energy, prfo.max_abs_grad
    );
    let sigma = detect_rotational_symmetry_number(zs, &masses, &ts_coords, 0.02)
        .expect("TS symmetry number");
    let sp = RrhoSpeciesInput {
        label: label.to_owned(),
        atomic_numbers: zs.to_vec(),
        masses_da: masses,
        coords_bohr: ts_coords,
        charge,
        spin_2s,
        e_elec_eh: prfo.energy,
        frequencies_cm_inv: harm.frequencies_cm_inv,
        sigma_rot: sigma,
        electronic_levels: None,
    };
    (sp, imag, prfo.max_abs_grad)
}

fn build_eq_bank(
    entries: &[(&CompiledNasa9Species, &[u8])],
) -> IdealGasEquilibriumV1 {
    let mut elem_set = std::collections::BTreeSet::new();
    for &(_, zs) in entries {
        for sym in elemental_counts(zs).into_keys() {
            elem_set.insert(sym);
        }
    }
    let elems: Vec<&'static str> = elem_set.into_iter().collect();
    let elem_ids: Vec<ElementId> = elems
        .iter()
        .map(|s| ElementId::new(*s).expect("element id"))
        .collect();
    let sp_ids: Vec<SpeciesId> = entries
        .iter()
        .map(|(c, _)| c.model.species().clone())
        .collect();
    let mut rows = vec![vec![0i128; entries.len()]; elems.len()];
    for (col, &(_, zs)) in entries.iter().enumerate() {
        let cnts = elemental_counts(zs);
        for (row, &sym) in elems.iter().enumerate() {
            rows[row][col] = i128::from(*cnts.get(sym).unwrap_or(&0));
        }
    }
    let charges: Vec<i128> = entries.iter().map(|(c, _)| i128::from(c.charge)).collect();
    let models: Vec<_> = entries.iter().map(|(c, _)| c.model.clone()).collect();
    IdealGasEquilibriumV1::new(
        ElementalMatrix::new(elem_ids, sp_ids.clone(), rows).expect("ElementalMatrix"),
        ChargeVector::new(sp_ids, charges).expect("ChargeVector"),
        models,
    )
    .expect("IdealGasEquilibriumV1")
}

fn default_reactor_ctrl(n_tot: f64, t_max_s: f64) -> IsochoricKineticsSolve {
    IsochoricKineticsSolve {
        method: IsochoricKineticsMethod::Sdirk2,
        minimum_temperature_k: 200.0,
        maximum_temperature_k: 3000.0,
        energy_tolerance_j: (n_tot * 2.5e5 * 1.0e-10).max(1.0e-12),
        relative_tolerance: 1.0e-9,
        absolute_amount_tolerance_mol: (n_tot * 1.0e-13).max(1.0e-22),
        entropy_tolerance_j_k: (n_tot * 100.0 * 1.0e-8).max(1.0e-10),
        relative_conservation_tolerance: 1.0e-11,
        initial_step_s: (t_max_s * 1.0e-12).clamp(1.0e-18, 1.0e-5),
        maximum_step_s: (t_max_s * 0.25).max(1.0e-9),
        minimum_step_s: 1.0e-24,
        maximum_steps: 80_000,
        maximum_newton_iterations: 48,
        maximum_backtracks: 48,
        maximum_temperature_iterations: 96,
    }
}

fn sp_amount_in(mech: &IdealGasKineticsV1, amts: &[Amount], name: &str) -> f64 {
    mech.thermodynamics()
        .models()
        .iter()
        .zip(amts.iter())
        .find(|(m, _)| m.species().as_str() == name)
        .map(|(_, v)| v.value())
        .unwrap_or_else(|| panic!("missing species '{name}'"))
}

fn atomic_energies_for(
    zs: &[u8],
    basis: BasisName,
    ang: AngularConvention,
    func: XcFunctional,
    n_threads: usize,
) -> BTreeMap<u8, f64> {
    let mut map = BTreeMap::new();
    for &z in zs {
        let spin_2s = match z {
            1 | 9 | 17 | 11 => 1,
            6 | 8 | 16 => 2,
            7 | 15 => 3,
            2 | 10 | 18 => 0,
            _ => panic!("unsupported isolated atom Z={z}"),
        };
        let spec = dft_spec(basis, ang, func, (0, spin_2s), GridPreset::Medium, n_threads, 0.0);
        let (e, _) = qm_eval_fn(&[z], &[[0.0, 0.0, 0.0]], &spec)
            .unwrap_or_else(|err| panic!("isolated atom Z={z} failed: {err}"));
        map.insert(z, e);
    }
    map
}

#[test]
fn fw54_09_unit_symmetry_rrho_datum_nasa9_tst_and_nl01() {
    // 1. Automated SO(3) rotational symmetry number detector across all canonical point groups!
    assert_eq!(
        detect_rotational_symmetry_number(&[1, 1], &[1.0078, 1.0078], &[[0.0, 0.0, -0.7], [0.0, 0.0, 0.7]], 0.02).unwrap(),
        2, "H2 (D_inf_h)"
    );
    assert_eq!(
        detect_rotational_symmetry_number(&[1, 1], &[1.007825, 2.014102], &[[0.0, 0.0, -0.7], [0.0, 0.0, 0.7]], 0.02).unwrap(),
        1, "HD isotopologue (C_inf_v)"
    );
    assert_eq!(
        detect_rotational_symmetry_number(&[1, 9], &[1.0078, 18.998], &[[0.0, 0.0, 0.0], [0.0, 0.0, 1.73]], 0.02).unwrap(),
        1, "HF (C_inf_v)"
    );
    assert_eq!(
        detect_rotational_symmetry_number(&[8, 1, 1], &[15.995, 1.0078, 1.0078], &[[0.0, 0.0, 0.0], [1.43, 0.0, 1.11], [-1.43, 0.0, 1.11]], 0.02).unwrap(),
        2, "H2O (C_2v)"
    );
    assert_eq!(
        detect_rotational_symmetry_number(&[6, 8, 8], &[12.0, 15.995, 15.995], &[[0.0, 0.0, 0.0], [0.0, 0.0, 2.20], [0.0, 0.0, -2.20]], 0.02).unwrap(),
        2, "CO2 (D_inf_h)"
    );
    let s3 = 3.0_f64.sqrt() * 0.5;
    assert_eq!(
        detect_rotational_symmetry_number(
            &[7, 1, 1, 1],
            &[14.003, 1.0078, 1.0078, 1.0078],
            &[[0.0, 0.0, 0.65], [1.77, 0.0, 0.0], [-0.885, 1.77 * s3, 0.0], [-0.885, -1.77 * s3, 0.0]],
            0.02
        ).unwrap(),
        3, "NH3 (C_3v)"
    );
    let t = 1.18_f64;
    assert_eq!(
        detect_rotational_symmetry_number(
            &[6, 1, 1, 1, 1],
            &[12.0, 1.0078, 1.0078, 1.0078, 1.0078],
            &[[0.0, 0.0, 0.0], [t, t, t], [t, -t, -t], [-t, t, -t], [-t, -t, t]],
            0.02
        ).unwrap(),
        12, "CH4 (T_d)"
    );
    // Slightly DFT-noisy CH4 (0.002 Bohr jitter) must still yield sigma = 12.
    assert_eq!(
        detect_rotational_symmetry_number(
            &[6, 1, 1, 1, 1],
            &[12.0, 1.0078, 1.0078, 1.0078, 1.0078],
            &[[0.001, 0.0, 0.0], [t + 0.001, t, t], [t, -t - 0.001, -t], [-t, t, -t], [-t, -t, t + 0.001]],
            0.02
        ).unwrap(),
        12, "noisy CH4 (T_d)"
    );
    // Noisy CH4 near tolerance boundary (0.018 Bohr jitter on one H) must NEVER emit a
    // mathematically impossible non-subgroup order (e.g. 6 inside A_4)!
    let sig_edge = detect_rotational_symmetry_number(
        &[6, 1, 1, 1, 1],
        &[12.0, 1.0078, 1.0078, 1.0078, 1.0078],
        &[[0.0, 0.0, 0.0], [t + 0.018, t, t], [t, -t, -t], [-t, t, -t], [-t, -t, t]],
        0.02,
    )
    .unwrap();
    assert!(
        [1u32, 2, 3, 4, 12].contains(&sig_edge),
        "CH4 subgroup order must divide |A_4|=12 (never 6!), got {sig_edge}"
    );
    assert_eq!(
        detect_rotational_symmetry_number(
            &[6, 6, 1, 1, 1, 1],
            &[12.0, 12.0, 1.0078, 1.0078, 1.0078, 1.0078],
            &[[0.0, 0.0, -1.26], [0.0, 0.0, 1.26], [1.75, 0.0, -2.32], [-1.75, 0.0, -2.32], [1.75, 0.0, 2.32], [-1.75, 0.0, 2.32]],
            0.02
        ).unwrap(),
        4, "C2H4 (D_2h)"
    );
    let mut bz_z = Vec::with_capacity(12);
    let mut bz_m = Vec::with_capacity(12);
    let mut bz_r = Vec::with_capacity(12);
    for k in 0..6 {
        let a = std::f64::consts::PI * (k as f64) / 3.0;
        bz_z.push(6);
        bz_m.push(12.0);
        bz_r.push([2.63 * a.cos(), 2.63 * a.sin(), 0.0]);
        bz_z.push(1);
        bz_m.push(1.0078);
        bz_r.push([4.68 * a.cos(), 4.68 * a.sin(), 0.0]);
    }
    assert_eq!(
        detect_rotational_symmetry_number(&bz_z, &bz_m, &bz_r, 0.02).unwrap(),
        12, "C6H6 (D_6h)"
    );

    // 2. Monatomic ideal-gas exact 2.5 R + open-shell F(2P) fine-structure multiplet.
    let he = RrhoSpeciesInput {
        label: "He".to_owned(),
        atomic_numbers: vec![2],
        masses_da: vec![4.002_602],
        coords_bohr: vec![[0.0, 0.0, 0.0]],
        charge: 0,
        spin_2s: 0,
        e_elec_eh: -2.9,
        frequencies_cm_inv: vec![],
        sigma_rot: 1,
        electronic_levels: None,
    };
    let p_he = eval_rrho_point(&he, STANDARD_TEMP_298K, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    assert!((p_he.cp_j_mol_k - 2.5 * R_GAS).abs() < 1.0e-13);
    assert!((p_he.h_thermal_0_to_t_kj_mol - 2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0).abs() < 1.0e-13);

    let f_spin = RrhoSpeciesInput {
        label: "F_spin".to_owned(),
        atomic_numbers: vec![9],
        masses_da: vec![18.998_403],
        coords_bohr: vec![[0.0, 0.0, 0.0]],
        charge: 0,
        spin_2s: 1,
        e_elec_eh: -99.6,
        frequencies_cm_inv: vec![],
        sigma_rot: 1,
        electronic_levels: None,
    };
    let f_so = RrhoSpeciesInput {
        electronic_levels: Some(codata_atomic_ref(9).unwrap().fine_structure_levels.to_vec()),
        ..f_spin.clone()
    };
    let pf_spin = eval_rrho_point(&f_spin, STANDARD_TEMP_298K, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    let pf_so = eval_rrho_point(&f_so, STANDARD_TEMP_298K, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    assert!((pf_so.s_total_j_mol_k - pf_spin.s_total_j_mol_k - 7.411).abs() < 0.05);
    assert!(pf_so.cp_j_mol_k > 2.5 * R_GAS + 1.0, "F(2P) 404 cm^-1 Schottky Cp hump expected");
    // Monatomic F with apply_spin_orbit=true must cancel ΔE_SO consistently to exact 77.275 kJ/mol!
    let f_amap = BTreeMap::from([(9u8, -99.6)]);
    let f_datum = curtiss_dhf_298_kj_mol(&[9], 0, -99.6, &pf_so, &f_amap, true).unwrap();
    assert!((f_datum.dhf_0k_kj_mol - 77.275).abs() < 1.0e-12);
    // JANAF thermal-electron increment check for F- (charge = -1): shifts by -2.5 * R * 298.15 / 1000!
    let fm_datum = curtiss_dhf_298_kj_mol(&[9], -1, -99.6, &pf_spin, &f_amap, false).unwrap();
    let f0_datum = curtiss_dhf_298_kj_mol(&[9], 0, -99.6, &pf_spin, &f_amap, false).unwrap();
    let expected_el = -2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0;
    assert!((fm_datum.dhf_298k_kj_mol - f0_datum.dhf_298k_kj_mol - expected_el).abs() < 1.0e-12);
    // Invalid Grimme2012 params must be rejected even on monatomic He (no vibrational modes)!
    assert_eq!(
        eval_rrho_point(
            &he,
            298.15,
            STANDARD_PRESSURE_1BAR_PA,
            QuasiRrhoMode::Grimme2012 { omega_0_cm_inv: f64::NAN, b_av_kg_m2: -1.0 },
        )
        .unwrap_err()
        .code,
        "FCHEM-RUNG-OUT-OF-DOMAIN"
    );

    // 3. Exact 1 bar vs 1 atm pressure offset: S(1 bar) - S(1 atm) == R ln(1.01325).
    let p_1bar = eval_rrho_point(&he, STANDARD_TEMP_298K, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    let p_1atm = eval_rrho_point(&he, STANDARD_TEMP_298K, STANDARD_PRESSURE_1ATM_PA, QuasiRrhoMode::PureRrho).unwrap();
    let expected_ds = R_GAS * (STANDARD_PRESSURE_1ATM_PA / STANDARD_PRESSURE_1BAR_PA).ln();
    assert!((p_1bar.s_total_j_mol_k - p_1atm.s_total_j_mol_k - expected_ds).abs() < 1.0e-12);
    assert!(
        ((p_1bar.g_corr_kj_mol - p_1atm.g_corr_kj_mol) + STANDARD_TEMP_298K * expected_ds / 1_000.0).abs()
            < 1.0e-12
    );

    // 4. Thermodynamic consistency dH/dT == C_p == T * dS/dT for BOTH PureRrho and Grimme2012!
    let floppy = RrhoSpeciesInput {
        label: "floppy_h2o".to_owned(),
        atomic_numbers: vec![8, 1, 1],
        masses_da: vec![15.994_915, 1.007_825, 1.007_825],
        coords_bohr: vec![[0.0, 0.0, 0.0], [1.43, 0.0, 1.11], [-1.43, 0.0, 1.11]],
        charge: 0,
        spin_2s: 0,
        e_elec_eh: -76.3,
        frequencies_cm_inv: vec![35.0, 1595.0, 3756.0],
        sigma_rot: 2,
        electronic_levels: None,
    };
    for mode in [QuasiRrhoMode::PureRrho, QuasiRrhoMode::default()] {
        for &temp in &[250.0, 298.15, 600.0, 1200.0, 2200.0] {
            let dt = 1.0e-3 * temp;
            let pm = eval_rrho_point(&floppy, temp - dt, STANDARD_PRESSURE_1BAR_PA, mode).unwrap();
            let p0 = eval_rrho_point(&floppy, temp, STANDARD_PRESSURE_1BAR_PA, mode).unwrap();
            let pp = eval_rrho_point(&floppy, temp + dt, STANDARD_PRESSURE_1BAR_PA, mode).unwrap();
            let dh_dt = (pp.h_thermal_0_to_t_kj_mol - pm.h_thermal_0_to_t_kj_mol) * 1_000.0 / (2.0 * dt);
            let t_ds_dt = temp * (pp.s_total_j_mol_k - pm.s_total_j_mol_k) / (2.0 * dt);
            assert!((dh_dt - p0.cp_j_mol_k).abs() < 1.0e-4, "dH/dT drift at T={temp} ({mode:?})");
            assert!((t_ds_dt - p0.cp_j_mol_k).abs() < 1.0e-4, "T dS/dT drift at T={temp} ({mode:?})");
        }
    }

    // 5. Planted negative: ultra-low ν = 0.5 cm^-1 & 1e-300 cm^-1 quasi-RRHO stays finite!
    let low_mode = RrhoSpeciesInput {
        frequencies_cm_inv: vec![0.5, 1600.0, 3700.0],
        ..floppy.clone()
    };
    let pl_pure = eval_rrho_point(&low_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    let pl_grimme = eval_rrho_point(&low_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::default()).unwrap();
    assert!(pl_pure.s_vib_j_mol_k > 55.0, "pure RRHO must inflate for 0.5 cm^-1");
    assert!(pl_grimme.s_vib_j_mol_k.is_finite() && pl_grimme.s_vib_j_mol_k < pl_pure.s_vib_j_mol_k - 15.0);

    let tiny_mode = RrhoSpeciesInput {
        frequencies_cm_inv: vec![1.0e-300],
        ..floppy.clone()
    };
    let pt_grimme = eval_rrho_point(&tiny_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::default()).unwrap();
    assert!(
        pt_grimme.s_total_j_mol_k.is_finite()
            && pt_grimme.s_vib_j_mol_k < 100.0
            && pt_grimme.cp_j_mol_k.is_finite()
    );
    let pt_pure = eval_rrho_point(&tiny_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
    assert!(
        pt_pure.s_vib_j_mol_k > 5_000.0,
        "pure RRHO must blow up logarithmically at 1e-300 cm^-1, got {}",
        pt_pure.s_vib_j_mol_k
    );
    // Smallest positive subnormal f64 underflows x = theta_v / T to 0.0 -> PureRrho refuses
    // FCHEM-NUM-NONFINITE while Grimme2012 remains cleanly bounded via w = 0 free-rotor limit!
    let subnormal_mode = RrhoSpeciesInput {
        frequencies_cm_inv: vec![f64::from_bits(1)],
        ..floppy
    };
    let ps_grimme =
        eval_rrho_point(&subnormal_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::default()).unwrap();
    assert!(ps_grimme.s_total_j_mol_k.is_finite() && ps_grimme.cp_j_mol_k.is_finite());
    assert_eq!(
        eval_rrho_point(&subnormal_mode, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho)
            .unwrap_err()
            .code,
        "FCHEM-NUM-NONFINITE"
    );

    // 6. Experimental-atomization ΔH_f°(298.15 K) ≈ 0 check on all 5 homonuclear diatomic elements!
    let elem_diatoms: &[(u8, &str, f64, f64, u32, f64)] = &[
        (1, "H2", 1.401, 4401.2, 0, 1.007_825),
        (8, "O2", 2.282, 1580.2, 2, 15.994_915),
        (7, "N2", 2.074, 2358.6, 0, 14.003_074),
        (9, "F2", 2.668, 916.6, 0, 18.998_403),
        (17, "Cl2", 3.757, 559.7, 0, 34.968_853),
    ];
    for &(z, sym, r_bohr, nu, s2, m) in elem_diatoms {
        let cref = codata_atomic_ref(z).unwrap();
        let d0_kj = 2.0 * cref.dhf_0k_kj_mol; // exact experimental 0 K dissociation energy!
        let mut amap = BTreeMap::new();
        amap.insert(z, -10.0);
        let dummy = RrhoSpeciesInput {
            label: sym.to_owned(),
            atomic_numbers: vec![z, z],
            masses_da: vec![m, m],
            coords_bohr: vec![[0.0, 0.0, 0.0], [0.0, 0.0, r_bohr]],
            charge: 0,
            spin_2s: s2,
            e_elec_eh: 0.0,
            frequencies_cm_inv: vec![nu],
            sigma_rot: 2,
            electronic_levels: None,
        };
        let p0 = eval_rrho_point(&dummy, STANDARD_TEMP_298K, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap();
        // Set E_elec so TAE_0 = 2*E_atom - (E_elec + ZPE) == d0_kj exactly.
        let e_elec = 2.0 * (-10.0) - (d0_kj + p0.zpe_kj_mol) / HARTREE_TO_KJ_MOL;
        let rec = curtiss_dhf_298_kj_mol(&[z, z], 0, e_elec, &p0, &amap, false).unwrap();
        assert!(
            rec.dhf_298k_kj_mol.abs() < 0.25,
            "reference element {sym} ΔH_f°(298.15 K) = {:.4} kJ/mol (expected ~0)",
            rec.dhf_298k_kj_mol
        );
    }

    // 7. Arbitrary atomic reference energy shift cancels to < 1e-12 kJ/mol in ΔH_rxn!
    let mut ea_base = BTreeMap::from([(1u8, -0.5), (6, -37.8), (7, -54.5), (8, -75.0)]);
    let h2o_sp = RrhoSpeciesInput {
        label: "H2O".to_owned(),
        atomic_numbers: vec![8, 1, 1],
        masses_da: masses_for_z(&[8, 1, 1]),
        coords_bohr: vec![[0.0, 0.0, 0.0], [1.43, 0.0, 1.11], [-1.43, 0.0, 1.11]],
        charge: 0,
        spin_2s: 0,
        e_elec_eh: -76.34,
        frequencies_cm_inv: vec![1595.0, 3657.0, 3756.0],
        sigma_rot: 2,
        electronic_levels: None,
    };
    let hcn_sp = RrhoSpeciesInput {
        label: "HCN".to_owned(),
        atomic_numbers: vec![1, 6, 7],
        masses_da: masses_for_z(&[1, 6, 7]),
        coords_bohr: vec![[0.0, 0.0, -2.04], [0.0, 0.0, 0.0], [0.0, 0.0, 2.20]],
        charge: 0,
        spin_2s: 0,
        e_elec_eh: -93.24,
        frequencies_cm_inv: vec![712.0, 712.0, 2097.0, 3311.0],
        sigma_rot: 1,
        electronic_levels: None,
    };
    let hnc_sp = RrhoSpeciesInput {
        label: "HNC".to_owned(),
        e_elec_eh: -93.216,
        frequencies_cm_inv: vec![477.0, 477.0, 2029.0, 3653.0],
        ..hcn_sp.clone()
    };
    let opts = CompileSpeciesOpts::standard_1bar("rks-pbe", "def2-svp", "Medium");
    let c_hcn_1 = compile_species_nasa9("HCN", &hcn_sp, &ea_base, opts).unwrap();
    let c_hnc_1 = compile_species_nasa9("HNC", &hnc_sp, &ea_base, opts).unwrap();
    assert!(c_hcn_1.seam_err_cp_over_r < 1.0e-10);
    assert!(c_hcn_1.seam_err_h_over_rt < 1.0e-10);
    assert!(c_hcn_1.seam_err_s_over_r < 1.0e-10);
    assert!(c_hcn_1.min_cv_j_mol_k > 0.0);
    assert_eq!(c_hcn_1.epistemic, EpistemicColor::Estimated);
    assert!(!c_hcn_1.admitted && !c_hcn_1.writes_to_chemdb);

    *ea_base.get_mut(&1).unwrap() += 17.3;
    *ea_base.get_mut(&6).unwrap() -= 42.9;
    *ea_base.get_mut(&7).unwrap() += 108.1;
    let c_hcn_2 = compile_species_nasa9("HCN", &hcn_sp, &ea_base, opts).unwrap();
    let c_hnc_2 = compile_species_nasa9("HNC", &hnc_sp, &ea_base, opts).unwrap();
    let dh1 = c_hnc_1.datum.dhf_298k_kj_mol - c_hcn_1.datum.dhf_298k_kj_mol;
    let dh2 = c_hnc_2.datum.dhf_298k_kj_mol - c_hcn_2.datum.dhf_298k_kj_mol;
    assert!((dh1 - dh2).abs() < 1.0e-10, "atomic shift residual {:.3e} kJ/mol", (dh1 - dh2).abs());

    // 8. Planted negative: NL-01 refuses computed NASA-9 entry into data/chemdb/!
    let c_h2o = compile_species_nasa9("H2O", &h2o_sp, &ea_base, opts).unwrap();
    assert_eq!(c_h2o.refuse_measured_corpus_ingest().code, "FCHEM-CLM-RUN-DERIVED-ANCHOR");
    for role in [PackRole::Observation, PackRole::Reference, PackRole::CalibratedModel] {
        let err = check_role_class(role, OriginClass::Computed).unwrap_err();
        assert_eq!(err.code(), Some("FCHEM-DATA-ROLE-DESTINATION"));
    }

    // 9. Wigner u >= 2 validity warning + positive imag refusal + bimolecular p° invariance.
    let ts_dummy = RrhoSpeciesInput {
        label: "TS_HCN".to_owned(),
        e_elec_eh: -93.164,
        coords_bohr: vec![[1.9, 0.0, 1.0], [0.0, 0.0, 0.0], [0.0, 0.0, 2.23]],
        frequencies_cm_inv: vec![-1500.0, 1950.0, 2600.0],
        ..hcn_sp.clone()
    };
    let rate_w = compile_eyring_tst_rate("hcn_test", &[&hcn_sp], &ts_dummy, -1500.0, TstFitOpts::default()).unwrap();
    assert!(rate_w.wigner_u_at_tmin > 2.0 && !rate_w.warnings.is_empty());
    assert_eq!(
        compile_eyring_tst_rate("bad_ts", &[&hcn_sp], &ts_dummy, 100.0, TstFitOpts::default())
            .unwrap_err()
            .code,
        "FCHEM-RUNG-BARRIER-STATE-MISMATCH"
    );
    let (lk_bar, _, _) = eval_eyring_tst_si(&[&hcn_sp, &h2o_sp], &ts_dummy, -500.0, 500.0, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::default(), false).unwrap();
    let (lk_atm, _, _) = eval_eyring_tst_si(&[&hcn_sp, &h2o_sp], &ts_dummy, -500.0, 500.0, STANDARD_PRESSURE_1ATM_PA, QuasiRrhoMode::default(), false).unwrap();
    assert!((lk_bar - lk_atm).abs() < 1.0e-12, "bimolecular coherent-SI k(T) must be invariant to p° choice");

    // 10. Input validation regressions (g=0 electronic level, coincident atoms, mismatched lens).
    let mut bad_g = he.clone();
    bad_g.electronic_levels = Some(vec![(0, 0.0)]);
    assert_eq!(eval_rrho_point(&bad_g, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap_err().code, "FCHEM-RUNG-OUT-OF-DOMAIN");
    let mut coin = h2o_sp.clone();
    coin.coords_bohr = vec![[0.0, 0.0, 0.0]; 3];
    assert_eq!(eval_rrho_point(&coin, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap_err().code, "FCHEM-NUM-SINGULAR-GEOMETRY");
    let mut mismatch = h2o_sp;
    mismatch.atomic_numbers.pop();
    assert_eq!(eval_rrho_point(&mismatch, 298.15, STANDARD_PRESSURE_1BAR_PA, QuasiRrhoMode::PureRrho).unwrap_err().code, "FCHEM-RUNG-OUT-OF-DOMAIN");

    eprintln!("THERMO_COMPILE_UNIT_PASS 10/10");
}

#[test]
fn fw54_09_live_e2e_smiles_dft_rrho_nasa9_tst_to_fs_gas_five_reactions() {
    let t0 = Instant::now();
    let n_threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, 8));
    let emb_cfg = EmbedConfig {
        seed: 540_901,
        strict_stereo: false,
        max_conformers: 1,
        num_trials: 4,
        rmsd_threshold_ang: 0.25,
        ..EmbedConfig::default()
    };

    let spec_pbe_def2 = dft_spec(BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe, (0, 0), GridPreset::Medium, n_threads, 0.0);
    let spec_pbe_def2_c = dft_spec(BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe, (0, 0), GridPreset::Coarse, n_threads, 0.0);
    let spec_pbe0_def2 = dft_spec(BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe0, (0, 0), GridPreset::Medium, n_threads, 0.0);
    let spec_pbe0_def2_u = dft_spec(BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe0, (0, 1), GridPreset::Medium, n_threads, 0.50);
    let spec_pbe0_631_n = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, (0, 0), GridPreset::Medium, n_threads, 0.0);
    let spec_pbe0_631_a = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, (-1, 0), GridPreset::Medium, n_threads, 0.0);
    let spec_pbe_631_n = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe, (0, 0), GridPreset::Medium, n_threads, 0.0);
    let spec_pbe_631_a = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe, (-1, 0), GridPreset::Medium, n_threads, 0.0);

    // Isolated atomic reference energies at each exact (method, basis, grid).
    let ea_pbe_def2 = atomic_energies_for(&[1, 6, 7, 8], BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe, n_threads);
    let ea_pbe0_def2 = atomic_energies_for(&[1, 9], BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe0, n_threads);
    let ea_pbe0_631 = atomic_energies_for(&[1, 6, 9, 11, 17], BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, n_threads);
    let ea_pbe_631 = atomic_energies_for(&[1, 6, 9, 17], BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe, n_threads);

    let opts_pbe_def2 = CompileSpeciesOpts::standard_1bar("rks-pbe", "def2-svp", "Medium");
    let opts_rks_pbe0_def2 = CompileSpeciesOpts::standard_1bar("rks-pbe0", "def2-svp", "Medium");
    let opts_pbe0_def2 = CompileSpeciesOpts::standard_1bar("uks-pbe0", "def2-svp", "Medium");
    let opts_pbe0_631 = CompileSpeciesOpts::standard_1bar("rks-pbe0", "6-31+g*", "Medium");
    let opts_pbe_631 = CompileSpeciesOpts::standard_1bar("rks-pbe", "6-31+g*", "Medium");

    // -----------------------------------------------------------------------
    // Embed closed-shell species directly from SMILES + explicit radicals!
    // -----------------------------------------------------------------------
    let g_h2 = embed_smiles("[H][H]", emb_cfg).expect("embed H2");
    let g_hf = embed_smiles("F", emb_cfg).expect("embed HF");
    let g_hcn = embed_smiles("C#N", emb_cfg).expect("embed HCN");
    let g_hnc = embed_smiles("[C-]#[NH+]", emb_cfg).expect("embed HNC");
    let g_hcooh = embed_smiles("O=CO", emb_cfg).expect("embed HCOOH");
    let g_co = embed_smiles("[C-]#[O+]", emb_cfg).expect("embed CO");
    let g_h2o = embed_smiles("O", emb_cfg).expect("embed H2O");
    let g_co2 = embed_smiles("O=C=O", emb_cfg).expect("embed CO2");
    let g_ch3cl = embed_smiles("CCl", emb_cfg).expect("embed CH3Cl");
    let g_ch3f = embed_smiles("CF", emb_cfg).expect("embed CH3F");
    let g_fm = Geometry3d::from_explicit(&[(9, [0.0, 0.0, 0.0])], LengthUnit::Bohr, -1, 0, "F-").unwrap();
    let g_clm = Geometry3d::from_explicit(&[(17, [0.0, 0.0, 0.0])], LengthUnit::Bohr, -1, 0, "Cl-").unwrap();
    let g_nap = Geometry3d::from_explicit(&[(11, [0.0, 0.0, 0.0])], LengthUnit::Bohr, 1, 0, "Na+").unwrap();
    let g_h_rad = Geometry3d::from_explicit(&[(1, [0.0, 0.0, 0.0])], LengthUnit::Bohr, 0, 1, "H").unwrap();
    let g_f_rad = Geometry3d::from_explicit(&[(9, [0.0, 0.0, 0.0])], LengthUnit::Bohr, 0, 1, "F").unwrap();

    // =======================================================================
    // Reaction 1: HCN <=> HNC (PBE/def2-SVP, blind IDPP + CI-NEB + P-RFO!)
    // =======================================================================
    let sp_hcn = opt_and_rrho("HCN", &g_hcn, &spec_pbe_def2, None);
    let sp_hnc = opt_and_rrho("HNC", &g_hnc, &spec_pbe_def2, None);
    let c_hcn = compile_species_nasa9("HCN", &sp_hcn, &ea_pbe_def2, opts_pbe_def2).unwrap();
    let c_hnc = compile_species_nasa9("HNC", &sp_hnc, &ea_pbe_def2, opts_pbe_def2).unwrap();

    // Reorder HNC coords to canonical [H, C, N] order for IDPP band interpolation.
    let reorder_hcn = |sp: &RrhoSpeciesInput| -> Vec<[f64; 3]> {
        let mut out = [[0.0; 3]; 3];
        for (&z, &r) in sp.atomic_numbers.iter().zip(sp.coords_bohr.iter()) {
            match z {
                1 => out[0] = r,
                6 => out[1] = r,
                7 => out[2] = r,
                _ => unreachable!(),
            }
        }
        // Align C->N along +z with C at origin so blind IDPP swings H around CN.
        let cn = [out[2][0] - out[1][0], out[2][1] - out[1][1], out[2][2] - out[1][2]];
        let d_cn = (cn[0] * cn[0] + cn[1] * cn[1] + cn[2] * cn[2]).sqrt();
        let ch = [out[0][0] - out[1][0], out[0][1] - out[1][1], out[0][2] - out[1][2]];
        let z_h = (ch[0] * cn[0] + ch[1] * cn[1] + ch[2] * cn[2]) / d_cn;
        vec![[0.0, 0.0, z_h], [0.0, 0.0, 0.0], [0.0, 0.0, d_cn]]
    };
    let hcn_aligned = reorder_hcn(&sp_hcn);
    let hnc_aligned = reorder_hcn(&sp_hnc);
    let idpp_hcn = generate_idpp_band(
        &hcn_aligned,
        &hnc_aligned,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            transverse_kick_bohr: 0.9,
            ..IdppConfig::default()
        },
    )
    .unwrap();
    let band_hcn: Vec<Vec<f64>> = idpp_hcn
        .images_bohr
        .iter()
        .map(|im| im.iter().flat_map(|c| *c).collect())
        .collect();
    let neb_hcn = run_ci_neb_nd(
        &band_hcn,
        &CiNebConfig {
            spring_k: 0.08,
            climb_trigger: 0.02,
            climb_force_after_iter: Some(8),
            enable_climbing: true,
            force_tol: 4.0e-3,
            max_iter: 45,
            max_step: 0.16,
            fire_dt: 0.6,
            fire_dt_max: 2.0,
            remove_3d_translation: true,
        },
        |x| {
            let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
            let (e, g) = qm_eval_fn(&[1, 6, 7], &cs, &spec_pbe_def2_c)?;
            Ok((e, g.iter().flat_map(|v| *v).collect()))
        },
    )
    .unwrap();
    let climb_hcn: Vec<[f64; 3]> = neb_hcn.images[neb_hcn.climbing_index].as_chunks::<3>().0.to_vec();
    let (ts_hcn, imag_hcn, _) = refine_ts_and_rrho(
        "TS_HCN_HNC",
        &[1, 6, 7],
        &climb_hcn,
        Some(&neb_hcn.climbing_tangent),
        (0, 0),
        &spec_pbe_def2,
        25,
    );
    let rate_hcn: CompiledTstRate = compile_eyring_tst_rate(
        "R_HCN_ISOM",
        &[&sp_hcn],
        &ts_hcn,
        imag_hcn,
        TstFitOpts {
            t_fit_min_k: 400.0,
            t_fit_max_k: 2500.0,
            ..TstFitOpts::default()
        },
    )
    .unwrap();
    let eq_hcn = build_eq_bank(&[(&c_hcn, &sp_hcn.atomic_numbers), (&c_hnc, &sp_hnc.atomic_numbers)]);
    let rxn_hcn = ElementaryReactionV1::new(
        ReactionId::new("HCN_TO_HNC").unwrap(),
        vec![(SpeciesId::new("HCN").unwrap(), 1)],
        vec![(SpeciesId::new("HNC").unwrap(), 1)],
        rate_hcn.rate,
    )
    .unwrap();
    let mech_hcn = IdealGasKineticsV1::new(eq_hcn.clone(), "fw54-hcn-isom", 1, vec![rxn_hcn], 1.0e-11).unwrap();
    let t0_hcn = 1600.0_f64;
    let p0_pa = STANDARD_PRESSURE_1BAR_PA;
    let v_hcn = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t0_hcn / p0_pa);
    let mut amts_hcn = vec![Amount::new(0.0); 2];
    for (i, m) in mech_hcn.thermodynamics().models().iter().enumerate() {
        if m.species().as_str() == "HCN" {
            amts_hcn[i] = Amount::new(1.0);
        }
    }
    let mut rx_hcn = IsochoricReactor::new(mech_hcn.clone(), default_reactor_ctrl(1.0, 1.0e4), || false).unwrap();
    let view_hcn = rx_hcn
        .advance_adiabatic(&amts_hcn, v_hcn, Temperature::new(t0_hcn), Time::new(1.0e4), || false)
        .expect("HCN adiabatic equilibration");
    let t_fin_hcn = view_hcn.temperature().value();
    let n_hcn_fin = sp_amount_in(&mech_hcn, view_hcn.amounts(), "HCN");
    let n_hnc_fin = sp_amount_in(&mech_hcn, view_hcn.amounts(), "HNC");
    let ratio_kin = n_hnc_fin / n_hcn_fin;
    let g_hcn_fin = c_hcn.model.evaluate_properties(Temperature::new(t_fin_hcn)).unwrap().g().value();
    let g_hnc_fin = c_hnc.model.evaluate_properties(Temperature::new(t_fin_hcn)).unwrap().g().value();
    let k_analytic = (-(g_hnc_fin - g_hcn_fin) / (UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_fin_hcn)).exp();
    let hcn_eq_rel_err = (ratio_kin - k_analytic).abs() / k_analytic;
    let p_fin_hcn = 1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_fin_hcn / v_hcn.value();
    let gibbs_sol = eq_hcn
        .equilibrate_tp(
            Temperature::new(t_fin_hcn),
            Pressure::new(p_fin_hcn),
            &[(SpeciesId::new("HCN").unwrap(), Amount::new(1.0))],
            EquilibriumSolveV1::default(),
            || false,
        )
        .unwrap();
    let g_ratio = gibbs_sol.species().iter().find(|s| s.species.as_str() == "HNC").unwrap().mole_fraction
        / gibbs_sol.species().iter().find(|s| s.species.as_str() == "HCN").unwrap().mole_fraction;
    let hcn_gibbs_rel_err = (ratio_kin - g_ratio).abs() / g_ratio;
    let bal_hcn = view_hcn.balance();
    assert!(
        hcn_eq_rel_err < 1.0e-6 && hcn_gibbs_rel_err < 1.0e-6,
        "HCN<=>HNC failed <1e-6 equilibrium match: kin={ratio_kin:.10} analytic={k_analytic:.10} gibbs={g_ratio:.10}"
    );
    assert!(bal_hcn.entropy_change_j_k > 0.0, "expected ΔS_total > 0");
    assert!(bal_hcn.minimum_step_entropy_change_j_k >= -1.0e-8);
    assert!(bal_hcn.maximum_relative_element_residual < 1.0e-11);
    eprintln!(
        "E2E_RXN1_HCN_PASS T_fin={t_fin_hcn:.2}K ratio={ratio_kin:.8} rel_err={hcn_eq_rel_err:.2e} dS={:.4}J/K imag={imag_hcn:.2}",
        bal_hcn.entropy_change_j_k
    );

    // =======================================================================
    // Reaction 2: H2 + F <=> H + HF (UKS-PBE0/def2-SVP, fine-structure F(2P))
    // =======================================================================
    let sp_h2_0 = opt_and_rrho("H2", &g_h2, &spec_pbe0_def2, None);
    let sp_hf_0 = opt_and_rrho("HF", &g_hf, &spec_pbe0_def2, None);
    let spec_pbe0_def2_atom = dft_spec(BasisName::Def2Svp, AngularConvention::Sph, XcFunctional::Pbe0, (0, 1), GridPreset::Medium, n_threads, 0.0);
    let sp_h_0 = opt_and_rrho("H", &g_h_rad, &spec_pbe0_def2_atom, None);
    let f_levels = codata_atomic_ref(9).unwrap().fine_structure_levels.to_vec();
    let sp_f_0 = opt_and_rrho("F", &g_f_rad, &spec_pbe0_def2_atom, Some(f_levels));
    let c_h2_0 = compile_species_nasa9("H2", &sp_h2_0, &ea_pbe0_def2, opts_rks_pbe0_def2).unwrap();
    let c_hf_0 = compile_species_nasa9("HF", &sp_hf_0, &ea_pbe0_def2, opts_rks_pbe0_def2).unwrap();
    let c_h_0 = compile_species_nasa9("H", &sp_h_0, &ea_pbe0_def2, opts_pbe0_def2).unwrap();
    let c_f_0 = compile_species_nasa9("F", &sp_f_0, &ea_pbe0_def2, opts_pbe0_def2).unwrap();

    // Hammond-postulate ultra-early bent abstraction guess (d_HH=1.44, d_HF=4.30 Bohr, ~148 deg)
    // refined live by UKS-PBE0/def2-SVP P-RFO!
    let ang_h2f = 148.0_f64.to_radians();
    let h2f_ts_guess = [
        [0.0, 0.0, -1.44],
        [0.0, 0.0, 0.0],
        [0.0, 4.30 * ang_h2f.sin(), -4.30 * ang_h2f.cos()],
    ];
    let (ts_h2f, imag_h2f, _) = refine_ts_and_rrho(
        "TS_H2_F",
        &[1, 1, 9],
        &h2f_ts_guess,
        None,
        (0, 1),
        &spec_pbe0_def2_u,
        25,
    );
    let rate_h2f = compile_eyring_tst_rate(
        "R_H2_PLUS_F",
        &[&sp_h2_0, &sp_f_0],
        &ts_h2f,
        imag_h2f,
        TstFitOpts {
            t_fit_min_k: 300.0,
            t_fit_max_k: 2500.0,
            ..TstFitOpts::default()
        },
    )
    .unwrap();
    let eq_h2f = build_eq_bank(&[
        (&c_h2_0, &sp_h2_0.atomic_numbers),
        (&c_f_0, &sp_f_0.atomic_numbers),
        (&c_h_0, &sp_h_0.atomic_numbers),
        (&c_hf_0, &sp_hf_0.atomic_numbers),
    ]);
    let rxn_h2f = ElementaryReactionV1::new(
        ReactionId::new("H2_F_TO_H_HF").unwrap(),
        vec![(SpeciesId::new("H2").unwrap(), 1), (SpeciesId::new("F").unwrap(), 1)],
        vec![(SpeciesId::new("H").unwrap(), 1), (SpeciesId::new("HF").unwrap(), 1)],
        rate_h2f.rate,
    )
    .unwrap();
    let mech_h2f = IdealGasKineticsV1::new(eq_h2f, "fw54-h2-plus-f", 1, vec![rxn_h2f], 1.0e-11).unwrap();
    let t0_h2f = 350.0_f64;
    let v_h2f = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t0_h2f / p0_pa);
    // Excess H2 (0.85 H2 + 0.15 F) keeps adiabatic flame temperature well inside NASA-9 [200, 3000] K!
    let mut amts_h2f = vec![Amount::new(0.0); 4];
    for (i, m) in mech_h2f.thermodynamics().models().iter().enumerate() {
        match m.species().as_str() {
            "H2" => amts_h2f[i] = Amount::new(0.85),
            "F" => amts_h2f[i] = Amount::new(0.15),
            _ => {}
        }
    }
    let mut rx_h2f = IsochoricReactor::new(mech_h2f.clone(), default_reactor_ctrl(1.0, 1.0e-3), || false).unwrap();
    let view_h2f = rx_h2f
        .advance_adiabatic(&amts_h2f, v_h2f, Temperature::new(t0_h2f), Time::new(1.0e-3), || false)
        .expect("H2+F adiabatic reactor");
    let t_fin_h2f = view_h2f.temperature().value();
    let n_hf_fin = sp_amount_in(&mech_h2f, view_h2f.amounts(), "HF");
    assert!(t_fin_h2f > t0_h2f + 500.0 && t_fin_h2f < 2950.0, "H2+F must be strongly exothermic inside NASA-9 range, got T_fin={t_fin_h2f}");
    assert!(n_hf_fin > 0.14, "H2+F should convert limiting F (0.15 mol) to HF, got {n_hf_fin}");
    assert!(view_h2f.balance().entropy_change_j_k > 0.0);
    assert!(view_h2f.balance().maximum_relative_element_residual < 1.0e-11);
    let dh_h2f_pbe0 = (c_h_0.datum.dhf_298k_kj_mol + c_hf_0.datum.dhf_298k_kj_mol)
        - (c_h2_0.datum.dhf_298k_kj_mol + c_f_0.datum.dhf_298k_kj_mol);
    eprintln!(
        "E2E_RXN2_H2F_PASS dH298={dh_h2f_pbe0:.2}kJ/mol T_fin={t_fin_h2f:.1}K HF={n_hf_fin:.4} imag={imag_h2f:.2}"
    );

    // =======================================================================
    // Reaction 3: F- + CH3Cl <=> CH3F + Cl- (6-31+G* cart, PBE0 & PBE side-by-side)
    // =======================================================================
    let sp_fm_0 = opt_and_rrho("Fm", &g_fm, &spec_pbe0_631_a, None);
    let sp_clm_0 = opt_and_rrho("Clm", &g_clm, &spec_pbe0_631_a, None);
    let sp_ch3cl_0 = opt_and_rrho("CH3Cl", &g_ch3cl, &spec_pbe0_631_n, None);
    let sp_ch3f_0 = opt_and_rrho("CH3F", &g_ch3f, &spec_pbe0_631_n, None);
    let sp_nap_0 = opt_and_rrho(
        "Nap",
        &g_nap,
        &dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, (1, 0), GridPreset::Medium, n_threads, 0.0),
        None,
    );
    let c_fm_0 = compile_species_nasa9("Fm", &sp_fm_0, &ea_pbe0_631, opts_pbe0_631).unwrap();
    let c_clm_0 = compile_species_nasa9("Clm", &sp_clm_0, &ea_pbe0_631, opts_pbe0_631).unwrap();
    let c_ch3cl_0 = compile_species_nasa9("CH3Cl", &sp_ch3cl_0, &ea_pbe0_631, opts_pbe0_631).unwrap();
    let c_ch3f_0 = compile_species_nasa9("CH3F", &sp_ch3f_0, &ea_pbe0_631, opts_pbe0_631).unwrap();
    let c_nap_0 = compile_species_nasa9("Nap", &sp_nap_0, &ea_pbe0_631, opts_pbe0_631).unwrap();

    // PBE/6-31+G* side-by-side ΔH_rxn°(298) comparison (using single-point PBE electronic energies on PBE0 geoms + RRHO).
    let (e_fm_pbe, _) = qm_eval_fn(&[9], &[[0.0, 0.0, 0.0]], &spec_pbe_631_a).unwrap();
    let (e_clm_pbe, _) = qm_eval_fn(&[17], &[[0.0, 0.0, 0.0]], &spec_pbe_631_a).unwrap();
    let (e_ch3cl_pbe, _) = qm_eval_fn(&sp_ch3cl_0.atomic_numbers, &sp_ch3cl_0.coords_bohr, &spec_pbe_631_n).unwrap();
    let (e_ch3f_pbe, _) = qm_eval_fn(&sp_ch3f_0.atomic_numbers, &sp_ch3f_0.coords_bohr, &spec_pbe_631_n).unwrap();
    let c_fm_p = compile_species_nasa9("Fm", &RrhoSpeciesInput { e_elec_eh: e_fm_pbe, ..sp_fm_0.clone() }, &ea_pbe_631, opts_pbe_631).unwrap();
    let c_clm_p = compile_species_nasa9("Clm", &RrhoSpeciesInput { e_elec_eh: e_clm_pbe, ..sp_clm_0.clone() }, &ea_pbe_631, opts_pbe_631).unwrap();
    let c_ch3cl_p = compile_species_nasa9("CH3Cl", &RrhoSpeciesInput { e_elec_eh: e_ch3cl_pbe, ..sp_ch3cl_0.clone() }, &ea_pbe_631, opts_pbe_631).unwrap();
    let c_ch3f_p = compile_species_nasa9("CH3F", &RrhoSpeciesInput { e_elec_eh: e_ch3f_pbe, ..sp_ch3f_0.clone() }, &ea_pbe_631, opts_pbe_631).unwrap();
    let dh_sn2_pbe = (c_ch3f_p.datum.dhf_298k_kj_mol + c_clm_p.datum.dhf_298k_kj_mol)
        - (c_fm_p.datum.dhf_298k_kj_mol + c_ch3cl_p.datum.dhf_298k_kj_mol);
    let dh_sn2_pbe0 = (c_ch3f_0.datum.dhf_298k_kj_mol + c_clm_0.datum.dhf_298k_kj_mol)
        - (c_fm_0.datum.dhf_298k_kj_mol + c_ch3cl_0.datum.dhf_298k_kj_mol);

    // Classic D3h/C3v trigonal-bipyramidal Walden inversion guess refined live by RKS-PBE0/6-31+G* P-RFO!
    let rh = 2.02_f64;
    let s3 = 3.0_f64.sqrt() * 0.5;
    let sn2_ts_guess = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 3.90],
        [0.0, 0.0, -3.95],
        [rh, 0.0, 0.0],
        [-0.5 * rh, s3 * rh, 0.0],
        [-0.5 * rh, -s3 * rh, 0.0],
    ];
    let (ts_sn2, imag_sn2, _) = refine_ts_and_rrho(
        "TS_SN2",
        &[6, 17, 9, 1, 1, 1],
        &sn2_ts_guess,
        None,
        (-1, 0),
        &spec_pbe0_631_a,
        25,
    );
    let rate_sn2 = compile_eyring_tst_rate(
        "R_SN2_WALDEN",
        &[&sp_fm_0, &sp_ch3cl_0],
        &ts_sn2,
        imag_sn2,
        TstFitOpts {
            t_fit_min_k: 300.0,
            t_fit_max_k: 2500.0,
            ..TstFitOpts::default()
        },
    )
    .unwrap();
    let eq_sn2 = build_eq_bank(&[
        (&c_fm_0, &sp_fm_0.atomic_numbers),
        (&c_ch3cl_0, &sp_ch3cl_0.atomic_numbers),
        (&c_ch3f_0, &sp_ch3f_0.atomic_numbers),
        (&c_clm_0, &sp_clm_0.atomic_numbers),
        (&c_nap_0, &sp_nap_0.atomic_numbers),
    ]);
    let rxn_sn2 = ElementaryReactionV1::new(
        ReactionId::new("SN2_F_CH3CL").unwrap(),
        vec![(SpeciesId::new("Fm").unwrap(), 1), (SpeciesId::new("CH3Cl").unwrap(), 1)],
        vec![(SpeciesId::new("CH3F").unwrap(), 1), (SpeciesId::new("Clm").unwrap(), 1)],
        rate_sn2.rate,
    )
    .unwrap();
    let mech_sn2 = IdealGasKineticsV1::new(eq_sn2.clone(), "fw54-sn2-walden", 1, vec![rxn_sn2], 1.0e-11).unwrap();
    let t0_sn2 = 400.0_f64;
    let v_sn2 = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t0_sn2 / p0_pa);
    // Excess CH3Cl (0.25 F- + 0.75 CH3Cl) keeps adiabatic T_final cleanly inside NASA-9 [200, 3000] K!
    let mut amts_sn2 = vec![Amount::new(0.0); 5];
    for (i, m) in mech_sn2.thermodynamics().models().iter().enumerate() {
        match m.species().as_str() {
            "Fm" => amts_sn2[i] = Amount::new(0.25),
            "CH3Cl" => amts_sn2[i] = Amount::new(0.75),
            _ => {}
        }
    }
    let mut rx_sn2 = IsochoricReactor::new(mech_sn2.clone(), default_reactor_ctrl(1.0, 1.0e-3), || false).unwrap();
    let view_sn2 = rx_sn2
        .advance_adiabatic(&amts_sn2, v_sn2, Temperature::new(t0_sn2), Time::new(1.0e-3), || false)
        .expect("SN2 charged adiabatic reactor");
    let t_fin_sn2 = view_sn2.temperature().value();
    let n_ch3f_fin = sp_amount_in(&mech_sn2, view_sn2.amounts(), "CH3F");
    assert!(t_fin_sn2 > t0_sn2 + 400.0 && t_fin_sn2 < 2950.0, "SN2 F-+CH3Cl must be exothermic inside NASA-9 range, got {t_fin_sn2}");
    assert!(n_ch3f_fin > 0.245, "SN2 should convert limiting F- (0.25 mol) to CH3F, got {n_ch3f_fin}");
    assert!(view_sn2.balance().maximum_relative_charge_residual < 1.0e-11);
    assert!(view_sn2.balance().entropy_change_j_k > 0.0);
    // Electroneutral IdealGasEquilibriumV1 with inert Na+ spectator!
    let sn2_eq_sol = eq_sn2
        .equilibrate_tp(
            Temperature::new(t_fin_sn2),
            Pressure::new(p0_pa),
            &[
                (SpeciesId::new("Fm").unwrap(), Amount::new(0.25)),
                (SpeciesId::new("CH3Cl").unwrap(), Amount::new(0.75)),
                (SpeciesId::new("Nap").unwrap(), Amount::new(0.25)),
            ],
            EquilibriumSolveV1::default(),
            || false,
        )
        .expect("SN2 electroneutral equilibrium with Na+ spectator");
    let eq_ch3f = sn2_eq_sol.species().iter().find(|s| s.species.as_str() == "CH3F").unwrap().amount.value();
    assert!(eq_ch3f > 0.249);
    eprintln!(
        "E2E_RXN3_SN2_PASS dH_pbe={dh_sn2_pbe:.2} dH_pbe0={dh_sn2_pbe0:.2}kJ/mol T_fin={t_fin_sn2:.1}K CH3F={n_ch3f_fin:.5} imag={imag_sn2:.2}"
    );

    // =======================================================================
    // Reactions 4 & 5: HCOOH competing Dehydration vs Dehydrogenation + RWGS!
    // =======================================================================
    let sp_hcooh = opt_and_rrho("HCOOH", &g_hcooh, &spec_pbe_def2, None);
    let sp_co = opt_and_rrho("CO", &g_co, &spec_pbe_def2, None);
    let sp_h2o = opt_and_rrho("H2O", &g_h2o, &spec_pbe_def2, None);
    let sp_co2 = opt_and_rrho("CO2", &g_co2, &spec_pbe_def2, None);
    let sp_h2 = opt_and_rrho("H2", &g_h2, &spec_pbe_def2, None);
    let c_hcooh = compile_species_nasa9("HCOOH", &sp_hcooh, &ea_pbe_def2, opts_pbe_def2).unwrap();
    let c_co = compile_species_nasa9("CO", &sp_co, &ea_pbe_def2, opts_pbe_def2).unwrap();
    let c_h2o = compile_species_nasa9("H2O", &sp_h2o, &ea_pbe_def2, opts_pbe_def2).unwrap();
    let c_co2 = compile_species_nasa9("CO2", &sp_co2, &ea_pbe_def2, opts_pbe_def2).unwrap();
    let c_h2 = compile_species_nasa9("H2", &sp_h2, &ea_pbe_def2, opts_pbe_def2).unwrap();

    // Generic 4-center cyclic transition-state guesses refined live by RKS-PBE/def2-SVP P-RFO!
    // Atom order: [C, O(=), O(H), H(C), H(O)].
    // Dehydration: standard frame (C at origin, O1 along -x at 2.20 Bohr, breaking C-O2 ~3.43 Bohr
    // at 120 deg, bridging H(C) ~2.20 Bohr from C / ~2.58 from O2, leaving pyramidalized H(O) ~1.85 Bohr).
    let dehyd_guess = [
        [0.0, 0.0, 0.0],
        [-2.20, 0.0, 0.0],
        [1.75, -2.95, 0.0],
        [2.05, -0.45, 0.55],
        [1.10, -4.15, 1.25],
    ];
    let dehydrog_guess = [
        [0.20, -0.25, 0.0],
        [2.15, -1.35, 0.0],
        [-2.15, -0.40, 0.0],
        [0.45, 2.25, 0.0],
        [-1.35, 1.75, 0.0],
    ];
    let (ts_dehyd, imag_dehyd, _) = refine_ts_and_rrho(
        "TS_HCOOH_DEHYD",
        &[6, 8, 8, 1, 1],
        &dehyd_guess,
        None,
        (0, 0),
        &spec_pbe_def2,
        35,
    );
    let (ts_dehydrog, imag_dehydrog, _) = refine_ts_and_rrho(
        "TS_HCOOH_DEHYDROG",
        &[6, 8, 8, 1, 1],
        &dehydrog_guess,
        None,
        (0, 0),
        &spec_pbe_def2,
        35,
    );
    let tst_hcooh_opts = TstFitOpts {
        t_fit_min_k: 400.0,
        t_fit_max_k: 2500.0,
        ..TstFitOpts::default()
    };
    let rate_dehyd = compile_eyring_tst_rate("R_HCOOH_DEHYD", &[&sp_hcooh], &ts_dehyd, imag_dehyd, tst_hcooh_opts).unwrap();
    let rate_dehydrog = compile_eyring_tst_rate("R_HCOOH_DEHYDROG", &[&sp_hcooh], &ts_dehydrog, imag_dehydrog, tst_hcooh_opts).unwrap();

    let eq_hcooh = build_eq_bank(&[
        (&c_hcooh, &sp_hcooh.atomic_numbers),
        (&c_co, &sp_co.atomic_numbers),
        (&c_h2o, &sp_h2o.atomic_numbers),
        (&c_co2, &sp_co2.atomic_numbers),
        (&c_h2, &sp_h2.atomic_numbers),
    ]);
    let rxn_dehyd = ElementaryReactionV1::new(
        ReactionId::new("HCOOH_TO_CO_H2O").unwrap(),
        vec![(SpeciesId::new("HCOOH").unwrap(), 1)],
        vec![(SpeciesId::new("CO").unwrap(), 1), (SpeciesId::new("H2O").unwrap(), 1)],
        rate_dehyd.rate,
    )
    .unwrap();
    let rxn_dehydrog = ElementaryReactionV1::new(
        ReactionId::new("HCOOH_TO_CO2_H2").unwrap(),
        vec![(SpeciesId::new("HCOOH").unwrap(), 1)],
        vec![(SpeciesId::new("CO2").unwrap(), 1), (SpeciesId::new("H2").unwrap(), 1)],
        rate_dehydrog.rate,
    )
    .unwrap();
    let mech_hcooh = IdealGasKineticsV1::new(
        eq_hcooh.clone(),
        "fw54-hcooh-rwgs",
        1,
        vec![rxn_dehyd, rxn_dehydrog],
        1.0e-11,
    )
    .unwrap();

    // Reaction 4: Competing HCOOH dehydration vs dehydrogenation selectivity across T = 700..1400 K!
    let mut sweep_json = Vec::new();
    let mut prev_ratio = -1.0_f64;
    for &t_sweep in &[700.0_f64, 900.0, 1100.0, 1400.0] {
        let (lk_d, _, _) = eval_eyring_tst_si(&[&sp_hcooh], &ts_dehyd, imag_dehyd, t_sweep, p0_pa, QuasiRrhoMode::default(), true).unwrap();
        let (lk_h, _, _) = eval_eyring_tst_si(&[&sp_hcooh], &ts_dehydrog, imag_dehydrog, t_sweep, p0_pa, QuasiRrhoMode::default(), true).unwrap();
        let k_tot = lk_d.exp() + lk_h.exp();
        let t_probe = (0.02 / k_tot).clamp(1.0e-9, 1.0e8); // ~2% conversion kinetic branching!
        let v_sw = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_sweep / p0_pa);
        let mut amts = vec![Amount::new(0.0); 5];
        for (i, m) in mech_hcooh.thermodynamics().models().iter().enumerate() {
            if m.species().as_str() == "HCOOH" {
                amts[i] = Amount::new(1.0);
            }
        }
        let mut rx = IsochoricReactor::new(mech_hcooh.clone(), default_reactor_ctrl(1.0, t_probe), || false).unwrap();
        let view = rx.advance_adiabatic(&amts, v_sw, Temperature::new(t_sweep), Time::new(t_probe), || false).unwrap();
        let n_co = sp_amount_in(&mech_hcooh, view.amounts(), "CO");
        let n_co2 = sp_amount_in(&mech_hcooh, view.amounts(), "CO2");
        let sel_co = n_co / (n_co + n_co2);
        let k_ratio = (lk_d - lk_h).exp();
        let expected_sel = k_ratio / (1.0 + k_ratio);
        assert!(sel_co.is_finite() && sel_co > 0.0 && sel_co < 1.0);
        // Live adiabatic reactor selectivity at ~2% conversion must match Eyring rate ratio closely.
        assert!(
            (sel_co - expected_sel).abs() / expected_sel < 0.15,
            "HCOOH CO selectivity mismatch at T={t_sweep}K: reactor={sel_co:.4e} vs Eyring={expected_sel:.4e}"
        );
        // Because dehydration has the higher barrier at PBE/def2-SVP (270 vs 242 kJ/mol),
        // k_dehyd / k_dehydrog increases monotonically with temperature!
        assert!(k_ratio > prev_ratio, "expected dehydration ratio to rise with T");
        prev_ratio = k_ratio;
        sweep_json.push(format!(
            "{{\"t_k\":{t_sweep:.1},\"t_probe_s\":{t_probe:.4e},\"k_dehyd_over_dehydrog\":{k_ratio:.6e},\"co_mol\":{n_co:.6e},\"co2_mol\":{n_co2:.6e},\"co_selectivity\":{sel_co:.6e}}}"
        ));
    }
    eprintln!(
        "E2E_RXN4_HCOOH_PASS imag_dehyd={imag_dehyd:.2} imag_dehydrog={imag_dehydrog:.2} dE_dehyd={:.2} dE_dehydrog={:.2}kJ/mol",
        rate_dehyd.delta_e_barrier_kj_mol, rate_dehydrog.delta_e_barrier_kj_mol
    );

    // Reaction 5: Emergent 2-step RWGS (H2 + CO2 <=> HCOOH <=> H2O + CO) + honest GRI-3.0 comparison!
    let t0_rwgs = 1600.0_f64;
    let v_rwgs = Volume::new(1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t0_rwgs / p0_pa);
    let mut amts_rwgs = vec![Amount::new(0.0); 5];
    for (i, m) in mech_hcooh.thermodynamics().models().iter().enumerate() {
        if m.species().as_str() == "H2" || m.species().as_str() == "CO2" {
            amts_rwgs[i] = Amount::new(0.5);
        }
    }
    let mut rx_rwgs = IsochoricReactor::new(mech_hcooh.clone(), default_reactor_ctrl(1.0, 1.0e5), || false).unwrap();
    let view_rwgs = rx_rwgs
        .advance_adiabatic(&amts_rwgs, v_rwgs, Temperature::new(t0_rwgs), Time::new(1.0e5), || false)
        .expect("RWGS emergent 2-step adiabatic reactor");
    let t_fin_rwgs = view_rwgs.temperature().value();
    let n_co_rwgs = sp_amount_in(&mech_hcooh, view_rwgs.amounts(), "CO");
    let n_h2o_rwgs = sp_amount_in(&mech_hcooh, view_rwgs.amounts(), "H2O");
    let n_h2_rwgs = sp_amount_in(&mech_hcooh, view_rwgs.amounts(), "H2");
    let n_co2_rwgs = sp_amount_in(&mech_hcooh, view_rwgs.amounts(), "CO2");
    let q_rwgs = (n_co_rwgs * n_h2o_rwgs) / (n_h2_rwgs * n_co2_rwgs);
    let g_of = |c: &CompiledNasa9Species, t: f64| c.model.evaluate_properties(Temperature::new(t)).unwrap().g().value();
    let dg_rwgs_fin = (g_of(&c_co, t_fin_rwgs) + g_of(&c_h2o, t_fin_rwgs))
        - (g_of(&c_h2, t_fin_rwgs) + g_of(&c_co2, t_fin_rwgs));
    let k_rwgs_fin = (-dg_rwgs_fin / (UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_fin_rwgs)).exp();
    let rwgs_eq_rel_err = (q_rwgs - k_rwgs_fin).abs() / k_rwgs_fin;
    assert!(n_co_rwgs > 1.0e-5 && n_h2o_rwgs > 1.0e-5, "RWGS must form CO+H2O via HCOOH");
    assert!(rwgs_eq_rel_err < 1.0e-4, "RWGS Q={q_rwgs:.8e} vs K={k_rwgs_fin:.8e}");
    assert!(view_rwgs.balance().entropy_change_j_k > 0.0);
    assert!(view_rwgs.balance().maximum_relative_element_residual < 1.0e-11);

    // Honest MAE vs pinned live `gri30::cantera_gri30` (300 K lower bound -> compare at 300.0 K!).
    let gri = cantera_gri30(Gri30Calorics::ContinuousAt300K).expect("GRI-3.0 loads");
    let gri_model = |name: &str| {
        gri.thermodynamics()
            .models()
            .iter()
            .find(|m| m.species().as_str() == name)
            .unwrap_or_else(|| panic!("missing GRI-3.0 species '{name}'"))
    };
    let t_cmp = Temperature::new(300.0);
    let mut sum_abs_ds = 0.0_f64;
    let mut sum_abs_dh = 0.0_f64;
    let cmp_pairs: &[(&str, &CompiledNasa9Species)] = &[
        ("H2", &c_h2),
        ("H2O", &c_h2o),
        ("CO", &c_co),
        ("CO2", &c_co2),
        ("HCN", &c_hcn),
    ];
    let mut gri_rows = Vec::new();
    for &(name, comp) in cmp_pairs {
        let gm = gri_model(name);
        let p_ref_gri = gm.convention().reference_pressure().value();
        let gp = gm.evaluate_properties(t_cmp).unwrap();
        let cp = comp.model.evaluate_properties(t_cmp).unwrap();
        // Align GRI-3.0 reference pressure (1 atm or 1 bar) exactly to 1 bar before comparing S°!
        let s_gri_1bar = gp.s().value() + R_GAS * (p_ref_gri / STANDARD_PRESSURE_1BAR_PA).ln();
        let ds = cp.s().value() - s_gri_1bar;
        let dh = (cp.h().value() - gp.h().value()) / 1_000.0;
        assert!(
            ds.abs() <= 3.0,
            "S°(300 K) mismatch for {name}: DFT={:.2} vs GRI-3.0(1bar)={:.2} J/(mol K)",
            cp.s().value(),
            s_gri_1bar
        );
        sum_abs_ds += ds.abs();
        sum_abs_dh += dh.abs();
        gri_rows.push(format!(
            "{{\"species\":\"{name}\",\"s_300k_dft\":{:.4},\"s_300k_gri30_1bar\":{s_gri_1bar:.4},\"ds_j_mol_k\":{ds:.4},\"h_300k_dft_kj\":{:.4},\"h_300k_gri30_kj\":{:.4},\"dh_kj_mol\":{dh:.4}}}",
            cp.s().value(),
            cp.h().value() / 1_000.0,
            gp.h().value() / 1_000.0,
        ));
    }
    let mae_s = sum_abs_ds / (cmp_pairs.len() as f64);
    let mae_dhf = sum_abs_dh / (cmp_pairs.len() as f64);
    let dh_rwgs_dft = (c_co.datum.dhf_298k_kj_mol + c_h2o.datum.dhf_298k_kj_mol)
        - (c_h2.datum.dhf_298k_kj_mol + c_co2.datum.dhf_298k_kj_mol);
    let dh_rwgs_gri = ((gri_model("CO").evaluate_properties(t_cmp).unwrap().h().value()
        + gri_model("H2O").evaluate_properties(t_cmp).unwrap().h().value())
        - (gri_model("H2").evaluate_properties(t_cmp).unwrap().h().value()
            + gri_model("CO2").evaluate_properties(t_cmp).unwrap().h().value()))
        / 1_000.0;

    let elapsed_s = t0.elapsed().as_secs_f64();
    eprintln!(
        "E2E_RXN5_RWGS_PASS dH_dft={dh_rwgs_dft:.2} dH_gri30={dh_rwgs_gri:.2}kJ/mol mae_S={mae_s:.2}J/(mol K) mae_dHf={mae_dhf:.2}kJ/mol Q_err={rwgs_eq_rel_err:.2e} elapsed={elapsed_s:.1}s"
    );

    let mut cards_json = String::new();
    for (idx, c) in [&c_hcn, &c_hnc, &c_h2, &c_h2o, &c_co, &c_co2, &c_hcooh, &c_hf_0, &c_h_0, &c_f_0, &c_fm_0, &c_clm_0, &c_ch3cl_0, &c_ch3f_0].iter().enumerate() {
        if idx > 0 {
            cards_json.push(',');
        }
        let _ = write!(
            cards_json,
            "{{\"species\":\"{}\",\"method\":\"{}\",\"basis\":\"{}\",\"sigma_rot\":{},\"dhf_298k_kj_mol\":{:.4},\"s_298k_1bar_j_mol_k\":{:.4},\"cp_298k_j_mol_k\":{:.4},\"seam_err_cp\":{:.3e},\"seam_err_h\":{:.3e},\"seam_err_s\":{:.3e},\"min_cv_j_mol_k\":{:.4},\"card_blake3\":\"{}\"}}",
            c.species_id, c.method_label, c.basis_label, c.sigma_rot,
            c.datum.dhf_298k_kj_mol, c.rrho_298.s_total_j_mol_k, c.rrho_298.cp_j_mol_k,
            c.seam_err_cp_over_r, c.seam_err_h_over_rt, c.seam_err_s_over_r,
            c.min_cv_j_mol_k, c.card_blake3
        );
    }

    println!("===ABINITIO_TO_REACTOR_JSON_BEGIN===");
    println!(
        "{{\"schema\":\"fchem.fw54.abinitio_to_reactor_e2e.v1\",\"fw_bead\":\"FW-54.09\",\"stage\":\"fw54/e2e-abinitio-reactor/run\",\"origin\":\"Computed\",\"claim_class\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"elapsed_s\":{elapsed_s:.3},\"reactions\":{{\"hcn_isom\":{{\"imag_cm_inv\":{imag_hcn:.2},\"t0_k\":{t0_hcn:.1},\"t_final_k\":{t_fin_hcn:.4},\"ratio_hnc_hcn\":{ratio_kin:.10},\"k_eq_analytic\":{k_analytic:.10},\"rel_err_analytic\":{hcn_eq_rel_err:.4e},\"rel_err_gibbs\":{hcn_gibbs_rel_err:.4e},\"entropy_change_j_k\":{:.6},\"min_step_entropy_j_k\":{:.4e}}},\"h2_plus_f\":{{\"method\":\"uks-pbe0/def2-svp\",\"imag_cm_inv\":{imag_h2f:.2},\"dh_298k_kj_mol\":{dh_h2f_pbe0:.4},\"t0_k\":{t0_h2f:.1},\"t_final_k\":{t_fin_h2f:.2},\"hf_mol\":{n_hf_fin:.6},\"entropy_change_j_k\":{:.6}}},\"sn2_f_ch3cl\":{{\"basis\":\"6-31+g*(cart)\",\"imag_cm_inv\":{imag_sn2:.2},\"dh_298k_pbe_kj_mol\":{dh_sn2_pbe:.4},\"dh_298k_pbe0_kj_mol\":{dh_sn2_pbe0:.4},\"t0_k\":{t0_sn2:.1},\"t_final_k\":{t_fin_sn2:.2},\"ch3f_mol\":{n_ch3f_fin:.6},\"charge_residual\":{:.3e},\"eq_ch3f_with_na_spectator\":{eq_ch3f:.6}}},\"hcooh_branching\":{{\"imag_dehyd_cm_inv\":{imag_dehyd:.2},\"imag_dehydrog_cm_inv\":{imag_dehydrog:.2},\"de_barrier_dehyd_kj_mol\":{:.4},\"de_barrier_dehydrog_kj_mol\":{:.4},\"note\":\"PBE/def2-SVP favors dehydrogenation over dehydration (small-basis PBE overbinds CO2 vs CO+H2O); reported honestly without fudging.\",\"sweep\":[{}]}},\"rwgs_via_hcooh\":{{\"t0_k\":{t0_rwgs:.1},\"t_final_k\":{t_fin_rwgs:.2},\"q_rwgs\":{q_rwgs:.8e},\"k_rwgs\":{k_rwgs_fin:.8e},\"rel_err\":{rwgs_eq_rel_err:.4e},\"dh_298k_pbe_def2_kj_mol\":{dh_rwgs_dft:.4},\"dh_300k_gri30_kj_mol\":{dh_rwgs_gri:.4}}}}},\"gri30_honest_benchmark\":{{\"temp_k\":300.0,\"mae_s_j_mol_k\":{mae_s:.4},\"mae_h_kj_mol\":{mae_dhf:.4},\"species\":[{}]}},\"compiled_cards\":[{cards_json}]}}",
        bal_hcn.entropy_change_j_k,
        bal_hcn.minimum_step_entropy_change_j_k,
        view_h2f.balance().entropy_change_j_k,
        view_sn2.balance().maximum_relative_charge_residual,
        rate_dehyd.delta_e_barrier_kj_mol,
        rate_dehydrog.delta_e_barrier_kj_mol,
        sweep_json.join(","),
        gri_rows.join(","),
    );
    println!("===ABINITIO_TO_REACTOR_JSON_END===");
}

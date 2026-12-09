#![forbid(unsafe_code)]
//! Integration & oracle verification suite for `FW-54.08` (IDPP + CI-NEB + P-RFO local TS
//! refinement + exact Eckart Hessian `n_imag == 1` + mass-weighted ±IRC basin confirmation).
//!
//! Offline reference oracle: frozen PySCF 2.15.0 (Apache-2.0) `tests/oracles/ts_thermo_ref.json`
//! used ONLY for post-convergence validation (every CI-NEB search starts strictly blind from
//! reactant and product endpoint geometries — NEVER seeded from the reference TS!).

use std::fmt::Write as _;
use std::time::Instant;

use fchem_molgraph::read_smiles;
use r004_abinitio::basis::{BasisName, build_molecular_basis};
use r004_abinitio::dft::{
    DftConfig, GridPreset, XcFunctional, build_molecular_grid, run_dft_with_uks_guess,
};
use r004_abinitio::grad::{
    AtomIsotope, OptConfig, OptResult, QmEngineSpec, QuantumMethodSpec, analyze_harmonic_hessian,
    compute_cartesian_hessian_fd, compute_dft_gradient_with_d3, optimize_geometry_qm,
    resolve_isotope_masses_da,
};
use r004_abinitio::integrals::{EriEngine, compute_1e_integrals};
use r004_abinitio::scf::ScfError;
use r004_abinitio::neb::{
    BasinIdKind, CiNebConfig, IdppConfig, IrcConfig, PrfoConfig, REFUSAL_BARRIER_STATE_MISMATCH,
    ReferenceBasin, TsConfirmConfig, compute_brauman_report, confirm_from_harmonic,
    confirm_transition_state_with_eval, format_xyz_trajectory, generate_idpp_band,
    muller_brown_eval, muller_brown_hessian, perceive_basin_identity, qm_eval_fn,
    refine_ts_prfo_nd, run_ci_neb_nd, signed_umbrella_volume,
};
use r004_abinitio::units::HARTREE_TO_KJ_MOL;
use r004_abinitio::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

fn opt_qm(
    zs: &[u8],
    coords: &[[f64; 3]],
    spec: &QmEngineSpec,
    opt_cfg: &OptConfig,
) -> Result<OptResult, ScfError> {
    let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(coords.iter().copied()).collect();
    optimize_geometry_qm(&atoms, spec, opt_cfg)
}

fn flatten(c: &[[f64; 3]]) -> Vec<f64> {
    let mut out = Vec::with_capacity(3 * c.len());
    for p in c {
        out.extend_from_slice(p);
    }
    out
}

fn unflatten(v: &[f64]) -> Vec<[f64; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

fn dft_spec(
    basis: BasisName,
    ang: AngularConvention,
    func: XcFunctional,
    charge: i32,
    spin_2s: u32,
    preset: GridPreset,
    n_threads: usize,
) -> QmEngineSpec {
    let mut cfg = if spin_2s > 0 {
        let mut u = DftConfig::uks(func, charge, spin_2s);
        // Enable variational near-degenerate beta-hole search on open-shell radicals
        // (prevents C_s trapping onto excited 2A'' roots in F(2P) + H2).
        u.uks_beta_hole_window_eh = 0.50;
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

#[test]
fn fw54_08_muller_brown_idpp_molgraph_and_planted_negatives() {
    // 1. 2-D Analytical Müller-Brown saddles S1 and S2 via blind CI-NEB + P-RFO (< 1e-6 parity).
    let m1 = vec![-0.558_223_634_633_024, 1.441_725_841_804_669];
    let m2 = vec![-0.050_010_822_998_782, 0.466_694_104_872_562];
    let m3 = vec![0.623_499_404_930_878, 0.028_037_758_528_686];
    let s1_exact = [-0.822_001_558_732_732, 0.624_312_802_814_871];
    let s2_exact = [0.212_486_582_000_662, 0.292_988_325_107_368];

    let lin_band = |a: &[f64], b: &[f64], n: usize| -> Vec<Vec<f64>> {
        (0..n)
            .map(|k| {
                let f = (k as f64) / ((n - 1) as f64);
                vec![(1.0 - f) * a[0] + f * b[0], (1.0 - f) * a[1] + f * b[1]]
            })
            .collect()
    };
    let mb_eval = |x: &[f64]| {
        let (v, g) = muller_brown_eval(x[0], x[1]);
        Ok((v, vec![g[0], g[1]]))
    };
    let mb_neb_cfg = CiNebConfig {
        spring_k: 400.0,
        climb_trigger: 15.0,
        climb_force_after_iter: Some(30),
        enable_climbing: true,
        force_tol: 0.5,
        max_iter: 400,
        max_step: 0.08,
        fire_dt: 0.01,
        fire_dt_max: 0.05,
        remove_3d_translation: false,
    };
    let mb_prfo_cfg = PrfoConfig {
        grad_tol: 1.0e-10,
        rms_tol: 1.0e-10,
        max_steps: 40,
        trust_radius: 0.15,
        min_trust_radius: 1.0e-6,
        hess_fd_step: 1.0e-5,
        hess_refresh_every: 4,
        project_3d_rigid: false,
    };

    let neb1 = run_ci_neb_nd(&lin_band(&m1, &m2, 11), &mb_neb_cfg, mb_eval).expect("MB S1 NEB");
    let ts1 = refine_ts_prfo_nd(
        &neb1.images[neb1.climbing_index],
        Some(&neb1.climbing_tangent),
        &mb_prfo_cfg,
        mb_eval,
    )
    .expect("MB S1 P-RFO");
    assert!(ts1.converged);
    let err_s1 = ((ts1.coords[0] - s1_exact[0]).powi(2) + (ts1.coords[1] - s1_exact[1]).powi(2)).sqrt();
    assert!(err_s1 < 1.0e-6, "MB S1 err={err_s1:.3e} got {:?}", ts1.coords);
    let h1 = muller_brown_hessian(ts1.coords[0], ts1.coords[1]);
    let det1 = h1[0] * h1[3] - h1[1] * h1[2];
    assert!(det1 < 0.0, "MB S1 must have exactly 1 negative eigenvalue (det={det1})");

    // Microscopic reversibility on Müller-Brown (M2 -> M1 recovers identical S1).
    let neb1_rev = run_ci_neb_nd(&lin_band(&m2, &m1, 11), &mb_neb_cfg, mb_eval).expect("MB S1 rev");
    let ts1_rev = refine_ts_prfo_nd(
        &neb1_rev.images[neb1_rev.climbing_index],
        Some(&neb1_rev.climbing_tangent),
        &mb_prfo_cfg,
        mb_eval,
    )
    .expect("MB S1 rev P-RFO");
    assert!((ts1.energy - ts1_rev.energy).abs() < 1.0e-10);

    let neb2 = run_ci_neb_nd(&lin_band(&m2, &m3, 11), &mb_neb_cfg, mb_eval).expect("MB S2 NEB");
    let ts2 = refine_ts_prfo_nd(
        &neb2.images[neb2.climbing_index],
        Some(&neb2.climbing_tangent),
        &mb_prfo_cfg,
        mb_eval,
    )
    .expect("MB S2 P-RFO");
    assert!(ts2.converged);
    let err_s2 = ((ts2.coords[0] - s2_exact[0]).powi(2) + (ts2.coords[1] - s2_exact[1]).powi(2)).sqrt();
    assert!(err_s2 < 1.0e-6, "MB S2 err={err_s2:.3e} got {:?}", ts2.coords);
    let h2 = muller_brown_hessian(ts2.coords[0], ts2.coords[1]);
    assert!(h2[0] * h2[3] - h2[1] * h2[2] < 0.0);
    eprintln!(
        "MB_PASS S1=({:.8},{:.8}) err={err_s1:.2e} V={:.6} | S2=({:.8},{:.8}) err={err_s2:.2e} V={:.6}",
        ts1.coords[0], ts1.coords[1], ts1.energy, ts2.coords[0], ts2.coords[1], ts2.energy
    );

    // 2. IDPP collinear clash detection & avoidance on HCN -> HNC vs non-clashing H2 + F -> HF + H.
    let hcn_r = [[0.0, 0.0, -2.04], [0.0, 0.0, 0.0], [0.0, 0.0, 2.20]];
    let hnc_p = [[0.0, 0.0, 4.10], [0.0, 0.0, 0.0], [0.0, 0.0, 2.22]];
    let idpp_hcn = generate_idpp_band(
        &hcn_r,
        &hnc_p,
        &IdppConfig {
            kabsch_align: false,
            ..IdppConfig::default()
        },
    )
    .expect("HCN IDPP");
    assert!(idpp_hcn.transverse_kick_applied, "collinear HCN->HNC must trigger transverse kick");
    assert!(idpp_hcn.min_pair_dist_linear_bohr < 0.4);
    assert!(
        idpp_hcn.min_pair_dist_idpp_bohr > 1.5,
        "IDPP must eliminate H-C/H-N crash (got {:.3} Bohr)",
        idpp_hcn.min_pair_dist_idpp_bohr
    );

    let h2f_r = [[0.0, 0.0, -1.43], [0.0, 0.0, 0.0], [0.0, 0.0, 4.2]];
    let h2f_p = [[0.0, 0.0, -4.2], [0.0, 0.0, 0.0], [0.0, 0.0, 1.75]];
    let idpp_h2f = generate_idpp_band(&h2f_r, &h2f_p, &IdppConfig::default()).expect("H2+F IDPP");
    assert!(!idpp_h2f.transverse_kick_applied, "non-clashing H2+F needs no kick");

    // 3. Exact 3-D -> fchem-molgraph MoleculeId parity vs read_smiles + open-shell adjacency fallback.
    let id_hcn = perceive_basin_identity(&[1, 6, 7], &hcn_r, 0, 0).unwrap();
    let id_hnc = perceive_basin_identity(&[1, 6, 7], &hnc_p, 0, 0).unwrap();
    assert_eq!(id_hcn.kind, BasinIdKind::MolGraphMoleculeId);
    assert_eq!(id_hnc.kind, BasinIdKind::MolGraphMoleculeId);
    assert_eq!(
        id_hcn.primary_id(),
        read_smiles("C#N").unwrap().id().unwrap().to_string()
    );
    assert_eq!(
        id_hnc.primary_id(),
        read_smiles("[C-]#[NH+]").unwrap().id().unwrap().to_string()
    );
    assert!(!id_hcn.matches(&id_hnc));

    // Open-shell H2 + F vs HF + H permutation invariance.
    let id_h2f_a = perceive_basin_identity(&[1, 1, 9], &h2f_r, 0, 1).unwrap();
    let h2f_r_swap = [h2f_r[1], h2f_r[0], h2f_r[2]];
    let id_h2f_b = perceive_basin_identity(&[1, 1, 9], &h2f_r_swap, 0, 1).unwrap();
    let id_hfh = perceive_basin_identity(&[1, 1, 9], &h2f_p, 0, 1).unwrap();
    assert_eq!(id_h2f_a.kind, BasinIdKind::CovalentAdjacencyGraph);
    assert!(id_h2f_a.matches(&id_h2f_b));
    assert!(!id_h2f_a.matches(&id_hfh));

    // 4. Planted Negatives — every invalid TS MUST refuse FCHEM-RUNG-BARRIER-STATE-MISMATCH!
    let zs_tri = [8u8, 1, 1];
    let isos_tri: Vec<AtomIsotope> = zs_tri.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let masses_tri = resolve_isotope_masses_da(&isos_tri).unwrap();
    let tri_r0 = [[0.0, 0.0, 0.0], [0.0, 1.43, 1.16], [0.0, -1.43, 1.16]];
    let tri_id = perceive_basin_identity(&zs_tri, &tri_r0, 0, 0).unwrap();
    let fake_r = ReferenceBasin {
        label: "R".to_owned(),
        coords_bohr: tri_r0.to_vec(),
        energy_eh: 0.0,
        identity: tri_id.clone(),
    };
    let fake_p = ReferenceBasin {
        label: "P".to_owned(),
        coords_bohr: [[0.0, 0.0, 0.0], [0.0, 3.8, 0.0], [0.0, -3.8, 0.0]].to_vec(),
        energy_eh: -0.1,
        identity: perceive_basin_identity(
            &zs_tri,
            &[[0.0, 0.0, 0.0], [0.0, 3.8, 0.0], [0.0, -3.8, 0.0]],
            0,
            0,
        )
        .unwrap(),
    };

    // PN-1: 0-imaginary minimum (isotropic positive Hessian k = +0.5 Ha/Bohr^2).
    let mut h_min = vec![0.0_f64; 81];
    for i in 0..9 {
        h_min[i * 9 + i] = 0.5;
    }
    let harm_min = analyze_harmonic_hessian(&tri_r0, &masses_tri, &h_min, -50.0).unwrap();
    assert_eq!(harm_min.n_imaginary, 0);
    let err_min = confirm_from_harmonic(
        &zs_tri,
        &masses_tri,
        &tri_r0,
        0.0,
        0.0,
        harm_min,
        &fake_r,
        &fake_p,
        0,
        0,
        &TsConfirmConfig::default(),
        &mut |_| Ok((0.0, vec![[0.0; 3]; 3])),
    )
    .unwrap_err();
    assert_eq!(err_min.code, REFUSAL_BARRIER_STATE_MISMATCH);

    // PN-2: 2nd-order saddle (all 3 internal modes negative: k = -0.5 Ha/Bohr^2).
    let mut h_s2 = vec![0.0_f64; 81];
    for i in 0..9 {
        h_s2[i * 9 + i] = -0.5;
    }
    let harm_s2 = analyze_harmonic_hessian(&tri_r0, &masses_tri, &h_s2, -50.0).unwrap();
    assert!(harm_s2.n_imaginary >= 2);
    let err_s2_ref = confirm_from_harmonic(
        &zs_tri,
        &masses_tri,
        &tri_r0,
        0.0,
        0.0,
        harm_s2,
        &fake_r,
        &fake_p,
        0,
        0,
        &TsConfirmConfig::default(),
        &mut |_| Ok((0.0, vec![[0.0; 3]; 3])),
    )
    .unwrap_err();
    assert_eq!(err_s2_ref.code, REFUSAL_BARRIER_STATE_MISMATCH);

    // PN-3: 1st-order saddle with disconnected IRC (symmetric double-well on O-H1 - O-H2 returning
    // to two H2O basins, neither matching dissociated `fake_p`!).
    let double_well = |c: &[[f64; 3]]| -> Result<(f64, Vec<[f64; 3]>), _> {
        let mut e = 0.0_f64;
        let mut g = vec![[0.0_f64; 3]; 3];
        // Harmonic anchor on atoms keeping H2O bonded, plus 1-D double well along y_1 + y_2.
        let q = (c[1][1] - tri_r0[1][1]) + (c[2][1] - tri_r0[2][1]);
        // V_dw(q) = -0.25 q^2 + 1.0 q^4 (TS at q=0, minima at q = ±sqrt(0.125) ~= ±0.35 Bohr).
        e += -0.25 * q * q + q.powi(4);
        let dv_dq = -0.5 * q + 4.0 * q.powi(3);
        g[1][1] += dv_dq;
        g[2][1] += dv_dq;
        // Restoring harmonic term on orthogonal coordinates (and COM).
        let k_stiff = 0.6;
        for a in 0..3 {
            for k in 0..3 {
                let d = c[a][k] - tri_r0[a][k];
                if (a == 1 || a == 2) && k == 1 {
                    let anti = (c[1][1] - tri_r0[1][1]) - (c[2][1] - tri_r0[2][1]);
                    let sgn = if a == 1 { 1.0 } else { -1.0 };
                    e += 0.25 * k_stiff * anti * anti;
                    g[a][k] += sgn * 0.5 * k_stiff * anti;
                } else {
                    e += 0.5 * k_stiff * d * d;
                    g[a][k] += k_stiff * d;
                }
            }
        }
        Ok((e, g))
    };
    let err_disc = confirm_transition_state_with_eval(
        &isos_tri,
        &tri_r0,
        &fake_r,
        &fake_p,
        (0, 0),
        &TsConfirmConfig::default(),
        double_well,
    )
    .unwrap_err();
    assert_eq!(err_disc.code, REFUSAL_BARRIER_STATE_MISMATCH);

    // PN-4: non-stationary geometry (max|g| = 5e-3 >= 1e-4).
    let displaced = [[0.0, 0.0, 0.0], [0.0, 1.50, 1.16], [0.0, -1.43, 1.16]];
    let err_ns = confirm_transition_state_with_eval(
        &isos_tri,
        &displaced,
        &fake_r,
        &fake_p,
        (0, 0),
        &TsConfirmConfig::default(),
        double_well,
    )
    .unwrap_err();
    assert_eq!(err_ns.code, REFUSAL_BARRIER_STATE_MISMATCH);

    eprintln!("PLANTED_NEGATIVES_PASS 4/4 refused {REFUSAL_BARRIER_STATE_MISMATCH}");
}

#[test]
fn fw54_08_live_qm_hcn_h2f_and_sn2_walden_inversion() {
    let t_start = Instant::now();
    let n_threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get().clamp(1, 8));

    // -----------------------------------------------------------------------
    // 1. HCN <=> HNC isomerization (RKS-PBE / def2-SVP, sph) + reverse search
    // -----------------------------------------------------------------------
    let zs_hcn = [1u8, 6, 7];
    let iso_hcn: Vec<AtomIsotope> = zs_hcn.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let spec_hcn = dft_spec(
        BasisName::Def2Svp,
        AngularConvention::Sph,
        XcFunctional::Pbe,
        0,
        0,
        GridPreset::Medium,
        n_threads,
    );
    let spec_hcn_coarse = dft_spec(
        BasisName::Def2Svp,
        AngularConvention::Sph,
        XcFunctional::Pbe,
        0,
        0,
        GridPreset::Coarse,
        n_threads,
    );
    let opt_cfg = OptConfig {
        max_steps: 40,
        max_grad_tol: 5.0e-5,
        rms_grad_tol: 2.5e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: true,
        ..OptConfig::default()
    };
    let hcn_init = [[0.0, 0.0, -2.04], [0.0, 0.0, 0.0], [0.0, 0.0, 2.20]];
    let hnc_init = [[0.0, 0.0, 4.12], [0.0, 0.0, 0.0], [0.0, 0.0, 2.22]];
    let opt_hcn = opt_qm(&zs_hcn, &hcn_init, &spec_hcn, &opt_cfg).expect("opt HCN");
    let opt_hnc = opt_qm(&zs_hcn, &hnc_init, &spec_hcn, &opt_cfg).expect("opt HNC");
    let ref_hcn = ReferenceBasin {
        label: "HCN".to_owned(),
        coords_bohr: opt_hcn.final_coords_bohr.clone(),
        energy_eh: opt_hcn.final_energy_eh,
        identity: perceive_basin_identity(&zs_hcn, &opt_hcn.final_coords_bohr, 0, 0).unwrap(),
    };
    let ref_hnc = ReferenceBasin {
        label: "HNC".to_owned(),
        coords_bohr: opt_hnc.final_coords_bohr.clone(),
        energy_eh: opt_hnc.final_energy_eh,
        identity: perceive_basin_identity(&zs_hcn, &opt_hnc.final_coords_bohr, 0, 0).unwrap(),
    };

    let idpp_fwd = generate_idpp_band(
        &ref_hcn.coords_bohr,
        &ref_hnc.coords_bohr,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            transverse_kick_bohr: 0.9,
            ..IdppConfig::default()
        },
    )
    .expect("IDPP HCN->HNC");
    assert!(idpp_fwd.transverse_kick_applied);
    let init_fwd: Vec<Vec<f64>> = idpp_fwd.images_bohr.iter().map(|im| flatten(im)).collect();
    let neb_cfg_hcn = CiNebConfig {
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
    };
    let neb_fwd = run_ci_neb_nd(&init_fwd, &neb_cfg_hcn, |x| {
        let (e, g) = qm_eval_fn(&zs_hcn, &unflatten(x), &spec_hcn_coarse)?;
        Ok((e, flatten(&g)))
    })
    .expect("CI-NEB HCN->HNC");
    let prfo_cfg = PrfoConfig {
        grad_tol: 8.0e-5,
        rms_tol: 4.0e-5,
        max_steps: 20,
        trust_radius: 0.14,
        hess_refresh_every: 6,
        ..PrfoConfig::default()
    };
    let prfo_fwd = refine_ts_prfo_nd(
        &neb_fwd.images[neb_fwd.climbing_index],
        Some(&neb_fwd.climbing_tangent),
        &prfo_cfg,
        |x| {
            let (e, g) = qm_eval_fn(&zs_hcn, &unflatten(x), &spec_hcn)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("P-RFO HCN->HNC");
    assert!(prfo_fwd.converged, "HCN TS P-RFO did not converge: max|g|={:.3e}", prfo_fwd.max_abs_grad);
    let ts_hcn_coords = unflatten(&prfo_fwd.coords);
    let conf_hcn = confirm_transition_state_with_eval(
        &iso_hcn,
        &ts_hcn_coords,
        &ref_hcn,
        &ref_hnc,
        (0, 0),
        &TsConfirmConfig::default(),
        |c| qm_eval_fn(&zs_hcn, c, &spec_hcn),
    )
    .expect("confirm HCN<=>HNC TS");
    assert_eq!(conf_hcn.epistemic, EpistemicColor::Estimated);
    assert_eq!(conf_hcn.provenance, PROVENANCE_TAG);
    assert!(!conf_hcn.admitted && !conf_hcn.writes_to_chemdb);
    assert!(conf_hcn.ts_max_abs_grad < 1.0e-4);
    assert!(
        conf_hcn.imag_freq_cm_inv < -950.0 && conf_hcn.imag_freq_cm_inv > -1250.0,
        "unexpected HCN imag freq {}",
        conf_hcn.imag_freq_cm_inv
    );
    assert!(conf_hcn.thermocycle_residual_eh < 1.0e-12);
    // Match frozen PySCF 2.15.0 ts_hcn_hnc_def2 (E = -93.16403741 Ha, imag = -1077.32 cm^-1).
    let pyscf_hcn_ts_e = -93.164_037_407_504_14_f64;
    let pyscf_hcn_ts_imag = -1_077.324_775_237_972_3_f64;
    assert!(
        (conf_hcn.ts_energy_eh - pyscf_hcn_ts_e).abs() < 1.0e-4,
        "HCN TS E mismatch vs PySCF: {:.8} vs {:.8}",
        conf_hcn.ts_energy_eh,
        pyscf_hcn_ts_e
    );
    assert!(
        (conf_hcn.imag_freq_cm_inv - pyscf_hcn_ts_imag).abs() < 25.0,
        "HCN TS imag mismatch vs PySCF: {:.2} vs {:.2}",
        conf_hcn.imag_freq_cm_inv,
        pyscf_hcn_ts_imag
    );

    // Microscopic reversibility: independent reverse blind band HNC -> HCN!
    let idpp_rev = generate_idpp_band(
        &ref_hnc.coords_bohr,
        &ref_hcn.coords_bohr,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            transverse_kick_bohr: 0.9,
            ..IdppConfig::default()
        },
    )
    .expect("IDPP HNC->HCN");
    let init_rev: Vec<Vec<f64>> = idpp_rev.images_bohr.iter().map(|im| flatten(im)).collect();
    let neb_rev = run_ci_neb_nd(&init_rev, &neb_cfg_hcn, |x| {
        let (e, g) = qm_eval_fn(&zs_hcn, &unflatten(x), &spec_hcn_coarse)?;
        Ok((e, flatten(&g)))
    })
    .expect("CI-NEB HNC->HCN");
    let prfo_rev = refine_ts_prfo_nd(
        &neb_rev.images[neb_rev.climbing_index],
        Some(&neb_rev.climbing_tangent),
        &prfo_cfg,
        |x| {
            let (e, g) = qm_eval_fn(&zs_hcn, &unflatten(x), &spec_hcn)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("P-RFO HNC->HCN");
    assert!(prfo_rev.converged);
    let hcn_rev_diff_eh = (prfo_rev.energy - conf_hcn.ts_energy_eh).abs();
    assert!(
        hcn_rev_diff_eh < 1.0e-5,
        "microscopic reversibility failed: |E_rev - E_fwd| = {hcn_rev_diff_eh:.3e} Ha"
    );
    eprintln!(
        "TS_HCN_PASS E_ts={:.8} imag={:.2} cm^-1 dE_fwd={:.2} dE_rev={:.2} kJ/mol rev_diff={hcn_rev_diff_eh:.2e} Ha",
        conf_hcn.ts_energy_eh,
        conf_hcn.imag_freq_cm_inv,
        conf_hcn.forward_barrier_kj_mol,
        conf_hcn.reverse_barrier_kj_mol
    );

    // -----------------------------------------------------------------------
    // 2. Open-shell doublet H2 + F -> HF + H (UKS-PBE0 / def2-SVP, charge=0, mult=2)
    //    (Matches ts_thermo_ref.json opt_method="uks-pbe0": hybrid exchange gives the genuine
    //     early bent transition state, avoiding pure-PBE self-interaction barrier collapse.)
    // -----------------------------------------------------------------------
    let zs_h2f = [1u8, 1, 9];
    let iso_h2f: Vec<AtomIsotope> = zs_h2f.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let spec_h2f = dft_spec(
        BasisName::Def2Svp,
        AngularConvention::Sph,
        XcFunctional::Pbe0,
        0,
        1,
        GridPreset::Medium,
        n_threads,
    );
    let mut spec_h2f_coarse = dft_spec(
        BasisName::Def2Svp,
        AngularConvention::Sph,
        XcFunctional::Pbe0,
        0,
        1,
        GridPreset::Coarse,
        n_threads,
    );
    if let QuantumMethodSpec::Dft(ref mut dc) = spec_h2f_coarse.method {
        dc.conv_energy_eh = 1.0e-8;
        dc.conv_diis_rms = 1.0e-6;
    }
    // Optimize genuine entrance-channel pre-reaction van-der-Waals complex [H-H...F]
    // (d_FH > 4.4 Bohr, outside the ultra-early bent 1 2A' abstraction saddle at d_FH ~ 4.38 Bohr,
    // never starting in symmetry-trapped C_{2v} T-shape or seeding the TS!) and
    // post-reaction complex [H...H-F].
    let h2f_rc_init = [[0.0, 0.0, -0.72], [0.0, 0.0, 0.72], [0.0, 0.45, 6.10]];
    let h2f_pc_init = [[0.0, 0.0, -5.20], [0.0, 0.0, 0.0], [0.0, 0.35, 1.74]];
    let opt_vdw_cfg = OptConfig {
        max_steps: 65,
        max_grad_tol: 1.0e-5,
        rms_grad_tol: 5.0e-6,
        delta_e_tol: 1.0e-9,
        trust_radius_bohr: 0.08,
        fail_on_unconverged: false,
        ..OptConfig::default()
    };
    let opt_vdw_exit_cfg = OptConfig {
        max_steps: 160,
        max_grad_tol: 3.0e-6,
        rms_grad_tol: 1.5e-6,
        delta_e_tol: 1.0e-10,
        trust_radius_bohr: 0.25,
        fail_on_unconverged: false,
        ..OptConfig::default()
    };
    let opt_h2f_rc = opt_qm(&zs_h2f, &h2f_rc_init, &spec_h2f, &opt_vdw_cfg).expect("opt H2..F");
    let opt_h2f_pc = opt_qm(&zs_h2f, &h2f_pc_init, &spec_h2f, &opt_vdw_exit_cfg).expect("opt H..HF");
    let ref_h2f_r = ReferenceBasin {
        label: "H2...F".to_owned(),
        coords_bohr: opt_h2f_rc.final_coords_bohr.clone(),
        energy_eh: opt_h2f_rc.final_energy_eh,
        identity: perceive_basin_identity(&zs_h2f, &opt_h2f_rc.final_coords_bohr, 0, 1).unwrap(),
    };
    let ref_h2f_p = ReferenceBasin {
        label: "H...HF".to_owned(),
        coords_bohr: opt_h2f_pc.final_coords_bohr.clone(),
        energy_eh: opt_h2f_pc.final_energy_eh,
        identity: perceive_basin_identity(&zs_h2f, &opt_h2f_pc.final_coords_bohr, 0, 1).unwrap(),
    };
    let dist3 = |a: [f64; 3], b: [f64; 3]| -> f64 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    eprintln!(
        "TS_H2F_ENDPOINTS rc_E={:.8} conv={} iters={} rc_bonds={:?} dHH={:.3} dHF={:.3} dHF0={:.3} | pc_E={:.8} pc_bonds={:?} dHH={:.3} dHF={:.3}",
        ref_h2f_r.energy_eh,
        opt_h2f_rc.converged,
        opt_h2f_rc.iterations,
        ref_h2f_r.identity.bond_summary,
        dist3(ref_h2f_r.coords_bohr[0], ref_h2f_r.coords_bohr[1]),
        dist3(ref_h2f_r.coords_bohr[1], ref_h2f_r.coords_bohr[2]),
        dist3(ref_h2f_r.coords_bohr[0], ref_h2f_r.coords_bohr[2]),
        ref_h2f_p.energy_eh,
        ref_h2f_p.identity.bond_summary,
        dist3(ref_h2f_p.coords_bohr[0], ref_h2f_p.coords_bohr[1]),
        dist3(ref_h2f_p.coords_bohr[1], ref_h2f_p.coords_bohr[2]),
    );
    assert_eq!(ref_h2f_r.identity.kind, BasinIdKind::CovalentAdjacencyGraph);
    assert_eq!(ref_h2f_p.identity.kind, BasinIdKind::CovalentAdjacencyGraph);
    assert!(
        !ref_h2f_r.identity.matches(&ref_h2f_p.identity),
        "H2+F endpoints collapsed to same basin: rc={:?} pc={:?}",
        ref_h2f_r.identity.bond_summary,
        ref_h2f_p.identity.bond_summary
    );

    let idpp_h2f = generate_idpp_band(
        &ref_h2f_r.coords_bohr,
        &ref_h2f_p.coords_bohr,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            ..IdppConfig::default()
        },
    )
    .expect("IDPP H2+F");
    let init_h2f: Vec<Vec<f64>> = idpp_h2f.images_bohr.iter().map(|im| flatten(im)).collect();
    let neb_h2f_pre = run_ci_neb_nd(
        &init_h2f,
        &CiNebConfig {
            spring_k: 0.05,
            climb_trigger: 0.015,
            climb_force_after_iter: Some(6),
            enable_climbing: true,
            force_tol: 3.0e-3,
            max_iter: 20,
            max_step: 0.16,
            fire_dt: 0.5,
            fire_dt_max: 1.8,
            remove_3d_translation: true,
        },
        |x| {
            let (e, g) = qm_eval_fn(&zs_h2f, &unflatten(x), &spec_h2f_coarse)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("CI-NEB H2+F pre");
    let pre_c = unflatten(&neb_h2f_pre.images[neb_h2f_pre.climbing_index]);
    eprintln!(
        "TS_H2F_NEB_PRE iters={} conv={} climb_idx={} E={:.8} dHH={:.3} dHF={:.3} max_f={:.3e} elapsed={:.1}s",
        neb_h2f_pre.iterations,
        neb_h2f_pre.converged,
        neb_h2f_pre.climbing_index,
        neb_h2f_pre.energies[neb_h2f_pre.climbing_index],
        dist3(pre_c[0], pre_c[1]),
        dist3(pre_c[1], pre_c[2]),
        neb_h2f_pre.max_neb_force,
        t_start.elapsed().as_secs_f64()
    );
    for (idx, im) in neb_h2f_pre.images.iter().enumerate() {
        let c = unflatten(im);
        eprintln!(
            "TS_H2F_PRE_IM[{idx}] E={:.8} dHH={:.3} dHF={:.3} dHF0={:.3}",
            neb_h2f_pre.energies[idx],
            dist3(c[0], c[1]),
            dist3(c[1], c[2]),
            dist3(c[0], c[2]),
        );
    }
    let neb_h2f = run_ci_neb_nd(
        &neb_h2f_pre.images,
        &CiNebConfig {
            spring_k: 0.05,
            climb_trigger: 0.05,
            climb_force_after_iter: Some(0),
            enable_climbing: true,
            force_tol: 1.5e-3,
            max_iter: 12,
            max_step: 0.12,
            fire_dt: 0.5,
            fire_dt_max: 1.5,
            remove_3d_translation: true,
        },
        |x| {
            let (e, g) = qm_eval_fn(&zs_h2f, &unflatten(x), &spec_h2f)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("CI-NEB H2+F");
    let med_c = unflatten(&neb_h2f.images[neb_h2f.climbing_index]);
    eprintln!(
        "TS_H2F_NEB iters={} conv={} climb_idx={} E={:.8} dHH={:.3} dHF={:.3} max_f={:.3e} elapsed={:.1}s",
        neb_h2f.iterations,
        neb_h2f.converged,
        neb_h2f.climbing_index,
        neb_h2f.energies[neb_h2f.climbing_index],
        dist3(med_c[0], med_c[1]),
        dist3(med_c[1], med_c[2]),
        neb_h2f.max_neb_force,
        t_start.elapsed().as_secs_f64()
    );
    let prfo_h2f = refine_ts_prfo_nd(
        &neb_h2f.images[neb_h2f.climbing_index],
        Some(&neb_h2f.climbing_tangent),
        &PrfoConfig {
            grad_tol: 8.0e-5,
            rms_tol: 5.0e-5,
            max_steps: 25,
            trust_radius: 0.10,
            hess_refresh_every: 5,
            ..PrfoConfig::default()
        },
        |x| {
            let (e, g) = qm_eval_fn(&zs_h2f, &unflatten(x), &spec_h2f)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("P-RFO H2+F");
    let prfo_c = unflatten(&prfo_h2f.coords);
    eprintln!(
        "TS_H2F_PRFO steps={} conv={} E={:.8} gmax={:.3e} dHH={:.3} dHF={:.3} dHF0={:.3} elapsed={:.1}s",
        prfo_h2f.iterations,
        prfo_h2f.converged,
        prfo_h2f.energy,
        prfo_h2f.max_abs_grad,
        dist3(prfo_c[0], prfo_c[1]),
        dist3(prfo_c[1], prfo_c[2]),
        dist3(prfo_c[0], prfo_c[2]),
        t_start.elapsed().as_secs_f64()
    );
    assert!(prfo_h2f.converged, "H2+F TS P-RFO did not converge: max|g|={:.3e}", prfo_h2f.max_abs_grad);
    let ts_h2f_coords = unflatten(&prfo_h2f.coords);
    let h2f_masses = resolve_isotope_masses_da(&iso_h2f).unwrap();
    // Helper: evaluate UKS-PBE0 energy+gradient with optional adiabatic spin-density warm-start
    // (locks FD Hessian ±h displacements onto the exact converged 1 2A' determinant, matching
    // PySCF mf.kernel(dm0), and avoids cold-start root switching + 10x speedup on IRC quench!).
    struct WarmEval {
        e: f64,
        g: Vec<[f64; 3]>,
        pa: Vec<f64>,
        pb: Vec<f64>,
    }
    struct PrevIrc {
        coords: Vec<[f64; 3]>,
        pa: Vec<f64>,
        pb: Vec<f64>,
    }
    let eval_h2f_warm = |c: &[[f64; 3]], guess: Option<(&[f64], &[f64])>| -> Result<WarmEval, ScfError> {
        let QuantumMethodSpec::Dft(cfg) = spec_h2f.method else {
            unreachable!();
        };
        let atoms: Vec<(u8, [f64; 3])> = zs_h2f.iter().copied().zip(c.iter().copied()).collect();
        let basis = build_molecular_basis(spec_h2f.basis, spec_h2f.angular_override, &atoms)
            .map_err(|e| ScfError {
                code: e.code,
                message: e.message,
                remediation: e.remediation,
            })?;
        let one_e = compute_1e_integrals(&basis, &atoms, cfg.dipole_origin_bohr)?;
        let eri = EriEngine::build(&basis, cfg.eri_config)?;
        let grid = build_molecular_grid(&atoms, cfg.grid_preset, cfg.radial_scheme, cfg.grid_prune_tol)?;
        let dft = match guess {
            Some(g) => run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, Some(g))
                .or_else(|_| run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, None))?,
            None => run_dft_with_uks_guess(&basis, &atoms, &one_e, &eri, &grid, &cfg, None)?,
        };
        let gr = compute_dft_gradient_with_d3(
            &basis,
            &atoms,
            &one_e,
            &grid,
            &dft,
            &cfg,
            spec_h2f.custom_d3bj_table.as_ref(),
            &spec_h2f.grad_options,
        )?;
        Ok(WarmEval {
            e: dft.total_energy_eh,
            g: gr.total,
            pa: dft.p_alpha,
            pb: dft.p_beta,
        })
    };
    let ts_ref = eval_h2f_warm(&ts_h2f_coords, None).expect("TS ref density");
    let h2f_hess = compute_cartesian_hessian_fd(&ts_h2f_coords, 5.0e-3, |c| {
        Ok(eval_h2f_warm(c, Some((&ts_ref.pa, &ts_ref.pb)))?.g)
    })
    .unwrap();
    let h2f_harm = analyze_harmonic_hessian(&ts_h2f_coords, &h2f_masses, &h2f_hess, -50.0).unwrap();
    eprintln!(
        "TS_H2F_HESS n_imag={} freqs={:?} elapsed={:.1}s",
        h2f_harm.n_imaginary,
        h2f_harm.frequencies_cm_inv,
        t_start.elapsed().as_secs_f64()
    );
    let mut prev_irc: Option<PrevIrc> = Some(PrevIrc {
        coords: ts_h2f_coords.clone(),
        pa: ts_ref.pa.clone(),
        pb: ts_ref.pb.clone(),
    });
    let conf_h2f = confirm_from_harmonic(
        &zs_h2f,
        &h2f_masses,
        &ts_h2f_coords,
        prfo_h2f.energy,
        prfo_h2f.max_abs_grad,
        h2f_harm,
        &ref_h2f_r,
        &ref_h2f_p,
        0,
        1,
        &TsConfirmConfig {
            endpoint_energy_tol_eh: 1.0e-5, // strict FW-54.08 spec energy match
            irc: IrcConfig {
                step_size_mw: 0.25,
                max_steps_per_side: 35,
                quench_opt: OptConfig {
                    max_steps: 160,
                    max_grad_tol: 3.0e-6,
                    rms_grad_tol: 1.5e-6,
                    delta_e_tol: 1.0e-10,
                    trust_radius_bohr: 0.25,
                    fail_on_unconverged: false,
                    ..OptConfig::default()
                },
                ..IrcConfig::default()
            },
            ..TsConfirmConfig::default()
        },
        &mut |c| {
            let max_d = |a: &[[f64; 3]], b: &[[f64; 3]]| -> f64 {
                a.iter()
                    .zip(b.iter())
                    .map(|(x, y)| dist3(*x, *y))
                    .fold(0.0_f64, f64::max)
            };
            let w = if let Some(ref p) = prev_irc
                && max_d(&p.coords, c) < 0.30
            {
                eval_h2f_warm(c, Some((&p.pa, &p.pb)))?
            } else if max_d(&ts_h2f_coords, c) < 0.20 {
                eval_h2f_warm(c, Some((&ts_ref.pa, &ts_ref.pb)))?
            } else {
                eval_h2f_warm(c, None)?
            };
            prev_irc = Some(PrevIrc {
                coords: c.to_vec(),
                pa: w.pa,
                pb: w.pb,
            });
            Ok((w.e, w.g))
        },
    )
    .expect("confirm H2+F TS");
    assert!(conf_h2f.ts_max_abs_grad < 1.0e-4);
    assert!(conf_h2f.imag_freq_cm_inv < -50.0);
    // Reference UKS-PBE0/def2-SVP ts_h2_f_def2: E = -100.71422916 Ha, imag = -241.67 cm^-1.
    let pyscf_h2f_ts_e = -100.714_229_164_351_76_f64;
    assert!(
        (conf_h2f.ts_energy_eh - pyscf_h2f_ts_e).abs() < 5.0e-4,
        "H2+F TS E mismatch vs PySCF PBE0: {:.8} vs {:.8}",
        conf_h2f.ts_energy_eh,
        pyscf_h2f_ts_e
    );
    // Also record single-point UKS-PBE energy at the TS to document PBE SIE comparison.
    let spec_h2f_pbe = dft_spec(
        BasisName::Def2Svp,
        AngularConvention::Sph,
        XcFunctional::Pbe,
        0,
        1,
        GridPreset::Medium,
        n_threads,
    );
    let (h2f_ts_e_pbe_sp, _) = qm_eval_fn(&zs_h2f, &ts_h2f_coords, &spec_h2f_pbe).unwrap();
    eprintln!(
        "TS_H2F_PASS E_ts_pbe0={:.8} E_ts_pbe_sp={:.8} imag={:.2} cm^-1 linear={} dE_fwd_vdw={:.2} kJ/mol",
        conf_h2f.ts_energy_eh,
        h2f_ts_e_pbe_sp,
        conf_h2f.imag_freq_cm_inv,
        conf_h2f.harmonic.is_linear,
        conf_h2f.forward_barrier_kj_mol
    );

    // -----------------------------------------------------------------------
    // 3. Gas-phase S_N2 Walden inversion: F- + CH3Cl -> CH3F + Cl-
    //    (RKS-PBE0 / 6-31+G* diffuse anion basis, cart 6d, charge=-1, mult=1;
    //     Brauman double-well connecting optimized [F-...CH3Cl] -> [FCH3...Cl-].)
    // -----------------------------------------------------------------------
    // Atom order: [C, Cl, F, H1, H2, H3]
    let zs_sn2 = [6u8, 17, 9, 1, 1, 1];
    let iso_sn2: Vec<AtomIsotope> = zs_sn2.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let spec_sn2 = dft_spec(
        BasisName::Pople631PlusGStar,
        AngularConvention::Cart,
        XcFunctional::Pbe0,
        -1,
        0,
        GridPreset::Medium,
        n_threads,
    );
    let mut spec_sn2_coarse = dft_spec(
        BasisName::Pople631PlusGStar,
        AngularConvention::Cart,
        XcFunctional::Pbe0,
        -1,
        0,
        GridPreset::Coarse,
        n_threads,
    );
    if let QuantumMethodSpec::Dft(ref mut dc) = spec_sn2_coarse.method {
        dc.conv_energy_eh = 1.0e-9;
        dc.conv_diis_rms = 1.0e-7;
    }
    // Separated fragments for Brauman double-well comparison.
    let spec_f_minus = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, -1, 0, GridPreset::Medium, n_threads);
    let spec_neutral = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe0, 0, 0, GridPreset::Medium, n_threads);
    let (e_f_minus, _) = qm_eval_fn(&[9], &[[0.0, 0.0, 0.0]], &spec_f_minus).unwrap();
    let (e_cl_minus, _) = qm_eval_fn(&[17], &[[0.0, 0.0, 0.0]], &spec_f_minus).unwrap();
    let rh = 1.94_f64;
    let s3 = 3.0_f64.sqrt() * 0.5;
    let opt_ch3cl = opt_qm(
        &[6, 17, 1, 1, 1],
        &[
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 3.38],
            [rh, 0.0, -0.68],
            [-0.5 * rh, s3 * rh, -0.68],
            [-0.5 * rh, -s3 * rh, -0.68],
        ],
        &spec_neutral,
        &opt_cfg,
    )
    .expect("opt CH3Cl");
    let opt_ch3f = opt_qm(
        &[6, 9, 1, 1, 1],
        &[
            [0.0, 0.0, 0.0],
            [0.0, 0.0, -2.62],
            [rh, 0.0, 0.68],
            [-0.5 * rh, s3 * rh, 0.68],
            [-0.5 * rh, -s3 * rh, 0.68],
        ],
        &spec_neutral,
        &opt_cfg,
    )
    .expect("opt CH3F");

    // Pre- and post-reaction ion-dipole complexes [F-...CH3Cl] and [FCH3...Cl-].
    let rc_init = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 3.54],
        [0.0, 0.0, -4.65],
        [rh, 0.0, -0.58],
        [-0.5 * rh, s3 * rh, -0.58],
        [-0.5 * rh, -s3 * rh, -0.58],
    ];
    let pc_init = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 6.12],
        [0.0, 0.0, -2.68],
        [rh, 0.0, 0.66],
        [-0.5 * rh, s3 * rh, 0.66],
        [-0.5 * rh, -s3 * rh, 0.66],
    ];
    let opt_sn2_cfg = OptConfig {
        trust_radius_bohr: 0.12,
        ..opt_cfg
    };
    let opt_rc = opt_qm(&zs_sn2, &rc_init, &spec_sn2, &opt_sn2_cfg).expect("opt [F-...CH3Cl]");
    let opt_pc = opt_qm(&zs_sn2, &pc_init, &spec_sn2, &opt_sn2_cfg).expect("opt [FCH3...Cl-]");
    eprintln!(
        "TS_SN2_ENDPOINTS rc_E={:.8} pc_E={:.8}",
        opt_rc.final_energy_eh, opt_pc.final_energy_eh
    );
    let ref_rc = ReferenceBasin {
        label: "[F-...CH3Cl]".to_owned(),
        coords_bohr: opt_rc.final_coords_bohr.clone(),
        energy_eh: opt_rc.final_energy_eh,
        identity: perceive_basin_identity(&zs_sn2, &opt_rc.final_coords_bohr, -1, 0).unwrap(),
    };
    let ref_pc = ReferenceBasin {
        label: "[FCH3...Cl-]".to_owned(),
        coords_bohr: opt_pc.final_coords_bohr.clone(),
        energy_eh: opt_pc.final_energy_eh,
        identity: perceive_basin_identity(&zs_sn2, &opt_pc.final_coords_bohr, -1, 0).unwrap(),
    };
    assert_eq!(ref_rc.identity.kind, BasinIdKind::MolGraphMoleculeId);
    assert_eq!(ref_pc.identity.kind, BasinIdKind::MolGraphMoleculeId);
    assert_eq!(
        ref_rc.identity.primary_id(),
        read_smiles("[F-].CCl").unwrap().id().unwrap().to_string()
    );
    assert_eq!(
        ref_pc.identity.primary_id(),
        read_smiles("CF.[Cl-]").unwrap().id().unwrap().to_string()
    );

    let idpp_sn2 = generate_idpp_band(
        &ref_rc.coords_bohr,
        &ref_pc.coords_bohr,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            ..IdppConfig::default()
        },
    )
    .expect("IDPP SN2");
    let init_sn2: Vec<Vec<f64>> = idpp_sn2.images_bohr.iter().map(|im| flatten(im)).collect();
    // Pre-relax band on Coarse grid, then refine CI-NEB + P-RFO + Hessian + IRC on exact Medium grid.
    let neb_sn2_pre = run_ci_neb_nd(
        &init_sn2,
        &CiNebConfig {
            spring_k: 0.06,
            climb_trigger: 0.015,
            climb_force_after_iter: Some(5),
            enable_climbing: true,
            force_tol: 2.5e-3,
            max_iter: 18,
            max_step: 0.14,
            fire_dt: 0.6,
            fire_dt_max: 2.0,
            remove_3d_translation: true,
        },
        |x| {
            let (e, g) = qm_eval_fn(&zs_sn2, &unflatten(x), &spec_sn2_coarse)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("CI-NEB SN2 pre");
    let prfo_sn2 = refine_ts_prfo_nd(
        &neb_sn2_pre.images[neb_sn2_pre.climbing_index],
        Some(&neb_sn2_pre.climbing_tangent),
        &PrfoConfig {
            grad_tol: 8.0e-5,
            rms_tol: 4.0e-5,
            max_steps: 24,
            trust_radius: 0.14,
            hess_refresh_every: 8,
            ..PrfoConfig::default()
        },
        |x| {
            let (e, g) = qm_eval_fn(&zs_sn2, &unflatten(x), &spec_sn2)?;
            Ok((e, flatten(&g)))
        },
    )
    .expect("P-RFO SN2");
    assert!(prfo_sn2.converged, "SN2 TS P-RFO did not converge: max|g|={:.3e}", prfo_sn2.max_abs_grad);
    eprintln!(
        "TS_SN2_PRFO steps={} E={:.8} gmax={:.3e} elapsed={:.1}s",
        prfo_sn2.iterations,
        prfo_sn2.energy,
        prfo_sn2.max_abs_grad,
        t_start.elapsed().as_secs_f64()
    );
    let ts_sn2_coords = unflatten(&prfo_sn2.coords);
    let conf_sn2 = confirm_transition_state_with_eval(
        &iso_sn2,
        &ts_sn2_coords,
        &ref_rc,
        &ref_pc,
        (-1, 0),
        &TsConfirmConfig {
            endpoint_energy_tol_eh: 1.0e-5,
            irc: IrcConfig {
                step_size_mw: 0.25,
                max_steps_per_side: 30,
                quench_opt: OptConfig {
                    max_steps: 70,
                    max_grad_tol: 3.0e-5,
                    rms_grad_tol: 1.5e-5,
                    delta_e_tol: 1.0e-9,
                    trust_radius_bohr: 0.20,
                    fail_on_unconverged: false,
                    ..OptConfig::default()
                },
                ..IrcConfig::default()
            },
            ..TsConfirmConfig::default()
        },
        |c| qm_eval_fn(&zs_sn2, c, &spec_sn2),
    )
    .expect("confirm SN2 TS");
    assert!(conf_sn2.ts_max_abs_grad < 1.0e-4);
    assert!(conf_sn2.thermocycle_residual_eh < 1.0e-12);
    // Exact Walden stereocenter inversion: umbrella volume reverses sign from RC to PC!
    let vol_rc = signed_umbrella_volume(
        ref_rc.coords_bohr[0],
        ref_rc.coords_bohr[3],
        ref_rc.coords_bohr[4],
        ref_rc.coords_bohr[5],
    );
    let vol_ts = signed_umbrella_volume(
        ts_sn2_coords[0],
        ts_sn2_coords[3],
        ts_sn2_coords[4],
        ts_sn2_coords[5],
    );
    let vol_pc = signed_umbrella_volume(
        ref_pc.coords_bohr[0],
        ref_pc.coords_bohr[3],
        ref_pc.coords_bohr[4],
        ref_pc.coords_bohr[5],
    );
    assert!(
        vol_rc * vol_pc < 0.0,
        "Walden inversion failed: vol_rc={vol_rc:.4}, vol_pc={vol_pc:.4}"
    );
    // Early reactant-like Hammond TS for exothermic F- + CH3Cl -> CH3F + Cl- (dE ~ -115 kJ/mol):
    // strictly intermediate along the inversion coordinate, significantly flattened vs RC/PC,
    // and matching frozen PySCF ts_sn2_631pgs signed umbrella volume (|vol| = 3.3255 Bohr^3;
    // ratio 0.5072 of PC = 6.5561, vs symmetric identity Cl- + CH3Cl where vol_ts = 0).
    assert!(
        (vol_ts - vol_rc) * (vol_pc - vol_ts) > 0.0,
        "SN2 TS CH3 must lie strictly between RC and PC umbrella volumes: rc={vol_rc:.4}, ts={vol_ts:.4}, pc={vol_pc:.4}"
    );
    assert!(
        vol_ts.abs() < 0.65 * vol_rc.abs(),
        "SN2 TS CH3 should flatten markedly vs RC: vol_ts={vol_ts:.4} vs rc={vol_rc:.4}, pc={vol_pc:.4}"
    );
    let pyscf_sn2_abs_vol = 3.3255_f64;
    assert!(
        (vol_ts.abs() - pyscf_sn2_abs_vol).abs() < 0.05,
        "SN2 TS CH3 umbrella volume mismatch vs PySCF ({pyscf_sn2_abs_vol:.4}): vol_ts={vol_ts:.4} (rc={vol_rc:.4}, pc={vol_pc:.4})"
    );
    let brauman = compute_brauman_report(
        e_f_minus + opt_ch3cl.final_energy_eh,
        ref_rc.energy_eh,
        conf_sn2.ts_energy_eh,
        ref_pc.energy_eh,
        opt_ch3f.final_energy_eh + e_cl_minus,
    );
    assert!(
        brauman.barrier_fwd_complex_kj_mol > 0.0,
        "Brauman central barrier above [F-...CH3Cl] must be > 0, got {:.3} kJ/mol",
        brauman.barrier_fwd_complex_kj_mol
    );
    assert!(brauman.submerged_vs_separated, "gas-phase F- + CH3Cl TS is submerged below separated reactants");
    // Compare vs frozen PySCF ts_sn2_631pgs (PBE0/6-31+G* E = -599.67033528 Ha, imag = -354.50 cm^-1).
    let pyscf_sn2_e = -599.670_335_277_217_6_f64;
    let pyscf_sn2_imag = -354.498_334_908_828_44_f64;
    assert!(
        (conf_sn2.ts_energy_eh - pyscf_sn2_e).abs() < 1.0e-4,
        "SN2 TS E mismatch vs PySCF: {:.8} vs {:.8}",
        conf_sn2.ts_energy_eh,
        pyscf_sn2_e
    );
    assert!(
        (conf_sn2.imag_freq_cm_inv - pyscf_sn2_imag).abs() < 25.0,
        "SN2 TS imag mismatch vs PySCF: {:.2} vs {:.2}",
        conf_sn2.imag_freq_cm_inv,
        pyscf_sn2_imag
    );
    // Document pure PBE single-point SIE comparison at same geometries.
    let spec_sn2_pbe = dft_spec(BasisName::Pople631PlusGStar, AngularConvention::Cart, XcFunctional::Pbe, -1, 0, GridPreset::Medium, n_threads);
    let (e_rc_pbe_sp, _) = qm_eval_fn(&zs_sn2, &ref_rc.coords_bohr, &spec_sn2_pbe).unwrap();
    let (e_ts_pbe_sp, _) = qm_eval_fn(&zs_sn2, &ts_sn2_coords, &spec_sn2_pbe).unwrap();
    let sn2_pbe_sp_barrier_kj = (e_ts_pbe_sp - e_rc_pbe_sp) * HARTREE_TO_KJ_MOL;
    eprintln!(
        "TS_SN2_PASS E_ts_pbe0={:.8} imag={:.2} cm^-1 dE_complex={:+.2} dE_sep={:+.2} kJ/mol (pbe_sp_sie={:+.2}) vol=({:+.3},{:+.3},{:+.3})",
        conf_sn2.ts_energy_eh,
        conf_sn2.imag_freq_cm_inv,
        brauman.barrier_fwd_complex_kj_mol,
        brauman.barrier_fwd_separated_kj_mol,
        sn2_pbe_sp_barrier_kj,
        vol_rc,
        vol_ts,
        vol_pc
    );

    // Emit structured JSON receipt + MEP XYZ trajectories for docs/delivery/FW-54 extraction.
    let mut json = String::new();
    let _ = write!(
        json,
        "{{\"schema\":\"fchem.r004.ts_benchmarks.v1\",\"epistemic\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"reactions\":["
    );
    let _ = write!(
        json,
        "{{\"id\":\"hcn_isom\",\"method\":\"rks-pbe\",\"basis\":\"def2-svp\",\"angular\":\"sph\",\"charge\":0,\"spin_2s\":0,\"idpp_kick\":{},\"idpp_min_d_linear_bohr\":{:.6},\"idpp_min_d_bohr\":{:.6},\"e_reactant_eh\":{:.10},\"e_ts_eh\":{:.10},\"e_product_eh\":{:.10},\"pyscf_e_ts_eh\":{:.10},\"ts_max_abs_grad\":{:.3e},\"imag_freq_cm_inv\":{:.4},\"pyscf_imag_freq_cm_inv\":{:.4},\"forward_barrier_kj_mol\":{:.4},\"reverse_barrier_kj_mol\":{:.4},\"delta_e_rxn_kj_mol\":{:.4},\"thermocycle_residual_eh\":{:.3e},\"reverse_band_ts_diff_eh\":{:.3e},\"irc_reverse_id\":\"{}\",\"irc_forward_id\":\"{}\",\"irc_r_de_eh\":{:.3e},\"irc_p_de_eh\":{:.3e}}},",
        idpp_fwd.transverse_kick_applied,
        idpp_fwd.min_pair_dist_linear_bohr,
        idpp_fwd.min_pair_dist_idpp_bohr,
        ref_hcn.energy_eh,
        conf_hcn.ts_energy_eh,
        ref_hnc.energy_eh,
        pyscf_hcn_ts_e,
        conf_hcn.ts_max_abs_grad,
        conf_hcn.imag_freq_cm_inv,
        pyscf_hcn_ts_imag,
        conf_hcn.forward_barrier_kj_mol,
        conf_hcn.reverse_barrier_kj_mol,
        conf_hcn.delta_e_rxn_kj_mol,
        conf_hcn.thermocycle_residual_eh,
        hcn_rev_diff_eh,
        conf_hcn.irc_reverse_mol_id,
        conf_hcn.irc_forward_mol_id,
        conf_hcn.reactant_energy_diff_eh,
        conf_hcn.product_energy_diff_eh,
    );
    let _ = write!(
        json,
        "{{\"id\":\"h2_plus_f\",\"method\":\"uks-pbe0\",\"basis\":\"def2-svp\",\"angular\":\"sph\",\"charge\":0,\"spin_2s\":1,\"is_linear\":{},\"e_reactant_vdw_eh\":{:.10},\"e_ts_eh\":{:.10},\"e_ts_pbe_sp_eh\":{:.10},\"e_product_vdw_eh\":{:.10},\"pyscf_e_ts_pbe0_eh\":{:.10},\"ts_max_abs_grad\":{:.3e},\"imag_freq_cm_inv\":{:.4},\"pyscf_imag_freq_cm_inv\":-241.6742,\"forward_barrier_vdw_kj_mol\":{:.4},\"reverse_barrier_vdw_kj_mol\":{:.4},\"delta_e_vdw_kj_mol\":{:.4},\"thermocycle_residual_eh\":{:.3e},\"irc_reverse_id\":\"{}\",\"irc_forward_id\":\"{}\",\"irc_r_de_eh\":{:.3e},\"irc_p_de_eh\":{:.3e}}},",
        conf_h2f.harmonic.is_linear,
        ref_h2f_r.energy_eh,
        conf_h2f.ts_energy_eh,
        h2f_ts_e_pbe_sp,
        ref_h2f_p.energy_eh,
        pyscf_h2f_ts_e,
        conf_h2f.ts_max_abs_grad,
        conf_h2f.imag_freq_cm_inv,
        conf_h2f.forward_barrier_kj_mol,
        conf_h2f.reverse_barrier_kj_mol,
        conf_h2f.delta_e_rxn_kj_mol,
        conf_h2f.thermocycle_residual_eh,
        conf_h2f.irc_reverse_mol_id,
        conf_h2f.irc_forward_mol_id,
        conf_h2f.reactant_energy_diff_eh,
        conf_h2f.product_energy_diff_eh,
    );
    let _ = write!(
        json,
        "{{\"id\":\"sn2_f_ch3cl\",\"method\":\"rks-pbe0\",\"basis\":\"6-31+g*\",\"angular\":\"cart\",\"charge\":-1,\"spin_2s\":0,\"e_sep_reactants_eh\":{:.10},\"e_rc_eh\":{:.10},\"e_ts_eh\":{:.10},\"e_pc_eh\":{:.10},\"e_sep_products_eh\":{:.10},\"pyscf_e_ts_pbe0_eh\":{:.10},\"ts_max_abs_grad\":{:.3e},\"imag_freq_cm_inv\":{:.4},\"pyscf_imag_freq_cm_inv\":{:.4},\"barrier_fwd_complex_kj_mol\":{:.4},\"barrier_rev_complex_kj_mol\":{:.4},\"barrier_fwd_separated_kj_mol\":{:.4},\"barrier_rev_separated_kj_mol\":{:.4},\"delta_e_separated_kj_mol\":{:.4},\"pbe_sp_sie_central_barrier_kj_mol\":{:.4},\"submerged_vs_separated\":{},\"umbrella_vol_bohr3\":{{\"rc\":{:.6},\"ts\":{:.6},\"pc\":{:.6}}},\"thermocycle_residual_eh\":{:.3e},\"irc_reverse_id\":\"{}\",\"irc_forward_id\":\"{}\",\"irc_r_de_eh\":{:.3e},\"irc_p_de_eh\":{:.3e},\"solvation_caveat\":\"{}\"}}",
        e_f_minus + opt_ch3cl.final_energy_eh,
        ref_rc.energy_eh,
        conf_sn2.ts_energy_eh,
        ref_pc.energy_eh,
        opt_ch3f.final_energy_eh + e_cl_minus,
        pyscf_sn2_e,
        conf_sn2.ts_max_abs_grad,
        conf_sn2.imag_freq_cm_inv,
        pyscf_sn2_imag,
        brauman.barrier_fwd_complex_kj_mol,
        brauman.barrier_rev_complex_kj_mol,
        brauman.barrier_fwd_separated_kj_mol,
        brauman.barrier_rev_separated_kj_mol,
        brauman.delta_e_separated_kj_mol,
        sn2_pbe_sp_barrier_kj,
        brauman.submerged_vs_separated,
        vol_rc,
        vol_ts,
        vol_pc,
        conf_sn2.thermocycle_residual_eh,
        conf_sn2.irc_reverse_mol_id,
        conf_sn2.irc_forward_mol_id,
        conf_sn2.reactant_energy_diff_eh,
        conf_sn2.product_energy_diff_eh,
        brauman.solvation_caveat,
    );
    let _ = write!(json, "],\"elapsed_s\":{:.2}}}", t_start.elapsed().as_secs_f64());
    println!("===TS_BENCHMARKS_JSON_BEGIN===\n{json}\n===TS_BENCHMARKS_JSON_END===");

    let hcn_frames: Vec<Vec<[f64; 3]>> = neb_fwd.images.iter().map(|v| unflatten(v)).collect();
    let h2f_frames: Vec<Vec<[f64; 3]>> = neb_h2f.images.iter().map(|v| unflatten(v)).collect();
    let sn2_frames: Vec<Vec<[f64; 3]>> = neb_sn2_pre.images.iter().map(|v| unflatten(v)).collect();
    println!(
        "===XYZ_HCN_MEP_BEGIN===\n{}===XYZ_HCN_MEP_END===",
        format_xyz_trajectory(&zs_hcn, &hcn_frames, &neb_fwd.energies, "HCN_to_HNC_PBE_def2SVP")
    );
    println!(
        "===XYZ_H2F_MEP_BEGIN===\n{}===XYZ_H2F_MEP_END===",
        format_xyz_trajectory(&zs_h2f, &h2f_frames, &neb_h2f.energies, "H2_plus_F_UKS_PBE0_def2SVP")
    );
    println!(
        "===XYZ_SN2_MEP_BEGIN===\n{}===XYZ_SN2_MEP_END===",
        format_xyz_trajectory(&zs_sn2, &sn2_frames, &neb_sn2_pre.energies, "SN2_F_CH3Cl_PBE0_631pGs")
    );
}

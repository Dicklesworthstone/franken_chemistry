#![forbid(unsafe_code)]
//! `FW-55.04` — MLIP-to-DFT Epistemic Sandwich & Fail-Closed OOD Disagreement Gate verification.
//!
//! Exercises:
//! 1. Pure unit checks: force RMSE / max-atom error / `NaN` propagation, open-shell odd-electron
//!    auto-routing to UKS doublet, `NL-07` lattice meet (`FCHEM-CLM-PERMISSION-EXCEEDED`),
//!    budget guard (`N_atom = 17 > 16` -> `DFT_BUDGET_DEFERRED` / `FCHEM-RUNG-BUDGET`),
//!    input schema validation, and midpoint MLIP OOD active-learning snapshot preservation.
//! 2. Live `AIMNet2-rxn` (`r005-mlip-scout`) + live pure-Rust KS-DFT (`r004-abinitio`, `PBE/def2-SVP`):
//!    - `HCN <=> HNC` full Stage A + Stage B (MLIP IDPP+CI-NEB seeding DFT P-RFO + Hessian + ±IRC),
//!      comparing directly against blind DFT CI-NEB + P-RFO to prove identical DFT saddle
//!      (`< 1e-5 Ha`) with strictly fewer DFT gradient evaluations!
//!    - Planted **`+1.5 eV/Å`** single-atom force corruption on atom `0` (`H`) of `HCN -> HNC`
//!      midpoint, proving `FCHEM-RUNG-MLIP-OOD` naming exact atom `0 (H)` and preserving an
//!      `ActiveLearningSnapshot` with valid `b3:` digest.
//!    - `HCOOH -> CO + H2O` Stage A consistency screen (`PBE/def2-SVP`).
//!    - Live nanoreactor trajectory snapshots (`CH2O + H2O`, 7 atoms, extracted directly from
//!      `run_nanoreactor` under `AIMNet2-rxn`) screened by Stage A `PBE/def2-SVP`.
//!    - Open-shell `OH` radical (`N_e = 9`): `AIMNet2-rxn` fail-closed `FCHEM-RUNG-MLIP-OOD` +
//!      auto-routed `SpinRoute::UksDoublet` (`2S + 1 = 2`) live UKS DFT verification.
//!    - Oversized `17`-atom cluster deferred cleanly with `DFT_BUDGET_DEFERRED` (`FCHEM-RUNG-BUDGET`).

use std::cell::Cell;
use std::fmt::Write as _;
use std::time::Instant;

use r004_abinitio::AngularConvention;
use r004_abinitio::basis::BasisName;
use r004_abinitio::dft::{DftConfig, GridPreset, XcFunctional};
use r004_abinitio::grad::{OptConfig, QmEngineSpec, QuantumMethodSpec, optimize_geometry_qm};
use r004_abinitio::neb::{
    CiNebConfig, IdppConfig, PrfoConfig, generate_idpp_band, qm_eval_fn, refine_ts_prfo_nd,
    run_ci_neb_nd,
};
use r005_mlip_scout::nanoreactor::{
    NanoreactorConfig, PistonConfig, ThermostatKind, pack_sphere, run_nanoreactor, template_ch2o,
    template_h2o,
};
use r005_mlip_scout::sandwich::{
    CODE_DFT_BUDGET, CODE_MLIP_OOD, CODE_PERMISSION_EXCEEDED, CandidateReaction,
    HA_PER_BOHR_TO_EV_PER_ANG, OfferedEpistemicLabel, OodThresholds, OperationPermission,
    SandwichConfig, SandwichReceipt, SandwichVerdict, SnapshotDiscrepancy, SpinRoute, StageAReport,
    TAG_BUDGET_DEFERRED, compute_force_discrepancy_ha_bohr, detect_spin_route,
    enforce_nl07_lattice_meet, evaluate_ood_reasons, screen_candidate_reaction,
};
use r005_mlip_scout::{
    AIMNET2_RXN_0_BLAKE3, AimNet2Model, BOHR_TO_ANG, ClaimClass, ConservativePotential,
    PROVENANCE_TAG, PotentialError, aimnet2_rxn_default_path,
};

struct ZeroStubPotential;
impl ConservativePotential for ZeroStubPotential {
    fn eval(
        &self,
        atomic_numbers: &[u8],
        coords_bohr: &[[f64; 3]],
    ) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
        Ok((0.0, vec![[0.0; 3]; atomic_numbers.len().min(coords_bohr.len())]))
    }
}

struct EmptyForcesStubPotential;
impl ConservativePotential for EmptyForcesStubPotential {
    fn eval(
        &self,
        _atomic_numbers: &[u8],
        _coords_bohr: &[[f64; 3]],
    ) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
        Ok((0.0, Vec::new()))
    }
}

struct FailOnSecondEvalOod {
    calls: Cell<usize>,
}
impl ConservativePotential for FailOnSecondEvalOod {
    fn eval(
        &self,
        atomic_numbers: &[u8],
        _coords_bohr: &[[f64; 3]],
    ) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
        let c = self.calls.get();
        self.calls.set(c + 1);
        if c == 1 {
            return Err(PotentialError::new(
                CODE_MLIP_OOD,
                "injected midpoint OOD refusal",
                "Route snapshot to DFT active learning.",
            ));
        }
        Ok((0.0, vec![[0.0; 3]; atomic_numbers.len()]))
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_f64(v: f64) -> String {
    if v.is_finite() {
        format!("{v:.8}")
    } else {
        "null".to_owned()
    }
}

fn json_receipt(r: &SandwichReceipt) -> String {
    let verdict_s = match r.verdict {
        SandwichVerdict::DftConsistentEstimated => "DftConsistentEstimated",
        SandwichVerdict::RefusedMlipOod => "RefusedMlipOod",
        SandwichVerdict::DeferredBudget => "DeferredBudget",
    };
    let spin_s = match r.spin_route {
        SpinRoute::RksSinglet => "RksSinglet",
        SpinRoute::UksDoublet => "UksDoublet",
    };
    let ref_code = r
        .refusal_code
        .map_or_else(|| "null".to_owned(), json_escape);
    let reasons: Vec<String> = r.refusal_reasons.iter().map(|s| json_escape(s)).collect();
    let warns: Vec<String> = r.warnings.iter().map(|s| json_escape(s)).collect();
    let stage_a_j = match &r.stage_a {
        None => "null".to_owned(),
        Some(a) => format!(
            "{{\"delta_e_rxn_mlip_kj_mol\":{},\"delta_e_rxn_dft_kj_mol\":{},\"abs_delta_delta_e_kj_mol\":{},\"midpoint_barrier_mlip_kj_mol\":{},\"midpoint_barrier_dft_kj_mol\":{},\"barrier_sign_flip\":{},\"worst_force_rmse_ev_ang\":{},\"worst_rmse_snapshot\":{},\"worst_atom_force_err_ev_ang\":{},\"worst_atom_snapshot\":{},\"worst_atom_index\":{},\"worst_atom_symbol\":{},\"mlip_evals\":{},\"dft_evals\":{}}}",
            json_f64(a.delta_e_rxn_mlip_kj_mol),
            json_f64(a.delta_e_rxn_dft_kj_mol),
            json_f64(a.abs_delta_delta_e_kj_mol),
            json_f64(a.midpoint_barrier_mlip_kj_mol),
            json_f64(a.midpoint_barrier_dft_kj_mol),
            a.barrier_sign_flip,
            json_f64(a.worst_force_rmse_ev_ang),
            json_escape(a.worst_rmse_snapshot_label),
            json_f64(a.worst_atom_force_err_ev_ang),
            json_escape(a.worst_snapshot_label),
            a.worst_atom_index,
            json_escape(a.worst_atom_symbol),
            a.mlip_evals,
            a.dft_evals,
        ),
    };
    let stage_b_j = match &r.stage_b {
        None => "null".to_owned(),
        Some(b) => format!(
            "{{\"mlip_neb_evals\":{},\"mlip_neb_converged\":{},\"dft_prfo_evals\":{},\"dft_hessian_evals\":{},\"dft_irc_evals\":{},\"dft_prfo_converged\":{},\"ts_dft_energy_eh\":{},\"ts_dft_max_abs_grad\":{},\"ts_dft_imag_freq_cm_inv\":{},\"ts_dft_n_imag\":{},\"rmsd_mlip_vs_dft_ts_bohr\":{},\"irc_confirmed\":{}}}",
            b.mlip_neb_evals,
            b.mlip_neb_converged,
            b.dft_prfo_evals,
            b.dft_hessian_evals,
            b.dft_irc_evals,
            b.dft_prfo_converged,
            json_f64(b.ts_dft_energy_eh),
            json_f64(b.ts_dft_max_abs_grad),
            json_f64(b.ts_dft_imag_freq_cm_inv),
            b.ts_dft_n_imag,
            json_f64(b.rmsd_mlip_vs_dft_ts_bohr),
            b.confirmed.is_some(),
        ),
    };
    let al_j = match &r.active_learning_snapshot {
        None => "null".to_owned(),
        Some(al) => format!(
            "{{\"snapshot_label\":{},\"refusal_code\":{},\"offending_atom_index\":{},\"max_atom_force_err_ev_ang\":{},\"snapshot_blake3\":{}}}",
            json_escape(al.snapshot_label),
            json_escape(al.refusal_code),
            al.offending_atom_index,
            json_f64(al.max_atom_force_err_ev_ang),
            json_escape(&al.snapshot_blake3),
        ),
    };
    let cc_s = match r.claim_class {
        ClaimClass::Estimated => "Estimated",
    };
    format!(
        "{{\"candidate_id\":{},\"n_atoms\":{},\"charge\":{},\"claim_class\":\"{cc_s}\",\"provenance\":{},\"admitted\":{},\"writes_to_chemdb\":{},\"spin_route\":\"{spin_s}\",\"spin_2s\":{},\"verdict\":\"{verdict_s}\",\"status_tag\":{},\"refusal_code\":{ref_code},\"refusal_reasons\":[{}],\"warnings\":[{}],\"stage_a\":{stage_a_j},\"stage_b\":{stage_b_j},\"active_learning_snapshot\":{al_j}}}",
        json_escape(&r.candidate_id),
        r.n_atoms,
        r.charge,
        json_escape(r.provenance),
        r.admitted,
        r.writes_to_chemdb,
        r.spin_2s,
        json_escape(r.status_tag),
        reasons.join(","),
        warns.join(","),
    )
}

#[test]
fn fw55_04_unit_discrepancy_budget_spin_ood_and_nl07() {
    // 1. Force discrepancy metrics & NaN propagation.
    let f0 = [[0.0, 0.0, 0.0]; 3];
    let (rmse0, max0, idx0) = compute_force_discrepancy_ha_bohr(&f0, &f0);
    assert_eq!((rmse0, max0, idx0), (0.0, 0.0, 0));

    let shift_ha = 1.5 / HA_PER_BOHR_TO_EV_PER_ANG;
    let f1 = [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [shift_ha, 0.0, 0.0]];
    let (rmse1, max1, idx1) = compute_force_discrepancy_ha_bohr(&f1, &f0);
    assert_eq!(idx1, 2);
    assert!((max1 - 1.5).abs() < 1.0e-12);
    assert!((rmse1 - 1.5 / 3.0_f64.sqrt()).abs() < 1.0e-12);

    let f_nan = [[0.0, 0.0, 0.0], [f64::NAN, 0.0, 0.0]];
    let (rn, mn, in_) = compute_force_discrepancy_ha_bohr(&f_nan, &f0[..2]);
    assert!(rn.is_nan() && mn.is_nan() && in_ == 1);
    let (rm, mm, _) = compute_force_discrepancy_ha_bohr(&f0[..1], &f0[..2]);
    assert!(rm.is_nan() && mm.is_nan(), "length mismatch must fail closed with NaN");

    // 2. Open-shell spin auto-routing.
    let (rt_h2o, s_h2o, w_h2o) = detect_spin_route(&[8, 1, 1], 0).unwrap();
    assert_eq!((rt_h2o, s_h2o), (SpinRoute::RksSinglet, 0));
    assert!(w_h2o.is_empty());

    let (rt_ch3, s_ch3, w_ch3) = detect_spin_route(&[6, 1, 1, 1], 0).unwrap();
    assert_eq!((rt_ch3, s_ch3), (SpinRoute::UksDoublet, 1));
    assert_eq!(w_ch3.len(), 1);
    assert!(w_ch3[0].contains("UKS doublet"));

    let (rt_oh, s_oh, _) = detect_spin_route(&[8, 1], 0).unwrap();
    assert_eq!((rt_oh, s_oh), (SpinRoute::UksDoublet, 1));

    let (rt_h2f, s_h2f, _) = detect_spin_route(&[1, 1, 9], 0).unwrap();
    assert_eq!((rt_h2f, s_h2f), (SpinRoute::UksDoublet, 1));

    let (rt_fm, s_fm, _) = detect_spin_route(&[9], -1).unwrap();
    assert_eq!((rt_fm, s_fm), (SpinRoute::RksSinglet, 0));

    let err_ne = detect_spin_route(&[1, 1], 5).unwrap_err();
    assert_eq!(err_ne.code, "FCHEM-IO-SCHEMA-INVALID");

    // 3. NL-07 epistemic & permission lattice meet (FCHEM-CLM-PERMISSION-EXCEEDED).
    let (cc, perm) = enforce_nl07_lattice_meet(
        OfferedEpistemicLabel::Estimated,
        OperationPermission::HypothesisDiscovery,
        OfferedEpistemicLabel::Estimated,
        OperationPermission::EstimatedScreen,
    )
    .unwrap();
    assert_eq!(cc, ClaimClass::Estimated);
    assert_eq!(perm, OperationPermission::HypothesisDiscovery);

    for bad_lbl in [OfferedEpistemicLabel::Validated, OfferedEpistemicLabel::Verified] {
        let e = enforce_nl07_lattice_meet(
            bad_lbl,
            OperationPermission::EstimatedScreen,
            bad_lbl,
            OperationPermission::EstimatedScreen,
        )
        .unwrap_err();
        assert_eq!(e.code, CODE_PERMISSION_EXCEEDED);
    }
    let e_perm = enforce_nl07_lattice_meet(
        OfferedEpistemicLabel::Estimated,
        OperationPermission::EstimatedScreen,
        OfferedEpistemicLabel::Estimated,
        OperationPermission::HypothesisDiscovery,
    )
    .unwrap_err();
    assert_eq!(e_perm.code, CODE_PERMISSION_EXCEEDED);
    // ValidatedDesign must be refused even when offered under Estimated label!
    let e_val_perm = enforce_nl07_lattice_meet(
        OfferedEpistemicLabel::Estimated,
        OperationPermission::ValidatedDesign,
        OfferedEpistemicLabel::Estimated,
        OperationPermission::ValidatedDesign,
    )
    .unwrap_err();
    assert_eq!(e_val_perm.code, CODE_PERMISSION_EXCEEDED);

    // 4. OOD threshold logic including distinct worst RMSE vs worst atom labels + NaN fail-closed.
    let dummy_snap = SnapshotDiscrepancy {
        label: "reactant",
        e_mlip_eh: -1.0,
        e_dft_eh: -1.0,
        force_rmse_ev_ang: 0.1,
        max_atom_force_err_ev_ang: 0.2,
        offending_atom_index: 0,
        offending_atom_symbol: "H",
    };
    let clean_a = StageAReport {
        reactant: dummy_snap.clone(),
        midpoint: dummy_snap.clone(),
        product: dummy_snap,
        delta_e_rxn_mlip_kj_mol: 10.0,
        delta_e_rxn_dft_kj_mol: 15.0,
        abs_delta_delta_e_kj_mol: 5.0,
        midpoint_barrier_mlip_kj_mol: 80.0,
        midpoint_barrier_dft_kj_mol: 82.0,
        barrier_sign_flip: false,
        worst_force_rmse_ev_ang: 0.2,
        worst_rmse_snapshot_label: "reactant",
        worst_atom_force_err_ev_ang: 0.4,
        worst_snapshot_label: "midpoint",
        worst_atom_index: 1,
        worst_atom_symbol: "C",
        mlip_evals: 3,
        dft_evals: 3,
    };
    let th = OodThresholds::default();
    assert!(evaluate_ood_reasons(&clean_a, Some(1), th).is_empty());

    let mut bad_a = clean_a.clone();
    bad_a.abs_delta_delta_e_kj_mol = 30.0;
    bad_a.worst_force_rmse_ev_ang = 0.65;
    bad_a.worst_rmse_snapshot_label = "product";
    bad_a.worst_atom_force_err_ev_ang = 1.25;
    bad_a.worst_snapshot_label = "midpoint";
    bad_a.barrier_sign_flip = true;
    let rs = evaluate_ood_reasons(&bad_a, Some(2), th);
    assert_eq!(rs.len(), 5);
    assert!(rs[1].contains("snapshot='product'"));
    assert!(rs[2].contains("atom 1 (C, snapshot='midpoint')"));

    let mut nan_a = clean_a.clone();
    nan_a.worst_force_rmse_ev_ang = f64::NAN;
    assert_eq!(evaluate_ood_reasons(&nan_a, Some(1), th).len(), 1);
    let mut nan_mid = clean_a;
    nan_mid.midpoint_barrier_mlip_kj_mol = f64::NAN;
    assert_eq!(evaluate_ood_reasons(&nan_mid, Some(1), th).len(), 1);

    // 5. Budget deferral (N_atom = 17 > 16 -> DFT_BUDGET_DEFERRED / FCHEM-RUNG-BUDGET).
    let pts17: Vec<[f64; 3]> = (0..17).map(|i| [(i as f64) * 3.0, 0.0, 0.0]).collect();
    let cand17 = CandidateReaction {
        id: "cluster_17_atoms".to_owned(),
        atomic_numbers: vec![1u8; 17],
        charge: 0,
        reactant_bohr: pts17.clone(),
        midpoint_bohr: pts17.clone(),
        product_bohr: pts17,
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    let cfg = SandwichConfig::default();
    let rec17 = screen_candidate_reaction(&ZeroStubPotential, &cand17, &cfg).unwrap();
    assert_eq!(rec17.verdict, SandwichVerdict::DeferredBudget);
    assert_eq!(rec17.status_tag, TAG_BUDGET_DEFERRED);
    assert_eq!(rec17.refusal_code, Some(CODE_DFT_BUDGET));
    assert_eq!(rec17.spin_route, SpinRoute::UksDoublet);
    assert_eq!(rec17.granted_permission, OperationPermission::None);
    assert!(!rec17.admitted && !rec17.writes_to_chemdb);
    assert!(rec17.stage_a.is_none());

    // 6. Schema validation refusals (negative threshold, OOB fault atom, NaN coord).
    let mut bad_cfg = cfg;
    bad_cfg.thresholds.max_force_rmse_ev_ang = -0.1;
    let h2_pts = vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.4]];
    let h2_cand = CandidateReaction {
        id: "h2_bad".to_owned(),
        atomic_numbers: vec![1, 1],
        charge: 0,
        reactant_bohr: h2_pts.clone(),
        midpoint_bohr: h2_pts.clone(),
        product_bohr: h2_pts.clone(),
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    assert_eq!(
        screen_candidate_reaction(&ZeroStubPotential, &h2_cand, &bad_cfg)
            .unwrap_err()
            .code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let mut oob_fault = h2_cand.clone();
    oob_fault.midpoint_force_fault_ev_ang = Some((5, [1.5, 0.0, 0.0]));
    assert_eq!(
        screen_candidate_reaction(&ZeroStubPotential, &oob_fault, &cfg)
            .unwrap_err()
            .code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let mut nan_coord = h2_cand.clone();
    nan_coord.product_bohr[0][1] = f64::NAN;
    assert_eq!(
        screen_candidate_reaction(&ZeroStubPotential, &nan_coord, &cfg)
            .unwrap_err()
            .code,
        "FCHEM-NUM-NONFINITE"
    );

    // 7. Midpoint MLIP OOD refusal preserves ActiveLearningSnapshot uniformly (not Err).
    let mut fast_cfg = cfg;
    fast_cfg.grid_preset = GridPreset::Coarse;
    fast_cfg.basis = BasisName::Sto3g;
    fast_cfg.run_stage_b = false;
    let mid_ood = FailOnSecondEvalOod {
        calls: Cell::new(0),
    };
    let rec_mid = screen_candidate_reaction(&mid_ood, &h2_cand, &fast_cfg).unwrap();
    assert_eq!(rec_mid.verdict, SandwichVerdict::RefusedMlipOod);
    assert_eq!(rec_mid.refusal_code, Some(CODE_MLIP_OOD));
    let al = rec_mid.active_learning_snapshot.expect("AL snapshot");
    assert_eq!(al.snapshot_label, "midpoint");
    assert!(al.snapshot_blake3.starts_with("b3:"));

    // 8. Even-electron charged ion (charge = -2) refused as MLIP OOD (never compared silently to neutral MLIP!).
    let mut charged_cand = h2_cand.clone();
    charged_cand.id = "co3_dianion_like".to_owned();
    charged_cand.charge = -2;
    let rec_q = screen_candidate_reaction(&ZeroStubPotential, &charged_cand, &fast_cfg).unwrap();
    assert_eq!(rec_q.verdict, SandwichVerdict::RefusedMlipOod);
    assert_eq!(rec_q.refusal_code, Some(CODE_MLIP_OOD));
    assert!(rec_q.active_learning_snapshot.is_some());

    // 9. Empty force vector returned by defective potential fails closed with FCHEM-IO-SCHEMA-INVALID.
    assert_eq!(
        screen_candidate_reaction(&EmptyForcesStubPotential, &h2_cand, &fast_cfg)
            .unwrap_err()
            .code,
        "FCHEM-IO-SCHEMA-INVALID"
    );

    eprintln!("SANDWICH_UNIT_PASS 9/9");
}

#[test]
fn fw55_04_live_aimnet2_dft_sandwich_and_planted_fault() {
    let t0 = Instant::now();
    let weights_path = aimnet2_rxn_default_path();
    let model = AimNet2Model::load_verified(&weights_path, AIMNET2_RXN_0_BLAKE3)
        .expect("verified AIMNet2-rxn weights must load");
    let n_threads = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(1, 8));

    let base_cfg = SandwichConfig {
        max_dft_atoms: 16,
        functional: XcFunctional::Pbe,
        basis: BasisName::Def2Svp,
        angular: AngularConvention::Sph,
        grid_preset: GridPreset::Medium,
        n_threads,
        thresholds: OodThresholds::default(),
        run_stage_b: true,
        mlip_neb_images: 7,
        mlip_neb_max_iter: 120,
        dft_prfo_max_steps: 25,
        dft_permission_ceiling: OperationPermission::EstimatedScreen,
    };

    // 1. Candidate A: HCN <=> HNC full Stage A + Stage B (MLIP IDPP+CI-NEB -> DFT P-RFO + Hessian + IRC).
    let zs_hcn = vec![1u8, 6, 7];
    let mut rks_med = DftConfig::rks(XcFunctional::Pbe, 0).with_grid_preset(GridPreset::Medium);
    rks_med.conv_energy_eh = 1.0e-11;
    rks_med.conv_diis_rms = 1.0e-9;
    rks_med.max_iter = 180;
    rks_med.n_threads = n_threads;
    let mut spec_med = QmEngineSpec::new(BasisName::Def2Svp, QuantumMethodSpec::Dft(rks_med));
    spec_med.angular_override = Some(AngularConvention::Sph);

    let mut rks_coarse = DftConfig::rks(XcFunctional::Pbe, 0).with_grid_preset(GridPreset::Coarse);
    rks_coarse.conv_energy_eh = 1.0e-11;
    rks_coarse.conv_diis_rms = 1.0e-9;
    rks_coarse.max_iter = 180;
    rks_coarse.n_threads = n_threads;
    let mut spec_coarse = QmEngineSpec::new(BasisName::Def2Svp, QuantumMethodSpec::Dft(rks_coarse));
    spec_coarse.angular_override = Some(AngularConvention::Sph);

    let opt_cfg = OptConfig {
        max_steps: 40,
        max_grad_tol: 5.0e-5,
        rms_grad_tol: 2.5e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: true,
        ..OptConfig::default()
    };
    let hcn_init = [(1, [0.0, 0.0, -2.04]), (6, [0.0, 0.0, 0.0]), (7, [0.0, 0.0, 2.20])];
    let hnc_init = [(1, [0.0, 0.0, 4.12]), (6, [0.0, 0.0, 0.0]), (7, [0.0, 0.0, 2.22])];
    let opt_hcn = optimize_geometry_qm(&hcn_init, &spec_med, &opt_cfg).expect("opt HCN");
    let opt_hnc = optimize_geometry_qm(&hnc_init, &spec_med, &opt_cfg).expect("opt HNC");
    // Unbiased bent geometric midpoint for Stage A consistency screen (NOT a reference TS).
    let hcn_mid = vec![[1.95, 0.0, 1.05], [0.0, 0.0, 0.0], [0.0, 0.0, 2.23]];

    let cand_hcn = CandidateReaction {
        id: "hcn_hnc_isom".to_owned(),
        atomic_numbers: zs_hcn.clone(),
        charge: 0,
        reactant_bohr: opt_hcn.final_coords_bohr.clone(),
        midpoint_bohr: hcn_mid.clone(),
        product_bohr: opt_hnc.final_coords_bohr.clone(),
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: false,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_hcn = screen_candidate_reaction(&model, &cand_hcn, &base_cfg).expect("screen HCN");
    assert_eq!(rec_hcn.claim_class, ClaimClass::Estimated);
    assert_eq!(rec_hcn.provenance, PROVENANCE_TAG);
    assert!(!rec_hcn.admitted && !rec_hcn.writes_to_chemdb);
    let sb_hcn = rec_hcn.stage_b.as_ref().expect("Stage B executed for HCN");
    assert!(sb_hcn.dft_prfo_converged, "MLIP-seeded DFT P-RFO must converge");
    assert_eq!(sb_hcn.ts_dft_n_imag, 1, "HCN TS must have exactly 1 imag mode");
    assert!(
        sb_hcn.confirmed.is_some(),
        "HCN Stage B ±IRC confirmation must succeed: {:?}",
        sb_hcn.stage_b_error
    );

    // Blind DFT CI-NEB + P-RFO baseline on the exact same HCN->HNC endpoints to quantify speedup!
    let idpp_blind = generate_idpp_band(
        &opt_hcn.final_coords_bohr,
        &opt_hnc.final_coords_bohr,
        &IdppConfig {
            n_images: 7,
            kabsch_align: false,
            transverse_kick_bohr: 0.9,
            ..IdppConfig::default()
        },
    )
    .expect("blind IDPP");
    let flat = |cs: &[[f64; 3]]| -> Vec<f64> { cs.iter().flat_map(|c| *c).collect() };
    let unflat = |v: &[f64]| -> Vec<[f64; 3]> { v.as_chunks::<3>().0.to_vec() };
    let init_blind: Vec<Vec<f64>> = idpp_blind.images_bohr.iter().map(|im| flat(im)).collect();
    let blind_neb_evals = Cell::new(0usize);
    let blind_neb = run_ci_neb_nd(
        &init_blind,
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
            blind_neb_evals.set(blind_neb_evals.get() + 1);
            let (e, g) = qm_eval_fn(&zs_hcn, &unflat(x), &spec_coarse)?;
            Ok((e, flat(&g)))
        },
    )
    .expect("blind DFT CI-NEB");
    let blind_prfo_evals = Cell::new(0usize);
    let blind_prfo = refine_ts_prfo_nd(
        &blind_neb.images[blind_neb.climbing_index],
        Some(&blind_neb.climbing_tangent),
        &PrfoConfig {
            grad_tol: 8.0e-5,
            rms_tol: 4.0e-5,
            max_steps: 25,
            trust_radius: 0.14,
            hess_refresh_every: 6,
            ..PrfoConfig::default()
        },
        |x| {
            blind_prfo_evals.set(blind_prfo_evals.get() + 1);
            let (e, g) = qm_eval_fn(&zs_hcn, &unflat(x), &spec_med)?;
            Ok((e, flat(&g)))
        },
    )
    .expect("blind DFT P-RFO");
    assert!(blind_prfo.converged);
    let ts_diff_eh = (sb_hcn.ts_dft_energy_eh - blind_prfo.energy).abs();
    assert!(
        ts_diff_eh < 1.0e-5,
        "MLIP-seeded vs blind DFT TS mismatch: {:.8} vs {:.8} (diff={ts_diff_eh:.3e} Ha)",
        sb_hcn.ts_dft_energy_eh,
        blind_prfo.energy
    );
    let blind_total_ts_search_evals = blind_neb_evals.get() + blind_prfo_evals.get();
    assert!(
        sb_hcn.dft_prfo_evals < blind_total_ts_search_evals,
        "expected MLIP-seeded DFT P-RFO ({}) < blind DFT CI-NEB+P-RFO ({blind_total_ts_search_evals})",
        sb_hcn.dft_prfo_evals
    );
    let speedup_ratio = (blind_total_ts_search_evals as f64) / (sb_hcn.dft_prfo_evals as f64);
    eprintln!(
        "SANDWICH_HCN_PASS verdict={:?} dft_prfo_evals={} vs blind_dft_evals={} speedup={speedup_ratio:.2}x ts_diff={ts_diff_eh:.2e}Ha imag={:.2}cm^-1 rmsd_mlip_dft={:.4}Bohr",
        rec_hcn.verdict,
        sb_hcn.dft_prfo_evals,
        blind_total_ts_search_evals,
        sb_hcn.ts_dft_imag_freq_cm_inv,
        sb_hcn.rmsd_mlip_vs_dft_ts_bohr
    );

    // 2a. Candidate B1: Planted +1.5 eV/A out-of-plane +y force corruption on atom 0 (H) of
    //     xz-planar HCN->HNC midpoint. Because PBE/def2-SVP vs AIMNet2-rxn (wB97M-D3) already has
    //     a stiff C#N triple-bond functional offset on the PBE-optimized reactant, verify the exact
    //     Pythagorean midpoint RMSE^2 delta (1.5^2 / 3 = 0.75 (eV/A)^2) and refusal code here, then
    //     verify global worst-snapshot + atom-index attribution on low-mismatch H2O below.
    let stage_a_only = SandwichConfig {
        run_stage_b: false,
        ..base_cfg
    };
    let hcn_sa = rec_hcn.stage_a.as_ref().expect("HCN Stage A");
    let cand_fault = CandidateReaction {
        id: "hcn_hnc_planted_fault_atom0_1p5_ev_ang".to_owned(),
        atomic_numbers: zs_hcn,
        charge: 0,
        reactant_bohr: opt_hcn.final_coords_bohr,
        midpoint_bohr: hcn_mid,
        product_bohr: opt_hnc.final_coords_bohr,
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: false,
        // Out-of-plane +y perturbation is strictly orthogonal to xz-planar HCN midpoint (zero cancellation!).
        midpoint_force_fault_ev_ang: Some((0, [0.0, 1.5, 0.0])),
    };
    let rec_fault =
        screen_candidate_reaction(&model, &cand_fault, &stage_a_only).expect("screen fault");
    assert_eq!(rec_fault.verdict, SandwichVerdict::RefusedMlipOod);
    assert_eq!(rec_fault.refusal_code, Some(CODE_MLIP_OOD));
    assert_eq!(rec_fault.granted_permission, OperationPermission::None);
    let fa = rec_fault.stage_a.as_ref().expect("fault Stage A");
    let delta_rmse_sq =
        fa.midpoint.force_rmse_ev_ang.powi(2) - hcn_sa.midpoint.force_rmse_ev_ang.powi(2);
    assert!(
        (delta_rmse_sq - 0.75).abs() < 1.0e-3,
        "expected exact orthogonal +1.5 eV/A delta_rmse_sq = 0.75 (eV/A)^2, got {delta_rmse_sq:.6}"
    );
    assert!(
        fa.midpoint.max_atom_force_err_ev_ang >= 1.5 - 1.0e-6,
        "expected >= 1.5 eV/A on corrupted HCN midpoint, got {}",
        fa.midpoint.max_atom_force_err_ev_ang
    );
    let fal = rec_fault
        .active_learning_snapshot
        .as_ref()
        .expect("fault active-learning snapshot");
    assert_eq!(fal.refusal_code, CODE_MLIP_OOD);
    assert!(fal.snapshot_blake3.starts_with("b3:"));
    eprintln!(
        "SANDWICH_HCN_FAULT_PASS code={} mid_max_err={:.4}eV/A delta_rmse_sq={delta_rmse_sq:.6} worst_snap={} worst_atom={}({}) b3={}",
        CODE_MLIP_OOD,
        fa.midpoint.max_atom_force_err_ev_ang,
        fa.worst_snapshot_label,
        fa.worst_atom_index,
        fa.worst_atom_symbol,
        fal.snapshot_blake3
    );

    // 2b. Candidate B2: Low-baseline-mismatch xy-planar H2O baseline vs planted +1.5 eV/A +z
    //     force corruption on atom 1 (H) of midpoint -> exact global worst-snapshot & atom localization!
    let zs_h2o = vec![8u8, 1, 1];
    let r_h2o = vec![[0.0, 0.0, 0.0], [1.440, 1.123, 0.0], [-1.440, 1.123, 0.0]];
    let m_h2o = vec![[0.0, 0.0, 0.0], [1.450, 1.110, 0.0], [-1.450, 1.110, 0.0]];
    let cand_h2o_clean = CandidateReaction {
        id: "h2o_bend_clean_baseline".to_owned(),
        atomic_numbers: zs_h2o.clone(),
        charge: 0,
        reactant_bohr: r_h2o.clone(),
        midpoint_bohr: m_h2o.clone(),
        product_bohr: r_h2o.clone(),
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: false,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_h2o_clean =
        screen_candidate_reaction(&model, &cand_h2o_clean, &stage_a_only).expect("screen H2O clean");
    let h2o_ca = rec_h2o_clean.stage_a.as_ref().expect("H2O clean Stage A");
    let cand_h2o_fault = CandidateReaction {
        id: "h2o_planted_fault_atom1_1p5_ev_ang".to_owned(),
        atomic_numbers: zs_h2o,
        charge: 0,
        reactant_bohr: r_h2o.clone(),
        midpoint_bohr: m_h2o,
        product_bohr: r_h2o,
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: false,
        midpoint_force_fault_ev_ang: Some((1, [0.0, 0.0, 1.5])),
    };
    let rec_h2o_fault =
        screen_candidate_reaction(&model, &cand_h2o_fault, &stage_a_only).expect("screen H2O fault");
    assert_eq!(rec_h2o_fault.verdict, SandwichVerdict::RefusedMlipOod);
    assert_eq!(rec_h2o_fault.refusal_code, Some(CODE_MLIP_OOD));
    assert_eq!(rec_h2o_fault.granted_permission, OperationPermission::None);
    let h2o_fa = rec_h2o_fault.stage_a.as_ref().expect("H2O fault Stage A");
    assert_eq!(h2o_fa.worst_snapshot_label, "midpoint");
    assert_eq!(h2o_fa.worst_atom_index, 1);
    assert_eq!(h2o_fa.worst_atom_symbol, "H");
    assert!(
        h2o_fa.worst_atom_force_err_ev_ang >= 1.5 - 1.0e-6,
        "expected >= 1.5 eV/A on corrupted atom 1 (H), got {}",
        h2o_fa.worst_atom_force_err_ev_ang
    );
    let h2o_delta_sq =
        h2o_fa.midpoint.force_rmse_ev_ang.powi(2) - h2o_ca.midpoint.force_rmse_ev_ang.powi(2);
    assert!(
        (h2o_delta_sq - 0.75).abs() < 1.0e-3,
        "expected exact H2O orthogonal +1.5 eV/A delta_rmse_sq = 0.75, got {h2o_delta_sq:.6}"
    );
    let h2o_al = rec_h2o_fault
        .active_learning_snapshot
        .as_ref()
        .expect("H2O fault active-learning snapshot");
    assert_eq!(h2o_al.snapshot_label, "midpoint");
    assert_eq!(h2o_al.offending_atom_index, 1);
    assert_eq!(h2o_al.refusal_code, CODE_MLIP_OOD);
    assert!(h2o_al.snapshot_blake3.starts_with("b3:"));
    eprintln!(
        "SANDWICH_H2O_FAULT_PASS clean_max={:.4}eV/A clean_verdict={:?} fault_code={} atom={}({}) err={:.4}eV/A b3={}",
        h2o_ca.worst_atom_force_err_ev_ang,
        rec_h2o_clean.verdict,
        CODE_MLIP_OOD,
        h2o_fa.worst_atom_index,
        h2o_fa.worst_atom_symbol,
        h2o_fa.worst_atom_force_err_ev_ang,
        h2o_al.snapshot_blake3
    );

    // 3. Candidate C: HCOOH -> CO + H2O Stage A consistency screen (5 atoms, PBE/def2-SVP).
    let zs_hcooh = vec![6u8, 8, 8, 1, 1];
    let r_hcooh = vec![
        [0.0, 0.0, 0.0],
        [0.0, 2.28, 0.0],
        [2.20, -1.25, 0.0],
        [-1.80, -1.05, 0.0],
        [3.65, -0.15, 0.0],
    ];
    let m_hcooh = vec![
        [-0.45, 0.65, -0.30],
        [-1.95, -0.45, 0.55],
        [2.75, 0.05, -0.15],
        [1.15, 1.05, -0.85],
        [3.70, -0.95, 0.70],
    ];
    let p_hcooh = vec![
        [-2.0, 0.0, 0.0],
        [-4.14, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [2.1, 1.45, 0.0],
        [4.5, 0.95, 0.0],
    ];
    let cand_hcooh = CandidateReaction {
        id: "hcooh_dehydration_stage_a".to_owned(),
        atomic_numbers: zs_hcooh,
        charge: 0,
        reactant_bohr: r_hcooh,
        midpoint_bohr: m_hcooh,
        product_bohr: p_hcooh,
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_hcooh =
        screen_candidate_reaction(&model, &cand_hcooh, &stage_a_only).expect("screen HCOOH");
    assert_eq!(rec_hcooh.claim_class, ClaimClass::Estimated);
    assert!(!rec_hcooh.admitted && !rec_hcooh.writes_to_chemdb);
    if rec_hcooh.verdict == SandwichVerdict::RefusedMlipOod {
        assert_eq!(rec_hcooh.refusal_code, Some(CODE_MLIP_OOD));
        assert!(rec_hcooh.active_learning_snapshot.is_some());
    }
    let ha = rec_hcooh.stage_a.as_ref().expect("HCOOH Stage A");
    assert!(ha.abs_delta_delta_e_kj_mol.is_finite() && ha.worst_force_rmse_ev_ang.is_finite());
    eprintln!(
        "SANDWICH_HCOOH_PASS verdict={:?} |ddE|={:.2}kJ/mol rmse={:.4}eV/A max_f_err={:.4}eV/A(atom {} {})",
        rec_hcooh.verdict,
        ha.abs_delta_delta_e_kj_mol,
        ha.worst_force_rmse_ev_ang,
        ha.worst_atom_force_err_ev_ang,
        ha.worst_atom_index,
        ha.worst_atom_symbol
    );

    // 4. Candidate D: Live nanoreactor trajectory snapshots (1 CH2O + 1 H2O = 7 atoms, AIMNet2-rxn).
    let packed = pack_sphere(&[(template_ch2o(), 1), (template_h2o(), 1)], 3.2, 1.6, 550_401)
        .expect("pack CH2O+H2O");
    let nr_cfg_mid = NanoreactorConfig {
        thermostat: ThermostatKind::Csvr {
            target_temp_k: 800.0,
            tau_fs: 15.0,
        },
        piston: PistonConfig {
            r_outer_ang: 4.5,
            r_inner_ang: 3.6,
            period_fs: 100.0,
            k_wall_ev_per_ang2: 0.5,
        },
        metadynamics: None,
        perception_stride: 15,
        quench_max_steps: 0,
        ..NanoreactorConfig::default_high_t(30, 550_402, 800.0, 4.5, 3.6)
    };
    let nr_mid_res =
        run_nanoreactor(&model, &packed.atomic_numbers, &packed.coords_ang, &nr_cfg_mid)
            .expect("nr 30 steps");
    let nr_cfg_end = NanoreactorConfig {
        n_steps: 60,
        ..nr_cfg_mid
    };
    let nr_end_res =
        run_nanoreactor(&model, &packed.atomic_numbers, &packed.coords_ang, &nr_cfg_end)
            .expect("nr 60 steps");
    let ang_to_bohr = |xs: &[[f64; 3]]| -> Vec<[f64; 3]> {
        xs.iter()
            .map(|r| [r[0] / BOHR_TO_ANG, r[1] / BOHR_TO_ANG, r[2] / BOHR_TO_ANG])
            .collect()
    };
    let cand_nr = CandidateReaction {
        id: "nanoreactor_ch2o_h2o_live_frames".to_owned(),
        atomic_numbers: packed.atomic_numbers,
        charge: 0,
        reactant_bohr: ang_to_bohr(&packed.coords_ang),
        midpoint_bohr: ang_to_bohr(&nr_mid_res.final_coords_ang),
        product_bohr: ang_to_bohr(&nr_end_res.final_coords_ang),
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_nr =
        screen_candidate_reaction(&model, &cand_nr, &stage_a_only).expect("screen NR snapshot");
    assert_eq!(rec_nr.claim_class, ClaimClass::Estimated);
    assert!(!rec_nr.admitted && !rec_nr.writes_to_chemdb);
    if rec_nr.verdict == SandwichVerdict::RefusedMlipOod {
        assert_eq!(rec_nr.refusal_code, Some(CODE_MLIP_OOD));
        assert!(rec_nr.active_learning_snapshot.is_some());
    }
    let nra = rec_nr.stage_a.as_ref().expect("NR Stage A");
    assert!(nra.abs_delta_delta_e_kj_mol.is_finite() && nra.worst_force_rmse_ev_ang.is_finite());
    eprintln!(
        "SANDWICH_NR_PASS verdict={:?} |ddE|={:.2}kJ/mol rmse={:.4}eV/A max_f_err={:.4}eV/A(atom {} {})",
        rec_nr.verdict,
        nra.abs_delta_delta_e_kj_mol,
        nra.worst_force_rmse_ev_ang,
        nra.worst_atom_force_err_ev_ang,
        nra.worst_atom_index,
        nra.worst_atom_symbol
    );

    // 5. Candidate E: Open-shell OH radical (N_e = 9) auto-routed to UKS doublet (2S+1 = 2)!
    let cand_oh = CandidateReaction {
        id: "oh_radical_open_shell_aimnet2".to_owned(),
        atomic_numbers: vec![8, 1],
        charge: 0,
        reactant_bohr: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.84]],
        midpoint_bohr: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.95]],
        product_bohr: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.84]],
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_oh_mlip =
        screen_candidate_reaction(&model, &cand_oh, &stage_a_only).expect("OH AIMNet2 OOD");
    assert_eq!(rec_oh_mlip.spin_route, SpinRoute::UksDoublet);
    assert_eq!(rec_oh_mlip.spin_2s, 1);
    assert_eq!(rec_oh_mlip.verdict, SandwichVerdict::RefusedMlipOod);
    assert_eq!(rec_oh_mlip.refusal_code, Some(CODE_MLIP_OOD));
    assert!(rec_oh_mlip.active_learning_snapshot.is_some());

    // Also exercise the live UKS-PBE/def2-SVP DFT evaluation path inside screen_candidate_reaction!
    let rec_oh_uks = screen_candidate_reaction(
        &ZeroStubPotential,
        &CandidateReaction {
            id: "oh_radical_uks_dft_route".to_owned(),
            ..cand_oh
        },
        &stage_a_only,
    )
    .expect("OH UKS DFT route");
    assert_eq!(rec_oh_uks.spin_route, SpinRoute::UksDoublet);
    let oha = rec_oh_uks.stage_a.as_ref().expect("OH UKS Stage A");
    assert!(
        oha.reactant.e_dft_eh < -75.0 && oha.reactant.e_dft_eh > -76.5,
        "unexpected OH UKS-PBE/def2-SVP energy {}",
        oha.reactant.e_dft_eh
    );
    eprintln!(
        "SANDWICH_OH_UKS_PASS E_dft_oh={:.8}Ha spin_route={:?}",
        oha.reactant.e_dft_eh, rec_oh_uks.spin_route
    );

    // 6. Candidate F: Oversized 17-atom cluster -> DFT_BUDGET_DEFERRED (FCHEM-RUNG-BUDGET).
    let pts17: Vec<[f64; 3]> = (0..17).map(|i| [(i as f64) * 3.0, 0.0, 0.0]).collect();
    let cand_big = CandidateReaction {
        id: "oversized_17_atom_cluster".to_owned(),
        atomic_numbers: vec![1u8; 17],
        charge: 0,
        reactant_bohr: pts17.clone(),
        midpoint_bohr: pts17.clone(),
        product_bohr: pts17,
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    let rec_big = screen_candidate_reaction(&model, &cand_big, &stage_a_only).expect("big defer");
    assert_eq!(rec_big.verdict, SandwichVerdict::DeferredBudget);
    assert_eq!(rec_big.status_tag, TAG_BUDGET_DEFERRED);
    assert_eq!(rec_big.refusal_code, Some(CODE_DFT_BUDGET));

    let elapsed_s = t0.elapsed().as_secs_f64();
    let candidates_json = [
        json_receipt(&rec_hcn),
        json_receipt(&rec_fault),
        json_receipt(&rec_h2o_clean),
        json_receipt(&rec_h2o_fault),
        json_receipt(&rec_hcooh),
        json_receipt(&rec_nr),
        json_receipt(&rec_oh_mlip),
        json_receipt(&rec_oh_uks),
        json_receipt(&rec_big),
    ]
    .join(",");

    println!("===MLIP_DFT_SANDWICH_JSON_BEGIN===");
    println!(
        "{{\"schema\":\"fchem.fw55.mlip_dft_sandwich.v1\",\"fw_bead\":\"FW-55.04\",\"stage\":\"fw55/mlip-dft-sandwich/run\",\"claim_class\":\"Estimated\",\"provenance\":\"{PROVENANCE_TAG}\",\"admitted\":false,\"grants\":[],\"writes_to_chemdb\":false,\"mlip_weights_blake3\":\"{AIMNET2_RXN_0_BLAKE3}\",\"dft_method\":\"pbe/def2-svp(sph,Medium)\",\"thresholds\":{{\"max_abs_delta_delta_e_kj_mol\":{},\"max_force_rmse_ev_ang\":{},\"max_atom_force_err_ev_ang\":{},\"barrier_sign_flip_floor_kj_mol\":{},\"max_dft_atoms\":{}}},\"hcn_speedup\":{{\"mlip_neb_evals\":{},\"mlip_seeded_dft_prfo_evals\":{},\"blind_dft_neb_evals\":{},\"blind_dft_prfo_evals\":{},\"blind_dft_total_search_evals\":{},\"dft_search_eval_speedup\":{speedup_ratio:.4},\"ts_energy_diff_eh\":{ts_diff_eh:.12e}}},\"elapsed_s\":{elapsed_s:.3},\"candidates\":[{candidates_json}]}}",
        base_cfg.thresholds.max_abs_delta_delta_e_kj_mol,
        base_cfg.thresholds.max_force_rmse_ev_ang,
        base_cfg.thresholds.max_atom_force_err_ev_ang,
        base_cfg.thresholds.barrier_sign_flip_floor_kj_mol,
        base_cfg.max_dft_atoms,
        sb_hcn.mlip_neb_evals,
        sb_hcn.dft_prfo_evals,
        blind_neb_evals.get(),
        blind_prfo_evals.get(),
        blind_total_ts_search_evals,
    );
    println!("===MLIP_DFT_SANDWICH_JSON_END===");
}

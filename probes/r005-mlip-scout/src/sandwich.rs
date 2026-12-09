//! `FW-55.04` — MLIP-to-DFT Epistemic Sandwich & Fail-Closed OOD Disagreement Gate
//! (`FCHEM-RUNG-MLIP-OOD`, `FCHEM-RUNG-BUDGET`, `FCHEM-CLM-PERMISSION-EXCEEDED`, `NL-07`).
//!
//! Connects fast universal MLIP exploration (`r005-mlip-scout`, `AIMNet2-rxn`) directly to
//! pure-Rust first-principles Kohn–Sham DFT (`r004-abinitio`, RKS/UKS PBE/PBE0):
//!
//! 1. **Budget guard (`RULE 1.1`):** clusters with `N_atom > max_dft_atoms` (default `16`) are
//!    tagged `DFT_BUDGET_DEFERRED` with typed refusal `FCHEM-RUNG-BUDGET`.
//! 2. **Open-shell auto-routing:** odd electron count `(sum Z - charge) % 2 != 0` automatically
//!    switches DFT from RKS to UKS (`2S + 1 = 2` doublet) and records a higher-spin warning.
//! 3. **Stage A (fast force/energy consistency screen):** compares MLIP vs analytic DFT
//!    single-point energies & gradients across reactant, midpoint, and product snapshots
//!    (`|ΔΔE_rxn|`, force RMSE, max per-atom `||F_mlip - F_dft||` + offending atom index,
//!    and barrier sign-flip check).
//! 4. **Stage B (MLIP CI-NEB -> DFT P-RFO + Hessian + ±IRC TS confirmation):** uses cheap MLIP
//!    IDPP + CI-NEB to seed direct DFT P-RFO saddle refinement, converging to the identical DFT
//!    transition state (`< 1e-5 Ha`) in strictly fewer DFT gradient evaluations than blind DFT NEB.
//! 5. **Fail-closed OOD gate (`FCHEM-RUNG-MLIP-OOD`):** preserves every rejected snapshot as an
//!    explicit active-learning candidate with full discrepancy receipts (never silently dropped!).
//! 6. **`NL-07` lattice meet (`FCHEM-CLM-PERMISSION-EXCEEDED`):** an MLIP imitator can never hold
//!    stronger epistemic colour or permission than the DFT model it imitates (always `Estimated`).

use std::cell::Cell;
use std::fmt::Write as _;

use fchem_elements::Element;
use r004_abinitio::AngularConvention;
use r004_abinitio::basis::BasisName;
use r004_abinitio::dft::{DftConfig, GridPreset, XcFunctional};
use r004_abinitio::grad::{
    AtomIsotope, OptConfig, QmEngineSpec, QuantumMethodSpec, analyze_harmonic_hessian,
    compute_cartesian_hessian_fd, optimize_geometry_qm, resolve_isotope_masses_da,
};
use r004_abinitio::neb::{
    CiNebConfig, ConfirmedTsReceipt, IdppConfig, IrcConfig, PrfoConfig, ReferenceBasin,
    TsConfirmConfig, confirm_from_harmonic, generate_idpp_band, perceive_basin_identity,
    qm_eval_fn, refine_ts_prfo_nd, run_ci_neb_nd,
};
use r004_abinitio::units::HARTREE_TO_KJ_MOL;

use crate::potential::{
    BOHR_TO_ANG, ConservativePotential, HARTREE_TO_EV, PotentialError,
};
use crate::{ClaimClass, PROVENANCE_TAG};

/// Refusal code emitted when MLIP vs DFT discrepancy breaches OOD thresholds (`§29.6`, `NL-07`).
pub const CODE_MLIP_OOD: &str = "FCHEM-RUNG-MLIP-OOD";
/// Refusal code emitted when a cluster exceeds `max_dft_atoms` (`RULE 1.1`).
pub const CODE_DFT_BUDGET: &str = "FCHEM-RUNG-BUDGET";
/// Refusal code emitted when requested authority exceeds DFT ceiling (`NL-07`).
pub const CODE_PERMISSION_EXCEEDED: &str = "FCHEM-CLM-PERMISSION-EXCEEDED";
/// Status tag attached to clusters deferred above `max_dft_atoms`.
pub const TAG_BUDGET_DEFERRED: &str = "DFT_BUDGET_DEFERRED";

/// Conversion from `Ha / Bohr` to `eV / Å`.
pub const HA_PER_BOHR_TO_EV_PER_ANG: f64 = HARTREE_TO_EV / BOHR_TO_ANG;

// ============================================================================
// 1. NL-07 Epistemic & Permission Lattice Meet
// ============================================================================

/// Offered epistemic label for `NL-07` ceiling verification (probe outputs are strictly `Estimated`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum OfferedEpistemicLabel {
    Estimated = 0,
    Validated = 1,
    Verified = 2,
}

/// Ordered operation permission tier used strictly to enforce `NL-07` (`mlip <= dft`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum OperationPermission {
    None = 0,
    HypothesisDiscovery = 1,
    EstimatedScreen = 2,
    ValidatedDesign = 3,
}

/// Enforce **`NL-07`**: an MLIP surrogate may never claim an epistemic colour or operation
/// permission stronger than its verifying DFT ceiling (and never `Validated`/`Verified` in
/// this off-graph probe). Refuses with **`FCHEM-CLM-PERMISSION-EXCEEDED`**.
pub fn enforce_nl07_lattice_meet(
    requested_label: OfferedEpistemicLabel,
    requested_perm: OperationPermission,
    dft_ceiling_label: OfferedEpistemicLabel,
    dft_ceiling_perm: OperationPermission,
) -> Result<(ClaimClass, OperationPermission), PotentialError> {
    if requested_label > dft_ceiling_label {
        return Err(PotentialError::new(
            CODE_PERMISSION_EXCEEDED,
            format!(
                "NL-07 refusal: MLIP label {requested_label:?} exceeds DFT ceiling {dft_ceiling_label:?}"
            ),
            "Cap MLIP claim label at or below the verifying quantum model's label.",
        ));
    }
    if requested_label > OfferedEpistemicLabel::Estimated {
        return Err(PotentialError::new(
            CODE_PERMISSION_EXCEEDED,
            format!(
                "NL-07 refusal: requested epistemic label {requested_label:?} exceeds Estimated probe ceiling"
            ),
            "Off-graph MLIP/DFT outputs remain strictly Estimated; only independent measured admission mints Validated.",
        ));
    }
    if requested_perm > OperationPermission::EstimatedScreen {
        return Err(PotentialError::new(
            CODE_PERMISSION_EXCEEDED,
            format!(
                "NL-07 refusal: requested permission {requested_perm:?} exceeds Estimated probe ceiling (EstimatedScreen)"
            ),
            "ValidatedDesign permission requires independent measured admission, never off-graph MLIP/DFT.",
        ));
    }
    if requested_perm > dft_ceiling_perm {
        return Err(PotentialError::new(
            CODE_PERMISSION_EXCEEDED,
            format!(
                "NL-07 refusal: requested permission {requested_perm:?} exceeds DFT ceiling {dft_ceiling_perm:?}"
            ),
            "Reduce promoted candidate permission to at most the verifying DFT permission ceiling.",
        ));
    }
    Ok((ClaimClass::Estimated, requested_perm.min(dft_ceiling_perm)))
}

// ============================================================================
// 2. Configuration & Candidate Inputs
// ============================================================================

/// Electron-spin DFT route chosen automatically from `(atomic_numbers, charge)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpinRoute {
    /// Closed-shell even-electron restricted Kohn–Sham (`2S + 1 = 1`).
    RksSinglet,
    /// Open-shell odd-electron unrestricted Kohn–Sham (`2S + 1 = 2` doublet).
    UksDoublet,
}

/// Automatically select RKS singlet vs UKS doublet from `(atomic_numbers, charge)`.
/// Returns `(route, spin_2s, warnings)` and fails closed if `n_electrons <= 0`.
/// Note: even-electron open-shell diradicals/triplets (e.g. `O2`, `CH2`) default to `RksSinglet`
/// because parity alone cannot distinguish singlet vs triplet without explicit spin input.
pub fn detect_spin_route(
    atomic_numbers: &[u8],
    charge: i32,
) -> Result<(SpinRoute, u32, Vec<String>), PotentialError> {
    let n_e: i64 = atomic_numbers.iter().map(|&z| i64::from(z)).sum::<i64>() - i64::from(charge);
    if n_e <= 0 {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("non-positive electron count {n_e} for charge {charge}"),
            "Check atomic_numbers and total charge.",
        ));
    }
    if n_e % 2 == 0 {
        Ok((SpinRoute::RksSinglet, 0, Vec::new()))
    } else {
        Ok((
            SpinRoute::UksDoublet,
            1,
            vec![format!(
                "odd electron count (N_e={n_e}): auto-routed DFT from RKS to UKS doublet (2S+1=2); higher spin states (quartet/sextet) not yet tested"
            )],
        ))
    }
}

/// Fail-closed OOD gate thresholds explicitly logged in every sandwich receipt.
#[derive(Clone, Copy, Debug)]
pub struct OodThresholds {
    /// Max allowed `|ΔE_rxn(MLIP) - ΔE_rxn(DFT)|` [kJ/mol] (default `25.0`).
    pub max_abs_delta_delta_e_kj_mol: f64,
    /// Max allowed snapshot force RMSE `sqrt(mean ||F_mlip - F_dft||^2)` [eV/Å] (default `0.50`).
    pub max_force_rmse_ev_ang: f64,
    /// Max allowed single-atom force error `max ||F_mlip - F_dft||` [eV/Å] (default `1.00`).
    pub max_atom_force_err_ev_ang: f64,
    /// Minimum midpoint barrier magnitude [kJ/mol] above which opposite signs count as sign flip.
    pub barrier_sign_flip_floor_kj_mol: f64,
    /// Reject when Stage A detects a barrier sign flip between MLIP and DFT.
    pub reject_barrier_sign_flip: bool,
    /// Reject when Stage B DFT Hessian does not confirm exact `n_imag == 1`.
    pub require_single_imaginary_dft: bool,
}

impl Default for OodThresholds {
    fn default() -> Self {
        Self {
            max_abs_delta_delta_e_kj_mol: 25.0,
            max_force_rmse_ev_ang: 0.50,
            max_atom_force_err_ev_ang: 1.00,
            barrier_sign_flip_floor_kj_mol: 2.0,
            reject_barrier_sign_flip: true,
            require_single_imaginary_dft: true,
        }
    }
}

/// Full configuration for MLIP-to-DFT epistemic sandwich screening.
#[derive(Clone, Copy, Debug)]
pub struct SandwichConfig {
    /// Hard per-candidate atom cap under `RULE 1.1` (default `16`); larger clusters emit `FCHEM-RUNG-BUDGET`.
    pub max_dft_atoms: usize,
    pub functional: XcFunctional,
    pub basis: BasisName,
    pub angular: AngularConvention,
    pub grid_preset: GridPreset,
    pub n_threads: usize,
    pub thresholds: OodThresholds,
    /// Whether to execute Stage B (MLIP CI-NEB -> DFT P-RFO + Hessian + ±IRC).
    pub run_stage_b: bool,
    /// Number of images in the fast MLIP CI-NEB band (default `7`).
    pub mlip_neb_images: usize,
    /// Max FIRE iterations for MLIP CI-NEB (default `120`).
    pub mlip_neb_max_iter: usize,
    /// Max DFT P-RFO refinement steps seeded from MLIP saddle (default `25`).
    pub dft_prfo_max_steps: usize,
    /// Optional DFT permission ceiling for `NL-07` lattice meet.
    pub dft_permission_ceiling: OperationPermission,
}

impl Default for SandwichConfig {
    fn default() -> Self {
        let n_threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get().clamp(1, 8));
        Self {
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
        }
    }
}

/// Candidate reaction snapshot triple (in **Bohr**) offered to the epistemic sandwich.
#[derive(Clone, Debug)]
pub struct CandidateReaction {
    pub id: String,
    pub atomic_numbers: Vec<u8>,
    pub charge: i32,
    pub reactant_bohr: Vec<[f64; 3]>,
    pub midpoint_bohr: Vec<[f64; 3]>,
    pub product_bohr: Vec<[f64; 3]>,
    /// Whether reactant/product endpoints should be DFT-optimized before Stage B TS confirmation.
    pub optimize_endpoints_for_stage_b: bool,
    /// Whether Stage B IDPP band interpolation should apply Kabsch endpoint alignment
    /// (`false` recommended for collinear 1,2-shifts like `HCN -> HNC` so heavy atoms stay anchored).
    pub idpp_kabsch_align: bool,
    /// Optional explicit MLIP force perturbation `[atom_idx, df_x, df_y, df_z]` [eV/Å] on midpoint
    /// snapshot (strictly for planted-negative OOD fault-injection tests; `None` in normal runs).
    pub midpoint_force_fault_ev_ang: Option<(usize, [f64; 3])>,
}

// ============================================================================
// 3. Discrepancy Metrics & Receipts
// ============================================================================

/// Per-snapshot force consistency diagnostics between MLIP and analytic DFT gradients.
#[derive(Clone, Debug)]
pub struct SnapshotDiscrepancy {
    pub label: &'static str,
    pub e_mlip_eh: f64,
    pub e_dft_eh: f64,
    /// `sqrt(mean_i ||F_mlip,i - F_dft,i||^2)` [eV/Å].
    pub force_rmse_ev_ang: f64,
    /// `max_i ||F_mlip,i - F_dft,i||` [eV/Å].
    pub max_atom_force_err_ev_ang: f64,
    /// Atom index `i` attaining `max_atom_force_err_ev_ang`.
    pub offending_atom_index: usize,
    pub offending_atom_symbol: &'static str,
}

/// Stage A energy/force consistency report across reactant, midpoint, and product snapshots.
#[derive(Clone, Debug)]
pub struct StageAReport {
    pub reactant: SnapshotDiscrepancy,
    pub midpoint: SnapshotDiscrepancy,
    pub product: SnapshotDiscrepancy,
    pub delta_e_rxn_mlip_kj_mol: f64,
    pub delta_e_rxn_dft_kj_mol: f64,
    pub abs_delta_delta_e_kj_mol: f64,
    pub midpoint_barrier_mlip_kj_mol: f64,
    pub midpoint_barrier_dft_kj_mol: f64,
    pub barrier_sign_flip: bool,
    pub worst_force_rmse_ev_ang: f64,
    pub worst_rmse_snapshot_label: &'static str,
    pub worst_atom_force_err_ev_ang: f64,
    pub worst_snapshot_label: &'static str,
    pub worst_atom_index: usize,
    pub worst_atom_symbol: &'static str,
    pub mlip_evals: usize,
    pub dft_evals: usize,
}

/// Stage B MLIP-seeded DFT transition-state refinement & IRC confirmation report.
#[derive(Clone, Debug)]
pub struct StageBReport {
    pub mlip_neb_evals: usize,
    pub mlip_neb_converged: bool,
    pub mlip_ts_coords_bohr: Vec<[f64; 3]>,
    pub dft_prfo_evals: usize,
    pub dft_hessian_evals: usize,
    pub dft_irc_evals: usize,
    pub dft_prfo_converged: bool,
    pub ts_dft_energy_eh: f64,
    pub ts_dft_max_abs_grad: f64,
    pub ts_dft_imag_freq_cm_inv: f64,
    pub ts_dft_n_imag: usize,
    pub rmsd_mlip_vs_dft_ts_bohr: f64,
    pub confirmed: Option<ConfirmedTsReceipt>,
    pub stage_b_error: Option<String>,
}

/// Preserved active-learning record for every candidate refused by `FCHEM-RUNG-MLIP-OOD`.
#[derive(Clone, Debug)]
pub struct ActiveLearningSnapshot {
    pub candidate_id: String,
    pub snapshot_label: &'static str,
    pub refusal_code: &'static str,
    pub reasons: Vec<String>,
    pub offending_atom_index: usize,
    pub max_atom_force_err_ev_ang: f64,
    pub force_rmse_ev_ang: f64,
    pub abs_delta_delta_e_kj_mol: f64,
    pub xyz_bohr: String,
    pub snapshot_blake3: String,
}

/// Final disposition of one candidate reaction through the MLIP-to-DFT epistemic sandwich.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SandwichVerdict {
    /// Passed Stage A (and Stage B if enabled) within OOD thresholds; still strictly `Estimated`.
    DftConsistentEstimated,
    /// Refused by fail-closed OOD disagreement gate (`FCHEM-RUNG-MLIP-OOD`); logged for active learning.
    RefusedMlipOod,
    /// Deferred because `N_atom > max_dft_atoms` (`FCHEM-RUNG-BUDGET`, `DFT_BUDGET_DEFERRED`).
    DeferredBudget,
}

/// Full auditable receipt for one candidate reaction screened by `screen_candidate_reaction`.
#[derive(Clone, Debug)]
pub struct SandwichReceipt {
    pub candidate_id: String,
    pub n_atoms: usize,
    pub charge: i32,
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub granted_permission: OperationPermission,
    pub spin_route: SpinRoute,
    pub spin_2s: u32,
    pub verdict: SandwichVerdict,
    pub status_tag: &'static str,
    pub refusal_code: Option<&'static str>,
    pub refusal_reasons: Vec<String>,
    pub thresholds: OodThresholds,
    pub stage_a: Option<StageAReport>,
    pub stage_b: Option<StageBReport>,
    pub active_learning_snapshot: Option<ActiveLearningSnapshot>,
    pub warnings: Vec<String>,
}

/// Pure helper computing `(force_rmse_ev_ang, max_atom_err_ev_ang, offending_atom_index)` from
/// two atomic force slices expressed in **Hartree / Bohr**.
#[must_use]
pub fn compute_force_discrepancy_ha_bohr(
    f_mlip_ha_bohr: &[[f64; 3]],
    f_dft_ha_bohr: &[[f64; 3]],
) -> (f64, f64, usize) {
    if f_mlip_ha_bohr.len() != f_dft_ha_bohr.len() {
        return (f64::NAN, f64::NAN, 0);
    }
    let n = f_mlip_ha_bohr.len();
    if n == 0 {
        return (0.0, 0.0, 0);
    }
    let mut sum_sq = 0.0_f64;
    let mut max_err = 0.0_f64;
    let mut worst_idx = 0usize;
    for i in 0..n {
        let dx = (f_mlip_ha_bohr[i][0] - f_dft_ha_bohr[i][0]) * HA_PER_BOHR_TO_EV_PER_ANG;
        let dy = (f_mlip_ha_bohr[i][1] - f_dft_ha_bohr[i][1]) * HA_PER_BOHR_TO_EV_PER_ANG;
        let dz = (f_mlip_ha_bohr[i][2] - f_dft_ha_bohr[i][2]) * HA_PER_BOHR_TO_EV_PER_ANG;
        let norm2 = dx * dx + dy * dy + dz * dz;
        sum_sq += norm2;
        let norm = norm2.sqrt();
        if !norm.is_finite() {
            return (f64::NAN, f64::NAN, i);
        }
        if norm > max_err {
            max_err = norm;
            worst_idx = i;
        }
    }
    ((sum_sq / (n as f64)).sqrt(), max_err, worst_idx)
}

/// Evaluate fail-closed OOD gate against Stage A (and optional Stage B `n_imag`).
#[must_use]
pub fn evaluate_ood_reasons(
    stage_a: &StageAReport,
    stage_b_n_imag: Option<usize>,
    th: OodThresholds,
) -> Vec<String> {
    let mut reasons = Vec::new();
    if !stage_a.abs_delta_delta_e_kj_mol.is_finite()
        || stage_a.abs_delta_delta_e_kj_mol > th.max_abs_delta_delta_e_kj_mol
    {
        reasons.push(format!(
            "|dE_mlip - dE_dft| = {:.3} kJ/mol > {:.3} kJ/mol",
            stage_a.abs_delta_delta_e_kj_mol, th.max_abs_delta_delta_e_kj_mol
        ));
    }
    if !stage_a.worst_force_rmse_ev_ang.is_finite()
        || stage_a.worst_force_rmse_ev_ang > th.max_force_rmse_ev_ang
    {
        reasons.push(format!(
            "force_rmse = {:.4} eV/A > {:.4} eV/A (snapshot='{}')",
            stage_a.worst_force_rmse_ev_ang,
            th.max_force_rmse_ev_ang,
            stage_a.worst_rmse_snapshot_label
        ));
    }
    if !stage_a.worst_atom_force_err_ev_ang.is_finite()
        || stage_a.worst_atom_force_err_ev_ang > th.max_atom_force_err_ev_ang
    {
        reasons.push(format!(
            "max_atom_force_err = {:.4} eV/A > {:.4} eV/A on atom {} ({}, snapshot='{}')",
            stage_a.worst_atom_force_err_ev_ang,
            th.max_atom_force_err_ev_ang,
            stage_a.worst_atom_index,
            stage_a.worst_atom_symbol,
            stage_a.worst_snapshot_label
        ));
    }
    if !stage_a.midpoint_barrier_mlip_kj_mol.is_finite()
        || !stage_a.midpoint_barrier_dft_kj_mol.is_finite()
    {
        reasons.push(format!(
            "non-finite midpoint barrier: mlip={} kJ/mol vs dft={} kJ/mol",
            stage_a.midpoint_barrier_mlip_kj_mol, stage_a.midpoint_barrier_dft_kj_mol
        ));
    } else if th.reject_barrier_sign_flip && stage_a.barrier_sign_flip {
        reasons.push(format!(
            "barrier_sign_flip: mlip={:+.2} kJ/mol vs dft={:+.2} kJ/mol",
            stage_a.midpoint_barrier_mlip_kj_mol, stage_a.midpoint_barrier_dft_kj_mol
        ));
    }
    if th.require_single_imaginary_dft
        && let Some(ni) = stage_b_n_imag
        && ni != 1
    {
        reasons.push(format!("n_imag_dft = {ni} != 1"));
    }
    reasons
}

fn flatten_bohr(coords: &[[f64; 3]]) -> Vec<f64> {
    let mut v = Vec::with_capacity(coords.len() * 3);
    for c in coords {
        v.extend_from_slice(c);
    }
    v
}

fn unflatten_bohr(v: &[f64]) -> Vec<[f64; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

fn com_rmsd_bohr(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mean = |xs: &[[f64; 3]]| -> [f64; 3] {
        let mut s = [0.0; 3];
        for c in &xs[..n] {
            s[0] += c[0];
            s[1] += c[1];
            s[2] += c[2];
        }
        [s[0] / (n as f64), s[1] / (n as f64), s[2] / (n as f64)]
    };
    let ma = mean(a);
    let mb = mean(b);
    let mut sum_sq = 0.0_f64;
    for i in 0..n {
        for d in 0..3 {
            let diff = (a[i][d] - ma[d]) - (b[i][d] - mb[d]);
            sum_sq += diff * diff;
        }
    }
    (sum_sq / (n as f64)).sqrt()
}

fn format_xyz_bohr(z: &[u8], coords: &[[f64; 3]], comment: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "{}", z.len());
    let _ = writeln!(s, "{comment}");
    for (&zi, r) in z.iter().zip(coords.iter()) {
        let sym = Element::from_atomic_number(zi)
            .map(Element::symbol)
            .unwrap_or("X");
        let _ = writeln!(s, "{sym:<2} {:>16.10} {:>16.10} {:>16.10}", r[0], r[1], r[2]);
    }
    s
}

fn build_dft_spec(cfg: &SandwichConfig, charge: i32, spin_2s: u32) -> QmEngineSpec {
    let mut dft_cfg = if spin_2s > 0 {
        let mut u = DftConfig::uks(cfg.functional, charge, spin_2s);
        u.uks_beta_hole_window_eh = 0.50;
        u
    } else {
        DftConfig::rks(cfg.functional, charge)
    }
    .with_grid_preset(cfg.grid_preset);
    dft_cfg.conv_energy_eh = 1.0e-11;
    dft_cfg.conv_diis_rms = if spin_2s > 0 { 1.0e-8 } else { 1.0e-9 };
    dft_cfg.max_iter = 180;
    dft_cfg.n_threads = cfg.n_threads.clamp(1, 8);
    let mut spec = QmEngineSpec::new(cfg.basis, QuantumMethodSpec::Dft(dft_cfg));
    spec.angular_override = Some(cfg.angular);
    spec
}

fn sym_of(z: u8) -> &'static str {
    Element::from_atomic_number(z)
        .map(Element::symbol)
        .unwrap_or("X")
}

/// Screen a single candidate reaction through the full MLIP-to-DFT epistemic sandwich:
/// budget guard -> spin auto-route -> Stage A consistency screen -> optional Stage B
/// MLIP CI-NEB + DFT P-RFO + Hessian + ±IRC -> fail-closed `FCHEM-RUNG-MLIP-OOD` + `NL-07` meet.
pub fn screen_candidate_reaction<P: ConservativePotential>(
    mlip: &P,
    cand: &CandidateReaction,
    cfg: &SandwichConfig,
) -> Result<SandwichReceipt, PotentialError> {
    let n = cand.atomic_numbers.len();
    if n == 0
        || cand.reactant_bohr.len() != n
        || cand.midpoint_bohr.len() != n
        || cand.product_bohr.len() != n
    {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("candidate '{}' has empty or mismatched snapshot lengths", cand.id),
            "Supply matching non-empty reactant, midpoint, and product coordinate slices.",
        ));
    }

    let th = cfg.thresholds;
    if !th.max_abs_delta_delta_e_kj_mol.is_finite()
        || th.max_abs_delta_delta_e_kj_mol < 0.0
        || !th.max_force_rmse_ev_ang.is_finite()
        || th.max_force_rmse_ev_ang < 0.0
        || !th.max_atom_force_err_ev_ang.is_finite()
        || th.max_atom_force_err_ev_ang < 0.0
        || !th.barrier_sign_flip_floor_kj_mol.is_finite()
        || th.barrier_sign_flip_floor_kj_mol < 0.0
    {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "OodThresholds contain non-finite or negative threshold",
            "Provide finite non-negative OOD disagreement thresholds.",
        ));
    }
    if let Some((aidx, df)) = cand.midpoint_force_fault_ev_ang
        && (aidx >= n || !df.iter().all(|v| v.is_finite()))
    {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid midpoint_force_fault_ev_ang atom_idx={aidx} (n_atoms={n}) or non-finite vector"),
            "Supply a valid atom index < n_atoms and finite eV/A force perturbation.",
        ));
    }
    for (lbl, pts) in [
        ("reactant", &cand.reactant_bohr),
        ("midpoint", &cand.midpoint_bohr),
        ("product", &cand.product_bohr),
    ] {
        if !pts.iter().all(|r| r.iter().all(|v| v.is_finite())) {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                format!("candidate '{}' has non-finite coordinates in {lbl} snapshot", cand.id),
                "Verify finite Cartesian coordinates in Bohr.",
            ));
        }
    }

    let (spin_route, spin_2s, mut warnings) = detect_spin_route(&cand.atomic_numbers, cand.charge)?;
    let (claim_class, max_perm) = enforce_nl07_lattice_meet(
        OfferedEpistemicLabel::Estimated,
        cfg.dft_permission_ceiling,
        OfferedEpistemicLabel::Estimated,
        cfg.dft_permission_ceiling,
    )?;

    // 1. Hard atom-count budget guard (RULE 1.1 -> DFT_BUDGET_DEFERRED / FCHEM-RUNG-BUDGET).
    if n > cfg.max_dft_atoms {
        return Ok(SandwichReceipt {
            candidate_id: cand.id.clone(),
            n_atoms: n,
            charge: cand.charge,
            claim_class,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            granted_permission: OperationPermission::None,
            spin_route,
            spin_2s,
            verdict: SandwichVerdict::DeferredBudget,
            status_tag: TAG_BUDGET_DEFERRED,
            refusal_code: Some(CODE_DFT_BUDGET),
            refusal_reasons: vec![format!(
                "cluster size N_atom={n} exceeds max_dft_atoms={} (RULE 1.1 budget cap)",
                cfg.max_dft_atoms
            )],
            thresholds: cfg.thresholds,
            stage_a: None,
            stage_b: None,
            active_learning_snapshot: None,
            warnings,
        });
    }

    let dft_spec = build_dft_spec(cfg, cand.charge, spin_2s);
    let eval_snapshot = |label: &'static str,
                         coords: &[[f64; 3]],
                         fault: Option<(usize, [f64; 3])>|
     -> Result<SnapshotDiscrepancy, PotentialError> {
        let (e_mlip, mut f_mlip) = mlip.eval(&cand.atomic_numbers, coords)?;
        if f_mlip.len() != n {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "MLIP returned {} force vectors for {n} atoms on '{}' ({label})",
                    f_mlip.len(),
                    cand.id
                ),
                "ConservativePotential::eval must return exactly one force vector per atom.",
            ));
        }
        if let Some((aidx, df_ev)) = fault {
            for d in 0..3 {
                f_mlip[aidx][d] += df_ev[d] / HA_PER_BOHR_TO_EV_PER_ANG;
            }
        }
        let (e_dft, g_dft) = qm_eval_fn(&cand.atomic_numbers, coords, &dft_spec).map_err(|e| {
            PotentialError::new(
                e.code,
                format!("DFT Stage-A single-point failed on '{}' ({label}): {e}", cand.id),
                "Inspect geometry or increase DFT max_iter.",
            )
        })?;
        if g_dft.len() != n {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "DFT returned {} gradients for {n} atoms on '{}' ({label})",
                    g_dft.len(),
                    cand.id
                ),
                "Inspect analytic DFT gradient evaluation.",
            ));
        }
        // Convert gradient g = +dE/dR to force f = -dE/dR.
        let f_dft: Vec<[f64; 3]> = g_dft.iter().map(|g| [-g[0], -g[1], -g[2]]).collect();
        let (rmse, max_err, worst_i) = compute_force_discrepancy_ha_bohr(&f_mlip, &f_dft);
        Ok(SnapshotDiscrepancy {
            label,
            e_mlip_eh: e_mlip,
            e_dft_eh: e_dft,
            force_rmse_ev_ang: rmse,
            max_atom_force_err_ev_ang: max_err,
            offending_atom_index: worst_i,
            offending_atom_symbol: sym_of(cand.atomic_numbers[worst_i]),
        })
    };

    // 2. Stage A fast energy/force consistency screen (uniform OOD preservation across all 3 snapshots).
    let make_mlip_ood_receipt = |snap_label: &'static str,
                                 snap_coords: &[[f64; 3]],
                                 err: PotentialError,
                                 mut warns: Vec<String>|
     -> SandwichReceipt {
        warns.push(format!("MLIP refused {snap_label} snapshot ({err}); DFT still available"));
        let xyz = format_xyz_bohr(&cand.atomic_numbers, snap_coords, &err.reason);
        let digest = format!("b3:{}", fs_blake3::hash_bytes(xyz.as_bytes()).to_hex());
        SandwichReceipt {
            candidate_id: cand.id.clone(),
            n_atoms: n,
            charge: cand.charge,
            claim_class,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            granted_permission: OperationPermission::None,
            spin_route,
            spin_2s,
            verdict: SandwichVerdict::RefusedMlipOod,
            status_tag: CODE_MLIP_OOD,
            refusal_code: Some(CODE_MLIP_OOD),
            refusal_reasons: vec![err.reason.clone()],
            thresholds: cfg.thresholds,
            stage_a: None,
            stage_b: None,
            active_learning_snapshot: Some(ActiveLearningSnapshot {
                candidate_id: cand.id.clone(),
                snapshot_label: snap_label,
                refusal_code: CODE_MLIP_OOD,
                reasons: vec![err.reason],
                offending_atom_index: 0,
                max_atom_force_err_ev_ang: f64::NAN,
                force_rmse_ev_ang: f64::NAN,
                abs_delta_delta_e_kj_mol: f64::NAN,
                xyz_bohr: xyz,
                snapshot_blake3: digest,
            }),
            warnings: warns,
        }
    };
    if cand.charge != 0 {
        let err = PotentialError::new(
            CODE_MLIP_OOD,
            format!(
                "non-zero total charge {} unsupported by neutral-only ConservativePotential::eval (refused to prevent silent neutral-MLIP vs charged-DFT comparison)",
                cand.charge
            ),
            "Route charged candidates directly to DFT or use a charge-aware potential interface.",
        );
        return Ok(make_mlip_ood_receipt("reactant", &cand.reactant_bohr, err, warnings));
    }
    let s_r = match eval_snapshot("reactant", &cand.reactant_bohr, None) {
        Ok(s) => s,
        Err(err) if err.code == CODE_MLIP_OOD => {
            return Ok(make_mlip_ood_receipt("reactant", &cand.reactant_bohr, err, warnings));
        }
        Err(err) => return Err(err),
    };
    let s_m = match eval_snapshot("midpoint", &cand.midpoint_bohr, cand.midpoint_force_fault_ev_ang)
    {
        Ok(s) => s,
        Err(err) if err.code == CODE_MLIP_OOD => {
            return Ok(make_mlip_ood_receipt("midpoint", &cand.midpoint_bohr, err, warnings));
        }
        Err(err) => return Err(err),
    };
    let s_p = match eval_snapshot("product", &cand.product_bohr, None) {
        Ok(s) => s,
        Err(err) if err.code == CODE_MLIP_OOD => {
            return Ok(make_mlip_ood_receipt("product", &cand.product_bohr, err, warnings));
        }
        Err(err) => return Err(err),
    };

    let de_mlip_kj = (s_p.e_mlip_eh - s_r.e_mlip_eh) * HARTREE_TO_KJ_MOL;
    let de_dft_kj = (s_p.e_dft_eh - s_r.e_dft_eh) * HARTREE_TO_KJ_MOL;
    let abs_dde_kj = (de_mlip_kj - de_dft_kj).abs();
    let bar_mlip_kj = (s_m.e_mlip_eh - s_r.e_mlip_eh) * HARTREE_TO_KJ_MOL;
    let bar_dft_kj = (s_m.e_dft_eh - s_r.e_dft_eh) * HARTREE_TO_KJ_MOL;
    let fl = cfg.thresholds.barrier_sign_flip_floor_kj_mol;
    let sign_flip = (bar_mlip_kj > fl && bar_dft_kj < -fl) || (bar_mlip_kj < -fl && bar_dft_kj > fl);

    let worst_rmse_snap = [&s_r, &s_m, &s_p]
        .into_iter()
        .max_by(|a, b| a.force_rmse_ev_ang.total_cmp(&b.force_rmse_ev_ang))
        .expect("3 snapshots");
    let worst_atom_snap = [&s_r, &s_m, &s_p]
        .into_iter()
        .max_by(|a, b| a.max_atom_force_err_ev_ang.total_cmp(&b.max_atom_force_err_ev_ang))
        .expect("3 snapshots");
    let worst_coords = match worst_atom_snap.label {
        "reactant" => &cand.reactant_bohr,
        "midpoint" => &cand.midpoint_bohr,
        _ => &cand.product_bohr,
    };

    let stage_a = StageAReport {
        delta_e_rxn_mlip_kj_mol: de_mlip_kj,
        delta_e_rxn_dft_kj_mol: de_dft_kj,
        abs_delta_delta_e_kj_mol: abs_dde_kj,
        midpoint_barrier_mlip_kj_mol: bar_mlip_kj,
        midpoint_barrier_dft_kj_mol: bar_dft_kj,
        barrier_sign_flip: sign_flip,
        worst_force_rmse_ev_ang: worst_rmse_snap.force_rmse_ev_ang,
        worst_rmse_snapshot_label: worst_rmse_snap.label,
        worst_atom_force_err_ev_ang: worst_atom_snap.max_atom_force_err_ev_ang,
        worst_snapshot_label: worst_atom_snap.label,
        worst_atom_index: worst_atom_snap.offending_atom_index,
        worst_atom_symbol: worst_atom_snap.offending_atom_symbol,
        reactant: s_r,
        midpoint: s_m,
        product: s_p,
        mlip_evals: 3,
        dft_evals: 3,
    };

    // Run Stage B whenever requested except on synthetic Stage-A midpoint fault-injection runs
    // (allowing Stage B TS speedup comparison even when functional mismatch exceeds Stage-A tolerance;
    // any Stage-A exceedance still forces RefusedMlipOod below!).
    let stage_a_reasons = evaluate_ood_reasons(&stage_a, None, cfg.thresholds);
    let stage_b = if cfg.run_stage_b && cand.midpoint_force_fault_ev_ang.is_none() {
        let isos: Vec<AtomIsotope> = cand
            .atomic_numbers
            .iter()
            .map(|&z| AtomIsotope::most_abundant(z))
            .collect();
        let masses = resolve_isotope_masses_da(&isos).map_err(|e| {
            PotentialError::new("FCHEM-IO-SCHEMA-INVALID", format!("{e}"), "Verify Z.")
        })?;
        let opt_cfg = OptConfig {
            max_steps: 40,
            max_grad_tol: 5.0e-5,
            rms_grad_tol: 2.5e-5,
            delta_e_tol: 1.0e-8,
            fail_on_unconverged: false,
            ..OptConfig::default()
        };
        let (r_coords, r_e) = if cand.optimize_endpoints_for_stage_b {
            let atoms: Vec<(u8, [f64; 3])> = cand
                .atomic_numbers
                .iter()
                .copied()
                .zip(cand.reactant_bohr.iter().copied())
                .collect();
            let o = optimize_geometry_qm(&atoms, &dft_spec, &opt_cfg)
                .map_err(|e| PotentialError::new("FCHEM-RUNG-BUDGET", format!("{e}"), "Check reactant."))?;
            (o.final_coords_bohr, o.final_energy_eh)
        } else {
            (cand.reactant_bohr.clone(), stage_a.reactant.e_dft_eh)
        };
        let (p_coords, p_e) = if cand.optimize_endpoints_for_stage_b {
            let atoms: Vec<(u8, [f64; 3])> = cand
                .atomic_numbers
                .iter()
                .copied()
                .zip(cand.product_bohr.iter().copied())
                .collect();
            let o = optimize_geometry_qm(&atoms, &dft_spec, &opt_cfg)
                .map_err(|e| PotentialError::new("FCHEM-RUNG-BUDGET", format!("{e}"), "Check product."))?;
            (o.final_coords_bohr, o.final_energy_eh)
        } else {
            (cand.product_bohr.clone(), stage_a.product.e_dft_eh)
        };

        // Fast MLIP IDPP + CI-NEB to obtain initial saddle guess R‡_mlip and tangent.
        let idpp = generate_idpp_band(
            &r_coords,
            &p_coords,
            &IdppConfig {
                n_images: cfg.mlip_neb_images.max(5),
                kabsch_align: cand.idpp_kabsch_align,
                transverse_kick_bohr: 0.9,
                ..IdppConfig::default()
            },
        )
        .map_err(|e| PotentialError::new("FCHEM-NUM-SINGULAR-GEOMETRY", format!("{e}"), "Check endpoints."))?;
        let init_band: Vec<Vec<f64>> = idpp.images_bohr.iter().map(|im| flatten_bohr(im)).collect();
        let mlip_cnt = Cell::new(0usize);
        let mlip_neb = run_ci_neb_nd(
            &init_band,
            &CiNebConfig {
                spring_k: 0.08,
                climb_trigger: 0.025,
                climb_force_after_iter: Some(15),
                enable_climbing: true,
                force_tol: 1.5e-3,
                max_iter: cfg.mlip_neb_max_iter,
                max_step: 0.14,
                fire_dt: 0.6,
                fire_dt_max: 2.0,
                remove_3d_translation: true,
            },
            |x| {
                mlip_cnt.set(mlip_cnt.get() + 1);
                let (e, f) = mlip.eval(&cand.atomic_numbers, &unflatten_bohr(x)).map_err(|err| {
                    r004_abinitio::scf::ScfError {
                        code: err.code,
                        message: format!("{} (remedy: {})", err.reason, err.remedy),
                        remediation: "Inspect MLIP snapshot or route candidate directly to DFT.",
                    }
                })?;
                let g: Vec<[f64; 3]> = f.iter().map(|fi| [-fi[0], -fi[1], -fi[2]]).collect();
                Ok((e, flatten_bohr(&g)))
            },
        );
        match mlip_neb {
            Ok(nb) => {
                let mlip_ts_flat = &nb.images[nb.climbing_index];
                let mlip_ts_coords = unflatten_bohr(mlip_ts_flat);
                let dft_prfo_cnt = Cell::new(0usize);
                let prfo = refine_ts_prfo_nd(
                    mlip_ts_flat,
                    Some(&nb.climbing_tangent),
                    &PrfoConfig {
                        grad_tol: 8.0e-5,
                        rms_tol: 4.0e-5,
                        max_steps: cfg.dft_prfo_max_steps,
                        trust_radius: 0.14,
                        hess_refresh_every: 6,
                        ..PrfoConfig::default()
                    },
                    |x| {
                        dft_prfo_cnt.set(dft_prfo_cnt.get() + 1);
                        let (e, g) = qm_eval_fn(&cand.atomic_numbers, &unflatten_bohr(x), &dft_spec)?;
                        Ok((e, flatten_bohr(&g)))
                    },
                );
                match prfo {
                    Ok(pr) => {
                        let ts_coords = unflatten_bohr(&pr.coords);
                        let hess_cnt = Cell::new(0usize);
                        let hess = compute_cartesian_hessian_fd(&ts_coords, 5.0e-3, |c| {
                            hess_cnt.set(hess_cnt.get() + 1);
                            Ok(qm_eval_fn(&cand.atomic_numbers, c, &dft_spec)?.1)
                        });
                        match hess.and_then(|h| analyze_harmonic_hessian(&ts_coords, &masses, &h, -50.0)) {
                            Ok(harm) => {
                                let n_imag = harm.n_imaginary;
                                let imag_f = harm.frequencies_cm_inv.first().copied().unwrap_or(0.0);
                                let ref_r = ReferenceBasin {
                                    label: format!("{}_R", cand.id),
                                    coords_bohr: r_coords.clone(),
                                    energy_eh: r_e,
                                    identity: perceive_basin_identity(
                                        &cand.atomic_numbers,
                                        &r_coords,
                                        cand.charge,
                                        spin_2s,
                                    )
                                    .map_err(|e| PotentialError::new("FCHEM-IO-SCHEMA-INVALID", format!("{e}"), "Check R."))?,
                                };
                                let ref_p = ReferenceBasin {
                                    label: format!("{}_P", cand.id),
                                    coords_bohr: p_coords.clone(),
                                    energy_eh: p_e,
                                    identity: perceive_basin_identity(
                                        &cand.atomic_numbers,
                                        &p_coords,
                                        cand.charge,
                                        spin_2s,
                                    )
                                    .map_err(|e| PotentialError::new("FCHEM-IO-SCHEMA-INVALID", format!("{e}"), "Check P."))?,
                                };
                                let irc_cnt = Cell::new(0usize);
                                let conf_res = confirm_from_harmonic(
                                    &cand.atomic_numbers,
                                    &masses,
                                    &ts_coords,
                                    pr.energy,
                                    pr.max_abs_grad,
                                    harm,
                                    &ref_r,
                                    &ref_p,
                                    cand.charge,
                                    spin_2s,
                                    &TsConfirmConfig {
                                        endpoint_energy_tol_eh: 2.0e-5,
                                        irc: IrcConfig {
                                            step_size_mw: 0.20,
                                            max_steps_per_side: 40,
                                            quench_opt: opt_cfg,
                                            ..IrcConfig::default()
                                        },
                                        ..TsConfirmConfig::default()
                                    },
                                    &mut |c| {
                                        irc_cnt.set(irc_cnt.get() + 1);
                                        qm_eval_fn(&cand.atomic_numbers, c, &dft_spec)
                                    },
                                );
                                let (confirmed, stage_b_error) = match conf_res {
                                    Ok(rec) => (Some(rec), None),
                                    Err(err) => (None, Some(err.to_string())),
                                };
                                Some(StageBReport {
                                    mlip_neb_evals: mlip_cnt.get(),
                                    mlip_neb_converged: nb.converged,
                                    rmsd_mlip_vs_dft_ts_bohr: com_rmsd_bohr(&mlip_ts_coords, &ts_coords),
                                    mlip_ts_coords_bohr: mlip_ts_coords,
                                    dft_prfo_evals: dft_prfo_cnt.get(),
                                    dft_hessian_evals: hess_cnt.get(),
                                    dft_irc_evals: irc_cnt.get(),
                                    dft_prfo_converged: pr.converged,
                                    ts_dft_energy_eh: pr.energy,
                                    ts_dft_max_abs_grad: pr.max_abs_grad,
                                    ts_dft_imag_freq_cm_inv: imag_f,
                                    ts_dft_n_imag: n_imag,
                                    confirmed,
                                    stage_b_error,
                                })
                            }
                            Err(err) => Some(StageBReport {
                                mlip_neb_evals: mlip_cnt.get(),
                                mlip_neb_converged: nb.converged,
                                rmsd_mlip_vs_dft_ts_bohr: com_rmsd_bohr(&mlip_ts_coords, &ts_coords),
                                mlip_ts_coords_bohr: mlip_ts_coords,
                                dft_prfo_evals: dft_prfo_cnt.get(),
                                dft_hessian_evals: hess_cnt.get(),
                                dft_irc_evals: 0,
                                dft_prfo_converged: pr.converged,
                                ts_dft_energy_eh: pr.energy,
                                ts_dft_max_abs_grad: pr.max_abs_grad,
                                ts_dft_imag_freq_cm_inv: 0.0,
                                ts_dft_n_imag: 0,
                                confirmed: None,
                                stage_b_error: Some(err.to_string()),
                            }),
                        }
                    }
                    Err(err) => Some(StageBReport {
                        mlip_neb_evals: mlip_cnt.get(),
                        mlip_neb_converged: nb.converged,
                        mlip_ts_coords_bohr: mlip_ts_coords,
                        dft_prfo_evals: dft_prfo_cnt.get(),
                        dft_hessian_evals: 0,
                        dft_irc_evals: 0,
                        dft_prfo_converged: false,
                        ts_dft_energy_eh: f64::NAN,
                        ts_dft_max_abs_grad: f64::NAN,
                        ts_dft_imag_freq_cm_inv: 0.0,
                        ts_dft_n_imag: 0,
                        rmsd_mlip_vs_dft_ts_bohr: f64::NAN,
                        confirmed: None,
                        stage_b_error: Some(err.to_string()),
                    }),
                }
            }
            Err(err) => Some(StageBReport {
                mlip_neb_evals: mlip_cnt.get(),
                mlip_neb_converged: false,
                mlip_ts_coords_bohr: Vec::new(),
                dft_prfo_evals: 0,
                dft_hessian_evals: 0,
                dft_irc_evals: 0,
                dft_prfo_converged: false,
                ts_dft_energy_eh: f64::NAN,
                ts_dft_max_abs_grad: f64::NAN,
                ts_dft_imag_freq_cm_inv: 0.0,
                ts_dft_n_imag: 0,
                rmsd_mlip_vs_dft_ts_bohr: f64::NAN,
                confirmed: None,
                stage_b_error: Some(err.to_string()),
            }),
        }
    } else {
        None
    };

    let mut reasons = stage_a_reasons;
    if let Some(ref sb) = stage_b {
        if cfg.thresholds.require_single_imaginary_dft && sb.ts_dft_n_imag != 1 {
            reasons.push(format!("n_imag_dft = {} != 1", sb.ts_dft_n_imag));
        }
        if !sb.dft_prfo_converged || !sb.ts_dft_energy_eh.is_finite() {
            reasons.push(format!(
                "dft_prfo_unconverged (E={}, max|g|={:.3e} Ha/Bohr)",
                sb.ts_dft_energy_eh, sb.ts_dft_max_abs_grad
            ));
        }
        if sb.confirmed.is_none() || sb.stage_b_error.is_some() {
            let detail = sb
                .stage_b_error
                .as_deref()
                .unwrap_or("IRC/basin confirmation did not succeed");
            reasons.push(format!("dft_ts_unconfirmed: {detail}"));
        }
        if let Some(ref serr) = sb.stage_b_error {
            warnings.push(format!("Stage B note: {serr}"));
        }
    }

    if !reasons.is_empty() {
        let comment = format!(
            "candidate={} snapshot={} code={CODE_MLIP_OOD} worst_atom={} err={:.4}eV/A",
            cand.id,
            stage_a.worst_snapshot_label,
            stage_a.worst_atom_index,
            stage_a.worst_atom_force_err_ev_ang
        );
        let xyz = format_xyz_bohr(&cand.atomic_numbers, worst_coords, &comment);
        let digest = format!("b3:{}", fs_blake3::hash_bytes(xyz.as_bytes()).to_hex());
        Ok(SandwichReceipt {
            candidate_id: cand.id.clone(),
            n_atoms: n,
            charge: cand.charge,
            claim_class,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            granted_permission: OperationPermission::None,
            spin_route,
            spin_2s,
            verdict: SandwichVerdict::RefusedMlipOod,
            status_tag: CODE_MLIP_OOD,
            refusal_code: Some(CODE_MLIP_OOD),
            refusal_reasons: reasons.clone(),
            thresholds: cfg.thresholds,
            active_learning_snapshot: Some(ActiveLearningSnapshot {
                candidate_id: cand.id.clone(),
                snapshot_label: stage_a.worst_snapshot_label,
                refusal_code: CODE_MLIP_OOD,
                reasons,
                offending_atom_index: stage_a.worst_atom_index,
                max_atom_force_err_ev_ang: stage_a.worst_atom_force_err_ev_ang,
                force_rmse_ev_ang: stage_a.worst_force_rmse_ev_ang,
                abs_delta_delta_e_kj_mol: stage_a.abs_delta_delta_e_kj_mol,
                xyz_bohr: xyz,
                snapshot_blake3: digest,
            }),
            stage_a: Some(stage_a),
            stage_b,
            warnings,
        })
    } else {
        Ok(SandwichReceipt {
            candidate_id: cand.id.clone(),
            n_atoms: n,
            charge: cand.charge,
            claim_class,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            granted_permission: max_perm,
            spin_route,
            spin_2s,
            verdict: SandwichVerdict::DftConsistentEstimated,
            status_tag: "DFT_CONSISTENT_ESTIMATED",
            refusal_code: None,
            refusal_reasons: Vec::new(),
            thresholds: cfg.thresholds,
            stage_a: Some(stage_a),
            stage_b,
            active_learning_snapshot: None,
            warnings,
        })
    }
}

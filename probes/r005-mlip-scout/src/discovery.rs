#![forbid(unsafe_code)]
//! `FW-55.05` — Unscripted *de novo* virtual chemistry discovery pipeline:
//!
//! ```text
//!   PrecursorSoupConfig (strictly precursor molecules + T, R_outer, R_inner, seed — ZERO targets!)
//!     -> pack_sphere -> live AIMNet2-rxn high-T nanoreactor (CSVR + piston + optional generic CN MTD)
//!     -> exact elemental inventory audit + hysteretic canonical MoleculeId perception
//!     -> full unfiltered event ledger -> participating-subgraph extraction (spectators stripped)
//!     -> live r004-abinitio DFT epistemic sandwich (strict default OodThresholds -> FCHEM-RUNG-MLIP-OOD)
//!     -> strict OOD exclusion filter (ONLY DftConsistentEstimated enters mlip_screened_mechanism!)
//!     -> pure-DFT endpoint/TS confirmation (n_imag=1 + +/-IRC) -> 2-region C1 NASA-9 + Eyring TST
//!     -> live fs-gas::IsochoricReactor at T = {500, 800, 1200} K + 298.15 K kinetic feasibility check
//! ```
//!
//! Epistemic & safety invariants:
//! - Strictly `#![forbid(unsafe_code)]`, zero FFI, zero target products or reaction templates in inputs.
//! - Every numeric output is strictly **`Estimated`** (`admitted: false`, `grants: []`,
//!   `writes_to_chemdb: false`, `origin: "Computed"` on compiled `NASA-9` cards).
//! - Any reaction refused with `FCHEM-RUNG-MLIP-OOD` or `FCHEM-RUNG-BUDGET` is **strictly excluded**
//!   from the compiled MLIP-screened `fs-gas` mechanism (`filter_surviving_mlip_screened`).
//! - Zero silent fallback or pre-built product injection: if a short single-run `RULE 1.1` soup
//!   yields zero DFT-confirmed TS pathways, the ledger reports exact counts and sets
//!   `status = "CAMPAIGN_REQUIRED"` (referencing `OPEN-OWN-02`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use fs_gas::chemistry::{IsochoricKineticsMethod, IsochoricKineticsSolve, IsochoricReactor};
use fs_qty::{Amount, Temperature, Time, Volume};
use fs_thermochem::equilibrium::composition::IdealGasEquilibriumV1;
use fs_thermochem::kinetics::{ElementaryReactionV1, IdealGasKineticsV1};
use fs_thermochem::{
    ChargeVector, ElementId, ElementalMatrix, ReactionId, SpeciesId,
    UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K,
};
use r004_abinitio::AngularConvention;
use r004_abinitio::basis::BasisName;
use r004_abinitio::dft::{DftConfig, GridPreset, XcFunctional};
use r004_abinitio::geom3d::{EmbedConfig, embed_smiles};
use r004_abinitio::grad::{
    AtomIsotope, OptConfig, QmEngineSpec, QuantumMethodSpec, analyze_harmonic_hessian,
    compute_cartesian_hessian_fd, optimize_geometry_qm, resolve_isotope_masses_da,
};
use r004_abinitio::neb::{
    CiNebConfig, IdppConfig, IrcConfig, PrfoConfig, ReferenceBasin, TsConfirmConfig,
    confirm_transition_state_with_eval, generate_idpp_band, perceive_basin_identity, qm_eval_fn,
    refine_ts_prfo_nd, run_ci_neb_nd,
};
use r004_abinitio::thermo_compile::{
    CompileSpeciesOpts, CompiledNasa9Species, QuasiRrhoMode, RrhoSpeciesInput,
    STANDARD_PRESSURE_1BAR_PA, TstFitOpts, compile_eyring_tst_rate, compile_species_nasa9,
    detect_rotational_symmetry_number, elemental_counts, eval_eyring_tst_si,
};

use crate::nanoreactor::{
    CoordCvSpec, DiscoveredReactionEvent, MetadynamicsConfig, MoleculeTemplate, NanoreactorConfig,
    NanoreactorResult, PistonConfig, SpeciesCatalogEntry, SpeciesIdKind, TerminationReason,
    ThermostatKind, pack_sphere, quench_bfgs_ang, run_nanoreactor,
};
use crate::potential::{BOHR_TO_ANG, ClaimClass, ConservativePotential, PROVENANCE_TAG, PotentialError};
use crate::sandwich::{
    CODE_MLIP_OOD, CandidateReaction, OperationPermission, SandwichConfig, SandwichReceipt,
    SandwichVerdict, SpinRoute, screen_candidate_reaction,
};

/// Single precursor species entry: display name, closed-shell SMILES, and molecule copy count.
/// Intentionally carries NO product target, reaction role, or template field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrecursorSpec {
    pub name: String,
    pub smiles: String,
    pub count: usize,
}

/// Generic elemental-pair well-tempered metadynamics specification (no target product graph).
#[derive(Clone, Debug)]
pub struct GenericCoordBias {
    pub pairs: Vec<(&'static str, u8, u8, f64, f64)>,
    pub hill_height_ev: f64,
    pub stride_steps: usize,
    pub delta_temp_k: Option<f64>,
}

/// Strictly precursor-only input configuration for an unscripted *de novo* nanoreactor run.
///
/// By construction this struct holds **only** initial precursor molecules and thermodynamic /
/// piston / generic sampling parameters — zero target products and zero reaction templates.
#[derive(Clone, Debug)]
pub struct PrecursorSoupConfig {
    pub soup_id: String,
    pub precursors: Vec<PrecursorSpec>,
    pub target_temp_k: f64,
    pub r_outer_ang: f64,
    pub r_inner_ang: f64,
    pub piston_period_fs: f64,
    pub k_wall_ev_per_ang2: f64,
    pub pack_min_gap_ang: f64,
    pub n_steps: usize,
    pub dt_fs: f64,
    pub seed: u64,
    pub perception_stride: usize,
    pub min_lifetime_fs: f64,
    pub quench_max_steps: usize,
    /// Optional generic elemental coordination-number metadynamics (no target product graph).
    pub metadynamics: Option<GenericCoordBias>,
    /// Cap on unique raw reactions forwarded to single-point DFT screening per soup.
    pub max_events_to_screen: usize,
    /// Cap on candidate closed-shell events sent to pure-DFT endpoint/TS/NASA-9 compilation.
    pub max_events_to_compile: usize,
    /// Hard atom cap for pure-DFT endpoint optimization + TS search (`<= 12`).
    pub max_compile_atoms: usize,
}

impl PrecursorSoupConfig {
    /// Validate that the configuration is well-formed and structurally precursor-only
    /// (`no_preprogrammed_products` contract).
    pub fn validate_precursor_only(&self) -> Result<(), PotentialError> {
        if self.soup_id.trim().is_empty() {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "soup_id must be non-empty",
                "Provide a descriptive soup identifier.",
            ));
        }
        if self.precursors.is_empty() || self.precursors.iter().all(|p| p.count == 0) {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "soup must contain at least one precursor molecule with count >= 1",
                "Add initial precursors to PrecursorSoupConfig::precursors.",
            ));
        }
        for p in &self.precursors {
            if p.name.trim().is_empty() || p.smiles.trim().is_empty() {
                return Err(PotentialError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    "precursor name and SMILES must be non-empty",
                    "Provide valid closed-shell precursor SMILES.",
                ));
            }
            // Reject any reaction-arrow SMIRKS/SMARTS syntax masquerading as a precursor!
            if p.smiles.contains('>') || p.smiles.contains(':') {
                return Err(PotentialError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!(
                        "precursor '{}' contains reaction/atom-map token ('>' or ':'): '{}'",
                        p.name, p.smiles
                    ),
                    "Input config must contain strictly initial precursor molecules — zero reaction templates or target products.",
                ));
            }
        }
        if !self.target_temp_k.is_finite() || self.target_temp_k <= 0.0 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("target_temp_k must be finite > 0, got {}", self.target_temp_k),
                "Provide a positive thermostat temperature in Kelvin.",
            ));
        }
        if !self.r_outer_ang.is_finite()
            || !self.r_inner_ang.is_finite()
            || self.r_inner_ang <= 0.5
            || self.r_inner_ang > self.r_outer_ang
        {
            return Err(PotentialError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!(
                    "invalid piston radii: r_inner={}, r_outer={}",
                    self.r_inner_ang, self.r_outer_ang
                ),
                "Require 0.5 < r_inner_ang <= r_outer_ang.",
            ));
        }
        if self.n_steps == 0 || !self.dt_fs.is_finite() || self.dt_fs <= 0.0 {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "n_steps must be >= 1 and dt_fs must be finite > 0",
                "Specify positive integration length and timestep.",
            ));
        }
        // Exhaustive field binding ensures any newly added struct field forces a review of
        // `schema_field_names()` and the `no_preprogrammed_products` contract.
        let Self {
            soup_id: _,
            precursors: _,
            target_temp_k: _,
            r_outer_ang: _,
            r_inner_ang: _,
            piston_period_fs: _,
            k_wall_ev_per_ang2: _,
            pack_min_gap_ang: _,
            n_steps: _,
            dt_fs: _,
            seed: _,
            perception_stride: _,
            min_lifetime_fs: _,
            quench_max_steps: _,
            metadynamics: _,
            max_events_to_screen: _,
            max_events_to_compile: _,
            max_compile_atoms: _,
        } = self;
        Ok(())
    }

    /// Canonical list of input schema field names confirming zero target-product keys.
    #[must_use]
    pub const fn schema_field_names() -> &'static [&'static str] {
        &[
            "soup_id",
            "precursors",
            "target_temp_k",
            "r_outer_ang",
            "r_inner_ang",
            "piston_period_fs",
            "k_wall_ev_per_ang2",
            "pack_min_gap_ang",
            "n_steps",
            "dt_fs",
            "seed",
            "perception_stride",
            "min_lifetime_fs",
            "quench_max_steps",
            "metadynamics",
            "max_events_to_screen",
            "max_events_to_compile",
            "max_compile_atoms",
        ]
    }
}

/// Pure-DFT compilation controls for emergent non-OOD (or separately flagged DFT-reoptimized) paths.
#[derive(Clone, Copy, Debug)]
pub struct DftCompileConfig {
    pub functional: XcFunctional,
    pub basis: BasisName,
    pub angular: AngularConvention,
    pub grid: GridPreset,
    pub neb_grid: GridPreset,
    pub n_threads: usize,
    pub neb_images: usize,
    pub neb_max_iter: usize,
    pub prfo_max_steps: usize,
    pub attempt_dft_reopt_on_stage_a_ood: bool,
}

impl Default for DftCompileConfig {
    fn default() -> Self {
        let n_threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 8));
        Self {
            functional: XcFunctional::Pbe,
            basis: BasisName::Sto3g,
            angular: AngularConvention::Cart,
            grid: GridPreset::Medium,
            neb_grid: GridPreset::Coarse,
            n_threads,
            neb_images: 7,
            neb_max_iter: 30,
            prfo_max_steps: 20,
            attempt_dft_reopt_on_stage_a_ood: true,
        }
    }
}

/// One row of the full **unfiltered** screened-reaction ledger.
#[derive(Clone, Debug)]
pub struct ScreenedEventRecord {
    pub reaction_key: String,
    pub first_event_index: usize,
    pub first_step: usize,
    pub occurrence_count: usize,
    pub before_ids: Vec<String>,
    pub after_ids: Vec<String>,
    pub before_formulas: Vec<String>,
    pub after_formulas: Vec<String>,
    pub participant_atom_count: usize,
    pub before_endpoint_relaxed: bool,
    pub after_endpoint_relaxed: bool,
    pub mlip_delta_e_ev: Option<f64>,
    pub event_digest: String,
    pub receipt: SandwichReceipt,
    pub included_in_mlip_screened_mechanism: bool,
}

/// Live `fs-gas::IsochoricReactor` trace summary at one temperature.
#[derive(Clone, Debug)]
pub struct ReactorTempPoint {
    pub t0_k: f64,
    pub t_end_s: f64,
    pub t_final_k: f64,
    pub k_fwd_si: f64,
    pub conversion_frac: f64,
    pub entropy_change_j_k: f64,
    pub element_residual: f64,
}

/// Compiled pure-DFT emergent pathway with `NASA-9` cards, optional confirmed TS, and `fs-gas` run.
#[derive(Clone, Debug)]
pub struct CompiledEmergentPathway {
    pub reaction_key: String,
    pub source_class: &'static str, // "MLIP_AND_DFT_CONSISTENT" or "PURE_DFT_REOPT_SEPARATE_FROM_OOD"
    pub molecularity_mode: &'static str, // "unimolecular_ideal_gas" or "bound_supermolecule_complex"
    pub method_label: String,
    pub basis_label: String,
    pub n_atoms: usize,
    pub reactant_formula: String,
    pub product_formula: String,
    pub reactant_basin_id: String,
    pub product_basin_id: String,
    pub reactant_card_blake3: String,
    pub product_card_blake3: String,
    pub max_nasa9_seam_err: f64,
    pub delta_h_298k_kj_mol: f64,
    pub exothermic_298k: bool,
    pub ts_confirmed: bool,
    pub ts_imag_freq_cm_inv: Option<f64>,
    pub ts_barrier_kj_mol: Option<f64>,
    pub k_298k_si: Option<f64>,
    pub ts_note: String,
    pub reactor_sweep: Vec<ReactorTempPoint>,
}

/// The scout's reporting threshold, not a claim that a reaction is impossible below it.
const RATE_THRESHOLD_SI: f64 = 1.0e-6;

fn reportable_rate(confirmed: bool, rate: Option<f64>) -> Option<(f64, bool)> {
    rate.filter(|k| confirmed && k.is_finite() && *k > 0.0)
        .map(|k| (k, k >= RATE_THRESHOLD_SI))
}

fn rate_fields(confirmed: bool, rate: Option<f64>) -> String {
    // Preserve the exact side of the decision threshold across JSON round trips.
    let (value, decision) = match reportable_rate(confirmed, rate) {
        Some((k, decision)) => (format!("{k:e}"), decision.to_string()),
        None => ("null".to_owned(), "null".to_owned()),
    };
    format!(
        r#""k_298k_si":{value},"proceeds_at_298k":{decision},"rate_threshold_si":{RATE_THRESHOLD_SI:e}"#
    )
}

impl CompiledEmergentPathway {
    /// None when the transition state or the estimated rate is unavailable.
    pub fn proceeds_at_298k(&self) -> Option<bool> {
        reportable_rate(self.ts_confirmed, self.k_298k_si).map(|(_, decision)| decision)
    }
}

/// Complete unfiltered receipt for one *de novo* precursor soup experiment.
#[derive(Clone, Debug)]
pub struct SoupDiscoveryReport {
    pub soup_id: String,
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub gas_phase_caveat: &'static str,
    pub precursors: Vec<PrecursorSpec>,
    pub total_atoms: usize,
    pub initial_inventory: BTreeMap<u8, usize>,
    pub target_temp_k: f64,
    pub mean_temp_k: f64,
    pub r_outer_ang: f64,
    pub r_inner_ang: f64,
    pub seed: u64,
    pub steps_executed: usize,
    pub termination: String,
    pub min_distance_seen_ang: f64,
    pub max_force_seen_ev_ang: f64,
    pub hills_deposited: usize,
    pub inventory_checked_frames: usize,
    pub trace_digest: String,
    pub initial_species_ids: Vec<String>,
    pub emergent_species_ids: Vec<String>,
    pub species_catalog: Vec<SpeciesCatalogEntry>,
    pub n_raw_events: usize,
    pub n_unique_molecules: usize,
    pub n_emergent_molecules: usize,
    pub n_unique_reactions: usize,
    pub n_screened_dft: usize,
    pub n_passed_dft_screen: usize,
    pub n_refused_mlip_ood: usize,
    pub n_deferred_budget: usize,
    pub n_compile_attempts: usize,
    pub max_events_to_compile: usize,
    pub ood_rejection_rate: f64,
    pub n_mlip_survivor_confirmed_ts: usize,
    pub n_pure_dft_reopt_confirmed_ts: usize,
    pub n_confirmed_ts: usize,
    pub n_compiled_nasa9_cards: usize,
    pub mlip_screened_mechanism_ids: Vec<String>,
    pub ood_excluded_ids: Vec<String>,
    pub screened_events: Vec<ScreenedEventRecord>,
    pub compiled_pathways: Vec<CompiledEmergentPathway>,
    pub discovery_status: &'static str,
    pub sample_event_xyz_bohr: Option<String>,
}

/// Build a 3-D precursor `MoleculeTemplate` directly from a closed-shell SMILES via `r004-abinitio`.
pub fn build_template_from_smiles(
    name: &str,
    smiles: &str,
    seed: u64,
) -> Result<MoleculeTemplate, PotentialError> {
    let g = embed_smiles(
        smiles,
        EmbedConfig {
            seed,
            strict_stereo: false,
            max_conformers: 1,
            num_trials: 4,
            rmsd_threshold_ang: 0.25,
            ..EmbedConfig::default()
        },
    )
    .map_err(|e| PotentialError::new(e.code, e.message, e.remediation))?;
    if g.charge != 0 {
        return Err(PotentialError::new(
            CODE_MLIP_OOD,
            format!("precursor '{name}' ('{smiles}') has non-zero charge {}", g.charge),
            "AIMNet2-rxn supports strictly neutral closed-shell precursors (H/C/N/O).",
        ));
    }
    let coords_ang: Vec<[f64; 3]> = g
        .coords_bohr
        .iter()
        .map(|r| [r[0] * BOHR_TO_ANG, r[1] * BOHR_TO_ANG, r[2] * BOHR_TO_ANG])
        .collect();
    Ok(MoleculeTemplate {
        name: name.to_owned(),
        atomic_numbers: g.atomic_numbers,
        coords_ang,
    })
}

/// Strictly filter screened candidates, returning **only** reactions with
/// `verdict == SandwichVerdict::DftConsistentEstimated` and guaranteed exclusion of every
/// `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) and `DeferredBudget` (`FCHEM-RUNG-BUDGET`) entry.
#[must_use]
pub fn filter_surviving_mlip_screened(receipts: &[SandwichReceipt]) -> (Vec<String>, Vec<String>) {
    let mut surviving = Vec::new();
    let mut excluded = Vec::new();
    for r in receipts {
        if r.verdict == SandwichVerdict::DftConsistentEstimated && r.refusal_code.is_none() {
            surviving.push(r.candidate_id.clone());
        } else {
            excluded.push(r.candidate_id.clone());
        }
    }
    (surviving, excluded)
}

/// Deterministic recursive BLAKE3 digest of a directory tree (e.g. `data/chemdb/`) to prove
/// zero bytes were added, removed, or modified during discovery runs (`NL-01` / `NL-05`).
pub fn hash_directory_blake3(root: &Path) -> Result<(usize, u64, String), PotentialError> {
    if !root.exists() {
        return Err(PotentialError::new(
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            format!("directory '{}' does not exist", root.display()),
            "Pass an existing directory path (e.g. via CARGO_MANIFEST_DIR).",
        ));
    }
    let mut files = Vec::new();
    collect_files_sorted(root, &mut files).map_err(|e| {
        PotentialError::new(
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            format!("failed traversing '{}': {e}", root.display()),
            "Verify directory readability and ensure no unsupported symlinks exist inside the measured corpus.",
        )
    })?;
    files.sort();
    let mut manifest = String::new();
    let mut total_bytes = 0u64;
    for path in &files {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let data = fs::read(path).map_err(|e| {
            PotentialError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("failed reading '{}': {e}", path.display()),
                "Verify file readability.",
            )
        })?;
        total_bytes = total_bytes.saturating_add(data.len() as u64);
        let h = fs_blake3::hash_bytes(&data).to_hex();
        let _ = writeln!(manifest, "{rel}\t{}\t{h}", data.len());
    }
    let digest = format!("b3:{}", fs_blake3::hash_bytes(manifest.as_bytes()).to_hex());
    Ok((files.len(), total_bytes, digest))
}

fn collect_files_sorted(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for ent in entries {
        let p = ent.path();
        let ft = ent.file_type()?;
        if ft.is_symlink() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unexpected symlink '{}' inside hashed corpus tree", p.display()),
            ));
        } else if ft.is_dir() {
            collect_files_sorted(&p, out)?;
        } else if ft.is_file() {
            out.push(p);
        }
    }
    Ok(())
}

const PARTICIPANT_QUENCH_MAX_STEPS: usize = 80;
const PARTICIPANT_QUENCH_FMAX_EV_ANG: f64 = 0.05;
const PARTICIPANT_QUENCH_MIN_DIST_ANG: f64 = 0.55;
const PARTICIPANT_QUENCH_MAX_SPREAD_GROWTH_BOHR: f64 = 4.0;

fn max_pair_distance_bohr(coords: &[[f64; 3]]) -> f64 {
    let mut max_d2 = 0.0_f64;
    for i in 0..coords.len() {
        for j in (i + 1)..coords.len() {
            let dx = coords[i][0] - coords[j][0];
            let dy = coords[i][1] - coords[j][1];
            let dz = coords[i][2] - coords[j][2];
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2.is_finite() && d2 > max_d2 {
                max_d2 = d2;
            }
        }
    }
    max_d2.sqrt()
}

/// Relax an isolated neutral closed-shell participating subgraph using the MLIP's own BFGS quench
/// so spectator-coupled high-T (`~3000-4200 K`) thermal distortion is removed prior to strict
/// default-threshold Stage-A DFT cross-checking (`OodThresholds::default()`).
///
/// Accepts the relaxed geometry **only** when:
/// 1. The subgraph has `>= 2` atoms and an even electron count (odd-electron radicals stay untouched
///    for honest closed-shell OOD refusal).
/// 2. All relaxed coordinates are finite and preserve the exact canonical basin topology
///    (`perceive_basin_identity().primary_id()` unchanged — never slides across a barrier).
/// 3. Disconnected encounter fragments do not drift apart by more than
///    `PARTICIPANT_QUENCH_MAX_SPREAD_GROWTH_BOHR`.
fn relax_participant_endpoint<P: ConservativePotential>(
    model: &P,
    zs: &[u8],
    coords_bohr: &[[f64; 3]],
) -> (Vec<[f64; 3]>, bool) {
    let z_sum: usize = zs.iter().map(|&z| usize::from(z)).sum();
    if zs.len() < 2 || !z_sum.is_multiple_of(2) || zs.len() != coords_bohr.len() {
        return (coords_bohr.to_vec(), false);
    }
    let Ok(orig_id) = perceive_basin_identity(zs, coords_bohr, 0, 0) else {
        return (coords_bohr.to_vec(), false);
    };
    let orig_span = max_pair_distance_bohr(coords_bohr);
    let r_ang: Vec<[f64; 3]> = coords_bohr
        .iter()
        .map(|r| [r[0] * BOHR_TO_ANG, r[1] * BOHR_TO_ANG, r[2] * BOHR_TO_ANG])
        .collect();
    let Some((_, q_ang)) = quench_bfgs_ang(
        model,
        zs,
        &r_ang,
        PARTICIPANT_QUENCH_MAX_STEPS,
        PARTICIPANT_QUENCH_FMAX_EV_ANG,
        PARTICIPANT_QUENCH_MIN_DIST_ANG,
    ) else {
        return (coords_bohr.to_vec(), false);
    };
    let ang_to_bohr = 1.0 / BOHR_TO_ANG;
    let q_bohr: Vec<[f64; 3]> = q_ang
        .iter()
        .map(|r| [r[0] * ang_to_bohr, r[1] * ang_to_bohr, r[2] * ang_to_bohr])
        .collect();
    if !q_bohr
        .iter()
        .all(|c| c[0].is_finite() && c[1].is_finite() && c[2].is_finite())
    {
        return (coords_bohr.to_vec(), false);
    }
    if max_pair_distance_bohr(&q_bohr) > orig_span + PARTICIPANT_QUENCH_MAX_SPREAD_GROWTH_BOHR {
        return (coords_bohr.to_vec(), false);
    }
    match perceive_basin_identity(zs, &q_bohr, 0, 0) {
        Ok(rel_id) if rel_id.primary_id() == orig_id.primary_id() => (q_bohr, true),
        _ => (coords_bohr.to_vec(), false),
    }
}

struct SubCandidate {
    zs: Vec<u8>,
    before: Vec<[f64; 3]>,
    after: Vec<[f64; 3]>,
    before_relaxed: bool,
    after_relaxed: bool,
    cand: CandidateReaction,
}

fn build_sub_candidate<P: ConservativePotential>(
    model: &P,
    cand_id: &str,
    box_z: &[u8],
    ev: &DiscoveredReactionEvent,
) -> SubCandidate {
    let idxs: Vec<usize> = if ev.participant_atoms.is_empty() {
        (0..box_z.len()).collect()
    } else {
        ev.participant_atoms.clone()
    };
    let zs: Vec<u8> = idxs.iter().map(|&i| box_z[i]).collect();
    let before_unrel: Vec<[f64; 3]> = idxs.iter().map(|&i| ev.before_coords_bohr[i]).collect();
    let after_unrel: Vec<[f64; 3]> = idxs.iter().map(|&i| ev.after_coords_bohr[i]).collect();
    let (before, before_relaxed) = relax_participant_endpoint(model, &zs, &before_unrel);
    let (after_raw, after_relaxed) = relax_participant_endpoint(model, &zs, &after_unrel);
    let (after, mid) = if zs.len() >= 2
        && let Ok(band) = generate_idpp_band(
            &before,
            &after_raw,
            &IdppConfig {
                n_images: 3,
                kabsch_align: true,
                ..IdppConfig::default()
            },
        )
        && band.images_bohr.len() == 3
    {
        (band.images_bohr[2].clone(), band.images_bohr[1].clone())
    } else {
        let m: Vec<[f64; 3]> = before
            .iter()
            .zip(after_raw.iter())
            .map(|(a, b)| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), 0.5 * (a[2] + b[2])])
            .collect();
        (after_raw, m)
    };
    let cand = CandidateReaction {
        id: cand_id.to_owned(),
        atomic_numbers: zs.clone(),
        charge: 0,
        reactant_bohr: before.clone(),
        midpoint_bohr: mid,
        product_bohr: after.clone(),
        optimize_endpoints_for_stage_b: false,
        idpp_kabsch_align: true,
        midpoint_force_fault_ev_ang: None,
    };
    SubCandidate {
        zs,
        before,
        after,
        before_relaxed,
        after_relaxed,
        cand,
    }
}

fn canonical_reaction_key(ev: &DiscoveredReactionEvent) -> String {
    let mut b = ev.before_ids.clone();
    let mut a = ev.after_ids.clone();
    b.sort();
    a.sort();
    format!("{} -> {}", b.join(" + "), a.join(" + "))
}

fn term_string(t: &TerminationReason) -> String {
    match t {
        TerminationReason::Completed => "Completed".to_owned(),
        TerminationReason::SafetyBrakeMlipCollapse {
            step,
            min_distance_ang,
            atom_pair,
        } => format!(
            "SafetyBrakeMlipCollapse(step={step}, min_d={min_distance_ang:.3}A, pair={atom_pair:?})"
        ),
        TerminationReason::ForceOodSensorTriggered {
            step,
            max_force_ev_ang,
        } => format!("ForceOodSensorTriggered(step={step}, max_f={max_force_ev_ang:.2}eV/A)"),
        TerminationReason::NonFiniteState { step, detail } => {
            format!("NonFiniteState(step={step}, {detail})")
        }
    }
}

fn atomic_energies_dft(
    zs: &[u8],
    cfg: &DftCompileConfig,
) -> Result<BTreeMap<u8, f64>, String> {
    let mut uniq = BTreeSet::new();
    for &z in zs {
        uniq.insert(z);
    }
    let mut out = BTreeMap::new();
    for z in uniq {
        let spin_2s = match z {
            1 | 9 | 17 => 1,
            6 | 8 | 16 => 2,
            7 | 15 => 3,
            _ => return Err(format!("unsupported atom Z={z}")),
        };
        let mut dc = DftConfig::uks(cfg.functional, 0, spin_2s).with_grid_preset(cfg.grid);
        dc.n_threads = cfg.n_threads;
        dc.max_iter = 180;
        let mut spec = QmEngineSpec::new(cfg.basis, QuantumMethodSpec::Dft(dc));
        spec.angular_override = Some(cfg.angular);
        let (e, _) = qm_eval_fn(&[z], &[[0.0, 0.0, 0.0]], &spec).map_err(|e| format!("{e}"))?;
        out.insert(z, e);
    }
    Ok(out)
}

fn build_eq_pair(
    c_r: &CompiledNasa9Species,
    c_p: &CompiledNasa9Species,
    zs: &[u8],
) -> Result<IdealGasEquilibriumV1, String> {
    let cnts = elemental_counts(zs);
    let elems: Vec<&'static str> = cnts.keys().copied().collect();
    let elem_ids: Vec<ElementId> = elems
        .iter()
        .map(|s| ElementId::new(*s).expect("elem"))
        .collect();
    let sp_ids = vec![c_r.model.species().clone(), c_p.model.species().clone()];
    let rows: Vec<Vec<i128>> = elems
        .iter()
        .map(|s| {
            let n = i128::from(*cnts.get(s).unwrap_or(&0));
            vec![n, n]
        })
        .collect();
    let em = ElementalMatrix::new(elem_ids, sp_ids.clone(), rows).map_err(|e| format!("{e}"))?;
    let cv = ChargeVector::new(sp_ids, vec![0, 0]).map_err(|e| format!("{e}"))?;
    IdealGasEquilibriumV1::new(em, cv, vec![c_r.model.clone(), c_p.model.clone()])
        .map_err(|e| format!("{e}"))
}

struct PathwayLabels<'a> {
    rxn_key: &'a str,
    source_class: &'static str,
    molecularity_mode: &'static str,
    reactant_formula: &'a str,
    product_formula: &'a str,
}

fn compile_and_run_dft_pathway(
    labels: PathwayLabels<'_>,
    zs: &[u8],
    before_bohr: &[[f64; 3]],
    after_bohr: &[[f64; 3]],
    ccfg: &DftCompileConfig,
) -> Option<CompiledEmergentPathway> {
    let PathwayLabels {
        rxn_key,
        source_class,
        molecularity_mode,
        reactant_formula,
        product_formula,
    } = labels;
    let formulas = (reactant_formula, product_formula);
    let z_sum: usize = zs.iter().map(|&z| usize::from(z)).sum();
    if zs.len() < 2 || !z_sum.is_multiple_of(2) {
        return None;
    }
    let mut dc_full = DftConfig::rks(ccfg.functional, 0).with_grid_preset(ccfg.grid);
    dc_full.n_threads = ccfg.n_threads;
    dc_full.max_iter = 150;
    let mut spec_full = QmEngineSpec::new(ccfg.basis, QuantumMethodSpec::Dft(dc_full));
    spec_full.angular_override = Some(ccfg.angular);

    let mut dc_neb = DftConfig::rks(ccfg.functional, 0).with_grid_preset(ccfg.neb_grid);
    dc_neb.n_threads = ccfg.n_threads;
    dc_neb.max_iter = 120;
    let mut spec_neb = QmEngineSpec::new(ccfg.basis, QuantumMethodSpec::Dft(dc_neb));
    spec_neb.angular_override = Some(ccfg.angular);

    let opt_cfg = OptConfig {
        max_steps: 45,
        max_grad_tol: 8.0e-5,
        rms_grad_tol: 4.0e-5,
        delta_e_tol: 1.0e-8,
        fail_on_unconverged: false,
        ..OptConfig::default()
    };
    let ra: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(before_bohr.iter().copied()).collect();
    let pa: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(after_bohr.iter().copied()).collect();
    let or = optimize_geometry_qm(&ra, &spec_full, &opt_cfg).ok()?;
    let op = optimize_geometry_qm(&pa, &spec_full, &opt_cfg).ok()?;
    if !or.converged || !op.converged {
        return None;
    }
    let id_r = perceive_basin_identity(zs, &or.final_coords_bohr, 0, 0).ok()?;
    let id_p = perceive_basin_identity(zs, &op.final_coords_bohr, 0, 0).ok()?;
    if id_r.primary_id() == id_p.primary_id() && (or.final_energy_eh - op.final_energy_eh).abs() < 1.0e-4 {
        return None;
    }
    let isos: Vec<AtomIsotope> = zs.iter().map(|&z| AtomIsotope::most_abundant(z)).collect();
    let resolved = resolve_isotope_masses_da(&isos).ok()?;
    let masses_da: Vec<f64> = resolved.iter().map(|m| m.mass_da).collect();
    let hr_mat = compute_cartesian_hessian_fd(&or.final_coords_bohr, 5.0e-3, |c| {
        Ok(qm_eval_fn(zs, c, &spec_full)?.1)
    })
    .ok()?;
    let hp_mat = compute_cartesian_hessian_fd(&op.final_coords_bohr, 5.0e-3, |c| {
        Ok(qm_eval_fn(zs, c, &spec_full)?.1)
    })
    .ok()?;
    let harm_r = analyze_harmonic_hessian(&or.final_coords_bohr, &resolved, &hr_mat, -50.0).ok()?;
    let harm_p = analyze_harmonic_hessian(&op.final_coords_bohr, &resolved, &hp_mat, -50.0).ok()?;
    if harm_r.n_imaginary != 0 || harm_p.n_imaginary != 0 {
        return None;
    }
    let sig_r = detect_rotational_symmetry_number(zs, &masses_da, &or.final_coords_bohr, 0.02).ok()?;
    let sig_p = detect_rotational_symmetry_number(zs, &masses_da, &op.final_coords_bohr, 0.02).ok()?;
    let ea = atomic_energies_dft(zs, ccfg).ok()?;
    let method_lbl = spec_full.method.label();
    let grid_lbl = match ccfg.grid {
        GridPreset::TinyControl => "TinyControl",
        GridPreset::Coarse => "Coarse",
        GridPreset::Medium => "Medium",
        GridPreset::Fine => "Fine",
        GridPreset::Custom { .. } => "Custom",
    };
    let copts = CompileSpeciesOpts::standard_1bar(&method_lbl, ccfg.basis.id(), grid_lbl);
    let rr_r = RrhoSpeciesInput {
        label: "R_DISC".to_owned(),
        atomic_numbers: zs.to_vec(),
        masses_da: masses_da.clone(),
        coords_bohr: or.final_coords_bohr.clone(),
        charge: 0,
        spin_2s: 0,
        e_elec_eh: or.final_energy_eh,
        frequencies_cm_inv: harm_r.frequencies_cm_inv,
        sigma_rot: sig_r,
        electronic_levels: None,
    };
    let rr_p = RrhoSpeciesInput {
        label: "P_DISC".to_owned(),
        atomic_numbers: zs.to_vec(),
        masses_da: masses_da.clone(),
        coords_bohr: op.final_coords_bohr.clone(),
        charge: 0,
        spin_2s: 0,
        e_elec_eh: op.final_energy_eh,
        frequencies_cm_inv: harm_p.frequencies_cm_inv,
        sigma_rot: sig_p,
        electronic_levels: None,
    };
    let c_r = compile_species_nasa9("R_DISC", &rr_r, &ea, copts).ok()?;
    let c_p = compile_species_nasa9("P_DISC", &rr_p, &ea, copts).ok()?;
    let max_seam = c_r
        .seam_err_cp_over_r
        .max(c_r.seam_err_h_over_rt)
        .max(c_r.seam_err_s_over_r)
        .max(c_p.seam_err_cp_over_r)
        .max(c_p.seam_err_h_over_rt)
        .max(c_p.seam_err_s_over_r);
    let dh_298 = c_p.datum.dhf_298k_kj_mol - c_r.datum.dhf_298k_kj_mol;

    // Attempt blind IDPP + CI-NEB + P-RFO + strict +/-IRC confirmation on pure DFT PES.
    let mut ts_confirmed = false;
    let mut ts_imag = None;
    let mut ts_barrier = None;
    let mut k_298 = None;
    let mut reactor_sweep = Vec::new();
    let mut ts_note = "TS confirmation not reached within single-run step cap".to_owned();

    if let Ok(idpp) = generate_idpp_band(
        &or.final_coords_bohr,
        &op.final_coords_bohr,
        &IdppConfig {
            n_images: ccfg.neb_images,
            kabsch_align: true,
            transverse_kick_bohr: 0.7,
            ..IdppConfig::default()
        },
    ) {
        let band: Vec<Vec<f64>> = idpp
            .images_bohr
            .iter()
            .map(|im| im.iter().flat_map(|c| *c).collect())
            .collect();
        if let Ok(neb) = run_ci_neb_nd(
            &band,
            &CiNebConfig {
                spring_k: 0.08,
                climb_trigger: 0.02,
                climb_force_after_iter: Some(6),
                enable_climbing: true,
                force_tol: 5.0e-3,
                max_iter: ccfg.neb_max_iter,
                max_step: 0.14,
                fire_dt: 0.6,
                fire_dt_max: 2.0,
                remove_3d_translation: true,
            },
            |x| {
                let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
                let (e, g) = qm_eval_fn(zs, &cs, &spec_neb)?;
                Ok((e, g.iter().flat_map(|v| *v).collect()))
            },
        ) && let Ok(prfo) = refine_ts_prfo_nd(
            &neb.images[neb.climbing_index],
            Some(&neb.climbing_tangent),
            &PrfoConfig {
                grad_tol: 1.0e-4,
                rms_tol: 5.0e-5,
                max_steps: ccfg.prfo_max_steps,
                trust_radius: 0.14,
                hess_refresh_every: 6,
                ..PrfoConfig::default()
            },
            |x| {
                let cs: Vec<[f64; 3]> = x.as_chunks::<3>().0.to_vec();
                let (e, g) = qm_eval_fn(zs, &cs, &spec_full)?;
                Ok((e, g.iter().flat_map(|v| *v).collect()))
            },
        ) && prfo.converged
        {
            let ts_cs: Vec<[f64; 3]> = prfo.coords.as_chunks::<3>().0.to_vec();
            let ref_r = ReferenceBasin {
                label: "R_DISC".to_owned(),
                coords_bohr: or.final_coords_bohr.clone(),
                energy_eh: or.final_energy_eh,
                identity: id_r.clone(),
            };
            let ref_p = ReferenceBasin {
                label: "P_DISC".to_owned(),
                coords_bohr: op.final_coords_bohr.clone(),
                energy_eh: op.final_energy_eh,
                identity: id_p.clone(),
            };
            match confirm_transition_state_with_eval(
                &isos,
                &ts_cs,
                &ref_r,
                &ref_p,
                (0, 0),
                &TsConfirmConfig {
                    endpoint_energy_tol_eh: 1.0e-4,
                    irc: IrcConfig {
                        step_size_mw: 0.25,
                        max_steps_per_side: 25,
                        ..IrcConfig::default()
                    },
                    ..TsConfirmConfig::default()
                },
                |c| qm_eval_fn(zs, c, &spec_full),
            ) {
                Ok(conf) => {
                    let sig_ts = detect_rotational_symmetry_number(zs, &masses_da, &ts_cs, 0.02)
                        .unwrap_or(1);
                    let rr_ts = RrhoSpeciesInput {
                        label: "TS_DISC".to_owned(),
                        atomic_numbers: zs.to_vec(),
                        masses_da,
                        coords_bohr: ts_cs,
                        charge: 0,
                        spin_2s: 0,
                        e_elec_eh: conf.ts_energy_eh,
                        frequencies_cm_inv: conf.harmonic.frequencies_cm_inv.clone(),
                        sigma_rot: sig_ts,
                        electronic_levels: None,
                    };
                    if let Ok(tst) = compile_eyring_tst_rate(
                        "DISC_RXN",
                        &[&rr_r],
                        &rr_ts,
                        conf.imag_freq_cm_inv,
                        TstFitOpts {
                            t_fit_min_k: 300.0,
                            t_fit_max_k: 2500.0,
                            ..TstFitOpts::default()
                        },
                    ) {
                        ts_confirmed = true;
                        ts_imag = Some(conf.imag_freq_cm_inv);
                        ts_barrier = Some(tst.delta_e_barrier_kj_mol);
                        if let Ok((lk298, _, _)) = eval_eyring_tst_si(
                            &[&rr_r],
                            &rr_ts,
                            conf.imag_freq_cm_inv,
                            298.15,
                            STANDARD_PRESSURE_1BAR_PA,
                            QuasiRrhoMode::default(),
                            true,
                        ) {
                            k_298 =
                                reportable_rate(ts_confirmed, Some(lk298.exp())).map(|(k, _)| k);
                        }
                        ts_note = if molecularity_mode == "unimolecular_ideal_gas" {
                            "Confirmed exact n_imag=1 saddle with +/-IRC basin match (unimolecular ideal-gas TST)".to_owned()
                        } else {
                            "Confirmed exact n_imag=1 saddle with +/-IRC basin match (bound pre/post-reactive supermolecule complex [A...B] <=> [C...D]; omits separated-species (RT/p0)^{n-1} molecularity entropy)".to_owned()
                        };
                        if let Ok(eq) = build_eq_pair(&c_r, &c_p, zs)
                            && let Ok(rxn) = ElementaryReactionV1::new(
                                ReactionId::new("DISC_RXN").expect("id"),
                                vec![(SpeciesId::new("R_DISC").expect("sp"), 1)],
                                vec![(SpeciesId::new("P_DISC").expect("sp"), 1)],
                                tst.rate,
                            )
                            && let Ok(mech) =
                                IdealGasKineticsV1::new(eq, "fw55-denovo-disc", 1, vec![rxn], 1.0e-11)
                        {
                            for &t0 in &[500.0_f64, 800.0, 1200.0] {
                                let k_t = eval_eyring_tst_si(
                                    &[&rr_r],
                                    &rr_ts,
                                    conf.imag_freq_cm_inv,
                                    t0,
                                    STANDARD_PRESSURE_1BAR_PA,
                                    QuasiRrhoMode::default(),
                                    true,
                                )
                                .map_or(1.0, |(lk, _, _)| lk.exp());
                                let t_end = (1.0 / k_t.max(1.0e-12)).clamp(1.0e-6, 1.0e4);
                                let vol = Volume::new(
                                    1.0 * UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t0
                                        / STANDARD_PRESSURE_1BAR_PA,
                                );
                                let mut amts = vec![Amount::new(0.0); 2];
                                for (idx, m) in mech.thermodynamics().models().iter().enumerate() {
                                    if m.species().as_str() == "R_DISC" {
                                        amts[idx] = Amount::new(1.0);
                                    }
                                }
                                let ctrl = IsochoricKineticsSolve {
                                    method: IsochoricKineticsMethod::Sdirk2,
                                    minimum_temperature_k: 200.0,
                                    maximum_temperature_k: 3000.0,
                                    energy_tolerance_j: 2.5e-5,
                                    relative_tolerance: 1.0e-8,
                                    absolute_amount_tolerance_mol: 1.0e-13,
                                    entropy_tolerance_j_k: 1.0e-6,
                                    relative_conservation_tolerance: 1.0e-11,
                                    initial_step_s: (t_end * 1.0e-10).clamp(1.0e-18, 1.0e-4),
                                    maximum_step_s: (t_end * 0.25).max(1.0e-8),
                                    minimum_step_s: 1.0e-24,
                                    maximum_steps: 40_000,
                                    maximum_newton_iterations: 48,
                                    maximum_backtracks: 48,
                                    maximum_temperature_iterations: 96,
                                };
                                if let Ok(mut rx) = IsochoricReactor::new(mech.clone(), ctrl, || false)
                                    && let Ok(view) = rx.advance_adiabatic(
                                        &amts,
                                        vol,
                                        Temperature::new(t0),
                                        Time::new(t_end),
                                        || false,
                                    )
                                {
                                    let mut n_p = 0.0;
                                    for (m, a) in mech.thermodynamics().models().iter().zip(view.amounts().iter()) {
                                        if m.species().as_str() == "P_DISC" {
                                            n_p = a.value();
                                        }
                                    }
                                    reactor_sweep.push(ReactorTempPoint {
                                        t0_k: t0,
                                        t_end_s: t_end,
                                        t_final_k: view.temperature().value(),
                                        k_fwd_si: k_t,
                                        conversion_frac: n_p,
                                        entropy_change_j_k: view.balance().entropy_change_j_k,
                                        element_residual: view.balance().maximum_relative_element_residual,
                                    });
                                }
                            }
                        }
                    }
                }
                Err(err) => {
                    ts_note = format!("IRC/Hessian refused ({}): {}", err.code, err.message);
                }
            }
        }
    }

    Some(CompiledEmergentPathway {
        reaction_key: rxn_key.to_owned(),
        source_class,
        molecularity_mode,
        method_label: method_lbl,
        basis_label: ccfg.basis.id().to_owned(),
        n_atoms: zs.len(),
        reactant_formula: formulas.0.to_owned(),
        product_formula: formulas.1.to_owned(),
        reactant_basin_id: id_r.primary_id().to_owned(),
        product_basin_id: id_p.primary_id().to_owned(),
        reactant_card_blake3: c_r.card_blake3,
        product_card_blake3: c_p.card_blake3,
        max_nasa9_seam_err: max_seam,
        delta_h_298k_kj_mol: dh_298,
        exothermic_298k: dh_298 < 0.0,
        ts_confirmed,
        ts_imag_freq_cm_inv: ts_imag,
        ts_barrier_kj_mol: ts_barrier,
        k_298k_si: k_298,
        ts_note,
        reactor_sweep,
    })
}

/// Execute one complete unscripted *de novo* precursor soup discovery run + unfiltered DFT
/// epistemic sandwich screening + strict OOD exclusion + optional pure-DFT pathway compilation.
pub fn run_soup_discovery<P: ConservativePotential>(
    model: &P,
    cfg: &PrecursorSoupConfig,
    sandwich_cfg: &SandwichConfig,
    compile_cfg: &DftCompileConfig,
) -> Result<(SoupDiscoveryReport, NanoreactorResult), PotentialError> {
    cfg.validate_precursor_only()?;

    let mut template_counts: Vec<(MoleculeTemplate, usize)> = Vec::new();
    for (idx, p) in cfg.precursors.iter().enumerate() {
        if p.count == 0 {
            continue;
        }
        let tmpl = build_template_from_smiles(&p.name, &p.smiles, cfg.seed.wrapping_add(idx as u64 * 17 + 1))?;
        template_counts.push((tmpl, p.count));
    }
    let packed = pack_sphere(
        &template_counts,
        cfg.r_outer_ang,
        cfg.pack_min_gap_ang,
        cfg.seed,
    )?;

    let mtd_cfg = cfg.metadynamics.as_ref().map(|b| {
        let cvs: Vec<CoordCvSpec> = b
            .pairs
            .iter()
            .map(|&(lbl, za, zb, r0, sig)| {
                CoordCvSpec::between_elements(lbl, &packed.atomic_numbers, za, zb, r0, sig)
            })
            .filter(|cv| !cv.pairs.is_empty())
            .collect();
        MetadynamicsConfig {
            cvs,
            hill_height_ev: b.hill_height_ev,
            stride_steps: b.stride_steps,
            delta_temp_k: b.delta_temp_k,
        }
    }).filter(|m| !m.cvs.is_empty());

    let nr_cfg = NanoreactorConfig {
        dt_fs: cfg.dt_fs,
        n_steps: cfg.n_steps,
        seed: cfg.seed ^ 0x9e37_79b9_7f4a_7c15,
        thermostat: ThermostatKind::Csvr {
            target_temp_k: cfg.target_temp_k,
            tau_fs: 20.0,
        },
        piston: PistonConfig {
            r_outer_ang: cfg.r_outer_ang,
            r_inner_ang: cfg.r_inner_ang,
            period_fs: cfg.piston_period_fs,
            k_wall_ev_per_ang2: cfg.k_wall_ev_per_ang2,
        },
        metadynamics: mtd_cfg,
        perception_stride: cfg.perception_stride,
        min_lifetime_fs: cfg.min_lifetime_fs,
        quench_max_steps: cfg.quench_max_steps,
        ..NanoreactorConfig::default_high_t(
            cfg.n_steps,
            cfg.seed,
            cfg.target_temp_k,
            cfg.r_outer_ang,
            cfg.r_inner_ang,
        )
    };
    let nr = run_nanoreactor(model, &packed.atomic_numbers, &packed.coords_ang, &nr_cfg)?;

    let mut initial_ids: BTreeSet<String> = BTreeSet::new();
    let mut emergent_ids: BTreeSet<String> = BTreeSet::new();
    let mut catalog_vec: Vec<SpeciesCatalogEntry> = nr.species_catalog.values().cloned().collect();
    catalog_vec.sort_by(|a, b| {
        a.first_seen_step
            .cmp(&b.first_seen_step)
            .then_with(|| a.canonical_id.cmp(&b.canonical_id))
    });
    for entry in &catalog_vec {
        if entry.first_seen_step == 0 {
            initial_ids.insert(entry.canonical_id.clone());
        } else {
            emergent_ids.insert(entry.canonical_id.clone());
        }
    }

    // Deduplicate raw events by canonical reaction key (preserving exact total occurrence counts).
    let mut unique_map: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // key -> (first_idx, count)
    for (idx, ev) in nr.events.iter().enumerate() {
        let key = canonical_reaction_key(ev);
        unique_map
            .entry(key)
            .and_modify(|e| e.1 += 1)
            .or_insert((idx, 1));
    }
    let n_unique_reactions = unique_map.len();

    // Sort candidate reactions by smallest participating atom count first so fast DFT-tractable
    // elementary rearrangements are screened alongside larger multi-body clusters (deterministic).
    let mut ordered_keys: Vec<(usize, usize, String, usize)> = unique_map
        .into_iter()
        .map(|(key, (first_idx, count))| {
            let na = nr.events[first_idx].participant_atoms.len();
            let eff_na = if na == 0 { packed.atomic_numbers.len() } else { na };
            (eff_na, first_idx, key, count)
        })
        .collect();
    ordered_keys.sort();

    let mut screened_events = Vec::new();
    let mut all_receipts = Vec::new();
    let mut compiled_pathways = Vec::new();
    let mut compile_attempts = 0usize;

    let stage_a_cfg = SandwichConfig {
        run_stage_b: false,
        ..*sandwich_cfg
    };

    for (_, first_idx, key, count) in ordered_keys.into_iter().take(cfg.max_events_to_screen) {
        let ev = &nr.events[first_idx];
        let cand_id = format!("{}__ev{:03}", cfg.soup_id, ev.event_index);
        let SubCandidate {
            zs: zs_sub,
            before: before_sub,
            after: after_sub,
            before_relaxed,
            after_relaxed,
            cand,
        } = build_sub_candidate(model, &cand_id, &packed.atomic_numbers, ev);
        let receipt = match screen_candidate_reaction(model, &cand, &stage_a_cfg) {
            Ok(rec) => rec,
            Err(err) => {
                let z_sum: usize = zs_sub.iter().map(|&z| usize::from(z)).sum();
                let (spin_route, spin_2s) = if z_sum.is_multiple_of(2) {
                    (SpinRoute::RksSinglet, 0)
                } else {
                    (SpinRoute::UksDoublet, 1)
                };
                SandwichReceipt {
                    candidate_id: cand_id.clone(),
                    n_atoms: zs_sub.len(),
                    charge: 0,
                    claim_class: ClaimClass::Estimated,
                    provenance: PROVENANCE_TAG,
                    admitted: false,
                    writes_to_chemdb: false,
                    granted_permission: OperationPermission::None,
                    spin_route,
                    spin_2s,
                    verdict: SandwichVerdict::DeferredBudget,
                    status_tag: "DFT_SCREEN_ERROR_DEFERRED",
                    refusal_code: Some(err.code),
                    refusal_reasons: vec![format!("{}: {}", err.code, err.reason)],
                    thresholds: stage_a_cfg.thresholds,
                    warnings: vec![err.remedy],
                    stage_a: None,
                    stage_b: None,
                    active_learning_snapshot: None,
                }
            }
        };
        let passed = receipt.verdict == SandwichVerdict::DftConsistentEstimated
            && receipt.refusal_code.is_none();
        all_receipts.push(receipt.clone());

        let should_compile = compile_attempts < cfg.max_events_to_compile
            && zs_sub.len() <= cfg.max_compile_atoms
            && (passed
                || (compile_cfg.attempt_dft_reopt_on_stage_a_ood
                    && receipt.verdict == SandwichVerdict::RefusedMlipOod));
        if should_compile {
            let z_sum: usize = zs_sub.iter().map(|&z| usize::from(z)).sum();
            if zs_sub.len() >= 2 && z_sum.is_multiple_of(2) {
                compile_attempts += 1;
                let src_cls = if passed {
                    "MLIP_AND_DFT_CONSISTENT"
                } else {
                    "PURE_DFT_REOPT_SEPARATE_FROM_OOD"
                };
                let mol_mode = if ev.before_ids.len() == 1 && ev.after_ids.len() == 1 {
                    "unimolecular_ideal_gas"
                } else {
                    "bound_supermolecule_complex"
                };
                let bf = ev.before_formulas.join(" + ");
                let af = ev.after_formulas.join(" + ");
                if let Some(pw) = compile_and_run_dft_pathway(
                    PathwayLabels {
                        rxn_key: &key,
                        source_class: src_cls,
                        molecularity_mode: mol_mode,
                        reactant_formula: &bf,
                        product_formula: &af,
                    },
                    &zs_sub,
                    &before_sub,
                    &after_sub,
                    compile_cfg,
                ) {
                    compiled_pathways.push(pw);
                }
            }
        }

        screened_events.push(ScreenedEventRecord {
            reaction_key: key,
            first_event_index: ev.event_index,
            first_step: ev.step,
            occurrence_count: count,
            before_ids: ev.before_ids.clone(),
            after_ids: ev.after_ids.clone(),
            before_formulas: ev.before_formulas.clone(),
            after_formulas: ev.after_formulas.clone(),
            participant_atom_count: zs_sub.len(),
            before_endpoint_relaxed: before_relaxed,
            after_endpoint_relaxed: after_relaxed,
            mlip_delta_e_ev: ev.delta_e_mlip_ev,
            event_digest: ev.event_digest.clone(),
            receipt,
            included_in_mlip_screened_mechanism: passed,
        });
    }

    let (surviving_ids, excluded_ids) = filter_surviving_mlip_screened(&all_receipts);
    let n_passed = screened_events
        .iter()
        .filter(|e| {
            e.receipt.verdict == SandwichVerdict::DftConsistentEstimated
                && e.receipt.refusal_code.is_none()
        })
        .count();
    let n_ood = screened_events
        .iter()
        .filter(|e| e.receipt.verdict == SandwichVerdict::RefusedMlipOod)
        .count();
    let n_def = screened_events
        .iter()
        .filter(|e| e.receipt.verdict == SandwichVerdict::DeferredBudget)
        .count();
    let ood_denom = n_passed + n_ood;
    let ood_rate = if ood_denom == 0 {
        0.0
    } else {
        (n_ood as f64) / (ood_denom as f64)
    };
    let n_mlip_survivor_confirmed_ts = compiled_pathways
        .iter()
        .filter(|p| p.ts_confirmed && p.source_class == "MLIP_AND_DFT_CONSISTENT")
        .count();
    let n_pure_dft_reopt_confirmed_ts = compiled_pathways
        .iter()
        .filter(|p| p.ts_confirmed && p.source_class == "PURE_DFT_REOPT_SEPARATE_FROM_OOD")
        .count();
    let n_confirmed_ts = n_mlip_survivor_confirmed_ts + n_pure_dft_reopt_confirmed_ts;
    let n_compiled_cards = compiled_pathways.len() * 2;
    let status = if n_mlip_survivor_confirmed_ts > 0 {
        "CONFIRMED_SURVIVORS_EXECUTED"
    } else if n_pure_dft_reopt_confirmed_ts > 0 {
        "DFT_REOPT_TS_CONFIRMED_STAGE_A_OOD_EXCLUDED"
    } else if !compiled_pathways.is_empty() {
        "DFT_REOPT_THERMO_COMPILED_CAMPAIGN_REQUIRED_FOR_TS"
    } else if n_passed > 0 {
        "MLIP_SURVIVORS_SCREENED_CAMPAIGN_REQUIRED_FOR_TS"
    } else {
        "CAMPAIGN_REQUIRED"
    };

    let sample_xyz = nr.events.first().map(|e| e.snapshot_xyz_bohr.clone());
    let report = SoupDiscoveryReport {
        soup_id: cfg.soup_id.clone(),
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        gas_phase_caveat: "High-T gas-phase non-solvated spherical-piston nanoreactor compression scout (Wang et al. 2014 regime); all emergent events are HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT and strictly Estimated.",
        precursors: cfg.precursors.clone(),
        total_atoms: packed.atomic_numbers.len(),
        initial_inventory: nr.initial_inventory.clone(),
        target_temp_k: cfg.target_temp_k,
        mean_temp_k: nr.mean_temp_k,
        r_outer_ang: cfg.r_outer_ang,
        r_inner_ang: cfg.r_inner_ang,
        seed: cfg.seed,
        steps_executed: nr.steps_executed,
        termination: term_string(&nr.termination),
        min_distance_seen_ang: nr.min_distance_seen_ang,
        max_force_seen_ev_ang: nr.max_force_seen_ev_ang,
        hills_deposited: nr.hills_deposited,
        inventory_checked_frames: nr.inventory_checked_frames,
        trace_digest: nr.trace_digest.clone(),
        initial_species_ids: initial_ids.into_iter().collect(),
        emergent_species_ids: emergent_ids.into_iter().collect(),
        species_catalog: catalog_vec,
        n_raw_events: nr.events.len(),
        n_unique_molecules: nr.species_catalog.len(),
        n_emergent_molecules: nr
            .species_catalog
            .values()
            .filter(|s| s.first_seen_step > 0)
            .count(),
        n_unique_reactions,
        n_screened_dft: screened_events.len(),
        n_passed_dft_screen: n_passed,
        n_refused_mlip_ood: n_ood,
        n_deferred_budget: n_def,
        n_compile_attempts: compile_attempts,
        max_events_to_compile: cfg.max_events_to_compile,
        ood_rejection_rate: ood_rate,
        n_mlip_survivor_confirmed_ts,
        n_pure_dft_reopt_confirmed_ts,
        n_confirmed_ts,
        n_compiled_nasa9_cards: n_compiled_cards,
        mlip_screened_mechanism_ids: surviving_ids,
        ood_excluded_ids: excluded_ids,
        screened_events,
        compiled_pathways,
        discovery_status: status,
        sample_event_xyz_bohr: sample_xyz,
    };
    Ok((report, nr))
}

fn jesc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn norm_zero(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x }
}

fn jopt_f64(v: Option<f64>) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{:.8e}", norm_zero(x)),
        _ => "null".to_owned(),
    }
}

fn jf64_fix(x: f64, dp: usize) -> String {
    if x.is_finite() {
        format!("{:.*}", dp, norm_zero(x))
    } else {
        "null".to_owned()
    }
}

fn jf64_exp(x: f64, dp: usize) -> String {
    if x.is_finite() {
        format!("{:.*e}", dp, norm_zero(x))
    } else {
        "null".to_owned()
    }
}

/// Serialize one `SoupDiscoveryReport` to clean deterministic JSON.
#[must_use]
pub fn format_soup_report_json(r: &SoupDiscoveryReport) -> String {
    let precs: Vec<String> = r
        .precursors
        .iter()
        .map(|p| {
            format!(
                "{{\"name\":{},\"smiles\":{},\"count\":{}}}",
                jesc(&p.name),
                jesc(&p.smiles),
                p.count
            )
        })
        .collect();
    let species: Vec<String> = r
        .species_catalog
        .iter()
        .map(|s| {
            let k = match s.kind {
                SpeciesIdKind::MolGraphMoleculeId => "MolGraphMoleculeId",
                SpeciesIdKind::RadicalOrHypervalent => "RadicalOrHypervalent",
            };
            format!(
                "{{\"canonical_id\":{},\"kind\":{},\"formula\":{},\"first_seen_step\":{},\"emergent\":{},\"max_count\":{},\"frames_observed\":{}}}",
                jesc(&s.canonical_id),
                jesc(k),
                jesc(&s.formula),
                s.first_seen_step,
                s.first_seen_step > 0,
                s.max_simultaneous_count,
                s.frames_observed,
            )
        })
        .collect();
    let screened: Vec<String> = r
        .screened_events
        .iter()
        .map(|e| {
            let verdict = match e.receipt.verdict {
                SandwichVerdict::DftConsistentEstimated => "DftConsistentEstimated",
                SandwichVerdict::RefusedMlipOod => "RefusedMlipOod",
                SandwichVerdict::DeferredBudget => "DeferredBudget",
            };
            let sa = e.receipt.stage_a.as_ref();
            let al_b3 = e
                .receipt
                .active_learning_snapshot
                .as_ref()
                .map_or_else(|| "null".to_owned(), |a| jesc(&a.snapshot_blake3));
            format!(
                "{{\"candidate_id\":{},\"reaction_key\":{},\"before_formulas\":{},\"after_formulas\":{},\"first_step\":{},\"occurrence_count\":{},\"participant_atoms\":{},\"before_endpoint_relaxed\":{},\"after_endpoint_relaxed\":{},\"mlip_delta_e_ev\":{},\"verdict\":{},\"refusal_code\":{},\"included_in_mlip_screened_mechanism\":{},\"abs_ddE_kj_mol\":{},\"worst_force_rmse_ev_ang\":{},\"worst_atom_force_err_ev_ang\":{},\"worst_atom_symbol\":{},\"active_learning_blake3\":{},\"event_digest\":{}}}",
                jesc(&e.receipt.candidate_id),
                jesc(&e.reaction_key),
                jesc(&e.before_formulas.join(" + ")),
                jesc(&e.after_formulas.join(" + ")),
                e.first_step,
                e.occurrence_count,
                e.participant_atom_count,
                e.before_endpoint_relaxed,
                e.after_endpoint_relaxed,
                jopt_f64(e.mlip_delta_e_ev),
                jesc(verdict),
                e.receipt.refusal_code.map_or_else(|| "null".to_owned(), jesc),
                e.included_in_mlip_screened_mechanism,
                jopt_f64(sa.map(|x| x.abs_delta_delta_e_kj_mol)),
                jopt_f64(sa.map(|x| x.worst_force_rmse_ev_ang)),
                jopt_f64(sa.map(|x| x.worst_atom_force_err_ev_ang)),
                sa.map_or_else(|| "null".to_owned(), |x| jesc(x.worst_atom_symbol)),
                al_b3,
                jesc(&e.event_digest),
            )
        })
        .collect();
    let pathways: Vec<String> = r
        .compiled_pathways
        .iter()
        .map(|p| {
            let sw: Vec<String> = p
                .reactor_sweep
                .iter()
                .map(|pt| {
                    format!(
                        "{{\"t0_k\":{},\"t_end_s\":{},\"t_final_k\":{},\"k_fwd_si\":{},\"conversion_frac\":{},\"entropy_change_j_k\":{},\"element_residual\":{}}}",
                        jf64_fix(pt.t0_k, 1),
                        jf64_exp(pt.t_end_s, 4),
                        jf64_fix(pt.t_final_k, 3),
                        jf64_exp(pt.k_fwd_si, 6),
                        jf64_fix(pt.conversion_frac, 6),
                        jf64_fix(pt.entropy_change_j_k, 6),
                        jf64_exp(pt.element_residual, 3),
                    )
                })
                .collect();
            format!(
                "{{\"reaction_key\":{},\"source_class\":{},\"molecularity_mode\":{},\"method\":{},\"basis\":{},\"n_atoms\":{},\"reactant_formula\":{},\"product_formula\":{},\"reactant_basin_id\":{},\"product_basin_id\":{},\"reactant_card_blake3\":{},\"product_card_blake3\":{},\"max_nasa9_seam_err\":{},\"delta_h_298k_kj_mol\":{},\"exothermic_298k\":{},\"ts_confirmed\":{},\"ts_imag_freq_cm_inv\":{},\"ts_barrier_kj_mol\":{},{},\"ts_note\":{},\"reactor_sweep\":[{}]}}",
                jesc(&p.reaction_key),
                jesc(p.source_class),
                jesc(p.molecularity_mode),
                jesc(&p.method_label),
                jesc(&p.basis_label),
                p.n_atoms,
                jesc(&p.reactant_formula),
                jesc(&p.product_formula),
                jesc(&p.reactant_basin_id),
                jesc(&p.product_basin_id),
                jesc(&p.reactant_card_blake3),
                jesc(&p.product_card_blake3),
                jf64_exp(p.max_nasa9_seam_err, 3),
                jf64_fix(p.delta_h_298k_kj_mol, 4),
                p.exothermic_298k,
                p.ts_confirmed,
                jopt_f64(p.ts_imag_freq_cm_inv),
                jopt_f64(p.ts_barrier_kj_mol),
                rate_fields(p.ts_confirmed, p.k_298k_si),
                jesc(&p.ts_note),
                sw.join(","),
            )
        })
        .collect();
    let surv: Vec<String> = r.mlip_screened_mechanism_ids.iter().map(|s| jesc(s)).collect();
    let excl: Vec<String> = r.ood_excluded_ids.iter().map(|s| jesc(s)).collect();
    format!(
        "{{\"soup_id\":{},\"claim_class\":\"Estimated\",\"provenance\":{},\"admitted\":false,\"writes_to_chemdb\":false,\"gas_phase_caveat\":{},\"discovery_status\":{},\"precursors\":[{}],\"total_atoms\":{},\"target_temp_k\":{},\"mean_temp_k\":{},\"r_outer_ang\":{},\"r_inner_ang\":{},\"seed\":{},\"steps_executed\":{},\"termination\":{},\"min_distance_seen_ang\":{},\"max_force_seen_ev_ang\":{},\"hills_deposited\":{},\"inventory_checked_frames\":{},\"trace_digest\":{},\"ledger\":{{\"n_raw_events\":{},\"n_unique_molecules\":{},\"n_emergent_molecules\":{},\"n_unique_reactions\":{},\"n_screened_dft\":{},\"n_passed_dft_screen\":{},\"n_refused_mlip_ood\":{},\"n_deferred_budget\":{},\"n_compile_attempts\":{},\"max_events_to_compile\":{},\"n_compiled_pathways\":{},\"ood_rejection_rate\":{},\"n_mlip_survivor_confirmed_ts\":{},\"n_pure_dft_reopt_confirmed_ts\":{},\"n_confirmed_ts\":{},\"n_compiled_nasa9_cards\":{}}},\"mlip_screened_mechanism_ids\":[{}],\"ood_excluded_ids\":[{}],\"species_catalog\":[{}],\"screened_events\":[{}],\"compiled_pathways\":[{}]}}",
        jesc(&r.soup_id),
        jesc(r.provenance),
        jesc(r.gas_phase_caveat),
        jesc(r.discovery_status),
        precs.join(","),
        r.total_atoms,
        jf64_fix(r.target_temp_k, 1),
        jf64_fix(r.mean_temp_k, 2),
        jf64_fix(r.r_outer_ang, 3),
        jf64_fix(r.r_inner_ang, 3),
        r.seed,
        r.steps_executed,
        jesc(&r.termination),
        jf64_fix(r.min_distance_seen_ang, 4),
        jf64_fix(r.max_force_seen_ev_ang, 4),
        r.hills_deposited,
        r.inventory_checked_frames,
        jesc(&r.trace_digest),
        r.n_raw_events,
        r.n_unique_molecules,
        r.n_emergent_molecules,
        r.n_unique_reactions,
        r.n_screened_dft,
        r.n_passed_dft_screen,
        r.n_refused_mlip_ood,
        r.n_deferred_budget,
        r.n_compile_attempts,
        r.max_events_to_compile,
        r.compiled_pathways.len(),
        jf64_fix(r.ood_rejection_rate, 6),
        r.n_mlip_survivor_confirmed_ts,
        r.n_pure_dft_reopt_confirmed_ts,
        r.n_confirmed_ts,
        r.n_compiled_nasa9_cards,
        surv.join(","),
        excl.join(","),
        species.join(","),
        screened.join(","),
        pathways.join(","),
    )
}

#[test]
fn pathway_rate_json_distinguishes_unknown_from_below_threshold() {
    for (confirmed, k) in [
        (false, Some(1.0)),
        (true, None),
        (true, Some(f64::NAN)),
        (true, Some(f64::INFINITY)),
        (true, Some(0.0)),
        (true, Some(-1.0)),
    ] {
        assert_eq!(
            rate_fields(confirmed, k),
            r#""k_298k_si":null,"proceeds_at_298k":null,"rate_threshold_si":1e-6"#
        );
    }
    for (k, expected) in [(1e-6_f64.next_down(), false), (1e-6, true), (2e-6, true)] {
        let fields = rate_fields(true, Some(k));
        assert_eq!(
            fields,
            format!(r#""k_298k_si":{k:e},"proceeds_at_298k":{expected},"rate_threshold_si":1e-6"#)
        );
    }
}

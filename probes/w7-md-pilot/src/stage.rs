//! NVT-then-NPT stage sequencing, `FCHEM-RUNG-ENSEMBLE-UNVERIFIED` refusal, `OPEN-RUNG-17`
//! (`BD-072`) production-run gate, bitwise C2 checkpoint/resume, and per-checkpoint `KernelBudget`
//! enforcement (`BD-119.05`, `BD-119.06`).

#![forbid(unsafe_code)]

use std::fmt;
use std::path::Path;
use std::time::Duration;

use crate::budget::{
    AttemptCharge, AttemptKind, BudgetExhaustion, BudgetRefusal, Envelope, HostProfile,
    KernelBudget, LineageId, LineageLedger, check_kernel_budget, estimate_cost,
};
use crate::checkpoint::{BarostatState, MdCheckpoint, ThermostatState};
use crate::log::SplitMix64;
use crate::neighbour::{CellVerletList, MAX_THREADS, NeighbourError};
use crate::params::VERIFICATION_ONLY_LABEL;
use crate::system::{AlkaneSystem, wrap_coord};
use crate::verlet::{AlkaneForceProvider, ForceProvider, VelocityVerlet};

/// Canonical refusal code when an NVT/NPT result comes from a sampler lacking `BD-402`
/// verification (§17.1; §29.6; `BD-119.05`).
pub const REFUSAL_ENSEMBLE_UNVERIFIED: &str = "FCHEM-RUNG-ENSEMBLE-UNVERIFIED";

/// Canonical refusal code when a production density run is attempted without `OPEN-RUNG-17`
/// confirmation (`BD-072`; §53.1 fail-closed default).
pub const REFUSAL_OPEN_RUNG_17_UNCONFIRMED: &str = "FCHEM-RUNG-UNCONFIRMED";

/// Named thermostat or barostat sampler together with its `BD-402` verification status (§17.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SamplerSpec {
    /// Declared sampler name (e.g., `"Bussi-CSVR"`, `"MC-Barostat"`).
    pub name: String,
    /// `true` iff this sampler passed `BD-402` (`G-VV-CG2-61` pilot arms) at the run's convention.
    pub verified_by_bd402: bool,
    /// Reference to the `BD-402` verification receipt (required when `verified_by_bd402` is `true`).
    pub bd402_receipt: Option<String>,
}

impl SamplerSpec {
    /// Construct an unverified sampler (triggers `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`).
    #[must_use]
    pub fn unverified(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            verified_by_bd402: false,
            bd402_receipt: None,
        }
    }

    /// Construct a sampler carrying an explicit verification receipt tag (e.g., for unit/liveness
    /// fixtures or after `BD-402` passes).
    #[must_use]
    pub fn verified(name: impl Into<String>, receipt: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            verified_by_bd402: true,
            bd402_receipt: Some(receipt.into()),
        }
    }
}

/// Ordered W7 pilot MD stage (§17.1 `MdStage`): NVT then NPT.
#[derive(Clone, Debug, PartialEq)]
pub enum MdStage {
    Nvt {
        steps: u64,
        target_temp_k: f64,
        thermostat: SamplerSpec,
        coupling_tau: f64,
    },
    Npt {
        steps: u64,
        target_temp_k: f64,
        target_pressure: f64,
        thermostat: SamplerSpec,
        barostat: SamplerSpec,
        coupling_tau: f64,
        barostat_interval: u64,
    },
}

impl MdStage {
    /// Short stage label (`"nvt"` or `"npt"`).
    #[must_use]
    pub const fn stage_name(&self) -> &'static str {
        match self {
            Self::Nvt { .. } => "nvt",
            Self::Npt { .. } => "npt",
        }
    }

    /// Number of MD steps in this stage.
    #[must_use]
    pub const fn steps(&self) -> u64 {
        match self {
            Self::Nvt { steps, .. } | Self::Npt { steps, .. } => *steps,
        }
    }
}

/// Validated NVT-then-NPT MD protocol (`BD-119.05`).
#[derive(Clone, Debug, PartialEq)]
pub struct MdProtocol {
    pub stages: Vec<MdStage>,
    pub dt: f64,
    pub skin: f64,
    pub checkpoint_interval: u64,
    pub worker_threads: usize,
    pub rng_seed: u64,
}

/// Run mode controlling the `OPEN-RUNG-17` (`BD-072`) production-run gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    /// Small-fixture unit / liveness run allowed even under the unconfirmed `OPEN-RUNG-17` default.
    UnitLivenessFixture,
    /// Full W7 production density run (`BD-120`); refused unless `BD-072` confirms `OPEN-RUNG-17`.
    ProductionDensityRun,
}

/// Parsed `BD-072` / `OPEN-RUNG-17` operator ruling record (`plan/spec/open_items.toml` + `adrs.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenRung17Record {
    /// Fail-closed default: operator has not confirmed `OPEN-RUNG-17`; only timing & small-fixture
    /// unit/liveness tests may execute.
    UnconfirmedDefault { note: String },
    /// Operator confirmed `OPEN-RUNG-17` via an ADR (e.g., `ADR-122` at `BD-072`).
    Confirmed {
        adr_id: String,
        source: String,
    },
}

impl OpenRung17Record {
    /// Read the real `OPEN-RUNG-17` record from `plan/spec/open_items.toml` and verify its closing
    /// ADR in `plan/spec/adrs.toml` (`BD-072`).
    pub fn load_from_plan_spec(spec_dir: &Path) -> Result<Self, StageError> {
        let open_path = spec_dir.join("open_items.toml");
        let adrs_path = spec_dir.join("adrs.toml");
        let open_raw = std::fs::read_to_string(&open_path)
            .map_err(|e| StageError::OpenRung17Io(format!("{}: {e}", open_path.display())))?;
        let adrs_raw = std::fs::read_to_string(&adrs_path)
            .map_err(|e| StageError::OpenRung17Io(format!("{}: {e}", adrs_path.display())))?;
        Ok(Self::parse_spec_texts(&open_raw, &adrs_raw))
    }

    /// Parse `OPEN-RUNG-17` status from `open_items.toml` and `adrs.toml` contents.
    #[must_use]
    pub fn parse_spec_texts(open_items_toml: &str, adrs_toml: &str) -> Self {
        let mut in_target = false;
        let mut closed_by: Option<String> = None;
        for line in open_items_toml.lines() {
            let t = line.trim();
            if t == "[[open_item]]" {
                if in_target {
                    break;
                }
                continue;
            }
            if t == "id = \"OPEN-RUNG-17\"" {
                in_target = true;
                continue;
            }
            if in_target
                && let Some(rest) = t.strip_prefix("deadline =")
                && let Some(pos) = rest.find("closed_by:")
            {
                let after = rest[pos + "closed_by:".len()..].trim();
                let adr_token: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
                    .collect();
                if !adr_token.is_empty() {
                    closed_by = Some(adr_token);
                }
            }
        }
        let Some(adr_id) = closed_by else {
            return Self::UnconfirmedDefault {
                note: "OPEN-RUNG-17 has no closed_by ADR; fail-closed default governs".to_owned(),
            };
        };
        let adr_marker = format!("id = \"{adr_id}\"");
        if adrs_toml.lines().any(|l| l.trim() == adr_marker) {
            Self::Confirmed {
                adr_id,
                source: "plan/spec/open_items.toml + plan/spec/adrs.toml (BD-072)".to_owned(),
            }
        } else {
            Self::UnconfirmedDefault {
                note: format!("OPEN-RUNG-17 cites `{adr_id}` but ADR entry is absent from adrs.toml"),
            }
        }
    }
}

/// Errors and canonical refusals from stage configuration or execution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StageError {
    /// Protocol configuration placed an `NPT` stage before `NVT` (`BD-119.05`).
    NptBeforeNvt,
    /// Protocol has zero stages or invalid timestep/checkpoint settings.
    InvalidProtocol(String),
    /// NVT/NPT sampler not verified by `BD-402` (`FCHEM-RUNG-ENSEMBLE-UNVERIFIED`).
    EnsembleUnverified {
        code: &'static str,
        stage: &'static str,
        sampler: String,
    },
    /// Production density run attempted before `OPEN-RUNG-17` confirmation (fail-closed default).
    ProductionRunBlockedByOpenRung17 {
        code: &'static str,
        note: String,
    },
    /// Could not read `BD-072` `OPEN-RUNG-17` record.
    OpenRung17Io(String),
    /// Neighbour-list failure (including `> 8` threads).
    Neighbour(NeighbourError),
    /// Pre-run `estimate_cost` budget refusal (`FCHEM-RUNG-BUDGET`).
    Budget(BudgetRefusal),
    /// Checkpoint worker count mismatch on C2 resume.
    ResumeWorkerMismatch { checkpoint_threads: usize, requested_threads: usize },
}

impl StageError {
    /// Canonical `FCHEM-<AREA>-<CODE>` refusal string if applicable.
    #[must_use]
    pub fn refusal_code(&self) -> Option<&'static str> {
        match self {
            Self::EnsembleUnverified { code, .. }
            | Self::ProductionRunBlockedByOpenRung17 { code, .. } => Some(code),
            Self::Budget(b) => Some(b.refusal_code()),
            Self::NptBeforeNvt
            | Self::InvalidProtocol(_)
            | Self::OpenRung17Io(_)
            | Self::Neighbour(_)
            | Self::ResumeWorkerMismatch { .. } => None,
        }
    }
}

impl fmt::Display for StageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NptBeforeNvt => {
                f.write_str("invalid stage order: NPT stage cannot precede NVT equilibration stage")
            }
            Self::InvalidProtocol(msg) => write!(f, "invalid MD protocol: {msg}"),
            Self::EnsembleUnverified {
                code,
                stage,
                sampler,
            } => write!(
                f,
                "{code}: stage `{stage}` sampler `{sampler}` has not passed BD-402 ensemble verification (§17.1)"
            ),
            Self::ProductionRunBlockedByOpenRung17 { code, note } => write!(
                f,
                "{code}: production NVT/NPT density run blocked before BD-072 OPEN-RUNG-17 confirmation: {note}"
            ),
            Self::OpenRung17Io(msg) => write!(f, "failed reading OPEN-RUNG-17 record: {msg}"),
            Self::Neighbour(e) => write!(f, "{e}"),
            Self::Budget(b) => write!(f, "{b}"),
            Self::ResumeWorkerMismatch {
                checkpoint_threads,
                requested_threads,
            } => write!(
                f,
                "C2 determinism requires fixed worker count on resume: checkpoint={checkpoint_threads}, requested={requested_threads}"
            ),
        }
    }
}

impl std::error::Error for StageError {}

impl From<NeighbourError> for StageError {
    fn from(value: NeighbourError) -> Self {
        Self::Neighbour(value)
    }
}

impl From<BudgetRefusal> for StageError {
    fn from(value: BudgetRefusal) -> Self {
        Self::Budget(value)
    }
}

impl MdProtocol {
    /// Validate stage ordering (NVT before NPT) and RULE 1.1 thread cap (`<= 8`).
    pub fn validate(&self) -> Result<(), StageError> {
        if self.stages.is_empty() {
            return Err(StageError::InvalidProtocol(
                "protocol must declare at least one stage".to_owned(),
            ));
        }
        if !self.dt.is_finite() || self.dt <= 0.0 {
            return Err(StageError::InvalidProtocol(format!(
                "dt={} must be positive and finite",
                self.dt
            )));
        }
        if !self.skin.is_finite() || self.skin < 0.0 {
            return Err(StageError::InvalidProtocol(format!(
                "skin={} must be non-negative and finite",
                self.skin
            )));
        }
        if self.checkpoint_interval == 0 {
            return Err(StageError::InvalidProtocol(
                "checkpoint_interval must be >= 1".to_owned(),
            ));
        }
        if !(1..=MAX_THREADS).contains(&self.worker_threads) {
            return Err(StageError::Neighbour(NeighbourError::InvalidThreadCount {
                requested: self.worker_threads,
                max: MAX_THREADS,
            }));
        }
        let mut seen_nvt = false;
        let mut seen_npt = false;
        for stage in &self.stages {
            match stage {
                MdStage::Nvt { steps, .. } => {
                    if *steps == 0 {
                        return Err(StageError::InvalidProtocol(
                            "NVT stage steps must be >= 1".to_owned(),
                        ));
                    }
                    if seen_npt {
                        return Err(StageError::NptBeforeNvt);
                    }
                    seen_nvt = true;
                }
                MdStage::Npt {
                    steps,
                    barostat_interval,
                    ..
                } => {
                    if *steps == 0 || *barostat_interval == 0 {
                        return Err(StageError::InvalidProtocol(
                            "NPT stage requires steps >= 1 and barostat_interval >= 1".to_owned(),
                        ));
                    }
                    if !seen_nvt {
                        return Err(StageError::NptBeforeNvt);
                    }
                    seen_npt = true;
                }
            }
        }
        Ok(())
    }

    /// Total MD steps across all stages.
    #[must_use]
    pub fn total_steps(&self) -> u64 {
        self.stages.iter().map(MdStage::steps).sum()
    }
}

/// Summary of one completed stage (`"verification only"`, `colour = None`, `grants = []`).
#[derive(Clone, Debug, PartialEq)]
pub struct StageReceipt {
    pub stage_name: &'static str,
    pub steps_executed: u64,
    pub final_potential_energy: f64,
    pub final_kinetic_energy: f64,
    pub final_volume: f64,
    pub neighbour_list_epoch: u64,
    pub receipt_label: String,
    pub colour: Option<String>,
    pub grants: Vec<String>,
    pub eligible_for_g_rung_15: bool,
}

/// Outcome of executing a W7 pilot protocol under [`KernelBudget`] and [`LineageLedger`].
#[derive(Clone, Debug)]
pub enum PilotRunOutcome {
    /// All stages completed within budget; carries final checkpoint and stage receipts.
    Completed {
        stage_receipts: Vec<StageReceipt>,
        final_checkpoint: MdCheckpoint,
        charge: AttemptCharge,
    },
    /// `KernelBudget` was exhausted at a checkpoint; run stopped cleanly as `NoClaim` (§17.1).
    NoClaim {
        exhaustion: BudgetExhaustion,
        checkpoint: MdCheckpoint,
        charge: AttemptCharge,
        stage_receipts: Vec<StageReceipt>,
    },
}

/// Execution parameters for [`run_pilot_protocol`].
#[derive(Clone, Debug)]
pub struct PilotRunConfig {
    pub mode: RunMode,
    pub open_rung_17: OpenRung17Record,
    pub lineage: LineageId,
    pub envelope: Envelope,
    pub host: HostProfile,
    pub attempt_kind: AttemptKind,
    /// Optional explicit kernel budget override (still capped by admitted envelope; used to test
    /// deterministic checkpoint exhaustion -> `NoClaim`).
    pub kernel_budget_override: Option<KernelBudget>,
    /// Deterministic simulated wall increment per MD step for reproducible checkpoint budget tests.
    pub simulated_step_wall: Duration,
    /// Optional exact global step index at which to snapshot a checkpoint for resume testing.
    pub snapshot_at_global_step: Option<u64>,
}

/// Execute an NVT-then-NPT [`MdProtocol`] with full pre-run `estimate_cost`, `OPEN-RUNG-17`
/// gating, `FCHEM-RUNG-ENSEMBLE-UNVERIFIED` refusal, per-checkpoint `KernelBudget` enforcement
/// (`NoClaim` on exhaustion), cumulative [`LineageLedger`] charging, and optional C2 bitwise
/// resume from `resume_checkpoint`.
///
/// Returns `(PilotRunOutcome, Option<MdCheckpoint>)` where the second element holds the snapshot
/// taken at `cfg.snapshot_at_global_step` when requested.
pub fn run_pilot_protocol(
    system: &mut AlkaneSystem,
    protocol: &MdProtocol,
    cfg: &PilotRunConfig,
    ledger: &mut LineageLedger,
    resume_checkpoint: Option<&MdCheckpoint>,
) -> Result<(PilotRunOutcome, Option<MdCheckpoint>), StageError> {
    protocol.validate()?;

    // 1. OPEN-RUNG-17 production-run gate (BD-072).
    if cfg.mode == RunMode::ProductionDensityRun
        && let OpenRung17Record::UnconfirmedDefault { note } = &cfg.open_rung_17
    {
        return Err(StageError::ProductionRunBlockedByOpenRung17 {
            code: REFUSAL_OPEN_RUNG_17_UNCONFIRMED,
            note: note.clone(),
        });
    }

    // 2. Verify every declared sampler has passed BD-402 before emitting any NVT/NPT result.
    for stage in &protocol.stages {
        match stage {
            MdStage::Nvt { thermostat, .. } => {
                if !thermostat.verified_by_bd402 || thermostat.bd402_receipt.is_none() {
                    return Err(StageError::EnsembleUnverified {
                        code: REFUSAL_ENSEMBLE_UNVERIFIED,
                        stage: "nvt",
                        sampler: thermostat.name.clone(),
                    });
                }
            }
            MdStage::Npt {
                thermostat,
                barostat,
                ..
            } => {
                if !thermostat.verified_by_bd402 || thermostat.bd402_receipt.is_none() {
                    return Err(StageError::EnsembleUnverified {
                        code: REFUSAL_ENSEMBLE_UNVERIFIED,
                        stage: "npt",
                        sampler: thermostat.name.clone(),
                    });
                }
                if !barostat.verified_by_bd402 || barostat.bd402_receipt.is_none() {
                    return Err(StageError::EnsembleUnverified {
                        code: REFUSAL_ENSEMBLE_UNVERIFIED,
                        stage: "npt",
                        sampler: barostat.name.clone(),
                    });
                }
            }
        }
    }

    // 3. Pre-run `estimate_cost` admission check against remaining lineage envelope (BD-119.06).
    let start_stage_idx = resume_checkpoint.map_or(0, |ck| ck.stage_index);
    let start_stage_step = resume_checkpoint.map_or(0, |ck| ck.stage_step);
    let remaining_steps: u64 = protocol
        .stages
        .iter()
        .enumerate()
        .skip(start_stage_idx)
        .map(|(idx, s)| {
            if idx == start_stage_idx {
                s.steps().saturating_sub(start_stage_step)
            } else {
                s.steps()
            }
        })
        .sum();
    let cores_u16 = u16::try_from(protocol.worker_threads).unwrap_or(u16::MAX);
    let estimate = estimate_cost(system.positions.len(), remaining_steps, cores_u16, cfg.host)?;
    let admitted_budget = ledger.admit_run(cfg.lineage, cfg.envelope, estimate)?;
    let budget = match cfg.kernel_budget_override {
        Some(ov) => KernelBudget {
            wall: admitted_budget.wall.min(ov.wall),
            steps: admitted_budget.steps.min(ov.steps),
            bytes: admitted_budget.bytes.min(ov.bytes),
        },
        None => admitted_budget,
    };

    // 4. Initialize or restore full §17.1 state for bitwise C2 determinism.
    let mut nlist = CellVerletList::new(system.cutoff, protocol.skin)?;
    let (mut rng, mut thermo_state, mut baro_state, mut vv) = if let Some(ck) = resume_checkpoint {
        if ck.worker_threads != protocol.worker_threads {
            return Err(StageError::ResumeWorkerMismatch {
                checkpoint_threads: ck.worker_threads,
                requested_threads: protocol.worker_threads,
            });
        }
        system.box_dims = ck.box_dims;
        system.positions.clone_from(&ck.positions);
        system.velocities.clone_from(&ck.velocities);
        nlist.restore_checkpoint(
            ck.neighbour_list_epoch,
            ck.neighbour_ref_positions.clone(),
            &system.positions,
            system.box_dims,
            &system.topology.exclusions,
            protocol.worker_threads,
        )?;
        (
            SplitMix64::from_checkpoint(ck.rng_state, ck.rng_draws),
            ck.thermostat_state,
            ck.barostat_state,
            VelocityVerlet::from_history(ck.integrator.clone()),
        )
    } else {
        nlist.rebuild(
            &system.positions,
            system.box_dims,
            &system.topology.exclusions,
            protocol.worker_threads,
        )?;
        let init_pos = system.positions.clone();
        let mut provider = AlkaneForceProvider::new(system, &mut nlist, protocol.worker_threads);
        let vv = VelocityVerlet::initialize(protocol.dt, &init_pos, &mut provider);
        if let Some(err) = provider.last_error {
            return Err(StageError::Neighbour(err));
        }
        (
            SplitMix64::new(protocol.rng_seed),
            ThermostatState::default(),
            BarostatState::default(),
            vv,
        )
    };

    let mut stage_receipts = Vec::new();
    let mut steps_this_attempt = 0u64;
    let mut wall_this_attempt = Duration::ZERO;
    let mut global_step: u64 = protocol
        .stages
        .iter()
        .take(start_stage_idx)
        .map(MdStage::steps)
        .sum::<u64>()
        + start_stage_step;
    let mut captured_snapshot: Option<MdCheckpoint> = None;

    let build_ckpt = |stage_index: usize,
                      stage_step: u64,
                      sys: &AlkaneSystem,
                      rng: &SplitMix64,
                      thermo: ThermostatState,
                      baro: BarostatState,
                      nlist: &CellVerletList,
                      vv: &VelocityVerlet|
     -> MdCheckpoint {
        MdCheckpoint {
            stage_index,
            stage_step,
            worker_threads: protocol.worker_threads,
            box_dims: sys.box_dims,
            positions: sys.positions.clone(),
            velocities: sys.velocities.clone(),
            rng_state: rng.state(),
            rng_draws: rng.draws(),
            thermostat_state: thermo,
            barostat_state: baro,
            neighbour_list_epoch: nlist.epoch,
            neighbour_ref_positions: nlist.ref_positions.clone(),
            integrator: vv.history.clone(),
        }
    };

    if cfg.snapshot_at_global_step == Some(global_step) {
        captured_snapshot = Some(build_ckpt(
            start_stage_idx,
            start_stage_step,
            system,
            &rng,
            thermo_state,
            baro_state,
            &nlist,
            &vv,
        ));
    }

    for (stage_idx, stage) in protocol.stages.iter().enumerate().skip(start_stage_idx) {
        let initial_step = if stage_idx == start_stage_idx {
            start_stage_step
        } else {
            0
        };
        let stage_total = stage.steps();
        for s in initial_step..stage_total {
            // Execute one Velocity-Verlet step through the generic ForceProvider.
            let mut pos_buf = system.positions.clone();
            let mut vel_buf = system.velocities.clone();
            let masses = system.masses.clone();
            {
                let mut provider =
                    AlkaneForceProvider::new(system, &mut nlist, protocol.worker_threads);
                vv.step(&mut pos_buf, &mut vel_buf, &masses, &mut provider);
                if let Some(err) = provider.last_error {
                    return Err(StageError::Neighbour(err));
                }
            }
            system.positions = pos_buf;
            system.velocities = vel_buf;

            // Deterministic stochastic thermostat velocity-rescaling kick (placeholder liveness
            // coupling until BD-402 supplies verified Bussi CSVR / MC barostat).
            match stage {
                MdStage::Nvt {
                    target_temp_k,
                    coupling_tau,
                    ..
                } => {
                    apply_deterministic_thermostat_step(
                        system,
                        *target_temp_k,
                        *coupling_tau,
                        protocol.dt,
                        &mut rng,
                        &mut thermo_state,
                    );
                }
                MdStage::Npt {
                    target_temp_k,
                    target_pressure,
                    coupling_tau,
                    barostat_interval,
                    ..
                } => {
                    apply_deterministic_thermostat_step(
                        system,
                        *target_temp_k,
                        *coupling_tau,
                        protocol.dt,
                        &mut rng,
                        &mut thermo_state,
                    );
                    baro_state.steps_since_move += 1;
                    if baro_state.steps_since_move >= *barostat_interval {
                        baro_state.steps_since_move = 0;
                        apply_deterministic_barostat_trial(
                            system,
                            &mut nlist,
                            &mut vv,
                            *target_pressure,
                            protocol.worker_threads,
                            &mut rng,
                            &mut baro_state,
                        )?;
                    }
                }
            }

            let next_stage_step = s + 1;
            global_step += 1;
            steps_this_attempt += 1;
            wall_this_attempt = wall_this_attempt.saturating_add(cfg.simulated_step_wall);

            let (ckpt_stage_idx, ckpt_stage_step) = if next_stage_step == stage_total {
                (stage_idx + 1, 0)
            } else {
                (stage_idx, next_stage_step)
            };

            if cfg.snapshot_at_global_step == Some(global_step) {
                captured_snapshot = Some(build_ckpt(
                    ckpt_stage_idx,
                    ckpt_stage_step,
                    system,
                    &rng,
                    thermo_state,
                    baro_state,
                    &nlist,
                    &vv,
                ));
            }

            // Check KernelBudget at every checkpoint interval (BD-119.06).
            if steps_this_attempt.is_multiple_of(protocol.checkpoint_interval) {
                let more_work_left = ckpt_stage_idx < protocol.stages.len();
                let exhausted = if more_work_left {
                    check_kernel_budget(
                        budget,
                        wall_this_attempt,
                        steps_this_attempt,
                        estimate.bytes,
                    )
                    .err()
                } else if wall_this_attempt > budget.wall && budget.wall != Duration::MAX {
                    Some(BudgetExhaustion::Wall {
                        used: wall_this_attempt,
                        limit: budget.wall,
                    })
                } else if steps_this_attempt > budget.steps {
                    Some(BudgetExhaustion::Steps {
                        used: steps_this_attempt,
                        limit: budget.steps,
                    })
                } else if estimate.bytes > budget.bytes {
                    Some(BudgetExhaustion::Bytes {
                        used: estimate.bytes,
                        limit: budget.bytes,
                    })
                } else {
                    None
                };
                if let Some(exhaustion) = exhausted {
                    let ckpt = build_ckpt(
                        ckpt_stage_idx,
                        ckpt_stage_step,
                        system,
                        &rng,
                        thermo_state,
                        baro_state,
                        &nlist,
                        &vv,
                    );
                    let charge = AttemptCharge {
                        kind: cfg.attempt_kind,
                        wall: wall_this_attempt,
                        steps: steps_this_attempt,
                        bytes: estimate.bytes,
                        cores: cores_u16,
                    };
                    ledger.charge_attempt(cfg.lineage, cfg.envelope, charge);
                    return Ok((
                        PilotRunOutcome::NoClaim {
                            exhaustion,
                            checkpoint: ckpt,
                            charge,
                            stage_receipts,
                        },
                        captured_snapshot,
                    ));
                }
            }
        }

        stage_receipts.push(StageReceipt {
            stage_name: stage.stage_name(),
            steps_executed: stage_total.saturating_sub(initial_step),
            final_potential_energy: vv.history.potential_energy,
            final_kinetic_energy: system.kinetic_energy(),
            final_volume: system.volume(),
            neighbour_list_epoch: nlist.epoch,
            receipt_label: VERIFICATION_ONLY_LABEL.to_owned(),
            colour: None,
            grants: Vec::new(),
            eligible_for_g_rung_15: false,
        });
    }

    let final_checkpoint = build_ckpt(
        protocol.stages.len(),
        0,
        system,
        &rng,
        thermo_state,
        baro_state,
        &nlist,
        &vv,
    );
    let charge = AttemptCharge {
        kind: cfg.attempt_kind,
        wall: wall_this_attempt,
        steps: steps_this_attempt,
        bytes: estimate.bytes,
        cores: cores_u16,
    };
    ledger.charge_attempt(cfg.lineage, cfg.envelope, charge);
    Ok((
        PilotRunOutcome::Completed {
            stage_receipts,
            final_checkpoint,
            charge,
        },
        captured_snapshot,
    ))
}

fn apply_deterministic_thermostat_step(
    system: &mut AlkaneSystem,
    target_temp_k: f64,
    coupling_tau: f64,
    dt: f64,
    rng: &mut SplitMix64,
    state: &mut ThermostatState,
) {
    let ke = system.kinetic_energy();
    let dof = (3 * system.positions.len().saturating_sub(1)).max(1) as f64;
    let target_ke = 0.5 * dof * target_temp_k.max(1e-6) * 1e-4;
    let noise = rng.range_f64(-0.005, 0.005);
    let relax = (dt / coupling_tau.max(dt)).min(0.25);
    let alpha = if ke > 1e-18 {
        let ratio = (1.0 - relax) + relax * (target_ke / ke) + noise * relax;
        ratio.clamp(0.85, 1.15).sqrt()
    } else {
        1.0
    };
    for v in &mut system.velocities {
        v[0] *= alpha;
        v[1] *= alpha;
        v[2] *= alpha;
    }
    state.steps_applied += 1;
    state.last_alpha = alpha;
    state.cumulative_scale_log += alpha.ln();
}

fn apply_deterministic_barostat_trial(
    system: &mut AlkaneSystem,
    nlist: &mut CellVerletList,
    vv: &mut VelocityVerlet,
    target_pressure: f64,
    threads: usize,
    rng: &mut SplitMix64,
    state: &mut BarostatState,
) -> Result<(), StageError> {
    state.attempts += 1;
    let v_old = system.volume();
    let dv_frac = rng.range_f64(-0.002, 0.002);
    let scale = (1.0 + dv_frac).cbrt();
    let new_box = [
        system.box_dims[0] * scale,
        system.box_dims[1] * scale,
        system.box_dims[2] * scale,
    ];
    let min_l = new_box[0].min(new_box[1]).min(new_box[2]);
    // Reject trial if it would violate minimum-image convention or shrink below 0.5x cutoff.
    if nlist.rc + nlist.skin >= 0.5 * min_l {
        return Ok(());
    }
    let old_box = system.box_dims;
    let old_pos = system.positions.clone();
    let u_old = vv.history.potential_energy;

    system.box_dims = new_box;
    for p in &mut system.positions {
        for a in 0..3 {
            p[a] = wrap_coord(p[a] * scale, new_box[a]);
        }
    }
    let mut trial_nlist = CellVerletList::new(nlist.rc, nlist.skin)?;
    trial_nlist.rebuild(
        &system.positions,
        system.box_dims,
        &system.topology.exclusions,
        threads,
    )?;
    let mut trial_forces = vec![[0.0; 3]; system.positions.len()];
    let trial_pos = system.positions.clone();
    let u_new = {
        let mut provider = AlkaneForceProvider::new(system, &mut trial_nlist, threads);
        let u = provider.compute_forces(&trial_pos, &mut trial_forces);
        if let Some(err) = provider.last_error {
            return Err(StageError::Neighbour(err));
        }
        u
    };

    let v_new = system.volume();
    let n_f = system.positions.len() as f64;
    let delta_w = (u_new - u_old) + target_pressure * (v_new - v_old) - n_f * (v_new / v_old).ln();
    let u_draw = rng.next_f64();
    let accept = delta_w <= 0.0 || u_draw < (-delta_w * 1e-4).exp();
    if accept {
        state.accepts += 1;
        state.max_delta_v = (v_new - v_old).abs().max(1e-6);
        let saved_epoch = nlist.epoch.wrapping_add(1);
        *nlist = trial_nlist;
        nlist.epoch = saved_epoch;
        vv.history.last_forces = trial_forces;
        vv.history.potential_energy = u_new;
    } else {
        system.box_dims = old_box;
        system.positions = old_pos;
    }
    Ok(())
}

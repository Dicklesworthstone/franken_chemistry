//! Off-graph local copy of `fchem-runtime` RULE 1.1 envelope, `KernelBudget`, `LineageId`,
//! `estimate_cost`, and cumulative lineage retry/resume charging (`BD-119.06`; `BD-030`; §17.1; §46).
//!
//! Per `BD-119.06` step 4 (`README.md`), this probe stays strictly off-graph with zero workspace
//! edges and maintains a std-only local copy matching `crates/fchem-runtime/src/envelope.rs`
//! field names and semantics identically.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use crate::b3;

/// Canonical refusal code for pre-run budget/envelope refusal (`INV-RUNG-06`; §29.6).
pub const REFUSAL_RUNG_BUDGET: &str = "FCHEM-RUNG-BUDGET";

/// Resource caps for one lineage (a run and all its retries and resumes; RULE 1.1; §46.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Envelope {
    /// Resident-memory cap in bytes.
    pub mem_bytes: u64,
    /// Runnable-core grant (`<= 8`).
    pub cores: u16,
    /// Wall-clock cap, charged cumulatively across a lineage's attempts (§46.2).
    pub wall: Duration,
}

/// The per-run machine law of `AGENTS.md` RULE 1.1 and plan §46.1: 16 GiB, 8 cores, 3600 s.
pub const RULE_1_1: Envelope = Envelope {
    mem_bytes: 16 << 30,
    cores: 8,
    wall: Duration::from_secs(3600),
};

impl Envelope {
    /// Field-wise tighter envelope; nesting never loosens a cap.
    #[must_use]
    pub fn meet(self, other: Self) -> Self {
        Self {
            mem_bytes: self.mem_bytes.min(other.mem_bytes),
            cores: self.cores.min(other.cores),
            wall: self.wall.min(other.wall),
        }
    }

    /// True iff every field of `self` is within `outer`.
    #[must_use]
    pub fn fits_within(&self, outer: &Self) -> bool {
        self.mem_bytes <= outer.mem_bytes && self.cores <= outer.cores && self.wall <= outer.wall
    }

    /// Wall time left after a lineage has been charged `charged` (§46.2). Saturates at zero.
    #[must_use]
    pub fn remaining_wall(&self, charged: Duration) -> Duration {
        self.wall.saturating_sub(charged)
    }
}

/// The Cx-free budget a rung kernel checks at every checkpoint (§17.1; `BD-030.02`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KernelBudget {
    /// Wall time the kernel may use during this attempt.
    pub wall: Duration,
    /// Maximum MD steps allowed during this attempt.
    pub steps: u64,
    /// Maximum memory footprint in bytes allowed during this attempt.
    pub bytes: u64,
}

/// Root identifier of a retry/resume lineage; all attempt charges accumulate here (§46.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LineageId(pub [u8; 32]);

impl LineageId {
    /// Derive a deterministic `LineageId` from arbitrary label bytes using std-only BLAKE3.
    #[must_use]
    pub fn from_label(label: &[u8]) -> Self {
        Self(b3::hash_bytes(label))
    }

    /// Format as canonical `b3:<64-lower-hex>`.
    #[must_use]
    pub fn to_b3(&self) -> String {
        format!("b3:{}", b3::to_hex(&self.0))
    }
}

/// Host throughput and memory profile used by [`estimate_cost`] before every run (§17.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HostProfile {
    /// Expected cost per atom-step in nanoseconds (e.g., `BD-009` measured `1367.8` at 8t).
    pub ns_per_atom_step: f64,
    /// Estimated resident bytes per atom (positions, velocities, forces, neighbour list, checkpoints).
    pub bytes_per_atom: u64,
    /// Fixed process overhead in bytes.
    pub base_bytes: u64,
    /// Maximum cores on this host.
    pub max_cores: u16,
}

impl Default for HostProfile {
    fn default() -> Self {
        Self {
            // Conservative X-B2-1 `lj-rc2.5` 8-thread reference from `probes/w7-md-pilot/timing/RECEIPT.md`.
            ns_per_atom_step: 1_367.8,
            bytes_per_atom: 2_048,
            base_bytes: 16 << 20, // 16 MiB
            max_cores: RULE_1_1.cores,
        }
    }
}

/// Pre-run cost estimate emitted by [`estimate_cost`] (§17.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostEstimate {
    pub wall: Duration,
    pub steps: u64,
    pub bytes: u64,
    pub cores: u16,
}

/// Kind of attempt charged to a [`LineageId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttemptKind {
    Initial,
    Retry,
    Resume,
}

/// Cost actually consumed and charged to a lineage for one attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttemptCharge {
    pub kind: AttemptKind,
    pub wall: Duration,
    pub steps: u64,
    pub bytes: u64,
    pub cores: u16,
}

/// Detailed payload for a pre-run `estimate_cost` refusal (`FCHEM-RUNG-BUDGET`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstimateRefusalDetail {
    pub code: &'static str,
    pub lineage: String,
    pub estimate: CostEstimate,
    pub remaining_wall: Duration,
    pub envelope: Envelope,
    pub detail: String,
}

/// Reason a pre-run admission check refused or a checkpoint halted with `NoClaim`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetRefusal {
    /// Pre-run `estimate_cost` exceeded the remaining lineage envelope (`FCHEM-RUNG-BUDGET`).
    EstimateExceedsEnvelope(Box<EstimateRefusalDetail>),
    /// Requested thread count exceeds RULE 1.1 cap of 8 cores.
    ThreadGrantExceedsCap { requested: u16, cap: u16 },
}

impl BudgetRefusal {
    /// Canonical `FCHEM-<AREA>-<CODE>` refusal string.
    #[must_use]
    pub fn refusal_code(&self) -> &'static str {
        match self {
            Self::EstimateExceedsEnvelope(inner) => inner.code,
            Self::ThreadGrantExceedsCap { .. } => REFUSAL_RUNG_BUDGET,
        }
    }
}

impl fmt::Display for BudgetRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EstimateExceedsEnvelope(inner) => write!(
                f,
                "{}: lineage={} estimate={:?} remaining_wall={:?} envelope={:?}: {}",
                inner.code,
                inner.lineage,
                inner.estimate,
                inner.remaining_wall,
                inner.envelope,
                inner.detail
            ),
            Self::ThreadGrantExceedsCap { requested, cap } => write!(
                f,
                "{REFUSAL_RUNG_BUDGET}: requested cores={requested} exceeds RULE 1.1 cap={cap}"
            ),
        }
    }
}

impl std::error::Error for BudgetRefusal {}

/// Which field of [`KernelBudget`] ran out at a checkpoint (triggering `NoClaim`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetExhaustion {
    Wall { used: Duration, limit: Duration },
    Steps { used: u64, limit: u64 },
    Bytes { used: u64, limit: u64 },
}

impl fmt::Display for BudgetExhaustion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wall { used, limit } => {
                write!(f, "KernelBudget.wall exhausted ({used:?} >= {limit:?}) => NoClaim")
            }
            Self::Steps { used, limit } => {
                write!(f, "KernelBudget.steps exhausted ({used} >= {limit}) => NoClaim")
            }
            Self::Bytes { used, limit } => {
                write!(f, "KernelBudget.bytes exhausted ({used} > {limit}) => NoClaim")
            }
        }
    }
}

/// Estimate the wall, step, memory, and core cost of running `total_steps` on `n_atoms` sites
/// before starting (`§17.1`; `BD-119.06`).
pub fn estimate_cost(
    n_atoms: usize,
    total_steps: u64,
    requested_cores: u16,
    host: HostProfile,
) -> Result<CostEstimate, BudgetRefusal> {
    if requested_cores == 0 || requested_cores > RULE_1_1.cores {
        return Err(BudgetRefusal::ThreadGrantExceedsCap {
            requested: requested_cores,
            cap: RULE_1_1.cores,
        });
    }
    let effective_cores = requested_cores.min(host.max_cores.min(RULE_1_1.cores));
    let scale = (f64::from(RULE_1_1.cores) / f64::from(effective_cores.max(1))).max(1.0);
    let est_ns = (n_atoms as f64) * (total_steps as f64) * host.ns_per_atom_step * scale;
    let wall = if !est_ns.is_finite() || est_ns < 0.0 || est_ns >= (u64::MAX as f64) {
        Duration::from_secs(u64::MAX)
    } else {
        Duration::from_nanos(est_ns.ceil() as u64)
    };
    let bytes = host
        .base_bytes
        .saturating_add((n_atoms as u64).saturating_mul(host.bytes_per_atom));
    Ok(CostEstimate {
        wall,
        steps: total_steps,
        bytes,
        cores: effective_cores,
    })
}

/// Cumulative charge record for one [`LineageId`]; never resets across retries or resumes (§46.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageAccount {
    pub envelope: Envelope,
    pub total_wall: Duration,
    pub total_steps: u64,
    pub peak_bytes: u64,
    pub attempts: Vec<AttemptCharge>,
}

impl LineageAccount {
    /// Remaining wall-clock budget for this lineage (never negative).
    #[must_use]
    pub fn remaining_wall(&self) -> Duration {
        self.envelope.remaining_wall(self.total_wall)
    }
}

/// Lineage ledger enforcing RULE 1.1 envelopes, pre-run `estimate_cost` admission, and cumulative
/// retry/resume charging (`BD-119.06`; `BD-030`).
#[derive(Debug, Default, Clone)]
pub struct LineageLedger {
    accounts: BTreeMap<LineageId, LineageAccount>,
}

impl LineageLedger {
    /// Create a fresh empty ledger.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Ensure `lineage` exists with envelope tightened by `RULE_1_1`.
    pub fn register(&mut self, lineage: LineageId, envelope: Envelope) -> &LineageAccount {
        let clamped = envelope.meet(RULE_1_1);
        self.accounts.entry(lineage).or_insert(LineageAccount {
            envelope: clamped,
            total_wall: Duration::ZERO,
            total_steps: 0,
            peak_bytes: 0,
            attempts: Vec::new(),
        })
    }

    /// Inspect a lineage's cumulative charges.
    #[must_use]
    pub fn account(&self, lineage: LineageId) -> Option<&LineageAccount> {
        self.accounts.get(&lineage)
    }

    /// Run pre-execution admission check against the remaining lineage envelope, returning a
    /// tightly bounded [`KernelBudget`] if admitted or [`BudgetRefusal`] (`FCHEM-RUNG-BUDGET`) if
    /// the estimate exceeds remaining wall, memory, or cores (`<= 8`).
    pub fn admit_run(
        &mut self,
        lineage: LineageId,
        envelope: Envelope,
        estimate: CostEstimate,
    ) -> Result<KernelBudget, BudgetRefusal> {
        if estimate.cores == 0 || estimate.cores > RULE_1_1.cores {
            return Err(BudgetRefusal::ThreadGrantExceedsCap {
                requested: estimate.cores,
                cap: RULE_1_1.cores,
            });
        }
        let acc = self.register(lineage, envelope);
        let eff_env = acc.envelope;
        let rem_wall = acc.remaining_wall();
        if estimate.cores > eff_env.cores {
            return Err(BudgetRefusal::ThreadGrantExceedsCap {
                requested: estimate.cores,
                cap: eff_env.cores,
            });
        }
        if estimate.bytes > eff_env.mem_bytes {
            return Err(BudgetRefusal::EstimateExceedsEnvelope(Box::new(
                EstimateRefusalDetail {
                    code: REFUSAL_RUNG_BUDGET,
                    lineage: lineage.to_b3(),
                    estimate,
                    remaining_wall: rem_wall,
                    envelope: eff_env,
                    detail: format!(
                        "estimated bytes {} exceeds envelope.mem_bytes {}",
                        estimate.bytes, eff_env.mem_bytes
                    ),
                },
            )));
        }
        if estimate.wall > rem_wall {
            return Err(BudgetRefusal::EstimateExceedsEnvelope(Box::new(
                EstimateRefusalDetail {
                    code: REFUSAL_RUNG_BUDGET,
                    lineage: lineage.to_b3(),
                    estimate,
                    remaining_wall: rem_wall,
                    envelope: eff_env,
                    detail: format!(
                        "estimated wall {:?} exceeds remaining lineage wall {:?}",
                        estimate.wall, rem_wall
                    ),
                },
            )));
        }
        Ok(KernelBudget {
            wall: rem_wall,
            steps: estimate.steps,
            bytes: eff_env.mem_bytes,
        })
    }

    /// Charge a completed, failed, retried, or resumed attempt cumulatively to `lineage`.
    /// Never resets prior charges.
    pub fn charge_attempt(&mut self, lineage: LineageId, envelope: Envelope, charge: AttemptCharge) {
        let clamped = envelope.meet(RULE_1_1);
        let acc = self.accounts.entry(lineage).or_insert(LineageAccount {
            envelope: clamped,
            total_wall: Duration::ZERO,
            total_steps: 0,
            peak_bytes: 0,
            attempts: Vec::new(),
        });
        acc.total_wall = acc.total_wall.saturating_add(charge.wall);
        acc.total_steps = acc.total_steps.saturating_add(charge.steps);
        acc.peak_bytes = acc.peak_bytes.max(charge.bytes);
        acc.attempts.push(charge);
    }
}

/// Check `KernelBudget { wall, steps, bytes }` at a checkpoint; returns `Err(BudgetExhaustion)`
/// (`=> NoClaim`) whenever any budget dimension is exhausted.
pub fn check_kernel_budget(
    budget: KernelBudget,
    used_wall: Duration,
    used_steps: u64,
    used_bytes: u64,
) -> Result<(), BudgetExhaustion> {
    if used_wall >= budget.wall && budget.wall != Duration::MAX {
        return Err(BudgetExhaustion::Wall {
            used: used_wall,
            limit: budget.wall,
        });
    }
    if used_steps >= budget.steps {
        return Err(BudgetExhaustion::Steps {
            used: used_steps,
            limit: budget.steps,
        });
    }
    if used_bytes > budget.bytes {
        return Err(BudgetExhaustion::Bytes {
            used: used_bytes,
            limit: budget.bytes,
        });
    }
    Ok(())
}

//! The §46.8 objects: `ExecutionAttempt`, `ExecutionGroupId`, `ResumableStudy` and `Campaign` (ADR-102; R3X review
//! AR03; BD-602.05).
//!
//! RULE 1.1 is machine law (§46.1) and nothing here relaxes it. Under OPEN-OWN-02's fail-closed default (binding, no
//! chains): a lineage's elapsed wall stays ≤ 3600 s; a `ResumableStudy` resumes only within its lineage's remaining
//! envelope; a `Campaign` exists only as a dry run whose [`Campaign::dry_run`] returns a feasibility report, and
//! [`Campaign::execute`] refuses `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with that report attached.
//! `FCHEM-SUB-CAMPAIGN-BUDGET` belongs to the post-ruling arm and is not emitted here. `study.estimate` is a gym verb
//! (M1); at M0 the report comes from this module, which the verb will wrap (BD-602.05 [U] default).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::currency::allocator::{Allocator, AttemptKind, AttemptLease, Share};
use crate::currency::{CampaignEvent, ClockPrecision};
use crate::envelope::{ContentHash, Envelope, LineageId, RULE_1_1};
use crate::error::{FchemError, Refusal, RefusalCode, ResourceError};

/// §29.6's cause for `FCHEM-SUB-CAMPAIGN-UNAPPROVED`, verbatim.
pub const CAMPAIGN_UNAPPROVED_CAUSE: &str = "a chained campaign before OPEN-OWN-02 admits one";

/// One actual attempt of one item or batch: always under the per-attempt RULE 1.1 envelope, whatever the owner
/// rules (≤ 16 GiB charged, ≤ 8 cores of entitlement, ≤ 3600 s).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionAttempt {
    /// The lineage charged.
    pub lineage: LineageId,
    /// The group that owns its OS boundary and resident state.
    pub group: ExecutionGroupId,
    envelope: Envelope,
}

impl ExecutionAttempt {
    /// An attempt asking for `requested`; its envelope is `requested ∧ RULE_1_1` and nothing can widen it.
    #[must_use]
    pub fn new(lineage: LineageId, group: ExecutionGroupId, requested: Envelope) -> Self {
        Self {
            lineage,
            group,
            envelope: requested.meet(RULE_1_1),
        }
    }

    /// The per-attempt envelope.
    #[must_use]
    pub fn envelope(&self) -> Envelope {
        self.envelope
    }
}

/// The OS boundary and resident-state owner across a lineage's attempt leases (§46.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExecutionGroupId(pub ContentHash);

/// A group bound to its lineage's budget. A restart or a warm cache reopens the same lineage and never creates a
/// new budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionGroup {
    /// Id.
    pub id: ExecutionGroupId,
    /// The lineage its charges and live reservations count against.
    pub lineage: LineageId,
}

impl ExecutionGroup {
    /// Opens the group's lineage in `allocator` under `envelope` (met with RULE 1.1).
    #[must_use]
    pub fn open(
        allocator: &Allocator,
        id: ExecutionGroupId,
        lineage: LineageId,
        envelope: Envelope,
        precision: ClockPrecision,
    ) -> ExecutionGroup {
        let _ = allocator.open_lineage(lineage, envelope, precision);
        ExecutionGroup { id, lineage }
    }

    /// The group after a process restart or with a warm cache: the same lineage, the same budget. Returns whether a
    /// budget was created (always `false` for an opened group).
    #[must_use]
    pub fn restart(
        &self,
        allocator: &Allocator,
        envelope: Envelope,
        precision: ClockPrecision,
    ) -> bool {
        allocator.open_lineage(self.lineage, envelope, precision)
    }
}

/// The restart-equivalence reference a `ResumableStudy` declares with its stopping criterion, before its first
/// attempt (§46.8; beads D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RestartReference {
    /// A single uninterrupted run (small benchmarks).
    SingleRun,
    /// A checkpoint-free multi-segment run at matched tolerances (where RULE 1.1 caps a single run).
    CheckpointFreeMultiSegment,
}

/// A study whose attempts checkpoint and resume. Every attempt and resume is reserved and charged to its lineage
/// (no free retries).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumableStudy {
    lineage: LineageId,
    stopping_criterion: String,
    reference: Option<RestartReference>,
    checkpoint: Option<ContentHash>,
    attempts: u32,
}

impl ResumableStudy {
    /// A study on `lineage` with its declared scientific stopping criterion.
    #[must_use]
    pub fn new(lineage: LineageId, stopping_criterion: impl Into<String>) -> Self {
        Self {
            lineage,
            stopping_criterion: stopping_criterion.into(),
            reference: None,
            checkpoint: None,
            attempts: 0,
        }
    }

    /// Declares the restart-equivalence reference kind.
    ///
    /// # Errors
    /// `ReferenceUndeclared` once an attempt has started: the kind is declared before the first attempt.
    pub fn declare_reference(&mut self, kind: RestartReference) -> Result<(), ResourceError> {
        if self.attempts > 0 {
            return Err(ResourceError::ReferenceUndeclared);
        }
        self.reference = Some(kind);
        Ok(())
    }

    /// The declared reference kind.
    #[must_use]
    pub fn reference(&self) -> Option<RestartReference> {
        self.reference
    }

    /// The stopping criterion.
    #[must_use]
    pub fn stopping_criterion(&self) -> &str {
        &self.stopping_criterion
    }

    /// The recorded checkpoint identity (content hash of the saved state).
    #[must_use]
    pub fn checkpoint(&self) -> Option<ContentHash> {
        self.checkpoint
    }

    /// Starts the first attempt or a retry, reserved atomically against the lineage.
    ///
    /// # Errors
    /// `ReferenceUndeclared` before the reference kind is declared; the allocator's reservation refusals.
    pub fn begin_attempt(
        &mut self,
        allocator: &Allocator,
        share: Share,
    ) -> Result<AttemptLease, ResourceError> {
        if self.reference.is_none() {
            return Err(ResourceError::ReferenceUndeclared);
        }
        let kind = if self.attempts == 0 {
            AttemptKind::First
        } else {
            AttemptKind::Retry
        };
        let lease = allocator.begin_attempt(self.lineage, kind, share)?;
        self.attempts += 1;
        Ok(lease)
    }

    /// Records a checkpoint: its identity is the content hash of the saved state.
    pub fn record_checkpoint(&mut self, saved_state: &[u8]) -> ContentHash {
        let id = fs_blake3::hash_bytes(saved_state);
        self.checkpoint = Some(id);
        id
    }

    /// Resumes from `saved_state`, reserved within the lineage's remaining envelope.
    ///
    /// # Errors
    /// `FCHEM-SUB-CHECKPOINT-MISMATCH` (cause and fix) when the saved state's hash is not the recorded checkpoint
    /// identity, or no checkpoint was recorded; `ReferenceUndeclared`; the allocator's `LineageExhausted` when the
    /// resume does not fit what the lineage has left.
    pub fn resume(
        &mut self,
        allocator: &Allocator,
        saved_state: &[u8],
        share: Share,
    ) -> Result<AttemptLease, FchemError> {
        if self.reference.is_none() {
            return Err(ResourceError::ReferenceUndeclared.into());
        }
        let found = fs_blake3::hash_bytes(saved_state);
        if self.checkpoint != Some(found) {
            let recorded = self.checkpoint.map_or_else(
                || "none recorded".to_owned(),
                |h| format!("b3:{}", h.to_hex()),
            );
            return Err(Refusal {
                code: RefusalCode::CheckpointMismatch,
                reason: format!(
                    "a ResumableStudy resume whose saved-state content hash b3:{} does not match the recorded \
                     checkpoint identity {recorded}",
                    found.to_hex()
                ),
                next_actions: vec![
                    format!("resume from the saved state whose content hash is {recorded}"),
                    "or restart the study from its first attempt, charged to the same lineage".to_owned(),
                ],
            }
            .into());
        }
        let lease = allocator.begin_attempt(self.lineage, AttemptKind::Resume, share)?;
        self.attempts += 1;
        Ok(lease)
    }
}

/// A campaign's id; its budget is bound here, never to a job id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CampaignId(pub ContentHash);

/// The finite, visible aggregate budget (§46.8): CPU-hours (as CPU ticks), cost, storage, queue occupancy, lab work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CampaignBudget {
    /// CPU ticks.
    pub cpu_ticks: u64,
    /// Cost units.
    pub cost_units: u64,
    /// Storage bytes.
    pub storage_bytes: u64,
    /// Queue occupancy ticks.
    pub queue_ticks: u64,
    /// Lab work units.
    pub lab_units: u64,
}

/// The inputs of a dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignPlan {
    /// Per-attempt CPU need samples (ticks), from fixture or prior estimates (the M0 source is the caller's).
    pub per_attempt_cpu_samples: Vec<u64>,
    /// Attempts the stopping criterion is expected to need.
    pub attempts: u32,
    /// The declared scientific stopping criterion.
    pub stopping_criterion: String,
    /// What the campaign is expected to yield.
    pub expected_information: String,
}

/// A resource need as a distribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distribution {
    /// 10th percentile.
    pub p10: u64,
    /// Median.
    pub p50: u64,
    /// 90th percentile.
    pub p90: u64,
}

/// The dry-run feasibility report: never one guessed runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeasibilityReport {
    /// The campaign.
    pub campaign: CampaignId,
    /// Total CPU need (ticks), p10/p50/p90 over the per-attempt samples × attempts (nearest rank).
    pub cpu_need: Distribution,
    /// The stopping criterion.
    pub stopping_criterion: String,
    /// The expected information yield.
    pub expected_information: String,
    /// The CPU budget.
    pub cpu_budget: u64,
    /// p90 need − budget: positive is a shortfall, negative a surplus.
    pub budget_gap: i128,
}

impl FeasibilityReport {
    /// Canonical text (one `key=value` line per field), the digest's preimage.
    #[must_use]
    pub fn canonical_text(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "campaign=b3:{}", self.campaign.0.to_hex());
        let _ = writeln!(
            s,
            "cpu_need.p10={}\ncpu_need.p50={}\ncpu_need.p90={}",
            self.cpu_need.p10, self.cpu_need.p50, self.cpu_need.p90
        );
        let _ = writeln!(s, "stopping_criterion={}", self.stopping_criterion);
        let _ = writeln!(s, "expected_information={}", self.expected_information);
        let _ = writeln!(
            s,
            "cpu_budget={}\nbudget_gap={}",
            self.cpu_budget, self.budget_gap
        );
        s
    }

    /// BLAKE3 of [`FeasibilityReport::canonical_text`].
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        fs_blake3::hash_bytes(self.canonical_text().as_bytes())
    }
}

/// An executed campaign's refusal with its dry-run report attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignRefusal {
    /// `FCHEM-SUB-CAMPAIGN-UNAPPROVED`, its cause and its fix.
    pub refusal: Refusal,
    /// The report the fix names (boxed: the refusal travels in a `Result`).
    pub report: Box<FeasibilityReport>,
}

/// A campaign: a `ResumableStudy` or a set of studies under one finite aggregate budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campaign {
    /// Id.
    pub id: CampaignId,
    /// Its budget.
    pub budget: CampaignBudget,
    /// Its dry-run plan.
    pub plan: CampaignPlan,
}

fn nearest_rank(sorted: &[u64], p: u64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let n = u64::try_from(sorted.len()).unwrap_or(u64::MAX);
    let rank = (p * n).div_ceil(100).max(1);
    sorted[usize::try_from(rank - 1).unwrap_or(0).min(sorted.len() - 1)]
}

impl Campaign {
    /// The dry run: the feasibility report. It runs nothing and spends nothing.
    #[must_use]
    pub fn dry_run(&self) -> FeasibilityReport {
        let mut sorted = self.plan.per_attempt_cpu_samples.clone();
        sorted.sort_unstable();
        let k = u64::from(self.plan.attempts);
        let q = |p| nearest_rank(&sorted, p).saturating_mul(k);
        let cpu_need = Distribution {
            p10: q(10),
            p50: q(50),
            p90: q(90),
        };
        FeasibilityReport {
            campaign: self.id,
            cpu_need,
            stopping_criterion: self.plan.stopping_criterion.clone(),
            expected_information: self.plan.expected_information.clone(),
            cpu_budget: self.budget.cpu_ticks,
            budget_gap: i128::from(cpu_need.p90) - i128::from(self.budget.cpu_ticks),
        }
    }

    /// Executing a campaign before OPEN-OWN-02 admits campaigns.
    ///
    /// # Errors
    /// Always `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with §29.6's cause and a fix naming OPEN-OWN-02's owner ruling and the
    /// attached dry-run report's digest (INV-CLM-12).
    pub fn execute(&self) -> Result<(), CampaignRefusal> {
        let report = self.dry_run();
        let refusal = Refusal {
            code: RefusalCode::CampaignUnapproved,
            reason: format!(
                "{CAMPAIGN_UNAPPROVED_CAUSE} (campaign b3:{})",
                self.id.0.to_hex()
            ),
            next_actions: vec![format!(
                "obtain OPEN-OWN-02's owner ruling: written approval naming this campaign, its aggregate budget and \
                 its expiry, recorded in an ADR; the dry-run feasibility report is b3:{}",
                report.digest().to_hex()
            )],
        };
        Err(CampaignRefusal {
            refusal,
            report: Box::new(report),
        })
    }
}

/// Campaign spend keyed by campaign id. Job ids, attempts and resubmissions attach to a campaign and spend from it;
/// none resets it, and there is no reset operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CampaignLedger {
    spent: BTreeMap<CampaignId, [u64; 3]>,
    jobs: BTreeMap<u64, CampaignId>,
}

impl CampaignLedger {
    /// Attaches a job id (new, or a resubmission) to `campaign`. Its spend is unchanged.
    pub fn attach(&mut self, campaign: CampaignId, job: u64) {
        self.jobs.insert(job, campaign);
        self.spent.entry(campaign).or_insert([0; 3]);
    }

    /// Spends `units` for `job`'s attempt, checkpoint or resume, charged to its campaign.
    ///
    /// # Errors
    /// `Unknown` for an unattached job; `FreeEvent` for a zero spend.
    pub fn spend(
        &mut self,
        job: u64,
        event: CampaignEvent,
        units: u64,
    ) -> Result<(), ResourceError> {
        let campaign = *self
            .jobs
            .get(&job)
            .ok_or_else(|| ResourceError::Unknown(format!("job {job} in no campaign")))?;
        if units == 0 {
            return Err(ResourceError::FreeEvent);
        }
        let e = self.spent.entry(campaign).or_insert([0; 3]);
        e[event as usize] = e[event as usize].saturating_add(units);
        Ok(())
    }

    /// Total spent by `campaign`.
    #[must_use]
    pub fn spent(&self, campaign: CampaignId) -> u64 {
        self.spent
            .get(&campaign)
            .map_or(0, |e| e.iter().copied().fold(0u64, u64::saturating_add))
    }
}

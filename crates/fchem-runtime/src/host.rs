//! `HostCapacity`: the operator/owner-approved record of qualified slots and aggregate host or fleet grants, kept
//! apart from every lineage's `ResourceContract`, and the atomic two-ledger admission (§46.7; R6X review E17;
//! BD-602.04).
//!
//! Admission checks, all before anything changes:
//! 1. false independence: jobs are charged by their **scientific job/root identity**, so fragments, retries and
//!    resumes of one root share one lineage's entitlement (≤ 8 cores), whatever job id they claim;
//! 2. the host ledger: a free job id, a known, qualified, free slot, and enough cores, memory and kernel tasks.
//!    Without recorded capacity authority the ceiling is eight cores and zero unqualified slots.
//! 3. the allocator's lineage ledger and the scheduler's slot ledger, joined under the allocator's lock
//!    ([`Allocator::request_joined`]): if the scheduler refuses after the allocator accepted, neither changes.
//!
//! The record's file is not named by the plan (`registries/host-classes.toml` and `registries/capacity.toml` are
//! BD-606's and BD-601's); records here are built in code and the tests use fixture records only (BD-602.04 [U]).
//! Using every authorized slot is a Phase M2+ TARGET; matching grants to §54.16 runner slots is BD-075's.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::currency::allocator::{Allocator, Grant, Share};
use crate::envelope::{ContentHash, LineageId, RULE_1_1};
use crate::error::ResourceError;

/// A slot on a host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SlotId(pub u32);

/// One runner slot of the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// Id.
    pub id: SlotId,
    /// Whether the slot's host class is qualified (§46.6). An unqualified slot is never used.
    pub qualified: bool,
    /// Cores the slot can hold.
    pub cores: u16,
}

/// Aggregate host or fleet grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggregateGrant {
    /// Cores across all slots.
    pub cores: u32,
    /// Memory across all slots.
    pub mem_bytes: u64,
    /// Kernel tasks across all slots.
    pub kernel_tasks: u64,
    /// Separately metered service overhead, in cores, taken off the top.
    pub service_overhead_cores: u32,
}

/// The recorded authority that admits concurrency beyond the default ceiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacityAuthority {
    /// Who approved it (operator or owner).
    pub approved_by: String,
    /// The approving record's content hash.
    pub record: ContentHash,
}

/// The host-capacity record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostCapacity {
    /// Host or fleet name.
    pub host: String,
    /// Its slots.
    pub slots: Vec<Slot>,
    /// Aggregate grants.
    pub aggregate: AggregateGrant,
    /// The recorded capacity authority; `None` keeps the default ceiling.
    pub authority: Option<CapacityAuthority>,
}

impl HostCapacity {
    /// The default ceiling without authority: ≤ 8 cores (RULE 1.1), zero unqualified slots.
    pub const DEFAULT_CEILING_CORES: u32 = RULE_1_1.cores as u32;

    /// Cores admissible at once: the aggregate less service overhead, and at most 8 without a recorded authority.
    #[must_use]
    pub fn ceiling_cores(&self) -> u32 {
        let usable = self
            .aggregate
            .cores
            .saturating_sub(self.aggregate.service_overhead_cores);
        match self.authority {
            Some(_) => usable,
            None => usable.min(Self::DEFAULT_CEILING_CORES),
        }
    }

    fn slot(&self, id: SlotId) -> Result<Slot, ResourceError> {
        let mut matches = self.slots.iter().filter(|s| s.id == id);
        let slot = matches.next().ok_or_else(|| {
            ResourceError::HostCapacityWithheld(format!("slot {} not in the record", id.0))
        })?;
        // Record order must never decide which qualification or capacity applies.
        if matches.next().is_some() {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "slot {} occurs more than once in the record",
                id.0
            )));
        }
        Ok(*slot)
    }
}

/// A job's id as the scheduler knows it (never the budget key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct JobId(pub u64);

/// A job asking for a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobRequest {
    /// The scheduler's job id.
    pub job: JobId,
    /// The scientific job/root identity: the lineage every fragment, retry and resume is charged to.
    pub root: LineageId,
    /// The slot asked for.
    pub slot: SlotId,
    /// The share asked for.
    pub share: Share,
}

/// The scheduler's slot ledger (BD-601's runner slots implement it later).
pub trait SlotLedger {
    /// Claims `slot` for `job`. The allocator holds its lock during this call. Implementations must
    /// leave the slot unchanged on refusal and must not re-enter the allocator, even via a destructor.
    ///
    /// # Errors
    /// Why the scheduler refuses.
    fn claim(&mut self, slot: SlotId, job: JobId) -> Result<(), String>;
    /// Releases `slot`.
    fn release(&mut self, slot: SlotId, job: JobId);
}

/// A slot ledger shared by host records. Each live job has one slot and each slot one job.
#[derive(Debug, Clone, Default)]
pub struct RecordSlots {
    held: BTreeMap<SlotId, JobId>,
}

impl SlotLedger for RecordSlots {
    fn claim(&mut self, slot: SlotId, job: JobId) -> Result<(), String> {
        match self.held.get(&slot) {
            Some(other) => Err(format!("slot {} held by job {}", slot.0, other.0)),
            None if self.held.values().any(|held| *held == job) => {
                Err(format!("job {} already holds a slot", job.0))
            }
            None => {
                self.held.insert(slot, job);
                Ok(())
            }
        }
    }

    fn release(&mut self, slot: SlotId, job: JobId) {
        if self.held.get(&slot) == Some(&job) {
            self.held.remove(&slot);
        }
    }
}

/// An admitted job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostAdmission {
    /// The job.
    pub job: JobId,
    /// The slot.
    pub slot: SlotId,
    /// The allocator grant charged to the root lineage.
    pub grant: Grant,
}

/// The host ledger owns each admission's release key. A snapshot cannot retire a job.
#[derive(Debug)]
pub struct HostLedger {
    capacity: HostCapacity,
    live: BTreeMap<JobId, (HostAdmission, Arc<()>)>,
}

impl HostLedger {
    /// A ledger over `capacity` with nothing admitted.
    #[must_use]
    pub fn new(capacity: HostCapacity) -> HostLedger {
        HostLedger {
            capacity,
            live: BTreeMap::new(),
        }
    }

    /// The record.
    #[must_use]
    pub fn capacity(&self) -> &HostCapacity {
        &self.capacity
    }

    /// Admitted jobs.
    #[must_use]
    pub fn live(&self) -> Vec<HostAdmission> {
        self.live.values().map(|(a, _)| *a).collect()
    }

    /// Cores held by admitted jobs.
    #[must_use]
    pub fn held_cores(&self) -> u32 {
        self.live
            .values()
            .map(|(a, _)| u32::from(a.grant.share.cores))
            .sum()
    }

    // Check the requested reservation before the scheduler sees it. Live jobs use their actual
    // grants. The host record budgets the runnable and I/O threads declared by Share. Only the
    // execution boundary can enforce a limit on all OS tasks, including undeclared helpers.
    fn check_aggregate(&self, requested: Share) -> Result<(), ResourceError> {
        let aggregate = self.capacity.aggregate;
        let mut memory = 0_u128;
        let mut tasks = 0_u128;
        for share in self
            .live
            .values()
            .map(|(a, _)| a.grant.share)
            .chain(std::iter::once(requested))
        {
            memory += u128::from(share.mem_bytes);
            tasks += u128::from(share.runnable_threads) + u128::from(share.io_threads);
        }
        if memory > u128::from(aggregate.mem_bytes) {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "host memory would reach {memory} bytes, limit {}",
                aggregate.mem_bytes
            )));
        }
        if tasks > u128::from(aggregate.kernel_tasks) {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "declared threads would reach {tasks} kernel tasks, limit {}",
                aggregate.kernel_tasks
            )));
        }
        Ok(())
    }

    /// Admits `job` against both ledgers atomically. The root lineage must be open in `allocator`.
    ///
    /// # Errors
    /// `FalseIndependence` when a live job of the same root would push the root past one lineage's entitlement;
    /// `HostCapacityWithheld` for a live job id, an unknown, unqualified or busy slot or an exceeded host
    /// core, memory or kernel task budget; the allocator's
    /// `OverGrant`/`Unknown`; `SchedulerJoinFailed` when the scheduler refuses. Nothing changes on error.
    pub fn admit(
        &mut self,
        allocator: &Allocator,
        scheduler: &mut dyn SlotLedger,
        job: &JobRequest,
    ) -> Result<HostAdmission, ResourceError> {
        let root_held: u32 = self
            .live
            .values()
            .filter(|(a, _)| a.grant.lineage == job.root)
            .map(|(a, _)| u32::from(a.grant.share.cores))
            .sum();
        if root_held > 0 && root_held + u32::from(job.share.cores) > u32::from(RULE_1_1.cores) {
            return Err(ResourceError::FalseIndependence {
                root: job.root.0.to_hex(),
            });
        }
        if self.live.contains_key(&job.job) {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "job {} is already admitted",
                job.job.0
            )));
        }
        let slot = self.capacity.slot(job.slot)?;
        if !slot.qualified {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "slot {} is unqualified (zero unqualified slots)",
                slot.id.0
            )));
        }
        if self.live.values().any(|(a, _)| a.slot == job.slot) {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "slot {} already holds a job",
                slot.id.0
            )));
        }
        if job.share.cores > slot.cores {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "slot {} holds {} cores, {} asked",
                slot.id.0, slot.cores, job.share.cores
            )));
        }
        let ceiling = self.capacity.ceiling_cores();
        if u32::from(job.share.cores) > ceiling.saturating_sub(self.held_cores()) {
            return Err(ResourceError::HostCapacityWithheld(format!(
                "host ceiling {ceiling} cores ({}): {} held, {} asked",
                if self.capacity.authority.is_some() {
                    "recorded authority"
                } else {
                    "no recorded capacity authority"
                },
                self.held_cores(),
                job.share.cores
            )));
        }
        self.check_aggregate(job.share)?;
        let key = Arc::new(());
        let grant = allocator.request_with_owner(
            job.root,
            None,
            job.share,
            Some(Arc::clone(&key)),
            |_| scheduler.claim(job.slot, job.job),
        )?;
        let admission = HostAdmission {
            job: job.job,
            slot: job.slot,
            grant,
        };
        self.live.insert(job.job, (admission, key));
        Ok(admission)
    }

    /// Retires a job from both ledgers. A different allocator cannot release the slot,
    /// even if it issued an identical grant number to the same root. A busy job remains
    /// live in both ledgers. Retry retirement once all its worker pools have joined.
    pub fn retire(&mut self, allocator: &Allocator, scheduler: &mut dyn SlotLedger, job: JobId) {
        if let Some((a, key)) = self.live.get(&job)
            && allocator.release_with_owner(&a.grant, Some(key))
        {
            scheduler.release(a.slot, a.job);
            self.live.remove(&job);
        }
    }
}

//! The one allocator (§46.7; ADR-101; BD-602.02, BD-602.03): every pool requests its share here, nested
//! reservations compose by `meet`, a retry's budget is reserved atomically before it starts, failed attempts stay
//! charged, and pools size their execution threads to their grant.
//!
//! Rules:
//! - A request above RULE 1.1's 8 cores, or for more runnable threads than its own cores, is refused with a typed
//!   [`ResourceError::OverGrant`]; §29.6 has no SUB code for it, so no `FCHEM-*` string is emitted (BD-602.02 [U]).
//! - A top-level grant draws from the lineage's entitlement (≤ 8 cores at once); a nested grant is `meet(parent,
//!   request)` and draws from its parent's free cores, never from the lineage again.
//! - [`Allocator::begin_attempt`] checks the lineage's remaining wall (cap − charged − open reservations) and the
//!   entitlement and records the reservation under one lock; nothing runs without it.
//! - [`Allocator::finish_attempt`] charges the attempt whatever its outcome: the observed interval exactly (an
//!   overrun past the reservation is kept and reported, never clipped), or, when the end is unknown, the full
//!   reserved span tagged estimated (E15). CPU and memory not observed are charged conservatively.
//!
//! It is served in-process at M0; `fchemd` serves it once BD-109 lands.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::accounting::{CpuSample, Interval, WallBasis, union_measure};
use super::measure::{MonotonicClock, TickClock};
use super::{
    CampaignEvent, ClockPrecision, Currency, Enforcement, PartitionMap, ResourceContract, Source,
    StorageSink, map_partitions,
};
use crate::envelope::{Envelope, LineageId, RULE_1_1};
use crate::error::ResourceError;

/// A share of the currencies a pool, run or attempt requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Share {
    /// CPU entitlement.
    pub cores: u16,
    /// Runnable execution threads (≤ cores).
    pub runnable_threads: u16,
    /// Threads expected to block on I/O (may exceed the cores; entitlement still bounds them).
    pub io_threads: u16,
    /// Memory.
    pub mem_bytes: u64,
    /// Wall, in ticks of the lineage's precision.
    pub wall_ticks: u64,
}

impl Share {
    /// The share an envelope describes: runnable threads equal to its cores, at `precision`.
    #[must_use]
    pub fn of_envelope(env: Envelope, precision: ClockPrecision) -> Share {
        Share {
            cores: env.cores,
            runnable_threads: env.cores,
            io_threads: 0,
            mem_bytes: env.mem_bytes,
            wall_ticks: precision.ticks_floor(env.wall),
        }
    }

    /// The tighter of two shares, field by field (nesting never loosens).
    #[must_use]
    pub fn meet(self, other: Share) -> Share {
        Share {
            cores: self.cores.min(other.cores),
            runnable_threads: self.runnable_threads.min(other.runnable_threads),
            io_threads: self.io_threads.min(other.io_threads),
            mem_bytes: self.mem_bytes.min(other.mem_bytes),
            wall_ticks: self.wall_ticks.min(other.wall_ticks),
        }
    }

    /// The share as an envelope at `precision`.
    #[must_use]
    pub fn envelope(self, precision: ClockPrecision) -> Envelope {
        Envelope {
            mem_bytes: self.mem_bytes,
            cores: self.cores,
            wall: precision.duration(self.wall_ticks),
        }
    }
}

/// A grant's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GrantId(pub u64);

/// A granted share. The public id is local to the issuing allocator. Even
/// grants with identical public fields are not interchangeable across ledgers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Grant {
    /// Id.
    pub id: GrantId,
    /// The lineage charged.
    pub lineage: LineageId,
    /// The parent grant, for a nested reservation.
    pub parent: Option<GrantId>,
    /// The effective share (`meet` of the request and every ancestor).
    pub share: Share,
    issuance: u64,
}

impl std::fmt::Debug for Grant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Keep the process-local identity out of reproducible diagnostics.
        f.debug_struct("Grant")
            .field("id", &self.id)
            .field("lineage", &self.lineage)
            .field("parent", &self.parent)
            .field("share", &self.share)
            .finish()
    }
}

// One identity per issuance, including across allocators. Binding just the
// allocator would let a caller retarget a grant by editing its public id.
fn next_issuance() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    // A compare-and-swap loop rather than `fetch_update`, which this toolchain deprecates: the
    // counter never wraps, so an exhausted space panics instead of reusing an identity.
    let mut current = NEXT.load(Ordering::Relaxed);
    loop {
        let next = current.checked_add(1).expect("grant identity space exhausted");
        match NEXT.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return current,
            Err(seen) => current = seen,
        }
    }
}

/// What an attempt is in its lineage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttemptKind {
    /// The first attempt of a run.
    First,
    /// A retry after a failed or cancelled attempt.
    Retry,
    /// A resume from a checkpoint.
    Resume,
}

impl AttemptKind {
    /// Stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            AttemptKind::First => "first",
            AttemptKind::Retry => "retry",
            AttemptKind::Resume => "resume",
        }
    }
}

/// An attempt's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AttemptId(pub u64);

/// A reservation held by a started attempt. Finishing it is the only way to settle it.
#[derive(Debug, PartialEq, Eq)]
pub struct AttemptLease {
    /// Id.
    pub id: AttemptId,
    /// The lineage charged.
    pub lineage: LineageId,
    /// First, retry or resume.
    pub kind: AttemptKind,
    /// The reserved share.
    pub reserved: Share,
    /// The grant holding its cores.
    pub grant: GrantId,
    /// Start, in ticks of the lineage clock.
    pub start_tick: u64,
    // A numeric grant id is local to one allocator. Only this lease holds the matching key.
    key: Arc<()>,
}

/// How an attempt ended. Every outcome is charged identically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttemptOutcome {
    /// It returned a value.
    Completed,
    /// It failed (panicked, or the caller judged its value a failure).
    Failed,
    /// It was cancelled (deadline, budget, region).
    Cancelled,
    /// A typed refusal.
    Refused,
}

impl AttemptOutcome {
    /// Stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            AttemptOutcome::Completed => "completed",
            AttemptOutcome::Failed => "failed",
            AttemptOutcome::Cancelled => "cancelled",
            AttemptOutcome::Refused => "refused",
        }
    }
}

/// What the caller observed when an attempt ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttemptReport {
    /// The outcome.
    pub outcome: AttemptOutcome,
    /// Whether the end was observed (`false`: the reservation's outcome is unknown and its full span is charged).
    pub ended: bool,
    /// Observed user and system CPU ticks and their source; `None` charges cores × interval, estimated.
    pub cpu: Option<(u64, u64, Source)>,
    /// The group memory peak as a boundary or sampler reported it; `None` charges the reservation, estimated.
    pub group_memory: Option<(u64, Source)>,
    /// Diagnostic peak RSS (recorded, never charged).
    pub rss_peak_diag: Option<u64>,
    /// Processes the attempt ran.
    pub processes: u32,
}

impl AttemptReport {
    /// An observed end with nothing measured: CPU and memory charged conservatively.
    #[must_use]
    pub fn ended(outcome: AttemptOutcome) -> AttemptReport {
        AttemptReport {
            outcome,
            ended: true,
            cpu: None,
            group_memory: None,
            rss_peak_diag: None,
            processes: 1,
        }
    }

    /// An unknown end: the reservation is unresolved.
    #[must_use]
    pub fn unresolved() -> AttemptReport {
        AttemptReport {
            ended: false,
            ..AttemptReport::ended(AttemptOutcome::Failed)
        }
    }
}

/// The accounting written to the lineage for one attempt (§46.3 row 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttemptRecord {
    /// Id.
    pub id: AttemptId,
    /// The lineage.
    pub lineage: LineageId,
    /// First, retry or resume.
    pub kind: AttemptKind,
    /// Outcome.
    pub outcome: AttemptOutcome,
    /// The charged wall interval.
    pub interval: Interval,
    /// Observed or unresolved.
    pub basis: WallBasis,
    /// Ticks past the reservation, kept in the charge (an explicit breach).
    pub overrun_ticks: Option<u64>,
    /// CPU ticks charged.
    pub cpu_ticks: u64,
    /// The CPU figure is the conservative estimate.
    pub cpu_estimated: bool,
    /// CPU entitlement held.
    pub cores: u16,
    /// Charged memory (the group peak, or the reservation when unobserved).
    pub charged_memory: u64,
    /// The memory figure is the conservative estimate.
    pub memory_estimated: bool,
    /// Diagnostic RSS peak.
    pub rss_peak_diag: Option<u64>,
    /// Processes.
    pub processes: u32,
    /// The enforcing mechanism: cooperative in-process (a host boundary is never claimed here).
    pub mechanism: Enforcement,
}

impl AttemptRecord {
    /// The record as a JSON object (log field `attempt`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let opt = |v: Option<u64>| v.map_or_else(|| "null".to_owned(), |n| n.to_string());
        format!(
            "{{\"id\":{},\"kind\":\"{}\",\"outcome\":\"{}\",\"interval\":[{},{}],\"basis\":\"{:?}\",\"overrun_ticks\":{},\"cpu_ticks\":{},\"cpu_estimated\":{},\"cores\":{},\"charged_memory\":{},\"memory_estimated\":{},\"rss_peak_diag\":{},\"processes\":{},\"mechanism\":\"{}\"}}",
            self.id.0,
            self.kind.name(),
            self.outcome.name(),
            self.interval.start,
            self.interval.end,
            self.basis,
            opt(self.overrun_ticks),
            self.cpu_ticks,
            self.cpu_estimated,
            self.cores,
            self.charged_memory,
            self.memory_estimated,
            opt(self.rss_peak_diag),
            self.processes,
            self.mechanism.name()
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GrantState {
    Live,
    // No new admissions. A join may release threads, but the reservation
    // must remain held while the finishing thread samples the clock.
    Sampling,
    // A late join extends this entry in the append-only attempts log.
    Retiring(Option<usize>),
}

#[derive(Debug)]
struct GrantRec {
    grant: Grant,
    // Snapshots expose the grant but never the private key for a host job or attempt.
    owner: Option<Arc<()>>,
    children: BTreeSet<GrantId>,
    active_threads: u16,
    state: GrantState,
}

#[derive(Debug)]
struct OpenAttempt {
    grant: Grant,
    kind: AttemptKind,
    started_at: Duration,
}

#[derive(Debug)]
struct Account {
    contract: ResourceContract,
    grants: BTreeMap<GrantId, GrantRec>,
    open: BTreeMap<AttemptId, OpenAttempt>,
    attempts: Vec<AttemptRecord>,
    // A clock read can be delayed while another attempt starts or ends.
    // Track real readings, never the future end of a reservation.
    latest_read: Duration,
}

impl Account {
    // A new admission changes the first count. Settlement or a recorded
    // gap changes the second, even if the number still open is unchanged.
    fn activity(&self) -> (usize, usize) {
        (self.open.len(), self.contract.wall().entries().len())
    }

    fn reserved_open_ticks(&self) -> u64 {
        self.open.values().fold(0u64, |a, attempt| {
            a.saturating_add(attempt.grant.share.wall_ticks)
        })
    }

    fn remaining_wall(&self) -> u64 {
        self.contract
            .wall_cap_ticks()
            .saturating_sub(self.contract.wall().charged_ticks())
            .saturating_sub(self.reserved_open_ticks())
    }

    // Child reservations and running parent threads spend the same entitlement.
    // Count immediate children only. Each one already includes its own descendants.
    fn available(&self, rec: &GrantRec) -> (u16, u16) {
        let mut cores = rec.grant.share.cores.saturating_sub(rec.active_threads);
        let mut threads = rec
            .grant
            .share
            .runnable_threads
            .saturating_sub(rec.active_threads);
        for child in rec.children.iter().filter_map(|id| self.grants.get(id)) {
            cores = cores.saturating_sub(child.grant.share.cores);
            threads = threads.saturating_sub(child.grant.share.runnable_threads);
        }
        (cores, threads.min(cores))
    }

    fn live(&self, grant: &Grant) -> Result<&GrantRec, ResourceError> {
        self.grants
            .get(&grant.id)
            .filter(|rec| rec.state == GrantState::Live && rec.grant == *grant)
            .ok_or_else(|| ResourceError::Unknown(format!("grant {}", grant.id.0)))
    }

    fn subtree(&self, root: GrantId) -> Vec<GrantId> {
        let mut ids = vec![root];
        let mut i = 0;
        while i < ids.len() {
            if let Some(rec) = self.grants.get(&ids[i]) {
                ids.extend(rec.children.iter().copied());
            }
            i += 1;
        }
        ids
    }

    fn busy(&self, ids: &[GrantId]) -> bool {
        ids.iter()
            .any(|id| self.grants.get(id).is_some_and(|r| r.active_threads != 0))
    }

    fn begin_settlement(
        &mut self,
        lease: &AttemptLease,
    ) -> Result<(Vec<GrantId>, bool), ResourceError> {
        let held = self.open.get(&lease.id).is_some_and(|open| {
            open.grant.id == lease.grant
                && open.grant.share == lease.reserved
                && self.contract.precision().ticks_floor(open.started_at) == lease.start_tick
                && open.kind == lease.kind
                && self
                    .grants
                    .get(&lease.grant)
                    .and_then(|rec| rec.owner.as_ref())
                    .is_some_and(|owner| Arc::ptr_eq(owner, &lease.key))
        });
        if !held {
            return Err(ResourceError::Unknown(format!("attempt {}", lease.id.0)));
        }
        let ids = self.subtree(lease.grant);
        let busy = self.busy(&ids);
        for id in &ids {
            if let Some(rec) = self.grants.get_mut(id) {
                rec.state = GrantState::Sampling;
            }
        }
        Ok((ids, busy))
    }

    // Close admission on the whole tree before returning any cores. A running
    // worker can request release itself, so never wait under the ledger lock.
    fn retire(&mut self, ids: Vec<GrantId>, settlement: Option<usize>) {
        for id in ids.into_iter().rev() {
            if let Some(rec) = self.grants.get_mut(&id) {
                rec.state = GrantState::Retiring(settlement);
            }
            self.drain(id);
        }
    }

    fn extend_unresolved(&mut self, index: usize, elapsed: std::time::Duration) {
        self.latest_read = self.latest_read.max(elapsed);
        let Some(record) = self.attempts.get_mut(index) else {
            return;
        };
        let end = self.contract.precision().ticks_ceil(elapsed);
        let tail = Interval::new(record.interval.end, end);
        if !tail.is_empty() {
            // Concurrent workers may join at different times. Charge only the
            // still-unrecorded suffix so even the summed CPU estimate is unique.
            self.contract.record_wall(tail, WallBasis::Unresolved);
            self.contract.estimate_cpu(record.cores, tail);
            record.interval.end = end;
            let extra_cpu = u64::from(record.cores).saturating_mul(tail.len());
            record.cpu_ticks = record.cpu_ticks.saturating_add(extra_cpu);
            record.cpu_estimated = true;
            record.overrun_ticks =
                Some(record.overrun_ticks.unwrap_or(0).saturating_add(tail.len()));
        }
    }

    fn drain(&mut self, mut id: GrantId) {
        while self.grants.get(&id).is_some_and(|rec| {
            matches!(rec.state, GrantState::Retiring(_))
                && rec.active_threads == 0
                && rec.children.is_empty()
        }) {
            let Some(rec) = self.grants.remove(&id) else {
                break;
            };
            let Some(parent) = rec.grant.parent else {
                if matches!(rec.state, GrantState::Retiring(Some(_))) {
                    self.contract.process_exited();
                }
                self.contract.release_cores(rec.grant.share.cores);
                break;
            };
            if let Some(p) = self.grants.get_mut(&parent) {
                p.children.remove(&id);
            }
            id = parent;
        }
    }
}

#[derive(Debug, Default)]
struct State {
    next: u64,
    lineages: BTreeMap<LineageId, Account>,
}

impl State {
    fn next_id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    fn account(&mut self, lineage: LineageId) -> Result<&mut Account, ResourceError> {
        self.lineages
            .get_mut(&lineage)
            .ok_or_else(|| ResourceError::Unknown(format!("lineage b3:{}", lineage.0.to_hex())))
    }

    /// Validates `share` under `parent` (or the lineage) and returns the effective share; changes nothing.
    fn check(
        &mut self,
        lineage: LineageId,
        parent: Option<GrantId>,
        share: Share,
    ) -> Result<Share, ResourceError> {
        let cap = RULE_1_1.cores;
        if share.cores == 0 || share.cores > cap {
            return Err(ResourceError::OverGrant {
                currency: Currency::CpuEntitlement,
                requested: u64::from(share.cores),
                available: u64::from(cap),
            });
        }
        let account = self.account(lineage)?;
        let caps = account.contract.caps();
        let (outer, free, threads) = match parent {
            None => {
                let lineage_share = Share {
                    cores: caps.cores,
                    runnable_threads: caps.cores,
                    io_threads: u16::MAX,
                    mem_bytes: caps.mem_bytes,
                    wall_ticks: account.contract.wall_cap_ticks(),
                };
                let held: u16 = account
                    .grants
                    .values()
                    .filter(|g| g.grant.parent.is_none())
                    .map(|g| g.grant.share.cores)
                    .sum();
                (lineage_share, caps.cores.saturating_sub(held), caps.cores)
            }
            Some(p) => {
                let rec = account
                    .grants
                    .get(&p)
                    .filter(|rec| rec.state == GrantState::Live)
                    .ok_or_else(|| ResourceError::Unknown(format!("grant {}", p.0)))?;
                let (cores, threads) = account.available(rec);
                (rec.grant.share, cores, threads)
            }
        };
        // A pool sizes its execution threads to its own grant: more runnable threads than the cores it asks for is
        // refused, never clamped. Nesting itself composes by `meet` (the tighter wins on every field), so the
        // effective share keeps runnable threads ≤ cores by induction.
        if share.runnable_threads > share.cores {
            return Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: u64::from(share.runnable_threads),
                available: u64::from(share.cores),
            });
        }
        let effective = share.meet(outer);
        if effective.cores > free {
            return Err(ResourceError::OverGrant {
                currency: Currency::CpuEntitlement,
                requested: u64::from(effective.cores),
                available: u64::from(free),
            });
        }
        if effective.runnable_threads > threads {
            return Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: u64::from(effective.runnable_threads),
                available: u64::from(threads),
            });
        }
        Ok(effective)
    }

    fn commit(
        &mut self,
        lineage: LineageId,
        parent: Option<GrantId>,
        effective: Share,
        owner: Option<Arc<()>>,
    ) -> Grant {
        let id = GrantId(self.next_id());
        let grant = Grant {
            id,
            lineage,
            parent,
            share: effective,
            issuance: next_issuance(),
        };
        if let Ok(account) = self.account(lineage) {
            match parent {
                None => {
                    let _ = account.contract.acquire_cores(effective.cores);
                }
                Some(p) => {
                    if let Some(rec) = account.grants.get_mut(&p) {
                        rec.children.insert(id);
                    }
                }
            }
            account.grants.insert(
                id,
                GrantRec {
                    grant,
                    owner,
                    children: BTreeSet::new(),
                    active_threads: 0,
                    state: GrantState::Live,
                },
            );
        }
        grant
    }
}

/// The one allocator. Clones share one ledger and one lineage-wide clock.
#[derive(Debug, Clone)]
pub struct Allocator {
    state: Arc<Mutex<State>>,
    clock: Arc<dyn TickClock>,
}

impl Default for Allocator {
    fn default() -> Self {
        Allocator::new()
    }
}

impl Allocator {
    /// An allocator on the monotonic clock.
    #[must_use]
    pub fn new() -> Allocator {
        Allocator::with_clock(Arc::new(MonotonicClock::start()))
    }

    /// An allocator on `clock` (a scaled clock in fixtures).
    #[must_use]
    pub fn with_clock(clock: Arc<dyn TickClock>) -> Allocator {
        Allocator {
            state: Arc::new(Mutex::new(State::default())),
            clock,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens `lineage`'s contract under `envelope` (met with RULE 1.1). Re-opening an existing lineage changes
    /// nothing, so a restart or warm cache never creates a new budget. Returns whether it was created.
    pub fn open_lineage(
        &self,
        lineage: LineageId,
        envelope: Envelope,
        precision: ClockPrecision,
    ) -> bool {
        let mut s = self.lock();
        if s.lineages.contains_key(&lineage) {
            return false;
        }
        s.lineages.insert(
            lineage,
            Account {
                contract: ResourceContract::new(lineage, envelope, precision),
                grants: BTreeMap::new(),
                open: BTreeMap::new(),
                attempts: Vec::new(),
                latest_read: Duration::ZERO,
            },
        );
        true
    }

    /// The lineage clock now, in ticks of `lineage`'s precision (rounded down).
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn now_ticks(&self, lineage: LineageId) -> Result<u64, ResourceError> {
        let precision = self.lock().account(lineage)?.contract.precision();
        Ok(precision.ticks_floor(self.clock.elapsed()))
    }

    /// Requests `share` for `lineage`, nested under `parent` when given.
    ///
    /// # Errors
    /// `OverGrant` above RULE 1.1, for runnable threads above the met cores, or above the free entitlement;
    /// `Unknown` for an unopened lineage or a missing parent. Nothing changes on error.
    pub fn request(
        &self,
        lineage: LineageId,
        parent: Option<GrantId>,
        share: Share,
    ) -> Result<Grant, ResourceError> {
        self.request_joined(lineage, parent, share, |_| Ok(()))
    }

    /// [`Allocator::request`] joined with a second ledger: `join` runs under the allocator's lock after the check
    /// and before the commit, so the grant exists only if `join` accepts (the atomic two-ledger admission of
    /// §46.7 E17). `join` must not call the allocator.
    ///
    /// # Errors
    /// As [`Allocator::request`], or `SchedulerJoinFailed` when `join` refuses; nothing changes on error.
    pub fn request_joined(
        &self,
        lineage: LineageId,
        parent: Option<GrantId>,
        share: Share,
        join: impl FnOnce(&Share) -> Result<(), String>,
    ) -> Result<Grant, ResourceError> {
        self.request_with_owner(lineage, parent, share, None, join)
    }

    pub(crate) fn request_with_owner(
        &self,
        lineage: LineageId,
        parent: Option<GrantId>,
        share: Share,
        owner: Option<Arc<()>>,
        join: impl FnOnce(&Share) -> Result<(), String>,
    ) -> Result<Grant, ResourceError> {
        let mut s = self.lock();
        let effective = s.check(lineage, parent, share)?;
        join(&effective).map_err(ResourceError::SchedulerJoinFailed)?;
        Ok(s.commit(lineage, parent, effective, owner))
    }

    /// Releases a direct grant and its nested grants. Host jobs and attempts retain
    /// their cores until retirement or settlement, even if a caller has a snapshot.
    pub fn release(&self, grant: &Grant) {
        self.release_with_owner(grant, None);
    }

    pub(crate) fn release_with_owner(&self, grant: &Grant, key: Option<&Arc<()>>) -> bool {
        let mut s = self.lock();
        let Ok(account) = s.account(grant.lineage) else {
            return false;
        };
        let Ok(rec) = account.live(grant) else {
            return false;
        };
        let authorized = match (&rec.owner, key) {
            (None, None) => true,
            (Some(owner), Some(key)) => Arc::ptr_eq(owner, key),
            _ => false,
        };
        if !authorized {
            return false;
        }
        let ids = account.subtree(grant.id);
        // A live scheduler slot must stay paired with its grant. The host can
        // retry retirement after all of its workers join.
        if key.is_some() && account.busy(&ids) {
            return false;
        }
        account.retire(ids, None);
        true
    }

    /// Maps `partitions` onto the grant's runnable threads (≤ 8) and charges the partition count.
    ///
    /// # Errors
    /// As [`map_partitions`], or `Unknown` for an unopened lineage or released grant.
    pub fn map_partitions(
        &self,
        grant: &Grant,
        partitions: u32,
    ) -> Result<PartitionMap, ResourceError> {
        let mut s = self.lock();
        let account = s.account(grant.lineage)?;
        let rec = account.live(grant)?;
        let map = map_partitions(partitions, rec.grant.share.runnable_threads)?;
        account.contract.record_partitions(&map);
        Ok(map)
    }

    /// Runs a pool of `threads` runnable execution threads under `grant` (scoped OS threads, joined before return),
    /// calling `work(thread_index)` on each. Pools size their execution threads to their grant: a pool larger than
    /// the grant's available runnable threads or cores is refused before any thread starts, and a released grant is
    /// refused with `Unknown`.
    ///
    /// # Errors
    /// `OverGrant(Threads)` above the grant's available runnable threads; `Unknown` for an unopened lineage or
    /// released grant.
    pub fn run_pool(
        &self,
        grant: &Grant,
        threads: u16,
        work: impl Fn(u16) + Sync,
    ) -> Result<(), ResourceError> {
        struct PoolGuard<'a> {
            alloc: &'a Allocator,
            lineage: LineageId,
            grant: GrantId,
            threads: u16,
        }
        impl Drop for PoolGuard<'_> {
            fn drop(&mut self) {
                let mut state = self.alloc.lock();
                let settling = state
                    .lineages
                    .get(&self.lineage)
                    .and_then(|a| a.grants.get(&self.grant))
                    .and_then(|r| match r.state {
                        GrantState::Retiring(index) => index,
                        _ => None,
                    });
                let mut clock_panic = None;
                if let Some(index) = settling {
                    // TickClock is supplied by the caller and may re-enter the allocator.
                    drop(state);
                    let sample = self.alloc.sample_for_settlement();
                    state = self.alloc.lock();
                    match sample {
                        Ok(elapsed) => {
                            if let Ok(account) = state.account(self.lineage) {
                                account.extend_unresolved(index, elapsed);
                            }
                        }
                        Err(payload) => clock_panic = Some(payload),
                    }
                }
                if let Ok(account) = state.account(self.lineage) {
                    if let Some(rec) = account.grants.get_mut(&self.grant) {
                        rec.active_threads = rec.active_threads.saturating_sub(self.threads);
                    }
                    account.contract.release_threads(self.threads, 0);
                    account.drain(self.grant);
                }
                drop(state);
                // Release the workers even if the clock failed. During unwinding
                // the original panic takes precedence over a second clock panic.
                if let Some(payload) = clock_panic
                    && !std::thread::panicking()
                {
                    resume_unwind(payload);
                }
            }
        }
        {
            let mut s = self.lock();
            let account = s.account(grant.lineage)?;
            let rec = account.live(grant)?;
            let (cores, available) = account.available(rec);
            if threads > available {
                return Err(ResourceError::OverGrant {
                    currency: Currency::Threads,
                    requested: u64::from(threads),
                    available: u64::from(available),
                });
            }
            account.contract.acquire_threads(threads, 0, cores)?;
            if let Some(rec) = account.grants.get_mut(&grant.id) {
                rec.active_threads = rec.active_threads.saturating_add(threads);
            }
        }
        let _guard = PoolGuard {
            alloc: self,
            lineage: grant.lineage,
            grant: grant.id,
            threads,
        };
        std::thread::scope(|scope| {
            for t in 0..threads {
                let work = &work;
                scope.spawn(move || work(t));
            }
        });
        Ok(())
    }

    /// Reserves an attempt's share atomically before it starts: the wall against the lineage's remaining envelope
    /// (cap − charged − open reservations), memory against the cap, and its cores as a top-level grant.
    ///
    /// # Errors
    /// `LineageExhausted(ElapsedWall | ChargedMemory)` or `OverGrant`; nothing changes on error.
    pub fn begin_attempt(
        &self,
        lineage: LineageId,
        kind: AttemptKind,
        share: Share,
    ) -> Result<AttemptLease, ResourceError> {
        let before = self.lock().account(lineage)?.activity();
        let mut elapsed = self.clock.elapsed();
        let mut s = self.lock();
        if s.account(lineage)?.activity() != before {
            // Another attempt can still be open, with no finish reading
            // to reveal how long admission stalled. Refresh once, unlocked.
            drop(s);
            elapsed = elapsed.max(self.clock.elapsed());
            s = self.lock();
        }
        let account = s.account(lineage)?;
        let precision = account.contract.precision();
        // A delayed start cannot precede work already observed on this
        // lineage. Otherwise its unresolved span can vanish in the union.
        let elapsed = elapsed.max(account.latest_read);
        let start_tick = precision.ticks_floor(elapsed);
        let remaining = account.remaining_wall().min(u64::MAX - start_tick);
        if share.wall_ticks > remaining || share.wall_ticks == 0 {
            return Err(ResourceError::LineageExhausted {
                currency: Currency::ElapsedWall,
                requested: share.wall_ticks,
                remaining,
            });
        }
        let mem_cap = account.contract.caps().mem_bytes;
        if share.mem_bytes > mem_cap {
            return Err(ResourceError::LineageExhausted {
                currency: Currency::ChargedMemory,
                requested: share.mem_bytes,
                remaining: mem_cap,
            });
        }
        let effective = s.check(lineage, None, share)?;
        let key = Arc::new(());
        let grant = s.commit(lineage, None, effective, Some(Arc::clone(&key)));
        let id = AttemptId(s.next_id());
        if let Ok(account) = s.account(lineage) {
            account.latest_read = elapsed;
            account.open.insert(
                id,
                OpenAttempt {
                    grant,
                    kind,
                    started_at: elapsed,
                },
            );
            account.contract.process_started();
        }
        Ok(AttemptLease {
            id,
            lineage,
            kind,
            reserved: effective,
            grant: grant.id,
            start_tick,
            key,
        })
    }

    // A user clock may call back into the allocator, or panic. Never sample it
    // under the ledger lock or let it strand a consumed lease or a joined worker.
    fn sample_for_settlement(&self) -> std::thread::Result<Duration> {
        catch_unwind(AssertUnwindSafe(|| self.clock.elapsed()))
    }

    /// Settles an attempt and returns the charge recorded for it. A running worker
    /// contradicts a reported end, so the full reservation and any observed overrun
    /// are charged as unresolved. Its grant remains occupied through the last join.
    ///
    /// # Errors
    /// `Unknown` when the lineage or the lease is not held.
    pub fn finish_attempt(
        &self,
        lease: AttemptLease,
        report: AttemptReport,
    ) -> Result<AttemptRecord, ResourceError> {
        // Snapshot activity and close the subtree under one lock. Otherwise
        // the last worker can join between the clock sample and the busy check.
        let (ids, was_busy) = self
            .lock()
            .account(lease.lineage)?
            .begin_settlement(&lease)?;
        let sample = self.sample_for_settlement();
        let observed = sample.as_ref().ok().copied();
        let mut end = observed;
        let mut clock_panic = sample.err();
        let mut state = self.lock();
        let busy = state.account(lease.lineage)?.busy(&ids);
        if was_busy && !busy {
            // The join may be later than the first reading. Even if that
            // read failed, record a visible overrun before unwinding.
            drop(state);
            let after_join = self.sample_for_settlement();
            end = observed.max(after_join.as_ref().ok().copied());
            clock_panic = clock_panic.or_else(|| after_join.err());
            state = self.lock();
        }
        let account = state.account(lease.lineage)?;
        let record = Self::settle_attempt(account, &lease, report, was_busy, busy, observed, end);
        let index = account.attempts.len();
        account.attempts.push(record);
        account.retire(ids, busy.then_some(index));
        drop(state);
        if let Some(payload) = clock_panic
            && !std::thread::panicking()
        {
            resume_unwind(payload);
        }
        Ok(record)
    }

    // Round the *total* core time still unseen upward. For example, a
    // cutoff 1/4 tick into a tick still leaves three CPU ticks on four
    // cores. Rounding the cutoff up first would discard all three.
    fn unseen_cpu(precision: ClockPrecision, at: Duration, end: u64, cores: u16) -> u64 {
        let cores = u128::from(cores);
        let covered = at.as_nanos() * cores / u128::from(precision.tick_nanos());
        u64::try_from((u128::from(end) * cores).saturating_sub(covered)).unwrap_or(u64::MAX)
    }

    fn settle_attempt(
        account: &mut Account,
        lease: &AttemptLease,
        report: AttemptReport,
        was_busy: bool,
        busy: bool,
        observed_at: Option<Duration>,
        elapsed: Option<Duration>,
    ) -> AttemptRecord {
        let open = account.open.remove(&lease.id);
        let precision = account.contract.precision();
        let sane = |t: &Duration| {
            open.as_ref()
                .is_some_and(|attempt| *t >= attempt.started_at)
        };
        let elapsed = elapsed.filter(sane);
        let observed_at = observed_at.filter(sane);
        if let Some(t) = elapsed {
            account.latest_read = account.latest_read.max(t);
        }
        let partial = !report.ended || was_busy;
        let uncertain_end = partial || elapsed.is_none();
        let reserved_end = lease.start_tick.saturating_add(lease.reserved.wall_ticks);
        // An unobserved end is not evidence of an overrun. A live worker is.
        let now = precision
            .ticks_ceil(elapsed.unwrap_or_default())
            .max(lease.start_tick);
        let (end, basis) = if !uncertain_end {
            (now, WallBasis::Observed)
        } else if was_busy {
            (reserved_end.max(now), WallBasis::Unresolved)
        } else {
            (reserved_end, WallBasis::Unresolved)
        };
        let interval = Interval::new(lease.start_tick, end);
        let overrun = end.checked_sub(reserved_end).filter(|o| *o > 0);
        let c = &mut account.contract;
        c.record_wall(interval, basis);
        // Without a confirmed end a sample is only a lower bound. Keep
        // observed overruns in addition to any unsampled suffix.
        let estimate = u64::from(lease.reserved.cores).saturating_mul(interval.len());
        let (cpu_ticks, cpu_estimated) = match report.cpu {
            Some((user, system, source)) => {
                c.observe_cpu(CpuSample {
                    process: u32::try_from(lease.id.0).unwrap_or(u32::MAX),
                    user,
                    system,
                    source,
                });
                let observed = user.saturating_add(system);
                // The sample covers at most the time up to this report. Keep
                // its source, reserve the unsampled suffix, and never charge
                // less than the unresolved reservation for the whole attempt.
                // With no timestamp on a partial sample we cannot prove
                // that any part of the reservation has been covered. A
                // complete CPU reading stands even if the wall clock failed.
                let extra = if partial {
                    let suffix = observed_at.map_or(estimate, |at| {
                        Self::unseen_cpu(precision, at, end, lease.reserved.cores)
                    });
                    estimate.saturating_sub(observed).max(suffix)
                } else {
                    0
                };
                c.cpu.estimate_remainder(extra);
                (observed.saturating_add(extra), extra != 0)
            }
            None => {
                c.estimate_cpu(lease.reserved.cores, interval);
                (estimate, true)
            }
        };
        if let Some((bytes, source)) = report.group_memory {
            c.observe_group_memory(bytes, source);
        }
        let (charged_memory, memory_estimated) = match report.group_memory {
            Some((bytes, _)) if !partial || bytes >= lease.reserved.mem_bytes => (bytes, false),
            _ => {
                c.reserve_unobserved_memory(lease.reserved.mem_bytes);
                (lease.reserved.mem_bytes, true)
            }
        };
        c.observe_lease(lease.id.0, charged_memory);
        if !busy {
            c.process_exited();
        }
        AttemptRecord {
            id: lease.id,
            lineage: lease.lineage,
            kind: lease.kind,
            outcome: if uncertain_end {
                AttemptOutcome::Failed
            } else {
                report.outcome
            },
            interval,
            basis,
            overrun_ticks: overrun,
            cpu_ticks,
            cpu_estimated,
            cores: lease.reserved.cores,
            charged_memory,
            memory_estimated,
            rss_peak_diag: report.rss_peak_diag,
            processes: report.processes,
            mechanism: Enforcement::Cooperative,
        }
    }

    /// Charges a restart gap during which the group may have remained live (tagged estimated, E15): its wall, and a
    /// conservative CPU estimate of the lineage's full core cap over the gap (a missing interval is never charged
    /// zero CPU, since the group may have kept running).
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn record_restart_gap(
        &self,
        lineage: LineageId,
        gap: Interval,
    ) -> Result<(), ResourceError> {
        let mut s = self.lock();
        let contract = &mut s.account(lineage)?.contract;
        // A replayed or overlapping report describes the same lost group,
        // not another process. Attempts still have their own additive CPU.
        let prior = contract
            .wall()
            .entries()
            .iter()
            .filter_map(|(interval, basis)| (*basis == WallBasis::RestartGap).then_some(*interval));
        let added = union_measure(prior.clone().chain([gap])) - union_measure(prior);
        let ticks = u64::from(contract.caps().cores).saturating_mul(added);
        contract.record_wall(gap, WallBasis::RestartGap);
        contract.cpu.estimate_remainder(ticks);
        Ok(())
    }

    /// Wall left to reserve: cap − charged − open reservations, in ticks.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn remaining_wall_ticks(&self, lineage: LineageId) -> Result<u64, ResourceError> {
        Ok(self.lock().account(lineage)?.remaining_wall())
    }

    // Only runtime-owned updates may borrow the live contract. This lock spans the
    // entire update (including all counters of a profile reservation). Never call
    // user code or drop a reservation in the closure: either can re-enter the lock.
    pub(crate) fn with_contract<R>(
        &self,
        lineage: LineageId,
        f: impl FnOnce(&mut ResourceContract) -> R,
    ) -> Result<R, ResourceError> {
        Ok(f(&mut self.lock().account(lineage)?.contract))
    }

    /// Records a CPU bandwidth quota without changing the lineage's core entitlement.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn meter_bandwidth(
        &self,
        lineage: LineageId,
        quota_ticks: u64,
        period_ticks: u64,
    ) -> Result<(), ResourceError> {
        self.with_contract(lineage, |c| c.meter_bandwidth(quota_ticks, period_ticks))
    }

    /// Charges an attempt's logical decomposition. A partition map grants no threads.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn record_partitions(
        &self,
        lineage: LineageId,
        map: &PartitionMap,
    ) -> Result<(), ResourceError> {
        self.with_contract(lineage, |c| c.record_partitions(map))
    }

    /// Charges persistent bytes written to a storage sink.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn record_storage(
        &self,
        lineage: LineageId,
        sink: StorageSink,
        bytes: u64,
    ) -> Result<(), ResourceError> {
        self.with_contract(lineage, |c| c.record_storage(sink, bytes))
    }

    /// Charges campaign units for an attempt, checkpoint or resume.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage or `FreeEvent` for zero units.
    pub fn spend_campaign(
        &self,
        lineage: LineageId,
        event: CampaignEvent,
        units: u64,
    ) -> Result<(), ResourceError> {
        self.with_contract(lineage, |c| c.spend_campaign(event, units))?
    }

    /// A snapshot of the lineage's contract. Callers cannot replace the live contract
    /// with a snapshot or run a callback under its lock.
    ///
    /// ```compile_fail,E0624
    /// use fchem_runtime::{LineageId, currency::allocator::Allocator};
    ///
    /// fn roll_back(alloc: &Allocator, lineage: LineageId) {
    ///     let old = alloc.contract(lineage).unwrap();
    ///     alloc.with_contract(lineage, |live| *live = old).unwrap();
    /// }
    /// ```
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn contract(&self, lineage: LineageId) -> Result<ResourceContract, ResourceError> {
        Ok(self.lock().account(lineage)?.contract.clone())
    }

    /// The lineage's attempt records, in settlement order.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn attempts(&self, lineage: LineageId) -> Result<Vec<AttemptRecord>, ResourceError> {
        Ok(self.lock().account(lineage)?.attempts.clone())
    }

    /// Live grants of the lineage (top-level and nested).
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn grants(&self, lineage: LineageId) -> Result<Vec<Grant>, ResourceError> {
        Ok(self
            .lock()
            .account(lineage)?
            .grants
            .values()
            .map(|g| g.grant)
            .collect())
    }
}

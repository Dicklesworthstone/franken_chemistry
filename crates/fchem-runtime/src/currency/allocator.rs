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

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::accounting::{CpuSample, Interval, WallBasis};
use super::measure::{MonotonicClock, TickClock};
use super::{
    ClockPrecision, Currency, Enforcement, PartitionMap, ResourceContract, Source, map_partitions,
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

/// A granted share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grant {
    /// Id.
    pub id: GrantId,
    /// The lineage charged.
    pub lineage: LineageId,
    /// The parent grant, for a nested reservation.
    pub parent: Option<GrantId>,
    /// The effective share (`meet` of the request and every ancestor).
    pub share: Share,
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

#[derive(Debug)]
struct GrantRec {
    grant: Grant,
    children_cores: u16,
    active_threads: u16,
}

#[derive(Debug)]
struct Account {
    contract: ResourceContract,
    grants: BTreeMap<GrantId, GrantRec>,
    open: BTreeMap<AttemptId, (Share, u64)>,
    attempts: Vec<AttemptRecord>,
}

impl Account {
    fn reserved_open_ticks(&self) -> u64 {
        self.open
            .values()
            .fold(0u64, |a, (s, _)| a.saturating_add(s.wall_ticks))
    }

    fn remaining_wall(&self) -> u64 {
        self.contract
            .wall_cap_ticks()
            .saturating_sub(self.contract.wall().charged_ticks())
            .saturating_sub(self.reserved_open_ticks())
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
        let (outer, free) = match parent {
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
                (lineage_share, caps.cores.saturating_sub(held))
            }
            Some(p) => {
                let rec = account
                    .grants
                    .get(&p)
                    .ok_or_else(|| ResourceError::Unknown(format!("grant {}", p.0)))?;
                (
                    rec.grant.share,
                    rec.grant.share.cores.saturating_sub(rec.children_cores),
                )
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
        Ok(effective)
    }

    fn commit(&mut self, lineage: LineageId, parent: Option<GrantId>, effective: Share) -> Grant {
        let id = GrantId(self.next_id());
        let grant = Grant {
            id,
            lineage,
            parent,
            share: effective,
        };
        if let Ok(account) = self.account(lineage) {
            match parent {
                None => {
                    let _ = account.contract.acquire_cores(effective.cores);
                }
                Some(p) => {
                    if let Some(rec) = account.grants.get_mut(&p) {
                        rec.children_cores = rec.children_cores.saturating_add(effective.cores);
                    }
                }
            }
            account.grants.insert(
                id,
                GrantRec {
                    grant,
                    children_cores: 0,
                    active_threads: 0,
                },
            );
        }
        grant
    }

    fn release(&mut self, lineage: LineageId, id: GrantId) {
        let Ok(account) = self.account(lineage) else {
            return;
        };
        let children: Vec<GrantId> = account
            .grants
            .values()
            .filter(|g| g.grant.parent == Some(id))
            .map(|g| g.grant.id)
            .collect();
        for c in children {
            self.release(lineage, c);
        }
        let Ok(account) = self.account(lineage) else {
            return;
        };
        if let Some(rec) = account.grants.remove(&id) {
            match rec.grant.parent {
                None => account.contract.release_cores(rec.grant.share.cores),
                Some(p) => {
                    if let Some(parent) = account.grants.get_mut(&p) {
                        parent.children_cores =
                            parent.children_cores.saturating_sub(rec.grant.share.cores);
                    }
                }
            }
        }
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
        let mut s = self.lock();
        let effective = s.check(lineage, parent, share)?;
        join(&effective).map_err(ResourceError::SchedulerJoinFailed)?;
        Ok(s.commit(lineage, parent, effective))
    }

    /// Releases a grant and its nested grants.
    pub fn release(&self, grant: &Grant) {
        self.lock().release(grant.lineage, grant.id);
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
        let rec = account
            .grants
            .get(&grant.id)
            .ok_or_else(|| ResourceError::Unknown(format!("grant {}", grant.id.0)))?;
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
                if let Ok(account) = self.alloc.lock().account(self.lineage) {
                    if let Some(rec) = account.grants.get_mut(&self.grant) {
                        rec.active_threads = rec.active_threads.saturating_sub(self.threads);
                    }
                    account.contract.release_threads(self.threads, 0);
                }
            }
        }
        {
            let mut s = self.lock();
            let account = s.account(grant.lineage)?;
            let (limit, cores, active) = {
                let rec = account
                    .grants
                    .get(&grant.id)
                    .ok_or_else(|| ResourceError::Unknown(format!("grant {}", grant.id.0)))?;
                (
                    rec.grant.share.runnable_threads,
                    rec.grant.share.cores,
                    rec.active_threads,
                )
            };
            let available = limit.saturating_sub(active);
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
        let elapsed = self.clock.elapsed();
        let mut s = self.lock();
        let account = s.account(lineage)?;
        let precision = account.contract.precision();
        let remaining = account.remaining_wall();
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
        let grant = s.commit(lineage, None, effective);
        let start_tick = precision.ticks_floor(elapsed);
        let id = AttemptId(s.next_id());
        if let Ok(account) = s.account(lineage) {
            account.open.insert(id, (effective, start_tick));
            account.contract.process_started();
        }
        Ok(AttemptLease {
            id,
            lineage,
            kind,
            reserved: effective,
            grant: grant.id,
            start_tick,
        })
    }

    /// Settles an attempt and charges it, whatever its outcome; returns the record written to the lineage.
    ///
    /// # Errors
    /// `Unknown` when the lineage or the lease is not held.
    pub fn finish_attempt(
        &self,
        lease: AttemptLease,
        report: AttemptReport,
    ) -> Result<AttemptRecord, ResourceError> {
        let elapsed = self.clock.elapsed();
        let mut s = self.lock();
        let account = s.account(lease.lineage)?;
        if account.open.remove(&lease.id).is_none() {
            return Err(ResourceError::Unknown(format!("attempt {}", lease.id.0)));
        }
        let precision = account.contract.precision();
        let reserved_end = lease.start_tick.saturating_add(lease.reserved.wall_ticks);
        let (interval, basis, overrun) = if report.ended {
            let end = precision.ticks_ceil(elapsed).max(lease.start_tick);
            let overrun = end.checked_sub(reserved_end).filter(|o| *o > 0);
            (
                Interval::new(lease.start_tick, end),
                WallBasis::Observed,
                overrun,
            )
        } else {
            (
                Interval::new(lease.start_tick, reserved_end),
                WallBasis::Unresolved,
                None,
            )
        };
        let c = &mut account.contract;
        c.record_wall(interval, basis);
        let (cpu_ticks, cpu_estimated) = match report.cpu {
            Some((user, system, source)) => {
                c.observe_cpu(CpuSample {
                    process: u32::try_from(lease.id.0).unwrap_or(u32::MAX),
                    user,
                    system,
                    source,
                });
                (user.saturating_add(system), false)
            }
            None => {
                c.estimate_cpu(lease.reserved.cores, interval);
                (
                    u64::from(lease.reserved.cores).saturating_mul(interval.len()),
                    true,
                )
            }
        };
        let (charged_memory, memory_estimated) = match report.group_memory {
            Some((bytes, source)) => {
                c.observe_group_memory(bytes, source);
                (bytes, false)
            }
            None => {
                c.reserve_unobserved_memory(lease.reserved.mem_bytes);
                (lease.reserved.mem_bytes, true)
            }
        };
        c.observe_lease(lease.id.0, charged_memory);
        c.process_exited();
        let record = AttemptRecord {
            id: lease.id,
            lineage: lease.lineage,
            kind: lease.kind,
            outcome: report.outcome,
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
        };
        account.attempts.push(record);
        s.release(lease.lineage, lease.grant);
        Ok(record)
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
        let cores = contract.caps().cores;
        contract.record_wall(gap, WallBasis::RestartGap);
        contract.estimate_cpu(cores, gap);
        Ok(())
    }

    /// Wall left to reserve: cap − charged − open reservations, in ticks.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn remaining_wall_ticks(&self, lineage: LineageId) -> Result<u64, ResourceError> {
        Ok(self.lock().account(lineage)?.remaining_wall())
    }

    /// Applies `f` to the lineage's contract (charging storage, partitions, tasks, bandwidth, campaign spend). The
    /// contract exposes no way to remove a charge.
    ///
    /// # Errors
    /// `Unknown` for an unopened lineage.
    pub fn with_contract<R>(
        &self,
        lineage: LineageId,
        f: impl FnOnce(&mut ResourceContract) -> R,
    ) -> Result<R, ResourceError> {
        Ok(f(&mut self.lock().account(lineage)?.contract))
    }

    /// A snapshot of the lineage's contract.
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

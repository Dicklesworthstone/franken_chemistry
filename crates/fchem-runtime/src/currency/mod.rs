//! The §46.7 `ResourceContract`: one definition of each resource currency, charged separately (ADR-101; R3X review
//! AR02; BD-602.01).
//!
//! | Currency | Charging rule implemented here |
//! |---|---|
//! | elapsed wall | measure of the union of live attempt and reserved live-group intervals, in integer ticks of the declared clock precision ([`accounting::WallLedger`]) |
//! | CPU seconds | user + system **summed** over every process sample; an unobserved process is charged conservatively as cores × its interval, tagged estimated |
//! | CPU entitlement | maximum simultaneous cores held by the lineage, capped at 8 |
//! | CPU bandwidth | quota per declared period, metered separately and never substituted for entitlement |
//! | threads | runnable execution threads ≤ the granted cores (≤ 8); threads blocked on I/O counted apart |
//! | logical partitions | decomposition units mapped onto ≤ 8 execution threads |
//! | processes | live count and peak, with its enforcement status |
//! | kernel tasks | execution, blocking, I/O, control and finalization tasks, peak of their sum |
//! | charged memory | the group peak (never a sum of lease peaks); lease observations kept apart |
//! | storage and output bytes | summed per lineage over ledger, scratch and capsules |
//! | campaign budget | spent by every attempt, checkpoint and resume; a zero spend is refused |
//!
//! All accounting is integer arithmetic. Figures sampled on `macos-dev`, or read from `/proc/self` without a job
//! boundary, are diagnostics, never a hard guarantee (§46.6, §46.7).

pub mod accounting;
pub mod allocator;
pub mod measure;

use std::fmt::Write as _;
use std::time::Duration;

use crate::envelope::{Envelope, LineageId, RULE_1_1};
use crate::error::ResourceError;

use self::accounting::{CpuLedger, CpuSample, Interval, WallBasis, WallLedger};

/// The eleven §46.7 currencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Currency {
    /// Monotonic elapsed time of a lineage (interval union).
    ElapsedWall,
    /// User + system CPU time, summed.
    CpuSeconds,
    /// Maximum simultaneous CPU eligibility ("cores"), capped at 8.
    CpuEntitlement,
    /// CPU time quota per declared period.
    CpuBandwidth,
    /// Runnable execution threads.
    Threads,
    /// Units of a decomposition.
    LogicalPartitions,
    /// Live processes.
    Processes,
    /// OS scheduler tasks, threads included.
    KernelTasks,
    /// Group memory peak (§46.6 rule 4).
    ChargedMemory,
    /// Persistent bytes to the ledger, scratch and capsules.
    StorageBytes,
    /// §46.8 campaign budget.
    CampaignBudget,
}

impl Currency {
    /// All eleven, in table order.
    pub const ALL: [Currency; 11] = [
        Currency::ElapsedWall,
        Currency::CpuSeconds,
        Currency::CpuEntitlement,
        Currency::CpuBandwidth,
        Currency::Threads,
        Currency::LogicalPartitions,
        Currency::Processes,
        Currency::KernelTasks,
        Currency::ChargedMemory,
        Currency::StorageBytes,
        Currency::CampaignBudget,
    ];

    /// Stable snake-case name (log keys).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Currency::ElapsedWall => "elapsed_wall",
            Currency::CpuSeconds => "cpu_seconds",
            Currency::CpuEntitlement => "cpu_entitlement",
            Currency::CpuBandwidth => "cpu_bandwidth",
            Currency::Threads => "threads",
            Currency::LogicalPartitions => "logical_partitions",
            Currency::Processes => "processes",
            Currency::KernelTasks => "kernel_tasks",
            Currency::ChargedMemory => "charged_memory",
            Currency::StorageBytes => "storage_bytes",
            Currency::CampaignBudget => "campaign_budget",
        }
    }

    /// The unit a charge's value is counted in.
    #[must_use]
    pub const fn unit(self) -> &'static str {
        match self {
            Currency::ElapsedWall => "ticks",
            Currency::CpuSeconds | Currency::CpuBandwidth => "cpu_ticks",
            Currency::CpuEntitlement => "cores",
            Currency::Threads => "threads",
            Currency::LogicalPartitions => "partitions",
            Currency::Processes => "processes",
            Currency::KernelTasks => "tasks",
            Currency::ChargedMemory | Currency::StorageBytes => "bytes",
            Currency::CampaignBudget => "units",
        }
    }
}

/// The declared clock precision: one tick is `tick_nanos` nanoseconds (§46.7 "at the declared clock precision").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClockPrecision {
    tick_nanos: u64,
}

impl ClockPrecision {
    /// One-second ticks (the §46.7 worked fixture's precision).
    pub const SECOND: ClockPrecision = ClockPrecision {
        tick_nanos: 1_000_000_000,
    };
    /// One-millisecond ticks.
    pub const MILLISECOND: ClockPrecision = ClockPrecision {
        tick_nanos: 1_000_000,
    };

    /// A precision of `tick_nanos` nanoseconds; `None` for zero.
    #[must_use]
    pub const fn new(tick_nanos: u64) -> Option<ClockPrecision> {
        if tick_nanos == 0 {
            None
        } else {
            Some(ClockPrecision { tick_nanos })
        }
    }

    /// Nanoseconds per tick.
    #[must_use]
    pub const fn tick_nanos(self) -> u64 {
        self.tick_nanos
    }

    /// Whole ticks in `d`, rounded down (the tick a moment falls in).
    #[must_use]
    pub fn ticks_floor(self, d: Duration) -> u64 {
        u64::try_from(d.as_nanos() / u128::from(self.tick_nanos)).unwrap_or(u64::MAX)
    }

    /// Ticks covering `d`, rounded up (a conservative charge or request).
    #[must_use]
    pub fn ticks_ceil(self, d: Duration) -> u64 {
        let t = u128::from(self.tick_nanos);
        u64::try_from(d.as_nanos().div_ceil(t)).unwrap_or(u64::MAX)
    }

    /// The duration of `ticks`.
    #[must_use]
    pub fn duration(self, ticks: u64) -> Duration {
        Duration::from_nanos(ticks.saturating_mul(self.tick_nanos))
    }
}

/// Where a figure came from (§46.6, §46.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// A declared or reserved amount (a request, a reservation, a count this crate keeps itself).
    Declared,
    /// `cpu.stat` / `memory.peak` of a `linux-cgroup2` job boundary: the authoritative figure.
    LinuxCgroup2,
    /// `/proc/self` of one process on a host without a job boundary: a diagnostic.
    LinuxProcSelf,
    /// Sampled from `ps` on `macos-dev`: a diagnostic.
    MacosDevPs,
}

impl Source {
    /// Whether the figure is a diagnostic rather than what a qualified boundary reports.
    #[must_use]
    pub const fn is_diagnostic(self) -> bool {
        matches!(self, Source::LinuxProcSelf | Source::MacosDevPs)
    }

    // Match CpuLedger::weakest_source: retain the first diagnostic,
    // otherwise a declaration takes precedence over a boundary reading.
    fn weaker(self, other: Self) -> Self {
        match self {
            Self::LinuxCgroup2 => other,
            Self::Declared if other.is_diagnostic() => other,
            _ => self,
        }
    }

    /// Stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Source::Declared => "declared",
            Source::LinuxCgroup2 => "linux-cgroup2",
            Source::LinuxProcSelf => "linux-proc-self",
            Source::MacosDevPs => "macos-dev-ps",
        }
    }
}

/// How a count is enforced (§46.7 "with its enforcement status").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enforcement {
    /// Recorded only.
    NotEnforced,
    /// Refused cooperatively by this crate (allocator or checkpoint).
    Cooperative,
    /// Enforced by a qualified host class's OS boundary (§46.6); never claimed in-process.
    HostBoundary,
}

impl Enforcement {
    /// Stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Enforcement::NotEnforced => "not-enforced",
            Enforcement::Cooperative => "cooperative",
            Enforcement::HostBoundary => "host-boundary",
        }
    }
}

/// One currency's charge. `value` is never clipped at the cap: an observed overrun stays visible in `breach`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Charge {
    /// The currency.
    pub currency: Currency,
    /// The charged amount, in [`Currency::unit`].
    pub value: u64,
    /// The part of `value` that is a conservative estimate for an unobserved portion (E15), tagged.
    pub estimated: u64,
    /// The cap, where the contract carries one.
    pub cap: Option<u64>,
    /// `value - cap` when the charge exceeds its cap: an explicit breach.
    pub breach: Option<u64>,
    /// The declared period, for CPU bandwidth.
    pub period_ticks: Option<u64>,
    /// The weakest source among the figures charged.
    pub source: Source,
    /// The enforcement status.
    pub enforcement: Enforcement,
}

impl Charge {
    fn new(currency: Currency, value: u64, cap: Option<u64>) -> Charge {
        Charge {
            currency,
            value,
            estimated: 0,
            cap,
            breach: cap.and_then(|c| value.checked_sub(c).filter(|b| *b > 0)),
            period_ticks: None,
            source: Source::Declared,
            enforcement: Enforcement::Cooperative,
        }
    }

    /// The charge as a JSON object (log field `charges.<name>`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let opt = |v: Option<u64>| v.map_or_else(|| "null".to_owned(), |n| n.to_string());
        format!(
            "{{\"value\":{},\"unit\":\"{}\",\"estimated\":{},\"cap\":{},\"breach\":{},\"period_ticks\":{},\"source\":\"{}\",\"diagnostic\":{},\"enforcement\":\"{}\"}}",
            self.value,
            self.currency.unit(),
            self.estimated,
            opt(self.cap),
            opt(self.breach),
            opt(self.period_ticks),
            self.source.name(),
            self.source.is_diagnostic(),
            self.enforcement.name()
        )
    }
}

/// Every currency's charge, in [`Currency::ALL`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charges(pub [Charge; 11]);

impl Charges {
    /// One currency's charge.
    #[must_use]
    pub fn get(&self, currency: Currency) -> &Charge {
        &self.0[currency as usize]
    }

    /// `{"elapsed_wall":{…},…}` with all eleven keys.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut s = String::from("{");
        for (i, c) in self.0.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            let _ = write!(s, "\"{}\":{}", c.currency.name(), c.to_json());
        }
        s.push('}');
        s
    }
}

/// The kind of a kernel task (§46.7: budget execution, blocking, I/O, control and finalization threads).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TaskClass {
    /// Execution threads.
    Execution,
    /// Blocking-pool threads.
    Blocking,
    /// Threads blocked on I/O.
    Io,
    /// Control and ledger-handoff threads.
    Control,
    /// Finalization threads.
    Finalization,
}

/// Where stored bytes went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StorageSink {
    /// The receipt ledger.
    Ledger,
    /// Scratch.
    Scratch,
    /// Capsules.
    Capsules,
}

/// What spent campaign budget (§46.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CampaignEvent {
    /// An attempt.
    Attempt,
    /// A checkpoint.
    Checkpoint,
    /// A resume.
    Resume,
}

/// A live count with its peak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Peak {
    live: u64,
    peak: u64,
}

impl Peak {
    fn add(&mut self, n: u64) {
        self.live = self.live.saturating_add(n);
        self.peak = self.peak.max(self.live);
    }

    fn sub(&mut self, n: u64) {
        self.live = self.live.saturating_sub(n);
    }
}

/// A partition-to-thread map: `assignment[t]` holds the partitions thread `t` runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionMap {
    /// Partitions per execution thread, round robin.
    pub assignment: Vec<Vec<u32>>,
}

impl PartitionMap {
    /// Execution threads used.
    #[must_use]
    pub fn threads(&self) -> usize {
        self.assignment.len()
    }

    /// Partitions mapped.
    #[must_use]
    pub fn partitions(&self) -> usize {
        self.assignment.iter().map(Vec::len).sum()
    }
}

/// Maps `partitions` logical partitions onto `threads` execution threads (≤ 8, §46.7): a 32-partition test is 32
/// partitions on at most 8 threads, not 32 cores.
///
/// # Errors
/// `OverGrant(Threads)` for 0 or more than 8 threads; `OverGrant(LogicalPartitions)` for 0 partitions.
pub fn map_partitions(partitions: u32, threads: u16) -> Result<PartitionMap, ResourceError> {
    let cap = RULE_1_1.cores;
    if threads == 0 || threads > cap {
        return Err(ResourceError::OverGrant {
            currency: Currency::Threads,
            requested: u64::from(threads),
            available: u64::from(cap),
        });
    }
    if partitions == 0 {
        return Err(ResourceError::OverGrant {
            currency: Currency::LogicalPartitions,
            requested: 0,
            available: 0,
        });
    }
    let used = usize::from(threads).min(usize::try_from(partitions).unwrap_or(usize::MAX));
    let mut assignment = vec![Vec::new(); used];
    for p in 0..partitions {
        let slot = usize::try_from(p).unwrap_or(0) % used;
        assignment[slot].push(p);
    }
    Ok(PartitionMap { assignment })
}

/// A lineage's resource contract: its caps and its ledger in the eleven currencies, each charged separately.
/// Append-only: nothing removes a charge, so a retry never clears a prior one (§46.7 E15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceContract {
    lineage: LineageId,
    precision: ClockPrecision,
    caps: Envelope,
    wall: WallLedger,
    cpu: CpuLedger,
    entitlement: Peak,
    bandwidth: Vec<(u64, u64)>,
    threads: Peak,
    io_threads: Peak,
    partitions: u64,
    processes: Peak,
    process_enforcement: Enforcement,
    tasks: [u64; 5],
    task_peak: u64,
    memory_peak: Option<(u64, Source)>,
    memory_reserved: u64,
    live_profile_bytes: u64,
    leases: Vec<(u64, u64)>,
    storage: [u64; 3],
    campaign: [u64; 3],
    campaign_cap: Option<u64>,
}

impl ResourceContract {
    /// A contract for `lineage` under `envelope` met with RULE 1.1, at `precision`.
    #[must_use]
    pub fn new(lineage: LineageId, envelope: Envelope, precision: ClockPrecision) -> Self {
        Self {
            lineage,
            precision,
            caps: envelope.meet(RULE_1_1),
            wall: WallLedger::default(),
            cpu: CpuLedger::default(),
            entitlement: Peak::default(),
            bandwidth: Vec::new(),
            threads: Peak::default(),
            io_threads: Peak::default(),
            partitions: 0,
            processes: Peak::default(),
            process_enforcement: Enforcement::NotEnforced,
            tasks: [0; 5],
            task_peak: 0,
            memory_peak: None,
            memory_reserved: 0,
            live_profile_bytes: 0,
            leases: Vec::new(),
            storage: [0; 3],
            campaign: [0; 3],
            campaign_cap: None,
        }
    }

    /// The lineage.
    #[must_use]
    pub fn lineage(&self) -> LineageId {
        self.lineage
    }

    /// The caps (the envelope met with RULE 1.1).
    #[must_use]
    pub fn caps(&self) -> Envelope {
        self.caps
    }

    /// The declared clock precision.
    #[must_use]
    pub fn precision(&self) -> ClockPrecision {
        self.precision
    }

    /// The wall cap in ticks.
    #[must_use]
    pub fn wall_cap_ticks(&self) -> u64 {
        self.precision.ticks_floor(self.caps.wall)
    }

    /// The wall ledger.
    #[must_use]
    pub fn wall(&self) -> &WallLedger {
        &self.wall
    }

    /// The CPU ledger.
    #[must_use]
    pub fn cpu(&self) -> &CpuLedger {
        &self.cpu
    }

    /// Records a wall interval (observed, unresolved reservation, or restart gap).
    pub fn record_wall(&mut self, interval: Interval, basis: WallBasis) {
        self.wall.record(interval, basis);
    }

    /// Records one process's observed CPU.
    pub fn observe_cpu(&mut self, sample: CpuSample) {
        self.cpu.observe(sample);
    }

    /// Charges an unobserved process conservatively: `cores` × the interval, tagged estimated (E15).
    pub fn estimate_cpu(&mut self, cores: u16, interval: Interval) {
        self.cpu.estimate(cores, interval);
    }

    /// Takes `cores` of entitlement.
    ///
    /// # Errors
    /// `OverGrant(CpuEntitlement)` when the live total would pass the cap; nothing changes.
    pub fn acquire_cores(&mut self, cores: u16) -> Result<(), ResourceError> {
        let cap = u64::from(self.caps.cores);
        let want = self.entitlement.live.saturating_add(u64::from(cores));
        if want > cap {
            return Err(ResourceError::OverGrant {
                currency: Currency::CpuEntitlement,
                requested: u64::from(cores),
                available: cap.saturating_sub(self.entitlement.live),
            });
        }
        self.entitlement.add(u64::from(cores));
        Ok(())
    }

    /// Returns `cores` of entitlement.
    pub fn release_cores(&mut self, cores: u16) {
        self.entitlement.sub(u64::from(cores));
    }

    /// Meters a CPU bandwidth quota: `quota_ticks` of CPU per `period_ticks`. Reported apart; it never changes the
    /// entitlement check.
    pub fn meter_bandwidth(&mut self, quota_ticks: u64, period_ticks: u64) {
        self.bandwidth.push((quota_ticks, period_ticks.max(1)));
    }

    /// Takes runnable and I/O-blocked threads under a grant of `cores`.
    ///
    /// # Errors
    /// `OverGrant(Threads)` above the grant or the lineage's remaining runnable capacity.
    pub fn acquire_threads(
        &mut self,
        runnable: u16,
        io_blocked: u16,
        cores: u16,
    ) -> Result<(), ResourceError> {
        let available = u64::from(self.caps.cores)
            .saturating_sub(self.threads.live)
            .min(u64::from(cores));
        if u64::from(runnable) > available {
            return Err(ResourceError::OverGrant {
                currency: Currency::Threads,
                requested: u64::from(runnable),
                available,
            });
        }
        self.threads.add(u64::from(runnable));
        self.io_threads.add(u64::from(io_blocked));
        Ok(())
    }

    /// Returns threads.
    pub fn release_threads(&mut self, runnable: u16, io_blocked: u16) {
        self.threads.sub(u64::from(runnable));
        self.io_threads.sub(u64::from(io_blocked));
    }

    /// Records a partition map's size (the largest decomposition charged).
    pub fn record_partitions(&mut self, map: &PartitionMap) {
        self.partitions = self
            .partitions
            .max(u64::try_from(map.partitions()).unwrap_or(u64::MAX));
    }

    /// A process started.
    pub fn process_started(&mut self) {
        self.processes.add(1);
    }

    /// A process exited.
    pub fn process_exited(&mut self) {
        self.processes.sub(1);
    }

    /// Sets how the process count is enforced.
    pub fn set_process_enforcement(&mut self, enforcement: Enforcement) {
        self.process_enforcement = enforcement;
    }

    /// Takes `n` kernel tasks of `class`.
    pub fn acquire_tasks(&mut self, class: TaskClass, n: u64) {
        self.tasks[class as usize] = self.tasks[class as usize].saturating_add(n);
        let live = self.tasks.iter().copied().fold(0u64, u64::saturating_add);
        self.task_peak = self.task_peak.max(live);
    }

    /// Returns `n` kernel tasks of `class`.
    pub fn release_tasks(&mut self, class: TaskClass, n: u64) {
        self.tasks[class as usize] = self.tasks[class as usize].saturating_sub(n);
    }

    /// Live kernel tasks of `class`.
    #[must_use]
    pub fn live_tasks(&self, class: TaskClass) -> u64 {
        self.tasks[class as usize]
    }

    /// Records a group memory peak as the boundary (or a diagnostic sampler) reports it. The charge is the largest
    /// group observation: concurrent children are inside the group figure, never added to it.
    pub fn observe_group_memory(&mut self, bytes: u64, source: Source) {
        self.memory_peak = Some(match self.memory_peak {
            Some((b, s)) if b > bytes => (b, s),
            Some((b, s)) if b == bytes => (b, s.weaker(source)),
            _ => (bytes, source),
        });
    }

    /// Reserves `bytes` whose group peak was not observed: charged conservatively, tagged estimated (E15).
    pub fn reserve_unobserved_memory(&mut self, bytes: u64) {
        self.memory_reserved = self.memory_reserved.max(bytes);
    }

    // The pools of two live profiles can hold distinct captures at the same
    // time. Compare their sum to the observed group peak, never add it to it.
    pub(crate) fn acquire_profile(
        &mut self,
        workers: u16,
        blocking: u16,
        bytes: u64,
    ) -> Result<(), ResourceError> {
        let remaining = self.caps.mem_bytes.saturating_sub(self.live_profile_bytes);
        if bytes > remaining {
            return Err(ResourceError::LineageExhausted {
                currency: Currency::ChargedMemory,
                requested: bytes,
                remaining,
            });
        }
        // Refuse before changing any high-water mark.
        self.acquire_threads(workers, blocking, self.caps.cores)?;
        self.live_profile_bytes += bytes;
        self.reserve_unobserved_memory(self.live_profile_bytes);
        Ok(())
    }

    pub(crate) fn release_profile_bytes(&mut self, bytes: u64) {
        self.live_profile_bytes -= bytes;
    }

    /// Records one lease's observation; leases are kept for deltas and never summed into the charge.
    pub fn observe_lease(&mut self, lease: u64, bytes: u64) {
        self.leases.push((lease, bytes));
    }

    /// Lease observations in order.
    #[must_use]
    pub fn leases(&self) -> &[(u64, u64)] {
        &self.leases
    }

    /// Charges persistent bytes written to `sink`.
    pub fn record_storage(&mut self, sink: StorageSink, bytes: u64) {
        self.storage[sink as usize] = self.storage[sink as usize].saturating_add(bytes);
    }

    /// Binds a campaign budget cap (units) to this lineage's spend.
    pub fn bind_campaign_cap(&mut self, units: u64) {
        self.campaign_cap = Some(units);
    }

    /// Spends campaign budget for an attempt, checkpoint or resume.
    ///
    /// # Errors
    /// `FreeEvent` for a zero spend: every such event spends (§46.8, "no free retries").
    pub fn spend_campaign(
        &mut self,
        event: CampaignEvent,
        units: u64,
    ) -> Result<(), ResourceError> {
        if units == 0 {
            return Err(ResourceError::FreeEvent);
        }
        self.campaign[event as usize] = self.campaign[event as usize].saturating_add(units);
        Ok(())
    }

    /// Campaign units spent by each event kind (attempt, checkpoint, resume).
    #[must_use]
    pub fn campaign_spend(&self) -> [u64; 3] {
        self.campaign
    }

    /// One currency's charge.
    #[must_use]
    pub fn charge(&self, currency: Currency) -> Charge {
        match currency {
            Currency::ElapsedWall => {
                let mut c = Charge::new(
                    currency,
                    self.wall.charged_ticks(),
                    Some(self.wall_cap_ticks()),
                );
                c.estimated = self.wall.estimated_ticks();
                c.source = Source::Declared;
                c
            }
            Currency::CpuSeconds => {
                let mut c = Charge::new(currency, self.cpu.charged_ticks(), None);
                c.estimated = self.cpu.estimated_ticks();
                c.source = self.cpu.weakest_source();
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::CpuEntitlement => Charge::new(
                currency,
                self.entitlement.peak,
                Some(u64::from(self.caps.cores)),
            ),
            Currency::CpuBandwidth => {
                let top = self.bandwidth.iter().copied().max_by(|a, b| {
                    (u128::from(a.0) * u128::from(b.1)).cmp(&(u128::from(b.0) * u128::from(a.1)))
                });
                let mut c = Charge::new(currency, top.map_or(0, |t| t.0), None);
                c.period_ticks = top.map(|t| t.1);
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::Threads => Charge::new(
                currency,
                self.threads.peak,
                Some(u64::from(self.caps.cores)),
            ),
            Currency::LogicalPartitions => {
                let mut c = Charge::new(currency, self.partitions, None);
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::Processes => {
                let mut c = Charge::new(currency, self.processes.peak, None);
                c.enforcement = self.process_enforcement;
                c
            }
            Currency::KernelTasks => {
                let mut c = Charge::new(currency, self.task_peak, None);
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::ChargedMemory => {
                let observed = self.memory_peak.map_or(0, |p| p.0);
                let value = observed.max(self.memory_reserved);
                let mut c = Charge::new(currency, value, Some(self.caps.mem_bytes));
                c.estimated = value - observed;
                // A boundary measured the observed portion only. As with
                // CPU, a diagnostic stays diagnostic even in a mixed charge.
                c.source = match self.memory_peak {
                    Some((_, source)) if c.estimated != 0 => source.weaker(Source::Declared),
                    Some((_, source)) => source,
                    None => Source::Declared,
                };
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::StorageBytes => {
                let total = self.storage.iter().copied().fold(0u64, u64::saturating_add);
                let mut c = Charge::new(currency, total, None);
                c.enforcement = Enforcement::NotEnforced;
                c
            }
            Currency::CampaignBudget => {
                let total = self
                    .campaign
                    .iter()
                    .copied()
                    .fold(0u64, u64::saturating_add);
                Charge::new(currency, total, self.campaign_cap)
            }
        }
    }

    /// All eleven charges.
    #[must_use]
    pub fn charges(&self) -> Charges {
        Charges(Currency::ALL.map(|c| self.charge(c)))
    }

    /// The contract's identity and caps as a JSON object (log field `contract`).
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"lineage\":\"b3:{}\",\"tick_nanos\":{},\"caps\":{{\"wall_ticks\":{},\"cores\":{},\"mem_bytes\":{}}}}}",
            self.lineage.0.to_hex(),
            self.precision.tick_nanos(),
            self.wall_cap_ticks(),
            self.caps.cores,
            self.caps.mem_bytes
        )
    }
}

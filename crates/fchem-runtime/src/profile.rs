//! The versioned `RuntimeProfile` (§42.2; R6X review E03; R7 review) and its effective-config check.
//!
//! Every topology enters through an explicit, versioned profile. Each declared bound maps to its enforcer:
//!
//! | Bound | Enforcer | Read back through |
//! |---|---|---|
//! | scheduler workers, current-thread topology | `RuntimeBuilder::worker_threads` / `current_thread` | `Runtime::config().worker_threads` |
//! | worker stack bytes | `thread_stack_size` | `config().thread_stack_size` |
//! | blocking minimum and maximum | `blocking_threads(min, max)` | `config().blocking` |
//! | blocking admission (queued count, live bytes, `Forbidden`) | `blocking_admission_policy` | `blocking_handle().admission_policy()` |
//! | blocking stack bytes | `blocking_thread_stack_size` | `blocking_handle().thread_stack_size()` |
//! | global queue | `global_queue_limit` | `config().global_queue_limit` |
//! | spawn admission | `spawn_admission` | `config().spawn_admission` |
//! | trace storage | `trace_storage_profile` | `config().trace_storage_profile` |
//! | root region children, tasks, obligations, heap | `root_region_limits` | `config().root_region_limits` |
//! | caller-waiting captures and retained bytes | [`CaptureReservations`] (this crate) | its counters |
//! | control and ledger-handoff capacity | a second [`CaptureReservations`] outside the blocking queue | its counters |
//! | input bytes, envelope, shutdown drain | this crate at admission; BD-030 / BD-602 enforce the envelope | the attestation |
//!
//! asupersync's admission bound counts queued jobs only (not running jobs or callers waiting to submit), which
//! is why caller-waiting counts and retained bytes are this crate's reservation.

pub mod reserve;

use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use asupersync::runtime::config::SpawnAdmissionMode;
use asupersync::runtime::{
    BlockingAdmissionPolicy, BlockingSpawnErrorKind, RegionLimits, Runtime, RuntimeBuilder,
    TraceStorageProfile,
};

use crate::currency::allocator::Allocator;
use crate::envelope::{Envelope, LineageId, RULE_1_1};
use crate::error::{Refusal, RefusalCode};

/// The FD-16 asupersync revision this crate is built against (root `[patch.crates-io]`, §42.7).
pub const ASUPERSYNC_REV: &str = "9c64d5d890577de8d5ae414adf8250c14bc196bd";

/// Where a profile came from. Only `Declared` profiles are admitted (§42.2: entry rejects ambient defaults).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileOrigin {
    /// Written out and versioned by its owner.
    Declared,
    /// The builder's defaults taken as they are.
    AmbientDefault,
}

/// Scheduler topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topology {
    /// The caller drives one worker (`RuntimeBuilder::current_thread`).
    CurrentThread,
    /// A pool of scheduler workers.
    MultiThread {
        /// Worker count.
        workers: usize,
    },
}

/// Blocking-pool admission (asupersync `BlockingAdmissionPolicy`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockingAdmission {
    /// No queue bound (the asupersync default).
    Unbounded,
    /// At most `max_queued` queued jobs.
    Bounded {
        /// Queued-job bound.
        max_queued: usize,
    },
    /// Queued-job bound plus a live-byte bound over admitted captures.
    BoundedBytes {
        /// Queued-job bound.
        max_queued: usize,
        /// Live closure-storage plus declared-heap bound.
        max_live_bytes: usize,
    },
    /// Admit nothing and start no thread: the explicit-refusal policy.
    Forbidden,
}

/// Blocking-pool bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockingBounds {
    /// Minimum threads.
    pub min_threads: usize,
    /// Maximum threads; `(0, 0)` without `Forbidden` would run blocking work inline and is refused.
    pub max_threads: usize,
    /// Admission policy.
    pub admission: BlockingAdmission,
    /// Requested stack bytes per blocking thread; 0 keeps the platform default.
    pub thread_stack_bytes: usize,
}

/// Root-region admission limits (asupersync `RegionLimits`, curve budget not used).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RootLimits {
    /// Live child regions.
    pub max_children: Option<usize>,
    /// Live tasks.
    pub max_tasks: Option<usize>,
    /// Pending obligations.
    pub max_obligations: Option<usize>,
    /// Region-heap bytes.
    pub max_heap_bytes: Option<usize>,
}

/// Count and byte bounds of one [`CaptureReservations`] pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservationLimits {
    /// Captures held at once (caller-waiting plus queued plus running, until retired).
    pub captures: usize,
    /// Retained capture bytes.
    pub bytes: usize,
}

/// An explicit, versioned runtime profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeProfile {
    /// Profile name.
    pub name: String,
    /// Profile version; 0 means unversioned and is treated as an ambient default.
    pub version: u32,
    /// Origin.
    pub origin: ProfileOrigin,
    /// The lineage envelope runs under this profile start from (met with RULE 1.1 by callers).
    pub envelope: Envelope,
    /// Scheduler topology.
    pub topology: Topology,
    /// Worker stack bytes.
    pub worker_stack_bytes: usize,
    /// Global ready-queue bound (0 = unbounded).
    pub global_queue_limit: usize,
    /// Spawn admission: `false` direct, `true` mailbox.
    pub mailbox_spawn: bool,
    /// Blocking pool.
    pub blocking: BlockingBounds,
    /// High-retention trace storage (`LargeMemory256G`) instead of the default.
    pub large_trace_storage: bool,
    /// Root-region limits.
    pub root_limits: RootLimits,
    /// General capture reservation (caller-waiting counts and retained bytes).
    pub captures: ReservationLimits,
    /// Control and ledger-handoff reservation, distinct from the general queue.
    pub control: ReservationLimits,
    /// Largest request input accepted, in bytes.
    pub max_input_bytes: u64,
    /// Drain bound at shutdown.
    pub shutdown_drain: Duration,
}

impl RuntimeProfile {
    /// The M0 profile for the main workspace: caller-driven, blocking forbidden, RULE 1.1 envelope.
    #[must_use]
    pub fn m0(name: impl Into<String>, version: u32) -> Self {
        Self {
            name: name.into(),
            version,
            origin: ProfileOrigin::Declared,
            envelope: RULE_1_1,
            topology: Topology::CurrentThread,
            worker_stack_bytes: 2 << 20,
            global_queue_limit: 4096,
            mailbox_spawn: false,
            blocking: BlockingBounds {
                min_threads: 0,
                max_threads: 0,
                admission: BlockingAdmission::Forbidden,
                thread_stack_bytes: 0,
            },
            large_trace_storage: false,
            root_limits: RootLimits::default(),
            captures: ReservationLimits {
                captures: 8,
                bytes: 1 << 20,
            },
            control: ReservationLimits {
                captures: 2,
                bytes: 64 << 10,
            },
            max_input_bytes: 64 << 20,
            shutdown_drain: Duration::from_secs(5),
        }
    }

    /// The builder's defaults (`RuntimeBuilder::new()`: 4 workers, blocking `(0, 512)` unbounded) taken as a
    /// profile. It exists so callers can see exactly what entry refuses.
    #[must_use]
    pub fn ambient_default() -> Self {
        let mut profile = Self::m0("ambient", 0);
        profile.origin = ProfileOrigin::AmbientDefault;
        profile.topology = Topology::MultiThread { workers: 4 };
        profile.blocking = BlockingBounds {
            min_threads: 0,
            max_threads: 512,
            admission: BlockingAdmission::Unbounded,
            thread_stack_bytes: 0,
        };
        profile
    }

    /// Runnable threads the profile can hold at once: scheduler workers plus blocking threads. Recorded in the
    /// attestation; the grant against the envelope's cores is enforced by BD-030/BD-602.
    #[must_use]
    pub fn runnable_grant(&self) -> usize {
        let workers = match self.topology {
            Topology::CurrentThread => 1,
            Topology::MultiThread { workers } => workers,
        };
        let blocking = match self.blocking.admission {
            BlockingAdmission::Forbidden => 0,
            _ => self.blocking.max_threads,
        };
        workers.saturating_add(blocking)
    }

    /// One line per field in a fixed order; the profile's identity for digests and attestations.
    #[must_use]
    pub fn canonical_text(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "name={}\nversion={}\norigin={:?}",
            self.name, self.version, self.origin
        );
        let _ = writeln!(
            s,
            "envelope.mem_bytes={}\nenvelope.cores={}\nenvelope.wall_ns={}",
            self.envelope.mem_bytes,
            self.envelope.cores,
            self.envelope.wall.as_nanos()
        );
        let _ = writeln!(
            s,
            "topology={:?}\nworker_stack_bytes={}",
            self.topology, self.worker_stack_bytes
        );
        let _ = writeln!(
            s,
            "global_queue_limit={}\nmailbox_spawn={}",
            self.global_queue_limit, self.mailbox_spawn
        );
        let _ = writeln!(
            s,
            "blocking={:?}\nlarge_trace_storage={}",
            self.blocking, self.large_trace_storage
        );
        let _ = writeln!(
            s,
            "root_limits={:?}\ncaptures={:?}\ncontrol={:?}",
            self.root_limits, self.captures, self.control
        );
        let _ = writeln!(
            s,
            "max_input_bytes={}\nshutdown_drain_ns={}",
            self.max_input_bytes,
            self.shutdown_drain.as_nanos()
        );
        s
    }

    /// Declared-bound checks that need no runtime: ambient defaults, unversioned profiles and inline fallback.
    ///
    /// # Errors
    /// `FCHEM-SUB-RUNTIME-PROFILE` naming the failed rule.
    pub fn validate_declared(&self) -> Result<(), Refusal> {
        if self.origin == ProfileOrigin::AmbientDefault || self.version == 0 || self.name.is_empty()
        {
            return Err(refuse(
                format!(
                    "ambient-default profile '{}' v{} at application entry",
                    self.name, self.version
                ),
                "declare a named, versioned RuntimeProfile (e.g. RuntimeProfile::m0) and enter with it",
            ));
        }
        if self.blocking.max_threads == 0 && self.blocking.admission != BlockingAdmission::Forbidden
        {
            return Err(refuse(
                "inline-fallback blocking pool (0, 0): blocking work would run inline on a scheduler worker",
                "declare BlockingAdmission::Forbidden for the explicit-refusal policy, or a bounded pool",
            ));
        }
        let zero_bound = match self.blocking.admission {
            BlockingAdmission::Bounded { max_queued } => max_queued == 0,
            BlockingAdmission::BoundedBytes {
                max_queued,
                max_live_bytes,
            } => max_queued == 0 || max_live_bytes == 0,
            BlockingAdmission::Unbounded | BlockingAdmission::Forbidden => false,
        };
        if zero_bound {
            return Err(refuse(
                "bounded blocking admission with a zero bound",
                "declare non-zero bounds or Forbidden",
            ));
        }
        Ok(())
    }

    fn admission_policy(&self) -> BlockingAdmissionPolicy {
        let nz = |n: usize| NonZeroUsize::new(n).unwrap_or(NonZeroUsize::MIN);
        match self.blocking.admission {
            BlockingAdmission::Unbounded => BlockingAdmissionPolicy::Unbounded,
            BlockingAdmission::Bounded { max_queued } => BlockingAdmissionPolicy::Bounded {
                max_queued: nz(max_queued),
            },
            BlockingAdmission::BoundedBytes {
                max_queued,
                max_live_bytes,
            } => BlockingAdmissionPolicy::BoundedBytes {
                max_queued: nz(max_queued),
                max_live_bytes: nz(max_live_bytes),
            },
            BlockingAdmission::Forbidden => BlockingAdmissionPolicy::Forbidden,
        }
    }

    fn region_limits(&self) -> RegionLimits {
        RegionLimits {
            max_children: self.root_limits.max_children,
            max_tasks: self.root_limits.max_tasks,
            max_obligations: self.root_limits.max_obligations,
            max_heap_bytes: self.root_limits.max_heap_bytes,
            curve_budget: None,
        }
    }

    /// Builds the runtime from this profile and checks the effective settings against it. Crate-private:
    /// only `enter` and the lab entry construct runtimes (INV-SUB-04).
    pub(crate) fn build(&self) -> Result<(Runtime, ProfileAttestation), Refusal> {
        self.validate_declared()?;
        let builder = match self.topology {
            Topology::CurrentThread => RuntimeBuilder::current_thread(),
            Topology::MultiThread { workers } => RuntimeBuilder::new().worker_threads(workers),
        };
        let spawn = if self.mailbox_spawn {
            SpawnAdmissionMode::Mailbox
        } else {
            SpawnAdmissionMode::Direct
        };
        let trace = if self.large_trace_storage {
            TraceStorageProfile::LargeMemory256G
        } else {
            TraceStorageProfile::Default
        };
        let runtime = builder
            .thread_stack_size(self.worker_stack_bytes)
            .global_queue_limit(self.global_queue_limit)
            .spawn_admission(spawn)
            .blocking_threads(self.blocking.min_threads, self.blocking.max_threads)
            .blocking_admission_policy(self.admission_policy())
            .blocking_thread_stack_size(self.blocking.thread_stack_bytes)
            .trace_storage_profile(trace)
            .root_region_limits(self.region_limits())
            .build()
            .map_err(|e| {
                refuse(
                    format!("the asupersync builder rejected the profile: {e}"),
                    "fix the declared bounds",
                )
            })?;
        let effective = EffectiveSettings::read(&runtime);
        let mismatches = self.mismatches(&effective, spawn, trace);
        if !mismatches.is_empty() {
            return Err(refuse(
                format!("effective-config mismatch: {}", mismatches.join("; ")),
                "declare the values the runtime actually applies (see the effective settings) and re-version",
            ));
        }
        let attestation = ProfileAttestation {
            name: self.name.clone(),
            version: self.version,
            canonical_text: self.canonical_text(),
            asupersync_rev: ASUPERSYNC_REV,
            runnable_grant: self.runnable_grant(),
            effective,
        };
        Ok((runtime, attestation))
    }

    fn mismatches(
        &self,
        e: &EffectiveSettings,
        spawn: SpawnAdmissionMode,
        trace: TraceStorageProfile,
    ) -> Vec<String> {
        let mut out = Vec::new();
        let mut check = |what: &str, declared: String, effective: String| {
            if declared != effective {
                out.push(format!("{what} declared {declared}, effective {effective}"));
            }
        };
        let workers = match self.topology {
            Topology::CurrentThread => 1,
            Topology::MultiThread { workers } => workers,
        };
        check(
            "worker_threads",
            workers.to_string(),
            e.worker_threads.to_string(),
        );
        check(
            "thread_stack_size",
            self.worker_stack_bytes.to_string(),
            e.worker_stack_bytes.to_string(),
        );
        check(
            "global_queue_limit",
            self.global_queue_limit.to_string(),
            e.global_queue_limit.to_string(),
        );
        check(
            "spawn_admission",
            format!("{spawn:?}"),
            e.spawn_admission.clone(),
        );
        check(
            "trace_storage_profile",
            format!("{trace:?}"),
            e.trace_storage.clone(),
        );
        check(
            "root_region_limits",
            format!("{:?}", Some(self.region_limits())),
            e.root_region_limits.clone(),
        );
        check(
            "blocking_threads",
            format!(
                "({}, {})",
                self.blocking.min_threads, self.blocking.max_threads
            ),
            format!("({}, {})", e.blocking_min, e.blocking_max),
        );
        let expected_pool = format!("{:?}", Some(self.admission_policy()));
        check(
            "blocking_admission_policy",
            expected_pool,
            e.blocking_admission.clone(),
        );
        if self.blocking.admission != BlockingAdmission::Forbidden
            && self.blocking.thread_stack_bytes != 0
        {
            check(
                "blocking_thread_stack_size",
                format!("{:?}", Some(self.blocking.thread_stack_bytes)),
                format!("{:?}", e.blocking_stack_bytes),
            );
        }
        if let Some(probe) = e.forbidden_probe
            && (!probe.refused || probe.threads_started != 0)
        {
            out.push(format!(
                "Forbidden pool admitted work or started threads: {probe:?}"
            ));
        }
        out
    }

    /// A general-capture reservation pool sized by this profile.
    #[must_use]
    pub fn capture_reservations(&self) -> CaptureReservations {
        CaptureReservations::new(self.captures)
    }

    /// The control and ledger-handoff reservation pool, separate from the general one.
    #[must_use]
    pub fn control_reservations(&self) -> CaptureReservations {
        CaptureReservations::new(self.control)
    }
}

fn refuse(reason: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::RuntimeProfile, reason, repair)
}

/// What a `Forbidden` pool did when entry probed it with one submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForbiddenProbe {
    /// The submission was refused with `BlockingSpawnErrorKind::Forbidden`.
    pub refused: bool,
    /// Blocking threads alive after the probe.
    pub threads_started: usize,
}

/// The settings the built runtime reports, read back after `build`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveSettings {
    /// `config().worker_threads`.
    pub worker_threads: usize,
    /// `config().thread_stack_size`.
    pub worker_stack_bytes: usize,
    /// `config().global_queue_limit`.
    pub global_queue_limit: usize,
    /// `config().spawn_admission`, debug-rendered.
    pub spawn_admission: String,
    /// `config().trace_storage_profile`, debug-rendered.
    pub trace_storage: String,
    /// `config().root_region_limits`, debug-rendered.
    pub root_region_limits: String,
    /// `config().blocking.min_threads`.
    pub blocking_min: usize,
    /// `config().blocking.max_threads`.
    pub blocking_max: usize,
    /// The pool's admission policy (`None` = no pool), debug-rendered.
    pub blocking_admission: String,
    /// The pool's requested thread stack bytes.
    pub blocking_stack_bytes: Option<usize>,
    /// Probe result when the pool is `Forbidden`.
    pub forbidden_probe: Option<ForbiddenProbe>,
}

impl EffectiveSettings {
    fn read(runtime: &Runtime) -> Self {
        let config = runtime.config();
        let pool = runtime.blocking_handle();
        let admission = pool
            .as_ref()
            .map(asupersync::runtime::BlockingPoolHandle::admission_policy);
        let forbidden_probe = match (&pool, admission) {
            (Some(handle), Some(BlockingAdmissionPolicy::Forbidden)) => {
                let refused = matches!(handle.try_spawn(|| ()), Err(e) if e.kind() == BlockingSpawnErrorKind::Forbidden);
                Some(ForbiddenProbe {
                    refused,
                    threads_started: handle.active_threads(),
                })
            }
            _ => None,
        };
        Self {
            worker_threads: config.worker_threads,
            worker_stack_bytes: config.thread_stack_size,
            global_queue_limit: config.global_queue_limit,
            spawn_admission: format!("{:?}", config.spawn_admission),
            trace_storage: format!("{:?}", config.trace_storage_profile),
            root_region_limits: format!("{:?}", config.root_region_limits),
            blocking_min: config.blocking.min_threads,
            blocking_max: config.blocking.max_threads,
            blocking_admission: format!("{admission:?}"),
            blocking_stack_bytes: pool
                .as_ref()
                .and_then(asupersync::runtime::BlockingPoolHandle::thread_stack_size),
            forbidden_probe,
        }
    }
}

/// The profile version bound to the runtime it built: the execution attestation entry records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileAttestation {
    /// Profile name.
    pub name: String,
    /// Profile version.
    pub version: u32,
    /// [`RuntimeProfile::canonical_text`] of the admitted profile.
    pub canonical_text: String,
    /// The asupersync revision linked.
    pub asupersync_rev: &'static str,
    /// Workers plus blocking threads the profile can hold.
    pub runnable_grant: usize,
    /// The effective settings, all equal to the declared ones.
    pub effective: EffectiveSettings,
}

#[derive(Debug, Default)]
struct ReservationState {
    captures: usize,
    bytes: usize,
    // Set only when a profile closes with captures still in flight.
    retiring: Option<(Allocator, LineageId)>,
}

/// Count-and-byte reservations taken before a capture is retained and released when its job retires, cancelled
/// captures included until retired (§42.2). Cloning shares the pool.
#[derive(Debug, Clone)]
pub struct CaptureReservations {
    limits: ReservationLimits,
    state: Arc<Mutex<ReservationState>>,
}

/// The pool is full: the caller backpressures or refuses; nothing was retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservationSaturated {
    /// Captures held when the request arrived.
    pub captures_held: usize,
    /// Bytes held when the request arrived.
    pub bytes_held: usize,
}

/// One held reservation; dropping it (when the job retires) releases it.
#[derive(Debug)]
pub struct CaptureGuard {
    bytes: usize,
    state: Arc<Mutex<ReservationState>>,
}

impl CaptureReservations {
    /// A pool with these limits.
    #[must_use]
    pub fn new(limits: ReservationLimits) -> Self {
        Self {
            limits,
            state: Arc::new(Mutex::new(ReservationState::default())),
        }
    }

    /// Reserves one capture of `bytes`, or reports saturation without retaining anything.
    ///
    /// # Errors
    /// [`ReservationSaturated`] when the count or byte bound would be exceeded.
    pub fn try_reserve(&self, bytes: usize) -> Result<CaptureGuard, ReservationSaturated> {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let fits = s.captures < self.limits.captures
            && s.bytes
                .checked_add(bytes)
                .is_some_and(|t| t <= self.limits.bytes);
        if !fits {
            return Err(ReservationSaturated {
                captures_held: s.captures,
                bytes_held: s.bytes,
            });
        }
        s.captures += 1;
        s.bytes += bytes;
        Ok(CaptureGuard {
            bytes,
            state: Arc::clone(&self.state),
        })
    }

    /// `(captures, bytes)` held now.
    #[must_use]
    pub fn held(&self) -> (usize, usize) {
        let s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (s.captures, s.bytes)
    }

    // The profile owns the only handle which can create more captures.
    // Hand the outstanding bytes to its guards at the same instant we count
    // them, so a racing drop is charged to exactly one side of the handoff.
    fn retire(&self, allocator: &Allocator, lineage: LineageId) -> u64 {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.bytes != 0 {
            s.retiring = Some((allocator.clone(), lineage));
        }
        u64::try_from(s.bytes).unwrap_or(u64::MAX)
    }

    /// The limits.
    #[must_use]
    pub fn limits(&self) -> ReservationLimits {
        self.limits
    }
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.captures -= 1;
        s.bytes -= self.bytes;
        let retiring = s.retiring.clone();
        drop(s);
        // Never acquire the allocator lock while holding the pool lock.
        if let Some((allocator, lineage)) = retiring {
            let bytes = u64::try_from(self.bytes).unwrap_or(u64::MAX);
            let _ = allocator.with_contract(lineage, |c| c.release_profile_bytes(bytes));
        }
    }
}

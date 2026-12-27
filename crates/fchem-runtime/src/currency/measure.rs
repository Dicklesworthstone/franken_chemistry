//! Clocks and in-process host measurements for charging (§46.7).
//!
//! The allocator charges wall against one lineage-wide clock ([`TickClock`]), so the intervals of successive
//! attempts (each under its own `enter`, whose runtime clock restarts) are comparable. [`ManualClock`] is the scaled
//! clock the gate arms use to reach 3600 s without running for an hour (BD-030.08 [U] default: a test clock).
//!
//! CPU and peak RSS are read from `/proc/self` on Linux: one process, no job boundary, so both are diagnostics
//! ([`Source::LinuxProcSelf`]); a `linux-cgroup2` boundary's `cpu.stat` is the authoritative source and is BD-606's.
//! Elsewhere they are unavailable and the caller charges the conservative estimate instead (E15).

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::{ClockPrecision, Source};

/// A monotonic clock reading elapsed time since its origin.
pub trait TickClock: Send + Sync + fmt::Debug {
    /// Elapsed time since the origin.
    fn elapsed(&self) -> Duration;
}

/// `std::time::Instant` since construction.
#[derive(Debug, Clone, Copy)]
pub struct MonotonicClock {
    origin: Instant,
}

impl MonotonicClock {
    /// Starts now.
    #[must_use]
    pub fn start() -> MonotonicClock {
        MonotonicClock {
            origin: Instant::now(),
        }
    }
}

impl TickClock for MonotonicClock {
    fn elapsed(&self) -> Duration {
        self.origin.elapsed()
    }
}

/// A clock that moves only when told to (scaled fixtures). Clones share the reading.
#[derive(Debug, Clone, Default)]
pub struct ManualClock {
    nanos: Arc<AtomicU64>,
}

impl ManualClock {
    /// At zero.
    #[must_use]
    pub fn new() -> ManualClock {
        ManualClock::default()
    }

    /// Moves the clock forward by `d`, saturating at the last representable nanosecond.
    pub fn advance(&self, d: Duration) {
        let n = u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
        self.nanos
            .update(Ordering::SeqCst, Ordering::SeqCst, |now| {
                now.saturating_add(n)
            });
    }
}

impl TickClock for ManualClock {
    fn elapsed(&self) -> Duration {
        Duration::from_nanos(self.nanos.load(Ordering::SeqCst))
    }
}

/// The Linux `/proc` clock-tick rate (`USER_HZ`). It is 100 on every mainstream Linux ABI; std exposes no `sysconf`,
/// and this crate links no libc, so the rate is a declared constant.
pub const USER_HZ: u64 = 100;

/// This process's user and system CPU from `/proc/self/stat`, converted (rounded up) to CPU ticks at `precision`.
/// `None` where `/proc` is unavailable (non-Linux): the caller then charges the conservative estimate.
#[must_use]
pub fn self_cpu_ticks(precision: ClockPrecision) -> Option<(u64, u64, Source)> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let (user, system) = parse_proc_stat(&stat)?;
    let to_ticks = |clk: u64| {
        let nanos = u128::from(clk) * (1_000_000_000 / u128::from(USER_HZ));
        u64::try_from(nanos.div_ceil(u128::from(precision.tick_nanos()))).unwrap_or(u64::MAX)
    };
    Some((to_ticks(user), to_ticks(system), Source::LinuxProcSelf))
}

/// `(utime, stime)` in `USER_HZ` ticks from a `/proc/<pid>/stat` line (fields 14 and 15; the command name may
/// contain spaces and parentheses, so fields are counted after its last `)`).
#[must_use]
pub fn parse_proc_stat(line: &str) -> Option<(u64, u64)> {
    let rest = &line[line.rfind(')')? + 1..];
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let utime = fields.get(11)?.parse().ok()?;
    let stime = fields.get(12)?.parse().ok()?;
    Some((utime, stime))
}

/// This process's peak resident set (`VmHWM`) in bytes from `/proc/self/status`: a diagnostic RSS peak, never the
/// charged-memory figure a boundary reports. `None` off Linux.
#[must_use]
pub fn self_rss_peak_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib.saturating_mul(1024))
}

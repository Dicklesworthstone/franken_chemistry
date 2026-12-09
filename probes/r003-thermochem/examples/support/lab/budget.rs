use super::LabError;
use std::cell::Cell;
use std::time::Instant;

/// Single-threaded, cooperatively sampled probe budget, never an OS-containment receipt.
pub struct Budget {
    start: Instant,
    wall_s: u64,
    polls: Cell<u64>,
    peak_mib: Cell<f64>,
    failure: Cell<bool>,
}

impl Budget {
    pub fn new(wall_s: u64) -> Result<Self, LabError> {
        let budget = Self {
            start: Instant::now(),
            wall_s,
            polls: Cell::new(0),
            peak_mib: Cell::new(0.0),
            failure: Cell::new(false),
        };
        budget.sample()?;
        Ok(budget)
    }
    fn sample(&self) -> Result<(), LabError> {
        let status = std::fs::read_to_string("/proc/self/status").map_err(|e| {
            LabError::new(
                "FCHEM-WK-BUDGET",
                format!("cannot sample Linux process memory: {e}"),
                "Run this probe on Linux with a readable /proc/self/status.",
                3,
            )
        })?;
        let kib = status
            .lines()
            .find_map(|line| line.strip_prefix("VmHWM:"))
            .and_then(|tail| tail.split_whitespace().next())
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v >= 0.0)
            .ok_or_else(|| {
                LabError::new(
                    "FCHEM-WK-BUDGET",
                    "missing peak resident memory measurement",
                    "Run with Linux process resource accounting available.",
                    3,
                )
            })?;
        self.peak_mib.set(self.peak_mib.get().max(kib / 1024.0));
        Ok(())
    }
    pub fn cancelled(&self) -> bool {
        let polls = self.polls.get().wrapping_add(1);
        self.polls.set(polls);
        if polls.is_multiple_of(1024) && self.sample().is_err() {
            self.failure.set(true);
        }
        self.failure.get()
            || self.start.elapsed().as_secs_f64() >= self.wall_s as f64
            || self.peak_mib.get() > 1024.0
    }
    pub fn check(&self) -> Result<(), LabError> {
        self.sample()?;
        if self.cancelled() {
            return Err(LabError::new(
                "FCHEM-WK-BUDGET",
                "shared probe wall or sampled memory budget exhausted",
                "Reduce the sample/channel count or choose an authorized wall budget within 3600 seconds.",
                3,
            ));
        }
        Ok(())
    }
    pub fn elapsed_ms(&self) -> u128 {
        self.start.elapsed().as_millis()
    }
    pub fn peak_mib(&self) -> f64 {
        self.peak_mib.get()
    }
    pub fn wall_s(&self) -> u64 {
        self.wall_s
    }
    pub fn remaining_s(&self) -> u64 {
        self.wall_s
            .saturating_sub(self.start.elapsed().as_secs())
            .max(1)
    }
}

//! Wall and CPU accounting with the missing-accounting rules (§46.7; R6X review E15; BD-602.03).
//!
//! - Observed intervals are charged exactly: the wall charge is the measure of the union of every recorded
//!   interval, so overlapping and concurrent intervals are deduplicated and sequential ones add.
//! - The full unknown portion of a reservation is charged (`Unresolved`), and a restart gap during which the group
//!   may have remained live is included (`RestartGap`); both are tagged: `estimated = union(all) - union(observed)`.
//!   Neither is charged zero CPU: each carries a conservative `cores × length` estimate ([`CpuLedger::estimate`]).
//! - Nothing is clipped: an overrun past a reservation or a cap stays in the charge and is reported as a breach.
//! - The ledgers are append-only, so a retry never clears a prior charge.
//!
//! Integer ticks at the declared clock precision throughout.

use super::Source;

/// A half-open interval `[start, end)` in ticks. A zero-length interval (`start == end`) charges nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Interval {
    /// First tick.
    pub start: u64,
    /// One past the last tick.
    pub end: u64,
}

impl Interval {
    /// `[start, end)`; an inverted pair is normalised to the zero-length interval at `start`.
    #[must_use]
    pub const fn new(start: u64, end: u64) -> Interval {
        Interval {
            start,
            end: if end < start { start } else { end },
        }
    }

    /// Its length in ticks.
    #[must_use]
    pub const fn len(self) -> u64 {
        self.end - self.start
    }

    /// Zero length.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.end == self.start
    }
}

/// The measure of the union of `intervals`, in ticks (sort, merge touching and overlapping runs, sum).
#[must_use]
pub fn union_measure(intervals: impl IntoIterator<Item = Interval>) -> u64 {
    let mut v: Vec<Interval> = intervals.into_iter().filter(|i| !i.is_empty()).collect();
    v.sort_unstable();
    let mut total = 0u64;
    let mut current: Option<Interval> = None;
    for i in v {
        current = match current {
            Some(c) if i.start <= c.end => Some(Interval::new(c.start, c.end.max(i.end))),
            Some(c) => {
                total = total.saturating_add(c.len());
                Some(i)
            }
            None => Some(i),
        };
    }
    total.saturating_add(current.map_or(0, Interval::len))
}

/// What a recorded wall interval is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WallBasis {
    /// A live attempt or reserved live-group interval that was observed: charged exactly.
    Observed,
    /// A reservation whose outcome is unknown: its full span is charged, tagged estimated.
    Unresolved,
    /// A restart gap during which the group may have remained live: charged, tagged estimated.
    RestartGap,
}

/// The elapsed-wall ledger of one lineage.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WallLedger {
    entries: Vec<(Interval, WallBasis)>,
}

impl WallLedger {
    /// Appends an interval.
    pub fn record(&mut self, interval: Interval, basis: WallBasis) {
        self.entries.push((interval, basis));
    }

    /// Every recorded interval, in order.
    #[must_use]
    pub fn entries(&self) -> &[(Interval, WallBasis)] {
        &self.entries
    }

    /// Measure of the union of the observed intervals.
    #[must_use]
    pub fn observed_ticks(&self) -> u64 {
        union_measure(
            self.entries
                .iter()
                .filter(|(_, b)| *b == WallBasis::Observed)
                .map(|(i, _)| *i),
        )
    }

    /// The charge: measure of the union of every interval, observed and estimated.
    #[must_use]
    pub fn charged_ticks(&self) -> u64 {
        union_measure(self.entries.iter().map(|(i, _)| *i))
    }

    /// The estimated part of the charge (what the unobserved intervals add beyond the observed union).
    #[must_use]
    pub fn estimated_ticks(&self) -> u64 {
        self.charged_ticks() - self.observed_ticks()
    }
}

/// One process's CPU in one attempt: user and system ticks (CPU-ticks: one tick of one core).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CpuSample {
    /// The process (a local index).
    pub process: u32,
    /// User CPU ticks.
    pub user: u64,
    /// System CPU ticks.
    pub system: u64,
    /// Where the figure came from.
    pub source: Source,
}

/// The CPU-seconds ledger: observed samples summed, unobserved processes charged conservatively.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CpuLedger {
    samples: Vec<CpuSample>,
    estimates: Vec<(u16, Interval)>,
    // CPU ticks still unobserved in attempts with a partial sample. This
    // remainder need not be a whole number of wall ticks on the job's cores.
    partial_estimate: u64,
}

impl CpuLedger {
    /// Appends an observed sample.
    pub fn observe(&mut self, sample: CpuSample) {
        self.samples.push(sample);
    }

    /// Appends a conservative charge for an unobserved process: `cores` × the interval's length.
    pub fn estimate(&mut self, cores: u16, interval: Interval) {
        self.estimates.push((cores, interval));
    }

    pub(super) fn estimate_remainder(&mut self, ticks: u64) {
        self.partial_estimate = self.partial_estimate.saturating_add(ticks);
    }

    /// The observed samples.
    #[must_use]
    pub fn samples(&self) -> &[CpuSample] {
        &self.samples
    }

    /// Sum of user + system over every sample (CPU seconds are summed, never unioned).
    #[must_use]
    pub fn observed_ticks(&self) -> u64 {
        self.samples.iter().fold(0u64, |a, s| {
            a.saturating_add(s.user).saturating_add(s.system)
        })
    }

    /// Sum of the conservative estimates.
    #[must_use]
    pub fn estimated_ticks(&self) -> u64 {
        self.estimates
            .iter()
            .fold(self.partial_estimate, |a, (c, i)| {
                a.saturating_add(u64::from(*c).saturating_mul(i.len()))
            })
    }

    /// Observed plus estimated.
    #[must_use]
    pub fn charged_ticks(&self) -> u64 {
        self.observed_ticks().saturating_add(self.estimated_ticks())
    }

    /// Any diagnostic sample takes precedence. Estimates and declared
    /// samples limit the remaining charge to declared provenance.
    #[must_use]
    pub fn weakest_source(&self) -> Source {
        self.samples
            .iter()
            .map(|s| s.source)
            .find(|s| s.is_diagnostic())
            .or_else(|| {
                (self.estimated_ticks() > 0
                    || self.samples.iter().any(|s| s.source == Source::Declared))
                .then_some(Source::Declared)
            })
            .or_else(|| self.samples.first().map(|s| s.source))
            .unwrap_or(Source::Declared)
    }
}

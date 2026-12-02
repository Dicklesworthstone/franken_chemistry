//! The §42.4 mapping from RULE 1.1 envelopes to asupersync's `Budget`, and `meet` at every nesting point.
//!
//! | `Budget` field | meaning | set from |
//! |---|---|---|
//! | `deadline` | min(run start + remaining lineage wall, study deadline, session deadline) | envelope `wall` less the lineage's charge |
//! | `poll_quota` | polls per slice on orchestration tasks | the asupersync default; not a resource cap |
//! | `cost_quota` | declared work units | `study.estimate` |
//! | `priority` | interactive reads > study runs > background | verb class |
//!
//! `mem_bytes` and `cores` have no `Budget` field; they stay in the [`Envelope`] and are enforced outside
//! asupersync (§46.3, BD-030). asupersync budgets are advisory: a task that never checkpoints is not stopped.

pub mod kernel;

use std::time::Duration;

use asupersync::Budget;
use asupersync::types::Time;

use crate::envelope::Envelope;

/// The verb class a run was admitted under; it fixes the scheduling priority (§42.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerbClass {
    /// Interactive reads (highest).
    InteractiveRead,
    /// Study runs.
    StudyRun,
    /// Background work: bench, replay (lowest).
    Background,
}

impl VerbClass {
    /// asupersync priority (0 lowest, 255 highest), strictly ordered interactive > study > background.
    #[must_use]
    pub const fn priority(self) -> u8 {
        match self {
            Self::InteractiveRead => 192,
            Self::StudyRun => 128,
            Self::Background => 64,
        }
    }
}

/// Everything the §42.4 mapping reads for one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunBudgetInputs {
    /// When the run starts, on the runtime's clock.
    pub run_start: Time,
    /// The lineage's envelope.
    pub envelope: Envelope,
    /// Wall time already charged to the lineage by earlier attempts (§46.2; charging itself is BD-030).
    pub lineage_charged: Duration,
    /// The study region's deadline, if any.
    pub study_deadline: Option<Time>,
    /// The session region's deadline (its lease expiry), if any.
    pub session_deadline: Option<Time>,
    /// Declared work units from `study.estimate`, if any.
    pub cost_estimate: Option<u64>,
    /// The verb class.
    pub verb: VerbClass,
}

/// Saturating conversion of a duration to the nanoseconds asupersync's `Time` counts.
#[must_use]
pub fn duration_nanos(d: Duration) -> u64 {
    u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)
}

/// Run start plus the lineage's remaining wall.
#[must_use]
pub fn lineage_deadline(run_start: Time, envelope: &Envelope, charged: Duration) -> Time {
    run_start.saturating_add_nanos(duration_nanos(envelope.remaining_wall(charged)))
}

/// The §42.4 mapping for one run.
#[must_use]
pub fn map_run_budget(inputs: &RunBudgetInputs) -> Budget {
    let mut deadline = lineage_deadline(inputs.run_start, &inputs.envelope, inputs.lineage_charged);
    for outer in [inputs.study_deadline, inputs.session_deadline]
        .into_iter()
        .flatten()
    {
        deadline = deadline.min(outer);
    }
    let budget = Budget::new()
        .with_deadline(deadline)
        .with_priority(inputs.verb.priority());
    match inputs.cost_estimate {
        Some(units) => budget.with_cost_quota(units),
        None => budget,
    }
}

/// The nesting rule: the tighter wins on every field (asupersync `Budget::meet` at the pinned revision).
#[must_use]
pub fn meet(outer: Budget, inner: Budget) -> Budget {
    outer.meet(inner)
}

/// `meet` folded over nesting levels, outermost first; the empty nest is `Budget::INFINITE`.
#[must_use]
pub fn nest(levels: impl IntoIterator<Item = Budget>) -> Budget {
    levels.into_iter().fold(Budget::INFINITE, meet)
}

/// Whether `after` is looser than `before` on any field, in asupersync's order: a later or absent deadline,
/// a larger poll or cost quota, an absent cost quota, or a lower priority.
#[must_use]
pub fn loosens(before: &Budget, after: &Budget) -> bool {
    let deadline = match (before.deadline, after.deadline) {
        (Some(b), Some(a)) => a > b,
        (Some(_), None) => true,
        (None, _) => false,
    };
    let cost = match (before.cost_quota, after.cost_quota) {
        (Some(b), Some(a)) => a > b,
        (Some(_), None) => true,
        (None, _) => false,
    };
    deadline || cost || after.poll_quota > before.poll_quota || after.priority < before.priority
}

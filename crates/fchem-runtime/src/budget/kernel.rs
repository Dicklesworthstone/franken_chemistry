//! The cooperative layer of §46.3 (row 2; BD-030.02): `KernelBudget { wall, steps, bytes }` checked at every
//! `Checkpoint`, and an arena that refuses allocations past `bytes`.
//!
//! [`BudgetedCheckpoint`] wraps the kernel's checkpoint. Each call is one step: call `k` succeeds only while
//! `k <= steps` and the elapsed wall (on the runtime's clock) is below `wall`, and only after an arena refusal has not
//! been observed; otherwise the kernel stops there with a typed cause (`CostBudget`, `Deadline`, `MemoryBudget`), and
//! the refusal is sticky. [`KernelArena`] is reached through `Checkpoint::arena`. `Budget.deadline` is set on every
//! region by the region tree's `meet` (§42.3). This catches well-behaved kernels cheaply; a kernel that stops
//! checkpointing is not caught here (the M1 process half, BD-183).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use crate::checkpoint::{CancelCause, Cancelled, Checkpoint};
use crate::envelope::KernelBudget;

/// An allocation the arena refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArenaRefused {
    /// Bytes asked for.
    pub requested: u64,
    /// Bytes held when it was asked.
    pub held: u64,
    /// The arena's limit (`KernelBudget.bytes`).
    pub limit: u64,
}

/// A byte arena bounded by `KernelBudget.bytes`. Clones share the account.
#[derive(Debug, Clone)]
pub struct KernelArena {
    limit: u64,
    held: Arc<AtomicU64>,
    refused: Arc<AtomicBool>,
}

/// Bytes held from an arena; dropping it returns them.
#[derive(Debug)]
pub struct ArenaLease {
    arena: KernelArena,
    bytes: u64,
}

impl ArenaLease {
    /// Bytes held.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for ArenaLease {
    fn drop(&mut self) {
        self.arena.held.fetch_sub(self.bytes, Ordering::AcqRel);
    }
}

impl KernelArena {
    /// An arena of `limit` bytes.
    #[must_use]
    pub fn new(limit: u64) -> KernelArena {
        KernelArena {
            limit,
            held: Arc::new(AtomicU64::new(0)),
            refused: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Takes `bytes`, or refuses without taking anything when the total would pass the limit. A refusal is
    /// remembered: the kernel's next checkpoint stops it.
    ///
    /// # Errors
    /// [`ArenaRefused`] past the limit.
    pub fn try_alloc(&self, bytes: u64) -> Result<ArenaLease, ArenaRefused> {
        let mut held = self.held.load(Ordering::Acquire);
        loop {
            let Some(total) = held.checked_add(bytes).filter(|t| *t <= self.limit) else {
                self.refused.store(true, Ordering::Release);
                return Err(ArenaRefused {
                    requested: bytes,
                    held,
                    limit: self.limit,
                });
            };
            match self
                .held
                .compare_exchange(held, total, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => {
                    return Ok(ArenaLease {
                        arena: self.clone(),
                        bytes,
                    });
                }
                Err(now) => held = now,
            }
        }
    }

    /// Bytes held now.
    #[must_use]
    pub fn held(&self) -> u64 {
        self.held.load(Ordering::Acquire)
    }

    /// The limit.
    #[must_use]
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// Whether an allocation was refused.
    #[must_use]
    pub fn refused(&self) -> bool {
        self.refused.load(Ordering::Acquire)
    }
}

/// A checkpoint that enforces a [`KernelBudget`] around an inner checkpoint.
pub struct BudgetedCheckpoint<'a> {
    inner: &'a mut dyn Checkpoint,
    budget: KernelBudget,
    elapsed: Box<dyn Fn() -> Duration + 'a>,
    steps: u64,
    arena: KernelArena,
    observed: Option<Cancelled>,
}

impl std::fmt::Debug for BudgetedCheckpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BudgetedCheckpoint")
            .field("budget", &self.budget)
            .field("steps", &self.steps)
            .field("arena", &self.arena)
            .field("observed", &self.observed)
            .finish_non_exhaustive()
    }
}

impl<'a> BudgetedCheckpoint<'a> {
    /// Wraps `inner` with `budget`; `elapsed` reads the kernel's elapsed wall on the runtime's clock.
    #[must_use]
    pub fn new(
        inner: &'a mut dyn Checkpoint,
        budget: KernelBudget,
        elapsed: Box<dyn Fn() -> Duration + 'a>,
    ) -> BudgetedCheckpoint<'a> {
        BudgetedCheckpoint {
            inner,
            budget,
            elapsed,
            steps: 0,
            arena: KernelArena::new(budget.bytes),
            observed: None,
        }
    }

    /// Checkpoint calls so far.
    #[must_use]
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The refusal observed, if any.
    #[must_use]
    pub fn observed(&self) -> Option<Cancelled> {
        self.observed
    }

    /// The budget.
    #[must_use]
    pub fn budget(&self) -> KernelBudget {
        self.budget
    }

    fn limit_hit(&self) -> Option<CancelCause> {
        if self.steps > self.budget.steps {
            Some(CancelCause::CostBudget)
        } else if (self.elapsed)() >= self.budget.wall {
            Some(CancelCause::Deadline)
        } else if self.arena.refused() {
            Some(CancelCause::MemoryBudget)
        } else {
            None
        }
    }
}

impl Checkpoint for BudgetedCheckpoint<'_> {
    fn checkpoint(&mut self) -> Result<(), Cancelled> {
        if let Some(seen) = self.observed {
            return Err(seen);
        }
        self.steps = self.steps.saturating_add(1);
        let result = match self.limit_hit() {
            Some(cause) => Err(Cancelled { cause }),
            None => self.inner.checkpoint(),
        };
        if let Err(seen) = result {
            self.observed = Some(seen);
        }
        result
    }

    fn arena(&self) -> Option<&KernelArena> {
        Some(&self.arena)
    }
}

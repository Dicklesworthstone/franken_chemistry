//! `RuntimeProfile` reservations through the one allocator (§42.2, §46.7; BD-030.06).
//!
//! Opening a profile's reservations charges its scheduler, blocking and control capacity to the lineage's contract
//! before any of it is used: execution workers as runnable threads (≤ the envelope's cores, else refused) and
//! `Execution` kernel tasks, blocking threads as I/O-blocked threads and `Blocking` tasks, and control and
//! ledger-handoff capacity as `Control` tasks, reserved in their own pool outside the general blocking queue, so a
//! control capture is admitted when the general queue is full. Caller-waiting counts and retained bytes are the
//! profile's two `CaptureReservations` pools; their retained bytes are charged to the lineage's memory as a reserved,
//! unobserved figure (inside the group peak, never added to it). A capture's reservation is released when its job
//! retires (its guard drops); closing returns the live counts, and the contract keeps the peaks.

use crate::currency::TaskClass;
use crate::currency::allocator::Allocator;
use crate::envelope::LineageId;
use crate::error::ResourceError;
use crate::profile::{
    BlockingAdmission, CaptureGuard, CaptureReservations, ReservationSaturated, RuntimeProfile,
    Topology,
};

/// What a profile reserves, by class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservedCapacity {
    /// Scheduler workers (runnable execution threads).
    pub workers: u16,
    /// Blocking threads (I/O-blocked; zero when blocking is forbidden).
    pub blocking: u16,
    /// Control and ledger-handoff captures.
    pub control: u64,
    /// General captures.
    pub captures: u64,
    /// Retained bytes across both pools.
    pub retained_bytes: u64,
}

impl ReservedCapacity {
    /// The capacity `profile` declares.
    #[must_use]
    pub fn of(profile: &RuntimeProfile) -> ReservedCapacity {
        let workers = match profile.topology {
            Topology::CurrentThread => 1,
            Topology::MultiThread { workers } => workers,
        };
        let blocking = match profile.blocking.admission {
            BlockingAdmission::Forbidden => 0,
            _ => profile.blocking.max_threads,
        };
        let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let to_u64 = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        ReservedCapacity {
            workers: to_u16(workers),
            blocking: to_u16(blocking),
            control: to_u64(profile.control.captures),
            captures: to_u64(profile.captures.captures),
            retained_bytes: to_u64(profile.captures.bytes)
                .saturating_add(to_u64(profile.control.bytes)),
        }
    }
}

/// A profile's reservations, charged to one lineage.
#[derive(Debug)]
pub struct ProfileReservations {
    allocator: Allocator,
    lineage: LineageId,
    capacity: ReservedCapacity,
    general: CaptureReservations,
    control: CaptureReservations,
    open: bool,
}

impl ProfileReservations {
    /// Reserves `profile`'s capacity against `lineage` (opened in `allocator`).
    ///
    /// # Errors
    /// `LineageExhausted(ChargedMemory)` if the two pools exceed the memory cap, `OverGrant(Threads)`
    /// when the workers exceed the available cores, or `Unknown` for an unopened lineage.
    /// Nothing is charged on error.
    pub fn open(
        allocator: &Allocator,
        lineage: LineageId,
        profile: &RuntimeProfile,
    ) -> Result<ProfileReservations, ResourceError> {
        let capacity = ReservedCapacity::of(profile);
        allocator.with_contract(lineage, |c| {
            c.acquire_profile(capacity.workers, capacity.blocking, capacity.retained_bytes)?;
            c.acquire_tasks(TaskClass::Execution, u64::from(capacity.workers));
            c.acquire_tasks(TaskClass::Blocking, u64::from(capacity.blocking));
            c.acquire_tasks(TaskClass::Control, capacity.control);
            Ok::<(), ResourceError>(())
        })??;
        Ok(ProfileReservations {
            allocator: allocator.clone(),
            lineage,
            capacity,
            general: profile.capture_reservations(),
            control: profile.control_reservations(),
            open: true,
        })
    }

    /// What was reserved.
    #[must_use]
    pub fn capacity(&self) -> ReservedCapacity {
        self.capacity
    }

    /// A general (caller-waiting) capture of `bytes`.
    ///
    /// # Errors
    /// [`ReservationSaturated`] when the general pool is full; nothing is retained.
    pub fn capture(&self, bytes: usize) -> Result<CaptureGuard, ReservationSaturated> {
        self.general.try_reserve(bytes)
    }

    /// A control or ledger-handoff capture of `bytes`, from the separate control pool.
    ///
    /// # Errors
    /// [`ReservationSaturated`] when the control pool is full; nothing is retained.
    pub fn control(&self, bytes: usize) -> Result<CaptureGuard, ReservationSaturated> {
        self.control.try_reserve(bytes)
    }

    /// `(captures, bytes)` held in the general pool.
    #[must_use]
    pub fn general_held(&self) -> (usize, usize) {
        self.general.held()
    }

    /// `(captures, bytes)` held in the control pool.
    #[must_use]
    pub fn control_held(&self) -> (usize, usize) {
        self.control.held()
    }

    /// Returns the live thread and task counts to the contract (the peaks stay charged).
    pub fn close(mut self) {
        self.release();
    }

    fn release(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        let cap = self.capacity;
        let held = self.general.retire(&self.allocator, self.lineage)
            + self.control.retire(&self.allocator, self.lineage);
        let _ = self.allocator.with_contract(self.lineage, |c| {
            c.release_profile_bytes(cap.retained_bytes - held);
            c.release_threads(cap.workers, cap.blocking);
            c.release_tasks(TaskClass::Execution, u64::from(cap.workers));
            c.release_tasks(TaskClass::Blocking, u64::from(cap.blocking));
            c.release_tasks(TaskClass::Control, cap.control);
        });
    }
}

impl Drop for ProfileReservations {
    fn drop(&mut self) {
        self.release();
    }
}

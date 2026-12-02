//! `fchem-runtime`: the sole asupersync `Cx` constructor, the §42.3 region tree, the §42.4 budget mapping to
//! RULE 1.1 envelopes, the versioned `RuntimeProfile` and the lab entry (plan §42; BD-028, BD-029).
//!
//! Layer L0, Airlock group, crate 24 of §44.2: no `fchem-*` dependency; FD-16 (asupersync) is its only one.
//! It carries no claim, colour or grant. It bounds work cooperatively; a hard limit exists only through a
//! qualified host class's execution boundary (§46.3, §46.6).
#![forbid(unsafe_code)]

pub mod budget;
pub mod campaign;
pub mod checkpoint;
pub mod currency;
pub mod enter;
pub mod envelope;
pub mod error;
pub mod host;
pub mod lab;
pub mod lineage;
pub mod profile;
pub mod region;

pub use budget::{RunBudgetInputs, VerbClass, map_run_budget, meet};
pub use checkpoint::{CancelCause, Cancelled, Checkpoint};
pub use currency::allocator::{Allocator, Share};
pub use currency::{Charge, Charges, ClockPrecision, Currency, ResourceContract};
pub use enter::{Attested, RuntimeConfig, enter, enter_attested, run_bounded};
pub use envelope::threads::{RAYON_NUM_THREADS, ThreadEnv, ensure_thread_env};
pub use envelope::{
    ContentHash, Envelope, KernelBudget, LineageId, RULE_1_1, RunId, SessionId, StudyId,
};
pub use error::{FchemError, Lifecycle, Refusal, RefusalCode, ResourceError};
pub use lab::{LabReport, LabRun};
pub use profile::{ProfileAttestation, RuntimeProfile};
pub use region::{
    KernelEnd, Lease, RunClosure, RunRegion, SessionRegion, StudyPolicy, StudyRegion,
};

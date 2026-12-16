//! FW-56.03 planted fixture: a status any caller can assign. `check-status-fields` must fail on it.

/// A result any caller can mark verified without running anything.
pub struct Check {
    /// What was checked.
    pub subject: String,
    /// Planted: assignable from outside the module.
    pub verified: bool,
}

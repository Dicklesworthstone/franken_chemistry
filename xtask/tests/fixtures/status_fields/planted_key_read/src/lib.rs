//! FW-56.03 planted fixture: a weighing record whose input says `status = "compatible"`, and a reader that
//! accepts it as the slot status instead of recomputing compatibility. `check-status-fields` must fail on it.

/// A weighed slot's status.
pub enum SlotStatus {
    /// Compatible with the recipe.
    Compatible,
    /// Not compatible.
    Incompatible,
}

/// Read a slot status from a weighing record's `status` value.
pub fn read_status(status: &str) -> Result<SlotStatus, String> {
    match status {
        // Planted: the record asserts compatibility and the reader takes its word for it.
        "compatible" => Ok(SlotStatus::Compatible),
        "incompatible" => Ok(SlotStatus::Incompatible),
        other => Err(format!("unknown status `{other}`")),
    }
}

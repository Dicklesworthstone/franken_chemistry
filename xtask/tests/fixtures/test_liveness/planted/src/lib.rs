//! FW-60.04 planted fixture: production code with placeholders, and a library function whose `debug_assert!`
//! must not make a test that only calls it look like a check.

/// Not written yet.
pub fn later() -> u8 {
    todo!()
}

/// Never will be.
pub fn never() {
    unimplemented!("no")
}

/// Has an internal invariant check, which tests the library, not the caller's claim.
pub fn halve(x: u32) -> u32 {
    debug_assert!(x % 2 == 0);
    x / 2
}

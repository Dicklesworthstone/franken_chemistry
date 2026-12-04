#![forbid(unsafe_code)]

pub const fn derived_value() -> u64 {
    fixture_crate_a::base_value() + 1
}

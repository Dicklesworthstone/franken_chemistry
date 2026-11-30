#![forbid(unsafe_code)]
//! Planted defect (PD-455, INV-WEDGE-01): `cfg(feature = "softtouch")` in a generic crate.
//! Must fail the identifier lint.

#[cfg(feature = "softtouch")]
pub fn tuned_modulus_mpa() -> f64 {
    0.09
}

#[cfg(not(feature = "softtouch"))]
pub fn tuned_modulus_mpa() -> f64 {
    1.0
}

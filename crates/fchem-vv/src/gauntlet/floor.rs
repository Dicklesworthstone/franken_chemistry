//! Detection floors of numerical gates (FW-60.01).
//!
//! A planted residual shows that a gate fails at one magnitude. It does not show the smallest defect the gate can see.
//! The sweep scales a gate's registered planted defect to [`FLOOR_FACTORS`] times its bound and records which
//! magnitudes the gate detects. The detection floor is the smallest detected magnitude.
//!
//! The bound is the precision the gate's claim states. A gate that does what its entry says passes everything below
//! the bound and fails everything above it, so its floor is the first sweep point above the bound,
//! [`FLOOR_STEP`] times the bound. A floor coarser than that means the gate misses defects its claim says it catches,
//! and [`check_floor`] refuses it. So does a floor at or below the bound, which means the gate rejects outputs its
//! claim accepts.
//!
//! What a sweep does NOT show: detection between grid points, and detection of defects with a shape other than the
//! registered planted one.

use super::exceeds;

/// Sweep points as multiples of the gate's bound (FW-60.01).
pub const FLOOR_FACTORS: [f64; 6] = [0.1, 0.5, 0.9, 1.1, 2.0, 10.0];

/// The first sweep factor above 1: the coarsest floor a gate that honours its bound can report.
pub const FLOOR_STEP: f64 = 1.1;

/// One sweep: each planted magnitude and whether the gate detected it, in increasing magnitude.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorSweep {
    /// `(magnitude, detected)` pairs.
    pub points: Vec<(f64, bool)>,
}

impl FloorSweep {
    /// Run `detects` on a defect of magnitude `factor × bound` for every factor in [`FLOOR_FACTORS`].
    pub fn run(bound: f64, mut detects: impl FnMut(f64) -> bool) -> FloorSweep {
        let points = FLOOR_FACTORS
            .iter()
            .map(|f| {
                let magnitude = f * bound;
                (magnitude, detects(magnitude))
            })
            .collect();
        FloorSweep { points }
    }

    /// The smallest detected magnitude, if any.
    #[must_use]
    pub fn floor(&self) -> Option<f64> {
        self.points.iter().find(|(_, d)| *d).map(|(m, _)| *m)
    }

    /// True when every magnitude above a detected one is also detected. A sweep that is not monotone has no floor that
    /// means anything.
    #[must_use]
    pub fn monotone(&self) -> bool {
        self.points.iter().skip_while(|(_, d)| !*d).all(|(_, d)| *d)
    }

    /// The sweep's floor, refused when nothing was detected, when detection is not monotone, or when
    /// [`check_floor`] refuses it.
    pub fn checked_floor(&self, bound: f64) -> Result<f64, String> {
        let floor = self.floor().ok_or_else(|| {
            format!(
                "nothing detected up to {} times the bound",
                FLOOR_FACTORS[5]
            )
        })?;
        if !self.monotone() {
            return Err(format!(
                "detection is not monotone in the planted magnitude: {:?}",
                self.points
            ));
        }
        check_floor(bound, floor)?;
        Ok(floor)
    }
}

/// A recorded floor agrees with the gate's bound: above it, and no coarser than [`FLOOR_STEP`] times it. NaN fails.
pub fn check_floor(bound: f64, floor: f64) -> Result<(), String> {
    if !exceeds(floor, bound) || floor.is_nan() {
        return Err(format!(
            "detection floor {floor} is not above the bound {bound}: the gate rejects what its claim accepts"
        ));
    }
    if exceeds(floor, FLOOR_STEP * bound) {
        return Err(format!(
            "detection floor {floor} is coarser than {FLOOR_STEP} times the bound {bound}: the gate misses defects \
             its claim says it catches"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gate_that_honours_its_bound_floors_at_the_first_point_above_it() {
        let sweep = FloorSweep::run(0.2, |m| exceeds(m, 0.2));
        assert_eq!(
            sweep.points.iter().map(|p| p.1).collect::<Vec<_>>(),
            [false, false, false, true, true, true]
        );
        assert_eq!(sweep.checked_floor(0.2), Ok(FLOOR_STEP * 0.2));
    }

    #[test]
    fn an_inflated_bound_floors_above_the_claim_and_fails() {
        let sweep = FloorSweep::run(0.2, |m| exceeds(m, 0.5));
        assert_eq!(sweep.floor(), Some(10.0 * 0.2));
        let err = sweep.checked_floor(0.2).unwrap_err();
        assert!(err.contains("coarser"), "{err}");
    }

    #[test]
    fn a_gate_tighter_than_its_bound_fails() {
        let sweep = FloorSweep::run(0.2, |m| exceeds(m, 0.15));
        assert_eq!(sweep.floor(), Some(0.9 * 0.2));
        assert!(sweep.checked_floor(0.2).unwrap_err().contains("not above"));
    }

    #[test]
    fn a_dead_gate_and_a_non_monotone_gate_have_no_floor() {
        assert!(
            FloorSweep::run(0.2, |_| false)
                .checked_floor(0.2)
                .unwrap_err()
                .contains("nothing detected")
        );
        let blip = FloorSweep::run(0.2, |m| (m - 0.22).abs() < 1e-9);
        assert!(blip.checked_floor(0.2).unwrap_err().contains("monotone"));
    }

    #[test]
    fn check_floor_brackets_the_bound() {
        assert!(check_floor(0.2, 0.22).is_ok());
        assert!(check_floor(0.2, 0.2).is_err());
        assert!(check_floor(0.2, 0.23).is_err());
        assert!(check_floor(0.2, f64::NAN).is_err());
    }
}

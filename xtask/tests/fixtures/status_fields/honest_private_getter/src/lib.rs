//! FW-56.03 honest fixture: the status is a private field set only by the computation, read through a getter.
//! `check-status-fields` must pass it.

/// A slot weighed against its tolerance.
pub struct Weighed {
    mass_g: f64,
    lo_g: f64,
    hi_g: f64,
    compatible: bool,
}

impl Weighed {
    /// Weigh `mass_g` against `[lo_g, hi_g]`: compatibility is computed here and nowhere else.
    #[must_use]
    pub fn new(mass_g: f64, lo_g: f64, hi_g: f64) -> Weighed {
        Weighed { mass_g, lo_g, hi_g, compatible: lo_g <= mass_g && mass_g <= hi_g }
    }

    /// Whether the weighed mass lies within the tolerance.
    #[must_use]
    pub fn compatible(&self) -> bool {
        self.compatible
    }

    /// The weighed mass.
    #[must_use]
    pub fn mass_g(&self) -> f64 {
        self.mass_g
    }

    /// The tolerance.
    #[must_use]
    pub fn window_g(&self) -> (f64, f64) {
        (self.lo_g, self.hi_g)
    }
}

/// An incompatible slot is refused by key: a status offered by input is never accepted.
pub fn read_status(status: &str) -> Result<(), String> {
    match status {
        "compatible" => Err("compatibility is computed from the weighing, not read from the record".to_owned()),
        _ => Ok(()),
    }
}

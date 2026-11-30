#![forbid(unsafe_code)]
//! Honest control for PD-455 (INV-WEDGE-01): a generic public `FoamMorphology` type with declared
//! physical scope and explicit task-dependent inputs, consumed by two unrelated journey fixtures.

/// Declared physical scope for open- and closed-cell cellular solids.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicalScope {
    pub porosity_min: f64,
    pub porosity_max: f64,
    pub cell_diameter_um_min: f64,
    pub cell_diameter_um_max: f64,
}

/// Explicit physical inputs passed by any consuming journey or protocol.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoamMorphology {
    pub scope: PhysicalScope,
    pub porosity: f64,
    pub cell_diameter_um: f64,
    pub open_cell_fraction: f64,
    pub solid_density_kg_m3: f64,
}

impl FoamMorphology {
    #[must_use]
    pub fn in_scope(&self) -> bool {
        (self.scope.porosity_min..=self.scope.porosity_max).contains(&self.porosity)
            && (self.scope.cell_diameter_um_min..=self.scope.cell_diameter_um_max)
                .contains(&self.cell_diameter_um)
            && (0.0..=1.0).contains(&self.open_cell_fraction)
            && self.solid_density_kg_m3 > 0.0
    }

    /// Apparent bulk density from solid density and explicit porosity.
    #[must_use]
    pub fn bulk_density_kg_m3(&self) -> f64 {
        self.solid_density_kg_m3 * (1.0 - self.porosity)
    }
}

//! Conditional Gibson–Ashby cellular scaling (plan §16.1, Appendix E.9).
//!
//! Relative density is rho_foam/rho_matrix. For closed cells, phi is the
//! fraction of solid in the cell edges, so the face term contains 1-phi.
//! Coefficients and the density domain are explicit declarations. There is no
//! pneumatic contribution, strain evolution, frequency law or shear conversion.

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};

use crate::{domain, fraction_input};

pub const CORRESPONDENCE_ASSUMPTION: &str = "The same real cellular factor multiplies the matrix Young storage and loss moduli at the same frequency, temperature and state; pneumatic and finite-strain effects are excluded.";

fn sourced_nonnegative(value: &QuantityInput, name: &str) -> Result<()> {
    if value.bounds().lo() < Rational::ZERO {
        return Err(domain(
            format!("{name} requires nonnegative bounds"),
            "Supply a nonnegative material-property support in the stated units.",
        ));
    }
    if value.kind() == InputKind::Command {
        return Err(domain(
            format!("{name} requires a sourced material-property declaration"),
            "Provide a measurement, specification, derived record, or explicitly illustrative source.",
        ));
    }
    Ok(())
}

fn endpoint(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::CellularEndpoint,
        reason,
        "Declare a maximum relative density below one and stay inside it, or supply coefficients and edge-fraction support that recover the solid exactly at relative density one.",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellularKind {
    OpenCell,
    ClosedCell,
}

impl CellularKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenCell => "open-cell",
            Self::ClosedCell => "closed-cell",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
    Open {
        c1: QuantityInput,
    },
    Closed {
        c1: QuantityInput,
        c_face: QuantityInput,
        edge_solid_fraction: QuantityInput,
    },
}

/// A sourced model card with a checked density domain. Supports are independent
/// except that phi and 1-phi are the same edge-fraction variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellularModel {
    form: Form,
    max_relative_density: Rational,
}

impl CellularModel {
    pub fn open_cell(c1: QuantityInput, max_relative_density: Rational) -> Result<Self> {
        sourced_nonnegative(&c1, "open-cell bending coefficient C1")?;
        Self::checked(Form::Open { c1 }, max_relative_density)
    }

    pub fn closed_cell(
        c1: QuantityInput,
        c_face: QuantityInput,
        edge_solid_fraction: QuantityInput,
        max_relative_density: Rational,
    ) -> Result<Self> {
        sourced_nonnegative(&c1, "closed-cell bending coefficient C1")?;
        sourced_nonnegative(&c_face, "closed-cell face coefficient Cface")?;
        sourced_nonnegative(&edge_solid_fraction, "fraction of solid in cell edges")?;
        fraction_input(&edge_solid_fraction, "fraction of solid in cell edges")?;
        Self::checked(
            Form::Closed {
                c1,
                c_face,
                edge_solid_fraction,
            },
            max_relative_density,
        )
    }

    fn checked(form: Form, max_relative_density: Rational) -> Result<Self> {
        if max_relative_density <= Rational::ZERO || max_relative_density > Rational::ONE {
            return Err(domain(
                "maximum relative density must lie in (0, 1]",
                "Declare the upper relative-density limit of this cellular model.",
            ));
        }
        let model = Self {
            form,
            max_relative_density,
        };
        if max_relative_density == Rational::ONE {
            let solid = model.factor_on(RationalInterval::point(Rational::ONE))?;
            if solid != RationalInterval::point(Rational::ONE) {
                return Err(endpoint(format!(
                    "the cellular card's solid endpoint spans {solid}, not exactly one over its entire parameter support"
                )));
            }
        }
        Ok(model)
    }

    pub const fn kind(&self) -> CellularKind {
        match self.form {
            Form::Open { .. } => CellularKind::OpenCell,
            Form::Closed { .. } => CellularKind::ClosedCell,
        }
    }
    pub fn c1(&self) -> &QuantityInput {
        match &self.form {
            Form::Open { c1 } | Form::Closed { c1, .. } => c1,
        }
    }
    pub fn c_face(&self) -> Option<&QuantityInput> {
        match &self.form {
            Form::Open { .. } => None,
            Form::Closed { c_face, .. } => Some(c_face),
        }
    }
    pub fn edge_solid_fraction(&self) -> Option<&QuantityInput> {
        match &self.form {
            Form::Open { .. } => None,
            Form::Closed {
                edge_solid_fraction,
                ..
            } => Some(edge_solid_fraction),
        }
    }
    pub fn max_relative_density(&self) -> Rational {
        self.max_relative_density
    }

    /// Exact model-factor enclosure on a sourced relative-density support.
    pub fn evaluate(&self, relative_density: QuantityInput) -> Result<CellularScaling> {
        sourced_nonnegative(&relative_density, "relative density rho_foam/rho_matrix")?;
        if relative_density.bounds().hi() > self.max_relative_density {
            return Err(endpoint(format!(
                "relative-density support {} exceeds the declared maximum {}",
                relative_density.bounds(),
                self.max_relative_density
            )));
        }
        Ok(CellularScaling {
            factor: self.factor_on(relative_density.bounds())?,
            model: self.clone(),
            relative_density,
        })
    }

    fn factor_on(&self, density: RationalInterval) -> Result<RationalInterval> {
        match &self.form {
            Form::Open { c1 } => c1.bounds().checked_mul(density.checked_mul(density)?),
            Form::Closed {
                c1,
                c_face,
                edge_solid_fraction,
            } => {
                // Nonnegative coefficients make the factor nondecreasing in
                // density, C1 and Cface. Only phi can have an interior extremum.
                let lo = closed_range(
                    density.lo(),
                    c1.bounds().lo(),
                    c_face.bounds().lo(),
                    edge_solid_fraction.bounds(),
                )?
                .lo();
                let hi = closed_range(
                    density.hi(),
                    c1.bounds().hi(),
                    c_face.bounds().hi(),
                    edge_solid_fraction.bounds(),
                )?
                .hi();
                RationalInterval::new(lo, hi)
            }
        }
    }
}

fn closed_value(r: Rational, c1: Rational, c_face: Rational, phi: Rational) -> Result<Rational> {
    if r.is_zero() {
        return Ok(Rational::ZERO);
    }
    if phi.is_zero() {
        return c_face.checked_mul(r);
    }
    let edge_density = phi.checked_mul(r)?;
    let bending = c1.checked_mul(edge_density.checked_mul(edge_density)?)?;
    if phi == Rational::ONE {
        return Ok(bending);
    }
    bending.checked_add(
        c_face
            .checked_mul(Rational::ONE.checked_sub(phi)?)?
            .checked_mul(r)?,
    )
}

fn closed_range(
    r: Rational,
    c1: Rational,
    c_face: Rational,
    phi: RationalInterval,
) -> Result<RationalInterval> {
    if r.is_zero() {
        return Ok(RationalInterval::point(Rational::ZERO));
    }
    let at_lo = closed_value(r, c1, c_face, phi.lo())?;
    let at_hi = closed_value(r, c1, c_face, phi.hi())?;
    let mut minimum = at_lo.min(at_hi);
    // Convex quadratic in phi. Its minimum, where it lies inside support, is
    // phi*=Cface/(2 C1 r). Treating phi and 1-phi independently loses this fact.
    if !c1.is_zero() && phi.lo() != phi.hi() {
        let denominator = c1.checked_mul(r)?.checked_mul(Rational::integer(2))?;
        // Compare before dividing: an out-of-support vertex need not be formed.
        if c_face > denominator.checked_mul(phi.lo())?
            && c_face < denominator.checked_mul(phi.hi())?
        {
            let vertex = c_face.checked_div(denominator)?;
            minimum = minimum.min(closed_value(r, c1, c_face, vertex)?);
        }
    }
    RationalInterval::new(minimum, at_lo.max(at_hi))
}

/// Dimensionless E_foam*/E_matrix* under one declared cellular model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellularScaling {
    model: CellularModel,
    relative_density: QuantityInput,
    factor: RationalInterval,
}

impl CellularScaling {
    pub fn model(&self) -> &CellularModel {
        &self.model
    }
    pub fn relative_density(&self) -> &QuantityInput {
        &self.relative_density
    }
    pub fn factor(&self) -> RationalInterval {
        self.factor
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub const fn permitted_use(&self) -> &'static str {
        "PriorUse"
    }
    pub fn scale_young(&self, matrix: YoungModuli) -> Result<CellularResponse> {
        Ok(CellularResponse {
            storage_pa: self.factor.checked_mul(matrix.storage_pa.bounds())?,
            loss_pa: self.factor.checked_mul(matrix.loss_pa.bounds())?,
            scaling: self.clone(),
            matrix,
        })
    }
}

/// Caller-declared Young storage E' and loss E'' at the same frequency,
/// temperature and state. These supports are not a shear-modulus input, and
/// constructing this value performs no G-to-E conversion or spectral evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YoungModuli {
    storage_pa: QuantityInput,
    loss_pa: QuantityInput,
}

impl YoungModuli {
    pub fn new(storage_pa: QuantityInput, loss_pa: QuantityInput) -> Result<Self> {
        sourced_nonnegative(&storage_pa, "matrix Young storage modulus in Pa")?;
        sourced_nonnegative(&loss_pa, "matrix Young loss modulus in Pa")?;
        Ok(Self {
            storage_pa,
            loss_pa,
        })
    }
    pub fn storage_pa(&self) -> &QuantityInput {
        &self.storage_pa
    }
    pub fn loss_pa(&self) -> &QuantityInput {
        &self.loss_pa
    }
}

/// Conditional Young-modulus supports under the correspondence principle.
/// The retained common factor also records the dependence between E' and E'';
/// their separate marginal intervals are not independent draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellularResponse {
    scaling: CellularScaling,
    matrix: YoungModuli,
    storage_pa: RationalInterval,
    loss_pa: RationalInterval,
}

impl CellularResponse {
    pub fn scaling(&self) -> &CellularScaling {
        &self.scaling
    }
    pub fn matrix(&self) -> &YoungModuli {
        &self.matrix
    }
    pub fn storage_pa(&self) -> RationalInterval {
        self.storage_pa
    }
    pub fn loss_pa(&self) -> RationalInterval {
        self.loss_pa
    }
    pub const fn correspondence_assumption(&self) -> &'static str {
        CORRESPONDENCE_ASSUMPTION
    }
    pub const fn admitted(&self) -> bool {
        false
    }
    pub const fn permitted_use(&self) -> &'static str {
        "PriorUse"
    }
}

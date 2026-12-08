//! Undrained simple shear of a prestrained Gaussian network (plan §12.3, GF-70).
//!
//! F maps dry material coordinates to the declared current orthonormal frame.
//! The network Cauchy stress is G0 F Fᵀ/J up to isotropic pressure. The unknown
//! pressure cancels from shear stress and normal stress differences. A spatial
//! increment F' = (I + γ e_i ⊗ e_j) F with i ≠ j leaves J unchanged.

mod load;

pub use load::{FaceNormalLoad, LoadedNetworkStress};

use fchem_elements::{Rational, Result};
use fs_ivl::Interval;

use crate::gel::rational_enclosure;
use crate::plateau::{PlateauResponse, invalid};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaussianMember {
    Affine,
    Phantom,
}

/// A sourced point deformation, declared for the queried network and its dry reference.
/// The record states the current axes, checkpoint, and the origin of all nine entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkPrestate {
    pub scope: String,
    pub frame: String,
    pub checkpoint: String,
    pub source: String,
    /// Row-major deformation gradient. Rows are current axes, columns dry axes.
    pub gradient: [[Rational; 3]; 3],
}

fn minor(a: Rational, b: Rational, c: Rational, d: Rational) -> Result<Rational> {
    a.checked_mul(d)?.checked_sub(b.checked_mul(c)?)
}

fn determinant(f: [[Rational; 3]; 3]) -> Result<Rational> {
    let [[a, b, c], [d, e, f], [g, h, i]] = f;
    a.checked_mul(minor(e, f, h, i)?)?
        .checked_sub(b.checked_mul(minor(d, f, g, i)?)?)?
        .checked_add(c.checked_mul(minor(d, e, g, h)?)?)
}

fn dot(a: [Rational; 3], b: [Rational; 3]) -> Result<Rational> {
    let mut sum = Rational::ZERO;
    for (x, y) in a.into_iter().zip(b) {
        sum = sum.checked_add(x.checked_mul(y)?)?;
    }
    Ok(sum)
}

#[derive(Debug)]
pub struct DeformedNetwork<'a> {
    prestate: &'a NetworkPrestate,
    dry_response: &'a PlateauResponse,
    member: GaussianMember,
    jacobian: Rational,
    dry_shear_pa: Interval,
}

/// All three results use current volume and the same two ordered spatial axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleShearPlane {
    /// dσij/dγ for a spatial simple-shear increment ∂ui/∂xj = γ.
    pub tangent_pa: Interval,
    /// σij before applying the increment.
    pub initial_shear_stress_pa: Interval,
    /// σjj − σii before applying the increment.
    pub normal_stress_difference_pa: Interval,
}

impl NetworkPrestate {
    pub fn apply<'a>(
        &'a self,
        dry_response: &'a PlateauResponse,
        member: GaussianMember,
    ) -> Result<DeformedNetwork<'a>> {
        for label in [&self.frame, &self.checkpoint, &self.source] {
            if label.trim().is_empty() || label.len() > 512 || label.chars().any(char::is_control) {
                return Err(invalid(
                    "the network deformation needs frame, checkpoint and source labels",
                    "Name the orthonormal reporting frame and the source of F at this checkpoint.",
                ));
            }
        }
        if self.scope != dry_response.query().scope() {
            return Err(invalid(
                "the deformation and dry network refer to different phases",
                "Supply F from the dry reference of the same homogeneous network.",
            ));
        }
        let jacobian = determinant(self.gradient)?;
        if jacobian <= Rational::ZERO {
            return Err(invalid(
                "the deformation gradient has a nonpositive determinant",
                "Supply a nonsingular orientation-preserving dry-to-current gradient.",
            ));
        }
        let dry_shear_pa = match member {
            GaussianMember::Affine => dry_response.affine_permanent_shear_pa(),
            GaussianMember::Phantom => dry_response.phantom_permanent_shear_pa(),
        };
        Ok(DeformedNetwork {
            prestate: self,
            dry_response,
            member,
            jacobian,
            dry_shear_pa,
        })
    }
}

impl DeformedNetwork<'_> {
    pub fn prestate(&self) -> &NetworkPrestate {
        self.prestate
    }
    pub fn dry_response(&self) -> &PlateauResponse {
        self.dry_response
    }
    pub fn member(&self) -> GaussianMember {
        self.member
    }
    pub fn jacobian(&self) -> Rational {
        self.jacobian
    }

    fn scaled_stress(&self, component: Rational) -> Result<Interval> {
        if component.is_zero() || self.dry_shear_pa.hi() == 0.0 {
            return Ok(Interval::point(0.0));
        }
        let value = self.dry_shear_pa * rational_enclosure(component.checked_div(self.jacobian)?);
        if !value.lo().is_finite() || !value.hi().is_finite() {
            return Err(invalid(
                "current shear stress exceeds the finite numerical range",
                "Check the dry modulus and the deformation units and condition.",
            ));
        }
        // The dry modulus is nonnegative. Retain that sign information when
        // outward arithmetic widens an endpoint at zero.
        Ok(if component.is_negative() {
            Interval::new(value.lo(), value.hi().min(0.0))
        } else {
            Interval::new(value.lo().max(0.0), value.hi())
        })
    }

    /// Use zero-based orthonormal axes. Interchanging displacement and gradient
    /// can change the tangent in a prestressed film.
    pub fn simple_shear(&self, displacement: usize, gradient: usize) -> Result<SimpleShearPlane> {
        if displacement >= 3 || gradient >= 3 || displacement == gradient {
            return Err(invalid(
                "simple shear requires two distinct spatial axes",
                "Select an ordered displacement and gradient axis from 0, 1, 2.",
            ));
        }
        let fi = self.prestate.gradient[displacement];
        let fj = self.prestate.gradient[gradient];
        let bjj = dot(fj, fj)?;
        Ok(SimpleShearPlane {
            tangent_pa: self.scaled_stress(bjj)?,
            initial_shear_stress_pa: self.scaled_stress(dot(fi, fj)?)?,
            normal_stress_difference_pa: self.scaled_stress(bjj.checked_sub(dot(fi, fi)?)?)?,
        })
    }
}

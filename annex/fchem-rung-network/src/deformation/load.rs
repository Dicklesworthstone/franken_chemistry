//! Recover total stresses at a known prestate from a signed normal load.
//! The scalar boundary condition fixes the otherwise undetermined isotropic
//! part of Cauchy stress. It does not prescribe the face's tangential traction.

use super::{DeformedNetwork, dot, minor};
use crate::gel::rational_enclosure;
use crate::plateau::{invalid, numeric};
use fchem_elements::{Rational, RationalInterval, Result};
use fchem_formulation::{InputKind, QuantityInput};
use fs_ivl::Interval;

/// Applied or observed n·σ·n in the current configuration, positive in tension.
/// The outward direction can have any nonzero length in the named orthonormal
/// frame. Its length carries no physical magnitude.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceNormalLoad {
    pub frame: String,
    pub checkpoint: String,
    pub outward: [Rational; 3],
    pub normal_stress_pa: QuantityInput,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadedNetworkStress {
    /// Spatial Cauchy stress, force per current area.
    pub cauchy_pa: [[Interval; 3]; 3],
    /// First Piola–Kirchhoff stress. Rows are spatial force components and
    /// columns are dry reference face normals. Entries use force per dry area.
    pub first_piola_pa: [[Interval; 3]; 3],
    /// σ n on the specified outward *unit* normal, per current area.
    pub face_traction_pa: [Interval; 3],
}

/// The ij cofactor of F, equivalently (J F⁻ᵀ)ij. Paired cyclic permutations
/// supply the signs, including for off-diagonal entries.
fn cofactor(f: &[[Rational; 3]; 3], i: usize, j: usize) -> Result<Rational> {
    let (a, b) = ((i + 1) % 3, (i + 2) % 3);
    let (c, d) = ((j + 1) % 3, (j + 2) % 3);
    minor(f[a][c], f[a][d], f[b][c], f[b][d])
}

impl DeformedNetwork<'_> {
    /// For B=FFᵀ and β=n·B·n, σ=(G₀/J)(B−βI)+tₙI and P=JσF⁻ᵀ.
    /// Compute each component directly in terms of the same G₀ and tₙ, so
    /// repeated use of an uncertain modulus does not widen the normal load.
    pub fn under_normal_load(&self, load: &FaceNormalLoad) -> Result<LoadedNetworkStress> {
        if load.frame != self.prestate.frame || load.checkpoint != self.prestate.checkpoint {
            return Err(invalid(
                "the boundary load and network deformation differ in reporting frame or checkpoint",
                "Supply the face direction and normal stress at the same declared prestate.",
            ));
        }
        if load.normal_stress_pa.kind() == InputKind::Command {
            return Err(invalid(
                "a service face load requires a sourced boundary condition",
                "Supply the signed normal stress in Pa with its measurement or authored loading assumption.",
            ));
        }
        let f = &self.prestate.gradient;
        let v = load.outward;
        let norm2 = dot(v, v)?;
        if norm2.is_zero() {
            return Err(invalid(
                "the outward face direction is zero",
                "Supply any nonzero outward direction in the declared spatial frame.",
            ));
        }
        // Fᵀv, formed before normalization: β is exactly rational even if the
        // unit normal contains irrational components.
        let mut ftv = [Rational::ZERO; 3];
        for (j, entry) in ftv.iter_mut().enumerate() {
            *entry = dot([f[0][j], f[1][j], f[2][j]], v)?;
        }
        let beta = dot(ftv, ftv)?.checked_div(norm2)?;
        let norm = rational_enclosure(norm2).sqrt();
        let component = |elastic, applied| -> Result<Interval> {
            let elastic = self.scaled_stress(elastic)?;
            let load_part = load.normal_stress_pa.bounds()
                .checked_mul(RationalInterval::point(applied))?;
            if load_part == RationalInterval::point(Rational::ZERO) {
                return Ok(elastic);
            }
            let applied = numeric(load_part);
            if elastic == Interval::point(0.0) {
                return Ok(applied);
            }
            let total = elastic + applied;
            if !total.lo().is_finite() || !total.hi().is_finite() {
                return Err(invalid(
                    "loaded network stress exceeds the finite numerical range",
                    "Check the stress units, normal load and deformation gradient.",
                ));
            }
            Ok(total)
        };
        let mut cauchy = [[Interval::point(0.0); 3]; 3];
        let mut piola = cauchy;
        let mut traction = [Interval::point(0.0); 3];
        for i in 0..3 {
            for j in 0..3 {
                let bij = dot(f[i], f[j])?;
                cauchy[i][j] = if i == j {
                    component(bij.checked_sub(beta)?, Rational::ONE)?
                } else {
                    self.scaled_stress(bij)?
                };
                let cof = cofactor(f, i, j)?;
                let piola_elastic = self.jacobian.checked_mul(f[i][j])?
                    .checked_sub(beta.checked_mul(cof)?)?;
                piola[i][j] = component(piola_elastic, cof)?;
            }
            let bv = dot(f[i], ftv)?;
            let numerator = component(bv.checked_sub(beta.checked_mul(v[i])?)?, v[i])?;
            if numerator != Interval::point(0.0) {
                traction[i] = numerator / norm;
            }
        }
        Ok(LoadedNetworkStress {
            cauchy_pa: cauchy,
            first_piola_pa: piola,
            face_traction_pa: traction,
        })
    }
}

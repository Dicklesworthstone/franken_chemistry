//! Registered §12.3 slot-semantics conversion kernels (BD-350.03–BD-350.07; INV-RUNG-50).
//!
//! Every conversion is executed only against a row loaded from [`SlotConversionTable`] and returns either:
//! - a converted value with its [`AppliedConversion`] metadata (never upgrading a grant or minting positive colour), or
//! - a typed §29.6 refusal ([`Refusal`] / [`SlotRefusal`]) with no silent default or fallback (INV-RUNG-04).

pub mod diffusion_source;
pub mod mechanical;
pub mod tangent;
pub mod volume_frame;

use super::conversion_table::{ConversionDiscrepancy, ConversionLaw, ConversionLawId};
use super::semantics::{SlotId, SlotSemantics};
use crate::refusal::{Refusal, RefusalCode, Result};

pub use diffusion_source::{
    AdmittedDiscrepancyReceipt, AdmittedGammaProvider, BookedReaction, BookedTransfer,
    DiluteDiffusionInput, DiluteDiffusionOutput, FiniteLoadingDiffusionInput, ReservoirAmounts,
    SourceFluxOutput, SourceOffer, SourceReservoir, SpeciesAmountBalance, SpinodalRegularization,
    convert_inventory_to_source_flux, convert_self_to_fick_dilute,
    convert_self_to_fick_finite_loading,
};
pub use mechanical::{
    ComplexBulkResponse, ComplexModulus, ComplexShearToYoungInput, ComplexShearToYoungOutput,
    ElasticBulkClosure, ElasticShearToYoungInput, ElasticShearToYoungOutput, GelState,
    MaterialClass, PlateauToEquilibriumInput, PlateauToEquilibriumOutput,
    convert_complex_shear_to_young, convert_plateau_to_equilibrium,
    convert_shear_to_young_elastic,
};
pub use tangent::{
    GAS_CONSTANT_R_J_MOL_K, GaussianNetworkState, IncrementalProtocol, TangentConversionDecl,
    TangentConversionOutput, admit_incremental_modulus, push_forward_gaussian_tangent,
};
pub use volume_frame::{
    FluxFrameConversionInput, FluxFrameConversionOutput, StressConversionInput,
    StressConversionOffer, StressConversionOutput, StressMeasure, StressPowerCheck,
    VolumeBasisScalarInput, VolumeBasisScalarOutput, VolumeDirection, VolumeQuantityKind,
    VolumeRatioDecl, check_stress_power_conjugacy, convert_flux_frame,
    convert_stress_volume_basis, convert_volume_basis_scalar,
};

/// §12.3 refusal value: `Refused { code, rung, slot, deciding_measurement }` (INV-RUNG-04).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotRefusal {
    pub code: RefusalCode,
    pub rung: String,
    pub slot: SlotId,
    pub deciding_measurement: String,
    pub reason: String,
}

impl SlotRefusal {
    pub fn from_refusal(
        refusal: &Refusal,
        rung: impl Into<String>,
        slot: SlotId,
        deciding_measurement: impl Into<String>,
    ) -> Self {
        Self {
            code: refusal.code,
            rung: rung.into(),
            slot,
            deciding_measurement: deciding_measurement.into(),
            reason: refusal.reason.clone(),
        }
    }
}

/// Record of a §12.3 registered conversion applied during slot admission (BD-350.03).
#[derive(Clone, Debug, PartialEq)]
pub struct AppliedConversion {
    law_id: ConversionLawId,
    from_semantics: SlotSemantics,
    to_semantics: SlotSemantics,
    assumptions: Vec<String>,
    discrepancy: ConversionDiscrepancy,
    declarations: Vec<String>,
    flags: Vec<String>,
}

impl AppliedConversion {
    pub(crate) fn new(
        law: &ConversionLaw,
        from_semantics: SlotSemantics,
        to_semantics: SlotSemantics,
        discrepancy: ConversionDiscrepancy,
        declarations: Vec<String>,
        flags: Vec<String>,
    ) -> Self {
        Self {
            law_id: law.id(),
            from_semantics,
            to_semantics,
            assumptions: law.assumptions().to_vec(),
            discrepancy,
            declarations,
            flags,
        }
    }

    pub const fn law_id(&self) -> ConversionLawId {
        self.law_id
    }

    pub fn from_semantics(&self) -> &SlotSemantics {
        &self.from_semantics
    }

    pub fn to_semantics(&self) -> &SlotSemantics {
        &self.to_semantics
    }

    pub fn assumptions(&self) -> &[String] {
        &self.assumptions
    }

    pub fn discrepancy(&self) -> &ConversionDiscrepancy {
        &self.discrepancy
    }

    pub fn declarations(&self) -> &[String] {
        &self.declarations
    }

    pub fn flags(&self) -> &[String] {
        &self.flags
    }
}

/// Caller-supplied physical declarations for invoking one registered §12.3 conversion row at slot admission.
#[derive(Clone, Debug, PartialEq)]
pub enum ConversionInvocation {
    ShearToYoungElastic(ElasticShearToYoungInput),
    PlateauToEquilibrium(PlateauToEquilibriumInput),
    VolumeBasisDensityEnergy(VolumeBasisScalarInput),
    VolumeBasisTangentModulus {
        network: GaussianNetworkState,
        decl: TangentConversionDecl,
        expected_protocol: IncrementalProtocol,
    },
    SelfToFickDilute(DiluteDiffusionInput),
    SelfToFickFiniteLoading(FiniteLoadingDiffusionInput),
    FluxFrameChange {
        input: FluxFrameConversionInput,
        species_index: usize,
    },
    InventoryToSourceFlux(SourceOffer),
}

impl ConversionInvocation {
    /// Which §12.3 conversion row this invocation targets.
    pub const fn law_id(&self) -> ConversionLawId {
        match self {
            Self::ShearToYoungElastic(_) => ConversionLawId::ShearToYoungElastic,
            Self::PlateauToEquilibrium(_) => ConversionLawId::PlateauToEquilibrium,
            Self::VolumeBasisDensityEnergy(_) => ConversionLawId::VolumeBasisDensityEnergy,
            Self::VolumeBasisTangentModulus { .. } => ConversionLawId::VolumeBasisTangentModulus,
            Self::SelfToFickDilute(_) => ConversionLawId::SelfToFickDilute,
            Self::SelfToFickFiniteLoading(_) => ConversionLawId::SelfToFickFiniteLoading,
            Self::FluxFrameChange { .. } => ConversionLawId::FluxFrameChange,
            Self::InventoryToSourceFlux(_) => ConversionLawId::InventoryToSourceFlux,
        }
    }
}

/// Concrete 3×3 real matrix (row-major) for finite-strain kinematics, stress push-forward and 3D rotations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f64; 3]; 3]);

impl Mat3 {
    pub const IDENTITY: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    pub const fn diag(d0: f64, d1: f64, d2: f64) -> Self {
        Self([[d0, 0.0, 0.0], [0.0, d1, 0.0], [0.0, 0.0, d2]])
    }

    pub fn validate_finite(&self, label: &str) -> Result<()> {
        for row in &self.0 {
            for &v in row {
                if !v.is_finite() {
                    return Err(Refusal::malformed(&format!(
                        "{label} contains a non-finite entry"
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn transpose(self) -> Self {
        let a = self.0;
        Self([
            [a[0][0], a[1][0], a[2][0]],
            [a[0][1], a[1][1], a[2][1]],
            [a[0][2], a[1][2], a[2][2]],
        ])
    }

    pub fn mat_mul(self, rhs: Self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.0[i][0] * rhs.0[0][j]
                    + self.0[i][1] * rhs.0[1][j]
                    + self.0[i][2] * rhs.0[2][j];
            }
        }
        Self(out)
    }

    pub fn scale(self, s: f64) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.0[i][j] * s;
            }
        }
        Self(out)
    }

    pub fn mat_add(self, rhs: Self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = self.0[i][j] + rhs.0[i][j];
            }
        }
        Self(out)
    }

    pub fn det(self) -> f64 {
        let a = self.0;
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    }

    pub fn trace(self) -> f64 {
        self.0[0][0] + self.0[1][1] + self.0[2][2]
    }

    /// Matrix inverse; returns `None` if singular or non-finite.
    pub fn inverse(self) -> Option<Self> {
        let det = self.det();
        if !det.is_finite() || det.abs() < 1e-15 {
            return None;
        }
        let a = self.0;
        let inv_det = 1.0 / det;
        let c00 = a[1][1] * a[2][2] - a[1][2] * a[2][1];
        let c01 = -(a[1][0] * a[2][2] - a[1][2] * a[2][0]);
        let c02 = a[1][0] * a[2][1] - a[1][1] * a[2][0];
        let c10 = -(a[0][1] * a[2][2] - a[0][2] * a[2][1]);
        let c11 = a[0][0] * a[2][2] - a[0][2] * a[2][0];
        let c12 = -(a[0][0] * a[2][1] - a[0][1] * a[2][0]);
        let c20 = a[0][1] * a[1][2] - a[0][2] * a[1][1];
        let c21 = -(a[0][0] * a[1][2] - a[0][2] * a[1][0]);
        let c22 = a[0][0] * a[1][1] - a[0][1] * a[1][0];
        Some(Self([
            [c00 * inv_det, c10 * inv_det, c20 * inv_det],
            [c01 * inv_det, c11 * inv_det, c21 * inv_det],
            [c02 * inv_det, c12 * inv_det, c22 * inv_det],
        ]))
    }

    /// Frobenius double contraction `A : B = sum_{i,j} A_{ij} B_{ij}`.
    pub fn frobenius_inner(self, rhs: Self) -> f64 {
        let mut s = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                s += self.0[i][j] * rhs.0[i][j];
            }
        }
        s
    }

    pub fn frobenius_norm(self) -> f64 {
        self.frobenius_inner(self).sqrt()
    }

    pub fn symmetric_part(self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = 0.5 * (self.0[i][j] + self.0[j][i]);
            }
        }
        Self(out)
    }

    pub fn asymmetry_ratio(self) -> f64 {
        let mut diff_sq = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                let d = self.0[i][j] - self.0[j][i];
                diff_sq += d * d;
            }
        }
        diff_sq.sqrt() / self.frobenius_norm().max(1.0)
    }

    /// Right-handed rotation by `angle_rad` about coordinate axis `axis` (`0` = e₁, `1` = e₂, `2` = e₃).
    pub fn rotation_about_coord_axis(axis: usize, angle_rad: f64) -> Option<Self> {
        if !angle_rad.is_finite() {
            return None;
        }
        let (s, c) = fs_math::det::sin_cos(angle_rad);
        match axis {
            0 => Some(Self([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]])),
            1 => Some(Self([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])),
            2 => Some(Self([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])),
            _ => None,
        }
    }

    /// Right-handed Rodrigues rotation by `angle_rad` about unit vector `axis`.
    pub fn rotation_about_unit_axis(axis: [f64; 3], angle_rad: f64) -> Option<Self> {
        if !angle_rad.is_finite() || !axis.iter().all(|v| v.is_finite()) {
            return None;
        }
        let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if !norm.is_finite() || norm < 1e-12 {
            return None;
        }
        let (ux, uy, uz) = (axis[0] / norm, axis[1] / norm, axis[2] / norm);
        let (s, c) = fs_math::det::sin_cos(angle_rad);
        let t = 1.0 - c;
        Some(Self([
            [c + ux * ux * t, ux * uy * t - uz * s, ux * uz * t + uy * s],
            [uy * ux * t + uz * s, c + uy * uy * t, uy * uz * t - ux * s],
            [uz * ux * t - uy * s, uz * uy * t + ux * s, c + uz * uz * t],
        ]))
    }
}

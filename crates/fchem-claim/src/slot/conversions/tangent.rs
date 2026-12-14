//! Reference ↔ current tangent push-forward and scalar incremental modulus under §12.7's undrained
//! simple-shear protocol (BD-350.06; GF-70; PD-411; App. E.21; R6X review S02; R7 review).
//!
//! For a Gaussian neo-Hookean network (`W = ½ G_0 (F:F - 3 - 2 ln J) - Π(J - 1)`, `G_0 = ν_e R T`),
//! the first Piola stress is `P = G_0 F - p J F^{-T}` with `p = G_0/J + Π` and Cauchy prestress
//! `σ_0 = J^{-1} P_0 F_0^T = (G_0/J) F_0 F_0^T - p I`.
//!
//! Its exact reference fourth-order elasticity tensor `A_{iJkL} = ∂P_{iJ}/∂F_{kL}` is:
//! `A_{iJkL} = G_0 δ_{ik} δ_{JL} + p J (F_0^{-1})_{Jk} (F_0^{-1})_{Li} - p J (F_0^{-1})_{Lk} (F_0^{-1})_{Ji}` (at fixed solvent pressure `p`).
//! Pushing forward `A` with `F_0` and adding the geometric prestress term `σ_0 L^T - σ_0 tr(L)` for
//! an undrained (isochoric, `tr(L) = 0`) spatial displacement-gradient increment `L` yields:
//! `δσ(L) = J^{-1} (A : (L F_0)) F_0^T + σ_0 L^T = (G_0/J) (L B_0 + B_0 L^T)` where `B_0 = F_0 F_0^T`.
//!
//! - Under §12.7's **undrained simple-shear protocol** (`∂u_i/∂x_j = γ`, `L = e_i ⊗ e_j`, `i ≠ j`):
//!   `G_{ij} = (δσ)_{ij} = (G_0 / J) (F_0 F_0^T)_{jj}`.
//! - Under a **symmetric pure-shear increment** (`L = ½(e_i ⊗ e_j + e_j ⊗ e_i)`):
//!   `G^{pure}_{ij} = ½ (G_0 / J) ((F_0 F_0^T)_{ii} + (F_0 F_0^T)_{jj}) = ½(G_{ij} + G_{ji})` — a DIFFERENT
//!   protocol that refuses `FCHEM-RUNG-SLOT-SEMANTICS` if written to an undrained simple-shear slot.

use super::Mat3;
use super::volume_frame::StressMeasure;
use crate::refusal::{Refusal, RefusalCode, Result};
use crate::slot::semantics::MaterialSymmetry;

/// Exact 2019 SI (CODATA 2018) molar gas constant `R = N_A k_B` in J/(mol·K) (App. E).
pub const GAS_CONSTANT_R_J_MOL_K: f64 = 8.314_462_618_153_24;

/// Declared incremental loading protocol for converting a pushed-forward tangent into a scalar modulus (§12.3, §12.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncrementalProtocol {
    /// Undrained (solvent content fixed, isochoric) simple-shear spatial displacement-gradient increment
    /// `∂u_i/∂x_j = γ` (`i ≠ j`, `0..3`), `G_{ij} = ∂σ_{ij}/∂γ |_{γ→0}` (§12.7 GF-70).
    UndrainedSimpleShear {
        displacement_axis_i: usize,
        gradient_axis_j: usize,
    },
    /// Undrained symmetric (pure-shear) spatial increment `L = ½(e_i ⊗ e_j + e_j ⊗ e_i)` (`i ≠ j`, `0..3`).
    /// Distinct protocol from `UndrainedSimpleShear`: writing it to a simple-shear slot refuses!
    UndrainedPureShear { axis_i: usize, axis_j: usize },
}

impl IncrementalProtocol {
    pub fn validate(&self) -> Result<()> {
        let (i, j) = match *self {
            Self::UndrainedSimpleShear {
                displacement_axis_i: i,
                gradient_axis_j: j,
            }
            | Self::UndrainedPureShear {
                axis_i: i,
                axis_j: j,
            } => (i, j),
        };
        if i >= 3 || j >= 3 || i == j {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("shear incremental protocol requires distinct axes in 0..3, got ({i}, {j})"),
                "Specify distinct spatial coordinate axes (i, j) in 0..3 with i != j.",
            ));
        }
        Ok(())
    }

    pub fn spatial_increment_l(&self) -> Result<Mat3> {
        self.validate()?;
        let mut l = [[0.0; 3]; 3];
        match *self {
            Self::UndrainedSimpleShear {
                displacement_axis_i: i,
                gradient_axis_j: j,
            } => {
                l[i][j] = 1.0;
            }
            Self::UndrainedPureShear {
                axis_i: i,
                axis_j: j,
            } => {
                l[i][j] = 0.5;
                l[j][i] = 0.5;
            }
        }
        Ok(Mat3(l))
    }

    pub const fn shear_indices(&self) -> (usize, usize) {
        match *self {
            Self::UndrainedSimpleShear {
                displacement_axis_i: i,
                gradient_axis_j: j,
            }
            | Self::UndrainedPureShear {
                axis_i: i,
                axis_j: j,
            } => (i, j),
        }
    }
}

/// Gaussian neo-Hookean network parameters for the reference-configuration tangent (`G_0 = ν_e R T`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussianNetworkState {
    /// Reference (dry) network shear modulus `G_0 = ν_e R T` in Pa (`> 0`).
    pub g0_pa: f64,
    /// Osmotic / incompressibility Lagrange multiplier `Π` in Pa (gives hydrostatic pressure `p = G_0/J + Π`).
    pub multiplier_pi_pa: f64,
}

impl GaussianNetworkState {
    /// Build `G_0 = ν_e R T` using App. E's exact 2019 SI gas constant `R`.
    pub fn from_strand_density(nu_e_mol_m3: f64, temperature_k: f64, multiplier_pi_pa: f64) -> Result<Self> {
        if !nu_e_mol_m3.is_finite()
            || nu_e_mol_m3 <= 0.0
            || !temperature_k.is_finite()
            || temperature_k <= 0.0
            || !multiplier_pi_pa.is_finite()
        {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "Gaussian network requires finite nu_e > 0 ({nu_e_mol_m3}), T > 0 ({temperature_k}), finite Pi ({multiplier_pi_pa})"
                ),
                "Supply valid positive strand density, temperature (K), and finite multiplier Pi (Pa).",
            ));
        }
        Ok(Self {
            g0_pa: nu_e_mol_m3 * GAS_CONSTANT_R_J_MOL_K * temperature_k,
            multiplier_pi_pa,
        })
    }

    pub fn validate(&self) -> Result<()> {
        if !self.g0_pa.is_finite() || self.g0_pa <= 0.0 || !self.multiplier_pi_pa.is_finite() {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!(
                    "GaussianNetworkState requires finite g0_pa > 0 ({}) and finite multiplier_pi_pa ({})",
                    self.g0_pa, self.multiplier_pi_pa
                ),
                "Supply positive finite G_0 and finite Π in Pa.",
            ));
        }
        Ok(())
    }

    /// Exact equilibrium Cauchy prestress `σ_0 = (G_0/J) F_0 F_0^T - (G_0/J + Π) I`.
    pub fn cauchy_prestress(&self, f0: Mat3) -> Result<Mat3> {
        self.validate()?;
        f0.validate_finite("F_0")?;
        let j = f0.det();
        if !j.is_finite() || j <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("predeformation det(F_0)={j} must be positive"),
                "Supply an orientation-preserving F_0 with det(F_0) > 0.",
            ));
        }
        let b0 = f0.mat_mul(f0.transpose());
        let p = self.g0_pa / j + self.multiplier_pi_pa;
        let sigma = b0.scale(self.g0_pa / j).mat_add(Mat3::IDENTITY.scale(-p));
        sigma
            .validate_finite("equilibrium Cauchy prestress")
            .map_err(|_| {
                Refusal::new(
                    RefusalCode::OutOfDomain,
                    "equilibrium Cauchy prestress overflowed finite binary64",
                    "Supply F_0, G_0 and Pi whose prestress is representable in binary64.",
                )
            })?;
        Ok(sigma)
    }
}

/// Mandatory declaration record for §12.3's reference ↔ current tangent conversion (§12.3 "Must declare").
#[derive(Clone, Debug, PartialEq)]
pub struct TangentConversionDecl {
    pub stress_measure_ref: StressMeasure,
    pub stress_measure_cur: StressMeasure,
    pub strain_measure: String,
    pub predeformation_f0: Mat3,
    pub prestress_cauchy_pa: Mat3,
    pub protocol: IncrementalProtocol,
    pub incremental_constraint: String,
    pub symmetry: MaterialSymmetry,
    /// Explicitly rejects scalar `J` rescaling (`PD-411`) when set `true`.
    pub scalar_j_rescaling_attempted: bool,
}

impl TangentConversionDecl {
    pub fn validate(&self) -> Result<()> {
        if self.scalar_j_rescaling_attempted {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                "tangent/modulus conversion refuses scalar J rescaling as if it were a density (§12.3; PD-411)",
                "Push forward the declared reference tangent with F_0 plus the geometric prestress terms under a declared incremental protocol (GF-70).",
            ));
        }
        if self.stress_measure_ref != StressMeasure::FirstPiolaKirchhoff
            || self.stress_measure_cur != StressMeasure::Cauchy
        {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                "tangent push-forward expects FirstPiolaKirchhoff (reference) -> Cauchy (current) stress measures",
                "Declare stress_measure_ref = FirstPiolaKirchhoff and stress_measure_cur = Cauchy.",
            ));
        }
        if self.strain_measure.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "tangent conversion requires a declared strain_measure (§12.3)",
                "Declare the strain measure (e.g., 'spatial-displacement-gradient').",
            ));
        }
        if self.incremental_constraint.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "tangent conversion requires a declared incremental_constraint (§12.3)",
                "Declare the incremental constraint (e.g., 'undrained-isochoric').",
            ));
        }
        self.predeformation_f0.validate_finite("F_0")?;
        let j = self.predeformation_f0.det();
        if !j.is_finite() || j <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::OutOfDomain,
                format!("predeformation F_0 must satisfy det(F_0) > 0, got {j}"),
                "Supply an orientation-preserving F_0.",
            ));
        }
        self.prestress_cauchy_pa.validate_finite("prestress sigma_0")?;
        let asym = self.prestress_cauchy_pa.asymmetry_ratio();
        if !(asym.is_finite() && asym <= 1e-10) {
            return Err(Refusal::new(
                RefusalCode::SlotSemantics,
                "declared Cauchy prestress sigma_0 must be symmetric",
                "Supply a symmetric Cauchy prestress tensor.",
            ));
        }
        self.protocol.validate()?;
        Ok(())
    }
}

/// Output of pushing forward the reference tangent with `F_0` + geometric prestress under the declared protocol.
#[derive(Clone, Debug, PartialEq)]
pub struct TangentConversionOutput {
    /// Material elasticity push-forward contribution `J^{-1} (A : (L F_0)) F_0^T` (Pa).
    pub material_pushforward_delta_sigma_pa: Mat3,
    /// Geometric prestress contribution `σ_0 L^T - σ_0 tr(L)` (Pa).
    pub geometric_prestress_delta_sigma_pa: Mat3,
    /// Total spatial incremental Cauchy stress `δσ = material + geometric` (Pa).
    pub total_delta_sigma_pa: Mat3,
    /// Scalar incremental shear modulus `G_{ij} = (δσ)_{ij}` under the declared protocol (Pa).
    pub scalar_modulus_pa: f64,
    pub det_f0: f64,
    pub declarations: Vec<String>,
}

/// Push forward the Gaussian network's reference 4th-order tangent `A_{iJkL} = ∂P_{iJ}/∂F_{kL}` with `F_0`
/// and add the geometric prestress term `σ_0 L^T - σ_0 tr(L)` for the declared incremental protocol (§12.3, §12.7).
pub fn push_forward_gaussian_tangent(
    network: &GaussianNetworkState,
    decl: &TangentConversionDecl,
) -> Result<TangentConversionOutput> {
    network.validate()?;
    decl.validate()?;
    let f0 = decl.predeformation_f0;
    let j = f0.det();
    let f0_inv = f0.inverse().ok_or_else(|| {
        Refusal::new(
            RefusalCode::OutOfDomain,
            "predeformation F_0 is singular",
            "Supply an invertible F_0 with det(F_0) > 0.",
        )
    })?;
    let expected_sigma0 = network.cauchy_prestress(f0)?;
    // Verify the declared prestress matches the network's equilibrium Cauchy prestress at F_0 (fail-closed on NaN/Inf).
    let mut max_diff = 0.0_f64;
    for i in 0..3 {
        for k in 0..3 {
            let diff = (decl.prestress_cauchy_pa.0[i][k] - expected_sigma0.0[i][k]).abs();
            if !diff.is_finite() {
                return Err(Refusal::new(
                    RefusalCode::OutOfDomain,
                    "prestress consistency residual overflowed finite binary64",
                    "Supply finite prestress sigma_0 and F_0 within representable binary64 range.",
                ));
            }
            if diff > max_diff {
                max_diff = diff;
            }
        }
    }
    // Finite entries can still overflow the sum of squares. In that case
    // there is no usable comparison scale and no evidence of a slot mismatch.
    let norm = expected_sigma0.frobenius_norm();
    if !norm.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "equilibrium prestress norm overflowed finite binary64",
            "Supply F_0, G_0 and Pi with a representable squared prestress norm.",
        ));
    }
    let sigma_scale = norm.max(network.g0_pa).max(1.0);
    if max_diff > 1e-6 * sigma_scale {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            format!(
                "declared prestress sigma_0 is inconsistent with (F_0, G_0, Pi) (max diff {:.3e} Pa)",
                max_diff
            ),
            "Compute prestress sigma_0 = (G_0/J) F_0 F_0^T - (G_0/J + Pi) I at the declared F_0.",
        ));
    }

    let l = decl.protocol.spatial_increment_l()?;
    let delta_f = l.mat_mul(f0); // δF = L F_0
    let p = network.g0_pa / j + network.multiplier_pi_pa;
    if !p.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "hydrostatic multiplier p = G_0/J + Pi overflowed finite binary64",
            "Supply F_0, G_0, and Pi within representable binary64 range.",
        ));
    }

    // 1. Exact reference 4th-order elasticity action of P(F) = G_0 F - p J F^{-T} at fixed p:
    //    ∂(-p J F^{-T})_{iJ}/∂F_{kL} = +p J (F_0^{-1})_{Jk} (F_0^{-1})_{Li} - p J (F_0^{-1})_{Lk} (F_0^{-1})_{Ji}
    //    δP_{iJ} = Σ_{k,L} A_{iJkL} δF_{kL}
    //            = G_0 (L F_0)_{iJ} + p J (L^T F_0^{-T})_{iJ} - p J tr(L) (F_0^{-T})_{iJ}
    //    Computed explicitly via the 4th-order contraction A_{iJkL} δF_{kL} so the push-forward is genuine.
    let mut delta_p = [[0.0; 3]; 3];
    for i in 0..3 {
        for big_j in 0..3 {
            let mut sum = 0.0;
            for k in 0..3 {
                for big_l in 0..3 {
                    let delta_ik = if i == k { 1.0 } else { 0.0 };
                    let delta_jl = if big_j == big_l { 1.0 } else { 0.0 };
                    let a_ijkl = network.g0_pa * delta_ik * delta_jl
                        + p * j * f0_inv.0[big_j][k] * f0_inv.0[big_l][i]
                        - p * j * f0_inv.0[big_l][k] * f0_inv.0[big_j][i];
                    sum += a_ijkl * delta_f.0[k][big_l];
                }
            }
            delta_p[i][big_j] = sum;
        }
    }
    // Push forward δP with F_0: material_delta_sigma = J^{-1} δP F_0^T
    let material_pushforward_delta_sigma_pa = Mat3(delta_p).mat_mul(f0.transpose()).scale(1.0 / j);

    // 2. Geometric (prestress) contribution: σ_0 L^T - σ_0 tr(L)
    let tr_l = l.trace();
    let geometric_prestress_delta_sigma_pa = decl
        .prestress_cauchy_pa
        .mat_mul(l.transpose())
        .mat_add(decl.prestress_cauchy_pa.scale(-tr_l));

    // 3. Total spatial Cauchy stress increment δσ = material + geometric
    let total_delta_sigma_pa =
        material_pushforward_delta_sigma_pa.mat_add(geometric_prestress_delta_sigma_pa);
    material_pushforward_delta_sigma_pa.validate_finite("material pushforward delta_sigma")?;
    geometric_prestress_delta_sigma_pa.validate_finite("geometric prestress delta_sigma")?;
    total_delta_sigma_pa.validate_finite("total delta_sigma")?;
    let (si, sj) = decl.protocol.shear_indices();
    let scalar_modulus_pa = total_delta_sigma_pa.0[si][sj];
    if !scalar_modulus_pa.is_finite() {
        return Err(Refusal::new(
            RefusalCode::OutOfDomain,
            "pushed-forward scalar modulus overflowed finite binary64",
            "Supply F_0, G_0, and Pi within representable binary64 range.",
        ));
    }

    Ok(TangentConversionOutput {
        material_pushforward_delta_sigma_pa,
        geometric_prestress_delta_sigma_pa,
        total_delta_sigma_pa,
        scalar_modulus_pa,
        det_f0: j,
        declarations: vec![
            format!("stress_measures: {:?} -> {:?}", decl.stress_measure_ref, decl.stress_measure_cur),
            format!("strain_measure: {}", decl.strain_measure),
            format!("det(F_0)={j}, prestress_norm={:.6e} Pa", decl.prestress_cauchy_pa.frobenius_norm()),
            format!("protocol: {:?}, constraint: {}", decl.protocol, decl.incremental_constraint),
            format!("symmetry: {:?}", decl.symmetry),
        ],
    })
}

/// Admit a tangent-converted scalar modulus only when its declared incremental protocol matches the
/// slot's declared protocol (refusing e.g. a pure-shear modulus written to an undrained simple-shear slot
/// with `FCHEM-RUNG-SLOT-SEMANTICS`, BD-350.06 / GF-70).
pub fn admit_incremental_modulus(
    network: &GaussianNetworkState,
    decl: &TangentConversionDecl,
    slot_protocol: IncrementalProtocol,
) -> Result<TangentConversionOutput> {
    slot_protocol.validate()?;
    if decl.protocol != slot_protocol {
        return Err(Refusal::new(
            RefusalCode::SlotSemantics,
            format!(
                "incremental modulus computed under protocol {:?} cannot fill a slot declaring {:?} (§12.3, §12.7 GF-70)",
                decl.protocol, slot_protocol
            ),
            "Recompute the incremental modulus from the pushed-forward tangent under the slot's declared incremental protocol.",
        ));
    }
    push_forward_gaussian_tangent(network, decl)
}
